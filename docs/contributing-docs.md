# Contributing to Documentation

VireoPlayer documentation is written in **English** (French contributions are accepted). This guide describes where to find documents, how to write them and how to verify your work.

For general contribution rules (license, Git workflow, code of conduct), see [CONTRIBUTING.md](../CONTRIBUTING.md).

## Where to find documentation

| File / folder | Role |
|---|---|
| `README.md` | Overview, features, prerequisites, getting started. |
| `docs/architecture.md` | Technical overview, dependency rules, security. |
| `docs/development.md` | Development environment setup. |
| `docs/roadmap.md` | Development plan and checkboxes. |
| `docs/backup.md` | Backup and restore (three phases). |
| `docs/licensing.md` | License and third-party component compliance. |
| `docs/privacy.md` | Privacy policy. |
| `docs/decisions/` | Architecture Decision Records (ADR). |
| `CHANGELOG.md` | Change log (Keep a Changelog format). |
| `translations/` | UI strings (en, fr, de, es). |
| `ARCHITECTURE.md` | Extended architecture document (PDF source). |

## Writing style

- **Language**: English, neutral and direct tone, short sentences.
- **Typography**: no special French rules; standard English punctuation.
- **Headings**: one level-1 heading (`#`) per document; hierarchy `##`, `###` without skipping levels.
- **Lists and tables**: prefer lists for steps, tables for comparisons.
- **Code**: fenced blocks with language (` ```bash `, ` ```rust `, ` ```json `), paths in `inline code`.
- **Links**: relative links between documents (`[backup.md](backup.md)`), absolute links for external resources.
- **Diagrams**: prefer ASCII diagrams in code blocks (like `docs/architecture.md`); mermaid accepted if needed.
- **No secrets**: never include keys, tokens, passwords or personal data in a document.
- **Accuracy**: verify command names, file names and fields in the code before documenting them.

## Adding or modifying a page

1. Create the file in `docs/` with a `kebab-case.md` name.
2. Add a link to this page in the "Documentation" section of [README](../README.md#documentation) and, if relevant, in the table above.
3. Verify that relative links point to existing files.
4. If the page describes a feature, update the [CHANGELOG](../CHANGELOG.md) and, where appropriate, the [roadmap](roadmap.md).

## Architecture Decision Records (ADR)

ADRs live in `docs/decisions/` and follow continuous numbering (`0001-…`, `0002-…`).

An ADR contains:

- a title `ADR NNNN — Subject`;
- a status (`proposed`, `accepted`, `superseded`) and a date;
- the sections **Context**, **Decision**, **Consequences**.

For a new decision, take the next available number. Do not rewrite an accepted ADR: create a new one that supersedes it and update its status.

## Translations

Translation keys follow a common tree (`ai.*`, `cloud.*`, `backup.*`, `settings.*`…). For any visible string:

1. add the key to `translations/en.json`, `fr.json`, `de.json` and `es.json`;
2. keep interpolation parameters (`{count}`, `{name}`…);
3. validate JSON (see below).

The translations README is in [translations/README.md](../translations/README.md).

## Local verification

A script checks that translation files are valid JSON and that documentation relative links point to existing files:

```bash
node scripts/check-docs.mjs
```

A documentation pull request must be **green** on this check.

## Reviewing a contribution

During a review, check:

- technical accuracy (commands, paths, behaviors);
- consistency with neighboring documents and ADRs;
- spelling, clarity and style;
- links and code examples;
- absence of secrets or personal data.
