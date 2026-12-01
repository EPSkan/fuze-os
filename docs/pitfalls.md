# Pièges déjà payés

Faits vérifiés sur nos machines. Chacun a coûté du temps une fois.

## Hyprland (config Lua `hl.*`)

- `hyprctl keyword` est refusé avec la config Lua.
- `hyprctl reload` ne relit pas les modules Lua : `package.loaded` les garde en cache. Redémarrer la session, ou vider le cache du module modifié.
- Valider chaque fichier avec `luac -p` avant de recharger : une erreur de syntaxe fait passer Hyprland en mode secours.
- `misc:disable_autoreload = true` : sinon un `git checkout` qui réécrit la config déclenche un rechargement à mi-chemin et le mode secours.
- `hl.monitor.transform` demande un entier Lua : diviser les degrés avec `// 90`, pas `/ 90`. Les transformations 4 à 7 reflètent l'image ; une rotation simple utilise seulement 0 à 3.
- Hyprland 0.56.2 peut planter à la sortie de `--verify-config` si un événement de configuration crée un timer. Sans écran actif ni écran désactivé par notre gestion du capot, aucune réconciliation n'est nécessaire.
- La description exposée par `hl.get_monitors()` est abrégée. Pour retrouver une règle enregistrée avec la description complète, résoudre son sélecteur `desc:` avec `hl.get_monitor()`.

## Matériel

- Capot : ne jamais relire `/proc/acpi/button/lid` après un événement. L'état lu peut être en retard sur l'événement.
- Capot fermé : réévaluer aussi les branchements et changements de mode. Un écran sans mode utilisable, une recopie ou la sortie `FALLBACK` ne remplace pas l'écran interne. À la réouverture ou au retrait du dernier écran externe, restaurer sa règle complète, sans réactiver un écran désactivé par l'utilisateur. Les tests en VM simulent le contact du capot ; ils ne valident pas la reprise matérielle du PC AMD de test.
- Un EDID cassé (taille physique nulle, vu sur un HG560T34) fausse le calcul d'échelle. Sans dimensions fiables, l'échelle vise un petit côté logique de 1080 pixels, parmi les échelles nettes du mode : 3840×2400 donne 2×. Une règle utilisateur partielle conserve ce calcul ; une échelle explicite reste prioritaire.
- Un projecteur ou une TV annonce souvent une taille physique géante (1600 × 900 mm) : la densité donnerait 1× et une interface minuscule en 4K, lue de loin. Au-delà de 560 mm de petit côté (une dalle 16:9 de 45 pouces), l'échelle vise aussi le petit côté logique de 1080 pixels.
- Deux écrans dont la description complète est identique se règlent par connecteur. Une règle ainsi enregistrée doit garder cette identité quand l'autre écran disparaît ; sinon Réglages affiche les défauts et une nouvelle édition crée une règle de description qui touche les deux écrans. Un écran identifiable conserve sa règle de description lorsqu'il change de port. Sans identité matérielle distincte, suivre individuellement deux écrans identiques à travers un changement de dock reste impossible.
- Une mise en veille automatique a causé quatre « plantages » en août 2026 sur le PC AMD de test : au réveil, les écrans restaient éteints et rien ne les rallumait. Corrigé par l'allumage des écrans au réveil (ADR 0050). La règle « pas de veille sur minuteur » qui le contournait est levée (ADR 0053).
- PC AMD de test (Ryzen 7 7730U) : après une longue veille, Power rallume le voyant mais ni l'écran ni les ventilateurs, puis il faut forcer l'arrêt. Le journal du 06/10/2026 montre une reprise à 17:10:45 après cinq jours de veille, puis `systemctl suspend` à 17:10:46. Le raccourci Power des anciens dotfiles restait actif sous le verrou (`locked = true`) et demandait une nouvelle veille. Distinguer ce réendormissement d'un blocage matériel : le réveil physique de Fuze reste à valider.
- Le même jour à 20:14:55, un appui Power appelle `systemctl suspend` dans `session-3.scope`. La reprise à 20:15:01 signale une erreur ACPI sur `\_SB.PCI0.GPP4.RTL8`, puis le journal finit après un autre appui Power ; un nouveau démarrage suit à 20:16:42. Le journal ne permet pas d'attribuer le redémarrage à cette erreur ACPI.
- Sur ce PC, Mesa 26.2.4 utilise réellement le GPU AMD intégré (`radeonsi`, Renoir) en OpenGL et RADV en Vulkan, vérifié le 06/10/2026 depuis un environnement Arch isolé sous le noyau CachyOS 7.2.2-1. `fuze-hw-internal-display` détecte `eDP-1`, `fuze-hw-backlight` détecte le rétroéclairage. Ces contrôles ne valident ni un démarrage natif de Fuze, ni la reprise `s2idle`.

