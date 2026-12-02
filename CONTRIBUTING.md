# Contributing to VireoPlayer

Thank you for your interest! VireoPlayer is a **donationware** and community project. Contributions — code, documentation, translations, tests and feedback — are welcome.

This guide explains how to submit a quality contribution. By participating, you agree to the [Code of Conduct](CODE_OF_CONDUCT.md).

## Contribution license

VireoPlayer is distributed under the **MIT OR Apache-2.0 dual license**, at your option; see [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).

By submitting a contribution (code, documentation, translation, asset), you agree that it will be published under the same dual license. No Contributor License Agreement (CLA) is required. Please only submit content whose rights you own.

## Languages

Documentation and discussions are in **English**. Contributions written in **French** are accepted and reviewed. User-visible strings must be translated into the four repository languages (see below).

## Reporting an issue

- **Bug**: open an issue using the "Bug report" template.
- **Documentation**: open an issue using the "Documentation" template (typo, missing page, outdated information, translation).
- **Feature**: open an issue using the "Feature request" template and describe the need before writing code.
- **Security vulnerability**: do **not** create a public issue; follow [SECURITY.md](SECURITY.md).

Before opening an issue, check that it does not already exist.

## Development environment

Prerequisites and detailed startup instructions are in the [README](README.md#prerequisites) and [docs/development.md](docs/development.md).

Quick start:

```bash
# Frontend
cd frontend
npm install
npm run dev

# Backend (second terminal)
cd src-tauri
cargo tauri dev
```

### Pre-pull-request checks

```bash
# Frontend
cd frontend
npm run test
npm run typecheck
npm run build

# Backend
cd ../src-tauri
cargo fmt -- --check
cargo test --lib

# Documentation and translations
cd .. && node scripts/check-docs.mjs
```

> CI runs these checks on every push and pull request. A PR with a failing check must be fixed before review.

## Git workflow

1. **Fork** the repository and clone your fork.
2. Create a branch from `main` with a clear name:
   - `feat/short-description`
   - `fix/short-description`
   - `docs/short-description`
   - `chore/short-description`
3. Make small, coherent commits. Messages follow [Conventional Commits](https://www.conventionalcommits.org/en/):
   - `feat: add duration sorting`
   - `fix: preserve resume after window resize`
   - `docs: document cloud connectors`
4. Push your branch and open a **pull request** against `main` using the template.
5. Describe the **what** and the **why**, link the relevant issue (`Closes #123`), and attach screenshots for UI changes.

A PR must stay focused: one feature or fix per PR. Large changes must be discussed in an issue first.

## Code conventions

### Rust (`src-tauri/`)

- Code formatted with `cargo fmt`; no `unwrap()`/`expect()` on user input.
- Tauri commands validate input and then delegate to business modules.
- No `println!` of sensitive data; use application logging.
- Add unit tests (`#[cfg(test)]`) for new logic.

### TypeScript / Vue (`frontend/`)

- `<script setup lang="ts">`, Composition API, Pinia.
- No unjustified `any`; type Tauri command responses.
- Native calls go through `frontend/src/services/`.
- Follow the existing style (indentation, naming, Quasar components).

### Translations

Visible strings live in `translations/{fr,en,de,es}.json`. Add the key to **all four** files with the same tree. The JSON must remain valid:

```bash
node scripts/check-docs.mjs
```

## Contributing to documentation

Documentation is a pillar of the project and an excellent entry point. Read the dedicated guide: [docs/contributing-docs.md](docs/contributing-docs.md). It covers document structure, style, ADRs and link checking.

## Questions

Open an issue with the `question` label or use the repository discussions if enabled. Please stay courteous and patient: the project is maintained on volunteer time.
