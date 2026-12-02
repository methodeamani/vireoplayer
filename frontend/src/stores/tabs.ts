import { defineStore } from 'pinia'
import { computed, ref } from 'vue'

export interface TabDescriptor {
  key: string
  path: string
  title: string
  icon: string
  closable?: boolean
}

export interface AppTab extends TabDescriptor {
  id: string
  createdAt: number
}

const STORAGE_KEY = 'vireoplayer.tabs.v1'
const MAX_TABS = 24

const homeTab: TabDescriptor = {
  key: 'home',
  path: '/',
  title: 'Accueil',
  icon: 'home',
  closable: false
}

export const useTabsStore = defineStore('tabs', () => {
  const tabs = ref<AppTab[]>([])
  const activeId = ref('')
  const initialized = ref(false)

  const activeTab = computed(
    () => tabs.value.find((tab) => tab.id === activeId.value) ?? null
  )
  const canCloseActive = computed(
    () => Boolean(activeTab.value?.closable) && tabs.value.length > 1
  )

  function createTab(descriptor: TabDescriptor): AppTab {
    return {
      ...descriptor,
      closable: descriptor.closable ?? true,
      id: `${descriptor.key}:${Date.now()}:${Math.random().toString(36).slice(2, 8)}`,
      createdAt: Date.now()
    }
  }

  function persist(): void {
    try {
      localStorage.setItem(
        STORAGE_KEY,
        JSON.stringify({ tabs: tabs.value, activeId: activeId.value })
      )
    } catch {
      // La persistance des onglets est optionnelle.
    }
  }

  function restore(): void {
    try {
      const raw = localStorage.getItem(STORAGE_KEY)
      if (!raw) return
      const parsed = JSON.parse(raw) as { tabs?: AppTab[]; activeId?: string }
      if (!Array.isArray(parsed.tabs)) return
      const valid = parsed.tabs.filter(
        (tab) =>
          tab &&
          typeof tab.id === 'string' &&
          typeof tab.key === 'string' &&
          typeof tab.path === 'string' &&
          typeof tab.title === 'string' &&
          typeof tab.icon === 'string'
      )
      if (valid.length === 0) return
      tabs.value = valid
      if (parsed.activeId && valid.some((tab) => tab.id === parsed.activeId)) {
        activeId.value = parsed.activeId
      }
    } catch {
      // Données locales invalides : on repart d'un état propre.
    }
  }

  function initialize(): void {
    if (initialized.value) return
    initialized.value = true
    restore()
    if (tabs.value.length === 0) {
      const tab = createTab(homeTab)
      tabs.value = [tab]
      activeId.value = tab.id
    }
    if (!tabs.value.some((tab) => tab.id === activeId.value)) {
      activeId.value = tabs.value[0].id
    }
    persist()
  }

  function sync(descriptor: TabDescriptor): AppTab {
    initialize()
    const existing = tabs.value.find((tab) => tab.key === descriptor.key)
    if (existing) {
      existing.path = descriptor.path
      existing.title = descriptor.title
      existing.icon = descriptor.icon
      if (descriptor.closable !== undefined) {
        existing.closable = descriptor.closable
      }
      activeId.value = existing.id
      persist()
      return existing
    }

    const tab = createTab(descriptor)
    tabs.value = [...tabs.value, tab]
    activeId.value = tab.id

    if (tabs.value.length > MAX_TABS) {
      const removable = tabs.value.find(
        (entry) => entry.closable && entry.id !== tab.id
      )
      if (removable) {
        tabs.value = tabs.value.filter((entry) => entry.id !== removable.id)
      }
    }

    persist()
    return tab
  }

  function activate(id: string): AppTab | null {
    initialize()
    const tab = tabs.value.find((entry) => entry.id === id)
    if (!tab) return null
    activeId.value = tab.id
    persist()
    return tab
  }

  function close(id: string): AppTab | null {
    initialize()
    const index = tabs.value.findIndex((tab) => tab.id === id)
    if (index < 0) return null
    const tab = tabs.value[index]
    if (!tab.closable || tabs.value.length <= 1) return null

    const wasActive = activeId.value === tab.id
    tabs.value = tabs.value.filter((entry) => entry.id !== tab.id)
    persist()

    if (!wasActive) return null
    const next = tabs.value[Math.min(index, tabs.value.length - 1)]
    activeId.value = next.id
    persist()
    return next
  }

  function updateTitle(key: string, title: string): void {
    const tab = tabs.value.find((entry) => entry.key === key)
    if (!tab) return
    tab.title = title
    persist()
  }

  return {
    tabs,
    activeId,
    activeTab,
    canCloseActive,
    initialize,
    sync,
    activate,
    close,
    updateTitle
  }
})
