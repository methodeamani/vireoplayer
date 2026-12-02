# ADR 0001 — libVLC as Primary Engine

- Status: provisionally accepted (Phase 0)
- Date: 2026-11-02

## Context

The player must handle many containers, codecs, subtitles, audio tracks and, eventually, network streams. Developing codecs or a complete pipeline is not realistic for a donationware project.

## Decision

Use libVLC 3 via a dedicated Rust bridge, loaded dynamically at runtime. The bridge exposes a minimal and stable API; the interface never depends directly on libVLC.

libmpv remains a comparison and fallback solution if native rendering or libVLC packaging proves too complex.

## Consequences

- Video rendering must use a native surface (HWND / XID), not an image stream to Vue.
- libVLC and its plugins must be provided or detected on each platform.
- Licenses and redistribution obligations must be audited.
- The bridge isolates FFI pointers and allows future engine replacement.
- The Windows/Linux prototype is blocking before any advanced functionality.
