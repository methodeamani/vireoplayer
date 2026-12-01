import { command } from './tauri'

export type CloudProvider = 'webdav' | 's3' | 'local'

export interface WebDavDestination {
  provider: 'webdav'
  url: string
  username: string
  password: string
}

export interface S3Destination {
  provider: 's3'
  endpoint: string
  bucket: string
  region: string
  accessKey: string
  secretKey: string
}

export interface LocalDestination {
  provider: 'local'
  path: string
}

export type CloudDestination = WebDavDestination | S3Destination | LocalDestination

export interface CloudBackupInfo {
  name: string
  size: number
  updatedAt: string
}

export async function cloudConfigure(destination: CloudDestination): Promise<void> {
  await command<void>('cloud_configure', { destination })
}

export async function cloudGetConfig(): Promise<CloudDestination | null> {
  return await command<CloudDestination | null>('cloud_get_config')
}

export async function cloudTestConnection(): Promise<void> {
  await command<void>('cloud_test_connection')
}

export async function cloudUploadBackup(password: string): Promise<void> {
  await command<void>('cloud_upload_backup', { password })
}

export async function cloudDownloadBackup(password: string, name?: string): Promise<void> {
  await command<void>('cloud_download_backup', { password, name: name ?? null })
}

export async function cloudListBackups(): Promise<CloudBackupInfo[]> {
  return await command<CloudBackupInfo[]>('cloud_list_backups')
}

export async function cloudClear(): Promise<void> {
  await command<void>('cloud_clear')
}
