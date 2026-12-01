import { onMounted, onUnmounted } from 'vue'
import { useRouter } from 'vue-router'
import { usePlayerStore } from '@/stores/player'
import { fileService } from '@/services/files'
import { toggleFullscreen } from './useFullscreen'

export function useKeyboardShortcuts(): void {
  const player = usePlayerStore()
  const router = useRouter()

  async function onKeydown(event: KeyboardEvent): Promise<void> {
    const target = event.target as HTMLElement | null
    if (
      target &&
      (target.tagName === 'INPUT' ||
        target.tagName === 'TEXTAREA' ||
        target.tagName === 'SELECT' ||
        target.isContentEditable)
    ) {
      return
    }

    switch (event.code) {
      case 'Space':
        event.preventDefault()
        await player.toggle()
        break
      case 'ArrowLeft':
        event.preventDefault()
        await player.seekBy(-10_000)
        break
      case 'ArrowRight':
        event.preventDefault()
        await player.seekBy(10_000)
        break
      case 'ArrowUp':
        event.preventDefault()
        await player.setVolume(player.snapshot.volume + 5)
        break
      case 'ArrowDown':
        event.preventDefault()
        await player.setVolume(player.snapshot.volume - 5)
        break
      case 'KeyN':
        await player.playNext()
        break
      case 'KeyP':
        await player.playPrevious()
        break
      case 'KeyR':
        player.cycleRepeatMode()
        break
      case 'KeyM':
        await player.toggleMute()
        break
      case 'KeyF':
        await toggleFullscreen()
        break
      case 'KeyO': {
        const files = await fileService.pickMedia()
        if (files[0]) {
          await player.openPath(files[0])
          await router.push({ name: 'player' })
        }
        break
      }
    }
  }

  onMounted(() => window.addEventListener('keydown', onKeydown))
  onUnmounted(() => window.removeEventListener('keydown', onKeydown))
}
