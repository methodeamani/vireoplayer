<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Notify } from 'quasar'
import { usePlayerStore } from '@/stores/player'
import { fileService } from '@/services/files'
import { generateSubtitleFile } from '@/services/subtitles'
import { toggleFullscreen } from '@/composables/useFullscreen'
import { useKeyboardShortcuts } from '@/composables/useKeyboardShortcuts'
import { formatTime } from '@/composables/useFormatters'
import PlayerSurface from '@/components/player/PlayerSurface.vue'
import PlayerControls from '@/components/player/PlayerControls.vue'
import EqualizerPanel from '@/components/player/EqualizerPanel.vue'

const player = usePlayerStore()
const { t } = useI18n()
const activeTab = ref<'tracks' | 'subtitles' | 'equalizer' | 'info' | 'queue'>('tracks')
const subtitleBusy = ref(false)

useKeyboardShortcuts()

onMounted(async () => {
  await player.refreshEngine()
  if (player.current) {
    player.startPolling()
    await player.refreshTracks()
  }
})

function trackLabel(id: number, name: string): string {
  if (id < 0) return t('player.disabled')
  return name.trim() || `${t('player.track')} ${id}`
}

const delayLabel = computed(() => `${(player.subtitleDelayMs / 1000).toFixed(1)} s`)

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
  if (files.length > 0) {
    if (files.length === 1) {
      await player.openPath(files[0])
    } else {
      // Ajouter plusieurs fichiers à la file
      const items = files.map((path) => ({
        path,
        title: path.split('/').pop() || path,
        kind: 'video' as const,
        durationMs: 0
      }))
      player.addMultipleToQueue(items as any, { playNow: true, clearFirst: !player.hasQueue })
    }
  }
}

async function loadSubtitle(): Promise<void> {
  const path = await fileService.pickSubtitle()
  if (path) await player.loadSubtitle(path)
}

