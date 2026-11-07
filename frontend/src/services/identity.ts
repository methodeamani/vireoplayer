import { command, isDesktop } from './tauri'

export const identityService = {
  async getIdentity(): Promise<{
    id: string
    publicKey: string
    qrCodeBase64: string
    isVerified: boolean
    recommendedFriends: string[]
    friendsCount: number
  }> {
    if (!isDesktop) return {
      id: 'demo-user-' + Date.now(),
      publicKey: 'demo-public-key',
      qrCodeBase64: 'data:image/svg+xml;base64,' + btoa(`
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">
          <rect fill="#fff" width="100" height="100"/>
          <rect fill="#000" x="10" y="10" width="10" height="10"/>
          <rect fill="#000" x="30" y="10" width="10" height="10"/>
          <rect fill="#000" x="50" y="10" width="10" height="10"/>
          <rect fill="#000" x="70" y="10" width="10" height="10"/>
          <rect fill="#000" x="10" y="30" width="10" height="10"/>
          <rect fill="#000" x="30" y="30" width="10" height="10"/>
          <rect fill="#000" x="50" y="30" width="10" height="10"/>
          <rect fill="#000" x="70" y="30" width="10" height="10"/>
        </svg>
      `),
      isVerified: false,
      recommendedFriends: [],
      friendsCount: 0
    }
    return command<{
      id: string
      publicKey: string
      qrCodeBase64: string
      isVerified: boolean
      recommendedFriends: string[]
      friendsCount: number
    }>('get_user_identity')
  },

  async regenerate(): Promise<void> {
    if (isDesktop) await command<void>('regenerate_identity')
  }
}