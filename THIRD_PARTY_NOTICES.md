# Mentions de tiers

## Phosphor icons

Les glyphes de `shell/Commons/glyphs.js`, hors logos de marques, viennent de Phosphor (https://phosphoricons.com), graisses Bold et Fill, convertis en tracés. Ils sont sous licence MIT, dont la condition est de garder la mention qui suit dans toute copie, y compris le système livré. Le lint `test/lint.d/icons.sh` vérifie qu'elle est là.

```
MIT License

Copyright (c) 2023 Phosphor Icons

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## Logo Fuze

`rootfs/usr/share/fuze/brand/fuze-head.svg` est le F du logo de la chaîne YouTube de Fuze III, tracé au vecteur depuis son avatar ; `fuze-logo.svg` le suit du mot « FUZE » dessiné avec les contours de Montserrat Black (OFL 1.1, The Montserrat Project Authors). Tous deux passent en `currentColor` pour suivre le thème. Le F est la marque de Fuze III : il n'est pas sous la licence du code.

Le paquet `fuze-app-icons` porte aussi deux dessins composés de ces marques, `be.fuze.Settings` (le F) et `system-file-manager` (Didier, `brand/didier.svg`) : ils ne prennent pas la licence GPL du pack MacTahoe.

## Photos de Fuze

`fuze.png` de `rootfs/usr/share/fuze/wallpapers/3-le-pc/` et `4-le-colis/`, les photos de `rootfs/usr/share/fuze/avatars/` et les têtes de `rootfs/usr/share/fuze/heads/` sont des images des vidéos de Fuze III (chaîne YouTube @FuzeIII, et « Moi c'est Doug » pour Doug, son chien) et de captures de ses vidéos partagées sur r/FuzeLeVrai, recadrées ou détourées. Les étiquettes « LE PC » et « LE COLIS » sont dessinées avec les contours de Montserrat Black Italic (OFL 1.1, The Montserrat Project Authors). Ces photos sont l'image de Fuze III : elles ne sont pas sous la licence du code.

## Image de l'accueil

`rootfs/usr/share/fuze/welcome/notre.jpg` est le mème « Communist Bugs Bunny » (Know Your Meme), une image de Bugs Bunny, personnage de Warner Bros., sous la faucille et le marteau. Elle n'est pas sous la licence du code.

## Adwaita icons

Le thème d'icônes Fuze (`/usr/share/icons/Fuze`) est produit à la construction du paquet par `packaging/stage` : les icônes de lieux d'Adwaita (projet GNOME, https://gitlab.gnome.org/GNOME/adwaita-icon-theme), passées en gris de même luminosité. Adwaita est sous licence LGPL 3 ou CC BY-SA 3.0, au choix ; ces versions modifiées gardent la même licence.

## QEMU et virglrenderer

`mac/runtime` télécharge et construit QEMU (GPL 2) et virglrenderer (MIT) pour le Mac. Le patch `mac/qemu/opengl-macos-dbus-iosurface.patch` modifie QEMU : il est sous GPL 2 ou ultérieure, comme QEMU.

Le bundle Mac embarque aussi GLib (LGPL 2.1 ou ultérieure), PCRE2 et libslirp (BSD), libffi, libepoxy et Pixman (MIT), ainsi que proxy-libintl (LGPL 2.1 ou ultérieure). Les textes de licence des composants sont livrés dans `Contents/Resources/licenses`. Les versions, archives, empreintes et instructions de reconstruction sont dans `mac/runtime` et `mac/dependencies` ; les patches QEMU et VirGL sont dans `mac/`.

## Logos d'apps

Les logos de Brave, Spotify, Discord, Obsidian et Ghostty (`shell/Commons/glyphs.js`, `*-mark`) viennent de Simple Icons (simpleicons.org, CC0 1.0) ; celui d'Orca de son dépôt (stablyai/orca, `resources/logo.svg`, MIT). Ce sont des marques de leurs propriétaires : elles désignent leur app dans le dock et le lanceur, rien d'autre.

## MacTahoe

Le paquet séparé `fuze-app-icons` fournit les dessins d'apps MacTahoe (https://github.com/vinceliuice/MacTahoe-icon-theme) et ses dossiers, en sept couleurs, sous GPL 3 ou ultérieure. Leurs fichiers `COPYING` et `AUTHORS` sont livrés dans `/usr/share/licenses/fuze-app-icons`. Les sources exactes et leurs sommes sont dans son PKGBUILD. Les limites de provenance des dessins et des marques sont documentées dans l'ADR 0017.

## Disco con Tutti

`rootfs/usr/share/fuze/sounds/login.ogg` est un extrait de « Disco con Tutti » de Kevin MacLeod (incompetech.com), sous licence Creative Commons Attribution 4.0 (https://creativecommons.org/licenses/by/4.0/). Modifié : les 6 premières secondes, avec un fondu de sortie et un volume normalisé.

## Voix de Fuze

Les sons d'événements de `rootfs/usr/share/fuze/sounds/` (tous sauf `login.ogg`) sont des répliques de Fuze III découpées dans ses vidéos (chaîne YouTube @FuzeIII), passées en mono avec un volume normalisé. Ils sont la voix de Fuze III : ils ne sont pas sous la licence du code.

| Fichier | Réplique | Vidéo |
|---|---|---|
| `notification.ogg` | « C'est quoi ? » | J'ai aménagé le Van de mes Rêves ! (`n8cbTfcOkY0`, 6:14) |
| `screenshot.ogg` | « Donc on va jeter un petit coup d'œil… Bim ! Voilà ! » | LE PILLAGE LE PLUS DINGUE DE MA VIE ! (`tAOuuEzFPgc`, 2:18) |
| `trash.ogg` | « Allez, bah voilà, tu me supprimes mon virus. » | Je Rempli mon Ordi de Virus jusqu'à ce qu'il s'allume plus (`ZK-ehbZMrjk`, 10:13) |
| `lock.ogg` | « Attends… hop, on le freeze, hop, on freeze l'autre » | JE FORCE UN CHEATER A CREUSER UN GROS TROU ! (`EFUvkWs4-iw`, 1:28) |
| `sleep.ogg` | « Allez, bonne nuit. » | On a construit une Maison entièrement en Terre ! (`BVA2BaSO-e0`, 29:42) |
| `denied.ogg` | « Non ! Non ! Non ! » | J'ai rendu Minecraft 1853% plus NUL... (`4qqYNYp5MyY`, 7:50) |
| `logout.ogg` | « À la prochaine, à plus ! » | J'ai aménagé le Van de mes Rêves ! (`n8cbTfcOkY0`, 48:17) |
| `restart.ogg` | « Vous connaissez la chanson : le pouce bleu, l'abonnement » | Je Rempli mon Ordi de Virus jusqu'à ce qu'il s'allume plus (`ZK-ehbZMrjk`, 13:04) |
| `shutdown.ogg` | « Salut tout le monde, c'était Fuze, à la prochaine, à plus ! » | Je Rempli mon Ordi de Virus jusqu'à ce qu'il s'allume plus (`ZK-ehbZMrjk`, 13:15) |
| `updating.ogg` | « Bon bah du coup, c'est parti pour me faire détruire mon PC ! » | Je Rempli mon Ordi de Virus jusqu'à ce qu'il s'allume plus (`ZK-ehbZMrjk`, 6:16) |
| `update.ogg` | « Bisous ! C'est une bonne chose de faite. » | On a Construit une Cabane en Film Plastique (`34FQ46Nq6pA`, 14:24) |
| `usb.ogg` | « Ça, c'est une clé USB qui contient un virus. » | J'ai déposé 100 Clés USB avec un Virus... (`4ejQXO_m834`, 0:00) |
| `battery.ogg` | « Aïe aïe aïe aïe aïe ! » | J'ai truqué une compétition de Build pour Gagner... (`XUFoHvXry5c`, 15:35) |
| `wake.ogg` | « Coucou… Didier est en vie ! » | JE N'AURAIS JAMAIS DU LE TROLLER... (`LEQ9GlbcB40`, 9:36) |
| `installed.ogg` | « C'est trop bien et trop débile à la fois. » | On a construit une Maison entièrement en Terre ! (`BVA2BaSO-e0`, 12:39) |
| `removed.ogg` | « Tu veux quoi ? Je vais te ban, moi ! » | LE PILLAGE LE PLUS DINGUE DE MA VIE ! (`tAOuuEzFPgc`, 40:28) |
| `destructive.ogg` | « Oui, c'est une idée débile. » | Je Rempli mon Ordi de Virus jusqu'à ce qu'il s'allume plus (`ZK-ehbZMrjk`, 0:06) |
| `connected.ogg` | « Let's go ! » | On a Construit une Cabane en Film Plastique (oui c'est débile) (`34FQ46Nq6pA`, 7:49) |
| `bluetooth.ogg` | « Salut tout le monde, c'est Fuze ! » | LE PILLAGE LE PLUS DINGUE DE MA VIE ! (`tAOuuEzFPgc`, 0:01) |
| `welcome.ogg` | « Ça, c'est le PC que je viens d'acheter. » | Je Rempli mon Ordi de Virus jusqu'à ce qu'il s'allume plus (`ZK-ehbZMrjk`, 0:00) |
| `didier.ogg` | « Non, non, non… Didier ! Didier, t'es débile ! » | J'AI INSTALLÉ 300 MODS SUR MINECRAFT ET... (`JmMaK-7O4EM`, 1:39) |
| `objectively.ogg` | « 100 %, objectivement. » | J'ai suivi ce joueur jusqu'à sa base pour le piller... (`gKnI2-gE3Yc`, 12:47) |
| `failed.ogg` | « Non ! Oh non… » | On a construit une Maison entièrement en Terre ! (`BVA2BaSO-e0`, 17:54) |
| `refused.ogg` | « Non, non, non, non, non. » | J'ai aménagé le Van de mes Rêves ! (`n8cbTfcOkY0`, 17:20) |
| `performance.ogg` | « Oh non, c'est de la lave ! » | LE PILLAGE LE PLUS DINGUE DE MA VIE ! (`tAOuuEzFPgc`, 1:03:52) |
| `offline.ogg` | « Non, je t'en supplie ! » | 24h pour trouver un Gisement de Pétrole (en France) (`tb6q_OVZQQg`, 17:43) |
| `blocked.ogg` | « Je pense que c'est une très mauvaise idée. » | On a construit une Maison entièrement en Terre ! (`BVA2BaSO-e0`, 37:22) |
| `loud.ogg` | « C'est peut-être une très mauvaise idée, mais bon. » | J'ai aménagé le Van de mes Rêves ! (`n8cbTfcOkY0`, 2:41) |
