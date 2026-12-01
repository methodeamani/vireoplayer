import type {
  StreamInfo,
  StreamM3uEntry,
  StreamMetadata,
  StreamPlatformInfo,
  StreamSource,
  YtdlpStatus
} from '@/types'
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
  },

  async platform(url: string): Promise<StreamPlatformInfo> {
    return isDesktop
      ? command<StreamPlatformInfo>('streaming_platform', { url })
      : demo({ platform: 'unknown', supported: false })
  },

  async ytdlpStatus(): Promise<YtdlpStatus> {
    return isDesktop
      ? command<YtdlpStatus>('streaming_ytdlp_status')
      : demo({ available: false, version: null })
  },

  async resolve(url: string): Promise<string> {
    return isDesktop ? command<string>('streaming_resolve', { url }) : demo(url)
  },

  async metadata(url: string): Promise<StreamMetadata> {
    return isDesktop
      ? command<StreamMetadata>('streaming_metadata', { url })
      : demo({
          title: null,
          uploader: null,
          durationSeconds: null,
          viewCount: null,
          thumbnail: null,
          webpageUrl: url
        })
  },

  async importM3u(url: string): Promise<StreamM3uEntry[]> {
    return isDesktop
      ? command<StreamM3uEntry[]>('streaming_import_m3u', { url })
      : demo([{ name: 'Exemple — flux importé', url, kind: 'hls' }])
  }
}
