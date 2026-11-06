# ADR 0001 — libVLC comme moteur principal

- Statut : accepté provisoirement (Phase 0)
- Date : 2026-11-02

## Contexte

Le lecteur doit gérer de nombreux conteneurs, codecs, sous-titres, pistes audio et, à terme, des flux réseau. Développer des codecs ou un pipeline complet n'est pas réaliste pour un projet donationware.

## Décision

Utiliser libVLC 3 via un bridge Rust dédié, chargé dynamiquement à l'exécution. Le bridge expose une API minimale et stable ; l'interface ne dépend jamais directement de libVLC.

libmpv reste une solution de comparaison et de repli si le rendu natif ou l'empaquetage libVLC s'avère trop complexe.

## Conséquences

- Le rendu vidéo doit utiliser une surface native (HWND / XID), pas un flux d'images vers Vue.
- libVLC et ses plugins doivent être fournis ou détectés sur chaque plateforme.
- Les licences et obligations de redistribution doivent être auditées.
- Le bridge isole les pointeurs FFI et permet un remplacement futur du moteur.
- Le prototype Windows/Linux est bloquant avant toute fonctionnalité avancée.
