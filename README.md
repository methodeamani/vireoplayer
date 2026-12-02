# VireoPlayer

[![CI](https://github.com/methodeamani/vireoplayer/actions/workflows/ci.yml/badge.svg)](https://github.com/methodeamani/vireoplayer/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)
[![Contributions welcome](https://img.shields.io/badge/contributions-welcome-brightgreen.svg)](CONTRIBUTING.md)

**Official website: https://vireoplayer.hostingholding.com/**

Free, ad-free media player for Windows, Linux, macOS and Android.

VireoPlayer is a **donationware** project: all essential features remain available without an account, donation or Internet connection. The software is built around Vue 3, Quasar, Tauri 2, Rust and libVLC.

## Project status

Development version: **0.1.21**. The player, library, HTTP/HTTPS streaming, profiles, Ed25519 identities, local P2R network, favorites, playback history and encrypted backup (local, LAN and cloud) are operational. The menu is organized into three sections: **Player**, **AI Studio** and **Services**. AI Studio provides functional interfaces connected to local or configured Tauri/AI commands: speech transcription/synthesis, source separation, enhancement/voice change/duet via ffmpeg, karaoke, singing/music generation and recommendations. Some processing depends on configured AI providers and system tools (`ffmpeg`, Demucs, local models). Validation of the native libVLC video prototype on Windows and Linux, complete error handling and user testing remain to be finalized.

The Android target is initialized (`src-tauri/gen/android`) and the application can be launched there. Android audio/video playback remains experimental: it still requires integration of the Android libVLC SDK (native libraries, plugins and the `AWindow` surface). Native Android video output is therefore reported as unsupported for now.

## Features

### Menu organization

```text
Player
├── Home
├── Player
├── Library
├── Playlists
├── Favorites
└── Recently Played

AI Studio
├── AI Voice
├── AI Music
├── AI Audio Enhancement
├── AI Recommendations
├── AI Singing Coach
│   ├── Learn to sing
│   ├── Practice a song
│   └── Analyze my voice
├── AI Voice Changer
├── AI Singing Generator
├── AI Karaoke
├── AI Vocal Separator
└── AI Duet

Services
├── Streaming
├── VireoPlayerLive
├── VireoPlayerCast
├── Following
├── Profile
└── Settings
```

### Player

- Local audio/video playback and HTTP/HTTPS streaming, with native libVLC video rendering.
- Folder-based library, search and metadata.
- M3U playlists, queue, repeat, shuffle and position resume.
- Subtitles, equalizer and volume control.
- **Favorites**: add/remove from the library and play in queue.
- **Recently Played**: playback history, progress, resume and clearing.

### AI Studio

The **AI Studio** menu groups the vocal and musical artificial intelligence modules.

| Module | Status | Description |
|---|---|---|
| AI Voice | Functional with an AI provider | Speech synthesis (TTS) and transcription (STT) via configured providers. |
| AI Music | Functional (optional ffmpeg/LLM) | Generation of an instrumental track from a prompt. |
| AI Audio Enhancement | Functional (ffmpeg) | Noise reduction and audio normalization. |
| AI Recommendations | Functional (LLM/local) | Suggestions based on the library, favorites and history. |
| AI Singing Coach | Functional (tuner + metronome) | Learning, guided practice and progress tracking. |
| AI Voice Changer | Functional (ffmpeg) | Voice transformation (high, low, robotic). |
| AI Singing Generator | Functional with an AI provider | Lyrics writing (optional LLM) and guide voice (TTS). |
| AI Karaoke | Functional with AI providers | Instrumental separation and lyrics extraction. |
| AI Vocal Separator | Functional with an AI provider | Separation of audio sources into stems. |
| AI Duet | Functional (ffmpeg) | Creation of harmony by shifting the voice. |

> AI modules depend on configuration: AI providers in Settings, local/cloud models depending on capability, and system tools (`ffmpeg` required for audio transformations, Demucs for separation). The Singing Coach works locally through the microphone.

#### AI Singing Coach

Three practice spaces:

1. **Learn to sing** — vocal warm-up, pitch accuracy, range, control, rhythm, timbre and guided practice.
2. **Practice a song** — practice on a song and receive AI vocal feedback.
3. **Analyze my voice** — range test, AI vocal feedback and progress tracking.

The ten planned exercises: Vocal Warm-up, Pitch Training, Voice Range Test, Vocal Control, Rhythm Training, Tone Training, Singing Practice, Song Practice, AI Vocal Feedback and Vocal Progress Tracking.

The AI Singing Coach includes a real-time pitch tuner: microphone frequency detection, note and octave, cents deviation, target note, volume measurement and detected range tracking. Rhythm practice includes an adjustable metronome (40 to 200 BPM, 2 to 6 beats per measure).

### Services

- **Streaming**: HTTP/HTTPS and user-provided IPTV sources.
- **VireoPlayerLive**: LAN studio (webcam, microphone, screen sharing, live streams).
- **VireoPlayerCast**: local audio server and listening in VireoPlayer.
- **Following**: track profiles and pages shared over P2R.
- **Profile**: Ed25519 identity and preferences.
- **Settings**: language, appearance, audio and privacy.
- **Backup** (in Settings): encrypted local export/import, LAN transfer and cloud connectors (WebDAV, S3, local folder).

## Development plan

Summary of the plan; details and checkboxes are maintained in [docs/roadmap.md](docs/roadmap.md).

| Phase | Content | Status |
|---|---|---|
| 0 | Scoping, libVLC bridge, native validation | Partial — Windows/Linux validation, licenses and mockups to finalize |
| 1 | Player foundation (MVP) | Done — playback errors and tests to complete |
| 2 | Subtitles and playlists | Done — user testing to do |
| 3 | Library and history | Done |
| 4 | Streaming and IPTV | Partial — HTTP/HTTPS OK; RTSP, network M3U and platforms to do |
| **4.5** | **VireoPlayerLive and VireoPlayerCast** | **In progress — LAN MVP implemented, network validation to do** |
| 5 | Quality and distribution | Partial — `.deb`, Android initialized, tests and signatures to complete |
| 6 | 1.0 launch | Upcoming |
| 7 | Community and P2R sharing | In progress — profiles, identities, LAN P2R, pages and interactions done |
| 8 | Distribution and sovereignty | Partial — packaging and compliance started |

### Phase 4.5 — VireoPlayerLive and VireoPlayerCast

- **VireoPlayerLive**: operational LAN studio — webcam/microphone capture or screen sharing, preview, signed session, live stream discovery and viewer page. Remaining: chat, moderation, recording/replay, link/QR and Tauri/Linux validation between two machines.
- **Linux capture**: native fallback via `ffmpeg` (v4l2 → JPEG → canvas) when WebKitGTK PipeWire capture fails; `ffmpeg` is recommended by the `.deb` package.
- **VireoPlayerCast**: operational local HTTP audio server with file queue, "now playing" metadata, URL/QR and listening in VireoPlayer. Remaining: microphone capture, playlists, dedicated listener page, discovery, history and archiving.
- **Transport**: WebRTC for VireoPlayerLive real time; MP3 HTTP server for VireoPlayerCast. The current P2R is used for discovery and signed signaling.
- **Initial scope**: LAN MVP. Internet sharing via relay, TURN/SFU or port forwarding will come later.
- **Navigation**: VireoPlayerLive and VireoPlayerCast entries are placed in the "Services" section, alongside Streaming, Following, Profile and Settings.

## Structure

```
VireoPlayer/
├── frontend/            Vue 3 + Quasar + TypeScript interface
├── src-tauri/           Tauri 2 application and Rust logic
│   ├── native/
│   │   └── libvlc_bridge/   Rust ↔ libVLC bridge (dynamic loading)
│   └── gen/
│       └── android/         Tauri-generated Android project
├── translations/        Translation resources
├── docs/                Architecture, decisions, licenses, development
├── resources/           Native resources and assets
├── tests/               Integration tests and fixtures
├── packaging/           Windows and Linux recipes
└── scripts/             Development and verification scripts
```

## Prerequisites

### All platforms

- Node.js 22+
- npm 10+
- Rust 1.90+
- libVLC 3 (VLC installed or redistributed libraries)

### Linux (Debian / Ubuntu)

```bash
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev \
  librsvg2-dev libvlc-dev vlc-plugin-base build-essential curl wget file ffmpeg
```

Optional: `yt-dlp` for streaming platforms, `gstreamer1.0-nice` for WebRTC (VireoPlayerLive) and `gstreamer1.0-pipewire` for screen capture.

### Windows

- Microsoft Visual Studio C++ Build Tools
- WebView2 (included with recent Windows 10/11)
- VLC 3 installed, or libVLC libraries bundled with the application

### Android

- Android SDK (API 35 or newer)
- Android NDK 27+
- Java 17+ and the Rust Android targets:

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi \
  i686-linux-android x86_64-linux-android
```

Set `ANDROID_HOME` and `NDK_HOME` before running Tauri commands.

## Getting started

```bash
cd frontend
npm install
npm run dev
```

In a second terminal:

```bash
cd src-tauri
cargo tauri dev
```

The Tauri configuration starts Vite automatically. In browser-only development, the interface runs with demo data; native commands are then unavailable.

### Android

```bash
cd src-tauri
cargo tauri android dev
```

or, without a connected device, to build an APK:

```bash
cargo tauri android build
```

## Checks

```bash
# Frontend
cd frontend && npm test && npm run typecheck && npm run build

# Backend
cd ../src-tauri && cargo test --lib && cargo fmt -- --check
cd native/libvlc_bridge && cargo test

# Documentation and translations (from the repository root)
cd ../../.. && node scripts/check-docs.mjs
```

## Principles

- No subscription, no advertising, no mandatory account.
- No essential feature reserved for donors.
- Local-first operation and minimal data collection.
- IPTV sources and network streams are provided by the user; VireoPlayer does not distribute any content.
- Video rendering remains native: frames do not pass through the Vue frontend.

## Documentation

- [Architecture](docs/architecture.md)
- [Backup and restore](docs/backup.md)
- [Development](docs/development.md)
- [Roadmap](docs/roadmap.md)
- [Licenses](docs/licensing.md)
- [Technical decisions](docs/decisions/)
- [Contributing](CONTRIBUTING.md)
- [Contributing to documentation](docs/contributing-docs.md)

## License

VireoPlayer is distributed under the **MIT OR Apache-2.0 dual license**, at your option. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE). Third-party dependencies retain their respective licenses (see [docs/licensing.md](docs/licensing.md)).
