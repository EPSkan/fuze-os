# 0060 Le son d'ouverture de session

Date : 24/11/2026.

## Contexte

L'intro des vidéos de Fuze III, « Disco con Tutti » de Kevin MacLeod, est le mème le plus réclamé de sa communauté. Fuze OS la joue quand une session s'ouvre. Le dépôt n'avait encore aucun son.

## Décision

- Un extrait de 6 secondes, le début du morceau avec un fondu de 1,5 s, en Ogg Vorbis (`rootfs/usr/share/fuze/sounds/login.ogg`, 93 Ko) : le format libre que `pw-play` lit par libsndfile, déjà installé avec PipeWire. Pas le morceau entier.
- Le service utilisateur `fuze-login-sound.service`, lancé une fois par `graphical-session.target`, appelle `fuze sound login`, qui joue l'extrait par `pw-play` si `sound.login` est vrai (défaut). Le shell ne le joue pas : il redémarre à chaque `fuze update` et après une panne, le son reviendrait hors connexion.
- Réglages > Son porte l'interrupteur, avec le crédit en sous-titre.
- Le morceau est sous CC BY 4.0 : le crédit, la licence et la modification sont dans `THIRD_PARTY_NOTICES.md`, livré dans `/usr/share/licenses/fuze`.

## Conséquences

- Le son suit la sortie par défaut et son volume. `fuze sound login` attend que WirePlumber en ait fait une, 5 secondes au plus : le service démarre avant lui (vu dans la VM, `no target node available`). Sans sortie, le service échoue et le note au journal ; la session n'en dépend pas.
- Les machines installées reçoivent le service par une migration.
