<script setup lang="ts">
import { onActivated, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { Notify } from 'quasar'
import { usePlayerStore } from '@/stores/player'
import { useLibraryStore } from '@/stores/library'
import { historyService } from '@/services/history'
import { fileService } from '@/services/files'
import type { HistoryEntry } from '@/types'
import MediaCard from '@/components/common/MediaCard.vue'
import EmptyState from '@/components/common/EmptyState.vue'

const router = useRouter()
const player = usePlayerStore()
const library = useLibraryStore()
const { t } = useI18n()

const history = ref<HistoryEntry[]>([])

async function refresh(): Promise<void> {
  await Promise.all([
    player.refreshEngine(),
    library.load(),
    historyService
      .list(6)
      .then((entries) => {
        history.value = entries
      })
      .catch(() => undefined)
  ])
}

let isFirstActivation = true
onMounted(() => {
  void refresh()
})
onActivated(() => {
  if (isFirstActivation) {
    isFirstActivation = false
    return
  }
  void refresh()
})

async function openMedia(): Promise<void> {
  const files = await fileService.pickMedia()
  if (files.length === 0) return
  player.lastError = null
  await player.openPath(files[0])
  if (player.lastError) {
    Notify.create({ message: player.lastError, color: 'negative' })
    return
  }
  await router.push({ name: 'player' })
}

async function resume(entry: HistoryEntry): Promise<void> {
  player.lastError = null
  await player.openPath(entry.path)
  if (player.lastError) {
    Notify.create({ message: player.lastError, color: 'negative' })
    return
  }
  await router.push({ name: 'player' })
}

function progressOf(entry: HistoryEntry): number {
  return entry.durationMs > 0 ? entry.positionMs / entry.durationMs : 0
}
</script>

<template>
  <div class="page">
    <section class="hero">
      <div>
        <span class="eyebrow">{{ t('home.eyebrow') }}</span>
        <h2>{{ t('home.title') }}</h2>
        <p>{{ t('home.subtitle') }}</p>
        <div class="hero-actions">
          <q-btn
            unelevated
            no-caps
            size="md"
            icon="play_arrow"
            :label="t('common.openFile')"
            color="primary"
            text-color="dark"
            @click="openMedia"
          />
          <q-btn
            outline
            no-caps
            size="md"
            icon="podcasts"
            :label="t('home.openStream')"
            color="primary"
            @click="router.push({ name: 'streaming' })"
          />
        </div>
      </div>

      <aside class="hero-aside">
        <div class="hero-stat">
          <q-icon name="memory" />
          <div>
            <strong>{{ player.engine.available ? t('engine.available') : t('engine.unavailable') }}</strong>
            <span>{{ player.engine.version ?? player.engine.message }}</span>
          </div>
        </div>
        <div class="hero-stat">
          <q-icon name="video_library" />
          <div>
            <strong>{{ library.items.length }} {{ t('library.items').toLowerCase() }}</strong>
            <span>{{ library.roots.length }} {{ t('library.roots').toLowerCase() }}</span>
          </div>
        </div>
        <div class="hero-stat">
          <q-icon name="shield" />
          <div>
            <strong>{{ t('home.principles') }}</strong>
            <span>{{ t('home.principlesDetail') }}</span>
          </div>
        </div>
      </aside>
    </section>

    <section>
      <div class="section-title">
        <h3>{{ t('home.recent') }}</h3>
        <q-btn
          flat
          dense
          no-caps
          :label="t('nav.library')"
          icon-right="arrow_forward"
          color="primary"
          @click="router.push({ name: 'library' })"
        />
      </div>

      <div v-if="history.length > 0" class="grid-cards">
        <MediaCard
          v-for="entry in history"
          :key="entry.id"
          :title="entry.title"
          :path="entry.path"
          :kind="entry.kind"
          :progress="progressOf(entry)"
          @open="resume(entry)"
        />
      </div>
      <div v-else class="panel">
        <EmptyState
          icon="history"
          :title="t('home.recentEmpty')"
          :text="t('home.libraryHint')"
        >
          <q-btn
            unelevated
            no-caps
            color="primary"
            text-color="dark"
            :label="t('common.openFile')"
            @click="openMedia"
          />
        </EmptyState>
      </div>
    </section>

    <section>
      <div class="section-title">
        <h3>{{ t('home.quickActions') }}</h3>
      </div>
      <div class="grid-cards">
        <article class="media-card" @click="router.push({ name: 'library' })">
          <div class="media-thumb"><q-icon name="video_library" /></div>
          <div class="media-title">{{ t('library.title') }}</div>
          <div class="media-path">{{ t('library.subtitle') }}</div>
        </article>
        <article class="media-card" @click="router.push({ name: 'playlists' })">
          <div class="media-thumb"><q-icon name="queue_music" /></div>
          <div class="media-title">{{ t('playlists.title') }}</div>
          <div class="media-path">{{ t('playlists.subtitle') }}</div>
        </article>
        <article class="media-card" @click="router.push({ name: 'streaming' })">
          <div class="media-thumb"><q-icon name="podcasts" /></div>
          <div class="media-title">{{ t('streaming.title') }}</div>
          <div class="media-path">{{ t('streaming.subtitle') }}</div>
        </article>
        <article class="media-card" @click="router.push({ name: 'settings' })">
          <div class="media-thumb"><q-icon name="tune" /></div>
          <div class="media-title">{{ t('settings.title') }}</div>
          <div class="media-path">{{ t('settings.subtitle') }}</div>
        </article>
      </div>
    </section>
  </div>
</template>
