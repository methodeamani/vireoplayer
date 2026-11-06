import type { HistoryEntry, MediaKind } from '@/types'
import { command, demo, isDesktop } from './tauri'

const demoHistory: HistoryEntry[] = [
  {
    id: 1,
    path: '/demo/Documentaire.webm',
    title: 'Documentaire — extrait',
    kind: 'video',
    positionMs: 92_000,
    durationMs: 1_800_000,
    playedAt: new Date().toISOString()
  },
  {
    id: 2,
    path: '/demo/Ambient-session.flac',
    title: 'Ambient session',
    kind: 'audio',
    positionMs: 45_000,
    durationMs: 320_000,
    playedAt: new Date(Date.now() - 86_400_000).toISOString()
  }
]

export const historyService = {
  async list(limit = 20): Promise<HistoryEntry[]> {
    return isDesktop
      ? command<HistoryEntry[]>('history_list', { limit })
      : demo(demoHistory.slice(0, limit))
  },

  async get(path: string): Promise<HistoryEntry | null> {
    return isDesktop
      ? command<HistoryEntry | null>('history_get', { path })
      : demo(demoHistory.find((entry) => entry.path === path) ?? null)
  },

  async record(
    path: string,
    title: string,
    kind: MediaKind,
    positionMs: number,
    durationMs: number
  ): Promise<void> {
    if (isDesktop) {
      await command<void>('history_record', { path, title, kind, positionMs, durationMs })
    }
  },

  async clear(): Promise<void> {
    if (isDesktop) await command<void>('history_clear')
  }
}
