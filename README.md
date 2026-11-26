# Vireo

Lecteur multimédia libre, gratuit et sans publicité pour Windows, Linux, macOS et Android.

Vireo est un projet **donationware** : toutes les fonctions essentielles restent accessibles sans compte, sans don et sans connexion Internet. Le logiciel est construit autour de Vue 3, Quasar, Tauri 2, Rust et libVLC.

## État du projet

Version de développement : **0.1.17**. Le lecteur, la bibliothèque, le streaming HTTP/HTTPS, les profils, les identités Ed25519, le réseau P2R local, les favoris, l'historique de lecture et la sauvegarde chiffrée (locale, réseau local et cloud) sont opérationnels. Le menu est organisé en trois sections : **Lecteur**, **Studio IA** et **Services**. Le Studio IA (chant, voix, génération musicale) est structuré en pages et onglets ; le Coach de chant IA dispose d'un accordeur de hauteur en temps réel et d'un métronome, les autres traitements audio/IA restent à implémenter. La validation du prototype vidéo natif libVLC sur Windows et Linux, la gestion complète des erreurs et les tests utilisateur restent à finaliser.

La cible Android est initialisée (`src-tauri/gen/android`) et l'application peut y être lancée. La lecture audio/vidéo Android reste toutefois expérimentale : elle nécessite encore l'intégration du SDK libVLC Android (bibliothèques natives, plugins et surface `AWindow`). La sortie vidéo native Android est donc signalée comme non prise en charge pour l'instant.

## Fonctionnalités

### Organisation du menu

```text
Lecteur
├── Accueil
├── Lecteur
├── Bibliothèque
├── Playlists
├── Favoris
└── Récemment joués

Studio IA
├── AI Voice
├── AI Music
├── Amélioration audio IA
├── Recommandations IA
├── Coach de chant IA
│   ├── Apprendre à chanter
│   ├── S'entraîner sur une chanson
│   └── Analyser ma voix
├── Changeur de voix IA
├── Générateur de chant IA
├── Karaoké IA
├── Séparateur vocal IA
└── Duo IA

Services
├── Streaming
├── VireoLive
├── VireoCast
├── Abonnements
├── Profil
└── Paramètres
```

### Lecteur

- Lecture audio/vidéo locale et streaming HTTP/HTTPS, avec rendu vidéo natif libVLC.
- Bibliothèque par dossiers, recherche et métadonnées.
- Playlists M3U, file d'attente, répétition, lecture aléatoire et reprise de position.
- Sous-titres, égaliseur et contrôle du volume.
- **Favoris** : ajout/retrait depuis la bibliothèque et lecture en file.
- **Récemment joués** : historique de lecture, progression, reprise et effacement.

### Studio IA

Le menu **Studio IA** regroupe les modules d'intelligence artificielle vocale et musicale.

| Module | État | Description |
|---|---|---|
| AI Voice | Interface | Synthèse et transformation vocale. |
| AI Music | Interface | Génération musicale. |
| Amélioration audio IA | Interface | Amélioration et restauration audio. |
| Recommandations IA | Interface | Recommandations personnalisées. |
| Coach de chant IA | Fonctionnel (tuner + métronome) | Apprentissage et entraînement du chant. |
| Changeur de voix IA | Interface | Transformation de voix. |
| Générateur de chant IA | Interface | Génération de voix chantées. |
| Karaoké IA | Interface | Karaoké et paroles synchronisées. |
| Séparateur vocal IA | Interface | Séparation voix/instrumental. |
| Duo IA | Interface | Duo avec une voix IA. |

> Les modules du Studio IA sont des interfaces de préparation, à l'exception du Coach de chant IA qui propose déjà un accordeur de hauteur en temps réel et un métronome. Les autres traitements audio/IA seront implémentés dans une prochaine version.

#### Coach de chant IA

Trois espaces d'entraînement :

1. **Apprendre à chanter** — échauffement vocal, justesse, registre, contrôle, rythme, timbre et pratique guidée.
2. **S'entraîner sur une chanson** — pratique sur une chanson et retour vocal IA.
3. **Analyser ma voix** — test de registre, retour vocal IA et suivi des progrès.

Les dix exercices prévus : Vocal Warm-up, Pitch Training, Voice Range Test, Vocal Control, Rhythm Training, Tone Training, Singing Practice, Song Practice, AI Vocal Feedback et Vocal Progress Tracking.

Le Coach de chant IA inclut un accordeur de hauteur en temps réel : détection de la fréquence via microphone, note et octave, écart en cents, note cible, mesure du volume et suivi du registre détecté. Le travail du rythme dispose d'un métronome réglable (40 à 200 BPM, 2 à 6 temps par mesure).

### Services

