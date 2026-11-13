<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { Notify } from 'quasar'
import { useLibraryStore } from '@/stores/library'
import { usePlayerStore } from '@/stores/player'
import { fileService } from '@/services/files'
import MediaCard from '@/components/common/MediaCard.vue'
import EmptyState from '@/components/common/EmptyState.vue'

const router = useRouter()
const library = useLibraryStore()
const player = usePlayerStore()
const { t } = useI18n()

const sortOptions = computed(() => [
  { label: t('library.sortTitle'), value: 'title' },
  { label: t('library.sortModified'), value: 'modified' },
  { label: t('library.sortSize'), value: 'size' },
  { label: t('library.sortIndexed'), value: 'indexed' }
])

onMounted(() => {
  void library.load()
})

async function addFolder(): Promise<void> {
  const path = await fileService.pickDirectory()
  if (path) await library.addRoot(path)
}

async function openItem(path: string): Promise<void> {
  player.lastError = null
  const items = library.filtered
  const index = items.findIndex((item) => item.path === path)
  if (index >= 0) {
    await player.playItems(
      items.map((item) => ({
        path: item.path,
        title: item.title,
        kind: item.kind,
        durationMs: null
      })),
      index
    )
  } else {
    await player.openPath(path)
  }
  if (player.lastError) {
    Notify.create({ message: player.lastError, color: 'negative' })
    return
  }
  await router.push({ name: 'player' })
}
</script>

<template>
  <div class="page">
    <div class="page-head">
      <div>
        <h2>{{ t('library.title') }}</h2>
        <p>{{ t('library.subtitle') }}</p>
      </div>
      <div class="page-actions">
        <q-btn
          unelevated
          no-caps
          icon="create_new_folder"
          :label="t('common.openFolder')"
          color="primary"
          text-color="dark"
          @click="addFolder"
        />
      </div>
    </div>

    <div v-if="library.notice" class="notice">
      <q-icon name="info" />
      <span>{{ library.notice }}</span>
    </div>

    <div class="split-view">
      <aside class="panel">
        <div class="panel-head">
          <h3>{{ t('library.roots') }}</h3>
          <q-icon name="folder" />
        </div>
        <div class="playlist-list">
          <button
            class="playlist-entry"
            :class="{ active: library.activeRootId === null }"
            @click="library.setRoot(null)"
          >
            <q-icon name="apps" />
            <span class="meta">
              <strong>{{ t('library.all') }}</strong>
              <span>{{ library.items.length }} {{ t('library.items').toLowerCase() }}</span>
            </span>
          </button>
          <div
            v-for="root in library.roots"
            :key="root.id"
            class="playlist-entry"
            :class="{ active: library.activeRootId === root.id }"
            @click="library.setRoot(root.id)"
          >
            <q-icon name="folder_open" />
            <span class="meta">
              <strong>{{ root.path.split(/[\\/]/).pop() || root.path }}</strong>
              <span v-if="library.isRootScanning(root.id)">
                {{ t('library.scanning') }} · {{ library.scanProgressFor(root.id) }}
              </span>
              <span v-else>{{ root.path }}</span>
            </span>
            <q-btn
              flat
              round
              dense
              size="sm"
              icon="sync"
              color="primary"
              :loading="library.isRootScanning(root.id)"
              :disable="library.isRootScanning(root.id)"
              :aria-label="t('library.scan')"
              @click.stop="library.scan(root.id)"
            />
            <q-btn
              flat
              round
              dense
              size="sm"
              icon="delete_outline"
              color="grey-6"
              :aria-label="t('common.remove')"
              @click.stop="library.removeRoot(root.id)"
            />
          </div>
          <div v-if="library.roots.length === 0" class="empty-state">
            <q-icon name="folder_off" />
            <strong>{{ t('library.noRoots') }}</strong>
            <span>{{ t('library.scanSoon') }}</span>
          </div>
        </div>
      </aside>

      <section class="panel">
        <div class="panel-head">
          <h3>{{ t('library.items') }}</h3>
          <span class="stat-pill">{{ library.filtered.length }}</span>
        </div>
        <div class="panel-pad">
          <div class="controls-row q-mb-md">
            <q-input
              v-model="library.query"
              outlined
              dense
              class="col"
              icon="search"
              :placeholder="t('library.searchPlaceholder')"
              clearable
            >
              <template #prepend>
                <q-icon name="search" />
              </template>
            </q-input>
            <q-select
              v-model="library.sortBy"
              :options="sortOptions"
              outlined
              dense
              emit-value
              map-options
              options-dense
              class="sort-select"
              :aria-label="t('library.sortBy')"
            />
            <q-btn
              flat
              round
              dense
              :icon="library.sortDirection === 'asc' ? 'arrow_upward' : 'arrow_downward'"
              :aria-label="
                library.sortDirection === 'asc'
                  ? t('library.sortAscending')
                  : t('library.sortDescending')
              "
              @click="library.toggleSortDirection()"
            >
              <q-tooltip>
                {{
                  library.sortDirection === 'asc'
                    ? t('library.sortAscending')
                    : t('library.sortDescending')
                }}
              </q-tooltip>
            </q-btn>
          </div>
          <div class="chip-row q-mb-lg">
            <button
              class="chip"
              :class="{ active: library.kindFilter === 'all' }"
              @click="library.filterKind('all')"
            >
              {{ t('library.all') }}
            </button>
            <button
              class="chip"
              :class="{ active: library.kindFilter === 'video' }"
              @click="library.filterKind('video')"
            >
              {{ t('library.videos') }} · {{ library.videoCount }}
            </button>
            <button
              class="chip"
              :class="{ active: library.kindFilter === 'audio' }"
              @click="library.filterKind('audio')"
            >
              {{ t('library.audio') }} · {{ library.audioCount }}
            </button>
            <button
              class="chip"
              :class="{ active: library.favoritesOnly }"
              @click="library.toggleFavorites()"
            >
              <q-icon name="favorite" size="14px" class="q-mr-xs" />
              {{ t('library.favorites') }} · {{ library.favoriteCount }}
            </button>
          </div>

          <div v-if="library.loading" class="empty-state">
            <q-spinner color="primary" size="34px" />
            <span>{{ t('common.loading') }}</span>
          </div>
          <div v-else-if="library.filtered.length > 0" class="grid-cards">
            <MediaCard
              v-for="item in library.filtered"
              :key="item.path"
              :title="item.title"
              :path="item.path"
              :kind="item.kind"
              :favorite="library.isFavorite(item.path)"
              @open="openItem(item.path)"
              @toggle-favorite="library.toggleFavorite(item)"
            />
          </div>
          <EmptyState
            v-else
            icon="perm_media"
            :title="t('library.noItems')"
            :text="t('library.scanSoon')"
          >
            <q-btn
              unelevated
              no-caps
              color="primary"
              text-color="dark"
              icon="create_new_folder"
              :label="t('common.openFolder')"
              @click="addFolder"
            />
          </EmptyState>
        </div>
      </section>
    </div>
  </div>
</template>
