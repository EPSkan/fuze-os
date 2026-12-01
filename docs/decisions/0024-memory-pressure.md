# 0024 Sous pression mémoire, l'app qui déborde meurt, la session reste

Date : 06/10/2026

## Contexte

L'image n'avait ni swap, ni zram, et `systemd-oomd` était désactivé. Sans rien entre « la mémoire se tend » et « un processus meurt », le noyau ne tue qu'une fois une allocation ratée. Avant, la machine rame dans la récupération de pages et casse là où ça tombe : Hyprland peut mourir ainsi, au milieu d'une copie depuis la mémoire partagée d'un client.

## Décision

- `systemd-oomd` est activé (`packaging/services.system`). Il réagit à la pression mesurée (PSI), pas à la mémoire libre.
- Seul `app.slice` est candidat (`ManagedOOMMemoryPressure=kill`, drop-in utilisateur). uwsm y lance chaque app, et Hyprland et le shell vivent dans `session.slice` : oomd tue l'app qui pousse, jamais le compositeur.
- Swap sur zram (`zram-generator`, la moitié de la mémoire, 8 Gio au plus, zstd), avec une récupération réglée pour une swap en mémoire (`vm.swappiness = 180`, `vm.page-cluster = 0`). Elle donne de la marge avant qu'oomd ait à tuer.
- Seuils et durées d'oomd : ceux de systemd. Ils changeront sur mesure, pas par avance.

## Conséquences

- Une app qui sature la mémoire est fermée d'un coup, sans dialogue. Le journal dit laquelle (`journalctl -u systemd-oomd`).
- Un processus lancé hors d'uwsm (depuis SSH, par exemple) n'est pas dans `app.slice` et n'est pas protégé de la même façon.
- `test/vm.d/memory-test.sh` le prouve en partie : une app qui dévore la mémoire meurt (le noyau la prend avant oomd, tant elle va vite), Hyprland et le shell gardent leur PID, et oomd surveille `app.slice`. oomd tue sur pression soutenue avec récupération en cours. Une app bloquée sans récupération (swap pleine sous `MemoryHigh`) ne le déclenche pas.
