<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Notify } from 'quasar'
import {
  canUseSystemShare,
  copyShareMessage,
  shareTargets,
  shareTo,
  type SharePayload,
  type ShareTarget
} from '@/services/share'

const props = withDefaults(
  defineProps<{
    title: string
    text: string
    url?: string
    variant?: 'block' | 'menu'
    dense?: boolean
  }>(),
  { variant: 'block', dense: false }
)

const { t } = useI18n()
const busy = ref<ShareTarget | null>(null)

const icons: Record<ShareTarget, string> = {
  system: 'ios_share',
  x: 'alternate_email',
  facebook: 'thumb_up',
  threads: 'tag',
  whatsapp: 'chat',
  telegram: 'send',
  linkedin: 'work',
  reddit: 'forum',
  pinterest: 'push_pin',
  email: 'mail'
}

function payload(): SharePayload {
  return { title: props.title, text: props.text, url: props.url }
}

async function onShare(target: ShareTarget): Promise<void> {
  if (busy.value) return
  if (target === 'system' && !canUseSystemShare()) {
    await onCopy()
    return
  }
  busy.value = target
  try {
    await shareTo(target, payload())
  } catch (error) {
    if ((error as Error).name === 'AbortError') return
    Notify.create({ message: t('share.unavailable'), color: 'negative' })
  } finally {
    busy.value = null
  }
}

async function onCopy(): Promise<void> {
  try {
    await copyShareMessage(payload())
    Notify.create({ message: t('share.copied'), color: 'positive' })
  } catch (error) {
    Notify.create({ message: String(error), color: 'negative' })
  }
}
</script>

<template>
  <div v-if="variant === 'block'" class="share-block">
    <div class="share-targets">
      <q-btn
        v-for="target in shareTargets"
        :key="target"
        flat
        no-caps
        :dense="dense"
        :icon="icons[target]"
        :label="t(`share.${target}`)"
        :loading="busy === target"
        @click="onShare(target)"
      />
      <q-btn
        flat
        no-caps
        :dense="dense"
        icon="content_copy"
        :label="t('share.copy')"
        @click="onCopy"
      />
    </div>
  </div>
  <q-btn v-else flat round dense icon="share" :aria-label="t('share.title')">
    <q-menu>
      <q-list style="min-width: 220px;">
        <q-item
          v-for="target in shareTargets"
          :key="target"
          clickable
          @click="onShare(target)"
        >
          <q-item-section avatar>
            <q-icon :name="icons[target]" />
          </q-item-section>
          <q-item-section>{{ t(`share.${target}`) }}</q-item-section>
        </q-item>
        <q-separator />
        <q-item clickable @click="onCopy">
          <q-item-section avatar>
            <q-icon name="content_copy" />
          </q-item-section>
          <q-item-section>{{ t('share.copy') }}</q-item-section>
        </q-item>
      </q-list>
    </q-menu>
  </q-btn>
</template>

<style scoped>
.share-block {
  width: 100%;
}

.share-targets {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}
</style>
