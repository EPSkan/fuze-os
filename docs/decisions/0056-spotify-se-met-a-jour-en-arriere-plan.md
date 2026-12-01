# 0056 Spotify se met à jour en arrière-plan, son téléchargement dans l'île

Date : 14/10/2026.

## Contexte

`spotify-launcher`, le lanceur de Spotify d'Arch, cherche une nouvelle version à chaque lancement quand sa dernière vérification date d'un jour. S'il en trouve une, il la télécharge avant d'ouvrir Spotify et montre la progression dans une fenêtre `zenity` (« Downloading spotify », un bouton à l'emoji). Spotify publie souvent : cette fenêtre revient régulièrement au moment où l'on veut écouter de la musique, et elle ne ressemble à rien du bureau.

## Décision

- Un service utilisateur, `fuze-spotify-update`, lance `spotify-launcher --check-update --no-exec` : la mise à jour sans ouvrir Spotify. Sa minuterie le lance une minute après l'ouverture de session, puis toutes les douze heures. La dernière vérification n'a donc jamais un jour au lancement, et le lanceur ne télécharge plus à l'ouverture.
- Le lanceur montre son téléchargement en appelant `zenity` par le `PATH`. Pour ce seul service, `/usr/lib/fuze/island` passe en tête du `PATH`. Son `zenity` envoie la progression à l'île (IPC `activity`). Le lanceur tue son `zenity` à la fin du téléchargement : le service prévient l'île quand il s'arrête (`ExecStopPost`).
- Sans Spotify, le service ne se lance pas (`ConditionPathExists`).
- Le premier téléchargement du client se fait à l'installation, pas au premier lancement : `fuze apps install` lance ce même service et attend sa fin (clé `service` du catalogue). L'île le montre comme une mise à jour.
- Le lanceur n'a pas d'annulation (`--no-cancel`). Annulé dans l'île, le téléchargement s'arrête quand notre `zenity` tue le lanceur, son parent. Le service compte cet arrêt comme un succès (`SuccessExitStatus=SIGTERM`) : l'installation qui l'attend ne signale pas d'erreur, et la minuterie retente plus tard.

## Conséquences

- Les autres usages de `zenity` sur la machine gardent le vrai.
- Si `spotify-launcher` change sa façon d'afficher le téléchargement, la fenêtre revient. Le test `spotify-update.sh` vérifie notre côté, pas le sien.
