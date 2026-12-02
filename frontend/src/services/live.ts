import type { LiveSessionInfo, LiveSignalEnvelope, LiveSignalPayload } from '@/types'
import { command, demo, isDesktop } from './tauri'

const demoSession: LiveSessionInfo = {
  sessionId: 'demo-live',
  broadcasterId: 'demo-broadcaster',
  broadcasterName: 'VireoPlayer Demo',
  title: 'Direct de démonstration',
  createdAt: new Date().toISOString(),
  viewerCount: 0
}

export const liveService = {
  async createSession(title: string): Promise<LiveSessionInfo> {
    if (!isDesktop) throw new Error('VireoPlayerLive nécessite l’application de bureau.')
    return command<LiveSessionInfo>('live_create_session', { title })
  },

  async stopSession(sessionId: string): Promise<void> {
    if (isDesktop) await command<void>('live_stop_session', { sessionId })
  },

  async sessionStatus(sessionId: string): Promise<LiveSessionInfo | null> {
    return isDesktop
      ? command<LiveSessionInfo | null>('live_session_status', { sessionId })
      : demo(null)
  },

  async viewers(sessionId: string): Promise<string[]> {
    return isDesktop ? command<string[]>('live_viewers', { sessionId }) : demo([])
  },

  async pollSignals(sessionId: string): Promise<LiveSignalEnvelope[]> {
    return isDesktop
      ? command<LiveSignalEnvelope[]>('live_poll_signals', { sessionId })
      : demo([])
  },

  async listSessions(): Promise<LiveSessionInfo[]> {
    return isDesktop ? command<LiveSessionInfo[]>('live_list_sessions') : demo([])
  },

  async joinSession(sessionId: string, broadcasterId: string): Promise<LiveSessionInfo> {
    if (!isDesktop) return demo(demoSession)
    return command<LiveSessionInfo>('live_join_session', { sessionId, broadcasterId })
  },

  async sendSignal(
    targetId: string,
    sessionId: string,
    payload: LiveSignalPayload
  ): Promise<void> {
    if (isDesktop) await command<void>('live_send_signal', { targetId, sessionId, payload })
  }
}
