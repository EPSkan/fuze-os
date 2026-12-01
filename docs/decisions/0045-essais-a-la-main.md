# 0045 Les essais du bureau se font à la main, pas par une IA

Date : 10/10/2026.

## Contexte

Les règles demandaient à une IA de prouver chaque changement dans la VM : capture lue pour un changement visible, test d'acceptation qui passe pour un comportement, chiffres pour un effet. En pratique, une IA passe plus de temps à démarrer la VM, à attendre son verrou, à injecter des touches et à relire des captures qu'à écrire le changement. Un dialogue resté ouvert (le trousseau qui garde le clavier) suffit à fausser une capture. Et ce que l'IA voit ne remplace pas l'essai d'une personne qui utilise le bureau.

## Décision

- Une IA ne lance ni la VM ni ses tests (`tools/vm`, `test/vm.d`), ne prend pas de capture et n'écrit pas de nouveau test d'acceptation.
- Elle livre avec `test/all` vert : lints, tests unitaires (Node, Rust, bash avec binaires simulés), vérification de la config Hyprland. Ils tournent sans VM et le hook les impose.
- Le comportement visible s'essaie à la main, par un humain, sur une vraie machine ou dans la VM. La PR dit ce qui a été essayé, ou « non essayé ».
- Les outils de la VM et les tests d'acceptation existants restent, pour les humains. Un test de `test/vm.d` qu'un changement rend faux se corrige ou se supprime dans le même commit.

## Conséquences

- Une issue écrite pour une IA a pour critère de fin `test/all` vert et un essai à la main, pas une capture ni un test d'acceptation.
- Un comportement peut arriver sur `main` sans avoir été vu marcher : la PR le dit, et la relecture en tient compte.
- Les tests d'acceptation existants ne sont plus garantis à jour s'ils ne sont pas lancés par un humain.
