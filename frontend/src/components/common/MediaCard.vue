<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import type { MediaKind } from '@/types'

const props = defineProps<{
  title: string
  path: string
  kind: MediaKind
  progress?: number
  favorite?: boolean
  subtitle?: string
}>()

const emit = defineEmits<{ open: []; toggleFavorite: [] }>()
const { t } = useI18n()

const icon = computed(() => {
  if (props.kind === 'audio') return 'graphic_eq'
  if (props.kind === 'stream') return 'podcasts'
  return 'movie'
})

const kindLabel = computed(() => {
  if (props.kind === 'audio') return t('library.audio')
  if (props.kind === 'stream') return t('nav.streaming')
  return t('library.videos')
})
</script>

<template>
  <article class="media-card" @click="emit('open')">
    <button
      v-if="favorite !== undefined"
      type="button"
      class="media-favorite"
      :class="{ active: favorite }"
      :aria-label="favorite ? t('common.removeFavorite') : t('common.addFavorite')"
      @click.stop="emit('toggleFavorite')"
    >
      <q-icon :name="favorite ? 'favorite' : 'favorite_border'" />
    </button>
    <div class="media-thumb">
      <span class="kind">{{ kindLabel }}</span>
      <q-icon :name="icon" />
    </div>
    <div>
      <div class="media-title">{{ title }}</div>
      <div class="media-path">{{ subtitle ?? path }}</div>
    </div>
    <div v-if="progress !== undefined && progress > 0" class="progress-line">
      <span :style="{ width: `${Math.min(100, progress * 100)}%` }" />
    </div>
  </article>
</template>
