<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { Dialog, Notify } from 'quasar'
import { usePlaylistStore } from '@/stores/playlists'
import { usePlayerStore } from '@/stores/player'
import { useSettingsStore } from '@/stores/settings'
import { fileService } from '@/services/files'
import { playlistService } from '@/services/playlists'
import type { PlaylistShareLink } from '@/types'
import EmptyState from '@/components/common/EmptyState.vue'
import ShareButtons from '@/components/common/ShareButtons.vue'

const router = useRouter()
const playlists = usePlaylistStore()
const player = usePlayerStore()
const settings = useSettingsStore()
const { t } = useI18n()

const showCreate = ref(false)
const newName = ref('')
const showRename = ref(false)
const renameName = ref('')
const showShare = ref(false)
const shareLoading = ref(false)
const shareLink = ref<PlaylistShareLink | null>(null)

const shareText = computed(() => {
  const name = playlists.selected?.name ?? ''
  const tracks = playlists.items
    .slice(0, 100)
    .map((item) => `• ${item.title}`)
    .join('\n')
  return [t('share.playlistText', { name }), tracks].filter(Boolean).join('\n')
})

onMounted(() => {
  if (!settings.loaded) void settings.load()
  void playlists.load()
})

async function createPlaylist(): Promise<void> {
  const name = newName.value.trim()
  if (!name) return
  await playlists.create(name)
  newName.value = ''
  showCreate.value = false
}

function confirmRemove(): void {
  if (!playlists.selected) return
  Dialog.create({
    title: t('playlists.deleteConfirm'),
    cancel: true,
    persistent: true
  }).onOk(() => {
    if (playlists.selectedId !== null) void playlists.remove(playlists.selectedId)
  })
}

function openRename(): void {
  if (!playlists.selected) return
  renameName.value = playlists.selected.name
  showRename.value = true
}

async function renamePlaylist(): Promise<void> {
  if (playlists.selectedId === null) return
  const name = renameName.value.trim()
  if (!name) return
  await playlists.rename(playlists.selectedId, name)
  showRename.value = false
}

async function importPlaylist(): Promise<void> {
  const path = await fileService.pickPlaylist()
  if (path) await playlists.importM3u(path)
}

async function exportPlaylist(): Promise<void> {
  if (!playlists.selected) return
  const path = await fileService.savePlaylist(`${playlists.selected.name}.m3u`)
  if (path) {
    await playlists.exportM3u(path)
    Notify.create({ message: t('common.save'), color: 'positive' })
  }
}

async function openShare(): Promise<void> {
  if (!playlists.selected) {
    Notify.create({ message: t('playlists.select'), color: 'warning' })
    return
  }
  if (!settings.settings.sharePlaylists) {
    Notify.create({
      message: t('share.disabled'),
      color: 'warning',
      actions: [
        {
          label: t('share.openSettings'),
          color: 'white',
          handler: () => {
            void router.push({ name: 'settings' })
          }
        }
      ]
    })
    return
  }
  shareLoading.value = true
  shareLink.value = null
  try {
    shareLink.value = await playlistService.shareLink(playlists.selected.id)
    showShare.value = true
  } catch (error) {
    Notify.create({ message: String(error), color: 'negative' })
  } finally {
    shareLoading.value = false
  }
}

async function copyShareLink(): Promise<void> {
  if (!shareLink.value) return
  await navigator.clipboard.writeText(shareLink.value.referenceUri)
  Notify.create({ message: t('profile.linkCopied'), color: 'positive' })
}

async function addCurrent(): Promise<void> {
  const media = player.current
  if (!media) {
    Notify.create({ message: t('player.noMedia'), color: 'warning' })
    return
  }
  await playlists.addItem(media.path, media.title, media.kind)
}

async function addFolder(): Promise<void> {
  if (!playlists.selected) {
    Notify.create({ message: t('playlists.select'), color: 'warning' })
    return
  }
  const path = await fileService.pickDirectory()
  if (!path) return
  await playlists.addFolder(path)
}

