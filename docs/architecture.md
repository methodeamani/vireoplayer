# Architecture

## Overview

VireoPlayer strictly separates the interface, application logic and media engine.

```
┌─────────────────────────────────────────────────────────────┐
│ Frontend Vue 3 / Quasar / Pinia                             │
│ Screens, controls, playlists, library, settings             │
└───────────────────────────┬─────────────────────────────────┘
                            │ Tauri commands (typed IPC)
┌───────────────────────────▼─────────────────────────────────┐
│ Tauri 2 / Rust Application                                  │
│ Commands, state, SQLite, files, orchestration               │
└───────────────────────────┬─────────────────────────────────┘
                            │ Safe Rust API
┌───────────────────────────▼─────────────────────────────────┐
│ libvlc_bridge (native crate, dynamic loading)               │
│ Instances, media, playback, tracks, native surface          │
└───────────────────────────┬─────────────────────────────────┘
                            │ C FFI
┌───────────────────────────▼─────────────────────────────────┐
│ libVLC 3 + plugins                                          │
└─────────────────────────────────────────────────────────────┘
```

## Dependency rules

- `frontend/` knows only the Tauri commands exposed in `frontend/src/services/`.
- `src-tauri/src/commands/` validates inputs then delegates to business modules.
- `src-tauri/src/media/` exposes an `EngineManager` abstraction; the frontend never sees libVLC.
- `src-tauri/native/libvlc_bridge/` is the only crate containing libVLC FFI pointers.
- The bridge can be swapped for another engine (libmpv) without rewriting the interface.

## Native video rendering

Video rendering does not go through the webview. The chosen strategy is a native surface:

- Windows: child HWND of the Tauri window, passed via `libvlc_media_player_set_hwnd`.
- Linux/X11: window XID, passed via `libvlc_media_player_set_xwindow`.
- Wayland: not supported by this first implementation; the application must be launched with `GDK_BACKEND=x11` during the prototype. A dedicated strategy will be decided after testing.

The current foundation exposes `attach_video_surface` and applies the surface to the Tauri window. The Phase 0 prototype must validate a **dedicated child surface** so that video does not overlap UI controls. This is the blocking technical point before any functional extension.

## Local data

SQLite stores settings, playlists, history, favorites, library roots, indexed items, network sources and cloud connector configuration. The file is placed in the application data directory provided by Tauri (`vireoplayer.sqlite3`).

Exportable preferences can be serialized as JSON. Playlists import and export as M3U.

## Backup and restore

The `backup.rs` module serializes data into `BackupData`, encrypts it with a user password (ChaCha20-Poly1305, key derived by PBKDF2-HMAC-SHA256) and produces a single `.vireoplayer-backup` file. Three transports reuse this same file:

- **local**: file export/import (commands `backup_export` / `backup_import`);
- **local network**: in-memory sharing of the encrypted blob and signed block retrieval via P2R (`peerstream`);
- **cloud**: WebDAV, S3 (SigV4, path-style) or local folder, with credentials encrypted at rest by the local identity key.

The backup password is never stored or transmitted. The format and commands are detailed in [backup.md](backup.md).

## Engine

`EngineManager` holds:

- a single libVLC instance and player;
- the current media and its native surface;
- volume, mute state and speed;
- engine availability state.

All operations are serialized by a `Mutex`. FFI handles are explicitly `Send` at the bridge level, but must only be manipulated under this lock.

## Security

- Paths and URLs are validated before reaching the engine.
- Tauri commands are limited to permissions declared in `src-tauri/capabilities/default.json`.
- No shell command is built from user input.
- Backups are end-to-end encrypted with a user password; cloud credentials are encrypted at rest; no telemetry, no account, no library collection.
