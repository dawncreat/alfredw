use crate::settings::Settings;
use arboard::Clipboard;
use rusqlite::Connection;
use serde::Serialize;
use std::path::PathBuf;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Duration;

/// While pasting from history we rewrite the system clipboard; suppress the
/// monitor until this timestamp so it doesn't re-record the entry.
static IGNORE_UNTIL: AtomicI64 = AtomicI64::new(0);

pub fn suppress_capture(seconds: i64) {
    IGNORE_UNTIL.store(chrono::Utc::now().timestamp() + seconds, Ordering::SeqCst);
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipRow {
    pub id: i64,
    pub kind: String,
    pub preview: String,
    pub text: Option<String>,
    pub created: i64,
    pub pinned: bool,
    pub width: Option<i64>,
    pub height: Option<i64>,
}

/// Background polling monitor. Polling keeps behaviour identical on the
/// Windows target and the macOS dev machine.
pub fn start_monitor(data_dir: PathBuf, settings: Arc<RwLock<Settings>>) {
    std::thread::spawn(move || {
        let Ok(conn) = crate::db::open(&data_dir) else { return };
        let Ok(mut clipboard) = Clipboard::new() else { return };
        let mut last_text: Option<String> = None;
        let mut last_image_sig: Option<u64> = None;
        let mut cleanup_counter = 0u32;
        loop {
            std::thread::sleep(Duration::from_millis(800));
            let (enabled, retention_days) = {
                let s = settings.read().unwrap();
                (s.clipboard_enabled, s.clipboard_retention_days)
            };
            if !enabled {
                continue;
            }
            if chrono::Utc::now().timestamp() < IGNORE_UNTIL.load(Ordering::SeqCst) {
                continue;
            }

            if let Ok(text) = clipboard.get_text() {
                if !text.trim().is_empty() && last_text.as_deref() != Some(text.as_str()) {
                    // First poll after launch only primes the baseline.
                    let is_first = last_text.is_none() && last_image_sig.is_none();
                    last_text = Some(text.clone());
                    if !is_first {
                        let kind = if looks_like_file_path(&text) { "file" } else { "text" };
                        let now = chrono::Utc::now().timestamp();
                        let _ = conn.execute(
                            "INSERT INTO clips (kind, text, created) VALUES (?1, ?2, ?3)",
                            rusqlite::params![kind, text, now],
                        );
                    }
                }
            } else if let Ok(image) = clipboard.get_image() {
                let sig = signature(&image.bytes);
                if last_image_sig != Some(sig) {
                    let is_first = last_text.is_none() && last_image_sig.is_none();
                    last_image_sig = Some(sig);
                    if !is_first {
                        let now = chrono::Utc::now().timestamp();
                        let _ = conn.execute(
                            "INSERT INTO clips (kind, image, width, height, created) VALUES ('image', ?1, ?2, ?3, ?4)",
                            rusqlite::params![
                                image.bytes.as_ref(),
                                image.width as i64,
                                image.height as i64,
                                now
                            ],
                        );
                    }
                }
            }

            cleanup_counter += 1;
            if cleanup_counter % 450 == 1 {
                // roughly every 6 minutes
                let cutoff =
                    chrono::Utc::now().timestamp() - retention_days as i64 * 86_400;
                let _ = conn.execute(
                    "DELETE FROM clips WHERE created < ?1 AND pinned = 0",
                    rusqlite::params![cutoff],
                );
            }
        }
    });
}

fn looks_like_file_path(text: &str) -> bool {
    let t = text.trim();
    if t.contains('\n') || t.len() > 500 {
        return false;
    }
    std::path::Path::new(t).exists()
}

fn signature(bytes: &[u8]) -> u64 {
    // FNV-1a over a sparse sample: cheap change detection, not cryptographic.
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let step = (bytes.len() / 4096).max(1);
    for &b in bytes.iter().step_by(step) {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x1000_0000_01b3);
    }
    hash ^= bytes.len() as u64;
    hash
}

pub fn history(conn: &Connection, filter: &str, limit: usize) -> Vec<ClipRow> {
    let sql = "SELECT id, kind, text, created, pinned, width, height FROM clips
               WHERE (?1 = '' OR (text IS NOT NULL AND lower(text) LIKE '%' || lower(?1) || '%'))
               ORDER BY pinned DESC, created DESC LIMIT ?2";
    let mut stmt = match conn.prepare(sql) {
        Ok(s) => s,
        Err(_) => return vec![],
    };
    let rows = stmt.query_map(rusqlite::params![filter, limit as i64], |row| {
        let text: Option<String> = row.get(2)?;
        let kind: String = row.get(1)?;
        let width: Option<i64> = row.get(5)?;
        let height: Option<i64> = row.get(6)?;
        let preview = match (&kind[..], &text) {
            ("image", _) => format!(
                "Image {}×{}",
                width.unwrap_or(0),
                height.unwrap_or(0)
            ),
            (_, Some(t)) => {
                let mut p: String = t.trim().chars().take(200).collect();
                if t.trim().chars().count() > 200 {
                    p.push('…');
                }
                p
            }
            _ => String::new(),
        };
        Ok(ClipRow {
            id: row.get(0)?,
            kind,
            preview,
            text,
            created: row.get(3)?,
            pinned: row.get::<_, i64>(4)? != 0,
            width,
            height,
        })
    });
    match rows {
        Ok(rows) => rows.flatten().collect(),
        Err(_) => vec![],
    }
}

/// Raw RGBA image bytes plus dimensions for a clip, for frontend preview.
pub fn image_data(conn: &Connection, id: i64) -> Option<(Vec<u8>, i64, i64)> {
    conn.query_row(
        "SELECT image, width, height FROM clips WHERE id = ?1 AND kind = 'image'",
        rusqlite::params![id],
        |row| {
            Ok((
                row.get::<_, Vec<u8>>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i64>(2)?,
            ))
        },
    )
    .ok()
}

/// Restores a history entry to the system clipboard. Returns the text (if
/// any) so callers can decide how to paste.
pub fn restore_to_clipboard(conn: &Connection, id: i64) -> anyhow::Result<Option<String>> {
    let (kind, text): (String, Option<String>) = conn.query_row(
        "SELECT kind, text FROM clips WHERE id = ?1",
        rusqlite::params![id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    suppress_capture(3);
    let mut clipboard = Clipboard::new().map_err(|e| anyhow::anyhow!("{e}"))?;
    if kind == "image" {
        if let Some((bytes, width, height)) = image_data(conn, id) {
            clipboard
                .set_image(arboard::ImageData {
                    width: width as usize,
                    height: height as usize,
                    bytes: bytes.into(),
                })
                .map_err(|e| anyhow::anyhow!("{e}"))?;
        }
        Ok(None)
    } else {
        let text = text.unwrap_or_default();
        clipboard
            .set_text(text.clone())
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        Ok(Some(text))
    }
}

pub fn delete(conn: &Connection, id: i64) {
    let _ = conn.execute("DELETE FROM clips WHERE id = ?1", rusqlite::params![id]);
}

pub fn toggle_pin(conn: &Connection, id: i64) {
    let _ = conn.execute(
        "UPDATE clips SET pinned = 1 - pinned WHERE id = ?1",
        rusqlite::params![id],
    );
}

pub fn clear(conn: &Connection) {
    let _ = conn.execute("DELETE FROM clips WHERE pinned = 0", []);
}
