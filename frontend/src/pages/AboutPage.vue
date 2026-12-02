<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { usePlayerStore } from '@/stores/player'
import pkg from '../../package.json'
import appLogo from '@/assets/vireoplayer-logo.png'

const { t } = useI18n()
const player = usePlayerStore()
const appVersion = pkg.version
</script>

<template>
  <div class="page">
    <section class="about-hero">
      <img :src="appLogo" alt="VireoPlayer" class="about-logo" />
      <div>
        <span class="eyebrow">{{ t('about.donationware') }}</span>
        <h2 style="margin: 12px 0 6px; font-size: 2rem; letter-spacing: -0.03em">
          {{ t('common.version') }} {{ appVersion }}
        </h2>
        <p class="muted" style="margin: 0; max-width: 62ch; line-height: 1.6">
          {{ t('about.subtitle') }}
        </p>
      </div>
    </section>

    <section class="panel panel-pad">
      <div class="section-title">
        <h3>{{ t('about.donationware') }}</h3>
        <q-icon name="favorite" />
      </div>
      <p class="legal" style="font-size: 0.88rem; line-height: 1.7; max-width: 80ch">
        {{ t('about.donationText') }}
      </p>
      <div class="notice info q-mt-md">
        <q-icon name="info" />
        <span>{{ t('about.donateSoon') }}</span>
      </div>
    </section>

    <section>
      <div class="section-title">
        <h3>{{ t('app.name') }}</h3>
      </div>
      <div class="principle-grid">
        <div class="principle">
          <q-icon name="person_off" />
          <strong>{{ t('about.noAccount') }}</strong>
          <span>{{ t('settings.privacyText') }}</span>
        </div>
        <div class="principle">
          <q-icon name="block" />
          <strong>{{ t('about.noAds') }}</strong>
          <span>{{ t('home.principlesDetail') }}</span>
        </div>
        <div class="principle">
          <q-icon name="visibility_off" />
          <strong>{{ t('about.noTracking') }}</strong>
          <span>{{ t('about.localFirst') }}</span>
        </div>
        <div class="principle">
          <q-icon name="computer" />
          <strong>{{ t('about.localFirst') }}</strong>
          <span>{{ t('app.description') }}</span>
        </div>
      </div>
    </section>

    <section class="panel panel-pad">
      <div class="section-title">
        <h3>{{ t('about.licenses') }}</h3>
        <q-icon name="description" />
      </div>
      <p class="legal">{{ t('about.licensesText') }}</p>
      <div class="controls-row q-mt-md">
        <span class="stat-pill">
          <span class="dot" />
          libVLC {{ player.engine.version ?? '—' }}
        </span>
        <span class="stat-pill">Vue 3</span>
        <span class="stat-pill">Quasar</span>
        <span class="stat-pill">Tauri 2</span>
        <span class="stat-pill">Rust</span>
      </div>
      <p class="legal q-mt-md">{{ t('about.credits') }}</p>
    </section>
  </div>
</template>
