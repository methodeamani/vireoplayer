<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue'
import { useRoute } from 'vue-router'
import { useI18n } from 'vue-i18n'
import type { UnlistenFn } from '@tauri-apps/api/event'
import { liveService } from '@/services/live'
import { buildLiveDeepLink } from '@/services/deepLink'
import { userProfileService } from '@/services/userProfile'
import { isDesktop } from '@/services/tauri'
import {
  onCameraFrame,
  startCamera,
  stopCamera,
  type CameraPreviewInfo
} from '@/services/camera'
import type { LiveSessionInfo, LiveSignalEnvelope, LiveSignalPayload } from '@/types'

type Mode = 'studio' | 'watch'
type Source = 'camera' | 'screen'

const { t } = useI18n()
const route = useRoute()

const mode = ref<Mode>('studio')
const title = ref('')
const source = ref<Source>('camera')
const localStream = ref<MediaStream | null>(null)
const preview = ref<HTMLVideoElement | null>(null)
const cameraCanvas = ref<HTMLCanvasElement | null>(null)
const session = ref<LiveSessionInfo | null>(null)
const viewerCount = ref(0)
const sessions = ref<LiveSessionInfo[]>([])
const watching = ref<LiveSessionInfo | null>(null)
const remoteStream = ref<MediaStream | null>(null)
const remoteVideo = ref<HTMLVideoElement | null>(null)
const busy = ref(false)
const errorMessage = ref('')
const statusMessage = ref('')
const sessionQr = ref('')

const broadcastPeers = new Map<string, RTCPeerConnection>()
const broadcastCandidates = new Map<string, RTCIceCandidateInit[]>()
let broadcastTimer: number | undefined
let broadcastPolling = false
let viewerPc: RTCPeerConnection | null = null
const viewerCandidates: RTCIceCandidateInit[] = []
let viewerTimer: number | undefined
let viewerPolling = false

let sessionsTimer: number | undefined

let nativeCameraUnlisten: UnlistenFn | null = null
let nativeCameraImage: HTMLImageElement | null = null
let nativeCameraDrawing = false
let nativeCameraActive = false

const desktop = isDesktop
const nativeCamera = desktop && navigator.userAgent.includes('Linux')
const rtcAvailable = typeof RTCPeerConnection !== 'undefined'
const iceServers = [
  { urls: 'stun:stun.l.google.com:19302' },
  { urls: 'stun:stun1.l.google.com:19302' }
]
const isLive = computed(() => session.value !== null)
const isWatching = computed(() => watching.value !== null)
const sessionLink = computed(() => (session.value ? buildLiveDeepLink(session.value) : ''))
const canActivateSource = computed(() => !isLive.value && !busy.value)
const statusLabel = computed(() => {
  if (isLive.value) return t('live.statusLive')
  if (isWatching.value) return t('live.connecting')
  return t('live.status')
})
const statusClass = computed(() => {
  if (isLive.value || isWatching.value) return 'text-positive'
  return 'text-grey-6'
})

function describeError(error: unknown): string {
  return error instanceof Error ? error.message : String(error)
}

function stopTracks(stream: MediaStream | null): void {
  stream?.getTracks().forEach((track) => track.stop())
}

function attachPreview(): void {
  if (preview.value && localStream.value) {
    preview.value.srcObject = localStream.value
    void preview.value.play().catch(() => undefined)
  }
}

function attachRemoteStream(): void {
  if (remoteVideo.value && remoteStream.value) {
    remoteVideo.value.srcObject = remoteStream.value
    void remoteVideo.value.play().catch(() => undefined)
  }
}

async function stopNativeCamera(): Promise<void> {
  if (nativeCameraUnlisten) {
    nativeCameraUnlisten()
    nativeCameraUnlisten = null
  }
  nativeCameraImage = null
  nativeCameraDrawing = false
  if (nativeCameraActive) {
    nativeCameraActive = false
    await stopCamera().catch(() => undefined)
  }
}

