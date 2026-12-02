# 0049 L'ISO de l'installateur, construite avec archiso

Date : 10/10/2026.

## Contexte

L'installateur existe (ADR 0039) : `fuze install tui`, testé en VM UEFI depuis un dépôt local signé. Il manque le support qui le porte sur un PC : une clé USB qui démarre droit sur lui. La piste retenue était archiso et un profil à nous dans `packaging/iso/`, en x86_64 seulement : Arch Linux ARM ne publie pas d'ISO, et l'aarch64 passe par l'image du lanceur Mac.

## Décision

- Le profil archiso vit dans `packaging/iso/` : `profiledef.sh`, les paquets du système live (`packages.x86_64`, complétés par `packaging/packages.installer` ; réduits à l'installateur par l'ADR 0070), le chargeur systemd-boot (UEFI seulement, clé ou disque optique), l'initramfs archiso, et `airootfs/` : connexion automatique sur la première console, qui lance l'installateur.
- `tools/iso <dépôt-signé> <clé.asc> <url-https-des-mises-à-jour>` construit l'ISO dans `build/iso/`. Il ajoute au profil le `pacman.conf` qui lit le dépôt fourni, une copie de ce dépôt (`/srv/repo`), la clé qui le signe (`/srv/repo.asc`), l'arbre source tel qu'il est commité (`/srv/fuze-os`, pour `install/run`) et l'adresse des mises à jour. Il tourne en root sur un Arch x86_64 avec archiso : la machine de build du Mac est aarch64.
- Au démarrage, `fuze-iso-keys` fait confiance aux empaqueteurs d'Arch et à la clé du dépôt, puis la première console ouvre `fuze install tui --source /srv/fuze-os --repo file:///srv/repo --update-repo <url>`. Quitter l'installateur laisse un shell, pour une réparation à la main.
- Le dépôt fourni contient tout ce qu'installe l'installateur, paquets d'Arch compris, signé : le parcours ne demande aucune connexion (docs/install.md). Le préparer et le signer relève du dépôt hébergé et signé.

## Conséquences

- Un nouveau dossier (`packaging/iso/`) et un outil (`tools/iso`), sans dépendance pour le système installé : archiso ne sert qu'à la construction.
- L'ISO n'est pas construite par `test/all` ni par la machine de build. Sa construction, son démarrage USB et optique, le clavier de la console live et la souris dans la TUI restent à éprouver sur un vrai PC.
- BIOS ancien, Secure Boot, UEFI 32 bits et ARM natif restent hors du contrat, comme l'installateur.
