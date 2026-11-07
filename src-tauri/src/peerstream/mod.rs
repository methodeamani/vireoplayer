/// Gestionnaire de flux pair-à-pair (peer-to-peer)
#[derive(Debug, Clone)]
pub struct PeerStreamManager {
    /// ID local du peer
    local_peer_id: String,
}

impl PeerStreamManager {
    /// Crée un nouveau gestionnaire de peer
    pub fn new(local_peer_id: String) -> Self {
        Self { local_peer_id }
    }

    /// Obtient l'ID du peer local
    pub fn local_peer_id(&self) -> &str {
        &self.local_peer_id
    }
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