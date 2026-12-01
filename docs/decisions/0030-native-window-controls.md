# 0030 : contrôles de fenêtres natifs

## Contexte

Le bureau doit fonctionner à la souris sur les deux architectures. Certaines applications
fournissent leur barre de titre, d'autres délèguent sa décoration au compositeur. Hyprland
0.56.2 recentre une fenêtre sous le pointeur quand un déplacement la rend flottante, ce qui
peut envoyer sa barre hors de l'écran. Les demandes natives de réduction sont ignorées.

## Décision

Conserver les décorations des applications. Fournir Hyprbars seulement aux fenêtres X11 qui
acceptent une décoration et aux fenêtres Wayland qui négocient une décoration serveur.
Respecter une demande de décoration cliente, sans liste d'exceptions par application.

Compiler Hyprland et Hyprbars ensemble, aux révisions épinglées dans leur recette, pour ARM
et x86_64. Le paquet `fuze-hyprland` remplace le paquet Arch et le fournit aux autres dépendances.
Le dépôt Fuze précède les dépôts Arch pour que les remplacements soient choisis lors
d’une mise à jour. Sa section vit dans un drop-in, les autres réglages pacman sont conservés.
Le paquet du plugin exige la version exacte de ce compositeur. Les dépendances
SONAME empêchent une mise à jour des bibliothèques de rendre ce binaire inutilisable. Aucun téléchargement
ni compilation ne se produit sur la machine installée. Un fichier absent fait échouer
la configuration ; un plugin incompatible affiche une erreur du compositeur.

Les correctifs de ces composants BSD sont écrits en C++, leur langage d'origine. Cette
exception concerne uniquement les correctifs du compositeur et de son plugin. Le bureau
et ses réglages restent en Lua, QML et Rust. Le choix technique et l'intégration
privilégient la compatibilité.

Conserver le point de saisie pendant la restauration d'une fenêtre : proportion horizontale,
distance verticale en pixels logiques. Les coordonnées d'écran physiques n'interviennent pas.

Réduire dans un espace spécial caché, retenir l'espace d'origine dans un tag manuel de la
fenêtre et restaurer depuis le dock ou lors d’une demande de focus. Cet état survit aux
rechargements de configuration, qui recréent l’environnement Lua du compositeur.
Le dock est allumé par défaut pour retrouver une fenêtre réduite. Une surcharge explicite
reste respectée. Les boutons natifs GTK et ceux du compositeur suivent le style choisi dans Réglages,
Apparence, Boutons des fenêtres. Le thème fournit les dimensions et les couleurs ; aucun
flou supplémentaire.

Réglages propose trois styles : Hyprland (défaut), macOS
et Windows 11. Le classique ne charge pas Hyprbars et conserve seulement la fermeture
à droite : un X sans fond rond. Son CSS efface les dessins du style précédent, même
dans Réglages déjà ouvert. Si le plugin était déjà chargé, ses barres sont désactivées.
Le style macOS place des pastilles à gauche, avec leurs symboles au survol ; Windows 11
place des boutons rectangulaires à droite, avec leurs symboles toujours visibles.
Le choix monochrome ou rouge, jaune, vert ne concerne que les pastilles macOS.
La migration retire l'ancien choix de côté, sans écraser un style explicitement choisi.
Les remplissages macOS et la fermeture Windows au survol sont exemptés de neutralité.
Les pastilles font 12 pixels logiques, avec 8 pixels entre elles et 12 pixels de retrait.
Leurs remplissages restent les mêmes en clair et en sombre ; le contour porte le contraste
avec la surface. Les symboles ont leur propre contraste vérifié sur le remplissage.
Les commandes Windows occupent chacune 46 × 32 pixels, sans espacement ; la fermeture
survolée est rouge avec un X blanc. Les autres commandes gardent un fond neutre.
Les barres clientes gardent la hauteur requise par les commandes de l’application.
La barre serveur fait partie du contour de la fenêtre, y compris ses coins supérieurs,
au lieu d'être ajoutée au-dessus d'un contenu déjà bordé et arrondi. Les pastilles GTK
sont des dessins de taille fixe sur le bouton, pour rester rondes dans une barre haute et
être rendues également par Chromium. Certaines applications doivent être rouvertes pour
relire leur feuille de style ; Réglages l'indique à côté du choix.
Le CLI produit les mêmes SVG pour GTK et Hyprbars : aucun symbole ne dépend d’une police.
Le compositeur les rasterise à l’échelle de l’écran et garde les textures en cache.
Les états au repos, survolé et inactif, ainsi que maximiser et restaurer, sont distincts.
Les dessins sont écrits avant le rechargement du compositeur pour éviter une image périmée.
GTK 3 reçoit les dessins dans des fichiers SVG à côté de sa feuille de style :
son chargeur d'images ne lit pas les URL de données intégrées. Le paquet Brave
sélectionne GTK pour les nouveaux profils ; les profils existants conservent leur
choix, modifiable dans les réglages d'apparence du navigateur.

## Conséquences

Une mise à jour du compositeur exige de reconstruire le plugin et de vérifier la négociation
Wayland ainsi que les déplacements. La recette et les tests d'acceptation sont communs aux
deux architectures ; leur validation effective est indiquée séparément.

Les paquets sont compilés sur ARM et x86_64. Les trois styles sont testés dans la VM ARM
et sur le PC AMD de test.
