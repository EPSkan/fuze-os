# 0042. Historique du presse-papiers

## Contexte

Le bureau a besoin d'un accès au presse-papiers parmi les quatre raccourcis du bureau.
Le texte multiligne et les images doivent être restaurés sans
transformation. `wl-clipboard` est déjà livré.

## Décision

Installer le paquet Arch `cliphist` sur aarch64 et x86_64, comme programme séparé.
Aucun de ses fichiers source n'est incorporé ou lié à notre code. Un service
utilisateur suit la session graphique et lance `wl-paste --watch fuze clipboard
store`. La commande Rust expose la liste JSON, la restauration, la suppression
et l'effacement. Le champ de l'îlot (Spotlight) liste l'historique, le filtre par la saisie et supprime une entrée depuis sa ligne. L'effacement complet est une action du lanceur.

Les sélections signalées sensibles ou vides par `wl-paste` ne sont pas conservées.
La base est locale dans le cache utilisateur, avec un umask privé. La sélection
primaire n'est pas enregistrée. La restauration n'injecte pas de touches : elle
remet le contenu dans le presse-papiers et l'utilisateur colle dans son app.

## Conséquences

Une dépendance et un service utilisateur supplémentaires. Le stockage binaire,
la déduplication et la limite d'historique restent ceux de cliphist. Les apps qui
ne signalent pas leurs secrets ne peuvent pas être reconnues automatiquement.
La suppression et l'effacement restent accessibles depuis l'îlot. Aucun
serveur ni compte n'est nécessaire. Le comportement est testé dans la VM sur le
protocole Wayland utilisé par les deux architectures.

Le paquet actuel (0.7) limite une entrée à 5 Mo. La commande refuse explicitement
un contenu plus grand, au lieu du rejet silencieux du backend. Les captures et
autres images sous cette limite sont restaurées sans réencodage.
