import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { playlistService } from '@/services/playlists'
import { libraryService } from '@/services/library'
import type { PlaylistItem, PlaylistSummary } from '@/types'

export const usePlaylistStore = defineStore('playlists', () => {
  const playlists = ref<PlaylistSummary[]>([])
  const selectedId = ref<number | null>(null)
  const items = ref<PlaylistItem[]>([])
  const loading = ref(false)
  const notice = ref<string | null>(null)

  const selected = computed(
    () => playlists.value.find((playlist) => playlist.id === selectedId.value) ?? null
  )

  async function load(): Promise<void> {
    loading.value = true
    notice.value = null
    try {
      playlists.value = await playlistService.list()
      if (selectedId.value === null && playlists.value.length > 0) {
        selectedId.value = playlists.value[0].id
      }
      if (selectedId.value !== null) {
        items.value = await playlistService.items(selectedId.value)
      }
    } catch (error) {
      notice.value = error instanceof Error ? error.message : String(error)
    } finally {
      loading.value = false
    }
  }

  async function select(id: number): Promise<void> {
    selectedId.value = id
    items.value = await playlistService.items(id)
  }

  async function create(name: string): Promise<void> {
    try {
      const playlist = await playlistService.create(name)
      playlists.value = [playlist, ...playlists.value]
      await select(playlist.id)
    } catch (error) {
      notice.value = error instanceof Error ? error.message : String(error)
    }
  }

  async function rename(id: number, name: string): Promise<void> {
    const trimmed = name.trim()
    if (!trimmed) return
    try {
      await playlistService.rename(id, trimmed)
      playlists.value = playlists.value.map((playlist) =>
        playlist.id === id
          ? { ...playlist, name: trimmed, updatedAt: new Date().toISOString() }
          : playlist
      )
    } catch (error) {
      notice.value = error instanceof Error ? error.message : String(error)
    }
  }

  async function moveItem(itemId: number, direction: -1 | 1): Promise<void> {
    if (selectedId.value === null) return
    const index = items.value.findIndex((item) => item.id === itemId)
    const target = index + direction
    if (index < 0 || target < 0 || target >= items.value.length) return
    const next = [...items.value]
    const [moved] = next.splice(index, 1)
    next.splice(target, 0, moved)
    items.value = next.map((item, position) => ({ ...item, position }))
    try {
      await playlistService.reorder(
        selectedId.value,
        next.map((item) => item.id)
      )
    } catch (error) {
      notice.value = error instanceof Error ? error.message : String(error)
      items.value = await playlistService.items(selectedId.value)
    }
  }

  async function remove(id: number): Promise<void> {    try {
      await playlistService.remove(id)
      playlists.value = playlists.value.filter((playlist) => playlist.id !== id)
      if (selectedId.value === id) {
        selectedId.value = playlists.value[0]?.id ?? null
        items.value = selectedId.value === null ? [] : await playlistService.items(selectedId.value)
      }
    } catch (error) {
      notice.value = error instanceof Error ? error.message : String(error)
    }
  }

  async function addItem(path: string, title: string, kind: PlaylistItem['kind']): Promise<void> {
    if (selectedId.value === null) return
    try {
      const item = await playlistService.addItem(selectedId.value, path, title, kind)
      items.value = [...items.value, item]
      playlists.value = playlists.value.map((playlist) =>
        playlist.id === selectedId.value
          ? { ...playlist, itemCount: playlist.itemCount + 1 }
          : playlist
      )
    } catch (error) {
      notice.value = error instanceof Error ? error.message : String(error)
    }
  }

  async function removeItem(itemId: number): Promise<void> {
    try {
      await playlistService.removeItem(itemId)
      items.value = items.value.filter((item) => item.id !== itemId)
      if (selectedId.value !== null) {
        playlists.value = playlists.value.map((playlist) =>
          playlist.id === selectedId.value
            ? { ...playlist, itemCount: Math.max(0, playlist.itemCount - 1) }
            : playlist
        )
      }
    } catch (error) {
      notice.value = error instanceof Error ? error.message : String(error)
    }
  }

  async function importM3u(path: string): Promise<void> {
    try {
      const playlist = await playlistService.importM3u(path)
      playlists.value = [playlist, ...playlists.value]
      await select(playlist.id)
    } catch (error) {
      notice.value = error instanceof Error ? error.message : String(error)
    }
  }

  async function addFolder(path: string): Promise<void> {
    if (selectedId.value === null) return
    loading.value = true
    notice.value = null
    try {
      const files = await libraryService.scanDirectoryForMedia(path)
      if (files.length === 0) {
        notice.value = 'Aucun fichier média trouvé dans ce dossier'
        return
      }
      const added = await playlistService.addItems(
        selectedId.value!,
        files.map((file) => ({
          path: file.path,
          title: file.title,
          kind: file.kind as PlaylistItem['kind']
        }))
      )
      items.value = await playlistService.items(selectedId.value!)
      playlists.value = playlists.value.map((playlist) =>
        playlist.id === selectedId.value
          ? { ...playlist, itemCount: playlist.itemCount + added.length }
          : playlist
      )
    } catch (error) {
      notice.value = error instanceof Error ? error.message : String(error)
    } finally {
      loading.value = false
    }
  }

  async function exportM3u(path: string): Promise<void> {
    if (selectedId.value === null) return
    try {
      await playlistService.exportM3u(selectedId.value, path)
    } catch (error) {
      notice.value = error instanceof Error ? error.message : String(error)
    }
  }

  return {
    playlists,
    selectedId,
    items,
    loading,
    notice,
    selected,
    load,
    select,
    create,
    remove,
    rename,
    moveItem,
    addItem,
    removeItem,
    addFolder,
    importM3u,
    exportM3u
  }
})
