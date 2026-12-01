# 0066 La tête de Fuze au Dock et sur les comptes

Date : 25/11/2026.

## Contexte

Le 25/11/2026, le mainteneur trouve qu'on ne voit « pas assez sa tête partout dans les menus ». Sa photo n'apparaît que sur les fonds et dans le choix des photos de compte ; un compte sans photo montre Didier (ADR 0061). Le lanceur avait une action cachée « La chaîne de Fuze », avec un glyphe.

## Décision

- Une app « Fuze III » (`be.fuze.Channel`) ouvre sa chaîne YouTube dans le navigateur. Son icône est sa photo `avatars/le-colis.jpg` dans la tuile du pack, au liseré de Fichiers et Réglages (ADR 0065), rendue en PNG par `packaging/stage` : le Qt SVG du shell n'arrondit pas une photo. Elle est épinglée au Dock par défaut, après Réglages, et le lanceur la trouve sous « Fuze » ou « YouTube ».
- L'action « La chaîne de Fuze » du lanceur est retirée : l'app fait la même chose.
- Un compte sans photo choisie montre cette même photo de Fuze, au verrouillage, à la connexion et dans Réglages > Utilisateurs, au lieu de Didier. Didier garde l'icône de Fichiers, son fond et `fuze didier`.
- La photo de l'icône n'est pas filtrée par `appearance.app_icons` : c'est un visage, en couleur même en gris.

## Conséquences

- Revient sur l'ADR 0061 (« Didier reste l'image d'un compte qui n'en a pas choisi »).
- Une machine installée reçoit l'app au Dock à la mise à jour, sauf si la liste des apps épinglées a été changée.
