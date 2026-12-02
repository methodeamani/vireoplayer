use crate::ai::providers::{MusicGenerationProvider, MusicGenerationResult};
use crate::error::{AppError, AppResult};
use serde::Deserialize;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

/// Provider de génération musicale via un endpoint HTTP compatible.
///
/// Le endpoint doit accepter POST JSON:
/// { "prompt": "...", "duration": 20, "style": "bright", "model": "..." }
/// et renvoyer soit un JSON { "audio_base64": "..." } soit directement des octets audio.
pub struct HttpMusicProvider {
    endpoint: String,
    api_key: Option<String>,
    model: String,
}

impl HttpMusicProvider {
    pub fn new(endpoint: String, api_key: Option<String>, model: String) -> AppResult<Self> {
        let endpoint = endpoint.trim().trim_end_matches('/').to_string();
        if endpoint.is_empty() {
            return Err(AppError::Validation(
                "endpoint de génération musicale requis".to_string(),
            ));
        }
        Ok(Self {
            endpoint,
            api_key: api_key.filter(|key| !key.trim().is_empty()),
            model: if model.trim().is_empty() {
                "musicgen".to_string()
            } else {
                model.trim().to_string()
            },
        })
    }
}

#[derive(Deserialize)]
struct MusicApiResponse {
    audio_base64: Option<String>,
    path: Option<String>,
}

impl MusicGenerationProvider for HttpMusicProvider {
    fn generate(
        &self,
        prompt: &str,
        duration_sec: u32,
        style: Option<&str>,
        output_dir: &Path,
    ) -> AppResult<MusicGenerationResult> {
        std::fs::create_dir_all(output_dir)?;
        let client = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(300))
            .build()
            .map_err(|e| AppError::Engine(format!("client HTTP: {e}")))?;
        let mut request = client.post(&self.endpoint).json(&serde_json::json!({
            "prompt": prompt,
            "duration": duration_sec.clamp(5, 120),
            "style": style,
            "model": self.model,
        }));
        if let Some(key) = &self.api_key {
            request = request.bearer_auth(key);
        }
        let response = request
            .send()
            .map_err(|e| AppError::Engine(format!("génération musicale: {e}")))?;
        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().unwrap_or_default();
            return Err(AppError::Engine(format!(
                "génération musicale HTTP {status}: {text}"
            )));
        }

        let content_type = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        let bytes = if content_type.contains("application/json") {
            let payload: MusicApiResponse = response
                .json()
                .map_err(|e| AppError::Engine(format!("réponse musicale invalide: {e}")))?;
            if let Some(path) = payload.path {
                let source = Path::new(&path);
                if source.is_file() {
                    std::fs::read(source)?
                } else {
                    return Err(AppError::NotFound(format!(
                        "fichier généré introuvable: {path}"
                    )));
                }
            } else if let Some(b64) = payload.audio_base64 {
                use base64::{engine::general_purpose::STANDARD, Engine as _};
                STANDARD
                    .decode(b64)
                    .map_err(|e| AppError::Engine(format!("audio base64 invalide: {e}")))?
            } else {
                return Err(AppError::Engine(
                    "réponse musicale sans audio_base64 ni path".to_string(),
                ));
            }
        } else {
            response
                .bytes()
                .map_err(|e| AppError::Engine(format!("lecture audio: {e}")))?
                .to_vec()
        };

        let filename = format!("music_{}.wav", uuid::Uuid::new_v4().simple());
        let path = output_dir.join(&filename);
        std::fs::write(&path, bytes)?;
        Ok(MusicGenerationResult {
            path: path.to_string_lossy().into_owned(),
            filename,
            model: self.model.clone(),
        })
    }

    fn model_name(&self) -> &str {
        &self.model
    }
}

/// Provider local MusicGen via commande CLI.
///
/// Configurez endpoint comme chemin vers un script/binaire qui accepte:
/// --prompt <text> --duration <sec> --output <file> [--model <id>] [--style <style>]
pub struct MusicGenCliProvider {
    command: String,
    model: String,
}

impl MusicGenCliProvider {
    pub fn new(command: String, model: String) -> AppResult<Self> {
        let command = command.trim().to_string();
        if command.is_empty() {
            return Err(AppError::Validation(
                "commande MusicGen requise (endpoint)".to_string(),
            ));
        }
        Ok(Self {
            command,
            model: if model.trim().is_empty() {
                "facebook/musicgen-small".to_string()
            } else {
                model.trim().to_string()
            },
        })
    }
}

impl MusicGenerationProvider for MusicGenCliProvider {
    fn generate(
        &self,
        prompt: &str,
        duration_sec: u32,
        style: Option<&str>,
        output_dir: &Path,
    ) -> AppResult<MusicGenerationResult> {
        std::fs::create_dir_all(output_dir)?;
        let filename = format!("music_{}.wav", uuid::Uuid::new_v4().simple());
        let output = output_dir.join(&filename);
        let duration = duration_sec.clamp(5, 120).to_string();
        let mut cmd = Command::new(&self.command);
        cmd.arg("--prompt")
            .arg(prompt)
            .arg("--duration")
            .arg(&duration)
            .arg("--output")
            .arg(&output)
            .arg("--model")
            .arg(&self.model);
        if let Some(style) = style.filter(|s| !s.trim().is_empty()) {
            cmd.arg("--style").arg(style);
        }
        let result = cmd
            .output()
            .map_err(|e| AppError::Engine(format!("MusicGen CLI: {e}")))?;
        if !result.status.success() {
            let stderr = String::from_utf8_lossy(&result.stderr);
            return Err(AppError::Engine(format!("MusicGen CLI échoué: {stderr}")));
        }
        if !output.is_file() {
            return Err(AppError::Engine(
                "MusicGen CLI n'a pas produit de fichier audio".to_string(),
            ));
        }
        Ok(MusicGenerationResult {
            path: output.to_string_lossy().into_owned(),
            filename,
            model: self.model.clone(),
        })
    }

    fn model_name(&self) -> &str {
        &self.model
    }
}
