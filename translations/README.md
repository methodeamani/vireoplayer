# Translations

The `en.json` and `fr.json` files are the source for interface translations. **English is the default language** and serves as the reference for keys.

## Status

| Locale | File | Keys | Status |
| --- | --- | --- | --- |
| English | `en.json` | reference | complete |
| French | `fr.json` | aligned with `en.json` | complete |
| German | `de.json` | partial | to complete |
| Spanish | `es.json` | partial | to complete |

`node scripts/check-docs.mjs` verifies JSON validity, key parity and documentation links. A missing key in French blocks CI; German/Spanish gaps are reported but non-blocking.

## Add or modify a key

1. Add the key in `en.json` and `fr.json` with the same tree structure.
2. Propagate the key to `de.json` and `es.json` (translate the value, do not change the key).
3. Verify with `node scripts/check-docs.mjs`.

## Add a language

1. Copy `en.json` to `<code>.json`.
2. Translate values without changing keys.
3. Declare the locale in `frontend/src/i18n/index.ts`.
4. Verify the interface remains readable with longer labels.
5. Run `node scripts/check-docs.mjs`.
