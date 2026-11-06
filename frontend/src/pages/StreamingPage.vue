<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { Notify } from 'quasar'
import { usePlayerStore } from '@/stores/player'
import { streamingService } from '@/services/streaming'
import type { StreamSource } from '@/types'

const router = useRouter()
const player = usePlayerStore()
const { t } = useI18n()

const url = ref('')
const sourceName = ref('')
const sources = ref<StreamSource[]>([])
const busy = ref(false)

onMounted(async () => {
  try {
    sources.value = await streamingService.sources()
  } catch {
    sources.value = []
  }
})

async function openStream(): Promise<void> {
  const value = url.value.trim()
  if (!value) return
  busy.value = true
  try {
    const info = await streamingService.validateUrl(value)
    await player.openStream(info.url)
    await router.push({ name: 'player' })
  } catch (error) {
    Notify.create({
      message: error instanceof Error ? error.message : t('streaming.invalid'),
      color: 'negative'
    })
  } finally {
    busy.value = false
  }
}

async function saveSource(): Promise<void> {
  const value = url.value.trim()
  if (!value) return
  busy.value = true
  try {
    const info = await streamingService.validateUrl(value)
    const name = sourceName.value.trim() || info.host || value
    const source = await streamingService.addSource(name, info.url)
    sources.value = [source, ...sources.value]
    sourceName.value = ''
    Notify.create({ message: t('common.save'), color: 'positive' })
  } catch (error) {
    Notify.create({
      message: error instanceof Error ? error.message : t('streaming.invalid'),
      color: 'negative'
    })
  } finally {
    busy.value = false
  }
}

async function removeSource(id: number): Promise<void> {
  await streamingService.removeSource(id)
  sources.value = sources.value.filter((source) => source.id !== id)
}

async function playSource(source: StreamSource): Promise<void> {
  url.value = source.url
  await openStream()
}
</script>

<template>
  <div class="page">
    <div class="page-head">
      <div>
        <h2>{{ t('streaming.title') }}</h2>
        <p>{{ t('streaming.subtitle') }}</p>
      </div>
    </div>

    <div class="notice info">
      <q-icon name="gavel" />
      <span>{{ t('streaming.legal') }}</span>
    </div>

    <section class="panel panel-pad">
      <div class="section-title">
        <h3>{{ t('streaming.url') }}</h3>
        <q-icon name="podcasts" />
      </div>
      <div class="controls-row">
        <q-input
          v-model="url"
          outlined
          class="col"
          :placeholder="t('streaming.urlPlaceholder')"
          :disable="busy"
          @keyup.enter="openStream"
        >
          <template #prepend>
            <q-icon name="link" />
          </template>
        </q-input>
        <q-btn
          unelevated
          no-caps
          icon="play_arrow"
          :label="t('streaming.open')"
          color="primary"
          text-color="dark"
          :loading="busy"
          @click="openStream"
        />
      </div>
      <div class="controls-row q-mt-md">
        <q-input
          v-model="sourceName"
          outlined
          dense
          class="col"
          :label="t('streaming.sourceName')"
          :disable="busy"
        />
        <q-btn
          outline
          no-caps
          icon="bookmark_add"
          :label="t('streaming.addSource')"
          color="primary"
          :disable="busy"
          @click="saveSource"
        />
      </div>
    </section>

    <section class="panel">
      <div class="panel-head">
        <h3>{{ t('streaming.sources') }}</h3>
        <span class="stat-pill">{{ sources.length }}</span>
      </div>
      <div v-if="sources.length > 0" class="panel-pad">
        <div v-for="source in sources" :key="source.id" class="list-row">
          <q-icon name="podcasts" color="primary" />
          <div class="body" @click="playSource(source)">
            <strong>{{ source.name }}</strong>
            <span>{{ source.url }}</span>
          </div>
          <q-btn
            flat
            round
            dense
            icon="play_arrow"
            color="primary"
            :aria-label="t('streaming.open')"
            @click="playSource(source)"
          />
          <q-btn
            flat
            round
            dense
            icon="delete_outline"
            color="grey-6"
            :aria-label="t('common.delete')"
            @click="removeSource(source.id)"
          />
        </div>
      </div>
      <div v-else class="empty-state">
        <q-icon name="podcasts" />
        <strong>{{ t('streaming.noSources') }}</strong>
        <span>{{ t('streaming.subtitle') }}</span>
      </div>
    </section>
  </div>
</template>
