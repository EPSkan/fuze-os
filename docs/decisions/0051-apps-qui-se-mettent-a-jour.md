# 0051 Une app qui se met à jour elle-même s'installe chez l'utilisateur

Date : 10/10/2026.

## Contexte

Orca se met à jour lui-même. Installé par notre paquet `orca-ide` (le `.deb` officiel repackagé), il refuse : il télécharge le paquet et renvoie l'utilisateur au terminal, parce qu'il ne remplace pas les fichiers d'un paquet système. Nos paquets suivent en plus l'amont avec retard : la version épinglée dans `PKGBUILD` attend une reconstruction. Une app ne doit jamais bloquer ses propres mises à jour.

## Décision

- Une app qui sait se mettre à jour s'installe là où son mécanisme fonctionne : l'AppImage officielle, dans le dossier de l'utilisateur (`$XDG_DATA_HOME/fuze/apps/<app>.AppImage`), avec son entrée de bureau sous l'identifiant de l'app (`~/.local/share/applications/<app>.desktop`). Son programme de mise à jour remplace un fichier que l'utilisateur possède, sans mot de passe ni terminal.
- Le catalogue (ADR 0047) gagne le champ `appimage`, l'adresse de la dernière version par architecture (`releases/latest/download/…`, la même à chaque version), et `class`, la classe de ses fenêtres. `fuze apps install` la télécharge en https sans pkexec ; `fuze apps remove` retire le fichier et l'entrée. `fuze-root` refuse ces apps : rien ne s'installe en root pour elles.
- Orca devient une app optionnelle du catalogue, en AppImage. `packaging/orca-ide` disparaît, et `orca-ide` sort de la base. Son identifiant reste `orca-ide` : pads, Dock et traductions ne changent pas. Une migration installe l'AppImage chez qui avait le paquet ; son entrée remplace celle du paquet, que l'administrateur peut retirer (`pacman -R orca-ide`).
- `fuse2`, par lequel les AppImages se montent, est une dépendance du paquet `fuze` : une mise à jour l'apporte aussi aux machines déjà installées, ce qu'une ligne des listes de paquets ne fait pas.

## Conséquences

Revue des autres apps :

- Obsidian et Spotify (`spotify-launcher`) se mettent déjà à jour dans le dossier de l'utilisateur.
- Brave et Ghostty n'ont pas de mise à jour propre sous Linux : elles passent par `fuze update`, donc par nos paquets. Pour qu'elles ne prennent pas de retard, il faut suivre l'amont automatiquement et le publier dans le dépôt hébergé.
- Discord vient d'Arch, mais le paquet n'est qu'un amorceur (`/usr/share/discord/updater_bootstrap`) : Discord installe son client et ses modules dans `~/.config/discord` et les met à jour lui-même, comme Spotify. Le 14/10/2026, `SKIP_HOST_UPDATE` posé par le catalogue n'a pas empêché le passage à 1.0.162, qui plantait au démarrage ; la clé est retirée.
- Obsidian se met à jour dans `~/.config/obsidian`, quel que soit son installateur : l'AppImage épinglée sur aarch64 ne le bloque pas.
