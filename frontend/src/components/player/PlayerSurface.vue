<script setup lang="ts">
import { computed, onActivated, onDeactivated, onMounted, onUnmounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { mediaService } from '@/services/media'
import type { MediaDescriptor } from '@/types'

const props = defineProps<{
  media: MediaDescriptor | null
  engineAvailable: boolean
  isPlaying: boolean
}>()

const emit = defineEmits<{ fullscreen: [] }>()
const { t } = useI18n()
const dragging = ref(false)
const surface = ref<HTMLElement | null>(null)

const isAudio = computed(() => props.media?.kind === 'audio')
const isStream = computed(() => props.media?.kind === 'stream')

let observer: ResizeObserver | null = null
let active = true

function syncSurface(): void {
  const element = surface.value
  if (!element) return
  const rect = element.getBoundingClientRect()
  void mediaService
    .setVideoSurface({
      x: rect.left,
      y: rect.top,
      width: rect.width,
      height: rect.height,
      visible: active && props.media?.kind === 'video' && props.engineAvailable
    })
    .catch(() => undefined)
}

function onDragOver(): void {
  dragging.value = true
}

function onDragLeave(): void {
  dragging.value = false
}

function onDrop(): void {
  dragging.value = false
}

onMounted(() => {
  observer = new ResizeObserver(() => syncSurface())
  if (surface.value) observer.observe(surface.value)
  window.addEventListener('resize', syncSurface)
  window.addEventListener('scroll', syncSurface, true)
  syncSurface()
})

onActivated(() => {
  active = true
  syncSurface()
})

onDeactivated(() => {
  active = false
  syncSurface()
})

onUnmounted(() => {
  active = false
  observer?.disconnect()
  observer = null
  window.removeEventListener('resize', syncSurface)
  window.removeEventListener('scroll', syncSurface, true)
  void mediaService
    .setVideoSurface({ x: 0, y: 0, width: 0, height: 0, visible: false })
    .catch(() => undefined)
})

watch(
  () => [props.media?.kind, props.engineAvailable, props.isPlaying],
  () => syncSurface()
)
</script>

<template>
  <section
    ref="surface"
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
