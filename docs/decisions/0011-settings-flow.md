# 0011 Un seul chemin pour les réglages : fuze, puis Hyprland et le shell

Date : 02/10/2026

## Contexte

Hyprland (Lua) et le shell (QML) lisent tous les deux les réglages et le thème. Leur faire parser TOML chacun de leur côté créerait trois parseurs à garder d'accord (règle d'AGENTS.md : un seul chargeur par format).

## Décision

- `fuze` est le seul à lire les fichiers TOML. `fuze config export` rend tous les domaines fusionnés, en JSON pour le shell et en Lua pour Hyprland.
- Hyprland : `hyprland.lua` exécute l'export Lua à chaque chargement. Les modules `fuze.*` sont vidés du cache pour qu'un `hyprctl reload` applique tout.
- Shell : le singleton `Settings` exécute l'export JSON au démarrage et sur l'appel IPC `settings reload`.
- Après `fuze config set` ou `reset`, `fuze` prévient les deux : `hyprctl reload` et `fuze-shell ipc call settings reload`. Hors session, il n'y a personne à prévenir.
- `fuze config set` vérifie le type du défaut, puis la règle du réglage quand il en a une (`cli/src/rules.rs` : une liste de valeurs, une plage, une heure). L'app Réglages construit ses listes et ses curseurs sur ces mêmes règles. Un fond d'écran passe par `fuze wallpaper set`, qui vérifie qu'il est dans la bibliothèque.
- Un fichier utilisateur cassé est ignoré par l'export, avec un avertissement : la session démarre toujours.
- Les fonctions de Hyprland que le shell appelle (scratchpads) sont exposées dans la table globale `fuze` et appelées par `hyprctl eval`. Une seule implémentation pour les raccourcis et pour l'îlot.
- `FUZE_PATH` est défini une seule fois, dans `/usr/lib/environment.d/50-fuze.conf`, lu par la session, les services utilisateur et (via `/etc/profile.d/fuze.sh`) les shells de connexion.

## Conséquences

- Ajouter un réglage : un défaut dans `rootfs/usr/share/fuze/config/<domaine>.toml`, puis le lire dans le module Lua ou le QML concerné. S'il n'accepte que certaines valeurs, sa règle dans `cli/src/rules.rs`.
- Le test `test/unit.d/hyprland.sh` valide la config Hyprland livrée avec les vrais défauts, à chaque commit.
