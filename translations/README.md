# Traductions

Les fichiers `fr.json` et `en.json` sont la source des traductions de l'interface. Le français est la langue par défaut et sert de référence pour les clés.

## État

| Locale | Fichier | Clés | Statut |
| --- | --- | --- | --- |
| Français | `fr.json` | référence | complet |
| Anglais | `en.json` | aligné sur `fr.json` | complet |
| Allemand | `de.json` | partiel | à compléter |
| Espagnol | `es.json` | partiel | à compléter |

`node scripts/check-docs.mjs` vérifie le JSON, la parité des clés et les liens de documentation. Une clé manquante en anglais bloque la CI ; les écarts allemand/espagnol sont signalés mais non bloquants.

## Ajouter ou modifier une clé

1. Ajouter la clé dans `fr.json` et `en.json` avec la même arborescence.
2. Reporter la clé dans `de.json` et `es.json` (traduire la valeur, ne pas modifier la clé).
3. Vérifier avec `node scripts/check-docs.mjs`.

## Ajouter une langue

1. Copier `fr.json` vers `<code>.json`.
2. Traduire les valeurs sans modifier les clés.
3. Déclarer la locale dans `frontend/src/i18n/index.ts`.
4. Vérifier que l'interface reste lisible avec des libellés plus longs.
5. Lancer `node scripts/check-docs.mjs`.
