# ADR 0003 — Fournisseurs IA centralisés dans les paramètres

- Statut : accepté
- Date : 2026-11-26

## Contexte

Le Studio IA de VireoPlayer expose plusieurs modules (voix, musique, séparation de sources, karaoké, etc.). La plupart ne sont pas encore implémentés et s'appuient sur des moteurs locaux ou des API tierces. Sans emplacement dédié, chaque page devrait gérer sa propre configuration et ses propres secrets, ce qui multiplierait les risques (clés en clair, duplication, consentement flou).

VireoPlayer est local-first et donationware : aucune fonctionnalité ne doit exiger un compte ni un fournisseur cloud.

## Décision

Centraliser la configuration des fournisseurs IA dans une sous-section dédiée des **Paramètres**, sur le modèle des connecteurs cloud.

1. **Modèle de données** — table `ai_providers` (schéma SQLite v9) : `id`, `provider`, `kind` (`local` ou `cloud`), `capabilities`, `endpoint`, `model`, `credentials_encrypted`, `enabled`, `created_at`, `updated_at`.
2. **Secrets** — la clé d'API est chiffrée au repos avec la clé d'identité locale (`security::encrypt_secret`), jamais renvoyée au frontend, jamais journalisée.
3. **Capacités** — un fournisseur déclare les capacités qu'il couvre (`llm`, `textToSpeech`, `speechToText`, `sourceSeparation`, `musicGeneration`, `voiceConversion`, `recommendations`). L'application choisira ensuite le fournisseur par capacité.
4. **Local d'abord** — les moteurs embarqués sont privilégiés ; les fournisseurs cloud sont optionnels et désactivés par défaut.
5. **Consentement** — l'activation d'un fournisseur cloud vaut consentement explicite à envoyer le contenu concerné à un tiers, documenté dans la politique de confidentialité.

## Conséquences

- Un seul endroit pour gérer les fournisseurs, tester leur configuration et les activer.
- Les pages IA peuvent interroger une résolution `capacité → fournisseur` au lieu de configurer individuellement.
- Le squelette (CRUD + chiffrement + test de configuration) est posé maintenant ; le branchement de vrais fournisseurs fera l'objet d'ADR/PR ultérieurs. (Implémenté depuis : Whisper, Piper, Ollama, Demucs en local ; OpenAI en cloud.)
- Les clés d'API ne doivent pas être incluses en clair dans `.vireoplayer-backup` ; les sauvegardes excluent ou rechiffrent ces secrets.
- Les modules sans fournisseur configuré restent affichés comme « à venir » plutôt que d'échouer silencieusement.
