# Développer Fuze OS

Fuze OS ne s'installe pas encore sur une machine. On le développe dans une VM construite depuis le dépôt, qui tourne dans une fenêtre et se pilote en ligne de commande, par une personne ou par son IA. Les règles du dépôt sont dans `AGENTS.md` : les lire avant la première ligne.

La VM a l'architecture de l'ordinateur hôte : aarch64 sur un Mac Apple Silicon, x86_64 sur un PC. Rien n'est émulé, sauf sans KVM (voir plus bas).

## Préparer son poste

Chaque outil passe par une machine de build Arch Linux, `tools/machine`, créée au premier appel : OrbStack sur Mac, le système lui-même sur Arch (WSL compris), un conteneur docker ou podman sur les autres Linux.

### Mac (Apple Silicon)

```sh
brew install --cask orbstack && brew install qemu
```

### Linux (PC x86_64)

KVM doit être accessible à l'utilisateur : `ls -l /dev/kvm`, puis `sudo usermod -aG kvm $USER` et une nouvelle session si besoin.

- Arch : `sudo pacman -S git qemu-desktop openbsd-netcat openssh`. La machine de build est le système lui-même : au premier appel, `tools/machine` demande à installer ce qui manque de la chaîne d'outils (Rust, GTK, Hyprland…), sans mettre le système à jour.
- Ubuntu, Debian : `sudo apt install git qemu-system-x86 qemu-utils netcat-openbsd openssh-client docker.io`, puis `sudo usermod -aG docker $USER` et une nouvelle session.

### Windows 11

On travaille dans WSL 2 avec la distribution Arch Linux, qui fait alors office de Linux Arch. La fenêtre de la VM s'affiche sous Windows par WSLg.

```powershell
wsl --install archlinux
```

Dans Arch, créer son compte (la distribution démarre en root), puis :

```sh
pacman -Syu --needed sudo git qemu-desktop openbsd-netcat openssh
usermod -aG kvm <compte>
```

Cloner le dépôt dans le système de fichiers de WSL (`~/…`), jamais dans `/mnt/c` : 9p y est lent et perd les droits des fichiers. Si `/dev/kvm` manque, la virtualisation imbriquée est coupée : `nestedVirtualization=true` dans la section `[wsl2]` de `%UserProfile%\.wslconfig`, puis `wsl --shutdown`. Si la fenêtre de la VM reste noire, le pilote graphique de Windows n'expose pas OpenGL à WSL : lancer avec `FUZE_VM_GL=0`, le bureau se dessine alors sur le processeur.

## Démarrer

```sh
git clone <dépôt local de Fuze OS> fuze-os
cd fuze-os
tools/vm build            # une fois : paquets puis image, dans build/
tools/vm start --window   # la VM dans une fenêtre, session ouverte (compte dev, mot de passe dev)
```

Sans `--window`, la VM tourne sans écran : c'est ce qu'utilisent les tests et une IA qui travaille seule.

## La boucle de travail

1. Modifier le code dans le dépôt. Le dépôt est monté dans la VM (`/srv/fuze-os`, lecture seule).
2. `tools/vm deploy` : reconstruit le paquet `fuze` et l'installe dans la VM avec pacman, comme sur une vraie machine, puis relance le shell.
3. Regarder : `tools/vm shot` (capture de tous les écrans), `tools/vm ssh '<commande>'`, `tools/vm key meta_l spc` (touches), `tools/vm click 400 300`, `tools/vm move`, `tools/vm drag`. Pour une animation : `tools/anim record` la filme au ralenti dans chaque scénario de l'encoche, `tools/anim serve` l'ouvre dans le navigateur (pause, image par image, ×0,5, ×0,25), voir l'ADR 0023.
4. Prouver : `test/all` (le hook `pre-commit` le lance). `tools/vm test` (tests d'acceptation, `test/vm.d/`) se lance à la main, par un humain (ADR 0045).
5. `tools/vm reset` repart d'une image propre. `tools/vm build` la reconstruit quand `tools/image` ou les listes de paquets changent.

Une IA suit la même boucle. `AGENTS.md` est lu par Claude Code (par `CLAUDE.md`), Codex et Cursor.

Le fonctionnement des traductions et les critères de livraison d’une langue sont dans [i18n.md](i18n.md).

## Construire l’app Mac autonome

Sur un Mac Apple Silicon, avec au moins 20 Gio libres pour construire l’image :

```sh
mac/bundle
open build/Fuze.app
```

Le premier build prépare le runtime GPU et une image séparée dans `build/app-image/`. Le bundle embarque les bibliothèques nécessaires ; il peut être déplacé et lancé sans le dépôt, Homebrew ou `tools/vm`. Le premier lancement propose les écrans et les ressources préconfigurées selon le Mac, puis crée le disque dans `~/Library/Application Support/Fuze/`. Ce disque dispose de 64 Gio et occupe progressivement l'espace réellement utilisé. Un seul écran est sélectionné par défaut. Remplacer l’app conserve ce disque. Quitter l’app demande à Linux de s’éteindre proprement ; éteindre Linux ferme aussi l’app.

Le runtime et ses bibliothèques sont compilés depuis leurs sources pour macOS 26. Le minimum déclaré du bundle suit le plus élevé des minimums réels de ses binaires.

**Ctrl + Option + Échap** masque immédiatement Fuze et rend le clavier, le Dock et les écrans au Mac. La VM continue de tourner ; revenir à Fuze la réaffiche. Ce raccourci fonctionne aussi pendant un démarrage bloqué et sans permission Accessibilité.

Le menu Fuze et son icône dans la barre du Mac permettent de quitter, minimiser ou rouvrir les réglages (**Commande + virgule**). Les écrans se modifient pendant l’utilisation et le partage réseau est automatique ; le processeur et la mémoire au démarrage suivant. **Commande + Q** quitte Fuze et **Commande + M** rend le Mac.

L’image est encore un prototype : compte `dev`, mot de passe `dev`. Elle ne contient ni la clé SSH du développeur, ni les règles de privilèges sans mot de passe des tests. Le réseau est en NAT. Les services TCP Linux à partir du port 1024 sont automatiquement accessibles sur localhost du Mac, au même numéro si libre. Un conflit utilise une autre adresse, affichée et copiable dans les réglages. Les services du Mac se joignent depuis Linux avec mac.fuze et leur numéro habituel. Les partages écoutent uniquement sur la boucle locale du Mac. Le son passe par la sortie du Mac, sans capture du microphone. La distribution publique et la création du premier compte restent à préparer.

Pour reconstruire l’image après un changement du système :

```sh
tools/package
tools/machine --root tools/image/build --app
mac/bundle
```

`test/all` vérifie aussi le démarrage du bundle déplacé lorsqu’il existe, avec un disque jetable. La capture à lire est `build/standalone.png`. `tools/vm mac` utilise `mac/bundle --dev` et garde son disque de développement.

## Sans KVM

Sans `/dev/kvm` accessible, `tools/vm start` prévient et lance la VM émulée (TCG) : elle marche, mais bien plus lentement, assez pour lancer un test et pas pour travailler.
