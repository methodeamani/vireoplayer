<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { Notify } from 'quasar'
import { usePlayerStore } from '@/stores/player'
import { streamingService } from '@/services/streaming'
import type { StreamMetadata, StreamPlatformInfo, StreamSource, YtdlpStatus } from '@/types'

const router = useRouter()
const player = usePlayerStore()
const { t } = useI18n()

const url = ref('')
const sourceName = ref('')
const sources = ref<StreamSource[]>([])
const busy = ref(false)
const analyzing = ref(false)
const platformInfo = ref<StreamPlatformInfo | null>(null)
const metadata = ref<StreamMetadata | null>(null)
const ytdlp = ref<YtdlpStatus>({ available: false, version: null })

let analyzeTimer: number | undefined

onMounted(async () => {
  try {
    sources.value = await streamingService.sources()
  } catch {
    sources.value = []
  }
  try {
    ytdlp.value = await streamingService.ytdlpStatus()
  } catch {
    ytdlp.value = { available: false, version: null }
  }
})

onBeforeUnmount(() => {
  if (analyzeTimer) window.clearTimeout(analyzeTimer)
})

async function analyze(): Promise<void> {
  const value = url.value.trim()
  metadata.value = null
  if (!value) {
    platformInfo.value = null
    return
  }
  analyzing.value = true
  try {
    platformInfo.value = await streamingService.platform(value)
    if (platformInfo.value.supported && ytdlp.value.available) {
      metadata.value = await streamingService.metadata(value).catch(() => null)
    }
  } catch {
    platformInfo.value = null
  } finally {
    analyzing.value = false
  }
}

watch(url, () => {
  if (analyzeTimer) window.clearTimeout(analyzeTimer)
  analyzeTimer = window.setTimeout(() => {
    void analyze()
  }, 450)
})

function formatDuration(seconds: number | null): string {
  if (!seconds || seconds <= 0) return '—'
  const total = Math.round(seconds)
  const hours = Math.floor(total / 3600)
  const minutes = Math.floor((total % 3600) / 60)
  const secs = total % 60
  const pad = (value: number) => String(value).padStart(2, '0')
  return hours > 0 ? `${hours}:${pad(minutes)}:${pad(secs)}` : `${minutes}:${pad(secs)}`
}

async function openStream(): Promise<void> {
  const value = url.value.trim()
  if (!value) return
  busy.value = true
  try {
    const info = await streamingService.platform(value)
    let target = value
    if (info.supported) {
      if (!ytdlp.value.available) {
        throw new Error(t('streaming.ytdlpMissing'))
      }
      target = await streamingService.resolve(value)
    } else {
      await streamingService.validateUrl(value)
    }
    await player.openStream(target)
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

async function importM3u(): Promise<void> {
  const value = url.value.trim()
  if (!value) return

  busy.value = true
  try {
    const entries = await streamingService.importM3u(value)
    let added = 0
    for (const entry of entries) {
      if (sources.value.some((source) => source.url === entry.url)) continue
      const source = await streamingService.addSource(entry.name, entry.url)
      sources.value = [source, ...sources.value]
      added += 1
    }
    Notify.create({
      message: t('streaming.m3uImported', { count: added }),
      color: added > 0 ? 'positive' : 'info'
    })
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
      <div class="controls-row q-mt-md">
        <q-btn
          outline
          no-caps
          icon="playlist_add"
          :label="t('streaming.importM3u')"
          color="primary"
          :loading="busy"
          :disable="!url.trim() || busy"
          @click="importM3u"
        />
        <span class="text-caption text-grey-6">{{ t('streaming.m3uHint') }}</span>
      </div>

      <div v-if="platformInfo" class="q-mt-md">
        <div class="controls-row" style="align-items: center; gap: 8px; flex-wrap: wrap">
          <q-badge :color="platformInfo.supported ? 'primary' : 'grey-6'">
            {{ t('streaming.platform') }} : {{ platformInfo.platform }}
          </q-badge>
          <q-badge
            v-if="platformInfo.supported"
            :color="ytdlp.available ? 'positive' : 'warning'"
          >
            {{ ytdlp.available ? t('streaming.ytdlpAvailable') : t('streaming.ytdlpUnavailable') }}
            <span v-if="ytdlp.version"> · {{ ytdlp.version }}</span>
          </q-badge>
          <q-spinner v-if="analyzing" size="18px" color="primary" />
        </div>
        <div v-if="platformInfo.supported && !ytdlp.available" class="notice warning q-mt-sm">
          <q-icon name="warning" />
          <span>{{ t('streaming.ytdlpMissing') }}</span>
        </div>
        <div v-if="metadata" class="stream-metadata q-mt-sm">
          <img v-if="metadata.thumbnail" :src="metadata.thumbnail" alt="" class="stream-thumb" />
          <div>
            <strong>{{ metadata.title || url }}</strong>
            <span v-if="metadata.uploader">{{ metadata.uploader }}</span>
            <span>
              {{ t('streaming.duration') }} : {{ formatDuration(metadata.durationSeconds) }}
              <template v-if="metadata.viewCount">
                · {{ metadata.viewCount }} {{ t('streaming.views') }}
              </template>
            </span>
          </div>
        </div>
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

<style scoped>
.stream-metadata {
  display: flex;
  gap: 12px;
  align-items: flex-start;
}
.stream-thumb {
  width: 160px;
  height: 90px;
  object-fit: cover;
  border-radius: 4px;
  flex-shrink: 0;
}
</style>
