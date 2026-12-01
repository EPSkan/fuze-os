# 0055 Un seul mot de passe au démarrage d'un disque chiffré

Date : 14/10/2026.

## Contexte

L'installateur chiffre la racine avec le mot de passe du compte (ADR 0039). Au démarrage, Plymouth le demande pour le disque, puis l'écran de connexion le redemande. L'ADR 0021 prévoyait d'ouvrir la session par `initial_session` de greetd après le déchiffrement. Mais greetd n'authentifie pas une `initial_session` : PAM ne reçoit aucun mot de passe et le trousseau de connexion reste fermé (ADR 0025). Brave démarrerait alors sans ses secrets.

## Décision

- L'initramfs passe à systemd (`systemd`, `sd-vconsole`, `sd-encrypt`) et l'installateur écrit `rd.luks.name=<uuid>=root`. systemd-cryptsetup garde la phrase de passe tapée dans Plymouth dans le trousseau du noyau (clé `cryptsetup`), 150 secondes.
- Le service PAM `fuze-greetd` commence par `pam_systemd_loadkey`, qui la lit. `pam_unix` la vérifie comme un mot de passe tapé, puis `pam_gnome_keyring` ouvre le trousseau avec. Rien n'est contourné : une phrase de passe différente du mot de passe du compte n'ouvre rien.
- Au premier lancement d'un démarrage, `fuze-greeter` demande la session du premier compte (`fuze session open`) avant de lancer le moindre compositeur. Si PAM a la clé, greetd ouvre la session directement sur la dernière image de Plymouth : un seul Hyprland, pas d'écran noir entre deux. Si PAM pose une question, la demande est annulée et l'écran de connexion la pose (14/10/2026, d'abord la carte de l'écran de connexion qui faisait la demande, dans son propre Hyprland). Une seule fois par démarrage : `fuze-greeter` le note dans `/run/fuze-greeter` (tmpfiles). Sans cette marque, un compte sans mot de passe se rouvrirait à chaque déconnexion.

## Conséquences

- Un compte sans mot de passe sur un disque non chiffré ouvre sa session au démarrage sans passer par Entrée.
- Dans les 150 secondes qui suivent le déchiffrement, une connexion au compte dont le mot de passe est celui du disque passe sans saisie, même après une déconnexion. C'est la durée fixée par systemd.
- Changer le mot de passe du compte ne change pas la phrase de passe du disque. Les deux sont alors demandés, chacun le sien.
- `cryptdevice=` n'est plus lu. Une machine déjà installée avec un disque chiffré par le hook `encrypt` doit passer à `rd.luks.name=`. Aucune n'existe : pas de migration.
- Le tout reste à essayer sur un vrai PC chiffré : la VM du Mac n'a pas de disque chiffré.
