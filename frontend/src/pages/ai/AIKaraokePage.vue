<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { fileService } from '@/services/files'
import { Notify } from 'quasar'
import AiAudioPlayer from '@/components/ai/AiAudioPlayer.vue'
import { aiSeparate, aiTranscribeFile, type SeparationStem } from '@/services/ai'

const { t } = useI18n()

const audioPath = ref('')
const busy = ref(false)
const stems = ref<SeparationStem[]>([])
const lyrics = ref('')
const model = ref('')

async function pickFile(): Promise<void> {
  const picked = await fileService.pickAudio()
  if (picked[0]) audioPath.value = picked[0]
}

async function createKaraoke(): Promise<void> {
  if (!audioPath.value.trim()) {
    Notify.create({ message: t('aiStudio.path'), color: 'warning' })
    return
  }

  busy.value = true
  stems.value = []
  lyrics.value = ''
  model.value = ''
  try {
    const separated = await aiSeparate(audioPath.value.trim())
    stems.value = separated.stems
    model.value = separated.model
    if (stems.value.length === 0) {
      Notify.create({ message: t('aiStudio.failed'), color: 'warning' })
    }
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error)
    Notify.create({ message, color: 'negative' })
    busy.value = false
    return
  }

  try {
    const transcript = await aiTranscribeFile(audioPath.value.trim())
    lyrics.value = transcript.text || t('aiStudio.noLyrics')
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error)
    Notify.create({ message, color: 'warning' })
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <div class="page">
    <div class="page-head">
      <div>
        <h2>{{ t('nav.aiKaraoke') }}</h2>
        <p>{{ t('aiStudio.hintKaraoke') }}</p>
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
          icon="karaoke"
          :label="t('aiStudio.generate')"
          :loading="busy"
          :disable="!audioPath.trim()"
          @click="createKaraoke"
        />
      </div>
    </section>

    <section v-if="stems.length" class="panel panel-pad q-mt-md">
      <div class="row items-center q-mb-sm">
        <h3 class="text-subtitle1 q-mb-none">{{ t('aiStudio.instrumental') }}</h3>
        <q-badge v-if="model" color="primary" class="q-ml-sm">{{ model }}</q-badge>
      </div>
      <AiAudioPlayer
        v-for="stem in stems"
        :key="stem.name"
        :path="stem.path"
        :label="stem.name"
      />
    </section>

    <section v-if="lyrics" class="panel panel-pad q-mt-md">
      <h3 class="text-subtitle1 q-mb-md">{{ t('aiStudio.lyrics') }}</h3>
      <pre class="lyrics-text q-mb-none">{{ lyrics }}</pre>
    </section>
  </div>
</template>

<style scoped>
.lyrics-text {
  white-space: pre-wrap;
  font-family: inherit;
}
</style>
