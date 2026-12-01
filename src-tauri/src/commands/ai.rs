use crate::ai::audio_tools::{self, AudioTransformInput, AudioTransformResult};
use crate::ai::providers::MusicGenerationResult;
use crate::ai::providers::ProviderRegistry;
use crate::ai::{
    delete_provider, init_cloud_providers, init_local_providers, list_providers, test_provider,
    upsert_provider, AiProvider, AiProviderInput, LlmMessage, LlmResponse, SeparationResult,
    TranscriptionResult, TtsResult,
};
use crate::error::{AppError, AppResult};
use crate::security;
use crate::state::AppState;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use tauri::{AppHandle, Manager, State};

/// Prépare le registre des providers (locaux + cloud) et la liste des fournisseurs.
fn build_runtime(
    state: &AppState,
    app: &AppHandle,
) -> AppResult<(ProviderRegistry, Vec<AiProvider>)> {
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Io(std::io::Error::other(e)))?;
    let models_dir = data_dir.join("models");
    let database = &state.db;
    let providers = list_providers(database)?;
    let mut registry = init_local_providers(database, &models_dir)?;
    let identity_key = security::load_or_create_key(data_dir.join("identity.key"))?;
    init_cloud_providers(database, &identity_key, &mut registry, &providers)?;
    Ok((registry, providers))
}

/// Liste les fournisseurs IA configurés.
#[tauri::command]
pub async fn ai_providers_list(state: State<'_, AppState>) -> AppResult<Vec<AiProvider>> {
    list_providers(&state.db)
}

/// Crée ou met à jour un fournisseur IA.
#[tauri::command]
pub async fn ai_provider_upsert(
    state: State<'_, AppState>,
    app: AppHandle,
    input: AiProviderInput,
) -> AppResult<AiProvider> {
    let database = &state.db;
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Io(std::io::Error::other(e)))?;
    let identity_key = security::load_or_create_key(data_dir.join("identity.key"))?;
    upsert_provider(database, &identity_key, input)
}

/// Supprime un fournisseur IA.
#[tauri::command]
pub async fn ai_provider_delete(state: State<'_, AppState>, id: String) -> AppResult<()> {
    delete_provider(&state.db, &id)
}

/// Teste la configuration d'un fournisseur IA.
#[tauri::command]
pub async fn ai_provider_test(
    state: State<'_, AppState>,
    app: AppHandle,
    id: String,
) -> AppResult<()> {
    let database = &state.db;
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Io(std::io::Error::other(e)))?;
    let identity_key = security::load_or_create_key(data_dir.join("identity.key"))?;
    test_provider(database, &identity_key, &id)
}

/// Transcrit un fichier audio avec le provider STT configuré.
#[tauri::command]
pub async fn ai_transcribe_file(
    state: State<'_, AppState>,
    app: AppHandle,
    file_path: String,
    language: Option<String>,
) -> AppResult<TranscriptionResult> {
    let (registry, providers) = build_runtime(&state, &app)?;
    let stt = registry
        .resolve_stt(&providers)
        .ok_or_else(|| AppError::NotFound("aucun fournisseur STT activé".to_string()))?;
    stt.transcribe_file(&file_path, language.as_deref())
}

/// Transcrit du PCM brut (16kHz mono) avec le provider STT configuré.
#[tauri::command]
pub async fn ai_transcribe_pcm(
    state: State<'_, AppState>,
    app: AppHandle,
    samples: Vec<i16>,
    sample_rate: u32,
    language: Option<String>,
) -> AppResult<TranscriptionResult> {
    let (registry, providers) = build_runtime(&state, &app)?;
    let stt = registry
        .resolve_stt(&providers)
        .ok_or_else(|| AppError::NotFound("aucun fournisseur STT activé".to_string()))?;
    stt.transcribe_pcm(&samples, sample_rate, language.as_deref())
}

/// Synthétise du texte en audio avec le provider TTS configuré.
#[tauri::command]
pub async fn ai_tts_synthesize(
    state: State<'_, AppState>,
    app: AppHandle,
    text: String,
) -> AppResult<TtsResult> {
    let (registry, providers) = build_runtime(&state, &app)?;
    let tts = registry
        .resolve_tts(&providers)
        .ok_or_else(|| AppError::NotFound("aucun fournisseur TTS activé".to_string()))?;
    tts.synthesize(&text)
}

/// Génère une réponse LLM à partir d'un prompt.
#[tauri::command]
pub async fn ai_llm_generate(
    state: State<'_, AppState>,
    app: AppHandle,
    prompt: String,
    system: Option<String>,
) -> AppResult<LlmResponse> {
    let (registry, providers) = build_runtime(&state, &app)?;
    let llm = registry
        .resolve_llm(&providers)
        .ok_or_else(|| AppError::NotFound("aucun fournisseur LLM activé".to_string()))?;
    llm.generate(&prompt, system.as_deref()).await
}

/// Dialogue multi-tours avec le provider LLM configuré.
#[tauri::command]
pub async fn ai_llm_chat(
    state: State<'_, AppState>,
    app: AppHandle,
    messages: Vec<LlmMessage>,
) -> AppResult<LlmResponse> {
    let (registry, providers) = build_runtime(&state, &app)?;
    let llm = registry
        .resolve_llm(&providers)
        .ok_or_else(|| AppError::NotFound("aucun fournisseur LLM activé".to_string()))?;
    llm.chat(messages).await
}

/// Sépare un fichier audio en stems avec le provider de séparation configuré.
#[tauri::command]
pub async fn ai_separate(
    state: State<'_, AppState>,
    app: AppHandle,
    input_path: String,
    output_dir: Option<String>,
) -> AppResult<SeparationResult> {
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Io(std::io::Error::other(e)))?;
    let (registry, providers) = build_runtime(&state, &app)?;
    let separator = registry
        .resolve_separation(&providers)
        .ok_or_else(|| AppError::NotFound("aucun fournisseur de séparation activé".to_string()))?;
    let out = match output_dir {
        Some(dir) => std::path::PathBuf::from(dir),
        None => data_dir.join("separations"),
    };
    std::fs::create_dir_all(&out).map_err(|e| AppError::Io(std::io::Error::other(e)))?;
    separator.separate_file(std::path::Path::new(&input_path), &out)
}

#[tauri::command]
pub async fn ai_audio_transform(
    state: State<'_, AppState>,
    app: AppHandle,
    input: AudioTransformInput,
) -> AppResult<AudioTransformResult> {
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Io(std::io::Error::other(e)))?;
    let output_dir = data_dir.join("ai_output");

    if matches!(input.mode, audio_tools::AudioTransformMode::Music) {
        let (registry, providers) = build_runtime(&state, &app)?;
        if let Some(music) = registry.resolve_music_generation(&providers) {
            let prompt = input
                .prompt
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .unwrap_or("instrumental ambient");
            let duration = input.duration_sec.unwrap_or(20).clamp(5, 120);
            let result: MusicGenerationResult = music.generate(
                prompt,
                duration,
                input.style.as_deref(),
                &output_dir,
            )?;
            return Ok(AudioTransformResult {
                path: result.path,
                filename: result.filename,
            });
        }
    }

    audio_tools::transform(&input, &output_dir)
}

#[tauri::command]
pub fn ai_audio_read(path: String) -> AppResult<String> {
    let bytes = std::fs::read(path)?;
    Ok(STANDARD.encode(bytes))
}
