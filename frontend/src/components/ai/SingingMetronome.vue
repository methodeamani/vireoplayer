<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'

const { t } = useI18n()

const bpm = ref(90)
const beatsPerMeasure = ref(4)
const running = ref(false)
const currentBeat = ref(0)

let context: AudioContext | null = null
let timer: number | null = null
let nextBeat = 0

const beatDots = computed(() =>
  Array.from({ length: beatsPerMeasure.value }, (_, index) => index)
)
const interval = computed(() => 60000 / bpm.value)

function playClick(accent: boolean): void {
  if (!context) return
  const oscillator = context.createOscillator()
  const gain = context.createGain()
  const now = context.currentTime
  oscillator.type = 'square'
  oscillator.frequency.value = accent ? 1046.5 : 783.99
  gain.gain.setValueAtTime(0.0001, now)
  gain.gain.exponentialRampToValueAtTime(0.18, now + 0.002)
  gain.gain.exponentialRampToValueAtTime(0.0001, now + 0.06)
  oscillator.connect(gain)
  gain.connect(context.destination)
  oscillator.start(now)
  oscillator.stop(now + 0.07)
}

function tick(): void {
  currentBeat.value = nextBeat
  playClick(nextBeat === 0)
  nextBeat = (nextBeat + 1) % beatsPerMeasure.value
}

function schedule(): void {
  if (timer !== null) window.clearInterval(timer)
  timer = window.setInterval(tick, interval.value)
}

async function start(): Promise<void> {
  if (running.value) return
  const audio = new AudioContext()
  try {
    await audio.resume()
  } catch {
    void audio.close().catch(() => undefined)
    return
  }
  context = audio
  currentBeat.value = 0
  nextBeat = 0
  running.value = true
  tick()
  schedule()
}

function stop(): void {
  running.value = false
  if (timer !== null) {
    window.clearInterval(timer)
    timer = null
  }
  currentBeat.value = 0
  nextBeat = 0
  if (context) {
    const closing = context
    context = null
    void closing.close().catch(() => undefined)
  }
}

function toggle(): void {
  if (running.value) stop()
  else void start()
}

watch(bpm, () => {
  if (running.value) schedule()
})

watch(beatsPerMeasure, () => {
  currentBeat.value = 0
  nextBeat = 0
})

onBeforeUnmount(() => {
  stop()
})
</script>

<template>
  <div class="metronome">
    <div class="metronome-controls">
      <q-btn
        :icon="running ? 'stop' : 'play_arrow'"
        :label="running ? t('ai.metronome.stop') : t('ai.metronome.start')"
        :color="running ? 'negative' : 'primary'"
        no-caps
        unelevated
        @click="toggle"
      />
      <div class="metronome-field">
        <span>{{ t('ai.metronome.bpm') }} : <strong>{{ bpm }}</strong></span>
        <q-slider v-model="bpm" :min="40" :max="200" :step="1" color="primary" />
      </div>
      <q-select
        v-model="beatsPerMeasure"
        :options="[2, 3, 4, 6]"
        :label="t('ai.metronome.beats')"
        outlined
        dense
        emit-value
        class="metronome-beats"
      />
    </div>

    <div
      class="metronome-beats-display"
      role="status"
      :aria-label="t('ai.metronome.beat', { current: currentBeat + 1, total: beatsPerMeasure })"
    >
      <span
        v-for="beat in beatDots"
        :key="beat"
        class="metronome-beat"
        :class="{ active: running && beat === currentBeat, accent: beat === 0 }"
      />
    </div>

    <p class="metronome-hint">{{ t('ai.metronome.hint') }}</p>
  </div>
</template>

<style scoped>
.metronome {
  display: grid;
  gap: 18px;
}

.metronome-controls {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 18px;
}

.metronome-field {
  display: grid;
  flex: 1;
  gap: 4px;
  min-width: 220px;
  font-size: 14px;
}

.metronome-beats {
  min-width: 170px;
}

.metronome-beats-display {
  display: flex;
  justify-content: center;
  gap: 12px;
  padding: 18px;
}

.metronome-beat {
  width: 18px;
  height: 18px;
  border-radius: 50%;
  background: rgba(128, 128, 128, 0.25);
  transition:
    transform 80ms ease,
    background 80ms ease;
}

.metronome-beat.accent {
  border: 1px solid var(--q-primary);
}

.metronome-beat.active {
  background: var(--q-primary);
  transform: scale(1.4);
}

.metronome-hint {
  margin: 0;
  font-size: 13px;
  text-align: center;
  opacity: 0.7;
}
</style>
