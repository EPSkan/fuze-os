# 0032 Les agendas et contacts se synchronisent directement avec leurs fournisseurs

Date : 07/10/2026

Statut : validé le 07/10/2026.

## Contexte

Le calendrier du shell affiche une grille mensuelle, sans rendez-vous. Il faut
les comptes Google et iCloud, puis une application Contacts utilisant
les mêmes comptes. Microsoft est reporté. Les fournisseurs restent la source
des données : Fuze n'héberge aucun agenda ni carnet d'adresses.

Le dépôt dispose déjà du chargeur TOML de `fuze`, de commandes appelées hors
du thread graphique par Réglages, et d'un trousseau ouvert à la connexion
(ADR 0025). Aucun client HTTPS, OAuth, CalDAV ou CardDAV n'est implémenté.

La préparation Google est faite dans le projet `fuze-oauth`, numéro
`691589397398`, sous l'organisation du projet. Calendar API et People
API sont activées. L'application « Fuze OS » est externe, en mode test,
avec un compte de test. Son client de bureau est
`fuze-desktop`, ID
`691589397398-bahltu3ctomr5ge5buts39l08k8746k6.apps.googleusercontent.com`.

Le secret de ce client et le mot de passe d'application iCloud du compte de
test sont conservés uniquement sur le poste de développement, hors Git.
Aucun mot de passe iCloud de test n'est livré aux utilisateurs.
Les fichiers locaux sont `~/.config/google-oauth/fuze-desktop.json` et
`~/.config/apple-icloud/fuze-test-account.json`, en 0600. La découverte des
principaux CalDAV et CardDAV depuis le Mac a répondu 207 avec ce compte.
Ce contrôle ne valide ni la synchronisation des données ni le parcours Linux.

## Décision

### Périmètre

- Réglages → Comptes connecte plusieurs comptes Google ou iCloud, active
  séparément Calendriers et Contacts, choisit les calendriers visibles et
  déconnecte complètement un compte.
- Le panneau calendrier garde sa grille et ajoute les rendez-vous du jour et
  à venir, leur horaire, leur calendrier et les événements sur toute la journée.
  Les rendez-vous restent en lecture seule et s'ouvrent chez leur fournisseur.
- Contacts est une application optionnelle : liste recherchable, fiche,
  création, modification et suppression dans le compte choisi. Les contacts
  de comptes différents restent distincts, sans fusion automatique.
- La consultation fonctionne hors ligne avec le dernier cache. Une modification
  de contact exige une connexion ; aucune file d'écritures hors ligne dans cette
  version. Un conflit demande de relire la fiche, jamais de l'écraser.
- Pas de serveur Fuze, de rappels, de visioconférence ou de fournisseur CalDAV
  générique dans cette modification. Les deux architectures Linux sont visées.

### Un moteur dans la commande existante

La commande `fuze accounts` porte la connexion, la déconnexion, la sélection
des calendriers et la synchronisation. `fuze calendar` expose les événements
et `fuze contacts` la consultation et les opérations sur les fiches. Chaque
action possède une sortie `--json`. Les interfaces ne touchent directement
ni les secrets, ni les fichiers de compte, ni les API des fournisseurs.

La page Réglages utilise un sous-processus Gio annulable pour la connexion,
avec le mot de passe envoyé sur stdin, et le helper existant pour les autres
actions hors du thread graphique. Les nouveaux modules Rust restent
dans `cli/src/`. La présentation du calendrier étend `CalendarView.qml` et sa
logique pure `calendar.js`, avec les tokens existants et les traductions partagées.

Le binaire `fuze-contacts` est un second binaire de la crate GTK existante
`settings`, dans `settings/src/bin/`. Les seuls helpers utilisés par les deux
binaires, la traduction et l'appel de `fuze`, passent dans sa bibliothèque.
Il reprend les couleurs, la typographie et les contrôles GTK du bureau.
Son entrée de bureau est installée par l'option Contacts, pas par la base.

