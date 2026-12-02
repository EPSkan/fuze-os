# Installer Fuze OS

## Sur un Arch Linux neuf (PC, ou Mac M1/M2 sous Asahi ALARM)

Prérequis : un Arch Linux de base démarré, avec un compte utilisateur membre de `wheel`, le réseau, et `git`.

1. Récupérer le dépôt :
   ```sh
   git clone https://github.com/EPSkan/fuze-os && cd fuze-os
   ```
2. Installer, en root, depuis le dépôt de paquets signé (ADR 0068) :
   ```sh
   sudo install/run --repo 'https://github.com/EPSkan/fuze-os/releases/download/repo-$arch'
   ```
3. Redémarrer : écran de démarrage Fuze, puis écran de connexion.

`install/run` ajoute le dépôt à pacman, avant ceux d'Arch, et fait confiance à la clé qui le signe (`packaging/fuze.asc`). Il installe ensuite `packaging/packages.common` et `packaging/packages.<arch>`, lance les étapes de `install/*.sh`, active les services de `packaging/services.*`, ajoute `packaging/kernel-cmdline` à systemd-boot ou GRUB, puis reconstruit l'initramfs. Il est idempotent : le relancer ne casse rien. `fuze update` lit ensuite le même dépôt.

Pour installer ses propres paquets, construits par `tools/package` dans `build/repo` : `sudo install/run --repo "file://$PWD/build/repo" --unsigned`.

## Sur Mac (VM)

Le lanceur Mac embarquera l'image. En attendant, l'image de développement se construit et se lance avec `tools/vm build` puis `tools/vm start --window` (voir ADR 0010) : elle est installée par le même `install/run`.

## Depuis une clé USB sur PC

En préparation (ADR 0039). L'ISO se construit avec `tools/iso` (ADR 0049), en root sur un Arch x86_64 avec archiso, à partir d'un dépôt signé qui contient tous les paquets ; elle démarre en UEFI droit sur l'installateur. `tools/release iso <version>` l'assemble avec le dépôt signé et la publie dans la release `v<version>`, en un seul fichier de moins de 2 Gio (ADR 0068). Le système live ne contient que l'installateur, sans pilote graphique, firmware ni réseau : sa console reste sur l'affichage ouvert par le firmware (ADR 0070), ce qui reste à éprouver sur un vrai PC. Construite et démarrée le 24/11/2026 dans QEMU (UEFI, OVMF) depuis un dépôt local signé de 603 paquets : elle ouvre l'installateur et vérifie le support ; une installation menée jusqu'au bout a redémarré seule sur le bureau, son de connexion compris. Le démarrage USB et optique sur un vrai PC reste à éprouver. L'installateur est une TUI Rust avec Ratatui, utilisable au clavier ou à la souris, avec une recherche intégrée. Le navigateur affiche le même programme dans un terminal ttyd, avec des disques fictifs :

```sh
tools/install-preview
# http://localhost:4787
```

Les outils Linux de la TUI et ttyd sont préparés par `tools/machine`. Le terminal et son serveur s’exécutent dans la même machine Linux pour transmettre correctement les changements de taille. La simulation n'applique jamais de clavier sur l'hôte et ne lance aucune opération sur un disque réel. Les phases y sont temporisées.

### Parcours

1. Vérifier avant le formulaire : architecture et démarrage UEFI, Secure Boot, privilèges, présence d'une cible et validité du support signé. Un refus affiche sa raison et ne lance pas le parcours.
2. Choisir la langue et la région du système parmi les locales UTF-8 de glibc. Les libellés viennent d'ISO 639 et ISO 3166. Ce catalogue ne signifie pas que Fuze est traduit dans chaque langue : la traduction du système est en cours ; l'interface actuelle dispose du français et de sa source anglaise. L'installateur s'ouvre en français, clavier français et fuseau Europe/Paris proposés, puis parle la langue choisie dès la page suivante, noms des langues, pays et claviers compris. Ces noms viennent des catalogues gettext du système, qui ne répondent que dans une locale générée : l'ISO génère `fr_FR.UTF-8` (`packaging/iso/airootfs/etc/pacman.d/hooks/fuze-locale.hook`) et s'y place, puis `LANGUAGE` suit la langue choisie.
3. Choisir le clavier dans une seule liste XKB qui réunit dispositions et variantes. Les noms traduits sont affichés sans les codes Linux. Le pays, le nom traduit, le nom anglais et le code sont recherchables. « belge » retrouve directement la Belgique. Plymouth et le bureau lisent directement la disposition et sa variante XKB ; aucune deuxième sélection de clavier n'est demandée. Une correspondance de console systemd est conservée seulement si elle existe. Tester la saisie avant de poursuivre. Le clavier choisi est conservé au démarrage, y compris les dispositions non latines. La session native Hyprland applique le choix directement ; une console Linux brute accepte seulement les dispositions ayant une correspondance, et refuse les autres sans les remplacer.
4. Choisir un fuseau dans le catalogue IANA de timedatectl, avec recherche immédiate, suggestions filtrées et sélection au clavier.
5. Choisir l'effacement d'un disque entier ou une partition existante. Les listes montrent chemins, capacités et systèmes de fichiers. Le second mode efface seulement la partition racine choisie et conserve la partition EFI existante et les autres partitions. Il ne réduit ni ne crée de partition. L'EFI doit être GPT/FAT32, non montée et d'au moins 256 Mio ; les fichiers Linux déjà présents dans l'EFI bloquent l'exécution pour éviter de les écraser.
6. Choisir un identifiant, utilisé aussi comme nom du compte. Aucun nom complet, courriel ou nom de machine n'est demandé : le nom de machine initial est fuze. Le mot de passe est facultatif, sans minimum de longueur, et accepte les caractères Unicode. Sans mot de passe, le disque n'est pas chiffré et le compte reçoit un trousseau de connexion vide, en clair, que les apps ouvrent sans demander de mot de passe (ADR 0025). Sinon, le chiffrement LUKS2 est proposé : au démarrage, ce mot de passe tapé une fois ouvre le disque, la session et son trousseau (ADR 0055). Les secrets ne passent ni dans les arguments ni dans les événements ou fichiers persistants.
7. Vérifier le récapitulatif et confirmer explicitement l'effacement. L’effacement n’est jamais confirmé par défaut. Recontrôler l'identité et les montages avant toute écriture.
8. Installer les paquets signés, appeler les étapes communes de install/run, préparer le compte, les réglages, Snapper et systemd-boot. `bootctl` s'exécute depuis le système live (`--root`) et non dans `arch-chroot` : le `/run` vide du chroot lui cache la base udev, et l'entrée EFI écrite pointerait vers une partition nulle que le firmware ne démarre pas. Vérifier les fichiers de démarrage, démonter et fermer le volume avant d'annoncer la réussite. Le redémarrage reste un choix explicite.

