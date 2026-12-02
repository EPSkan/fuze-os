# 0072 L'accueil de la première session : « Bienvenue sur NOTRE OS »

Date : 02/12/2026.

## Contexte

Le premier démarrage d'un compte n'avait qu'un son : `fuze sound login` jouait `welcome.ogg` après le son d'ouverture, une seule fois, grâce au marqueur `~/.local/state/fuze/welcomed`. Le mainteneur veut à ce moment un écran de chargement comme celui de Windows, qui accueille avec le mème du lapin communiste et sa chute « notre ».

## Décision

- Le shell couvre chaque écran, au-dessus de tout, à la première session : l'image du mème, « Bienvenue sur NOTRE OS », et une phrase qui change à chaque `welcome.line_duration` (thème). Les phrases jouent toutes sur « notre », sans lore inventé.
- Après la dernière phrase, ou au premier clic sur un écran, l'accueil s'efface en fondu partout, joue `welcome` et écrit le marqueur. Le son vient à la fin : le son d'ouverture dure 6 secondes et les deux ne se chevauchent pas.
- Le shell devient le seul à lire et à écrire `welcomed` : `fuze sound login` ne joue plus que le son d'ouverture. Le marqueur ne s'écrit qu'une fois l'accueil vu ; un shell qui redémarre avant le rejoue.
- L'accueil ne prend pas le clavier : on peut taper dessous.
- Aucun réglage : il ne s'affiche qu'une fois.

## Approches écartées

- `fuze sound login` qui appelle le shell par IPC à la première session : l'écran n'apparaîtrait qu'après le son d'ouverture, et pas du tout si l'utilisateur l'a coupé.
- Deux lecteurs du même marqueur (le shell pour l'écran, `fuze sound` pour le son) : l'un l'écrit pendant que l'autre le lit.

## Conséquences

- Un compte déjà ouvert sur une machine installée a son marqueur : il ne voit pas l'accueil.
- `welcome` suit désormais `sound.effects`, comme les autres sons d'événement, et non plus `sound.login`.
- `rootfs/usr/share/fuze/welcome/` rejoint les fonds d'écran et les avatars parmi les images livrées (`test/lint.d/images.sh`).
- L'image est celle de Bugs Bunny (Warner Bros.), reprise du mème : elle n'est pas sous la licence du code (`THIRD_PARTY_NOTICES.md`).