Un service utilisateur ponctuel `fuze-accounts.service` exécute la commande
de synchronisation, avec un timer `fuze-accounts.timer`. Le rafraîchissement
périodique ne démarre aucune connexion OAuth et ne réveille jamais la machine.
Sans compte, il termine immédiatement. Une synchronisation est aussi demandée
à la connexion d'un compte, à une modification et à l'ouverture d'une interface
si les données sont périmées. Un verrou par utilisateur évite les appels concurrents.

La période initiale est de quinze minutes, la fenêtre d'événements de trente
jours à partir du jour courant. Ces limites internes sont des constantes nommées
du moteur. Les erreurs et les limitations du fournisseur sont affichées, avec
la date de la dernière synchronisation réussie. Un échec ne détruit pas le cache.

### Authentification et secrets

Google utilise Authorization Code avec PKCE S256, `state` aléatoire vérifié,
et le navigateur Linux de la session. Le récepteur écoute uniquement sur
`127.0.0.1`, sur un port attribué par le système, avant d'ouvrir le navigateur.
Il ne vit que pendant la connexion et rejette les réponses hors du chemin
attendu ou hors de la session OAuth en cours. Les erreurs et expirations
terminent explicitement le parcours. Réglages garde une boîte de connexion
visible avec son état et un bouton Annuler. Fermer cette boîte interrompt le
processus et libère immédiatement son port ; le délai maximal est dix minutes.
Fermer directement la fenêtre du navigateur annule aussi l'attente : le moteur
écoute les événements du compositeur et n'interrompt pas la connexion lorsqu'une
autre fenêtre du navigateur se ferme.

À l'ajout d'une fonction, le client de bureau redemande l'ensemble des
permissions des fonctions activées, Google ne prenant pas en charge
l'autorisation incrémentale pour les applications installées :

- `userinfo.email` identifie le compte connecté.
- `calendar.calendarlist.readonly` et `calendar.events.readonly` servent au calendrier.
- `contacts` permet les opérations sur les contacts lorsqu'ils sont activés.

L'identifiant de client OAuth est public. Google exige aussi le `client_secret`
du client de bureau pour l'échange et le renouvellement, constaté sur son API.
Le paquet l'injecte à la compilation depuis le JSON local désigné par
`FUZE_GOOGLE_OAUTH_CREDENTIALS`, jamais depuis un fichier versionné. Une
compilation sans ce fichier affiche explicitement que Google n'est pas configuré.
Cette valeur intégrée au binaire distribué ne constitue pas une protection ;
PKCE protège l'échange de code. Le client doit rester déclaré comme application de bureau, jamais comme application
web confidentielle. Les jetons utilisateur n'apparaissent jamais dans les
arguments de processus, les journaux ou les fichiers TOML.
Le retour navigateur n'annonce la réussite qu'après l'échange et la validation
de l'identité Google. Sa confirmation reprend le logo, les couleurs et la
typographie des tokens Fuze, sans ressource externe. Il efface le code de son
URL et tente de fermer l'onglet.
Fuze ouvre l'action `new-window` de l'entrée de bureau du navigateur par
défaut, sans interpréteur de commandes ni liste de titres OAuth à deviner.
L'entrée Brave livrée reçoit `--new-window` : son action portait seulement
`brave`, ce qui réutilisait un onglet lorsqu'une fenêtre était déjà ouverte.
Hyprland réserve sa prochaine fenêtre à cette connexion : flottante, centrée,
sur l'espace normal de l'écran d'origine, même si un scratchpad était ouvert.
Le moteur ferme uniquement cette nouvelle fenêtre à la fin. Réglages présente
ensuite sa fenêtre. Ce parcours sert à tous les fournisseurs connectés par
Fuze ; les connexions internes aux applications tierces ne sont pas interceptées.

iCloud utilise la découverte CalDAV et CardDAV avec l'adresse du compte et un
mot de passe d'application. Chaque utilisateur génère le sien sur le site Apple.
Réglages propose le lien vers ce parcours et un champ secret, sans demander le
mot de passe principal Apple. Aucune adhésion Apple Developer n'est nécessaire
pour cette méthode. Les destinations découvertes doivent être en HTTPS chez
iCloud ; aucune redirection n'envoie les identifiants vers un autre fournisseur.

