use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub id: i64,
    pub path: String,
    pub title: String,
    pub kind: String,
    pub position_ms: i64,
    pub duration_ms: i64,
    pub played_at: String,
}
