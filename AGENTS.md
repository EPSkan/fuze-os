# AGENTS.md

Règles du dépôt. À lire en entier avant d'écrire une ligne. Le pourquoi de chaque grande décision est dans `docs/decisions/`, la forme du système dans `docs/`.

## Le projet

Un environnement de bureau Linux complet, sur Arch et Hyprland, qui s'installe et fonctionne sans configuration. Le design, façon macOS, est le produit. Tout le reste doit être invisible : écrans, réseau, son, mises à jour.

**Design d'abord, dans cet ordre : beau, puis fonctionnel, puis compatible avec chaque cible.** Un écran qui marche mais qui n'est pas beau n'est pas fini. Une fonctionnalité belle qui casse une cible ne part pas.

Nom : **Fuze OS**, l'OS de Fuze III (YouTube @FuzeIII). Identifiant technique : `fuze`, préfixe des commandes (`fuze-*`, `fuze update`), des paquets, des chemins (`/usr/share/fuze`) et de la variable `FUZE_PATH`. Écrire l'identifiant toujours sous cette seule forme : tant qu'aucune machine n'est installée, renommer le projet se fait en un `sed`. Après la première version publique, il faudra une migration.

Le code nous appartient en entier. `ref/` contient des clones d'autres projets, ignorés par git, **pour lecture seulement**. Ne jamais copier de code depuis `ref/`, ne jamais le citer ni le référencer dans le dépôt. On lit pour comprendre un problème, puis on écrit notre propre solution.

## Cibles, par ordre de priorité

| Cible | Architecture | Matériel vu par Linux | État |
|---|---|---|---|
| VM sur Mac (Apple Silicon) | aarch64 | virtio : un GPU à N sorties, VirGL, OpenGL seulement | priorité 1 |
| PC natif (GPU AMD) | x86_64 | réel | priorité 2 |
| ISO pour un tiers | aarch64 + x86_64 | réel ou VM | plus tard |

Règles de compatibilité :
- Une fonctionnalité déclare les cibles qu'elle supporte. Ce qui ne marche pas sur une cible s'y désactive proprement, sans erreur.
- Ne jamais supposer le matériel. Une détection passe par une commande `fuze-hw-*` (code de sortie 0 = présent), jamais par un test recopié ailleurs.
- Un paquet ajouté doit exister sur les deux architectures, ou être placé dans la liste propre à son architecture (`packaging/packages.{common,x86_64,aarch64}`). Ces listes ne servent qu'à l'installation : un paquet dont le code livré a besoin va dans les `depends` du paquet `fuze`, seul chemin par lequel `fuze update` l'apporte aux machines déjà installées.
- Un effet visuel coûteux (flou, ombre, transparence) s'essaie à la main dans la VM avant d'être accepté : VirGL rejoue l'OpenGL du Mac et le flou coûte cher.
- Multi-écran par défaut : tout composant visuel est instancié par écran et supporte le branchement à chaud. Un seul écran est un cas particulier, pas l'inverse.

## Arborescence

Les fichiers sont rangés par **destination d'installation**. Le chemin dans le dépôt dit où le fichier atterrit, sans table de correspondance à maintenir.

```
cli/                 binaire Rust `fuze` (sous-commandes, services), installé dans /usr/bin
settings/            app Réglages `fuze-settings`, GTK4/libadwaita en Rust (ADR 0012)
rootfs/usr/share/fuze/config/   défauts des réglages, un fichier TOML par domaine
rootfs/usr/share/fuze/hypr/     config Hyprland système : hyprland.lua et les modules fuze.*
bin/                 colle bash de quelques lignes, installée dans /usr/bin
rootfs/              arborescence posée telle quelle à la racine par le paquet
  etc/               uniquement des drop-ins (*.d/), jamais un fichier possédé par un autre paquet
  usr/share/fuze/   défauts système : configs, shell, thèmes, migrations
  usr/lib/           unités systemd, environment.d, …
shell/               bureau Quickshell (QML + modèles .js testés par Node), installé dans /usr/share/fuze/shell, lancé par fuze-shell.service
themes/<thème>/      tokens de design (couleurs, rayons, espacements, typo, animations), installés dans /usr/share/fuze/themes
install/             étapes d'installation idempotentes (sourcées en root sur la cible), lancées par l'installeur et l'image de test
migrations/          <timestamp-unix>.sh, une réparation par fichier pour les machines déjà installées
packaging/           PKGBUILD et listes de paquets par architecture
mac/                 lanceur macOS (Swift) et runtime QEMU de la VM
test/                all (lanceur), lint.d/ (règles du dépôt), unit.d/ (logique)
tools/               outils de développement côté Mac, jamais livrés (voir ADR 0010)
build/               sorties de build et VM de test, ignoré par git
docs/                référence du système, decisions/ (ADR)
```

