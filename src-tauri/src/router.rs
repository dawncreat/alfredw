use crate::features::{calculator, snippets, system, websearch};
use crate::search;
use crate::state::AppState;
use crate::types::{Action, Icon, ResultItem};
use crate::workflow::engine;
use std::path::Path;

/// Routes a launcher query to every provider and returns ranked results.
pub fn query(state: &AppState, raw: &str) -> Vec<ResultItem> {
    let q = raw.trim_start();
    if q.trim().is_empty() {
        return default_results(state);
    }
    let settings = state.settings.read().unwrap().clone();
    let mut items: Vec<ResultItem> = vec![];

    // --- Terminal prefix -----------------------------------------------
    if let Some(cmd) = q.strip_prefix('>') {
        if settings.terminal_prefix_enabled {
            let cmd = cmd.trim();
            if !cmd.is_empty() {
                return vec![ResultItem {
                    id: format!("term:{cmd}"),
                    title: cmd.to_string(),
                    subtitle: "Run in terminal".into(),
                    icon: Icon::builtin("terminal"),
                    category: "terminal".into(),
                    action: Action::Terminal { command: cmd.to_string() },
                    score: 1000,
                    autocomplete: None,
                }];
            }
        }
    }

    // --- Filesystem navigation mode ------------------------------------
    if q.starts_with('/') || q.starts_with('~') || is_drive_path(q) {
        return browse(q);
    }

    // --- Calculator -----------------------------------------------------
    if let Some(value) = calculator::eval(q) {
        let formatted = calculator::format_result(value);
        items.push(ResultItem {
            id: format!("calc:{q}"),
            title: formatted.clone(),
            subtitle: "Copy result to clipboard".into(),
            icon: Icon::builtin("calc"),
            category: "calc".into(),
            action: Action::CopyText { text: formatted },
            score: 990,
            autocomplete: None,
        });
        if q.starts_with('=') {
            // Advanced mode is explicit; nothing else competes.
            return items;
        }
    }

    let frecency = {
        let conn = state.db.lock().unwrap();
        search::load_frecency(&conn)
    };

    // --- File keywords: open / find / in --------------------------------
    let ql = q.to_lowercase();
    if let Some(term) = ql.strip_prefix("open ").map(str::trim) {
        if !term.is_empty() {
            items.extend(file_items(state, term, false, "open"));
        }
    } else if let Some(term) = ql.strip_prefix("find ").map(str::trim) {
        if !term.is_empty() {
            for mut item in file_items(state, term, false, "find") {
                if let Action::OpenPath { path } = item.action.clone() {
                    item.action = Action::RevealPath { path };
                    item.subtitle = format!("Reveal: {}", item.subtitle);
                }
                items.push(item);
            }
        }
    } else if let Some(term) = ql.strip_prefix("in ").map(str::trim) {
        if !term.is_empty() {
            let hits = state.files.content_search(term, 20);
            for (i, entry) in hits.into_iter().enumerate() {
                items.push(ResultItem {
                    id: format!("file:{}", entry.path),
                    title: entry.name.clone(),
                    subtitle: entry.path.clone(),
                    icon: Icon::builtin("doc"),
                    category: "file".into(),
                    action: Action::OpenPath { path: entry.path },
                    score: 800 - i as i64,
                    autocomplete: None,
                });
            }
        }
    }

    // --- Built-in mode keywords -----------------------------------------
    for (keyword, mode, title, icon) in [
        ("clipboard", "clipboard", "Clipboard History", "clipboard"),
        ("clip", "clipboard", "Clipboard History", "clipboard"),
        ("snip", "snippets", "Snippets", "snippet"),
        ("snippets", "snippets", "Snippets", "snippet"),
    ] {
        if let Some(score) = search::fuzzy(keyword, q) {
            items.push(ResultItem {
                id: format!("mode:{mode}"),
                title: title.into(),
                subtitle: "Open viewer".into(),
                icon: Icon::builtin(icon),
                category: "system".into(),
                action: Action::ShowMode { mode: mode.into() },
                score: score - 30,
                autocomplete: None,
            });
        }
    }
    items.dedup_by(|a, b| a.id == b.id);

    // --- Apps ------------------------------------------------------------
    for app in state.apps.all() {
        if let Some(score) = search::fuzzy(&app.name, q) {
            let boost = frecency.get(&app.id).copied().unwrap_or(0);
            items.push(ResultItem {
                id: app.id.clone(),
                title: app.name.clone(),
                subtitle: if app.kind == "uwp" { "Application (Store)".into() } else { app.path.clone() },
                icon: Icon::builtin("app"),
                category: "app".into(),
                action: Action::OpenApp { app_id: app.id.clone() },
                score: score + 300 + boost,
                autocomplete: Some(app.name.clone()),
            });
        }
    }

    // --- System commands / preferences / quit ----------------------------
    items.extend(system::matches(q));
    for (kw, title, action) in [
        ("preferences", "AlfredW Preferences", Action::System { command: "prefs".into() }),
        ("settings", "AlfredW Preferences", Action::System { command: "prefs".into() }),
        ("quit alfredw", "Quit AlfredW", Action::System { command: "quit".into() }),
        ("reload", "Reload AlfredW Indexes", Action::System { command: "reload".into() }),
    ] {
        if let Some(score) = search::fuzzy(kw, q) {
            items.push(ResultItem {
                id: format!("alfredw:{kw}"),
                title: title.into(),
                subtitle: "AlfredW".into(),
                icon: Icon::builtin("gear"),
                category: "system".into(),
                action,
                score: score - 25,
                autocomplete: None,
            });
        }
    }

    // --- Workflows --------------------------------------------------------
    {
        let workflows = state.workflows.read().unwrap();
        items.extend(engine::query_matches(&workflows, q, &state.data_dir));
    }

    // --- Web search keywords ----------------------------------------------
    items.extend(websearch::keyword_matches(&settings.web_searches, q));

    // --- URL detection ------------------------------------------------------
    if let Some(url) = websearch::as_url(q) {
        items.push(ResultItem {
            id: format!("url:{url}"),
            title: format!("Open {url}"),
            subtitle: "Open URL in browser".into(),
            icon: Icon::builtin("web"),
            category: "web".into(),
            action: Action::OpenUrl { url },
            score: 870,
            autocomplete: None,
        });
    }

    // --- Snippets by keyword/name -----------------------------------------
    {
        let conn = state.db.lock().unwrap();
        for snippet in snippets::list(&conn) {
            let best = search::fuzzy(&snippet.keyword, q)
                .into_iter()
                .chain(search::fuzzy(&snippet.name, q))
                .max();
            if let Some(score) = best {
                items.push(ResultItem {
                    id: format!("snippet:{}", snippet.id),
                    title: snippet.name.clone(),
                    subtitle: snippet.content.chars().take(80).collect(),
                    icon: Icon::builtin("snippet"),
                    category: "snippet".into(),
                    action: Action::PasteText {
                        text: snippets::expand_placeholders(&snippet.content),
                    },
                    score: score - 40,
                    autocomplete: None,
                });
            }
        }
    }

    // --- Bookmarks -----------------------------------------------------------
    if settings.bookmarks_enabled {
        let explicit = ql.strip_prefix("bm ").map(str::trim);
        let term = explicit.unwrap_or(q);
        if !term.is_empty() {
            let mut hits: Vec<ResultItem> = state
                .bookmarks
                .get()
                .into_iter()
                .filter_map(|b| {
                    search::fuzzy(&b.title, term).map(|score| ResultItem {
                        id: format!("bm:{}", b.url),
                        title: b.title.clone(),
                        subtitle: format!("{} — {}", b.browser, b.url),
                        icon: Icon::builtin("bookmark"),
                        category: "bookmark".into(),
                        action: Action::OpenUrl { url: b.url.clone() },
                        score: if explicit.is_some() { score + 400 } else { score - 60 },
                        autocomplete: None,
                    })
                })
                .collect();
            hits.sort_by(|a, b| b.score.cmp(&a.score));
            hits.truncate(6);
            items.extend(hits);
        }
    }

    // --- Contacts -------------------------------------------------------------
    if settings.contacts_enabled {
        for contact in state.contacts() {
            if let Some(score) = search::fuzzy(&contact.name, q) {
                let email = contact.emails.first().cloned();
                let phone = contact.phones.first().cloned();
                let subtitle = match (&email, &phone) {
                    (Some(e), Some(p)) => format!("{e} · {p}"),
                    (Some(e), None) => e.clone(),
                    (None, Some(p)) => p.clone(),
                    _ => String::new(),
                };
                let copy = email.or(phone).unwrap_or_default();
                items.push(ResultItem {
                    id: format!("contact:{}", contact.name),
                    title: contact.name.clone(),
                    subtitle: format!("{subtitle} — ⏎ copies"),
                    icon: Icon::builtin("contact"),
                    category: "contact".into(),
                    action: Action::CopyText { text: copy },
                    score: score - 50,
                    autocomplete: None,
                });
            }
        }
    }

    // --- Music mini-player ------------------------------------------------------
    if settings.music_enabled {
        for (kw, title, cmd, icon) in [
            ("play", "Play / Pause", "playpause", "music"),
            ("pause", "Play / Pause", "playpause", "music"),
            ("next track", "Next Track", "next", "music"),
            ("next", "Next Track", "next", "music"),
            ("previous", "Previous Track", "prev", "music"),
            ("music", "Play / Pause", "playpause", "music"),
        ] {
            if let Some(score) = search::fuzzy(kw, q) {
                let id = format!("media:{cmd}");
                if !items.iter().any(|i| i.id == id) {
                    items.push(ResultItem {
                        id,
                        title: title.into(),
                        subtitle: "Media control".into(),
                        icon: Icon::builtin(icon),
                        category: "music".into(),
                        action: Action::Media { command: cmd.into() },
                        score: score - 45,
                        autocomplete: None,
                    });
                }
            }
        }
    }

    // --- Default-results files (lower weight, only for queries >= 3 chars) ------
    if q.len() >= 3 && !ql.starts_with("open ") && !ql.starts_with("find ") {
        let mut file_hits = file_items(state, q, false, "default");
        for item in &mut file_hits {
            item.score -= 250;
        }
        file_hits.truncate(6);
        items.extend(file_hits);
    }

    // --- Fallback web searches ----------------------------------------------------
    if items.iter().all(|i| i.score < 60) {
        items.extend(websearch::fallbacks(&settings.web_searches, q.trim()));
    }

    items.sort_by(|a, b| b.score.cmp(&a.score));
    items.truncate(settings.max_results);
    items
}

