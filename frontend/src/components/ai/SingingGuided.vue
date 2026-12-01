<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { midiToLabel, usePitchDetection } from '@/composables/usePitchDetection'
import { vocalProgressService } from '@/services/vocalProgress'

const props = withDefaults(
  defineProps<{
    exerciseKey?: string
    sequence?: Array<{ midi: number; durationMs: number; label?: string }>
    autoAdvance?: boolean
    showRange?: boolean
  }>(),
  {
    exerciseKey: 'ai.warmup',
    sequence: () => [],
    autoAdvance: true,
    showRange: false
  }
)

const { t } = useI18n()
const {
  active,
  starting,
  note,
  volume,
  error,
  errorDetail,
  lowest,
  highest,
  start,
  stop,
  resetStats
} = usePitchDetection()

const currentStep = ref(0)
const stepStartTime = ref(0)
const stepProgress = ref(0)
const isComplete = ref(false)

let sessionStart = 0
let centsTotal = 0
let centsCount = 0
let inTuneCount = 0
let lowestMidi: number | null = null
let highestMidi: number | null = null
let stepTimer: number | null = null
let progressTimer: number | null = null

const defaultSequence = computed(() => [
  { midi: 60, durationMs: 8000, label: t('ai.guided.startLow') },
  { midi: 62, durationMs: 6000, label: t('ai.guided.stepUp') },
  { midi: 64, durationMs: 6000, label: t('ai.guided.stepUp') },
  { midi: 65, durationMs: 6000, label: t('ai.guided.stepUp') },
  { midi: 67, durationMs: 8000, label: t('ai.guided.hold') },
  { midi: 65, durationMs: 6000, label: t('ai.guided.stepDown') },
  { midi: 64, durationMs: 6000, label: t('ai.guided.stepDown') },
  { midi: 62, durationMs: 6000, label: t('ai.guided.stepDown') },
  { midi: 60, durationMs: 8000, label: t('ai.guided.return') }
])

const sequence = computed(() => (props.sequence.length > 0 ? props.sequence : defaultSequence.value))

const currentTarget = computed(() => sequence.value[currentStep.value] ?? null)
const targetMidi = computed(() => currentTarget.value?.midi ?? null)
const targetLabel = computed(() => (currentTarget.value ? midiToLabel(currentTarget.value.midi) : '—'))
const stepLabel = computed(() => currentTarget.value?.label ?? '')
const totalSteps = computed(() => sequence.value.length)
const overallProgress = computed(() =>
  totalSteps.value > 0 ? (currentStep.value / totalSteps.value) * 100 : 0
)

const cents = computed(() => note.value?.cents ?? 0)
const needlePosition = computed(() => 50 + Math.max(-50, Math.min(50, cents.value)))
const volumePercent = computed(() => Math.round(volume.value * 100))
const lowestLabel = computed(() => (lowest.value ? midiToLabel(lowest.value.midi) : '—'))
const highestLabel = computed(() => (highest.value ? midiToLabel(highest.value.midi) : '—'))

const guidance = computed(() => {
  if (!note.value || targetMidi.value === null) return null
  const difference = note.value.midi - targetMidi.value
  if (difference === 0 && Math.abs(note.value.cents) <= 10) return 'inTune'
  if (difference > 0 || (difference === 0 && note.value.cents > 10)) return 'tooHigh'
  return 'tooLow'
})

const guidanceLabel = computed(() => (guidance.value ? t(`ai.tuner.${guidance.value}`) : ''))
const guidanceColor = computed(() => {
  if (guidance.value === 'inTune') return 'positive'
  if (guidance.value === 'tooHigh' || guidance.value === 'tooLow') return 'warning'
  return 'grey-6'
})
const errorLabel = computed(() => (error.value ? t(`ai.tuner.error.${error.value}`) : ''))

const remainingSeconds = computed(() => {
  const target = sequence.value[currentStep.value]
  if (!target) return 0
  const remaining = target.durationMs * (1 - stepProgress.value / 100)
  return Math.max(0, Math.ceil(remaining / 1000))
})

function resetSession(): void {
  if (stepTimer) window.clearTimeout(stepTimer)
  if (progressTimer) window.clearInterval(progressTimer)
  sessionStart = Date.now()
  centsTotal = 0
  centsCount = 0
  inTuneCount = 0
  lowestMidi = null
  highestMidi = null
  currentStep.value = 0
  stepProgress.value = 0
  isComplete.value = false
  stepStartTime.value = Date.now()
}

function saveSession(): void {
  if (centsCount < 10) return
  vocalProgressService.add({
    id: `${Date.now()}-${Math.random().toString(36).slice(2, 8)}`,
    date: new Date().toISOString(),
    exercise: props.exerciseKey,
    lowestMidi,
    highestMidi,
    averageCents: centsTotal / centsCount,
    inTuneRatio: targetMidi.value !== null ? inTuneCount / centsCount : null,
    targetMidi: targetMidi.value,
    durationMs: Date.now() - sessionStart,
    samples: centsCount
  })
}

