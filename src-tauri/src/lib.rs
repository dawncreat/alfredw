mod commands;
mod db;
mod features;
mod indexer;
mod platform;
mod router;
mod search;
mod settings;
mod state;
mod theme;
mod types;
mod workflow;

use once_cell::sync::Lazy;
use state::AppState;
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::RwLock;
use tauri::{Emitter, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

/// Registered shortcut -> action string:
/// "toggle" | "mode:clipboard" | "mode:snippets" | "workflow:<wf_id>:<node_id>"
static HOTKEY_ACTIONS: Lazy<RwLock<HashMap<Shortcut, String>>> =
    Lazy::new(|| RwLock::new(HashMap::new()));

pub fn toggle_main_window(app: &tauri::AppHandle) {
    let Some(window) = app.get_webview_window("main") else { return };
    if window.is_visible().unwrap_or(false) {
        let _ = window.hide();
    } else {
        let _ = app.emit("window-shown", ());
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn show_main_with_mode(app: &tauri::AppHandle, mode: &str) {
    let Some(window) = app.get_webview_window("main") else { return };
    let _ = app.emit("set-mode", mode);
    let _ = window.show();
    let _ = window.set_focus();
}

pub fn show_large_type(app: &tauri::AppHandle, text: &str) {
    let Some(window) = app.get_webview_window("main") else { return };
    let _ = app.emit("large-type", text);
    let _ = window.show();
    let _ = window.set_focus();
}

pub fn open_prefs_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("prefs") {
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }
    let _ = tauri::WebviewWindowBuilder::new(
        app,
        "prefs",
        tauri::WebviewUrl::App("index.html#/prefs".into()),
    )
    .title("AlfredW Preferences")
    .inner_size(1080.0, 740.0)
    .min_inner_size(860.0, 560.0)
    .center()
    .build();
}

/// (Re-)registers every global hotkey: main toggle, clipboard viewer,
/// custom hotkeys, and workflow hotkey triggers.
pub fn register_hotkeys(app: &tauri::AppHandle) {
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();

    let mut wanted: Vec<(String, String)> = vec![];
    {
        let state = app.state::<AppState>();
        let settings = state.settings.read().unwrap();
        if !settings.hotkey.is_empty() {
            wanted.push((settings.hotkey.clone(), "toggle".into()));
        }
        if !settings.clipboard_hotkey.is_empty() {
            wanted.push((settings.clipboard_hotkey.clone(), "mode:clipboard".into()));
        }
        for custom in &settings.custom_hotkeys {
            if !custom.hotkey.is_empty() && !custom.action.is_empty() {
                wanted.push((custom.hotkey.clone(), custom.action.clone()));
            }
        }
        let workflows = state.workflows.read().unwrap();
        for wf in workflows.iter().filter(|w| w.enabled) {
            for node in wf.nodes.iter().filter(|n| n.kind == "trigger.hotkey") {
                let hotkey = node.cfg("hotkey");
                if !hotkey.is_empty() {
                    wanted.push((hotkey, format!("workflow:{}:{}", wf.id, node.id)));
                }
            }
        }
    }

    let mut map = HOTKEY_ACTIONS.write().unwrap();
    map.clear();
    for (hotkey, action) in wanted {
        let is_toggle = action == "toggle";
        let mut registered = false;
        if let Ok(shortcut) = Shortcut::from_str(&hotkey) {
            if gs.register(shortcut).is_ok() {
                map.insert(shortcut, action.clone());
                registered = true;
            }
        }
        // The summon hotkey must always work; if another app owns it
        // (e.g. Alfred on macOS, PowerToys Run on Windows), fall back.
        if is_toggle && !registered {
            for fallback in ["Alt+Shift+Space", "Control+Alt+Space", "Alt+Shift+A"] {
                if let Ok(shortcut) = Shortcut::from_str(fallback) {
                    if gs.register(shortcut).is_ok() {
                        map.insert(shortcut, action.clone());
                        let state = app.state::<AppState>();
                        state.settings.write().unwrap().hotkey = fallback.to_string();
                        let _ = settings::save(
                            &state.data_dir,
                            &state.settings.read().unwrap().clone(),
                        );
                        break;
                    }
                }
            }
        }
    }
}

fn dispatch_hotkey(app: &tauri::AppHandle, action: &str) {
    if action == "toggle" {
        toggle_main_window(app);
    } else if let Some(mode) = action.strip_prefix("mode:") {
        show_main_with_mode(app, mode);
    } else if let Some(rest) = action.strip_prefix("workflow:") {
        if let Some((wf_id, node_id)) = rest.split_once(':') {
            let state = app.state::<AppState>();
            let workflows = state.workflows.read().unwrap();
            if let Some(wf) = workflows.iter().find(|w| w.id == wf_id) {
                let _ = workflow::engine::run_from(app, wf, node_id, "", &state.data_dir);
            }
        }
    }
}

pub fn apply_autostart(app: &tauri::AppHandle, enabled: bool) {
    use tauri_plugin_autostart::ManagerExt;
    let autolaunch = app.autolaunch();
    if enabled {
        let _ = autolaunch.enable();
    } else {
        let _ = autolaunch.disable();
    }
}

fn setup_tray(app: &tauri::AppHandle) -> tauri::Result<()> {
    use tauri::menu::{Menu, MenuItem};
    use tauri::tray::TrayIconBuilder;

    let show = MenuItem::with_id(app, "show", "Show AlfredW", true, None::<&str>)?;
    let prefs = MenuItem::with_id(app, "prefs", "Preferences...", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit AlfredW", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &prefs, &quit])?;

    let mut builder = TrayIconBuilder::with_id("alfredw-tray")
        .menu(&menu)
        .show_menu_on_left_click(true)
        .tooltip("AlfredW")
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => toggle_main_window(app),
            "prefs" => open_prefs_window(app),
            "quit" => app.exit(0),
            _ => {}
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            toggle_main_window(app);
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() != ShortcutState::Pressed {
                        return;
                    }
                    let action = HOTKEY_ACTIONS.read().unwrap().get(shortcut).cloned();
                    if let Some(action) = action {
                        dispatch_hotkey(app, &action);
                    }
                })
                .build(),
        )
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let data_dir = app
                .path()
                .app_data_dir()
                .expect("cannot resolve app data dir");
            let state = AppState::new(data_dir.clone())?;

            // Prime caches that background threads need.
            {
                let conn = state.db.lock().unwrap();
                features::snippets::refresh_expansion_cache(&conn);
            }
            features::snippets::set_expansion_enabled(
                state.settings.read().unwrap().snippet_expansion,
            );
            features::clipboard::start_monitor(data_dir, state.settings.clone());
            features::snippets::hook::install();

            let launch_at_login = state.settings.read().unwrap().launch_at_login;
            app.manage(state);

            // Build indexes in the background so startup stays instant.
            {
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    let state = handle.state::<AppState>();
                    state.apps.rebuild();
                    let (scopes, exclude) = {
                        let s = state.settings.read().unwrap();
                        (s.search_scopes.clone(), s.index_exclude.clone())
                    };
                    state.files.rebuild(&scopes, &exclude);
                    let _ = handle.emit("index-ready", ());
                });
            }

            register_hotkeys(app.handle());
            apply_autostart(app.handle(), launch_at_login);
            setup_tray(app.handle())?;

            // Hide the launcher when it loses focus, like Alfred.
            if let Some(window) = app.get_webview_window("main") {
                let win = window.clone();
                window.on_window_event(move |event| {
                    if let tauri::WindowEvent::Focused(false) = event {
                        let _ = win.hide();
                    }
                });
                // Show the search bar on a manual launch so starting the app
                // gives immediate feedback; afterwards the global hotkey
                // summons it.
                let _ = window.show();
                let _ = window.set_focus();
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::query,
            commands::file_actions,
            commands::execute,
            commands::hide_window,
            commands::open_preferences,
            commands::get_settings,
            commands::set_settings,
            commands::list_themes,
            commands::get_active_theme,
            commands::save_theme,
            commands::delete_theme,
            commands::theme_import,
            commands::theme_export,
            commands::clip_history,
            commands::clip_image,
            commands::clip_delete,
            commands::clip_toggle_pin,
            commands::clip_clear,
            commands::snippets_list,
            commands::snippet_save,
            commands::snippet_delete,
            commands::paste_snippet,
            commands::workflows_list,
            commands::workflow_save,
            commands::workflow_delete,
            commands::workflow_import,
            commands::workflow_export,
            commands::workflow_run,
            commands::index_status,
            commands::rebuild_indexes,
            commands::usage_stats,
        ])
        .run(tauri::generate_context!())
        .expect("error while running AlfredW");
}
