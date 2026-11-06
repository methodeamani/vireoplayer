import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { playlistService } from '@/services/playlists'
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

  async function remove(id: number): Promise<void> {
    try {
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
    addItem,
    removeItem,
    importM3u,
    exportM3u
  }
})
