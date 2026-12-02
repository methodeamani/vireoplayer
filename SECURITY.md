# Politique de sécurité

## Versions prises en charge

VireoPlayer est en développement actif (branche `main`). Seule la dernière version de `main` reçoit des correctifs de sécurité. Aucune version stable n'est encore publiée.

## Signaler une vulnérabilité

**Merci de ne pas ouvrir d'issue publique pour une faille de sécurité.**

Utilise le signalement privé de GitHub :

1. va dans l'onglet **Security** du dépôt ;
2. choisis **Report a vulnerability** (signalement privé) ;
3. décris la vulnérabilité, son impact et les étapes de reproduction.

Si le signalement privé n'est pas disponible, contacte le mainteneur en privé via son profil GitHub ([@methodeprog](https://github.com/methodeprog)) en évitant tout détail exploitable dans un canal public.

Merci d'inclure, si possible :

- la version ou le commit concerné et la plateforme ;
- une description du problème et de son impact ;
- les étapes de reproduction ou une preuve de concept minimale ;
- une suggestion de correction, si tu en as une.

## Périmètre

Sont particulièrement sensibles :

- le chiffrement des sauvegardes (`src-tauri/src/backup.rs`) : dérivation de clé PBKDF2, ChaCha20-Poly1305, format `.vireoplayer-backup` ;
- la signature et la vérification des messages du réseau P2R (`src-tauri/src/peerstream/`) ;
- le stockage et le chiffrement des identifiants cloud (`src-tauri/src/cloud.rs`, `src-tauri/src/security/`) ;
- la gestion de la clé d'identité locale (`identity.key`) et des clés Ed25519 ;
- les commandes Tauri exposées et leurs validations d'entrée.

## Engagement de réponse

- Accusé de réception sous quelques jours ouvrés.
- Évaluation et échanges sur la correction.
- Divulgation coordonnée : nous te tiendrons informé avant toute publication, et créditerons ta contribution si tu le souhaites.

## Bonnes pratiques pour les contributeurs

- Ne jamais committer de secret, de clé ou de fichier `.env`.
- Ne pas affaiblir les paramètres cryptographiques (itération PBKDF2, tailles de clé/nonce) sans discussion préalable.
- Signaler toute dépendance vulnérable repérée (`cargo audit`, `npm audit`).
