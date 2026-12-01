# 0037 : réduction des fenêtres vers le Dock

## Contexte

L’issue demande l’effet Génie et un Dock configurable sur les côtés. Les positions bas,
gauche et droite existent déjà dans le shell et dans Réglages. La réduction déplace
les fenêtres vers un espace caché ; elle ne montre pas leur destination.

## Décision

Étendre notre correctif C++ de Hyprland (exception de l’ADR 0030). Une capture
temporaire conserve le contenu et la décoration pendant le déplacement réel.
Un maillage de bandes forme un entonnoir fixe dans lequel le contenu est absorbé.
Un seul appel de dessin utilise le shader de texture existant, sans flou ajouté.
La restauration parcourt la même déformation à l’envers.

Le shell publie les rectangles logiques des icônes par écran, agrandissement compris.
Un Dock masqué fournit une destination au bord. Les rectangles expirent après trois
secondes sans publication. Une fenêtre sans icône sur son écran se réduit sans effet.
Une modification ne recharge pas le compositeur ; les publications portent le choix
et la durée active. Réglages > Dock propose Génie, Réduction simple et Aucun,
via `dock.minimize_effect`. La durée vient de `theme.animation.minimize` et suit
la désactivation ainsi que le rythme global des animations.
Le défaut reste Aucun tant que les mesures VirGL de la cible prioritaire ne sont
pas validées ; l’utilisateur peut choisir l’effet dans Réglages.

L’effet prend en charge ARM et x86_64 avec le moteur OpenGL, sur des sorties sans
rotation. Il se désactive pour Vulkan, une sortie tournée, une session verrouillée
ou une destination incompatible avec la direction de l’entonnoir.

## Conséquences

La capture est libérée à la fin de la transition, à la fermeture de la fenêtre,
au changement de géométrie de l’écran et au verrouillage. Rien ne reste en mémoire
pendant toute la durée de la réduction. Les actions rapides remplacent la transition
précédente. La minimisation, les tags et le retour au bureau d’origine restent
indépendants de l’effet et fonctionnent sans shell.

## Validation

VM ARM 2244, 6 vCPU, 6 Gio, sortie 1920 × 1080 à 75 Hz, le 7 octobre 2026 :
captures lues pour les trois côtés, tests d’acceptation du Dock et des transitions
réussis. Les tests couvrent les trois effets, la restauration immédiate et les
animations désactivées. Le test des boutons natifs et Hyprland passe aussi,
y compris la restauration après rechargement. `test/all` est vert.
Le test natif compile le maillage livré et vérifie
l’orientation, les coordonnées finies et l’absorption sur les trois côtés.

Avec OpenGL logiciel, une transition allongée à 12 secondes pour remplir la
fenêtre de mesure donne 37 images/s, 26,67 ms par image et 17,08 ms de rendu moyen
hors overlay. Ces chiffres décrivent une transition, pas un coût supplémentaire
par rapport au bureau au repos. Ils ne valident pas une cible à 60 images/s.
La capture temporaire représente environ 7,9 Mio à cette résolution.

VirGL n’est pas mesuré : QEMU s’arrête lors de la connexion du lanceur Mac, avant
l’animation, y compris avec deux sorties. PC AMD x86_64 et multi-écran réel
restent à vérifier. Aucun défaut n’active l’effet sur ces cibles non validées.
