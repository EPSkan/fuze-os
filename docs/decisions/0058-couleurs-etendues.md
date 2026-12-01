# 0058 Les couleurs étendues d'un écran, et deux écrans jamais au même endroit

Date : 31/10/2026.

## Contexte

Une position stockée par écran peut en recouvrir une autre : les écrans vont et viennent, et `reflow` lisait une dalle éteinte par le capot comme si elle était là. Le Lenovo a fini avec deux écrans en `0x0`. Le pointeur s'affiche alors sur les deux, chaque clic tombe sur les deux, et Hyprland retire de la zone à repeindre d'un contour tout écran qui n'affiche pas sa fenêtre : seuls des morceaux du contour se mettaient à jour.

Rien ne gérait non plus les couleurs : un écran capable de HDR ou de wide gamut restait en sRGB, sans moyen d'en sortir. L'EDID du RTK HG560T34 annonce des primaires de la taille de sRGB (1,02 fois sa surface), et pourtant BT.2020 et PQ dans son bloc CTA, sur une dalle vendue pour 145 % de sRGB. La gamme de la dalle ne se lit donc pas dans ses primaires.

## Décision

- Le compositeur garantit l'invariant : à chaque changement d'écrans, si deux écrans utilisés se recouvrent, le dernier passe à droite (`separate` dans `monitors.lua`), sans rien écrire. C'est le seul endroit par lequel tout passe : une édition à la main, un `user.lua`, deux règles posées à deux bureaux différents.
- `fuze displays arrange` refuse un recouvrement. `fuze displays list` montre où le compositeur a vraiment mis les écrans, et compte éteint un écran que le compositeur a éteint.
- Un écran se règle à part dans Réglages : on le choisit sur le plan, et le plan suit la largeur de la page, pour ne jamais imposer à la fenêtre plus large que sa tuile.
- Couleurs étendues et HDR sont deux réglages, comme dans KWin : l'un élargit la gamme, l'autre change le signal.
- « Couleurs » : Standard ou Étendues, proposé si l'EDID le permet. `cm = "wide"` si l'écran annonce BT.2020 : conteneur BT.2020 dans le signal SDR, le seul moyen de lui dire quelles couleurs arrivent, à pleine luminosité. Sinon `edid` si ses primaires dépassent 1,15 fois sRGB. Toujours en 10 bits.
- « HDR » : proposé si l'écran annonce BT.2020 et PQ. Le blanc du bureau est une calibration, en nits, curseur compris entre 100 et la crête de l'EDID. Il part de la valeur de KWin : la moyenne de l'EDID, bornée à 200 et 500. Un blanc à 203 nits rendait le RTK nettement plus terne que Standard, sa moyenne annoncée étant de 486. Le noir SDR passe à 0,005 nit, le 0,2 de Hyprland donnant un noir gris.
- Par défaut Standard : un EDID peut mentir, et une image fausse à l'installation serait pire que des couleurs sages.

## Conséquences

- `monitors.lua` repose chaque règle avec ses couleurs : un `hl.monitor` sans `cm` ramènerait l'écran en sRGB.
- La VM n'a pas d'EDID large : le choix n'y paraît pas.
- Une position stockée peut rester fausse : le compositeur la corrige à chaque démarrage, et le premier déplacement dans Réglages la réécrit.
