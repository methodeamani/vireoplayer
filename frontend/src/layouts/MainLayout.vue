<script setup lang="ts">
import { computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { usePlayerStore } from '@/stores/player'
import { fileService } from '@/services/files'

const route = useRoute()
const router = useRouter()
const player = usePlayerStore()
const { t } = useI18n()

const navItems = [
  { to: '/', key: 'nav.home', icon: 'home' },
  { to: '/player', key: 'nav.player', icon: 'play_circle' },
  { to: '/library', key: 'nav.library', icon: 'video_library' },
  { to: '/playlists', key: 'nav.playlists', icon: 'queue_music' },
  { to: '/streaming', key: 'nav.streaming', icon: 'podcasts' },
  { to: '/profile', key: 'nav.profile', icon: 'person' },
  { to: '/settings', key: 'nav.settings', icon: 'settings' }
]

const titles: Record<string, string> = {
  home: 'nav.home',
  player: 'nav.player',
  library: 'nav.library',
  playlists: 'nav.playlists',
  streaming: 'nav.streaming',
  profile: 'nav.profile',
  settings: 'nav.settings',
  about: 'nav.about'
}

const currentTitle = computed(() => t(titles[String(route.name)] ?? 'nav.home'))
const engineLabel = computed(() =>
  player.engine.available ? t('engine.available') : t('engine.unavailable')
)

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
          <strong>{{ t('app.name') }} · 0.1.0</strong>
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
          <span class="topbar-eyebrow">{{ t('app.name') }} · {{ t('common.version') }} 0.1.0</span>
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

      <main>
        <router-view />
      </main>
    </div>
  </div>
</template>
