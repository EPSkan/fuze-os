# 0040 Le client Spotify s'appelle Spotify

Date : 08/10/2026

## Contexte

Sur x86_64, Spotify est le client officiel installé par `spotify-launcher`. L'entrée de menu de ce paquet porte le nom « Spotify (Launcher) », affiché tel quel dans le lanceur et le dock. Ce fichier appartient au paquet : le modifier serait écrasé à sa prochaine mise à jour, et un autre paquet ne peut pas le posséder.

## Décision

- Un hook pacman (`/usr/share/libalpm/hooks/fuze-spotify-name.hook`) écrit dans `/usr/local/share/applications` une entrée de même identifiant : celle du client, renommée Spotify. `/usr/local/share` passe avant `/usr/share` dans `XDG_DATA_DIRS`, donc cette entrée l'emporte partout.
- Le hook se déclenche quand le client est installé, mis à jour ou retiré, et quand le hook lui-même arrive avec le paquet `fuze` : les machines déjà installées sont corrigées par leur prochaine mise à jour, sans migration. Retiré, le client emporte l'entrée.

## Écartés

- Corriger le nom dans le lanceur et le dock : un contournement propre à une app, refusé par AGENTS.md.
- Une copie figée de l'entrée : elle ne suivrait plus les changements du paquet.
- Spotify en web app, habillée par le thème : essayée, puis abandonnée : la différence ne se voyait pas.

## Conséquences

- Deux fichiers portent le même identifiant : à chaque analyse des entrées, Quickshell retire puis remet celle-ci dans le même événement. `I18n.applications` se lit donc après l'événement, sinon l'icône quitte le dock et toute la rangée se reconstruit.
- Le hook est le premier du dépôt : un hook pacman devient la manière de suivre un fichier d'un autre paquet.
- Sur aarch64, la web app est une entrée de l'utilisateur, déjà nommée Spotify (ADR 0047) : le hook n'a rien à y faire.
