# 0022 Pas de CI hébergée : les hooks vérifient tout

Date : 05/10/2026

## Contexte

La CI de GitHub Actions (ADR 0020) lançait `tools/machine test/all` à chaque push. Sur un dépôt privé, ses minutes se paient, et une suite complète en prend une dizaine. Les runners ne sont pas toujours disponibles : le 05/10/2026, trois runs ont été annulés sans avoir démarré.

## Décision

- Plus de workflow GitHub Actions.
- Le hook `pre-commit` lance `test/all` à chaque commit, comme avant.
- Le hook `pre-push` vérifie chaque commit poussé (format du message, règles de structure de `test/lint.d/decisions.sh` sur toute la branche) puis relance `test/all`. Il rattrape un commit fait avec `--no-verify`.
- Le mainteneur fusionne une PR en local (`git merge`, puis `git push`), jamais par le bouton de GitHub : son propre `pre-push` passe alors sur ce qui arrive dans `main`.

## Conséquences

- Les hooks se contournent sur le poste d'un développeur. Le dernier filtre est le `pre-push` du mainteneur, qui tourne sur sa machine quand il pousse `main`.
- Si le dépôt devient public, les minutes d'Actions deviennent gratuites : la CI pourra revenir, avec la protection de `main`.
