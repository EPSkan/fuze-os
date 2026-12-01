# 0004 Le bureau est écrit en Quickshell

Date : 02/10/2026

## Contexte

Barre, menus, notifications, OSD, lock screen, agent polkit et panneaux réseau, Bluetooth et écrans doivent partager un même design. Assembler des outils séparés (waybar, mako, swaylock…) donne un rendu incohérent et autant de fichiers de config à styler.

## Décision

Un seul processus Quickshell (QML) héberge tout le bureau. Il lit les tokens de `themes/`. La logique vit dans des modules `.js` purs, testés avec Node.

## Conséquences

- Un bureau en un seul processus achète la cohérence visuelle et la paie en couverture. Chaque service système (NetworkManager, BlueZ, PolicyKit, UPower, écrans) doit être couvert par nous, sinon il manque.
- Quickshell est sous LGPL-3 : on l'utilise sans le modifier ni l'embarquer dans un binaire.
