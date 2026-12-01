# 0064 Icônes d'apps au rouge de Fuze

Date : 25/11/2026.

## Contexte

Le 25/11/2026, le mainteneur demande de personnaliser « toute l'interface, partout, les apps ». Les icônes d'apps sont les dessins MacTahoe (ADR 0017), aux couleurs de leurs marques : le Dock, le lanceur et les apps GTK et Qt montrent un Finder bleu, un terminal bleu nuit, un lion orange, sans rien de Fuze. L'ADR 0044 filtre déjà ces dessins en gris à la construction du paquet, et refusait tout autre filtre. Aucune icône n'est dessinée à la main (règle du mainteneur) : le rouge passe par le même filtre que le gris.

## Décision

- `mono.js` prend une couleur en option : la même courbe de luminance que le gris, posée sur une rampe du noir au blanc qui passe par cette couleur au milieu. Les PNG embarqués restent en RGBA dans ce cas.
- `fuze-app-icons` construit une troisième copie des dessins, `$FUZE_PATH/app-icons-fuze`, teintée par `brand.red` de `themes/fuze/theme.toml`, lu au moment de la construction. Chaque thème `FuzeApps<-couleur>` a un jumeau `-fuze`, avec les dossiers de l'accent, comme `-mono`.
- `appearance.app_icons` vaut `fuze` (défaut), `color` ou `mono`. Réglages > Apparence le propose en trois choix côte à côte. Le shell prend ses dessins dans le dossier du suffixe du thème.
- Le rouge ne suit pas l'accent : c'est le rouge de la marque, comme le F.

## Conséquences

- Le paquet passe de 4,2 Mo à 6,3 Mo compressé, de 26,7 Mo à 39,7 Mo installé (mesuré le 25/11/2026).
- Une machine installée passe au rouge à la mise à jour, sauf si gris ou couleurs ont été choisis ; une migration réapplique l'apparence aux apps GTK et Qt.
- Revient sur la dernière ligne de l'ADR 0044 (« aucun autre filtre ») : il y a désormais deux filtres, le gris et le rouge.
