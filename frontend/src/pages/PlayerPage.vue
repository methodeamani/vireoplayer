<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { usePlayerStore } from '@/stores/player'
import { fileService } from '@/services/files'
import { toggleFullscreen } from '@/composables/useFullscreen'
import { useKeyboardShortcuts } from '@/composables/useKeyboardShortcuts'
import { formatTime } from '@/composables/useFormatters'
import PlayerSurface from '@/components/player/PlayerSurface.vue'
import PlayerControls from '@/components/player/PlayerControls.vue'
import EqualizerPanel from '@/components/player/EqualizerPanel.vue'

const player = usePlayerStore()
const { t } = useI18n()
const activeTab = ref<'tracks' | 'subtitles' | 'equalizer' | 'info'>('tracks')

useKeyboardShortcuts()

onMounted(async () => {
  await player.refreshEngine()
  if (player.current) {
    player.startPolling()
    await player.refreshTracks()
  }
})

const kindLabel = computed(() => {
  const kind = player.current?.kind
  if (kind === 'audio') return t('library.audio')
  if (kind === 'stream') return t('nav.streaming')
  return t('library.videos')
})

const delayLabel = computed(() => `${(player.subtitleDelayMs / 1000).toFixed(1)} s`)

function trackLabel(id: number, name: string): string {
  if (id < 0) return t('player.disabled')
  return name.trim() || `${t('player.track')} ${id}`
}

const audioOptions = computed(() =>
  player.tracks.audio.map((track) => ({
    label: trackLabel(track.id, track.name),
    value: track.id
  }))
)

const subtitleOptions = computed(() =>
  player.tracks.subtitles.map((track) => ({
    label: trackLabel(track.id, track.name),
    value: track.id
  }))
)

async function openMedia(): Promise<void> {
  const files = await fileService.pickMedia()
  if (files[0]) await player.openPath(files[0])
}

async function loadSubtitle(): Promise<void> {
  const path = await fileService.pickSubtitle()
  if (path) await player.loadSubtitle(path)
}

async function onDelay(value: number | null): Promise<void> {
  if (typeof value === 'number') await player.setSubtitleDelay(value)
}

async function onAudioTrack(value: number | null): Promise<void> {
  if (typeof value === 'number') await player.setAudioTrack(value)
}

async function onSubtitleTrack(value: number | null): Promise<void> {
  if (typeof value === 'number') await player.setSubtitleTrack(value)
}

function selectTab(tab: 'tracks' | 'subtitles' | 'equalizer' | 'info'): void {
  activeTab.value = tab
  if (tab === 'tracks') void player.refreshTracks()
}
</script>

