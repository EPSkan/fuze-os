# 0020 Banc de dev sur Mac, Linux et Windows

Date : 04/10/2026

## Contexte

L'ADR 0010 a construit le banc pour un seul Mac : OrbStack pour construire, QEMU avec HVF pour lancer. D'autres développeurs arrivent, sur des PC Linux ou Windows, avec leur IA. Ils doivent faire tourner la même VM et la même boucle (`deploy`, `shot`, `test`) sans procédure à part. Et la CI sautait 7 suites sur 17 (GTK, Hyprland, paquets, shaders…), faute de machine Arch : une PR pouvait casser Réglages et passer au vert.

## Décision

- **Une seule porte vers la machine de build : `tools/machine`.** Sur Mac, la machine OrbStack `fuze-dev`. Sur Arch, WSL compris, le système lui-même. Sur un autre Linux, un conteneur `archlinux` privilégié (docker, sinon podman), le dépôt monté à son chemin d'hôte, l'utilisateur avec l'uid de l'hôte. `tools/vm`, `tools/package`, `tools/cargo` et `test/lib.sh` passent tous par elle.
- **La VM a l'architecture de l'hôte.** aarch64 sur Mac, x86_64 sur PC : HVF ou KVM, jamais d'émulation par défaut. Sans KVM, TCG avec un avertissement, pour dépanner seulement.
- **Windows passe par WSL 2 avec Arch Linux.** KVM imbriqué et WSLg y donnent un Linux Arch ordinaire : pas de troisième chemin à maintenir.
- **La CI lance `tools/machine test/all`** : toutes les suites, dans le même conteneur qu'un développeur Linux.

## Conséquences

- L'image x86_64 utilise les listes `packaging/packages.x86_64` : Spotify, Discord et Obsidian natifs, et non les web apps de l'aarch64.
- Le surcoût de la CI est l'installation de la chaîne d'outils dans le conteneur à chaque run.
- Le rendu logiciel de Ghostty (`tools/image/overlay`) reste dans l'image x86_64, même là où VirGL suffirait.
