# 0007 Fenêtres : mosaïque par défaut, scratchpads de première classe

Date : 02/10/2026

## Contexte

Le bureau vise ceux qui travaillent en mosaïque et s'appuient sur des scratchpads : une app (Spotify, Discord, navigateur, éditeur) rangée hors des bureaux, qui apparaît centrée par-dessus tout d'une touche et disparaît de la même touche.

## Décision

- Mosaïque par défaut (dwindle), bascule flottante par fenêtre.
- Les scratchpads font partie du produit, pas d'une config perso :
  - **une seule touche** (Super et la touche A d'un clavier AZERTY, Q en QWERTY) ouvre le dernier pad utilisé, ou le referme ;
  - pad ouvert, l'îlot central (ADR 0009) affiche la rangée des pads, comme un dock : Super+Shift et la même touche, ou les flèches, passent au suivant, Super+Shift et un chiffre sautent directement à un pad, un clic aussi ;
  - un pad reste ouvert quand on change de bureau : Super et un chiffre change toujours de bureau ;
  - on ajoute un pad depuis cette rangée, ou en attachant la fenêtre courante (son app devient un pad) ; on le retire depuis la rangée ;
  - une touche directe par pad reste possible, en option dans les réglages, pour ceux qui ont la mémoire musculaire (Super+A pour Spotify, par exemple) ;
  - un seul pad visible à la fois, ouvert sur l'écran courant, recentré et redimensionné quand il change d'écran, recentré à chaque ouverture et en sortie de plein écran. Un pad ne se maximise jamais : il flotte au-dessus du bureau, et une demande de maximisation, de l'app ou de l'utilisateur, le ramène à sa taille ;
  - l'app de chaque pad démarre avec la session, cachée dans son pad : appelé, il s'affiche aussitôt, sans attendre que l'app démarre. Fermée, elle est relancée à la prochaine ouverture du pad ;
  - **attacher / détacher** : le même geste sort la fenêtre du pad pour en faire une fenêtre tuilée ordinaire, ou la renvoie dans son pad. Sortie, elle quitte la rangée de l'îlot jusqu'à son retour ;
  - pour une app multi-fenêtre (navigateur), seule la fenêtre que le pad a lancée y reste : les suivantes, comme un lien ouvert depuis une autre app, sortent en mosaïque.
  - un pad de navigateur ne garde jamais deux fenêtres, quel que soit le chemin (raccourci, glisser, `hyprctl`, Lua de l'utilisateur) : `window.move_to_workspace` renvoie l'intruse à l'écran, et un rechargement répare un pad déjà doublé. La touche flottante n'y envoie que la fenêtre qui en est sortie, si le pad est vide.
- La proportion du pad par rapport à l'écran est un token de thème.

## Conséquences

- Le comportement repose sur des événements Hyprland (ouverture, focus), écrits une fois dans le cœur et pas dans la config utilisateur.
- Les mesures déjà faites sur le PC AMD de test sont reprises dans `docs/pitfalls.md`.

## Pourquoi une touche plus une rangée, plutôt qu'une touche par app

- Une touche par app est le plus rapide (un seul geste) mais ne passe pas à l'échelle : chaque nouveau pad consomme une touche, et rien ne montre à l'utilisateur quels pads existent.
- Une touche unique avec la rangée coûte un geste de plus pour changer de pad, mais elle se découvre seule, ne consomme qu'une touche et rouvre directement le pad le plus probable (le dernier).
- Les deux cohabitent : la rangée par défaut, les touches directes en option.
