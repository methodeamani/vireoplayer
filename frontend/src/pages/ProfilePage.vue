<script setup lang="ts">
import { onMounted, onUnmounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { Notify, Dialog } from 'quasar'
import { useSettingsStore } from '@/stores/settings'
import { useTabsStore } from '@/stores/tabs'
import { userProfileService, type UserPageInput } from '@/services/userProfile'
import { identityService } from '@/services/identity'
import { followingService } from '@/services/following'
import { peerService } from '@/services/peers'
import type {
  FollowingUser,
  IdentityLink,
  PageBookmark,
  PageVisibility,
  PeerInfo,
  PeerNetworkStatus,
  SharedPage,
  UserPage
} from '@/types'
import { useRoute, useRouter } from 'vue-router'

const store = useSettingsStore()
const appTabs = useTabsStore()
const { t } = useI18n()
const route = useRoute()
const router = useRouter()

const identityLoading = ref(false)
const identityLink = ref<IdentityLink | null>(null)
const identityQrCode = ref('')
const showIdentityImport = ref(false)
const identityImportUri = ref('')
const identityImportBusy = ref(false)
const identity = ref<{
  id: string
  publicKey: string
  qrCodeBase64: string
  isVerified: boolean
  recommendedFriends: string[]
  friendsCount: number
} | null>(null)

const userPages = ref<UserPage[]>([])
const savedPages = ref<PageBookmark[]>([])
const remotePages = ref<SharedPage[]>([])
const showImportDialog = ref(false)
const importUri = ref('')
const importBusy = ref(false)
const pagesLoading = ref(false)
const showPageEditor = ref(false)
const editingPage = ref<{
  id?: string
  title: string
  bio: string
  avatarUrl: string
  supportUrl: string
  linksText: string
  showFavorites: boolean
  showPlaylists: boolean
  showFollowing: boolean
  visibility: PageVisibility
} | null>(null)

const following = ref<FollowingUser[]>([])
const followingLoading = ref(false)
const newFollowingId = ref('')
const newFollowingName = ref('')
const newFollowingKey = ref('')

const peers = ref<PeerInfo[]>([])
const peerStatus = ref<PeerNetworkStatus | null>(null)
const peersLoading = ref(false)
const peerFollowBusy = ref<string | null>(null)
let peerTimer: ReturnType<typeof setInterval> | null = null

const tabs = [
  { name: 'following', label: t('profile.following'), icon: 'group' },
  { name: 'profile', label: t('settings.profile'), icon: 'person' },
  { name: 'identity', label: t('settings.identity'), icon: 'fingerprint' },
  { name: 'pages', label: t('profile.myPages'), icon: 'description' }
] as const

const activeTab = ref<'profile' | 'identity' | 'following' | 'pages'>('profile')

onMounted(async () => {
  if (!store.loaded) await store.load()
  await loadIdentity()
  await loadFollowing()
  await loadUserPages()
  await loadSavedPages()
  await loadRemotePages()
  await loadPeers()
  handleIdentityQuery()
  peerTimer = setInterval(() => {
    void loadPeers()
  }, 10000)
})

watch(
  () => route.query.identityLink,
  () => handleIdentityQuery()
)

onUnmounted(() => {
  if (peerTimer) clearInterval(peerTimer)
})

async function loadIdentity(): Promise<void> {
  identityLoading.value = true
  try {
    identity.value = await identityService.getIdentity()
    identityLink.value = await identityService.getLink()
    identityQrCode.value = await userProfileService.qrCode(identityLink.value.uri)
  } catch (err) {
    console.error('Failed to load identity:', err)
  } finally {
    identityLoading.value = false
  }
}

function handleIdentityQuery(): void {
  const value = route.query.identityLink
  const uri = Array.isArray(value) ? value[0] : value
  if (typeof uri !== 'string' || !uri.startsWith('vireo://identity/')) return
  activeTab.value = 'following'
  identityImportUri.value = uri
  showIdentityImport.value = true
}

async function copyIdentityLink(): Promise<void> {
  if (!identityLink.value) return
  try {
    await navigator.clipboard.writeText(identityLink.value.uri)
    Notify.create({ message: t('settings.identityLinkCopied'), color: 'positive' })
  } catch (err) {
    Notify.create({ message: `${t('common.cancel')} ${err}`, color: 'negative' })
  }
}

function clearIdentityQuery(): void {
  if (!route.query.identityLink) return
  const query = { ...route.query }
  delete query.identityLink
  void router.replace({ name: 'profile', query })
}

function closeIdentityImport(): void {
  showIdentityImport.value = false
  clearIdentityQuery()
}

async function importIdentity(): Promise<void> {
  const uri = identityImportUri.value.trim()
  if (!uri || identityImportBusy.value) return
  identityImportBusy.value = true
  try {
    const link = await identityService.parseLink(uri)
    if (link.userId === store.settings.userId) {
      Notify.create({ message: t('profile.identitySelf'), color: 'warning' })
      return
    }
    await followingService.add(link.userId, link.displayName, link.publicKey)
    identityImportUri.value = ''
    closeIdentityImport()
    Notify.create({ message: t('profile.identityImported'), color: 'positive' })
    await loadFollowing()
  } catch (err) {
    Notify.create({ message: String(err), color: 'negative' })
  } finally {
    identityImportBusy.value = false
  }
}

async function loadUserPages(): Promise<void> {
  pagesLoading.value = true
  try {
    userPages.value = await userProfileService.listPages()
  } catch (err) {
    console.error('Failed to load pages:', err)
  } finally {
    pagesLoading.value = false
  }
}

async function loadSavedPages(): Promise<void> {
  try {
    savedPages.value = await userProfileService.listBookmarks()
  } catch (err) {
    console.error('Failed to load saved pages:', err)
  }
}

async function loadRemotePages(): Promise<void> {
  try {
    remotePages.value = await userProfileService.listCachedPages()
  } catch (err) {
    console.error('Failed to load remote pages:', err)
  }
}

async function loadFollowing(): Promise<void> {
  followingLoading.value = true
  try {
    following.value = await followingService.list()
  } catch (err) {
    console.error('Failed to load following:', err)
  } finally {
    followingLoading.value = false
  }
}

async function copyIdentityKey(): Promise<void> {
  if (!identity.value) return
  try {
    await navigator.clipboard.writeText(identity.value.publicKey)
    Notify.create({ message: t('settings.publicKeyCopied'), color: 'positive' })
  } catch (err) {
    Notify.create({ message: `${t('common.cancel')} ${err}`, color: 'negative' })
  }
}

async function loadPeers(): Promise<void> {
  peersLoading.value = true
  try {
    const [discovered, status] = await Promise.all([
      peerService.list(),
      peerService.status()
    ])
    peers.value = discovered
    peerStatus.value = status
  } catch (err) {
    console.error('Failed to load peers:', err)
  } finally {
    peersLoading.value = false
  }
}

function isFollowingPeer(peerId: string): boolean {
  return following.value.some((user) => user.userId === peerId)
}

async function followPeer(peer: PeerInfo): Promise<void> {
  peerFollowBusy.value = peer.peerId
  try {
    await followingService.add(peer.peerId, peer.displayName, peer.publicKey)
    Notify.create({ message: t('profile.followingAdded'), color: 'positive' })
    await loadFollowing()
  } catch (err) {
    Notify.create({ message: `${t('common.cancel')} ${err}`, color: 'negative' })
  } finally {
    peerFollowBusy.value = null
  }
}

async function addFollowing(): Promise<void> {
  const userId = newFollowingId.value.trim()
  if (!userId) return
  try {
    await followingService.add(userId, newFollowingName.value, newFollowingKey.value)
    newFollowingId.value = ''
    newFollowingName.value = ''
    newFollowingKey.value = ''
    Notify.create({ message: t('profile.followingAdded'), color: 'positive' })
    await loadFollowing()
  } catch (err) {
    Notify.create({ message: `${t('common.cancel')} ${err}`, color: 'negative' })
  }
}

async function unfollow(userId: string): Promise<void> {
  try {
    await followingService.remove(userId)
    Notify.create({ message: t('profile.followingRemoved'), color: 'positive' })
    await loadFollowing()
  } catch (err) {
    Notify.create({ message: `${t('common.cancel')} ${err}`, color: 'negative' })
  }
}

async function saveProfile(): Promise<void> {
  try {
    await store.save()
    Notify.create({ message: t('settings.saved'), color: 'positive' })
  } catch (err) {
    Notify.create({ message: `${t('common.cancel')} ${err}`, color: 'negative' })
  }
}

async function regenerateIdentity(): Promise<void> {
  await Dialog.create({
    title: t('settings.regenerateIdentity'),
    message: t('profile.regenerateConfirm'),
    cancel: { color: 'grey' },
    ok: { color: 'negative', label: t('common.confirm') },
    persistent: true
  }).onOk(async () => {
    try {
      await identityService.regenerate()
      Notify.create({ message: t('profile.identityRegenerated'), color: 'positive' })
      await loadIdentity()
    } catch (err) {
      Notify.create({ message: `${t('common.cancel')} ${err}`, color: 'negative' })
    }
  })
}

function openPageEditor(page?: UserPage): void {
  if (page) {
    editingPage.value = {
      id: page.id,
      title: page.title,
      bio: page.bio,
      avatarUrl: page.avatarUrl,
      supportUrl: page.supportUrl,
      linksText: page.links.join('\n'),
      showFavorites: page.showFavorites,
      showPlaylists: page.showPlaylists,
      showFollowing: page.showFollowing,
      visibility: page.visibility
    }
  } else {
    editingPage.value = {
      title: '',
      bio: '',
      avatarUrl: '',
      supportUrl: '',
      linksText: '',
      showFavorites: true,
      showPlaylists: true,
      showFollowing: true,
      visibility: 'private'
    }
  }
  showPageEditor.value = true
}

function visibilityLabel(page: UserPage): string {
  if (page.visibility === 'public') return t('profile.visibilityPublic')
  if (page.visibility === 'friends') return t('profile.visibilityFriends')
  return t('profile.visibilityPrivate')
}

async function savePage(): Promise<void> {
  if (!editingPage.value) return
  const title = editingPage.value.title.trim()
  if (!title) {
    Notify.create({ message: t('profile.pageTitleRequired'), color: 'negative' })
    return
  }
  const input: UserPageInput = {
    title,
    bio: editingPage.value.bio.trim(),
    avatarUrl: editingPage.value.avatarUrl.trim(),
    supportUrl: editingPage.value.supportUrl.trim(),
    links: editingPage.value.linksText
      .split('\n')
      .map((link) => link.trim())
      .filter((link) => link.length > 0),
    showFavorites: editingPage.value.showFavorites,
    showPlaylists: editingPage.value.showPlaylists,
    showFollowing: editingPage.value.showFollowing,
    visibility: editingPage.value.visibility
  }
  try {
    if (editingPage.value.id) {
      await userProfileService.updatePage(editingPage.value.id, input)
      Notify.create({ message: t('profile.pageUpdated'), color: 'positive' })
    } else {
      await userProfileService.createPage(input)
      Notify.create({ message: t('profile.pageCreated'), color: 'positive' })
    }
    showPageEditor.value = false
    editingPage.value = null
    await loadUserPages()
  } catch (err) {
    Notify.create({ message: `${t('common.cancel')} ${err}`, color: 'negative' })
  }
}

async function deletePage(pageId: string): Promise<void> {
  await Dialog.create({
    title: t('profile.deletePage'),
    message: t('profile.deleteConfirm'),
    cancel: { color: 'grey' },
    ok: { color: 'negative', label: t('common.confirm') },
    persistent: true
  }).onOk(async () => {
    try {
      await userProfileService.deletePage(pageId)
      Notify.create({ message: t('profile.pageDeleted'), color: 'positive' })
      await loadUserPages()
    } catch (err) {
      Notify.create({ message: `${t('common.cancel')} ${err}`, color: 'negative' })
    }
  })
}

function openPageTab(pageId: string, title: string): void {
  const target = router.resolve({ name: 'userPageView', params: { id: pageId } })
  appTabs.sync({
    key: `page:${pageId}`,
    path: target.fullPath,
    title: title || t('tabs.remotePage'),
    icon: 'description',
    closable: true
  })
  void router.push(target)
}

function viewPage(page: UserPage): void {
  openPageTab(page.id, page.title)
}

function openSavedPage(saved: PageBookmark): void {
  const remote = remotePages.value.find((page) => page.pageId === saved.pageId)
  if (remote) {
    openRemotePageTab(remote)
  } else {
    openPageTab(saved.pageId, saved.title)
  }
}

async function copyPageLink(page: UserPage): Promise<void> {
  try {
    const link = await userProfileService.createShareLink(page.id)
    await navigator.clipboard.writeText(link.referenceUri)
    Notify.create({ message: t('profile.linkCopied'), color: 'positive' })
  } catch (err) {
    Notify.create({ message: String(err), color: 'negative' })
  }
}

function openRemotePageTab(page: SharedPage): void {
  const target = router.resolve({
    name: 'sharedPageView',
    params: { owner: page.ownerId, page: page.pageId },
    query: { title: page.title }
  })
  appTabs.sync({
    key: `shared:${page.ownerId}:${page.pageId}`,
    path: target.fullPath,
    title: page.title || t('tabs.remotePage'),
    icon: 'public',
    closable: true
  })
  void router.push(target)
}

async function importShareLink(): Promise<void> {
  const uri = importUri.value.trim()
  if (!uri || importBusy.value) return
  importBusy.value = true
  try {
    const page = await userProfileService.cacheShareLink(uri)
    importUri.value = ''
    showImportDialog.value = false
    await loadRemotePages()
    openRemotePageTab(page)
    Notify.create({ message: t('profile.shareImported'), color: 'positive' })
  } catch (err) {
    Notify.create({ message: String(err), color: 'negative' })
  } finally {
    importBusy.value = false
  }
}

</script>

<template>
  <div class="page">
    <div class="page-head">
      <div>
        <h2>{{ t('profile.title') }}</h2>
        <p>{{ t('profile.subtitle') }}</p>
      </div>
      <div class="page-actions">
        <q-btn
          flat
          no-caps
          :label="t('settings.reset')"
          @click="store.reset()"
        />
        <q-btn
          unelevated
          no-caps
          icon="save"
          :label="t('settings.save')"
          color="primary"
          text-color="dark"
          :loading="store.saving"
          @click="saveProfile"
        />
      </div>
    </div>

    <q-tabs
      v-model="activeTab"
      dense
      class="bg-grey-1 text-primary q-mb-md"
      indicator-color="primary"
    >
      <q-tab v-for="tab in tabs" :key="tab.name" :name="tab.name">
        <q-icon :name="tab.icon" />
        {{ tab.label }}
      </q-tab>
    </q-tabs>

    <!-- Profil tab -->
    <div v-if="activeTab === 'profile'" class="settings-grid">
      <section class="panel settings-section">
        <h3><q-icon name="person" /> {{ t('settings.profile') }}</h3>
        <div class="settings-row">
          <div class="label">
            <strong>{{ t('settings.profileName') }}</strong>
            <span>{{ t('settings.profileHint') }}</span>
          </div>
          <q-input
            v-model="store.settings.profileName"
            outlined
            dense
            style="min-width: 300px"
          />
        </div>
        <div class="settings-row">
          <div class="label">
            <strong>{{ t('settings.userId') }}</strong>
          </div>
          <div class="label">
            <code style="font-size: 0.85rem;">{{ store.settings.userId || t('common.empty') }}</code>
          </div>
        </div>
      </section>
    </div>

    <!-- Identité tab -->
    <div v-if="activeTab === 'identity'" class="settings-grid">
      <section class="panel settings-section">
        <h3><q-icon name="fingerprint" /> {{ t('settings.identity') }}</h3>
        <div class="notice info">
          <q-icon name="security" />
          <span>{{ t('profile.identityDesc') }}</span>
        </div>
        <div class="settings-row" v-if="identityLoading">
          <q-spinner-dots color="primary" />
          <span>{{ t('common.loading') }}</span>
        </div>
        <div v-else-if="identity" class="q-gutter-md" style="display: flex; flex-wrap: wrap; gap: 16px; align-items: center;">
          <q-card flat style="width: 220px; text-align: center;">
            <q-card-section>
              <img :src="identityQrCode || identity.qrCodeBase64" alt="QR Code" style="width: 200px; height: 200px; border: 1px solid var(--q-border);" />
              <div class="q-mt-sm text-caption text-grey-7">{{ t('settings.qrCode') }}</div>
            </q-card-section>
          </q-card>
          <div style="flex: 1; min-width: 280px;">
            <div class="settings-row">
              <div class="label"><strong>{{ t('settings.identity') }}</strong></div>
              <div class="label"><code style="font-size: 0.8rem;">{{ identity.id }}</code></div>
            </div>
            <div class="settings-row">
              <div class="label"><strong>{{ t('settings.publicKey') }}</strong></div>
              <div class="label" style="word-break: break-all; display: flex; align-items: center; gap: 8px;">
                <code style="font-size: 0.75rem;">{{ identity.publicKey }}</code>
                <q-btn flat dense round icon="content_copy" :aria-label="t('settings.copyPublicKey')" @click="copyIdentityKey">
                  <q-tooltip>{{ t('settings.copyPublicKey') }}</q-tooltip>
                </q-btn>
              </div>
            </div>
            <div v-if="identityLink" class="settings-row">
              <div class="label"><strong>{{ t('settings.identityLink') }}</strong></div>
              <div class="label" style="word-break: break-all; display: flex; align-items: center; gap: 8px;">
                <code style="font-size: 0.72rem;">{{ identityLink.uri }}</code>
                <q-btn flat dense round icon="content_copy" :aria-label="t('settings.copyIdentityLink')" @click="copyIdentityLink">
                  <q-tooltip>{{ t('settings.copyIdentityLink') }}</q-tooltip>
                </q-btn>
              </div>
            </div>
            <div class="settings-row">
              <div class="label"><strong>{{ t('settings.friends') }}</strong></div>
              <div class="label">{{ identity.friendsCount }} / 3</div>
            </div>
            <div class="settings-row">
              <div class="label"><strong>{{ t('settings.verified') }}</strong></div>
              <div class="label">
                <q-badge :color="identity.isVerified ? 'positive' : 'warning'" :label="identity.isVerified ? t('settings.verified') : t('settings.unverified')" />
              </div>
            </div>
            <div class="q-mt-md">
              <q-btn
                color="primary"
                :label="t('settings.regenerateIdentity')"
                @click="regenerateIdentity"
              />
            </div>
          </div>
        </div>
        <div v-else class="notice warning">
          <q-icon name="warning" />
          <span>{{ t('profile.noIdentity') }}</span>
        </div>
      </section>
    </div>

    <!-- Abonnements tab -->
    <div v-if="activeTab === 'following'" class="settings-grid">
      <section class="panel settings-section">
        <div style="display: flex; justify-content: space-between; align-items: center; gap: 12px; flex-wrap: wrap;">
          <h3><q-icon name="group" /> {{ t('profile.following') }}</h3>
          <q-btn
            flat
            no-caps
            icon="qr_code_scanner"
            :label="t('profile.importIdentity')"
            @click="showIdentityImport = true"
          />
        </div>
        <p class="text-grey-7">{{ t('profile.followingHint') }}</p>
        <div class="q-gutter-md q-mb-md" style="display: flex; flex-wrap: wrap; gap: 12px; align-items: flex-end;">
          <q-input
            v-model="newFollowingId"
            outlined
            dense
            :label="t('profile.followingId')"
            style="min-width: 260px;"
          />
          <q-input
            v-model="newFollowingName"
            outlined
            dense
            :label="t('profile.followingName')"
            style="min-width: 220px;"
          />
          <q-input
            v-model="newFollowingKey"
            outlined
            dense
            :label="t('profile.followingKey')"
            style="min-width: 320px;"
          />
          <q-btn
            color="primary"
            no-caps
            icon="person_add"
            :label="t('profile.follow')"
            :disable="!newFollowingId.trim()"
            @click="addFollowing"
          />
        </div>
        <div v-if="followingLoading" class="settings-row">
          <q-spinner-dots color="primary" />
          <span>{{ t('common.loading') }}</span>
        </div>
        <div v-else-if="following.length === 0" class="notice info">
          <q-icon name="group" />
          <span>{{ t('profile.noFollowing') }}</span>
        </div>
        <div v-else class="q-gutter-md" style="display: grid; gap: 12px;">
          <q-card v-for="user in following" :key="user.userId" flat class="q-pa-md">
            <div style="display: flex; align-items: center; gap: 12px;">
              <q-icon name="account_circle" size="32px" color="primary" />
              <div style="flex: 1; min-width: 0;">
                <div class="text-subtitle1">{{ user.displayName || user.userId }}</div>
                <div class="text-caption text-grey-7"><code>{{ user.userId }}</code></div>
                <div v-if="user.publicKey" class="text-caption text-grey-6" style="word-break: break-all;">
                  {{ user.publicKey }}
                </div>
              </div>
              <q-btn
                flat
                dense
                round
                icon="person_remove"
                color="negative"
                :aria-label="t('profile.unfollow')"
                @click="unfollow(user.userId)"
              >
                <q-tooltip>{{ t('profile.unfollow') }}</q-tooltip>
              </q-btn>
            </div>
          </q-card>
        </div>
      </section>

      <section class="panel settings-section q-mt-md">
        <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 16px;">
          <h3><q-icon name="lan" /> {{ t('profile.nearbyPeers') }}</h3>
          <q-btn
            flat
            no-caps
            icon="refresh"
            :label="t('profile.refreshPeers')"
            :loading="peersLoading"
            @click="loadPeers"
          />
        </div>
        <p class="text-grey-7">{{ t('profile.nearbyPeersHint') }}</p>
        <div v-if="peerStatus" class="text-caption text-grey-6 q-mb-md">
          {{ peerStatus.running ? t('profile.peerNetworkActive') : t('profile.peerNetworkInactive') }}
          <span v-if="peerStatus.port"> · port {{ peerStatus.port }}</span>
        </div>
        <div v-if="peersLoading && peers.length === 0" class="settings-row">
          <q-spinner-dots color="primary" />
          <span>{{ t('common.loading') }}</span>
        </div>
        <div v-else-if="peers.length === 0" class="notice info">
          <q-icon name="lan" />
          <span>{{ t('profile.noNearbyPeers') }}</span>
        </div>
        <div v-else class="q-gutter-md" style="display: grid; gap: 12px;">
          <q-card v-for="peer in peers" :key="peer.peerId" flat class="q-pa-md">
            <div style="display: flex; align-items: center; gap: 12px;">
              <q-icon name="devices" size="32px" color="positive" />
              <div style="flex: 1; min-width: 0;">
                <div class="text-subtitle1">{{ peer.displayName || peer.peerId }}</div>
                <div class="text-caption text-grey-7">
                  <code>{{ peer.address }}:{{ peer.port }}</code>
                  <span class="q-ml-sm">{{ t('profile.peerLan') }}</span>
                </div>
                <div class="text-caption text-grey-6" style="word-break: break-all;">
                  {{ peer.peerId }}
                </div>
              </div>
              <div style="display: flex; align-items: center; gap: 8px;">
                <q-badge color="positive">{{ t('profile.peerOnline') }}</q-badge>
                <q-badge v-if="isFollowingPeer(peer.peerId)" color="primary">
                  {{ t('profile.following') }}
                </q-badge>
                <q-btn
                  v-else
                  flat
                  dense
                  round
                  icon="person_add"
                  :loading="peerFollowBusy === peer.peerId"
                  :aria-label="t('profile.follow')"
                  @click="followPeer(peer)"
                >
                  <q-tooltip>{{ t('profile.follow') }}</q-tooltip>
                </q-btn>
              </div>
            </div>
          </q-card>
        </div>
      </section>
    </div>

    <!-- Mes pages tab -->
    <div v-if="activeTab === 'pages'" class="settings-grid">
      <section class="panel settings-section">
        <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 16px;">
          <h3><q-icon name="description" /> {{ t('profile.myPages') }}</h3>
          <q-btn color="primary" :label="t('profile.createPage')" @click="openPageEditor()" />
        </div>

        <div v-if="pagesLoading" class="text-center q-py-xl">
          <q-spinner-dots color="primary" />
        </div>

        <div v-else-if="userPages.length === 0" class="notice info text-center">
          <q-icon name="description" size="xl" />
          <p class="q-mt-sm">{{ t('profile.noPages') }}</p>
          <q-btn color="primary" :label="t('profile.createPage')" @click="openPageEditor()" class="q-mt-md" />
        </div>

        <div v-else class="q-gutter-md" style="display: grid; grid-template-columns: repeat(auto-fill, minmax(320px, 1fr)); gap: 16px;">
          <q-card flat class="q-pa-md" v-for="page in userPages" :key="page.id" style="min-height: 200px;">
            <div class="row items-start">
              <div class="col-9">
                <div class="text-h6 q-mb-xs">{{ page.title }}</div>
                <div class="text-caption text-grey-7">
                  {{ t('profile.visitCount') }}: {{ page.visitCount }} · {{ visibilityLabel(page) }}
                </div>
              </div>
              <div class="col-3 q-pr-none">
                <q-btn flat dense round icon="visibility" @click="viewPage(page)" aria-label="Voir" />
                <q-btn flat dense round icon="edit" @click="openPageEditor(page)" aria-label="Modifier" />
                <q-btn flat dense round icon="content_copy" @click="copyPageLink(page)" aria-label="Copier le lien" />
                <q-btn flat dense round icon="delete" color="negative" @click="deletePage(page.id)" aria-label="Supprimer" />
              </div>
            </div>
            <div v-if="page.bio" class="q-mt-md text-body2">{{ page.bio }}</div>
            <div v-else class="q-mt-md text-caption text-grey-6">{{ t('profile.noBio') }}</div>
            <div v-if="page.links.length" class="q-mt-sm text-caption text-grey-7">
              {{ page.links.length }} {{ t('profile.linksCount') }}
            </div>
          </q-card>
        </div>
      </section>

      <section class="panel settings-section q-mt-md">
        <h3><q-icon name="bookmark" /> {{ t('profile.savedPages') }}</h3>
        <div v-if="savedPages.length === 0" class="notice info">
          <q-icon name="bookmark_border" />
          <span>{{ t('profile.noSavedPages') }}</span>
        </div>
        <div v-else class="q-gutter-md" style="display: grid; gap: 12px;">
          <q-card v-for="saved in savedPages" :key="saved.pageId" flat class="q-pa-md">
            <div class="row items-center">
              <div class="col">
                <div class="text-subtitle1">{{ saved.title || saved.pageId }}</div>
                <div class="text-caption text-grey-7">{{ saved.savedAt }}</div>
              </div>
              <q-btn
                flat
                dense
                round
                icon="visibility"
                :aria-label="t('profile.openPage')"
                @click="openSavedPage(saved)"
              />
            </div>
          </q-card>
        </div>
      </section>

      <section class="panel settings-section q-mt-md">
        <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 16px;">
          <h3><q-icon name="public" /> {{ t('profile.sharedPages') }}</h3>
          <q-btn flat no-caps icon="add_link" :label="t('profile.importLink')" @click="showImportDialog = true" />
        </div>
        <div v-if="remotePages.length === 0" class="notice info">
          <q-icon name="public_off" />
          <span>{{ t('profile.noSharedPages') }}</span>
        </div>
        <div v-else class="q-gutter-md" style="display: grid; gap: 12px;">
          <q-card v-for="remote in remotePages" :key="`${remote.ownerId}:${remote.pageId}`" flat class="q-pa-md">
            <div class="row items-center">
              <q-avatar v-if="remote.avatarUrl" size="42px" class="q-mr-md">
                <img :src="remote.avatarUrl" :alt="remote.title" />
              </q-avatar>
              <q-avatar v-else size="42px" color="primary" text-color="dark" icon="person" class="q-mr-md" />
              <div class="col">
                <div class="text-subtitle1">{{ remote.title }}</div>
                <div class="text-caption text-grey-7">{{ remote.ownerName || remote.ownerId }}</div>
              </div>
              <q-btn
                flat
                dense
                round
                icon="visibility"
                :aria-label="t('profile.openPage')"
                @click="openRemotePageTab(remote)"
              />
            </div>
          </q-card>
        </div>
      </section>
    </div>

    <!-- Modal éditeur de page -->
    <q-dialog v-model="showPageEditor" persistent style="max-width: 800px;">
      <q-card v-if="editingPage" style="width: 100%; max-height: 90vh;">
        <q-card-section class="row items-center q-pb-none">
          <div class="col">
            <div class="text-h6">{{ editingPage?.id ? t('profile.editPage') : t('profile.createPage') }}</div>
          </div>
          <q-btn flat dense round icon="close" @click="showPageEditor = false" />
        </q-card-section>

        <q-card-section class="q-pt-none">
          <div class="q-gutter-md" style="display: flex; flex-direction: column; gap: 16px;">
            <q-input
              v-model="editingPage.title"
              :label="t('profile.pageTitle')"
              maxlength="120"
              counter
              outlined
              dense
            />
            <q-input
              v-model="editingPage.avatarUrl"
              :label="t('profile.avatarUrl')"
              :hint="t('profile.avatarUrlHint')"
              outlined
              dense
            />
            <q-input
              v-model="editingPage.supportUrl"
              :label="t('profile.supportUrl')"
              :hint="t('profile.supportUrlHint')"
              outlined
              dense
            />
            <q-input
              v-model="editingPage.bio"
              :label="t('profile.bio')"
              :hint="t('profile.bioHint')"
              type="textarea"
              autogrow
              maxlength="280"
              counter
              outlined
            />
            <q-input
              v-model="editingPage.linksText"
              :label="t('profile.links')"
              :hint="t('profile.linksHint')"
              type="textarea"
              autogrow
              outlined
            />
            <q-select
              v-model="editingPage.visibility"
              :label="t('profile.pageVisibility')"
              :options="[
                { label: t('profile.visibilityPublic'), value: 'public' },
                { label: t('profile.visibilityFriends'), value: 'friends' },
                { label: t('profile.visibilityPrivate'), value: 'private' }
              ]"
              emit-value
              map-options
              outlined
              dense
            />
            <div>
              <div class="text-subtitle2 q-mb-sm">{{ t('profile.pageBlocks') }}</div>
              <q-toggle v-model="editingPage.showFavorites" :label="t('profile.showFavorites')" />
              <q-toggle v-model="editingPage.showPlaylists" :label="t('profile.showPlaylists')" />
              <q-toggle v-model="editingPage.showFollowing" :label="t('profile.showFollowing')" />
            </div>
          </div>
        </q-card-section>

        <q-card-actions align="right">
          <q-btn flat :label="t('profile.cancelEdit')" @click="showPageEditor = false" />
          <q-btn color="primary" :label="t('profile.savePage')" @click="savePage" :loading="store.saving" />
        </q-card-actions>
      </q-card>
    </q-dialog>

    <q-dialog v-model="showImportDialog" persistent style="max-width: 620px;">
      <q-card style="width: 100%;">
        <q-card-section class="row items-center q-pb-none">
          <div class="text-h6">{{ t('profile.importLink') }}</div>
          <q-space />
          <q-btn flat dense round icon="close" @click="showImportDialog = false" />
        </q-card-section>
        <q-card-section>
          <p class="text-caption text-grey-7">{{ t('profile.importLinkHint') }}</p>
          <q-input
            v-model="importUri"
            outlined
            dense
            type="textarea"
            autogrow
            :placeholder="t('profile.importLinkPlaceholder')"
            :disable="importBusy"
            @keydown.ctrl.enter.prevent="importShareLink"
          />
        </q-card-section>
        <q-card-actions align="right">
          <q-btn flat :label="t('common.cancel')" :disable="importBusy" @click="showImportDialog = false" />
          <q-btn
            color="primary"
            text-color="dark"
            icon="download"
            :label="t('profile.importLinkAction')"
            :loading="importBusy"
            :disable="!importUri.trim()"
            @click="importShareLink"
          />
        </q-card-actions>
      </q-card>
    </q-dialog>

    <q-dialog v-model="showIdentityImport" persistent style="max-width: 620px;">
      <q-card style="width: 100%;">
        <q-card-section class="row items-center q-pb-none">
          <div class="text-h6">{{ t('profile.importIdentity') }}</div>
          <q-space />
          <q-btn flat dense round icon="close" @click="closeIdentityImport" />
        </q-card-section>
        <q-card-section>
          <p class="text-caption text-grey-7">{{ t('profile.importIdentityHint') }}</p>
          <q-input
            v-model="identityImportUri"
            outlined
            dense
            type="textarea"
            autogrow
            :placeholder="t('profile.importIdentityPlaceholder')"
            :disable="identityImportBusy"
            @keydown.ctrl.enter.prevent="importIdentity"
          />
        </q-card-section>
        <q-card-actions align="right">
          <q-btn flat :label="t('common.cancel')" :disable="identityImportBusy" @click="closeIdentityImport" />
          <q-btn
            color="primary"
            text-color="dark"
            icon="person_add"
            :label="t('profile.importIdentityAction')"
            :loading="identityImportBusy"
            :disable="!identityImportUri.trim()"
            @click="importIdentity"
          />
        </q-card-actions>
      </q-card>
    </q-dialog>
  </div>
</template>
