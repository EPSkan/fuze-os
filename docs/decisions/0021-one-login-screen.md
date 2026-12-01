# 0021 Un seul écran pour se connecter et déverrouiller

Date : 05/10/2026

## Contexte

L'écran de connexion (`shell/Greeter/`, sous greetd) et l'écran de verrouillage (`shell/Lock/`, session lock de Wayland) avaient chacun leur logique et commençaient à diverger : la liste des comptes était recopiée, le verrou affichait le login brut et la connexion le nom complet. Sur un Mac, l'utilisateur voit le même écran dans les deux cas.

Une autre façon de régler le démarrage : le mot de passe du disque chiffré est demandé par Plymouth, puis la session s'ouvre seule. Au réveil, un autre écran (hyprlock) prend le relais, dans le même style. Connexion et verrou peuvent partager un seul dessin, avec l'heure en verre façon Liquid Glass.

## Décision

- Un seul module dessine l'écran : `shell/Commons/LoginScreen.qml`. En haut, la date et une grande horloge en verre blanc (chaque chiffre cède sa place en montant, `SwapText`). En bas, le nom, le champ de mot de passe sur un fond givré sombre, et le dernier message du système. Une erreur fait trembler le champ. Le glyphe d'empreinte s'affiche quand un doigt peut déverrouiller.
- Toujours sur une image floutée : celle du bureau, ou celle choisie pour le verrou, ou à défaut celle du thème (`lock.picture`). Une paire montre le côté du mode en cours, comme le bureau : verrouiller ne change jamais l'image (13/10/2026, d'abord toujours le côté sombre). L'écran de connexion n'a pas de mode à lui et prend le mode par défaut.
- Le verrou (PAM) et la connexion (greetd) ne fournissent que le moteur et le compte. Les comptes viennent de `fuze users list` (`Accounts`).
- Tout passe par les tokens : `[lock]`, `color.lock_*`, `font.display`, `font.scale.clock`, `animation.digit` et `animation.shake`. L'heure est en Inter Display, pas en SF Pro Rounded : la police d'Apple n'est pas redistribuable.
- Avec un disque chiffré, un seul mot de passe au démarrage : Plymouth le demande dans le dessin de `LoginScreen`, puis la session s'ouvre sans le redemander (ADR 0055).

## Conséquences

- Changer l'écran de connexion change le verrou, et l'inverse.
- `test/vm.d/lock-test.sh` et `greeter-test.sh` couvrent les deux moteurs.
- Le thème Plymouth reprendra les mêmes tokens quand il demandera le mot de passe du disque.
