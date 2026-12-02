# Développement

## Environnements

### Linux

```bash
sudo apt update
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev \
  librsvg2-dev libvlc-dev vlc-plugin-base build-essential pkg-config
```

Vérifier :

```bash
pkg-config --modversion webkit2gtk-4.1
pkg-config --modversion libvlc
```

### Windows

Installer Visual Studio Build Tools, Rust, Node.js, WebView2 et VLC 3. Ajouter le répertoire de `libvlc.dll` au `PATH`, ou prévoir un empaquetage dédié.

### Android

Installer le SDK Android (API 35+), le NDK 27+ et Java 17+. Ajouter les cibles Rust :

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi \
  i686-linux-android x86_64-linux-android
```

Exporter les variables d'environnement :

```bash
export ANDROID_HOME="$HOME/Android/Sdk"
export NDK_HOME="$ANDROID_HOME/ndk/27.0.12077973"
```

Le projet Android est généré dans `src-tauri/gen/android`. L'interface et les commandes Tauri y fonctionnent, mais la sortie vidéo native et le chargement des plugins libVLC Android restent à intégrer.

## Commandes

```bash
# Frontend
cd frontend
npm install
npm run dev
npm run typecheck
npm run build

# Application complète
cd src-tauri
cargo tauri dev
cargo tauri build

# Android
cd src-tauri
cargo tauri android dev
cargo tauri android build

# Bridge natif
cd src-tauri/native/libvlc_bridge
cargo test
cargo clippy --all-targets -- -D warnings
```

Depuis la racine du dépôt :

```bash
npm run check:docs   # JSON, parité des traductions et liens de documentation
npm run pdf          # régénère ARCHITECTURE.pdf (nécessite puppeteer)
```

## Conventions

- TypeScript strict, composition API, `<script setup>`.
- Noms de commandes Tauri en `snake_case` côté Rust, arguments en `camelCase` côté JavaScript.
- Une branche par fonctionnalité, petites versions, notes de version.
- Pas de secret, de clé ni de donnée personnelle dans le dépôt.
- Toute nouvelle dépendance doit être justifiée et auditée (licence, maintenance, vulnérabilités).

## Mode navigateur

`npm run dev` seul permet de travailler l'interface. Les services détectent l'absence de Tauri et renvoient des données de démonstration. Les fonctions natives (lecture, fichiers, SQLite) sont alors indisponibles.

## Prototype Phase 0

1. Lancer VireoPlayer sur Linux/X11 avec libVLC installé.
2. Ouvrir un fichier vidéo.
3. Vérifier que `engine_status` signale libVLC disponible.
4. Vérifier l'image, le son, la pause, l'arrêt, la position et le volume.
5. Refaire le test sous Windows.
6. Décider de la stratégie de surface enfant et d'empaquetage des plugins libVLC.