## Scratchpads (mesuré sur le PC AMD de test, Hyprland 0.56)

- Attacher une fenêtre doit conserver son adresse et le nom du pad avant de recharger Hyprland : la réponse au rechargement peut précéder l'application des règles, et le focus peut changer entre-temps. Relire la fenêtre active déplace parfois une autre app ou laisse la fenêtre hors du pad.
- Une règle de fenêtre qui envoie l'app dans son pad doit porter `workspace = "special:<pad> silent"`. Sans elle, l'app s'ouvre sur le bureau courant, le pad reste vide et le toggle suivant relance une deuxième instance.
- Règle combinant `float`, `size` et `center` matchée sur le workspace : seul `float` s'applique, le reste est ignoré sans erreur. Matcher sur la classe.
- `size` accepte des expressions (`monitor_w*0.82`), pas des pourcentages.
- Les propriétés `win.size` et `win.at` s'écrivent sans erreur et ne font rien : passer par les dispatchers.
- Pour réagir à l'ouverture d'un pad, écouter `window.active` : `workspace.special_active` arrive avant que la fenêtre soit rattachée.
- `width`/`height` d'un moniteur sont en pixels physiques, `x`/`y` en logique : diviser par `scale`.
- Recentrer un pad à chaque prise de focus provoque des reconfigurations en boucle : seulement quand il change d'écran.
- Le dispatcher `center` d'origine déplace la fenêtre sans mettre à jour la position que garde l'algorithme flottant : la sortie de plein écran la renvoie à l'ancienne (`center-position.patch`). Cette restauration reprend aussi la position d'un glissé : un pad se recentre sur `window.fullscreen`, émis après elle. Un glissé sort aussi du plein écran, mais aucun événement n'annonce sa fin : le pad se recentre à sa prochaine ouverture.
- Déplacer une fenêtre Chromium vers un autre écran la fait démapper : Chromium 128+ ferme alors **toutes** ses fenêtres. Rester sur le même écran.
- `hl.dsp.window.float` ne lit que `action` (`on`, `off`, `toggle`). Tout autre champ est ignoré sans erreur et l'appel bascule l'état.
- Ordre : déplacer, puis détuiler. Dans l'autre sens, le déplacement refait flotter la fenêtre.

## Shell (Quickshell 0.3)

- Le moteur JavaScript de Qt refuse la décomposition d'objet (`{ ...x }`) dans un `.js`, que Node accepte : les tests unitaires passent et le shell ne se charge plus. `Object.assign`. Un lint le vérifie.
- Un élément centré par `anchors` se pose sur un pixel entier. Dans un conteneur qui grandit en animation, il avance d'un pixel à la fois et tremble. Un lint demande `anchors.alignWhenCentered` partout où un QML anime une taille.
- `Shape.boundingRect` décentrait des marques jusqu'à un dixième de leur taille (Ghostty, Discord). `Icon` centre sur le `box` de chaque glyphe, vérifié par un test du cli.
- GTK pose ses widgets sur des pixels entiers : une `transition` sur `min-height` refait la mise en page à chaque image, la ligne entière tremble. Grossir par `transform`, un test du cli refuse toute transition sur une taille.
- `PathSvg` lit les drapeaux d'arc collés (`0 01-4.2`) de travers : la marque sort déchirée. Un test les refuse dans `glyphs.js`.
- Une liste de `Repeater` reconstruite pendant un appui détruit la `MouseArea` pressée : le relâchement n'arrive jamais. Garder le modèle fixe pendant un glissé.
- Mesurer le pointeur sur un élément dont la taille dépend du pointeur (agrandissement du Dock) boucle (`polish() loop`) : mesurer sur un élément de taille fixe.
- `drag` est une propriété de `MouseArea` : un `id: drag` est masqué à l'intérieur.

## Ghostty

