use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::atomic::{AtomicBool, AtomicU16, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use base64::Engine as _;
use serde::{Deserialize, Serialize};
use socket2::{Domain, Protocol, Socket, Type};
use tauri::{AppHandle, Manager};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, BufWriter};
use tokio::net::{TcpListener, TcpStream, UdpSocket};
use tokio::time::timeout;
use uuid::Uuid;

use crate::commands::pages::UserPage;
use crate::error::{AppError, AppResult};
use crate::identity::{verify_signature, UserIdentity};
use crate::sharing::SharedPage;
use crate::state::AppState;

const DISCOVERY_GROUP: Ipv4Addr = Ipv4Addr::new(239, 255, 77, 76);
const DISCOVERY_PORT: u16 = 45877;
const DISCOVERY_INTERVAL: Duration = Duration::from_secs(5);
const PEER_TTL: Duration = Duration::from_secs(30);
const NETWORK_TIMEOUT: Duration = Duration::from_secs(4);
const MAX_MESSAGE_BYTES: usize = 64 * 1024;
const MAX_PEERS: usize = 256;
const PROTOCOL_VERSION: u32 = 1;
const MAX_CLOCK_SKEW_SECONDS: i64 = 120;
const MAX_COMMENT_CHARS: usize = 1000;
const MAX_INTERACTION_COMMENTS: usize = 25;
const MAX_LIVE_SIGNALS_PER_SESSION: usize = 256;
/// Taille brute maximale d'un fragment de sauvegarde (base64 reste sous la limite de message).
const BACKUP_CHUNK_BYTES: usize = 32 * 1024;
/// Taille maximale acceptée pour une sauvegarde transférée sur le réseau local.
const MAX_BACKUP_BYTES: u64 = 256 * 1024 * 1024;

/// Session live active
#[derive(Debug, Clone)]
struct LiveSession {
    session_id: String,
    broadcaster_id: String,
    broadcaster_name: String,
    broadcaster_public_key: String,
    title: String,
    created_at: String,
    viewers: Arc<Mutex<HashMap<String, ViewerInfo>>>,
}

#[derive(Debug, Clone)]
struct ViewerInfo {
    viewer_public_key: String,
}

#[derive(Debug, Clone)]
struct JoinedSession {
    broadcaster_id: String,
    broadcaster_public_key: String,
    viewer_id: String,
    viewer_public_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "type")]
