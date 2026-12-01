use crate::ai::providers::{TextToSpeech, TtsResult};
use crate::error::{AppError, AppResult};
use std::path::Path;

/// Modèles de voix Piper disponibles (échantillon).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PiperVoice {
    FrFrGillesLow,
    FrFrSiwisMedium,
    EnUsAmyLow,
    EnUsRyanHigh,
    DeDeThorstenMedium,
    EsEsCrlMedium,
}

impl PiperVoice {
    pub fn model_filename(&self) -> &'static str {
        match self {
            PiperVoice::FrFrGillesLow => "fr_FR-gilles-low.onnx",
            PiperVoice::FrFrSiwisMedium => "fr_FR-siwis-medium.onnx",
            PiperVoice::EnUsAmyLow => "en_US-amy-low.onnx",
            PiperVoice::EnUsRyanHigh => "en_US-ryan-high.onnx",
            PiperVoice::DeDeThorstenMedium => "de_DE-thorsten-medium.onnx",
            PiperVoice::EsEsCrlMedium => "es_ES-crl-medium.onnx",
        }
    }

    pub fn config_filename(&self) -> &'static str {
        match self {
            PiperVoice::FrFrGillesLow => "fr_FR-gilles-low.onnx.json",
            PiperVoice::FrFrSiwisMedium => "fr_FR-siwis-medium.onnx.json",
            PiperVoice::EnUsAmyLow => "en_US-amy-low.onnx.json",
            PiperVoice::EnUsRyanHigh => "en_US-ryan-high.onnx.json",
            PiperVoice::DeDeThorstenMedium => "de_DE-thorsten-medium.onnx.json",
            PiperVoice::EsEsCrlMedium => "es_ES-crl-medium.onnx.json",
        }
    }

    pub fn language(&self) -> &'static str {
        match self {
            PiperVoice::FrFrGillesLow | PiperVoice::FrFrSiwisMedium => "fr",
            PiperVoice::EnUsAmyLow | PiperVoice::EnUsRyanHigh => "en",
            PiperVoice::DeDeThorstenMedium => "de",
            PiperVoice::EsEsCrlMedium => "es",
        }
    }

    pub fn all() -> &'static [PiperVoice] {
        &[
            PiperVoice::FrFrGillesLow,
            PiperVoice::FrFrSiwisMedium,
            PiperVoice::EnUsAmyLow,
            PiperVoice::EnUsRyanHigh,
            PiperVoice::DeDeThorstenMedium,
            PiperVoice::EsEsCrlMedium,
        ]
    }
}

/// Provider Piper local pour la synthèse vocale (TTS).
pub struct PiperProvider {
    voice: PiperVoice,
    provider_id: String,
    piper_binary: std::path::PathBuf,
    model_path: std::path::PathBuf,
    config_path: std::path::PathBuf,
}

impl PiperProvider {
    /// Crée un provider Piper.
    pub fn new(provider_id: String, voice: PiperVoice, piper_dir: &Path) -> AppResult<Self> {
        let piper_binary = piper_dir.join("piper");
        if !piper_binary.exists() {
            return Err(AppError::Validation(
                "binaire piper introuvable (téléchargez piper depuis GitHub releases)".to_string(),
            ));
        }

        let model_path = piper_dir.join(voice.model_filename());
        let config_path = piper_dir.join(voice.config_filename());
        if !model_path.exists() || !config_path.exists() {
            return Err(AppError::Validation(format!(
                "modèle Piper {} introuvable dans {}",
                voice.model_filename(),
                piper_dir.display()
            )));
        }

        Ok(Self {
            voice,
            provider_id,
            piper_binary,
            model_path,
            config_path,
        })
    }

    /// Télécharge le binaire piper et les modèles de voix si absents.
    pub fn ensure_piper(piper_dir: &Path) -> AppResult<()> {
        std::fs::create_dir_all(piper_dir).map_err(|e| AppError::Io(std::io::Error::other(e)))?;
        let binary = piper_dir.join("piper");
        if !binary.exists() {
            // Télécharge piper depuis GitHub releases (version 1.2.0)
            let url = if cfg!(target_os = "linux") {
                "https://github.com/rhasspy/piper/releases/download/v1.2.0/piper_linux_x86_64.tar.gz"
            } else if cfg!(target_os = "macos") {
                "https://github.com/rhasspy/piper/releases/download/v1.2.0/piper_macos_x86_64.tar.gz"
            } else {
                "https://github.com/rhasspy/piper/releases/download/v1.2.0/piper_windows_x86_64.zip"
            };
            download_and_extract_piper(url, piper_dir)?;
        }
        Ok(())
    }

    pub fn ensure_voice(voice: PiperVoice, piper_dir: &Path) -> AppResult<()> {
        let model_path = piper_dir.join(voice.model_filename());
        let config_path = piper_dir.join(voice.config_filename());
        if model_path.exists() && config_path.exists() {
            return Ok(());
        }
        // Télécharge depuis Hugging Face rhasspy/piper-voices
        let base = "https://huggingface.co/rhasspy/piper-voices/resolve/main/";
        let model_url = format!("{}{}", base, voice.model_filename());
        let config_url = format!("{}{}", base, voice.config_filename());
        download_file(&model_url, &model_path)?;
        download_file(&config_url, &config_path)?;
        Ok(())
    }

