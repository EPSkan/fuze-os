# 0025 Les secrets des apps vont dans un trousseau ouvert à la connexion

Date : 06/10/2026

## Contexte

Aucun service de secrets ne répondait sur le bus de session. Brave rangeait alors mots de passe et cookies dans son magasin « basic », chiffré avec une clé fixe connue de tous : n'importe quel programme qui lit le profil les lit en clair. L'inverse coûte aussi : un navigateur qui trouve un trousseau certains jours et pas d'autres change de magasin, ne déchiffre plus ses cookies et déconnecte l'utilisateur de partout. Passer à un trousseau après la bêta, ce serait ce changement-là, chez tout le monde.

## Décision

- gnome-keyring fournit le service de secrets (`org.freedesktop.secrets`).
- greetd ouvre la session avec notre service PAM, `fuze-greetd` (`[general] service` dans notre config de greetd) : celui de greetd, plus `pam_gnome_keyring`, qui ouvre le trousseau de connexion avec le mot de passe tapé. Pas de second mot de passe.
- Le démon est lancé par PAM à la connexion, jamais par sa socket systemd (`install/keyring.sh` la masque). Lancé d'abord par la socket, il ne montre pas sur D-Bus un trousseau de connexion créé par PAM à la toute première connexion, et chaque libsecret attend alors une demande que rien ne dessine.
- `fuze-session` initialise ensuite son composant de secrets avec `gnome-keyring-daemon --start --components=secrets`. Sans cette étape, le démon lancé par PAM expire après deux minutes si aucune app ne demande de secret : une première app ouverte plus tard réclame de nouveau le mot de passe. Le test de connexion attend au-delà de ce délai avant son premier accès.
- Brave est toujours lancé avec `--password-store=gnome-libsecret` (`packaging/brave-bin/brave-bin.sh`) : il ne retombe jamais sur « basic » en silence. Les données déjà chiffrées en « basic » restent lisibles, Chromium garde la clé fixe pour les relire.

## Conséquences

- Un mot de passe changé depuis Réglages (AccountsService) ne change pas celui du trousseau, qui ne s'ouvre plus à la connexion suivante : à régler avant la bêta.
- Sans mot de passe, PAM n'ouvre aucun trousseau et la première app qui range un secret demanderait d'en créer un. L'installateur pose donc pour ce compte un trousseau de connexion au mot de passe vide, stocké en clair comme le reste du disque, qui s'ouvre sans rien demander.
- Après le déchiffrement du disque, la session s'ouvre avec la phrase de passe gardée par le noyau, et le trousseau avec elle (ADR 0055).
- `test/vm.d/keyring-test.sh` le prouve : après une connexion par l'écran de connexion, le trousseau est ouvert et Brave y range ses secrets.
