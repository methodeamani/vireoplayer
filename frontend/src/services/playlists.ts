import type { MediaKind, PlaylistItem, PlaylistSummary } from '@/types'
import { command, demo, isDesktop } from './tauri'

const demoPlaylists: PlaylistSummary[] = [
  {
    id: 1,
    name: 'Soirée découverte',
    createdAt: new Date().toISOString(),
    updatedAt: new Date().toISOString(),
    itemCount: 2
  }
]

const demoItems: PlaylistItem[] = [
  {
    id: 1,
    playlistId: 1,
    path: '/demo/Documentaire.webm',
    title: 'Documentaire — extrait',
    kind: 'video',
    position: 0
  },
  {
    id: 2,
    playlistId: 1,
    path: '/demo/Ambient-session.flac',
    title: 'Ambient session',
    kind: 'audio',
    position: 1
  }
]

export const playlistService = {
  async list(): Promise<PlaylistSummary[]> {
    return isDesktop ? command<PlaylistSummary[]>('playlist_list') : demo(demoPlaylists)
  },

  async create(name: string): Promise<PlaylistSummary> {
    if (!isDesktop) {
      return demo({
        id: Date.now(),
        name,
        createdAt: new Date().toISOString(),
        updatedAt: new Date().toISOString(),
        itemCount: 0
      })
    }
    return command<PlaylistSummary>('playlist_create', { name })
  },

  async rename(id: number, name: string): Promise<void> {
    if (isDesktop) await command<void>('playlist_rename', { id, name })
  },

  async remove(id: number): Promise<void> {
    if (isDesktop) await command<void>('playlist_delete', { id })
  },

  async items(playlistId: number): Promise<PlaylistItem[]> {
    return isDesktop
      ? command<PlaylistItem[]>('playlist_items', { playlistId })
      : demo(demoItems.filter((item) => item.playlistId === playlistId))
  },

  async addItem(
    playlistId: number,
    path: string,
    title: string,
    kind: MediaKind
  ): Promise<PlaylistItem> {
    if (!isDesktop) {
      return demo({ id: Date.now(), playlistId, path, title, kind, position: 0 })
    }
    return command<PlaylistItem>('playlist_add_item', { playlistId, path, title, kind })
  },

  async addItems(
    playlistId: number,
    items: { path: string; title: string; kind: MediaKind }[]
  ): Promise<PlaylistItem[]> {
    if (!isDesktop) {
      return demo(
        items.map((item, index) => ({
          id: Date.now() + index,
          playlistId,
          path: item.path,
          title: item.title,
          kind: item.kind,
          position: index
        }))
      )
    }
    return command<PlaylistItem[]>('playlist_add_items', { playlistId, items })
  },

  async removeItem(itemId: number): Promise<void> {
    if (isDesktop) await command<void>('playlist_remove_item', { itemId })
  },

  async reorder(playlistId: number, itemIds: number[]): Promise<void> {
    if (isDesktop) await command<void>('playlist_reorder', { playlistId, itemIds })
  },

  async importM3u(path: string): Promise<PlaylistSummary> {
    if (!isDesktop) return demo(demoPlaylists[0])
    return command<PlaylistSummary>('playlist_import_m3u', { path })
  },

  async exportM3u(playlistId: number, path: string): Promise<void> {
    if (isDesktop) await command<void>('playlist_export_m3u', { playlistId, path })
  }
}
