# 0072 Des têtes qui rebondissent dans Réglages

Date : 02/12/2026.

## Contexte

Le 02/12/2026, le mainteneur demande que Réglages soit « drôle et marquant », avec de vraies images plutôt que du texte. Sur maquette, il retient une tête de Fuze détourée qui rebondit sur la page comme le logo d'un lecteur DVD en veille, une autre tête à chaque rebond, puis l'ajout de Doug, son chien. Montrée partout (verrouillage, lanceur, Dock), l'idée devient pénible plutôt que drôle : il la limite à deux pages.

## Décision

- Les pages Général et Son de Réglages portent, au-dessus de leurs lignes, une tête qui dérive en ligne droite et rebondit sur les bords de la page. À chaque bord touché, une tête est tirée au hasard parmi celles de `rootfs/usr/share/fuze/heads/`. La tête ne reçoit aucun clic : les lignes en dessous restent utilisables.
- Huit têtes en PNG transparent : six de Fuze, détourées depuis les avatars (ADR 0061), deux de Doug, tirées du clip et de la chanson « Moi c'est Doug ». Le fond est retiré par u2net, comme pour les photos de l'ADR 0061, puis le cou et les épaules sont fondus pour ne garder que la tête.
- Taille et vitesse sont des jetons du thème : `brand.head_size` et `brand.head_speed`.
- Si l'utilisateur a coupé les animations du système, la tête reste immobile.
- `test/lint.d/images.sh` accepte ce dossier en plus des fonds d'écran et des avatars.

## Conséquences

- Aucun réglage ne coupe les têtes : le mainteneur ne l'a pas demandé, et elles restent limitées à deux pages.
- Trois têtes ont le haut coupé à plat (le colis, statistiques, le nez de Doug), parce que leur image d'origine est cadrée trop serré.
- Les têtes sont l'image de Fuze III et de son chien : elles suivent les conditions de l'ADR 0061 (`THIRD_PARTY_NOTICES.md`). Aucune autre personne n'y figure sans son accord écrit.
