# 0062 La voix de Fuze aux événements du bureau

Date : 25/11/2026.

## Contexte

Le 25/11/2026, le mainteneur demande l'OS « le plus drôle possible », avec « tous les mèmes, audio, etc. » de Fuze III. Jusqu'ici l'OS n'a qu'un son, le jingle d'ouverture de session (ADR 0060). Les fans citent ses répliques de mémoire : sa voix est ce qu'ils reconnaissent le plus vite, après son visage.

## Décision

- Vingt-huit événements du bureau ont un son : notification affichée, capture d'écran, corbeille vidée, verrouillage, mise en veille, mot de passe refusé, déconnexion, redémarrage, extinction, début et fin de `fuze update` et son échec, clé USB branchée, batterie sous 10 % en décharge, sortie de veille, app installée puis désinstallée depuis le menu Apps, dialogue de Réglages qui supprime quelque chose, réseau Wi-Fi rejoint ou qui refuse le mot de passe, Wi-Fi coupé, appareil Bluetooth connecté ou Bluetooth coupé, profil d'énergie Performances choisi, volume monté à 100 %, première session d'un compte (après le jingle, une seule fois : `$XDG_STATE_HOME/fuze/welcomed`), commande cachée `fuze didier`, « Objectivement » choisi dans le lanceur. Chacun est une réplique de Fuze, découpée dans une de ses vidéos (`yt-dlp`, puis `ffmpeg` : mono, gain jusqu'à -16 LUFS et limiteur à -2 dB de crête, Ogg Vorbis comme `login.ogg`), une à trois secondes. Aucune voix générée.
- `fuze sound play <événement>` joue `sounds/<événement>.ogg` par `pw-play`, la liste des événements est fermée (un nom inconnu est refusé). Le shell, `fuze-screenshot`, `fuze session`, `fuze update` et `fuze apps install` et `remove`, `fuze network connect` et `wifi`, `fuze bluetooth connect` et `power`, et les dialogues destructifs de Réglages (`controls::confirm`) l'appellent ; aucun ne lit le fichier lui-même. Le shell voit une clé par `udevadm monitor` (un disque entier ajouté sous un port USB), la batterie par UPower et le volume par PipeWire (au passage à 100 %, pas au démarrage), une seule fois par session et non par écran ; `fuze session guard` entend la sortie de veille.
- `sound.effects` (vrai par défaut) coupe tous ces sons d'un coup, dans Réglages > Son. Un seul interrupteur : choisir son par son serait un réglage que personne n'a demandé.
- Mise en veille, déconnexion, redémarrage et extinction attendent la fin de leur réplique, sinon elle serait coupée ; un son qui ne peut pas jouer est signalé et ne retient jamais l'extinction. `fuze update` lancé par SSH finit de même sans son ; sa première réplique joue pendant les premières étapes, sans les retarder, et finit avant la dernière.
- Pas de thème de sons freedesktop : aucune app de la base n'en joue aujourd'hui, la commande suffit.

## Conséquences

- Les extraits sont la voix de Fuze III : ils ne sont pas sous la licence du code (`THIRD_PARTY_NOTICES.md`, qui cite la vidéo de chacun), et l'OS ne se distribue qu'avec son accord, comme ses photos (ADR 0061).
- Un test refuse un événement sans son fichier (`cli/src/sound.rs`).
- Ne pas déranger coupe aussi le son des notifications, puisqu'elles ne s'affichent pas.
