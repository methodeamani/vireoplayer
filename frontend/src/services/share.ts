import { openUrl } from '@tauri-apps/plugin-opener'
import { isDesktop } from './tauri'

export type ShareTarget =
  | 'system'
  | 'x'
  | 'facebook'
  | 'threads'
  | 'whatsapp'
  | 'telegram'
  | 'linkedin'
  | 'reddit'
  | 'pinterest'
  | 'email'

export interface SharePayload {
  title: string
  text: string
  url?: string
}

export const shareTargets: ShareTarget[] = [
  'system',
  'x',
  'facebook',
  'threads',
  'whatsapp',
  'telegram',
  'linkedin',
  'reddit',
  'pinterest',
  'email'
]

export function shareMessage(payload: SharePayload): string {
  return [payload.text, payload.url].filter((part) => Boolean(part)).join('\n\n')
}

function encode(value: string): string {
  return encodeURIComponent(value)
}

const FALLBACK_URL = 'https://github.com/methodeamani/vireoplayer'

function publicUrl(link: string): string {
  return /^https?:\/\//i.test(link) ? link : FALLBACK_URL
}

export function shareTargetUrl(target: ShareTarget, payload: SharePayload): string | null {
  const link = payload.url ?? ''
  const message = shareMessage(payload)
  switch (target) {
    case 'x':
      return `https://twitter.com/intent/tweet?text=${encode(message)}`
    case 'facebook':
      return `https://www.facebook.com/sharer/sharer.php?u=${encode(publicUrl(link))}&quote=${encode(message)}`
    case 'threads':
      return `https://www.threads.net/intent/post?text=${encode(message)}`
    case 'whatsapp':
      return `https://wa.me/?text=${encode(message)}`
    case 'telegram':
      return `https://t.me/share/url?url=${encode(publicUrl(link))}&text=${encode(message)}`
    case 'linkedin':
      return `https://www.linkedin.com/sharing/share-offsite/?url=${encode(publicUrl(link))}&title=${encode(payload.title)}&summary=${encode(payload.text)}`
    case 'reddit':
      return `https://www.reddit.com/submit?title=${encode(payload.title)}&text=${encode(message)}`
    case 'pinterest':
      return `https://pinterest.com/pin/create/button/?url=${encode(publicUrl(link))}&description=${encode(message)}`
    case 'email':
      return `mailto:?subject=${encode(payload.title)}&body=${encode(message)}`
    default:
      return null
  }
}

export async function copyShareMessage(payload: SharePayload): Promise<void> {
  await navigator.clipboard.writeText(shareMessage(payload))
}

export function canUseSystemShare(): boolean {
  return typeof navigator !== 'undefined' && typeof navigator.share === 'function'
}

export async function shareTo(target: ShareTarget, payload: SharePayload): Promise<void> {
  if (target === 'system') {
    if (canUseSystemShare()) {
      await navigator.share({
        title: payload.title,
        text: payload.text,
        url: payload.url
      })
      return
    }
    await copyShareMessage(payload)
    return
  }

  const url = shareTargetUrl(target, payload)
  if (!url) throw new Error(`Réseau non pris en charge : ${target}`)

  if (isDesktop) {
    await openUrl(url)
  } else {
    window.open(url, '_blank', 'noopener,noreferrer')
  }
}
