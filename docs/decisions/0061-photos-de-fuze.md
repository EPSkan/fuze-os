# 0061 Les photos de Fuze dans l'OS

Date : 25/11/2026.

## Contexte

Le 24/11/2026, le mainteneur demande « plus de mèmes de Fuze et plus souvent sa tête un peu partout », avec des références à ses vidéos. Jusqu'ici l'OS ne montrait Fuze que par son F et par Didier, dessinés en vecteur (ADR 0059). Les miniatures récentes sont en partie générées par IA, ce que sa communauté lui reproche : elles ne sont pas des photos de lui.

## Décision

- Les photos viennent d'images de ses vidéos (relevées en 1080p par `yt-dlp`) ou de captures de ses vidéos devenues mèmes sur r/FuzeLeVrai, jamais d'une miniature. Le fond est retiré par u2net (`hyperframes remove-background`), qui découpe la photo sans dessiner un seul pixel ; ce qu'il manque (le PC tenu devant lui) est ajouté au masque à la main.
- Fond d'écran `3-le-pc`, nouveau défaut du bureau, du verrouillage et de la connexion : Fuze présente le PC de « Je Rempli mon Ordi de Virus jusqu'à ce qu'il s'allume plus », le F de Fuze OS à l'écran, l'étiquette « LE PC » de la vidéo à gauche, sur les rayons du logo (or de la bannière en clair, rouge nuit en sombre). Le dossier garde ses sources : `light.svg`, `dark.svg` et la photo découpée `fuze.png` qu'ils incluent. `1-rayons` et `2-didier` restent au choix.
- Avatars : des photos carrées de Fuze dans `rootfs/usr/share/fuze/avatars/`, chacune tirée d'une vidéo ou d'un mème de sa communauté. Le choix de la photo d'un compte (Réglages > Utilisateurs) s'ouvre dans ce dossier. Didier reste l'image d'un compte qui n'en a pas choisi.
- Ces photos sont les seules images livrées hors des fonds d'écran : `test/lint.d/images.sh` accepte ce dossier et aucun autre.

## Conséquences

- Les photos sont l'image de Fuze III : elles ne sont pas sous la licence du code (`THIRD_PARTY_NOTICES.md`) et l'OS ne se distribue qu'avec son accord.
- Une machine déjà installée qui n'a pas choisi de fond passe à `3-le-pc` à la mise à jour, puisque le défaut suit `/usr/share/fuze`.
