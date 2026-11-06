import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { favoriteService } from '@/services/favorites'
import { libraryService } from '@/services/library'
import { isDesktop } from '@/services/tauri'
import type { Favorite, LibraryItem, LibraryRoot, MediaKind } from '@/types'

type KindFilter = 'all' | 'video' | 'audio'
type SortField = 'title' | 'modified' | 'size' | 'indexed'
type SortDirection = 'asc' | 'desc'

const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' })

function timestamp(value: string | null): number {
  if (!value) return 0
  const parsed = Date.parse(value.includes('T') ? value : value.replace(' ', 'T'))
  return Number.isNaN(parsed) ? 0 : parsed
}

export const useLibraryStore = defineStore('library', () => {
  const roots = ref<LibraryRoot[]>([])
  const items = ref<LibraryItem[]>([])
  const favorites = ref<Favorite[]>([])
  const loading = ref(false)
  const notice = ref<string | null>(null)
  const query = ref('')
  const kindFilter = ref<KindFilter>('all')
  const activeRootId = ref<number | null>(null)
  const favoritesOnly = ref(false)
  const scanningRoots = ref<number[]>([])
  const scanCounts = ref<Record<number, number>>({})
  const sortBy = ref<SortField>('title')
  const sortDirection = ref<SortDirection>('asc')

  const favoritePaths = computed(() => new Set(favorites.value.map((favorite) => favorite.path)))

  const filtered = computed(() => {
    const needle = query.value.trim().toLowerCase()
    const direction = sortDirection.value === 'asc' ? 1 : -1
    const result = items.value.filter((item) => {
      const matchesKind = kindFilter.value === 'all' || item.kind === kindFilter.value
      const matchesFavorites = !favoritesOnly.value || favoritePaths.value.has(item.path)
      const matchesQuery =
        needle.length === 0 ||
        item.title.toLowerCase().includes(needle) ||
        item.path.toLowerCase().includes(needle)
      return matchesKind && matchesFavorites && matchesQuery
    })
    return result.sort((first, second) => {
      let comparison = 0
      switch (sortBy.value) {
        case 'modified':
          comparison = timestamp(first.modifiedAt) - timestamp(second.modifiedAt)
          break
        case 'size':
          comparison = first.sizeBytes - second.sizeBytes
          break
        case 'indexed':
          comparison = timestamp(first.indexedAt) - timestamp(second.indexedAt)
          break
        default:
          comparison = collator.compare(first.title, second.title)
      }
      if (comparison === 0) comparison = collator.compare(first.title, second.title)
      return comparison * direction
    })
  })

  const videoCount = computed(() => items.value.filter((item) => item.kind === 'video').length)
  const audioCount = computed(() => items.value.filter((item) => item.kind === 'audio').length)
  const favoriteCount = computed(() => favorites.value.length)
  const scanningCount = computed(() => scanningRoots.value.length)

  async function load(): Promise<void> {
    loading.value = true
    notice.value = null
    try {
      const [nextRoots, nextItems, nextFavorites] = await Promise.all([
        libraryService.roots(),
        libraryService.items(activeRootId.value ?? undefined),
        favoriteService.list()
      ])
      roots.value = nextRoots
      items.value = nextItems
      favorites.value = nextFavorites
    } catch (error) {
      notice.value = error instanceof Error ? error.message : String(error)
    } finally {
      loading.value = false
    }
  }

  async function addRoot(path: string): Promise<void> {
    try {
      const root = await libraryService.addRoot(path)
      roots.value = [...roots.value.filter((item) => item.id !== root.id), root]
      await load()
    } catch (error) {
      notice.value = error instanceof Error ? error.message : String(error)
    }
  }

  async function removeRoot(id: number): Promise<void> {
    try {
      await libraryService.removeRoot(id)
      if (activeRootId.value === id) activeRootId.value = null
      await load()
    } catch (error) {
      notice.value = error instanceof Error ? error.message : String(error)
    }
  }

  async function scan(rootId: number): Promise<void> {
    try {
      setScanning(rootId, true)
      setScanCount(rootId, 0)
      await libraryService.scan(rootId)
      if (!isDesktop) {
        window.setTimeout(() => {
          setScanning(rootId, false)
          setScanCount(rootId, null)
          void load()
        }, 700)
      }
    } catch (error) {
      setScanning(rootId, false)
      setScanCount(rootId, null)
      notice.value = error instanceof Error ? error.message : String(error)
    }
  }

  function setScanning(rootId: number, scanning: boolean): void {
    scanningRoots.value = scanning
      ? [...new Set([...scanningRoots.value, rootId])]
      : scanningRoots.value.filter((id) => id !== rootId)
  }

  function setScanCount(rootId: number, count: number | null): void {
    const next = { ...scanCounts.value }
    if (count === null) delete next[rootId]
    else next[rootId] = count
    scanCounts.value = next
  }

  function isRootScanning(rootId: number): boolean {
    return scanningRoots.value.includes(rootId)
  }

  function scanProgressFor(rootId: number): number {
    return scanCounts.value[rootId] ?? 0
  }

  let scanUnlisteners: Array<() => void> = []

  async function initScanListeners(): Promise<void> {
    if (!isDesktop || scanUnlisteners.length > 0) return
    scanUnlisteners = await Promise.all([
      libraryService.onScanProgress((payload) => {
        setScanning(payload.rootId, true)
        setScanCount(payload.rootId, payload.scanned)
      }),
      libraryService.onScanFinished((payload) => {
        setScanning(payload.rootId, false)
        setScanCount(payload.rootId, null)
        void load()
      }),
      libraryService.onScanError((payload) => {
        setScanning(payload.rootId, false)
        setScanCount(payload.rootId, null)
        notice.value = payload.message
      })
    ])
  }

  function disposeScanListeners(): void {
    scanUnlisteners.forEach((unlisten) => unlisten())
    scanUnlisteners = []
  }

  function filterKind(kind: KindFilter): void {
    kindFilter.value = kind
    favoritesOnly.value = false
  }

  function toggleSortDirection(): void {
    sortDirection.value = sortDirection.value === 'asc' ? 'desc' : 'asc'
  }

  function toggleFavorites(): void {
    favoritesOnly.value = !favoritesOnly.value
    if (favoritesOnly.value) {
      kindFilter.value = 'all'
      if (activeRootId.value !== null) {
        activeRootId.value = null
        void load()
      }
    }
  }

  function isFavorite(path: string): boolean {
    return favoritePaths.value.has(path)
  }

  async function toggleFavorite(item: LibraryItem): Promise<void> {
    try {
      if (isFavorite(item.path)) {
        await favoriteService.remove(item.path)
        favorites.value = favorites.value.filter((favorite) => favorite.path !== item.path)
      } else {
        const favorite = await favoriteService.add(item.path, item.title, item.kind)
        favorites.value = [
          favorite,
          ...favorites.value.filter((entry) => entry.path !== favorite.path)
        ]
      }
    } catch (error) {
      notice.value = error instanceof Error ? error.message : String(error)
    }
  }

  function setRoot(id: number | null): void {
    activeRootId.value = id
    favoritesOnly.value = false
    void load()
  }

  function kindLabel(kind: MediaKind): string {
    return kind === 'audio' ? 'Audio' : kind === 'stream' ? 'Flux' : 'Vidéo'
  }

  return {
    roots,
    items,
    favorites,
    loading,
    notice,
    query,
    kindFilter,
    activeRootId,
    favoritesOnly,
    scanningRoots,
    scanningCount,
    sortBy,
    sortDirection,
    filtered,
    videoCount,
    audioCount,
    favoriteCount,
    load,
    addRoot,
    removeRoot,
    scan,
    isRootScanning,
    scanProgressFor,
    initScanListeners,
    disposeScanListeners,
    filterKind,
    toggleSortDirection,
    toggleFavorites,
    isFavorite,
    toggleFavorite,
    setRoot,
    kindLabel
  }
})
