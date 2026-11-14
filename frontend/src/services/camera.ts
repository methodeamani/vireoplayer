import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { command } from './tauri'

export interface CameraFrame {
  data: string
  width: number
  height: number
}

export interface CameraPreviewInfo {
  active: boolean
  width: number
  height: number
  fps: number
}

export async function startCamera(): Promise<CameraPreviewInfo> {
  return command<CameraPreviewInfo>('camera_start')
}

export async function stopCamera(): Promise<void> {
  return command<void>('camera_stop')
}

export async function onCameraFrame(
  handler: (frame: CameraFrame) => void
): Promise<UnlistenFn> {
  return listen<CameraFrame>('camera-frame', (event) => handler(event.payload))
}
