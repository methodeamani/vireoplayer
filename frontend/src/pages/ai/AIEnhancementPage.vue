<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Notify } from 'quasar'
import AiAudioPlayer from '@/components/ai/AiAudioPlayer.vue'
import { aiAudioTransform, type AudioTransformResult } from '@/services/ai'
import { fileService } from '@/services/files'

const { t } = useI18n()

const audioPath = ref('')
const busy = ref(false)
const result = ref<AudioTransformResult | null>(null)

async function pickFile(): Promise<void> {
  const picked = await fileService.pickAudio()
  if (picked[0]) audioPath.value = picked[0]
}

async function enhance(): Promise<void> {
  if (!audioPath.value.trim()) {
    Notify.create({ message: t('aiStudio.path'), color: 'warning' })
    return
  }

  busy.value = true
  result.value = null
  try {
    result.value = await aiAudioTransform({
      mode: 'enhance',
      inputPath: audioPath.value.trim()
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
        <h2>{{ t('nav.aiEnhancement') }}</h2>
        <p>{{ t('aiStudio.hintEnhance') }}</p>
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
      <div class="row justify-end q-mt-md">
        <q-btn
          color="primary"
          icon="auto_fix_high"
          :label="t('aiStudio.apply')"
          :loading="busy"
          :disable="!audioPath.trim()"
          @click="enhance"
        />
      </div>
    </section>

    <AiAudioPlayer v-if="result" :path="result.path" :label="t('aiStudio.result')" />
  </div>
</template>
