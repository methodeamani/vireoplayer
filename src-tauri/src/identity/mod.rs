use std::sync::{Arc, Mutex};

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use percent_encoding::percent_decode_str;
use qrcode::render::svg;
use qrcode::QrCode;
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};
use url::Url;
use uuid::Uuid;

use crate::error::{AppError, AppResult};

/// Identifiant utilisateur unique, associé à une paire de clés Ed25519.
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserIdentity {
    pub id: String,
    pub created_at: String,
    pub public_key: String,
    #[serde(default, skip_serializing)]
    pub private_key: String,
    pub qr_code_base64: String,
    pub is_verified: bool,
    pub friend_since: Option<String>,
    pub recommended_friends: Vec<String>,
    pub friends_count: usize,
}

impl std::fmt::Debug for UserIdentity {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("UserIdentity")
            .field("id", &self.id)
            .field("created_at", &self.created_at)
            .field("public_key", &self.public_key)
            .field("private_key", &"<redacted>")
            .field("qr_code_base64", &"<redacted>")
            .field("is_verified", &self.is_verified)
            .field("friend_since", &self.friend_since)
            .field("recommended_friends", &self.recommended_friends)
            .field("friends_count", &self.friends_count)
            .finish()
    }
}

impl UserIdentity {
    pub fn sign(&self, message: &[u8]) -> AppResult<String> {
        let key_bytes: [u8; 32] = hex::decode(&self.private_key)
            .map_err(|_| AppError::Validation("clé privée invalide".to_string()))?
            .try_into()
            .map_err(|_| AppError::Validation("clé privée invalide".to_string()))?;
        let signing_key = SigningKey::from_bytes(&key_bytes);
        Ok(hex::encode(signing_key.sign(message).to_bytes()))
    }
}

/// Vérifie une signature Ed25519 encodée en hexadécimal.
pub fn verify_signature(public_key: &str, message: &[u8], signature: &str) -> bool {
    let Ok(public_bytes) = hex::decode(public_key) else {
        return false;
    };
    let Ok(public_bytes): Result<[u8; 32], _> = public_bytes.try_into() else {
        return false;
    };
    let Ok(signature_bytes) = hex::decode(signature) else {
        return false;
    };
    let Ok(signature_bytes): Result<[u8; 64], _> = signature_bytes.try_into() else {
        return false;
    };
    let Ok(verifying_key) = VerifyingKey::from_bytes(&public_bytes) else {
        return false;
    };
    verifying_key
        .verify_strict(message, &Signature::from_bytes(&signature_bytes))
        .is_ok()
}

/// Lien d'identité auto-signé, partageable par QR code ou copie.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IdentityLink {
    pub uri: String,
    pub user_id: String,
    pub display_name: String,
    pub public_key: String,
}

const IDENTITY_LINK_HOST: &str = "identity";
const IDENTITY_NAME_LIMIT: usize = 120;
const IDENTITY_ID_LIMIT: usize = 128;

fn identity_link_message(user_id: &str, public_key: &str, display_name: &str) -> String {
    format!("vireoplayer-identity|{user_id}|{public_key}|{display_name}")
}

fn sanitize_display_name(display_name: &str) -> String {
    display_name
        .trim()
        .chars()
        .take(IDENTITY_NAME_LIMIT)
        .collect()
}

fn build_identity_link_uri(
    user_id: &str,
    public_key: &str,
    display_name: &str,
    signature: &str,
) -> AppResult<String> {
    let mut url = Url::parse("vireoplayer://identity/")
        .map_err(|_| AppError::Validation("lien d'identité VireoPlayer invalide".to_string()))?;
    url.path_segments_mut()
        .map_err(|_| AppError::Validation("lien d'identité VireoPlayer invalide".to_string()))?
        .push(user_id);
    {
        let mut query = url.query_pairs_mut();
        query.append_pair("key", public_key);
        if !display_name.is_empty() {
            query.append_pair("name", display_name);
        }
        query.append_pair("sig", signature);
    }
    Ok(url.to_string())
}

