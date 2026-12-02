# 0071 Nemo, gestionnaire de fichiers de la base

Date : 02/12/2026.

## Contexte

Nemo est entré au catalogue le 02/12/2026 comme second gestionnaire de fichiers, Nautilus restant celui de la base (révision de l'ADR 0047). Le même jour, le mainteneur demande que Nemo soit celui de la base, que Nautilus et Sushi partent de la base comme du catalogue, et que le dessin de Didier (ADR 0065) passe sur Nemo.

## Décision

- La base installe `nemo` et `cinnamon-translations` (ses traductions) à la place de `nautilus` et `sushi`. L'app `files` de `config/apps.toml`, les dossiers (`mimeapps.list`) et la première épingle du Dock sont `nemo`.
- Nemo quitte le catalogue. Les champs `config` et `dconf` du catalogue, écrits pour lui seul, disparaissent avec leur code : aucune app ne les déclare plus. Retirer une app rend toujours ses rôles par défaut.
- Le hook pacman `fuze-nemo-name.hook` disparaît : seul gestionnaire de fichiers, Nemo garde le nom « Fichiers » de son entrée.
- `fuze-app-icons` pose Didier sous `system-file-manager`, l'icône que l'entrée de Nemo déclare, au lieu de `org.gnome.Nautilus`.
- La fenêtre de Nemo a la classe `nemo`, l'id de son entrée (mesuré sous Wayland) : le Dock la relie à son épingle sans `StartupWMClass`.

## Conséquences

- Plus d'aperçu rapide à la barre d'espace : Sushi ne servait qu'à Nautilus.
- La migration `1796204488.sh` installe Nemo sur les machines déjà installées, retire Nautilus et Sushi et l'entrée laissée par le hook, et donne à Nemo ce que l'utilisateur avait donné à Nautilus : l'app `files`, les dossiers, sa place dans le Dock.
