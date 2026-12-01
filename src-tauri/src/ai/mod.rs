use crate::db::{AiProviderRow, Database};
use crate::error::{AppError, AppResult};
use crate::security;
use chrono::Utc;
use serde::{Deserialize, Serialize};

pub mod audio_tools;
pub mod providers;
pub use providers::{
    LlmMessage, LlmResponse, MusicGenerationResult, SeparationResult, TranscriptionResult, TtsResult,
};

/// Capacités qu'un fournisseur d'IA peut couvrir.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AiCapability {
    Llm,
    TextToSpeech,
    SpeechToText,
    SourceSeparation,
    MusicGeneration,
    VoiceConversion,
    Recommendations,
}

impl AiCapability {
    fn as_str(self) -> &'static str {
        match self {
            AiCapability::Llm => "llm",
            AiCapability::TextToSpeech => "textToSpeech",
            AiCapability::SpeechToText => "speechToText",
            AiCapability::SourceSeparation => "sourceSeparation",
            AiCapability::MusicGeneration => "musicGeneration",
            AiCapability::VoiceConversion => "voiceConversion",
            AiCapability::Recommendations => "recommendations",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "llm" => Some(AiCapability::Llm),
            "textToSpeech" => Some(AiCapability::TextToSpeech),
            "speechToText" => Some(AiCapability::SpeechToText),
            "sourceSeparation" => Some(AiCapability::SourceSeparation),
            "musicGeneration" => Some(AiCapability::MusicGeneration),
            "voiceConversion" => Some(AiCapability::VoiceConversion),
            "recommendations" => Some(AiCapability::Recommendations),
            _ => None,
        }
    }
}

/// Nature du fournisseur : moteur embarqué ou service distant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AiProviderKind {
    Local,
    Cloud,
}

impl AiProviderKind {
    fn as_str(self) -> &'static str {
        match self {
            AiProviderKind::Local => "local",
            AiProviderKind::Cloud => "cloud",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "local" => Some(AiProviderKind::Local),
            "cloud" => Some(AiProviderKind::Cloud),
            _ => None,
        }
    }
}

/// Fournisseur exposé au frontend (sans le secret).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiProvider {
    pub id: String,
    pub provider: String,
    pub kind: AiProviderKind,
    pub capabilities: Vec<AiCapability>,
    pub endpoint: String,
    pub model: String,
    pub enabled: bool,
    pub has_credentials: bool,
    pub created_at: String,
    pub updated_at: String,
}

/// Données reçues du frontend pour créer ou mettre à jour un fournisseur.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiProviderInput {
    #[serde(default)]
    pub id: Option<String>,
    pub provider: String,
    #[serde(default = "default_kind")]
    pub kind: AiProviderKind,
    #[serde(default)]
    pub capabilities: Vec<AiCapability>,
    #[serde(default)]
    pub endpoint: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub api_key: Option<String>,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
}

fn default_kind() -> AiProviderKind {
    AiProviderKind::Local
}

fn default_enabled() -> bool {
    true
}

