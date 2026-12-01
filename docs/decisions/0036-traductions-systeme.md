# 0036 Traductions partagées du système

## Contexte

Il faut traduire dès maintenant les surfaces de Fuze et rendre l’ajout ou la suppression de fonctionnalités compatible avec un nombre quelconque de langues. Le shell et Réglages avaient chacun un chargeur et une liste de langues limitée à l’anglais et au français. La langue et les formats régionaux étaient couplés.

## Décision

Le catalogue JSON existant reste la source unique. Le module `fuze::i18n` sélectionne et valide les catalogues pour la commande et Réglages. Le shell reçoit le catalogue validé par `fuze i18n catalog`. Les scripts d’installation utilisent la même commande dès que le paquet est installé. Avant cette étape, le bootstrap affiche les sources anglaises.

Chaque catalogue possède une entrée `$meta` : code de langue, nom natif, sens de lecture et règles de pluriel pour les quantités entières. Les règles sont des expressions de données limitées, jamais du code exécuté. Les opérateurs sont `eq`, `ne`, `lt`, `le`, `and`, `or` et `mod`, avec une profondeur maximale de 16. Rust et JavaScript interprètent les mêmes règles ; les tests couvrent notamment les familles française, arabe, slave et sans pluriel grammatical. Aucune nouvelle dépendance Rust n’est nécessaire.

Les phrases utilisent des paramètres nommés et les pluriels traduisent des phrases entières. L’interpolation parcourt uniquement le modèle, sans réinterpréter les données personnelles insérées. Le catalogue anglais est constitué des sources et ne nécessite pas de fichier dupliqué.

`datetime.language` choisit l’interface, avec `system` par défaut. Dans ce mode, la priorité est `LC_ALL`, `LC_MESSAGES`, puis `LANG`. Une variante régionale conserve ses sous-étiquettes avant de chercher sa langue parente. Les catalogues installés fournissent automatiquement les choix du panneau. Les formats régionaux utilisent séparément les locales UTF-8 de glibc et le fichier utilisateur `environment.d` existant. Les choix prennent effet à la prochaine session.

Le sens de lecture est transmis aux fenêtres du shell et à GTK. La base installe `noto-fonts` et `noto-fonts-cjk`, sous licences redistribuables, pour les glyphes de repli. Les polices du thème restent Inter et JetBrains Mono. Les formats de dates et d’heures continuent à suivre la locale régionale. Cette architecture fonctionne sur aarch64 et x86_64, sans dépendance matérielle.

## Conséquences

`test/unit.d/i18n.sh` vérifie tous les catalogues et toutes les sources déclarées par les interfaces, la commande, l’installation et les exécutables livrés. Il refuse les clés manquantes, inutilisées ou dupliquées, les traductions vides, les paramètres divergents et les pluriels incomplets. Les nouvelles erreurs ou étiquettes littérales dans les surfaces contrôlées sont refusées. Supprimer une phrase oblige à supprimer ses traductions dans le même changement.

Une langue indisponible ou un catalogue défectueux produit un diagnostic sur stderr avant d’utiliser les sources anglaises. Ces diagnostics d’initialisation restent anglais pour éviter une dépendance circulaire. Les messages de logiciels externes conservent leur propre mécanisme de traduction. Le paquet génère les champs localisés freedesktop et polkit depuis les catalogues. Les noms des applications Fuze suivent aussi le choix d’interface dans le shell. Les erreurs de syntaxe de la commande sont rendues à partir des catégories structurées du parseur, sans recopier ses messages anglais.

Le français et l’anglais sont livrés. Une langue supplémentaire exige un catalogue complet, une relecture linguistique et une vérification dans la VM des glyphes, textes longs et parcours graphiques. La capacité du moteur à gérer une écriture ou une catégorie de pluriel n’est pas une traduction de cette langue.
