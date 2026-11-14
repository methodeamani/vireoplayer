<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { Dialog, Notify } from 'quasar'
import { historyService } from '@/services/history'
import { usePlayerStore } from '@/stores/player'
import MediaCard from '@/components/common/MediaCard.vue'
import EmptyState from '@/components/common/EmptyState.vue'
import type { HistoryEntry } from '@/types'

const router = useRouter()
const player = usePlayerStore()
const { t } = useI18n()

const history = ref<HistoryEntry[]>([])
const loading = ref(true)

function progressOf(entry: HistoryEntry): number | undefined {
  if (!entry.durationMs) return undefined
  return Math.min(1, entry.positionMs / entry.durationMs)
}

function playedLabel(entry: HistoryEntry): string {
  return new Date(entry.playedAt).toLocaleString()
}

async function load(): Promise<void> {
  loading.value = true
  try {
    history.value = await historyService.list(50)
  } catch (error) {
    Notify.create({
      message: error instanceof Error ? error.message : String(error),
      color: 'negative'
    })
  } finally {
    loading.value = false
  }
}

async function openEntry(entry: HistoryEntry): Promise<void> {
  const index = history.value.findIndex((item) => item.path === entry.path)
  if (index < 0) return
  player.lastError = null
  await player.playItems(
    history.value.map((item) => ({
      path: item.path,
      title: item.title,
      kind: item.kind,
      durationMs: item.durationMs
    })),
    index
  )
  if (player.lastError) {
    Notify.create({ message: player.lastError, color: 'negative' })
    return
  }
  await router.push({ name: 'player' })
}

function confirmClear(): void {
  Dialog.create({
    title: t('recent.clear'),
    message: t('recent.clearConfirm'),
    cancel: true,
    persistent: true
  }).onOk(async () => {
    try {
      await historyService.clear()
      history.value = []
      Notify.create({ message: t('recent.cleared'), color: 'positive' })
    } catch (error) {
      Notify.create({
        message: error instanceof Error ? error.message : String(error),
        color: 'negative'
      })
    }
  })
}

onMounted(() => {
  void load()
})
</script>

<template>
  <div class="page">
    <div class="page-head">
      <div>
        <h2>{{ t('nav.recent') }}</h2>
        <p>{{ t('recent.subtitle') }}</p>
      </div>
      <div v-if="history.length > 0" class="page-actions">
        <q-btn
          flat
          no-caps
          icon="delete_sweep"
          :label="t('recent.clear')"
          color="negative"
          @click="confirmClear"
        />
      </div>
    </div>

    <div v-if="loading" class="notice info">
      <q-spinner color="primary" />
      <span>{{ t('common.loading') }}</span>
    </div>

    <div v-else-if="history.length > 0" class="grid-cards">
      <MediaCard
        v-for="entry in history"
        :key="`${entry.id}:${entry.path}`"
        :title="entry.title"
        :path="entry.path"
        :subtitle="playedLabel(entry)"
        :kind="entry.kind"
        :progress="progressOf(entry)"
        @open="openEntry(entry)"
      />
    </div>

    <EmptyState
      v-else
      icon="history"
      :title="t('recent.empty')"
      :text="t('recent.emptyHint')"
    />
  </div>
</template>