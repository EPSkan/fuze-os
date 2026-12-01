# 0031 Accents et dossiers MacTahoe

## Contexte

L'utilisateur doit pouvoir choisir une couleur d’accent dans Apparence et utiliser les dossiers du même pack que les apps. Les barres latérales translucides se confondaient avec le contenu : leur fond ne recevait qu’une teinte à 4 %.

## Décision

Huit choix : le rouge Fuze par défaut (ADR 0059), gris neutre, bleu, violet, rouge, orange, jaune et vert. Les couleurs des contrôles et sélections sont définies dans le thème, pour les deux modes, et contrôlées par les mêmes règles de contraste. Les surfaces restent neutres ; les contrôles de fenêtres conservent leur exception propre (ADR 0030). Le réglage `appearance.accent` passe par `fuze config`, comme le panneau graphique.

Le paquet séparé `fuze-app-icons` livre exclusivement MacTahoe. Sept thèmes freedesktop partagent les dessins d’apps et proposent les dossiers correspondants. Le changement d’accent actualise le thème GTK et Qt sans téléchargement ; la forme des dossiers vient du pack, pas d’une recoloration inventée.

Les barres latérales reprennent leur token `sidebar` opaque. Le contenu conserve son fond translucide et le flou existant. Le coût du flou n’augmente pas : aucun effet ni passe supplémentaire. Aucun matériel n’est supposé ; les cibles aarch64 et x86_64 utilisent les mêmes ressources.

## Conséquences

La couleur devient une exception explicite au duotone, limitée au rôle d’accent et aux dessins tiers. `fuze theme check` contrôle chaque accent et les deux modes, même les accents non sélectionnés. Les variantes de dossiers augmentent légèrement la taille du paquet sans dupliquer les dessins d’apps.

Le choix gris conserve les couleurs neutres et les surcharges du thème. Réglages utilise GTK 4.20 au minimum, déjà nécessaire aux requêtes CSS du thème. Il recharge sa feuille GTK dès qu’elle change et synchronise son mode avec libadwaita. Certaines apps GTK déjà ouvertes ne rechargent leurs couleurs personnalisées qu’à leur réouverture ; les dossiers suivent immédiatement le thème d’icônes. Les apps qui imposent leur propre apparence peuvent ignorer les réglages GTK ou Qt. Le paquet GPL reste séparé du code de Fuze ; son attribution ne garantit pas les droits des marques ni de chaque dessin (ADR 0017).