watch(note, (value) => {
  if (!active.value || !value) return
  centsTotal += Math.abs(value.cents)
  centsCount += 1
  if (targetMidi.value !== null && value.midi === targetMidi.value && Math.abs(value.cents) <= 10) {
    inTuneCount += 1
  }
  if (lowestMidi === null || value.midi < lowestMidi) lowestMidi = value.midi
  if (highestMidi === null || value.midi > highestMidi) highestMidi = value.midi
})

function advanceStep(): void {
  if (currentStep.value < totalSteps.value - 1) {
    currentStep.value += 1
    stepStartTime.value = Date.now()
    stepProgress.value = 0
  } else {
    isComplete.value = true
  }
}

function startStepTimer(): void {
  if (!props.autoAdvance || !active.value) return
  const target = sequence.value[currentStep.value]
  if (!target) return
  if (stepTimer) window.clearTimeout(stepTimer)
  stepTimer = window.setTimeout(() => {
    advanceStep()
    if (!isComplete.value && active.value) startStepTimer()
  }, target.durationMs)
  if (progressTimer) window.clearInterval(progressTimer)
  stepStartTime.value = Date.now()
  progressTimer = window.setInterval(() => {
    const target = sequence.value[currentStep.value]
    if (!target) return
    const elapsed = Date.now() - stepStartTime.value
    stepProgress.value = Math.min(100, (elapsed / target.durationMs) * 100)
    if (elapsed >= target.durationMs && progressTimer) {
      window.clearInterval(progressTimer)
    }
  }, 100)
}

function toggle(): void {
  if (active.value) {
    if (stepTimer) window.clearTimeout(stepTimer)
    if (progressTimer) window.clearInterval(progressTimer)
    void stop()
    saveSession()
  } else {
    resetSession()
    isComplete.value = false
    void start().then(() => {
      startStepTimer()
    })
  }
}

function nextStep(): void {
  if (stepTimer) window.clearTimeout(stepTimer)
  if (progressTimer) window.clearInterval(progressTimer)
  advanceStep()
  startStepTimer()
}

function prevStep(): void {
  if (currentStep.value > 0) {
    if (stepTimer) window.clearTimeout(stepTimer)
    if (progressTimer) window.clearInterval(progressTimer)
    currentStep.value -= 1
    startStepTimer()
  }
}

function restart(): void {
  if (stepTimer) window.clearTimeout(stepTimer)
  if (progressTimer) window.clearInterval(progressTimer)
  resetSession()
  isComplete.value = false
  startStepTimer()
}

onMounted(() => {
  resetSession()
})

onBeforeUnmount(() => {
  if (stepTimer) window.clearTimeout(stepTimer)
  if (progressTimer) window.clearInterval(progressTimer)
  if (active.value) {
    saveSession()
    void stop()
  }
})
</script>

<template>
  <div class="guided">
    <div class="guided-header">
      <div class="guided-progress">
        <div class="guided-progress-bar">
          <div
            class="guided-progress-fill"
            :style="{ width: `${overallProgress}%` }"
          />
        </div>
        <span class="guided-progress-text">
          {{ t('ai.guided.step', { current: currentStep + 1, total: totalSteps }) }}
        </span>
      </div>
      <div class="guided-status">
        <span v-if="isComplete" class="text-positive">
          {{ t('ai.guided.complete') }}
        </span>
        <span v-else-if="active" class="text-primary">
          {{ t('ai.guided.inProgress') }}
        </span>
        <span v-else class="text-grey-6">
          {{ t('ai.guided.ready') }}
        </span>
      </div>
    </div>

    <q-banner v-if="error" class="bg-negative text-white" rounded>
      <div class="text-weight-medium">{{ errorLabel }}</div>
      <div v-if="errorDetail" class="text-caption">{{ errorDetail }}</div>
    </q-banner>

    <div class="guided-display">
      <div class="guided-step-info">
        <div class="guided-step-label">{{ stepLabel }}</div>
        <div class="guided-target">
          <span>{{ t('ai.tuner.target') }} : </span>
          <strong>{{ targetLabel }}</strong>
          <q-badge v-if="guidance" :color="guidanceColor">{{ guidanceLabel }}</q-badge>
        </div>
      </div>

      <div class="guided-scale">
        <span class="guided-tick">-50</span>
        <div class="guided-track">
          <span class="guided-center" />
          <span class="guided-needle" :style="{ left: `${needlePosition}%` }" />
        </div>
        <span class="guided-tick">+50</span>
      </div>

      <div class="guided-step-progress" v-if="!isComplete">
        <div class="guided-step-bar">
          <div
            class="guided-step-fill"
            :style="{ width: `${stepProgress}%` }"
          />
        </div>
        <div class="guided-step-meta">
          <span>{{ t('ai.guided.timeRemaining', { seconds: remainingSeconds }) }}</span>
        </div>
      </div>

      <div class="guided-meters">
        <div class="guided-meter">
          <span>{{ t('ai.tuner.volume') }}</span>
          <q-linear-progress :value="volumePercent / 100" color="primary" rounded size="8px" />
        </div>
      </div>

      <p class="guided-hint">{{ t('ai.tuner.hint') }}</p>
    </div>

    <div class="guided-controls">
      <q-btn
        v-if="active"
        icon="skip_previous"
        :label="t('ai.guided.prev')"
        flat
        @click="prevStep"
        :disable="currentStep === 0"
      />
      <q-btn
        :icon="active ? 'pause' : 'play_arrow'"
        :label="active ? t('ai.tuner.stop') : (isComplete ? t('ai.guided.restart') : t('ai.tuner.start'))"
        :color="active ? 'negative' : (isComplete ? 'primary' : 'primary')"
        :loading="starting"
        no-caps
        unelevated
        @click="toggle"
      />
      <q-btn
        v-if="active"
        icon="skip_next"
        :label="t('ai.guided.next')"
        flat
        @click="nextStep"
        :disable="currentStep >= totalSteps - 1 || isComplete"
      />
      <q-btn
        v-if="isComplete"
        icon="restart_alt"
        :label="t('ai.guided.restart')"
        flat
        @click="restart"
      />
    </div>

    <div v-if="showRange" class="guided-range">
      <span class="guided-range-title">{{ t('ai.tuner.range') }}</span>
      <div>
        <span>{{ t('ai.tuner.lowest') }}</span>
        <strong>{{ lowestLabel }}</strong>
      </div>
      <div>
        <span>{{ t('ai.tuner.highest') }}</span>
        <strong>{{ highestLabel }}</strong>
      </div>
      <q-btn
        flat
        dense
        no-caps
        icon="restart_alt"
        :label="t('ai.tuner.reset')"
        @click="resetStats"
      />
    </div>
  </div>
