<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Notify } from 'quasar'
import AiAudioPlayer from '@/components/ai/AiAudioPlayer.vue'
import { aiAudioTransform, aiLlmGenerate, type AudioTransformResult } from '@/services/ai'

const { t } = useI18n()

const prompt = ref('')
const mood = ref('bright')
const duration = ref(20)
const busy = ref(false)
const result = ref<AudioTransformResult | null>(null)

const moodOptions = computed(() => [
  { label: t('aiStudio.bright'), value: 'bright' },
  { label: t('aiStudio.dark'), value: 'dark' }
])

function reportError(error: unknown): void {
  const message = error instanceof Error ? error.message : String(error)
  Notify.create({ message, color: 'negative' })
}

async function generate(): Promise<void> {
  if (!prompt.value.trim()) {
    Notify.create({ message: t('aiStudio.prompt'), color: 'warning' })
    return
  }

  busy.value = true
  result.value = null
  let description = prompt.value.trim()
  try {
    const enriched = await aiLlmGenerate(
      `Décris en deux phrases une composition musicale pour : ${description}.`,
      'Tu es un compositeur.'
    )
    if (enriched.text.trim()) description = enriched.text.trim().slice(0, 500)
  } catch {
    description = prompt.value.trim()
  }

  try {
    result.value = await aiAudioTransform({
      mode: 'music',
      prompt: description,
      style: mood.value,
      durationSec: duration.value
    })
  } catch (error) {
    reportError(error)
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <div class="page">
    <div class="page-head">
      <div>
        <h2>{{ t('nav.aiMusic') }}</h2>
        <p>{{ t('aiStudio.hintMusic') }}</p>
      </div>
    </div>

    <section class="panel panel-pad">
      <q-input
        v-model="prompt"
        outlined
        type="textarea"
        rows="3"
        :label="t('aiStudio.prompt')"
        :disable="busy"
      />
      <div class="row q-col-gutter-md q-mt-md">
        <div class="col-12 col-md-4">
          <q-select
            v-model="mood"
            outlined
            :label="t('aiStudio.mood')"
            :options="moodOptions"
            emit-value
            map-options
            :disable="busy"
          />
        </div>
        <div class="col-12 col-md-8">
          <p class="text-caption text-grey-6 q-mb-none">
            {{ t('aiStudio.duration') }} : {{ duration }} s
          </p>
          <q-slider v-model="duration" :min="5" :max="120" :step="5" :disable="busy" />
        </div>
      </div>
      <div class="row justify-end q-mt-md">
        <q-btn
          color="primary"
          icon="music_note"
          :label="t('aiStudio.generate')"
          :loading="busy"
          :disable="!prompt.trim()"
          @click="generate"
        />
      </div>
    </section>

    <AiAudioPlayer v-if="result" :path="result.path" :label="t('aiStudio.result')" />
    <p v-if="result?.path" class="text-caption text-grey-6 q-mt-sm q-mb-none">
      {{ result.path }}
    </p>
    <p class="text-caption text-grey-6 q-mt-xs q-mb-none">
      Provider `musicGeneration` utilisé si configuré (CLI MusicGen/AudioCraft local ou endpoint HTTP), sinon fallback ffmpeg.
    </p>
  </div>
</template>
