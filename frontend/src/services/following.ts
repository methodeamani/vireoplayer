import type { FollowingUser } from '@/types'
import { command, demo, isDesktop } from './tauri'

let demoFollowing: FollowingUser[] = []

export const followingService = {
  async list(): Promise<FollowingUser[]> {
    return isDesktop ? command<FollowingUser[]>('following_list') : demo([...demoFollowing])
  },

  async add(userId: string, displayName = '', publicKey = ''): Promise<FollowingUser> {
    if (isDesktop) {
      return command<FollowingUser>('following_add', { userId, displayName, publicKey })
    }
    const id = userId.trim()
    const user: FollowingUser = {
      userId: id,
      displayName: displayName.trim() || id,
      publicKey: publicKey.trim(),
      followedAt: new Date().toISOString()
    }
    demoFollowing = [user, ...demoFollowing.filter((entry) => entry.userId !== id)]
    return user
  },

  async remove(userId: string): Promise<void> {
    if (isDesktop) {
      await command<void>('following_remove', { userId })
      return
    }
    demoFollowing = demoFollowing.filter((entry) => entry.userId !== userId)
  }
}
