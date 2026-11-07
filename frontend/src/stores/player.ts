import { defineStore } from 'pinia'
import { computed, reactive, ref } from 'vue'
import { mediaService } from '@/services/media'
import { equalizerService } from '@/services/equalizer'
import { historyService } from '@/services/history'
import { useSettingsStore } from '@/stores/settings'
import { isDesktop } from '@/services/tauri'
import type {
  EngineStatus,
  EqualizerStatus,
  MediaDescriptor,
  PlaybackSnapshot,
  TrackListing
} from '@/types'

const emptySnapshot: PlaybackSnapshot = {
  state: 'stopped',
  positionMs: 0,
  durationMs: 0,
  volume: 80,
  muted: false,
  rate: 1
}

const emptyTracks: TrackListing = {
  audio: [],
  subtitles: [],
  audioTrackId: -1,
  subtitleTrackId: -1
}

const emptyEqualizer: EqualizerStatus = {
  enabled: false,
  preset: 'off',
  bands: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
  sampleRate: 44100,
  channelCount: 2
}

export const usePlayerStore = defineStore('player', () => {
  const engine = ref<EngineStatus>({
    available: false,
    backend: 'libvlc',
    version: null,
    message: 'Détection du moteur…'
  })
  const current = ref<MediaDescriptor | null>(null)
  const snapshot = reactive<PlaybackSnapshot>({ ...emptySnapshot })
  const tracks = reactive<TrackListing>({ ...emptyTracks })
  const equalizer = reactive<EqualizerStatus>({
    ...emptyEqualizer,
    bands: [...emptyEqualizer.bands]
  })
  const busy = ref(false)
  const lastError = ref<string | null>(null)
  const subtitleDelayMs = ref(0)

  let pollTimer: number | undefined
  let pollCount = 0

  const isPlaying = computed(() => snapshot.state === 'playing')
  const hasMedia = computed(() => current.value !== null)
  const progress = computed(() =>
    snapshot.durationMs > 0 ? snapshot.positionMs / snapshot.durationMs : 0
  )

  async function refreshEngine(): Promise<void> {
    try {
      engine.value = await mediaService.engineStatus()
      if (snapshot.volume === 80) snapshot.volume = 80
    } catch (error) {
      engine.value = {
        available: false,
        backend: 'libvlc',
        version: null,
        message: error instanceof Error ? error.message : String(error)
      }
    }
  }

  async function refreshTracks(): Promise<void> {
    try {
      Object.assign(tracks, await mediaService.getTracks())
    } catch {
      // Track metadata is only available while the engine is opening a media.
    }
  }

  async function refreshEqualizer(): Promise<void> {
    try {
      Object.assign(equalizer, await equalizerService.status())
    } catch {
      // The equalizer is only available while the native engine is running.
    }
  }

  async function setEqualizerEnabled(enabled: boolean): Promise<void> {
    try {
      Object.assign(equalizer, await equalizerService.setEnabled(enabled))
    } catch (error) {
      lastError.value = error instanceof Error ? error.message : String(error)
    }
  }

  async function setEqualizerPreset(preset: EqualizerStatus['preset']): Promise<void> {
    try {
      Object.assign(equalizer, await equalizerService.setPreset(preset))
    } catch (error) {
      lastError.value = error instanceof Error ? error.message : String(error)
    }
  }

  async function setEqualizerBands(bands: number[]): Promise<void> {
    try {
      Object.assign(equalizer, await equalizerService.setBands(bands))
    } catch (error) {
      lastError.value = error instanceof Error ? error.message : String(error)
    }
  }

  async function openPath(path: string): Promise<void> {
    busy.value = true
    lastError.value = null
    try {
      const media = await mediaService.openMedia(path)
      current.value = media
      snapshot.durationMs = media.durationMs ?? 0
      snapshot.positionMs = 0
      await mediaService.attachVideoSurface().catch(() => undefined)
      await mediaService.play()
      snapshot.state = 'playing'
      startPolling()
      void refreshTracks()
      void refreshEqualizer()
      const positionMs = await restoreProgress(media)
      void historyService
        .record(media.path, media.title, media.kind, positionMs, snapshot.durationMs)
        .catch(() => undefined)
    } catch (error) {
      snapshot.state = 'error'
      lastError.value = error instanceof Error ? error.message : String(error)
    } finally {
      busy.value = false
    }
  }

  async function openStream(url: string): Promise<void> {
    busy.value = true
    lastError.value = null
    try {
      const media = await mediaService.openStream(url)
      current.value = media
      snapshot.durationMs = media.durationMs ?? 0
      snapshot.positionMs = 0
      await mediaService.attachVideoSurface().catch(() => undefined)
      await mediaService.play()
      snapshot.state = 'playing'
      startPolling()
      void refreshTracks()
      void refreshEqualizer()
    } catch (error) {
      snapshot.state = 'error'
      lastError.value = error instanceof Error ? error.message : String(error)
    } finally {
      busy.value = false
    }
  }

  async function play(): Promise<void> {
    if (!current.value) return
    try {
      await mediaService.play()
      snapshot.state = 'playing'
      startPolling()
      void refreshTracks()
    } catch (error) {
      lastError.value = error instanceof Error ? error.message : String(error)
    }
  }

  async function pause(): Promise<void> {
    if (!current.value) return
    try {
      await mediaService.pause()
      snapshot.state = 'paused'
      persistProgress()
    } catch (error) {
      lastError.value = error instanceof Error ? error.message : String(error)
    }
  }

  async function toggle(): Promise<void> {
    if (isPlaying.value) await pause()
    else await play()
  }

  async function stop(): Promise<void> {
    if (!current.value) return
    try {
      persistProgress()
      await mediaService.stop()
      snapshot.state = 'stopped'
      snapshot.positionMs = 0
      stopPolling()
    } catch (error) {
      lastError.value = error instanceof Error ? error.message : String(error)
    }
  }

  async function seek(positionMs: number): Promise<void> {
    const duration = snapshot.durationMs
    const next = Math.max(0, Math.min(duration > 0 ? duration : positionMs, positionMs))
    snapshot.positionMs = next
    try {
      await mediaService.seek(next)
    } catch (error) {
      lastError.value = error instanceof Error ? error.message : String(error)
    }
  }

  async function seekBy(deltaMs: number): Promise<void> {
    await seek(snapshot.positionMs + deltaMs)
  }

  async function setVolume(volume: number): Promise<void> {
    snapshot.volume = Math.max(0, Math.min(100, Math.round(volume)))
    if (snapshot.volume > 0) snapshot.muted = false
    try {
      await mediaService.setVolume(snapshot.volume)
    } catch (error) {
      lastError.value = error instanceof Error ? error.message : String(error)
    }
  }

  async function setMuted(muted: boolean): Promise<void> {
    snapshot.muted = muted
    try {
      await mediaService.setMuted(muted)
    } catch (error) {
      lastError.value = error instanceof Error ? error.message : String(error)
    }
  }

  async function toggleMute(): Promise<void> {
    await setMuted(!snapshot.muted)
  }

  async function setRate(rate: number): Promise<void> {
    snapshot.rate = rate
    try {
      await mediaService.setRate(rate)
    } catch (error) {
      lastError.value = error instanceof Error ? error.message : String(error)
    }
  }

  async function setAspectRatio(ratio: string): Promise<void> {
    try {
      await mediaService.setAspectRatio(ratio)
    } catch (error) {
      lastError.value = error instanceof Error ? error.message : String(error)
    }
  }

  async function loadSubtitle(path: string): Promise<void> {
    try {
      await mediaService.loadSubtitle(path)
    } catch (error) {
      lastError.value = error instanceof Error ? error.message : String(error)
    }
  }

  async function setSubtitleDelay(delayMs: number): Promise<void> {
    subtitleDelayMs.value = delayMs
    try {
      await mediaService.setSubtitleDelay(delayMs)
    } catch (error) {
      lastError.value = error instanceof Error ? error.message : String(error)
    }
  }

  async function setAudioTrack(trackId: number): Promise<void> {
    tracks.audioTrackId = trackId
    try {
      await mediaService.setAudioTrack(trackId)
      if (isDesktop) await refreshTracks()
    } catch (error) {
      lastError.value = error instanceof Error ? error.message : String(error)
    }
  }

  async function setSubtitleTrack(trackId: number): Promise<void> {
    tracks.subtitleTrackId = trackId
    try {
      await mediaService.setSubtitleTrack(trackId)
      if (isDesktop) await refreshTracks()
    } catch (error) {
      lastError.value = error instanceof Error ? error.message : String(error)
    }
  }

  async function restoreProgress(media: MediaDescriptor): Promise<number> {
    const settings = useSettingsStore()
    if (!settings.settings.rememberPosition || !settings.settings.resumePlayback) return 0
    if (media.kind === 'stream') return 0
    try {
      const entry = await historyService.get(media.path)
      if (!entry || entry.positionMs < 5000) return 0
      const duration = entry.durationMs > 0 ? entry.durationMs : (media.durationMs ?? 0)
      if (duration > 0 && entry.positionMs >= duration - 5000) return 0
      await seek(entry.positionMs)
      return snapshot.positionMs
    } catch {
      return 0
    }
  }

  async function refreshSnapshot(): Promise<void> {
    try {
      const next = await mediaService.getPlaybackState()
      Object.assign(snapshot, next)
    } catch {
      // The engine may be temporarily unavailable while changing media.
    }
  }

  function persistProgress(): void {
    const media = current.value
    if (!media) return
    const settings = useSettingsStore()
    const positionMs = settings.settings.rememberPosition ? snapshot.positionMs : 0
    void historyService
      .record(media.path, media.title, media.kind, positionMs, snapshot.durationMs)
      .catch(() => undefined)
  }

  function startPolling(): void {
    stopPolling()
    if (!isDesktop) {
      pollTimer = window.setInterval(() => {
        if (snapshot.state === 'playing') {
          snapshot.positionMs = Math.min(snapshot.durationMs, snapshot.positionMs + 500)
          if (snapshot.positionMs >= snapshot.durationMs && snapshot.durationMs > 0) {
            snapshot.state = 'paused'
          }
        }
      }, 500)
      return
    }
    pollTimer = window.setInterval(() => {
      pollCount += 1
      void refreshSnapshot()
      if (pollCount % 4 === 0) void refreshTracks()
    }, 500)
  }

  function stopPolling(): void {
    if (pollTimer !== undefined) {
      window.clearInterval(pollTimer)
      pollTimer = undefined
    }
    pollCount = 0
  }

  function clear(): void {
    stopPolling()
    current.value = null
    subtitleDelayMs.value = 0
    Object.assign(snapshot, emptySnapshot)
    Object.assign(tracks, emptyTracks)
  }

  return {
    engine,
    current,
    snapshot,
    tracks,
    equalizer,
    busy,
    lastError,
    subtitleDelayMs,
    isPlaying,
    hasMedia,
    progress,
    refreshEngine,
    refreshTracks,
    refreshEqualizer,
    setEqualizerEnabled,
    setEqualizerPreset,
    setEqualizerBands,
    openPath,
    openStream,
    play,
    pause,
    toggle,
    stop,
    seek,
    seekBy,
    setVolume,
    setMuted,
    toggleMute,
    setRate,
    setAspectRatio,
    loadSubtitle,
    setSubtitleDelay,
    setAudioTrack,
    setSubtitleTrack,
    startPolling,
    stopPolling,
    clear
  }
})
