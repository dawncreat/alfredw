use crate::features::{clipboard, snippets};
use crate::platform::{self, SystemCommand};
use crate::router;
use crate::search;
use crate::settings::Settings;
use crate::state::AppState;
use crate::theme::{self, Theme};
use crate::types::{Action, ResultItem};
use crate::workflow::{self, schema::Workflow};
use serde::Serialize;
use tauri::{AppHandle, Manager, State};

type CmdResult<T> = Result<T, String>;

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

// ---------------------------------------------------------------------------
// Query & execution
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn query(state: State<AppState>, q: String) -> Vec<ResultItem> {
    router::query(&state, &q)
}

#[tauri::command]
pub fn file_actions(path: String) -> Vec<ResultItem> {
    router::file_actions(&path)
}

#[tauri::command]
pub fn execute(
    app: AppHandle,
    state: State<AppState>,
    action: Action,
    item_id: Option<String>,
    category: Option<String>,
) -> CmdResult<()> {
    if let (Some(id), Some(cat)) = (&item_id, &category) {
        let conn = state.db.lock().unwrap();
        search::record_usage(&conn, id, cat);
    }
    match action {
        Action::OpenApp { app_id } => {
            let entry = state
                .apps
                .find(&app_id)
                .ok_or_else(|| "app not found".to_string())?;
            platform::current().launch_app(&entry).map_err(err)?;
        }
        Action::OpenPath { path } => {
            tauri_plugin_opener::open_path(&path, None::<&str>).map_err(err)?;
        }
        Action::RevealPath { path } => {
            platform::current().reveal(&path).map_err(err)?;
        }
        Action::OpenUrl { url } => {
            tauri_plugin_opener::open_url(&url, None::<&str>).map_err(err)?;
        }
        Action::CopyText { text } => {
            clipboard::suppress_capture(2);
            let mut cb = arboard::Clipboard::new().map_err(err)?;
            cb.set_text(text).map_err(err)?;
        }
        Action::PasteText { text } => {
            paste_text_flow(&app, text)?;
        }
        Action::PasteClip { clip_id } => {
            {
                let conn = state.db.lock().unwrap();
                clipboard::restore_to_clipboard(&conn, clip_id).map_err(err)?;
            }
            hide_then_paste(&app);
        }
        Action::System { command } => match command.as_str() {
            "quit" => app.exit(0),
            "prefs" => crate::open_prefs_window(&app),
            "reload" => {
                rebuild_indexes(app.clone(), state);
            }
            other => {
                let cmd = SystemCommand::from_str(other)
                    .ok_or_else(|| format!("unknown system command: {other}"))?;
                platform::current().system(cmd).map_err(err)?;
            }
        },
        Action::Terminal { command } => {
            platform::current()
                .open_terminal(Some(&command))
                .map_err(err)?;
        }
        Action::Workflow { workflow_id, node_id, arg } => {
            let workflows = state.workflows.read().unwrap();
            let wf = workflows
                .iter()
                .find(|w| w.id == workflow_id)
                .ok_or_else(|| "workflow not found".to_string())?;
            crate::workflow::engine::run_from(&app, wf, &node_id, &arg, &state.data_dir)
                .map_err(err)?;
        }
        Action::Media { command } => {
            platform::media_key(&command).map_err(err)?;
        }
        Action::LargeType { text } => {
            crate::show_large_type(&app, &text);
        }
        Action::Browse { .. } | Action::ShowMode { .. } | Action::Nothing => {
            // Handled entirely by the frontend.
        }
    }
    Ok(())
}

fn paste_text_flow(app: &AppHandle, text: String) -> CmdResult<()> {
    clipboard::suppress_capture(3);
    let mut cb = arboard::Clipboard::new().map_err(err)?;
    cb.set_text(text).map_err(err)?;
    hide_then_paste(app);
    Ok(())
}

/// Hide the launcher so focus returns to the previous app, then synthesize
/// the paste keystroke.
fn hide_then_paste(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_millis(220));
        let _ = platform::send_paste_keystroke();
    });
}

#[tauri::command]
pub fn hide_window(app: AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
}

#[tauri::command]
pub fn open_preferences(app: AppHandle) {
    crate::open_prefs_window(&app);
}

// ---------------------------------------------------------------------------
// Settings
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn get_settings(state: State<AppState>) -> Settings {
    state.settings.read().unwrap().clone()
}

