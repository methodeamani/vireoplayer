import { open, save } from '@tauri-apps/plugin-dialog'
import { isDesktop } from './tauri'

const mediaFilters = [
  {
    name: 'Médias',
    extensions: [
      'mp4', 'mkv', 'avi', 'mov', 'webm', 'm4v', 'wmv', 'flv',
      'mp3', 'aac', 'flac', 'wav', 'ogg', 'm4a', 'opus'
    ]
  },
  { name: 'Playlists', extensions: ['m3u', 'm3u8'] },
  { name: 'Sous-titres', extensions: ['srt', 'ass', 'ssa', 'vtt'] }
]

const demoMedia = [
  '/demo/VireoPlayer-demo-1080p.mp4',
  '/demo/Ambient-session.flac',
  '/demo/Documentaire.webm'
]

function toList(result: string | string[] | null): string[] {
  if (!result) return []
  return Array.isArray(result) ? result : [result]
}

export const fileService = {
  async pickMedia(): Promise<string[]> {
    if (!isDesktop) return demoMedia
    const result = await open({ multiple: true, directory: false, filters: mediaFilters })
    return toList(result as string | string[] | null)
  },

  async pickAudio(): Promise<string[]> {
    if (!isDesktop) return ['/demo/Ambient-session.flac']
    const result = await open({
      multiple: true,
      directory: false,
      filters: [
        {
          name: 'Audio',
          extensions: ['mp3', 'aac', 'flac', 'wav', 'ogg', 'm4a', 'opus']
        }
      ]
    })
    return toList(result as string | string[] | null)
  },

  async pickSubtitle(): Promise<string | null> {
    if (!isDesktop) return '/demo/sous-titres.srt'
    const result = await open({
      multiple: false,
      directory: false,
      filters: [{ name: 'Sous-titres', extensions: ['srt', 'ass', 'ssa', 'vtt'] }]
    })
    return typeof result === 'string' ? result : null
  },

  async pickDirectory(): Promise<string | null> {
    if (!isDesktop) return '/demo/Bibliothèque'
    const result = await open({ multiple: false, directory: true })
    return typeof result === 'string' ? result : null
  },

  async pickPlaylist(): Promise<string | null> {
    if (!isDesktop) return '/demo/playlist.m3u'
    const result = await open({
      multiple: false,
      directory: false,
      filters: [{ name: 'Playlists', extensions: ['m3u', 'm3u8'] }]
    })
    return typeof result === 'string' ? result : null
  },

  async savePlaylist(defaultPath: string): Promise<string | null> {
    if (!isDesktop) return defaultPath
    const result = await save({
      defaultPath,
      filters: [{ name: 'Playlists M3U', extensions: ['m3u'] }]
    })
    return typeof result === 'string' ? result : null
  },

  async saveSubtitle(defaultPath: string): Promise<string | null> {
    if (!isDesktop) return defaultPath
    const result = await save({
      defaultPath,
      filters: [{ name: 'Sous-titres SRT', extensions: ['srt'] }]
    })
    return typeof result === 'string' ? result : null
  }
}
