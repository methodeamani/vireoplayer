<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Dialog, Notify } from 'quasar'
import { useRoute, useRouter } from 'vue-router'
import { userProfileService } from '@/services/userProfile'
import { favoriteService } from '@/services/favorites'
import { playlistService } from '@/services/playlists'
import { followingService } from '@/services/following'
import { identityService } from '@/services/identity'
import { usePlayerStore } from '@/stores/player'
import ShareButtons from '@/components/common/ShareButtons.vue'
import type {
  Favorite,
  FollowingUser,
  PageComment,
  PageShareLink,
  PageStats,
  PlaylistSummary,
  UserPage
} from '@/types'

const route = useRoute()
const router = useRouter()
const player = usePlayerStore()
const { t } = useI18n()

const page = ref<UserPage | null>(null)
const favorites = ref<Favorite[]>([])
const playlists = ref<PlaylistSummary[]>([])
const following = ref<FollowingUser[]>([])
const stats = ref<PageStats | null>(null)
const comments = ref<PageComment[]>([])
const verified = ref(false)
const loading = ref(true)
const error = ref<string | null>(null)
const commentText = ref('')
const commentBusy = ref(false)
const showShareDialog = ref(false)
const showReportDialog = ref(false)
const reportReason = ref('')
const qrCode = ref('')
const shareLink = ref<PageShareLink | null>(null)
const shareLoading = ref(false)
const reported = ref(false)

const visibilityLabel = computed(() => {
  if (!page.value) return ''
  if (page.value.visibility === 'public') return t('profile.visibilityPublic')
  if (page.value.visibility === 'friends') return t('profile.visibilityFriends')
  return t('profile.visibilityPrivate')
})

const isOwner = computed(() => stats.value?.isOwner === true)
const shareUrl = computed(() =>
  page.value ? `${window.location.origin}/page/${page.value.id}` : ''
)
const shareUri = computed(() => shareLink.value?.referenceUri ?? shareUrl.value)
const offlineShareUri = computed(() => shareLink.value?.offlineUri ?? '')
const shareText = computed(() =>
  page.value ? t('share.pageText', { title: page.value.title }) : ''
)

onMounted(async () => {
  await loadPage()
})

async function loadPage(): Promise<void> {
  loading.value = true
  try {
    const id = route.params.id as string
    page.value = await userProfileService.getPage(id)
    await userProfileService.recordVisit(id)
    if (page.value) page.value.visitCount++
    await Promise.all([loadBlocks(), loadInteractions()])
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
    Notify.create({ message: t('profile.pageNotFound'), color: 'negative' })
  } finally {
    loading.value = false
  }
}

async function loadBlocks(): Promise<void> {
  if (!page.value) return
  try {
    const identity = await identityService.getIdentity()
    verified.value = identity.isVerified && identity.id === page.value.userId
  } catch {
    verified.value = false
  }
  if (page.value.showFavorites) {
    favorites.value = await favoriteService.list().catch(() => [])
  }
  if (page.value.showPlaylists) {
    playlists.value = await playlistService.list().catch(() => [])
  }
  if (page.value.showFollowing) {
    following.value = await followingService.list().catch(() => [])
  }
}

async function loadInteractions(): Promise<void> {
  if (!page.value) return
  try {
    stats.value = await userProfileService.stats(page.value.id)
    comments.value = await userProfileService.listComments(page.value.id)
  } catch {
    stats.value = null
    comments.value = []
  }
}

async function toggleFollow(): Promise<void> {
  if (!page.value) return
  try {
    if (stats.value?.followingAuthor) {
      await followingService.remove(page.value.userId)
    } else {
      await followingService.add(page.value.userId, page.value.title)
    }
    await loadInteractions()
    if (page.value.showFollowing) {
      following.value = await followingService.list().catch(() => [])
    }
  } catch (err) {
    Notify.create({ message: String(err), color: 'negative' })
  }
}

async function toggleLike(): Promise<void> {
  if (!page.value || !stats.value) return
  try {
    stats.value = await userProfileService.setLike(page.value.id, !stats.value.liked)
  } catch (err) {
    Notify.create({ message: String(err), color: 'negative' })
  }
}