/// Construit un lien d'identité signé par la clé privée de l'utilisateur.
pub fn create_identity_link(
    identity: &UserIdentity,
    display_name: &str,
) -> AppResult<IdentityLink> {
    if identity.id.trim().is_empty() || identity.public_key.trim().is_empty() {
        return Err(AppError::Validation("identité incomplète".to_string()));
    }
    let display_name = sanitize_display_name(display_name);
    let message = identity_link_message(&identity.id, &identity.public_key, &display_name);
    let signature = identity.sign(message.as_bytes())?;
    let uri = build_identity_link_uri(
        &identity.id,
        &identity.public_key,
        &display_name,
        &signature,
    )?;
    Ok(IdentityLink {
        uri,
        user_id: identity.id.clone(),
        display_name,
        public_key: identity.public_key.clone(),
    })
}

fn decode_segment(segment: &str) -> AppResult<String> {
    percent_decode_str(segment)
        .decode_utf8()
        .map(|value| value.into_owned())
        .map_err(|_| AppError::Validation("lien d'identité VireoPlayer invalide".to_string()))
}

/// Analyse et vérifie un lien d'identité VireoPlayer auto-signé.
pub fn parse_identity_link(uri: &str) -> AppResult<IdentityLink> {
    let url = Url::parse(uri.trim())
        .map_err(|_| AppError::Validation("lien d'identité VireoPlayer invalide".to_string()))?;
    if url.scheme() != "vireoplayer" || url.host_str() != Some(IDENTITY_LINK_HOST) {
        return Err(AppError::Validation(
            "lien d'identité VireoPlayer invalide".to_string(),
        ));
    }
    let mut segments = url
        .path_segments()
        .ok_or_else(|| AppError::Validation("lien d'identité VireoPlayer invalide".to_string()))?
        .filter(|segment| !segment.is_empty());
    let raw_user_id = segments
        .next()
        .ok_or_else(|| AppError::Validation("lien d'identité VireoPlayer invalide".to_string()))?;
    if segments.next().is_some() {
        return Err(AppError::Validation(
            "lien d'identité VireoPlayer invalide".to_string(),
        ));
    }
    let user_id = decode_segment(raw_user_id)?;
    if user_id.chars().count() > IDENTITY_ID_LIMIT {
        return Err(AppError::Validation(
            "identifiant d'identité trop long".to_string(),
        ));
    }

    let mut public_key = None;
    let mut display_name = String::new();
    let mut signature = None;
    for (key, value) in url.query_pairs() {
        match key.as_ref() {
            "key" => public_key = Some(value.into_owned()),
            "name" => display_name = sanitize_display_name(value.as_ref()),
            "sig" => signature = Some(value.into_owned()),
            _ => {}
        }
    }
    if user_id.trim().is_empty() {
        return Err(AppError::Validation(
            "identifiant d'identité requis".to_string(),
        ));
    }
    let public_key = public_key
        .ok_or_else(|| AppError::Validation("clé publique d'identité requise".to_string()))?;
    let signature = signature
        .ok_or_else(|| AppError::Validation("signature d'identité requise".to_string()))?;
    if public_key.len() != 64 || !public_key.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(AppError::Validation(
            "clé publique d'identité invalide".to_string(),
        ));
    }
    if signature.len() != 128 || !signature.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(AppError::Validation(
            "signature d'identité invalide".to_string(),
        ));
    }
    let message = identity_link_message(&user_id, &public_key, &display_name);
    if !verify_signature(&public_key, message.as_bytes(), &signature) {
        return Err(AppError::Validation(
            "signature d'identité invalide".to_string(),
        ));
    }

    Ok(IdentityLink {
        uri: url.to_string(),
        user_id,
        display_name,
        public_key,
    })
}

/// Statut de l'identité
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum IdentityStatus {
    Generated, // Clé générée, pas encore vérifiée
    Verified,  // Vérifié par un ami
    Connected, // Connecté à un réseau d'amis
    Unknown,   // Identité non reconnue
}

/// Configuration de la vie privée
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PrivacyLevel {
    Private, // Aucune information partagée
    Friends, // Uniquement avec amis vérifiés
    Public,  // Partageable via le réseau P2R
}

/// Niveau de confiance
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TrustLevel {
    Unknown,  // Non vérifié
    Low,      // Identifiant correspond, pas de clé publique échangée
    Medium,   // Clé publique échangée via QR code
    High,     // Clé publique vérifiée par échange hors-ligne
    Verified, // Identité formellement reconnue par le réseau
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
    inner: Arc<Mutex<Option<UserIdentity>>>,
}