async function openItem(path: string): Promise<void> {
  await player.openPath(path)
  await router.push({ name: 'player' })
}

function castSelectedPlaylist(): void {
  if (!playlists.selected) {
    Notify.create({ message: t('playlists.select'), color: 'warning' })
    return
  }
  void router.push({ name: 'cast', query: { playlist: String(playlists.selected.id) } })
}
</script>

<template>
  <div class="page">
    <div class="page-head">
      <div>
        <h2>{{ t('playlists.title') }}</h2>
        <p>{{ t('playlists.subtitle') }}</p>
      </div>
      <div class="page-actions">
        <q-btn
          flat
          no-caps
          icon="file_upload"
          :label="t('playlists.import')"
          @click="importPlaylist"
        />
        <q-btn
          flat
          no-caps
          icon="folder_open"
          :label="t('playlists.addFolder')"
          @click="addFolder"
        />
        <q-btn
          flat
          no-caps
          icon="radio"
          :label="t('playlists.cast')"
          :disable="!playlists.selected"
          @click="castSelectedPlaylist"
        />
        <q-btn
          unelevated
          no-caps
          icon="add"
          :label="t('playlists.new')"
          color="primary"
          text-color="dark"
          @click="showCreate = true"
        />
      </div>
    </div>

    <div v-if="playlists.notice" class="notice">
      <q-icon name="info" />
      <span>{{ playlists.notice }}</span>
    </div>

    <div class="split-view">
      <aside class="panel">
        <div class="panel-head">
          <h3>{{ t('playlists.title') }}</h3>
          <span class="stat-pill">{{ playlists.playlists.length }}</span>
        </div>
        <div class="playlist-list">
          <button
            v-for="playlist in playlists.playlists"
            :key="playlist.id"
            class="playlist-entry"
            :class="{ active: playlists.selectedId === playlist.id }"
            @click="playlists.select(playlist.id)"
          >
            <q-icon name="queue_music" />
            <span class="meta">
              <strong>{{ playlist.name }}</strong>
              <span>{{ playlist.itemCount }} {{ t('playlists.items') }}</span>
            </span>
          </button>
          <div v-if="playlists.playlists.length === 0" class="empty-state">
            <q-icon name="playlist_remove" />
            <strong>{{ t('playlists.empty') }}</strong>
          </div>
        </div>
      </aside>

      <section class="panel">
        <div class="panel-head">
          <h3>{{ playlists.selected?.name ?? t('playlists.select') }}</h3>
          <div class="controls-row">
            <q-btn
              flat
              round
              dense
              icon="add"
              color="primary"
              :disable="!playlists.selected || !player.current"
              :aria-label="t('playlists.addCurrent')"
              @click="addCurrent"
            />
            <q-btn
              flat
              round
              dense
              icon="edit"
              color="primary"
              :disable="!playlists.selected"
              :aria-label="t('playlists.rename')"
              @click="openRename"
            />
            <q-btn
              flat
              round
              dense
              icon="file_download"
              color="primary"
              :disable="!playlists.selected"
              :aria-label="t('playlists.export')"
              @click="exportPlaylist"
            />
            <q-btn
              flat
              round
              dense
              icon="share"
              color="primary"
              :disable="!playlists.selected"
              :loading="shareLoading"
              :aria-label="t('playlists.share')"
              @click="openShare"
            />
            <q-btn
              flat
              round
              dense
              icon="delete_outline"
              color="grey-6"
              :disable="!playlists.selected"
              :aria-label="t('common.delete')"
              @click="confirmRemove"
            />
          </div>
        </div>

        <div v-if="playlists.items.length > 0" class="panel-pad">
          <div
            v-for="(item, index) in playlists.items"
            :key="item.id"
            class="list-row"
          >
            <span class="index">{{ String(index + 1).padStart(2, '0') }}</span>
            <q-icon :name="item.kind === 'audio' ? 'graphic_eq' : 'movie'" color="primary" />
            <div class="body" @click="openItem(item.path)">
              <strong>{{ item.title }}</strong>
              <span>{{ item.path }}</span>
            </div>
            <q-btn
              flat
              round
              dense
              icon="arrow_upward"
              color="grey-6"
              :disable="index === 0"
              :aria-label="t('playlists.moveUp')"
              @click="playlists.moveItem(item.id, -1)"
            />
            <q-btn
              flat
              round
              dense
              icon="arrow_downward"
              color="grey-6"
              :disable="index === playlists.items.length - 1"
              :aria-label="t('playlists.moveDown')"
              @click="playlists.moveItem(item.id, 1)"
            />
            <q-btn
              flat
              round
              dense
              icon="close"
              color="grey-6"
              :aria-label="t('common.remove')"
              @click="playlists.removeItem(item.id)"
            />
          </div>
        </div>
        <EmptyState
          v-else
          icon="queue_music"
          :title="t('playlists.emptyItems')"
          :text="t('playlists.addCurrent')"
        >
          <q-btn
            unelevated
            no-caps
            color="primary"
            text-color="dark"
            icon="add"
            :label="t('playlists.addCurrent')"
            :disable="!playlists.selected || !player.current"
            @click="addCurrent"
          />
        </EmptyState>
      </section>
    </div>

    <q-dialog v-model="showCreate">
      <q-card style="width: 420px; max-width: 90vw">
        <q-card-section>
          <div class="text-h6">{{ t('playlists.new') }}</div>
        </q-card-section>
        <q-card-section>
          <q-input
            v-model="newName"
            outlined
            autofocus
            :label="t('playlists.name')"
            @keyup.enter="createPlaylist"
          />
        </q-card-section>
        <q-card-actions align="right">
          <q-btn flat no-caps :label="t('common.cancel')" v-close-popup />
          <q-btn
            unelevated
            no-caps
            color="primary"
            text-color="dark"
            :label="t('common.confirm')"
            @click="createPlaylist"
          />
        </q-card-actions>
      </q-card>
    </q-dialog>

    <q-dialog v-model="showRename">
      <q-card style="width: 420px; max-width: 90vw">
        <q-card-section>
          <div class="text-h6">{{ t('playlists.renameTitle') }}</div>
        </q-card-section>
        <q-card-section>
          <q-input
            v-model="renameName"
            outlined
            autofocus
            :label="t('playlists.name')"
            @keyup.enter="renamePlaylist"
          />
        </q-card-section>
        <q-card-actions align="right">
          <q-btn flat no-caps :label="t('common.cancel')" v-close-popup />
          <q-btn
            unelevated
            no-caps
            color="primary"
            text-color="dark"
            :label="t('common.confirm')"
            @click="renamePlaylist"
          />
        </q-card-actions>
      </q-card>
    </q-dialog>

    <q-dialog v-model="showShare">
      <q-card style="width: 560px; max-width: 92vw">
        <q-card-section class="row items-center q-pb-none">
          <div class="text-h6">{{ t('share.playlistTitle', { name: playlists.selected?.name ?? '' }) }}</div>
          <q-space />
          <q-btn flat dense round icon="close" @click="showShare = false" />
        </q-card-section>
        <q-card-section v-if="shareLink">
          <div class="text-caption text-grey-7 q-mb-xs" style="word-break: break-all;">
            {{ shareLink.referenceUri }}
          </div>
          <ShareButtons
            :title="t('share.playlistTitle', { name: playlists.selected?.name ?? '' })"
            :text="shareText"
            :url="shareLink.referenceUri"
          />
        </q-card-section>
        <q-card-actions align="right">
          <q-btn flat no-caps :label="t('common.cancel')" @click="showShare = false" />
          <q-btn
            color="primary"
            text-color="dark"
            icon="content_copy"
            no-caps
            :label="t('profile.copyLink')"
            @click="copyShareLink"
          />
        </q-card-actions>
      </q-card>
    </q-dialog>
  </div>
</template>