/// Windows-style absolute path like "C:\" or "d:/Users".
fn is_drive_path(q: &str) -> bool {
    let bytes = q.as_bytes();
    bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes[2] == b'\\' || bytes[2] == b'/')
}

fn default_results(state: &AppState) -> Vec<ResultItem> {
    // Empty query: most-used apps, Alfred's "knowledge" style.
    let frecency = {
        let conn = state.db.lock().unwrap();
        search::load_frecency(&conn)
    };
    let mut apps: Vec<ResultItem> = state
        .apps
        .all()
        .into_iter()
        .filter_map(|app| {
            let boost = *frecency.get(&app.id)?;
            Some(ResultItem {
                id: app.id.clone(),
                title: app.name.clone(),
                subtitle: "Recently used".into(),
                icon: Icon::builtin("app"),
                category: "app".into(),
                action: Action::OpenApp { app_id: app.id },
                score: boost,
                autocomplete: None,
            })
        })
        .collect();
    apps.sort_by(|a, b| b.score.cmp(&a.score));
    apps.truncate(6);
    apps
}

fn file_items(state: &AppState, term: &str, only_dirs: bool, prefix: &str) -> Vec<ResultItem> {
    state
        .files
        .search(term, only_dirs, 20)
        .into_iter()
        .map(|(entry, score)| ResultItem {
            id: format!("file:{}", entry.path),
            title: entry.name.clone(),
            subtitle: entry.path.clone(),
            icon: Icon::builtin(if entry.is_dir { "folder" } else { "doc" }),
            category: if entry.is_dir { "folder".into() } else { "file".into() },
            action: if entry.is_dir && prefix == "default" {
                Action::Browse { path: entry.path.clone() }
            } else {
                Action::OpenPath { path: entry.path.clone() }
            },
            score: score + 100,
            autocomplete: Some(entry.path.clone()),
        })
        .collect()
}

