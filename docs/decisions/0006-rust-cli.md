# 0006 La commande `fuze` est un seul binaire Rust

Date : 02/10/2026

## Contexte

Une distribution de bureau a besoin d'une commande utilisateur : mise à jour, thèmes, écrans, bascules, menus. Écrite en bash, elle devient vite des centaines de scripts : 479 fichiers et 40 763 lignes mesurés sur un projet comparable (clone du 02/10/2026). Ce code n'a ni types ni structures de données, et chaque script reparse ses arguments à sa façon. Pour le tester, il faut 53 070 lignes de tests bash, avec des binaires simulés.

## Décision

- La commande `fuze` et ses sous-commandes forment un seul binaire Rust, avec ses tests en `cargo test`.
- Les services qui tournent en continu (profils d'écrans, pont avec le Mac côté invité) sont aussi en Rust.
- Bash reste pour les étapes d'installation, les migrations et la colle de quelques lignes : ces scripts tournent dans des contextes (chroot, scriptlets pacman) où un shell est déjà là.

## Conséquences

- Le binaire est compilé pour aarch64 et x86_64 à chaque version, dans notre dépôt de paquets.
- Le bureau Quickshell appelle le binaire ou lit sa sortie JSON. Pas de logique métier dupliquée en QML.
- Un seul parseur de config, partagé par la commande et les services (règle d'AGENTS.md).
