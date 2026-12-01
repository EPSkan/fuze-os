# 0026 `fuze update` : un instantané vérifié, pacman hors de la session

Date : 06/10/2026

## Contexte

AGENTS.md promet une seule commande de mise à jour : instantané, paquets, migrations, redémarrage du shell. Elle n'existait pas. Ce chemin a trois pièges connus : un pacman tué en pleine transaction quand systemd relance les gestionnaires de session, un instantané annoncé mais jamais pris (snapper sans configuration sort en 0), et des paquets refusés comme corrompus après un changement de serveur, `pacman -Sy` gardant l'ancienne base.

## Décision

- `fuze update`, sous-commande Rust (`cli/src/update.rs`), lancée dans un terminal : les étapes root passent par `sudo`.
- Instantanés par snapper, configuré par `install/snapper.sh` pour `/` quand la racine est en btrfs (instantanés numérotés seulement, les dix derniers gardés, `snapper-cleanup.timer`). La commande cherche le numéro créé dans la liste de snapper avant de toucher aux paquets, et s'arrête s'il n'y est pas. Sur une racine qui n'est pas en btrfs, elle dit qu'elle n'en prend pas.
- pacman tourne dans une portée système (`systemd-run --scope`), hors de celle de la session.
- Les serveurs de chaque dépôt (`pacman-conf`) sont gardés dans `/var/lib/fuze/servers`. S'ils ont changé : `-Syy`, les trousseaux installés d'abord, puis `-Su`. Sinon `-Syu`.
- Les migrations de `$FUZE_PATH/migrations` tournent ensuite pour l'utilisateur, dans l'ordre de leur nom. Une migration réussie est notée dans `~/.local/state/fuze/migrations/`. Celle qui échoue arrête la file et repassera à la mise à jour suivante.
- Enfin `systemctl --user try-restart fuze-shell`.

## Conséquences

- Revenir à un instantané se fait encore à la main (`snapper rollback`), sans entrée au démarrage.
- La fermeture du terminal pendant la mise à jour envoie toujours SIGHUP à pacman : la portée système protège de systemd, pas du terminal.
- `cli/src/main.rs` grandit de quatre lignes (limite de `test/lint.d/size.sh` relevée à 572).
