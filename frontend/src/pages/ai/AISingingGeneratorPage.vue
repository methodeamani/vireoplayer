<script setup lang="ts">
import { onBeforeUnmount, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Notify } from 'quasar'
import { aiLlmGenerate, aiTtsSynthesize } from '@/services/ai'

const { t } = useI18n()

const theme = ref('')
const lyrics = ref('')
const writing = ref(false)
const busy = ref(false)
const audioUrl = ref('')

let objectUrl = ''

function reportError(error: unknown): void {
  const message = error instanceof Error ? error.message : String(error)
  Notify.create({ message, color: 'negative' })
}

function writeString(view: DataView, offset: number, value: string): void {
  for (let index = 0; index < value.length; index += 1) {
    view.setUint8(offset + index, value.charCodeAt(index))
  }
}

function pcmToWav(samples: number[], sampleRate: number): Blob {
  const buffer = new ArrayBuffer(44 + samples.length * 2)
  const view = new DataView(buffer)
  writeString(view, 0, 'RIFF')
  view.setUint32(4, 36 + samples.length * 2, true)
  writeString(view, 8, 'WAVE')
  writeString(view, 12, 'fmt ')
  view.setUint32(16, 16, true)
  view.setUint16(20, 1, true)
  view.setUint16(22, 1, true)
  view.setUint32(24, sampleRate, true)
  view.setUint32(28, sampleRate * 2, true)
  view.setUint16(32, 2, true)
  view.setUint16(34, 16, true)
  writeString(view, 36, 'data')
  view.setUint32(40, samples.length * 2, true)
  for (let index = 0; index < samples.length; index += 1) {
    view.setInt16(44 + index * 2, samples[index], true)
  }
  return new Blob([buffer], { type: 'audio/wav' })
}

async function writeLyrics(): Promise<void> {
  if (!theme.value.trim()) {
    Notify.create({ message: t('aiStudio.theme'), color: 'warning' })
    return
  }

  writing.value = true
  try {
    const response = await aiLlmGenerate(
      `Écris des paroles de chanson originales en français sur le thème : ${theme.value.trim()}.`,
      'Tu es un parolier. Réponds uniquement avec les paroles, sans commentaire.'
    )
    if (response.text.trim()) lyrics.value = response.text.trim()
  } catch (error) {
    reportError(error)
  } finally {
    writing.value = false
  }
}

async function generate(): Promise<void> {
  if (!lyrics.value.trim()) {
    await writeLyrics()
  }
  if (!lyrics.value.trim()) {
    Notify.create({ message: t('aiStudio.lyrics'), color: 'warning' })
    return
  }

  busy.value = true
  if (objectUrl) URL.revokeObjectURL(objectUrl)
  objectUrl = ''
  audioUrl.value = ''
  try {
    const result = await aiTtsSynthesize(lyrics.value.trim())
    objectUrl = URL.createObjectURL(pcmToWav(result.samples, result.sampleRate))
    audioUrl.value = objectUrl
  } catch (error) {
    reportError(error)
  } finally {
    busy.value = false
  }
}

onBeforeUnmount(() => {
  if (objectUrl) URL.revokeObjectURL(objectUrl)
})
</script>

<template>
  <div class="page">
    <div class="page-head">
      <div>
        <h2>{{ t('nav.aiSingingGenerator') }}</h2>
        <p>{{ t('aiStudio.hintSinging') }}</p>
      </div>
    </div>

    <section class="panel panel-pad">
      <div class="row q-col-gutter-md items-end">
        <div class="col-12 col-md-8">
          <q-input
            v-model="theme"
            outlined
            :label="t('aiStudio.theme')"
            :disable="writing || busy"
          />
        </div>
        <div class="col-12 col-md-4 row justify-end">
          <q-btn
            outline
            icon="edit_note"
            :label="t('aiStudio.writeLyrics')"
            :loading="writing"
            :disable="!theme.trim() || busy"
            @click="writeLyrics"
          />
        </div>
      </div>
      <q-input
        v-model="lyrics"
        outlined
        type="textarea"
        rows="8"
        class="q-mt-md"
        :label="t('aiStudio.lyrics')"
        :disable="busy"
      />
      <div class="row justify-end q-mt-md">
        <q-btn
          color="primary"
          icon="mic"
          :label="t('aiStudio.generate')"
          :loading="busy"
          :disable="!lyrics.trim()"
          @click="generate"
        />
      </div>
    </section>

    <section v-if="audioUrl" class="panel panel-pad q-mt-md">
      <h3 class="text-subtitle1 q-mb-md">{{ t('aiStudio.result') }}</h3>
      <audio controls :src="audioUrl" class="full-width" />
      <q-btn
        flat
        icon="download"
        :label="t('aiStudio.download')"
        :href="audioUrl"
        download="vireoplayer-singing.wav"
        class="q-mt-sm"
      />
    </section>
  </div>
</template>