/// Filesystem navigation mode: "/Users/me/Doc" lists ~/Doc* entries.
pub fn browse(raw: &str) -> Vec<ResultItem> {
    let expanded = if raw == "~" || raw.starts_with("~/") {
        match dirs::home_dir() {
            Some(home) => format!("{}{}", home.to_string_lossy(), &raw[1..]),
            None => raw.to_string(),
        }
    } else {
        raw.to_string()
    };

    let path = Path::new(&expanded);
    let (dir, filter) = if expanded.ends_with('/') || expanded.ends_with('\\') {
        (path.to_path_buf(), String::new())
    } else {
        (
            path.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| path.to_path_buf()),
            path.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default(),
        )
    };

    let Ok(entries) = std::fs::read_dir(&dir) else { return vec![] };
    let mut items: Vec<ResultItem> = entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') {
                return None;
            }
            let score = if filter.is_empty() {
                Some(1)
            } else {
                search::fuzzy(&name, &filter)
            }?;
            let entry_path = entry.path().to_string_lossy().to_string();
            let is_dir = entry.path().is_dir();
            Some(ResultItem {
                id: format!("file:{entry_path}"),
                title: name,
                subtitle: if is_dir {
                    "⏎ browse · ⇥ complete · → actions".into()
                } else {
                    entry_path.clone()
                },
                icon: Icon::builtin(if is_dir { "folder" } else { "doc" }),
                category: if is_dir { "folder".into() } else { "file".into() },
                action: if is_dir {
                    Action::Browse { path: entry_path.clone() }
                } else {
                    Action::OpenPath { path: entry_path.clone() }
                },
                score,
                autocomplete: Some(if is_dir { format!("{entry_path}/") } else { entry_path }),
            })
        })
        .collect();
    items.sort_by(|a, b| {
        let dir_order = (b.category == "folder").cmp(&(a.category == "folder"));
        dir_order.then(b.score.cmp(&a.score)).then(a.title.cmp(&b.title))
    });
    items.truncate(40);
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_state() -> AppState {
        let dir = std::env::temp_dir().join(format!("alfredw-test-{}", uuid::Uuid::new_v4()));
        AppState::new(dir).expect("state")
    }

    #[test]
    fn routes_math_to_calculator() {
        let state = test_state();
        let results = query(&state, "2+2*10");
        assert_eq!(results[0].category, "calc");
        assert_eq!(results[0].title, "22");
    }

    #[test]
    fn advanced_calculator_is_exclusive() {
        let state = test_state();
        let results = query(&state, "=sqrt(81)");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].title, "9");
    }

    #[test]
    fn routes_terminal_prefix() {
        let state = test_state();
        let results = query(&state, "> echo hi");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].category, "terminal");
        assert!(matches!(&results[0].action, Action::Terminal { command } if command == "echo hi"));
    }

    #[test]
    fn routes_web_keyword() {
        let state = test_state();
        let results = query(&state, "yt lofi beats");
        let web = results.iter().find(|r| r.category == "web").expect("web result");
        assert!(matches!(&web.action, Action::OpenUrl { url }
            if url == "https://www.youtube.com/results?search_query=lofi%20beats"));
    }

    #[test]
    fn unmatched_query_falls_back_to_web() {
        let state = test_state();
        let results = query(&state, "zzqqxyzzy unfindable");
        assert!(!results.is_empty());
        assert!(results.iter().all(|r| r.category == "web"));
    }

    #[test]
    fn routes_system_command() {
        let state = test_state();
        let results = query(&state, "lock");
        let sys = results
            .iter()
            .find(|r| r.id == "system:lock")
            .expect("lock command");
        assert!(matches!(&sys.action, Action::System { command } if command == "lock"));
    }

    #[test]
    fn browse_lists_directory() {
        let dir = std::env::temp_dir().join(format!("alfredw-browse-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(dir.join("subfolder")).unwrap();
        std::fs::write(dir.join("hello.txt"), "hi").unwrap();
        let results = browse(&format!("{}/", dir.to_string_lossy()));
        assert_eq!(results.len(), 2);
        // Folders sort first.
        assert_eq!(results[0].title, "subfolder");
        assert_eq!(results[1].title, "hello.txt");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn detects_windows_drive_paths() {
        assert!(is_drive_path("C:\\Users"));
        assert!(is_drive_path("d:/data"));
        assert!(!is_drive_path("g rust"));
    }

    #[test]
    fn file_actions_include_universal_set() {
        let actions = file_actions("/tmp");
        let titles: Vec<&str> = actions.iter().map(|a| a.title.as_str()).collect();
        assert!(titles.contains(&"Open"));
        assert!(titles.contains(&"Reveal in File Manager"));
        assert!(titles.contains(&"Copy Path"));
        assert!(titles.contains(&"Large Type"));
    }
}

/// Universal file actions for the actions panel (→ on a file result).
pub fn file_actions(path: &str) -> Vec<ResultItem> {
    let is_dir = Path::new(path).is_dir();
    let mut actions = vec![
        ResultItem {
            id: format!("fa-open:{path}"),
            title: "Open".into(),
            subtitle: path.to_string(),
            icon: Icon::builtin(if is_dir { "folder" } else { "doc" }),
            category: "file".into(),
            action: Action::OpenPath { path: path.into() },
            score: 100,
            autocomplete: None,
        },
        ResultItem {
            id: format!("fa-reveal:{path}"),
            title: "Reveal in File Manager".into(),
            subtitle: "Show enclosing folder".into(),
            icon: Icon::builtin("folder"),
            category: "file".into(),
            action: Action::RevealPath { path: path.into() },
            score: 90,
            autocomplete: None,
        },
        ResultItem {
            id: format!("fa-copypath:{path}"),
            title: "Copy Path".into(),
            subtitle: path.to_string(),
            icon: Icon::builtin("clipboard"),
            category: "file".into(),
            action: Action::CopyText { text: path.into() },
            score: 80,
            autocomplete: None,
        },
        ResultItem {
            id: format!("fa-terminal:{path}"),
            title: "Open Terminal Here".into(),
            subtitle: "Open a terminal in this location".into(),
            icon: Icon::builtin("terminal"),
            category: "file".into(),
            action: Action::Terminal {
                command: format!(
                    "cd \"{}\"",
                    if is_dir {
                        path.to_string()
                    } else {
                        Path::new(path)
                            .parent()
                            .map(|p| p.to_string_lossy().to_string())
                            .unwrap_or_else(|| path.to_string())
                    }
                ),
            },
            score: 70,
            autocomplete: None,
        },
        ResultItem {
            id: format!("fa-largetype:{path}"),
            title: "Large Type".into(),
            subtitle: "Display the path in large type".into(),
            icon: Icon::builtin("largetype"),
            category: "file".into(),
            action: Action::LargeType { text: path.into() },
            score: 60,
            autocomplete: None,
        },
    ];
    if is_dir {
        actions.insert(
            1,
            ResultItem {
                id: format!("fa-browse:{path}"),
                title: "Browse in AlfredW".into(),
                subtitle: "Navigate into this folder".into(),
                icon: Icon::builtin("folder"),
                category: "folder".into(),
                action: Action::Browse { path: path.into() },
                score: 95,
                autocomplete: None,
            },
        );
    }
    actions
}
