# Sauvegarde et restauration

VireoPlayer sauvegarde et restaure les données locales de l'utilisateur sans serveur central. Le système est organisé en trois phases complémentaires :

1. **Export/import local chiffré** — produire un fichier `.vireoplayer-backup` protégé par un mot de passe.
2. **Transfert sur le réseau local** — envoyer le fichier chiffré d'un appareil à un autre via le réseau P2R local.
3. **Connecteurs cloud** — déposer ou récupérer le fichier chiffré sur WebDAV, S3 ou un dossier local.

Le fichier produit est toujours le même, quelle que soit la phase. Seul le transport change.

## Données sauvegardées

Un backup contient un manifeste et les données suivantes :

| Catégorie | Contenu |
|---|---|
| Manifeste | `version`, `createdAt`, `appVersion`, `userId`, `tables` |
| Paramètres | `AppSettings` (thème, langue, audio, confidentialité…) |
| Identité | `UserIdentity` + clé privée Ed25519 |
| Bibliothèque | racines (`library_roots`) et éléments indexés (`library_items`) |
| Playlists | résumés (`playlists`) et pistes (`playlist_items`) |
| Historique | `history` |
| Favoris | `favorites` |
| Streaming | sources réseau (`stream_sources`) |
| Pages / P2R | pages publiées, abonnements (`following`), pages distantes, likes, commentaires, favoris de pages et signalements |

L'identité et sa clé privée sont incluses afin de pouvoir récupérer un compte complet sur une nouvelle machine.

## Modèle de sécurité

- Le mot de passe de sauvegarde est **saisi par l'utilisateur** et n'est **jamais stocké ni transmis**. Il sert uniquement à dériver la clé de chiffrement au moment de l'export ou de l'import.
- Dérivation de clé : **PBKDF2-HMAC-SHA256**, sel aléatoire de 16 octets, **100 000 itérations**, clé de 32 octets.
- Chiffrement authentifié : **ChaCha20-Poly1305**, nonce aléatoire de 12 octets.
- Un mot de passe erroné ou un fichier altéré échoue à l'authentification Poly1305 : l'import est refusé.
- Les identifiants des connecteurs cloud (utilisateur / mot de passe WebDAV, clés S3) sont **chiffrés au repos** avec la clé d'identité locale (`data-dir/identity.key`) avant stockage dans SQLite.
- En phase 2, seul le blob **déjà chiffré** circule sur le réseau ; le mot de passe reste saisi séparément sur chaque appareil.

## Format du fichier `.vireoplayer-backup`

Le fichier est une concaténation binaire :

