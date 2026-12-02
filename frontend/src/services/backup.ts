import { invoke } from '@tauri-apps/api/core'

export interface BackupManifest {
  version: number
  createdAt: string
  appVersion: string
  userId: string
  tables: string[]
}

export interface BackupData {
  manifest: BackupManifest
  settings: any
  identity: any
  libraryRoots: any[]
  libraryItems: any[]
  playlists: any[]
  playlistItems: any[]
  history: any[]
  favorites: any[]
  streamSources: any[]
  userPages: any[]
  following: any[]
  remotePages: any[]
  pageLikes: any[]
  pageComments: any[]
  pageBookmarks: any[]
  pageReports: any[]
}

export async function exportBackup(password: string): Promise<Uint8Array> {
  return await invoke('backup_export', { password }) as Uint8Array
}

export async function importBackup(password: string, data: Uint8Array): Promise<void> {
  await invoke('backup_import', { password, data })
}

export async function downloadBackup(password: string): Promise<void> {
  const data = await exportBackup(password)
  const blob = new Blob([data.buffer as ArrayBuffer], { type: 'application/octet-stream' })
  const url = URL.createObjectURL(blob)
  const a = document.createElement('a')
  const date = new Date().toISOString().split('T')[0]
  a.href = url
  a.download = `vireoplayer-backup-${date}.vireoplayer-backup`
  document.body.appendChild(a)
  a.click()
  document.body.removeChild(a)
  URL.revokeObjectURL(url)
}

export async function uploadBackup(password: string, file: File): Promise<void> {
  const arrayBuffer = await file.arrayBuffer()
  const data = new Uint8Array(arrayBuffer)
  await importBackup(password, data)
}

export interface BackupShareStatus {
  active: boolean
  size: number
}

export async function shareBackupStart(password: string): Promise<number> {
  return await invoke('backup_share_start', { password }) as number
}

export async function shareBackupStop(): Promise<void> {
  await invoke('backup_share_stop')
}

export async function shareBackupStatus(): Promise<BackupShareStatus> {
  return await invoke('backup_share_status') as BackupShareStatus
}

export async function pullRemoteBackup(peerId: string, password: string): Promise<void> {
  await invoke('pull_remote_backup', { peerId, password })
}