# VireoPlayer — Architecture & Information Flows

## 1. Technical Stack

```mermaid
graph TB
    subgraph "Frontend (Desktop / Mobile Web)"
        A1[Vue 3 + TypeScript]
        A2[Quasar Framework]
        A3[Pinia (State)]
        A4[Vue Router]
        A5[Vue I18n]
    end

    subgraph "Rust Backend (Tauri 2)"
        B1[Tauri 2 Core]
        B2[IPC Commands]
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

## 2. Installed Instances & Topology

```mermaid
graph TB
    subgraph "User Machine A"
        IA1[VireoPlayer Instance A]
        IA1_DB[(Local SQLite A)]
        IA1_ID[Identity A\nEd25519 Keys]
        IA1_Pages[Local Pages A]
    end

    subgraph "User Machine B (Friend)"
        IB1[VireoPlayer Instance B]
        IB1_DB[(Local SQLite B)]
        IB1_ID[Identity B]
        IB1_Pages[Local Pages B]
    end

    subgraph "User Machine C (Friend)"
        IC1[VireoPlayer Instance C]
        IC1_DB[(Local SQLite C)]
        IC1_ID[Identity C]
        IC1_Pages[Local Pages C]
    end

    subgraph "P2R Network (Recommended Peer-to-Peer)"
        direction LR
        IA1_ID -.->|QR / Public key exchange| IB1_ID
        IA1_ID -.->|QR / Public key exchange| IC1_ID
        IB1_ID -.->|QR / Public key exchange| IC1_ID
    end

    IA1_DB <--> IA1
    IB1_DB <--> IB1
    IC1_DB <--> IC1

    IA1 -.->|P2R sync (future)| IB1
    IA1 -.->|P2R sync (future)| IC1
```

**Each installed instance contains:**
- **Local SQLite**: settings, library, playlists, history, favorites, user_pages, stream_sources, user_identity
- **Ed25519 Identity**: private key (encrypted locally), public key, QR code, status (Generated/Verified/Connected), recommended friends (max 3)
- **Local pages**: HTML stored in the database, visibility (public/friends/private), visit counter
- **libVLC engine**: native playback, no transcoding, native surface (X11/HWND/ANativeWindow)

---

## 3. Information Flows (Data Flow)

### 3.1 Startup & Initialization

```mermaid
sequenceDiagram
    participant User
    participant Frontend
    participant Tauri
    participant DB
    participant Identity
    participant Engine

    User->>Frontend: Launch VireoPlayer
    Frontend->>Tauri: tauri::Builder::run()
    Tauri->>DB: Database::open(vireoplayer.sqlite3)
    Tauri->>DB: migrate() v3 (user_pages)
    Tauri->>DB: settings_get_all()
    DB-->>Tauri: AppSettings (user_id, profile_name...)
    Tauri->>Identity: IdentityManager::new()
    alt Existing identity
        Identity->>DB: SELECT user_identity
        DB-->>Identity: UserIdentity
    else First run
        Identity->>Identity: generate_identity() (Ed25519 + QR)
        Identity->>DB: INSERT user_identity
    end
    Tauri->>Engine: EngineManager::new(settings, log_path)
    Engine->>Engine: Vlc::load() + create_instance()
    Tauri-->>Frontend: App managed (AppState)
    Frontend->>User: UI ready
```

### 3.2 Media Playback (Main Flow)

```mermaid
sequenceDiagram
    participant User
    participant Frontend
    participant IPC
    participant Engine
    participant libVLC
    participant Surface

    User->>Frontend: Open file / stream
    Frontend->>IPC: open_media(path) / open_stream(url)
    IPC->>Engine: open(value)
    alt Local file
        Engine->>Engine: fs::exists + is_file
    else Stream / content://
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

### 3.3 Page Creation & Sharing (P2R)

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

    UserA->>FrontendA: Create page (title, HTML, visibility)
    FrontendA->>IPC_A: create_user_page({title, html, visibility})
    IPC_A->>DB_A: pages_create(UserPage)
    DB_A-->>IPC_A: PageOperationResult::Success(page)
    IPC_A-->>FrontendA: Page created (id, title, ...)
    UserA->>FrontendA: Share link / QR
    FrontendA->>Identity_A: get_user_identity()
    Identity_A-->>FrontendA: UserIdentity (id, qr_code_base64)
    UserA->>UserB: Send link + QR (out-of-band channel)

    UserB->>FrontendB: Open link / scan QR
    FrontendB->>IPC_B: get_user_page(page_id) or list_shared_pages('public')
    IPC_B->>DB_B: pages_get / pages_list
    DB_B-->>IPC_B: UserPage
    IPC_B-->>FrontendB: Page (html_content, title, visit_count)
    FrontendB->>IPC_B: record_page_visit(page_id)
    IPC_B->>DB_B: UPDATE visit_count++
    UserB->>UserB: Read page, comment, follow
