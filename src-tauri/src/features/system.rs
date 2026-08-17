use crate::search;
use crate::types::{Action, Icon, ResultItem};

struct SysDef {
    command: &'static str,
    title: &'static str,
    subtitle: &'static str,
    keywords: &'static [&'static str],
    icon: &'static str,
}

const COMMANDS: &[SysDef] = &[
    SysDef { command: "lock", title: "Lock", subtitle: "Lock this computer", keywords: &["lock"], icon: "lock" },
    SysDef { command: "sleep", title: "Sleep", subtitle: "Put the computer to sleep", keywords: &["sleep"], icon: "sleep" },
    SysDef { command: "restart", title: "Restart", subtitle: "Restart the computer", keywords: &["restart", "reboot"], icon: "restart" },
    SysDef { command: "shutdown", title: "Shut Down", subtitle: "Shut down the computer", keywords: &["shutdown", "shut down", "poweroff"], icon: "power" },
    SysDef { command: "logout", title: "Log Out", subtitle: "Log out the current user", keywords: &["logout", "log out", "signout"], icon: "logout" },
    SysDef { command: "emptytrash", title: "Empty Trash", subtitle: "Empty the recycle bin", keywords: &["empty trash", "emptytrash", "trash", "recycle"], icon: "trash" },
    SysDef { command: "volumeup", title: "Volume Up", subtitle: "Increase output volume", keywords: &["volume up", "volumeup", "louder"], icon: "volume" },
    SysDef { command: "volumedown", title: "Volume Down", subtitle: "Decrease output volume", keywords: &["volume down", "volumedown", "quieter"], icon: "volume" },
    SysDef { command: "mute", title: "Mute", subtitle: "Toggle mute", keywords: &["mute", "unmute", "silence"], icon: "volume" },
];

pub fn matches(query: &str) -> Vec<ResultItem> {
    let q = query.trim();
    if q.len() < 2 {
        return vec![];
    }
    let mut items = vec![];
    for def in COMMANDS {
        let best = def
            .keywords
            .iter()
            .filter_map(|k| search::fuzzy(k, q))
            .max();
        if let Some(score) = best {
            items.push(ResultItem {
                id: format!("system:{}", def.command),
                title: def.title.into(),
                subtitle: def.subtitle.into(),
                icon: Icon::builtin(def.icon),
                category: "system".into(),
                action: Action::System { command: def.command.into() },
                score: score - 20, // slightly below apps at equal fuzz
                autocomplete: None,
            });
        }
    }
    items
}