#[tauri::command]
pub fn set_settings(app: AppHandle, state: State<AppState>, settings: Settings) -> CmdResult<()> {
    let (scopes_changed, autostart_changed) = {
        let old = state.settings.read().unwrap();
        (
            old.search_scopes != settings.search_scopes
                || old.index_exclude != settings.index_exclude,
            old.launch_at_login != settings.launch_at_login,
        )
    };
    crate::settings::save(&state.data_dir, &settings).map_err(err)?;
    *state.settings.write().unwrap() = settings.clone();

    snippets::set_expansion_enabled(settings.snippet_expansion);
    crate::register_hotkeys(&app);
    if autostart_changed {
        crate::apply_autostart(&app, settings.launch_at_login);
    }
    if scopes_changed {
        let files = state.files.clone();
        let scopes = settings.search_scopes.clone();
        let exclude = settings.index_exclude.clone();
        std::thread::spawn(move || files.rebuild(&scopes, &exclude));
    }
    use tauri::Emitter;
    let _ = app.emit("settings-changed", &settings);
    Ok(())
}

// ---------------------------------------------------------------------------
// Themes
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn list_themes(state: State<AppState>) -> Vec<Theme> {
    theme::list(&state.data_dir)
}

#[tauri::command]
pub fn get_active_theme(state: State<AppState>) -> Theme {
    let id = state.settings.read().unwrap().theme.clone();
    theme::get(&state.data_dir, &id)
}

#[tauri::command]
pub fn save_theme(app: AppHandle, state: State<AppState>, theme_data: Theme) -> CmdResult<()> {
    theme::save(&state.data_dir, &theme_data).map_err(err)?;
    use tauri::Emitter;
    let _ = app.emit("theme-changed", ());
    Ok(())
}

#[tauri::command]
pub fn delete_theme(state: State<AppState>, theme_id: String) -> CmdResult<()> {
    theme::delete(&state.data_dir, &theme_id).map_err(err)
}

#[tauri::command]
pub fn theme_import(app: AppHandle, state: State<AppState>, path: String) -> CmdResult<Theme> {
    let text = std::fs::read_to_string(&path).map_err(err)?;
    let mut imported: Theme = serde_json::from_str(&text).map_err(err)?;
    imported.builtin = false;
    imported.id = format!("custom-{}", chrono::Utc::now().timestamp_millis());
    theme::save(&state.data_dir, &imported).map_err(err)?;
    use tauri::Emitter;
    let _ = app.emit("theme-changed", ());
    Ok(imported)
}

#[tauri::command]
pub fn theme_export(state: State<AppState>, theme_id: String, dest_path: String) -> CmdResult<()> {
    let theme_data = theme::get(&state.data_dir, &theme_id);
    let text = serde_json::to_string_pretty(&theme_data).map_err(err)?;
    std::fs::write(&dest_path, text).map_err(err)
}

