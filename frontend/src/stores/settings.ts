import { defineStore } from 'pinia'
import { reactive, ref } from 'vue'
import { Dark } from 'quasar'
import { defaultSettings, settingsService } from '@/services/settings'
import { i18n } from '@/i18n'
import type { AppSettings } from '@/types'

export const useSettingsStore = defineStore('settings', () => {
  const settings = reactive<AppSettings>({ ...defaultSettings })
  const loaded = ref(false)
  const saving = ref(false)

  async function load(): Promise<void> {
    try {
      Object.assign(settings, await settingsService.getAll())
    } catch {
      Object.assign(settings, defaultSettings)
    }
    loaded.value = true
    apply()
  }

  async function save(): Promise<void> {
    saving.value = true
    try {
      await settingsService.save({ ...settings })
      apply()
    } finally {
      saving.value = false
    }
  }

  function apply(): void {
    const prefersDark = window.matchMedia('(prefers-color-scheme: dark)').matches
    const dark = settings.theme === 'dark' || (settings.theme === 'system' && prefersDark)
    Dark.set(dark)
    // Use type assertion since i18n locale is constrained to supported languages
    // but settings.language now supports 20 common languages
    ;(i18n.global.locale as any).value = settings.language
  }

  function reset(): void {
    Object.assign(settings, defaultSettings)
    void save()
  }

  return { settings, loaded, saving, load, save, apply, reset }
})
