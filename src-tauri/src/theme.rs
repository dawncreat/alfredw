use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Theme {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub builtin: bool,
    /// CSS-variable name (without --) -> value.
    pub colors: BTreeMap<String, String>,
    pub font_family: String,
    pub input_font_size: u32,
    pub title_font_size: u32,
    pub subtitle_font_size: u32,
    pub radius: u32,
    pub opacity: f32,
    pub blur: u32,
}

fn colors(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

pub fn builtins() -> Vec<Theme> {
    vec![
        Theme {
            id: "alfredw-dark".into(),
            name: "AlfredW Dark".into(),
            builtin: true,
            colors: colors(&[
                ("window-bg", "#1e1f24"),
                ("input-text", "#f5f6fa"),
                ("input-placeholder", "#5c5f6e"),
                ("result-title", "#e8e9ef"),
                ("result-subtitle", "#8b8e9c"),
                ("selection-bg", "#3b4de0"),
                ("selection-title", "#ffffff"),
                ("selection-subtitle", "#c3c9ff"),
                ("accent", "#5b6cff"),
                ("border", "#33343c"),
                ("hint", "#6a6d7c"),
            ]),
            font_family: "system-ui, -apple-system, 'Segoe UI', sans-serif".into(),
            input_font_size: 28,
            title_font_size: 16,
            subtitle_font_size: 12,
            radius: 12,
            opacity: 0.97,
            blur: 24,
        },
        Theme {
            id: "alfredw-light".into(),
            name: "AlfredW Light".into(),
            builtin: true,
            colors: colors(&[
                ("window-bg", "#f7f7f9"),
                ("input-text", "#1c1d22"),
                ("input-placeholder", "#a0a3b1"),
                ("result-title", "#26272e"),
                ("result-subtitle", "#7a7d8a"),
                ("selection-bg", "#4a5aee"),
                ("selection-title", "#ffffff"),
                ("selection-subtitle", "#d8dcff"),
                ("accent", "#4a5aee"),
                ("border", "#e2e3e9"),
                ("hint", "#9b9eab"),
            ]),
            font_family: "system-ui, -apple-system, 'Segoe UI', sans-serif".into(),
            input_font_size: 28,
            title_font_size: 16,
            subtitle_font_size: 12,
            radius: 12,
            opacity: 0.98,
            blur: 24,
        },
        Theme {
            id: "classic".into(),
            name: "Classic".into(),
            builtin: true,
            colors: colors(&[
                ("window-bg", "#26221c"),
                ("input-text", "#f4ead8"),
                ("input-placeholder", "#6e6553"),
                ("result-title", "#efe6d4"),
                ("result-subtitle", "#a1957c"),
                ("selection-bg", "#c7a94f"),
                ("selection-title", "#26221c"),
                ("selection-subtitle", "#544a2f"),
                ("accent", "#d9b855"),
                ("border", "#3d372c"),
                ("hint", "#7d7460"),
            ]),
            font_family: "Georgia, 'Times New Roman', serif".into(),
            input_font_size: 26,
            title_font_size: 16,
            subtitle_font_size: 12,
            radius: 6,
            opacity: 0.96,
            blur: 12,
        },
    ]
}

fn themes_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("themes")
}

pub fn list(data_dir: &Path) -> Vec<Theme> {
    let mut themes = builtins();
    if let Ok(entries) = std::fs::read_dir(themes_dir(data_dir)) {
        for entry in entries.flatten() {
            if entry.path().extension().map(|e| e == "json").unwrap_or(false) {
                if let Ok(text) = std::fs::read_to_string(entry.path()) {
                    if let Ok(mut theme) = serde_json::from_str::<Theme>(&text) {
                        theme.builtin = false;
                        themes.push(theme);
                    }
                }
            }
        }
    }
    themes
}

pub fn save(data_dir: &Path, theme: &Theme) -> anyhow::Result<()> {
    if theme.builtin || builtins().iter().any(|b| b.id == theme.id) {
        return Err(anyhow::anyhow!("built-in themes cannot be overwritten; duplicate it first"));
    }
    let dir = themes_dir(data_dir);
    std::fs::create_dir_all(&dir)?;
    std::fs::write(
        dir.join(format!("{}.json", theme.id)),
        serde_json::to_string_pretty(theme)?,
    )?;
    Ok(())
}

pub fn delete(data_dir: &Path, theme_id: &str) -> anyhow::Result<()> {
    let file = themes_dir(data_dir).join(format!("{theme_id}.json"));
    if file.exists() {
        std::fs::remove_file(file)?;
    }
    Ok(())
}

pub fn get(data_dir: &Path, theme_id: &str) -> Theme {
    list(data_dir)
        .into_iter()
        .find(|t| t.id == theme_id)
        .unwrap_or_else(|| builtins().remove(0))
}
