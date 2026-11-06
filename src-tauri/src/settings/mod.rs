use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub theme: String,
    pub language: String,
    pub default_volume: i32,
    pub resume_playback: bool,
    pub remember_position: bool,
    pub subtitle_size: i32,
    pub subtitle_color: String,
    pub hardware_acceleration: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            language: "fr".to_string(),
            default_volume: 80,
            resume_playback: true,
            remember_position: true,
            subtitle_size: 100,
            subtitle_color: "#ffffff".to_string(),
            hardware_acceleration: true,
        }
    }
}
