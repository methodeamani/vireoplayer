<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Dialog, Notify } from 'quasar'
import { midiToLabel } from '@/composables/usePitchDetection'
import { vocalProgressService } from '@/services/vocalProgress'
import type { VocalSession } from '@/types'

const { t } = useI18n()
const sessions = ref<VocalSession[]>([])

function load(): void {
  sessions.value = vocalProgressService.list()
}

const summary = computed(() => {
  if (sessions.value.length === 0) return null
  let lowest: number | null = null
  let highest: number | null = null
  let accuracyTotal = 0
  let accuracyCount = 0
  for (const session of sessions.value) {
    if (session.lowestMidi !== null && (lowest === null || session.lowestMidi < lowest)) lowest = session.lowestMidi
    if (session.highestMidi !== null && (highest === null || session.highestMidi > highest)) highest = session.highestMidi
    if (session.inTuneRatio !== null) { accuracyTotal += session.inTuneRatio; accuracyCount += 1 }
  }
  return {
    count: sessions.value.length,
    lowest: lowest !== null ? midiToLabel(lowest) : null,
    highest: highest !== null ? midiToLabel(highest) : null,
    accuracy: accuracyCount > 0 ? accuracyTotal / accuracyCount : null
  }
})

function rangeLabel(session: VocalSession): string {
  if (session.lowestMidi === null || session.highestMidi === null) return '—'
  return `${midiToLabel(session.lowestMidi)} – ${midiToLabel(session.highestMidi)}`
}

function accuracyLabel(value: number | null): string {
  return value === null ? '—' : `${Math.round(value * 100)} %`
}

function centsLabel(value: number): string {
  return `± ${value.toFixed(1)}`
}

function durationLabel(ms: number): string {
  const totalSeconds = Math.max(0, Math.round(ms / 1000))
  if (totalSeconds < 60) return t('ai.progressPanel.seconds', { seconds: totalSeconds })
  const minutes = Math.floor(totalSeconds / 60)
  const seconds = totalSeconds % 60
  return t('ai.progressPanel.minutes', { minutes, seconds })
}

function exerciseLabel(session: VocalSession): string {
  return t(session.exercise)
}

function dateLabel(session: VocalSession): string {
  return new Date(session.date).toLocaleString()
}

function confirmClear(): void {
  Dialog.create({
    title: t('ai.progressPanel.clear'),
    message: t('ai.progressPanel.clearConfirm'),
    cancel: true,
    persistent: true
  }).onOk(() => {
    vocalProgressService.clear()
    sessions.value = []
    Notify.create({ message: t('ai.progressPanel.cleared'), color: 'positive' })
  })
}

onMounted(load)
</script>

<template>
  <div class="progress-panel">
    <div v-if="summary" class="progress-summary">
      <div class="progress-card">
        <span>{{ t('ai.progressPanel.sessions', { count: summary.count }) }}</span>
      </div>
      <div class="progress-card">
        <span>{{ t('ai.progressPanel.bestRange') }}</span>
        <strong>{{ summary.lowest ?? '—' }} – {{ summary.highest ?? '—' }}</strong>
      </div>
      <div class="progress-card">
        <span>{{ t('ai.progressPanel.averageAccuracy') }}</span>
        <strong>{{ accuracyLabel(summary.accuracy) }}</strong>
      </div>
    </div>

    <div v-if="sessions.length > 0" class="progress-actions">
      <q-btn flat no-caps icon="delete_sweep" :label="t('ai.progressPanel.clear')" color="negative" @click="confirmClear" />
    </div>

    <div v-if="sessions.length > 0" class="progress-list">
      <div v-for="session in sessions" :key="session.id" class="progress-row">
        <div class="progress-row-main">
          <strong>{{ exerciseLabel(session) }}</strong>
          <span>{{ dateLabel(session) }}</span>
        </div>
        <div class="progress-row-metrics">
          <div><span>{{ t('ai.progressPanel.range') }}</span><strong>{{ rangeLabel(session) }}</strong></div>
          <div><span>{{ t('ai.progressPanel.cents') }}</span><strong>{{ centsLabel(session.averageCents) }}</strong></div>
          <div><span>{{ t('ai.progressPanel.inTune') }}</span><strong>{{ accuracyLabel(session.inTuneRatio) }}</strong></div>
          <div><span>{{ t('ai.progressPanel.duration') }}</span><strong>{{ durationLabel(session.durationMs) }}</strong></div>
        </div>
      </div>
    </div>

    <div v-else class="progress-empty">
      <q-icon name="trending_up" size="56px" class="text-primary" />
      <strong>{{ t('ai.progressPanel.empty') }}</strong>
      <span>{{ t('ai.progressPanel.emptyHint') }}</span>
    </div>
  </div>
</template>

<style scoped>
.progress-panel {
  display: grid;
  gap: 16px;
}

.progress-summary {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(160px, 1fr));
  gap: 12px;
}

.progress-card {
  display: grid;
  gap: 4px;
  padding: 14px;
  border: 1px solid rgba(128, 128, 128, 0.25);
  border-radius: 12px;
  font-size: 13px;
}

.progress-card span {
  opacity: 0.65;
}

.progress-card strong {
  font-size: 20px;
}

.progress-actions {
  display: flex;
  justify-content: flex-end;
}

.progress-list {
  display: grid;
  gap: 10px;
}

.progress-row {
  display: grid;
  gap: 10px;
  padding: 14px;
  border: 1px solid rgba(128, 128, 128, 0.2);
  border-radius: 12px;
}

.progress-row-main {
  display: flex;
  flex-wrap: wrap;
  justify-content: space-between;
  gap: 8px;
}

.progress-row-main span {
  font-size: 13px;
  opacity: 0.65;
}

.progress-row-metrics {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(110px, 1fr));
  gap: 10px;
}

.progress-row-metrics > div {
  display: grid;
  gap: 2px;
  font-size: 12px;
}

.progress-row-metrics span {
  opacity: 0.6;
}

.progress-row-metrics strong {
  font-size: 15px;
}

.progress-empty {
  display: grid;
  justify-items: center;
  gap: 8px;
  padding: 32px;
  text-align: center;
}

.progress-empty span {
  font-size: 13px;
  opacity: 0.65;
}
</style>