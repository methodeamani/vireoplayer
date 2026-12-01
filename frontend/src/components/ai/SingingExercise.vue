<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import SingingGuided from '@/components/ai/SingingGuided.vue'
import SingingMetronome from '@/components/ai/SingingMetronome.vue'
import SingingProgress from '@/components/ai/SingingProgress.vue'
import SingingTuner from '@/components/ai/SingingTuner.vue'

withDefaults(
  defineProps<{
    titleKey: string
    descKey: string
    icon: string
    mode?: 'tuner' | 'rhythm' | 'progress' | 'guided' | 'info'
    showRange?: boolean
    targetMidi?: number | null
  }>(),
  {
    mode: 'info',
    showRange: false,
    targetMidi: null
  }
)

const { t } = useI18n()
</script>

<template>
  <section class="panel panel-pad">
    <div v-if="mode !== 'info'" class="exercise-head">
      <q-icon :name="icon" size="40px" class="text-primary" />
      <div>
        <h3 class="text-h6 q-my-none">{{ t(titleKey) }}</h3>
        <p class="text-body2 text-grey-6 q-my-none">{{ t(descKey) }}</p>
      </div>
    </div>

    <SingingTuner
      v-if="mode === 'tuner'"
      :show-range="showRange"
      :target-midi="targetMidi"
      :exercise-key="titleKey"
    />
    <SingingGuided
      v-else-if="mode === 'guided'"
      :exercise-key="titleKey"
    />
    <SingingMetronome v-else-if="mode === 'rhythm'" />
    <SingingProgress v-else-if="mode === 'progress'" />

    <div v-else class="text-center q-pa-lg">
      <q-icon :name="icon" size="64px" class="text-primary q-mb-md" />
      <h3 class="text-h5 q-mt-none q-mb-sm">{{ t(titleKey) }}</h3>
      <p class="text-body1 text-grey-6">{{ t(descKey) }}</p>
      <q-badge color="primary" class="q-mt-md">{{ t('common.comingSoon') }}</q-badge>
    </div>
  </section>
</template>

<style scoped>
.exercise-head {
  display: flex;
  align-items: center;
  gap: 14px;
  margin-bottom: 18px;
}
</style>
