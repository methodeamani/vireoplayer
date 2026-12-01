# Changelog

Toutes les évolutions notables de Vireo sont documentées dans ce fichier.
Le format suit [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/).

## [Unreleased]

### Ajouté

- Socle du monorepo Vue 3 / Quasar / TypeScript.
- Application Tauri 2 et commandes Rust initiales.
- Bridge libVLC à chargement dynamique.
- Schéma SQLite pour paramètres, playlists, historique, favoris, bibliothèque et sources.
- Interface sombre, navigation, lecteur, bibliothèque, playlists, streaming, paramètres et à propos.
- Infrastructure de traduction français / anglais.
- Documentation d'architecture, de développement et de licences.
- Sélection des pistes audio et sous-titres intégrées via le bridge libVLC.
- Application de la taille et de la couleur des sous-titres au lancement suivant.
- Reprise automatique de la lecture et favoris dans la bibliothèque.
- Migration versionnée du schéma SQLite (colonne `kind` des favoris).
- Scan de bibliothèque non bloquant avec progression en temps réel.
- Tri de la bibliothèque par titre, modification, taille ou date d’ajout, avec ordre croissant/décroissant.
- Initialisation de la cible Android Tauri (`src-tauri/gen/android`) et des cibles Rust associées.
- Prise en charge des URI `content://` et `android.resource://` pour l'ouverture de médias Android.
- **Sauvegarde chiffrée locale** : export/import `.vireo-backup` (ChaCha20-Poly1305, PBKDF2-HMAC-SHA256), incluant paramètres, identité, bibliothèque, playlists, historique, favoris, sources réseau et données P2R.
- **Transfert sur le réseau local** : partage en mémoire et récupération par blocs du backup chiffré via le P2R local, requêtes/réponses signées.
- **Connecteurs cloud** : WebDAV, S3 (signature AWS SigV4, adressage path-style) et dossier local ; identifiants chiffrés au repos (schéma SQLite v8).
- **Interface de sauvegarde** : section « Sauvegarde cloud » et cartes de partage/réception dans les paramètres.
- **Licence** : passage du projet sous GNU GPL v3.0 or later (`LICENSE`).
- **Contribution** : guide `CONTRIBUTING.md`, guide de documentation, code de conduite, politique de sécurité, modèles d'issues et de pull request.
- **CI GitHub Actions** : validation du JSON des traductions et des liens de documentation, formatage et tests Rust, typecheck du frontend.
- **Fournisseurs IA** : table `ai_providers` (schéma SQLite v9), CRUD chiffré, UI dans Paramètres, test de configuration, ADR 0003.
- **Providers IA concrets** : transcription locale Whisper (`whisper-rs`), synthèse vocale locale Piper, LLM local Ollama, séparation de sources Demucs, et LLM cloud compatible OpenAI (clé chiffrée).
- **Commandes IA** : `ai_transcribe_file`, `ai_transcribe_pcm`, `ai_tts_synthesize`, `ai_llm_generate`, `ai_llm_chat`, `ai_separate`.
- **Pages IA** : synthèse et transcription dans « AI Voice », séparation de pistes dans « Séparateur vocal IA ».
- **Studios IA** : Music, Karaoké, Changeur de voix, Amélioration audio, Duo et Générateur de chant opérationnels (ffmpeg, Demucs, Whisper, Piper et LLM).

### Limites connues

- La sortie vidéo native Android et l'intégration du SDK libVLC Android restent à finaliser.