// ---------------------------------------------------------------------------
// Clipboard history
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn clip_history(state: State<AppState>, filter: String) -> Vec<clipboard::ClipRow> {
    let conn = state.db.lock().unwrap();
    clipboard::history(&conn, &filter, 200)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipImage {
    pub rgba_base64: String,
    pub width: i64,
    pub height: i64,
}

#[tauri::command]
pub fn clip_image(state: State<AppState>, id: i64) -> Option<ClipImage> {
    let conn = state.db.lock().unwrap();
    clipboard::image_data(&conn, id).map(|(bytes, width, height)| ClipImage {
        rgba_base64: {
            use base64::Engine;
            base64::engine::general_purpose::STANDARD.encode(bytes)
        },
        width,
        height,
    })
}

#[tauri::command]
pub fn clip_delete(state: State<AppState>, id: i64) {
    let conn = state.db.lock().unwrap();
    clipboard::delete(&conn, id);
}

#[tauri::command]
pub fn clip_toggle_pin(state: State<AppState>, id: i64) {
    let conn = state.db.lock().unwrap();
    clipboard::toggle_pin(&conn, id);
}

#[tauri::command]
pub fn clip_clear(state: State<AppState>) {
    let conn = state.db.lock().unwrap();
    clipboard::clear(&conn);
}

// ---------------------------------------------------------------------------
// Snippets
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn snippets_list(state: State<AppState>) -> Vec<snippets::Snippet> {
    let conn = state.db.lock().unwrap();
    snippets::list(&conn)
}

#[tauri::command]
pub fn snippet_save(state: State<AppState>, snippet: snippets::Snippet) -> CmdResult<()> {
    let conn = state.db.lock().unwrap();
    snippets::save(&conn, &snippet).map_err(err)
}

#[tauri::command]
pub fn snippet_delete(state: State<AppState>, id: String) {
    let conn = state.db.lock().unwrap();
    snippets::delete(&conn, &id);
}

/// Paste a snippet by id with placeholders expanded (used by the snippet viewer).
#[tauri::command]
pub fn paste_snippet(app: AppHandle, state: State<AppState>, id: String) -> CmdResult<()> {
    let content = {
        let conn = state.db.lock().unwrap();
        snippets::list(&conn)
            .into_iter()
            .find(|s| s.id == id)
            .map(|s| s.content)
            .ok_or_else(|| "snippet not found".to_string())?
    };
    paste_text_flow(&app, snippets::expand_placeholders(&content))
}

// ---------------------------------------------------------------------------
// Workflows
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn workflows_list(state: State<AppState>) -> Vec<Workflow> {
    state.workflows.read().unwrap().clone()
}

#[tauri::command]
pub fn workflow_save(app: AppHandle, state: State<AppState>, wf: Workflow) -> CmdResult<()> {
    workflow::save(&state.data_dir, &wf).map_err(err)?;
    *state.workflows.write().unwrap() = workflow::load_all(&state.data_dir);
    crate::register_hotkeys(&app);
    Ok(())
}

#[tauri::command]
pub fn workflow_delete(app: AppHandle, state: State<AppState>, workflow_id: String) -> CmdResult<()> {
    workflow::delete(&state.data_dir, &workflow_id).map_err(err)?;
    *state.workflows.write().unwrap() = workflow::load_all(&state.data_dir);
    crate::register_hotkeys(&app);
    Ok(())
}

#[tauri::command]
pub fn workflow_import(app: AppHandle, state: State<AppState>, bundle_path: String) -> CmdResult<Workflow> {
    let wf = workflow::import(&state.data_dir, std::path::Path::new(&bundle_path)).map_err(err)?;
    *state.workflows.write().unwrap() = workflow::load_all(&state.data_dir);
    crate::register_hotkeys(&app);
    Ok(wf)
}

#[tauri::command]
pub fn workflow_export(state: State<AppState>, workflow_id: String, dest_path: String) -> CmdResult<()> {
    workflow::export(&state.data_dir, &workflow_id, std::path::Path::new(&dest_path)).map_err(err)
}

#[tauri::command]
pub fn workflow_run(
    app: AppHandle,
    state: State<AppState>,
    workflow_id: String,
    node_id: String,
    arg: String,
) -> CmdResult<()> {
    let workflows = state.workflows.read().unwrap();
    let wf = workflows
        .iter()
        .find(|w| w.id == workflow_id)
        .ok_or_else(|| "workflow not found".to_string())?;
    workflow::engine::run_from(&app, wf, &node_id, &arg, &state.data_dir).map_err(err)
}

// ---------------------------------------------------------------------------
// Index management & stats
// ---------------------------------------------------------------------------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexStatus {
    pub apps: usize,
    pub files: usize,
    pub building: bool,
}

#[tauri::command]
pub fn index_status(state: State<AppState>) -> IndexStatus {
    IndexStatus {
        apps: state.apps.len(),
        files: state.files.len(),
        building: state.files.is_building(),
    }
}

#[tauri::command]
pub fn rebuild_indexes(app: AppHandle, state: State<AppState>) {
    let _ = app; // reserved for progress events
    state.apps.rebuild();
    let files = state.files.clone();
    let (scopes, exclude) = {
        let s = state.settings.read().unwrap();
        (s.search_scopes.clone(), s.index_exclude.clone())
    };
    std::thread::spawn(move || files.rebuild(&scopes, &exclude));
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageStats {
    pub total: i64,
    pub by_category: Vec<(String, i64)>,
    pub by_day: Vec<(String, i64)>,
    pub top_items: Vec<(String, i64)>,
}

#[tauri::command]
pub fn usage_stats(state: State<AppState>) -> UsageStats {
    let conn = state.db.lock().unwrap();
    let total = conn
        .query_row("SELECT COUNT(*) FROM executions", [], |r| r.get(0))
        .unwrap_or(0);

    let collect_pairs = |sql: &str| -> Vec<(String, i64)> {
        conn.prepare(sql)
            .ok()
            .and_then(|mut stmt| {
                stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
                    .ok()
                    .map(|rows| rows.flatten().collect())
            })
            .unwrap_or_default()
    };

    UsageStats {
        total,
        by_category: collect_pairs(
            "SELECT category, COUNT(*) FROM executions GROUP BY category ORDER BY COUNT(*) DESC",
        ),
        by_day: collect_pairs(
            "SELECT date(ts, 'unixepoch', 'localtime') AS day, COUNT(*) FROM executions
             WHERE ts > unixepoch() - 14 * 86400 GROUP BY day ORDER BY day",
        ),
        top_items: collect_pairs(
            "SELECT item_id, count FROM usage ORDER BY count DESC LIMIT 15",
        ),
    }
}
