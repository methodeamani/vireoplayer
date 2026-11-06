<script setup lang="ts">
defineProps<{
  icon: string
  title: string
  text?: string
}>()
</script>

<template>
  <div class="empty-state">
    <q-icon :name="icon" />
    <strong>{{ title }}</strong>
    <span v-if="text">{{ text }}</span>
    <slot />
  </div>
</template>
