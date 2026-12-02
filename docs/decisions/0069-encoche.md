# 0069 Une encoche par écran, aux couleurs du mode

Date : 02/12/2026.

## Contexte

La barre de l'ADR 0009 tient en trois capsules noires, dans les deux modes : les bureaux à gauche, l'îlot au centre, l'état et l'heure à droite. Le 02/12/2026, le mainteneur juge que c'est la seule pièce du bureau qui ne lui ressemble pas : le Dock et les fenêtres suivent déjà le mode et l'accent choisis dans Apparence, la barre reste noire et éclatée en trois.

## Décision

- Une seule forme par écran, l'encoche : accrochée au milieu du bord haut, coins du bas ronds. Plus de capsule à gauche ni à droite.
- Au repos, elle montre le F, les bureaux de l'écran (pastilles, l'actif large), l'heure, et la batterie si la machine en a une.
- Elle s'ouvre au clic ou au raccourci du lanceur, jamais au survol : elle est sous le pointeur dès qu'on vise le haut d'une fenêtre. Le survol ne fait que l'éclaircir.
- Ouverte, c'est un panneau unique : le champ de recherche (le lanceur), le lecteur si un morceau joue, une rangée de boutons ronds (réseau, Bluetooth, son, batterie, capture, notifications, presse-papiers, Réglages), le volume, les bureaux en vignettes, l'heure et la date. Un bouton ouvre sa section dans la même forme, avec un retour. Échap ou un clic ailleurs ferme.
- Une notification, un niveau, une activité, la rangée des pads et la demande de mot de passe gardent le morph de l'ADR 0009 : l'encoche s'élargit ou descend.
- Couleurs : les jetons `island*` gardent leur nom et prennent une valeur par mode, la surface et le texte des fenêtres. L'accent choisi marque le F, le bureau actif, un bouton actif, un interrupteur allumé et le niveau d'un curseur. `island_card` porte les tuiles du panneau, `island_edge` le filet d'un pixel qui détache l'encoche d'un fond clair.
- Pas d'ombre floue sous l'encoche : VirGL la paie à chaque image.
- La bande du haut reste réservée : les fenêtres commencent sous l'encoche.

## Conséquences

- Remplace, dans l'ADR 0009, les trois capsules, l'ouverture des boutons au survol et la saisie au survol ; dans l'ADR 0016, « noir comme l'îlot, dans les deux modes ». Le Dock (noms, menu, bande) et le champ du mot de passe au verrouillage lisent les mêmes jetons : ils suivent le mode.
- Le fondu d'un écran inactif avant son extinction lisait `island` pour son noir : il lit `blackout`.
- Les paires de l'encoche sont dans `themes/contrast.toml` : le texte sur `island_card`, l'accent sur `island`, `island_card` et `island_highlight`. Le lint `island-tokens.sh` accepte l'accent dans les vues de l'encoche.
- La liste alphabétique des apps sous un champ vide et la carte du lecteur ouverte par sa pochette disparaissent : le panneau en tient lieu. Le reste garde un chemin :

| Fonction | Où elle est |
|---|---|
| Bureaux | Pastilles dans l'encoche au repos, vignettes dans le panneau (un clic change de bureau) |
| Recherche et lanceur | Champ en tête du panneau : un clic sur l'encoche ou le raccourci du lanceur, puis la frappe |
| Presse-papiers | Bouton du panneau, et son raccourci |
| Capture d'écran | Bouton du panneau |
| Réglages | Bouton du panneau |
| Notifications | Bannière dans l'encoche ; historique et « ne pas déranger » par le bouton cloche ou le raccourci |
| Lecteur | Tuile du panneau, tant qu'un morceau joue |
| Réseau, Bluetooth, son, batterie, extinction | Un bouton du panneau chacun, qui ouvre sa section |
| Volume | Curseur du panneau, molette sur l'encoche au repos |
| Calendrier | La date du panneau |
| Batterie | Niveau dans l'encoche au repos, sur une machine qui en a une |
| Niveau (volume, luminosité), pads, mot de passe, activité | L'encoche se transforme, comme avant |
