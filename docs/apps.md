# Apps de base

Installées par défaut sur toutes les cibles. Le reste est optionnel (règle d'AGENTS.md). Quand une app n'existe pas sur une architecture, on livre son équivalent le plus proche pour que l'expérience reste la même.

| Rôle | x86_64 | aarch64 (VM Mac) | Source | État |
|---|---|---|---|---|
| Fichiers | Nautilus + Sushi | idem | Arch | validé |
| Terminal | Ghostty | idem | Arch ; aarch64 construit par nous | validé, livré |
| Navigateur | Brave, icône à nous | Brave + Widevine | binaires officiels de Brave, paquet à nous | validé, livré (`packaging/brave-bin`, la recette de Brave dans l'AUR) |
| Images | Loupe | idem | Arch | proposé |
| PDF | Papers | idem | Arch | proposé |
| Vidéo | Celluloid | idem | Arch | proposé |

## Apps optionnelles

Proposées dans Réglages > Apps (`rootfs/usr/share/fuze/catalog.toml`, ADR 0047), jamais installées par défaut.

| Rôle | x86_64 | aarch64 (VM Mac) | Source |
|---|---|---|---|
| Code | Orca | idem | AppImage officielle, chez l'utilisateur (ADR 0051) |
| Notes | Obsidian | idem | x86_64 Arch (`extra/obsidian`) ; aarch64 AppImage officielle ARM64, téléchargée depuis les publications d'Obsidian, chez l'utilisateur |
| Discussion | Discord officiel (`discord`) | web app Discord dans Brave | Arch ; web app |
| Musique | Spotify officiel via `spotify-launcher` | web app Spotify dans Brave | Arch (le client est téléchargé chez l'utilisateur) ; web app |
| Fichiers | Nemo | idem | Arch |

## Disponibilité mesurée (03/10/2026)

- Obsidian : Arch a `obsidian` en x86_64 seulement ; Obsidian publie une archive et un AppImage ARM64 à chaque version (1.14.4 le 14/10/2026). L'app se met ensuite à jour elle-même dans `~/.config/obsidian`. Logiciel gratuit mais propriétaire : le livrer dans un produit vendu demande l'accord d'Obsidian ou un téléchargement chez l'utilisateur à l'installation, comme Widevine.
- Orca (stablyai/orca, MIT) : app optionnelle, installée depuis le menu Apps comme l'AppImage officielle des deux architectures, dans le dossier de l'utilisateur (ADR 0051). Orca se met à jour lui-même : installé par un paquet, il refuse et renvoie au terminal. Son identifiant reste `orca-ide` (le paquet `orca` d'Arch est le lecteur d'écran de GNOME).
- Brave : pas dans les dépôts d'Arch (seulement l'AUR), binaires officiels pour les deux architectures.
- Discord et Spotify : aucun client Linux ARM64 ; `spotify-launcher` existe dans Arch Linux ARM mais télécharge le client x86_64, inutilisable.

## Nemo

Nautilus reste le gestionnaire de fichiers de base, pour son rendu GTK4/libadwaita, le même que Réglages. Nemo (GTK 3, fait pour Cinnamon) s'installe en option pour ce que Nautilus a retiré : double panneau, vue compacte, davantage de réglages. Dolphin est écarté : il tire les bibliothèques de KDE et son style Qt jure à côté des apps GTK.

- `nemo` 6.8.5 existe dans Arch et dans Arch Linux ARM (mesuré le 02/12/2026).
- Thémé par la palette du thème via adw-gtk3, comme toute app GTK 3 (ADR 0014). Son dessin vient du pack d'icônes (`nemo`, `system-file-manager`), dans ses trois variantes.
- Son entrée de bureau s'appelle « Files », comme celle de Nautilus : le hook pacman `fuze-nemo-name.hook` la nomme « Nemo ».
- Installé, il se choisit comme app « Fichiers » dans Réglages > Apps. Tant qu'il n'est pas choisi, les dossiers restent à Nautilus (`rootfs/usr/share/applications/mimeapps.list`).
- Retiré, il rend le rôle « Fichiers » à Nautilus et emporte ses réglages (`~/.config/nemo`, dconf `/org/nemo/`). Les scripts et actions que l'utilisateur a rangés dans `~/.local/share/nemo` sont ses fichiers : ils restent.

## Pourquoi des web apps sur ARM

Spotify et Discord ne publient pas de client Linux ARM64 (vérifié le 02/10/2026 : `spotify-launcher` et `discord` n'existent qu'en x86_64 dans Arch).

- Une web app est une fenêtre Chromium sans interface de navigateur, avec sa propre icône et son entrée de lanceur. Pour l'utilisateur, c'est une app.
- Spotify web exige le module DRM Widevine, absent des navigateurs Linux ARM. Il est téléchargé sur la machine de l'utilisateur à l'installation, jamais redistribué par nous (licence de Google).
- Discord : pas de client modifié (Vesktop et autres). Ils existent en ARM64 mais enfreignent les conditions de Discord, ce qui exposerait les comptes des utilisateurs.

## Brave

- Brave publie des builds Linux ARM64 officiels (vérifié : `brave-browser-1.96.60-linux-arm64.zip`). Dans Arch il n'existe que dans l'AUR, donc il est relu, compilé et signé dans notre dépôt.
- Favoris : un dossier « Fuze III » dans la barre, avec sa chaîne YouTube et r/FuzeLeVrai, posé par la politique gérée `/etc/brave/policies/managed/fuze.json`. La couleur du navigateur reste celle du système : la politique `BrowserThemeColor` peindrait toute la barre d'outils, dans les deux modes.
- Icône : une icône dessinée pour le projet. L'icône de Google Chrome est une marque de Google : la mettre sur un autre navigateur est interdit, a fortiori dans un produit vendu.

## Ghostty

Choisi le 03/10/2026 pour son rendu et son finish : rendu GPU, onglets et découpage, fenêtres GTK4/libadwaita. Licence MIT, livrable par défaut.

- **x86_64** : le paquet d'Arch (`extra/ghostty`).
- **aarch64** : Arch Linux ARM ne le publie pas. `tools/package` le construit depuis `packaging/ghostty` (le PKGBUILD d'Arch, avec Zig 0.15.2, la seule version qu'accepte Ghostty 1.3) et le range dans le dépôt `fuze`.
- **Seul terminal livré**, image de dev comprise : les tests VM ouvrent leurs fenêtres jetables avec `ghostty --class=…`.
- **OpenGL 4.3 obligatoire.** Tout GPU depuis 2012 l'a. La VM Mac non : virgl sur macOS plafonne à OpenGL ES 3.0 (mesuré avec `eglinfo`), et Ghostty affiche « Unable to acquire an OpenGL context ». L'image de dev le lance donc en rendu logiciel (llvmpipe, `tools/image/overlay/usr/local/share/applications`). L'app Mac distribuée devra résoudre ce point avant d'embarquer Ghostty.
