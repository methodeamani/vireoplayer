# Contribuer à la documentation

La documentation de VireoPlayer est écrite en **français** (les contributions en anglais sont acceptées). Ce guide décrit où trouver les documents, comment les rédiger et comment vérifier ton travail.

Pour les règles générales de contribution (licence, workflow Git, code de conduite), voir [CONTRIBUTING.md](../CONTRIBUTING.md).

## Où se trouve la documentation

| Fichier / dossier | Rôle |
|---|---|
| `README.md` | Présentation, fonctionnalités, prérequis, démarrage. |
| `docs/architecture.md` | Vue d'ensemble technique, règles de dépendance, sécurité. |
| `docs/development.md` | Mise en place de l'environnement de développement. |
| `docs/roadmap.md` | Plan de développement et cases à cocher. |
| `docs/backup.md` | Sauvegarde et restauration (les trois phases). |
| `docs/licensing.md` | Licence et conformité des composants tiers. |
| `docs/privacy.md` | Politique de confidentialité. |
| `docs/decisions/` | Décisions d'architecture (ADR). |
| `CHANGELOG.md` | Journal des évolutions (format Keep a Changelog). |
| `translations/` | Chaînes d'interface (fr, en, de, es). |
| `ARCHITECTURE.md` | Document d'architecture étendu (source du PDF). |

## Style rédactionnel

- **Langue** : français, ton neutre et direct, phrases courtes.
- **Typographie** : espace insécable avant `: ; ! ?` et à l'intérieur des guillemets « … » ; accents sur les majuscules lorsque possible.
- **Titres** : un seul titre de niveau 1 (`#`) par document ; hiérarchie `##`, `###` sans sauter de niveau.
- **Listes et tableaux** : préférer les listes pour les étapes, les tableaux pour les comparaisons.
- **Code** : blocs clôturés avec le langage (` ```bash `, ` ```rust `, ` ```json `), chemins en `code inline`.
- **Liens** : liens relatifs entre documents (`[backup.md](backup.md)`), liens absolus pour les ressources externes.
- **Schémas** : privilégier les schémas ASCII dans les blocs de code (comme `docs/architecture.md`) ; mermaid est accepté si nécessaire.
- **Pas de secrets** : jamais de clé, jeton, mot de passe ou donnée personnelle dans un document.
- **Exactitude** : vérifie les noms de commandes, de fichiers et de champs dans le code avant de les documenter.

## Ajouter ou modifier une page

1. Crée le fichier dans `docs/` avec un nom `kebab-case.md`.
2. Ajoute un lien vers cette page dans la section « Documentation » du [README](../README.md#documentation) et, si pertinent, dans le tableau ci-dessus.
3. Vérifie que les liens relatifs pointent vers des fichiers existants.
4. Si la page décrit une fonctionnalité, mets à jour le [CHANGELOG](../CHANGELOG.md) et, le cas échéant, la [roadmap](roadmap.md).

## Décisions d'architecture (ADR)

Les ADR vivent dans `docs/decisions/` et suivent une numérotation continue (`0001-…`, `0002-…`).

Un ADR contient :

- un titre `ADR NNNN — Sujet` ;
- un statut (`proposé`, `accepté`, `remplacé`) et une date ;
- les sections **Contexte**, **Décision**, **Conséquences**.

Pour une nouvelle décision, prends le numéro suivant disponible. Ne réécris pas un ADR accepté : crée-en un nouveau qui le remplace et mets à jour son statut.

## Traductions

Les clavefs de traduction respectent une arborescence commune (`ai.*`, `cloud.*`, `backup.*`, `settings.*`…). Pour toute chaîne visible :

1. ajoute la clé dans `translations/fr.json`, `en.json`, `de.json` et `es.json` ;
2. conserve les paramètres d'interpolation (`{count}`, `{name}`…) ;
3. valide le JSON (voir ci-dessous).

Le README des traductions est dans [translations/README.md](../translations/README.md).

## Vérifier localement

Un script vérifie que les fichiers de traduction sont du JSON valide et que les liens relatifs de la documentation pointent vers des fichiers existants :

```bash
node scripts/check-docs.mjs
```

Une pull request de documentation doit être **verte** sur cette vérification.

## Relire une contribution

Lors d'une relecture, vérifie :

- l'exactitude technique (commandes, chemins, comportements) ;
- la cohérence avec les documents voisins et les ADR ;
- l'orthographe, la typographie et la clarté ;
- les liens et les exemples de code ;
- l'absence de secrets ou de données personnelles.
