import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { usePlayerStore } from '@/stores/player'
import { useSettingsStore } from '@/stores/settings'
import type { EqualizerPreset } from '@/types'

export const equalizerFrequencies = [
  '31 Hz',
  '62 Hz',
  '125 Hz',
  '250 Hz',
  '500 Hz',
  '1 kHz',
  '2 kHz',
  '4 kHz',
  '8 kHz',
  '16 kHz'
]

const presetValues: EqualizerPreset[] = [
  'off',
  'pop',
  'rock',
  'classical',
  'jazz',
  'bass',
  'treble',
  'vocal',
  'custom'
]

export function useEqualizer() {
  const player = usePlayerStore()
  const settings = useSettingsStore()
  const { t } = useI18n()
  const bands = ref<number[]>([...player.equalizer.bands])

  const presets = computed(() =>
    presetValues.map((value) => ({
      value,
      label: t(`player.preset${value.charAt(0).toUpperCase()}${value.slice(1)}`)
    }))
  )

  async function refresh(): Promise<void> {
    if (!settings.loaded) await settings.load()
    await player.refreshEqualizer()
    bands.value = [...player.equalizer.bands]
  }

  async function persist(): Promise<void> {
    settings.settings.equalizerEnabled = player.equalizer.enabled
    settings.settings.equalizerPreset = player.equalizer.preset
    settings.settings.equalizerBands = [...player.equalizer.bands]
    await settings.save()
  }

  async function setEnabled(enabled: boolean): Promise<void> {
    await player.setEqualizerEnabled(enabled)
    await persist()
  }

  async function setPreset(preset: EqualizerPreset): Promise<void> {
    await player.setEqualizerPreset(preset)
    bands.value = [...player.equalizer.bands]
    await persist()
  }

  function onBandInput(index: number, value: number | null): void {
    if (typeof value === 'number') bands.value[index] = value
  }

  async function commitBands(): Promise<void> {
    await player.setEqualizerBands([...bands.value])
    bands.value = [...player.equalizer.bands]
    await persist()
  }

  onMounted(() => {
    void refresh()
  })

  return {
    player,
    settings,
    bands,
    frequencies: equalizerFrequencies,
    presets,
    setEnabled,
    setPreset,
    onBandInput,
    commitBands,
    refresh
  }
}
