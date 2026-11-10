<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Notify } from 'quasar'
import { followingService } from '@/services/following'
import type { FollowingUser } from '@/types'

const { t } = useI18n()

const following = ref<FollowingUser[]>([])
const loading = ref(false)
const newUserId = ref('')
const newDisplayName = ref('')
const newPublicKey = ref('')

async function load(): Promise<void> {
  loading.value = true
  try {
    following.value = await followingService.list()
  } catch (error) {
    Notify.create({
      message:
        error instanceof Error ? error.message : String(error) ||
        t('profile.followingLoadError'),
      color: 'negative'
    })
  } finally {
    loading.value = false
  }
}

async function add(): Promise<void> {
  if (!newUserId.value.trim()) return
  loading.value = true
  try {
    await followingService.add(
      newUserId.value.trim(),
      newDisplayName.value.trim(),
      newPublicKey.value.trim()
    )
    newUserId.value = ''
    newDisplayName.value = ''
    newPublicKey.value = ''
    await load()
  } catch (error) {
    Notify.create({
      message:
        error instanceof Error ? error.message : String(error) ||
        t('profile.followingAddError'),
      color: 'negative'
    })
  } finally {
    loading.value = false
  }
}

async function remove(userId: string): Promise<void> {
  loading.value = true
  try {
    await followingService.remove(userId)
    await load()
    Notify.create({ message: t('profile.followingRemoved'), color: 'positive' })
  } catch (error) {
    Notify.create({
      message:
        error instanceof Error ? error.message : String(error) ||
        t('profile.followingRemoveError'),
      color: 'negative'
    })
  } finally {
    loading.value = false
  }
}

onMounted(() => {
  void load()
})
</script>

<template>
  <div class="page">
    <div class="page-head">
      <div>
        <h2>{{ t('nav.following') }}</h2>
        <p>{{ t('profile.followingHint') }}</p>
      </div>
    </div>

    <div v-if="loading" class="notice info">
      <q-spinner color="primary" />
      <span>{{ t('common.loading') }}</span>
    </div>

    <section class="panel panel-pad">
      <div class="section-title">
        <h3>{{ t('profile.following') }}</h3>
        <q-icon name="group" />
      </div>

      <div class="controls-row q-mb-md">
        <q-input
          outlined
          dense
          v-model="newUserId"
          :label="t('profile.followingId')"
          placeholder="user-id ou clé publique"
          style="flex: 1"
          @keyup.enter="add"
        />
        <q-input
          outlined
          dense
          v-model="newDisplayName"
          :label="t('profile.followingName')"
          placeholder="{{ t('profile.followingNamePlaceholder') }}"
          style="flex: 1"
          @keyup.enter="add"
        />
        <q-input
          outlined
          dense
          v-model="newPublicKey"
          :label="t('profile.followingKey')"
          placeholder="clé publique (optionnel)"
          style="flex: 1"
          @keyup.enter="add"
        />
        <q-btn
          unelevated
          no-caps
          icon="add"
          :label="t('profile.followingAdd')"
          color="primary"
          :loading="loading"
          :disable="!newUserId.trim() || loading"
          @click="add"
        />
      </div>

      <div v-if="following.length === 0 && !loading" class="empty-state">
        <q-icon name="group_off" />
        <strong>{{ t('profile.followingEmpty') }}</strong>
      </div>

      <div v-else>
        <div v-for="user in following" :key="user.userId" class="list-row">
          <q-icon name="person" color="primary" />
          <div class="body">
            <strong>{{ user.displayName || user.userId }}</strong>
            <span class="text-caption">{{ user.userId }}</span>
            <span v-if="user.publicKey" class="text-caption text-grey-6">
              {{ user.publicKey }}
            </span>
          </div>
          <q-btn
            v-if="!loading"
            flat
            round
            dense
            icon="delete_outline"
            color="negative"
            :aria-label="t('profile.followingRemove')"
            @click="remove(user.userId)"
          />
        </div>
      </div>
    </section>
  </div>
</template>

<style scoped>
.empty-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: 3rem 1rem;
  color: #8a94a6;
}
.empty-state q-icon {
  margin-bottom: 0.5rem;
  font-size: 48px !important;
}
</style>