async function startNativeCamera(): Promise<MediaStream> {
  const audioStream = await navigator.mediaDevices.getUserMedia({ audio: true })
  let info: CameraPreviewInfo
  try {
    info = await startCamera()
  } catch (error) {
    stopTracks(audioStream)
    throw error
  }
  const canvas = cameraCanvas.value
  if (!canvas) {
    stopTracks(audioStream)
    await stopCamera().catch(() => undefined)
    throw new Error('canvas indisponible')
  }
  canvas.width = info.width
  canvas.height = info.height
  const context = canvas.getContext('2d')
  if (!context) {
    stopTracks(audioStream)
    await stopCamera().catch(() => undefined)
    throw new Error('canvas indisponible')
  }
  nativeCameraActive = true
  const image = new Image()
  nativeCameraImage = image
  let resolveFirstFrame: (() => void) | null = null
  const firstFrame = new Promise<void>((resolve) => {
    resolveFirstFrame = resolve
  })
  try {
    nativeCameraUnlisten = await onCameraFrame((frame) => {
      if (nativeCameraImage !== image || nativeCameraDrawing) return
      nativeCameraDrawing = true
      image.onload = () => {
        if (nativeCameraImage === image) {
          context.drawImage(image, 0, 0, canvas.width, canvas.height)
          resolveFirstFrame?.()
          resolveFirstFrame = null
        }
        nativeCameraDrawing = false
      }
      image.onerror = () => {
        nativeCameraDrawing = false
      }
      image.src = `data:image/jpeg;base64,${frame.data}`
    })
    await Promise.race([
      firstFrame,
      new Promise<never>((_, reject) =>
        window.setTimeout(() => reject(new Error('délai caméra dépassé')), 5000)
      )
    ])
    const canvasStream = canvas.captureStream(info.fps)
    return new MediaStream([
      ...canvasStream.getVideoTracks(),
      ...audioStream.getAudioTracks()
    ])
  } catch (error) {
    await stopNativeCamera()
    stopTracks(audioStream)
    throw error
  }
}

async function activateSource(): Promise<void> {
  errorMessage.value = ''
  if (!navigator.mediaDevices) {
    errorMessage.value = t('live.webrtcUnavailable')
    return
  }
  await stopSource()
  if (source.value === 'screen') {
    try {
      const stream = await navigator.mediaDevices.getDisplayMedia({ video: true, audio: true })
      localStream.value = stream
      await nextTick()
      attachPreview()
    } catch {
      errorMessage.value = t('live.screenError')
    }
    return
  }
  if (nativeCamera) {
    try {
      const stream = await startNativeCamera()
      localStream.value = stream
      await nextTick()
      attachPreview()
      return
    } catch (error) {
      console.warn('capture caméra native indisponible, repli sur getUserMedia', error)
      await stopNativeCamera()
    }
  }
  try {
    const stream = await navigator.mediaDevices.getUserMedia({
      video: { width: { ideal: 1280 }, height: { ideal: 720 } },
      audio: true
    })
    localStream.value = stream
    await nextTick()
    attachPreview()
  } catch {
    errorMessage.value = t('live.cameraError')
  }
}

async function stopSource(): Promise<void> {
  await stopNativeCamera()
  stopTracks(localStream.value)
  localStream.value = null
  if (preview.value) preview.value.srcObject = null
}

function sendSignal(targetId: string, payload: LiveSignalPayload): void {
  if (!session.value) return
  void liveService.sendSignal(targetId, session.value.sessionId, payload).catch(() => undefined)
}

function queueBroadcastCandidate(viewerId: string, candidate: RTCIceCandidateInit): void {
  const queue = broadcastCandidates.get(viewerId) ?? []
  queue.push(candidate)
  broadcastCandidates.set(viewerId, queue)
}

async function addBroadcastCandidate(
  viewerId: string,
  payload: Extract<LiveSignalPayload, { type: 'iceCandidate' }>
): Promise<void> {
  const pc = broadcastPeers.get(viewerId)
  if (!pc) return
  const candidate: RTCIceCandidateInit = {
    candidate: payload.candidate,
    sdpMid: payload.sdpMid,
    sdpMLineIndex: payload.sdpMlineIndex
  }
  if (!pc.remoteDescription) {
    queueBroadcastCandidate(viewerId, candidate)
    return
  }
  await pc.addIceCandidate(candidate).catch(() => undefined)
}

