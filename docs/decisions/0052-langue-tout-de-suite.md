# 0052 La langue de l'interface s'applique tout de suite, les formats régionaux se lisent

Date : 10/10/2026.

## Contexte

Changer la langue de l'interface (ADR 0036) ne changeait rien avant la session suivante : le shell et Réglages lisaient leur catalogue une fois, au démarrage. Et les formats régionaux s'affichaient sous leur code glibc (`fr_BE.UTF-8`), illisible pour qui n'est pas technicien.

## Décision

- Le shell relit son catalogue dès que `datetime.language` change. Réglages relit le sien (`fuze::i18n::reload`) et reconstruit sa fenêtre sur la page Général.
- Les autres apps suivent aussi : `fuze` pose `LANGUAGE`, que gettext, Qt et Chromium lisent avant la locale, dans `environment.d` pour les sessions à venir et dans la session en cours (`systemctl --user set-environment`) pour les apps ouvertes ensuite. « Suivre la langue du système » le retire. Une app déjà ouverte garde sa langue jusqu'à sa prochaine ouverture, comme le dit la ligne du réglage.
- Un catalogue chargé n'est jamais libéré : les textes déjà rendus en gardent la référence. Un processus en garde un par langue parlée, quelques-uns au plus.
- Les formats régionaux se nomment comme dans l'installateur, « français (Belgique) », d'après iso-codes et ses traductions. Une seule fonction pour les deux (`installer::catalog::locale_names`). iso-codes devient une dépendance du paquet `fuze`, au lieu de l'installateur seul.

## Conséquences

- Une app déjà ouverte garde sa langue jusqu'à ce qu'on la rouvre.
- Les noms des formats suivent la langue de la session, pas encore celle de l'interface Fuze.
