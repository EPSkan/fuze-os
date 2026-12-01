# 0067 Licence PolyForm Noncommercial

Date : 01/12/2026.

## Contexte

Le dépôt devient public. La licence n'était pas choisie : AGENTS.md écartait tout code GPL pour garder deux portes ouvertes, libre ou commerciale. Le mainteneur veut que chacun puisse lire, utiliser, modifier et partager le code, à deux conditions : qui le reprend dit d'où il vient, et personne d'autre que lui n'en fait un usage commercial.

## Décision

- Le code est sous PolyForm Noncommercial 1.0.0 (`LICENSE`, texte officiel). Elle permet l'usage, la modification et la redistribution à des fins non commerciales, et oblige à transmettre la licence et sa ligne `Required Notice:` avec toute copie.
- C'est une licence à source disponible, pas une licence open source au sens de l'OSI : le README et les docs ne le présentent jamais comme open source.
- Le titulaire garde seul le droit de vendre une licence commerciale. Pour que cette porte reste ouverte après la première contribution extérieure, `CONTRIBUTING.md` demande à chaque contributeur d'accorder au titulaire le droit d'utiliser et de relicencier sa contribution, y compris commercialement.
- Le logo, les photos et la voix de Fuze III n'entrent pas dans la licence (`THIRD_PARTY_NOTICES.md`).
- Le paquet `fuze` livre `LICENSE` et `THIRD_PARTY_NOTICES.md` dans `/usr/share/licenses/fuze`. Les PKGBUILD de `fuze` et `fuze-contacts` déclarent `PolyForm-Noncommercial-1.0.0`.

Rejeté : Apache 2.0 et MIT, qui autorisent l'usage commercial ; la GPL, qui l'autorise aussi et ferait de chaque reprise un projet GPL.

## Conséquences

- Notre code n'intègre ni ne lie toujours aucun code GPL : la GPL interdit d'ajouter la restriction non commerciale. Les paquets GPL installés à côté (noyau, outils, pack d'icônes MacTahoe) gardent la leur.
- Les patches QEMU de `mac/` sont un dérivé de QEMU : ils restent sous GPL 2, publiés avec le dépôt.
- Une distribution Linux ou un dépôt de paquets qui n'accepte que des licences libres ne reprendra pas Fuze OS tel quel.
