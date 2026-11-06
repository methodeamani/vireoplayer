import { invoke, isTauri } from '@tauri-apps/api/core'

export const isDesktop = isTauri()

export async function command<T>(name: string, args?: Record<string, unknown>): Promise<T> {
  if (!isDesktop) {
    throw new Error('Commandes natives indisponibles hors de l’application Tauri.')
  }
  return invoke<T>(name, args)
}

export function demo<T>(value: T, delay = 140): Promise<T> {
  return new Promise((resolve) => {
    window.setTimeout(() => resolve(value), delay)
  })
}
