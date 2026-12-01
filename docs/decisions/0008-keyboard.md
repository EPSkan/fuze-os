# 0008 Clavier : Super pour le bureau, Ctrl pour les apps

Date : 02/10/2026

## Contexte

Le bureau a besoin d'un modificateur à lui. Sur un PC c'est la touche Windows, sur un Mac c'est Cmd, que la VM transmet comme Super. Sur le Mac hôte, des outils (Karabiner, yabai, skhd, Raycast…) interceptent les touches avant la VM : un test a montré Super capté par yabai au lieu d'arriver dans la VM.

## Décision

- Super appartient au bureau (fenêtres, bureaux, lanceur, scratchpads). Alt et Ctrl appartiennent aux apps.
- Les apps Linux gardent leurs raccourcis natifs (Ctrl+C, Ctrl+V…). On ne remappe pas les apps.
- Le lanceur Mac capture Cmd comme Super quand la VM a le focus. Il détecte au démarrage les outils connus qui interceptent le clavier et affiche la marche à suivre pour exclure la VM de leurs règles.
- Les raccourcis par défaut suivent une config Hyprland éprouvée (ZQSD, scratchpads, Super+Retour arrière pour fermer) et restent modifiables dans les réglages.

## Conséquences

- Clavier AZERTY et Mac ISO : les raccourcis se déclarent par keysym, la géométrie physique du clavier hôte est transmise à l'invité.
