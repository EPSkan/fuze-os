# 0041 Les règles radio du Wi-Fi sont installées

Date : 08/10/2026

## Contexte

Le noyau applique les règles radio d'un pays (canaux, puissance d'émission, recherche active) lues dans `wireless-regdb`. Arch ne l'installe pas avec `linux` : c'est une dépendance optionnelle. Sans elle, le noyau garde les règles « monde » (`country 00`) : le 5 GHz n'est qu'en écoute passive et la puissance reste basse. Sur le PC AMD de test, `iw reg get` affichait `country 00` et la carte restait sur le canal 11 du 2,4 GHz, à 1 Mbit/s en réception.

## Décision

- `wireless-regdb` est dans `packaging/packages.common`, sur les deux architectures.
- Aucun pays n'est écrit dans la configuration : le noyau adopte celui que le point d'accès annonce. Un pays choisi à l'installation serait une valeur détectée écrite en dur, que AGENTS.md refuse.

## Conséquences

- Les machines déjà installées reçoivent le paquet à leur prochaine mise à jour.
- Sur la VM, sans carte Wi-Fi, le paquet n'a aucun effet.
