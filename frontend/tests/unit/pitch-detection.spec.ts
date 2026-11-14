import { describe, expect, it } from 'vitest'
import { detectPitch, frequencyToNote } from '../../src/composables/usePitchDetection'

function sineWave(frequency: number, sampleRate = 44100, length = 2048): Float32Array {
  const buffer = new Float32Array(length)
  for (let index = 0; index < length; index += 1) {
    buffer[index] = Math.sin((2 * Math.PI * frequency * index) / sampleRate)
  }
  return buffer
}

describe('detectPitch', () => {
  it('detects a 440 Hz sine wave', () => {
    const frequency = detectPitch(sineWave(440), 44100)
    expect(frequency).not.toBeNull()
    expect(frequency ?? 0).toBeCloseTo(440, 0)
  })

  it('detects a 220 Hz sine wave', () => {
    const frequency = detectPitch(sineWave(220), 44100)
    expect(frequency).not.toBeNull()
    expect(frequency ?? 0).toBeCloseTo(220, 0)
  })

  it('returns null for silence', () => {
    expect(detectPitch(new Float32Array(2048), 44100)).toBeNull()
  })
})

describe('frequencyToNote', () => {
  it('maps 440 Hz to A4', () => {
    expect(frequencyToNote(440)).toMatchObject({
      name: 'A',
      octave: 4,
      midi: 69,
      cents: 0
    })
  })

  it('maps 261.63 Hz to C4', () => {
    const note = frequencyToNote(261.63)
    expect(note).toMatchObject({ name: 'C', octave: 4 })
    expect(Math.abs(note?.cents ?? 100)).toBeLessThanOrEqual(1)
  })

  it('rejects invalid frequencies', () => {
    expect(frequencyToNote(0)).toBeNull()
    expect(frequencyToNote(Number.NaN)).toBeNull()
  })
})
