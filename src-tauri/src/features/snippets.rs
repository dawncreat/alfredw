use rusqlite::Connection;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Snippet {
    pub id: String,
    pub collection: String,
    pub name: String,
    pub keyword: String,
    pub content: String,
    pub auto_expand: bool,
}

pub fn list(conn: &Connection) -> Vec<Snippet> {
    let mut stmt = match conn
        .prepare("SELECT id, collection, name, keyword, content, auto_expand FROM snippets ORDER BY collection, name")
    {
        Ok(s) => s,
        Err(_) => return vec![],
    };
    let rows = stmt.query_map([], |row| {
        Ok(Snippet {
            id: row.get(0)?,
            collection: row.get(1)?,
            name: row.get(2)?,
            keyword: row.get(3)?,
            content: row.get(4)?,
            auto_expand: row.get::<_, i64>(5)? != 0,
        })
    });
    match rows {
        Ok(rows) => rows.flatten().collect(),
        Err(_) => vec![],
    }
}

pub fn save(conn: &Connection, snippet: &Snippet) -> anyhow::Result<()> {
    conn.execute(
        "INSERT INTO snippets (id, collection, name, keyword, content, auto_expand)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(id) DO UPDATE SET
           collection = ?2, name = ?3, keyword = ?4, content = ?5, auto_expand = ?6",
        rusqlite::params![
            snippet.id,
            snippet.collection,
            snippet.name,
            snippet.keyword,
            snippet.content,
            snippet.auto_expand as i64
        ],
    )?;
    refresh_expansion_cache(conn);
    Ok(())
}

pub fn delete(conn: &Connection, id: &str) {
    let _ = conn.execute("DELETE FROM snippets WHERE id = ?1", rusqlite::params![id]);
    refresh_expansion_cache(conn);
}

/// Expands snippet placeholders: {date}, {time}, {datetime}, {clipboard};
/// {cursor} is stripped (it only marks the caret position in Alfred).
pub fn expand_placeholders(content: &str) -> String {
    let now = chrono::Local::now();
    let clipboard_text = arboard::Clipboard::new()
        .ok()
        .and_then(|mut c| c.get_text().ok())
        .unwrap_or_default();
    content
        .replace("{date}", &now.format("%Y-%m-%d").to_string())
        .replace("{time}", &now.format("%H:%M").to_string())
        .replace("{datetime}", &now.format("%Y-%m-%d %H:%M:%S").to_string())
        .replace("{clipboard}", &clipboard_text)
        .replace("{cursor}", "")
}

// ---------------------------------------------------------------------------
// Auto-expansion (typing a snippet keyword anywhere replaces it with the
// content). Implemented with a low-level keyboard hook on Windows; on macOS
// snippets are pasted from the launcher instead.
// ---------------------------------------------------------------------------

use once_cell::sync::Lazy;
use std::sync::RwLock;

/// (keyword, content) pairs for snippets with auto-expansion enabled.
static EXPANSIONS: Lazy<RwLock<Vec<(String, String)>>> = Lazy::new(|| RwLock::new(vec![]));
static EXPANSION_ENABLED: Lazy<RwLock<bool>> = Lazy::new(|| RwLock::new(true));

pub fn refresh_expansion_cache(conn: &Connection) {
    let pairs: Vec<(String, String)> = list(conn)
        .into_iter()
        .filter(|s| s.auto_expand && !s.keyword.is_empty())
        .map(|s| (s.keyword, s.content))
        .collect();
    *EXPANSIONS.write().unwrap() = pairs;
}

pub fn set_expansion_enabled(enabled: bool) {
    *EXPANSION_ENABLED.write().unwrap() = enabled;
}

#[cfg(target_os = "windows")]
pub mod hook {
    use super::{EXPANSIONS, EXPANSION_ENABLED};
    use once_cell::sync::Lazy;
    use std::sync::Mutex;
    use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyboardState, ToUnicode, VK_BACK};
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, DispatchMessageW, GetMessageW, SetWindowsHookExW, TranslateMessage,
        KBDLLHOOKSTRUCT, MSG, WH_KEYBOARD_LL, WM_KEYDOWN, WM_SYSKEYDOWN,
    };

    static BUFFER: Lazy<Mutex<String>> = Lazy::new(|| Mutex::new(String::new()));
    const LLKHF_INJECTED_BIT: u32 = 0x10;

    unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if code >= 0 {
            let msg = wparam.0 as u32;
            if msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN {
                let info = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
                // Ignore keystrokes we synthesize ourselves.
                if info.flags.0 & LLKHF_INJECTED_BIT == 0 && *EXPANSION_ENABLED.read().unwrap() {
                    handle_key(info);
                }
            }
        }
        CallNextHookEx(None, code, wparam, lparam)
    }

    unsafe fn handle_key(info: &KBDLLHOOKSTRUCT) {
        let mut buffer = BUFFER.lock().unwrap();
        if info.vkCode == VK_BACK.0 as u32 {
            buffer.pop();
            return;
        }
        let mut key_state = [0u8; 256];
        if GetKeyboardState(&mut key_state).is_err() {
            return;
        }
        let mut chars = [0u16; 8];
        let n = ToUnicode(info.vkCode, info.scanCode, Some(&key_state), &mut chars, 0);
        if n <= 0 {
            // Non-character key (arrows, modifiers...) resets the buffer.
            buffer.clear();
            return;
        }
        for c in char::decode_utf16(chars[..n as usize].iter().copied()).flatten() {
            if c.is_control() && c != '\t' {
                buffer.clear();
                continue;
            }
            buffer.push(c);
        }
        if buffer.len() > 64 {
            let excess = buffer.len() - 64;
            buffer.drain(..excess);
        }

        let matched: Option<(String, String)> = {
            let expansions = EXPANSIONS.read().unwrap();
            expansions
                .iter()
                .find(|(kw, _)| buffer.ends_with(kw.as_str()))
                .cloned()
        };
        if let Some((keyword, content)) = matched {
            buffer.clear();
            drop(buffer);
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(30));
                let expanded = super::expand_placeholders(&content);
                let _ = crate::platform::send_backspaces(keyword.chars().count());
                std::thread::sleep(std::time::Duration::from_millis(30));
                let _ = crate::platform::type_text(&expanded);
            });
        }
    }

    /// Installs the low-level keyboard hook on a dedicated thread with a
    /// message pump (required for WH_KEYBOARD_LL callbacks to fire).
    pub fn install() {
        std::thread::spawn(|| unsafe {
            if SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), None, 0).is_err() {
                return;
            }
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        });
    }
}

#[cfg(not(target_os = "windows"))]
pub mod hook {
    /// No global auto-expansion on macOS (dev platform); snippets are pasted
    /// from the launcher instead.
    pub fn install() {}
}
