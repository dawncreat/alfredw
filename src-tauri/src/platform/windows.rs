use super::{PlatformOps, SystemCommand};
use crate::types::AppEntry;
use anyhow::Result;
use std::path::PathBuf;
use std::process::Command;

pub struct WinPlatform;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn powershell(script: &str) -> Result<std::process::Output> {
    use std::os::windows::process::CommandExt;
    let out = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()?;
    Ok(out)
}

fn spawn_hidden(program: &str, args: &[&str]) -> Result<()> {
    use std::os::windows::process::CommandExt;
    Command::new(program)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()?;
    Ok(())
}

impl PlatformOps for WinPlatform {
    fn index_apps(&self) -> Vec<AppEntry> {
        let mut apps: Vec<AppEntry> = vec![];

        // 1. Start Menu shortcuts (.lnk / .url), both machine-wide and per-user.
        let mut roots: Vec<PathBuf> = vec![];
        if let Ok(pd) = std::env::var("ProgramData") {
            roots.push(PathBuf::from(pd).join("Microsoft/Windows/Start Menu/Programs"));
        }
        if let Ok(appdata) = std::env::var("APPDATA") {
            roots.push(PathBuf::from(appdata).join("Microsoft/Windows/Start Menu/Programs"));
        }
        for root in &roots {
            for entry in walkdir::WalkDir::new(root)
                .max_depth(4)
                .into_iter()
                .filter_map(|e| e.ok())
            {
                let path = entry.path();
                let ext = path
                    .extension()
                    .map(|e| e.to_string_lossy().to_lowercase())
                    .unwrap_or_default();
                if ext == "lnk" || ext == "url" {
                    let name = path
                        .file_stem()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_default();
                    // Skip uninstallers and documentation shortcuts.
                    let lower = name.to_lowercase();
                    if lower.starts_with("uninstall") || lower.contains("readme") {
                        continue;
                    }
                    apps.push(AppEntry {
                        id: format!("app:{}", path.to_string_lossy()),
                        name,
                        path: path.to_string_lossy().to_string(),
                        kind: "app".into(),
                    });
                }
            }
        }

        // 2. UWP / Store apps via Get-StartApps.
        if let Ok(out) = powershell(
            "Get-StartApps | ForEach-Object { $_.Name + '|::|' + $_.AppID }",
        ) {
            let text = String::from_utf8_lossy(&out.stdout);
            for line in text.lines() {
                if let Some((name, appid)) = line.split_once("|::|") {
                    let name = name.trim();
                    let appid = appid.trim();
                    if name.is_empty() || appid.is_empty() {
                        continue;
                    }
                    // Get-StartApps also lists classic apps; only keep entries that
                    // look like AppUserModelIDs (contain '!') to avoid duplicates
                    // with the Start Menu scan above.
                    if appid.contains('!') {
                        apps.push(AppEntry {
                            id: format!("uwp:{appid}"),
                            name: name.to_string(),
                            path: appid.to_string(),
                            kind: "uwp".into(),
                        });
                    }
                }
            }
        }

        // 3. Registry App Paths (classic executables).
        for hive in [winreg::enums::HKEY_LOCAL_MACHINE, winreg::enums::HKEY_CURRENT_USER] {
            let root = winreg::RegKey::predef(hive);
            if let Ok(key) =
                root.open_subkey("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\App Paths")
            {
                for sub in key.enum_keys().flatten() {
                    if let Ok(subkey) = key.open_subkey(&sub) {
                        if let Ok(exe_path) = subkey.get_value::<String, _>("") {
                            let name = sub.trim_end_matches(".exe").to_string();
                            let exe_path = exe_path.trim_matches('"').to_string();
                            if !exe_path.is_empty() {
                                apps.push(AppEntry {
                                    id: format!("app:{exe_path}"),
                                    name,
                                    path: exe_path,
                                    kind: "app".into(),
                                });
                            }
                        }
                    }
                }
            }
        }

        // De-duplicate by display name, preferring Start Menu entries (added first).
        let mut seen = std::collections::HashSet::new();
        apps.retain(|a| seen.insert(a.name.to_lowercase()));
        apps.sort_by(|a, b| a.name.cmp(&b.name));
        apps
    }

