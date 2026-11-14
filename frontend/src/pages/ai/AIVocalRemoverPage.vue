<script setup lang="ts">
import { useI18n } from 'vue-i18n'

const { t } = useI18n()
</script>

<template>
  <div class="page">
    <div class="page-head">
      <div>
        <h2>{{ t('nav.aiVocalRemover') }}</h2>
        <p>{{ t('common.comingSoon') }}</p>
      </div>
    </div>

    <section class="panel panel-pad">
      <div class="text-center q-pa-lg">
        <q-icon name="layers" size="64px" class="text-primary q-mb-md" />
        <p class="text-subtitle1">{{ t('nav.aiVocalRemover') }}</p>
      </div>
    </section>
  </div>
</template>
