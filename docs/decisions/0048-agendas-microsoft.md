# 0048 Les agendas Outlook et Microsoft 365 par Microsoft Graph

Date : 10/10/2026.

## Contexte

L'ADR 0032 connecte les agendas Google et iCloud et reporte Microsoft. Il faut aussi Outlook et Microsoft 365, sans projet développeur à créer par l'utilisateur et sans serveur Fuze.

## Décision

- Microsoft passe par Microsoft Graph, avec le moteur de l'ADR 0032 : `fuze accounts connect microsoft`, la même synchronisation, le même cache, le même trousseau.
- L'application Fuze OS est un client public enregistré chez Microsoft (Azure), point de terminaison `common` (comptes personnels et professionnels). Pas de secret : PKCE protège l'échange du code, par le même récepteur sur `127.0.0.1` que Google. Son identifiant est public et vit dans `accounts.toml` (`microsoft_client_id`), comme celui de Google. Vide, la connexion Microsoft refuse avec un message clair.
- Permissions : `offline_access`, `User.Read` (l'adresse du compte) et `Calendars.Read`, en lecture seule. Les contacts Microsoft ne sont pas pris en charge dans cette version.
- Les occurrences viennent de `calendarView`, récurrences développées par Graph, en UTC (`Prefer: outlook.timezone="UTC"`). Un événement sur la journée reste une date civile, sa fin le jour suivant, comme chez Google.
- Microsoft renouvelle le jeton de rafraîchissement à chaque usage : la synchronisation enregistre le nouveau dans le trousseau.
- Microsoft n'offre pas de révocation d'un client public par API : la déconnexion supprime le secret, la sélection et le cache locaux ; l'accès se retire aussi sur le compte Microsoft, comme le mot de passe d'application d'iCloud.

## Conséquences

- Il faut enregistrer l'application chez Microsoft (client public, redirection `http://127.0.0.1/oauth2/callback`) et poser son identifiant dans `accounts.toml` avant qu'un compte se connecte. Une organisation peut refuser le consentement à une application tierce : l'erreur s'affiche.
- Pas de nouvelle dépendance : `oauth2`, `reqwest` et `chrono` servent déjà à Google.
