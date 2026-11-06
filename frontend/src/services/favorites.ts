import type { Favorite, MediaKind } from '@/types'
import { command, demo, isDesktop } from './tauri'

const demoFavorites: Favorite[] = [
  {
    path: '/demo/Documentaire.webm',
    title: 'Documentaire — extrait',
    kind: 'video',
    addedAt: new Date().toISOString()
  }
]

let favorites = [...demoFavorites]

export const favoriteService = {
  async list(): Promise<Favorite[]> {
    return isDesktop ? command<Favorite[]>('favorites_list') : demo(favorites)
  },

  async add(path: string, title: string, kind: MediaKind): Promise<Favorite> {
    if (isDesktop) {
      return command<Favorite>('favorites_add', { path, title, kind })
    }
    const existing = favorites.find((favorite) => favorite.path === path)
    const favorite: Favorite = {
      path,
      title,
      kind,
      addedAt: existing?.addedAt ?? new Date().toISOString()
    }
    favorites = [favorite, ...favorites.filter((entry) => entry.path !== path)]
    return favorite
  },

  async remove(path: string): Promise<void> {
    if (isDesktop) {
      await command<void>('favorites_remove', { path })
      return
    }
    favorites = favorites.filter((favorite) => favorite.path !== path)
  }
}
