<script setup lang="ts">
import { computed, onMounted, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { usePlayerStore } from '@/stores/player'
import { useTabsStore, type AppTab, type TabDescriptor } from '@/stores/tabs'
import { fileService } from '@/services/files'
import pkg from '../../package.json'

const appVersion = pkg.version

const route = useRoute()
const router = useRouter()
const player = usePlayerStore()
const tabs = useTabsStore()
const { t } = useI18n()

const navItems = [
  { to: '/', key: 'nav.home', icon: 'home' },
  { to: '/player', key: 'nav.player', icon: 'play_circle' },
  { to: '/library', key: 'nav.library', icon: 'video_library' },
  { to: '/playlists', key: 'nav.playlists', icon: 'queue_music' },
  { to: '/streaming', key: 'nav.streaming', icon: 'podcasts' },
  { to: '/live', key: 'nav.live', icon: 'sensors' },
  { to: '/cast', key: 'nav.cast', icon: 'radio' },
  { to: '/following', key: 'nav.following', icon: 'group' },
  { to: '/profile', key: 'nav.profile', icon: 'person' },
  { to: '/settings', key: 'nav.settings', icon: 'settings' }
]

const tabMeta: Record<string, { titleKey: string; icon: string; closable: boolean }> = {
  home: { titleKey: 'nav.home', icon: 'home', closable: false },
  player: { titleKey: 'nav.player', icon: 'play_circle', closable: true },
  library: { titleKey: 'nav.library', icon: 'video_library', closable: true },
  playlists: { titleKey: 'nav.playlists', icon: 'queue_music', closable: true },
  streaming: { titleKey: 'nav.streaming', icon: 'podcasts', closable: true },
  live: { titleKey: 'nav.live', icon: 'sensors', closable: true },
  cast: { titleKey: 'nav.cast', icon: 'radio', closable: true },
  following: { titleKey: 'nav.following', icon: 'group', closable: true },
  profile: { titleKey: 'nav.profile', icon: 'person', closable: true },
  settings: { titleKey: 'nav.settings', icon: 'settings', closable: true },
  about: { titleKey: 'nav.about', icon: 'info', closable: true }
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
  <div class="vireo-shell" @dragover.prevent @drop.prevent="handleDrop">
    <aside class="vireo-sidebar">
      <RouterLink to="/" class="brand">
        <span class="brand-mark"><q-icon name="play_arrow" /></span>
        <span class="brand-text">
          <span class="brand-name">{{ t('app.name') }}</span>
          <span class="brand-tagline">{{ t('app.tagline') }}</span>
        </span>
      </RouterLink>

      <nav class="nav-group">
        <span class="nav-label">Navigation</span>
        <RouterLink
          v-for="item in navItems"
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

    <div class="vireo-main">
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

      <div class="vireo-tabbar" role="tablist" :aria-label="t('tabs.label')">
        <div
          v-for="tab in tabs.tabs"
          :key="tab.id"
          class="vireo-tab"
          :class="{ active: tab.id === tabs.activeId }"
          role="tab"
          :aria-selected="tab.id === tabs.activeId"
          tabindex="0"
          @click="activateTab(tab)"
          @keydown.enter.prevent="activateTab(tab)"
          @keydown.space.prevent="activateTab(tab)"
        >
          <q-icon :name="tab.icon" />
          <span class="vireo-tab-title">{{ tab.title }}</span>
          <q-btn
            v-if="tab.closable"
            flat
            dense
            round
            size="xs"
            icon="close"
            class="vireo-tab-close"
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
