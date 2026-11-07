import type { EqualizerPreset, EqualizerStatus } from '@/types'
import { command, isDesktop } from './tauri'

const presetBands: Record<Exclude<EqualizerPreset, 'custom'>, number[]> = {
  off: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
  pop: [0.5, 0.5, 0, 1, 1.5, 1, 0.5, -0.5, -1, -1],
  rock: [1.5, 1.5, 1, 0.5, 0, -0.5, -1, -1.5, -1, -0.5],
  classical: [0.5, 0.5, 0.5, 0.5, 0, 0, 0, 0.5, 0.5, 0.5],
  jazz: [1.5, 1, 0.5, 0, -0.5, -1, -1, -0.5, 0, 0],
  bass: [2, 2, 1.5, 1, 0.5, 0, 0, 0, 0, 0],
  treble: [0, 0, 0, 0, 0, 0, 0, 0.5, 1, 1.5],
  vocal: [0.5, 0.5, 1, 1.5, 1, 0.5, -0.5, -1, 0, 0]
}

const demoStatus: EqualizerStatus = {
  enabled: false,
  preset: 'off',
  bands: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
  sampleRate: 44100,
  channelCount: 2
}

function snapshot(): EqualizerStatus {
  return { ...demoStatus, bands: [...demoStatus.bands] }
}

export const equalizerService = {
  async status(): Promise<EqualizerStatus> {
    return isDesktop ? command<EqualizerStatus>('equalizer_status') : snapshot()
  },

  async setEnabled(enabled: boolean): Promise<EqualizerStatus> {
    if (!isDesktop) {
      demoStatus.enabled = enabled
      return snapshot()
    }
    return command<EqualizerStatus>('equalizer_set_enabled', { enabled })
  },

  async setPreset(preset: EqualizerPreset): Promise<EqualizerStatus> {
    if (!isDesktop) {
      demoStatus.preset = preset
      demoStatus.enabled = preset !== 'off'
      if (preset !== 'custom') demoStatus.bands = [...presetBands[preset]]
      return snapshot()
    }
    return command<EqualizerStatus>('equalizer_set_preset', { preset })
  },

  async setBands(bands: number[]): Promise<EqualizerStatus> {
    if (!isDesktop) {
      demoStatus.bands = [...bands]
      demoStatus.preset = 'custom'
      demoStatus.enabled = true
      return snapshot()
    }
    return command<EqualizerStatus>('equalizer_set_bands', { bands })
  }
}
