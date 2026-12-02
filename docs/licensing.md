# Licenses and Compliance

## Status

VireoPlayer is distributed under the **MIT OR Apache-2.0 dual license**, at your option. See [LICENSE-MIT](../LICENSE-MIT) and [LICENSE-APACHE](../LICENSE-APACHE). The software remains entirely free, ad-free, subscription-free and without paid features; donations and voluntary sponsorship fund development without functional counterpart.

Contributions (code, documentation, translations) are accepted under this same dual license; see [CONTRIBUTING.md](../CONTRIBUTING.md).

## Components to audit

| Component | Role | License to verify |
| --- | --- | --- |
| libVLC / VLC | Media engine | LGPL 2.1+ with GPL components; verify redistributed modules |
| FFmpeg (via VLC) | Codecs | LGPL/GPL depending on configuration |
| Tauri | Desktop application | Apache-2.0 / MIT |
| Vue, Quasar, Pinia, Vue Router | UI | MIT |
| Rust crates | Backend | Verify each crate (cargo-license / cargo-deny) |
| Fonts and icons | Graphic resources | Verify notices and attributions |

## Obligations before release

- Produce a Software Bill of Materials (SBOM) per version.
- Verify the exact license of each redistributed plugin and codec.
- Provide required attribution notices.
- Provide corresponding source code or a written offer when the license requires it.
- Verify licenses of icons, fonts, screenshots and graphic resources.
- Do not assume all VLC components share the same license.
- Have redistribution obligations reviewed before release.

## Packaging

Obligations and available codecs may differ between Windows and Linux, as well as between a system package and a standalone package. The packaging strategy must be validated per platform.
