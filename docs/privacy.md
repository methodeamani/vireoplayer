# Politique de confidentialité VireoPlayer

## Vue d'ensemble
VireoPlayer est un lecteur multimédia local qui respecte votre vie privée. Nous ne collectons aucune donnée personnelle sans votre consentement explicite.

## Données collectées
- **Paramètres utilisateur** : thème, langue, préférences de lecteur (stockées localement dans vireoplayer.sqlite3)
- **Statistiques d'usage** : optionnel, activé via les paramètres share_statistics
- **Identifiant utilisateur** : ID généré localement, pas de suivi externe

## Stockage cloud
VireoPlayer propose des connecteurs de sauvegarde vers WebDAV, S3 (compatible) ou un dossier local :
- Les sauvegardes sont chiffrées côté application avec votre mot de passe ; l'hébergeur ne voit que des données chiffrées.
- Les identifiants du connecteur sont stockés localement et chiffrés avec la clé d'identité de l'appareil.
- VireoPlayer n'accède au stockage que pour déposer ou récupérer la sauvegarde que vous déclenchez.
- Le transfert sur le réseau local ne passe par aucun serveur central.

## Fournisseurs d'IA
Les modules IA (voix, musique, séparation, etc.) peuvent utiliser des moteurs locaux embarqués ou des API cloud tierces :
- **Moteurs locaux** : tout le traitement reste sur votre appareil, aucune donnée ne sort.
- **API cloud** : vous choisissez d'activer un fournisseur ; les données concernées (audio, texte) sont envoyées à ce tiers avec votre consentement explicite.
- Les clés API sont chiffrées au repos avec la clé d'identité locale.
- Aucun fournisseur n'est activé par défaut ; l'opt-in est requis.
- La configuration réside dans les Paramètres > Fournisseurs IA.

## Droits de l'utilisateur
Vous pouvez :
- Supprimer vos données locales à tout moment via les paramètres
- Désactiver le partage de statistiques
- Désinstaller l'application (les données sont supprimées si choix fait)
- Exporter vos playlists et préférences

## Modifications de cette politique
Des mises à jour seront publiées dans l'application. Vérifiez régulièrement la section À propos.

## Nous contacter
Pour toute question concernant la confidentialité : voir la page À propos dans l'application.