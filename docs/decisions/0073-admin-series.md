# 0073 Les gags de l'Admin Series

Date : 02/12/2026.

## Contexte

Le mainteneur veut des gags tirés de l'Admin Series de Fuze, où il traque les tricheurs de son serveur : plus d'images que de texte, avec ses vraies photos. Trois maquettes ont été validées : un ban au verrouillage, Fuze qui arrive quand une app demande les droits administrateur, et une chasse aux X-ray depuis le lanceur.

## Décision

- Les trois gags vivent dans `shell/AdminSeries/` et partagent une seule étiquette, `ThumbnailLabel` : un mot en Montserrat Black Italic, en capitales blanches sur le rouge de la chaîne, avec son bord sombre, penché et incliné comme sur les miniatures. Montserrat est déjà livrée (ADR 0059) ; la graisse 900 s'ajoute pour elle seule.
- **Banni.** Après le dixième mauvais mot de passe, pam_faillock bloque le compte deux minutes (`install/faillock.sh`). L'écran de verrouillage le montre comme l'Admin Series révèle un ban : l'image du compte passe en gris sur la carte grise quadrillée, l'étiquette BANNI au-dessus, la durée en grosses capitales cernées de noir, le nombre d'essais dessous, et le compte à rebours dans le champ. Le shell ne compte rien lui-même : il lit les règles dans `/etc/security/faillock.conf` et les échecs par `faillock --user`, que pam_faillock laisse lisibles par l'utilisateur. Le ban s'affiche donc exactement quand PAM refuse.
- **Admin.** Tant qu'une demande polkit attend dans l'île, Fuze entre par la droite de l'écran où elle s'affiche, son PC dans les mains, avec l'étiquette ADMIN. Il repart avec la demande. Les clics le traversent.
- **Chasse aux X-ray.** L'action « Chasse aux X-ray » du lanceur (ou `fuze-shell ipc call xray hunt`) assombrit tous les écrans et réduit chaque fenêtre à son contour blanc. Une seconde après, Fuze monte avec son colis, l'étiquette, et l'historique de sanctions du compte : vide. Tout s'efface seul, ou au premier clic.
- Les couleurs de ces gags sont celles des vidéos, les mêmes dans les deux modes, et entrent dans `themes/contrast.toml`. Comme les fonds d'écran, elles ne touchent aucune surface de l'interface.

## Approches écartées

- Lire le message de pam_faillock (« The account is locked… ») : il est traduit par PAM, arrondi à la minute, et pam_unix demande encore le mot de passe après lui, ce qui l'efface.
- Compter les échecs dans le shell : les essais faits ailleurs (connexion, `sudo`) lui échapperaient.
- Les images Minecraft des vidéos et le skin du tricheur : ils appartiennent à Mojang et au joueur. Seuls le format et les photos de Fuze sont repris.

## Conséquences

- Le ban ne s'affiche qu'au verrouillage : l'écran de connexion tourne sous le compte de greetd, qui ne lit pas le registre d'un autre utilisateur.
- Les détourages de Fuze sont ceux des fonds `3-le-pc` et `4-le-colis` : les retirer de ces fonds casse les gags.
