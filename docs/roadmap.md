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
- [ ] Lecture HTTP/HTTPS validée.
- [ ] RTSP et protocoles additionnels après tests.
- [ ] Import M3U réseau.
- [ ] Gestion des erreurs de connexion.

## Phase 5 — Qualité et distribution

- [ ] Matrice de tests complète.
- [ ] Installateurs Windows signés si possible.
- [ ] `.deb`, AppImage, étude Flatpak.
- [ ] SBOM par version.
- [ ] Procédure de mise à jour et retour arrière.

## Phase 6 — Lancement 1.0

- [ ] Site officiel et documentation publique.
- [ ] Page de dons.
- [ ] Canal de signalement.
- [ ] Version 1.0 stable.
