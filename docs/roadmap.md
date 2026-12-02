# Roadmap

## Phase 0 — Scoping and technical validation
- [x] Provisional name and repository structure.
- [x] Vue 3 / Quasar / Tauri 2 foundation.
- [x] Dynamic libVLC bridge.
- [x] Native Windows/X11 surface exposed.
- [ ] Video prototype validated on Linux and Windows.
- [ ] libVLC / libmpv comparison documented.
- [ ] Dependency and license registry.
- [ ] Mockups validated.

## Phase 1 — Player foundation (MVP)
- [x] File opening and drag-and-drop.
- [x] Play, pause, stop, position, volume.
- [x] Basic keyboard shortcuts.
- [x] Fullscreen.
- [ ] Complete playback error handling.
- [ ] Engine unit and integration tests.

## Phase 2 — Subtitles and playlists
- [x] Playlist schema and commands.
- [x] M3U import/export.
- [x] External subtitle loading (bridge).
- [x] Embedded track selection.
- [x] Subtitle offset and styling.
- [ ] User tests.

## Phase 3 — Library and history
- [x] SQLite schema.
- [x] Library roots.
- [x] Non-blocking scan (background thread + progress events).
- [x] Search, filters, sort (title, modification, size, added date).
- [x] Automatic resume and favorites.
- [x] Favorites page with queue play and removal.
- [x] Playback history, Recently Played page and clearing.
- [x] Database migration (SQLite schema versioning).

## Phase 4 — Streaming and IPTV
- [x] URL validation and user-provided sources.
- [x] HTTP/HTTPS playback validated.
- [ ] RTSP and additional protocols after testing.
- [x] Network M3U import.
- [ ] Connection error handling.
- [ ] **Online platform linking (YouTube, Vimeo, Dailymotion)**.
- [ ] **Online video search and playback**.
- [ ] **Additional video platform support (Facebook, Twitter, Twitch, TikTok)**.
- [ ] **Multi-platform search and discovery interface**.

## Phase 4.5 — Live streaming and radio (VireoPlayerLive / VireoPlayerCast)
- [x] Navigation entries "VireoPlayerLive" and "VireoPlayerCast" in the "Services" section.
- [x] **VireoPlayerLive**: microphone, webcam and screen capture.
- [x] **VireoPlayerLive**: native Linux webcam capture fallback via `ffmpeg` (v4l2 → JPEG → canvas).
- [x] **VireoPlayerLive**: preview, signed session and viewer page.
- [x] **VireoPlayerLive**: session link/QR.
- [x] **VireoPlayerLive**: real-time WebRTC transport and signed signaling.
- [ ] **VireoPlayerLive**: Tauri/Linux validation between two machines.
- [ ] **VireoPlayerLive**: chat, moderation, recording and replay.
- [x] **VireoPlayerCast**: audio encoding and file streaming.
- [x] **VireoPlayerCast**: streaming from a local playlist.
- [ ] **VireoPlayerCast**: microphone capture.
- [x] **VireoPlayerCast**: local HTTP server, metadata and listen URL/QR.
- [ ] **VireoPlayerCast**: dedicated listener page and discovery.
- [ ] **VireoPlayerCast**: history, archiving and replay.
- [ ] LAN MVP validated.
- [ ] Internet sharing via relay, TURN/SFU or port forwarding.

## Phase 5 — Quality and distribution
- [ ] Complete test matrix.
- [ ] Signed Windows installers if possible.
- [ ] `.deb`, AppImage, Flatpak study.
- [x] Tauri Android project initialized.
- [ ] Android libVLC SDK integration (libraries, plugins and video surface).
- [ ] Signed APK and store distribution.
- [ ] SBOM per version.
- [ ] Update and rollback procedure.

## Phase 6 — 1.0 launch
- [ ] Official website and public documentation.
- [ ] Donation page.
- [ ] Reporting channel.
- [ ] Stable version 1.0.

## Phase 7 — Community and sharing
- [x] User profiles and privacy settings.
- [ ] Cloud resource integration (Google Drive, Dropbox, OneDrive).
- [x] **Local P2R network (virtual friends)**: Peer-to-peer architecture for page sharing without central server (LAN).
- [x] **Cryptographic identities**: Local public keys, QR code exchange, virtual friend management.
- [ ] **"3 friends" system**: Each user knows 3 recommended friends who automatically forward shares.
- [ ] **Selective library sharing**: Each user decides exactly what to share (albums, playlists, specific files).
- [x] **Basic social network functions (follow, share, comment)**: Interactions between connected users (LAN).
- [x] **AI implementation for recommendations and automatic subtitles.**

## Phase 8 — Distribution and sovereignty
- [x] Universal installation model (Snap, Flatpak, Homebrew).
- [x] Integrated donation/support options.
- [ ] **P2R network legacy**: The peer-to-peer network created in Phase 7 enables decentralized distribution, allowing users to share their library directly without intermediaries.
- [x] GDPR compliance and privacy policies.
- [x] Multi-platform packaging (Windows, macOS, Linux).

## Phase 9 — AI Studio (voice, music and singing)
- [x] "AI Studio" menu with Player, AI Studio and Services sections.
- [x] Pages and tabs for the ten modules: AI Voice, AI Music, AI Audio Enhancement, AI Recommendations, AI Singing Coach, AI Voice Changer, AI Singing Generator, AI Karaoke, AI Vocal Separator and AI Duet.
- [x] **AI Singing Coach**: three spaces (Learn to sing, Practice a song, Analyze my voice) and ten exercises.
- [x] Real-time pitch detection and vocal feedback via microphone (Web Audio API).
- [x] Metronome and interactive rhythmic exercises.
- [ ] Progress tracking and training session history.
- [x] Speech synthesis and voice transformation.
- [x] Music generation and singing voice generation.
- [x] Voice/instrumental separation and karaoke with synchronized lyrics.
- [x] AI recommendations and automatic subtitles.
- [x] AI Duet with a synthetic voice.
- [x] Centralized AI provider configuration (Settings > AI Providers).
- [x] `ai_providers` table (schema v9) + CRUD, secrets encrypted at rest.
- [x] Provider configuration test (local validation).
- [x] Real engine wiring (Ollama, OpenAI, local Whisper, etc.).

## Phase 10 — Backup and restore
- [x] Encrypted local export/import (`.vireoplayer-backup`, ChaCha20-Poly1305 + PBKDF2-HMAC-SHA256).
- [x] Ed25519 identity and private key included in backup.
- [x] Encrypted backup transfer on local network (signed P2R, 32 KiB blocks, max 256 MiB).
- [x] WebDAV cloud connector.
- [x] S3 cloud connector (AWS SigV4 signature, path-style addressing, versioned backups and `latest` alias).
- [x] Local folder connector.
- [x] Cloud credentials encrypted at rest (SQLite schema v8).
- [x] Format and three-phase documentation ([backup.md](backup.md), ADR 0002).
- [x] LAN transfer between two devices already restored on the same account (`peer_id` / `user_id` separation).
- [x] Versioned / multiple backups per destination.
- [ ] LAN network transfer validation between two machines.
