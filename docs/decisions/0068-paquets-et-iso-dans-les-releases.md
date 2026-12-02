# 0068 Les paquets et l'ISO publiés dans les releases GitHub

Date : 01/12/2026.

## Contexte

`fuze update` (ADR 0026), `install/run` et l'ISO (ADR 0049) attendaient un dépôt de paquets hébergé et signé, qui n'existait pas : les essais tournaient sur un dépôt local signé par une clé de test. Et une machine installée depuis la clé ne connaissait que le dépôt `[fuze]` : ni `[core]` ni `[extra]`, donc aucune mise à jour d'Arch et aucune app du menu Apps.

## Décision

- Les paquets de `packaging/` vivent dans une release GitHub du dépôt, une par architecture, à tag fixe : `repo-x86_64`, `repo-aarch64`. Elle contient les paquets, leurs signatures et l'index signé. Les machines lisent `Server = https://github.com/EPSkan/fuze-os/releases/download/repo-$arch` ; pacman suit la redirection de GitHub vers son stockage. Aucun serveur à tenir. Un nom de fichier avec deux-points (une époque, `brave-bin-1:…`) est renommé par GitHub : l'outil remplace le deux-points par un point avant d'indexer.
- Ce dépôt ne contient que nos paquets. Ceux d'Arch viennent des miroirs d'Arch : l'installateur ajoute `[core]` et `[extra]` après `[fuze]`, avec `geo.mirror.pkgbuild.com`. Recopier Arch dans une release voudrait la republier chaque jour.
- Une clé ed25519 de signature, `ELIØ <251604241+EPSkan@users.noreply.github.com>`, sans date d'expiration : une clé expirée bloquerait les mises à jour des machines installées tant qu'aucun paquet de trousseau ne leur apporte sa prolongation. La clé privée reste sur le poste du mainteneur ; la clé publique est `packaging/fuze.asc`. `install/run` lui fait confiance dès que le dépôt est signé, l'ISO la reçoit de `tools/iso`.
- `tools/release repo` construit les paquets (`tools/package`), les signe et les téléverse : les paquets d'abord, l'index ensuite, puis il retire ce qu'ils remplacent. Une machine qui se met à jour pendant l'envoi lit l'ancien index, dont les fichiers sont encore là.
- `tools/release iso <version>` assemble le dépôt hors ligne de l'installateur (nos paquets signés, ceux d'Arch avec les signatures de l'index d'Arch), lance `tools/iso` en root avec la release `repo-x86_64` comme adresse des mises à jour, signe l'image, écrit sa somme SHA-256 et publie la release `v<version>`.
- Un fichier de release ne dépasse pas 2 Gio, et l'image en fait plus de 3 (1,7 Go de paquets pour installer sans connexion) : elle est coupée en morceaux de 2000 Mio, recollés avec `cat` avant d'être vérifiés.

## Conséquences

- Tant que le dépôt GitHub est privé, pacman ne télécharge rien.
- Perdre la clé privée bloque toute mise à jour des machines installées : elle se sauvegarde hors du poste. En changer demandera un paquet de trousseau.
- Une machine installée suit Arch au jour le jour : un paquet à nous compilé contre une bibliothèque d'Arch (`fuze-hyprland`) se republie quand Arch la change.
- `repo-aarch64` se publie depuis le Mac, dont la machine de build est aarch64 ; l'ISO reste x86_64 (ADR 0049).
- Télécharger l'image demande de recoller ses morceaux.
