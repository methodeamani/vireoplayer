<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import { Notify } from 'quasar'
import { aiLlmGenerate } from '@/services/ai'
import { favoriteService } from '@/services/favorites'
import { historyService } from '@/services/history'
import { libraryService } from '@/services/library'
import { usePlayerStore } from '@/stores/player'
import type { Favorite, HistoryEntry, LibraryItem, MediaKind } from '@/types'

interface Candidate {
  path: string
  title: string
  kind: MediaKind
  favorite: boolean
  playedAt?: string
}

interface Recommendation {
  path: string
  title: string
  kind: MediaKind
  reason: string
}

const { t } = useI18n()
const router = useRouter()
const player = usePlayerStore()

const candidates = ref<Candidate[]>([])
const recommendations = ref<Recommendation[]>([])
const busy = ref(false)
const source = ref<'ai' | 'local' | ''>('')

const hasCandidates = computed(() => candidates.value.length > 0)

function unique(candidatesList: Candidate[]): Candidate[] {
  const seen = new Set<string>()
  return candidatesList.filter((candidate) => {
    if (seen.has(candidate.path)) return false
    seen.add(candidate.path)
    return true
  })
}

function localRecommendations(): Recommendation[] {
  const now = Date.now()
  return unique(candidates.value)
    .map((candidate) => {
      const ageDays = candidate.playedAt
        ? (now - new Date(candidate.playedAt).getTime()) / 86_400_000
        : Number.POSITIVE_INFINITY
      const score = (candidate.favorite ? 5 : 0) + (ageDays < 7 ? 3 : 0) + (candidate.kind === 'audio' ? 1 : 0)
      const reason = candidate.favorite
        ? t('aiRecommend.reasonFavorite')
        : ageDays < 7
          ? t('aiRecommend.reasonRecent')
          : t('aiRecommend.reasonLibrary')
      return { ...candidate, reason, score }
    })
    .sort((left, right) => right.score - left.score)
    .slice(0, 8)
    .map(({ path, title, kind, reason }) => ({ path, title, kind, reason }))
}

function parseRecommendations(text: string): Recommendation[] {
  const start = text.indexOf('[')
  const end = text.lastIndexOf(']')
  if (start < 0 || end <= start) return []

  try {
    const parsed = JSON.parse(text.slice(start, end + 1)) as Array<Record<string, unknown>>
    const known = new Map(candidates.value.map((candidate) => [candidate.path, candidate]))
    return parsed
      .map((entry) => {
        const path = typeof entry.path === 'string' ? entry.path : ''
        const candidate = known.get(path)
        if (!candidate) return null
        return {
          path,
          title: typeof entry.title === 'string' && entry.title.trim() ? entry.title : candidate.title,
          kind: candidate.kind,
          reason: typeof entry.reason === 'string' && entry.reason.trim() ? entry.reason.slice(0, 240) : ''
        }
      })
      .filter((entry): entry is Recommendation => entry !== null)
      .slice(0, 8)
  } catch {
    return []
  }
}

async function load(): Promise<void> {
  const [items, history, favorites] = await Promise.all([
    libraryService.items(),
    historyService.list(30),
    favoriteService.list()
  ])

  const favoritePaths = new Set(favorites.map((favorite) => favorite.path))
  const fromHistory: Candidate[] = history.map((entry: HistoryEntry) => ({
    path: entry.path,
    title: entry.title,
    kind: entry.kind,
    favorite: favoritePaths.has(entry.path),
    playedAt: entry.playedAt
  }))
  const fromFavorites: Candidate[] = favorites.map((favorite: Favorite) => ({
    path: favorite.path,
    title: favorite.title,
    kind: favorite.kind,
    favorite: true
  }))
  const fromLibrary: Candidate[] = items.map((item: LibraryItem) => ({
    path: item.path,
    title: item.title,
    kind: item.kind,
    favorite: favoritePaths.has(item.path)
  }))

  candidates.value = unique([...fromFavorites, ...fromHistory, ...fromLibrary])
}

