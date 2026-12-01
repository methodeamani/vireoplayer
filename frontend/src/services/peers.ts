import type {
  InteractionComment,
  PageInteractions,
  PeerInfo,
  PeerNetworkStatus,
  SharedPage
} from '@/types'
import { command, demo, isDesktop } from './tauri'

const demoInteractions = new Map<string, PageInteractions>()
const demoBookmarks = new Set<string>()

function demoInteractionKey(ownerId: string, pageId: string): string {
  return `${ownerId}:${pageId}`
}

function demoPageInteractions(ownerId: string, pageId: string): PageInteractions {
  const key = demoInteractionKey(ownerId, pageId)
  const existing = demoInteractions.get(key)
  if (existing) return existing
  const created: PageInteractions = { likes: 0, liked: false, comments: [] }
  demoInteractions.set(key, created)
  return created
}

const demoPeers: PeerInfo[] = [
  {
    peerId: 'demo-peer',
    userId: 'demo-user',
    displayName: 'Voisin de démonstration',
    publicKey: 'demo-public-key',
    address: '192.168.1.42',
    port: 45878,
    version: 1,
    lastSeenAt: new Date().toISOString(),
    online: true,
    connectionType: 'lan'
  }
]

export const peerService = {
  async list(): Promise<PeerInfo[]> {
    return isDesktop ? command<PeerInfo[]>('list_peers') : demo([...demoPeers])
  },

  async status(): Promise<PeerNetworkStatus> {
    if (isDesktop) return command<PeerNetworkStatus>('peer_network_status')
    return { running: true, port: 45877, peerCount: demoPeers.length }
  },

  async fetchPage(ownerId: string, pageId: string): Promise<SharedPage> {
    if (isDesktop) return command<SharedPage>('fetch_remote_page', { ownerId, pageId })
    throw new Error(`Page distante indisponible hors application : ${ownerId}/${pageId}`)
  },

  async fetchInteractions(ownerId: string, pageId: string): Promise<PageInteractions> {
    if (isDesktop) {
      return command<PageInteractions>('fetch_remote_interactions', { ownerId, pageId })
    }
    return demoPageInteractions(ownerId, pageId)
  },

  async setLike(ownerId: string, pageId: string, liked: boolean): Promise<PageInteractions> {
    if (isDesktop) {
      return command<PageInteractions>('set_remote_page_like', { ownerId, pageId, liked })
    }
    const interactions = demoPageInteractions(ownerId, pageId)
    if (interactions.liked !== liked) {
      interactions.liked = liked
      interactions.likes += liked ? 1 : -1
    }
    return interactions
  },

  async addComment(ownerId: string, pageId: string, content: string): Promise<PageInteractions> {
    if (isDesktop) {
      return command<PageInteractions>('comment_remote_page', { ownerId, pageId, content })
    }
    const interactions = demoPageInteractions(ownerId, pageId)
    const comment: InteractionComment = {
      id: `demo-comment-${Date.now()}`,
      userId: 'demo-user',
      authorName: 'Vous',
      content: content.trim(),
      createdAt: new Date().toISOString(),
      mine: true
    }
    interactions.comments = [...interactions.comments, comment].slice(-25)
    return interactions
  },

  async bookmarked(ownerId: string, pageId: string): Promise<boolean> {
    if (isDesktop) {
      return command<boolean>('remote_page_bookmarked', { ownerId, pageId })
    }
    return demoBookmarks.has(demoInteractionKey(ownerId, pageId))
  },

  async setBookmarked(ownerId: string, pageId: string, saved: boolean): Promise<boolean> {
    if (isDesktop) {
      return command<boolean>('set_remote_page_bookmark', { ownerId, pageId, saved })
    }
    const key = demoInteractionKey(ownerId, pageId)
    if (saved) demoBookmarks.add(key)
    else demoBookmarks.delete(key)
    return saved
  }
}
