import type { TranscriptionSegment } from './ai'
import { aiTranscribeFile } from './ai'
import { fileService } from './files'
import { command, isDesktop } from './tauri'

function pad(value: number, size: number): string {
  return String(value).padStart(size, '0')
}

export function formatSrtTime(valueMs: number): string {
  const ms = Math.max(0, Math.floor(valueMs))
  const hours = Math.floor(ms / 3_600_000)
  const minutes = Math.floor((ms % 3_600_000) / 60_000)
  const seconds = Math.floor((ms % 60_000) / 1000)
  const millis = ms % 1000
  return `${pad(hours, 2)}:${pad(minutes, 2)}:${pad(seconds, 2)},${pad(millis, 3)}`
}

export function buildSrt(segments: TranscriptionSegment[]): string {
  return segments
    .filter((segment) => segment.text.trim())
    .map((segment) => ({ ...segment, text: segment.text.trim().replace(/\s+/g, ' ') }))
    .sort((left, right) => left.startMs - right.startMs)
    .map((segment, index) => {
      const endMs = Math.max(segment.endMs, segment.startMs + 1)
      return `${index + 1}\n${formatSrtTime(segment.startMs)} --> ${formatSrtTime(endMs)}\n${segment.text}\n`
    })
    .join('\n')
}

function defaultSubtitlePath(mediaPath: string): string {
  return mediaPath.replace(/\.[^./\\]+$/, '') + '.srt'
}

export async function generateSubtitleFile(mediaPath: string, language?: string): Promise<string | null> {
  const transcription = await aiTranscribeFile(mediaPath, language)
  const content = buildSrt(transcription.segments)
  if (!content.trim()) {
    throw new Error('no_segments')
  }

  const path = await fileService.saveSubtitle(defaultSubtitlePath(mediaPath))
  if (!path) return null

  if (isDesktop) {
    await command<void>('subtitle_save_srt', { path, content })
  }
  return path
}
