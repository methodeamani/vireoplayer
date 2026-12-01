use crate::ai::providers::{SpeechToText, TranscriptionResult, TranscriptionSegment};
use crate::error::{AppError, AppResult};
use std::path::Path;
use whisper_rs::{FullParams, SamplingStrategy, WhisperContextParameters};

/// Modèles Whisper disponibles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhisperModel {
    Tiny,
    TinyEn,
    Base,
    BaseEn,
    Small,
    SmallEn,
    Medium,
    MediumEn,
    LargeV1,
    LargeV2,
    LargeV3,
}

impl WhisperModel {
    pub fn filename(&self) -> &'static str {
        match self {
            WhisperModel::Tiny => "ggml-tiny.bin",
            WhisperModel::TinyEn => "ggml-tiny.en.bin",
            WhisperModel::Base => "ggml-base.bin",
            WhisperModel::BaseEn => "ggml-base.en.bin",
            WhisperModel::Small => "ggml-small.bin",
            WhisperModel::SmallEn => "ggml-small.en.bin",
            WhisperModel::Medium => "ggml-medium.bin",
            WhisperModel::MediumEn => "ggml-medium.en.bin",
            WhisperModel::LargeV1 => "ggml-large-v1.bin",
            WhisperModel::LargeV2 => "ggml-large-v2.bin",
            WhisperModel::LargeV3 => "ggml-large-v3.bin",
        }
    }

    pub fn url(&self) -> &'static str {
        match self {
            WhisperModel::Tiny => "ggml-tiny.bin",
            WhisperModel::TinyEn => "ggml-tiny.en.bin",
            WhisperModel::Base => "ggml-base.bin",
            WhisperModel::BaseEn => "ggml-base.en.bin",
            WhisperModel::Small => "ggml-small.bin",
            WhisperModel::SmallEn => "ggml-small.en.bin",
            WhisperModel::Medium => "ggml-medium.bin",
            WhisperModel::MediumEn => "ggml-medium.en.bin",
            WhisperModel::LargeV1 => "ggml-large-v1.bin",
            WhisperModel::LargeV2 => "ggml-large-v2.bin",
            WhisperModel::LargeV3 => "ggml-large-v3.bin",
        }
    }

    pub fn all() -> &'static [WhisperModel] {
        &[
            WhisperModel::Tiny,
            WhisperModel::TinyEn,
            WhisperModel::Base,
            WhisperModel::BaseEn,
            WhisperModel::Small,
            WhisperModel::SmallEn,
            WhisperModel::Medium,
            WhisperModel::MediumEn,
            WhisperModel::LargeV1,
            WhisperModel::LargeV2,
            WhisperModel::LargeV3,
        ]
    }
}

/// Provider Whisper local pour la reconnaissance vocale (STT).
pub struct WhisperProvider {
    context: whisper_rs::WhisperContext,
    model: WhisperModel,
    provider_id: String,
}

impl WhisperProvider {
    /// Crée un provider Whisper en chargeant le modèle.
    pub fn new(provider_id: String, model: WhisperModel, model_path: &Path) -> AppResult<Self> {
        let ctx = whisper_rs::WhisperContext::new_with_params(
            model_path
                .to_str()
                .ok_or_else(|| AppError::Validation("chemin modèle invalide".to_string()))?,
            WhisperContextParameters::default(),
        )
        .map_err(|e| AppError::Validation(format!("échec chargement Whisper: {e}")))?;

        Ok(Self {
            context: ctx,
            model,
            provider_id,
        })
    }

    /// Télécharge le modèle si absent.
    pub fn ensure_model(model: WhisperModel, models_dir: &Path) -> AppResult<std::path::PathBuf> {
        let filename = model.filename();
        let path = models_dir.join(filename);
        if path.exists() {
            return Ok(path);
        }
        std::fs::create_dir_all(models_dir).map_err(|e| AppError::Io(std::io::Error::other(e)))?;
        let url = format!(
            "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/{}",
            model.url()
        );
        let mut resp = reqwest::blocking::get(&url)
            .map_err(|e| AppError::Validation(format!("téléchargement modèle: {e}")))?;
        if !resp.status().is_success() {
            return Err(AppError::Validation(format!(
                "échec téléchargement modèle (HTTP {})",
                resp.status()
            )));
        }
        let mut file =
            std::fs::File::create(&path).map_err(|e| AppError::Io(std::io::Error::other(e)))?;
        std::io::copy(&mut resp, &mut file).map_err(|e| AppError::Io(std::io::Error::other(e)))?;
        Ok(path)
    }

