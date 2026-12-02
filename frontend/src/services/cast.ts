import type { CastStatus } from '@/types'
import { command, demo, isDesktop } from './tauri'

const stoppedStatus: CastStatus = {
  running: false,
  port: 0,
  url: '',
  listeners: 0,
  currentTrack: null,
  ffmpegAvailable: false,
  lastError: null
}

export const castService = {
  async status(): Promise<CastStatus> {
    return isDesktop ? command<CastStatus>('cast_status') : demo(stoppedStatus)
  },

  async start(files: string[], port: number, bitrateKbps: number): Promise<CastStatus> {
    if (!isDesktop) {
      throw new Error('VireoPlayerCast nécessite l’application de bureau.')
    }
    return command<CastStatus>('cast_start', { files, port, bitrateKbps })
  },

  async stop(): Promise<CastStatus> {
    if (!isDesktop) return demo(stoppedStatus)
    return command<CastStatus>('cast_stop')
  },

  async addFiles(files: string[]): Promise<CastStatus> {
    if (!isDesktop) return demo(stoppedStatus)
    return command<CastStatus>('cast_add_files', { files })
  }
}