async function generate(): Promise<void> {
  if (!candidates.value.length) return

  busy.value = true
  source.value = ''
  try {
    const context = candidates.value
      .slice(0, 30)
      .map((candidate) => ({
        path: candidate.path,
        title: candidate.title,
        kind: candidate.kind,
        favorite: candidate.favorite,
        recentlyPlayed: candidate.playedAt ?? null
      }))
    const response = await aiLlmGenerate(
      [
        'Voici ma bibliothèque et mon historique local :',
        JSON.stringify(context),
        '',
        'Recommande jusqu’à 8 médias présents dans cette liste.',
        'Réponds uniquement avec un tableau JSON : [{"path":"...","title":"...","reason":"..."}].',
        'Le champ path doit être exactement un path de la liste. La raison doit être courte et en français.'
      ].join('\n'),
      'Tu es un moteur de recommandation musicale et vidéo.'
    )
    const parsed = parseRecommendations(response.text)
    if (parsed.length) {
      recommendations.value = parsed
      source.value = 'ai'
      return
    }
    recommendations.value = localRecommendations()
    source.value = 'local'
  } catch {
    recommendations.value = localRecommendations()
    source.value = 'local'
    Notify.create({ message: t('aiRecommend.localFallback'), color: 'info' })
  } finally {
    busy.value = false
  }
}

async function play(path: string): Promise<void> {
  router.push({ name: 'player' })
  await player.openPath(path)
}

onMounted(async () => {
  try {
    await load()
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error)
    Notify.create({ message, color: 'negative' })
  }
})
</script>

<template>
  <div class="page">
    <div class="page-head">
      <div>
        <h2>{{ t('nav.aiRecommendations') }}</h2>
        <p>{{ t('aiRecommend.subtitle') }}</p>
      </div>
      <q-btn
        color="primary"
        icon="auto_awesome"
        :label="t('aiRecommend.generate')"
        :loading="busy"
        :disable="!hasCandidates"
        @click="generate"
      />
    </div>

    <section class="panel panel-pad">
      <p class="text-caption text-grey-6 q-mt-none">
        {{ t('aiRecommend.hint', { count: candidates.length }) }}
      </p>

      <div v-if="!hasCandidates" class="text-center q-pa-lg">
        <q-icon name="recommend" size="52px" class="text-primary q-mb-md" />
        <p class="text-subtitle1 q-mb-none">{{ t('aiRecommend.empty') }}</p>
      </div>

      <div v-else-if="recommendations.length" class="row q-col-gutter-md">
        <div v-for="item in recommendations" :key="item.path" class="col-12 col-md-6">
          <q-card flat bordered class="recommendation-card">
            <q-card-section>
              <div class="row items-center no-wrap">
                <q-icon
                  :name="item.kind === 'audio' ? 'audiotrack' : 'movie'"
                  color="primary"
                  size="28px"
                  class="q-mr-md"
                />
                <div class="col">
                  <div class="text-subtitle2">{{ item.title }}</div>
                  <div class="text-caption text-grey-6 ellipsis">{{ item.path }}</div>
                </div>
              </div>
              <p class="text-body2 q-mt-md q-mb-none">{{ item.reason || t('aiRecommend.reasonLibrary') }}</p>
            </q-card-section>
            <q-card-actions align="right">
              <q-badge v-if="source" color="grey-7" outline>
                {{ source === 'ai' ? t('aiRecommend.sourceAi') : t('aiRecommend.sourceLocal') }}
              </q-badge>
              <q-btn flat color="primary" :label="t('aiRecommend.play')" @click="play(item.path)" />
            </q-card-actions>
          </q-card>
        </div>
      </div>

      <div v-else class="text-center q-pa-lg">
        <q-icon name="psychology" size="52px" class="text-primary q-mb-md" />
        <p class="text-subtitle1 q-mb-none">{{ t('aiRecommend.ready') }}</p>
      </div>
    </section>
  </div>
</template>
