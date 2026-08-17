use crate::features::bookmarks::BookmarkCache;
use crate::indexer::apps::AppIndex;
use crate::indexer::files::FileIndex;
use crate::settings::Settings;
use crate::types::Contact;
use crate::workflow::schema::Workflow;
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, RwLock};
use std::time::Instant;

pub struct AppState {
    pub data_dir: PathBuf,
    pub db: Mutex<Connection>,
    pub settings: Arc<RwLock<Settings>>,
    pub apps: AppIndex,
    pub files: Arc<FileIndex>,
    pub workflows: RwLock<Vec<Workflow>>,
    pub bookmarks: BookmarkCache,
    pub contacts: RwLock<Option<(Instant, Vec<Contact>)>>,
}

impl AppState {
    pub fn new(data_dir: PathBuf) -> anyhow::Result<Self> {
        let db = crate::db::open(&data_dir)?;
        let settings = crate::settings::load(&data_dir);
        let workflows = crate::workflow::load_all(&data_dir);
        Ok(AppState {
            data_dir,
            db: Mutex::new(db),
            settings: Arc::new(RwLock::new(settings)),
            apps: AppIndex::new(),
            files: Arc::new(FileIndex::new()),
            workflows: RwLock::new(workflows),
            bookmarks: BookmarkCache::new(),
            contacts: RwLock::new(None),
        })
    }

    pub fn contacts(&self) -> Vec<Contact> {
        {
            let cached = self.contacts.read().unwrap();
            if let Some((at, contacts)) = cached.as_ref() {
                if at.elapsed().as_secs() < 300 {
                    return contacts.clone();
                }
            }
        }
        let folder = self.settings.read().unwrap().contacts_folder.clone();
        let contacts = crate::features::contacts::load(&folder);
        *self.contacts.write().unwrap() = Some((Instant::now(), contacts.clone()));
        contacts
    }
}
