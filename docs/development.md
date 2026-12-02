# Development

## Environments

### Linux

```bash
sudo apt update
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev \
  librsvg2-dev libvlc-dev vlc-plugin-base build-essential pkg-config
```

Verify:

```bash
pkg-config --modversion webkit2gtk-4.1
pkg-config --modversion libvlc
```

### Windows

Install Visual Studio Build Tools, Rust, Node.js, WebView2 and VLC 3. Add the `libvlc.dll` directory to `PATH`, or plan dedicated packaging.

### Android

Install Android SDK (API 35+), NDK 27+ and Java 17+. Add Rust targets:

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi \
  i686-linux-android x86_64-linux-android
```

Export environment variables:

```bash
export ANDROID_HOME="$HOME/Android/Sdk"
export NDK_HOME="$ANDROID_HOME/ndk/27.0.12077973"
```

The Android project is generated in `src-tauri/gen/android`. The interface and Tauri commands work there, but native video output and Android libVLC plugin loading remain to be integrated.

## Commands

```bash
# Frontend
cd frontend
npm install
npm run dev
npm run typecheck
npm run build

# Full application
cd src-tauri
cargo tauri dev
cargo tauri build

# Android
cd src-tauri
cargo tauri android dev
cargo tauri android build

# Native bridge
cd src-tauri/native/libvlc_bridge
cargo test
cargo clippy --all-targets -- -D warnings
```

From the repository root:

```bash
npm run check:docs   # JSON, translation parity and documentation links
npm run pdf          # regenerates ARCHITECTURE.pdf (requires puppeteer)
```

## Conventions

- Strict TypeScript, Composition API, `<script setup>`.
- Tauri command names in `snake_case` on Rust side, arguments in `camelCase` on JavaScript side.
- One branch per feature, small versions, release notes.
- No secrets, keys or personal data in the repository.
- Any new dependency must be justified and audited (license, maintenance, vulnerabilities).

## Browser mode

`npm run dev` alone allows working on the interface. Services detect the absence of Tauri and return demo data. Native functions (playback, files, SQLite) are then unavailable.

## Phase 0 prototype

1. Launch VireoPlayer on Linux/X11 with libVLC installed.
2. Open a video file.
3. Verify that `engine_status` signals libVLC available.
4. Check video, audio, pause, stop, position and volume.
5. Repeat test on Windows.
6. Decide on child surface strategy and libVLC plugin packaging.