async function flushBroadcastCandidates(viewerId: string, pc: RTCPeerConnection): Promise<void> {
  const queue = broadcastCandidates.get(viewerId) ?? []
  broadcastCandidates.delete(viewerId)
  for (const candidate of queue) {
    await pc.addIceCandidate(candidate).catch(() => undefined)
  }
}

async function handleViewerOffer(viewerId: string, sdp: string): Promise<void> {
  let pc = broadcastPeers.get(viewerId)
  if (!pc) {
    pc = new RTCPeerConnection({ iceServers })
    broadcastPeers.set(viewerId, pc)
    const stream = localStream.value
    if (stream) {
      for (const track of stream.getTracks()) pc.addTrack(track, stream)
    }
    pc.onicecandidate = (event) => {
      if (!event.candidate) return
      sendSignal(viewerId, {
        type: 'iceCandidate',
        candidate: event.candidate.candidate,
        sdpMid: event.candidate.sdpMid ?? '',
        sdpMlineIndex: event.candidate.sdpMLineIndex ?? 0
      })
    }
    pc.onconnectionstatechange = () => {
      if (pc && (pc.connectionState === 'failed' || pc.connectionState === 'closed')) {
        pc.close()
        broadcastPeers.delete(viewerId)
        broadcastCandidates.delete(viewerId)
      }
    }
  }
  await pc.setRemoteDescription({ type: 'offer', sdp })
  await flushBroadcastCandidates(viewerId, pc)
  const answer = await pc.createAnswer()
  await pc.setLocalDescription(answer)
  sendSignal(viewerId, { type: 'answer', sdp: answer.sdp ?? '' })
}

async function handleBroadcastSignal(signal: LiveSignalEnvelope): Promise<void> {
  if (signal.payload.type === 'offer') {
    await handleViewerOffer(signal.fromId, signal.payload.sdp)
  } else if (signal.payload.type === 'iceCandidate') {
    await addBroadcastCandidate(signal.fromId, signal.payload)
  }
}

async function pollBroadcast(): Promise<void> {
  if (!session.value || broadcastPolling) return
  broadcastPolling = true
  try {
    const current = session.value
    const signals = await liveService.pollSignals(current.sessionId)
    for (const signal of signals) await handleBroadcastSignal(signal)
    const status = await liveService.sessionStatus(current.sessionId)
    if (status) viewerCount.value = status.viewerCount
  } catch {
    errorMessage.value = t('live.disconnected')
  } finally {
    broadcastPolling = false
  }
}

function startBroadcastPolling(): void {
  if (broadcastTimer) return
  broadcastTimer = window.setInterval(() => void pollBroadcast(), 600)
}

function stopBroadcastPolling(): void {
  if (broadcastTimer) {
    window.clearInterval(broadcastTimer)
    broadcastTimer = undefined
  }
  broadcastPolling = false
}

async function startBroadcast(): Promise<void> {
  if (isLive.value || busy.value) return
  errorMessage.value = ''
  if (!title.value.trim()) {
    errorMessage.value = t('live.titleRequired')
    return
  }
  if (!rtcAvailable) {
    errorMessage.value = t('live.webrtcUnavailable')
    return
  }
  busy.value = true
  try {
    if (!localStream.value) await activateSource()
    if (!localStream.value) {
      errorMessage.value = t('live.sourceRequired')
      return
    }
    session.value = await liveService.createSession(title.value.trim())
    viewerCount.value = 0
    statusMessage.value = t('live.started')
    startBroadcastPolling()
  } catch (error) {
    errorMessage.value = describeError(error)
  } finally {
    busy.value = false
  }
}