async function generateSubtitle(): Promise<void> {
  if (!player.current?.path) return

  subtitleBusy.value = true
  try {
    const path = await generateSubtitleFile(player.current.path)
    if (!path) return
    await player.loadSubtitle(path)
    await player.refreshTracks()
    Notify.create({ message: t('player.subtitleGenerated'), color: 'positive' })
  } catch (error) {
    const message =
      error instanceof Error && error.message === 'no_segments'
        ? t('player.subtitleEmpty')
        : error instanceof Error
          ? error.message
          : String(error)
    Notify.create({ message, color: 'negative' })
  } finally {
    subtitleBusy.value = false
  }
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

function selectTab(tab: 'tracks' | 'subtitles' | 'equalizer' | 'info' | 'queue'): void {
  activeTab.value = tab
  if (tab === 'tracks') void player.refreshTracks()
}

function removeQueueItem(index: number): void {
  player.removeFromQueue(index)
}

function playQueueItem(index: number): void {
  player.playQueueItem(index)
}

function getRepeatIcon(): string {
  if (player.repeatMode === 'one') return 'repeat_one'
  if (player.repeatMode === 'all') return 'repeat'
  return 'repeat'
}

function getRepeatTooltip(): string {
  if (player.repeatMode === 'one') return t('player.repeatOne')
  if (player.repeatMode === 'all') return t('player.repeatAll')
  return t('player.repeatOff')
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
        <div v-if="player.hasQueue" class="queue-controls" style="display: flex; gap: 4px; align-items: center; margin-left: 8px;">
          <q-btn
            flat
            round
            dense
            :icon="player.shuffle ? 'shuffle_on' : 'shuffle'"
            :color="player.shuffle ? 'primary' : undefined"
            :aria-label="t('player.shuffle')"
            @click="player.toggleShuffle"
          >
            <q-tooltip>{{ t('player.shuffle') }}</q-tooltip>
          </q-btn>
          <q-btn
            flat
            round
            dense
            :icon="getRepeatIcon()"
            :color="player.repeatMode !== 'off' ? 'primary' : undefined"
            :aria-label="getRepeatTooltip()"
            @click="player.cycleRepeatMode"
          >
            <q-tooltip>{{ getRepeatTooltip() }}</q-tooltip>
          </q-btn>
        </div>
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
          :can-play-previous="player.canPlayPrevious"
          :can-play-next="player.canPlayNext"
          :repeat-mode="player.repeatMode"
          @toggle="player.toggle"
          @stop="player.stop"
          @previous="player.playPrevious"
          @next="player.playNext"
          @repeat="player.cycleRepeatMode"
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
            :aria-label="t('player.tracks')"
            @click="selectTab('tracks')"
          >
            <q-icon name="audiotrack" />
            <q-tooltip>{{ t('player.tracks') }}</q-tooltip>
          </button>
          <button
            class="side-tab"
            :class="{ active: activeTab === 'subtitles' }"
            :aria-label="t('player.subtitles')"
            @click="selectTab('subtitles')"
          >
            <q-icon name="subtitles" />
            <q-tooltip>{{ t('player.subtitles') }}</q-tooltip>
          </button>
          <button
            class="side-tab"
            :class="{ active: activeTab === 'equalizer' }"
            :aria-label="t('player.equalizer')"
            @click="selectTab('equalizer')"
          >
            <q-icon name="equalizer" />
            <q-tooltip>{{ t('player.equalizer') }}</q-tooltip>
          </button>
          <button
            class="side-tab"
            :class="{ active: activeTab === 'queue' }"
            :aria-label="t('player.queue')"
            @click="selectTab('queue')"
          >
            <q-icon name="queue_music" />
            <q-tooltip>{{ t('player.queue') }}</q-tooltip>
          </button>
          <button
            class="side-tab"
            :class="{ active: activeTab === 'info' }"
            :aria-label="t('player.info')"
            @click="selectTab('info')"
          >
            <q-icon name="info" />
            <q-tooltip>{{ t('player.info') }}</q-tooltip>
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
          <q-btn
            no-caps
            class="full-width q-mb-md"
            icon="auto_awesome"
            :label="t('player.generateSubtitle')"
            color="primary"
            :loading="subtitleBusy"
            :disable="!player.current || subtitleBusy"
            @click="generateSubtitle"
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

        <div v-else-if="activeTab === 'queue'" class="panel panel-pad">
          <div v-if="player.hasQueue" class="queue-panel">
            <div class="queue-header">
              <h4>{{ t('player.queueTitle', { count: player.queueLength }) }}</h4>
              <q-btn
                flat
                dense
                icon="clear_all"
                :label="t('player.clearQueue')"
                color="negative"
                @click="player.clearQueue"
              />
            </div>
            <div class="queue-list" style="max-height: 300px; overflow-y: auto;">
              <div
                v-for="(item, index) in player.queue"
                :key="index"
                class="queue-item"
                :class="{ active: index === player.currentQueueIndex, playing: index === player.currentQueueIndex && player.isPlaying }"
                @click="playQueueItem(index)"
              >
                <div class="queue-index">{{ index + 1 }}</div>
                <q-icon :name="item.kind === 'audio' ? 'graphic_eq' : 'movie'" color="primary" />
                <div class="queue-info" style="flex: 1; min-width: 0;">
                  <div class="queue-title">{{ item.title }}</div>
                  <div class="queue-duration" v-if="item.durationMs">
                    {{ formatTime(item.durationMs) }}
                  </div>
                </div>
                <q-btn
                  flat
                  round
                  dense
                  icon="play_arrow"
                  color="primary"
                  size="sm"
                  @click.stop="playQueueItem(index)"
                />
                <q-btn
                  flat
                  round
                  dense
                  icon="delete_outline"
                  color="grey-6"
                  size="sm"
                  @click.stop="removeQueueItem(index)"
                />
              </div>
            </div>
          </div>
          <div v-else class="empty-state">
            <q-icon name="queue_music" />
            <strong>{{ t('player.queueEmpty') }}</strong>
            <span>{{ t('player.queueEmptyHint') }}</span>
          </div>
        </div>

        <div class="panel panel-pad">
          <div class="section-title">
            <h3>{{ t('player.shortcuts') }}</h3>
          </div>
          <div class="field-row"><span class="legal">Espace · {{ t('player.shortcutSpace') }}</span></div>
          <div class="field-row"><span class="legal">← → · {{ t('player.shortcutArrows') }}</span></div>
          <div class="field-row"><span class="legal">↑ ↓ · {{ t('player.shortcutVolume') }}</span></div>
          <div class="field-row"><span class="legal">N / P · {{ t('player.shortcutNavigation') }}</span></div>
          <div class="field-row"><span class="legal">R · {{ t('player.shortcutRepeat') }}</span></div>
          <div class="field-row"><span class="legal">M · {{ t('player.shortcutMute') }}</span></div>
          <div class="field-row"><span class="legal">F · {{ t('player.shortcutFullscreen') }}</span></div>
          <div class="field-row"><span class="legal">O · {{ t('player.shortcutOpen') }}</span></div>
        </div>
      </aside>
    </div>
  </div>
</template>
