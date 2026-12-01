# 0029 Appairage Bluetooth avec interaction

Date : 06/10/2026

## Contexte

La reconnexion suppose un appareil déjà associé. Certains claviers demandent un code à afficher ou saisir, et d'autres appareils une confirmation. Un appel à Pair sans agent ne couvre pas ces demandes.

## Décision

La commande `fuze bluetooth connect` enregistre un agent BlueZ temporaire KeyboardDisplay sur la même connexion D-Bus que Pair. Cet agent ne devient pas l'agent global et refuse tout autre appareil ou appelant. Il disparaît avec la commande. Les crates MIT zbus et async-channel permettent les callbacks asynchrones et leur annulation, sans service supplémentaire.

Pendant Pair, la commande active aussi `Adapter1.Pairable`, puis restaure sa valeur précédente, y compris après un refus ou une annulation. Sans ce mode, le noyau peut demander une clé temporaire malgré l'appairage explicite : la première connexion fonctionne, mais le lien n'est pas conservé pour la suivante. Aucun agent global ni appairage automatique d'un autre appareil n'est ajouté.

Avec `--json`, les demandes sont des lignes JSON sur stdout ; les réponses passent par stdin avec l'identifiant de la demande. La fermeture de l'entrée pendant une demande ou une réponse d'annulation interrompt l'appairage. Réglages affiche des dialogues libadwaita, des champs nommés et des codes à six chiffres. Les codes ne passent ni par les arguments ni par un fichier. La commande garde le même protocole sans l'option pour rester utilisable par une IA ou un terminal.

## Conséquences

La sélection explicite de l'appareil autorise son appairage sans code et ses services, jamais ceux d'un voisin. Le code de confirmation reste soumis au choix de l'utilisateur. Les associations existantes se reconnectent sans agent ni nouvelle demande.

Les deux architectures utilisent le même code. Les tests isolés exercent l'agent sur un bus privé ; les VM vérifient l'interface et BlueZ. L'interopérabilité des vrais claviers, trackpads et appareils audio reste à vérifier sur de vrais appareils.