```

### 3.4 P2R Synchronization (Future Phase 7 Vision)

```mermaid
sequenceDiagram
    participant InstanceA
    participant InstanceB
    participant InstanceC

    Note over InstanceA,InstanceC: P2R network (max 3 friends per user)

    InstanceA->>InstanceB: Key exchange (QR / KeyExchange)
    InstanceB->>InstanceA: Mutual signature → Verified

    InstanceA->>InstanceC: KeyExchange (if recommended friend)
    InstanceC->>InstanceA: Signature

    loop Periodic sync (P2R)
        InstanceA->>InstanceB: Push pages (public/friends) + visit_count
        InstanceB->>InstanceA: Ack + own pages
        InstanceA->>InstanceC: Push pages
        InstanceC->>InstanceA: Ack + own pages
    end

    InstanceA->>InstanceA: Merge local + remote (CRDT / last-write-wins)
    InstanceA->>InstanceA: Notify UI (new pages, comments, follows)
```

---

## 4. Key Components & Responsibilities

| Component | File(s) | Responsibility |
|-----------|------------|----------------|
| **Vue Frontend** | `frontend/src/` | UI, routing, state (Pinia), i18n, components |
| **Tauri Commands** | `src-tauri/src/commands/` | IPC bridge (media, library, pages, identity, settings, streaming) |
| **EngineManager** | `src-tauri/src/media/mod.rs` | libVLC lifecycle, playback, surface, tracks, subtitles |
| **libvlc-bridge** | `src-tauri/native/libvlc_bridge/` | Dynamic loading of `libvlc.so/.dll/.dylib`, C bindings |
| **Database** | `src-tauri/src/db/mod.rs` | SQLite (WAL), migrations, CRUD settings/library/pages/identity |
| **IdentityManager** | `src-tauri/src/identity/mod.rs` | Ed25519 keys, QR SVG, status, friends (max 3), regeneration |
| **PeerStreamManager** | `src-tauri/src/peerstream/mod.rs` | P2P connections, chunks, signaling (future) |
| **Settings** | `src-tauri/src/settings/mod.rs` | AppSettings (theme, equalizer, profile, identity, privacy) |
| **Pages Commands** | `src-tauri/src/commands/pages.rs` | Page CRUD, visibility, visits, shared listing |

---

## 5. Security & Privacy

```mermaid
graph LR
    subgraph "Local Only"
        L1[Encrypted SQLite (optional)]
        L2[Ed25519 private key (stored encrypted)]
        L3[No telemetry]
        L4[No mandatory cloud account]
    end

    subgraph "P2R Exchange (Explicit Consent)"
        E1[Offline QR code]
        E2[Mutual signature]
        E3[Max 3 friends]
        E4[Visibility: private/friends/public]
    end

    subgraph "Network"
        N1[Media streams: direct (libVLC)]
        N2[P2R sync: encrypted peer-to-peer]
        N3[No central server]
    end
```

---

## 6. Build & Deployment

```mermaid
graph LR
    subgraph "Dev"
        D1[npm run dev] --> D2[cargo tauri dev]
    end

    subgraph "Desktop Build"
        B1[npm run build] --> B2[cargo tauri build]
        B2 --> B3[.deb / .msi / .dmg / .AppImage]
    end

    subgraph "Android Build"
        A1[npm run build] --> A2[cargo tauri android build]
        A2 --> A3[.apk / .aab]
    end

    subgraph "Distribution"
        D1[GitHub Releases] --> D2[vireoplayerreleaser/writable/releases]
    end
```

---

## 7. Key Files (Quick Reference)

```
VireoPlayer/
├── frontend/
│   ├── src/
│   │   ├── pages/           # Home, Player, Library, Playlists, Streaming, Settings, Profile, UserPageView
│   │   ├── components/      # PlayerSurface, PlayerControls, MediaCard, EmptyState
│   │   ├── services/        # tauri.ts, media.ts, files.ts, userProfile.ts, identity.ts
│   │   ├── stores/          # player, settings, library, playlists
│   │   ├── router/index.ts  # Routes: /, /player, /library, /playlists, /streaming, /settings, /profile, /page/:id
│   │   └── types/index.ts   # Shared TS types
│   └── translations/        # fr.json, en.json, es.json, de.json
│
├── src-tauri/
│   ├── src/
│   │   ├── commands/
│   │   │   ├── media.rs          # Playback, surface, tracks, subtitles
│   │   │   ├── pages.rs          # Page CRUD, visits, visibility
│   │   │   ├── user_profile.rs   # get/set profile
│   │   │   ├── identity.rs       # get/regenerate identity
│   │   │   ├── streaming.rs      # Sources, URL validation
│   │   │   ├── library.rs        # Roots, items, async scan
│   │   │   ├── playlist.rs       # CRUD, M3U import/export
│   │   │   ├── history.rs        # Playback history
│   │   │   ├── favorites.rs      # Favorites
│   │   │   ├── settings.rs       # get/save settings
│   │   │   ├── diagnostics.rs    # Diagnostic report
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
│   ├── native/libvlc_bridge/     # Dynamic libVLC loading
│   ├── tauri.conf.json           # Tauri config (bundle, windows, linux, android)
│   └── Cargo.toml                # Rust dependencies
│
├── docs/                         # Architecture, Roadmap, Decisions
└── translations/                 # i18n JSON
```

---

*Document generated for VireoPlayer v0.1.2+ — Complete architecture with P2R system, Pages, cryptographic identity and sharing.*
