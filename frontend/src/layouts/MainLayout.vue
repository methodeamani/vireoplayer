<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { usePlayerStore } from '@/stores/player'
import { useSettingsStore } from '@/stores/settings'
import { useTabsStore, type AppTab, type TabDescriptor } from '@/stores/tabs'
import { fileService } from '@/services/files'
import pkg from '../../package.json'
import brandIcon from '@/assets/vireoplayer-icon.png'
import brandLogo from '@/assets/vireoplayer-logo.png'

const appVersion = pkg.version

const route = useRoute()
const router = useRouter()
const player = usePlayerStore()
const settings = useSettingsStore()
const tabs = useTabsStore()
const { t } = useI18n()

const playerItems = [
  { to: '/', key: 'nav.home', icon: 'home' },
  { to: '/player', key: 'nav.player', icon: 'play_circle' },
  { to: '/library', key: 'nav.library', icon: 'video_library' },
  { to: '/playlists', key: 'nav.playlists', icon: 'queue_music' },
  { to: '/favorites', key: 'nav.favorites', icon: 'favorite' },
  { to: '/recent', key: 'nav.recent', icon: 'history' }
]

const aiPrimaryItems = [
  { to: '/ai/voice', key: 'nav.aiVoice', icon: 'mic' },
  { to: '/ai/music', key: 'nav.aiMusic', icon: 'music_note' },
  { to: '/ai/enhancement', key: 'nav.aiEnhancement', icon: 'auto_fix_high' },
  { to: '/ai/recommendations', key: 'nav.aiRecommendations', icon: 'psychology' }
]

const aiSingingItems = [
  { to: '/ai/singing/learn', key: 'nav.aiSingingLearn', icon: 'school' },
  { to: '/ai/singing/practice', key: 'nav.aiSingingPractice', icon: 'music_video' },
  { to: '/ai/singing/analyze', key: 'nav.aiSingingAnalyze', icon: 'analytics' }
]

const aiExtraItems = [
  { to: '/ai/voice-changer', key: 'nav.aiVoiceChanger', icon: 'transform' },
  { to: '/ai/singing-generator', key: 'nav.aiSingingGenerator', icon: 'smart_toy' },
  { to: '/ai/karaoke', key: 'nav.aiKaraoke', icon: 'karaoke' },
  { to: '/ai/vocal-remover', key: 'nav.aiVocalRemover', icon: 'layers' },
  { to: '/ai/duet', key: 'nav.aiDuet', icon: 'duo' }
]

const serviceItems = [
  { to: '/streaming', key: 'nav.streaming', icon: 'podcasts' },
  { to: '/live', key: 'nav.live', icon: 'sensors' },
  { to: '/cast', key: 'nav.cast', icon: 'radio' },
  { to: '/following', key: 'nav.following', icon: 'group' },
  { to: '/profile', key: 'nav.profile', icon: 'person' },
  { to: '/settings', key: 'nav.settings', icon: 'settings' }
]

const aiExpanded = ref(false)
let aiExpansionInitialized = false

watch(
  () => [settings.loaded, settings.settings.aiMenuExpanded] as const,
  ([loaded, expanded]) => {
    if (!loaded || aiExpansionInitialized) return
    aiExpanded.value = expanded
    aiExpansionInitialized = true
  },
  { immediate: true }
)

