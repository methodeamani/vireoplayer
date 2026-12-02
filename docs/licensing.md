# Licences et conformité

## Statut

VireoPlayer est distribué sous **double licence MIT OR Apache-2.0**, au choix. Voir [LICENSE-MIT](../LICENSE-MIT) et [LICENSE-APACHE](../LICENSE-APACHE). Le logiciel reste entièrement gratuit, sans publicité, sans abonnement et sans fonctionnalité payante ; les dons et le sponsoring volontaire financent le développement sans contrepartie fonctionnelle.

Les contributions (code, documentation, traductions) sont acceptées sous cette même double licence ; voir [CONTRIBUTING.md](../CONTRIBUTING.md).

## Composants à auditer

| Composant | Rôle | Licence à vérifier |
| --- | --- | --- |
| libVLC / VLC | Moteur multimédia | LGPL 2.1+ avec composants GPL ; vérifier les modules redistribués |
| FFmpeg (via VLC) | Codecs | LGPL/GPL selon la configuration |
| Tauri | Application de bureau | Apache-2.0 / MIT |
| Vue, Quasar, Pinia, Vue Router | Interface | MIT |
| Rust crates | Backend | Vérifier chaque crate (cargo-license / cargo-deny) |
| Polices et icônes | Ressources graphiques | Vérifier les notices et attributions |

## Obligations avant publication

- Produire un inventaire logiciel (SBOM) par version.
- Vérifier la licence exacte de chaque plugin et codec redistribué.
- Fournir les notices d'attribution requises.
- Fournir le code source correspondant ou une offre écrite lorsque la licence l'exige.
- Vérifier les licences des icônes, polices, captures et ressources graphiques.
- Ne pas supposer que tous les composants VLC partagent la même licence.
- Faire vérifier les obligations de redistribution avant publication.

## Empaquetage

Les obligations et les codecs disponibles peuvent différer entre Windows et Linux, ainsi qu'entre un paquet système et un paquet autonome. La stratégie d'empaquetage doit être validée par plateforme.
