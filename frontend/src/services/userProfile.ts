import type {
  AppSettings,
  PageBookmark,
  PageComment,
  PageStats,
  PageVisibility,
  UserPage
} from '@/types'
import { command, demo, isDesktop } from './tauri'

export interface UserPageInput {
  title: string
  bio: string
  avatarUrl: string
  supportUrl: string
  links: string[]
  showFavorites: boolean
  showPlaylists: boolean
  showFollowing: boolean
  visibility: PageVisibility
}

const demoPage: UserPage = {
  id: 'demo-page',
  userId: 'demo-user',
  title: 'Page de démonstration',
  htmlContent: '',
  bio: 'Bienvenue sur ma page Vireo. Je partage ici mes playlists, mes favoris et les personnes que je suis.',
  avatarUrl: '',
  supportUrl: 'https://vireo.example/soutenir',
  links: ['https://vireo.example'],
  showFavorites: true,
  showPlaylists: true,
  showFollowing: true,
  visibility: 'public',
  createdAt: new Date().toISOString(),
  visitCount: 0,
  isPublic: true
}

let demoPages: UserPage[] = [demoPage]
let demoLikes = new Set<string>()
let demoBookmarks = new Map<string, PageBookmark>()
let demoComments: PageComment[] = []
let demoReports = new Set<string>()

type PageOperationResult =
  | ({ type: 'success' } & UserPage)
  | { type: 'pageNotFound' }
  | { type: 'storageError'; message?: string }

function unwrapPage(result: PageOperationResult): UserPage {
  if (result.type !== 'success') {
    throw new Error(result.type === 'pageNotFound' ? 'Page introuvable' : 'Erreur de stockage')
  }
  return result
}

export const userProfileService = {
  async getProfile(): Promise<AppSettings> {
    return isDesktop ? command<AppSettings>('get_user_profile') : demo({
      ...{
        theme: 'dark',
        language: 'fr',
        defaultVolume: 80,
        resumePlayback: true,
        rememberPosition: true,
        subtitleSize: 100,
        subtitleColor: '#ffffff',
        hardwareAcceleration: true,
        equalizerEnabled: false,
        equalizerPreset: 'off',
        equalizerBands: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        userId: '',
        profileName: ''
      }
    })
  },

  async saveProfile(settings: AppSettings): Promise<void> {
    if (isDesktop) await command<void>('set_user_profile', { profile: settings })
  },

  async createPage(data: UserPageInput): Promise<UserPage> {
    if (isDesktop) {
      return unwrapPage(await command<PageOperationResult>('create_user_page', { request: data }))
    }
    const page: UserPage = {
      ...demoPage,
      ...data,
      id: 'demo-' + Date.now(),
      createdAt: new Date().toISOString(),
      visitCount: 0,
      isPublic: data.visibility === 'public'
    }
    demoPages = [page, ...demoPages]
    return page
  },

  async updatePage(id: string, data: UserPageInput): Promise<void> {
    if (isDesktop) {
      unwrapPage(await command<PageOperationResult>('update_user_page', { pageId: id, request: data }))
      return
    }
    demoPages = demoPages.map((page) => page.id === id
      ? { ...page, ...data, isPublic: data.visibility === 'public' }
      : page)
  },

  async deletePage(id: string): Promise<void> {
    if (isDesktop) {
      await command<void>('delete_user_page', { pageId: id })
      return
    }
    demoPages = demoPages.filter((page) => page.id !== id)
  },

  async listPages(): Promise<UserPage[]> {
    return isDesktop ? command<UserPage[]>('list_shared_pages', { visibility: 'private' }) : demo([...demoPages])
  },

  async getPage(id: string): Promise<UserPage> {
    if (isDesktop) {
      return unwrapPage(await command<PageOperationResult>('get_user_page', { pageId: id }))
    }
    return demoPages.find((page) => page.id === id) ?? { ...demoPage, id }
  },

  async recordVisit(id: string): Promise<void> {
    if (isDesktop) await command<void>('record_page_visit', { pageId: id })
  },

  async stats(id: string): Promise<PageStats> {
    if (isDesktop) return command<PageStats>('page_stats', { pageId: id })
    const page = demoPages.find((entry) => entry.id === id)
    return {
      likes: demoLikes.has(id) ? 1 : 0,
      comments: demoComments.filter((comment) => comment.pageId === id).length,
      reports: demoReports.has(id) ? 1 : 0,
      bookmarks: [...demoBookmarks.keys()].filter((key) => key === id).length,
      visits: page?.visitCount ?? 0,
      liked: demoLikes.has(id),
      bookmarked: demoBookmarks.has(id),
      followingAuthor: false,
      isOwner: page?.userId === 'demo-user'
    }
  },

  async setLike(id: string, liked: boolean): Promise<PageStats> {
    if (isDesktop) return command<PageStats>('set_page_like', { pageId: id, liked })
    if (liked) demoLikes.add(id)
    else demoLikes.delete(id)
    return this.stats(id)
  },

  async listComments(id: string): Promise<PageComment[]> {
    if (isDesktop) return command<PageComment[]>('list_page_comments', { pageId: id })
    return demoComments.filter((comment) => comment.pageId === id)
  },

  async addComment(id: string, content: string): Promise<PageComment> {
    if (isDesktop) return command<PageComment>('add_page_comment', { pageId: id, content })
    const comment: PageComment = {
      id: `demo-comment-${Date.now()}`,
      pageId: id,
      userId: 'demo-user',
      authorName: 'Utilisateur Vireo',
      content,
      createdAt: new Date().toISOString(),
      isOwner: true
    }
    demoComments = [...demoComments, comment]
    return comment
  },

  async deleteComment(commentId: string): Promise<boolean> {
    if (isDesktop) return command<boolean>('delete_page_comment', { commentId })
    const before = demoComments.length
    demoComments = demoComments.filter((comment) => comment.id !== commentId)
    return demoComments.length < before
  },

  async setBookmark(id: string, saved: boolean): Promise<PageStats> {
    if (isDesktop) return command<PageStats>('set_page_bookmark', { pageId: id, saved })
    if (saved) {
      const page = demoPages.find((entry) => entry.id === id)
      demoBookmarks.set(id, {
        pageId: id,
        title: page?.title ?? id,
        savedAt: new Date().toISOString()
      })
    } else {
      demoBookmarks.delete(id)
    }
    return this.stats(id)
  },

  async listBookmarks(): Promise<PageBookmark[]> {
    if (isDesktop) return command<PageBookmark[]>('list_page_bookmarks')
    return [...demoBookmarks.values()]
  },

  async report(id: string, reason: string): Promise<boolean> {
    if (isDesktop) return command<boolean>('report_page', { pageId: id, reason })
    if (demoReports.has(id)) return false
    demoReports.add(id)
    return true
  },

  async qrCode(text: string): Promise<string> {
    if (isDesktop) return command<string>('generate_qr_svg', { text })
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><rect fill="#fff" width="100" height="100"/><text x="50" y="55" text-anchor="middle" font-size="8" fill="#000">Vireo QR</text></svg>`
    return `data:image/svg+xml;base64,${btoa(svg)}`
  }
}