async function stopBroadcast(): Promise<void> {
  if (busy.value) return
  busy.value = true
  stopBroadcastPolling()
  for (const pc of broadcastPeers.values()) pc.close()
  broadcastPeers.clear()
  broadcastCandidates.clear()
  const current = session.value
  session.value = null
  viewerCount.value = 0
  statusMessage.value = t('live.stopped')
  try {
    if (current) await liveService.stopSession(current.sessionId)
  } catch (error) {
    errorMessage.value = describeError(error)
  } finally {
    busy.value = false
  }
}

async function refreshSessions(): Promise<void> {
  if (!desktop) return
  busy.value = true
  try {
    sessions.value = await liveService.listSessions()
  } catch (error) {
    errorMessage.value = describeError(error)
  } finally {
    busy.value = false
  }
}

async function watchSession(target: LiveSessionInfo): Promise<void> {
  errorMessage.value = ''
  if (!rtcAvailable) {
    errorMessage.value = t('live.webrtcUnavailable')
    return
  }
  busy.value = true
  try {
    const joined = await liveService.joinSession(target.sessionId, target.broadcasterId)
    watching.value = joined
    statusMessage.value = t('live.connecting')
    await nextTick()
    const pc = new RTCPeerConnection({ iceServers })
    viewerPc = pc
    viewerCandidates.length = 0
    pc.addTransceiver('video', { direction: 'recvonly' })
    pc.addTransceiver('audio', { direction: 'recvonly' })
    pc.onicecandidate = (event) => {
      if (!event.candidate) return
      void liveService
        .sendSignal(joined.broadcasterId, joined.sessionId, {
          type: 'iceCandidate',
          candidate: event.candidate.candidate,
          sdpMid: event.candidate.sdpMid ?? '',
          sdpMlineIndex: event.candidate.sdpMLineIndex ?? 0
        })
        .catch(() => undefined)
    }
    pc.ontrack = (event) => {
      remoteStream.value = event.streams[0] ?? new MediaStream([event.track])
      attachRemoteStream()
    }
    pc.onconnectionstatechange = () => {
      if (pc.connectionState === 'disconnected' || pc.connectionState === 'failed') {
        statusMessage.value = t('live.disconnected')
      }
    }
    const offer = await pc.createOffer()
    await pc.setLocalDescription(offer)
    await liveService.sendSignal(joined.broadcasterId, joined.sessionId, {
      type: 'offer',
      sdp: offer.sdp ?? ''
    })
    startViewerPolling()
  } catch (error) {
    errorMessage.value = describeError(error)
    await leaveSession(false)
  } finally {
    busy.value = false
  }
}

async function addViewerCandidate(
  payload: Extract<LiveSignalPayload, { type: 'iceCandidate' }>
): Promise<void> {
  if (!viewerPc) return
  const candidate: RTCIceCandidateInit = {
    candidate: payload.candidate,
    sdpMid: payload.sdpMid,
    sdpMLineIndex: payload.sdpMlineIndex
  }
  if (!viewerPc.remoteDescription) {
    viewerCandidates.push(candidate)
    return
  }
  await viewerPc.addIceCandidate(candidate).catch(() => undefined)
}

async function flushViewerCandidates(): Promise<void> {
  if (!viewerPc) return
  while (viewerCandidates.length > 0) {
    const candidate = viewerCandidates.shift()
    if (candidate) await viewerPc.addIceCandidate(candidate).catch(() => undefined)
  }
}

async function pollViewer(): Promise<void> {
  if (!watching.value || viewerPolling) return
  viewerPolling = true
  try {
    const current = watching.value
    const signals = await liveService.pollSignals(current.sessionId)
    for (const signal of signals) {
      if (!viewerPc) continue
      if (signal.payload.type === 'answer') {
        await viewerPc.setRemoteDescription({ type: 'answer', sdp: signal.payload.sdp })
        await flushViewerCandidates()
        statusMessage.value = t('live.statusLive')
      } else if (signal.payload.type === 'iceCandidate') {
        await addViewerCandidate(signal.payload)
      }
    }
  } catch {
    statusMessage.value = t('live.waiting')
  } finally {
    viewerPolling = false
  }
}

