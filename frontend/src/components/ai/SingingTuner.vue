<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { midiToLabel, usePitchDetection } from '@/composables/usePitchDetection'
import { vocalProgressService } from '@/services/vocalProgress'

const props = withDefaults(
  defineProps<{
    showRange?: boolean
    targetMidi?: number | null
    exerciseKey?: string
  }>(),
  {
    showRange: false,
    targetMidi: null,
    exerciseKey: 'ai.pitch'
  }
)

const { t } = useI18n()
const {
  active,
  starting,
  frequency,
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

const target = ref<number | null>(props.targetMidi)
watch(
  () => props.targetMidi,
  (value) => {
    target.value = value
  }
)

let sessionStart = 0
let centsTotal = 0
let centsCount = 0
let inTuneCount = 0
let lowestMidi: number | null = null
let highestMidi: number | null = null

function resetSession(): void {
  sessionStart = Date.now()
  centsTotal = 0
  centsCount = 0
  inTuneCount = 0
  lowestMidi = null
  highestMidi = null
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
    inTuneRatio: target.value !== null ? inTuneCount / centsCount : null,
    targetMidi: target.value,
    durationMs: Date.now() - sessionStart,
    samples: centsCount
  })
}

watch(note, (value) => {
  if (!active.value || !value) return
  centsTotal += Math.abs(value.cents)
  centsCount += 1
  if (target.value !== null && value.midi === target.value && Math.abs(value.cents) <= 10) {
    inTuneCount += 1
  }
  if (lowestMidi === null || value.midi < lowestMidi) lowestMidi = value.midi
  if (highestMidi === null || value.midi > highestMidi) highestMidi = value.midi
})

const noteOptions = Array.from({ length: 37 }, (_, index) => {
  const midi = 48 + index
  return { label: midiToLabel(midi), value: midi }
})

const noteLabel = computed(() => (note.value ? midiToLabel(note.value.midi) : '—'))
const frequencyLabel = computed(() =>
  frequency.value ? `${frequency.value.toFixed(1)} Hz` : '—'
)
const targetLabel = computed(() => (target.value !== null ? midiToLabel(target.value) : null))
const cents = computed(() => note.value?.cents ?? 0)
const needlePosition = computed(() => 50 + Math.max(-50, Math.min(50, cents.value)))
const volumePercent = computed(() => Math.round(volume.value * 100))
const lowestLabel = computed(() => (lowest.value ? midiToLabel(lowest.value.midi) : '—'))
const highestLabel = computed(() => (highest.value ? midiToLabel(highest.value.midi) : '—'))

const guidance = computed<'inTune' | 'tooHigh' | 'tooLow' | null>(() => {
  if (!note.value || target.value === null) return null
  const difference = note.value.midi - target.value
  if (difference === 0 && Math.abs(note.value.cents) <= 10) return 'inTune'
  if (difference > 0 || (difference === 0 && note.value.cents > 10)) return 'tooHigh'
  return 'tooLow'
})

const guidanceLabel = computed(() =>
  guidance.value ? t(`ai.tuner.${guidance.value}`) : ''
)
const guidanceColor = computed(() => {
  if (guidance.value === 'inTune') return 'positive'
  if (guidance.value === 'tooHigh' || guidance.value === 'tooLow') return 'warning'
  return 'grey-6'
})
const errorLabel = computed(() =>
  error.value ? t(`ai.tuner.error.${error.value}`) : ''
)

function toggle(): void {
  if (active.value) {
    void stop()
    saveSession()
  } else {
    resetSession()
    void start()
  }
}

onBeforeUnmount(() => {
  if (active.value) {
    saveSession()
    void stop()
  }
})
</script>

