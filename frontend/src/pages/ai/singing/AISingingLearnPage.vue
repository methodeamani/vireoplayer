<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import SingingExercise from '@/components/ai/SingingExercise.vue'

type ExerciseMode = 'tuner' | 'rhythm' | 'guided' | 'info'

interface Exercise {
  name: string
  titleKey: string
  descKey: string
  icon: string
  mode: ExerciseMode
  showRange?: boolean
  targetMidi?: number | null
}

const { t } = useI18n()
const tab = ref('warmup')

const exercises: Exercise[] = [
  {
    name: 'warmup',
    titleKey: 'ai.warmup',
    descKey: 'ai.warmupDesc',
    icon: 'self_improvement',
    mode: 'guided'
  },
  {
    name: 'pitch',
    titleKey: 'ai.pitch',
    descKey: 'ai.pitchDesc',
    icon: 'graphic_eq',
    mode: 'tuner',
    targetMidi: 60
  },
  {
    name: 'range',
    titleKey: 'ai.range',
    descKey: 'ai.rangeDesc',
    icon: 'straighten',
    mode: 'tuner',
    showRange: true
  },
  {
    name: 'control',
    titleKey: 'ai.control',
    descKey: 'ai.controlDesc',
    icon: 'air',
    mode: 'tuner',
    targetMidi: 60
  },
  {
    name: 'rhythm',
    titleKey: 'ai.rhythm',
    descKey: 'ai.rhythmDesc',
    icon: 'timer',
    mode: 'rhythm'
  },
  {
    name: 'tone',
    titleKey: 'ai.tone',
    descKey: 'ai.toneDesc',
    icon: 'tune',
    mode: 'tuner'
  },
  {
    name: 'practice',
    titleKey: 'ai.singingPractice',
    descKey: 'ai.singingPracticeDesc',
    icon: 'music_note',
    mode: 'tuner'
  }
]
</script>

<template>
  <div class="page">
    <div class="page-head">
      <div>
        <h2>{{ t('nav.aiSingingLearn') }}</h2>
        <p>{{ t('ai.learnSubtitle') }}</p>
      </div>
    </div>

    <q-tabs
      v-model="tab"
      dense
      align="left"
      class="q-mb-md"
      active-color="primary"
      indicator-color="primary"
      no-caps
    >
      <q-tab
        v-for="exercise in exercises"
        :key="exercise.name"
        :name="exercise.name"
        :label="t(exercise.titleKey)"
        :icon="exercise.icon"
      />
    </q-tabs>

    <q-tab-panels v-model="tab" animated>
      <q-tab-panel
        v-for="exercise in exercises"
        :key="exercise.name"
        :name="exercise.name"
        class="q-pa-none"
      >
        <SingingExercise
          :title-key="exercise.titleKey"
          :desc-key="exercise.descKey"
          :icon="exercise.icon"
          :mode="exercise.mode"
          :show-range="exercise.showRange"
          :target-midi="exercise.targetMidi"
        />
      </q-tab-panel>
    </q-tab-panels>
  </div>
</template>