Un dossier n'existe que s'il contient quelque chose. Pas de squelette vide « pour plus tard ».

## Configuration : aucune valeur en dur

- **Défauts et surcharges sont séparés.** Les défauts vivent dans `/usr/share/fuze/` et suivent les mises à jour. `~/.config/fuze/` ne contient **que** les surcharges de l'utilisateur, fusionnées par-dessus en profondeur. Ne jamais copier un défaut dans `$HOME` : une copie ne reçoit plus aucune mise à jour.
- Une valeur qu'un thème ou un utilisateur peut vouloir changer va dans un fichier de config, jamais dans le code. Une valeur fixe du code devient une constante nommée en tête de fichier.
- Couleurs, rayons, ombres, espacements, tailles de police et durées d'animation : **uniquement** dans `themes/`. Le QML lit des tokens, jamais un littéral. Un lint le vérifie.
- Un seul chargeur de config par format, partagé. Pas de parseur recopié dans chaque composant. Le chemin complet d'un réglage est décrit dans l'ADR 0011.
- Chemins : toujours via `$FUZE_PATH`, jamais `/usr/share/fuze` ni `$HOME/...` écrits en dur.
- Fichiers système : drop-in dans un dossier `*.d/`. Ne jamais écraser un fichier qui appartient à un autre paquet.

## Réglages : l'interface d'abord

- Tout réglage proposé à l'utilisateur a un panneau graphique dans l'app Réglages (écrans, clavier, souris et trackpad, réseau, Bluetooth, son, apparence, apps par défaut, raccourcis). Aucune entrée de menu n'ouvre directement un fichier de config.
- Chaque panneau a un bouton discret « Ouvrir le fichier », pour ceux qui préfèrent éditer à la main.
- Les surcharges utilisateur sont des **données en TOML**, pas du code. Un panneau les écrit via la commande `fuze`, qui conserve les commentaires, l'ordre et les clés inconnues : une édition à la main n'est jamais écrasée. Un panneau relit le fichier à chaque ouverture et reflète ce qui a été changé à la main.
- Pour aller plus loin, un fichier Lua libre (`~/.config/hypr/user.lua`) est chargé en dernier. Aucun panneau n'y touche jamais.
- Un débutant n'a jamais besoin d'ouvrir un fichier : il passe par l'interface ou par son IA. Pour l'IA, on livre une skill (installée dans `~/.claude/skills/` et ses équivalents) qui lui fait passer **par la commande `fuze`**, jamais par une édition directe des fichiers. La commande valide chaque valeur, donc une IA ne peut pas casser la config. Toute action d'un panneau existe aussi en sous-commande, avec une sortie `--json`.
- Une valeur détectée automatiquement (écran, échelle, disposition clavier, matériel de la VM) ne s'écrit jamais dans un fichier utilisateur. Elle vit dans un fichier système ou se recalcule au démarrage.

## Paquets : base minimale, le reste en option

- La base installe ce qui fait marcher le bureau sans réglage (réseau, son, Bluetooth, impression, écrans, portails, snapshots) et une poignée d'apps universelles : terminal, navigateur, fichiers, images, PDF, vidéo.
- Tout le reste (outils de dev, Docker, bureautique, montage, streaming…) s'installe en option depuis le menu Apps, jamais par défaut. Dans le doute, c'est une option.
- Jamais d'AUR sur la machine de l'utilisateur. L'AUR, ce sont des scripts publiés par n'importe qui et non relus, et des paquets malveillants y ont déjà été publiés. Un paquet dont on a besoin et qui n'existe que dans l'AUR est relu, compilé et signé dans notre dépôt.
- Une app optionnelle s'installe et se désinstalle proprement : la désinstaller ne laisse ni config, ni raccourci, ni entrée de menu.

## Ajouter, modifier, supprimer

