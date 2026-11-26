# Licences et conformité

## Statut

Vireo est distribué sous **GNU General Public License v3.0 or later** (GPL-3.0-or-later), voir le fichier [LICENSE](../LICENSE). Le modèle donationware est compatible avec cette licence : le code reste ouvert et redistribuable, et les dons financent le développement sans réserver de fonctionnalité.

Les contributions (code, documentation, traductions) sont acceptées sous cette même licence ; voir [CONTRIBUTING.md](../CONTRIBUTING.md).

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
