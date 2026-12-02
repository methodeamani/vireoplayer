# Backup and Restore

VireoPlayer backs up and restores the user's local data without a central server. The system is organized in three complementary phases:

1. **Encrypted local export/import** — produce a `.vireoplayer-backup` file protected by a password.
2. **Local network transfer** — send the encrypted file from one device to another via the local P2R network.
3. **Cloud connectors** — upload or retrieve the encrypted file to WebDAV, S3 or a local folder.

The produced file is always the same, regardless of phase. Only the transport changes.

## Backed-up data

A backup contains a manifest and the following data:

| Category | Content |
|---|---|
| Manifest | `version`, `createdAt`, `appVersion`, `userId`, `tables` |
| Settings | `AppSettings` (theme, language, audio, privacy…) |
| Identity | `UserIdentity` + Ed25519 private key |
| Library | roots (`library_roots`) and indexed items (`library_items`) |
| Playlists | summaries (`playlists`) and tracks (`playlist_items`) |
| History | `history` |
| Favorites | `favorites` |
| Streaming | network sources (`stream_sources`) |
| Pages / P2R | published pages, following (`following`), remote pages, likes, comments, page favorites and reports |

The identity and its private key are included to allow full account recovery on a new machine.

## Security model

- The backup password is **entered by the user** and is **never stored or transmitted**. It is only used to derive the encryption key at export or import time.
- Key derivation: **PBKDF2-HMAC-SHA256**, random 16-byte salt, **100 000 iterations**, 32-byte key.
- Authenticated encryption: **ChaCha20-Poly1305**, random 12-byte nonce.
- A wrong password or tampered file fails Poly1305 authentication: import is rejected.
- Cloud connector credentials (WebDAV user/password, S3 keys) are **encrypted at rest** with the local identity key (`data-dir/identity.key`) before storage in SQLite.
- In phase 2, only the **already encrypted** blob travels over the network; the password is entered separately on each device.

## `.vireoplayer-backup` file format

The file is a binary concatenation:

| Offset | Size | Content |
|---|---|---|
| 0 | 16 | Magic `VIREOPLAYER_BACKUP_V1` |
| 16 | 16 | PBKDF2 salt |
| 32 | 12 | ChaCha20-Poly1305 nonce |
| 44 | … | Ciphertext (JSON `BackupData` + authentication tag) |

The cleartext content is the serialized JSON of `BackupData` (`serde`, `camelCase`). Default extension and filename are `vireoplayer-backup.latest.vireoplayer-backup`.

## Phase 1 — Local export / import

- **Export**: serialize `BackupData`, encrypt with password, offer file download.
- **Import**: select a file, enter password, verify magic, decrypt and restore data.

Tauri commands: `backup_export`, `backup_import`.
Frontend service: `exportBackup`, `importBackup`, `downloadBackup`, `uploadBackup`.

## Phase 2 — Local network transfer

A device **shares** its encrypted backup in memory; another device **retrieves** it via the local P2R network, without a central server.

- Sharing loads the encrypted blob into memory (`AppState::backup_share`).
- The requester discovers peers (multicast `239.255.77.76:45877`), chooses a peer and starts retrieval.
- The protocol is **signed**:
  - `BackupPull` request: signature on `vireoplayer-backup-pull|{requestId}|{requesterId}|{requesterPublicKey}|{offset}|{timestamp}`;
  - `BackupChunk` response: `vireoplayer-backup-chunk|{requestId}|{offset}|{total}|{data}`.
- Chunking: **32 KiB** blocks, maximum size **256 MiB**, tolerated clock drift **120 s**.
- The password is entered on the receiving device, which decrypts the received blob locally.

Tauri commands: `backup_share_start`, `backup_share_stop`, `backup_share_status`, `pull_remote_backup`.
Frontend service: `shareBackupStart`, `shareBackupStop`, `shareBackupStatus`, `pullRemoteBackup`.

> The local `peer_id` is now separate from `user_id`. Signed P2R announcements carry both identifiers, allowing LAN transfer between two devices already restored on the **same account**.

## Phase 3 — Cloud connectors

The destination is stored in SQLite (table `cloud_providers`, schema v8) with encrypted credentials. Three providers are supported:

| Provider | Addressing / storage | Authentication |
|---|---|---|
| WebDAV | `{url}/vireoplayer-backup-<timestamp>.vireoplayer-backup` + alias `{url}/vireoplayer-backup.latest.vireoplayer-backup` + manifest `vireoplayer-backups.json` | HTTP Basic (if user provided) or Bearer |
| S3 | `{endpoint}/{bucket}/vireoplayer/vireoplayer-backup-<timestamp>.vireoplayer-backup` + alias `vireoplayer/vireoplayer-backup.latest.vireoplayer-backup` + manifest `vireoplayer/vireoplayer-backups.json` (path-style) | AWS SigV4 signature |
| Local | `{path}/vireoplayer-backup-<timestamp>.vireoplayer-backup` + alias `{path}/vireoplayer-backup.latest.vireoplayer-backup` | None (local folder) |

S3 details:

- **Path-style** addressing (compatible with MinIO and most S3 providers).
- **AWS SigV4** signer; signed headers `host;x-amz-content-sha256;x-amz-date`.
- Default region `us-east-1` if field empty.
- Versioned backups: `vireoplayer/vireoplayer-backup-<timestamp>.vireoplayer-backup`; the alias `vireoplayer/vireoplayer-backup.latest.vireoplayer-backup` always points to the latest backup.
- JSON manifest `vireoplayer/vireoplayer-backups.json` to list and restore available versions.
- Connection test uses `HEAD` on the object; `2xx`/`404` indicate reachable destination, `401`/`403` credential rejection.

Tauri commands: `cloud_configure`, `cloud_get_config`, `cloud_test_connection`, `cloud_upload_backup`, `cloud_download_backup`, `cloud_list_backups`, `cloud_clear`.
Frontend service: `cloudConfigure`, `cloudGetConfig`, `cloudTestConnection`, `cloudUploadBackup`, `cloudDownloadBackup`, `cloudListBackups`, `cloudClear`.

## Usage from the interface

Operations are available in **Settings**:

1. **Local backup** — export a file or restore from a file.
2. **Share on local network** — start/stop sharing the backup in memory.
3. **Receive from a device** — choose a peer and start retrieval.
4. **Cloud backup** — choose provider, enter configuration, test connection, upload, list versions, restore a version or the `latest` alias, or delete the configuration.

The backup password is requested at every export, import and cloud restore.

## Known limitations

- No network validation of LAN transfer between two distinct machines has been performed yet.
- Cloud connectors transfer only the encrypted blob; no cleartext data leaves the device.

## Verification

```bash
cd src-tauri && cargo test backup cloud peerstream
cd src-tauri && cargo test --lib
cd frontend && npx vue-tsc --noEmit
```
