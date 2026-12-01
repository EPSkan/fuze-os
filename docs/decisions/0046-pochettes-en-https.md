# 0046 La pochette en https passe par `fuze media artwork`

Date : 10/10/2026.

## Contexte

Spotify et la plupart des lecteurs web donnent la pochette du morceau par une adresse `https://` (`i.scdn.co` pour Spotify). Le shell n'acceptait que `file:` et `data:`, pour que rien ne sorte de la machine de lui-même : l'îlot montrait une note à la place de la pochette.

## Décision

- Le shell accepte la pochette en `https://` que donne le lecteur actif, et seulement celle-là. La requête ne contient que l'adresse choisie par le lecteur, vers le serveur dont il tire déjà la musique : elle ne révèle rien de plus que ce que le lecteur a déjà envoyé.
- Le téléchargement passe par `fuze media artwork <url>`, jamais par le QML : seul `https` est accepté, redirections comprises ; 4 Mio et 10 s au plus. Le fichier va dans `$XDG_CACHE_HOME/fuze/artwork/`, la commande imprime son chemin, et le shell le lit en `file:`.
- Le cache garde les 64 pochettes les plus récentes. Une adresse déjà en cache ne repart pas sur le réseau.

## Conséquences

- Une seule implémentation du téléchargement, testée en Rust, sans réseau dans le shell.
- Le cache vit dans le dossier de l'utilisateur, plafonné ; il ne contient que des images que le lecteur affichait déjà.
- Un lecteur qui donne une adresse `http://` garde la note : une pochette ne vaut pas une requête en clair.
