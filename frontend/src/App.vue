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
import { listenForDeepLinks } from '@/services/deepLink'

const settings = useSettingsStore()
const player = usePlayerStore()
const library = useLibraryStore()
const tabs = useTabsStore()
const router = useRouter()
const { t } = useI18n()

let disposeDeepLinks: (() => void) | null = null

async function handleDeepLink(uri: string): Promise<void> {
  if (!uri.startsWith('vireo://')) return
  if (uri.startsWith('vireo://identity/')) {
    await router.push({ name: 'profile', query: { identityLink: uri } })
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
