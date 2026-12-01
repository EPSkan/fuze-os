# 0002 Le Mac passe par une VM, pas par un démarrage natif

Date : 02/10/2026

## Contexte

Le Mac de développement est un M4 Max. Fin septembre 2026, Asahi ne prend en charge sur M4 que le NVMe et le PCIe : ni GPU ni installeur. Les ports natifs connus s'arrêtent à M1 et M2.

## Décision

Une app macOS lance une VM aarch64 avec QEMU et l'Hypervisor Framework d'Apple (virtualisation, pas émulation). Le GPU est un virtio-gpu avec VirGL, rejoué en OpenGL par le GPU du Mac.

## Écartés

- Virtualization.framework : pas d'accélération 3D pour un invité Linux.
- UTM tel quel : un GPU par écran virtuel, et Hyprland est moins fiable avec plusieurs GPU qu'avec un seul GPU à plusieurs sorties.

## Conséquences

- OpenGL seulement, pas de Vulkan, décodage vidéo au CPU. Les effets visuels sont mesurés dans la VM avant d'être acceptés.
- QEMU patché est un dérivé GPL : nos patches seront publiés.
- À réévaluer quand un noyau Linux gérera le GPU des M4.
