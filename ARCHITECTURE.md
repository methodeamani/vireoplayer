# VireoPlayer — Architecture & Flux d'informations

## 1. Stack Technique

```mermaid
graph TB
    subgraph "Frontend (Desktop / Mobile Web)"
        A1[Vue 3 + TypeScript]
        A2[Quasar Framework]
        A3[Pinia (State)]
        A4[Vue Router]
        A5[Vue I18n]
    end

    subgraph "Backend Rust (Tauri 2)"
        B1[Tauri 2 Core]
        B2[Commands IPC]
        B3[EngineManager (libVLC Bridge)]
        B4[Database (SQLite + rusqlite)]
        B5[IdentityManager (Ed25519 + QR)]
        B6[PeerStreamManager (P2P)]
        B7[Settings / Library / Playlists / History]
    end

    subgraph "Native Libraries"
        C1[libVLC 3.x]
        C2[libvlc-bridge (dynamic loading)]
        C3[SQLite (bundled)]
    end

    subgraph "Platform Specific"
        D1[Linux: X11 / Wayland]
        D2[Windows: HWND / WebView2]
        D3[macOS: NSView / WebKit]
        D4[Android: ANativeWindow / WebView]
    end

    A1 --> B1
    B1 --> B2
    B2 --> B3
    B2 --> B4
    B2 --> B5
    B2 --> B6
    B2 --> B7
    B3 --> C1
    B3 --> C2
    B4 --> C3
    B1 --> D1
    B1 --> D2
    B1 --> D3
    B1 --> D4
```

---

## 2. Instances Installées & Topologie

```mermaid
graph TB
    subgraph "Machine Utilisateur A"
        IA1[Instance VireoPlayer A]
        IA1_DB[(SQLite Local A)]
        IA1_ID[Identity A\nEd25519 Keys]
        IA1_Pages[Pages Locales A]
    end

    subgraph "Machine Utilisateur B (Ami)"
        IB1[Instance VireoPlayer B]
        IB1_DB[(SQLite Local B)]
        IB1_ID[Identity B]
        IB1_Pages[Pages Locales B]
    end

    subgraph "Machine Utilisateur C (Ami)"
        IC1[Instance VireoPlayer C]
        IC1_DB[(SQLite Local C)]
        IC1_ID[Identity C]
        IC1_Pages[Pages Locales C]
    end

    subgraph "Réseau P2R (Pair-à-Pair Recommandé)"
        direction LR
        IA1_ID -.->|Échange QR / Clé publique| IB1_ID
        IA1_ID -.->|Échange QR / Clé publique| IC1_ID
        IB1_ID -.->|Échange QR / Clé publique| IC1_ID
    end

    IA1_DB <--> IA1
    IB1_DB <--> IB1
    IC1_DB <--> IC1

    IA1 -.->|Sync P2R (future)| IB1
    IA1 -.->|Sync P2R (future)| IC1
```

**Chaque instance installée contient :**
- **SQLite local** : settings, library, playlists, history, favorites, user_pages, stream_sources, user_identity
- **Identity Ed25519** : clé privée (chiffrée local), clé publique, QR code, statut (Generated/Verified/Connected), amis recommandés (max 3)
- **Pages locales** : HTML stocké en base, visibilité (public/friends/private), compteur visites
- **Moteur libVLC** : lecture native, pas de transcodage, surface native (X11/HWND/ANativeWindow)

---

## 3. Flux d'Informations (Data Flow)

### 3.1 Démarrage & Initialisation

```mermaid
sequenceDiagram
    participant User
    participant Frontend
    participant Tauri
    participant DB
    participant Identity
    participant Engine

    User->>Frontend: Lance VireoPlayer
    Frontend->>Tauri: tauri::Builder::run()
    Tauri->>DB: Database::open(vireoplayer.sqlite3)
    Tauri->>DB: migrate() v3 (user_pages)
    Tauri->>DB: settings_get_all()
    DB-->>Tauri: AppSettings (user_id, profile_name...)
    Tauri->>Identity: IdentityManager::new()
    alt Identité existante
        Identity->>DB: SELECT user_identity
        DB-->>Identity: UserIdentity
    else Première fois
        Identity->>Identity: generate_identity() (Ed25519 + QR)
        Identity->>DB: INSERT user_identity
    end
    Tauri->>Engine: EngineManager::new(settings, log_path)
    Engine->>Engine: Vlc::load() + create_instance()
    Tauri-->>Frontend: App gérée (AppState)
    Frontend->>User: UI prête
```

### 3.2 Lecture Média (Flux Principal)