- Un caractère de la zone d'usage privé (ou tout « symbole ») est réduit pour tenir dans sa case : des glyphes qui doivent se toucher laissent un trait entre les cases. Une lettre n'est pas réduite.
- Une instance déjà lancée ne voit pas une police installée après son démarrage, même après SIGUSR2 : une nouvelle fenêtre passe par la même instance. Quitter toutes les fenêtres.
- Ghostty compte un point pour un pixel (72 points par pouce), GTK et Qt 4/3 de pixel.
- Ghostty relit sa config sur SIGUSR2, sans se fermer.
- Ghostty est une fenêtre GTK 4 : la feuille GTK de l'utilisateur peint déjà son fond. Avec `background-opacity` en plus, deux voiles s'empilent (0,8 sur 0,8 donne 0,96). Translucide, Ghostty passe à 0 et laisse la vitre à GTK.

## Banc de test

- Restaurer les délais d'inactivité par `fuze config set` : réécrire le TOML après un reset laisse le dernier délai chargé dans le shell et peut verrouiller la VM au milieu des tests suivants.
- Installer dans un répertoire du Btrfs hôte fait voir ce Btrfs à `findmnt /` et déclenche Snapper sur un dossier qui n'est pas un sous-volume. Monter le système de fichiers de l'image pendant l'installation.
- Un overlay copié depuis le dépôt ne doit pas garder les propriétaires du développeur : `sudo` refuse alors `/etc/sudoers.d`. Créer aussi `.config` comme l'utilisateur, pas seulement son sous-dossier ; sinon `fuze appearance` ne peut pas écrire ses thèmes.
- Le partage de fichiers d'OrbStack garde un cache d'environ une seconde : un fichier modifié sur le Mac et lu tout de suite dans la machine `fuze-dev` peut arriver tronqué ou ancien (rustfmt a vu des fichiers coupés en plein milieu). `tools/cargo` attend une seconde avant de lancer cargo.
- Le noyau d'Arch Linux ARM n'a pas de module `virtio_snd` : la VM de test prend une carte Intel HDA pour avoir une sortie audio.
- `uwsm app` lancé depuis SSH reste au premier plan : passer par `hyprctl dispatch` pour démarrer une app dans la session.
- `tools/vm deploy` met tout le système à jour (`-Syu`, jamais `-Sy` seul : une mise à jour partielle a laissé mesa sans son libLLVM et le shell sans OpenGL). Il pose `IgnorePkg` pour le noyau dans la VM, ce qui vaut aussi pour `fuze update` : QEMU démarre celui de `build/`, et un noyau plus récent sur le disque emporterait les modules de celui qui tourne (plus de `uinput`, `zram`, `hci_vhci`). Le noyau change avec `tools/vm build`.
- `tools/vm key` prend les noms de touches de QEMU : `shift` et `ctrl` pour les touches de gauche, `shift_r` et `ctrl_r` pour celles de droite. `shift_l` ou `ctrl_l` n'existent pas, et QEMU ignore la touche sans rien dire.

## Hyprland

- **Never change the config through `hyprctl dispatch "hl.config({...})"`.** Turning blur on that way
  froze Hyprland (futex wait, the IPC no longer answers) on 03/10/2026; only a session restart
  brought it back. Change the settings file and let `fuze config set` reload Hyprland.

## Bluetooth

- BlueZ ne garde jamais `Powered` et allume chaque adaptateur à son démarrage (`AutoEnable`) : un Bluetooth éteint revenait allumé au démarrage suivant. L'état est le blocage logiciel rfkill, que systemd-rfkill sauve et restaure. BlueZ rallume l'adaptateur tout seul quand le blocage se lève.

## Relevé chez d'autres bureaux Hyprland et Quickshell

Ce qui nous touche :

