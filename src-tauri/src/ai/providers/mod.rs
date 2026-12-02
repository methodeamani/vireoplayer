use crate::ai::{AiCapability, AiProvider};
use crate::error::AppResult;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

pub mod whisper;
pub use whisper::{WhisperModel, WhisperProvider};

pub mod piper;
pub use piper::{PiperProvider, PiperVoice};

pub mod ollama;
pub use ollama::{OllamaModel, OllamaProvider};

pub mod demucs;
pub use demucs::{DemucsModel, DemucsProvider};

pub mod openai;
pub use openai::OpenAiProvider;

pub mod musicgen;
pub use musicgen::{HttpMusicProvider, MusicGenCliProvider};

/// Résultat de transcription.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscriptionResult {
    pub text: String,
    pub language: Option<String>,
    pub segments: Vec<TranscriptionSegment>,
}

/// Segment de transcription avec timestamps.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscriptionSegment {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

/// Résultat de synthèse vocale.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TtsResult {
    pub samples: Vec<i16>,
    pub sample_rate: u32,
    pub duration_ms: u64,
}

/// Résultat de séparation de sources.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeparationResult {
    pub stems: Vec<SeparationStem>,
    pub model: String,
}

/// Stem de séparation (ex: vocals, drums, bass, etc.).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeparationStem {
    pub name: String,
    pub path: String,
}

/// Message pour chat LLM.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LlmMessage {
    pub role: String,
    pub content: String,
}

/// Réponse LLM.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LlmResponse {
    pub text: String,
    pub model: String,
    pub usage: Option<LlmUsage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LlmUsage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

/// Chunk de streaming LLM.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LlmStreamChunk {
    pub text: String,
    pub done: bool,
}

/// Trait pour les capacités de reconnaissance vocale (STT).
pub trait SpeechToText: Send + Sync {
    fn transcribe_file(&self, path: &str, language: Option<&str>)
        -> AppResult<TranscriptionResult>;
    fn transcribe_pcm(
        &self,
        samples: &[i16],
        sample_rate: u32,
        language: Option<&str>,
    ) -> AppResult<TranscriptionResult>;
    fn supported_languages(&self) -> Vec<String>;
}

/// Trait pour les capacités de synthèse vocale (TTS).
pub trait TextToSpeech: Send + Sync {
    fn synthesize(&self, text: &str) -> AppResult<TtsResult>;
    fn supported_languages(&self) -> Vec<String>;
    fn sample_rate(&self) -> u32;
}

/// Résultat de génération musicale.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MusicGenerationResult {
    pub path: String,
    pub filename: String,
    pub model: String,
}

/// Trait pour les capacités de séparation de sources.
pub trait SourceSeparationProvider: Send + Sync {
    fn separate_file(
        &self,
        input_path: &std::path::Path,
        output_dir: &std::path::Path,
    ) -> AppResult<SeparationResult>;
    fn supported_stems(&self) -> Vec<String>;
}

/// Trait pour les capacités LLM.
#[async_trait::async_trait]
pub trait LlmProvider: Send + Sync {
    async fn generate(&self, prompt: &str, system: Option<&str>) -> AppResult<LlmResponse>;
    async fn chat(&self, messages: Vec<LlmMessage>) -> AppResult<LlmResponse>;
    fn model_name(&self) -> &str;
}

/// Trait pour la génération musicale avancée.
pub trait MusicGenerationProvider: Send + Sync {
    fn generate(
        &self,
        prompt: &str,
        duration_sec: u32,
        style: Option<&str>,
        output_dir: &std::path::Path,
    ) -> AppResult<MusicGenerationResult>;
    fn model_name(&self) -> &str;
}

/// Registre des fournisseurs par capacité.
#[derive(Default)]
pub struct ProviderRegistry {
    stt_providers: HashMap<String, Arc<dyn SpeechToText>>,
    tts_providers: HashMap<String, Arc<dyn TextToSpeech>>,
    llm_providers: HashMap<String, Arc<dyn LlmProvider>>,
    separation_providers: HashMap<String, Arc<dyn SourceSeparationProvider>>,
    music_providers: HashMap<String, Arc<dyn MusicGenerationProvider>>,
}

