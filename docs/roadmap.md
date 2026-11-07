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
- [x] Migration de base (versionnement du schéma SQLite).

## Phase 4 — Streaming et IPTV
- [x] Validation d'URL et sources fournies par l'utilisateur.
- [x] Lecture HTTP/HTTPS validée.
- [ ] RTSP et protocoles additionnels après tests.
- [ ] Import M3U réseau.
- [ ] Gestion des erreurs de connexion.
- [ ] **Liaison plateformes en ligne (YouTube, Vimeo, Dailymotion)**.
- [ ] **Recherche et lecture de vidéos en ligne**.
- [ ] **Support distributeurs vidéo additionnels (Facebook, Twitter, Twitch, TikTok)**.
- [ ] **Interface de recherche et de découverte multi-plateforme**.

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
- [ ] Profils utilisateurs et paramètres de confidentialité.
- [ ] Intégration des ressources cloud (Google Drive, Dropbox, OneDrive).
- [ ] **Réseau P2R décentralisé (amis virtuels)** : Architecture pair-à-pair pour le partage de bibliothèque sans serveur central
- [ ] **Identités cryptographiques** : Clés publiques locales, échange via QR code, gestion d'amis virtuels
- [ ] **Système "3 amis"** : Chaque utilisateur connaît 3 amis recommandés qui transmettent automatiquement les partages
- [ ] **Partage de bibliothèque sélectif** : Chaque utilisateur décide exactement ce qu'il partage (albums, playlists, fichiers spécifiques)
- [ ] **Fonctions de base de réseau social (suivre, partager, commenter)** : Interactions entre utilisateurs connectés
- [ ] **Mise en œuvre IA pour recommandations et sous-titres automatiques.**

## Phase 8 — Distribution et souveraineté
- [x] Modèle d'installation universelle (Snap, Flatpak, Homebrew).
- [x] Options de soutien/dons intégrées.
- [ ] **Héritage du réseau P2R** : Le réseau pair-à-pair créé en Phase 7 prolifie la distribution décentralisée, permettant aux utilisateurs de partager leur bibliothèque directement sans intermédiaire
- [x] Conformité RGPD et politiques de confidentialité.
- [x] Packaging multi-plateforme (Windows, macOS, Linux).