<template>
  <div class="page">
    <div class="page-head">
      <div>
        <h2>{{ t('player.surface') }}</h2>
        <p>{{ t('player.surfaceHint') }}</p>
      </div>
      <div class="page-actions">
        <q-btn
          outline
          no-caps
          icon="folder_open"
          :label="t('common.openFile')"
          color="primary"
          @click="openMedia"
        />
        <q-btn
          v-if="player.current"
          flat
          no-caps
          icon="stop"
          :label="t('player.stop')"
          @click="player.stop"
        />
      </div>
    </div>

    <div v-if="player.lastError" class="notice">
      <q-icon name="warning" />
      <span>{{ player.lastError }}</span>
    </div>

    <div class="player-layout">
      <div class="player-stage">
        <PlayerSurface
          :media="player.current"
          :engine-available="player.engine.available"
          :is-playing="player.isPlaying"
          @fullscreen="toggleFullscreen"
        />
        <PlayerControls
          :snapshot="player.snapshot"
          :media="player.current"
          :is-playing="player.isPlaying"
          :has-media="player.hasMedia"
          @toggle="player.toggle"
          @stop="player.stop"
          @seek="player.seek"
          @volume="player.setVolume"
          @mute="player.toggleMute"
          @fullscreen="toggleFullscreen"
          @rate="player.setRate"
          @aspect-ratio="player.setAspectRatio"
        />
      </div>

      <aside class="player-side">
        <div class="side-tabs">
          <button
            class="side-tab"
            :class="{ active: activeTab === 'tracks' }"
            @click="selectTab('tracks')"
          >
            {{ t('player.tracks') }}
          </button>
          <button
            class="side-tab"
            :class="{ active: activeTab === 'subtitles' }"
            @click="selectTab('subtitles')"
          >
            {{ t('player.subtitles') }}
          </button>
          <button
            class="side-tab"
            :class="{ active: activeTab === 'equalizer' }"
            @click="selectTab('equalizer')"
          >
            {{ t('player.equalizer') }}
          </button>
          <button
            class="side-tab"
            :class="{ active: activeTab === 'info' }"
            @click="selectTab('info')"
          >
            {{ t('player.info') }}
          </button>
        </div>

        <div v-if="activeTab === 'tracks'" class="panel panel-pad">
          <div class="field-row">
            <label>{{ t('player.audioTrack') }}</label>
            <q-select
              :model-value="player.tracks.audioTrackId"
              :options="audioOptions"
              outlined
              dense
              emit-value
              map-options
              :placeholder="t('player.noTracks')"
              :disable="!player.current || player.tracks.audio.length === 0"
              @update:model-value="onAudioTrack"
            />
          </div>
          <div class="field-row">
            <label>{{ t('player.subtitleTrack') }}</label>
            <q-select
              :model-value="player.tracks.subtitleTrackId"
              :options="subtitleOptions"
              outlined
              dense
              emit-value
              map-options
              :placeholder="t('player.noTracks')"
              :disable="!player.current || player.tracks.subtitles.length === 0"
              @update:model-value="onSubtitleTrack"
            />
          </div>
          <p class="legal">{{ t('player.tracksHint') }}</p>
        </div>

        <div v-else-if="activeTab === 'subtitles'" class="panel panel-pad">
          <q-btn
            outline
            no-caps
            class="full-width q-mb-md"
            icon="subtitles"
            :label="t('player.loadSubtitle')"
            color="primary"
            :disable="!player.current"
            @click="loadSubtitle"
          />
          <div class="field-row">
            <label>{{ t('player.subtitleDelay') }} · {{ delayLabel }}</label>
            <q-slider
              :model-value="player.subtitleDelayMs"
              :min="-5000"
              :max="5000"
              :step="100"
              color="primary"
              label
              :label-value="delayLabel"
              @update:model-value="onDelay"
            />
          </div>
          <p class="legal">{{ t('player.subtitleDelayHint') }}</p>
          <p class="legal">{{ t('player.subtitleStyleHint') }}</p>
        </div>

        <EqualizerPanel v-else-if="activeTab === 'equalizer'" />

        <div v-else class="panel panel-pad">
          <div class="field-row">
            <label>{{ t('player.info') }}</label>
            <div class="list-row" v-if="player.current">
              <div class="body">
                <strong>{{ player.current.title }}</strong>
                <span>{{ player.current.path }}</span>
              </div>
            </div>
            <p v-else class="legal">{{ t('player.noMedia') }}</p>
          </div>
          <div class="field-row">
            <label>{{ t('player.type') }}</label>
            <span>{{ kindLabel }}</span>
          </div>
          <div class="field-row">
            <label>{{ t('player.duration') }}</label>
            <span>{{ formatTime(player.snapshot.durationMs) }}</span>
          </div>
          <div class="field-row">
            <label>{{ t('player.engine') }}</label>
            <span>{{ player.engine.backend }} {{ player.engine.version ?? '' }}</span>
          </div>
        </div>

        <div class="panel panel-pad">
          <div class="section-title">
            <h3>{{ t('player.shortcuts') }}</h3>
          </div>
          <div class="field-row"><span class="legal">Espace · {{ t('player.shortcutSpace') }}</span></div>
          <div class="field-row"><span class="legal">← → · {{ t('player.shortcutArrows') }}</span></div>
          <div class="field-row"><span class="legal">↑ ↓ · {{ t('player.shortcutVolume') }}</span></div>
          <div class="field-row"><span class="legal">M · {{ t('player.shortcutMute') }}</span></div>
          <div class="field-row"><span class="legal">F · {{ t('player.shortcutFullscreen') }}</span></div>
          <div class="field-row"><span class="legal">O · {{ t('player.shortcutOpen') }}</span></div>
        </div>
      </aside>
    </div>
  </div>
</template>
