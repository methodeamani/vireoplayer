<script setup lang="ts">
import { onMounted, onUnmounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { Notify } from 'quasar'
import { usePlayerStore } from '@/stores/player'
import { usePlaylistStore } from '@/stores/playlists'
import { fileService } from '@/services/files'
import { castService } from '@/services/cast'
import { userProfileService } from '@/services/userProfile'
import type { CastStatus } from '@/types'

const router = useRouter()
const route = useRoute()
const player = usePlayerStore()
const playlists = usePlaylistStore()
const { t } = useI18n()

const files = ref<string[]>([])
const port = ref(45890)
const bitrate = ref(128)
const status = ref<CastStatus>({
  running: false,
  port: 0,
  url: '',
  listeners: 0,
  currentTrack: null,
  ffmpegAvailable: true,
  lastError: null
})
const busy = ref(false)
const qrCode = ref('')
let pollTimer: number | undefined

async function refreshStatus(): Promise<void> {
  try {
    const fresh = await castService.status()
    status.value = fresh
  } catch (error) {
    if (status.value.running) {
      status.value = {
        ...status.value,
        running: false,
        lastError: error instanceof Error ? error.message : String(error)
      }
    }
  }
}

function startPolling(): void {
  if (pollTimer) return
  pollTimer = window.setInterval(refreshStatus, 2000)
}

function stopPolling(): void {
  if (pollTimer) {
    window.clearInterval(pollTimer)
    pollTimer = undefined
  }
}

async function pickFiles(): Promise<void> {
  try {
    const picked = await fileService.pickAudio()
    if (picked.length === 0) return
    const existing = new Set(files.value)
    for (const p of picked) {
      if (!existing.has(p)) {
        files.value.push(p)
        existing.add(p)
      }
    }
  } catch (error) {
    Notify.create({ message: t('common.loading') + ' ' + (error instanceof Error ? error.message : String(error)), color: 'negative' })
  }
}

function removeFile(index: number): Promise<void> {
  if (status.value.running) return Promise.resolve()
  files.value.splice(index, 1)
  return Promise.resolve()
}

function clearFiles(): Promise<void> {
  if (status.value.running) return Promise.resolve()
  files.value = []
  return Promise.resolve()
}

async function startCast(): Promise<void> {
  if (files.value.length === 0) {
    Notify.create({ message: t('cast.selectFiles'), color: 'warning' })
    return
  }
  busy.value = true
  try {
    const result = await castService.start(files.value, port.value, bitrate.value)
    status.value = result
    Notify.create({ message: t('cast.started'), color: 'positive' })
  } catch (error) {
    Notify.create({ message: error instanceof Error ? error.message : t('cast.demo'), color: 'negative' })
  } finally {
    busy.value = false
  }
}

async function stopCast(): Promise<void> {
  busy.value = true
  try {
    const result = await castService.stop()
    status.value = result
    Notify.create({ message: t('cast.stoppedNotice'), color: 'positive' })
  } catch (error) {
    Notify.create({ message: error instanceof Error ? error.message : String(error), color: 'negative' })
  } finally {
    busy.value = false
  }
}

async function addFiles(): Promise<void> {
  if (!status.value.running) return
  try {
    const picked = await fileService.pickAudio()
    if (picked.length === 0) return
    for (const p of picked) {
      if (!files.value.includes(p)) files.value.push(p)
    }
    const result = await castService.addFiles(picked)
    status.value = result
    Notify.create({ message: t('cast.added'), color: 'positive' })
  } catch (error) {
    Notify.create({ message: error instanceof Error ? error.message : String(error), color: 'negative' })
  }
}

async function castSelectedPlaylist(): Promise<void> {
  busy.value = true
  try {
    if (playlists.playlists.length === 0) await playlists.load()
    const rawId = typeof route.query.playlist === 'string' ? route.query.playlist : ''
    const playlistId = rawId ? Number(rawId) : NaN
    if (Number.isInteger(playlistId) && playlistId > 0) await playlists.select(playlistId)
    const paths = playlists.items.map((item) => item.path).filter(Boolean)
    if (paths.length === 0) {
      Notify.create({ message: t('cast.playlistEmpty'), color: 'warning' })
      return
    }
    const added = paths.filter((path) => !files.value.includes(path))
    files.value.push(...added)
    if (status.value.running) {
      if (added.length === 0) return
      status.value = await castService.addFiles(added)
      Notify.create({ message: t('cast.added'), color: 'positive' })
      return
    }
    await startCast()
  } catch (error) {
    Notify.create({
      message: error instanceof Error ? error.message : String(error),
      color: 'negative'
    })
  } finally {
    busy.value = false
  }
}

async function copyUrl(): Promise<void> {
  if (!status.value.url) return
  try {
    await navigator.clipboard.writeText(status.value.url)
    Notify.create({ message: t('cast.copied'), color: 'positive' })
  } catch {
    Notify.create({ message: t('common.open'), color: 'negative' })
  }
}

async function listenInVireoPlayer(): Promise<void> {
  if (!status.value.url) return
  try {
    await player.openStream(status.value.url)
    await router.push({ name: 'player' })
  } catch (error) {
    Notify.create({ message: error instanceof Error ? error.message : String(error), color: 'negative' })
  }
}

async function refreshQr(): Promise<void> {
  if (status.value.url) {
    qrCode.value = await userProfileService.qrCode(status.value.url)
  } else {
    qrCode.value = ''
  }
}

watch(() => status.value.url, refreshQr)

onMounted(async () => {
  await refreshStatus()
  startPolling()
  if (typeof route.query.playlist === 'string' && route.query.playlist) {
    await castSelectedPlaylist()
  }
})

onUnmounted(() => {
  stopPolling()
})
</script>

<template>
  <div class="page">
    <div class="page-head">
      <div>
        <h2>{{ t('cast.title') }}</h2>
        <p>{{ t('cast.subtitle') }}</p>
      </div>
      <span class="stat-pill" :class="status.running ? 'text-positive' : 'text-grey-6'">
        {{ status.running ? t('cast.statusRunning') : t('cast.statusStopped') }}
      </span>
    </div>

    <div v-if="!status.ffmpegAvailable" class="notice negative">
      <q-icon name="error" />
      <span>{{ t('cast.ffmpegMissing') }}</span>
    </div>

    <div v-else-if="status.running" class="notice info">
      <q-icon name="info" />
      <span>{{ t('cast.localOnly') }}</span>
    </div>

    <section class="panel panel-pad">
      <div class="section-title">
        <h3>{{ t('cast.studio') }}</h3>
        <q-icon name="radio" />
      </div>

      <div class="controls-row">
        <q-input
          outlined
          dense
          type="number"
          v-model.number="port"
          :label="t('cast.port')"
          :hint="t('cast.ports')"
          :disable="status.running || busy"
          min="1024"
          max="65535"
          style="max-width: 200px"
        />
        <q-select
          outlined
          dense
          v-model="bitrate"
          :options="[64, 96, 128, 160, 192, 256, 320]"
          :label="t('cast.bitrate')"
          :disable="status.running || busy"
          emit-value
          map-options
          style="max-width: 180px"
        />
      </div>

      <div class="controls-row q-mt-md">
        <q-btn
          unelevated
          no-caps
          icon="play_arrow"
          :label="t('cast.start')"
          color="primary"
          text-color="dark"
          :loading="busy"
          :disable="files.length === 0 || status.running || busy"
          @click="startCast"
        />
        <q-btn
          outline
          no-caps
          icon="queue_music"
          :label="t('cast.playlist')"
          color="primary"
          :loading="busy"
          :disable="busy"
          @click="castSelectedPlaylist"
        />
        <q-btn
          outline
          no-caps
          icon="stop"
          :label="t('cast.stop')"
          color="negative"
          :loading="busy"
          :disable="!status.running || busy"
          @click="stopCast"
        />
      </div>
    </section>

    <section class="panel panel-pad">
      <div class="section-title">
        <h3>{{ t('cast.queue') }} <span class="q-ml-sm text-caption">{{ files.length }}</span></h3>
        <q-icon name="queue_music" />
      </div>

      <div v-if="files.length > 0" class="q-mt-sm">
        <div v-for="(file, index) in files" :key="index" class="list-row">
          <q-icon name="audiotrack" color="primary" />
          <div class="body">
            <strong>{{ file.split('/').pop() || file }}</strong>
            <span class="text-caption">{{ file }}</span>
          </div>
          <q-btn
            v-if="!status.running"
            flat
            round
            dense
            icon="delete_outline"
            color="grey-6"
            :aria-label="t('cast.remove')"
            @click="removeFile(index)"
          />
        </div>
        <div class="controls-row q-mt-md">
          <q-btn
            outline
            no-caps
            icon="add"
            :label="t('cast.addFiles')"
            color="primary"
            :disable="status.running"
            @click="addFiles"
          />
          <q-btn
            v-if="!status.running"
            outline
            no-caps
            icon="clear_all"
            :label="t('cast.clear')"
            color="grey-6"
            @click="clearFiles"
          />
        </div>
      </div>

      <div v-else class="empty-state">
        <q-icon name="queue_music" />
        <strong>{{ t('cast.queueEmpty') }}</strong>
        <q-btn
          color="primary"
          :label="t('cast.addFiles')"
          icon="add"
          @click="pickFiles"
        />
      </div>
    </section>

    <section v-if="status.running" class="panel panel-pad">
      <div class="section-title">
        <h3>{{ t('cast.running') }}</h3>
        <q-icon name="broadcast_on_home" color="positive" />
      </div>

      <div class="q-gutter-sm">
        <div class="list-row">
          <q-icon name="music_note" color="primary" />
          <div class="body">
            <strong>{{ t('cast.nowPlaying') }}</strong>
            <span>{{ status.currentTrack || t('cast.waiting') }}</span>
          </div>
        </div>
        <div class="list-row">
          <q-icon name="group" color="primary" />
          <div class="body">
            <strong>{{ t('cast.listeners', { count: status.listeners }) }}</strong>
          </div>
        </div>
      </div>

      <div class="q-mt-md">
        <label class="block text-caption text-weight-bold">{{ t('cast.share') }}</label>
        <div class="controls-row q-mt-sm">
          <q-input
            outlined
            dense
            readonly
            v-model="status.url"
            :disable="true"
            class="col"
          />
          <q-btn
            unelevated
            no-caps
            icon="content_copy"
            :label="t('cast.copy')"
            color="primary"
            @click="copyUrl"
          />
          <q-btn
            unelevated
            no-caps
            icon="hearing"
            :label="t('cast.listen')"
            color="primary"
            @click="listenInVireoPlayer"
          />
        </div>
      </div>

      <div v-if="qrCode" class="q-mt-md q-flex q-justify-center">
        <img :src="qrCode" alt="QR d'écoute" style="width: 180px; height: 180px" />
        <div class="q-ml-md q-flex q-flex-column q-justify-center">
          <div class="text-caption">{{ t('cast.qr') }}</div>
          <q-btn
            size="sm"
            flat
            icon="open_in_new"
            :label="t('cast.listen')"
            @click="listenInVireoPlayer"
          />
        </div>
      </div>
    </section>

    <section v-if="status.running && status.lastError" class="panel panel-pad">
      <div class="section-title">
        <h3>{{ t('cast.lastError') }}</h3>
        <q-icon name="error" color="negative" />
      </div>
      <div class="notice negative">{{ status.lastError }}</div>
    </section>

    <section v-if="!status.ffmpegAvailable" class="panel panel-pad">
      <div class="notice info">
        <q-icon name="info" />
        <span>{{ t('cast.demo') }}</span>
      </div>
    </section>
  </div>
</template>

<style scoped>
.feature-list {
  margin: 0;
  padding-left: 1.5rem;
}
.feature-list li {
  margin-bottom: 0.5rem;
}
</style>