</template>

<style scoped>
.guided {
  display: grid;
  gap: 18px;
}

.guided-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  flex-wrap: wrap;
  gap: 12px;
}

.guided-progress {
  display: flex;
  align-items: center;
  gap: 10px;
  flex: 1;
  min-width: 200px;
}

.guided-progress-bar {
  flex: 1;
  height: 6px;
  background: rgba(128, 128, 128, 0.2);
  border-radius: 999px;
  overflow: hidden;
}

.guided-progress-fill {
  height: 100%;
  background: linear-gradient(90deg, var(--q-primary), var(--q-secondary));
  border-radius: 999px;
  transition: width 200ms ease;
}

.guided-progress-text {
  font-size: 13px;
  opacity: 0.7;
  white-space: nowrap;
}

.guided-status {
  font-size: 14px;
  font-weight: 500;
}

.guided-display {
  display: grid;
  justify-items: center;
  gap: 12px;
  padding: 24px;
  border: 1px solid rgba(128, 128, 128, 0.25);
  border-radius: 18px;
}

.guided-step-info {
  display: grid;
  gap: 6px;
  text-align: center;
}

.guided-step-label {
  font-size: 16px;
  font-weight: 500;
  opacity: 0.8;
}

.guided-target {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  font-size: 14px;
}

.guided-scale {
  display: flex;
  align-items: center;
  gap: 10px;
  width: min(420px, 100%);
}

.guided-track {
  position: relative;
  flex: 1;
  height: 8px;
  border-radius: 999px;
  background: linear-gradient(
    90deg,
    #ef4444 0%,
    #f59e0b 25%,
    #22c55e 50%,
    #f59e0b 75%,
    #ef4444 100%
  );
}

.guided-center {
  position: absolute;
  top: -6px;
  left: 50%;
  width: 2px;
  height: 20px;
  background: var(--q-primary);
  transform: translateX(-50%);
}

.guided-needle {
  position: absolute;
  top: -8px;
  width: 4px;
  height: 24px;
  border-radius: 999px;
  background: var(--q-primary);
  transform: translateX(-50%);
  transition: left 80ms linear;
}

.guided-tick {
  font-size: 12px;
  opacity: 0.6;
}

.guided-step-progress {
  display: grid;
  gap: 6px;
  width: min(420px, 100%);
}

.guided-step-bar {
  height: 6px;
  background: rgba(128, 128, 128, 0.2);
  border-radius: 999px;
  overflow: hidden;
}

.guided-step-fill {
  height: 100%;
  background: var(--q-primary);
  border-radius: 999px;
  transition: width 100ms linear;
}

.guided-step-meta {
  display: flex;
  justify-content: space-between;
  font-size: 12px;
  opacity: 0.6;
}

.guided-meters {
  display: grid;
  gap: 14px;
}

.guided-meter {
  display: grid;
  gap: 6px;
  font-size: 13px;
}

.guided-hint {
  margin: 0;
  font-size: 13px;
  text-align: center;
  opacity: 0.7;
}

.guided-controls {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 12px;
}

.guided-range {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 18px;
}

.guided-range-title {
  font-size: 13px;
  font-weight: 600;
  opacity: 0.7;
}

.guided-range > div {
  display: flex;
  flex-direction: column;
  gap: 2px;
  font-size: 13px;
}

.guided-range span {
  opacity: 0.6;
}

.guided-range strong {
  font-size: 18px;
}
</style>