use std::collections::HashSet;
use std::sync::Mutex;

use crate::db::Database;
use crate::identity::IdentityManager;
use crate::media::EngineManager;
use crate::peerstream::PeerStreamManager;

pub struct AppState {
    pub db: Database,
    pub media: EngineManager,
    pub identity: IdentityManager,
    pub peer_manager: PeerStreamManager,
    scans: Mutex<HashSet<i64>>,
}

impl AppState {
    pub fn new(db: Database, media: EngineManager, local_peer_id: String) -> Self {
        Self {
            db,
            media,
            identity: IdentityManager::new(),
            peer_manager: PeerStreamManager::new(local_peer_id),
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