async function toggleBookmark(): Promise<void> {
  if (!page.value || !stats.value) return
  try {
    stats.value = await userProfileService.setBookmark(
      page.value.id,
      !stats.value.bookmarked
    )
    Notify.create({
      message: stats.value.bookmarked
        ? t('profile.pageSaved')
        : t('profile.pageUnsaved'),
      color: 'positive'
    })
  } catch (err) {
    Notify.create({ message: String(err), color: 'negative' })
  }
}

async function addComment(): Promise<void> {
  if (!page.value) return
  const content = commentText.value.trim()
  if (!content) return
  commentBusy.value = true
  try {
    await userProfileService.addComment(page.value.id, content)
    commentText.value = ''
    await loadInteractions()
  } catch (err) {
    Notify.create({ message: String(err), color: 'negative' })
  } finally {
    commentBusy.value = false
  }
}

async function deleteComment(comment: PageComment): Promise<void> {
  await Dialog.create({
    title: t('profile.deleteComment'),
    message: t('profile.deleteCommentConfirm'),
    cancel: { color: 'grey' },
    ok: { color: 'negative', label: t('common.confirm') },
    persistent: true
  }).onOk(async () => {
    try {
      await userProfileService.deleteComment(comment.id)
      await loadInteractions()
    } catch (err) {
      Notify.create({ message: String(err), color: 'negative' })
    }
  })
}

async function ensureShareLink(): Promise<void> {
  if (!page.value || shareLink.value || shareLoading.value) return
  shareLoading.value = true
  try {
    shareLink.value = await userProfileService.createShareLink(page.value.id)
  } catch (err) {
    console.error('Failed to create share link:', err)
  } finally {
    shareLoading.value = false
  }
}

async function openShare(): Promise<void> {
  if (!page.value) return
  try {
    await ensureShareLink()
    if (!shareLink.value) {
      Notify.create({ message: t('profile.shareUnavailable'), color: 'warning' })
      return
    }
    qrCode.value = await userProfileService.qrCode(shareUri.value)
    showShareDialog.value = true
  } catch (err) {
    Notify.create({ message: String(err), color: 'negative' })
  }
}

async function copyOfflineLink(): Promise<void> {
  if (!page.value) return
  await ensureShareLink()
  if (!offlineShareUri.value) {
    Notify.create({ message: t('profile.shareUnavailable'), color: 'warning' })
    return
  }
  await navigator.clipboard.writeText(offlineShareUri.value)
  Notify.create({ message: t('profile.offlineLinkCopied'), color: 'positive' })
}

async function submitReport(): Promise<void> {
  if (!page.value) return
  const reason = reportReason.value.trim()
  if (!reason) return
  try {
    const created = await userProfileService.report(page.value.id, reason)
    reported.value = true
    showReportDialog.value = false
    reportReason.value = ''
    Notify.create({
      message: created ? t('profile.reportSent') : t('profile.reportAlreadySent'),
      color: created ? 'positive' : 'warning'
    })
    await loadInteractions()
  } catch (err) {
    Notify.create({ message: String(err), color: 'negative' })
  }
}

async function playFavorite(favorite: Favorite): Promise<void> {
  try {
    await player.openPath(favorite.path)
  } catch (err) {
    Notify.create({ message: String(err), color: 'negative' })
  }
}

async function playPlaylist(playlist: PlaylistSummary): Promise<void> {
  try {
    const items = await playlistService.items(playlist.id)
    if (items.length === 0) {
      Notify.create({ message: t('profile.emptyPlaylist'), color: 'warning' })
      return
    }
    await player.openPath(items[0].path)
  } catch (err) {
    Notify.create({ message: String(err), color: 'negative' })
  }
}

function linkHref(link: string): string {
  return /^https?:\/\//i.test(link) ? link : `https://${link}`
}

async function copyLink(): Promise<void> {
  if (!page.value) return
  await ensureShareLink()
  await navigator.clipboard.writeText(shareUri.value)
  Notify.create({ message: t('profile.linkCopied'), color: 'positive' })
}