Les secrets utilisateur sont enregistrés dans `org.freedesktop.secrets`, via
`zbus` déjà présent, dans le trousseau de connexion. Un trousseau fermé ou
absent produit une erreur visible ; aucun repli en fichier en clair. Un compte
n'est ajouté qu'après validation de sa connexion et écriture de son secret.

À la déconnexion, Google reçoit une révocation. Pour Apple, l'interface explique
que la révocation du mot de passe se fait sur le compte Apple. Dans les deux cas,
le secret, la sélection et les caches locaux du compte sont supprimés ; un échec
de révocation distante reste explicite et n'empêche pas de retirer le compte local.

### Données locales et synchronisation

Les références des comptes, fonctions activées et calendriers visibles sont
des surcharges TOML du domaine Comptes, modifiées uniquement par `fuze` avec
le chargeur existant et `Store::set_tables`. Il conserve les commentaires et
clés inconnues. Aucun secret n'est inclus dans ces références.

Le dernier résultat synchronisé est un cache JSON dans le répertoire XDG de
cache utilisateur : dossier privé, fichiers en 0600, remplacement atomique.
Il contient aussi la date de synchronisation, les identifiants distants et les
versions nécessaires aux mises à jour. Ce cache est reconstructible et ne
constitue pas un carnet d'adresses Fuze indépendant.
Les calendriers et les contacts ont chacun leur date et leur erreur : une panne
de calendrier ne bloque pas le rafraîchissement des contacts. Seule la partie
complètement reçue remplace son cache précédent.

Google Calendar fournit les occurrences avec `singleEvents=true`, bornées à
la fenêtre de consultation. Toutes les pages sont lues avant de remplacer le
cache. Les occurrences annulées sont exclues, les dates sans heure restent
des dates civiles et les horaires conservent leur décalage de fuseau.

Google People fournit les contacts et leurs versions. Une mise à jour utilise
la version attendue par le fournisseur et ne réécrit que les champs édités.
Les autres champs de la fiche sont conservés.
People ne propose pas de précondition pour la suppression. Le moteur relit
la version avant de supprimer et refuse une version différente ; une modification
distante entre cette lecture et la suppression reste une limite de cette API.

CalDAV fournit les occurrences par un REPORT borné avec expansion des
récurrences. Le moteur vérifie le résultat, les réponses par ressource et les
fuseaux ; une occurrence non interprétable produit une erreur, sans inventer
un horaire local. CardDAV utilise la découverte du carnet, les ETag et les
vCard. Les modifications portent `If-Match`, les créations `If-None-Match`.
Une réponse 412 est un conflit visible. Les propriétés inconnues des vCard
restent intactes lors d'une édition.

### Dépendances proposées

| Crate | Version de départ | Usage | Licence directe |
|---|---|---|---|
| `reqwest` | 0.12.28 | HTTPS bloquant, JSON, formulaire, TLS Rustls | MIT ou Apache-2.0 |
| `oauth2` | 5.0.0 | PKCE, génération des preuves et échanges OAuth | MIT ou Apache-2.0 |
| `quick-xml` | 0.42.0 | XML CalDAV/CardDAV | MIT |
| `ical` | 0.11.0 | Lecture iCalendar et vCard | Apache-2.0, fichier LICENSE |
| `chrono` | 0.4.45 | Dates, heures et fenêtre de synchronisation | MIT ou Apache-2.0 |

`reqwest` reste sur la famille utilisée par `oauth2` pour ne pas compiler deux
clients HTTP. Les features inutilisées sont désactivées. Les licences de toutes
les dépendances résolues et leur compilation sur aarch64 et x86_64 sont vérifiées
avant livraison. La bibliothèque `ical` déclare un fichier de licence plutôt
qu'un identifiant SPDX ; son fichier amont est Apache-2.0.

Aucune nouvelle dépendance pour le trousseau ou le stockage JSON. Aucun moteur
de récurrence local : les fournisseurs développent les occurrences. La réponse
CalDAV doit respecter l'expansion demandée ; un serveur qui ne la fournit pas
ne produit pas un calendrier partiellement correct en silence.

