# 0012 L'app Réglages est une app GTK4/libadwaita en Rust

Date : 02/10/2026

## Contexte

Les réglages doivent avoir une interface (règle « Réglages : l'interface d'abord »). Cette app vit à côté de Files et des autres apps GTK : si elle ne défile pas, ne survole pas et ne passe pas en sombre comme elles, elle a l'air étrangère. Le shell (Quickshell) dessine la barre, pas des fenêtres d'app.

## Décision

- `fuze-settings` est une app GTK4/libadwaita écrite en Rust (`settings/`). Mise en page des réglages GNOME et de Files : barre latérale à gauche (`AdwNavigationSplitView`), pages de préférences à droite (`AdwPreferencesPage`, lignes `Switch`, `Combo`, `Spin`, `Entry`). Elle suit le mode sombre et la police comme toute app GTK.
- Elle ne lit ni n'écrit aucun fichier : elle passe par la commande `fuze` (`config export --format json`, `config set`), qui valide chaque valeur et prévient Hyprland, le shell et GTK. Une erreur de `fuze` s'affiche dans un toast et la ligne revient à sa valeur.
- Les pages sont des données dans le code (`settings/src/pages.rs`) : un réglage de plus, c'est une ligne. Un test vérifie que chaque clé affichée existe dans les défauts livrés.
- Couverture de départ, celle des réglages déjà dans `fuze` : Apparence, Clavier, Souris et pavé tactile, Fenêtres, Raccourcis, Apps par défaut, À propos. Les panneaux qui parlent au système (Écrans, Son, Réseau, Bluetooth) suivent, en commençant par Écrans.

## Écartés

- Une fenêtre Quickshell : mêmes tokens que la barre, mais un comportement d'app différent des autres apps (défilement, focus, accessibilité).
- Python ou Vala : hors des langages autorisés, alors que gtk4-rs couvre libadwaita.
