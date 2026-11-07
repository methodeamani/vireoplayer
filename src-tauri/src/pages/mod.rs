use serde::{Deserialize, Serialize};

/// Structure d'une page utilisateur
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserPage {
    pub id: String,
    pub user_id: String,
    pub title: String,
    pub html_content: String,
    pub created_at: String,
    pub visit_count: i64,
    pub is_public: bool,
}

/// Préréglages de visibilité
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PageVisibility {
    Private,    // Uniquement pour l'utilisateur
    Friends,    // Pour les amis et soi-même
    Public,     // Pour tous les utilisateurs de Vireo
}

/// Nouveau type pour créer/modifier une page
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatePageRequest {
    pub title: String,
    pub html_content: String,
    pub visibility: PageVisibility,
}

/// Résultat d'une opération de page
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PageOperationResult {
    Success(UserPage),
    PageNotFound,
    PermissionDenied,
    StorageError(String),
}