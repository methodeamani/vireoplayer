# Traductions

Les fichiers `fr.json` et `en.json` sont la source des traductions de l'interface. Le français est la langue par défaut.

Pour ajouter une langue :

1. Copier `fr.json` vers `<code>.json`.
2. Traduire les valeurs sans modifier les clés.
3. Déclarer la locale dans `frontend/src/i18n/index.ts`.
4. Vérifier que l'interface reste lisible avec des libellés plus longs.
