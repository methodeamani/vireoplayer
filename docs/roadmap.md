# Roadmap

## Phase 0 — Cadrage et validation technique
- [x] Nom provisoire et structure du dépôt.
- [x] Socle Vue 3 / Quasar / Tauri 2.
- [x] Bridge libVLC à chargement dynamique.
- [x] Surface native Windows/X11 exposée.
- [ ] Prototype vidéo validé sur Linux et Windows.
- [ ] Comparaison libVLC / libmpv documentée.
- [ ] Registre des dépendances et licences.
- [ ] Maquettes validées.

## Phase 1 — Socle du lecteur (MVP)
- [x] Ouverture de fichier et glisser-déposer.
- [x] Lecture, pause, arrêt, position, volume.
- [x] Raccourcis clavier de base.
- [x] Plein écran.
- [ ] Gestion complète des erreurs de lecture.
- [ ] Tests unitaires et d'intégration du moteur.

## Phase 2 — Sous-titres et playlists
- [x] Schéma et commandes playlists.
- [x] Import/export M3U.
- [x] Chargement de sous-titres externes (bridge).
- [x] Sélection des pistes intégrées.
- [x] Décalage et style des sous-titres.
- [ ] Tests utilisateur.

## Phase 3 — Bibliothèque et historique
- [x] Schéma SQLite.
- [x] Racines de bibliothèque.
- [x] Scan non bloquant (thread d’arrière-plan + événements de progression).
- [x] Recherche, filtres, tri (titre, modification, taille, date d’ajout).
- [x] Reprise automatique et favoris.
- [x] Page « Favoris » avec lecture en file et retrait.
- [x] Historique de lecture, page « Récemment joués » et effacement.
- [x] Migration de base (versionnement du schéma SQLite).

## Phase 4 — Streaming et IPTV
- [x] Validation d'URL et sources fournies par l'utilisateur.
- [x] Lecture HTTP/HTTPS validée.
- [ ] RTSP et protocoles additionnels après tests.
- [x] Import M3U réseau.
- [ ] Gestion des erreurs de connexion.
- [ ] **Liaison plateformes en ligne (YouTube, Vimeo, Dailymotion)**.
- [ ] **Recherche et lecture de vidéos en ligne**.
- [ ] **Support distributeurs vidéo additionnels (Facebook, Twitter, Twitch, TikTok)**.
- [ ] **Interface de recherche et de découverte multi-plateforme**.

## Phase 4.5 — Diffusion live et radio (VireoPlayerLive / VireoPlayerCast)
- [x] Entrées de navigation « VireoPlayerLive » et « VireoPlayerCast » dans la section « Services ».
- [x] **VireoPlayerLive** : capture micro, webcam et partage d’écran.
- [x] **VireoPlayerLive** : repli de capture webcam native Linux via `ffmpeg` (v4l2 → JPEG → canvas).
- [x] **VireoPlayerLive** : prévisualisation, session signée et page spectateur.
- [x] **VireoPlayerLive** : lien/QR de session.
- [x] **VireoPlayerLive** : transport temps réel WebRTC et signalisation signée.
- [ ] **VireoPlayerLive** : validation Tauri/Linux entre deux machines.
- [ ] **VireoPlayerLive** : chat, modération, enregistrement et replay.
- [x] **VireoPlayerCast** : encodage audio et diffusion de fichiers.
- [x] **VireoPlayerCast** : diffusion depuis une playlist locale.
- [ ] **VireoPlayerCast** : capture micro.
- [x] **VireoPlayerCast** : serveur HTTP local, métadonnées et URL/QR d’écoute.
- [ ] **VireoPlayerCast** : page auditeur dédiée et découverte.
- [ ] **VireoPlayerCast** : historique, archivage et rediffusion.
- [ ] MVP validé sur le réseau local.
- [ ] Partage Internet via relais, TURN/SFU ou redirection de port.

## Phase 5 — Qualité et distribution
- [ ] Matrice de tests complète.
- [ ] Installateurs Windows signés si possible.
- [ ] `.deb`, AppImage, étude Flatpak.
- [x] Projet Android Tauri initialisé.
- [ ] Intégration du SDK libVLC Android (bibliothèques, plugins et surface vidéo).
- [ ] APK Android signé et diffusion sur les stores.
- [ ] SBOM par version.
- [ ] Procédure de mise à jour et retour arrière.

