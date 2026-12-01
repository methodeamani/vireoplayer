import { command } from './tauri'

export type AiProviderKind = 'local' | 'cloud'

export type AiCapability =
  | 'llm'
  | 'textToSpeech'
  | 'speechToText'
  | 'sourceSeparation'
  | 'musicGeneration'
  | 'voiceConversion'
  | 'recommendations'

export interface AiProvider {
  id: string
  provider: string
  kind: AiProviderKind
  capabilities: AiCapability[]
  endpoint: string
  model: string
  enabled: boolean
  hasCredentials: boolean
  createdAt: string
  updatedAt: string
}

export interface AiProviderInput {
  id?: string
  provider: string
  kind: AiProviderKind
  capabilities: AiCapability[]
  endpoint: string
  model: string
  apiKey?: string
  enabled: boolean
}

export interface TranscriptionSegment {
  startMs: number
  endMs: number
  text: string
}

export interface TranscriptionResult {
  text: string
  language: string | null
  segments: TranscriptionSegment[]
}

export interface TtsResult {
  samples: number[]
  sampleRate: number
  durationMs: number
}

export interface SeparationStem {
  name: string
  path: string
}

export interface SeparationResult {
  stems: SeparationStem[]
  model: string
}

export interface LlmMessage {
  role: string
  content: string
}

export interface LlmUsage {
  promptTokens: number
  completionTokens: number
  totalTokens: number
}

export interface LlmResponse {
  text: string
  model: string
  usage: LlmUsage | null
}

export async function aiProvidersList(): Promise<AiProvider[]> {
  return await command<AiProvider[]>('ai_providers_list')
}

export async function aiProviderUpsert(input: AiProviderInput): Promise<AiProvider> {
  return await command<AiProvider>('ai_provider_upsert', { input })
}

export async function aiProviderDelete(id: string): Promise<void> {
  await command<void>('ai_provider_delete', { id })
}

export async function aiProviderTest(id: string): Promise<void> {
  await command<void>('ai_provider_test', { id })
}

export async function aiTranscribeFile(filePath: string, language?: string): Promise<TranscriptionResult> {
  return await command<TranscriptionResult>('ai_transcribe_file', { filePath, language })
}

export async function aiTranscribePcm(samples: number[], sampleRate: number, language?: string): Promise<TranscriptionResult> {
  return await command<TranscriptionResult>('ai_transcribe_pcm', { samples, sampleRate, language })
}

export async function aiTtsSynthesize(text: string): Promise<TtsResult> {
  return await command<TtsResult>('ai_tts_synthesize', { text })
}

export async function aiLlmGenerate(prompt: string, system?: string): Promise<LlmResponse> {
  return await command<LlmResponse>('ai_llm_generate', { prompt, system })
}

export async function aiLlmChat(messages: LlmMessage[]): Promise<LlmResponse> {
  return await command<LlmResponse>('ai_llm_chat', { messages })
}

export async function aiSeparate(inputPath: string, outputDir?: string): Promise<SeparationResult> {
  return await command<SeparationResult>('ai_separate', { inputPath, outputDir })
}

export type AudioTransformMode = 'enhance' | 'voice_change' | 'duet' | 'music'

export interface AudioTransformInput {
  mode: AudioTransformMode
  inputPath?: string
  prompt?: string
  style?: string
  semitones?: number
  durationSec?: number
}

export interface AudioTransformResult {
  path: string
  filename: string
}

export async function aiAudioTransform(input: AudioTransformInput): Promise<AudioTransformResult> {
  return await command<AudioTransformResult>('ai_audio_transform', { input })
}

export async function aiAudioData(path: string): Promise<string> {
  return await command<string>('ai_audio_read', { path })
}