impl ProviderRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_stt(&mut self, provider_id: String, provider: Arc<dyn SpeechToText>) {
        self.stt_providers.insert(provider_id, provider);
    }

    pub fn register_tts(&mut self, provider_id: String, provider: Arc<dyn TextToSpeech>) {
        self.tts_providers.insert(provider_id, provider);
    }

    pub fn register_llm(&mut self, provider_id: String, provider: Arc<dyn LlmProvider>) {
        self.llm_providers.insert(provider_id, provider);
    }

    pub fn register_separation(
        &mut self,
        provider_id: String,
        provider: Arc<dyn SourceSeparationProvider>,
    ) {
        self.separation_providers.insert(provider_id, provider);
    }

    pub fn register_music_generation(
        &mut self,
        provider_id: String,
        provider: Arc<dyn MusicGenerationProvider>,
    ) {
        self.music_providers.insert(provider_id, provider);
    }

    pub fn get_stt(&self, provider_id: &str) -> Option<Arc<dyn SpeechToText>> {
        self.stt_providers.get(provider_id).cloned()
    }

    pub fn get_tts(&self, provider_id: &str) -> Option<Arc<dyn TextToSpeech>> {
        self.tts_providers.get(provider_id).cloned()
    }

    pub fn get_llm(&self, provider_id: &str) -> Option<Arc<dyn LlmProvider>> {
        self.llm_providers.get(provider_id).cloned()
    }

    pub fn get_separation(&self, provider_id: &str) -> Option<Arc<dyn SourceSeparationProvider>> {
        self.separation_providers.get(provider_id).cloned()
    }

    pub fn get_music_generation(
        &self,
        provider_id: &str,
    ) -> Option<Arc<dyn MusicGenerationProvider>> {
        self.music_providers.get(provider_id).cloned()
    }

    pub fn list_stt(&self) -> Vec<String> {
        self.stt_providers.keys().cloned().collect()
    }

    pub fn list_tts(&self) -> Vec<String> {
        self.tts_providers.keys().cloned().collect()
    }

    pub fn list_llm(&self) -> Vec<String> {
        self.llm_providers.keys().cloned().collect()
    }

    pub fn list_separation(&self) -> Vec<String> {
        self.separation_providers.keys().cloned().collect()
    }

    pub fn list_music_generation(&self) -> Vec<String> {
        self.music_providers.keys().cloned().collect()
    }

    pub fn resolve_stt(&self, providers: &[AiProvider]) -> Option<Arc<dyn SpeechToText>> {
        providers
            .iter()
            .filter(|provider| provider.enabled)
            .filter(|provider| provider.capabilities.contains(&AiCapability::SpeechToText))
            .find_map(|provider| self.get_stt(&provider.id))
    }

    pub fn resolve_tts(&self, providers: &[AiProvider]) -> Option<Arc<dyn TextToSpeech>> {
        providers
            .iter()
            .filter(|provider| provider.enabled)
            .filter(|provider| provider.capabilities.contains(&AiCapability::TextToSpeech))
            .find_map(|provider| self.get_tts(&provider.id))
    }

    pub fn resolve_llm(&self, providers: &[AiProvider]) -> Option<Arc<dyn LlmProvider>> {
        providers
            .iter()
            .filter(|provider| provider.enabled)
            .filter(|provider| provider.capabilities.contains(&AiCapability::Llm))
            .find_map(|provider| self.get_llm(&provider.id))
    }

    pub fn resolve_separation(
        &self,
        providers: &[AiProvider],
    ) -> Option<Arc<dyn SourceSeparationProvider>> {
        providers
            .iter()
            .filter(|provider| provider.enabled)
            .filter(|provider| {
                provider
                    .capabilities
                    .contains(&AiCapability::SourceSeparation)
            })
            .find_map(|provider| self.get_separation(&provider.id))
    }

    pub fn resolve_music_generation(
        &self,
        providers: &[AiProvider],
    ) -> Option<Arc<dyn MusicGenerationProvider>> {
        providers
            .iter()
            .filter(|provider| provider.enabled)
            .filter(|provider| {
                provider
                    .capabilities
                    .contains(&AiCapability::MusicGeneration)
            })
            .find_map(|provider| self.get_music_generation(&provider.id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct DummyStt;

    impl SpeechToText for DummyStt {
        fn transcribe_file(
            &self,
            _path: &str,
            _language: Option<&str>,
        ) -> AppResult<TranscriptionResult> {
            Ok(TranscriptionResult {
                text: String::new(),
                language: None,
                segments: Vec::new(),
            })
        }

        fn transcribe_pcm(
            &self,
            _samples: &[i16],
            _sample_rate: u32,
            _language: Option<&str>,
        ) -> AppResult<TranscriptionResult> {
            Ok(TranscriptionResult {
                text: String::new(),
                language: None,
                segments: Vec::new(),
            })
        }

        fn supported_languages(&self) -> Vec<String> {
            vec!["fr".to_string()]
        }
    }

    #[test]
    fn registers_and_lists_stt_providers() {
        let mut registry = ProviderRegistry::new();
        registry.register_stt("whisper".to_string(), Arc::new(DummyStt));
        assert!(registry.get_stt("whisper").is_some());
        assert!(registry.get_stt("missing").is_none());
        assert_eq!(registry.list_stt(), vec!["whisper".to_string()]);
    }

    #[test]
    fn transcription_segment_serializes_camel_case() {
        let segment = TranscriptionSegment {
            start_ms: 1000,
            end_ms: 2500,
            text: "bonjour".to_string(),
        };
        let json = serde_json::to_string(&segment).expect("json");
        assert!(json.contains("\"startMs\":1000"));
        assert!(json.contains("\"endMs\":2500"));
    }
}
