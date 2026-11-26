# ADR 0002 — Sauvegardes chiffrées et transport sans serveur central

- Statut : accepté
- Date : 2026-11-26

## Contexte

Les données de Vireo (bibliothèque, playlists, historique, favoris, identité Ed25519, pages P2R) vivent dans SQLite sur l'appareil. L'utilisateur doit pouvoir les sauvegarder et les restaurer, y compris sur une nouvelle machine, sans compte obligatoire ni serveur central, dans l'esprit donationware et local-first du projet.

Il faut concilier :

- confidentialité : aucune donnée en clair ne doit transiter ;
- simplicité : un seul format de fichier pour tous les transports ;
- indépendance : pas de service propriétaire imposé ;
- réversibilité : pouvoir déposer le fichier sur un stockage choisi par l'utilisateur.

## Décision

Adopter un fichier `.vireo-backup` unique, chiffré côté application, et trois modes de transport.

1. **Format et chiffrement** — JSON `BackupData` chiffré avec **ChaCha20-Poly1305**, clé dérivée par **PBKDF2-HMAC-SHA256** (sel 16 octets, 100 000 itérations, clé 32 octets), précédé d'une magie `VIREO_BACKUP_V1` et du sel ; nonce de 12 octets stocké en tête du bloc chiffré. Le mot de passe n'est jamais stocké ni transmis.
2. **Transport local (phase 1)** — export/import de fichier via commandes Tauri.
3. **Transport LAN (phase 2)** — partage en mémoire du blob déjà chiffré et récupération par blocs de 32 Kio via le réseau P2R local, avec requête/réponse signées Ed25519.
4. **Transport cloud (phase 3)** — WebDAV, S3 (SigV4, path-style, clé fixe) ou dossier local. Les identifiants du connecteur sont chiffrés au repos avec la clé d'identité locale.

## Conséquences

- Un seul format, donc code d'export/import réutilisé par les trois phases.
- La sécurité repose sur le mot de passe utilisateur pour le contenu, et sur la clé d'identité locale pour les identifiants cloud.
- L'identité et sa clé privée sont incluses dans le backup pour permettre la reprise complète du compte ; le fichier doit donc être conservé de façon sûre.
- La phase 2 ne peut pas transférer entre deux appareils partageant déjà le même `user_id`, car la découverte P2R ignore les pairs de même identifiant. Une refonte de l'identité de pair (séparer `peer_id` de `user_id`) est hors périmètre et pourra faire l'objet d'un ADR ultérieur.
- S3 est limité à une clé d'objet fixe (`vireo/vireo-backup.latest.vireo-backup`) : un seul backup « latest » par destination.
- Aucune télémétrie ni serveur central n'est requis ; la confidentialité reste locale-first.
