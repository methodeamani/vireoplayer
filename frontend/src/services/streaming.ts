import type { StreamInfo, StreamSource } from '@/types'
import { command, demo, isDesktop } from './tauri'

const demoSources: StreamSource[] = [
  {
    id: 1,
    name: 'Exemple — flux de démonstration',
    url: 'https://example.org/stream.m3u8',
    kind: 'hls',
    createdAt: new Date().toISOString()
  }
]

export const streamingService = {
  async validateUrl(url: string): Promise<StreamInfo> {
    return isDesktop
      ? command<StreamInfo>('streaming_validate_url', { url })
      : demo({ url, scheme: url.split(':')[0] ?? 'https', host: 'example.org' })
  },

  async sources(): Promise<StreamSource[]> {
    return isDesktop ? command<StreamSource[]>('streaming_sources') : demo(demoSources)
  },

  async addSource(name: string, url: string): Promise<StreamSource> {
    if (!isDesktop) {
      return demo({
        id: Date.now(),
        name,
        url,
        kind: 'stream',
        createdAt: new Date().toISOString()
      })
    }
    return command<StreamSource>('streaming_add_source', { name, url })
  },

  async removeSource(id: number): Promise<void> {
    if (isDesktop) await command<void>('streaming_remove_source', { id })
  }
}
