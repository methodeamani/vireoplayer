<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { fileService } from '@/services/files'
import { Notify } from 'quasar'
import AiAudioPlayer from '@/components/ai/AiAudioPlayer.vue'
import { aiAudioTransform, type AudioTransformResult } from '@/services/ai'

const { t } = useI18n()

const audioPath = ref('')
const style = ref('higher')
const busy = ref(false)
const result = ref<AudioTransformResult | null>(null)

const styleOptions = computed(() => [
  { label: t('aiStudio.higher'), value: 'higher' },
  { label: t('aiStudio.deeper'), value: 'deeper' },
  { label: t('aiStudio.robot'), value: 'robot' }
])

async function pickFile(): Promise<void> {
  const picked = await fileService.pickAudio()
  if (picked[0]) audioPath.value = picked[0]
}

async function convert(): Promise<void> {
  if (!audioPath.value.trim()) {
    Notify.create({ message: t('aiStudio.path'), color: 'warning' })
    return
  }

  busy.value = true
  result.value = null
  try {
    result.value = await aiAudioTransform({
      mode: 'voice_change',
      inputPath: audioPath.value.trim(),
      style: style.value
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
        <h2>{{ t('nav.aiVoiceChanger') }}</h2>
        <p>{{ t('aiStudio.hintVoice') }}</p>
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
      <div class="row q-col-gutter-md q-mt-md items-end">
        <div class="col-12 col-md-4">
          <q-select
            v-model="style"
            outlined
            :label="t('aiStudio.style')"
            :options="styleOptions"
            emit-value
            map-options
            :disable="busy"
          />
        </div>
        <div class="col-12 col-md-8 row justify-end">
          <q-btn
            color="primary"
            icon="transform"
            :label="t('aiStudio.apply')"
            :loading="busy"
            :disable="!audioPath.trim()"
            @click="convert"
          />
        </div>
      </div>
    </section>

    <AiAudioPlayer v-if="result" :path="result.path" :label="t('aiStudio.result')" />
  </div>
</template>