    fn launch_app(&self, app: &AppEntry) -> Result<()> {
        if app.kind == "uwp" {
            spawn_hidden("explorer.exe", &[&format!("shell:AppsFolder\\{}", app.path)])
        } else {
            // `explorer` resolves .lnk, .url and .exe alike, detached from us.
            spawn_hidden("explorer.exe", &[&app.path])
        }
    }

    fn reveal(&self, path: &str) -> Result<()> {
        spawn_hidden("explorer.exe", &[&format!("/select,{path}")])
    }

    fn open_terminal(&self, command: Option<&str>) -> Result<()> {
        use std::os::windows::process::CommandExt;
        // Prefer Windows Terminal, fall back to a plain PowerShell window.
        let wt_available = Command::new("where")
            .arg("wt.exe")
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        match command {
            Some(cmd) => {
                if wt_available {
                    Command::new("wt.exe")
                        .args(["powershell", "-NoExit", "-Command", cmd])
                        .spawn()?;
                } else {
                    Command::new("cmd")
                        .args(["/C", "start", "powershell", "-NoExit", "-Command", cmd])
                        .creation_flags(CREATE_NO_WINDOW)
                        .spawn()?;
                }
            }
            None => {
                if wt_available {
                    Command::new("wt.exe").spawn()?;
                } else {
                    Command::new("cmd")
                        .args(["/C", "start", "powershell"])
                        .creation_flags(CREATE_NO_WINDOW)
                        .spawn()?;
                }
            }
        }
        Ok(())
    }

    fn system(&self, cmd: SystemCommand) -> Result<()> {
        match cmd {
            SystemCommand::Lock => spawn_hidden("rundll32.exe", &["user32.dll,LockWorkStation"]),
            SystemCommand::Sleep => {
                spawn_hidden("rundll32.exe", &["powrprof.dll,SetSuspendState", "0,1,0"])
            }
            SystemCommand::Restart => spawn_hidden("shutdown", &["/r", "/t", "0"]),
            SystemCommand::Shutdown => spawn_hidden("shutdown", &["/s", "/t", "0"]),
            SystemCommand::Logout => spawn_hidden("shutdown", &["/l"]),
            SystemCommand::EmptyTrash => {
                powershell("Clear-RecycleBin -Force -ErrorAction SilentlyContinue")?;
                Ok(())
            }
            SystemCommand::VolumeUp => {
                powershell("$w = New-Object -ComObject WScript.Shell; 1..2 | ForEach-Object { $w.SendKeys([char]175) }")?;
                Ok(())
            }
            SystemCommand::VolumeDown => {
                powershell("$w = New-Object -ComObject WScript.Shell; 1..2 | ForEach-Object { $w.SendKeys([char]174) }")?;
                Ok(())
            }
            SystemCommand::Mute => {
                powershell("(New-Object -ComObject WScript.Shell).SendKeys([char]173)")?;
                Ok(())
            }
        }
    }

    fn bookmark_sources(&self) -> Vec<(String, String, PathBuf)> {
        let mut sources = vec![];
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            let local = PathBuf::from(local);
            sources.push((
                "Chrome".into(),
                "chromium".into(),
                local.join("Google/Chrome/User Data/Default/Bookmarks"),
            ));
            sources.push((
                "Edge".into(),
                "chromium".into(),
                local.join("Microsoft/Edge/User Data/Default/Bookmarks"),
            ));
            sources.push((
                "Brave".into(),
                "chromium".into(),
                local.join("BraveSoftware/Brave-Browser/User Data/Default/Bookmarks"),
            ));
        }
        if let Ok(roaming) = std::env::var("APPDATA") {
            let ff = PathBuf::from(roaming).join("Mozilla/Firefox/Profiles");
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
