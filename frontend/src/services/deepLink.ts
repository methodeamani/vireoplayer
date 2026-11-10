import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { getCurrent, onOpenUrl } from '@tauri-apps/plugin-deep-link'
import { isDesktop } from './tauri'

export type DeepLinkHandler = (uri: string) => void | Promise<void>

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
    console.warn('Écoute des liens Vireo impossible:', error)
  }

  try {
    unlisteners.push(
      await listen<string>('vireo-open-url', (event) => dispatch(event.payload))
    )
  } catch (error) {
    console.warn('Écoute de l’événement Vireo impossible:', error)
  }

  return () => {
    for (const unlisten of unlisteners) unlisten()
  }
}
