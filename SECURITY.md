# Security Policy

## Supported versions

VireoPlayer is under active development (`main` branch). Only the latest version of `main` receives security fixes. No stable version has been published yet.

## Reporting a vulnerability

**Please do not open a public issue for a security vulnerability.**

Use GitHub's private reporting:

1. go to the repository's **Security** tab;
2. choose **Report a vulnerability** (private report);
3. describe the vulnerability, its impact and the reproduction steps.

If private reporting is unavailable, contact the maintainer privately through their GitHub profile ([@methodeamani](https://github.com/methodeamani)), avoiding any exploitable details in a public channel.

Please include, where possible:

- the affected version or commit and the platform;
- a description of the problem and its impact;
- reproduction steps or a minimal proof of concept;
- a suggested fix, if you have one.

## Scope

The following areas are particularly sensitive:

- backup encryption (`src-tauri/src/backup.rs`): PBKDF2 key derivation, ChaCha20-Poly1305, `.vireoplayer-backup` format;
- P2R network message signing and verification (`src-tauri/src/peerstream/`);
- cloud credential storage and encryption (`src-tauri/src/cloud.rs`, `src-tauri/src/security/`);
- management of the local identity key (`identity.key`) and Ed25519 keys;
- exposed Tauri commands and their input validation.

## Response commitment

- Acknowledgment within a few business days.
- Assessment and discussion of the fix.
- Coordinated disclosure: we will keep you informed before any publication and will credit your contribution if you wish.

## Contributor best practices

- Never commit secrets, keys or `.env` files.
- Do not weaken cryptographic parameters (PBKDF2 iterations, key/nonce sizes) without prior discussion.
- Report any vulnerable dependency you find (`cargo audit`, `npm audit`).
