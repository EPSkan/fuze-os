# 0013 Le lanceur Mac lit l'affichage D-Bus de QEMU, sans patcher QEMU

Date : 03/10/2026

## Contexte

Les ADR 0002 et 0003 prévoyaient de patcher l'affichage Cocoa de QEMU (C, Objective-C) pour ouvrir une fenêtre par sortie. QEMU 11 a un affichage D-Bus (`-display dbus,p2p=yes`) : chaque sortie du GPU virtuel y est une console, avec son image, son clavier et sa souris, et `SetUIInfo` branche ou débranche la sortie à la taille voulue. Le QEMU de Homebrew l'a déjà. Il n'a en revanche ni VirGL ni `virtio-gpu-gl`.

## Décision

- `mac/` est une app Swift (AppKit) qui se branche sur le socket de contrôle de QEMU (`add_client` avec un socket passé par `getfd`) et parle D-Bus en pair à pair par GLib (GIO), lié depuis Swift.
- Une fenêtre plein écran par écran du Mac, autant que la VM a de sorties ; les sorties en trop sont débranchées. Un écran branché ou débranché sur le Mac fait de même dans l'invité.
- Clavier : la touche physique passe (code Mac vers numéro QEMU), l'invité applique sa disposition. Cmd devient Super.
- Pointeur : QEMU étale les positions de chaque console sur toute la disposition de l'invité. L'invité, seul à connaître sa disposition (panneau Écrans), l'envoie par un port série virtuel (`fuze displays link`, service `fuze-display-link`) ; le lanceur vise la bonne sortie avec.
- Rendu sur le GPU du Mac : `mac/runtime` construit QEMU 11.1.2 et virglrenderer 1.3.0. L'OpenGL de l'invité (Mesa virgl) est rejoué par macOS OpenGL. Notre patch QEMU (`mac/qemu/`) donne à l'affichage D-Bus des contextes CGL et remet chaque sortie au lanceur comme IOSurface : le GPU écrit, Core Animation affiche, aucune copie par le processeur. Sans GPU (QEMU de Homebrew), QEMU partage sa mémoire d'image (`Listener.Unix.Map`).
- À la taille en points des écrans du Mac ; `--retina` rend en pixels.
- Le pointeur est dessiné par le Mac, avec la forme que donne l'invité (`CursorDefine`) : il bouge sans attendre une image. Dans une VM, Hyprland passe en mode KMS classique (`AQ_NO_ATOMIC=1`, `fuze-session`) : le noyau n'offre le plan du pointeur d'un GPU virtuel qu'à ce mode.

## Mesures (Mac M4 Max, 3 écrans, changements de bureau en boucle)

| | Hyprland (invité) | QEMU | Lanceur | Images/s |
| --- | ---: | ---: | ---: | ---: |
| Rendu logiciel, image copiée par D-Bus | 420 % | 350 % | 56 % | 10 |
| Rendu logiciel, mémoire partagée | | 107 % | 33 % | |
| GPU du Mac, IOSurface | ~0 % | 4 % | ~0 % | jusqu'à 108 |

## Écartés

- Patcher Cocoa : plus de code C à maintenir et à publier, pour ce que D-Bus donne déjà.
- Une tablette virtuelle par sortie (`display=,head=`) : Hyprland ne lie pas un pointeur absolu à une sortie (`device.output` sans effet mesuré).

## Conséquences

- OpenGL de macOS (4.1, déprécié mais livré) plutôt qu'ANGLE : aucune dépendance de plus. Si Apple le retire, ANGLE sur Metal prendra sa place derrière les mêmes fonctions (`ui/cgl-context.c`).
- Le patch QEMU est un dérivé GPL : il est publié avec le dépôt.
- Le Mac décide de la disposition : le lanceur envoie à l'invité, par le même port, la place, la taille et la fréquence de chaque écran Mac, et l'invité les applique comme règles d'écran au compositeur en cours, à nouveau après chaque rechargement, sans rien écrire dans `~/.config/fuze/displays.toml` : une valeur lue du matériel n'est pas un réglage (`fuze displays link`). Super+ZQSD passe d'un écran à l'autre comme les écrans sont posés sur le bureau, et un écran à 144 Hz donne une sortie à 144 Hz. L'échelle de l'invité suit celle du rendu (1, ou 2 avec `--retina`).
- Les raccourcis globaux du Mac et des autres apps (Spotlight, Cmd+Tab, Raycast sur Cmd+Retour, mesuré) passent avant toute app et avant un event tap. Quand le lanceur est au premier plan, il les coupe (`CGSSetGlobalHotKeyOperatingMode`, API privée, comme les apps de VM) et prend le clavier par un event tap (permission Accessibilité). Karabiner agit plus bas encore : il faut exclure `be.fuze.Launcher` de ses règles.