- **Supprimer une fonctionnalité, c'est tout supprimer dans le même commit :** code, config, tokens, entrées de menu, raccourcis, paquets, docs, tests. Si des machines installées en gardent une trace, ajouter une migration qui la nettoie. Aucun vestige.
- Un `TODO` porte un numéro d'issue : `TODO(#12)`. Sans numéro, le lint refuse. Le travail en cours vit dans les issues, pas dans des fichiers.
- Pas de code commenté, pas de fichier `old`, `v2`, `backup` ou `new`. Git garde l'historique.
- Pas d'abstraction pour un seul cas. La deuxième occurrence se copie, la troisième se factorise.
- Tout changement d'état sur une machine installée passe par une migration : sans shebang, en `0644`, première ligne `echo "<ce qu'elle fait>"`, idempotente, testée dans un `$HOME` temporaire et lancée deux fois.

## Mises à jour

- Une seule commande utilisateur, `fuze update` : instantané btrfs, paquets, migrations, redémarrage du shell.
- Une migration qui échoue sort en erreur et bloque la file. Jamais de migration marquée faite sur un état non atteint.
- Une mise en veille, demandée ou après l'inactivité réglée (ADR 0053), verrouille toujours avant.

## Code

- Langages autorisés : Rust (commande `fuze` et services, voir ADR 0006), bash (installation, migrations, colle de quelques lignes), QML et JavaScript (bureau ; outillage de build dans `packaging/` sous Node, ADR 0044), Lua (config Hyprland), Swift (lanceur `mac/`), C et Objective-C (patches QEMU seulement). Tout autre langage demande un ADR qui dit pourquoi aucun de ceux-là ne suffit.
- Code, identifiants et commits en anglais. Docs du dépôt en français.
- Texte affiché : chaque chaîne passe par `I18n.tr` ou `I18n.trn` (shell), `tr`, `trf!` ou `trn` (Rust), source en anglais. Les catalogues `rootfs/usr/share/fuze/i18n/*.json` sont partagés et découverts automatiquement. Une chaîne manquante, inutilisée, dupliquée, un paramètre divergent ou un pluriel incomplet fait échouer `test/unit.d/i18n.sh`. Langue et formats régionaux sont indépendants (ADR 0036). Quickshell ne charge aucun catalogue Qt : pas de `qsTr`.
- Bash : `#!/bin/bash`, `set -euo pipefail` dans les exécutables, `[[ ]]` pour les tests de chaînes, `(( ))` pour les nombres, deux espaces, `shellcheck` propre.
- Chaque script de `bin/` porte en tête `# summary: <une ligne>`, vérifiée par le lint. Dès qu'un script a besoin de structures de données ou dépasse une page, il devient une sous-commande Rust.
- QML : logique dans des `.js` purs, testables avec Node sans compositeur. Le `.qml` affiche, le `.js` décide.
- Commentaires : le pourquoi non évident, jamais le quoi.
- Le dépôt est public : le code doit se lire comme écrit par l'équipe, avec soin. Pas de remplissage, pas de commentaire qui paraphrase, pas de marque laissée par un assistant ou un outil (`test/lint.d/tool-marks.sh`). Moins de lignes pour le même comportement, c'est mieux.
- Privilèges : `sudo` quand un terminal est là, `pkexec` sinon. Jamais de `sudo` dans le shell graphique.

## Design

- Le design est tenu par le mainteneur. `themes/` en est la source unique : les valeurs, et leurs raisons en commentaire.
- Un seul composant par rôle dans tout l'OS (interrupteur, curseur, bouton, champ, survol, fondu), sur le modèle du morph du bureau : le shell et Réglages prennent le même. Une variante est refusée.
- Dans le shell, ces composants sont `TextButton`, `Toggle` et `Slider` (`shell/Island/`), `IconButton`, `Field`, `RowFill` avec `HoverRow`, `SwapText` (`shell/Commons/`). Leurs durées et leurs courbes sont des tokens de `themes/`. Un survol ou un champ texte dessiné ailleurs est refusé.
- Dans Réglages et ses apps, chaque ligne vient de `settings/src/rows.rs` (`plain`, `fact`, `add`, `link`, `item`, `searching`, puis `known_and_nearby` et `clear` pour une page tirée du système), chaque dropdown, choix segmenté, dialogue, choix de fichier (`pick_file`) et champ secret de `settings/src/controls.rs` (deux ou trois options courtes côte à côte, jamais un dropdown de deux), chaque interrupteur de `settings/src/toggle.rs` (`command` pour un réglage de la commande `fuze`). Une page n'ajoute que ce qu'elle fait au bout d'une ligne.
- Deux pages qui montrent la même chose (des réseaux, des appareils, des apps) prennent le même composant, les mêmes titres de section et les mêmes états. Un rôle nouveau devient d'abord un composant partagé, avec le lint qui refuse sa copie ; jamais une construction locale dans la page qui en a besoin.
- Aucun dégradé (fond, halo, bouton). Pas de cyan.
- Surfaces en duotone, couleur réservée à l’accent choisi dans Apparence ; contraste WCAG, dans les deux modes : ratios dans `themes/contrast.toml`, vérifiés par `fuze theme check` et par les tests. Une nouvelle paire texte/fond utilisée dans l'interface s'ajoute à `themes/contrast.toml` dans le même commit.
- Exception : les trois boutons des fenêtres peuvent être rouges, jaunes et verts, au choix dans Réglages. Leur contraste reste vérifié ; le monochrome reste le défaut.
- Polices : uniquement sous licence redistribuable (OFL ou équivalent). SF Pro, SF Mono et New York d'Apple sont interdites, un lint refuse leurs noms.
- Aucune palette communautaire (Catppuccin et ses variantes Mocha ou Latte, Nord, Gruvbox, Tokyo Night, Rosé Pine…). Les palettes de `themes/` sont dessinées pour le projet, et un lint refuse les noms connus.
- Pas de texte d'accroche ni d'explication superflue à l'écran.

