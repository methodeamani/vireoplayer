use serde::{Deserialize, Serialize};

/// Utilisateur suivi par l'utilisateur local.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FollowingUser {
    pub user_id: String,
    pub display_name: String,
    pub public_key: String,
    pub followed_at: String,
}
