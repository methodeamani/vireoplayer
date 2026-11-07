use serde::{Deserialize, Serialize};

use crate::settings::AppSettings;

pub const BAND_COUNT: usize = 10;

/// Statut de l'égalisateur
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EqualizerStatus {
    pub enabled: bool,
    pub preset: String,
    pub bands: [f32; BAND_COUNT],
    pub sample_rate: u32,
    pub channel_count: u32,
}

/// Préréglages d'égalisateur disponibles
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EqualizerPreset {
    Off,
    Pop,
    Rock,
    Classical,
    Jazz,
    Bass,
    Treble,
    Vocal,
    Custom,
}

impl EqualizerPreset {
    pub fn from_str(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "pop" => Self::Pop,
            "rock" => Self::Rock,
            "classical" => Self::Classical,
            "jazz" => Self::Jazz,
            "bass" => Self::Bass,
            "treble" => Self::Treble,
            "vocal" => Self::Vocal,
            "custom" | "userdefined" => Self::Custom,
            _ => Self::Off,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Pop => "pop",
            Self::Rock => "rock",
            Self::Classical => "classical",
            Self::Jazz => "jazz",
            Self::Bass => "bass",
            Self::Treble => "treble",
            Self::Vocal => "vocal",
            Self::Custom => "custom",
        }
    }

    /// Bandes de gain (dB) associées au préréglage.
    ///
    /// `Custom` conserve les bandes courantes et renvoie `None`.
    pub fn bands(self) -> Option<[f32; BAND_COUNT]> {
        match self {
            Self::Pop => Some([0.5, 0.5, 0.0, 1.0, 1.5, 1.0, 0.5, -0.5, -1.0, -1.0]),
            Self::Rock => Some([1.5, 1.5, 1.0, 0.5, 0.0, -0.5, -1.0, -1.5, -1.0, -0.5]),
            Self::Classical => Some([0.5, 0.5, 0.5, 0.5, 0.0, 0.0, 0.0, 0.5, 0.5, 0.5]),
            Self::Jazz => Some([1.5, 1.0, 0.5, 0.0, -0.5, -1.0, -1.0, -0.5, 0.0, 0.0]),
            Self::Bass => Some([2.0, 2.0, 1.5, 1.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0]),
            Self::Treble => Some([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.5]),
            Self::Vocal => Some([0.5, 0.5, 1.0, 1.5, 1.0, 0.5, -0.5, -1.0, 0.0, 0.0]),
            Self::Off => Some([0.0; BAND_COUNT]),
            Self::Custom => None,
        }
    }
}

impl Default for EqualizerPreset {
    fn default() -> Self {
        Self::Off
    }
}

/// Configuration de l'égalisateur
#[derive(Debug, Clone)]
pub struct EqualizerConfig {
    pub enabled: bool,
    pub preset: EqualizerPreset,
    pub bands: [f32; BAND_COUNT],
}

/// Structure de l'égalisateur du lecteur
pub struct Equalizer {
    /// État actuel
    pub status: EqualizerStatus,
    /// Configuration actuelle
    config: EqualizerConfig,
}

impl Equalizer {
    /// Créer un nouvel égaliseur
    pub fn new() -> Self {
        Self {
            status: EqualizerStatus {
                enabled: false,
                preset: "off".to_string(),
                bands: [0.0; BAND_COUNT],
                sample_rate: 44100,
                channel_count: 2,
            },
            config: EqualizerConfig {
                enabled: false,
                preset: EqualizerPreset::Off,
                bands: [0.0; BAND_COUNT],
            },
        }
    }

    /// Construire l'égaliseur à partir des réglages persistés.
    pub fn from_settings(settings: &AppSettings) -> Self {
        let preset = EqualizerPreset::from_str(&settings.equalizer_preset);
        let bands = match preset {
            EqualizerPreset::Custom => settings.equalizer_bands,
            _ => preset.bands().unwrap_or(settings.equalizer_bands),
        };

        Self {
            status: EqualizerStatus {
                enabled: settings.equalizer_enabled,
                preset: preset.as_str().to_string(),
                bands,
                sample_rate: 44100,
                channel_count: 2,
            },
            config: EqualizerConfig {
                enabled: settings.equalizer_enabled,
                preset,
                bands,
            },
        }
    }

    /// Activer/désactiver l'égalisateur
    pub fn set_enabled(&mut self, enabled: bool) {
        self.status.enabled = enabled;
        self.config.enabled = enabled;
    }

