# 0010 Banc de test : OrbStack pour construire, QEMU sans fenêtre pour le bureau

Date : 02/10/2026

## Contexte

Un agent doit pouvoir modifier, reconstruire et vérifier le bureau seul, sans regarder un écran. Les tests doivent tourner sur le Mac de développement (M4 Max), en aarch64 comme la cible prioritaire.

## Décision

- **OrbStack**, machine Arch Linux ARM `fuze-dev` : construit l'image (pacstrap, mkinitcpio, mkfs) et, plus tard, les paquets et le binaire Rust. Son noyau n'a aucun pilote DRM : Hyprland ne peut pas y démarrer, elle ne sert qu'à construire.
- **QEMU de Homebrew**, avec HVF et sans fenêtre : démarre l'image avec un `virtio-gpu-pci` à plusieurs sorties. Hyprland y tourne en rendu logiciel (llvmpipe), assez pour tester le comportement. Les écrans supplémentaires se créent avec `hyprctl output create headless`.
- `tools/vm` pilote tout depuis le Mac : `build`, `start`, `ssh`, `shot` (capture PNG de tous les écrans), `reset` (retour à l'image propre par overlay qcow2).
- Le dépôt est monté en lecture seule dans l'invité (`/srv/fuze-os`, 9p, lisible par le téléchargeur de pacman) : une modification sur le Mac se voit sans reconstruire.
- L’image de développement fournit Git pour les scénarios du prompt Starship, ainsi que les outils de simulation réseau et Bluetooth utilisés par les tests d’acceptation.

## Mesures (02/10/2026)

- Image complète (base, noyau, Hyprland, Quickshell, Mesa) : 1 min 57.
- Démarrage jusqu'à SSH : moins de 25 s.

## Conséquences

- Pas de GPU dans ce banc : les performances et les effets (flou, ombres) se mesurent ailleurs, dans une VM avec VirGL (UTM, puis notre lanceur).
- `tools/` et `build/` sont réservés au développement. Rien de `tools/image/overlay` (autologin, sudo sans mot de passe, clé SSH) ne doit atteindre un paquet livré.
