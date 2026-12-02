<script setup lang="ts">
import { onMounted, ref, computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { Notify } from 'quasar'
import { useSettingsStore } from '@/stores/settings'
import { useEqualizer } from '@/composables/useEqualizer'
import {
  downloadBackup,
  uploadBackup,
  shareBackupStart,
  shareBackupStop,
  pullRemoteBackup,
  type BackupShareStatus
} from '@/services/backup'
import { peerService } from '@/services/peers'
import {
  cloudConfigure,
  cloudGetConfig,
  cloudTestConnection,
  cloudUploadBackup,
  cloudDownloadBackup,
  cloudListBackups,
  cloudClear,
  type CloudDestination,
  type CloudBackupInfo
} from '@/services/cloud'
import {
  aiProvidersList,
  aiProviderUpsert,
  aiProviderDelete,
  aiProviderTest,
  type AiProvider,
  type AiProviderInput,
  type AiCapability
} from '@/services/ai'
import type { EqualizerPreset, PeerInfo } from '@/types'

const store = useSettingsStore()
const appSettings = store.settings
const { t } = useI18n()
const { player, presets, setEnabled, setPreset } = useEqualizer()

const backupPassword = ref('')
const importPassword = ref('')
const importFile = ref<File | null>(null)
const lanPassword = ref('')
const pullPassword = ref('')
const selectedPeer = ref<string | null>(null)
const peers = ref<PeerInfo[]>([])
const exportLoading = ref(false)
const importLoading = ref(false)
const shareLoading = ref(false)
const pullLoading = ref(false)
const shareStatus = ref<BackupShareStatus | null>(null)

const cloudProvider = ref<'webdav' | 's3' | 'local'>('webdav')
const webdavUrl = ref('')
const webdavUser = ref('')
const webdavPass = ref('')
const s3Endpoint = ref('')
const s3Bucket = ref('')
const s3Region = ref('')
const s3AccessKey = ref('')
const s3SecretKey = ref('')
const localPath = ref('')
const cloudPassword = ref('')
const cloudBackups = ref<CloudBackupInfo[]>([])
const cloudConfigured = ref(false)
const cloudLoading = ref(false)

const aiProviders = ref<AiProvider[]>([])
const aiLoading = ref(false)
const editingAiId = ref<string | null>(null)
const showAiForm = ref(false)
const aiProvider = ref('')
const aiKind = ref<'local' | 'cloud'>('local')
const aiCapabilities = ref<AiCapability[]>([])
const aiEndpoint = ref('')
const aiModel = ref('')
const aiApiKey = ref('')
const aiEnabled = ref(true)

const peerOptions = computed(() =>
  peers.value.map((p) => ({ label: p.displayName, value: p.peerId }))
)

const cloudProviderOptions = computed(() => [
  { label: 'WebDAV', value: 'webdav' },
  { label: 'S3', value: 's3' },
  { label: t('cloud.providerLocal'), value: 'local' }
])

const aiKindOptions = computed(() => [
  { label: t('aiProviders.kindLocal'), value: 'local' },
  { label: t('aiProviders.kindCloud'), value: 'cloud' }
])

const aiCapabilityOptions = computed(() => [
  { label: t('aiProviders.capabilityLlm'), value: 'llm' },
  { label: t('aiProviders.capabilityTts'), value: 'textToSpeech' },
  { label: t('aiProviders.capabilityStt'), value: 'speechToText' },
  { label: t('aiProviders.capabilitySeparation'), value: 'sourceSeparation' },
  { label: t('aiProviders.capabilityMusic'), value: 'musicGeneration' },
  { label: t('aiProviders.capabilityVoice'), value: 'voiceConversion' },
  { label: t('aiProviders.capabilityRecommendations'), value: 'recommendations' }
])

onMounted(() => {
  if (!store.loaded) void store.load()
  void refreshPeers()
  void loadCloudConfig()
  void loadAiProviders()
})

async function save(): Promise<void> {
  await store.save()
  Notify.create({ message: t('settings.saved'), color: 'positive' })
}

function reset(): void {
  store.reset()
  Notify.create({ message: t('settings.reset'), color: 'info' })
}

function onTheme(): void {
  store.apply()
}

function onEqualizerEnabled(value: boolean): void {
  void setEnabled(value)
}

function onEqualizerPreset(value: EqualizerPreset | null): void {
  if (value) void setPreset(value)
}

async function handleExport(): Promise<void> {
  if (!backupPassword.value.trim()) {
    Notify.create({ message: t('backup.passwordRequired'), color: 'negative' })
    return
  }
  exportLoading.value = true
  try {
    await downloadBackup(backupPassword.value)
    Notify.create({ message: t('backup.exportSuccess'), color: 'positive' })
    backupPassword.value = ''
  } catch (error) {
    Notify.create({ message: `${t('backup.exportError')}: ${error}`, color: 'negative' })
  } finally {
    exportLoading.value = false
  }
}

function onFileSelected(event: Event): void {
  const target = event.target as HTMLInputElement
  if (target.files && target.files[0]) {
    importFile.value = target.files[0]
  }
}

async function handleImport(): Promise<void> {
  if (!importPassword.value.trim()) {
    Notify.create({ message: t('backup.passwordRequired'), color: 'negative' })
    return
  }
  if (!importFile.value) {
    Notify.create({ message: t('backup.fileRequired'), color: 'negative' })
    return
  }
  importLoading.value = true
  try {
    await uploadBackup(importPassword.value, importFile.value)
    Notify.create({ message: t('backup.importSuccess'), color: 'positive' })
    importPassword.value = ''
    importFile.value = null
    // Recharger les données après import
    await store.load()
  } catch (error) {
    Notify.create({ message: `${t('backup.importError')}: ${error}`, color: 'negative' })
  } finally {
    importLoading.value = false
  }
}

async function refreshPeers(): Promise<void> {
  try {
    peers.value = await peerService.list()
  } catch {
    peers.value = []
  }
}

async function handleShareStart(): Promise<void> {
  if (!lanPassword.value.trim()) {
    Notify.create({ message: t('backup.passwordRequired'), color: 'negative' })
    return
  }
  shareLoading.value = true
  try {
    const size = await shareBackupStart(lanPassword.value)
    shareStatus.value = { active: true, size }
    Notify.create({ message: t('backup.startShare'), color: 'positive' })
    lanPassword.value = ''
  } catch (error) {
    Notify.create({ message: `${t('backup.exportError')}: ${error}`, color: 'negative' })
  } finally {
    shareLoading.value = false
  }
}

async function handleShareStop(): Promise<void> {
  shareLoading.value = true
  try {
    await shareBackupStop()
    shareStatus.value = null
    Notify.create({ message: t('backup.stopShare'), color: 'info' })
  } catch (error) {
    Notify.create({ message: `${t('backup.exportError')}: ${error}`, color: 'negative' })
  } finally {
    shareLoading.value = false
  }
}

async function handlePull(): Promise<void> {
  if (!selectedPeer.value) {
    Notify.create({ message: t('backup.peer'), color: 'negative' })
    return
  }
  if (!pullPassword.value.trim()) {
    Notify.create({ message: t('backup.passwordRequired'), color: 'negative' })
    return
  }
  pullLoading.value = true
  try {
    await pullRemoteBackup(selectedPeer.value, pullPassword.value)
    Notify.create({ message: t('backup.importSuccess'), color: 'positive' })
    pullPassword.value = ''
    selectedPeer.value = null
    await store.load()
  } catch (error) {
    Notify.create({ message: `${t('backup.importError')}: ${error}`, color: 'negative' })
  } finally {
    pullLoading.value = false
  }
}

function buildCloudDestination(): CloudDestination {
  if (cloudProvider.value === 'webdav') {
    return {
      provider: 'webdav',
      url: webdavUrl.value.trim(),
      username: webdavUser.value.trim(),
      password: webdavPass.value
    }
  }
  if (cloudProvider.value === 's3') {
    return {
      provider: 's3',
      endpoint: s3Endpoint.value.trim(),
      bucket: s3Bucket.value.trim(),
      region: s3Region.value.trim(),
      accessKey: s3AccessKey.value.trim(),
      secretKey: s3SecretKey.value
    }
  }
  return { provider: 'local', path: localPath.value.trim() }
}

function cloudFieldsValid(): boolean {
  if (cloudProvider.value === 'webdav') return !!webdavUrl.value.trim()
  if (cloudProvider.value === 's3') {
    return !!(s3Endpoint.value.trim() && s3Bucket.value.trim() && s3AccessKey.value.trim() && s3SecretKey.value.trim())
  }
  return !!localPath.value.trim()
}

async function loadCloudConfig(): Promise<void> {
  try {
    const config = await cloudGetConfig()
    cloudConfigured.value = !!config
    if (config) cloudProvider.value = config.provider
  } catch {
    cloudConfigured.value = false
  }
}

async function handleCloudConfigure(): Promise<void> {
  if (!cloudFieldsValid()) {
    Notify.create({ message: t('cloud.fieldsRequired'), color: 'negative' })
    return
  }
  cloudLoading.value = true
  try {
    await cloudConfigure(buildCloudDestination())
    cloudConfigured.value = true
    Notify.create({ message: t('cloud.configureSuccess'), color: 'positive' })
  } catch (error) {
    Notify.create({ message: `${t('cloud.error')}: ${error}`, color: 'negative' })
  } finally {
    cloudLoading.value = false
  }
}

async function handleCloudTest(): Promise<void> {
  cloudLoading.value = true
  try {
    await cloudTestConnection()
    Notify.create({ message: t('cloud.testSuccess'), color: 'positive' })
  } catch (error) {
    Notify.create({ message: `${t('cloud.error')}: ${error}`, color: 'negative' })
  } finally {
    cloudLoading.value = false
  }
}

async function handleCloudUpload(): Promise<void> {
  if (!cloudPassword.value.trim()) {
    Notify.create({ message: t('backup.passwordRequired'), color: 'negative' })
    return
  }
  cloudLoading.value = true
  try {
    await cloudUploadBackup(cloudPassword.value)
    Notify.create({ message: t('cloud.uploadSuccess'), color: 'positive' })
    cloudPassword.value = ''
  } catch (error) {
    Notify.create({ message: `${t('cloud.error')}: ${error}`, color: 'negative' })
  } finally {
    cloudLoading.value = false
  }
}

async function handleCloudDownload(name?: string): Promise<void> {
  if (!cloudPassword.value.trim()) {
    Notify.create({ message: t('backup.passwordRequired'), color: 'negative' })
    return
  }
  cloudLoading.value = true
  try {
    await cloudDownloadBackup(cloudPassword.value, name)
    Notify.create({ message: t('backup.importSuccess'), color: 'positive' })
    cloudPassword.value = ''
    await store.load()
  } catch (error) {
    Notify.create({ message: `${t('cloud.error')}: ${error}`, color: 'negative' })
  } finally {
    cloudLoading.value = false
  }
}

async function handleCloudList(): Promise<void> {
  cloudLoading.value = true
  try {
    cloudBackups.value = await cloudListBackups()
  } catch (error) {
    Notify.create({ message: `${t('cloud.error')}: ${error}`, color: 'negative' })
  } finally {
    cloudLoading.value = false
  }
}

async function handleCloudClear(): Promise<void> {
  cloudLoading.value = true
  try {
    await cloudClear()
    cloudConfigured.value = false
    cloudBackups.value = []
    Notify.create({ message: t('cloud.cleared'), color: 'info' })
  } catch (error) {
    Notify.create({ message: `${t('cloud.error')}: ${error}`, color: 'negative' })
  } finally {
    cloudLoading.value = false
  }
}

async function loadAiProviders(): Promise<void> {
  try {
    aiProviders.value = await aiProvidersList()
  } catch (error) {
    Notify.create({ message: `${t('aiProviders.error')}: ${error}`, color: 'negative' })
  }
}

function resetAiForm(): void {
  editingAiId.value = null
  showAiForm.value = false
  aiProvider.value = ''
  aiKind.value = 'local'
  aiCapabilities.value = []
  aiEndpoint.value = ''
  aiModel.value = ''
  aiApiKey.value = ''
  aiEnabled.value = true
}

function editAiProvider(provider: AiProvider): void {
  editingAiId.value = provider.id
  showAiForm.value = true
  aiProvider.value = provider.provider
  aiKind.value = provider.kind
  aiCapabilities.value = [...provider.capabilities]
  aiEndpoint.value = provider.endpoint
  aiModel.value = provider.model
  aiApiKey.value = ''
  aiEnabled.value = provider.enabled
}

async function handleAiSave(): Promise<void> {
  if (!aiProvider.value.trim()) {
    Notify.create({ message: t('aiProviders.fieldsRequired'), color: 'negative' })
    return
  }
  if (aiCapabilities.value.length === 0) {
    Notify.create({ message: t('aiProviders.atLeastOneCapability'), color: 'negative' })
    return
  }
  if (aiKind.value === 'cloud' && !aiEndpoint.value.trim()) {
    Notify.create({ message: t('aiProviders.endpointRequiredCloud'), color: 'negative' })
    return
  }

  aiLoading.value = true
  try {
    const input: AiProviderInput = {
      id: editingAiId.value || undefined,
      provider: aiProvider.value.trim(),
      kind: aiKind.value,
      capabilities: aiCapabilities.value,
      endpoint: aiEndpoint.value.trim(),
      model: aiModel.value.trim(),
      apiKey: aiApiKey.value.trim() || undefined,
      enabled: aiEnabled.value,
    }
    await aiProviderUpsert(input)
    resetAiForm()
    await loadAiProviders()
    Notify.create({ message: t('aiProviders.saved'), color: 'positive' })
  } catch (error) {
    Notify.create({ message: `${t('aiProviders.error')}: ${error}`, color: 'negative' })
  } finally {
    aiLoading.value = false
  }
}

async function handleAiDelete(id: string): Promise<void> {
  try {
    await aiProviderDelete(id)
    await loadAiProviders()
    Notify.create({ message: t('aiProviders.deleted'), color: 'info' })
  } catch (error) {
    Notify.create({ message: `${t('aiProviders.error')}: ${error}`, color: 'negative' })
  }
}

async function handleAiTest(id: string): Promise<void> {
  aiLoading.value = true
  try {
    await aiProviderTest(id)
    Notify.create({ message: t('aiProviders.testSuccess'), color: 'positive' })
  } catch (error) {
    Notify.create({ message: `${t('aiProviders.error')}: ${error}`, color: 'negative' })
  } finally {
    aiLoading.value = false
  }
}

async function handleAiNew(): Promise<void> {
  resetAiForm()
  showAiForm.value = true
}
</script>

<template>
  <div class="page">
    <div class="page-head">
      <div>
        <h2>{{ t('settings.title') }}</h2>
        <p>{{ t('settings.subtitle') }}</p>
      </div>
      <div class="page-actions">
        <q-btn flat no-caps :label="t('settings.reset')" @click="reset" />
        <q-btn
          unelevated
          no-caps
          icon="save"
          :label="t('settings.save')"
          color="primary"
          text-color="dark"
          :loading="store.saving"
          @click="save"
        />
      </div>
    </div>

    <div class="settings-grid">
      <section class="panel settings-section">
        <h3><q-icon name="palette" /> {{ t('settings.appearance') }}</h3>
        <div class="settings-row">
          <div class="label">
            <strong>{{ t('settings.theme') }}</strong>
            <span>{{ t('settings.appearance') }}</span>
          </div>
          <q-select
            v-model="appSettings.theme"
            :options="[
              { label: t('settings.dark'), value: 'dark' },
              { label: t('settings.light'), value: 'light' },
              { label: t('settings.system'), value: 'system' }
            ]"
            emit-value
            map-options
            outlined
            dense
            style="min-width: 160px"
            @update:model-value="onTheme"
          />
        </div>
        <div class="settings-row">
          <div class="label">
            <strong>{{ t('settings.language') }}</strong>
          </div>
          <q-select
            v-model="appSettings.language"
            :options="[
              { label: 'Français', value: 'fr' },
              { label: 'English', value: 'en' },
              { label: 'Español', value: 'es' },
              { label: 'Deutsch', value: 'de' }
            ]"
            emit-value
            map-options
            outlined
            dense
            style="min-width: 160px"
          />
        </div>
        <div class="settings-row">
          <div class="label">
            <strong>{{ t('settings.aiMenuExpanded') }}</strong>
            <span>{{ t('settings.aiMenuExpandedHint') }}</span>
          </div>
          <q-toggle v-model="appSettings.aiMenuExpanded" color="primary" />
        </div>
      </section>

      <section class="panel settings-section">
        <h3><q-icon name="play_circle" /> {{ t('settings.playback') }}</h3>
        <div class="field-row">
          <label>{{ t('settings.defaultVolume') }} · {{ appSettings.defaultVolume }}%</label>
          <q-slider v-model="appSettings.defaultVolume" :min="0" :max="100" color="primary" />
        </div>
        <div class="settings-row">
          <div class="label">
            <strong>{{ t('settings.resume') }}</strong>
            <span>{{ t('settings.rememberPosition') }}</span>
          </div>
          <q-toggle v-model="appSettings.resumePlayback" color="primary" />
        </div>
        <div class="settings-row">
          <div class="label">
            <strong>{{ t('settings.rememberPosition') }}</strong>
            <span>{{ t('settings.resume') }}</span>
          </div>
          <q-toggle v-model="appSettings.rememberPosition" color="primary" />
        </div>
        <div class="settings-row">
          <div class="label">
            <strong>Accélération matérielle</strong>
            <span>Décodage vidéo par le GPU lorsque disponible</span>
          </div>
          <q-toggle v-model="appSettings.hardwareAcceleration" color="primary" />
        </div>
      </section>

      <section class="panel settings-section">
        <h3><q-icon name="graphic_eq" /> {{ t('settings.equalizer') }}</h3>
        <div class="settings-row">
          <div class="label">
            <strong>{{ t('player.equalizer') }}</strong>
            <span>{{ t('settings.equalizerHint') }}</span>
          </div>
          <q-toggle
            :model-value="player.equalizer.enabled"
            color="primary"
            @update:model-value="onEqualizerEnabled"
          />
        </div>
        <div class="settings-row">
          <div class="label">
            <strong>{{ t('player.preset') }}</strong>
          </div>
          <q-select
            :model-value="player.equalizer.preset"
            :options="presets"
            emit-value
            map-options
            outlined
            dense
            style="min-width: 160px"
            :disable="!player.equalizer.enabled"
            @update:model-value="onEqualizerPreset"
          />
        </div>
        <p class="legal">{{ t('settings.equalizerHint') }}</p>
      </section>

      <section class="panel settings-section">
        <h3><q-icon name="subtitles" /> {{ t('settings.subtitles') }}</h3>
        <div class="field-row">
          <label>{{ t('settings.subtitleSize') }} · {{ appSettings.subtitleSize }}%</label>
          <q-slider v-model="appSettings.subtitleSize" :min="50" :max="200" :step="5" color="primary" />
        </div>
        <div class="settings-row">
          <div class="label">
            <strong>{{ t('settings.subtitleColor') }}</strong>
            <span>{{ appSettings.subtitleColor }}</span>
          </div>
          <input v-model="appSettings.subtitleColor" class="color-input" type="color" />
        </div>
        <p class="legal">{{ t('settings.subtitleStyleHint') }}</p>
      </section>

      <section class="panel settings-section">
        <h3><q-icon name="shield" /> {{ t('settings.privacy') }}</h3>
        <p class="legal">{{ t('settings.privacyText') }}</p>
        <div class="notice info">
          <q-icon name="lock" />
          <span>{{ t('about.localFirst') }} · {{ t('about.noTracking') }}</span>
        </div>
      </section>

      <section class="panel settings-section">
        <h3><q-icon name="share" /> {{ t('settings.sharing') }}</h3>
        <div class="setting-row">
          <div>
            <strong>{{ t('settings.sharePlaylists') }}</strong>
            <span>{{ t('settings.sharePlaylistsHint') }}</span>
          </div>
          <q-toggle v-model="appSettings.sharePlaylists" color="primary" />
        </div>
      </section>

      <section class="panel settings-section">
        <h3><q-icon name="backup" /> {{ t('backup.title') }}</h3>
        <p class="legal">{{ t('backup.description') }}</p>
        <div class="backup-actions">
          <div class="backup-card">
            <h4>{{ t('backup.export') }}</h4>
            <p class="legal">{{ t('backup.exportHint') }}</p>
            <div class="field-row">
              <q-input
                v-model="backupPassword"
                type="password"
                :label="t('backup.password')"
                :placeholder="t('backup.passwordPlaceholder')"
                dense
                counter
                maxlength="128"
              />
            </div>
            <q-btn
              :label="t('backup.export')"
              color="primary"
              icon="download"
              :loading="exportLoading"
              @click="handleExport"
              class="q-mt-sm"
            />
          </div>
          <div class="backup-card">
            <h4>{{ t('backup.import') }}</h4>
            <p class="legal">{{ t('backup.importHint') }}</p>
            <div class="field-row">
              <q-input
                v-model="importPassword"
                type="password"
                :label="t('backup.password')"
                :placeholder="t('backup.passwordPlaceholder')"
                dense
                counter
                maxlength="128"
              />
            </div>
            <div class="field-row">
              <input
                type="file"
                accept=".vireoplayer-backup"
                @change="onFileSelected"
                class="file-input"
              />
              <span v-if="importFile" class="file-name">{{ importFile.name }}</span>
            </div>
            <q-btn
              :label="t('backup.import')"
              color="secondary"
              icon="upload"
              :loading="importLoading"
              @click="handleImport"
              class="q-mt-sm"
            />
          </div>
          <div class="backup-card">
            <h4>{{ t('backup.share') }}</h4>
            <p class="legal">{{ t('backup.shareHint') }}</p>
            <div class="field-row">
              <q-input
                v-model="lanPassword"
                type="password"
                :label="t('backup.password')"
                :placeholder="t('backup.passwordPlaceholder')"
                dense
                counter
                maxlength="128"
              />
            </div>
            <div class="field-row" v-if="shareStatus">
              <span>{{ t('backup.shareStatus') }}: {{ shareStatus.active ? t('backup.active') : t('backup.inactive') }}</span>
            </div>
            <q-btn
              :label="shareStatus?.active ? t('backup.stopShare') : t('backup.startShare')"
              color="primary"
              icon="router"
              :loading="shareLoading"
              @click="shareStatus?.active ? handleShareStop() : handleShareStart()"
              class="q-mt-sm"
            />
          </div>
          <div class="backup-card">
            <h4>{{ t('backup.pull') }}</h4>
            <p class="legal">{{ t('backup.pullHint') }}</p>
            <div class="field-row">
              <q-select
                v-model="selectedPeer"
                :label="t('backup.peer')"
                :options="peerOptions"
                dense
                emit-value
                map-options
              />
            </div>
            <div class="field-row">
              <q-input
                v-model="pullPassword"
                type="password"
                :label="t('backup.password')"
                :placeholder="t('backup.passwordPlaceholder')"
                dense
                counter
                maxlength="128"
              />
            </div>
            <q-btn
              :label="t('backup.pull')"
              color="secondary"
              icon="router"
              :loading="pullLoading"
              :disable="!selectedPeer || !pullPassword.trim()"
              @click="handlePull"
              class="q-mt-sm"
            />
          </div>
        </div>
      </section>

      <section class="panel settings-section">
        <h3><q-icon name="cloud" /> {{ t('cloud.title') }}</h3>
        <p class="legal">{{ t('cloud.description') }}</p>
        <div class="field-row">
          <q-select
            v-model="cloudProvider"
            :label="t('cloud.provider')"
            :options="cloudProviderOptions"
            dense
            emit-value
            map-options
          />
        </div>
        <template v-if="cloudProvider === 'webdav'">
          <div class="field-row">
            <q-input v-model="webdavUrl" :label="t('cloud.url')" placeholder="https://cloud.example.com/dav/backup.vireoplayer-backup" dense />
          </div>
          <div class="field-row">
            <q-input v-model="webdavUser" :label="t('cloud.username')" dense />
            <q-input v-model="webdavPass" type="password" :label="t('backup.password')" dense />
          </div>
        </template>
        <template v-else-if="cloudProvider === 's3'">
          <div class="field-row">
            <q-input v-model="s3Endpoint" :label="t('cloud.endpoint')" placeholder="https://s3.example.com" dense />
            <q-input v-model="s3Bucket" :label="t('cloud.bucket')" dense />
          </div>
          <div class="field-row">
            <q-input v-model="s3Region" :label="t('cloud.region')" dense />
            <q-input v-model="s3AccessKey" :label="t('cloud.accessKey')" dense />
            <q-input v-model="s3SecretKey" type="password" :label="t('cloud.secretKey')" dense />
          </div>
          <p class="legal">{{ t('cloud.s3Note') }}</p>
        </template>
        <template v-else>
          <div class="field-row">
            <q-input v-model="localPath" :label="t('cloud.path')" placeholder="/chemin/vers/backups" dense />
          </div>
        </template>
        <div class="field-row q-mt-sm">
          <q-btn :label="t('cloud.configure')" color="primary" icon="save" :loading="cloudLoading" @click="handleCloudConfigure" />
          <q-btn :label="t('cloud.test')" color="info" icon="cloud_done" :loading="cloudLoading" @click="handleCloudTest" :disable="!cloudConfigured" />
        </div>
        <template v-if="cloudConfigured">
          <p class="legal">{{ t('cloud.configured') }}</p>
          <div class="field-row">
            <q-input v-model="cloudPassword" type="password" :label="t('backup.password')" :placeholder="t('backup.passwordPlaceholder')" dense counter maxlength="128" />
          </div>
          <div class="field-row">
            <q-btn :label="t('cloud.upload')" color="primary" icon="cloud_upload" :loading="cloudLoading" :disable="!cloudPassword.trim()" @click="handleCloudUpload" />
            <q-btn :label="t('cloud.download')" color="secondary" icon="cloud_download" :loading="cloudLoading" :disable="!cloudPassword.trim()" @click="() => handleCloudDownload()" />
            <q-btn :label="t('cloud.list')" color="info" icon="list" :loading="cloudLoading" @click="handleCloudList" />
            <q-btn :label="t('cloud.clear')" color="negative" icon="delete" :loading="cloudLoading" @click="handleCloudClear" />
          </div>
          <div v-if="cloudBackups.length" class="cloud-backups">
            <div v-for="backup in cloudBackups" :key="backup.name" class="cloud-backup-row">
              <span>{{ backup.name }}</span>
              <span>{{ (backup.size / 1024).toFixed(1) }} Ko · {{ backup.updatedAt }}</span>
              <q-btn
                flat
                dense
                icon="restore"
                color="primary"
                :aria-label="t('cloud.restore')"
                :disable="!cloudPassword.trim() || cloudLoading"
                @click="() => handleCloudDownload(backup.name)"
              >
                <q-tooltip>{{ t('cloud.restore') }}</q-tooltip>
              </q-btn>
            </div>
          </div>
        </template>
      </section>

      <section class="panel settings-section">
        <h3><q-icon name="psychology" /> {{ t('aiProviders.title') }}</h3>
        <p class="legal">{{ t('aiProviders.description') }}</p>

        <div v-if="aiProviders.length === 0" class="ai-empty">
          <q-icon name="info" color="info" size="xl" />
          <p>{{ t('aiProviders.empty') }}</p>
          <q-btn :label="t('aiProviders.add')" color="primary" icon="add" @click="handleAiNew" class="q-mt-sm" />
        </div>

        <template v-else>
          <div v-for="provider in aiProviders" :key="provider.id" class="ai-provider-card">
            <div class="ai-provider-header">
              <div>
                <strong>{{ provider.provider }}</strong>
                <span class="q-ml-sm badge" :class="provider.kind === 'local' ? 'bg-green' : 'bg-blue'">{{ provider.kind }}</span>
                <span class="q-ml-sm badge" :class="provider.enabled ? 'bg-positive' : 'bg-grey'">{{ provider.enabled ? t('common.enabled') : t('common.disabled') }}</span>
              </div>
              <div class="ai-provider-actions">
                <q-btn flat icon="visibility" :label="t('aiProviders.test')" size="sm" :loading="aiLoading" @click="handleAiTest(provider.id)" />
                <q-btn flat icon="edit" :label="t('common.edit')" size="sm" @click="editAiProvider(provider)" />
                <q-btn flat icon="delete" color="negative" :label="t('common.delete')" size="sm" @click="handleAiDelete(provider.id)" />
              </div>
            </div>
            <div class="ai-provider-caps">
              <q-chip
                v-for="cap in provider.capabilities"
                :key="cap"
                :label="t(`aiProviders.capability${cap.charAt(0).toUpperCase() + cap.slice(1)}`)"
                size="sm"
                outline
              />
            </div>
            <div v-if="provider.endpoint" class="ai-provider-meta">
              <span>{{ t('aiProviders.endpoint') }}: {{ provider.endpoint }}</span>
              <span v-if="provider.model" class="q-ml-md">{{ t('aiProviders.model') }}: {{ provider.model }}</span>
              <span class="q-ml-md" :class="provider.hasCredentials ? 'text-positive' : 'text-grey'">{{ provider.hasCredentials ? t('aiProviders.credentialsSet') : t('aiProviders.noCredentials') }}</span>
            </div>
          </div>

          <q-separator class="q-my-md" />

          <div class="field-row">
            <q-btn :label="t('aiProviders.add')" color="primary" icon="add" @click="handleAiNew" />
          </div>
        </template>

        <template v-if="showAiForm || editingAiId !== null || aiProviders.length === 0">
          <q-separator class="q-my-md" />
          <div class="ai-form">
            <h4>{{ editingAiId ? t('aiProviders.edit') : t('aiProviders.add') }}</h4>
            <div class="field-row">
              <q-input v-model="aiProvider" :label="t('aiProviders.provider')" dense />
            </div>
            <div class="field-row">
              <q-select
                v-model="aiKind"
                :label="t('aiProviders.kind')"
                :options="aiKindOptions"
                emit-value
                map-options
                dense
              />
            </div>
            <div class="field-row">
              <q-select
                v-model="aiCapabilities"
                :label="t('aiProviders.capabilities')"
                :options="aiCapabilityOptions"
                use-chips
                multiple
                dense
              />
            </div>
            <div class="field-row">
              <q-input v-model="aiEndpoint" :label="t('aiProviders.endpoint')" placeholder="https://api.example.com/v1" dense />
            </div>
            <div class="field-row">
              <q-input v-model="aiModel" :label="t('aiProviders.model')" placeholder="gpt-4, whisper, etc." dense />
            </div>
            <div class="field-row">
              <q-input v-model="aiApiKey" :label="t('aiProviders.apiKey')" type="password" placeholder="********" dense :hint="t('aiProviders.apiKeyHint')" />
            </div>
            <div class="field-row">
              <q-toggle v-model="aiEnabled" :label="t('aiProviders.enabled')" color="primary" />
            </div>
            <div class="field-row q-mt-sm">
              <q-btn :label="editingAiId ? t('common.save') : t('aiProviders.add')" color="primary" icon="save" :loading="aiLoading" @click="handleAiSave" />
              <q-btn v-if="editingAiId" :label="t('common.cancel')" color="secondary" @click="resetAiForm" />
            </div>
          </div>
        </template>
      </section>
    </div>
  </div>
</template>
