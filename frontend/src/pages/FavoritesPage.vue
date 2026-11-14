<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { Notify } from 'quasar'
import { favoriteService } from '@/services/favorites'
import { usePlayerStore } from '@/stores/player'
import MediaCard from '@/components/common/MediaCard.vue'
import EmptyState from '@/components/common/EmptyState.vue'
import type { Favorite } from '@/types'

const router = useRouter()
const player = usePlayerStore()
const { t } = useI18n()

const favorites = ref<Favorite[]>([])
const loading = ref(true)

async function load(): Promise<void> {
  loading.value = true
  try {
    favorites.value = await favoriteService.list()
  } catch (error) {
    Notify.create({
      message: error instanceof Error ? error.message : String(error),
      color: 'negative'
    })
  } finally {
    loading.value = false
  }
}

async function openFavorite(favorite: Favorite): Promise<void> {
  const index = favorites.value.findIndex((entry) => entry.path === favorite.path)
  if (index < 0) return
  player.lastError = null
  await player.playItems(
    favorites.value.map((entry) => ({
      path: entry.path,
      title: entry.title,
      kind: entry.kind,
      durationMs: null
    })),
    index
  )
  if (player.lastError) {
    Notify.create({ message: player.lastError, color: 'negative' })
    return
  }
  await router.push({ name: 'player' })
}

async function removeFavorite(favorite: Favorite): Promise<void> {
  try {
    await favoriteService.remove(favorite.path)
    favorites.value = favorites.value.filter((entry) => entry.path !== favorite.path)
  } catch (error) {
    Notify.create({
      message: error instanceof Error ? error.message : String(error),
      color: 'negative'
    })
  }
}

onMounted(() => {
  void load()
})
</script>

<template>
  <div class="page">
    <div class="page-head">
      <div>
        <h2>{{ t('nav.favorites') }}</h2>
        <p>{{ t('favorites.subtitle') }}</p>
      </div>
    </div>

    <div v-if="loading" class="notice info">
      <q-spinner color="primary" />
      <span>{{ t('common.loading') }}</span>
    </div>

    <div v-else-if="favorites.length > 0" class="grid-cards">
      <MediaCard
        v-for="favorite in favorites"
        :key="favorite.path"
        :title="favorite.title"
        :path="favorite.path"
        :kind="favorite.kind"
        :favorite="true"
        @open="openFavorite(favorite)"
        @toggle-favorite="removeFavorite(favorite)"
      />
    </div>

    <EmptyState
      v-else
      icon="favorite_border"
      :title="t('favorites.empty')"
      :text="t('favorites.emptyHint')"
    />
  </div>
</template>