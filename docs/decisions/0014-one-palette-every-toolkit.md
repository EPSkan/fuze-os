# 0014 Une palette, toutes les boîtes à outils : libadwaita, adw-gtk3, qt5ct et qt6ct

Date : 03/10/2026

## Contexte

Le thème (`themes/<thème>/theme.toml`) pilotait le shell et Hyprland, mais les apps ne recevaient que l'accent. Le reste venait des gris d'Adwaita, légèrement bleutés, et chaque app en prend un différent selon son rôle : Fichiers peint sa liste avec la couleur des vues (`view_bg_color`), Réglages ses pages avec celle des fenêtres (`window_bg_color`). Deux apps ouvertes côte à côte montraient deux gris. Les apps GTK 3 et Qt n'avaient rien du thème.

## Décision

- Les tokens d'app vivent dans la palette du thème, avec les autres : `surface` (fenêtres et vues, un seul gris), `sidebar`, `card`, `popover`, `shade` et les états (`destructive`, `success`, `warning`, `error`), soumis au duotone et au contraste de `fuze theme check`.
- `fuze appearance` traduit ces tokens pour chaque boîte à outils, à la connexion et après chaque réglage :
  - GTK 4 et libadwaita : toutes les couleurs nommées de libadwaita en variables CSS, les deux modes dans `@media (prefers-color-scheme)`, que libadwaita réévalue à chaque changement de mode dans les apps ouvertes.
  - GTK 3 : deux thèmes à nous, `fuze` et `fuze-dark`, écrits dans `~/.local/share/themes` : la feuille d'adw-gtk3 (paquet `adw-gtk-theme`, dessiné comme libadwaita) suivie des mêmes noms en `@define-color`. GTK 3 ne relit jamais le `gtk.css` de l'utilisateur, mais recharge son thème quand la clé `gtk-theme` change de nom, donc à chaque changement de mode (mesuré dans la VM : une feuille utilisateur restait sombre après le passage en clair).
  - Ghostty : deux thèmes à nous, `fuze` et `fuze-dark`, dans `~/.config/ghostty/themes`, entre lesquels Ghostty bascule seul avec le mode du bureau (`theme = light:…,dark:…`), plus la police mono du thème, dans `~/.config/ghostty/fuze`. La config de l'utilisateur gagne une seule ligne, `config-file = ?fuze`. Les 16 couleurs du terminal viennent des tokens d'état (rouge = `error`, vert = `success`…) : un thème qui donne une teinte à ses états la donne au terminal. Un terminal ouvert relit tout sur SIGUSR2 (vérifié, version 1.3.1).
  - Polices : `sans-serif` et `monospace` de fontconfig deviennent les polices du thème, pour tout ce qui ne lit ni GSettings ni qt5ct (navigateurs, Electron, terminaux).
  - Qt 5 et Qt 6 : qt5ct et qt6ct, style Fusion, palette générée, polices et icônes du thème. `QT_QPA_PLATFORMTHEME=qt5ct` couvre les deux : le greffon de qt6ct répond aussi à ce nom (vérifié dans le binaire, version 0.11). Les deux surveillent leur dossier et appliquent un changement aux apps ouvertes.
- La table de correspondance (couleur nommée vers token) est unique, dans `cli/src/appearance.rs`. Un test garantit que fenêtres, vues, barres de titre et dialogues prennent le même token, dans GTK 4, GTK 3 et Qt.

## Écartés

- Kvantum : un moteur de thèmes SVG. Il faudrait dessiner et maintenir un thème entier pour obtenir ce que Fusion fait avec une palette, et il ne suit pas un changement de palette sans redémarrer l'app.
- Le thème de plateforme `xdgdesktopportal` de Qt 6 : il lit le mode sombre du portail, mais applique la palette sombre de Fusion, pas la nôtre, et ne couvre pas Qt 5.
- Écrire `gtk-4.0/gtk.css` avec la seule palette active : libadwaita ne relit ce fichier qu'au changement de `color-scheme`, et l'ordre écriture puis bascule deviendrait une course.
- Recolorer GTK 3 par `~/.config/gtk-3.0/gtk.css` : jamais relu, le mode ne changerait pas en direct.

## Conséquences

- `qt5ct.conf` et `qt6ct.conf` appartiennent à `fuze` : une édition à la main y est écrasée. Une surcharge passe par le thème. Pour Ghostty, un fichier inclus se charge après la config qui l'inclut : nos couleurs et notre police l'emportent sur celles de l'utilisateur.
- Changer de thème sans changer de mode atteint les apps GTK ouvertes à leur prochain lancement seulement : rien ne leur dit de relire leurs feuilles.
- `gnome-themes-extra` (Adwaita-dark pour GTK 3) n'est plus installé.
