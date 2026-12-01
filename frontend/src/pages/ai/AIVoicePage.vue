<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { fileService } from '@/services/files'
import { Notify } from 'quasar'
import { aiTranscribeFile, aiTtsSynthesize } from '@/services/ai'

const { t } = useI18n()

const ttsText = ref('')
const ttsBusy = ref(false)
const audioPath = ref('')
const language = ref('auto')
const sttBusy = ref(false)
const transcript = ref('')

const languageOptions = [
  { label: 'Auto', value: 'auto' },
  { label: 'Français', value: 'fr' },
  { label: 'English', value: 'en' },
  { label: 'Deutsch', value: 'de' },
  { label: 'Español', value: 'es' }
]

async function pickFile(): Promise<void> {
  const picked = await fileService.pickAudio()
  if (picked[0]) audioPath.value = picked[0]
}

function reportError(error: unknown) {
  const message = error instanceof Error ? error.message : String(error)
  Notify.create({ message, color: 'negative' })
}

async function playSamples(samples: number[], sampleRate: number) {
  const context = new AudioContext()
  const buffer = context.createBuffer(1, samples.length, sampleRate)
  const channel = buffer.getChannelData(0)
  for (let index = 0; index < samples.length; index += 1) {
    channel[index] = samples[index] / 32768
  }
  const source = context.createBufferSource()
  source.buffer = buffer
  source.connect(context.destination)
  source.onended = () => {
    void context.close()
  }
  source.start()
}

async function synthesize() {
  if (!ttsText.value.trim()) {
    Notify.create({ message: t('aiVoice.ttsPlaceholder'), color: 'warning' })
    return
  }
  ttsBusy.value = true
  try {
    const result = await aiTtsSynthesize(ttsText.value.trim())
    await playSamples(result.samples, result.sampleRate)
  } catch (error) {
    reportError(error)
  } finally {
    ttsBusy.value = false
  }
}

async function transcribe() {
  if (!audioPath.value.trim()) {
    Notify.create({ message: t('aiVoice.audioPath'), color: 'warning' })
    return
  }
  sttBusy.value = true
  transcript.value = ''
  try {
    const result = await aiTranscribeFile(
      audioPath.value.trim(),
      language.value === 'auto' ? undefined : language.value
    )
    transcript.value = result.text || t('aiVoice.noText')
  } catch (error) {
    reportError(error)
  } finally {
    sttBusy.value = false
  }
}
</script>

<template>
  <div class="page">
    <div class="page-head">
      <div>
        <h2>{{ t('nav.aiVoice') }}</h2>
        <p>{{ t('aiVoice.ttsTitle') }} · {{ t('aiVoice.sttTitle') }}</p>
      </div>
    </div>

    <div class="row q-col-gutter-md">
      <div class="col-12 col-md-6">
        <section class="panel panel-pad">
          <h3 class="text-subtitle1 q-mb-md">{{ t('aiVoice.ttsTitle') }}</h3>
          <q-input
            v-model="ttsText"
            type="textarea"
            outlined
            autogrow
            :placeholder="t('aiVoice.ttsPlaceholder')"
            :disable="ttsBusy"
          />
          <div class="row justify-end q-mt-md">
            <q-btn
              color="primary"
              icon="record_voice_over"
              :label="t('aiVoice.synthesize')"
              :loading="ttsBusy"
              :disable="!ttsText.trim()"
              @click="synthesize"
            />
          </div>
        </section>
      </div>

      <div class="col-12 col-md-6">
        <section class="panel panel-pad">
          <h3 class="text-subtitle1 q-mb-md">{{ t('aiVoice.sttTitle') }}</h3>
          <q-input
            v-model="audioPath"
            outlined
            :placeholder="t('aiVoice.audioPath')"
            :disable="sttBusy"
          >
            <template #prepend>
              <q-icon name="audio_file" />
            </template>
            <template #append>
              <q-btn flat round dense icon="folder_open" :disable="sttBusy" @click="pickFile" />
            </template>
          </q-input>
          <q-select
            v-model="language"
            :options="languageOptions"
            outlined
            emit-value
            map-options
            class="q-mt-md"
            :disable="sttBusy"
          />
          <div class="row justify-end q-mt-md">
            <q-btn
              color="primary"
              icon="subtitles"
              :label="t('aiVoice.transcribe')"
              :loading="sttBusy"
              :disable="!audioPath.trim()"
              @click="transcribe"
            />
          </div>
          <q-input
            v-model="transcript"
            type="textarea"
            outlined
            readonly
            autogrow
            class="q-mt-md"
            :placeholder="t('aiVoice.noText')"
          />
        </section>
      </div>
    </div>
  </div>
</template>
