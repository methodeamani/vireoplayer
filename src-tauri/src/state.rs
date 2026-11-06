use std::collections::HashSet;
use std::sync::Mutex;

use crate::db::Database;
use crate::media::EngineManager;

pub struct AppState {
    pub db: Database,
    pub media: EngineManager,
    scans: Mutex<HashSet<i64>>,
}

impl AppState {
    pub fn new(db: Database, media: EngineManager) -> Self {
        Self {
            db,
            media,
            scans: Mutex::new(HashSet::new()),
        }
    }

    pub fn begin_scan(&self, root_id: i64) -> bool {
        self.scans
            .lock()
            .map(|mut scans| scans.insert(root_id))
            .unwrap_or(false)
    }

    pub fn end_scan(&self, root_id: i64) {
        if let Ok(mut scans) = self.scans.lock() {
            scans.remove(&root_id);
        }
    }
}
