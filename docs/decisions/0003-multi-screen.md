# 0003 Multi-écran : un GPU virtuel à plusieurs sorties

Date : 02/10/2026

## Contexte

Le but est d'utiliser tous les écrans du Mac, avec branchement et débranchement à chaud. L'affichage Cocoa de QEMU ne montre qu'une fenêtre.

## Décision

Un seul `virtio-gpu-gl-pci` avec `max_outputs=N`. Côté Mac, une fenêtre plein écran par sortie, chacune posée sur un `NSScreen`. Un écran Mac branché ou débranché active ou désactive une sortie, et Hyprland le voit comme un vrai branchement.

## Conséquences

- C'est le plus gros chantier du lanceur : patcher l'affichage Cocoa de QEMU, en C et en Objective-C.
- Côté bureau, tout composant visuel est instancié par écran (règle d'AGENTS.md).
- Il faut un panneau Écrans pour disposer les écrans, choisir l'échelle de chacun et mémoriser un profil par jeu d'écrans.