    /// Synthétise du texte en audio WAV (retourne les samples PCM 16-bit 22050Hz mono).
    pub fn synthesize(&self, text: &str) -> AppResult<TtsResult> {
        use std::process::Command;
        let output = Command::new(&self.piper_binary)
            .args([
                "--model",
                self.model_path.to_str().unwrap(),
                "--config",
                self.config_path.to_str().unwrap(),
                "--output_file",
                "-", // stdout
            ])
            .arg(text)
            .output()
            .map_err(|e| AppError::Validation(format!("piper introuvable: {e}")))?;
        if !output.status.success() {
            let err = String::from_utf8_lossy(&output.stderr);
            return Err(AppError::Validation(format!("échec piper: {err}")));
        }
        // Piper sort du WAV sur stdout. Parse l'en-tête WAV pour extraire les samples PCM.
        let samples = parse_wav_pcm(&output.stdout)?;
        let duration_ms = (samples.len() as f64 / 22050.0 * 1000.0).round() as u64;
        Ok(TtsResult {
            samples,
            sample_rate: 22050,
            duration_ms,
        })
    }
}

impl TextToSpeech for PiperProvider {
    fn synthesize(&self, text: &str) -> AppResult<TtsResult> {
        self.synthesize(text)
    }

    fn supported_languages(&self) -> Vec<String> {
        vec![self.voice.language().to_string()]
    }

    fn sample_rate(&self) -> u32 {
        22050
    }
}

/// Télécharge le binaire piper et l'extrait.
fn download_and_extract_piper(url: &str, dest_dir: &Path) -> AppResult<()> {
    use std::process::Command;
    let archive = if url.ends_with(".tar.gz") {
        "piper.tar.gz"
    } else {
        "piper.zip"
    };
    let archive_path = dest_dir.join(archive);
    download_file(url, &archive_path)?;
    if url.ends_with(".tar.gz") {
        Command::new("tar")
            .args([
                "-xzf",
                archive_path.to_str().unwrap(),
                "-C",
                dest_dir.to_str().unwrap(),
            ])
            .output()
            .map_err(|e| AppError::Io(std::io::Error::other(e)))?;
    } else {
        Command::new("unzip")
            .args([
                "-o",
                archive_path.to_str().unwrap(),
                "-d",
                dest_dir.to_str().unwrap(),
            ])
            .output()
            .map_err(|e| AppError::Io(std::io::Error::other(e)))?;
    }
    // Le binaire piper est à la racine de l'archive
    let piper_src = dest_dir.join("piper");
    if piper_src.exists() {
        std::fs::rename(&piper_src, dest_dir.join("piper")).ok();
    }
    std::fs::remove_file(&archive_path).ok();
    // Rendre exécutable
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = std::fs::metadata(dest_dir.join("piper"))
            .map_err(|e| AppError::Io(e))?
            .permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(dest_dir.join("piper"), perms).map_err(|e| AppError::Io(e))?;
    }
    Ok(())
}

fn download_file(url: &str, dest: &Path) -> AppResult<()> {
    let mut resp = reqwest::blocking::get(url)
        .map_err(|e| AppError::Validation(format!("téléchargement: {e}")))?;
    if !resp.status().is_success() {
        return Err(AppError::Validation(format!(
            "échec téléchargement (HTTP {})",
            resp.status()
        )));
    }
    let mut file =
        std::fs::File::create(dest).map_err(|e| AppError::Io(std::io::Error::other(e)))?;
    std::io::copy(&mut resp, &mut file).map_err(|e| AppError::Io(std::io::Error::other(e)))?;
    Ok(())
}

/// Parse un fichier WAV en mémoire et extrait les samples PCM 16-bit mono.
fn parse_wav_pcm(data: &[u8]) -> AppResult<Vec<i16>> {
    if data.len() < 44 {
        return Err(AppError::Validation("WAV trop court".to_string()));
    }
    // Vérifier l'en-tête RIFF/WAVE
    if &data[0..4] != b"RIFF" || &data[8..12] != b"WAVE" {
        return Err(AppError::Validation("format WAV invalide".to_string()));
    }
    // Trouver le chunk "data"
    let mut offset = 12;
    while offset + 8 <= data.len() {
        let chunk_id = &data[offset..offset + 4];
        let chunk_size = u32::from_le_bytes([
            data[offset + 4],
            data[offset + 5],
            data[offset + 6],
            data[offset + 7],
        ]) as usize;
        if chunk_id == b"data" {
            let audio_data = &data[offset + 8..offset + 8 + chunk_size];
            let samples: Vec<i16> = audio_data
                .chunks_exact(2)
                .map(|chunk| i16::from_le_bytes([chunk[0], chunk[1]]))
                .collect();
            return Ok(samples);
        }
        offset += 8 + chunk_size;
    }
    Err(AppError::Validation(
        "chunk data WAV introuvable".to_string(),
    ))
}
