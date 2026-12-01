# 0023 Banc d'animation : la VM filmée au ralenti, lue image par image

Date : 05/10/2026

## Contexte

Chaque animation du bureau doit être vérifiée image par image avant les testeurs. Une capture fixe ne montre pas un tremblement, un rebond de trop ou une forme qui se déchire pendant une fraction de seconde. Le shell est en QML, rendu par Quickshell dans Hyprland : il ne s'affiche pas dans un navigateur, et rien ne permet de le mettre en pause ni de revenir en arrière.

## Décision

- On filme la vraie VM. `tools/anim record` joue des scénarios (survol, sortie, passage rapide, interruption, notifications, mot de passe, volume, cartes) dans les deux modes, et enregistre chaque fois la partie de l'écran concernée avec `wf-recorder`, dans l'invité.
- Le ralenti se fait à la source : le banc pose `theme.animation.pace` à 4 (par défaut) dans la surcharge de l'utilisateur, au-delà de ce que Réglages propose (0,5 à 2). Chaque animation dure 4 fois plus longtemps, et la vidéo en contient 4 fois plus d'images. Les horodatages sont ceux de l'écran (144 Hz dans la VM du lanceur) : pas de cadence forcée, qui fausserait le temps.
- `tools/anim serve` sert `build/anim/` en local (`0.0.0.0`, port 4730). La page (`tools/anim.html`, la seule page HTML du dépôt) lit chaque vidéo à la vitesse réelle (lecture `pace` fois plus rapide), à 0,5 et à 0,25, avec pause, curseur de position, image par image et zoom sans lissage. Le temps affiché est en millisecondes réelles.
- `wf-recorder` rejoint la liste des paquets de l'image de dev (`tools/image/packages`), à côté de `grim`. Une VM déjà construite l'installe au premier `tools/anim record`. Rien de tout cela n'est livré.
- Le banc remet tout en place en sortant, même interrompu : thème et apparence de l'utilisateur, volume, fenêtres ouvertes pour les scénarios.

## Conséquences

- Ce que l'on voit est exactement ce que dessine la VM (VirGL), pointeur compris. Ce n'est pas le rendu du PC AMD de test : un défaut propre au matériel se vérifie là-bas.
- Les animations de Hyprland (fenêtres, bureaux) suivent aussi `pace` (`look.lua`) : elles sont ralenties de la même façon.
- Les positions des éléments de la barre sont calculées depuis les bords et le centre d'un écran de 2560 points de large. Un changement de disposition de la barre demande de les revoir dans `tools/anim`.