<template>
  <div class="tuner">
    <div class="tuner-toolbar">
      <q-btn
        :icon="active ? 'mic_off' : 'mic'"
        :label="active ? t('ai.tuner.stop') : t('ai.tuner.start')"
        :color="active ? 'negative' : 'primary'"
        :loading="starting"
        no-caps
        unelevated
        @click="toggle"
      />
      <q-select
        v-model="target"
        :options="noteOptions"
        :label="t('ai.tuner.target')"
        :placeholder="t('ai.tuner.noTarget')"
        emit-value
        map-options
        outlined
        dense
        clearable
        class="tuner-target"
      />
    </div>

    <q-banner v-if="error" class="bg-negative text-white" rounded>
      <div class="text-weight-medium">{{ errorLabel }}</div>
      <div v-if="errorDetail" class="text-caption">{{ errorDetail }}</div>
    </q-banner>

    <div class="tuner-display">
      <span class="tuner-caption">{{ t('ai.tuner.detected') }}</span>
      <div class="tuner-note">{{ noteLabel }}</div>
      <div class="tuner-frequency">
        {{ t('ai.tuner.frequency') }} : {{ frequencyLabel }}
      </div>
      <div v-if="targetLabel" class="tuner-target-label">
        {{ t('ai.tuner.target') }} : <strong>{{ targetLabel }}</strong>
        <q-badge v-if="guidance" :color="guidanceColor">{{ guidanceLabel }}</q-badge>
      </div>
      <div class="tuner-scale">
        <span class="tuner-tick">-50</span>
        <div class="tuner-track">
          <span class="tuner-center" />
          <span class="tuner-needle" :style="{ left: `${needlePosition}%` }" />
        </div>
        <span class="tuner-tick">+50</span>
      </div>
      <p class="tuner-hint">{{ t('ai.tuner.hint') }}</p>
    </div>

    <div class="tuner-meters">
      <div class="tuner-meter">
        <span>{{ t('ai.tuner.volume') }}</span>
        <q-linear-progress :value="volumePercent / 100" color="primary" rounded size="8px" />
      </div>
      <div v-if="showRange" class="tuner-range">
        <span class="tuner-range-title">{{ t('ai.tuner.range') }}</span>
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
  </div>
</template>

<style scoped>
.tuner {
  display: grid;
  gap: 18px;
}

.tuner-toolbar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 12px;
}

.tuner-target {
  min-width: 220px;
}

.tuner-display {
  display: grid;
  justify-items: center;
  gap: 8px;
  padding: 24px;
  border: 1px solid rgba(128, 128, 128, 0.25);
  border-radius: 18px;
}

.tuner-caption {
  font-size: 12px;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  opacity: 0.6;
}

.tuner-note {
  font-size: 64px;
  font-weight: 700;
  line-height: 1;
  letter-spacing: 0.04em;
}

.tuner-frequency {
  font-size: 18px;
  opacity: 0.7;
}

.tuner-target-label {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: center;
  gap: 8px;
  font-size: 14px;
}

.tuner-scale {
  display: flex;
  align-items: center;
  gap: 10px;
  width: min(420px, 100%);
}

.tuner-track {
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

.tuner-center {
  position: absolute;
  top: -6px;
  left: 50%;
  width: 2px;
  height: 20px;
  background: var(--q-primary);
  transform: translateX(-50%);
}

.tuner-needle {
  position: absolute;
  top: -8px;
  width: 4px;
  height: 24px;
  border-radius: 999px;
  background: var(--q-primary);
  transform: translateX(-50%);
  transition: left 80ms linear;
}

.tuner-tick {
  font-size: 12px;
  opacity: 0.6;
}

.tuner-hint {
  margin: 0;
  font-size: 13px;
  text-align: center;
  opacity: 0.7;
}

.tuner-meters {
  display: grid;
  gap: 14px;
}

.tuner-meter {
  display: grid;
  gap: 6px;
  font-size: 13px;
}

.tuner-range {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 18px;
}

.tuner-range-title {
  font-size: 13px;
  font-weight: 600;
  opacity: 0.7;
}

.tuner-range > div {
  display: flex;
  flex-direction: column;
  gap: 2px;
  font-size: 13px;
}

.tuner-range span {
  opacity: 0.6;
}

.tuner-range strong {
  font-size: 18px;
}
</style>