## Phase 6 — Lancement 1.0
- [ ] Site officiel et documentation publique.
- [ ] Page de dons.
- [ ] Canal de signalement.
- [ ] Version 1.0 stable.

## Phase 7 — Communauté et partage
- [x] Profils utilisateurs et paramètres de confidentialité.
- [ ] Intégration des ressources cloud (Google Drive, Dropbox, OneDrive).
- [x] **Réseau P2R local (amis virtuels)** : Architecture pair-à-pair pour le partage de pages sans serveur central (LAN).
- [x] **Identités cryptographiques** : Clés publiques locales, échange via QR code, gestion d'amis virtuels.
- [ ] **Système "3 amis"** : Chaque utilisateur connaît 3 amis recommandés qui transmettent automatiquement les partages
- [ ] **Partage de bibliothèque sélectif** : Chaque utilisateur décide exactement ce qu'il partage (albums, playlists, fichiers spécifiques)
- [x] **Fonctions de base de réseau social (suivre, partager, commenter)** : Interactions entre utilisateurs connectés (LAN).
- [x] **Mise en œuvre IA pour recommandations et sous-titres automatiques.**

## Phase 8 — Distribution et souveraineté
- [x] Modèle d'installation universelle (Snap, Flatpak, Homebrew).
- [x] Options de soutien/dons intégrées.
- [ ] **Héritage du réseau P2R** : Le réseau pair-à-pair créé en Phase 7 prolifie la distribution décentralisée, permettant aux utilisateurs de partager leur bibliothèque directement sans intermédiaire
- [x] Conformité RGPD et politiques de confidentialité.
- [x] Packaging multi-plateforme (Windows, macOS, Linux).

## Phase 9 — Studio IA (voix, musique et chant)
- [x] Menu « Studio IA » avec sections Lecteur, Studio IA et Services.
- [x] Pages et onglets des dix modules : AI Voice, AI Music, Amélioration audio IA, Recommandations IA, Coach de chant IA, Changeur de voix IA, Générateur de chant IA, Karaoké IA, Séparateur vocal IA et Duo IA.
- [x] **Coach de chant IA** : trois espaces (Apprendre à chanter, S'entraîner sur une chanson, Analyser ma voix) et dix exercices.
- [x] Détection de hauteur en temps réel et retour vocal via microphone (Web Audio API).
- [x] Métronome et exercices rythmiques interactifs.
- [ ] Suivi des progrès et historique des sessions d'entraînement.
- [x] Synthèse vocale et transformation de voix.
- [x] Génération musicale et génération de voix chantées.
- [x] Séparation voix/instrumental et karaoké avec paroles synchronisées.
- [x] Recommandations IA et sous-titres automatiques.
- [x] Duo IA avec une voix de synthèse.
- [x] Configuration centralisée des fournisseurs IA (Paramètres > Fournisseurs IA).
- [x] Table `ai_providers` (schéma v9) + CRUD, secrets chiffrés au repos.
- [x] Test de configuration des fournisseurs (validation locale).
- [x] Branchement de vrais moteurs (Ollama, OpenAI, Whisper local, etc.).

## Phase 10 — Sauvegarde et restauration
- [x] Export/import local chiffré (`.vireoplayer-backup`, ChaCha20-Poly1305 + PBKDF2-HMAC-SHA256).
- [x] Identité Ed25519 et clé privée incluses dans la sauvegarde.
- [x] Transfert du backup chiffré sur le réseau local (P2R signé, blocs de 32 Kio, max 256 Mio).
- [x] Connecteur cloud WebDAV.
- [x] Connecteur cloud S3 (signature AWS SigV4, adressage path-style, sauvegardes versionnées et alias `latest`).
- [x] Connecteur dossier local.
- [x] Identifiants cloud chiffrés au repos (schéma SQLite v8).
- [x] Documentation du format et des trois phases ([backup.md](backup.md), ADR 0002).
- [x] Transfert LAN entre deux appareils déjà restaurés sur le même compte (séparation de `peer_id` et `user_id`).
- [x] Sauvegardes versionnées / multiples par destination.
- [ ] Validation réseau du transfert LAN entre deux machines.