function startViewerPolling(): void {
  if (viewerTimer) return
  viewerTimer = window.setInterval(() => void pollViewer(), 600)
}

function stopViewerPolling(): void {
  if (viewerTimer) {
    window.clearInterval(viewerTimer)
    viewerTimer = undefined
  }
  viewerPolling = false
}

async function leaveSession(notify = true): Promise<void> {
  stopViewerPolling()
  viewerPc?.close()
  viewerPc = null
  viewerCandidates.length = 0
  remoteStream.value = null
  if (remoteVideo.value) remoteVideo.value.srcObject = null
  watching.value = null
  statusMessage.value = notify ? t('live.left') : ''
  // Un spectateur qui quitte NE DOIT PAS arrêter la diffusion (stopSession)
}

async function copySessionLink(): Promise<void> {
  if (!sessionLink.value) return
  try {
    await navigator.clipboard.writeText(sessionLink.value)
    statusMessage.value = t('live.linkCopied')
  } catch {
    errorMessage.value = t('live.copyFailed')
  }
}

async function joinDeepLinkedSession(): Promise<void> {
  const sessionId = typeof route.query.session === 'string' ? route.query.session : ''
  if (!sessionId || isWatching.value || busy.value) return
  const broadcasterId =
    typeof route.query.broadcaster === 'string' ? route.query.broadcaster : ''
  if (!broadcasterId) {
    errorMessage.value = t('live.linkInvalid')
    return
  }
  if (mode.value !== 'watch') {
    mode.value = 'watch'
    await nextTick()
  }
  const title = typeof route.query.title === 'string' ? route.query.title : sessionId
  await watchSession({
    sessionId,
    broadcasterId,
    broadcasterName: title,
    title,
    createdAt: '',
    viewerCount: 0
  })
}

function startSessionsAutoRefresh(): void {
  if (sessionsTimer) return
  sessionsTimer = window.setInterval(() => {
    if (mode.value === 'watch' && !busy.value) void refreshSessions()
  }, 15000)
}

function stopSessionsAutoRefresh(): void {
  if (sessionsTimer) {
    window.clearInterval(sessionsTimer)
    sessionsTimer = undefined
  }
}

function switchMode(next: Mode): void {
  mode.value = next
  errorMessage.value = ''
  if (next === 'watch') {
    void refreshSessions()
    startSessionsAutoRefresh()
  } else {
    stopSessionsAutoRefresh()
  }
}

watch(source, () => {
  if (localStream.value) void activateSource()
})

watch(mode, (next) => {
  if (next === 'watch') void refreshSessions()
})

watch(remoteVideo, attachRemoteStream)

watch(
  sessionLink,
  async (link) => {
    sessionQr.value = link ? await userProfileService.qrCode(link) : ''
  },
  { immediate: true }
)

watch(
  () => route.query.session,
  () => {
    void joinDeepLinkedSession()
  }
)

onMounted(async () => {
  if (!rtcAvailable) errorMessage.value = t('live.webrtcUnavailable')
  await joinDeepLinkedSession()
})

onUnmounted(() => {
  stopBroadcastPolling()
  stopViewerPolling()
  for (const pc of broadcastPeers.values()) pc.close()
  broadcastPeers.clear()
  viewerPc?.close()
  viewerPc = null
  // Ne PAS appeler stopSession pour un spectateur (ça arrêterait le direct)
  void stopSource()
  remoteStream.value = null
})
</script>