fn row_to_provider(row: AiProviderRow) -> AiProvider {
    AiProvider {
        id: row.id,
        provider: row.provider,
        kind: AiProviderKind::parse(&row.kind).unwrap_or(AiProviderKind::Local),
        capabilities: row
            .capabilities
            .split(',')
            .filter(|part| !part.is_empty())
            .filter_map(AiCapability::parse)
            .collect(),
        endpoint: row.endpoint,
        model: row.model,
        enabled: row.enabled != 0,
        has_credentials: !row.credentials_encrypted.is_empty(),
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

/// Liste les fournisseurs configurés, sans exposer les secrets.
pub fn list_providers(database: &Database) -> AppResult<Vec<AiProvider>> {
    Ok(database
        .ai_providers_list()?
        .into_iter()
        .map(row_to_provider)
        .collect())
}

/// Crée ou met à jour un fournisseur. La clé d'API, si fournie, est chiffrée au repos.
pub fn upsert_provider(
    database: &Database,
    identity_key: &[u8; 32],
    input: AiProviderInput,
) -> AppResult<AiProvider> {
    let provider = input.provider.trim();
    if provider.is_empty() {
        return Err(AppError::Validation(
            "le nom du fournisseur est requis".to_string(),
        ));
    }
    if input.capabilities.is_empty() {
        return Err(AppError::Validation(
            "au moins une capacité doit être déclarée".to_string(),
        ));
    }

    let existing = match &input.id {
        Some(id) => database.ai_providers_get(id)?,
        None => None,
    };
    let now = Utc::now().to_rfc3339();
    let id = input
        .id
        .clone()
        .or_else(|| existing.as_ref().map(|row| row.id.clone()))
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    let created_at = existing
        .as_ref()
        .map(|row| row.created_at.clone())
        .unwrap_or_else(|| now.clone());

    let credentials_encrypted = match input.api_key.as_deref() {
        Some(key) if !key.is_empty() => security::encrypt_secret(identity_key, key)?,
        _ => existing
            .as_ref()
            .map(|row| row.credentials_encrypted.clone())
            .unwrap_or_default(),
    };

    let capabilities = input
        .capabilities
        .iter()
        .map(|capability| capability.as_str())
        .collect::<Vec<_>>()
        .join(",");

    let row = AiProviderRow {
        id: id.clone(),
        provider: provider.to_string(),
        kind: input.kind.as_str().to_string(),
        capabilities,
        endpoint: input.endpoint.trim().to_string(),
        model: input.model.trim().to_string(),
        credentials_encrypted,
        enabled: if input.enabled { 1 } else { 0 },
        created_at,
        updated_at: now,
    };
    database.ai_providers_upsert(&row)?;
    Ok(row_to_provider(row))
}

/// Supprime un fournisseur.
pub fn delete_provider(database: &Database, id: &str) -> AppResult<()> {
    database.ai_providers_delete(id)
}

/// Vérifie l'intégrité de la configuration d'un fournisseur (sans appel réseau).
///
/// Le test de connectivité réel dépendra de chaque fournisseur et sera ajouté
/// avec leur implémentation.
pub fn test_provider(database: &Database, identity_key: &[u8; 32], id: &str) -> AppResult<()> {
    let row = database
        .ai_providers_get(id)?
        .ok_or_else(|| AppError::NotFound(format!("fournisseur IA {id}")))?;
    if row.provider.trim().is_empty() {
        return Err(AppError::Validation(
            "nom du fournisseur manquant".to_string(),
        ));
    }
    if row
        .capabilities
        .split(',')
        .filter(|part| !part.is_empty())
        .count()
        == 0
    {
        return Err(AppError::Validation("aucune capacité déclarée".to_string()));
    }
    if !row.credentials_encrypted.is_empty() {
        security::decrypt_secret(identity_key, &row.credentials_encrypted)?;
    }
    if row.kind == "cloud" && row.endpoint.trim().is_empty() {
        return Err(AppError::Validation(
            "adresse (endpoint) requise pour un fournisseur cloud".to_string(),
        ));
    }
    Ok(())
}

/// Initialise les providers locaux (Whisper STT + Piper TTS) à partir de la configuration en base.
/// Retourne un registre prêt à l'emploi.
pub fn init_local_providers(
    database: &Database,
    models_dir: &std::path::Path,
) -> AppResult<providers::ProviderRegistry> {
    let mut registry = providers::ProviderRegistry::new();
    let providers = list_providers(database)?;

    // S'assurer que le dossier piper existe
    let piper_dir = models_dir.join("piper");
    std::fs::create_dir_all(&piper_dir).ok();

    for provider in providers {
        if !provider.enabled {
            continue;
        }

        // Whisper STT
        if provider.capabilities.contains(&AiCapability::SpeechToText) {
            if provider.kind == AiProviderKind::Local
                && provider.provider.to_lowercase().contains("whisper")
            {
                let provider_id = provider.id.clone();
                let model = match provider.model.to_lowercase().as_str() {
                    "tiny" => providers::WhisperModel::Tiny,
                    "tiny.en" => providers::WhisperModel::TinyEn,
                    "base" => providers::WhisperModel::Base,
                    "base.en" => providers::WhisperModel::BaseEn,
                    "small" => providers::WhisperModel::Small,
                    "small.en" => providers::WhisperModel::SmallEn,
                    "medium" => providers::WhisperModel::Medium,
                    "medium.en" => providers::WhisperModel::MediumEn,
                    "large-v1" => providers::WhisperModel::LargeV1,
                    "large-v2" => providers::WhisperModel::LargeV2,
                    "large-v3" | "large" => providers::WhisperModel::LargeV3,
                    _ => providers::WhisperModel::Base,
                };
                let model_path = providers::WhisperProvider::ensure_model(model, models_dir)?;
                let whisper =
                    providers::WhisperProvider::new(provider_id.clone(), model, &model_path)?;
                registry.register_stt(provider_id, std::sync::Arc::new(whisper));
            }
        }

        // Piper TTS
        if provider.capabilities.contains(&AiCapability::TextToSpeech) {
            if provider.kind == AiProviderKind::Local
                && provider.provider.to_lowercase().contains("piper")
            {
                // S'assurer que piper et les modèles sont présents
                let piper_dir = models_dir.join("piper");
                let provider_id = provider.id.clone();
                let _ = providers::PiperProvider::ensure_piper(&piper_dir);
                let voice = match provider.model.to_lowercase().as_str() {
                    "fr-fr-gilles-low" => providers::PiperVoice::FrFrGillesLow,
                    "fr-fr-siwis-medium" => providers::PiperVoice::FrFrSiwisMedium,
                    "en-us-amy-low" => providers::PiperVoice::EnUsAmyLow,
                    "en-us-ryan-high" => providers::PiperVoice::EnUsRyanHigh,
                    "de-de-thorsten-medium" => providers::PiperVoice::DeDeThorstenMedium,
                    "es-es-crl-medium" => providers::PiperVoice::EsEsCrlMedium,
                    _ => providers::PiperVoice::FrFrGillesLow,
                };
                let _ = providers::PiperProvider::ensure_voice(voice, &piper_dir);
                let piper = providers::PiperProvider::new(provider_id.clone(), voice, &piper_dir)?;
                registry.register_tts(provider_id, std::sync::Arc::new(piper));
            }
        }

        // Ollama LLM
        if provider.capabilities.contains(&AiCapability::Llm) {
            if provider.kind == AiProviderKind::Local
                && provider.provider.to_lowercase().contains("ollama")
            {
                let provider_id = provider.id.clone();
                let model = match provider.model.to_lowercase().as_str() {
                    "llama3.2:3b" => providers::OllamaModel::Llama3_2_3b,
                    "llama3.1:8b" => providers::OllamaModel::Llama3_1_8b,
                    "mistral:7b" => providers::OllamaModel::Mistral_7b,
                    "codellama:7b" => providers::OllamaModel::CodeLlama_7b,
                    "phi3:mini" => providers::OllamaModel::Phi3_Mini,
                    "gemma2:2b" => providers::OllamaModel::Gemma2_2b,
                    _ => providers::OllamaModel::Llama3_2_3b,
                };
                let endpoint = provider.endpoint.trim();
                let default_endpoint = "http://localhost:11434".to_string();
                let ollama = providers::OllamaProvider::new(
                    model,
                    if endpoint.is_empty() {
                        &default_endpoint
                    } else {
                        endpoint
                    },
                )?;
                registry.register_llm(provider_id, std::sync::Arc::new(ollama));
            }
        }

        // Demucs Source Separation
        if provider
            .capabilities
            .contains(&AiCapability::SourceSeparation)
        {
            if provider.kind == AiProviderKind::Local
                && provider.provider.to_lowercase().contains("demucs")
            {
                let provider_id = provider.id.clone();
                let model = match provider.model.to_lowercase().as_str() {
                    "htdemucs" => providers::DemucsModel::Htdemucs,
                    "htdemucs_ft" => providers::DemucsModel::HdemucsHigh,
                    "mdx" => providers::DemucsModel::Mdx,
                    "mdx_q" => providers::DemucsModel::MdxQ,
                    _ => providers::DemucsModel::Htdemucs,
                };
                let demucs = providers::DemucsProvider::new(provider_id.clone(), model, None)?;
                registry.register_separation(provider_id, std::sync::Arc::new(demucs));
            }
        }

        // Music generation (local CLI MusicGen/AudioCraft wrapper)
        if provider
            .capabilities
            .contains(&AiCapability::MusicGeneration)
            && provider.kind == AiProviderKind::Local
        {
            let name = provider.provider.to_lowercase();
            if name.contains("musicgen") || name.contains("audiocraft") || name.contains("music") {
                let provider_id = provider.id.clone();
                let command = if provider.endpoint.trim().is_empty() {
                    "musicgen".to_string()
                } else {
                    provider.endpoint.trim().to_string()
                };
                let model = if provider.model.trim().is_empty() {
                    "facebook/musicgen-small".to_string()
                } else {
                    provider.model.trim().to_string()
                };
                let musicgen = providers::MusicGenCliProvider::new(command, model)?;
                registry.register_music_generation(provider_id, std::sync::Arc::new(musicgen));
            }
        }
    }
    Ok(registry)
}

/// Enregistre les providers cloud (OpenAI et compatibles) à partir de la configuration.
///
/// Les clés d'API sont déchiffrées à la volée et ne quittent jamais la mémoire du backend.
pub fn init_cloud_providers(
    database: &Database,
    identity_key: &[u8; 32],
    registry: &mut providers::ProviderRegistry,
    providers: &[AiProvider],
) -> AppResult<()> {
    for provider in providers {
        if !provider.enabled || provider.kind != AiProviderKind::Cloud {
            continue;
        }
        let row = database
            .ai_providers_get(&provider.id)?
            .ok_or_else(|| AppError::NotFound(format!("fournisseur IA {}", provider.id)))?;
        let api_key = if row.credentials_encrypted.is_empty() {
            None
        } else {
            Some(security::decrypt_secret(
                identity_key,
                &row.credentials_encrypted,
            )?)
        };

        if provider.capabilities.contains(&AiCapability::Llm) {
            let name = provider.provider.to_lowercase();
            if name.contains("openai")
                || name.contains("openrouter")
                || name.contains("compatible")
            {
                let openai = providers::OpenAiProvider::new(
                    api_key.clone().unwrap_or_default(),
                    provider.model.clone(),
                    provider.endpoint.as_str(),
                )?;
                registry.register_llm(provider.id.clone(), std::sync::Arc::new(openai));
            }
        }

        if provider
            .capabilities
            .contains(&AiCapability::MusicGeneration)
        {
            let name = provider.provider.to_lowercase();
            if name.contains("music")
                || name.contains("audio")
                || name.contains("openai")
                || name.contains("compatible")
            {
                let music = providers::HttpMusicProvider::new(
                    provider.endpoint.clone(),
                    api_key.clone(),
                    provider.model.clone(),
                )?;
                registry.register_music_generation(provider.id.clone(), std::sync::Arc::new(music));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capability_roundtrips() {
        for capability in [
            AiCapability::Llm,
            AiCapability::TextToSpeech,
            AiCapability::SpeechToText,
            AiCapability::SourceSeparation,
            AiCapability::MusicGeneration,
            AiCapability::VoiceConversion,
            AiCapability::Recommendations,
        ] {
            assert_eq!(AiCapability::parse(capability.as_str()), Some(capability));
        }
        assert_eq!(AiCapability::parse("inconnu"), None);
    }

    #[test]
    fn kind_roundtrips() {
        for kind in [AiProviderKind::Local, AiProviderKind::Cloud] {
            assert_eq!(AiProviderKind::parse(kind.as_str()), Some(kind));
        }
        assert_eq!(AiProviderKind::parse("autre"), None);
    }
}
