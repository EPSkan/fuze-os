# 0034 : Préparation et contrôle du lanceur Mac

## Contexte

Le démarrage plein écran sur tous les écrans empêche de retrouver le Mac si Linux ne démarre pas. Les ressources et les écrans doivent pouvoir se choisir dans une interface et les services de Linux doivent être accessibles depuis le Mac.

## Décision

Le lanceur dispose d'une fenêtre native de préparation et de réglages, accessible depuis la barre de menus. Il commence sur un seul écran, enregistre les écrans par leur UUID matériel et permet de modifier leur sélection pendant l'utilisation. Une déconnexion ne supprime pas le choix enregistré. Pendant une session, chaque écran conserve sa sortie virtuelle quand un autre écran est retiré, afin de préserver ses espaces de travail.

Les ressources sont préconfigurées à partir du processeur et de la mémoire du Mac, et leurs modifications s’appliquent au démarrage suivant. Le réseau utilise la traduction d’adresses de QEMU, sans installation privilégiée. Le lien existant annonce les services TCP Linux non privilégiés. Le lanceur les partage automatiquement sur la boucle locale du Mac, au même numéro si disponible, sinon à un numéro libre affiché dans les réglages. Les services liés uniquement à la boucle locale Linux passent par un relais Rust dans le processus du lien. Une modification QMP échouée restaure les redirections précédentes et affiche son erreur. Linux joint les services du Mac par le nom mac.fuze, alias de la passerelle QEMU. Aucun port réseau n’est demandé pendant la préparation et aucune redirection UDP automatique n’est déduite des sockets des applications.

Ces préférences propres à l'hôte sont un fichier plist privé, lu et écrit par Foundation. Elles ne configurent pas les réglages Linux, qui restent gérés par la commande `fuze`.

La disposition reçue du Mac passe par l’API `fuze.monitors.host` du compositeur et reste en mémoire. Le recalcul automatique de densité respecte ces sorties ; il reprend quand le Mac les libère. Une recharge de configuration réapplique la disposition par le lien existant, sans écrire de surcharge utilisateur.

Les commandes natives pour revenir au Mac, minimiser, ouvrir les réglages et quitter restent disponibles pendant le démarrage et l'utilisation. Un arrêt bloqué propose explicitement un arrêt forcé.

La préparation et les réglages se placent sur un écran sélectionné. Un redémarrage de Linux conserve les réglages ouverts, efface les anciennes images du bureau et réapplique la disposition du Mac. Ctrl + Option + Échap fonctionne dès l’ouverture du lanceur, avant la connexion à QEMU et sans permission Accessibilité.

Le chargeur partagé affiche uniquement la tête canonique et un petit anneau dont l'arc se raccourcit et s'allonge. `packaging/boot-assets` produit les mêmes images pour Plymouth et le lanceur à partir des tokens du thème. Plymouth centre une instance sur chaque écran, y compris quand leurs tailles diffèrent. La désactivation des animations utilise un arc fixe ; le lanceur respecte aussi le réglage de mouvement réduit de macOS.

Plymouth conserve sa dernière image quand il libère le GPU pour le compositeur. Le lanceur garde une fenêtre normale pendant le démarrage et n'affiche chaque sortie Linux qu'après l'annonce de son premier rendu du fond du bureau et la réception de ses pixels. La suppression d'une sortie efface son annonce pour attendre un nouveau rendu lors de sa réactivation. Les messages de démarrage de la session restent dans le journal.

## Conséquences

Le menu du Mac se révèle au bord supérieur. Les raccourcis réservés au contrôle du lanceur ne sont pas envoyés à Linux. Les autres raccourcis continuent d'y fonctionner quand une fenêtre du bureau a le focus.

Les écrans et le réseau se testent dans une VM en cours d'utilisation. Le dimensionnement du processeur et de la mémoire se valide contre le matériel réel de l'hôte avant l'enregistrement.

## Vérification du 07/10/2026

`test/all` passe avec le bundle autonome reconstruit. Deux cycles de branchement à chaud, des sorties non consécutives et la densité Retina sont vérifiés dans la vraie VM. Les captures du bureau et du chargeur Plymouth ont été lues.

Les essais graphiques finaux utilisent un seul écran de test. La fenêtre de réglages reste sur cet écran pendant un redémarrage Linux ; le bureau revient ensuite sur ce seul écran. Le raccourci de sortie masque effectivement le lanceur alors que les processeurs de QEMU sont suspendus, sans permission Accessibilité.

Deux serveurs HTTP Linux liés à 127.0.0.1 et ::1 deviennent accessibles sur le Mac. Un port déjà occupé reçoit automatiquement une autre adresse. Linux atteint le serveur du Mac par mac.fuze. Après l’arrêt des serveurs Linux, leurs redirections disparaissent et les ports du Mac sont de nouveau disponibles.
