import { describe, expect, it } from 'vitest'
import { buildSrt, formatSrtTime } from './subtitles'

describe('subtitles', () => {
  it('formats SRT timestamps', () => {
    expect(formatSrtTime(0)).toBe('00:00:00,000')
    expect(formatSrtTime(61_250)).toBe('00:01:01,250')
    expect(formatSrtTime(-5)).toBe('00:00:00,000')
  })

  it('builds ordered SRT blocks', () => {
    const srt = buildSrt([
      { startMs: 2000, endMs: 3000, text: 'deuxième' },
      { startMs: 0, endMs: 1000, text: 'premier' },
      { startMs: 1000, endMs: 1000, text: ' ' }
    ])

    expect(srt).toBe(
      '1\n00:00:00,000 --> 00:00:01,000\npremier\n\n' +
        '2\n00:00:02,000 --> 00:00:03,000\ndeuxième\n'
    )
  })
})