const tabMeta: Record<string, { titleKey: string; icon: string; closable: boolean }> = {
  home: { titleKey: 'nav.home', icon: 'home', closable: false },
  player: { titleKey: 'nav.player', icon: 'play_circle', closable: true },
  library: { titleKey: 'nav.library', icon: 'video_library', closable: true },
  playlists: { titleKey: 'nav.playlists', icon: 'queue_music', closable: true },
  favorites: { titleKey: 'nav.favorites', icon: 'favorite', closable: true },
  recent: { titleKey: 'nav.recent', icon: 'history', closable: true },
  streaming: { titleKey: 'nav.streaming', icon: 'podcasts', closable: true },
  live: { titleKey: 'nav.live', icon: 'sensors', closable: true },
  cast: { titleKey: 'nav.cast', icon: 'radio', closable: true },
  following: { titleKey: 'nav.following', icon: 'group', closable: true },
  profile: { titleKey: 'nav.profile', icon: 'person', closable: true },
  settings: { titleKey: 'nav.settings', icon: 'settings', closable: true },
  about: { titleKey: 'nav.about', icon: 'info', closable: true },
  aiVoice: { titleKey: 'nav.aiVoice', icon: 'mic', closable: true },
  aiMusic: { titleKey: 'nav.aiMusic', icon: 'music_note', closable: true },
  aiEnhancement: { titleKey: 'nav.aiEnhancement', icon: 'auto_fix_high', closable: true },
  aiRecommendations: { titleKey: 'nav.aiRecommendations', icon: 'psychology', closable: true },
  aiSingingLearn: { titleKey: 'nav.aiSingingLearn', icon: 'school', closable: true },
  aiSingingPractice: { titleKey: 'nav.aiSingingPractice', icon: 'music_video', closable: true },
  aiSingingAnalyze: { titleKey: 'nav.aiSingingAnalyze', icon: 'analytics', closable: true },
  aiVoiceChanger: { titleKey: 'nav.aiVoiceChanger', icon: 'transform', closable: true },
  aiSingingGenerator: { titleKey: 'nav.aiSingingGenerator', icon: 'smart_toy', closable: true },
  aiKaraoke: { titleKey: 'nav.aiKaraoke', icon: 'karaoke', closable: true },
  aiVocalRemover: { titleKey: 'nav.aiVocalRemover', icon: 'layers', closable: true },
  aiDuet: { titleKey: 'nav.aiDuet', icon: 'duo', closable: true }
}

tabs.initialize()
const startupTab = tabs.activeTab

function describeRoute(): TabDescriptor {
  if (route.name === 'userPageView') {
    const id = String(route.params.id ?? '')
    return {
      key: `page:${id}`,
      path: route.fullPath,
      title: String(route.query.title || t('tabs.remotePage')),
      icon: 'description',
      closable: true
    }
  }

  if (route.name === 'sharedPageView') {
    const owner = String(route.params.owner ?? '')
    const page = String(route.params.page ?? '')
    return {
      key: `shared:${owner}:${page}`,
      path: route.fullPath,
      title: String(route.query.title || t('tabs.remotePage')),
      icon: 'public',
      closable: true
    }
  }

  const name = String(route.name ?? 'home')
  const meta = tabMeta[name] ?? {
    titleKey: 'nav.home',
    icon: 'home',
    closable: true
  }

  return {
    key: name,
    path: route.fullPath,
    title: t(meta.titleKey),
    icon: meta.icon,
    closable: meta.closable
  }
}

watch(
  () => route.fullPath,
  () => {
    tabs.sync(describeRoute())
  },
  { immediate: true }
)

onMounted(() => {
  if (route.name === 'home' && startupTab && startupTab.path !== route.fullPath) {
    void router.replace(startupTab.path)
  }
})

const currentTitle = computed(
  () => tabs.activeTab?.title ?? t(tabMeta[String(route.name)]?.titleKey ?? 'nav.home')
)
const engineLabel = computed(() =>
  player.engine.available ? t('engine.available') : t('engine.unavailable')
)

async function activateTab(tab: AppTab): Promise<void> {
  tabs.activate(tab.id)
  if (route.fullPath !== tab.path) {
    await router.push(tab.path)
  }
}

async function closeTab(tab: AppTab): Promise<void> {
  const next = tabs.close(tab.id)
  if (next) {
    await router.push(next.path)
  }
}

async function openMedia(): Promise<void> {
  const files = await fileService.pickMedia()
  if (files.length > 0) {
    await player.openPath(files[0])
    await router.push({ name: 'player' })
  }
}

async function handleDrop(event: DragEvent): Promise<void> {
  const files = Array.from(event.dataTransfer?.files ?? [])
  const paths = files
    .map((file) => (file as File & { path?: string }).path)
    .filter((path): path is string => Boolean(path))
  if (paths.length > 0) {
    await player.openPath(paths[0])
    await router.push({ name: 'player' })
  }
}
</script>

