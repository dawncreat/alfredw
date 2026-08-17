use crate::types::AppEntry;
use anyhow::Result;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemCommand {
    Lock,
    Sleep,
    Restart,
    Shutdown,
    Logout,
    EmptyTrash,
    VolumeUp,
    VolumeDown,
    Mute,
}

impl SystemCommand {
    pub fn from_str(s: &str) -> Option<Self> {
        Some(match s {
            "lock" => Self::Lock,
            "sleep" => Self::Sleep,
            "restart" => Self::Restart,
            "shutdown" => Self::Shutdown,
            "logout" => Self::Logout,
            "emptytrash" => Self::EmptyTrash,
            "volumeup" => Self::VolumeUp,
            "volumedown" => Self::VolumeDown,
            "mute" => Self::Mute,
            _ => return None,
        })
    }
}

/// OS-specific operations. Implemented for Windows (the target platform)
/// and macOS (the development platform).
pub trait PlatformOps: Send + Sync {
    fn index_apps(&self) -> Vec<AppEntry>;
    fn launch_app(&self, app: &AppEntry) -> Result<()>;
    fn reveal(&self, path: &str) -> Result<()>;
    fn open_terminal(&self, command: Option<&str>) -> Result<()>;
    fn system(&self, cmd: SystemCommand) -> Result<()>;
    /// Candidate bookmark files: (browser name, kind "chromium"|"firefox", path).
    fn bookmark_sources(&self) -> Vec<(String, String, std::path::PathBuf)>;
}

#[cfg(target_os = "macos")]
pub fn current() -> &'static dyn PlatformOps {
    static P: macos::MacPlatform = macos::MacPlatform;
    &P
}

#[cfg(target_os = "windows")]
pub fn current() -> &'static dyn PlatformOps {
    static P: windows::WinPlatform = windows::WinPlatform;
    &P
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn current() -> &'static dyn PlatformOps {
    unimplemented!("AlfredW supports Windows (target) and macOS (development) only")
}

/// Simulate the paste keystroke (Cmd+V on macOS, Ctrl+V elsewhere).
pub fn send_paste_keystroke() -> Result<()> {
    use enigo::{Direction, Enigo, Key, Keyboard, Settings};
    let mut enigo = Enigo::new(&Settings::default()).map_err(|e| anyhow::anyhow!("{e}"))?;
    #[cfg(target_os = "macos")]
    let modifier = Key::Meta;
    #[cfg(not(target_os = "macos"))]
    let modifier = Key::Control;
    enigo.key(modifier, Direction::Press).map_err(|e| anyhow::anyhow!("{e}"))?;
    enigo.key(Key::Unicode('v'), Direction::Click).map_err(|e| anyhow::anyhow!("{e}"))?;
    enigo.key(modifier, Direction::Release).map_err(|e| anyhow::anyhow!("{e}"))?;
    Ok(())
}

/// Type literal text into the focused application (snippet auto-expansion).
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub fn type_text(text: &str) -> Result<()> {
    use enigo::{Enigo, Keyboard, Settings};
    let mut enigo = Enigo::new(&Settings::default()).map_err(|e| anyhow::anyhow!("{e}"))?;
    enigo.text(text).map_err(|e| anyhow::anyhow!("{e}"))?;
    Ok(())
}

/// Send N backspace keystrokes (used by snippet auto-expansion).
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub fn send_backspaces(n: usize) -> Result<()> {
    use enigo::{Direction, Enigo, Key, Keyboard, Settings};
    let mut enigo = Enigo::new(&Settings::default()).map_err(|e| anyhow::anyhow!("{e}"))?;
    for _ in 0..n {
        enigo.key(Key::Backspace, Direction::Click).map_err(|e| anyhow::anyhow!("{e}"))?;
    }
    Ok(())
}

/// Media transport via hardware media keys (works on both platforms).
pub fn media_key(command: &str) -> Result<()> {
    use enigo::{Direction, Enigo, Key, Keyboard, Settings};
    let mut enigo = Enigo::new(&Settings::default()).map_err(|e| anyhow::anyhow!("{e}"))?;
    let key = match command {
        "playpause" => Key::MediaPlayPause,
        "next" => Key::MediaNextTrack,
        "prev" => Key::MediaPrevTrack,
        _ => return Err(anyhow::anyhow!("unknown media command: {command}")),
    };
    enigo.key(key, Direction::Click).map_err(|e| anyhow::anyhow!("{e}"))?;
    Ok(())
}
