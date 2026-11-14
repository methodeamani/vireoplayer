<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import SingingExercise from '@/components/ai/SingingExercise.vue'

type ExerciseMode = 'tuner' | 'rhythm' | 'progress' | 'info'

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
const tab = ref('range')

const exercises: Exercise[] = [
  {
    name: 'range',
    titleKey: 'ai.range',
    descKey: 'ai.rangeDesc',
    icon: 'straighten',
    mode: 'tuner',
    showRange: true
  },
  {
    name: 'feedback',
    titleKey: 'ai.vocalFeedback',
    descKey: 'ai.vocalFeedbackDesc',
    icon: 'record_voice_over',
    mode: 'tuner',
    showRange: true
  },
  {
    name: 'progress',
    titleKey: 'ai.progress',
    descKey: 'ai.progressDesc',
    icon: 'trending_up',
    mode: 'progress'
  }
]
</script>

<template>
  <div class="page">
    <div class="page-head">
      <div>
        <h2>{{ t('nav.aiSingingAnalyze') }}</h2>
        <p>{{ t('ai.analyzeSubtitle') }}</p>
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