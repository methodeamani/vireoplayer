# Architecture

## Vue d'ensemble

VireoPlayer sépare strictement l'interface, la logique applicative et le moteur multimédia.

```
┌─────────────────────────────────────────────────────────────┐
│ Frontend Vue 3 / Quasar / Pinia                             │
│ Écrans, contrôles, playlists, bibliothèque, paramètres      │
└───────────────────────────┬─────────────────────────────────┘
                            │ commandes Tauri (IPC typé)
┌───────────────────────────▼─────────────────────────────────┐
│ Application Tauri 2 / Rust                                  │
│ Commandes, état, SQLite, fichiers, orchestration            │
└───────────────────────────┬─────────────────────────────────┘
                            │ API Rust sûre
┌───────────────────────────▼─────────────────────────────────┐
│ libvlc_bridge (crate native, chargement dynamique)          │
│ Instances, médias, lecture, pistes, surface native          │
└───────────────────────────┬─────────────────────────────────┘
                            │ FFI C
┌───────────────────────────▼─────────────────────────────────┐
│ libVLC 3 + plugins                                          │
└─────────────────────────────────────────────────────────────┘
```

## Règles de dépendance

- `frontend/` ne connaît que les commandes Tauri exposées dans `frontend/src/services/`.
- `src-tauri/src/commands/` valide les entrées puis délègue aux modules métier.
- `src-tauri/src/media/` expose une abstraction `EngineManager` ; le frontend ne voit jamais libVLC.
- `src-tauri/native/libvlc_bridge/` est le seul crate qui contient des pointeurs FFI libVLC.
- Le bridge peut être remplacé par un autre moteur (libmpv) sans réécrire l'interface.

## Rendu vidéo natif

Le rendu vidéo ne passe pas par le webview. La stratégie retenue est une surface native :

- Windows : HWND enfant de la fenêtre Tauri, transmis via `libvlc_media_player_set_hwnd`.
- Linux/X11 : XID de la fenêtre, transmis via `libvlc_media_player_set_xwindow`.
- Wayland : non pris en charge par cette première implémentation ; l'application doit être lancée avec `GDK_BACKEND=x11` pendant le prototype. Une stratégie dédiée sera décidée après tests.

Le socle actuel expose `attach_video_surface` et applique la surface à la fenêtre Tauri. Le prototype Phase 0 doit valider une **surface enfant dédiée** pour que la vidéo ne recouvre pas les contrôles de l'interface. C'est le point technique bloquant avant toute extension fonctionnelle.

## Données locales

SQLite stocke les paramètres, playlists, historique, favoris, racines de bibliothèque, éléments indexés, sources réseau et la configuration des connecteurs cloud. Le fichier est placé dans le répertoire de données applicatives fourni par Tauri (`vireoplayer.sqlite3`).

Les préférences exportables peuvent être sérialisées en JSON. Les playlists s'importent et s'exportent en M3U.

## Sauvegarde et restauration

Le module `backup.rs` sérialise les données dans `BackupData`, les chiffre avec un mot de passe utilisateur (ChaCha20-Poly1305, clé dérivée par PBKDF2-HMAC-SHA256) et produit un fichier `.vireoplayer-backup` unique. Trois transports réutilisent ce même fichier :

- **local** : export/import de fichier (commandes `backup_export` / `backup_import`) ;
- **réseau local** : partage en mémoire du blob chiffré et récupération par blocs signés via le P2R (`peerstream`) ;
- **cloud** : WebDAV, S3 (SigV4, path-style) ou dossier local, avec identifiants chiffrés au repos par la clé d'identité locale.

Le mot de passe de sauvegarde n'est jamais stocké ni transmis. Le détail du format et des commandes est documenté dans [backup.md](backup.md).

## Moteur

`EngineManager` conserve :

- une instance libVLC et un lecteur uniques ;
- le média courant et sa surface native ;
- le volume, le mode muet et la vitesse ;
- l'état de disponibilité du moteur.

Toutes les opérations sont sérialisées par un `Mutex`. Les handles FFI sont explicitement `Send` au niveau du bridge, mais ne doivent être manipulés que sous ce verrou.

## Sécurité

- Les chemins et URL sont validés avant d'atteindre le moteur.
- Les commandes Tauri sont limitées aux permissions déclarées dans `src-tauri/capabilities/default.json`.
- Aucune commande shell n'est construite depuis une entrée utilisateur.
- Les sauvegardes sont chiffrées de bout en bout avec un mot de passe utilisateur ; les identifiants cloud sont chiffrés au repos ; aucune télémétrie, aucun compte, aucune collecte de bibliothèque.
