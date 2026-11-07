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

export type EqualizerPreset =
  | 'off'
  | 'pop'
  | 'rock'
  | 'classical'
  | 'jazz'
  | 'bass'
  | 'treble'
  | 'vocal'
  | 'custom'

export interface EqualizerStatus {
  enabled: boolean
  preset: EqualizerPreset
  bands: number[]
  sampleRate: number
  channelCount: number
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

export interface FollowingUser {
  userId: string
  displayName: string
  publicKey: string
  followedAt: string
}

export type PageVisibility = 'public' | 'friends' | 'private'

export interface UserPage {
  id: string
  userId: string
  title: string
  htmlContent: string
  bio: string
  avatarUrl: string
  supportUrl: string
  links: string[]
  showFavorites: boolean
  showPlaylists: boolean
  showFollowing: boolean
  visibility: PageVisibility
  createdAt: string
  visitCount: number
  isPublic: boolean
}

export interface PageStats {
  likes: number
  comments: number
  reports: number
  bookmarks: number
  visits: number
  liked: boolean
  bookmarked: boolean
  followingAuthor: boolean
  isOwner: boolean
}

export interface PageComment {
  id: string
  pageId: string
  userId: string
  authorName: string
  content: string
  createdAt: string
  isOwner: boolean
}

export interface PageBookmark {
  pageId: string
  title: string
  savedAt: string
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
  // 20 most common languages by native speakers
  language: 'ar' | 'bn' | 'cs' | 'de' | 'en' | 'es' | 'fr' | 'hi' | 'id' | 'it' | 'ja' | 'kr' | 'mr' | 'nl' | 'pl' | 'pt' | 'ru' | 'tr' | 'vi' | 'zh'
  defaultVolume: number
  resumePlayback: boolean
  rememberPosition: boolean
  subtitleSize: number
  subtitleColor: string
  hardwareAcceleration: boolean
  equalizerEnabled: boolean
  equalizerPreset: EqualizerPreset
  equalizerBands: number[]
  userId: string
  profileName: string
}
