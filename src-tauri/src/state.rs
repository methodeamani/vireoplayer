use std::collections::HashSet;
use std::sync::Mutex;

use crate::camera::CameraManager;
use crate::cast::CastManager;
use crate::db::Database;
use crate::identity::IdentityManager;
use crate::media::EngineManager;
use crate::peerstream::{LiveSessionManager, PeerStreamManager};

pub struct AppState {
    pub db: Database,
    pub media: EngineManager,
    pub identity: IdentityManager,
    pub peer_manager: PeerStreamManager,
    pub live_sessions: LiveSessionManager,
    pub cast: CastManager,
    pub camera: CameraManager,
    scans: Mutex<HashSet<i64>>,
}

impl AppState {
    pub fn new(
        db: Database,
        media: EngineManager,
        local_peer_id: String,
        identity: IdentityManager,
    ) -> Self {
        Self {
            db,
            media,
            identity,
            peer_manager: PeerStreamManager::new(local_peer_id),
            live_sessions: LiveSessionManager::new(),
            cast: CastManager::new(),
            camera: CameraManager::new(),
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
