# 0043 Un seul vocabulaire de mouvement

Date : 08/10/2026

## Contexte

Trois moteurs animent l'OS : le shell (QML), Hyprland (Lua) et Réglages (GTK). Chacun avait ses valeurs : des durées et des courbes écrites dans le code QML, toutes les courbes, vitesses et le ressort de Hyprland dans `look.lua`, un ressort donné en raideur et amortissement pour les interrupteurs. Deux valeurs voisines ne se voyaient pas, et régler un mouvement demandait de savoir où il était écrit.

## Décision

- Tout mouvement est un token de `[animation]` dans `themes/fuze/theme.toml`, nommé par son rôle :
  - des durées en millisecondes ;
  - des courbes de Bézier cubiques dans `[animation.curve]` ;
  - des ressorts dans `[animation.spring]`, sous une seule forme, celle de Motion : la durée avant l'arrêt et le rebond.
- `fuze config export` rend ce vocabulaire dans l'unité de chaque moteur (`cli/src/motion.rs`, dans la résolution du thème) :
  - chaque ressort reçoit sa raideur, son amortissement et sa masse, que lisent les interrupteurs de Réglages ;
  - `animation.hyprland` donne à Hyprland ses courbes, ses ressorts et ses vitesses en dixièmes de seconde, au rythme (`pace`) déjà appliqué. `look.lua` n'y associe que des noms.
  - Le shell lit durées, courbes et ressorts tels quels ; `SpringValue` convertit le ressort comme Motion.
- Un lint (`test/lint.d/motion.sh`) refuse une durée, une courbe ou un ressort littéral dans `shell/`, dans la config Hyprland et dans `settings/src/`.
- Les valeurs de départ sont celles avec lesquelles le bureau bougeait. Les courbes Qt (`OutBack`, `InCubic`, `OutQuad`, `InQuad`) deviennent les Béziers qui les tracent exactement ; `InOutQuad`, en deux morceaux, devient son approximation usuelle. Les ressorts de Hyprland et des interrupteurs deviennent la durée et le rebond qui donnent le même mouvement, à 0,2 % près.

## Conséquences

- Régler un mouvement, c'est changer un token. Les valeurs voisines (les ressorts `morph` et `card`, la durée `morph` et le ressort du même nom) restent distinctes tant que leur mouvement n'a pas été revu au ralenti ; les issues qui règlent les valeurs les fusionnent.
- `curve.settle`, voisine de `curve.out`, s'y fond avec la réaction à l'appui, qui fait entrer `curve.out` dans le shell.
- Les fondus sans courbe restent linéaires : leur donner une courbe changerait ce qu'on voit.
- Le dépassement de 56 % de `curve.hover` attend la décision du mainteneur.
