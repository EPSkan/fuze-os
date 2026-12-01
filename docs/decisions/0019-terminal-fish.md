# 0019 Le terminal : fish dans Ghostty, un prompt et un accueil aux couleurs du thème

Date : 03/10/2026

## Contexte

Ghostty est le terminal par défaut. Avec bash et ses réglages d'usine, il n'avait ni suggestions, ni coloration, ni prompt lisible, et ses couleurs n'étaient pas les nôtres. Le terminal doit aussi rester utilisable par les scripts, SSH et les agents IA, qui attendent un shell POSIX.

## Décision

- fish est le shell interactif de Ghostty seulement (`command = fish`, écrit par `fuze appearance`). Le shell de connexion reste bash : scripts, `ssh machine commande`, services et agents ne voient jamais fish.
- La config de fish est livrée comme drop-in système (`/usr/share/fish/vendor_conf.d/fuze.fish`). Ses couleurs sont des noms de couleurs du terminal, jamais des valeurs : elles suivent la palette du thème. La config de l'utilisateur passe après et l'emporte.
- La palette du terminal (`ansi_0` à `ansi_15`, dans chaque palette du thème) est faite de gris à quatre profondeurs (commande, texte, options, commentaires) : le terminal garde du relief en duotone. `fuze theme check` en vérifie la neutralité et le contraste.
- Le prompt est starship (`$FUZE_PATH/terminal/starship.toml`, couleurs du terminal), sauf si l'utilisateur a le sien. Ses icônes sont celles du bureau : une police à nous, `Fuze Icons`, construite au paquet depuis `glyphs.js` (`fuze theme icons`), traits changés en contours à l'épaisseur du thème. Chaque icône est dessinée dans deux cases, la seconde vide (une espace) : Ghostty la laisse alors telle quelle au lieu de la réduire à une case. Les icônes de la Nerd Font, d'un autre dessin, ne servent plus au prompt.
- Un Ghostty ouvert sur la machine, dans une fenêtre assez grande pour la montrer entière, accueille avec la tête du logo Fuze, une image dans le rouge de la marque (sa version claire sur un terminal sombre), et l'heure et la date à côté, rien d'autre (`fuze greeting`). L'image passe par le protocole graphique de Kitty, en caractères de substitution : les cases tiennent des caractères qui désignent l'image, si bien que renvoyer l'image sous le même identifiant repeint la tête déjà affichée. Au changement de mode, `fuze appearance` pose la variable universelle `__fuze_mode` de fish ; chaque fish qui a accueilli la voit changer et renvoie la tête dans la nouvelle couleur. C'est un décor : jamais en SSH, jamais dans un autre terminal. Réglage `terminal.greeting`.
- Le fond du terminal, comme celui des apps GTK 4, peut être translucide (`translucency.apps`, 0,8, une seule valeur pour toutes, réglable dans Réglages > Apparence > Transparence, avec `appearance.translucent`, coupé par défaut depuis le 13/10/2026 : le voile détonnait à côté des barres latérales et des cartes opaques de la même fenêtre), le texte reste opaque : Ghostty ne rend translucide que son fond. Ce qui transparaît est flouté par Hyprland, seul à pouvoir le faire sous Wayland (Ghostty ne sait flouter son fond que sous macOS et KDE). Le flou est actif par défaut, rayon 10, deux passes. Mesuré dans la VM, Ghostty au repos sur le fond d'écran : charge de QEMU entre 15 et 55 % avec ou sans flou, l'écart se perd dans le bruit, parce que le flou d'un fond fixe n'est calculé qu'une fois. Le coût réel viendra d'une fenêtre translucide flottant au-dessus d'un contenu qui bouge : à mesurer quand ce cas existera.
- La police de code est JetBrains Mono en version Nerd Font : les mêmes lettres, plus les icônes. Taille `font.px.mono`, 15 px à 13.

## Écartés

- fish comme shell de connexion : les commandes non POSIX casseraient scripts, SSH et agents.
- Un panneau d'informations sur la machine (noyau, paquets, mémoire, façon fastfetch) : du bruit à chaque terminal ouvert, sans intérêt au quotidien.
- La tête en caractères (Braille, puis une police à nous, une case par glyphe) : elle suivait la couleur du texte d'elle-même, mais restait moins juste qu'une image. Le logo complet (tête, ® et nom) : trop large, la tête seule suffit.
- Un fond translucide sans flou : le texte devient illisible, et le flou est coupé par défaut (ADR 0002).

## Conséquences

- Le prompt affiche aussi le commit en HEAD détachée, les opérations Git en cours et les compteurs des états. Hors Ghostty ou en SSH, fish choisit une variante texte générée depuis la même configuration : aucune police particulière n'est nécessaire. `STARSHIP_CONFIG` explicite et le fichier personnel dans le répertoire de configuration XDG restent prioritaires.
- Un bout de script bash collé dans le terminal (`for … do … done`, `<<EOF`) ne passe pas dans fish : taper `bash` d'abord.
- Les raccourcis Ctrl+C et Ctrl+V copient et collent quand il y a une sélection, comme sous Windows ; sans sélection, Ctrl+C interrompt toujours.
