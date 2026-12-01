# 0033 Le lanceur Mac possède sa VM et embarque ses dépendances

Date : 07/10/2026

## Contexte

Il fallait une app indépendante du dépôt. Le lanceur de l’ADR 0013 ne possédait que l’affichage : `tools/vm` lançait QEMU, et Homebrew fournissait les bibliothèques. Il a été décidé le 07/10 de réaliser l’autonomie et de vérifier les optimisations du runtime.

## Décision

- `mac/bundle` embarque QEMU, `qemu-img`, la fermeture transitive de leurs bibliothèques et de celles du lanceur, ainsi que le noyau, l’initramfs et une image de base. Les chemins Mach-O sont réécrits vers `Contents/Frameworks`, puis chaque binaire est signé ; QEMU reçoit l’autorisation Hypervisor. `--dev` garde un bundle léger pour `tools/vm mac`.
- Le logo complet sans ® et la tête seule deviennent les sources communes dans `$FUZE_PATH/brand/`. L’icône ICNS du bundle est générée depuis cette tête et les tokens du thème ; aucun dessin ni couleur n’est recopié dans le lanceur. La génération utilise le chargeur Rust de configuration et librsvg déjà présents dans la machine de build, puis les outils macOS `sips` et `iconutil`.
- Sans argument, l’app crée un disque personnel de 64 Gio à allocation progressive dans `~/Library/Application Support/Fuze`. Un clone APFS indépendant conserve les blocs de l’image après déplacement ou remplacement de l’app. Sur un autre système de fichiers, une copie indépendante donne la même propriété. La création se fait dans un fichier temporaire, renommé seulement quand il est complet. Le disque personnel ne référence jamais l’image de l’app comme backing file.
- L’app lance QEMU avec HVF, le GICv3 de la plateforme et notre affichage D-Bus/IOSurface. Elle garde un verrou exclusif sur son répertoire. Après une interruption du lanceur, elle rejoint son QEMU resté vivant. Quitter demande l’arrêt ACPI, attend la fin du processus et conserve la fenêtre si l’arrêt n’aboutit pas. Éteindre Linux ferme l’app ; redémarrer Linux garde la même VM.
- Les images VM possèdent un drop-in logind qui accepte le bouton ACPI de QEMU comme une demande d’arrêt. La règle du PC qui ignore le bouton physique au réveil reste en place sur les installations natives.
- Les capacités CPU et RAM proposées par défaut se calculent depuis le Mac : au plus 6 vCPU et 6 Gio, sans dépasser la moitié des ressources de l’hôte, avec un minimum de 1 vCPU et 1 Gio. Les 8 sorties virtuelles servent le branchement à chaud prévu par l’ADR 0013.
- Le son utilise CoreAudio et une sortie HDA, sans ouvrir le microphone. Aucune redirection SSH ni aucun partage du dépôt n’est créé.
- Ctrl + Option + Échap reste réservé au Mac : l’app relâche les touches, rend les raccourcis globaux et se masque, même quand l’invité est bloqué. Sans permission Accessibilité, elle ne coupe pas les raccourcis globaux du Mac.
- `tools/image/build --app` prépare une image séparée, avec un instantané local des paquets Fuze. Elle n’embarque ni clé SSH personnelle, ni privilèges sans mot de passe du banc de test, ni surcharge qui désactive le verrouillage. Le groupe administrateur `wheel` utilise sudo avec authentification par mot de passe.
- L’image de base est compressée et les archives téléchargées par pacman sont retirées. Sa construction demande 20 Gio libres, utilise un fichier temporaire dans la machine de build, compressé si son système de fichiers est btrfs, puis libère la racine de construction avant la conversion. Le noyau, l’initramfs et le disque ne remplacent la précédente image qu’une fois tous prêts. Le seuil réduit à 12 Gio a été abandonné après un épuisement de l’espace avec les paquets du bureau actuel.
- VirGL vérifie et alloue les textures multisample par les fonctions disponibles. OpenGL 4.1 possède `glTexImage2DMultisample` sans posséder le stockage multisample immuable : cette différence ne doit pas masquer les formats utilisables ni appeler une fonction absente.

## Conséquences

- Cible : Mac Apple Silicon. Le lanceur demande macOS 26 ; le bundle déclare aussi le minimum réel de ses bibliothèques, s’il est plus élevé. Le runtime et ses dépendances sont compilés depuis les sources pour macOS 26 (ADR 0035). Les cibles Linux ne changent pas.
- L’app est autonome, mais l’image reste celle du prototype avec le compte `dev` et le mot de passe `dev`. La création du premier compte, le dépôt public de paquets et la distribution signée/notarisée restent à faire. Un bundle local n’est pas une version publique.
- Une mise à jour du bundle ne remplace jamais le disque personnel ni son noyau avec les fichiers d’un autre disque. Le paquet du noyau est exclu des mises à jour dans cette image : le noyau externe et ses modules devront évoluer ensemble dans le futur mécanisme de distribution.
- `test/all` exerce le vrai pilote OpenGL lorsque le runtime existe. Lorsqu’un bundle autonome existe, il est déplacé dans un répertoire temporaire : vérification des signatures et des dépendances, démarrage, image IOSurface, refus d’un deuxième propriétaire, arrêt ACPI et conservation du disque lors d’un second démarrage. La capture est conservée dans `build/standalone.png`.

## Vérification du 07/10/2026

Sur un Mac M4 Max, 36 Gio, macOS 27 : `test/all` passe avec le bundle reconstruit depuis une nouvelle image. Le test du bundle déplacé atteint le compositeur, récupère le même QEMU après interruption du propriétaire, puis vérifie deux arrêts propres et la conservation du disque. Capture du bureau lue. Le lancement graphique sur trois écrans et Ctrl + Option + Échap ont aussi été vérifiés.

Après la canonisation du logo, le paquet et l’image ont été reconstruits. La capture du bureau confirme l’absence du ®. L’icône renvoyée par `NSWorkspace` a été lue dans `build/Finder-icon.png` ; le test du bundle vérifie aussi sa déclaration et sa représentation Retina. Le lint `brand.sh` refuse une seconde source SVG pour l’une des deux formes du logo.

Avec 4 vCPU, 4 Gio et une sortie 1280 × 720, QEMU en fonctionnement consomme au repos 0,67 % d’un cœur sur cinq secondes et 2 285 Mio de mémoire physique. Ce relevé ne mesure ni la fluidité sous charge ni un gain face à un autre lanceur. Sur le même pilote, la capacité multisample RGBA8 passe de 0 à 1 ; les allocations réelles 2× et 4× réussissent sans erreur OpenGL. Le bundle complet occupe environ 2,3 Gio.
