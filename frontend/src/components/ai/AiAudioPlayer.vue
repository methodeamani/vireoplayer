<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { Notify } from 'quasar'
import { aiAudioData } from '@/services/ai'

const props = withDefaults(
  defineProps<{
    path: string
    label?: string
  }>(),
  { label: '' }
)

const { t } = useI18n()
const url = ref('')
const loading = ref(false)
const fileName = computed(() => props.path.split(/[\\/]/).pop() || 'audio.wav')

let objectUrl = ''

watch(
  () => props.path,
  async (path) => {
    if (objectUrl) URL.revokeObjectURL(objectUrl)
    objectUrl = ''
    url.value = ''
    if (!path) return

    loading.value = true
    try {
      const encoded = await aiAudioData(path)
      const binary = atob(encoded)
      const bytes = new Uint8Array(binary.length)
      for (let index = 0; index < binary.length; index += 1) {
        bytes[index] = binary.charCodeAt(index)
      }
      objectUrl = URL.createObjectURL(new Blob([bytes], { type: 'audio/wav' }))
      url.value = objectUrl
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error)
      Notify.create({ message: `${t('aiStudio.failed')}: ${message}`, color: 'negative' })
    } finally {
      loading.value = false
    }
  },
  { immediate: true }
)

onBeforeUnmount(() => {
  if (objectUrl) URL.revokeObjectURL(objectUrl)
})
</script>

<template>
  <section v-if="path" class="panel panel-pad q-mt-md">
    <div class="row items-center q-mb-sm">
      <h3 class="text-subtitle1 q-mb-none">{{ label || t('aiStudio.result') }}</h3>
      <span class="text-caption text-grey-6 q-ml-md ellipsis">{{ path }}</span>
    </div>
    <q-spinner v-if="loading" size="24px" color="primary" />
    <template v-else-if="url">
      <audio controls :src="url" class="full-width" />
      <q-btn
        flat
        icon="download"
        :label="t('aiStudio.download')"
        :href="url"
        :download="fileName"
        class="q-mt-sm"
      />
    </template>
  </section>
</template>