function goBack(): void {
  router.push({ name: 'profile' })
}
</script>

<template>
  <div class="page">
    <div class="page-head">
      <div>
        <q-btn flat dense icon="arrow_back" @click="goBack" aria-label="Retour" />
        <h2 v-if="page">{{ page.title }}</h2>
        <p v-else>{{ t('common.loading') }}</p>
      </div>
      <div class="page-actions">
        <q-btn flat dense icon="content_copy" @click="copyLink" :label="t('profile.copyLink')" />
        <q-btn flat dense icon="qr_code_2" @click="openShare" :label="t('profile.qrCode')" />
      </div>
    </div>

    <div v-if="loading" class="text-center q-py-xl">
      <q-spinner-dots color="primary" size="xl" />
      <p class="q-mt-md">{{ t('common.loading') }}</p>
    </div>

    <div v-else-if="error" class="notice negative text-center">
      <q-icon name="error" size="xl" />
      <p class="q-mt-sm">{{ error }}</p>
      <q-btn color="primary" :label="t('common.open')" @click="goBack" class="q-mt-md" />
    </div>

    <div v-else-if="page" class="profile-page" style="max-width: 860px; margin: 0 auto;">
      <section class="panel q-pa-lg">
        <div style="display: flex; gap: 20px; align-items: flex-start; flex-wrap: wrap;">
          <q-avatar v-if="page.avatarUrl" size="96px">
            <img :src="page.avatarUrl" :alt="page.title" />
          </q-avatar>
          <q-avatar v-else size="96px" color="primary" text-color="dark" icon="person" />
          <div style="flex: 1; min-width: 220px;">
            <div class="row items-center q-gutter-sm">
              <h2 class="q-ma-none">{{ page.title }}</h2>
              <q-badge v-if="verified" color="positive" :label="t('settings.verified')" />
            </div>
            <div class="text-caption text-grey-7 q-mt-xs">
              <code>{{ page.userId || t('common.empty') }}</code>
            </div>
            <div class="text-caption text-grey-7 q-mt-xs">{{ visibilityLabel }}</div>
            <p v-if="page.bio" class="q-mt-md" style="white-space: pre-wrap;">{{ page.bio }}</p>
            <p v-else class="q-mt-md text-grey-6">{{ t('profile.noBio') }}</p>
            <div v-if="page.links.length" class="q-mt-md q-gutter-sm">
              <q-btn
                v-for="link in page.links"
                :key="link"
                flat
                dense
                no-caps
                icon="link"
                :label="link"
                :href="linkHref(link)"
                target="_blank"
                rel="noopener noreferrer"
              />
            </div>
            <div v-if="page.supportUrl" class="q-mt-md">
              <q-btn
                color="primary"
                text-color="dark"
                no-caps
                icon="volunteer_activism"
                :label="t('profile.supportAuthor')"
                :href="linkHref(page.supportUrl)"
                target="_blank"
                rel="noopener noreferrer"
              />
            </div>
          </div>
        </div>

        <div class="row items-center q-gutter-sm q-mt-lg">
          <q-btn
            v-if="stats && !isOwner"
            :color="stats.followingAuthor ? 'grey-8' : 'primary'"
            :text-color="stats.followingAuthor ? 'white' : 'dark'"
            no-caps
            :icon="stats.followingAuthor ? 'person_remove' : 'person_add'"
            :label="stats.followingAuthor ? t('profile.unfollow') : t('profile.follow')"
            @click="toggleFollow"
          />
          <q-btn
            flat
            no-caps
            :icon="stats?.liked ? 'favorite' : 'favorite_border'"
            :color="stats?.liked ? 'negative' : undefined"
            :label="`${t('profile.like')} · ${stats?.likes ?? 0}`"
            @click="toggleLike"
          />
          <q-btn
            flat
            no-caps
            :icon="stats?.bookmarked ? 'bookmark' : 'bookmark_border'"
            :color="stats?.bookmarked ? 'primary' : undefined"
            :label="stats?.bookmarked ? t('profile.saved') : t('profile.save')"
            @click="toggleBookmark"
          />
          <q-btn flat no-caps icon="share" :label="t('profile.share')" @click="openShare" />
          <q-btn
            v-if="!isOwner"
            flat
            no-caps
            icon="flag"
            color="warning"
            :label="reported ? t('profile.reported') : t('profile.report')"
            :disable="reported"
            @click="showReportDialog = true"
          />
        </div>
      </section>

      <section v-if="isOwner && stats" class="panel q-pa-lg q-mt-md">
        <h3><q-icon name="insights" /> {{ t('profile.ownerStats') }}</h3>
        <div class="row q-gutter-md">
          <q-chip icon="visibility" :label="`${t('profile.visitCount')} : ${stats.visits}`" />
          <q-chip icon="favorite" :label="`${t('profile.like')} : ${stats.likes}`" />
          <q-chip icon="comment" :label="`${t('profile.comments')} : ${stats.comments}`" />
          <q-chip icon="bookmark" :label="`${t('profile.saves')} : ${stats.bookmarks}`" />
          <q-chip icon="flag" :label="`${t('profile.reports')} : ${stats.reports}`" />
        </div>
      </section>

      <section v-if="page.showFavorites" class="panel q-pa-lg q-mt-md">
        <h3><q-icon name="favorite" /> {{ t('profile.publicFavorites') }}</h3>
        <div v-if="favorites.length === 0" class="text-grey-6">{{ t('profile.noPublicFavorites') }}</div>
        <div v-else class="q-gutter-sm">
          <q-card v-for="favorite in favorites" :key="favorite.path" flat class="q-pa-sm">
            <div class="row items-center">
              <q-icon :name="favorite.kind === 'audio' ? 'audiotrack' : 'movie'" class="q-mr-sm" />
              <span class="col">{{ favorite.title }}</span>
              <q-btn
                flat
                dense
                round
                icon="play_arrow"
                color="primary"
                :aria-label="t('profile.play')"
                @click="playFavorite(favorite)"
              />
            </div>
          </q-card>
        </div>
      </section>

      <section v-if="page.showPlaylists" class="panel q-pa-lg q-mt-md">
        <h3><q-icon name="queue_music" /> {{ t('profile.publicPlaylists') }}</h3>
        <div v-if="playlists.length === 0" class="text-grey-6">{{ t('profile.noPublicPlaylists') }}</div>
        <div v-else class="q-gutter-sm">
          <q-card v-for="playlist in playlists" :key="playlist.id" flat class="q-pa-sm">
            <div class="row items-center">
              <q-icon name="playlist_play" class="q-mr-sm" />
              <span class="col">
                {{ playlist.name }}
                <span class="text-caption text-grey-7"> · {{ playlist.itemCount }}</span>
              </span>
              <q-btn
                flat
                dense
                round
                icon="play_arrow"
                color="primary"
                :aria-label="t('profile.play')"
                @click="playPlaylist(playlist)"
              />
            </div>
          </q-card>
        </div>
      </section>

      <section v-if="page.showFollowing" class="panel q-pa-lg q-mt-md">
        <h3><q-icon name="group" /> {{ t('profile.following') }}</h3>
        <div v-if="following.length === 0" class="text-grey-6">{{ t('profile.noFollowing') }}</div>
        <div v-else class="q-gutter-sm">
          <q-card v-for="user in following" :key="user.userId" flat class="q-pa-sm">
            <q-icon name="account_circle" class="q-mr-sm" />
            {{ user.displayName || user.userId }}
            <span class="text-caption text-grey-7"> · {{ user.userId }}</span>
          </q-card>
        </div>
      </section>

      <section class="panel q-pa-lg q-mt-md">
        <h3><q-icon name="comment" /> {{ t('profile.comments') }}</h3>
        <div v-if="comments.length === 0" class="text-grey-6">{{ t('profile.noComments') }}</div>
        <div v-else class="q-gutter-sm q-mb-md">
          <q-card v-for="comment in comments" :key="comment.id" flat class="q-pa-sm">
            <div class="row items-start">
              <div class="col">
                <div class="text-subtitle2">
                  {{ comment.authorName || comment.userId }}
                  <span class="text-caption text-grey-7 q-ml-sm">{{ comment.createdAt }}</span>
                </div>
                <div style="white-space: pre-wrap;">{{ comment.content }}</div>
              </div>
              <q-btn
                v-if="comment.isOwner"
                flat
                dense
                round
                icon="delete"
                color="negative"
                :aria-label="t('profile.deleteComment')"
                @click="deleteComment(comment)"
              />
            </div>
          </q-card>
        </div>
        <div class="row q-gutter-sm items-start">
          <q-input
            v-model="commentText"
            class="col"
            outlined
            dense
            type="textarea"
            autogrow
            maxlength="1000"
            :label="t('profile.commentPlaceholder')"
          />
          <q-btn
            color="primary"
            text-color="dark"
            no-caps
            icon="send"
            :label="t('profile.sendComment')"
            :loading="commentBusy"
            :disable="!commentText.trim()"
            @click="addComment"
          />
        </div>
      </section>

      <div class="row q-mt-lg items-center q-gutter-sm">
        <div class="col-auto">
          <q-icon name="visibility" size="sm" />
          <span class="q-ml-xs">{{ t('profile.visitCount') }}: {{ page.visitCount }}</span>
        </div>
        <div class="col-auto">
          <q-btn flat dense icon="content_copy" @click="copyLink" :label="t('profile.copyLink')" />
        </div>
      </div>
    </div>

    <q-dialog v-model="showShareDialog">
      <q-card style="min-width: 320px;">
        <q-card-section class="row items-center q-pb-none">
          <div class="text-h6">{{ t('profile.sharePage') }}</div>
          <q-space />
          <q-btn flat dense round icon="close" @click="showShareDialog = false" />
        </q-card-section>
        <q-card-section class="text-center">
          <img v-if="qrCode" :src="qrCode" :alt="t('profile.qrCode')" style="width: 220px; height: 220px;" />
          <div class="text-caption text-grey-7 q-mt-sm" style="word-break: break-all;">{{ shareUri }}</div>
        </q-card-section>
        <q-card-section v-if="offlineShareUri" class="q-pt-none">
          <div class="text-caption text-grey-6 q-mb-xs">{{ t('profile.offlineShare') }}</div>
          <div class="text-caption text-grey-7" style="word-break: break-all; max-height: 72px; overflow: auto;">
            {{ offlineShareUri }}
          </div>
        </q-card-section>
        <q-card-section class="q-pt-none">
          <div class="text-caption text-grey-6 q-mb-sm">{{ t('share.shareOn') }}</div>
          <ShareButtons
            :title="t('profile.sharePage')"
            :text="shareText"
            :url="shareUri"
            dense
          />
        </q-card-section>
        <q-card-actions align="right">
          <q-btn flat :label="t('common.cancel')" @click="showShareDialog = false" />
          <q-btn flat icon="link_off" :label="t('profile.copyOfflineLink')" @click="copyOfflineLink" />
          <q-btn color="primary" text-color="dark" icon="content_copy" :label="t('profile.copyLink')" @click="copyLink" />
        </q-card-actions>
      </q-card>
    </q-dialog>

    <q-dialog v-model="showReportDialog">
      <q-card style="min-width: 360px;">
        <q-card-section class="row items-center q-pb-none">
          <div class="text-h6">{{ t('profile.reportPage') }}</div>
          <q-space />
          <q-btn flat dense round icon="close" @click="showReportDialog = false" />
        </q-card-section>
        <q-card-section>
          <q-input
            v-model="reportReason"
            outlined
            dense
            type="textarea"
            autogrow
            maxlength="500"
            :label="t('profile.reportReason')"
          />
        </q-card-section>
        <q-card-actions align="right">
          <q-btn flat :label="t('common.cancel')" @click="showReportDialog = false" />
          <q-btn
            color="warning"
            text-color="dark"
            :label="t('profile.report')"
            :disable="!reportReason.trim()"
            @click="submitReport"
          />
        </q-card-actions>
      </q-card>
    </q-dialog>
  </div>
</template>