Taper pour rechercher ; flèches ou Tab pour parcourir ; Entrée pour choisir ; Échap pour revenir. Les erreurs connues à l'ouverture ne sont pas des étapes du formulaire. Sur la console Linux, limitée à 16 couleurs, l'installateur remplace les deux rouges de la palette par le sien et marque le bouton actif en inversé, la console peignant le soulignement en cyan.

### Moteur et cibles

```sh
fuze install disks
fuze install plan --disk /dev/nvme0n1
fuze install plan --root /dev/nvme0n1p3 --efi /dev/nvme0n1p1 --no-encryption
```

Ces commandes retournent du JSON et n'écrivent pas sur les disques. Le premier parcours natif vise x86_64 démarré en UEFI, Secure Boot désactivé. Le disque entier est préparé en GPT, avec une EFI de 1 Gio et une racine Btrfs, éventuellement sous LUKS2. Les sous-volumes sont @ et @home ; install/snapper.sh crée /.snapshots. Le seuil initial de la racine est 32 Gio.

Dans le plan d'un disque entier, start_bytes est inclus et end_bytes exclu. Ces bornes désignent les partitions extérieures, avant les réserves de LUKS et Btrfs. Le plan sur partitions existantes ne contient aucune instruction de repartitionnement ; l'EFI porte format: false.

La découverte vérifie tout l'arbre lsblk, les montages, swaps, volumes ouverts, lectures seules et périphériques virtuels. La clé live est protégée avec toutes ses partitions. Une information manquante échoue ; elle n'est jamais considérée comme une cible libre. Les Btrfs déjà montés bloquent l'exécuteur pour protéger aussi les volumes répartis sur plusieurs disques.

Le vrai parcours se lance en root avec :

```sh
fuze install tui --source <dépôt-source> --repo <dépôt-signé> --update-repo <URL-HTTPS-signée>
```

Le moteur apply accepte les mêmes arguments et lit sur stdin un objet JSON avec settings, plan revu et confirmed: true. Les réglages contiennent mode, disk ou root/efi, login, hostname, locale, keyboard, variant, console_keymap, timezone, encrypted, password et password_confirmation. Les événements de phase sont écrits sur stdout. Un échec sort en erreur, jamais en réussite partielle.

Le parcours ne demande aucune connexion. Le dépôt local du support doit contenir tous les paquets nécessaires ; le Wi-Fi se configure depuis le bureau après le premier démarrage.

Les paquets de la session d'installation sont dans packaging/packages.installer ; ils ne s'ajoutent pas à la base installée. Les besoins du PC sont dans packaging/packages.native.x86_64. Le dépôt embarqué doit contenir toute la fermeture signée des dépendances. Le dépôt HTTPS des mises à jour est distinct du chemin temporaire de la clé.

### Avant de livrer

Les installations réelles ont été éprouvées en VM UEFI : signatures, comptes, Snapper, navigation native et web. Le dépôt utilisé pour ces essais était signé avec une clé de test ; le dépôt de production et l'ISO sont publiés par `tools/release` (ADR 0068).

Avec chiffrement, une saisie ouvre le disque et une autre la session et le trousseau. Le parcours à une seule saisie de l'ADR 0021 reste à intégrer sans conserver de secret en clair.

L'image utilise archiso (`packaging/iso/`, ADR 0049), en ISO USB/optique UEFI. BIOS ancien, UEFI 32 bits, Secure Boot et ARM natif restent hors du premier contrat. La conservation des partitions Windows ne constitue pas une validation du double démarrage. La construction de l’ISO et ses démarrages USB/optique restent à prouver. Le moteur est testé hors ligne depuis un dépôt local signé.

### Points à éprouver avant la distribution

Les contrôles du support signé et du disque, l’installation hors ligne et le récapitulatif destructif sont déjà dans le moteur. La validation sur matériel réel doit couvrir la connexion réseau depuis le bureau après installation, les firmwares Wi-Fi, la disparition physique d’une cible, une coupure électrique et un disque Windows réel. Le terminal live doit aussi conserver un clavier utilisable pendant le parcours et après un échec. Ces essais restent à faire.