pub enum LiveSignalPayload {
    Offer {
        sdp: String,
    },
    Answer {
        sdp: String,
    },
    IceCandidate {
        candidate: String,
        sdp_mid: String,
        sdp_mline_index: u16,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveSignalEnvelope {
    pub from_id: String,
    pub payload: LiveSignalPayload,
}

/// Gestionnaire des sessions live
#[derive(Debug, Clone)]
pub struct LiveSessionManager {
    sessions: Arc<Mutex<HashMap<String, LiveSession>>>,
    joined: Arc<Mutex<HashMap<String, JoinedSession>>>,
    inbox: Arc<Mutex<HashMap<(String, String), Vec<LiveSignalEnvelope>>>>,
}

impl LiveSessionManager {
    pub fn new() -> Self {
        Self {
            sessions: Arc::new(Mutex::new(HashMap::new())),
            joined: Arc::new(Mutex::new(HashMap::new())),
            inbox: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn create_session(
        &self,
        session_id: String,
        broadcaster_id: String,
        broadcaster_name: String,
        broadcaster_public_key: String,
        title: String,
    ) -> AppResult<LiveSessionInfo> {
        let mut sessions = self.sessions.lock().map_err(|_| AppError::Lock)?;
        if sessions.contains_key(&session_id) {
            return Err(AppError::Validation(
                "cet identifiant de session est déjà utilisé".to_string(),
            ));
        }
        let created_at = chrono::Utc::now().to_rfc3339();
        let session = LiveSession {
            session_id: session_id.clone(),
            broadcaster_id: broadcaster_id.clone(),
            broadcaster_name: broadcaster_name.clone(),
            broadcaster_public_key,
            title: title.clone(),
            created_at: created_at.clone(),
            viewers: Arc::new(Mutex::new(HashMap::new())),
        };
        sessions.insert(session_id.clone(), session);
        Ok(LiveSessionInfo {
            session_id,
            broadcaster_id,
            broadcaster_name,
            title,
            created_at,
            viewer_count: 0,
        })
    }

    pub fn list_sessions(&self) -> Vec<LiveSessionInfo> {
        let Ok(sessions) = self.sessions.lock() else {
            return Vec::new();
        };
        sessions
            .values()
            .map(|s| LiveSessionInfo {
                session_id: s.session_id.clone(),
                broadcaster_id: s.broadcaster_id.clone(),
                broadcaster_name: s.broadcaster_name.clone(),
                title: s.title.clone(),
                created_at: s.created_at.clone(),
                viewer_count: s.viewers.lock().map(|v| v.len()).unwrap_or(0),
            })
            .collect()
    }

    pub fn stop_session(&self, session_id: &str) -> AppResult<()> {
        let mut sessions = self.sessions.lock().map_err(|_| AppError::Lock)?;
        sessions.remove(session_id);
        if let Ok(mut joined) = self.joined.lock() {
            joined.remove(session_id);
        }
        if let Ok(mut inbox) = self.inbox.lock() {
            inbox.retain(|(queued_session, _), _| queued_session != session_id);
        }
        Ok(())
    }

    pub fn register_joined_session(
        &self,
        session_id: &str,
        broadcaster_id: &str,
        broadcaster_public_key: &str,
        viewer_id: &str,
        viewer_public_key: &str,
    ) -> AppResult<()> {
        let mut joined = self.joined.lock().map_err(|_| AppError::Lock)?;
        joined.insert(
            session_id.to_string(),
            JoinedSession {
                broadcaster_id: broadcaster_id.to_string(),
                broadcaster_public_key: broadcaster_public_key.to_string(),
                viewer_id: viewer_id.to_string(),
                viewer_public_key: viewer_public_key.to_string(),
            },
        );
        Ok(())
    }

    pub fn join_session(
        &self,
        session_id: &str,
        viewer_id: String,
        viewer_public_key: String,
    ) -> AppResult<LiveSessionInfo> {
        let sessions = self.sessions.lock().map_err(|_| AppError::Lock)?;
        let session = sessions
            .get(session_id)
            .ok_or_else(|| AppError::NotFound("session live introuvable".to_string()))?;
        if session.broadcaster_id == viewer_id {
            return Err(AppError::Validation(
                "vous ne pouvez pas rejoindre votre propre session".to_string(),
            ));
        }
        let mut viewers = session.viewers.lock().map_err(|_| AppError::Lock)?;
        viewers.insert(viewer_id.clone(), ViewerInfo { viewer_public_key });
        Ok(LiveSessionInfo {
            session_id: session.session_id.clone(),
            broadcaster_id: session.broadcaster_id.clone(),
            broadcaster_name: session.broadcaster_name.clone(),
            title: session.title.clone(),
            created_at: session.created_at.clone(),
            viewer_count: viewers.len(),
        })
    }

    pub fn viewer_ids(&self, session_id: &str) -> Vec<String> {
        let Ok(sessions) = self.sessions.lock() else {
            return Vec::new();
        };
        let Some(session) = sessions.get(session_id) else {
            return Vec::new();
        };
        let Ok(viewers) = session.viewers.lock() else {
            return Vec::new();
        };
        viewers.keys().cloned().collect()
    }

    pub fn session_info(&self, session_id: &str) -> Option<LiveSessionInfo> {
        let sessions = self.sessions.lock().ok()?;
        let session = sessions.get(session_id)?;
        Some(LiveSessionInfo {
            session_id: session.session_id.clone(),
            broadcaster_id: session.broadcaster_id.clone(),
            broadcaster_name: session.broadcaster_name.clone(),
            title: session.title.clone(),
            created_at: session.created_at.clone(),
            viewer_count: session.viewers.lock().map(|v| v.len()).unwrap_or(0),
        })
    }

    pub fn can_signal_from(
        &self,
        session_id: &str,
        sender_id: &str,
        sender_public_key: &str,
    ) -> bool {
        let Ok(sessions) = self.sessions.lock() else {
            return false;
        };
        if let Some(session) = sessions.get(session_id) {
            if session.broadcaster_id == sender_id {
                return session.broadcaster_public_key == sender_public_key;
            }
            return session
                .viewers
                .lock()
                .map(|viewers| {
                    viewers
                        .get(sender_id)
                        .map(|viewer| viewer.viewer_public_key == sender_public_key)
                        .unwrap_or(false)
                })
                .unwrap_or(false);
        }
        drop(sessions);
        let Ok(joined) = self.joined.lock() else {
            return false;
        };
        joined
            .get(session_id)
            .map(|session| {
                session.broadcaster_id == sender_id
                    && session.broadcaster_public_key == sender_public_key
            })
            .unwrap_or(false)
    }

    pub fn can_signal(&self, session_id: &str, target_id: &str) -> bool {
        let Ok(sessions) = self.sessions.lock() else {
            return false;
        };
        if let Some(session) = sessions.get(session_id) {
            if session.broadcaster_id == target_id {
                return true;
            }
            return session
                .viewers
                .lock()
                .map(|viewers| viewers.contains_key(target_id))
                .unwrap_or(false);
        }
        drop(sessions);
        let Ok(joined) = self.joined.lock() else {
            return false;
        };
        joined
            .get(session_id)
            .map(|session| session.viewer_id == target_id)
            .unwrap_or(false)
    }

    pub fn push_signal(
        &self,
        session_id: &str,
        target_id: &str,
        signal: LiveSignalEnvelope,
    ) -> AppResult<()> {
        let mut inbox = self.inbox.lock().map_err(|_| AppError::Lock)?;
        let queue = inbox
            .entry((session_id.to_string(), target_id.to_string()))
            .or_default();
        if queue.len() >= MAX_LIVE_SIGNALS_PER_SESSION {
            queue.remove(0);
        }
        queue.push(signal);
        Ok(())
    }

    pub fn poll_signals(&self, session_id: &str, recipient_id: &str) -> Vec<LiveSignalEnvelope> {
        let Ok(mut inbox) = self.inbox.lock() else {
            return Vec::new();
        };
        inbox
            .remove(&(session_id.to_string(), recipient_id.to_string()))
            .unwrap_or_default()
    }
}

impl Default for LiveSessionManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Pair VireoPlayer découvert sur le réseau local.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PeerInfo {
    pub peer_id: String,
    pub user_id: String,
    pub display_name: String,
    pub public_key: String,
    pub address: String,
    pub port: u16,
    pub version: u32,
    pub last_seen_at: String,
    pub online: bool,
    pub connection_type: String,
}

/// État du réseau local exposé à l'interface.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PeerNetworkStatus {
    pub running: bool,
    pub port: u16,
    pub peer_count: usize,
}

/// Commentaire synchronisé d'une page distante.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct InteractionComment {
    pub id: String,
    pub user_id: String,
    pub author_name: String,
    pub content: String,
    pub created_at: String,
    pub mine: bool,
}

/// Interactions agrégées d'une page, telles que vues par un demandeur.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PageInteractions {
    pub likes: i64,
    pub liked: bool,
    pub comments: Vec<InteractionComment>,
}

/// Informations publiques d'une session live
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LiveSessionInfo {
    pub session_id: String,
    pub broadcaster_id: String,
    pub broadcaster_name: String,
    pub title: String,
    pub created_at: String,
    pub viewer_count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InteractionAction {
    Sync,
    Like,
    Unlike,
    Comment,
}

#[derive(Debug, Clone)]
struct PeerRecord {
    info: PeerInfo,
    seen: Instant,
}

#[derive(Debug)]
struct PeerInner {
    peers: Mutex<HashMap<String, PeerRecord>>,
    seen_requests: Mutex<HashMap<String, Instant>>,
    port: AtomicU16,
    running: AtomicBool,
}

/// Gestionnaire de flux pair-à-pair (peer-to-peer)
#[derive(Debug, Clone)]
pub struct PeerStreamManager {
    local_peer_id: String,
    inner: Arc<PeerInner>,
}

impl PeerStreamManager {
    /// Crée un nouveau gestionnaire de peer
    pub fn new(local_peer_id: String) -> Self {
        Self {
            local_peer_id,
            inner: Arc::new(PeerInner {
                peers: Mutex::new(HashMap::new()),
                seen_requests: Mutex::new(HashMap::new()),
                port: AtomicU16::new(0),
                running: AtomicBool::new(false),
            }),
        }
    }

    /// Obtient l'ID du peer local
    pub fn local_peer_id(&self) -> &str {
        &self.local_peer_id
    }

    /// Démarre l'écoute TCP et la découverte multicast sur le réseau local.
    pub fn start(&self, app: AppHandle) {
        if self.inner.running.swap(true, Ordering::SeqCst) {
            return;
        }

        let listener = self.clone();
        let listener_app = app.clone();
        tauri::async_runtime::spawn(async move {
            listener.run_listener(listener_app).await;
        });

        let discovery = self.clone();
        let discovery_app = app;
        tauri::async_runtime::spawn(async move {
            discovery.run_discovery(discovery_app).await;
        });
    }

    /// Liste les pairs encore considérés comme actifs.
    pub fn list_peers(&self) -> Vec<PeerInfo> {
        let now = Instant::now();
        let Ok(mut peers) = self.inner.peers.lock() else {
            return Vec::new();
        };
        peers.retain(|_, record| now.duration_since(record.seen) <= PEER_TTL);
        let mut result = peers
            .values()
            .map(|record| record.info.clone())
            .collect::<Vec<_>>();
        result.sort_by(|left, right| {
            left.display_name
                .to_lowercase()
                .cmp(&right.display_name.to_lowercase())
        });
        result
    }

    /// État courant du réseau local.
    pub fn status(&self) -> PeerNetworkStatus {
        let peers = self.list_peers();
        PeerNetworkStatus {
            running: self.inner.running.load(Ordering::SeqCst),
            port: self.inner.port.load(Ordering::SeqCst),
            peer_count: peers.len(),
        }
    }

    /// Récupère une page auprès du pair propriétaire, avec signature mutuelle.
    pub async fn fetch_page(
        &self,
        identity: &UserIdentity,
        owner_id: &str,
        page_id: &str,
        follows_owner: bool,
        followed_at: Option<&str>,
    ) -> AppResult<SharedPage> {
        let request_id = Uuid::new_v4().to_string();
        let mut request = PeerRequest::GetPage {
            request_id: request_id.clone(),
            requester_id: identity.id.clone(),
            requester_public_key: identity.public_key.clone(),
            owner_id: owner_id.to_string(),
            page_id: page_id.to_string(),
            timestamp: chrono::Utc::now().timestamp(),
            follows_owner,
            followed_at: followed_at.unwrap_or_default().to_string(),
            signature: String::new(),
        };
        let signature = identity.sign(request.canonical().as_bytes())?;
        request.set_signature(signature);

        let mut bytes = serde_json::to_vec(&request)?;
        bytes.push(b'\n');
        let (response, peer_public_key) = self.exchange(owner_id, bytes).await?;
        match response {
            PeerResponse::Page {
                request_id: response_id,
                page,
                server_public_key,
                signature,
            } => {
                if response_id != request_id {
                    return Err(AppError::Unsupported(
                        "réponse pair-à-pair incohérente".to_string(),
                    ));
                }
                if server_public_key != peer_public_key {
                    return Err(AppError::Unsupported(
                        "le pair a utilisé une autre clé publique".to_string(),
                    ));
                }
                let message = page_response_message(&response_id, &page)?;
                if !verify_signature(&server_public_key, message.as_bytes(), &signature) {
                    return Err(AppError::Unsupported(
                        "signature de page pair-à-pair invalide".to_string(),
                    ));
                }
                if page.owner_id != owner_id || page.page_id != page_id {
                    return Err(AppError::Unsupported(
                        "le pair a renvoyé une autre page".to_string(),
                    ));
                }
                page.validate()?;
                Ok(page)
            }
            PeerResponse::Error {
                request_id: response_id,
                message,
            } => {
                if !response_id.is_empty() && response_id != request_id {
                    return Err(AppError::Unsupported(
                        "réponse pair-à-pair incohérente".to_string(),
                    ));
                }
                Err(AppError::NotFound(message))
            }
            _ => Err(AppError::Unsupported(
                "réponse pair-à-pair inattendue".to_string(),
            )),
        }
    }

    /// Récupère les interactions agrégées d'une page auprès de son propriétaire.
    pub async fn fetch_interactions(
        &self,
        identity: &UserIdentity,
        owner_id: &str,
        page_id: &str,
        requester_name: &str,
        follows_owner: bool,
        followed_at: Option<&str>,
    ) -> AppResult<PageInteractions> {
        self.interaction_request(
            identity,
            owner_id,
            page_id,
            InteractionAction::Sync,
            "",
            requester_name,
            follows_owner,
            followed_at,
        )
        .await
    }

    /// Envoie une interaction signée au propriétaire d'une page.
    #[allow(clippy::too_many_arguments)]
    pub async fn send_interaction(
        &self,
        identity: &UserIdentity,
        owner_id: &str,
        page_id: &str,
        action: InteractionAction,
        content: &str,
        requester_name: &str,
        follows_owner: bool,
        followed_at: Option<&str>,
    ) -> AppResult<PageInteractions> {
        self.interaction_request(
            identity,
            owner_id,
            page_id,
            action,
            content,
            requester_name,
            follows_owner,
            followed_at,
        )
        .await
    }

    /// Liste les sessions live hébergées par un pair.
    pub async fn fetch_live_sessions(
        &self,
        identity: &UserIdentity,
        broadcaster_id: &str,
    ) -> AppResult<Vec<LiveSessionInfo>> {
        let request_id = Uuid::new_v4().to_string();
        let mut request = PeerRequest::LiveSessionList {
            request_id: request_id.clone(),
            requester_id: identity.id.clone(),
            requester_public_key: identity.public_key.clone(),
            timestamp: chrono::Utc::now().timestamp(),
            signature: String::new(),
        };
        let signature = identity.sign(request.canonical().as_bytes())?;
        request.set_signature(signature);
        let mut bytes = serde_json::to_vec(&request)?;
        bytes.push(b'\n');
        let (response, peer_public_key) = self.exchange(broadcaster_id, bytes).await?;
        match response {
            PeerResponse::LiveSessionList {
                request_id: response_id,
                sessions,
                server_public_key,
                signature,
            } => {
                if response_id != request_id {
                    return Err(AppError::Unsupported(
                        "réponse de sessions live incohérente".to_string(),
                    ));
                }
                if server_public_key != peer_public_key {
                    return Err(AppError::Unsupported(
                        "le pair a utilisé une autre clé publique".to_string(),
                    ));
                }
                let message = live_session_list_message(&response_id, &sessions)?;
                if !verify_signature(&server_public_key, message.as_bytes(), &signature) {
                    return Err(AppError::Unsupported(
                        "signature de sessions live invalide".to_string(),
                    ));
                }
                Ok(sessions
                    .into_iter()
                    .filter(|session| session.broadcaster_id == broadcaster_id)
                    .collect())
            }
            PeerResponse::Error {
                request_id: response_id,
                message,
            } => {
                if !response_id.is_empty() && response_id != request_id {
                    return Err(AppError::Unsupported(
                        "réponse de sessions live incohérente".to_string(),
                    ));
                }
                Err(AppError::NotFound(message))
            }
            _ => Err(AppError::Unsupported(
                "réponse de sessions live inattendue".to_string(),
            )),
        }
    }

    /// Rejoint une session live hébergée par un pair.
    pub async fn join_live_session(
        &self,
        identity: &UserIdentity,
        broadcaster_id: &str,
        session_id: &str,
    ) -> AppResult<(LiveSessionInfo, String)> {
        let request_id = Uuid::new_v4().to_string();
        let mut request = PeerRequest::LiveSessionJoin {
            request_id: request_id.clone(),
            requester_id: identity.id.clone(),
            requester_public_key: identity.public_key.clone(),
            session_id: session_id.to_string(),
            broadcaster_id: broadcaster_id.to_string(),
            timestamp: chrono::Utc::now().timestamp(),
            signature: String::new(),
        };
        let signature = identity.sign(request.canonical().as_bytes())?;
        request.set_signature(signature);
        let mut bytes = serde_json::to_vec(&request)?;
        bytes.push(b'\n');
        let (response, peer_public_key) = self.exchange(broadcaster_id, bytes).await?;
        match response {
            PeerResponse::LiveSessionJoined {
                request_id: response_id,
                session_id: joined_session,
                broadcaster_id: joined_broadcaster,
                broadcaster_name,
                broadcaster_public_key,
                title,
                server_public_key,
                signature,
            } => {
                if response_id != request_id {
                    return Err(AppError::Unsupported(
                        "réponse de session live incohérente".to_string(),
                    ));
                }
                if server_public_key != peer_public_key || broadcaster_public_key != peer_public_key
                {
                    return Err(AppError::Unsupported(
                        "le pair a utilisé une autre clé publique".to_string(),
                    ));
                }
                if joined_session != session_id || joined_broadcaster != broadcaster_id {
                    return Err(AppError::Unsupported(
                        "le pair a renvoyé une autre session".to_string(),
                    ));
                }
                let message = live_session_joined_message(
                    &response_id,
                    &joined_session,
                    &joined_broadcaster,
                    &broadcaster_name,
                    &broadcaster_public_key,
                    &title,
                );
                if !verify_signature(&server_public_key, message.as_bytes(), &signature) {
                    return Err(AppError::Unsupported(
                        "signature de session live invalide".to_string(),
                    ));
                }
                Ok((
                    LiveSessionInfo {
                        session_id: joined_session,
                        broadcaster_id: joined_broadcaster,
                        broadcaster_name,
                        title,
                        created_at: chrono::Utc::now().to_rfc3339(),
                        viewer_count: 0,
                    },
                    broadcaster_public_key,
                ))
            }
            PeerResponse::Error {
                request_id: response_id,
                message,
            } => {
                if !response_id.is_empty() && response_id != request_id {
                    return Err(AppError::Unsupported(
                        "réponse de session live incohérente".to_string(),
                    ));
                }
                Err(AppError::NotFound(message))
            }
            _ => Err(AppError::Unsupported(
                "réponse de session live inattendue".to_string(),
            )),
        }
    }

    /// Envoie un signal WebRTC signé à un pair pour une session live.
    pub async fn send_live_signal(
        &self,
        identity: &UserIdentity,
        target_id: &str,
        session_id: &str,
        payload: &LiveSignalPayload,
    ) -> AppResult<()> {
        let payload = serde_json::to_string(payload)?;
        if payload.len() > 48 * 1024 {
            return Err(AppError::Validation(
                "signal WebRTC trop volumineux".to_string(),
            ));
        }
        let request_id = Uuid::new_v4().to_string();
        let mut request = PeerRequest::LiveSignal {
            request_id: request_id.clone(),
            requester_id: identity.id.clone(),
            requester_public_key: identity.public_key.clone(),
            session_id: session_id.to_string(),
            target_id: target_id.to_string(),
            payload,
            timestamp: chrono::Utc::now().timestamp(),
            signature: String::new(),
        };
        let signature = identity.sign(request.canonical().as_bytes())?;
        request.set_signature(signature);
        let mut bytes = serde_json::to_vec(&request)?;
        bytes.push(b'\n');
        let (response, peer_public_key) = self.exchange(target_id, bytes).await?;
        match response {
            PeerResponse::LiveSignalAck {
                request_id: response_id,
                server_public_key,
                signature,
            } => {
                if response_id != request_id {
                    return Err(AppError::Unsupported(
                        "accusé de signal live incohérent".to_string(),
                    ));
                }
                if server_public_key != peer_public_key {
                    return Err(AppError::Unsupported(
                        "le pair a utilisé une autre clé publique".to_string(),
                    ));
                }
                let message = live_signal_ack_message(&response_id);
                if !verify_signature(&server_public_key, message.as_bytes(), &signature) {
                    return Err(AppError::Unsupported(
                        "signature d'accusé de signal live invalide".to_string(),
                    ));
                }
                Ok(())
            }
            PeerResponse::Error {
                request_id: response_id,
                message,
            } => {
                if !response_id.is_empty() && response_id != request_id {
                    return Err(AppError::Unsupported(
                        "accusé de signal live incohérent".to_string(),
                    ));
                }
                Err(AppError::NotFound(message))
            }
            _ => Err(AppError::Unsupported(
                "accusé de signal live inattendu".to_string(),
            )),
        }
    }

    #[allow(clippy::too_many_arguments)]
    async fn interaction_request(
        &self,
        identity: &UserIdentity,
        owner_id: &str,
        page_id: &str,
        action: InteractionAction,
        content: &str,
        requester_name: &str,
        follows_owner: bool,
        followed_at: Option<&str>,
    ) -> AppResult<PageInteractions> {
        let request_id = Uuid::new_v4().to_string();
        let mut request = PeerRequest::Interaction {
            request_id: request_id.clone(),
            requester_id: identity.id.clone(),
            requester_public_key: identity.public_key.clone(),
            requester_name: requester_name.trim().chars().take(120).collect(),
            owner_id: owner_id.to_string(),
            page_id: page_id.to_string(),
            timestamp: chrono::Utc::now().timestamp(),
            follows_owner,
            followed_at: followed_at.unwrap_or_default().to_string(),
            action,
            content: content.to_string(),
            signature: String::new(),
        };
        let signature = identity.sign(request.canonical().as_bytes())?;
        request.set_signature(signature);
        let mut bytes = serde_json::to_vec(&request)?;
        bytes.push(b'\n');
        let (response, peer_public_key) = self.exchange(owner_id, bytes).await?;
        match response {
            PeerResponse::Interactions {
                request_id: response_id,
                interactions,
                server_public_key,
                signature,
            } => {
                if response_id != request_id {
                    return Err(AppError::Unsupported(
                        "réponse d'interactions incohérente".to_string(),
                    ));
                }
                if server_public_key != peer_public_key {
                    return Err(AppError::Unsupported(
                        "le pair a utilisé une autre clé publique".to_string(),
                    ));
                }
                let message = interactions_response_message(&response_id, &interactions)?;
                if !verify_signature(&server_public_key, message.as_bytes(), &signature) {
                    return Err(AppError::Unsupported(
                        "signature d'interactions pair-à-pair invalide".to_string(),
                    ));
                }
                Ok(interactions)
            }
            PeerResponse::Error {
                request_id: response_id,
                message,
            } => {
                if !response_id.is_empty() && response_id != request_id {
                    return Err(AppError::Unsupported(
                        "réponse pair-à-pair incohérente".to_string(),
                    ));
                }
                Err(AppError::NotFound(message))
            }
            _ => Err(AppError::Unsupported(
                "réponse pair-à-pair inattendue".to_string(),
            )),
        }
    }

    /// Récupère le blob de sauvegarde chiffré partagé par un pair, fragment par fragment.
    pub async fn fetch_backup(
        &self,
        identity: &UserIdentity,
        owner_id: &str,
    ) -> AppResult<Vec<u8>> {
        let mut blob: Vec<u8> = Vec::new();
        let mut offset: u64 = 0;
        loop {
            let request_id = Uuid::new_v4().to_string();
            let mut request = PeerRequest::BackupPull {
                request_id: request_id.clone(),
                requester_id: identity.id.clone(),
                requester_public_key: identity.public_key.clone(),
                offset,
                timestamp: chrono::Utc::now().timestamp(),
                signature: String::new(),
            };
            let signature = identity.sign(request.canonical().as_bytes())?;
            request.set_signature(signature);
            let mut bytes = serde_json::to_vec(&request)?;
            bytes.push(b'\n');

            let (response, peer_public_key) = self.exchange(owner_id, bytes).await?;
            match response {
                PeerResponse::BackupChunk {
                    request_id: response_id,
                    offset: chunk_offset,
                    total,
                    data,
                    server_public_key,
                    signature,
                } => {
                    if response_id != request_id {
                        return Err(AppError::Unsupported(
                            "réponse de sauvegarde incohérente".to_string(),
                        ));
                    }
                    if server_public_key != peer_public_key {
                        return Err(AppError::Unsupported(
                            "le pair a utilisé une autre clé publique".to_string(),
                        ));
                    }
                    if total > MAX_BACKUP_BYTES {
                        return Err(AppError::Validation(
                            "sauvegarde distante trop volumineuse".to_string(),
                        ));
                    }
                    let message = backup_chunk_message(&response_id, chunk_offset, total, &data);
                    if !verify_signature(&server_public_key, message.as_bytes(), &signature) {
                        return Err(AppError::Unsupported(
                            "signature de sauvegarde invalide".to_string(),
                        ));
                    }
                    if chunk_offset != offset {
                        return Err(AppError::Unsupported(
                            "fragment de sauvegarde désordonné".to_string(),
                        ));
                    }
                    let chunk = base64::engine::general_purpose::STANDARD
                        .decode(data.as_bytes())
                        .map_err(|_| {
                            AppError::Unsupported("fragment de sauvegarde invalide".to_string())
                        })?;
                    blob.extend_from_slice(&chunk);
                    offset = offset.saturating_add(chunk.len() as u64);
                    if blob.len() as u64 > MAX_BACKUP_BYTES {
                        return Err(AppError::Validation(
                            "sauvegarde distante trop volumineuse".to_string(),
                        ));
                    }
                    if total == 0 || offset >= total {
                        break;
                    }
                    if chunk.is_empty() {
                        return Err(AppError::Unsupported(
                            "transfert de sauvegarde interrompu".to_string(),
                        ));
                    }
                }
                PeerResponse::Error {
                    request_id: response_id,
                    message,
                } => {
                    if !response_id.is_empty() && response_id != request_id {
                        return Err(AppError::Unsupported(
                            "réponse de sauvegarde incohérente".to_string(),
                        ));
                    }
                    return Err(AppError::NotFound(message));
                }
                _ => {
                    return Err(AppError::Unsupported(
                        "réponse de sauvegarde inattendue".to_string(),
                    ))
                }
            }
        }
        Ok(blob)
    }

    async fn exchange(
        &self,
        owner_id: &str,
        mut bytes: Vec<u8>,
    ) -> AppResult<(PeerResponse, String)> {
        let (address, peer_public_key) = self.wait_for_peer(owner_id).await.ok_or_else(|| {
            AppError::Unsupported(format!("pair {owner_id} introuvable sur le réseau local"))
        })?;
        if bytes.len() > MAX_MESSAGE_BYTES {
            return Err(AppError::Validation(
                "requête pair-à-pair trop volumineuse".to_string(),
            ));
        }
        if !bytes.ends_with(b"\n") {
            bytes.push(b'\n');
        }

        let stream = timeout(NETWORK_TIMEOUT, TcpStream::connect(address))
            .await
            .map_err(|_| {
                AppError::Unsupported("délai de connexion au pair dépassé".to_string())
            })??;
        stream.set_nodelay(true)?;
        let (reader, writer) = stream.into_split();
        let mut writer = BufWriter::new(writer);
        timeout(NETWORK_TIMEOUT, writer.write_all(&bytes))
            .await
            .map_err(|_| AppError::Unsupported("délai d'envoi au pair dépassé".to_string()))??;
        timeout(NETWORK_TIMEOUT, writer.flush())
            .await
            .map_err(|_| AppError::Unsupported("délai d'envoi au pair dépassé".to_string()))??;

        let mut reader = BufReader::new(reader);
        let mut line = String::new();
        let read = timeout(NETWORK_TIMEOUT, reader.read_line(&mut line))
            .await
            .map_err(|_| AppError::Unsupported("délai de réponse du pair dépassé".to_string()))??;
        if read == 0 {
            return Err(AppError::Unsupported(
                "le pair a fermé la connexion".to_string(),
            ));
        }
        if line.len() > MAX_MESSAGE_BYTES {
            return Err(AppError::Validation(
                "réponse pair-à-pair trop volumineuse".to_string(),
            ));
        }
        Ok((serde_json::from_str(line.trim())?, peer_public_key))
    }

    fn accept_request_id(&self, request_id: &str) -> bool {
        let Ok(mut seen) = self.inner.seen_requests.lock() else {
            return false;
        };
        seen.retain(|_, seen_at| {
            seen_at.elapsed() <= Duration::from_secs(MAX_CLOCK_SKEW_SECONDS as u64)
        });
        if seen.contains_key(request_id) {
            return false;
        }
        if seen.len() >= 1024 {
            seen.clear();
        }
        seen.insert(request_id.to_string(), Instant::now());
        true
    }

    async fn wait_for_peer(&self, peer_id: &str) -> Option<(SocketAddr, String)> {
        for _ in 0..8 {
            if let Some(endpoint) = self.peer_endpoint(peer_id) {
                return Some(endpoint);
            }
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
        self.peer_endpoint(peer_id)
    }

    fn peer_endpoint(&self, peer_id: &str) -> Option<(SocketAddr, String)> {
        let now = Instant::now();
        let mut peers = self.inner.peers.lock().ok()?;
        peers.retain(|_, record| now.duration_since(record.seen) <= PEER_TTL);
        let record = peers
            .get(peer_id)
            .or_else(|| peers.values().find(|record| record.info.user_id == peer_id))?;
        let ip = record.info.address.parse::<IpAddr>().ok()?;
        Some((
            SocketAddr::new(ip, record.info.port),
            record.info.public_key.clone(),
        ))
    }

    fn peer_address(&self, peer_id: &str) -> Option<SocketAddr> {
        self.peer_endpoint(peer_id).map(|(address, _)| address)
    }

    async fn run_listener(&self, app: AppHandle) {
        let listener = match TcpListener::bind(("0.0.0.0", 0)).await {
            Ok(listener) => listener,
            Err(error) => {
                eprintln!("écoute pair-à-pair impossible : {error}");
                self.inner.running.store(false, Ordering::SeqCst);
                return;
            }
        };
        let port = match listener.local_addr() {
            Ok(address) => address.port(),
            Err(error) => {
                eprintln!("adresse d'écoute pair-à-pair illisible : {error}");
                self.inner.running.store(false, Ordering::SeqCst);
                return;
            }
        };
        self.inner.port.store(port, Ordering::SeqCst);
        eprintln!("pair-à-pair local en écoute sur le port {port}");

        while self.inner.running.load(Ordering::SeqCst) {
            match timeout(Duration::from_secs(1), listener.accept()).await {
                Ok(Ok((stream, address))) => {
                    let app = app.clone();
                    tauri::async_runtime::spawn(async move {
                        if let Err(error) = serve_connection(app, stream, address).await {
                            eprintln!(
                                "connexion pair-à-pair depuis {address} interrompue : {error}"
                            );
                        }
                    });
                }
                Ok(Err(error)) => {
                    eprintln!("acceptation pair-à-pair impossible : {error}");
                    self.inner.running.store(false, Ordering::SeqCst);
                    break;
                }
                Err(_) => {}
            }
        }
    }

    async fn run_discovery(&self, app: AppHandle) {
        let socket = match create_discovery_socket().await {
            Ok(socket) => socket,
            Err(error) => {
                eprintln!("découverte pair-à-pair impossible : {error}");
                return;
            }
        };
        if let Err(error) = socket.join_multicast_v4(DISCOVERY_GROUP, Ipv4Addr::UNSPECIFIED) {
            eprintln!("rejoindre le groupe de découverte impossible : {error}");
        }

        let group = SocketAddr::from((DISCOVERY_GROUP, DISCOVERY_PORT));
        let mut last_announce = Instant::now() - DISCOVERY_INTERVAL;
        let mut buffer = [0_u8; 2048];

        while self.inner.running.load(Ordering::SeqCst) {
            if last_announce.elapsed() >= DISCOVERY_INTERVAL {
                last_announce = Instant::now();
                let port = self.inner.port.load(Ordering::SeqCst);
                if port != 0 {
                    let state = app.state::<AppState>();
                    let display_name = state
                        .db
                        .settings_get_all()
                        .map(|settings| settings.profile_name)
                        .unwrap_or_default();
                    let identity = state.identity.get_identity();
                    if let Some(message) =
                        announce_message(port, &self.local_peer_id, &identity, &display_name)
                    {
                        if let Err(error) = socket.send_to(&message, group).await {
                            eprintln!("annonce pair-à-pair impossible : {error}");
                        }
                    }
                }
            }

            match timeout(Duration::from_millis(500), socket.recv_from(&mut buffer)).await {
                Ok(Ok((length, source))) => {
                    self.record_announcement(&buffer[..length], source);
                }
                Ok(Err(error)) => {
                    eprintln!("réception de découverte interrompue : {error}");
                    break;
                }
                Err(_) => {}
            }
        }
    }

    fn record_announcement(&self, bytes: &[u8], source: SocketAddr) {
        let Ok(message) = serde_json::from_slice::<DiscoveryMessage>(bytes) else {
            return;
        };
        let DiscoveryMessage::Announce {
            peer_id,
            user_id,
            display_name,
            public_key,
            port,
            version,
            signature,
        } = message;
        let peer_id = peer_id.trim().to_string();
        let user_id = user_id.trim().to_string();
        if peer_id.is_empty()
            || user_id.is_empty()
            || peer_id.chars().count() > 128
            || user_id.chars().count() > 128
            || port == 0
        {
            return;
        }
        if peer_id == self.local_peer_id {
            return;
        }
        if version != PROTOCOL_VERSION {
            return;
        }
        let announcement = announcement_message(&peer_id, &user_id, &public_key);
        if !verify_signature(&public_key, announcement.as_bytes(), &signature) {
            return;
        }

        let display_name = display_name.trim();
        let display_name = if display_name.is_empty() {
            peer_id.clone()
        } else {
            display_name.chars().take(120).collect()
        };
        let now = Instant::now();
        let info = PeerInfo {
            peer_id: peer_id.clone(),
            user_id,
            display_name,
            public_key: public_key.clone(),
            address: source.ip().to_string(),
            port,
            version,
            last_seen_at: chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            online: true,
            connection_type: "lan".to_string(),
        };

        let Ok(mut peers) = self.inner.peers.lock() else {
            return;
        };
        if let Some(existing) = peers.get(&peer_id) {
            if existing.info.public_key != public_key {
                return;
            }
        } else if peers.len() >= MAX_PEERS {
            return;
        }
        peers.insert(peer_id, PeerRecord { info, seen: now });
    }
}

impl Default for PeerStreamManager {
    fn default() -> Self {
        Self::new(String::new())
    }
}

async fn create_discovery_socket() -> std::io::Result<UdpSocket> {
    let socket = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?;
    socket.set_reuse_address(true)?;
    #[cfg(unix)]
    socket.set_reuse_port(true)?;
    socket.set_multicast_loop_v4(true)?;
    socket.set_nonblocking(true)?;
    socket.bind(&SocketAddr::from((Ipv4Addr::UNSPECIFIED, DISCOVERY_PORT)).into())?;
    let socket: std::net::UdpSocket = socket.into();
    UdpSocket::from_std(socket)
}

fn announcement_message(peer_id: &str, user_id: &str, public_key: &str) -> String {
    format!("vireoplayer-announce|{peer_id}|{user_id}|{public_key}")
}

fn announce_message(
    port: u16,
    peer_id: &str,
    identity: &UserIdentity,
    display_name: &str,
) -> Option<Vec<u8>> {
    let display_name = display_name.trim();
    let display_name = if display_name.is_empty() {
        identity.id.clone()
    } else {
        display_name.chars().take(120).collect()
    };
    let signature = identity
        .sign(announcement_message(peer_id, &identity.id, &identity.public_key).as_bytes())
        .ok()?;
    let message = DiscoveryMessage::Announce {
        peer_id: peer_id.to_string(),
        user_id: identity.id.clone(),
        display_name,
        public_key: identity.public_key.clone(),
        port,
        version: PROTOCOL_VERSION,
        signature,
    };
    serde_json::to_vec(&message).ok()
}

fn page_response_message(request_id: &str, page: &SharedPage) -> AppResult<String> {
    Ok(format!(
        "vireoplayer-page-response|{request_id}|{}",
        serde_json::to_string(page)?
    ))
}

fn interactions_response_message(
    request_id: &str,
    interactions: &PageInteractions,
) -> AppResult<String> {
    Ok(format!(
        "vireoplayer-interactions-response|{request_id}|{}",
        serde_json::to_string(interactions)?
    ))
}

fn live_session_list_message(request_id: &str, sessions: &[LiveSessionInfo]) -> AppResult<String> {
    Ok(format!(
        "vireoplayer-live-list|{request_id}|{}",
        serde_json::to_string(sessions)?
    ))
}

fn live_session_joined_message(
    request_id: &str,
    session_id: &str,
    broadcaster_id: &str,
    broadcaster_name: &str,
    broadcaster_public_key: &str,
    title: &str,
) -> String {
    format!(
        "vireoplayer-live-joined|{request_id}|{broadcaster_public_key}|{session_id}|{broadcaster_id}|{broadcaster_name}|{title}"
    )
}

fn live_signal_ack_message(request_id: &str) -> String {
    format!("vireoplayer-live-signal-ack|{request_id}")
}

fn backup_chunk_message(request_id: &str, offset: u64, total: u64, data: &str) -> String {
    format!("vireoplayer-backup-chunk|{request_id}|{offset}|{total}|{data}")
}

fn serve_backup_chunk(
    app: &AppHandle,
    request_id: &str,
    requester_id: &str,
    offset: u64,
) -> AppResult<PeerResponse> {
    if requester_id.trim().is_empty() || requester_id.chars().count() > 128 {
        return Err(AppError::Validation(
            "identifiant de demandeur invalide".to_string(),
        ));
    }
    let state = app.state::<AppState>();
    let blob = state.share_backup().ok_or_else(|| {
        AppError::NotFound("aucune sauvegarde partagée sur cet appareil".to_string())
    })?;
    let total = blob.len() as u64;
    if total > MAX_BACKUP_BYTES {
        return Err(AppError::Validation(
            "sauvegarde partagée trop volumineuse".to_string(),
        ));
    }
    if offset > total {
        return Err(AppError::Validation(
            "décalage de sauvegarde invalide".to_string(),
        ));
    }
    let start = offset as usize;
    let end = (start + BACKUP_CHUNK_BYTES).min(blob.len());
    let data = base64::engine::general_purpose::STANDARD.encode(&blob[start..end]);
    let identity = state.identity.get_identity();
    let message = backup_chunk_message(request_id, offset, total, &data);
    let signature = identity.sign(message.as_bytes())?;
    Ok(PeerResponse::BackupChunk {
        request_id: request_id.to_string(),
        offset,
        total,
        data,
        server_public_key: identity.public_key,
        signature,
    })
}

async fn serve_connection(app: AppHandle, stream: TcpStream, address: SocketAddr) -> AppResult<()> {
    let (reader, writer) = stream.into_split();
    let mut reader = BufReader::new(reader);
    let mut writer = BufWriter::new(writer);
    let mut line = String::new();
    let read = timeout(NETWORK_TIMEOUT, reader.read_line(&mut line))
        .await
        .map_err(|_| AppError::Unsupported("délai de lecture pair-à-pair dépassé".to_string()))??;
    if read == 0 {
        return Ok(());
    }
    if line.len() > MAX_MESSAGE_BYTES {
        write_response(
            &mut writer,
            &PeerResponse::Error {
                request_id: String::new(),
                message: "requête trop volumineuse".to_string(),
            },
        )
        .await?;
        return Ok(());
    }

    let request = match serde_json::from_str::<PeerRequest>(line.trim()) {
        Ok(request) => request,
        Err(error) => {
            write_response(
                &mut writer,
                &PeerResponse::Error {
                    request_id: String::new(),
                    message: format!("requête invalide : {error}"),
                },
            )
            .await?;
            return Ok(());
        }
    };

    let response = match &request {
        PeerRequest::GetPage {
            request_id,
            requester_id,
            requester_public_key,
            owner_id,
            page_id,
            timestamp,
            follows_owner,
            followed_at,
            signature,
        } => {
            let now = chrono::Utc::now().timestamp();
            let mut error = None;
            if (now - timestamp).abs() > MAX_CLOCK_SKEW_SECONDS {
                error = Some("horodatage de requête expiré".to_string());
            } else if !verify_signature(
                requester_public_key,
                request.canonical().as_bytes(),
                signature,
            ) {
                error = Some("signature de requête invalide".to_string());
            } else if !app
                .state::<AppState>()
                .peer_manager
                .accept_request_id(request_id)
            {
                error = Some("requête pair-à-pair déjà utilisée".to_string());
            }

            if let Some(message) = error {
                PeerResponse::Error {
                    request_id: request_id.clone(),
                    message,
                }
            } else {
                match serve_page(
                    &app,
                    owner_id,
                    page_id,
                    requester_id,
                    requester_public_key,
                    *follows_owner,
                    followed_at,
                ) {
                    Ok(page) => match signed_page_response(&app, request_id, &page) {
                        Ok(response) => response,
                        Err(error) => PeerResponse::Error {
                            request_id: request_id.clone(),
                            message: error.to_string(),
                        },
                    },
                    Err(error) => PeerResponse::Error {
                        request_id: request_id.clone(),
                        message: error.to_string(),
                    },
                }
            }
        }
        PeerRequest::Interaction {
            request_id,
            requester_id,
            requester_public_key,
            requester_name,
            owner_id,
            page_id,
            timestamp,
            follows_owner,
            followed_at,
            action,
            content,
            signature,
        } => {
            let now = chrono::Utc::now().timestamp();
            let mut error = None;
            if (now - timestamp).abs() > MAX_CLOCK_SKEW_SECONDS {
                error = Some("horodatage de requête expiré".to_string());
            } else if !verify_signature(
                requester_public_key,
                request.canonical().as_bytes(),
                signature,
            ) {
                error = Some("signature de requête invalide".to_string());
            } else if !app
                .state::<AppState>()
                .peer_manager
                .accept_request_id(request_id)
            {
                error = Some("requête pair-à-pair déjà utilisée".to_string());
            }

            if let Some(message) = error {
                PeerResponse::Error {
                    request_id: request_id.clone(),
                    message,
                }
            } else {
                match serve_interaction(
                    &app,
                    owner_id,
                    page_id,
                    requester_id,
                    requester_public_key,
                    requester_name,
                    *follows_owner,
                    followed_at,
                    *action,
                    content,
                ) {
                    Ok(interactions) => {
                        match signed_interactions_response(&app, request_id, &interactions) {
                            Ok(response) => response,
                            Err(error) => PeerResponse::Error {
                                request_id: request_id.clone(),
                                message: error.to_string(),
                            },
                        }
                    }
                    Err(error) => PeerResponse::Error {
                        request_id: request_id.clone(),
                        message: error.to_string(),
                    },
                }
            }
        }
        PeerRequest::LiveSessionList {
            request_id,
            requester_id: _,
            requester_public_key,
            timestamp,
            signature,
        } => {
            let now = chrono::Utc::now().timestamp();
            let mut error = None;
            if (now - timestamp).abs() > MAX_CLOCK_SKEW_SECONDS {
                error = Some("horodatage de requête expiré".to_string());
            } else if !verify_signature(
                requester_public_key,
                request.canonical().as_bytes(),
                signature,
            ) {
                error = Some("signature de requête invalide".to_string());
            } else if !app
                .state::<AppState>()
                .peer_manager
                .accept_request_id(request_id)
            {
                error = Some("requête pair-à-pair déjà utilisée".to_string());
            }

            if let Some(message) = error {
                PeerResponse::Error {
                    request_id: request_id.clone(),
                    message,
                }
            } else {
                let sessions = serve_live_session_list(&app);
                match signed_live_session_list(&app, request_id, &sessions) {
                    Ok(response) => response,
                    Err(error) => PeerResponse::Error {
                        request_id: request_id.clone(),
                        message: error.to_string(),
                    },
                }
            }
        }
        PeerRequest::LiveSessionJoin {
            request_id,
            requester_id,
            requester_public_key,
            session_id,
            broadcaster_id,
            timestamp,
            signature,
        } => {
            let now = chrono::Utc::now().timestamp();
            let mut error = None;
            if (now - timestamp).abs() > MAX_CLOCK_SKEW_SECONDS {
                error = Some("horodatage de requête expiré".to_string());
            } else if !verify_signature(
                requester_public_key,
                request.canonical().as_bytes(),
                signature,
            ) {
                error = Some("signature de requête invalide".to_string());
            } else if !app
                .state::<AppState>()
                .peer_manager
                .accept_request_id(request_id)
            {
                error = Some("requête pair-à-pair déjà utilisée".to_string());
            }

            if let Some(message) = error {
                PeerResponse::Error {
                    request_id: request_id.clone(),
                    message,
                }
            } else {
                match serve_live_session_join(
                    &app,
                    requester_id,
                    requester_public_key,
                    session_id,
                    broadcaster_id,
                ) {
                    Ok(session) => match signed_live_session_joined(&app, request_id, &session) {
                        Ok(response) => response,
                        Err(error) => PeerResponse::Error {
                            request_id: request_id.clone(),
                            message: error.to_string(),
                        },
                    },
                    Err(error) => PeerResponse::Error {
                        request_id: request_id.clone(),
                        message: error.to_string(),
                    },
                }
            }
        }
        PeerRequest::LiveSignal {
            request_id,
            requester_id,
            requester_public_key,
            session_id,
            target_id,
            payload,
            timestamp,
            signature,
        } => {
            let now = chrono::Utc::now().timestamp();
            let mut error = None;
            if (now - timestamp).abs() > MAX_CLOCK_SKEW_SECONDS {
                error = Some("horodatage de requête expiré".to_string());
            } else if !verify_signature(
                requester_public_key,
                request.canonical().as_bytes(),
                signature,
            ) {
                error = Some("signature de requête invalide".to_string());
            } else if !app
                .state::<AppState>()
                .peer_manager
                .accept_request_id(request_id)
            {
                error = Some("requête pair-à-pair déjà utilisée".to_string());
            }

            if let Some(message) = error {
                PeerResponse::Error {
                    request_id: request_id.clone(),
                    message,
                }
            } else {
                match serve_live_signal(
                    &app,
                    requester_id,
                    requester_public_key,
                    session_id,
                    target_id,
                    payload,
                ) {
                    Ok(()) => match signed_live_signal_ack(&app, request_id) {
                        Ok(response) => response,
                        Err(error) => PeerResponse::Error {
                            request_id: request_id.clone(),
                            message: error.to_string(),
                        },
                    },
                    Err(error) => PeerResponse::Error {
                        request_id: request_id.clone(),
                        message: error.to_string(),
                    },
                }
            }
        }
        PeerRequest::BackupPull {
            request_id,
            requester_id,
            requester_public_key,
            offset,
            timestamp,
            signature,
        } => {
            let now = chrono::Utc::now().timestamp();
            let mut error = None;
            if (now - timestamp).abs() > MAX_CLOCK_SKEW_SECONDS {
                error = Some("horodatage de requête expiré".to_string());
            } else if !verify_signature(
                requester_public_key,
                request.canonical().as_bytes(),
                signature,
            ) {
                error = Some("signature de requête invalide".to_string());
            } else if !app
                .state::<AppState>()
                .peer_manager
                .accept_request_id(request_id)
            {
                error = Some("requête pair-à-pair déjà utilisée".to_string());
            }

            if let Some(message) = error {
                PeerResponse::Error {
                    request_id: request_id.clone(),
                    message,
                }
            } else {
                match serve_backup_chunk(&app, request_id, requester_id, *offset) {
                    Ok(response) => response,
                    Err(error) => PeerResponse::Error {
                        request_id: request_id.clone(),
                        message: error.to_string(),
                    },
                }
            }
        }
    };

    write_response(&mut writer, &response).await?;
    eprintln!("requête pair-à-pair traitée pour {address}");
    Ok(())
}

fn signed_interactions_response(
    app: &AppHandle,
    request_id: &str,
    interactions: &PageInteractions,
) -> AppResult<PeerResponse> {
    let state = app.state::<AppState>();
    let identity = state.identity.get_identity();
    let message = interactions_response_message(request_id, interactions)?;
    let signature = identity.sign(message.as_bytes())?;
    Ok(PeerResponse::Interactions {
        request_id: request_id.to_string(),
        interactions: interactions.clone(),
        server_public_key: identity.public_key,
        signature,
    })
}

fn signed_page_response(
    app: &AppHandle,
    request_id: &str,
    page: &SharedPage,
) -> AppResult<PeerResponse> {
    let state = app.state::<AppState>();
    let identity = state.identity.get_identity();
    let message = page_response_message(request_id, page)?;
    let signature = identity.sign(message.as_bytes())?;
    Ok(PeerResponse::Page {
        request_id: request_id.to_string(),
        page: page.clone(),
        server_public_key: identity.public_key,
        signature,
    })
}

fn serve_live_session_list(app: &AppHandle) -> Vec<LiveSessionInfo> {
    app.state::<AppState>().live_sessions.list_sessions()
}

fn signed_live_session_list(
    app: &AppHandle,
    request_id: &str,
    sessions: &[LiveSessionInfo],
) -> AppResult<PeerResponse> {
    let state = app.state::<AppState>();
    let identity = state.identity.get_identity();
    let message = live_session_list_message(request_id, sessions)?;
    let signature = identity.sign(message.as_bytes())?;
    Ok(PeerResponse::LiveSessionList {
        request_id: request_id.to_string(),
        sessions: sessions.to_vec(),
        server_public_key: identity.public_key,
        signature,
    })
}

fn serve_live_session_join(
    app: &AppHandle,
    viewer_id: &str,
    viewer_public_key: &str,
    session_id: &str,
    broadcaster_id: &str,
) -> AppResult<LiveSessionInfo> {
    if viewer_id.trim().is_empty() || viewer_id.chars().count() > 128 {
        return Err(AppError::Validation(
            "identifiant de spectateur invalide".to_string(),
        ));
    }
    let state = app.state::<AppState>();
    let session = state
        .live_sessions
        .session_info(session_id)
        .ok_or_else(|| AppError::NotFound("session live introuvable".to_string()))?;
    if session.broadcaster_id != broadcaster_id {
        return Err(AppError::NotFound("session live introuvable".to_string()));
    }
    state.live_sessions.join_session(
        session_id,
        viewer_id.to_string(),
        viewer_public_key.to_string(),
    )
}

fn signed_live_session_joined(
    app: &AppHandle,
    request_id: &str,
    session: &LiveSessionInfo,
) -> AppResult<PeerResponse> {
    let state = app.state::<AppState>();
    let identity = state.identity.get_identity();
    let message = live_session_joined_message(
        request_id,
        &session.session_id,
        &session.broadcaster_id,
        &session.broadcaster_name,
        &identity.public_key,
        &session.title,
    );
    let signature = identity.sign(message.as_bytes())?;
    Ok(PeerResponse::LiveSessionJoined {
        request_id: request_id.to_string(),
        session_id: session.session_id.clone(),
        broadcaster_id: session.broadcaster_id.clone(),
        broadcaster_name: session.broadcaster_name.clone(),
        broadcaster_public_key: identity.public_key.clone(),
        title: session.title.clone(),
        server_public_key: identity.public_key,
        signature,
    })
}

fn serve_live_signal(
    app: &AppHandle,
    from_id: &str,
    from_public_key: &str,
    session_id: &str,
    target_id: &str,
    payload: &str,
) -> AppResult<()> {
    if from_id.trim().is_empty() || from_id.chars().count() > 128 {
        return Err(AppError::Validation(
            "identifiant d'émetteur invalide".to_string(),
        ));
    }
    if session_id.trim().is_empty() || session_id.chars().count() > 128 {
        return Err(AppError::Validation(
            "identifiant de session invalide".to_string(),
        ));
    }
    if target_id.trim().is_empty() || target_id.chars().count() > 128 {
        return Err(AppError::Validation(
            "identifiant de destinataire invalide".to_string(),
        ));
    }
    if payload.len() > 48 * 1024 {
        return Err(AppError::Validation(
            "signal WebRTC trop volumineux".to_string(),
        ));
    }
    let payload: LiveSignalPayload = serde_json::from_str(payload)
        .map_err(|error| AppError::Validation(format!("signal WebRTC invalide : {error}")))?;
    let state = app.state::<AppState>();
    if !state
        .live_sessions
        .can_signal_from(session_id, from_id, from_public_key)
    {
        return Err(AppError::NotFound(
            "émetteur de signal live introuvable".to_string(),
        ));
    }
    if !state.live_sessions.can_signal(session_id, target_id) {
        return Err(AppError::NotFound(
            "destinataire de signal live introuvable".to_string(),
        ));
    }
    state.live_sessions.push_signal(
        session_id,
        target_id,
        LiveSignalEnvelope {
            from_id: from_id.to_string(),
            payload,
        },
    )
}

fn signed_live_signal_ack(app: &AppHandle, request_id: &str) -> AppResult<PeerResponse> {
    let state = app.state::<AppState>();
    let identity = state.identity.get_identity();
    let message = live_signal_ack_message(request_id);
    let signature = identity.sign(message.as_bytes())?;
    Ok(PeerResponse::LiveSignalAck {
        request_id: request_id.to_string(),
        server_public_key: identity.public_key,
        signature,
    })
}

fn friends_page_allowed(follows_owner: bool, key_matches: bool, followed_at: &str) -> bool {
    follows_owner && key_matches && !followed_at.is_empty()
}

fn authorized_page(
    app: &AppHandle,
    owner_id: &str,
    page_id: &str,
    requester_id: &str,
    requester_public_key: &str,
    follows_owner: bool,
    followed_at: &str,
) -> AppResult<UserPage> {
    let state = app.state::<AppState>();
    let page = state
        .db
        .pages_get(page_id)?
        .ok_or_else(|| AppError::NotFound(format!("page {page_id}")))?;
    if page.user_id != owner_id {
        return Err(AppError::NotFound(format!("page {page_id}")));
    }

    let allowed = match page.visibility.as_str() {
        "public" => true,
        "friends" => {
            let follows_requester = state.db.following_get(requester_id)?;
            match follows_requester {
                Some(follow) => {
                    let known_key = follow.public_key.trim();
                    let key_matches = !known_key.is_empty() && known_key == requester_public_key;
                    friends_page_allowed(follows_owner, key_matches, followed_at)
                }
                None => false,
            }
        }
        _ => false,
    };
    if !allowed {
        return Err(AppError::NotFound(format!("page {page_id}")));
    }
    Ok(page)
}

fn serve_page(
    app: &AppHandle,
    owner_id: &str,
    page_id: &str,
    requester_id: &str,
    requester_public_key: &str,
    follows_owner: bool,
    followed_at: &str,
) -> AppResult<SharedPage> {
    let page = authorized_page(
        app,
        owner_id,
        page_id,
        requester_id,
        requester_public_key,
        follows_owner,
        followed_at,
    )?;
    let state = app.state::<AppState>();
    let settings = state.db.settings_get_all()?;
    Ok(SharedPage::from_user_page(&page, &settings.profile_name))
}

#[allow(clippy::too_many_arguments)]
fn serve_interaction(
    app: &AppHandle,
    owner_id: &str,
    page_id: &str,
    requester_id: &str,
    requester_public_key: &str,
    requester_name: &str,
    follows_owner: bool,
    followed_at: &str,
    action: InteractionAction,
    content: &str,
) -> AppResult<PageInteractions> {
    if requester_id.trim().is_empty() || requester_id.chars().count() > 128 {
        return Err(AppError::Validation(
            "identifiant de demandeur invalide".to_string(),
        ));
    }
    let page = authorized_page(
        app,
        owner_id,
        page_id,
        requester_id,
        requester_public_key,
        follows_owner,
        followed_at,
    )?;
    let state = app.state::<AppState>();
    let content = content.trim();
    if matches!(action, InteractionAction::Comment) {
        if content.is_empty() {
            return Err(AppError::Validation(
                "le commentaire ne peut pas être vide".to_string(),
            ));
        }
        if content.chars().count() > MAX_COMMENT_CHARS {
            return Err(AppError::Validation(format!(
                "le commentaire ne peut pas dépasser {MAX_COMMENT_CHARS} caractères"
            )));
        }
    }
    let requester_name = requester_name.trim();
    let requester_name: String = if requester_name.is_empty() {
        requester_id.to_string()
    } else {
        requester_name.chars().take(120).collect()
    };

    match action {
        InteractionAction::Sync => {}
        InteractionAction::Like => state.db.page_like(&page.id, requester_id, true)?,
        InteractionAction::Unlike => state.db.page_like(&page.id, requester_id, false)?,
        InteractionAction::Comment => {
            state
                .db
                .page_comment_add(&page.id, requester_id, &requester_name, content)?;
        }
    }
    build_interactions(&state.db, &page.id, requester_id)
}

fn build_interactions(
    database: &crate::db::Database,
    page_id: &str,
    requester_id: &str,
) -> AppResult<PageInteractions> {
    let likes = database.page_like_count(page_id)?;
    let liked = database.page_liked(page_id, requester_id)?;
    let mut comments = database.page_comments(page_id)?;
    if comments.len() > MAX_INTERACTION_COMMENTS {
        comments.drain(..comments.len() - MAX_INTERACTION_COMMENTS);
    }
    let comments = comments
        .into_iter()
        .map(|comment| InteractionComment {
            mine: comment.user_id == requester_id,
            id: comment.id,
            user_id: comment.user_id,
            author_name: comment.author_name,
            content: comment.content,
            created_at: comment.created_at,
        })
        .collect();
    Ok(PageInteractions {
        likes,
        liked,
        comments,
    })
}

async fn write_response<W>(writer: &mut W, response: &PeerResponse) -> AppResult<()>
where
    W: AsyncWriteExt + Unpin,
{
    let mut bytes = serde_json::to_vec(response)?;
    bytes.push(b'\n');
    writer.write_all(&bytes).await?;
    writer.flush().await?;
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
enum DiscoveryMessage {
    Announce {
        peer_id: String,
        user_id: String,
        display_name: String,
        public_key: String,
        port: u16,
        version: u32,
        signature: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
enum PeerRequest {
    GetPage {
        request_id: String,
        requester_id: String,
        requester_public_key: String,
        owner_id: String,
        page_id: String,
        timestamp: i64,
        follows_owner: bool,
        followed_at: String,
        signature: String,
    },
    Interaction {
        request_id: String,
        requester_id: String,
        requester_public_key: String,
        requester_name: String,
        owner_id: String,
        page_id: String,
        timestamp: i64,
        follows_owner: bool,
        followed_at: String,
        action: InteractionAction,
        content: String,
        signature: String,
    },
    LiveSessionList {
        request_id: String,
        requester_id: String,
        requester_public_key: String,
        timestamp: i64,
        signature: String,
    },
    LiveSessionJoin {
        request_id: String,
        requester_id: String,
        requester_public_key: String,
        session_id: String,
        broadcaster_id: String,
        timestamp: i64,
        signature: String,
    },
    LiveSignal {
        request_id: String,
        requester_id: String,
        requester_public_key: String,
        session_id: String,
        target_id: String,
        payload: String,
        timestamp: i64,
        signature: String,
    },
    BackupPull {
        request_id: String,
        requester_id: String,
        requester_public_key: String,
        offset: u64,
        timestamp: i64,
        signature: String,
    },
}

impl PeerRequest {
    fn set_signature(&mut self, signature: String) {
        match self {
            PeerRequest::GetPage {
                signature: slot, ..
            }
            | PeerRequest::Interaction {
                signature: slot, ..
            }
            | PeerRequest::LiveSessionList {
                signature: slot, ..
            }
            | PeerRequest::LiveSessionJoin {
                signature: slot, ..
            }
            | PeerRequest::LiveSignal {
                signature: slot, ..
            }
            | PeerRequest::BackupPull {
                signature: slot, ..
            } => *slot = signature,
        }
    }

    fn canonical(&self) -> String {
        match self {
            PeerRequest::GetPage {
                request_id,
                requester_id,
                requester_public_key,
                owner_id,
                page_id,
                timestamp,
                follows_owner,
                followed_at,
                ..
            } => format!(
                "vireoplayer-get-page|{request_id}|{requester_id}|{requester_public_key}|{owner_id}|{page_id}|{timestamp}|{follows_owner}|{followed_at}"
            ),
            PeerRequest::Interaction {
                request_id,
                requester_id,
                requester_public_key,
                requester_name,
                owner_id,
                page_id,
                timestamp,
                follows_owner,
                followed_at,
                action,
                content,
                ..
            } => {
                let action = match action {
                    InteractionAction::Sync => "sync",
                    InteractionAction::Like => "like",
                    InteractionAction::Unlike => "unlike",
                    InteractionAction::Comment => "comment",
                };
                format!(
                    "vireoplayer-interaction|{request_id}|{requester_id}|{requester_public_key}|{requester_name}|{owner_id}|{page_id}|{timestamp}|{follows_owner}|{followed_at}|{action}|{content}"
                )
            }
            PeerRequest::LiveSessionList {
                request_id,
                requester_id,
                requester_public_key,
                timestamp,
                ..
            } => format!(
                "vireoplayer-live-list|{request_id}|{requester_id}|{requester_public_key}|{timestamp}"
            ),
            PeerRequest::LiveSessionJoin {
                request_id,
                requester_id,
                requester_public_key,
                session_id,
                broadcaster_id,
                timestamp,
                ..
            } => format!(
                "vireoplayer-live-join|{request_id}|{requester_id}|{requester_public_key}|{session_id}|{broadcaster_id}|{timestamp}"
            ),
            PeerRequest::LiveSignal {
                request_id,
                requester_id,
                requester_public_key,
                session_id,
                target_id,
                payload,
                timestamp,
                ..
            } => format!(
                "vireoplayer-live-signal|{request_id}|{requester_id}|{requester_public_key}|{session_id}|{target_id}|{payload}|{timestamp}"
            ),
            PeerRequest::BackupPull {
                request_id,
                requester_id,
                requester_public_key,
                offset,
                timestamp,
                ..
            } => format!(
                "vireoplayer-backup-pull|{request_id}|{requester_id}|{requester_public_key}|{offset}|{timestamp}"
            ),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
enum PeerResponse {
    Page {
        request_id: String,
        page: SharedPage,
        server_public_key: String,
        signature: String,
    },
    Interactions {
        request_id: String,
        interactions: PageInteractions,
        server_public_key: String,
        signature: String,
    },
    LiveSessionList {
        request_id: String,
        sessions: Vec<LiveSessionInfo>,
        server_public_key: String,
        signature: String,
    },
    LiveSessionJoined {
        request_id: String,
        session_id: String,
        broadcaster_id: String,
        broadcaster_name: String,
        broadcaster_public_key: String,
        title: String,
        server_public_key: String,
        signature: String,
    },
    LiveSignalAck {
        request_id: String,
        server_public_key: String,
        signature: String,
    },
    BackupChunk {
        request_id: String,
        offset: u64,
        total: u64,
        data: String,
        server_public_key: String,
        signature: String,
    },
    Error {
        request_id: String,
        message: String,
    },
}

/// Réponse d'une opération de connexion pair-à-pair
#[derive(Debug, Clone)]
pub struct PeerStreamResponse {
    /// Succès de l'opération
    pub success: bool,
    /// Message descriptif
    pub message: String,
    /// ID de la connexion (si applicable)
    pub connection_id: Option<String>,
}

/// Données d'un chunk de stream
#[derive(Debug, Clone)]
pub struct PeerStreamChunk {
    /// Identifiant du chunk
    pub chunk_id: String,
    /// Horodatage en millisecondes
    pub timestamp: u128,
    /// Données du chunk
    pub data: Vec<u8>,
    /// Durée en millisecondes
    pub duration_ms: u64,
}

/// Informations sur l'état d'une connexion pair-à-pair
#[derive(Debug, Clone)]
pub struct PeerStreamInfo {
    /// ID du peer
    pub peer_id: String,
    /// Statut de la connexion
    pub status: String,
    /// Largeur de bande en Kbps
    pub bandwidth_kbps: u64,
    /// Latence en ms
    pub latency_ms: u64,
    /// Type de connexion
    pub connection_type: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::IdentityManager;

    fn signed_announcement(identity: &UserIdentity, display_name: &str, port: u16) -> Vec<u8> {
        announce_message(port, &identity.id, identity, display_name).expect("annonce signée")
    }

    #[test]
    fn announcement_roundtrip_is_camel_case() {
        let identity = IdentityManager::generate_identity("user-1");
        let bytes = signed_announcement(&identity, "Alice", 4242);
        let json = String::from_utf8(bytes).unwrap();
        assert!(json.contains("\"type\":\"announce\""));
        assert!(json.contains("\"peerId\":\"user-1\""));
        assert!(json.contains("\"displayName\":\"Alice\""));
        assert!(json.contains("\"publicKey\""));
        assert!(json.contains("\"signature\""));
        let parsed: DiscoveryMessage = serde_json::from_str(&json).unwrap();
        assert!(matches!(parsed, DiscoveryMessage::Announce { .. }));
    }

    #[test]
    fn page_request_roundtrip_is_camel_case() {
        let identity = IdentityManager::generate_identity("user-2");
        let mut request = PeerRequest::GetPage {
            request_id: "request-1".to_string(),
            requester_id: "user-2".to_string(),
            requester_public_key: identity.public_key.clone(),
            owner_id: "user-1".to_string(),
            page_id: "page-1".to_string(),
            timestamp: 1_700_000_000,
            follows_owner: true,
            followed_at: "2026-01-01 00:00:00".to_string(),
            signature: String::new(),
        };
        let signature = identity.sign(request.canonical().as_bytes()).unwrap();
        request.set_signature(signature.clone());
        let json = serde_json::to_string(&request).unwrap();
        assert!(json.contains("\"type\":\"get_page\""));
        assert!(json.contains("\"requestId\":\"request-1\""));
        assert!(json.contains("\"ownerId\":\"user-1\""));
        assert!(json.contains("\"requesterPublicKey\""));
        let parsed: PeerRequest = serde_json::from_str(&json).unwrap();
        assert!(verify_signature(
            &identity.public_key,
            parsed.canonical().as_bytes(),
            &signature
        ));
    }

    #[test]
    fn live_signal_request_roundtrip_includes_target() {
        let identity = IdentityManager::generate_identity("viewer-1");
        let mut request = PeerRequest::LiveSignal {
            request_id: "request-live".to_string(),
            requester_id: "viewer-1".to_string(),
            requester_public_key: identity.public_key.clone(),
            session_id: "session-1".to_string(),
            target_id: "broadcaster-1".to_string(),
            payload: "{\"type\":\"offer\",\"sdp\":\"v=0\"}".to_string(),
            timestamp: 1_700_000_000,
            signature: String::new(),
        };
        let signature = identity.sign(request.canonical().as_bytes()).unwrap();
        request.set_signature(signature.clone());
        let json = serde_json::to_string(&request).unwrap();
        assert!(json.contains("\"type\":\"live_signal\""));
        assert!(json.contains("\"targetId\":\"broadcaster-1\""));
        assert!(json.contains("\"sessionId\":\"session-1\""));
        let parsed: PeerRequest = serde_json::from_str(&json).unwrap();
        assert!(parsed.canonical().contains("|session-1|broadcaster-1|"));
        assert!(verify_signature(
            &identity.public_key,
            parsed.canonical().as_bytes(),
            &signature
        ));
    }

    #[test]
    fn interaction_request_roundtrip_is_signed() {
        let identity = IdentityManager::generate_identity("user-2");
        let mut request = PeerRequest::Interaction {
            request_id: "request-9".to_string(),
            requester_id: "user-2".to_string(),
            requester_public_key: identity.public_key.clone(),
            requester_name: "Bob".to_string(),
            owner_id: "user-1".to_string(),
            page_id: "page-1".to_string(),
            timestamp: 1_700_000_000,
            follows_owner: true,
            followed_at: "2026-01-01 00:00:00".to_string(),
            action: InteractionAction::Comment,
            content: "Bonjour | monde".to_string(),
            signature: String::new(),
        };
        let signature = identity.sign(request.canonical().as_bytes()).unwrap();
        request.set_signature(signature.clone());
        let json = serde_json::to_string(&request).unwrap();
        assert!(json.contains("\"type\":\"interaction\""));
        assert!(json.contains("\"action\":\"comment\""));
        assert!(json.contains("\"requesterName\":\"Bob\""));
        let parsed: PeerRequest = serde_json::from_str(&json).unwrap();
        assert!(verify_signature(
            &identity.public_key,
            parsed.canonical().as_bytes(),
            &signature
        ));
        assert_ne!(
            parsed.canonical(),
            request.canonical().replace("Bonjour", "Autre")
        );
    }

    #[test]
    fn builds_limited_interaction_snapshot() {
        let database = crate::db::Database::open(":memory:").unwrap();
        database.page_like("page-1", "user-2", true).unwrap();
        for index in 0..30 {
            database
                .page_comment_add(
                    "page-1",
                    if index == 29 { "user-2" } else { "user-3" },
                    "Auteur",
                    &format!("commentaire {index}"),
                )
                .unwrap();
        }
        let snapshot = build_interactions(&database, "page-1", "user-2").unwrap();
        assert_eq!(snapshot.likes, 1);
        assert!(snapshot.liked);
        assert_eq!(snapshot.comments.len(), MAX_INTERACTION_COMMENTS);
    }

    #[test]
    fn marks_requester_comment_as_mine() {
        let database = crate::db::Database::open(":memory:").unwrap();
        database
            .page_comment_add("page-1", "user-2", "Bob", "Salut")
            .unwrap();
        let snapshot = build_interactions(&database, "page-1", "user-2").unwrap();
        assert_eq!(snapshot.comments.len(), 1);
        assert!(snapshot.comments[0].mine);
        let other = build_interactions(&database, "page-1", "user-3").unwrap();
        assert!(!other.comments[0].mine);
    }

    #[test]
    fn interactions_response_roundtrip_is_camel_case() {
        let interactions = PageInteractions {
            likes: 3,
            liked: true,
            comments: vec![InteractionComment {
                id: "comment-1".to_string(),
                user_id: "user-2".to_string(),
                author_name: "Bob".to_string(),
                content: "Salut".to_string(),
                created_at: "2026-01-01 00:00:00".to_string(),
                mine: true,
            }],
        };
        let json = serde_json::to_string(&interactions).unwrap();
        assert!(json.contains("\"user_id\"") || json.contains("\"userId\""));
        assert!(json.contains("\"authorName\":\"Bob\""));
        let message = interactions_response_message("request-1", &interactions).unwrap();
        assert!(message.starts_with("vireoplayer-interactions-response|request-1|"));
        let parsed: PageInteractions = serde_json::from_str(
            message
                .split_once('|')
                .unwrap()
                .1
                .split_once('|')
                .unwrap()
                .1,
        )
        .unwrap();
        assert_eq!(parsed, interactions);
    }

    #[test]
    fn records_signed_announcements_and_ignores_self() {
        let manager = PeerStreamManager::new("user-1".to_string());
        let source: SocketAddr = "192.168.1.42:45877".parse().unwrap();
        let peer = IdentityManager::generate_identity("user-2");
        manager.record_announcement(&signed_announcement(&peer, "Alice", 41000), source);
        let peers = manager.list_peers();
        assert_eq!(peers.len(), 1);
        assert_eq!(peers[0].display_name, "Alice");
        assert_eq!(peers[0].public_key, peer.public_key);
        assert_eq!(
            manager.peer_address("user-2"),
            Some("192.168.1.42:41000".parse().unwrap())
        );

        let own = IdentityManager::generate_identity("user-1");
        manager.record_announcement(&signed_announcement(&own, "Moi", 41001), source);
        assert_eq!(manager.list_peers().len(), 1);
    }

    #[test]
    fn keeps_peer_id_separate_from_user_id() {
        let manager = PeerStreamManager::new("peer-1".to_string());
        let source: SocketAddr = "192.168.1.42:45877".parse().unwrap();
        let identity = IdentityManager::generate_identity("user-2");
        let bytes = announce_message(41000, "peer-2", &identity, "Alice").unwrap();

        manager.record_announcement(&bytes, source);
        let peers = manager.list_peers();
        assert_eq!(peers.len(), 1);
        assert_eq!(peers[0].peer_id, "peer-2");
        assert_eq!(peers[0].user_id, "user-2");
        assert_eq!(
            manager.peer_address("peer-2"),
            Some("192.168.1.42:41000".parse().unwrap())
        );
        assert_eq!(
            manager.peer_address("user-2"),
            Some("192.168.1.42:41000".parse().unwrap())
        );
    }

    #[test]
    fn rejects_announcements_with_invalid_signature() {
        let manager = PeerStreamManager::new("user-1".to_string());
        let source: SocketAddr = "192.168.1.42:45877".parse().unwrap();
        let peer = IdentityManager::generate_identity("user-2");
        let bytes = signed_announcement(&peer, "Alice", 41000);
        let mut value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        value["signature"] = serde_json::Value::String("00".repeat(64));
        manager.record_announcement(&serde_json::to_vec(&value).unwrap(), source);
        assert!(manager.list_peers().is_empty());
    }

    #[test]
    fn announcement_uses_profile_name_and_falls_back_to_peer_id() {
        let identity = IdentityManager::generate_identity("user-1");
        let json = announce_message(41000, &identity.id, &identity, "Alice").unwrap();
        let parsed: DiscoveryMessage = serde_json::from_slice(&json).unwrap();
        assert!(matches!(
            parsed,
            DiscoveryMessage::Announce { display_name, .. } if display_name == "Alice"
        ));

        let json = announce_message(41000, &identity.id, &identity, "   ").unwrap();
        let parsed: DiscoveryMessage = serde_json::from_slice(&json).unwrap();
        assert!(matches!(
            parsed,
            DiscoveryMessage::Announce { display_name, .. } if display_name == "user-1"
        ));
    }

    #[test]
    fn friends_pages_require_mutual_follow_and_a_known_key() {
        assert!(friends_page_allowed(true, true, "2026-01-01 00:00:00"));
        assert!(!friends_page_allowed(false, true, "2026-01-01 00:00:00"));
        assert!(!friends_page_allowed(true, false, "2026-01-01 00:00:00"));
        assert!(!friends_page_allowed(true, true, ""));
    }

    #[test]
    fn rejects_replayed_request_ids() {
        let manager = PeerStreamManager::new("user-1".to_string());
        assert!(manager.accept_request_id("request-1"));
        assert!(!manager.accept_request_id("request-1"));
        assert!(manager.accept_request_id("request-2"));
    }

    #[test]
    fn ignores_expired_and_unknown_peers() {
        let manager = PeerStreamManager::new("user-1".to_string());
        assert!(manager.peer_address("user-2").is_none());
        assert!(manager.list_peers().is_empty());
    }

    #[test]
    fn creates_joins_and_stops_live_session() {
        let manager = LiveSessionManager::new();
        let session = manager
            .create_session(
                "session-1".to_string(),
                "broadcaster-1".to_string(),
                "Alice".to_string(),
                "public-key".to_string(),
                "Direct du soir".to_string(),
            )
            .unwrap();
        assert_eq!(session.title, "Direct du soir");
        assert_eq!(manager.list_sessions().len(), 1);

        let joined = manager
            .join_session(
                "session-1",
                "viewer-1".to_string(),
                "viewer-key".to_string(),
            )
            .unwrap();
        assert_eq!(joined.viewer_count, 1);
        assert_eq!(
            manager.viewer_ids("session-1"),
            vec!["viewer-1".to_string()]
        );

        manager
            .push_signal(
                "session-1",
                "broadcaster-1",
                LiveSignalEnvelope {
                    from_id: "viewer-1".to_string(),
                    payload: LiveSignalPayload::Offer {
                        sdp: "v=0".to_string(),
                    },
                },
            )
            .unwrap();
        let signals = manager.poll_signals("session-1", "broadcaster-1");
        assert_eq!(signals.len(), 1);
        assert_eq!(signals[0].from_id, "viewer-1");
        assert!(manager
            .poll_signals("session-1", "broadcaster-1")
            .is_empty());
        assert!(manager.poll_signals("session-1", "viewer-1").is_empty());
        assert!(manager.can_signal("session-1", "broadcaster-1"));
        assert!(manager.can_signal("session-1", "viewer-1"));
        assert!(!manager.can_signal("session-1", "viewer-2"));
        assert!(manager.can_signal_from("session-1", "broadcaster-1", "public-key"));
        assert!(manager.can_signal_from("session-1", "viewer-1", "viewer-key"));
        assert!(!manager.can_signal_from("session-1", "viewer-1", "spoofed-key"));
        assert!(!manager.can_signal_from("session-1", "viewer-2", "viewer-key"));

        manager.stop_session("session-1").unwrap();
        assert!(manager.list_sessions().is_empty());

        manager
            .register_joined_session(
                "remote-1",
                "broadcaster-2",
                "broadcaster-key",
                "viewer-1",
                "viewer-key",
            )
            .unwrap();
        assert!(manager.can_signal_from("remote-1", "broadcaster-2", "broadcaster-key"));
        assert!(manager.can_signal("remote-1", "viewer-1"));
        assert!(!manager.can_signal("remote-1", "viewer-2"));
        assert!(!manager.can_signal_from("remote-1", "broadcaster-2", "spoofed-key"));
        manager.stop_session("remote-1").unwrap();
        assert!(!manager.can_signal_from("remote-1", "broadcaster-2", "broadcaster-key"));
    }

    #[test]
    fn rejects_duplicate_and_self_live_sessions() {
        let manager = LiveSessionManager::new();
        manager
            .create_session(
                "session-1".to_string(),
                "broadcaster-1".to_string(),
                "Alice".to_string(),
                "public-key".to_string(),
                "Direct".to_string(),
            )
            .unwrap();
        assert!(manager
            .create_session(
                "session-1".to_string(),
                "broadcaster-1".to_string(),
                "Alice".to_string(),
                "public-key".to_string(),
                "Doublon".to_string(),
            )
            .is_err());
        assert!(manager
            .join_session(
                "session-1",
                "broadcaster-1".to_string(),
                "public-key".to_string(),
            )
            .is_err());
    }

    #[test]
    fn backup_pull_request_roundtrip_is_signed() {
        let identity = IdentityManager::generate_identity("user-2");
        let mut request = PeerRequest::BackupPull {
            request_id: "request-backup".to_string(),
            requester_id: "user-2".to_string(),
            requester_public_key: identity.public_key.clone(),
            offset: 4096,
            timestamp: 1_700_000_000,
            signature: String::new(),
        };
        let signature = identity.sign(request.canonical().as_bytes()).unwrap();
        request.set_signature(signature.clone());
        let json = serde_json::to_string(&request).unwrap();
        assert!(json.contains("\"type\":\"backup_pull\""));
        assert!(json.contains("\"requestId\":\"request-backup\""));
        assert!(json.contains("\"offset\":4096"));
        assert!(json.contains("\"requesterPublicKey\""));
        let parsed: PeerRequest = serde_json::from_str(&json).unwrap();
        assert!(verify_signature(
            &identity.public_key,
            parsed.canonical().as_bytes(),
            &signature
        ));
        assert!(parsed.canonical().contains("|4096|"));
    }
}
