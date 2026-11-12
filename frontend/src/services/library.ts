import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import type { LibraryItem, LibraryRoot, MediaFileInfo, ScanError, ScanFinished, ScanProgress } from '@/types'
import { command, demo, isDesktop } from './tauri'

const demoRoots: LibraryRoot[] = [
  { id: 1, path: '/demo/Vidéos', addedAt: new Date().toISOString() },
  { id: 2, path: '/demo/Musique', addedAt: new Date().toISOString() }
]

const demoItems: LibraryItem[] = [
  {
    path: '/demo/Vidéos/Documentaire.webm',
    rootId: 1,
    title: 'Documentaire — extrait',
    kind: 'video',
    sizeBytes: 842_000_000,
    modifiedAt: new Date().toISOString(),
    indexedAt: new Date().toISOString()
  },
  {
    path: '/demo/Musique/Ambient-session.flac',
    rootId: 2,
    title: 'Ambient session',
    kind: 'audio',
    sizeBytes: 78_000_000,
    modifiedAt: new Date().toISOString(),
    indexedAt: new Date().toISOString()
  }
]

export const libraryService = {
  async roots(): Promise<LibraryRoot[]> {
    return isDesktop ? command<LibraryRoot[]>('library_roots') : demo(demoRoots)
  },

  async addRoot(path: string): Promise<LibraryRoot> {
    if (!isDesktop) {
      return demo({ id: Date.now(), path, addedAt: new Date().toISOString() })
    }
    return command<LibraryRoot>('library_add_root', { path })
  },

  async removeRoot(id: number): Promise<void> {
    if (isDesktop) await command<void>('library_remove_root', { id })
  },

  async items(rootId?: number): Promise<LibraryItem[]> {
    return isDesktop
      ? command<LibraryItem[]>('library_items', { rootId: rootId ?? null })
      : demo(demoItems)
  },

  async scan(rootId: number): Promise<void> {
    if (isDesktop) await command<void>('library_scan', { rootId })
  },

  async scanDirectoryForMedia(path: string): Promise<MediaFileInfo[]> {
    return isDesktop
      ? command<MediaFileInfo[]>('scan_directory_for_media', { path })
      : demo(
          demoItems.map((item) => ({
            path: item.path,
            title: item.title,
            kind: item.kind
          }))
        )
  },

  async onScanProgress(handler: (payload: ScanProgress) => void): Promise<UnlistenFn> {
    if (!isDesktop) return () => undefined
    return listen<ScanProgress>('library-scan-progress', (event) => handler(event.payload))
  },

  async onScanFinished(handler: (payload: ScanFinished) => void): Promise<UnlistenFn> {
    if (!isDesktop) return () => undefined
    return listen<ScanFinished>('library-scan-finished', (event) => handler(event.payload))
  },

  async onScanError(handler: (payload: ScanError) => void): Promise<UnlistenFn> {
    if (!isDesktop) return () => undefined
    return listen<ScanError>('library-scan-error', (event) => handler(event.payload))
  }
}
