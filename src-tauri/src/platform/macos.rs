use super::{PlatformOps, SystemCommand};
use crate::types::AppEntry;
use anyhow::Result;
use std::path::PathBuf;
use std::process::Command;

pub struct MacPlatform;

fn osascript(script: &str) -> Result<()> {
    Command::new("osascript").arg("-e").arg(script).spawn()?;
    Ok(())
}

impl PlatformOps for MacPlatform {
    fn index_apps(&self) -> Vec<AppEntry> {
        let mut apps = vec![];
        let mut roots = vec![
            PathBuf::from("/Applications"),
            PathBuf::from("/System/Applications"),
            PathBuf::from("/System/Applications/Utilities"),
        ];
        if let Some(home) = dirs::home_dir() {
            roots.push(home.join("Applications"));
        }
        for root in roots {
            for entry in walkdir::WalkDir::new(&root)
                .max_depth(2)
                .into_iter()
                .filter_map(|e| e.ok())
            {
                let path = entry.path();
                if path.extension().map(|e| e == "app").unwrap_or(false) {
                    let name = path
                        .file_stem()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_default();
                    apps.push(AppEntry {
                        id: format!("app:{}", path.to_string_lossy()),
                        name,
                        path: path.to_string_lossy().to_string(),
                        kind: "app".into(),
                    });
                }
            }
        }
        apps.sort_by(|a, b| a.name.cmp(&b.name));
        apps.dedup_by(|a, b| a.path == b.path);
        apps
    }

    fn launch_app(&self, app: &AppEntry) -> Result<()> {
        Command::new("open").arg(&app.path).spawn()?;
        Ok(())
    }

    fn reveal(&self, path: &str) -> Result<()> {
        Command::new("open").arg("-R").arg(path).spawn()?;
        Ok(())
    }

    fn open_terminal(&self, command: Option<&str>) -> Result<()> {
        match command {
            Some(cmd) => {
                let escaped = cmd.replace('\\', "\\\\").replace('"', "\\\"");
                osascript(&format!(
                    "tell application \"Terminal\"\nactivate\ndo script \"{escaped}\"\nend tell"
                ))
            }
            None => {
                Command::new("open").arg("-a").arg("Terminal").spawn()?;
                Ok(())
            }
        }
    }

    fn system(&self, cmd: SystemCommand) -> Result<()> {
        match cmd {
            SystemCommand::Lock => {
                Command::new("/System/Library/CoreServices/Menu Extras/User.menu/Contents/Resources/CGSession")
                    .arg("-suspend")
                    .spawn()?;
                Ok(())
            }
            SystemCommand::Sleep => {
                Command::new("pmset").arg("sleepnow").spawn()?;
                Ok(())
            }
            SystemCommand::Restart => osascript("tell application \"System Events\" to restart"),
            SystemCommand::Shutdown => osascript("tell application \"System Events\" to shut down"),
            SystemCommand::Logout => osascript("tell application \"System Events\" to log out"),
            SystemCommand::EmptyTrash => osascript("tell application \"Finder\" to empty trash"),
            SystemCommand::VolumeUp => osascript(
                "set volume output volume ((output volume of (get volume settings)) + 10)",
            ),
            SystemCommand::VolumeDown => osascript(
                "set volume output volume ((output volume of (get volume settings)) - 10)",
            ),
            SystemCommand::Mute => osascript("set volume with output muted"),
        }
    }

    fn bookmark_sources(&self) -> Vec<(String, String, PathBuf)> {
        let mut sources = vec![];
        if let Some(home) = dirs::home_dir() {
            let app_support = home.join("Library/Application Support");
            sources.push((
                "Chrome".into(),
                "chromium".into(),
                app_support.join("Google/Chrome/Default/Bookmarks"),
            ));
            sources.push((
                "Edge".into(),
                "chromium".into(),
                app_support.join("Microsoft Edge/Default/Bookmarks"),
            ));
            sources.push((
                "Brave".into(),
                "chromium".into(),
                app_support.join("BraveSoftware/Brave-Browser/Default/Bookmarks"),
            ));
            // Firefox: any profile's places.sqlite
            let ff = app_support.join("Firefox/Profiles");
            if let Ok(entries) = std::fs::read_dir(&ff) {
                for entry in entries.flatten() {
                    let places = entry.path().join("places.sqlite");
                    if places.exists() {
                        sources.push(("Firefox".into(), "firefox".into(), places));
                    }
                }
            }
        }
        sources
    }
}
