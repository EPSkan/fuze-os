# 0001 Arch Linux comme base

Date : 02/10/2026

## Contexte

Il faut une base qui existe en aarch64 (la VM sur Mac) et en x86_64 (PC natif), avec des paquets Hyprland et Quickshell à jour.

## Décision

Arch Linux en x86_64 et Arch Linux ARM en aarch64, avec pacman sur les deux. Les paquets qui nous sont propres vivent dans notre propre dépôt pacman. Un miroir figé viendra plus tard pour que tout le monde installe la même version testée.

## Écartés

- CachyOS : x86_64 seulement.
- Fedora, Debian : meilleur support ARM, mais Hyprland et Quickshell y arrivent en retard, et le gestionnaire de paquets diffère d'une architecture à l'autre dans notre outillage.

## Conséquences

- Un paquet absent d'Arch Linux ARM se compile dans notre dépôt.
- Les listes de paquets sont séparées par architecture (`packaging/packages.{common,x86_64,aarch64}`).
