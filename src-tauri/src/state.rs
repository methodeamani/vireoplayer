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
    backup_share: Mutex<Option<Vec<u8>>>,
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
            backup_share: Mutex::new(None),
        }
    }

    /// Active (ou remplace) le partage de sauvegarde chiffrée sur le réseau local.
    pub fn set_share_backup(&self, data: Vec<u8>) {
        if let Ok(mut share) = self.backup_share.lock() {
            *share = Some(data);
        }
    }

    /// Désactive le partage de sauvegarde.
    pub fn clear_share_backup(&self) {
        if let Ok(mut share) = self.backup_share.lock() {
            *share = None;
        }
    }

    /// Récupère une copie du blob de sauvegarde partagé, s'il est actif.
    pub fn share_backup(&self) -> Option<Vec<u8>> {
        self.backup_share
            .lock()
            .ok()
            .and_then(|share| share.clone())
    }

    /// Longueur du blob partagé, si le partage est actif.
    pub fn share_backup_len(&self) -> Option<usize> {
        self.backup_share
            .lock()
            .ok()
            .and_then(|share| share.as_ref().map(Vec::len))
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
