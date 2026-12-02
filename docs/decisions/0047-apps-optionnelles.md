# 0047 Les apps optionnelles : un catalogue, pacman par pkexec

Date : 10/10/2026.

## Contexte

AGENTS.md réserve la base à ce qui fait marcher le bureau et à une poignée d'apps universelles ; le reste s'installe en option. Aucune commande ni aucun panneau ne le permettait, si bien que des apps optionnelles (Orca, Discord, Spotify, Obsidian, les web apps) sont dans la base.

## Décision

- Le catalogue est un fichier TOML livré, `$FUZE_PATH/catalog.toml` : une table `[[apps]]` par app, avec `app` (l'identifiant de son entrée de bureau), `name`, et `packages` pour toutes les architectures ou une liste sous le nom d'une architecture (`x86_64 = [...]`). Une app n'est proposée que là où elle a des paquets.
- `fuze apps catalog [--json]` liste les apps de cette machine et dit si chacune est installée (`pacman -Q`). `fuze apps install <app>` et `fuze apps remove <app>` passent par `pkexec /usr/lib/fuze/fuze-root apps-install|apps-remove <app>`.
- `fuze-root` ne prend jamais un nom de paquet : il demande à `fuze apps packages <app>` ce que le catalogue du système liste pour cette app (pkexec vide l'environnement, donc c'est `/usr/share/fuze` qui est lu), puis lance `pacman -S --needed` ou `pacman -Rns`. Un administrateur approuve, comme pour les autres changements du système.
- La page Apps de Réglages (Général), qui portait les apps par défaut, devient le menu Apps : les apps par défaut, puis les apps optionnelles du catalogue, avec Installer ou Retirer sur chaque ligne.

## Conséquences

- Désinstaller retire les paquets et leurs dépendances devenues inutiles. Ce que Fuze garde d'une app (pad, Dock, ouverture à la connexion) se retire avec elle dans une tranche suivante, avec la sortie de la base des apps optionnelles et la migration des machines déjà installées.
- Une app qui ne vient pas d'un paquet (Obsidian sur aarch64, téléchargée par `install/obsidian.sh`) n'entre pas encore dans le catalogue.
- Jamais d'AUR : le catalogue ne liste que des paquets des dépôts d'Arch ou du nôtre.

## Révision du 14/10/2026

- Discord, Spotify et Obsidian sortent de la base et entrent au catalogue, comme Orca avant eux (ADR 0051).
- Une web app est une source du catalogue (`webapp`, l'adresse que Brave ouvre en app, par architecture) : une entrée de bureau chez l'utilisateur, comme une AppImage, sans pkexec. Le paquet `fuze-webapps`, qui livrait Spotify et Discord ensemble sur aarch64, disparaît : chacune s'installe et se retire seule.
- Obsidian sur aarch64 devient l'AppImage officielle ARM64, chez l'utilisateur. `install/obsidian.sh` disparaît.
- `pad` donne le nom du pad créé à l'installation (Spotify, Discord) ; les pads par défaut de ces apps quittent `scratchpads.toml`. Retirer une app retire aussi ses pads, son épingle du Dock et son ouverture à la connexion.
- Installer une app déjà là ne demande pas de mot de passe : seul son pad est créé s'il manque.
- Une migration garde ces apps là où elles sont installées : leurs pads reviennent, les web apps et Obsidian passent chez l'utilisateur, puis `fuze-webapps` et la copie d'Obsidian dans `/opt` sont retirés.

## Révision du 02/12/2026

- Nemo entre au catalogue comme second gestionnaire de fichiers ; Nautilus reste celui de la base (`docs/apps.md`).
- Deux apps du même rôle peuvent donc être installées. Sans défaut, GIO et xdg-mime donnent les dossiers à la première par ordre alphabétique, Nemo. Le paquet `fuze` livre `/usr/share/applications/mimeapps.list`, qui les garde à l'app `files` de `config/apps.toml` ; le choix fait dans Réglages passe devant, dans le `mimeapps.list` de l'utilisateur. Un test tient les deux fichiers d'accord.
- Retirer une app qui tenait un rôle par défaut (`apps.files`, `apps.browser`, `apps.terminal`) retire cette surcharge et rend au défaut du système ce que le rôle ouvre.
- `config` (un dossier du dossier de config de l'utilisateur) et `dconf` (un chemin dconf) nomment les réglages qu'une app laisse chez l'utilisateur : ils sont retirés avec elle. Nemo les déclare.
