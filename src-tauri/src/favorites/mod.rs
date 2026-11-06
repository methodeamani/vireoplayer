use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Favorite {
    pub path: String,
    pub title: String,
    pub kind: String,
    pub added_at: String,
}
