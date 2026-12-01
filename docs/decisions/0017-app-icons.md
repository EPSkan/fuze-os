# 0017 Icônes d'apps : MacTahoe et ses dossiers, livrés localement

Date : 03/10/2026. Révisions : 07/10/2026, 08/10/2026.

## Contexte

Les icônes fournies par les apps ont des styles, formes et tailles différents. Le projet veut un rendu cohérent proche de macOS, livré avec le système et disponible hors connexion. Le comparatif sur les applications courantes a conduit au choix de MacTahoe pour les apps et les dossiers.

## Décision

- `fuze-app-icons`, paquet séparé sous GPL-3.0, contient les dessins MacTahoe des apps tierces et ses dossiers en sept couleurs. La source est épinglée par commit et vérifiée par SHA-256. Sa licence et ses crédits sont livrés avec le paquet, séparément de notre code.
- Le paquet est déjà dans `packages.common` : les images VM et les installations des deux architectures le reçoivent. Aucun service, API ou téléchargement chez l'utilisateur. Les mises à jour suivent celles de Fuze.
- MacTahoe installe toutes ses icônes d'apps scalables, avec leurs alias et un index `names`, dans `$FUZE_PATH/app-icons`. Les alias cassés sont supprimés. Le filtrage des apps système est retiré : il privait notamment Fichiers et Réglages de leur dessin.
- Le thème freedesktop `FuzeApps` expose les mêmes dessins aux apps GTK et Qt, avec les dossiers MacTahoe suivant l’accent choisi. Il hérite de Fuze puis Adwaita pour les icônes système absentes.
- Le Dock, le lanceur, les pads et les notifications utilisent un résolveur commun (`shell/Commons/AppIcons.qml` et `app-icons.js`) : nom `Icon` complet du fichier `.desktop`, sinon son identifiant complet. Aucun rapprochement par nom de paquet, traduction, suffixe ou nom ressemblant. Un chemin absolu n'est jamais réduit à son nom de fichier.
- La corbeille du Dock utilise également ce résolveur : le paquet livre le dessin Tahoe `user-trash`, déclaré par l’entrée du Dock, sans pictogramme dessiné à part.
- Le nom d’icône `spotify-launcher`, déclaré par le paquet Arch, est un alias du dessin `spotify` dans notre paquet.
- Les fenêtres rejoignent une entrée du Dock uniquement par identifiant exact ou `StartupWMClass` déclaré et unique. Une classe ambiguë ou un identifiant incomplet reste indépendant. Une app mal identifiée perd donc sa correspondance plutôt que recevoir celle d'une autre. Révision du 08/10/2026 : la classe se compare sans tenir compte de la casse, comme Hyprland, et une entrée qui n'en déclare aucune a son identifiant pour classe. Une seule règle, appliquée par `apps.rs` et `dock.js`, vérifiée par une table de cas commune (`test/unit.d/shell/app-cases.json`). Le lanceur la juge contre toutes les apps. Les pads reçoivent la classe résolue de `fuze config export` et ne lisent aucune entrée `.desktop`.
- Depuis le 07/10/2026, le thème ne peut plus remplacer une icône d'app par un glyphe. La table `[app_icons]` est supprimée, y compris des surcharges utilisateur par migration. L'icône `orca` du pack représente le lecteur d'écran GNOME, pas l'IDE `orca-ide` : aucune association approximative ne la lui attribue.
- Révision du 08/10/2026 : l'initiale sur une tuile noire est retirée. Sans dessin du pack, le résolveur prend l'icône que l'app déclare (`Icon`, un nom, jamais un chemin réduit), cherchée dans le thème d'icônes. C'est le seul endroit du shell qui lit le thème, un lint le vérifie. Une app qui ne déclare aucune icône garde une tuile neutre ; une notification garde la cloche et un pad son nom. Orca (`orca-ide`) reçoit ainsi sa propre icône.

## Conséquences

- Les icônes connues sont disponibles immédiatement lors d'une installation d'app. Le bureau observe ses entrées `.desktop` : aucun hook pacman ou AUR n'est nécessaire. Les apps absentes du pack restent à compléter.
- L'ajout et la suppression par un paquet sont testés dans `/usr/share/applications`, répertoire présent dès le démarrage. Quickshell ne détecte pas un répertoire utilisateur `applications` créé après son premier scan : dans ce cas particulier, la session doit être relancée. Ce comportement amont est distinct de l'installation des paquets Arch.
- Le matching repose sur les métadonnées déclarées par l'app et sur les alias du pack. Leur exactitude n'est pas garantie par le résolveur. Les tests refusent les rapprochements approximatifs et les classes ambiguës.
- Le pack est livré avec ses dessins d'apps, sans liste locale d'exclusion. Provenance, droits des dessins et marques restent à vérifier avant commercialisation.
- Une mise à jour change les commits, les sommes et la version du paquet, puis vérifie alias, correspondances et rendu en VM.
