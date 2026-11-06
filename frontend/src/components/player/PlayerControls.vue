<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import type { MediaDescriptor, PlaybackSnapshot } from '@/types'
import { formatTime } from '@/composables/useFormatters'

const props = defineProps<{
  snapshot: PlaybackSnapshot
  media: MediaDescriptor | null
  isPlaying: boolean
  hasMedia: boolean
}>()

const emit = defineEmits<{
  toggle: []
  stop: []
  seek: [positionMs: number]
  volume: [volume: number]
  mute: []
  fullscreen: []
  rate: [rate: number]
  aspectRatio: [ratio: string]
}>()

const { t } = useI18n()

const rates = [0.5, 0.75, 1, 1.25, 1.5, 2]
const ratios = ['Auto', '16:9', '4:3', '21:9', '1:1']

function onSeek(value: number | null): void {
  if (typeof value === 'number') emit('seek', value)
}

function onVolume(value: number | null): void {
  if (typeof value === 'number') emit('volume', value)
}

function volumeIcon(): string {
  if (props.snapshot.muted || props.snapshot.volume === 0) return 'volume_off'
  if (props.snapshot.volume < 45) return 'volume_down'
  return 'volume_up'
}
</script>

<template>
  <div class="player-controls">
    <div class="controls-row">
      <span class="time-label">{{ formatTime(snapshot.positionMs) }}</span>
      <q-slider
        class="col"
        :model-value="snapshot.positionMs"
        :min="0"
        :max="Math.max(snapshot.durationMs, 1)"
        :step="1000"
        color="primary"
        :disable="!hasMedia"
        @update:model-value="onSeek"
      />
      <span class="time-label">{{ formatTime(snapshot.durationMs) }}</span>
    </div>

    <div class="controls-row">
      <q-btn round flat icon="skip_previous" :disable="!hasMedia" :aria-label="t('player.stop')" />
      <q-btn
        round
        unelevated
        color="primary"
        text-color="dark"
        size="md"
        :icon="isPlaying ? 'pause' : 'play_arrow'"
        :disable="!hasMedia"
        :aria-label="isPlaying ? t('player.pause') : t('player.play')"
        @click="emit('toggle')"
      />
      <q-btn
        round
        flat
        icon="stop"
        :disable="!hasMedia"
        :aria-label="t('player.stop')"
        @click="emit('stop')"
      />
      <q-btn round flat icon="skip_next" :disable="!hasMedia" :aria-label="t('player.play')" />

      <div class="spacer" />

      <q-btn
        round
        flat
        :icon="volumeIcon()"
        :aria-label="snapshot.muted ? t('player.unmute') : t('player.mute')"
        @click="emit('mute')"
      />
      <q-slider
        style="width: 110px"
        :model-value="snapshot.volume"
        :min="0"
        :max="100"
        color="primary"
        @update:model-value="onVolume"
      />

      <q-btn flat no-caps icon="speed" :label="`${snapshot.rate}×`">
        <q-menu anchor="bottom middle" self="top middle">
          <q-list dense style="min-width: 120px">
            <q-item
              v-for="rate in rates"
              :key="rate"
              clickable
              v-close-popup
              @click="emit('rate', rate)"
            >
              <q-item-section>{{ rate }}×</q-item-section>
              <q-item-section v-if="rate === snapshot.rate" side>
                <q-icon name="check" color="primary" />
              </q-item-section>
            </q-item>
          </q-list>
        </q-menu>
      </q-btn>

      <q-btn flat no-caps icon="aspect_ratio" :label="t('player.aspectRatio')">
        <q-menu anchor="bottom middle" self="top middle">
          <q-list dense style="min-width: 150px">
            <q-item
              v-for="ratio in ratios"
              :key="ratio"
              clickable
              v-close-popup
              @click="emit('aspectRatio', ratio)"
            >
              <q-item-section>{{ ratio }}</q-item-section>
            </q-item>
          </q-list>
        </q-menu>
      </q-btn>

      <q-btn
        round
        flat
        icon="fullscreen"
        :aria-label="t('player.fullscreen')"
        @click="emit('fullscreen')"
      />
    </div>
  </div>
</template>
