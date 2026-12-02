# ADR 0003 — Centralized AI Providers in Settings

- Status: accepted
- Date: 2026-11-26

## Context

VireoPlayer's AI Studio exposes several modules (voice, music, source separation, karaoke, etc.). Most are not yet implemented and rely on local engines or third-party APIs. Without a dedicated location, each page would have to manage its own configuration and secrets, multiplying risks (cleartext keys, duplication, unclear consent).

VireoPlayer is local-first and donationware: no feature must require an account or a cloud provider.

## Decision

Centralize AI provider configuration in a dedicated subsection of **Settings**, modeled on cloud connectors.

1. **Data model** — `ai_providers` table (SQLite schema v9): `id`, `provider`, `kind` (`local` or `cloud`), `capabilities`, `endpoint`, `model`, `credentials_encrypted`, `enabled`, `created_at`, `updated_at`.
2. **Secrets** — the API key is encrypted at rest with the local identity key (`security::encrypt_secret`), never returned to the frontend, never logged.
3. **Capabilities** — a provider declares the capabilities it covers (`llm`, `textToSpeech`, `speechToText`, `sourceSeparation`, `musicGeneration`, `voiceConversion`, `recommendations`). The application will then choose the provider by capability.
4. **Local first** — embedded engines are preferred; cloud providers are optional and disabled by default.
5. **Consent** — enabling a cloud provider constitutes explicit consent to send the concerned content to a third party, documented in the privacy policy.

## Consequences

- A single place to manage providers, test their configuration and enable them.
- AI pages can query a `capability → provider` resolution instead of configuring individually.
- The skeleton (CRUD + encryption + configuration test) is laid down now; wiring real providers will be the subject of future ADRs/PRs. (Implemented since: Whisper, Piper, Ollama, Demucs locally; OpenAI in cloud.)
- API keys must not be included in clear in `.vireoplayer-backup`; backups exclude or re-encrypt these secrets.
- Modules without a configured provider remain displayed as "coming soon" rather than failing silently.
