import type {
  EngineStatus,
  MediaDescriptor,
  PlaybackSnapshot,
  TrackListing
} from '@/types'
import { command, demo, isDesktop } from './tauri'

const browserStatus: EngineStatus = {
  available: false,
  backend: 'libvlc',
  version: null,
  message: 'Mode navigateur : le moteur natif est indisponible.'
}

const demoSnapshot: PlaybackSnapshot = {
  state: 'stopped',
  positionMs: 0,
  durationMs: 0,
  volume: 80,
  muted: false,
  rate: 1
}

const demoTracks: TrackListing = {
  audio: [
    { id: 1, name: 'Français' },
    { id: 2, name: 'English' }
  ],
  subtitles: [
    { id: -1, name: 'Disable' },
    { id: 1, name: 'Français' },
    { id: 2, name: 'English' }
  ],
  audioTrackId: 1,
  subtitleTrackId: -1
}

export const mediaService = {
  async engineStatus(): Promise<EngineStatus> {
    return isDesktop ? command<EngineStatus>('engine_status') : demo(browserStatus)
  },

  async openMedia(path: string): Promise<MediaDescriptor> {
    if (!isDesktop) {
      const title = path.split(/[\\/]/).pop() ?? path
      return demo({
        path,
        title,
        kind: /\.(mp3|flac|wav|ogg|m4a|aac)$/i.test(path) ? 'audio' : 'video',
        durationMs: 245_000
      })
    }
    return command<MediaDescriptor>('open_media', { path })
  },

  async openStream(url: string): Promise<MediaDescriptor> {
    if (!isDesktop) {
      return demo({ path: url, title: url, kind: 'stream', durationMs: null })
    }
    return command<MediaDescriptor>('open_stream', { url })
  },

  async play(): Promise<void> {
    if (isDesktop) await command<void>('play')
  },

  async pause(): Promise<void> {
    if (isDesktop) await command<void>('pause')
  },

  async stop(): Promise<void> {
    if (isDesktop) await command<void>('stop')
  },

  async seek(positionMs: number): Promise<void> {
    if (isDesktop) await command<void>('seek', { positionMs: Math.round(positionMs) })
  },

  async setVolume(volume: number): Promise<void> {
    if (isDesktop) await command<void>('set_volume', { volume: Math.round(volume) })
  },

  async setMuted(muted: boolean): Promise<void> {
    if (isDesktop) await command<void>('set_muted', { muted })
  },

  async setRate(rate: number): Promise<void> {
    if (isDesktop) await command<void>('set_rate', { rate })
  },

  async setAspectRatio(ratio: string): Promise<void> {
    if (isDesktop) await command<void>('set_aspect_ratio', { ratio })
  },

  async getPlaybackState(): Promise<PlaybackSnapshot> {
    return isDesktop ? command<PlaybackSnapshot>('get_playback_state') : demo(demoSnapshot, 40)
  },

  async getTracks(): Promise<TrackListing> {
    return isDesktop ? command<TrackListing>('media_tracks') : demo(demoTracks)
  },

  async attachVideoSurface(): Promise<void> {
    if (isDesktop) await command<void>('attach_video_surface')
  },

  async setVideoSurface(rect: {
    x: number
    y: number
    width: number
    height: number
    visible: boolean
  }): Promise<void> {
    if (isDesktop) await command<void>('set_video_surface', rect)
  },

  async loadSubtitle(path: string): Promise<void> {
    if (isDesktop) await command<void>('load_subtitle', { path })
  },

  async setSubtitleDelay(delayMs: number): Promise<void> {
    if (isDesktop) await command<void>('set_subtitle_delay', { delayMs: Math.round(delayMs) })
  },

  async setAudioTrack(trackId: number): Promise<void> {
    if (isDesktop) await command<void>('set_audio_track', { trackId })
  },

  async setSubtitleTrack(trackId: number): Promise<void> {
    if (isDesktop) await command<void>('set_subtitle_track', { trackId })
  }
}
