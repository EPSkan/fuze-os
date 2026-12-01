# 0015 Reconnexion Bluetooth avant la session

Date : 06/10/2026

## Contexte

Un poste sans clavier ni pointeur intégrés doit pouvoir ouvrir sa session avec ses périphériques Bluetooth. Un programme lancé dans la session arrive trop tard. Les appareils gardent leur appairage dans BlueZ, mais les tentatives de reconnexion dépendent du profil et du matériel.

## Décision

Le service système `fuze-bluetooth-reconnect` lance `fuze bluetooth reconnect --watch`. Il suit les événements BlueZ et logind par `busctl`, déjà installé. Il essaie tous les périphériques associés, fiables, non bloqués et déconnectés sur les adaptateurs allumés : au démarrage du service, au retour de veille et au retour de la radio. Les appels sont bornés et parallèles, les tentatives continuent avec des délais progressivement espacés, jusqu’à trente secondes, pour qu'un appareil absent ne retarde pas l'autre.

Le service appartient à BlueZ et reste indépendant de la session et de l'écran de connexion. Il ne rallume jamais une radio désactivée, ne lance ni découverte générale ni appairage, et ne relance pas une déconnexion manuelle pendant la session. Une déconnexion explicite reste exclue jusqu’au prochain retour de veille ou de radio. Une perte de liaison relance les tentatives. Pendant la mise en veille, les tentatives s’arrêtent.

## Conséquences

Les cibles ARM et x86_64 utilisent le même code, sans nouvelle dépendance. Sans adaptateur utilisable, aucune connexion n'est tentée. Un clavier qui cesse complètement d'écouter ou d'émettre en veille peut encore nécessiter une touche : le système ne peut pas réveiller à distance un appareil indisponible. Une radio Bluetooth démarrée par Linux ne permet pas de saisir la clé d'un disque chiffré avant le démarrage du système ; cette étape relève de l'installeur.

La première migration du dossier prévu `migrations/` active le service sur les installations existantes, recharge les unités et le démarre seulement si BlueZ tourne déjà. Elle ne redémarre ni Bluetooth ni l'écran de connexion.

Les tests couvrent la sélection des appareils, les événements, les tentatives et l'indépendance de la session. La saisie Bluetooth et la reprise physique restent à valider avec les vrais appareils.
