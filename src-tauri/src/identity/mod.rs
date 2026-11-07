use serde::{Deserialize, Serialize};
use uuid::Uuid;
use std::sync::{Arc, Mutex};

/// Identifiant utilisateur unique (généré au premier lancement)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserIdentity {
    pub id: String,
    pub created_at: String,
    pub public_key: String,
    pub private_key: String, // Stocké chiffré localement
    pub qr_code_base64: String, // Pour affichage/echange
    pub is_verified: bool,       // Si l'identité a été vérifiée par un ami
    pub friend_since: Option<String>, // Date de la première connexion ami
    pub recommended_friends: Vec<String>, // IDs des 3 amis recommandés
    pub friends_count: usize,    // Nombre actuel d'amis (max 3)
}

/// Statut de l'identité
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum IdentityStatus {
    Generated,      // Clé générée, pas encore vérifiée
    Verified,       // Vérifié par un ami
    Connected,      // Connecté à un réseau d'amis
    Unknown,        // Identité non reconnue
}

/// Configuration de la vie privée
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PrivacyLevel {
    Private,     // Aucune information partagée
    Friends,     // Uniquement avec amis vérifiés
    Public,      // Partageable via le réseau P2R
}

/// Niveau de confiance
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TrustLevel {
    Unknown,     // Non vérifié
    Low,         // Identifiant correspond, pas de clé publique échangée
    Medium,      // Clé publique échangée via QR code
    High,        // Clé publique vérifiée par échange hors-ligne
    Verified,    // Identité formellement reconnue par le réseau
}

/// Structure pour l'échange de clés entre utilisateurs
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyExchange {
    pub from_user_id: String,
    pub from_public_key: String,
    pub from_qr_code: String,
    pub to_user_id: String,
    pub timestamp: String,
    pub signature: String, // Signature numérique du from_user
}

pub struct IdentityManager {
    inner: Arc<std::sync::Mutex<Option<UserIdentity>>>,
}

impl IdentityManager {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(std::sync::Mutex::new(None)),
        }
    }

    pub fn get_identity(&self) -> UserIdentity {
        let mut guard = self.inner.lock().unwrap();
        if let Some(identity) = guard.as_ref() {
            identity.clone()
        } else {
            // Générer une nouvelle identité simple
            let new_identity = Self::generate_identity();
            *guard = Some(new_identity.clone());
            new_identity
        }
    }

    pub fn get_status(&self) -> IdentityStatus {
        let guard = self.inner.lock().unwrap();
        if guard.is_none() {
            IdentityStatus::Unknown
        } else if guard.as_ref().unwrap().is_verified {
            IdentityStatus::Verified
        } else {
            IdentityStatus::Generated
        }
    }

    pub fn regenerate(&self) -> AppResult<()> {
        let mut guard = self.inner.lock().unwrap();
        *guard = Some(Self::generate_identity());
        Ok(())
    }

    fn generate_identity() -> UserIdentity {
        let id = Uuid::new_v4().to_string();
        let now = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();

        // QR code placeholder - SVG simple
        let qr_svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><rect fill="#fff" width="100" height="100"/><text x="50" y="55" text-anchor="middle" font-size="10" fill="#000">Vireo ID</text></svg>"##;
        let qr_code_base64 = format!("data:image/svg+xml;base64,{}", base64::encode(qr_svg));

        UserIdentity {
            id: Uuid::new_v4().to_string(),
            created_at: chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            public_key: "placeholder-public-key".to_string(),
            private_key: "placeholder-private-key".to_string(),
            qr_code_base64: format!("data:image/svg+xml;base64,{}", base64::encode(qr_svg)),
            is_verified: false,
            friend_since: None,
            recommended_friends: Vec::new(),
            friends_count: 0,
        }
    }
}

impl Default for IdentityManager {
    fn default() -> Self {
        Self::new()
    }
}

pub type AppResult<T> = Result<T, crate::error::AppError>;