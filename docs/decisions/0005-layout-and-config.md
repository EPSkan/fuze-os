# 0005 Arborescence par destination, défauts séparés des surcharges

Date : 02/10/2026

## Contexte

Deux pièges classiques des distributions de bureau :
1. Des dossiers source dont le rôle ne se devine pas (`config/`, `default/`, `etc/`), qu'une longue table doit relier aux chemins d'installation.
2. Des défauts copiés dans `$HOME` à la création du compte. Ces copies ne reçoivent plus les mises à jour, et chaque changement de défaut exige une migration par utilisateur.

## Décision

- `rootfs/` reproduit la racine du système : le paquet le pose tel quel.
- Les défauts restent dans `/usr/share/fuze/`. `~/.config/fuze/` ne contient que les surcharges, fusionnées en profondeur au chargement.
- Les fichiers de `/etc` sont des drop-ins (`*.d/`), jamais un fichier possédé par un autre paquet.

## Conséquences

- Un défaut modifié atteint tous les utilisateurs à la mise à jour, sans migration.
- Chaque outil configuré doit savoir inclure un fichier système et un fichier utilisateur. Pour ceux qui ne savent pas, une migration et un générateur, documentés au cas par cas.
