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

# Bridge natif
cd src-tauri/native/libvlc_bridge
cargo test
cargo clippy --all-targets -- -D warnings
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

1. Lancer Vireo sur Linux/X11 avec libVLC installé.
2. Ouvrir un fichier vidéo.
3. Vérifier que `engine_status` signale libVLC disponible.
4. Vérifier l'image, le son, la pause, l'arrêt, la position et le volume.
5. Refaire le test sous Windows.
6. Décider de la stratégie de surface enfant et d'empaquetage des plugins libVLC.
