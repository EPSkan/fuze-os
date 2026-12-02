# 0069 Une ISO en un seul fichier : un système live réduit à l'installateur

Date : 02/12/2026.

## Contexte

L'image de la version 0.1.0 pesait 3,37 Go. Un fichier de release GitHub ne dépasse pas 2 Gio : elle était publiée en deux morceaux à recoller avec `cat` (ADR 0068). Mesurée, elle contenait 1,7 Gio de paquets à installer, déjà compressés, et un système live de 2,2 Gio décompressés : il installait le paquet `fuze`, donc tout le bureau (332 paquets, Hyprland, GTK, Mesa, LLVM, polices) et `linux-firmware` (450 Mio), pour faire tourner un installateur en mode texte. L'initramfs (200 Mio, les firmwares graphiques du hook `kms`) et le noyau y sont deux fois : dans l'ISO 9660 et dans l'image EFI. Le dépôt embarqué gardait 53 Mio de vieilles versions de nos paquets.

## Décision

- Le système live n'installe que ce que l'installateur appelle : `base`, le noyau, les outils de disque, `iso-codes`, et les outils de `packaging/packages.installer`. La commande `fuze` et `/usr/share/fuze` sortent du paquet `fuze` du dépôt fourni (`tools/iso`), sans ses dépendances ni deuxième recette. Ce que l'installateur lance et que ces dépendances apportaient se nomme donc dans `packaging/packages.installer` : `libxkbcommon`, pour `xkbcli`, qui compile le clavier choisi.
- Ni firmware ni pilote graphique dans le live : la console reste sur l'affichage que le firmware UEFI a ouvert (simpledrm, compilé dans le noyau d'Arch). Un pilote graphique chargé sans son firmware éteindrait cet écran. L'initramfs perd `kms`, `microcode` (plus aucun microcode dans le live) et `memdisk` (démarrage BIOS, hors contrat), et ses modules y sont décompressés : un seul flux xz les réduit mieux.
- Une fois les paquets installés et l'initramfs construit, un hook pacman du profil (`fuze-trim.hook`, `fuze-iso-trim`) retire du live ce qu'une installation hors ligne ne lit jamais : pages de manuel, en-têtes, bibliothèques statiques, catalogues de langue autres que les trois que lit l'installateur, sources de la locale générée et de la base matérielle compilée, l'éditeur de liens, les programmes de sqlite, la copie du noyau, et les modules de son, de réseau, de caméra, de capteurs. `tools/iso` échoue si un hook de paquet échoue : pacman et mkarchiso continuent sans rien dire, et l'image sortirait entière de nom seulement.
- Le squashfs est compressé en xz, blocs de 1 Mio, filtre x86.
- Le dépôt embarqué ne reçoit que les paquets que nomme l'index de `build/repo`, et pas `fuze.files`, que pacman ne lit pas pour installer.
- Nos paquets sont compressés au niveau 19 de zstd (`tools/package`) ; makepkg laissait le niveau par défaut, et Brave pesait un cinquième de plus. Les mises à jour y gagnent aussi.
- `tools/release iso` publie un seul fichier et refuse une image de 2 Gio ou plus.

## Conséquences

- L'image passe de 3,37 Go à 1,92 Go. Les paquets installés sur la machine et les signatures d'Arch ne changent pas.
- 88 % de l'image sont les paquets à installer. Quand ils grossiront au-delà de la limite, la publication s'arrêtera sur ce refus ; il restera à recompresser les paquets d'Arch (leur signature serait remplacée par la nôtre), à ne garder le noyau et l'initramfs qu'une fois (un autre chargeur que systemd-boot), ou à télécharger une part des paquets au premier démarrage.
- Le live n'a plus de réseau ni de son, et sa console garde la définition choisie par le firmware. Le shell de réparation travaille hors ligne, avec le dépôt de la clé.
- Ce démarrage sans pilote graphique ni firmware n'a été éprouvé sur aucun matériel : il s'essaie sur un vrai PC et dans une VM avant de publier.
- Le hook nomme des chemins et des paquets d'Arch. S'ils changent, la construction de l'image échoue au lieu de grossir en silence.
