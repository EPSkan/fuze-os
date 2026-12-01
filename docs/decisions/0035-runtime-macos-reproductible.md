# 0035 : Dépendances du runtime compilées pour macOS 26

## Contexte

Un bundle qui reprend les bibliothèques Homebrew du poste de compilation hérite de leur version minimale de macOS. Un build effectué sur macOS 27 ne doit pas imposer 27 aux utilisateurs.

## Décision

Le runtime compile sa chaîne de dépendances depuis des archives officielles dont les versions et empreintes sont fixées. Le compilateur cible macOS 26 pour QEMU, VirGL et toutes les bibliothèques embarquées. Le lanceur utilise le même GLib que QEMU.

Les fonctionnalités facultatives de QEMU sont désactivées par défaut. Le build active explicitement HVF, VirGL, OpenGL, l'affichage D-Bus, Pixman, le réseau utilisateur et CoreAudio. Les autres bibliothèques détectées sur le poste de compilation ne deviennent pas des dépendances du produit.

## Conséquences

La première compilation prend davantage de temps. Le bundle reste autonome et sa version minimale est toujours calculée à partir de chaque binaire effectivement livré. L'absence de dépendances Homebrew dans leur fermeture et le démarrage du bundle déplacé restent vérifiés.

La cible du lanceur autonome est un Mac Apple Silicon avec macOS 26 ou ultérieur. Le fonctionnement sur chaque génération de puce nécessite un essai sur ce matériel ; une compilation ne remplace pas cet essai.
