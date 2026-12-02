# 0065 Fichiers et Réglages dessinés par Fuze

Date : 25/11/2026.

## Contexte

Le 25/11/2026, le mainteneur demande que Fichiers et Réglages aient des icônes propres à Fuze. Au Dock, Fichiers est le visage du Finder d'Apple (dessin MacTahoe) et Réglages un engrenage générique, même teintés en rouge (ADR 0064). Aucune icône n'est dessinée à la main (règle du mainteneur) : seuls les visuels propres à Fuze, le F et Didier, déjà dans `rootfs/usr/share/fuze/brand/`, peuvent servir.

## Décision

- `fuze-app-icons` pose deux dessins parmi ceux du pack, avant les filtres : `be.fuze.Settings` (le F en `brand.paper` sur une tuile `brand.red`) et `system-file-manager` (la face de Didier, qui remplace le Finder ; d'abord `org.gnome.Nautilus`, passé à Nemo par l'ADR 0071). `packaging/fuze-app-icons/own.js` les compose depuis `fuze-head.svg`, `didier.svg` et les jetons `[brand.pack_icon]` du thème, la grille mesurée dans le pack.
- Réglages déclare `Icon=be.fuze.Settings` (au lieu de `preferences-system`, nom générique que d'autres apps prennent aussi). Le dessin de Fichiers garde le nom que Nemo déclare.
- Chaque tuile a un liseré clair, de l'épaisseur de celui du terminal dans le pack : teintées en rouge sombre par le filtre `fuze`, les tuiles se perdaient sur un fond sombre.
- Rectangles, chemins et transformations seulement : le shell dessine les icônes avec Qt SVG, sans `<svg>` imbriqué ni masque.
- Ils passent par les mêmes filtres que les autres : gris en `mono`, rouge en `fuze`.

## Conséquences

- Revient sur l'ADR 0017 pour ces deux noms : un dessin du pack est remplacé, par la recette du paquet et non par le thème.
- Le F et Didier sont les marques de Fuze III, livrées dans un paquet sous GPL pour le reste : ils n'en prennent pas la licence (`THIRD_PARTY_NOTICES.md`).
