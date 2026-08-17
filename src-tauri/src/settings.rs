use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebSearch {
    pub keyword: String,
    pub title: String,
    /// URL template containing `{query}`.
    pub url: String,
    pub enabled: bool,
    /// Included in fallback results when nothing else matches.
    pub is_fallback: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomHotkey {
    pub id: String,
    pub hotkey: String,
    /// "workflow:<workflow_id>:<node_id>" | "mode:clipboard" | "mode:snippets"
    pub action: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub hotkey: String,
    pub clipboard_hotkey: String,
    pub theme: String,
    pub launch_at_login: bool,
    pub clipboard_enabled: bool,
    pub clipboard_retention_days: u32,
    pub snippet_expansion: bool,
    pub search_scopes: Vec<String>,
    pub index_exclude: Vec<String>,
    pub web_searches: Vec<WebSearch>,
    pub terminal_prefix_enabled: bool,
    pub bookmarks_enabled: bool,
    pub contacts_enabled: bool,
    pub contacts_folder: String,
    pub music_enabled: bool,
    pub custom_hotkeys: Vec<CustomHotkey>,
    pub max_results: usize,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            hotkey: "Alt+Space".into(),
            clipboard_hotkey: "Alt+Shift+V".into(),
            theme: "alfredw-dark".into(),
            launch_at_login: false,
            clipboard_enabled: true,
            clipboard_retention_days: 30,
            snippet_expansion: true,
            search_scopes: default_scopes(),
            index_exclude: vec![
                "node_modules".into(),
                ".git".into(),
                "target".into(),
                "Library".into(),
                "AppData".into(),
                "__pycache__".into(),
            ],
            web_searches: default_web_searches(),
            terminal_prefix_enabled: true,
            bookmarks_enabled: true,
            contacts_enabled: true,
            contacts_folder: String::new(),
            music_enabled: true,
            custom_hotkeys: vec![],
            max_results: 40,
        }
    }
}

fn default_scopes() -> Vec<String> {
    let mut scopes = vec![];
    if let Some(home) = dirs::home_dir() {
        for sub in ["Documents", "Desktop", "Downloads", "Pictures", "Music", "Movies", "Videos"] {
            let p = home.join(sub);
            if p.exists() {
                scopes.push(p.to_string_lossy().to_string());
            }
        }
    }
    scopes
}

fn default_web_searches() -> Vec<WebSearch> {
    let mk = |keyword: &str, title: &str, url: &str, is_fallback: bool| WebSearch {
        keyword: keyword.into(),
        title: title.into(),
        url: url.into(),
        enabled: true,
        is_fallback,
    };
    vec![
        mk("g", "Search Google for '{query}'", "https://www.google.com/search?q={query}", true),
        mk("bing", "Search Bing for '{query}'", "https://www.bing.com/search?q={query}", false),
        mk("ddg", "Search DuckDuckGo for '{query}'", "https://duckduckgo.com/?q={query}", false),
        mk("wiki", "Search Wikipedia for '{query}'", "https://en.wikipedia.org/wiki/Special:Search?search={query}", true),
        mk("yt", "Search YouTube for '{query}'", "https://www.youtube.com/results?search_query={query}", false),
        mk("gh", "Search GitHub for '{query}'", "https://github.com/search?q={query}", false),
        mk("so", "Search StackOverflow for '{query}'", "https://stackoverflow.com/search?q={query}", false),
        mk("amazon", "Search Amazon for '{query}'", "https://www.amazon.com/s?k={query}", false),
        mk("maps", "Search Maps for '{query}'", "https://www.google.com/maps/search/{query}", false),
        mk("tr", "Translate '{query}'", "https://translate.google.com/?text={query}", false),
    ]
}

pub fn settings_path(data_dir: &Path) -> PathBuf {
    data_dir.join("settings.json")
}

pub fn load(data_dir: &Path) -> Settings {
    let path = settings_path(data_dir);
    match std::fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
        Err(_) => {
            let s = Settings::default();
            let _ = save(data_dir, &s);
            s
        }
    }
}

pub fn save(data_dir: &Path, settings: &Settings) -> anyhow::Result<()> {
    std::fs::create_dir_all(data_dir)?;
    let text = serde_json::to_string_pretty(settings)?;
    std::fs::write(settings_path(data_dir), text)?;
    Ok(())
}