<template>
  <div class="page">
    <div class="page-head">
      <div>
        <h2>{{ t('live.title') }}</h2>
        <p>{{ t('live.subtitle') }}</p>
      </div>
      <span class="stat-pill" :class="statusClass">{{ statusLabel }}</span>
    </div>

    <div v-if="errorMessage" class="notice negative">
      <q-icon name="error" />
      <span>{{ errorMessage }}</span>
    </div>

    <div v-else-if="statusMessage" class="notice info">
      <q-icon name="info" />
      <span>{{ statusMessage }}</span>
    </div>

    <div v-if="!desktop" class="notice warning">
      <q-icon name="desktop_windows" />
      <span>{{ t('live.desktopOnly') }}</span>
    </div>

    <div class="q-mb-md">
      <q-btn-toggle
        :model-value="mode"
        no-caps
        unelevated
        toggle-color="primary"
        color="grey-9"
        text-color="white"
        :options="[
          { label: t('live.modeStudio'), value: 'studio', icon: 'videocam' },
          { label: t('live.modeWatch'), value: 'watch', icon: 'live_tv' }
        ]"
        @update:model-value="(value) => switchMode(value as Mode)"
      />
    </div>

    <template v-if="mode === 'studio'">
      <section class="panel panel-pad">
        <div class="section-title">
          <h3>{{ t('live.studio') }}</h3>
          <q-icon name="sensors" :color="isLive ? 'positive' : 'primary'" />
        </div>

        <div class="controls-row">
          <q-input
            outlined
            dense
            v-model="title"
            :label="t('live.titleLabel')"
            :placeholder="t('live.titlePlaceholder')"
            :disable="isLive || busy"
            maxlength="120"
            counter
            style="min-width: 260px; flex: 1"
          />
          <q-btn-toggle
            v-model="source"
            no-caps
            unelevated
            toggle-color="primary"
            color="grey-9"
            text-color="white"
            :disable="isLive || busy"
            :options="[
              { label: t('live.camera'), value: 'camera', icon: 'videocam' },
              { label: t('live.screen'), value: 'screen', icon: 'monitor' }
            ]"
          />
        </div>

        <div class="live-stage q-mt-md">
          <video ref="preview" autoplay muted playsinline class="live-video"></video>
          <canvas
            ref="cameraCanvas"
            class="camera-canvas"
            width="640"
            height="480"
            aria-hidden="true"
          ></canvas>
          <div v-if="!localStream" class="live-placeholder">
            <q-icon name="videocam_off" size="42px" />
            <span>{{ t('live.preview') }}</span>
          </div>
          <span v-if="isLive" class="live-badge">
            <q-icon name="fiber_manual_record" /> {{ t('live.statusLive') }}
          </span>
        </div>

        <div class="controls-row q-mt-md">
          <q-btn
            outline
            no-caps
            icon="videocam"
            :label="localStream ? t('live.stopSource') : t('live.activateSource')"
            color="primary"
            :disable="!canActivateSource || !desktop"
            @click="localStream ? stopSource() : activateSource()"
          />
          <q-btn
            unelevated
            no-caps
            icon="podcasts"
            :label="t('live.start')"
            color="primary"
            text-color="dark"
            :loading="busy"
            :disable="isLive || busy || !desktop"
            @click="startBroadcast"
          />
          <q-btn
            outline
            no-caps
            icon="stop_circle"
            :label="t('live.stop')"
            color="negative"
            :loading="busy"
            :disable="!isLive || busy"
            @click="stopBroadcast"
          />
        </div>
      </section>

      <section v-if="isLive && session" class="panel panel-pad">
        <div class="section-title">
          <h3>{{ session.title }}</h3>
          <q-icon name="groups" color="primary" />
        </div>
        <div class="q-gutter-sm">
          <div class="list-row">
            <q-icon name="person" color="primary" />
            <div class="body">
              <strong>{{ t('live.broadcaster') }}</strong>
              <span>{{ session.broadcasterName }}</span>
            </div>
          </div>
          <div class="list-row">
            <q-icon name="visibility" color="primary" />
            <div class="body">
              <strong>{{ t('live.viewers', { count: viewerCount }) }}</strong>
            </div>
          </div>
          <div class="list-row">
            <q-icon name="fingerprint" color="primary" />
            <div class="body">
              <strong>{{ t('live.session') }}</strong>
              <span class="text-caption">{{ session.sessionId }}</span>
            </div>
            <q-btn
              flat
              round
              dense
              icon="content_copy"
              color="primary"
              :aria-label="t('live.copyLink')"
              @click="copySessionLink"
            >
              <q-tooltip>{{ t('live.copyLink') }}</q-tooltip>
            </q-btn>
          </div>
          </div>
          <div v-if="sessionQr" class="live-qr q-mt-md">
            <img :src="sessionQr" :alt="t('live.qr')" />
            <span>{{ t('live.qrHint') }}</span>
          </div>
          <div class="notice info q-mt-md">
            <q-icon name="lock" />
            <span>{{ t('live.lanNote') }}</span>
          </div>
      </section>
    </template>

    <template v-else>
      <section class="panel panel-pad">
        <div class="section-title">
          <h3>{{ t('live.watch') }}</h3>
          <q-btn
            flat
            dense
            no-caps
            icon="refresh"
            :label="t('live.refresh')"
            :loading="busy"
            :disable="!desktop"
            @click="refreshSessions"
          />
        </div>

        <div v-if="isWatching && watching" class="q-mt-sm">
          <div class="live-stage">
            <video ref="remoteVideo" autoplay playsinline class="live-video"></video>
            <div v-if="!remoteStream" class="live-placeholder">
              <q-spinner color="primary" size="42px" />
              <span>{{ statusMessage || t('live.connecting') }}</span>
            </div>
            <span class="live-badge">
              <q-icon name="fiber_manual_record" /> {{ t('live.statusLive') }}
            </span>
          </div>
          <div class="controls-row q-mt-md">
            <div class="body">
              <strong>{{ watching.title }}</strong>
              <span>{{ watching.broadcasterName }}</span>
            </div>
            <q-btn
              outline
              no-caps
              icon="logout"
              :label="t('live.leave')"
              color="negative"
              @click="leaveSession()"
            />
          </div>
        </div>

        <div v-else-if="sessions.length > 0" class="q-mt-sm">
          <div v-for="item in sessions" :key="item.sessionId" class="list-row">
            <q-icon name="live_tv" color="primary" />
            <div class="body">
              <strong>{{ item.title }}</strong>
              <span>{{ item.broadcasterName }} · {{ t('live.viewers', { count: item.viewerCount }) }}</span>
            </div>
            <q-btn
              unelevated
              no-caps
              icon="play_arrow"
              :label="t('live.watchAction')"
              color="primary"
              text-color="dark"
              :loading="busy"
              :disable="!desktop || busy"
              @click="watchSession(item)"
            />
          </div>
        </div>

        <div v-else class="empty-state">
          <q-icon name="live_tv" />
          <strong>{{ t('live.noSessions') }}</strong>
          <q-btn
            outline
            no-caps
            icon="refresh"
            :label="t('live.refresh')"
            color="primary"
            :loading="busy"
            :disable="!desktop"
            @click="refreshSessions"
          />
        </div>
      </section>
    </template>

    <section class="panel panel-pad">
      <div class="notice info">
        <q-icon name="info" />
        <span>{{ t('live.notice') }}</span>
      </div>
    </section>
  </div>
</template>

<style scoped>
.live-stage {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;
  min-height: 260px;
  border-radius: 14px;
  overflow: hidden;
  background: #0b0f14;
  border: 1px solid rgba(255, 255, 255, 0.08);
}

.live-video {
  width: 100%;
  max-height: 520px;
  background: #000;
}

.camera-canvas {
  display: none;
}

.live-placeholder {
  position: absolute;
  inset: 0;
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  align-items: center;
  justify-content: center;
  color: #8a94a6;
  pointer-events: none;
}

.live-badge {
  position: absolute;
  top: 0.75rem;
  left: 0.75rem;
  display: inline-flex;
  align-items: center;
  gap: 0.35rem;
  padding: 0.2rem 0.6rem;
  border-radius: 999px;
  background: rgba(0, 0, 0, 0.65);
  color: #ff5252;
  font-size: 0.75rem;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.04em;
}

.live-qr {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.4rem;
  color: #8a94a6;
  font-size: 0.8rem;
}

.live-qr img {
  width: 132px;
  height: 132px;
  padding: 8px;
  border-radius: 10px;
  background: #fff;
}
</style>