## Validation avant livraison

- Tests OAuth : PKCE, mauvais `state`, refus, expiration, renouvellement et
  suppression du compte, sans jeton réel dans les fixtures.
- Faux serveurs HTTP : pagination, réponse 401, quota, panne et remplacement
  atomique du cache ; aucun appel réel depuis les tests automatiques.
- Fixtures Google/iCalendar/vCard : récurrences développées, exceptions,
  annulations, journées entières, changement d'heure, propriétés inconnues et
  conflit de modification. Vérifier qu'un résultat incomplet ne remplace pas
  les données précédentes.
- Tests du trousseau et des commandes avec un HOME temporaire. Vérifier que
  les secrets n'entrent ni dans TOML, ni dans stdout, ni dans les arguments.
- Parcours d'acceptation dans la VM : connecter, activer les fonctions, choisir
  un calendrier, afficher les événements, manipuler une fiche et déconnecter.
  Lire les captures en clair et sombre, et vérifier deux écrans et le branchement
  à chaud sans synchronisations dupliquées.
- Connexions réelles Google et iCloud dans la VM avec les comptes de test,
  sans modifier ni supprimer les données personnelles existantes. Toute
  écriture de validation utilise une fiche de test créée pour ce contrôle.
- `test/all` et relecture du diff avant de proposer la modification.

### Contrôles réalisés le 07/10/2026

- Google : échange OAuth, renouvellement et synchronisation réels depuis le
  moteur Linux. Deux calendriers et six événements reçus. Pour ce compte de
  test déjà connecté sur le Mac, le consentement a utilisé Brave macOS avec
  un tunnel vers le récepteur Linux ; ce tunnel ne fait pas partie du produit.
- iCloud : authentification et trousseau Linux, découverte des deux calendriers
  et du carnet, synchronisation réelle. Les calendriers sont sans événement
  dans la période contrôlée et le carnet contient une fiche existante.
- Contacts Google et iCloud : création, modification et suppression de fiches
  réservées au contrôle. Conflits de version refusés chez les deux fournisseurs.
  Les fiches de contrôle ont été supprimées, les données existantes conservées.
- VM ARM : cache hors ligne, sélection des calendriers, vues indépendantes,
  deux sorties dont une virtuelle, débranchement et rebranchement à chaud,
  sans commande de synchronisation dupliquée. Fenêtres Qt et Brave flottantes
  hors des scratchpads ; fermeture limitée à la fenêtre du parcours.
- Captures Réglages, Contacts et calendrier lues en clair et sombre. Le retour
  HTML a été lu dans Brave avec le vrai logo et les tokens du thème.
- Compilation et tests Rust sur aarch64 et x86_64. Le PC AMD physique et
  l'autorisation Google entièrement dans Brave Linux restent à contrôler.

## Conséquences

Les utilisateurs connectent leurs comptes sans projet développeur. Le mode
Google actuel ne permet que les testeurs ; la diffusion publique demande une
présentation et une politique de confidentialité publiques, puis la validation
des permissions sensibles avec une démonstration du parcours terminé.

Une erreur d'authentification ou de synchronisation devient visible. Le cache
permet la consultation hors ligne, mais les éditions attendent une connexion.
Le moteur est partagé par le shell, Réglages et Contacts, sans centraliser les
données personnelles chez Fuze.

## Références

- [OAuth Google pour les applications de bureau](https://developers.google.com/identity/protocols/oauth2/native-app).
- [Occurrences Google Calendar](https://developers.google.com/workspace/calendar/api/v3/reference/events/list).
- [Contacts Google People](https://developers.google.com/people/api/rest/v1/people.connections/list).
- [Mots de passe d'application Apple](https://support.apple.com/en-us/102654).
- [CalDAV, expansion des récurrences](https://datatracker.ietf.org/doc/html/rfc4791#section-9.6.5).
- [Licence du parseur iCalendar/vCard](https://github.com/Peltoche/ical-rs/blob/master/LICENSE).
