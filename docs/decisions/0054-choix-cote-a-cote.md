# 0054 Les choix courts côte à côte, les accents en pastilles

Date : 13/10/2026.

## Contexte

Réglages montrait chaque choix dans une liste déroulante, même « Sombre » ou « Clair » : deux clics pour voir deux options. Certaines listes ne proposaient que « Désactivé » et « Activé », le rôle d'un interrupteur. La couleur d'accent se choisissait par son nom.

## Décision

- Deux ou trois options courtes (30 caractères en tout, en anglais) s'affichent côte à côte, en choix segmenté (`AdwToggleGroup`, `controls::segments`). Au-delà, la liste déroulante reste. Le calcul se fait sur les mots source : une ligne garde sa forme dans toutes les langues.
- Un choix de deux options n'est jamais une liste déroulante : un test le refuse. Ses libellés se raccourcissent, l'explication passe sous le titre. Un choix entre arrêt et marche devient un interrupteur.
- L'accent se choisit sur des pastilles de sa couleur, dans le mode affiché (`controls::swatches`). Un accent sans couleur propre prend celle du texte.
- `AdwToggleGroup` demande libadwaita 1.7 : la fonctionnalité `v1_7` de la crate remplace `v1_6`. Arch la fournit sur les deux architectures.

## Conséquences

- Le lint `controls.sh` refuse un choix segmenté construit hors de `controls.rs`.
