<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { fileService } from '@/services/files'
import { Notify } from 'quasar'
import { aiSeparate, type SeparationStem } from '@/services/ai'

const { t } = useI18n()

const audioPath = ref('')
const busy = ref(false)
const stems = ref<SeparationStem[]>([])
const model = ref('')

async function pickFile(): Promise<void> {
  const picked = await fileService.pickAudio()
  if (picked[0]) audioPath.value = picked[0]
}

async function separate() {
  if (!audioPath.value.trim()) {
    Notify.create({ message: t('aiSeparation.path'), color: 'warning' })
    return
  }
  busy.value = true
  stems.value = []
  model.value = ''
  try {
    const result = await aiSeparate(audioPath.value.trim())
    stems.value = result.stems
    model.value = result.model
    if (result.stems.length === 0) {
      Notify.create({ message: t('aiSeparation.failed'), color: 'warning' })
    }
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
        <h2>{{ t('nav.aiVocalRemover') }}</h2>
        <p>{{ t('aiSeparation.title') }}</p>
      </div>
    </div>

    <section class="panel panel-pad">
      <q-input
        v-model="audioPath"
        outlined
        :placeholder="t('aiSeparation.path')"
        :disable="busy"
      >
        <template #prepend>
          <q-icon name="audio_file" />
        </template>
        <template #append>
          <q-btn flat round dense icon="folder_open" :disable="busy" @click="pickFile" />
        </template>
      </q-input>
      <p class="text-caption text-grey-5 q-mt-sm q-mb-none">
        {{ t('aiSeparation.hint') }}
      </p>
      <div class="row justify-end q-mt-md">
        <q-btn
          color="primary"
          icon="layers"
          :label="t('aiSeparation.separate')"
          :loading="busy"
          :disable="!audioPath.trim()"
          @click="separate"
        />
      </div>
    </section>

    <section v-if="stems.length" class="panel panel-pad q-mt-md">
      <div class="row items-center q-mb-sm">
        <h3 class="text-subtitle1 q-mb-none">{{ t('aiSeparation.stems') }}</h3>
        <q-badge v-if="model" color="primary" class="q-ml-sm">{{ model }}</q-badge>
      </div>
      <q-list separator>
        <q-item v-for="stem in stems" :key="stem.name">
          <q-item-section avatar>
            <q-icon name="graphic_eq" color="primary" />
          </q-item-section>
          <q-item-section>
            <q-item-label>{{ stem.name }}</q-item-label>
            <q-item-label caption>{{ stem.path }}</q-item-label>
          </q-item-section>
        </q-item>
      </q-list>
    </section>
  </div>
</template>