<template>
  <div class="vireoplayer-shell" @dragover.prevent @drop.prevent="handleDrop">
    <aside class="vireoplayer-sidebar">
      <RouterLink to="/" class="brand">
        <span class="brand-mark"><img :src="brandIcon" alt="VireoPlayer" /></span>
        <img :src="brandLogo" alt="VireoPlayer" class="brand-logo" />
        <span class="brand-tagline">{{ t('app.tagline') }}</span>
      </RouterLink>

      <nav class="nav-group">
        <span class="nav-label">{{ t('nav.playerSection') }}</span>
        <RouterLink
          v-for="item in playerItems"
          :key="item.to"
          :to="item.to"
          class="nav-link"
        >
          <q-icon :name="item.icon" />
          <span>{{ t(item.key) }}</span>
        </RouterLink>
      </nav>

      <nav class="nav-group">
        <button
          type="button"
          class="nav-link nav-toggle"
          :class="{ open: aiExpanded }"
          @click="aiExpanded = !aiExpanded"
        >
          <q-icon name="psychology" />
          <span>{{ t('nav.aiFeatures') }}</span>
          <q-icon name="expand_more" class="nav-toggle-chevron" />
        </button>

        <div v-show="aiExpanded" class="nav-sublist">
          <RouterLink
            v-for="item in aiPrimaryItems"
            :key="item.to"
            :to="item.to"
            class="nav-link nav-link-indented"
          >
            <q-icon :name="item.icon" size="sm" />
            <span>{{ t(item.key) }}</span>
          </RouterLink>

          <span class="nav-sublabel">{{ t('nav.aiSingingCoach') }}</span>
          <RouterLink
            v-for="item in aiSingingItems"
            :key="item.to"
            :to="item.to"
            class="nav-link nav-link-deep"
          >
            <q-icon :name="item.icon" size="sm" />
            <span>{{ t(item.key) }}</span>
          </RouterLink>

          <RouterLink
            v-for="item in aiExtraItems"
            :key="item.to"
            :to="item.to"
            class="nav-link nav-link-indented"
          >
            <q-icon :name="item.icon" size="sm" />
            <span>{{ t(item.key) }}</span>
          </RouterLink>
        </div>
      </nav>

      <nav class="nav-group">
        <span class="nav-label">{{ t('nav.services') }}</span>
        <RouterLink
          v-for="item in serviceItems"
          :key="item.to"
          :to="item.to"
          class="nav-link"
        >
          <q-icon :name="item.icon" />
          <span>{{ t(item.key) }}</span>
        </RouterLink>
      </nav>

      <div class="sidebar-footer">
        <div class="sidebar-note">
          <strong>{{ t('app.name') }} · {{ appVersion }}</strong>
          {{ t('app.description') }}
        </div>
        <q-btn
          to="/about"
          flat
          no-caps
          icon="favorite"
          :label="t('common.donate')"
          class="full-width"
          color="primary"
        />
      </div>
    </aside>

    <div class="vireoplayer-main">
      <header class="topbar">
        <div class="topbar-title">
          <span class="topbar-eyebrow">{{ t('app.name') }} · {{ t('common.version') }} {{ appVersion }}</span>
          <h1>{{ currentTitle }}</h1>
        </div>
        <div class="topbar-actions">
          <span class="stat-pill" :class="player.engine.available ? 'ok' : 'off'">
            <span class="dot" />
            {{ engineLabel }}
          </span>
          <q-btn
            unelevated
            no-caps
            icon="folder_open"
            :label="t('common.openFile')"
            color="primary"
            text-color="dark"
            @click="openMedia"
          />
        </div>
      </header>

      <div class="vireoplayer-tabbar" role="tablist" :aria-label="t('tabs.label')">
        <div
          v-for="tab in tabs.tabs"
          :key="tab.id"
          class="vireoplayer-tab"
          :class="{ active: tab.id === tabs.activeId }"
          role="tab"
          :aria-selected="tab.id === tabs.activeId"
          tabindex="0"
          @click="activateTab(tab)"
          @keydown.enter.prevent="activateTab(tab)"
          @keydown.space.prevent="activateTab(tab)"
        >
          <q-icon :name="tab.icon" />
          <span class="vireoplayer-tab-title">{{ tab.title }}</span>
          <q-btn
            v-if="tab.closable"
            flat
            dense
            round
            size="xs"
            icon="close"
            class="vireoplayer-tab-close"
            :aria-label="t('tabs.close')"
            @click.stop="closeTab(tab)"
          />
        </div>
      </div>

      <main>
        <router-view v-slot="{ Component }">
          <keep-alive :max="24">
            <component :is="Component" :key="tabs.activeId || route.fullPath" />
          </keep-alive>
        </router-view>
      </main>
    </div>
  </div>
</template>