## Tests et garde-fous

- Mettre en place son poste (Mac, Linux, Windows avec WSL) : `docs/dev.md`.
- La VM sert aux essais à la main, par un humain (ADR 0045) : `tools/vm build` (une fois), `tools/vm start` (`--window` pour l'utiliser), `tools/vm ssh '<commande>'`, `tools/vm shot`. `tools/vm reset` repart d'une image propre.
- Une IA ne lance ni la VM ni ses tests (`tools/vm`, `test/vm.d`), ne prend pas de capture et n'écrit pas de nouveau test d'acceptation : c'est lent, et un essai fait par une IA ne vaut pas un essai humain. Un test de `test/vm.d` qu'un changement rend faux se corrige ou se supprime dans le même commit, sans être lancé.
- Un worktree partage le `build/` du dépôt principal (hook `post-checkout`) : un seul dépôt de paquets, une seule VM. Le Rust se compile dans le `target/` de chaque checkout, sinon un test exécuterait le binaire d'un autre worktree. Deux worktrees ne lancent donc pas la VM en même temps.
- Chaque commande de `tools/vm` qui pilote la VM attend son tour (`build/vm.lock`). Une suite de commandes VM passe par `tools/vm session -- <commande>`.
- Tester un paquet : `tools/vm deploy` reconstruit `fuze` et l'installe dans la VM avec pacman, comme sur une vraie machine. `tools/vm test` lance les tests d'acceptation (`test/vm.d/*-test.sh`) : vraie session, vraies touches injectées par QMP (`tools/vm key`).
- `test/all` (et donc le hook) vérifie aussi que la config Hyprland livrée passe `Hyprland --verify-config` avec les vrais réglages, dans la machine de build.

- `test/all` lance tous les tests. Le hook `pre-commit` l'exécute : un commit qui casse une règle est refusé.
- Les hooks (`.githooks`) s'activent au premier lancement d'un outil de `tools/`. Sans attendre : `git config core.hooksPath .githooks`. Le hook `commit-msg` refuse un message hors format.
- Un test vérifie un invariant, pas un instantané. On teste le vrai code avec des binaires simulés dans le `PATH` et un `$HOME` temporaire.
- Nouvelle règle de dépôt : un fichier dans `test/lint.d/`, pas seulement une phrase ici.

## Git

- Branche `main` stable, travail sur des branches. Commits atomiques, un seul sujet, format Conventional Commits avec le dossier en scope : `feat(shell): …`, `fix(mac): …`.
- Une décision structurante = un ADR dans `docs/decisions/NNNN-titre.md` (contexte, décision, conséquences), dans le même commit que le code qu'elle justifie.
- Licence : PolyForm Noncommercial 1.0.0 (`LICENSE`, ADR 0067). Le code source est disponible ; ne jamais présenter Fuze OS comme open source. L'usage commercial est réservé au titulaire, et chaque contribution lui en accorde le droit (`CONTRIBUTING.md`). Notre code n'intègre ni ne lie de code GPL, qui interdit cette restriction. Installer des paquets GPL à côté (noyau, outils) ne pose pas de problème. QEMU patché dans `mac/` est un dérivé GPL : ses patches restent sous GPL 2.

## Travailler à plusieurs

Plusieurs personnes et leurs IA écrivent dans ce dépôt. Ce qui suit protège le projet d'un code qui s'accumule sans marcher.

- Une branche par sujet, nommée `<prénom>/<sujet>`, passe par une pull request, que son auteur fusionne dans `main` quand `test/all` est vert. Il n'y a pas de CI hébergée (ADR 0022) : le hook `pre-push` relance `test/all` et vérifie chaque commit poussé. Une PR se fusionne en local (`git merge`, puis `git push`), jamais par le bouton de GitHub, pour que ce hook passe.
- Avant de commencer : `git pull --rebase`. Avant de pousser : de nouveau. Un sujet qui touche le travail d'un autre se coordonne avec lui avant d'écrire, pas au moment du conflit.
- Une PR est finie quand `test/all` est vert et que sa description dit ce qui a été essayé à la main, ou « non essayé ». Le comportement visible s'essaie à la main, sur une vraie machine ou dans la VM, par un humain.
- Une IA ne pousse que ce qui passe `test/all`. « Ça devrait marcher » n'est pas un état : ce qui n'a pas été essayé à la main se dit dans la PR.
- Rien qui n'ait été demandé : pas de réglage « au cas où », pas d'option sans panneau ni test, pas de repli silencieux qui cache une panne, pas de couche de compatibilité pour un code qui n'a pas encore d'utilisateur.
- Chercher avant d'écrire : un module, une commande `fuze`, un helper de test existe peut-être déjà. Deux implémentations de la même chose sont refusées en revue.
- Le code suit l'architecture en place, sinon il sera réécrit : config par la commande `fuze` (ADR 0011), valeurs visuelles dans `themes/`, logique QML dans des `.js` testés, une sous-commande Rust dès qu'un script dépasse une page. Un nouveau dossier, une nouvelle dépendance (crate, paquet, module QML), un nouveau format de fichier ou un nouveau service s'accordent avec le mainteneur dans une issue **avant** d'écrire, puis s'écrivent avec leur ADR.
- Un bug se corrige à la source, avec le test qui le reproduit. Un contournement propre à une app ou à un écran est refusé.
- Jamais de `--no-verify`. Un hook qui bloque à tort se corrige dans `test/`, dans le même commit.

## Pour une IA : le code le plus court qui marche

Personne ne repasse derrière pour faire le ménage. Ce qui suit est vérifié par les tests et par la revue ; un écart est refusé, pas corrigé après coup.

- **Lire avant d'écrire.** Toute l'issue, le code qu'elle touche, et ce qui existe déjà (`git grep`). Réutiliser un module, une commande `fuze` ou un helper de test plutôt que d'en écrire un autre.
- **Le diff le plus court.** Pas d'abstraction pour un seul cas, pas de paramètre ni d'option que rien n'utilise, pas de « au cas où », pas de repli silencieux, pas de vérification de ce qui ne peut pas arriver. Supprimer vaut mieux qu'ajouter.
- **Toucher seulement le sujet.** Pas de reformatage, de renommage ni de « nettoyage » à côté. Ce qui semble mort ailleurs se signale dans la PR, sans y toucher.
- **Un test ne se modifie pas pour passer.** Un test qui casse dit un vrai problème, ou une règle qui a changé : la PR dit lequel.
- **Avant de rendre la main :** `test/all` vert, puis relire `git diff` ligne par ligne et retirer chaque ligne que le sujet n'exige pas.

Ce que les tests refusent tout seuls (`test/lint.d/`) :

| Règle | Fichier |
|---|---|
| Une fonction exportée d'un `.js` du shell que seul son test utilise | `dead-code.sh` |
| Un commentaire qui paraphrase le code, du code commenté | `comments.sh` |
| Un fichier de plus de 500 lignes (60 pour un script de `bin/`) ; les quelques fichiers déjà plus longs ne grandissent plus | `size.sh` |
| Une crate, un paquet, un service, un dossier racine ou un format de fichier nouveau sans son ADR dans la même modification | `decisions.sh` |
| Une marque laissée par un assistant ou un outil | `tool-marks.sh` |
| Une valeur visuelle hors de `themes/`, une taille de texte hors de l'échelle, un `TODO` sans issue | `design-tokens.sh`, `type-scale.sh`, `todo.sh` |
| Un survol ou un champ texte dessiné hors de son composant | `one-control.sh` |
| Une ligne de Réglages construite hors de `rows.rs`, un état de connexion écrit à la main | `settings-rows.sh` |
| Un dropdown ou un dialogue de Réglages hors de `controls.rs` | `controls.sh` |

