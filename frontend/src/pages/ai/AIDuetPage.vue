<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { fileService } from '@/services/files'
import { Notify } from 'quasar'
import AiAudioPlayer from '@/components/ai/AiAudioPlayer.vue'
import { aiAudioTransform, type AudioTransformResult } from '@/services/ai'

const { t } = useI18n()

const audioPath = ref('')
const semitones = ref(7)
const busy = ref(false)
const result = ref<AudioTransformResult | null>(null)

async function pickFile(): Promise<void> {
  const picked = await fileService.pickAudio()
  if (picked[0]) audioPath.value = picked[0]
}

async function createDuet(): Promise<void> {
  if (!audioPath.value.trim()) {
    Notify.create({ message: t('aiStudio.path'), color: 'warning' })
    return
  }

  busy.value = true
  result.value = null
  try {
    result.value = await aiAudioTransform({
      mode: 'duet',
      inputPath: audioPath.value.trim(),
      semitones: semitones.value
    })
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error)
    Notify.create({ message, color: 'negative' })
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <div class="page">
    <div class="page-head">
      <div>
        <h2>{{ t('nav.aiDuet') }}</h2>
        <p>{{ t('aiStudio.hintDuet') }}</p>
      </div>
    </div>

    <section class="panel panel-pad">
      <q-input
        v-model="audioPath"
        outlined
        :label="t('aiStudio.path')"
        :placeholder="t('aiStudio.path')"
        :disable="busy"
      >
        <template #prepend>
          <q-icon name="audio_file" />
        </template>
        <template #append>
          <q-btn flat round dense icon="folder_open" :disable="busy" @click="pickFile" />
        </template>
      </q-input>
      <p class="text-caption text-grey-6 q-mt-sm q-mb-none">{{ t('aiStudio.pathHint') }}</p>
      <p class="text-caption text-grey-6 q-mb-none">
        {{ t('aiStudio.semitones') }} : {{ semitones > 0 ? `+${semitones}` : semitones }}
      </p>
      <q-slider v-model="semitones" :min="-12" :max="12" :step="1" :disable="busy" />
      <div class="row justify-end q-mt-md">
        <q-btn
          color="primary"
          icon="duo"
          :label="t('aiStudio.generate')"
          :loading="busy"
          :disable="!audioPath.trim()"
          @click="createDuet"
        />
      </div>
    </section>

    <AiAudioPlayer v-if="result" :path="result.path" :label="t('aiStudio.result')" />
  </div>
</template>
