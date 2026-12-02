# Changelog

All notable changes to VireoPlayer are documented in this file.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added

- Vue 3 / Quasar / TypeScript monorepo foundation.
- Tauri 2 application and initial Rust commands.
- Dynamic libVLC bridge.
- SQLite schema for settings, playlists, history, favorites, library and sources.
- Dark UI, navigation, player, library, playlists, streaming, settings and about.
- French / English translation infrastructure.
- Architecture, development and licensing documentation.
- Audio track and embedded subtitle selection via libVLC bridge.
- Subtitle size and color applied at next launch.
- Automatic playback resume and favorites in library.
- Versioned SQLite schema migration (favorites `kind` column).

### Changed

- **Complete rename**: "Vireo" becomes "VireoPlayer". The crate, Android/Tauri identifiers (`org.vireoplayer.player`), `vireoplayer://` scheme, `vireoplayer.sqlite3` database, `.vireoplayer-backup` files and `VIREOPLAYER_*` variables are renamed.
- **Migration**: old data (`vireo.sqlite3`), backups (`.vireo-backup`) and links (`vireo://`) are not automatically migrated. Rename the database file and re-export backups before updating.
- License metadata aligned to MIT OR Apache-2.0 (Rust crate, frontend/root manifests, lockfile).
- Contribution preparation: Dependabot, CODEOWNERS, line-ending normalization, root scripts `check:docs` and `pdf`.
- Extended frontend CI to typecheck, unit tests and build.
- Translation key parity check; English completed, German/Spanish gaps reported.

### Known limitations

- Native Android video output and Android libVLC SDK integration remain to be finalized.
