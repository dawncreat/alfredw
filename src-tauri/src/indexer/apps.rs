use crate::platform;
use crate::types::AppEntry;
use std::sync::RwLock;

pub struct AppIndex {
    entries: RwLock<Vec<AppEntry>>,
}

impl AppIndex {
    pub fn new() -> Self {
        AppIndex { entries: RwLock::new(vec![]) }
    }

    pub fn rebuild(&self) {
        let apps = platform::current().index_apps();
        *self.entries.write().unwrap() = apps;
    }

    pub fn all(&self) -> Vec<AppEntry> {
        self.entries.read().unwrap().clone()
    }

    pub fn find(&self, app_id: &str) -> Option<AppEntry> {
        self.entries
            .read()
            .unwrap()
            .iter()
            .find(|a| a.id == app_id)
            .cloned()
    }

    pub fn len(&self) -> usize {
        self.entries.read().unwrap().len()
    }
}
