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

export interface VocalSession {
  id: string
  date: string
  exercise: string
  lowestMidi: number | null
  highestMidi: number | null
  averageCents: number
  inTuneRatio: number | null
  targetMidi: number | null
  durationMs: number
  samples: number
}

export interface FollowingUser {
  userId: string
  displayName: string
  publicKey: string
  followedAt: string
}

export interface InteractionComment {
  id: string
  userId: string
  authorName: string
  content: string
  createdAt: string
  mine: boolean
}

export interface PageInteractions {
  likes: number
  liked: boolean
  comments: InteractionComment[]
}

export interface IdentityLink {
  uri: string
  userId: string
  displayName: string
  publicKey: string
}

export interface PeerInfo {
  peerId: string
  userId: string
  displayName: string
  publicKey: string
  address: string
  port: number
  version: number
  lastSeenAt: string
  online: boolean
  connectionType: string
}

export interface PeerNetworkStatus {
  running: boolean
  port: number
  peerCount: number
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

export interface SharedPage {
  schema: string
  version: number
  pageId: string
  ownerId: string
  ownerName: string
  title: string
  bio: string
  avatarUrl: string
  supportUrl: string
  links: string[]
  showFavorites: boolean
  showPlaylists: boolean
  showFollowing: boolean
  visibility: PageVisibility
  createdAt: string
}

export interface PageShareLink {
  referenceUri: string
  offlineUri: string
  payload: SharedPage
}

export type ParsedPageShareLink =
  | { type: 'reference'; ownerId: string; pageId: string; version: number }
  | { type: 'payload'; page: SharedPage }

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

export interface SharedPlaylistItem {
  title: string
  kind: MediaKind
}

export interface SharedPlaylist {
  schema: string
  version: number
  playlistId: string
  ownerId: string
  ownerName: string
  name: string
  items: SharedPlaylistItem[]
  createdAt: string
  updatedAt: string
}

export interface PlaylistShareLink {
  referenceUri: string
  offlineUri: string
  payload: SharedPlaylist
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

export interface StreamPlatformInfo {
  platform: string
  supported: boolean
}

export interface YtdlpStatus {
  available: boolean
  version: string | null
}

export interface StreamMetadata {
  title: string | null
  uploader: string | null
  durationSeconds: number | null
  viewCount: number | null
  thumbnail: string | null
  webpageUrl: string | null
}

export interface StreamM3uEntry {
  name: string
  url: string
  kind: string
}

export type RepeatMode = 'off' | 'all' | 'one'

export interface QueueItem {
  path: string
  title: string
  kind: MediaKind
  durationMs?: number
}

export interface MediaFileInfo {
  path: string
  title: string
  kind: string
}

export interface CastStatus {
  running: boolean
  port: number
  url: string
  listeners: number
  currentTrack: string | null
  ffmpegAvailable: boolean
  lastError: string | null
}

export interface LiveSessionInfo {
  sessionId: string
  broadcasterId: string
  broadcasterName: string
  title: string
  createdAt: string
  viewerCount: number
}

export type LiveSignalPayload =
  | { type: 'offer'; sdp: string }
  | { type: 'answer'; sdp: string }
  | { type: 'iceCandidate'; candidate: string; sdpMid: string; sdpMlineIndex: number }

export interface LiveSignalEnvelope {
  fromId: string
  payload: LiveSignalPayload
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
  sharePlaylists: boolean
  aiMenuExpanded: boolean
}
