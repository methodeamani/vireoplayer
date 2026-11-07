# Changelog

Toutes les évolutions notables de Vireo sont documentées dans ce fichier.
Le format suit [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/).

## [Unreleased]

### Ajouté

- Socle du monorepo Vue 3 / Quasar / TypeScript.
- Application Tauri 2 et commandes Rust initiales.
- Bridge libVLC à chargement dynamique.
- Schéma SQLite pour paramètres, playlists, historique, favoris, bibliothèque et sources.
- Interface sombre, navigation, lecteur, bibliothèque, playlists, streaming, paramètres et à propos.
- Infrastructure de traduction français / anglais.
- Documentation d'architecture, de développement et de licences.
- Sélection des pistes audio et sous-titres intégrées via le bridge libVLC.
- Application de la taille et de la couleur des sous-titres au lancement suivant.
- Reprise automatique de la lecture et favoris dans la bibliothèque.
- Migration versionnée du schéma SQLite (colonne `kind` des favoris).
- Scan de bibliothèque non bloquant avec progression en temps réel.
- Tri de la bibliothèque par titre, modification, taille ou date d’ajout, avec ordre croissant/décroissant.
- Initialisation de la cible Android Tauri (`src-tauri/gen/android`) et des cibles Rust associées.
- Prise en charge des URI `content://` et `android.resource://` pour l'ouverture de médias Android.

### Limites connues

- La sortie vidéo native Android et l'intégration du SDK libVLC Android restent à finaliser.