    /// Définir un préréglage
    pub fn set_preset(&mut self, preset: EqualizerPreset) {
        self.config.preset = preset;
        self.status.preset = preset.as_str().to_string();

        if let Some(bands) = preset.bands() {
            self.status.bands = bands;
            self.config.bands = bands;
        }

        let enabled = !matches!(preset, EqualizerPreset::Off);
        self.status.enabled = enabled;
        self.config.enabled = enabled;
    }

    /// Définir une bande spécifique
    pub fn set_band(&mut self, band_index: usize, gain: f32) {
        if band_index < BAND_COUNT {
            let gain = gain.clamp(-20.0, 20.0);
            self.status.bands[band_index] = gain;
            self.config.bands[band_index] = gain;
            self.mark_custom();
        }
    }

    /// Définir toutes les bandes d'un coup.
    pub fn set_bands(&mut self, bands: [f32; BAND_COUNT]) {
        self.status.bands = bands.map(|gain| gain.clamp(-20.0, 20.0));
        self.config.bands = self.status.bands;
        self.mark_custom();
    }

    /// Obtenir la valeur d'une bande
    pub fn get_band(&self, band_index: usize) -> f32 {
        if band_index < BAND_COUNT {
            self.status.bands[band_index]
        } else {
            0.0
        }
    }

    fn mark_custom(&mut self) {
        self.config.preset = EqualizerPreset::Custom;
        self.status.preset = EqualizerPreset::Custom.as_str().to_string();
        self.status.enabled = true;
        self.config.enabled = true;
    }
}

impl Default for Equalizer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_flat_and_disabled() {
        let equalizer = Equalizer::new();
        assert!(!equalizer.status.enabled);
        assert_eq!(equalizer.status.preset, "off");
        assert_eq!(equalizer.status.bands, [0.0; BAND_COUNT]);
    }

    #[test]
    fn preset_enables_equalizer_and_updates_bands() {
        let mut equalizer = Equalizer::new();
        equalizer.set_preset(EqualizerPreset::Rock);

        assert!(equalizer.status.enabled);
        assert_eq!(equalizer.status.preset, "rock");
        assert_eq!(
            equalizer.status.bands,
            EqualizerPreset::Rock.bands().unwrap()
        );
    }

    #[test]
    fn custom_band_switches_to_custom_preset() {
        let mut equalizer = Equalizer::new();
        equalizer.set_band(0, 3.5);

        assert!(equalizer.status.enabled);
        assert_eq!(equalizer.status.preset, "custom");
        assert_eq!(equalizer.get_band(0), 3.5);
    }

    #[test]
    fn gains_are_clamped() {
        let mut equalizer = Equalizer::new();
        equalizer.set_band(2, 99.0);
        equalizer.set_band(3, -99.0);

        assert_eq!(equalizer.get_band(2), 20.0);
        assert_eq!(equalizer.get_band(3), -20.0);
    }

    #[test]
    fn builds_from_settings() {
        let mut settings = AppSettings::default();
        settings.equalizer_enabled = true;
        settings.equalizer_preset = "jazz".to_string();

        let equalizer = Equalizer::from_settings(&settings);
        assert!(equalizer.status.enabled);
        assert_eq!(equalizer.status.preset, "jazz");
        assert_eq!(
            equalizer.status.bands,
            EqualizerPreset::Jazz.bands().unwrap()
        );
    }

    #[test]
    fn custom_settings_keep_persisted_bands() {
        let mut settings = AppSettings::default();
        settings.equalizer_enabled = true;
        settings.equalizer_preset = "custom".to_string();
        settings.equalizer_bands = [1.0, 2.0, 3.0, 4.0, 5.0, -1.0, -2.0, -3.0, -4.0, -5.0];

        let equalizer = Equalizer::from_settings(&settings);
        assert_eq!(equalizer.status.bands, settings.equalizer_bands);
    }

    #[test]
    fn parses_preset_names() {
        assert_eq!(
            EqualizerPreset::from_str("ROCK"),
            EqualizerPreset::Rock
        );
        assert_eq!(
            EqualizerPreset::from_str("userdefined"),
            EqualizerPreset::Custom
        );
        assert_eq!(
            EqualizerPreset::from_str("unknown"),
            EqualizerPreset::Off
        );
    }
}
