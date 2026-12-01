# 0044 Icônes d'apps monochromes, filtrées à la construction

Date : 09/10/2026.

## Contexte

Il faut un réglage qui passe toutes les icônes d'apps en gris, avec un filtre teinté choisi parmi onze : luminance `0.2126 R + 0.7152 G + 0.0722 B`, puis la courbe linéaire par morceaux `(0, 0.10)`, `(0.5, 0.35)`, `(1, 1)` sur les trois canaux, l'alpha intact. Un filtre en temps réel dans le shell coûterait à chaque image sous VirGL. Les dessins MacTahoe portent leurs couleurs dans le SVG (remplissages, traits, arrêts de dégradé, ombres) et, pour la plupart, dans des PNG embarqués en base64 : 1 548 images, en RGBA 8 bits ou en palette.

Filtrer un PNG demande de le décompresser et de le recompresser. Rust n'a pour cela aucune crate dans nos dépendances, bash ne sait pas le faire. Node, déjà dans la machine de construction pour les tests, le fait avec son seul module `zlib`.

## Décision

- `fuze-app-icons` calcule les icônes monochromes à sa construction, avec `packaging/fuze-app-icons/mono.js` (Node, sans module tiers). Elles vont dans `$FUZE_PATH/app-icons-mono`, avec le même index `names`.
- Chaque thème `FuzeApps<-couleur>` a son jumeau `FuzeApps<-couleur>-mono` : mêmes dossiers de l'accent (lien), dessins d'apps en gris.
- Le réglage `appearance.app_icons` vaut `color` (défaut) ou `mono`, validé par `fuze`. `mono` ajoute `-mono` au nom du thème d'icônes que `fuze appearance` donne à GTK et Qt. Le shell (Dock, recherche, îlot) prend ses dessins dans `app-icons-mono`. Réglages > Apparence l'expose par l'interrupteur commun.
- JavaScript sous Node est accepté dans `packaging/` pour l'outillage de build seulement. Rien de ce code n'est livré ni exécuté sur la machine de l'utilisateur.
- Aucun autre filtre, aucun réglage d'intensité.

## Conséquences

- Le paquet passe de 1,76 Mo à 3,31 Mo compressé, de 14,6 Mo à 26,4 Mo installé. Les PNG RGBA deviennent gris et alpha, ce qui réduit les dessins filtrés (14 Mo contre 16 Mo).
- Une couleur ou un format d'image que le script ne connaît pas fait échouer la construction : une mise à jour du pack ne livre jamais une icône à moitié colorée.
- Une forme sans couleur déclarée, noire par défaut, reçoit le noir de la courbe par un `fill` posé sur la racine du SVG.
- Une matrice `feColorMatrix` qui transforme la couleur source, au lieu d'en peindre une fixe, est laissée telle quelle : sa source est déjà grise.
