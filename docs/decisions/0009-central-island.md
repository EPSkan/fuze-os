# 0009 Bureau : une barre par écran, avec un îlot central qui se transforme

Date : 02/10/2026, révisée le même jour, le 03/10/2026 et le 07/10/2026. Les trois capsules, leur noir et l'ouverture au survol sont remplacés par l'ADR 0069.

## Contexte

Les barres classiques empilent des rectangles de widgets. Une barre « pill » déjà construite pour Hyprland montre que les surfaces (lanceur, média, réseau, réglages rapides…) naissent de la barre elle-même. Les barres Hyprland, niri et macOS partagent pourtant une organisation que tout le monde reconnaît : les bureaux à gauche, l'état du système à droite.

## Décision

- Une barre en haut de chaque écran, en trois capsules noires :
  - à gauche, les bureaux de cet écran (le bureau actif en pilule large, un clic pour changer) ;
  - au centre, l'îlot : un champ de recherche au repos, comme Spotlight. Sous le pointeur, il rétrécit et des boutons ronds sortent de son extrémité (capture d'écran, notifications, presse-papiers, réglages). Le lanceur est ce même champ (Super+Entrée ou un clic) : on y tape, les résultats poussent dessous (`shell/Spotlight`). Le presse-papiers aussi : le champ prend son glyphe et liste l'historique avant toute saisie. L'îlot se transforme (morph) pour afficher l'historique des notifications, une notification, l'OSD, le morceau en cours, la rangée des pads et la demande de mot de passe ;
  - à droite, l'état : réseau, Bluetooth, son et batterie dans une capsule, puis la date et l'heure dans une autre. Bluetooth et batterie n'apparaissent que si le matériel existe. Le survol éclaircit l'icône ; seul le clic ouvre le menu. Celui-ci grandit par morph sous la capsule, séparé par `island.gap`, sans jonction permanente. Un second clic, Échap ou un clic ailleurs le ferme. Le lien vers les Réglages est au pied du menu. Le calendrier permet de changer de mois ; les comptes y sont raccordés par l'ADR 0032.
- Le morph est une seule forme : elle change de taille sur le ressort `animation.spring.morph`, l'ancien contenu s'efface tout de suite, le nouveau apparaît quand la forme est presque là (`Morph.qml`). La surface Wayland grandit d'un coup et ne rétrécit qu'à la fin, pour ne jamais être redimensionnée à chaque image.
- Il n'y a qu'un lanceur, le champ de l'îlot. La saisie cherche dans les apps et les actions système (se déconnecter, redémarrer, éteindre).
- L'échelle d'affichage et la taille du texte ne sont pas dans la barre : elles vivent dans l'app Réglages.
- Les icônes sont les glyphes de `shell/Commons/glyphs.js` (Phosphor, ADR 0028), dessinés en vecteur.

## Conséquences

- Les pochettes d'album ne s'affichent que si le lecteur donne un fichier local : une adresse web ferait sortir le shell lui-même sur le réseau.
- Les capsules latérales ont la hauteur de l'îlot (`island.height`). Les pastilles des bureaux suivent `workspaces` ; leur changement de forme et les interrupteurs suivent le ressort `animation.spring.toggle`, sans repartir de zéro lors d'une inversion.
- Les capsules partagent les tokens de l'îlot ; l'îlot et les menus d'état partagent `Morph`. Un lint interdit aux vues de la barre toute couleur qui n'est pas un token de l'îlot.
