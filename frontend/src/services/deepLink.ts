import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { getCurrent, onOpenUrl } from '@tauri-apps/plugin-deep-link'
import type { LiveSessionInfo } from '@/types'
import { isDesktop } from './tauri'

export type DeepLinkHandler = (uri: string) => void | Promise<void>

export type VireoPlayerDeepLink =
  | { kind: 'live'; session: string; broadcaster?: string; title?: string }
  | { kind: 'cast'; url: string }
  | { kind: 'playlist'; owner: string; playlist: string }

export function buildLiveDeepLink(
  session: Pick<LiveSessionInfo, 'sessionId' | 'broadcasterId' | 'title'>
): string {
  const params = new URLSearchParams({
    session: session.sessionId,
    broadcaster: session.broadcasterId,
    title: session.title
  })
  return `vireoplayer://live?${params.toString()}`
}

export function parseVireoPlayerDeepLink(uri: string): VireoPlayerDeepLink | null {
  try {
    const url = new URL(uri)
    if (url.protocol !== 'vireoplayer:') return null

    if (url.hostname === 'live') {
      const session = url.searchParams.get('session')
      if (!session) return null
      return {
        kind: 'live',
        session,
        broadcaster: url.searchParams.get('broadcaster') ?? undefined,
        title: url.searchParams.get('title') ?? undefined
      }
    }

    if (url.hostname === 'cast') {
      const stream = url.searchParams.get('url')
      if (!stream) return null
      return { kind: 'cast', url: stream }
    }

    if (url.hostname === 'playlist') {
      const parts = url.pathname.split('/').filter(Boolean)
      if (parts.length === 0) return null
      if (parts.length === 1) return { kind: 'playlist', owner: '', playlist: parts[0] }
      return { kind: 'playlist', owner: parts[0], playlist: parts[1] }
    }

    return null
  } catch {
    return null
  }
}

export async function listenForDeepLinks(handler: DeepLinkHandler): Promise<() => void> {
  if (!isDesktop) return () => {}

  const unlisteners: UnlistenFn[] = []
  let lastUri = ''
  let lastAt = 0

  const dispatch = (uri: string): void => {
    const now = Date.now()
    if (uri === lastUri && now - lastAt < 1000) return
    lastUri = uri
    lastAt = now
    void handler(uri)
  }

  try {
    const current = await getCurrent()
    current?.forEach(dispatch)
  } catch (error) {
    console.warn('Lecture du lien de démarrage impossible:', error)
  }

  try {
    unlisteners.push(await onOpenUrl((urls) => urls.forEach(dispatch)))
  } catch (error) {
    console.warn('Écoute des liens VireoPlayer impossible:', error)
  }

  try {
    unlisteners.push(
      await listen<string>('vireoplayer-open-url', (event) => dispatch(event.payload))
    )
  } catch (error) {
    console.warn('Écoute de l’événement VireoPlayer impossible:', error)
  }

  return () => {
    for (const unlisten of unlisteners) unlisten()
  }
}
