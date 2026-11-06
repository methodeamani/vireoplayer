<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import type { MediaDescriptor } from '@/types'

const props = defineProps<{
  media: MediaDescriptor | null
  engineAvailable: boolean
  isPlaying: boolean
}>()

const emit = defineEmits<{ fullscreen: [] }>()
const { t } = useI18n()
const dragging = ref(false)

const isAudio = computed(() => props.media?.kind === 'audio')
const isStream = computed(() => props.media?.kind === 'stream')

function onDragOver(): void {
  dragging.value = true
}

function onDragLeave(): void {
  dragging.value = false
}

function onDrop(): void {
  dragging.value = false
}
</script>

<template>
  <section
    class="player-surface"
    :class="{ 'is-dragging': dragging }"
    @dragover.prevent="onDragOver"
    @dragleave.prevent="onDragLeave"
    @drop.prevent="onDrop"
    @dblclick="emit('fullscreen')"
  >
    <div class="surface-grid" />
    <div class="surface-badge">
      <span class="dot" />
      {{ t('player.surface') }}
    </div>
    <div class="surface-meta">
      {{ isStream ? 'STREAM' : isAudio ? 'AUDIO' : 'VIDEO' }}
    </div>

    <div class="surface-content">
      <template v-if="!media">
        <q-icon name="play_circle_outline" />
        <strong>{{ t('player.noMedia') }}</strong>
        <span>{{ t('player.openHint') }}</span>
        <span class="legal">{{ t('player.surfaceHint') }}</span>
      </template>

      <template v-else>
        <div v-if="isAudio && isPlaying" class="equalizer" aria-hidden="true">
          <span /><span /><span /><span /><span />
        </div>
        <q-icon v-else :name="isAudio ? 'graphic_eq' : isStream ? 'podcasts' : 'movie'" />
        <strong>{{ media.title }}</strong>
        <span>{{ media.path }}</span>
        <span class="legal">
          {{ engineAvailable ? t('player.surfaceHint') : t('engine.installHint') }}
        </span>
      </template>
    </div>
  </section>
</template>
