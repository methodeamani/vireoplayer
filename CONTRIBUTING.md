# Contribuer à Vireo

Merci de ton intérêt ! Vireo est un projet **donationware** et communautaire. Les contributions — code, documentation, traductions, tests et retours — sont les bienvenues.

Ce guide explique comment proposer une contribution de qualité. En participant, tu acceptes le [Code de conduite](CODE_OF_CONDUCT.md).

## Licence des contributions

Vireo est distribué sous **GNU General Public License v3.0 or later** (GPL-3.0-or-later), voir [LICENSE](LICENSE).

En soumettant une contribution (code, documentation, traduction, ressource), tu acceptes qu'elle soit publiée sous cette même licence. Aucun accord de licence de contributeur (CLA) n'est demandé. Merci de ne proposer que du contenu dont tu détiens les droits.

## Langues

La documentation et les échanges se font en **français**. Les contributions rédigées en **anglais** sont acceptées et relues. Les chaînes visibles par l'utilisateur doivent être traduites dans les quatre langues du dépôt (voir plus bas).

## Signaler un problème

- **Bug** : ouvre une issue avec le modèle « Rapport de bug ».
- **Documentation** : ouvre une issue avec le modèle « Documentation » (typo, page manquante, information obsolète, traduction).
- **Fonctionnalité** : ouvre une issue avec le modèle « Demande de fonctionnalité » et décris le besoin avant d'écrire du code.
- **Faille de sécurité** : ne crée **pas** d'issue publique, suis [SECURITY.md](SECURITY.md).

Avant d'ouvrir une issue, vérifie qu'elle n'existe pas déjà.

## Environnement de développement

Prérequis et démarrage détaillés dans le [README](README.md#prérequis) et [docs/development.md](docs/development.md).

Raccourci :

```bash
# Frontend
cd frontend
npm install
npm run dev

# Backend (second terminal)
cd src-tauri
cargo tauri dev
```

### Vérifications avant une pull request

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

# Documentation et traductions
cd .. && node scripts/check-docs.mjs
```

> **Limite connue** — `frontend/src/components/ai/SingingGuided.vue` contient des déclarations dupliquées (`TS2451`) en cours de nettoyage. Tant que ce n'est pas corrigé, `npm run typecheck` peut échouer sur ce fichier uniquement ; ne corrige pas d'autres fichiers pour contourner le problème. La CI traite cette vérification comme non bloquante.

## Workflow Git

1. **Fork** le dépôt et clone ton fork.
2. Crée une branche depuis `main` avec un nom explicite :
   - `feat/courte-description`
   - `fix/courte-description`
   - `docs/courte-description`
   - `chore/courte-description`
3. Fais des commits petits et cohérents. Le message suit [Conventional Commits](https://www.conventionalcommits.org/fr/) :
   - `feat: ajoute le tri par durée`
   - `fix: corrige la reprise après redimensionnement`
   - `docs: documente les connecteurs cloud`
4. Pousse ta branche et ouvre une **pull request** vers `main` en remplissant le modèle.
5. Décris le **quoi** et le **pourquoi**, lie l'issue concernée (`Closes #123`) et joins des captures pour les changements d'interface.

Une PR doit rester ciblée : une fonctionnalité ou une correction par PR. Les gros changements doivent faire l'objet d'une issue de discussion au préalable.

## Conventions de code

### Rust (`src-tauri/`)

- Code formaté par `cargo fmt` ; pas de `unwrap()`/`expect()` sur une entrée utilisateur.
- Les commandes Tauri valident les entrées puis délèguent aux modules métier.
- Pas de `println!` de données sensibles ; utiliser le logging applicatif.
- Ajoute des tests unitaires (`#[cfg(test)]`) pour la logique nouvelle.

### TypeScript / Vue (`frontend/`)

- `<script setup lang="ts">`, Composition API, Pinia.
- Pas de `any` non justifié ; typer les réponses des commandes Tauri.
- Les appels natifs passent par `frontend/src/services/`.
- Suivre le style existant (indentation, nommage, composants Quasar).

### Traductions

Les chaînes visibles vivent dans `translations/{fr,en,de,es}.json`. Ajoute la clé dans les **quatre** fichiers, avec la même arborescence. Le JSON doit rester valide :

```bash
node scripts/check-docs.mjs
```

## Contribuer à la documentation

La documentation est un pilier du projet et une excellente porte d'entrée. Lis le guide dédié : [docs/contributing-docs.md](docs/contributing-docs.md). Il couvre la structure des documents, le style, les ADR et la vérification des liens.

## Questions

Ouvre une issue avec le label `question` ou utilise les discussions du dépôt si elles sont activées. Merci de rester courtois et patient : le projet est maintenu sur du temps bénévole.
