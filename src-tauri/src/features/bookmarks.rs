use crate::platform;
use crate::types::Bookmark;
use std::sync::RwLock;
use std::time::{Duration, Instant};

pub struct BookmarkCache {
    inner: RwLock<Option<(Instant, Vec<Bookmark>)>>,
}

impl BookmarkCache {
    pub fn new() -> Self {
        BookmarkCache { inner: RwLock::new(None) }
    }

    pub fn get(&self) -> Vec<Bookmark> {
        {
            let cached = self.inner.read().unwrap();
            if let Some((at, bookmarks)) = cached.as_ref() {
                if at.elapsed() < Duration::from_secs(300) {
                    return bookmarks.clone();
                }
            }
        }
        let bookmarks = load_all();
        *self.inner.write().unwrap() = Some((Instant::now(), bookmarks.clone()));
        bookmarks
    }
}

fn load_all() -> Vec<Bookmark> {
    let mut bookmarks = vec![];
    for (browser, kind, path) in platform::current().bookmark_sources() {
        if !path.exists() {
            continue;
        }
        match kind.as_str() {
            "chromium" => bookmarks.extend(load_chromium(&browser, &path)),
            "firefox" => bookmarks.extend(load_firefox(&browser, &path)),
            _ => {}
        }
    }
    bookmarks
}

/// Chrome/Edge/Brave store bookmarks as a JSON tree.
fn load_chromium(browser: &str, path: &std::path::Path) -> Vec<Bookmark> {
    let Ok(text) = std::fs::read_to_string(path) else { return vec![] };
    let Ok(json) = serde_json::from_str::<serde_json::Value>(&text) else { return vec![] };
    let mut out = vec![];
    if let Some(roots) = json.get("roots").and_then(|r| r.as_object()) {
        for root in roots.values() {
            walk_chromium(root, browser, &mut out);
        }
    }
    out
}

fn walk_chromium(node: &serde_json::Value, browser: &str, out: &mut Vec<Bookmark>) {
    if node.get("type").and_then(|t| t.as_str()) == Some("url") {
        let title = node.get("name").and_then(|n| n.as_str()).unwrap_or("");
        let url = node.get("url").and_then(|u| u.as_str()).unwrap_or("");
        if !url.is_empty() {
            out.push(Bookmark {
                title: title.to_string(),
                url: url.to_string(),
                browser: browser.to_string(),
            });
        }
    }
    if let Some(children) = node.get("children").and_then(|c| c.as_array()) {
        for child in children {
            walk_chromium(child, browser, out);
        }
    }
}

/// Firefox keeps bookmarks in places.sqlite; copy it first since Firefox
/// holds a lock while running.
fn load_firefox(browser: &str, path: &std::path::Path) -> Vec<Bookmark> {
    let tmp = std::env::temp_dir().join(format!("alfredw-places-{}.sqlite", uuid::Uuid::new_v4()));
    if std::fs::copy(path, &tmp).is_err() {
        return vec![];
    }
    let mut out = vec![];
    if let Ok(conn) = rusqlite::Connection::open(&tmp) {
        let sql = "SELECT b.title, p.url FROM moz_bookmarks b
                   JOIN moz_places p ON b.fk = p.id
                   WHERE b.type = 1 AND b.title IS NOT NULL";
        if let Ok(mut stmt) = conn.prepare(sql) {
            if let Ok(rows) = stmt.query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            }) {
                for (title, url) in rows.flatten() {
                    out.push(Bookmark {
                        title,
                        url,
                        browser: browser.to_string(),
                    });
                }
            }
        }
    }
    let _ = std::fs::remove_file(&tmp);
    out
}
