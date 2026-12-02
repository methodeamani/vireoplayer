# ADR 0002 — Encrypted Backups and Serverless Transport

- Status: accepted
- Date: 2026-11-26

## Context

VireoPlayer data (library, playlists, history, favorites, Ed25519 identity, P2R pages) lives in SQLite on the device. The user must be able to back up and restore, including on a new machine, without a mandatory account or central server, in keeping with the project's donationware and local-first spirit.

We need to reconcile:

- privacy: no cleartext data should transit;
- simplicity: a single file format for all transports;
- independence: no imposed proprietary service;
- reversibility: ability to deposit the file on user-chosen storage.

## Decision

Adopt a single `.vireoplayer-backup` file, encrypted on the application side, with three transport modes.

1. **Format and encryption** — JSON `BackupData` encrypted with **ChaCha20-Poly1305**, key derived by **PBKDF2-HMAC-SHA256** (16-byte salt, 100 000 iterations, 32-byte key), preceded by magic `VIREOPLAYER_BACKUP_V1` and the salt; 12-byte nonce stored at the start of the encrypted block. The password is never stored or transmitted.
2. **Local transport (phase 1)** — file export/import via Tauri commands.
3. **LAN transport (phase 2)** — in-memory sharing of the already encrypted blob and retrieval in 32 KiB blocks via the local P2R network, with signed Ed25519 request/response.
4. **Cloud transport (phase 3)** — WebDAV, S3 (SigV4, path-style, versioned backups and `latest` alias) or local folder. Connector credentials are encrypted at rest with the local identity key.

## Consequences

- A single format, so export/import code is reused by all three phases.
- Security rests on the user password for content, and on the local identity key for cloud credentials.
- The identity and its private key are included in the backup to allow full account recovery; the file must therefore be kept safe.
- Phase 2 identifies peers by `peer_id` and carries `user_id` in signed announcements; two devices restored on the same account can therefore transfer a backup.
- Each destination keeps timestamped backups and a `latest` alias. S3 uses a manifest `vireoplayer/vireoplayer-backups.json` to enumerate versions.
- No telemetry or central server is required; privacy remains local-first.