```mermaid
sequenceDiagram
    participant User
    participant Frontend
    participant IPC
    participant Engine
    participant libVLC
    participant Surface

    User->>Frontend: Ouvre fichier / flux
    Frontend->>IPC: open_media(path) / open_stream(url)
    IPC->>Engine: open(value)
    alt Fichier local
        Engine->>Engine: fs::exists + is_file
    else Flux / content://
        Engine->>Engine: is_remote() = true
    end
    Engine->>libVLC: libvlc_media_new_path/location
    libVLC-->>Engine: Media
    Engine->>libVLC: media.player()
    libVLC-->>Engine: MediaPlayer
    Engine->>Engine: player.set_volume/mute/rate
    Engine-->>IPC: MediaDescriptor
    IPC-->>Frontend: MediaDescriptor
    Frontend->>IPC: attach_video_surface(window)
    IPC->>Surface: window.window_handle()
    Surface-->>IPC: RawWindowHandle (X11/Win32/AndroidNdk)
    IPC->>Engine: attach_surface(NativeSurface)
    Engine->>libVLC: set_xwindow / set_hwnd / set_android_context
    User->>Frontend: Play
    Frontend->>IPC: play()
    IPC->>Engine: player.play()
    Engine->>libVLC: libvlc_media_player_play
```

### 3.3 Création & Partage de Page (P2R)

```mermaid
sequenceDiagram
    participant UserA
    participant FrontendA
    participant IPC_A
    participant DB_A
    participant Identity_A
    participant Network
    participant UserB
    participant FrontendB
    participant IPC_B
    participant DB_B

    UserA->>FrontendA: Crée page (titre, HTML, visibilité)
    FrontendA->>IPC_A: create_user_page({title, html, visibility})
    IPC_A->>DB_A: pages_create(UserPage)
    DB_A-->>IPC_A: PageOperationResult::Success(page)
    IPC_A-->>FrontendA: Page créée (id, title, ...)
    UserA->>FrontendA: Partage lien / QR
    FrontendA->>Identity_A: get_user_identity()
    Identity_A-->>FrontendA: UserIdentity (id, qr_code_base64)
    UserA->>UserB: Envoie lien + QR (canal hors-ligne)

    UserB->>FrontendB: Ouvre lien / scanne QR
    FrontendB->>IPC_B: get_user_page(page_id) ou list_shared_pages('public')
    IPC_B->>DB_B: pages_get / pages_list
    DB_B-->>IPC_B: UserPage
    IPC_B-->>FrontendB: Page (html_content, title, visit_count)
    FrontendB->>IPC_B: record_page_visit(page_id)
    IPC_B->>DB_B: UPDATE visit_count++
    UserB->>UserB: Lit page, commente, s'abonne
```

### 3.4 Synchronisation P2R (Vision Future Phase 7)

```mermaid
sequenceDiagram
    participant InstanceA
    participant InstanceB
    participant InstanceC

    Note over InstanceA,InstanceC: Réseau P2R (max 3 amis par utilisateur)

    InstanceA->>InstanceB: Échange clés (QR / KeyExchange)
    InstanceB->>InstanceA: Signature mutuelle → Verified

    InstanceA->>InstanceC: KeyExchange (si ami recommandé)
    InstanceC->>InstanceA: Signature

    loop Sync périodique (P2R)
        InstanceA->>InstanceB: Push pages (public/friends) + visit_count
        InstanceB->>InstanceA: Ack + ses pages
        InstanceA->>InstanceC: Push pages
        InstanceC->>InstanceA: Ack + ses pages
    end

    InstanceA->>InstanceA: Merge local + remote (CRDT / last-write-wins)
    InstanceA->>InstanceA: Notify UI (nouvelles pages, commentaires, abonnements)
```

---

## 4. Composants Clés & Responsabilités

| Composant | Fichier(s) | Responsabilité |
|-----------|------------|----------------|
| **Frontend Vue** | `frontend/src/` | UI, routing, state (Pinia), i18n, composants |
| **Tauri Commands** | `src-tauri/src/commands/` | IPC bridge (media, library, pages, identity, settings, streaming) |
| **EngineManager** | `src-tauri/src/media/mod.rs` | Cycle de vie libVLC, playback, surface, tracks, sous-titres |
| **libvlc-bridge** | `src-tauri/native/libvlc_bridge/` | Chargement dynamique `libvlc.so/.dll/.dylib`, bindings C |
| **Database** | `src-tauri/src/db/mod.rs` | SQLite (WAL), migrations, CRUD settings/library/pages/identity |
| **IdentityManager** | `src-tauri/src/identity/mod.rs` | Ed25519 keys, QR SVG, statut, amis (max 3), régénération |
| **PeerStreamManager** | `src-tauri/src/peerstream/mod.rs` | P2P connections, chunks, signaling (future) |
| **Settings** | `src-tauri/src/settings/mod.rs` | AppSettings (theme, equalizer, profile, identity, privacy) |
| **Pages Commands** | `src-tauri/src/commands/pages.rs` | CRUD pages, visibilité, visites, listage partagé |

