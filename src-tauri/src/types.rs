use serde::{Deserialize, Serialize};

/// A single result row shown in the launcher.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResultItem {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub icon: Icon,
    /// "app" | "file" | "folder" | "calc" | "web" | "system" | "clipboard"
    /// | "snippet" | "workflow" | "bookmark" | "contact" | "music" | "terminal"
    pub category: String,
    pub action: Action,
    pub score: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub autocomplete: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Icon {
    /// "emoji" | "path" | "builtin"
    pub kind: String,
    pub value: String,
}

impl Icon {
    pub fn builtin(name: &str) -> Self {
        Icon { kind: "builtin".into(), value: name.into() }
    }
}

/// What happens when the user actions a result.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Action {
    OpenApp { app_id: String },
    OpenPath { path: String },
    RevealPath { path: String },
    OpenUrl { url: String },
    CopyText { text: String },
    PasteText { text: String },
    /// Paste a clipboard-history entry by row id (restores images too).
    PasteClip { clip_id: i64 },
    System { command: String },
    Browse { path: String },
    /// Switch the launcher UI into a mode: "clipboard" | "snippets"
    ShowMode { mode: String },
    LargeType { text: String },
    Terminal { command: String },
    Workflow { workflow_id: String, node_id: String, arg: String },
    Media { command: String },
    Nothing,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppEntry {
    pub id: String,
    pub name: String,
    pub path: String,
    /// "app" (normal) | "uwp" (Windows store app launched via AppsFolder)
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Bookmark {
    pub title: String,
    pub url: String,
    pub browser: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Contact {
    pub name: String,
    pub emails: Vec<String>,
    pub phones: Vec<String>,
}