- **Streaming** : HTTP/HTTPS et sources IPTV fournies par l'utilisateur.
- **VireoLive** : studio LAN (webcam, micro, partage d'écran, directs).
- **VireoCast** : serveur audio local et écoute dans Vireo.
- **Abonnements** : suivi des profils et pages partagées via le P2R.
- **Profil** : identité Ed25519 et préférences.
- **Paramètres** : langue, apparence, audio et confidentialité.
- **Sauvegarde** (dans Paramètres) : export/import local chiffré, transfert sur le réseau local et connecteurs cloud (WebDAV, S3, dossier local).

## Plan de développement

Synthèse du plan ; le détail et les cases à cocher sont maintenus dans [docs/roadmap.md](docs/roadmap.md).

| Phase | Contenu | État |
|---|---|---|
| 0 | Cadrage, bridge libVLC, validation native | Partiel — validation Windows/Linux, licences et maquettes à finaliser |
| 1 | Socle du lecteur (MVP) | Réalisé — erreurs de lecture et tests à compléter |
| 2 | Sous-titres et playlists | Réalisé — tests utilisateur à faire |
| 3 | Bibliothèque et historique | Réalisé |
| 4 | Streaming et IPTV | Partiel — HTTP/HTTPS OK ; RTSP, M3U réseau et plateformes à faire |
| **4.5** | **VireoLive et VireoCast** | **En cours — MVP LAN implémenté, validation réseau à faire** |
| 5 | Qualité et distribution | Partiel — `.deb`, Android initialisé, tests et signatures à compléter |
| 6 | Lancement 1.0 | À venir |
| 7 | Communauté et partage P2R | En cours — profils, identités, P2R LAN, pages et interactions réalisés |
| 8 | Distribution et souveraineté | Partiel — packaging et conformité initiés |

### Phase 4.5 — VireoLive et VireoCast

- **VireoLive** : studio LAN opérationnel — capture webcam/micro ou partage d’écran, prévisualisation, session signée, découverte des directs et page spectateur. Restent à faire : chat, modération, enregistrement/replay, lien/QR et validation Tauri/Linux entre deux machines.
- **Capture Linux** : repli natif via `ffmpeg` (v4l2 → JPEG → canvas) lorsque la capture PipeWire de WebKitGTK échoue ; `ffmpeg` est recommandé par le paquet `.deb`.
- **VireoCast** : serveur HTTP audio local opérationnel avec file de fichiers, métadonnées « maintenant en lecture », URL/QR et écoute dans Vireo. Restent à faire : capture micro, playlists, page auditeur dédiée, découverte, historique et archivage.
- **Transport** : WebRTC pour le temps réel de VireoLive ; serveur HTTP MP3 pour VireoCast. Le P2R actuel sert à la découverte et à la signalisation signée.
- **Périmètre initial** : MVP sur le réseau local. Le partage Internet via relais, TURN/SFU ou redirection de port viendra ensuite.
- **Navigation** : les entrées VireoLive et VireoCast sont placées dans la section « Services », aux côtés de Streaming, Abonnements, Profil et Paramètres.

## Structure

```
vireo/
├── frontend/            Interface Vue 3 + Quasar + TypeScript
├── src-tauri/           Application Tauri 2 et logique Rust
│   ├── native/
│   │   └── libvlc_bridge/   Bridge Rust ↔ libVLC (chargement dynamique)
│   └── gen/
│       └── android/         Projet Android généré par Tauri
├── translations/        Ressources de traduction
├── docs/                Architecture, décisions, licences, développement
├── resources/           Ressources natives et assets
├── tests/               Tests d'intégration et fixtures
├── packaging/           Recettes Windows et Linux
└── scripts/             Scripts de développement et de vérification
```

## Prérequis

### Toutes plateformes

- Node.js 22+
- npm 10+
- Rust 1.90+
- libVLC 3 (VLC installé ou bibliothèques redistribuées)

### Linux (Debian / Ubuntu)

```bash
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev \
  librsvg2-dev libvlc-dev vlc-plugin-base build-essential curl wget file ffmpeg
```

Optionnel : `yt-dlp` pour les plateformes de streaming, `gstreamer1.0-nice` pour WebRTC (VireoLive) et `gstreamer1.0-pipewire` pour la capture d'écran.

### Windows

- Microsoft Visual Studio C++ Build Tools
- WebView2 (fourni avec Windows 10/11 récents)
- VLC 3 installé, ou bibliothèques libVLC empaquetées avec l'application

### Android

- Android SDK (API 35 ou plus récent)
- Android NDK 27+
- Java 17+ et les cibles Rust Android :

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi \
  i686-linux-android x86_64-linux-android
```

Définir `ANDROID_HOME` et `NDK_HOME` avant les commandes Tauri.

## Démarrage

```bash
cd frontend
npm install
npm run dev
```

Dans un second terminal :

```bash
cd src-tauri
cargo tauri dev
```

La configuration Tauri lance automatiquement Vite. En développement navigateur seul, l'interface fonctionne avec des données de démonstration ; les commandes natives sont alors indisponibles.

### Android

```bash
cd src-tauri
cargo tauri android dev
```

ou, sans appareil connecté, pour générer un APK :

```bash
cargo tauri android build
```

## Vérifications

```bash
cd frontend && npm test && npm run typecheck && npm run build
cd ../src-tauri && cargo test --lib && cargo fmt -- --check
cd native/libvlc_bridge && cargo test
```

## Principes

- Aucun abonnement, aucune publicité, aucun compte obligatoire.
- Aucune fonctionnalité essentielle réservée aux donateurs.
- Fonctionnement local prioritaire et collecte de données minimale.
- Les sources IPTV et les flux réseau sont fournis par l'utilisateur ; Vireo ne distribue aucun contenu.
- Le rendu vidéo reste natif : les images ne transitent pas par le frontend Vue.

## Documentation

- [Architecture](docs/architecture.md)
- [Sauvegarde et restauration](docs/backup.md)
- [Développement](docs/development.md)
- [Roadmap](docs/roadmap.md)
- [Licences](docs/licensing.md)
- [Décisions techniques](docs/decisions/)
- [Contribuer](CONTRIBUTING.md)
- [Contribuer à la documentation](docs/contributing-docs.md)

## Licence

Vireo est distribué sous **GNU General Public License v3.0 or later** (GPL-3.0-or-later). Voir [LICENSE](LICENSE). Les dépendances tierces conservent leurs licences respectives (voir [docs/licensing.md](docs/licensing.md)).