---

## 5. Sécurité & Vie Privée

```mermaid
graph LR
    subgraph "Local Only"
        L1[SQLite chiffré (optionnel)]
        L2[Clé privée Ed25519 (stockée chiffrée)]
        L3[Aucune télémétrie]
        L4[Aucun compte cloud obligatoire]
    end

    subgraph "Échange P2R (Consentement Explicite)"
        E1[QR Code hors-ligne]
        E2[Signature mutuelle]
        E3[Max 3 amis]
        E4[Visibilité: private/friends/public]
    end

    subgraph "Réseau"
        N1[Flux médias: direct (libVLC)]
        N2[P2R sync: pair-à-pair chiffré]
        N3[Aucun serveur central]
    end
```

---

## 6. Build & Déploiement

```mermaid
graph LR
    subgraph "Dev"
        D1[npm run dev] --> D2[cargo tauri dev]
    end

    subgraph "Build Desktop"
        B1[npm run build] --> B2[cargo tauri build]
        B2 --> B3[.deb / .msi / .dmg / .AppImage]
    end

    subgraph "Build Android"
        A1[npm run build] --> A2[cargo tauri android build]
        A2 --> A3[.apk / .aab]
    end

    subgraph "Distribution"
        D1[GitHub Releases] --> D2[vireoplayerreleaser/writable/releases]
    end
```

---

## 7. Fichiers Clés (Référence Rapide)

```
VireoPlayer/
├── frontend/
│   ├── src/
│   │   ├── pages/           # Home, Player, Library, Playlists, Streaming, Settings, Profile, UserPageView
│   │   ├── components/      # PlayerSurface, PlayerControls, MediaCard, EmptyState
│   │   ├── services/        # tauri.ts, media.ts, files.ts, userProfile.ts, identity.ts
│   │   ├── stores/          # player, settings, library, playlists
│   │   ├── router/index.ts  # Routes: /, /player, /library, /playlists, /streaming, /settings, /profile, /page/:id
│   │   └── types/index.ts   # Types TS partagés
│   └── translations/        # fr.json, en.json, es.json, de.json
│
├── src-tauri/
│   ├── src/
│   │   ├── commands/
│   │   │   ├── media.rs          # Playback, surface, tracks, subtitles
│   │   │   ├── pages.rs          # CRUD pages, visites, visibilité
│   │   │   ├── user_profile.rs   # get/set profile
│   │   │   ├── identity.rs       # get/regenerate identity
│   │   │   ├── streaming.rs      # Sources, validation URL
│   │   │   ├── library.rs        # Roots, items, scan async
│   │   │   ├── playlist.rs       # CRUD, M3U import/export
│   │   │   ├── history.rs        # Lecture history
│   │   │   ├── favorites.rs      # Favoris
│   │   │   ├── settings.rs       # get/save settings
│   │   │   ├── diagnostics.rs    # Rapport diagnostic
│   │   │   └── mod.rs            # Exports
│   │   ├── media/
│   │   │   └── mod.rs            # EngineManager, libVLC bridge
│   │   ├── identity/
│   │   │   └── mod.rs            # IdentityManager, Ed25519, QR
│   │   ├── db/
│   │   │   └── mod.rs            # SQLite, migrations, pages, identity
│   │   ├── settings/mod.rs       # AppSettings struct
│   │   ├── state.rs              # AppState (DB, Media, Identity, PeerStream)
│   │   ├── error.rs              # AppError, From<String>
│   │   └── lib.rs                # run(), setup, invoke_handler
│   ├── native/libvlc_bridge/     # Dynamic loading libVLC
│   ├── tauri.conf.json           # Config Tauri (bundle, windows, linux, android)
│   └── Cargo.toml                # Dépendances Rust
│
├── docs/                         # Architecture, Roadmap, Decisions
└── translations/                 # JSON i18n
```

---

*Document généré pour VireoPlayer v0.1.2+ — Architecture complète avec système P2R, Pages, Identité crypto, Partage.*
