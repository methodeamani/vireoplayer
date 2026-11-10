<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Notify } from 'quasar'
import { useRoute, useRouter } from 'vue-router'
import { peerService } from '@/services/peers'
import { userProfileService } from '@/services/userProfile'
import type { PageInteractions, SharedPage } from '@/types'

const route = useRoute()
const router = useRouter()
const { t } = useI18n()

const page = ref<SharedPage | null>(null)
const loading = ref(true)
const error = ref<string | null>(null)
const peerBusy = ref(false)
const peerError = ref<string | null>(null)
const interactions = ref<PageInteractions | null>(null)
const interactionsBusy = ref(false)
const interactionsError = ref<string | null>(null)
const likeBusy = ref(false)
const bookmarkBusy = ref(false)
const bookmarked = ref(false)
const commentText = ref('')
const commentBusy = ref(false)

const visibilityLabel = computed(() => {
  if (!page.value) return ''
  if (page.value.visibility === 'public') return t('profile.visibilityPublic')
  if (page.value.visibility === 'friends') return t('profile.visibilityFriends')
  return t('profile.visibilityPrivate')
})

onMounted(async () => {
  try {
    page.value = await userProfileService.getCachedPage(
      String(route.params.owner),
      String(route.params.page)
    )
    if (!page.value) {
      error.value = t('profile.sharedPageMissing')
    } else {
      void loadInteractions()
      void loadBookmark()
    }
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  } finally {
    loading.value = false
  }
})

async function fetchFromPeer(): Promise<void> {
  const ownerId = String(route.params.owner)
  const pageId = String(route.params.page)
  peerBusy.value = true
  peerError.value = null
  try {
    page.value = await peerService.fetchPage(ownerId, pageId)
    error.value = null
    await Promise.all([loadInteractions(), loadBookmark()])
  } catch (err) {
    peerError.value = err instanceof Error ? err.message : String(err)
  } finally {
    peerBusy.value = false
  }
}

async function loadInteractions(): Promise<void> {
  if (!page.value) return
  interactionsBusy.value = true
  interactionsError.value = null
  try {
    interactions.value = await peerService.fetchInteractions(
      page.value.ownerId,
      page.value.pageId
    )
  } catch (err) {
    interactionsError.value = err instanceof Error ? err.message : String(err)
  } finally {
    interactionsBusy.value = false
  }
}

async function loadBookmark(): Promise<void> {
  if (!page.value) return
  try {
    bookmarked.value = await peerService.bookmarked(page.value.ownerId, page.value.pageId)
  } catch {
    bookmarked.value = false
  }
}

async function toggleLike(): Promise<void> {
  if (!page.value || !interactions.value || likeBusy.value) return
  likeBusy.value = true
  try {
    interactions.value = await peerService.setLike(
      page.value.ownerId,
      page.value.pageId,
      !interactions.value.liked
    )
    interactionsError.value = null
  } catch (err) {
    Notify.create({ message: String(err), color: 'negative' })
  } finally {
    likeBusy.value = false
  }
}

async function submitComment(): Promise<void> {
  const content = commentText.value.trim()
  if (!page.value || !content || commentBusy.value) return
  commentBusy.value = true
  try {
    interactions.value = await peerService.addComment(
      page.value.ownerId,
      page.value.pageId,
      content
    )
    commentText.value = ''
    interactionsError.value = null
  } catch (err) {
    Notify.create({ message: String(err), color: 'negative' })
  } finally {
    commentBusy.value = false
  }
}

async function toggleBookmark(): Promise<void> {
  if (!page.value || bookmarkBusy.value) return
  bookmarkBusy.value = true
  try {
    bookmarked.value = await peerService.setBookmarked(
      page.value.ownerId,
      page.value.pageId,
      !bookmarked.value
    )
  } catch (err) {
    Notify.create({ message: String(err), color: 'negative' })
  } finally {
    bookmarkBusy.value = false
  }
}

function linkHref(link: string): string {
  return /^https?:\/\//i.test(link) ? link : `https://${link}`
}

function goBack(): void {
  router.push({ name: 'profile' })
}
</script>

