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
    pub hdr_tone_mapping: bool,

    // Nouveaux champs pour la Phase 7 - Communauté et partage
    pub user_id: String,
    pub profile_name: String,
    pub privacy_level: String, // "public" | "friends" | "private"
    pub share_statistics: bool,
    pub share_playlists: bool,
    pub cloud_storage: String, // "none" | "google_drive" | "dropbox" | "onedrive"

    //Nouveaux champs pour la Phase audio - Égaliseur
    pub equalizer_enabled: bool,
    pub equalizer_preset: String, // "pop", "rock", "classical", "jazz", "custom"
    pub equalizer_bands: [f32; 10], // 10 bandes fréquentielles (20Hz-20kHz)

    // Nouveaux champs pour les recommandations IA
    pub recommendations_enabled: bool, // Activer/désactiver les recommandations IA
    pub recommendations_type: String,  // "content", "social", "mixed"

    // Interface
    #[serde(default)]
    pub ai_menu_expanded: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            language: "en".to_string(),
            default_volume: 80,
            resume_playback: true,
            remember_position: true,
            subtitle_size: 100,
            subtitle_color: "#ffffff".to_string(),
            hardware_acceleration: true,
            hdr_tone_mapping: true,

            // Valeurs par défaut pour la Phase 7
            user_id: "vireoplayer-default-user".to_string(),
            profile_name: "Utilisateur VireoPlayer".to_string(),
            privacy_level: "private".to_string(),
            share_statistics: false,
            share_playlists: true,
            cloud_storage: "none".to_string(),

            // Valeurs par défaut pour l'égalisateur
            equalizer_enabled: false,
            equalizer_preset: "off".to_string(),
            equalizer_bands: [0.0; 10], // Toutes les bandes à 0 (désactivé)

            // Valeurs par défaut pour les recommandations IA
            recommendations_enabled: false,
            recommendations_type: "content".to_string(),

            // Interface
            ai_menu_expanded: false,
        }
    }
}
