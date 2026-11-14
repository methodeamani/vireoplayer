import { onScopeDispose, ref } from 'vue'

export interface DetectedNote {
  name: string
  octave: number
  midi: number
  cents: number
  frequency: number
}

export type MicrophoneError = 'unsupported' | 'permission' | 'notFound' | 'generic'

const NOTE_NAMES = ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#', 'B']
const MIN_FREQUENCY = 70
const MAX_FREQUENCY = 1200

export function midiToLabel(midi: number): string {
  const name = NOTE_NAMES[((midi % 12) + 12) % 12]
  const octave = Math.floor(midi / 12) - 1
  return `${name}${octave}`
}

export function frequencyToNote(frequency: number): DetectedNote | null {
  if (!Number.isFinite(frequency) || frequency <= 0) return null
  const midiFloat = 69 + 12 * Math.log2(frequency / 440)
  const midi = Math.round(midiFloat)
  const cents = Math.round((midiFloat - midi) * 100)
  return {
    name: NOTE_NAMES[((midi % 12) + 12) % 12],
    octave: Math.floor(midi / 12) - 1,
    midi,
    cents,
    frequency
  }
}

function rms(buffer: Float32Array): number {
  let sum = 0
  for (let index = 0; index < buffer.length; index += 1) {
    sum += buffer[index] * buffer[index]
  }
  return Math.sqrt(sum / buffer.length)
}

export function detectPitch(buffer: Float32Array, sampleRate: number): number | null {
  if (buffer.length < 2 || sampleRate <= 0) return null
  if (rms(buffer) < 0.008) return null

  const minLag = Math.max(2, Math.floor(sampleRate / MAX_FREQUENCY))
  const maxLag = Math.min(buffer.length - 1, Math.ceil(sampleRate / MIN_FREQUENCY))
  if (maxLag <= minLag) return null

  const difference = new Float32Array(maxLag + 1)
  for (let lag = 1; lag <= maxLag; lag += 1) {
    let sum = 0
    for (let index = 0; index < buffer.length - lag; index += 1) {
      const delta = buffer[index] - buffer[index + lag]
      sum += delta * delta
    }
    difference[lag] = sum
  }

  const normalized = new Float32Array(maxLag + 1)
  normalized[0] = 1
  let runningSum = 0
  for (let lag = 1; lag <= maxLag; lag += 1) {
    runningSum += difference[lag]
    normalized[lag] = runningSum === 0 ? 1 : (difference[lag] * lag) / runningSum
  }

  const threshold = 0.15
  let bestLag = -1
  for (let lag = minLag; lag <= maxLag; lag += 1) {
    if (normalized[lag] < threshold) {
      while (lag + 1 <= maxLag && normalized[lag + 1] < normalized[lag]) lag += 1
      bestLag = lag
      break
    }
  }

  if (bestLag < 0) {
    let minimum = Number.POSITIVE_INFINITY
    for (let lag = minLag; lag <= maxLag; lag += 1) {
      if (normalized[lag] < minimum) {
        minimum = normalized[lag]
        bestLag = lag
      }
    }
    if (bestLag < 0 || minimum > 0.5) return null
  }

  const left = normalized[bestLag - 1] ?? normalized[bestLag]
  const center = normalized[bestLag]
  const right = normalized[bestLag + 1] ?? normalized[bestLag]
  const denominator = 2 * (2 * center - left - right)
  const offset = denominator === 0 ? 0 : (right - left) / denominator
  const refinedLag = bestLag + Math.max(-0.5, Math.min(0.5, offset))
  const frequency = sampleRate / refinedLag
  if (frequency < MIN_FREQUENCY || frequency > MAX_FREQUENCY) return null
  return frequency
}

function describeError(error: unknown): MicrophoneError {
  if (error instanceof DOMException) {
    if (error.name === 'NotAllowedError' || error.name === 'SecurityError') return 'permission'
    if (error.name === 'NotFoundError' || error.name === 'OverconstrainedError') return 'notFound'
  }
  if (!navigator.mediaDevices?.getUserMedia) return 'unsupported'
  return 'generic'
}

export function usePitchDetection() {
  const active = ref(false)
  const starting = ref(false)
  const frequency = ref<number | null>(null)
  const note = ref<DetectedNote | null>(null)
  const volume = ref(0)
  const error = ref<MicrophoneError | null>(null)
  const errorDetail = ref<string | null>(null)
  const lowest = ref<DetectedNote | null>(null)
  const highest = ref<DetectedNote | null>(null)

  let stream: MediaStream | null = null
  let context: AudioContext | null = null
  let analyser: AnalyserNode | null = null
  let source: MediaStreamAudioSourceNode | null = null
  let buffer: Float32Array<ArrayBuffer> | null = null
  let frame = 0
  let lastDetection = 0

  function updateStats(value: DetectedNote): void {
    if (!lowest.value || value.midi < lowest.value.midi) lowest.value = value
    if (!highest.value || value.midi > highest.value.midi) highest.value = value
  }

  function resetStats(): void {
    lowest.value = null
    highest.value = null
  }

  function clearReadings(): void {
    frequency.value = null
    note.value = null
    volume.value = 0
  }

  function loop(now: number): void {
    if (!active.value || !analyser || !context || !buffer) return
    frame = requestAnimationFrame(loop)
    if (now - lastDetection < 33) return
    lastDetection = now

    analyser.getFloatTimeDomainData(buffer)
    const level = rms(buffer)
    volume.value = Math.min(1, level * 8)
    if (level < 0.008) {
      frequency.value = null
      note.value = null
      return
    }

    const detected = detectPitch(buffer, context.sampleRate)
    if (detected === null) {
      frequency.value = null
      note.value = null
      return
    }

    frequency.value = detected
    const info = frequencyToNote(detected)
    note.value = info
    if (info) updateStats(info)
  }

  async function stop(): Promise<void> {
    active.value = false
    if (frame) {
      cancelAnimationFrame(frame)
      frame = 0
    }
    if (source) {
      source.disconnect()
      source = null
    }
    if (analyser) {
      analyser.disconnect()
      analyser = null
    }
    if (stream) {
      stream.getTracks().forEach((track) => track.stop())
      stream = null
    }
    if (context) {
      const closing = context
      context = null
      await closing.close().catch(() => undefined)
    }
    buffer = null
    clearReadings()
  }

  async function start(): Promise<void> {
    if (active.value || starting.value) return
    starting.value = true
    error.value = null
    errorDetail.value = null

    if (!navigator.mediaDevices?.getUserMedia) {
      error.value = 'unsupported'
      starting.value = false
      return
    }

    try {
      stream = await navigator.mediaDevices.getUserMedia({
        audio: {
          echoCancellation: false,
          noiseSuppression: false,
          autoGainControl: false
        }
      })
      context = new AudioContext()
      await context.resume()
      source = context.createMediaStreamSource(stream)
      analyser = context.createAnalyser()
      analyser.fftSize = 2048
      analyser.smoothingTimeConstant = 0
      buffer = new Float32Array(analyser.fftSize)
      source.connect(analyser)
      active.value = true
      lastDetection = 0
      frame = requestAnimationFrame(loop)
    } catch (caught) {
      error.value = describeError(caught)
      errorDetail.value = caught instanceof Error ? caught.message : String(caught)
      await stop()
    } finally {
      starting.value = false
    }
  }

  onScopeDispose(() => {
    void stop()
  })

  return {
    active,
    starting,
    frequency,
    note,
    volume,
    error,
    errorDetail,
    lowest,
    highest,
    start,
    stop,
    resetStats
  }
}
