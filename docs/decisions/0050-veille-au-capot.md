# 0050 Le capot fermé met en veille, verrou d'abord

Date : 10/10/2026.

## Contexte

Le capot était ignoré (`HandleLidSwitch=ignore`) au nom de la règle « aucune mise en veille automatique », née de quatre écrans noirs au réveil du PC AMD en août 2026. Sur le Lenovo, un capot fermé a donc vidé la batterie : on ne peut pas voyager avec le portable. Il faut la veille au capot, comme sur un Mac.

## Décision

- logind met en veille quand le capot se ferme, sur batterie comme sur secteur (`HandleLidSwitch=suspend`, `HandleLidSwitchExternalPower=suspend`). Avec un autre écran branché ou une station d'accueil, logind ignore le capot (`HandleLidSwitchDocked=ignore`) et le panneau s'éteint seul (`monitors.lua`). Le bouton d'alimentation reste au bureau (`power.lua`).
- La règle d'AGENTS.md devient « aucune veille sur minuteur » : l'inactivité éteint l'écran et verrouille, jamais plus. La machine ne dort que demandée : capot, bouton d'alimentation, menu.
- `fuze session guard`, service utilisateur `fuze-sleep-guard`, tient un *delay inhibitor* de logind. À l'annonce d'une veille (`PrepareForSleep`), il demande le verrou et attend que le shell le confirme, puis libère : l'écran montre le verrou au réveil, jamais la session ouverte. Comme logind n'attend que `InhibitDelayMaxSec` (5 s), le verrou est aussi demandé dès que le capot se ferme.
- Au réveil, la garde rallume les écrans : Hyprland les garde dans l'état d'avant la veille, et ouvrir le capot n'est pas une entrée qui les rallume. C'était la cause des écrans noirs d'août 2026.
- La VM n'a pas de capot : son image ignore celui que les tests jouent (`90-vm.conf`).

## Conséquences

- La durée de veille dépend du matériel : un Ryzen mobile n'a souvent que la veille *s2idle* (`/sys/power/mem_sleep`), qui consomme plus qu'une veille S3. Tenir des jours demanderait l'hibernation après un délai (`suspend-then-hibernate`), qui exige un espace d'échange sur disque : le système n'a que zram (ADR 0024). À traiter à part.
- Une veille sans session (écran de connexion) n'a rien à verrouiller : logind dort directement.
