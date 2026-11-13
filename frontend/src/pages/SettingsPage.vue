<script setup lang="ts">
import { onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { Notify } from 'quasar'
import { useSettingsStore } from '@/stores/settings'
import { useEqualizer } from '@/composables/useEqualizer'
import type { EqualizerPreset } from '@/types'

const store = useSettingsStore()
const appSettings = store.settings
const { t } = useI18n()
const { player, presets, setEnabled, setPreset } = useEqualizer()

onMounted(() => {
  if (!store.loaded) void store.load()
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
    </div>
  </div>
</template>
