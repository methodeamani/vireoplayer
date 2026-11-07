<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { useEqualizer } from '@/composables/useEqualizer'
import type { EqualizerPreset } from '@/types'

const { t } = useI18n()
const {
  player,
  bands,
  frequencies,
  presets,
  setEnabled,
  setPreset,
  onBandInput,
  commitBands
} = useEqualizer()

function onEnabled(value: boolean): void {
  void setEnabled(value)
}

function onPreset(value: EqualizerPreset | null): void {
  if (value) void setPreset(value)
}

function onBandCommit(): void {
  void commitBands()
}
</script>

<template>
  <div class="panel panel-pad equalizer-panel">
    <div class="settings-row">
      <div class="label">
        <strong>{{ t('player.equalizer') }}</strong>
        <span>{{ t('player.equalizerHint') }}</span>
      </div>
      <q-toggle
        :model-value="player.equalizer.enabled"
        color="primary"
        @update:model-value="onEnabled"
      />
    </div>

    <div class="field-row">
      <label>{{ t('player.preset') }}</label>
      <q-select
        :model-value="player.equalizer.preset"
        :options="presets"
        emit-value
        map-options
        outlined
        dense
        :disable="!player.equalizer.enabled"
        @update:model-value="onPreset"
      />
    </div>

    <div class="eq-bands" :class="{ 'eq-disabled': !player.equalizer.enabled }">
      <div v-for="(frequency, index) in frequencies" :key="frequency" class="eq-band">
        <span class="eq-frequency">{{ frequency }}</span>
        <q-slider
          :model-value="bands[index]"
          :min="-20"
          :max="20"
          :step="0.5"
          color="primary"
          :disable="!player.equalizer.enabled"
          @update:model-value="(value) => onBandInput(index, value)"
          @change="onBandCommit"
        />
        <span class="eq-gain">{{ (bands[index] ?? 0).toFixed(1) }} dB</span>
      </div>
    </div>

    <p class="legal">{{ t('player.equalizerBandsHint') }}</p>
  </div>
</template>

<style scoped>
.equalizer-panel {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.eq-bands {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.eq-bands.eq-disabled {
  opacity: 0.5;
}

.eq-band {
  display: grid;
  grid-template-columns: 64px 1fr 72px;
  align-items: center;
  gap: 10px;
}

.eq-frequency {
  font-size: 0.75rem;
  color: var(--q-secondary);
}

.eq-gain {
  font-size: 0.75rem;
  text-align: right;
  font-variant-numeric: tabular-nums;
}
</style>
