<script setup lang="ts">
import { onBeforeUnmount, onMounted } from 'vue'
import { useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { Notify } from 'quasar'
import { useSettingsStore } from '@/stores/settings'
import { usePlayerStore } from '@/stores/player'
import { useLibraryStore } from '@/stores/library'
import { useTabsStore } from '@/stores/tabs'
import { userProfileService } from '@/services/userProfile'
import { listenForDeepLinks, parseVireoPlayerDeepLink } from '@/services/deepLink'

const settings = useSettingsStore()
const player = usePlayerStore()
const library = useLibraryStore()
const tabs = useTabsStore()
const router = useRouter()
const { t } = useI18n()

let disposeDeepLinks: (() => void) | null = null

async function handleDeepLink(uri: string): Promise<void> {
  if (!uri.startsWith('vireoplayer://')) return
  if (uri.startsWith('vireoplayer://identity/')) {
    await router.push({ name: 'profile', query: { identityLink: uri } })
    return
  }

  const link = parseVireoPlayerDeepLink(uri)
  if (link) {
    if (link.kind === 'live') {
      const query: Record<string, string> = { session: link.session }
      if (link.broadcaster) query.broadcaster = link.broadcaster
      if (link.title) query.title = link.title
      await router.push({ name: 'live', query })
      return
    }
    if (link.kind === 'cast') {
      await player.openStream(link.url)
      await router.push({ name: 'player' })
      return
    }
    const query: Record<string, string> = { playlist: link.playlist }
    if (link.owner) query.owner = link.owner
    await router.push({ name: 'playlists', query })
    return
  }

  try {
    const page = await userProfileService.cacheShareLink(uri)
    const target = router.resolve({
      name: 'sharedPageView',
      params: { owner: page.ownerId, page: page.pageId },
      query: { title: page.title }
    })
    tabs.sync({
      key: `shared:${page.ownerId}:${page.pageId}`,
      path: target.fullPath,
      title: page.title || t('tabs.remotePage'),
      icon: 'public',
      closable: true
    })
    await router.push(target)
  } catch (err) {
    Notify.create({
      message: err instanceof Error ? err.message : String(err),
      color: 'negative'
    })
  }
}

onMounted(async () => {
  disposeDeepLinks = await listenForDeepLinks(handleDeepLink)
  await settings.load()
  await player.refreshEngine()
  await library.initScanListeners()
})

onBeforeUnmount(() => {
  disposeDeepLinks?.()
  library.disposeScanListeners()
})
</script>

<template>
  <router-view />
</template>
