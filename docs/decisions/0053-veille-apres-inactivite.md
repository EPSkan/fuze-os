# 0053 L'inactivité met en veille, chaque délai selon l'alimentation

Date : 13/10/2026, délais par alimentation le 14/10/2026.

## Contexte

La règle « aucune veille sur minuteur » (AGENTS.md, ADR 0050) contournait les quatre écrans noirs au réveil du PC AMD, en août 2026. Leur cause est corrigée : au réveil, la garde rallume les écrans (ADR 0050). Le contournement ne protège plus rien et coûte la batterie : le Lenovo laissé ouvert éteint son écran, puis reste éveillé jusqu'à se vider.

## Décision

- La règle est levée. Après l'inactivité réglée, le shell lance `fuze session suspend` : verrou, puis veille.
- Chaque délai se règle sur batterie et sur secteur, dans Réglages, page Énergie : verrou, écrans éteints, veille (`idle.battery.*`, `idle.plugged.*`). 0 désactive. Par défaut, sur batterie 3, 5 et 15 minutes. Sur secteur 10, 15 et 30.
- Une VM ne dort jamais d'elle-même (`fuze-hw-virtual`) : son hôte dort pour elle.
- Brancher ou débrancher applique les délais de l'autre source. Un délai qui change repart de zéro, sur un moniteur d'inactivité neuf.
- Une app qui retient l'inactivité (une vidéo en lecture) empêche aussi la veille.

## Conséquences

- Une veille longue sur batterie reste limitée par *s2idle* sur Ryzen mobile (ADR 0050, conséquences).
