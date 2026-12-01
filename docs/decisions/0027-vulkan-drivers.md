# 0027 Les pilotes Vulkan d'AMD et d'Intel sont dans la base x86_64

Date : 06/10/2026

## Contexte

`mesa` installe les pilotes OpenGL, pas Vulkan. Sans `vulkan-radeon`, le PC AMD de test n'a aucun pilote Vulkan : les apps et les jeux Vulkan, et les navigateurs qui s'en servent pour la vidéo, retombent sur le processeur ou refusent de démarrer.

## Décision

- `vulkan-radeon` et `vulkan-intel` dans `packaging/packages.x86_64` : un PC a presque toujours l'un des deux, et le pilote d'un GPU absent ne coûte que quelques mégaoctets.
- Rien en aarch64 : la VM du Mac passe par VirGL, qui ne fait que de l'OpenGL.
- Les GPU NVIDIA restent hors base : leur pilote est un choix (libre ou propriétaire) qui se fera avec l'installeur.

## Conséquences

- `vulkaninfo` voit le GPU sur le PC AMD de test. À vérifier sur la machine.
