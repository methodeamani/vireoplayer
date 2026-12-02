import type { AppSettings } from '@/types'
import { command, demo, isDesktop } from './tauri'

export const defaultSettings: AppSettings = {
  theme: 'dark',
  language: 'en',
  defaultVolume: 80,
  resumePlayback: true,
  rememberPosition: true,
  subtitleSize: 100,
  subtitleColor: '#ffffff',
  hardwareAcceleration: true,
  equalizerEnabled: false,
  equalizerPreset: 'off',
  equalizerBands: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
  userId: '',
  profileName: '',
  sharePlaylists: true,
  aiMenuExpanded: false
}

export const settingsService = {
  async getAll(): Promise<AppSettings> {
    return isDesktop ? command<AppSettings>('settings_get_all') : demo(defaultSettings)
  },

  async save(settings: AppSettings): Promise<void> {
    if (isDesktop) await command<void>('settings_save', { settings })
  }
}