    fn transcribe_internal(
        &self,
        samples: &[f32],
        language: Option<&str>,
    ) -> AppResult<TranscriptionResult> {
        let mut state = self
            .context
            .create_state()
            .map_err(|e| AppError::Validation(format!("création état Whisper: {e}")))?;
        let mut params = FullParams::new(SamplingStrategy::BeamSearch {
            beam_size: 5,
            patience: -1.0,
        });
        params.set_print_special(false);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(true);
        if let Some(lang) = language {
            params.set_language(Some(lang));
        }
        params.set_translate(false);
        params.set_no_context(true);
        params.set_single_segment(false);

        state
            .full(params, samples)
            .map_err(|e| AppError::Validation(format!("transcription Whisper: {e}")))?;

        let mut segments = Vec::new();
        let mut full_text = String::new();

        for segment in state.as_iter() {
            let text = segment
                .to_str_lossy()
                .map_err(|e| AppError::Validation(format!("texte segment: {e}")))?
                .to_string();
            let start_ts = segment.start_timestamp();
            let end_ts = segment.end_timestamp();
            let start_ms = (start_ts as f64 / 100.0).round() as u64;
            let end_ms = (end_ts as f64 / 100.0).round() as u64;
            segments.push(TranscriptionSegment {
                start_ms,
                end_ms,
                text: text.clone(),
            });
            if !full_text.is_empty() {
                full_text.push(' ');
            }
            full_text.push_str(&text);
        }

        // Détection de langue approximative via l'ID de langue interne
        let lang_id = state.full_lang_id_from_state();
        let language = if lang_id >= 0 {
            Some(lang_id_to_code(lang_id as u32))
        } else {
            None
        };

        Ok(TranscriptionResult {
            text: full_text,
            language,
            segments,
        })
    }
}

impl SpeechToText for WhisperProvider {
    fn transcribe_file(
        &self,
        path: &str,
        language: Option<&str>,
    ) -> AppResult<TranscriptionResult> {
        let samples = load_audio_file(path)?;
        self.transcribe_internal(&samples, language)
    }

    fn transcribe_pcm(
        &self,
        samples: &[i16],
        sample_rate: u32,
        language: Option<&str>,
    ) -> AppResult<TranscriptionResult> {
        if sample_rate != 16000 {
            return Err(AppError::Validation(
                "taux d'échantillonnage doit être 16kHz".to_string(),
            ));
        }
        let float_samples: Vec<f32> = samples.iter().map(|&s| s as f32 / 32768.0).collect();
        self.transcribe_internal(&float_samples, language)
    }

    fn supported_languages(&self) -> Vec<String> {
        vec![
            "auto".to_string(),
            "en".to_string(),
            "fr".to_string(),
            "de".to_string(),
            "es".to_string(),
            "it".to_string(),
            "pt".to_string(),
            "ru".to_string(),
            "zh".to_string(),
            "ja".to_string(),
            "ko".to_string(),
        ]
    }
}

/// Charge un fichier audio (wav/mp3/etc.) et resample à 16kHz mono f32.
/// Nécessite ffmpeg/ffprobe dans le PATH.
fn load_audio_file(path: &str) -> AppResult<Vec<f32>> {
    use std::process::Command;
    let output = Command::new("ffmpeg")
        .args(["-i", path, "-f", "f32le", "-ar", "16000", "-ac", "1", "-"])
        .output()
        .map_err(|e| AppError::Validation(format!("ffmpeg introuvable: {e}")))?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        return Err(AppError::Validation(format!("échec ffmpeg: {err}")));
    }
    let bytes = output.stdout;
    let samples: Vec<f32> = bytes
        .chunks_exact(4)
        .map(|chunk| f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
        .collect();
    Ok(samples)
}

/// Convertit un ID de langue Whisper (index interne) en code ISO 639-1 approximatif.
/// Basé sur la table de whisper.cpp (whisper_lang_id).
fn lang_id_to_code(lang_id: u32) -> String {
    // Mapping basé sur whisper.cpp (whisper_lang_id dans whisper.cpp)
    match lang_id {
        0 => "en".to_string(),
        1 => "zh".to_string(),
        2 => "de".to_string(),
        3 => "es".to_string(),
        4 => "ru".to_string(),
        5 => "ko".to_string(),
        6 => "fr".to_string(),
        7 => "ja".to_string(),
        8 => "pt".to_string(),
        9 => "tr".to_string(),
        10 => "pl".to_string(),
        11 => "ca".to_string(),
        12 => "nl".to_string(),
        13 => "ar".to_string(),
        13 => "cs".to_string(), // Note: whisper.cpp has multiple languages, this is approximate
        _ => "auto".to_string(),
    }
}
