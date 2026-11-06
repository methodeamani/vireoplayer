<script setup lang="ts">
import { onBeforeUnmount, onMounted } from 'vue'
import { useSettingsStore } from '@/stores/settings'
import { usePlayerStore } from '@/stores/player'
import { useLibraryStore } from '@/stores/library'

const settings = useSettingsStore()
const player = usePlayerStore()
const library = useLibraryStore()

onMounted(async () => {
  await settings.load()
  await player.refreshEngine()
  await library.initScanListeners()
})

onBeforeUnmount(() => {
  library.disposeScanListeners()
})
</script>

<template>
  <router-view />
</template>