impl IdentityManager {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(None)),
        }
    }

    pub fn with_identity(identity: UserIdentity) -> Self {
        Self {
            inner: Arc::new(Mutex::new(Some(identity))),
        }
    }

    pub fn set_identity(&self, identity: UserIdentity) -> AppResult<()> {
        let mut guard = self.inner.lock().map_err(|_| AppError::Lock)?;
        *guard = Some(identity);
        Ok(())
    }

    pub fn get_identity(&self) -> UserIdentity {
        let mut guard = match self.inner.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        if let Some(identity) = guard.as_ref() {
            identity.clone()
        } else {
            let new_identity = Self::generate_identity(&Uuid::new_v4().to_string());
            *guard = Some(new_identity.clone());
            new_identity
        }
    }

    pub fn get_status(&self) -> IdentityStatus {
        let guard = match self.inner.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        match guard.as_ref() {
            None => IdentityStatus::Unknown,
            Some(identity) if identity.is_verified => IdentityStatus::Verified,
            Some(_) => IdentityStatus::Generated,
        }
    }

    pub fn regenerate(&self) -> AppResult<UserIdentity> {
        let mut guard = self.inner.lock().map_err(|_| AppError::Lock)?;
        let id = guard
            .as_ref()
            .map(|identity| identity.id.clone())
            .unwrap_or_else(|| Uuid::new_v4().to_string());
        let identity = Self::generate_identity(&id);
        *guard = Some(identity.clone());
        Ok(identity)
    }

    pub fn generate_identity(id: &str) -> UserIdentity {
        let signing_key = SigningKey::generate(&mut OsRng);
        let public_key = hex::encode(signing_key.verifying_key().to_bytes());
        let private_key = hex::encode(signing_key.to_bytes());
        let message = identity_link_message(id, &public_key, "");
        let signature = hex::encode(signing_key.sign(message.as_bytes()).to_bytes());
        let qr_payload =
            build_identity_link_uri(id, &public_key, "", &signature).unwrap_or_else(|_| {
                format!("vireoplayer://identity/{id}?key={public_key}&sig={signature}")
            });

        UserIdentity {
            id: id.to_string(),
            created_at: chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            public_key,
            private_key,
            qr_code_base64: qr_code_data(&qr_payload),
            is_verified: false,
            friend_since: None,
            recommended_friends: Vec::new(),
            friends_count: 0,
        }
    }
}

fn qr_code_data(payload: &str) -> String {
    let svg = QrCode::new(payload.as_bytes())
        .map(|code| code.render::<svg::Color>().min_dimensions(256, 256).build())
        .unwrap_or_else(|_| {
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><rect fill="#fff" width="100" height="100"/><text x="50" y="55" text-anchor="middle" font-size="8" fill="#000">VireoPlayer ID</text></svg>"##.to_string()
        });
    format!("data:image/svg+xml;base64,{}", STANDARD.encode(svg))
}

impl Default for IdentityManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_real_ed25519_keys_and_signatures() {
        let identity = IdentityManager::generate_identity("user-1");
        assert_eq!(identity.public_key.len(), 64);
        assert_eq!(identity.private_key.len(), 64);
        let message = b"vireoplayer-test";
        let signature = identity.sign(message).unwrap();
        assert!(verify_signature(&identity.public_key, message, &signature));
        assert!(!verify_signature(
            &identity.public_key,
            b"autre",
            &signature
        ));

        let json = serde_json::to_string(&identity).unwrap();
        assert!(json.contains("\"publicKey\""));
        assert!(!json.contains("privateKey"));
    }

    #[test]
    fn identity_link_roundtrip_is_verified() {
        let identity = IdentityManager::generate_identity("user-link");
        let link = create_identity_link(&identity, "Alice").unwrap();
        assert_eq!(link.user_id, "user-link");
        assert_eq!(link.display_name, "Alice");
        assert_eq!(link.public_key, identity.public_key);

        let parsed = parse_identity_link(&link.uri).unwrap();
        assert_eq!(parsed, link);

        let tampered = link.uri.replace("name=Alice", "name=Mallory");
        assert!(parse_identity_link(&tampered).is_err());
    }

    #[test]
    fn rejects_identity_links_with_invalid_shape() {
        assert!(parse_identity_link("https://example.test/identity").is_err());
        assert!(parse_identity_link("vireoplayer://identity/user?key=00&sig=00").is_err());
        assert!(parse_identity_link("vireoplayer://identity/").is_err());
    }

    #[test]
    fn rejects_malformed_signatures() {
        assert!(!verify_signature("zz", b"x", "00"));
        assert!(!verify_signature("00", b"x", "00"));
    }
}
