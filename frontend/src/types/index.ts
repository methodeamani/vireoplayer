export type MediaKind = 'audio' | 'video' | 'stream'

export type PlaybackState = 'stopped' | 'opening' | 'playing' | 'paused' | 'error'

export interface EngineStatus {
  available: boolean
  backend: string
  version: string | null
  message: string
}

export interface MediaDescriptor {
  path: string
  title: string
  kind: MediaKind
  durationMs: number | null
}

export interface PlaybackSnapshot {
  state: PlaybackState
  positionMs: number
  durationMs: number
  volume: number
  muted: boolean
  rate: number
}

export interface MediaTrack {
  id: number
  name: string
}

export interface TrackListing {
  audio: MediaTrack[]
  subtitles: MediaTrack[]
  audioTrackId: number
  subtitleTrackId: number
}

export interface HistoryEntry {
  id: number
  path: string
  title: string
  kind: MediaKind
  positionMs: number
  durationMs: number
  playedAt: string
}

export interface Favorite {
  path: string
  title: string
  kind: MediaKind
  addedAt: string
}

export interface PlaylistSummary {
  id: number
  name: string
  createdAt: string
  updatedAt: string
  itemCount: number
}

export interface PlaylistItem {
  id: number
  playlistId: number
  path: string
  title: string
  kind: MediaKind
  position: number
}

export interface LibraryRoot {
  id: number
  path: string
  addedAt: string
}

export interface LibraryItem {
  path: string
  rootId: number | null
  title: string
  kind: MediaKind
  sizeBytes: number
  modifiedAt: string | null
  indexedAt: string
}

export interface ScanProgress {
  rootId: number
  scanned: number
}

export interface ScanFinished {
  rootId: number
  count: number
}

export interface ScanError {
  rootId: number
  message: string
}

export interface StreamSource {
  id: number
  name: string
  url: string
  kind: string
  createdAt: string
}

export interface StreamInfo {
  url: string
  scheme: string
  host: string | null
}

export type ThemePreference = 'dark' | 'light' | 'system'

export interface AppSettings {
  theme: ThemePreference
  language: 'fr' | 'en'
  defaultVolume: number
  resumePlayback: boolean
  rememberPosition: boolean
  subtitleSize: number
  subtitleColor: string
  hardwareAcceleration: boolean
}
