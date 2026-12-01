# ADR 0038 : audio Bluetooth et version compatible de WirePlumber

## Contexte

Le PC AMD de test reproduit un crash de WirePlumber 0.5.18 dans le module BlueZ de PipeWire 1.6.9 après reprise de veille. Le correctif PipeWire officiel b7246d0d5ddc79cbab06e7e55f6dda37c446118d traite la suppression asynchrone des périphériques, mais le test natif corrigé plante encore pendant la création du périphérique après réinitialisation du contrôleur USB. Aucun correctif amont définitif n'est identifié.

La version officielle 0.5.15 avec le module PipeWire non modifié passe trois lectures, une capture microphone et deux reprises RTC de 35 secondes sur ce matériel. Le même processus WirePlumber reste vivant. Une veille de plusieurs heures et les périphériques HID restent à vérifier.

## Décision

Livrer le source MIT officiel de WirePlumber 0.5.15, sans patch, dans un paquet `fuze-wireplumber` pour aarch64 et x86_64. Le commit source et son SHA-256 sont épinglés. Le paquet remplace uniquement `wireplumber` et fournit le gestionnaire de session PipeWire. Les exécutables utilisent sa bibliothèque et ses modules sous `/usr/lib/fuze-wireplumber`, avec un RUNPATH explicite ; la bibliothèque globale du dépôt Arch reste indépendante pour les autres clients.

Le paquet pose les liens systemd de lancement avec PipeWire sous `/usr/lib/systemd/user/`. La migration recharge le gestionnaire utilisateur et redémarre uniquement le service déjà actif, pour ne pas conserver le code de l'ancienne version en mémoire. Les périphériques audio utilisent la propriété officielle `bluez5.auto-connect` pour compléter les profils A2DP et HFP manquants après le redémarrage du gestionnaire de session. Une déconnexion volontaire reste respectée. Aucun réglage propre à un casque n'est livré.

La liste commune et la dépendance du paquet Fuze sélectionnent ce runtime pour les nouvelles installations et les mises à jour. La machine de build installe Meson, glib2-devel et libpipewire pour compiler le paquet.

## Conséquences

Les 53 tests amont passent sur les deux architectures. Le paquet et ses liens de service sont testés dans la VM ARM et sur le PC AMD de test. Cette sélection est une mesure de compatibilité vérifiée, pas la résolution amont de la régression. Toute montée de version exige de reproduire les tests de lecture, microphone et reprise sur le matériel qui plantait. PipeWire et les codecs continuent de suivre les paquets officiels.

Ajout accepté le 7 octobre 2026.
