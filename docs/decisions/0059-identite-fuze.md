# 0059 L'identité Fuze

Date : 24/11/2026.

## Contexte

Fuze OS est l'OS de Fuze III. Le moteur dont il part montrait encore une autre identité : accent gris, bleu de marque, un autre logo, fonds d'écran d'architecture. Les valeurs retenues sont dans `themes/fuze/`.

## Décision

- L'accent par défaut devient `fuze`, le rouge du logo de la chaîne. Le rouge pur `#d31201` plafonne à 5,45 avec du blanc, sous le 7 que `themes/contrast.toml` exige du texte d'accent : il s'éclaircit en `#ff6a55` (texte noir) en mode sombre et prend le rayon sombre du logo, `#9a0d03` (texte blanc), en mode clair. La règle de contraste ne change pas. Les sept autres accents restent au choix.
- L'installeur prend le même rouge. Les jetons de marque `brand.blue` et `brand.blue_on_dark` deviennent `brand.red` (`#d31201`) et `brand.red_on_dark` (`#ff6a55`), lus par l'accueil du terminal, l'aperçu de l'installeur et l'icône du lanceur Mac.
- Le F du logo de la chaîne, tracé au vecteur, remplace l'ancien logo (`brand/fuze-head.svg`) ; `fuze-logo.svg` le suit du mot « FUZE » en Montserrat Black.
- Les quatre fonds d'écran d'architecture laissent place à `1-rayons` (défaut) et `2-didier`, dessinés en SVG à la main et livrés avec leurs sources ; aucune image générée par IA, que la communauté de Fuze rejette.
- L'horloge et la date de l'écran de verrouillage passent en Montserrat (OFL, paquet `ttf-montserrat` d'Arch, deux architectures), la police des étiquettes de miniatures de la chaîne. Elle entre dans les `depends` du paquet `fuze`, pour que `fuze update` l'apporte. Inter reste la police de l'interface.
- Les surfaces restent en duotone : Fuze entre par l'accent, la marque, la typo d'affichage et les fonds d'écran, jamais par les surfaces.

## Conséquences

- Un écran neuf est rouge là où il était gris. Qui préfère le bureau neutre choisit « Gris » dans Apparence.
