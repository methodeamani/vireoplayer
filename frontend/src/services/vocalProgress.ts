import type { VocalSession } from '@/types'

const STORAGE_KEY = 'vireoplayer.vocalProgress'
const MAX_SESSIONS = 50

function read(): VocalSession[] {
  try {
    const raw = localStorage.getItem(STORAGE_KEY)
    if (!raw) return []
    const parsed: unknown = JSON.parse(raw)
    return Array.isArray(parsed) ? (parsed as VocalSession[]) : []
  } catch {
    return []
  }
}

export const vocalProgressService = {
  list(): VocalSession[] {
    return read()
  },

  add(session: VocalSession): VocalSession[] {
    const sessions = [session, ...read()].slice(0, MAX_SESSIONS)
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(sessions))
    } catch {
      // Storage may be unavailable; the session is simply not persisted.
    }
    return sessions
  },

  clear(): void {
    try {
      localStorage.removeItem(STORAGE_KEY)
    } catch {
      // Ignore storage errors.
    }
  }
}
