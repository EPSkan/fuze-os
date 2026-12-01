# 0057 Les emoji de Noto

Date : 14/10/2026.

## Contexte

Le système n'installait aucune police d'emoji : un emoji s'affichait en carré vide, dans les apps, les notifications, le terminal et le navigateur. La police d'Apple n'est pas redistribuable. Parmi les emoji libres : Noto Color Emoji (Google, OFL), Twemoji (CC-BY), OpenMoji (CC-BY-SA), Fluent Emoji (Microsoft, MIT). Fluent, en volumes dégradés, ressemble le plus à Apple ; un premier essai l'a livré dans un paquet à nous. Le mainteneur préfère le dessin de Noto.

## Décision

- Les emoji sont ceux de Noto Color Emoji, le paquet `noto-fonts-emoji` d'Arch, sur les deux architectures.
- Le thème la nomme (`font.emoji`). La règle fontconfig que `fuze appearance` écrit la place juste après la police du texte, en `sans-serif` comme en `monospace`, et en fait la famille `emoji`.
- Elle entre dans les `depends` du paquet `fuze`, dont la règle fontconfig la nomme : `fuze update` l'apporte aux machines déjà installées.
- Le paquet Fluent (`fuze-emoji`) disparaît ; une migration le retire là où il a été installé.

## Conséquences

- Une dizaine de Mo à l'installation, des mises à jour qui suivent Arch, et les emoji récents couverts.
