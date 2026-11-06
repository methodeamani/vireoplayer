import { getCurrentWindow } from '@tauri-apps/api/window'
import { isDesktop } from '@/services/tauri'

export async function toggleFullscreen(): Promise<boolean> {
  if (isDesktop) {
    const current = getCurrentWindow()
    const isFullscreen = await current.isFullscreen()
    await current.setFullscreen(!isFullscreen)
    return !isFullscreen
  }

  if (document.fullscreenElement) {
    await document.exitFullscreen()
    return false
  }

  await document.documentElement.requestFullscreen()
  return true
}
