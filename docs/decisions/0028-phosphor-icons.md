# 0028 Les icônes du bureau viennent de Phosphor, en Bold

Date : 06/10/2026

## Contexte

Les glyphes de `glyphs.js` venaient de Nucleo, un pack pensé pour le web. Il lui manquait des icônes de bureau : son `bluetooth` était un pictogramme de nœuds, son `ethernet` un routeur, et il n'avait ni Bluetooth connecté, ni luminosité basse, ni casque ou manette. Sa licence limite un projet open source à 100 icônes (75 utilisées) et demande l'accord de Nucleo avant une vente du système.

Les shells Hyprland publiés utilisent surtout des polices d'icônes : Material Symbols Rounded, Nerd Fonts, Tabler, Phosphor Bold. Comparés sur les icônes du bureau, seuls Phosphor et Material couvrent tous les états réseau, Bluetooth et batterie.

## Décision

- Les glyphes sont ceux de Phosphor (MIT), en Bold : un trait épais qui reste lisible en petit dans l'île, comme les ricers l'aiment, avec des courbes douces. Les contrôles média sont en Fill, pleins comme les dessinent les lecteurs.
- Ils restent des tracés dans `glyphs.js` (grille de 256), pas une police : le shell, les Réglages et la police du terminal (ADR 0019) les lisent tels quels, et un glyphe à nous s'y ajoute en une ligne. Le trait est dessiné par nos composants à l'épaisseur du thème (`theme.icon.stroke`, 2,25 dans une boîte de 24, le 24 sur 256 de Phosphor Bold).
- Les logos de marques ne viennent pas de Phosphor et restent ceux de leurs propriétaires.
- Les batteries, la feuille d'économie d'énergie et la jauge de performance utilisent Regular : leur trait de 1,5 est indiqué sur le glyphe et respecté par le shell, les Réglages et la police du terminal. La jauge remplace l'éclair.
- La mention MIT de Phosphor est dans `THIRD_PARTY_NOTICES.md`, livré dans `/usr/share/licenses/fuze`, et `test/lint.d/icons.sh` en vérifie la présence.

## Écartés

- Lucide : le pack de tous les sites et de toutes les apps générées, le bureau leur ressemblerait.
- Material Symbols Rounded : le look rice le plus répandu, mais trop d'angles droits et l'allure d'Android.
- Une police d'icônes à la place des tracés : alignement sur la ligne de base à reprendre par icône, un second chemin pour les Réglages en GTK, une police à recompiler pour chaque glyphe à nous.
- Les Nerd Fonts : dix packs de dessins différents dans une case de terminal, sous plusieurs licences.

## Conséquences

- Plus de plafond d'icônes ni d'accord à demander pour vendre le système.
- Un glyphe s'ajoute quand quelque chose le dessine, avec sa boîte (`box`), que le test de `cli/src/icon_font.rs` donne quand elle manque.