<template>
  <div class="page">
    <div class="page-head">
      <div>
        <h2>{{ page?.title || t('tabs.remotePage') }}</h2>
        <p v-if="page">{{ t('profile.sharedFrom', { name: page.ownerName || page.ownerId }) }}</p>
      </div>
      <q-btn flat no-caps icon="arrow_back" :label="t('common.back')" @click="goBack" />
    </div>

    <div v-if="loading" class="text-center q-py-xl">
      <q-spinner-dots color="primary" />
    </div>

    <div v-else-if="error" class="notice info" style="align-items: flex-start;">
      <q-icon name="link_off" />
      <div style="flex: 1; min-width: 0;">
        <div>{{ error }}</div>
        <div v-if="peerError" class="text-caption text-negative q-mt-xs">{{ peerError }}</div>
        <q-btn
          class="q-mt-sm"
          color="primary"
          text-color="dark"
          no-caps
          icon="lan"
          :label="t('profile.fetchFromPeer')"
          :loading="peerBusy"
          @click="fetchFromPeer"
        />
      </div>
    </div>

    <template v-else-if="page">
      <section class="panel q-pa-lg">
        <div style="display: flex; gap: 20px; align-items: flex-start; flex-wrap: wrap;">
          <q-avatar v-if="page.avatarUrl" size="96px">
            <img :src="page.avatarUrl" :alt="page.title" />
          </q-avatar>
          <q-avatar v-else size="96px" color="primary" text-color="dark" icon="person" />
          <div style="flex: 1; min-width: 220px;">
            <h2 class="q-ma-none">{{ page.title }}</h2>
            <div class="text-caption text-grey-7 q-mt-xs">
              {{ page.ownerName || page.ownerId }} · <code>{{ page.ownerId }}</code>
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
      </section>

      <section class="panel q-pa-lg q-mt-md">
        <div style="display: flex; justify-content: space-between; align-items: center; gap: 12px; flex-wrap: wrap;">
          <h3 style="margin: 0;"><q-icon name="info" /> {{ t('profile.sharedPageInfo') }}</h3>
          <q-btn
            flat
            no-caps
            icon="sync"
            :label="t('profile.refreshFromPeer')"
            :loading="peerBusy"
            @click="fetchFromPeer"
          />
        </div>
        <p v-if="peerError" class="text-caption text-negative q-mt-sm">{{ peerError }}</p>
        <p class="text-body2 text-grey-7 q-mb-sm">{{ t('profile.sharedPageNote') }}</p>
        <div class="text-caption text-grey-7">
          {{ t('profile.sharedSchema') }}: <code>{{ page.schema }}</code> · v{{ page.version }}
        </div>
      </section>

      <section class="panel q-pa-lg q-mt-md">
        <div style="display: flex; justify-content: space-between; align-items: center; gap: 12px; flex-wrap: wrap;">
          <h3 style="margin: 0;"><q-icon name="forum" /> {{ t('profile.interactions') }}</h3>
          <div style="display: flex; align-items: center; gap: 8px; flex-wrap: wrap;">
            <q-btn
              flat
              no-caps
              :icon="bookmarked ? 'bookmark' : 'bookmark_border'"
              :label="bookmarked ? t('profile.savedBookmark') : t('profile.saveBookmark')"
              :loading="bookmarkBusy"
              @click="toggleBookmark"
            />
            <q-btn
              flat
              no-caps
              icon="refresh"
              :label="t('profile.refreshInteractions')"
              :loading="interactionsBusy"
              @click="loadInteractions"
            />
          </div>
        </div>

        <div v-if="interactionsError" class="notice warning q-mt-sm" style="align-items: flex-start;">
          <q-icon name="cloud_off" />
          <div>
            <div>{{ t('profile.interactionsUnavailable') }}</div>
            <div class="text-caption q-mt-xs">{{ interactionsError }}</div>
          </div>
        </div>

        <div v-if="interactionsBusy && !interactions" class="settings-row q-mt-sm">
          <q-spinner-dots color="primary" />
          <span>{{ t('common.loading') }}</span>
        </div>

        <template v-if="interactions">
          <div class="q-mt-md" style="display: flex; align-items: center; gap: 12px; flex-wrap: wrap;">
            <q-btn
              flat
              no-caps
              :icon="interactions.liked ? 'favorite' : 'favorite_border'"
              :color="interactions.liked ? 'negative' : 'primary'"
              :label="`${interactions.likes} ${t('profile.likes')}`"
              :loading="likeBusy"
              @click="toggleLike"
            />
          </div>

          <div class="q-mt-lg">
            <div class="text-subtitle2 q-mb-sm">{{ t('profile.comments') }}</div>
            <div v-if="interactions.comments.length === 0" class="notice info">
              <q-icon name="chat_bubble_outline" />
              <span>{{ t('profile.noComments') }}</span>
            </div>
            <div v-else class="q-gutter-sm" style="display: grid; gap: 8px;">
              <q-card v-for="comment in interactions.comments" :key="comment.id" flat class="q-pa-sm">
                <div class="text-caption text-grey-7">
                  <strong>{{ comment.authorName || comment.userId }}</strong>
                  <q-badge v-if="comment.mine" class="q-ml-sm" color="primary">{{ t('profile.you') }}</q-badge>
                  <span class="q-ml-sm">{{ comment.createdAt }}</span>
                </div>
                <div class="text-body2 q-mt-xs" style="white-space: pre-wrap;">{{ comment.content }}</div>
              </q-card>
            </div>
          </div>

          <div class="q-mt-md" style="display: flex; gap: 12px; align-items: flex-start; flex-wrap: wrap;">
            <q-input
              v-model="commentText"
              outlined
              dense
              type="textarea"
              autogrow
              maxlength="1000"
              :placeholder="t('profile.commentPlaceholder')"
              style="flex: 1; min-width: 240px;"
              :disable="commentBusy"
              @keydown.ctrl.enter.prevent="submitComment"
            />
            <q-btn
              color="primary"
              text-color="dark"
              no-caps
              icon="send"
              :label="t('profile.addComment')"
              :loading="commentBusy"
              :disable="!commentText.trim()"
              @click="submitComment"
            />
          </div>
        </template>
      </section>
    </template>
  </div>
</template>
