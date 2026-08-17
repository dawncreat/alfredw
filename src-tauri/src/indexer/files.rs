use crate::search;
use crate::types::FileEntry;
use notify::{RecursiveMode, Watcher};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};

const MAX_INDEXED: usize = 250_000;
const MAX_DEPTH: usize = 8;

pub struct FileIndex {
    entries: RwLock<Vec<FileEntry>>,
    exclude: RwLock<Vec<String>>,
    building: AtomicBool,
    watcher: Mutex<Option<notify::RecommendedWatcher>>,
}

impl FileIndex {
    pub fn new() -> Self {
        FileIndex {
            entries: RwLock::new(vec![]),
            exclude: RwLock::new(vec![]),
            building: AtomicBool::new(false),
            watcher: Mutex::new(None),
        }
    }

    fn excluded(&self, path: &Path) -> bool {
        let exclude = self.exclude.read().unwrap();
        path.components().any(|c| {
            let name = c.as_os_str().to_string_lossy();
            name.starts_with('.') && name.len() > 1 && name != "." && name != ".."
                || exclude.iter().any(|e| e == name.as_ref())
        })
    }

    /// Full rebuild: walks all scopes on the calling thread (call from a
    /// background thread) and installs a filesystem watcher for live updates.
    pub fn rebuild(self: &Arc<Self>, scopes: &[String], exclude: &[String]) {
        if self.building.swap(true, Ordering::SeqCst) {
            return; // already building
        }
        *self.exclude.write().unwrap() = exclude.to_vec();

        let mut entries = vec![];
        'outer: for scope in scopes {
            let root = PathBuf::from(scope);
            if !root.exists() {
                continue;
            }
            let walker = walkdir::WalkDir::new(&root)
                .max_depth(MAX_DEPTH)
                .into_iter()
                .filter_entry(|e| !self.excluded(e.path()));
            for entry in walker.filter_map(|e| e.ok()) {
                if entry.depth() == 0 {
                    continue;
                }
                entries.push(FileEntry {
                    name: entry.file_name().to_string_lossy().to_string(),
                    path: entry.path().to_string_lossy().to_string(),
                    is_dir: entry.file_type().is_dir(),
                });
                if entries.len() >= MAX_INDEXED {
                    break 'outer;
                }
            }
        }
        *self.entries.write().unwrap() = entries;
        self.building.store(false, Ordering::SeqCst);
        self.install_watcher(scopes);
    }

    fn install_watcher(self: &Arc<Self>, scopes: &[String]) {
        let index = Arc::clone(self);
        let watcher = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
            let Ok(event) = res else { return };
            match event.kind {
                notify::EventKind::Create(_) => {
                    for path in &event.paths {
                        index.add_path(path);
                    }
                }
                notify::EventKind::Remove(_) => {
                    for path in &event.paths {
                        index.remove_path(path);
                    }
                }
                notify::EventKind::Modify(notify::event::ModifyKind::Name(_)) => {
                    for path in &event.paths {
                        if path.exists() {
                            index.add_path(path);
                        } else {
                            index.remove_path(path);
                        }
                    }
                }
                _ => {}
            }
        });
        if let Ok(mut watcher) = watcher {
            for scope in scopes {
                let _ = watcher.watch(Path::new(scope), RecursiveMode::Recursive);
            }
            *self.watcher.lock().unwrap() = Some(watcher);
        }
    }

    fn add_path(&self, path: &Path) {
        if self.excluded(path) {
            return;
        }
        let path_str = path.to_string_lossy().to_string();
        let mut entries = self.entries.write().unwrap();
        if entries.len() >= MAX_INDEXED || entries.iter().any(|e| e.path == path_str) {
            return;
        }
        entries.push(FileEntry {
            name: path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default(),
            path: path_str,
            is_dir: path.is_dir(),
        });
    }

    fn remove_path(&self, path: &Path) {
        let path_str = path.to_string_lossy();
        self.entries
            .write()
            .unwrap()
            .retain(|e| e.path != path_str && !e.path.starts_with(&format!("{path_str}/")));
    }

    pub fn len(&self) -> usize {
        self.entries.read().unwrap().len()
    }

    pub fn is_building(&self) -> bool {
        self.building.load(Ordering::SeqCst)
    }

    /// Fuzzy name search. `only_dirs` limits to folders (Alfred's default
    /// search shows folders; `open` shows everything).
    pub fn search(&self, query: &str, only_dirs: bool, limit: usize) -> Vec<(FileEntry, i64)> {
        let entries = self.entries.read().unwrap();
        let mut hits: Vec<(FileEntry, i64)> = entries
            .iter()
            .filter(|e| !only_dirs || e.is_dir)
            .filter_map(|e| search::fuzzy(&e.name, query).map(|s| (e.clone(), s)))
            .collect();
        hits.sort_by(|a, b| b.1.cmp(&a.1));
        hits.truncate(limit);
        hits
    }

    /// Naive content search over small text files in the index.
    pub fn content_search(&self, needle: &str, limit: usize) -> Vec<FileEntry> {
        const TEXT_EXTS: &[&str] = &[
            "txt", "md", "markdown", "rs", "py", "js", "ts", "tsx", "jsx", "json", "yaml", "yml",
            "toml", "xml", "html", "css", "csv", "log", "sh", "ps1", "bat", "ini", "cfg", "conf",
        ];
        let needle_lower = needle.to_lowercase();
        let entries = self.entries.read().unwrap();
        let mut results = vec![];
        let mut checked = 0usize;
        for entry in entries.iter().filter(|e| !e.is_dir) {
            let ext = Path::new(&entry.path)
                .extension()
                .map(|e| e.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            if !TEXT_EXTS.contains(&ext.as_str()) {
                continue;
            }
            checked += 1;
            if checked > 8_000 {
                break;
            }
            if let Ok(meta) = std::fs::metadata(&entry.path) {
                if meta.len() > 1_000_000 {
                    continue;
                }
            }
            if let Ok(content) = std::fs::read_to_string(&entry.path) {
                if content.to_lowercase().contains(&needle_lower) {
                    results.push(entry.clone());
                    if results.len() >= limit {
                        break;
                    }
                }
            }
        }
        results
    }
}