| Offset | Taille | Contenu |
|---|---|---|
| 0 | 16 | Magie `VIREOPLAYER_BACKUP_V1` |
| 16 | 16 | Sel PBKDF2 |
| 32 | 12 | Nonce ChaCha20-Poly1305 |
| 44 | … | Texte chiffré (JSON `BackupData` + tag d'authentification) |

Le contenu en clair est le JSON sérialisé de `BackupData` (`serde`, `camelCase`). L'extension et le nom de fichier par défaut sont `vireoplayer-backup.latest.vireoplayer-backup`.

## Phase 1 — Export / import local

- **Exporter** : sérialise `BackupData`, chiffre avec le mot de passe, propose le téléchargement du fichier.
- **Importer** : sélectionne un fichier, saisit le mot de passe, vérifie la magie puis déchiffre et restaure les données.

Commandes Tauri : `backup_export`, `backup_import`.
Service frontend : `exportBackup`, `importBackup`, `downloadBackup`, `uploadBackup`.

## Phase 2 — Transfert sur le réseau local

Un appareil **partage** son backup chiffré en mémoire ; un autre appareil le **récupère** via le réseau P2R local, sans serveur central.

- Le partage charge le blob chiffré en mémoire (`AppState::backup_share`).
- Le demandeur découvre les pairs (multicast `239.255.77.76:45877`), choisit un pair et lance la récupération.
- Le protocole est **signé** :
  - requête `BackupPull` : signature sur `vireoplayer-backup-pull|{requestId}|{requesterId}|{requesterPublicKey}|{offset}|{timestamp}` ;
  - réponse `BackupChunk` : `vireoplayer-backup-chunk|{requestId}|{offset}|{total}|{data}`.
- Découpage : blocs de **32 Kio**, taille maximale **256 Mio**, dérive d'horloge tolérée **120 s**.
- Le mot de passe est saisi sur l'appareil receveur, qui déchiffre localement le blob reçu.

Commandes Tauri : `backup_share_start`, `backup_share_stop`, `backup_share_status`, `pull_remote_backup`.
Service frontend : `shareBackupStart`, `shareBackupStop`, `shareBackupStatus`, `pullRemoteBackup`.

> Le `peer_id` local est désormais séparé du `user_id`. Les annonces P2R signées transportent les deux identifiants, ce qui permet le transfert LAN entre deux appareils déjà restaurés sur le **même compte**.

## Phase 3 — Connecteurs cloud

La destination est enregistrée dans SQLite (table `cloud_providers`, schéma v8) avec des identifiants chiffrés. Trois fournisseurs sont pris en charge :

| Fournisseur | Adressage / stockage | Authentification |
|---|---|---|
| WebDAV | `{url}/vireoplayer-backup-<timestamp>.vireoplayer-backup` + alias `{url}/vireoplayer-backup.latest.vireoplayer-backup` + manifest `vireoplayer-backups.json` | HTTP Basic (si utilisateur fourni) ou Bearer |
| S3 | `{endpoint}/{bucket}/vireoplayer/vireoplayer-backup-<timestamp>.vireoplayer-backup` + alias `vireoplayer/vireoplayer-backup.latest.vireoplayer-backup` + manifest `vireoplayer/vireoplayer-backups.json` (path-style) | Signature AWS SigV4 |
| Local | `{path}/vireoplayer-backup-<timestamp>.vireoplayer-backup` + alias `{path}/vireoplayer-backup.latest.vireoplayer-backup` | Aucune (dossier local) |

Détails S3 :

- Adressage **path-style** (compatible MinIO et la plupart des fournisseurs S3).
- Signataire **AWS SigV4** ; en-têtes signés `host;x-amz-content-sha256;x-amz-date`.
- Région par défaut `us-east-1` si le champ est vide.
- Sauvegardes versionnées : `vireoplayer/vireoplayer-backup-<timestamp>.vireoplayer-backup` ; l'alias `vireoplayer/vireoplayer-backup.latest.vireoplayer-backup` pointe toujours vers la dernière sauvegarde.
- Manifest JSON `vireoplayer/vireoplayer-backups.json` pour lister et restaurer les versions disponibles.
- Le test de connexion utilise `HEAD` sur l'objet ; `2xx`/`404` indiquent une destination joignable, `401`/`403` un refus d'identifiants.

Commandes Tauri : `cloud_configure`, `cloud_get_config`, `cloud_test_connection`, `cloud_upload_backup`, `cloud_download_backup`, `cloud_list_backups`, `cloud_clear`.
Service frontend : `cloudConfigure`, `cloudGetConfig`, `cloudTestConnection`, `cloudUploadBackup`, `cloudDownloadBackup`, `cloudListBackups`, `cloudClear`.

## Utilisation depuis l'interface

Les opérations sont disponibles dans **Paramètres** :

1. **Sauvegarde locale** — exporter un fichier ou restaurer depuis un fichier.
2. **Partager sur le réseau local** — démarrer/arrêter le partage du backup en mémoire.
3. **Recevoir depuis un appareil** — choisir un pair et lancer la récupération.
4. **Sauvegarde cloud** — choisir le fournisseur, saisir la configuration, tester la connexion, envoyer, lister les versions, restaurer une version ou l'alias `latest`, ou supprimer la configuration.

Le mot de passe de sauvegarde est demandé à chaque export, import et restauration cloud.

## Limites connues

- Aucune validation réseau du transfert LAN entre deux machines distinctes n'a encore été effectuée.
- Les connecteurs cloud transfèrent uniquement le blob chiffré ; aucune donnée en clair ne quitte l'appareil.

## Vérifications

```bash
cd src-tauri && cargo test backup cloud peerstream
cd src-tauri && cargo test --lib
cd frontend && npx vue-tsc --noEmit
```