- Bluetooth éteint, rallumé au démarrage suivant : BlueZ ne garde jamais `Powered`. Reproduit dans la VM, corrigé par le blocage rfkill.
- Changer une option du clavier (vitesse de répétition) fait recompiler la carte du clavier par Hyprland, qui repart de la première disposition. Un `hyprctl reload` seul, ou un autre réglage, la garde. Reproduit dans la VM.
- Capot fermé (ADR 0050) : logind met en veille, et la session tient un *delay inhibitor* (`fuze session guard`) jusqu'au verrou. Ce n'est qu'un minuteur : logind dort au bout de `InhibitDelayMaxSec` (5 s), verrouillé ou non ; le verrou est donc aussi demandé dès que le capot se ferme (`monitors.lua`). Au réveil, Hyprland garde les écrans comme avant la veille, éteints s'ils l'étaient, et ouvrir le capot n'est pas une entrée : la garde les rallume.
- Pour `fuze update` : la mise à jour de systemd relance les gestionnaires de session en pleine transaction et peut tuer un pacman lancé dans la session ; un instantané annoncé n'est pas un instantané pris ; après un changement de dépôt, `pacman -Sy` garde l'ancienne base.
- Un écran éteint au démarrage donne un EDID sans mode : Hyprland l'allume en 0x0 et il reste noir une fois rallumé, aucun branchement n'étant signalé. Matériel réel seulement.
- Une sortie recopiée n'apparaît pas dans `hyprctl monitors`, seulement dans `hyprctl monitors all` : un outil qui lit la première liste la prend pour débranchée. Hyprland ignore sans rien dire la recopie d'une recopie ou de soi-même.
- Démarrage : depuis le noyau 7.1, l'initramfs se décompresse en parallèle de `/init`, et plymouthd peut mourir avant d'afficher quoi que ce soit. Plymouth dimensionne sa fenêtre sur les écrans présents à son démarrage : un écran branché tard reçoit l'invite décentrée. Ni l'un ni l'autre ne se voit dans la VM.
- Pression mémoire : sans swap, sans zram et sans systemd-oomd (l'état de l'image), le noyau ne tue qu'après une allocation ratée, et la machine rame jusque-là. Hyprland peut alors mourir d'un SIGBUS. La parade : oomd, avec `app.slice` pour seul candidat. Retenu dans l'ADR 0024.
- Navigateur sans trousseau : sur Hyprland, le magasin de secrets du portail échoue (`os_crypt.portal.prev_init_success: false` dans le `Local State` de Brave), et Brave retombe sur le magasin « basic », chiffré avec une clé fixe. Un navigateur qui change de magasin d'un démarrage à l'autre ne déchiffre plus ses cookies et déconnecte l'utilisateur de partout. Voir l'ADR 0025.
- Disque chiffré : le hook `plymouth` copie `/etc/vconsole.conf` dans l'initramfs, et Plymouth applique sa disposition à l'invite LUKS. Une disposition non latine rend la phrase de passe impossible à taper. Corrigé par le hook `fuze-keyboard`, qui la laisse hors de l'image.
- GPU AMD : aucun pilote Vulkan dans l'image. La VRR activée par défaut a dû être retirée ailleurs : ne pas l'activer d'office. Noté pour le PC AMD.
- Sur du vrai matériel, un écran éteint (DPMS) disparaît de `Quickshell.screens` puis revient, comme un écran débranché : un shell qui recrée ses surfaces à chaque retour peut rallumer l'écran en boucle, et des surfaces perdues au retour laissent un écran sans barre ni fond. Dans la VM, l'écran reste dans la liste et barre et fond survivent à un cycle éteint-allumé. À vérifier sur le PC AMD de test.

Vérifié, ne nous touche pas :

- Déplacer un écran dans la disposition laisse ses surfaces à l'ancienne place : chez nous, barre et fond suivent l'écran.
- Les dialogues de fichiers du portail s'ouvrent sur le bureau où le portail a démarré : nos portails démarrent par D-Bus, pas par Hyprland, et le dialogue s'ouvre sur le bureau actif.
- Un shell qui interroge l'état en boucle sur un bureau au repos : 7 processus créés en 20 s au repos, en comptant la mesure elle-même.
- Le démarrage attend le réseau : seule la synchronisation des clés d'Arch dépend de `network-online.target`, et la session est prête en 2,5 s.
- Changer de sortie son laisse ce qui joue sur l'ancienne : chez nous, WirePlumber déplace le flux qui suit la sortie par défaut, dans les deux sens (vérifié avec une sortie virtuelle et `fuze sound use`).
- Le curseur dessiné dans les captures quand Hyprland le compose lui-même : absent de nos captures, au-dessus du bureau comme d'une fenêtre.
- Un écran éteint qui ne se rallume pas à une touche : chez nous, toute touche le rallume, Maj ou Ctrl seules comprises, verrouillé ou non.
- Le fond d'écran à redessiner après le déverrouillage : présent à la capture qui suit le déverrouillage.
- Le menu de la zone de notification qui gèle le shell sur Hyprland : pas de zone de notification.
- PipeWire redémarré sous le shell : Quickshell signale l'erreur de connexion puis se reconnecte. Un volume changé ensuite s'affiche dans l'île.
- Un écran branché puis débranché pendant le verrou : le verrou tient, le shell garde son PID, le mot de passe déverrouille.
- La demande polkit qu'on ferme : seule Échap la ferme chez nous, et elle annule la demande (`cancelAuthenticationRequest`).
- PAM bloqué sur « authenticating » dans un fils de fork : Quickshell lance PAM dans un sous-processus à lui.
