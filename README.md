# Better Ping Display — portage Horizon

Portage du mod Minecraft Java **Better Ping Display** de [vladmarica](https://github.com/vladmarica/better-ping-display)
(branche `1.21.x`, publié aussi sous le nom Quintinity) vers **Horizon**, en mod client WebAssembly.

Le mod affiche le ping de chaque joueur en millisecondes dans la liste des joueurs (Tab), au lieu des seules
barres de connexion. Il fonctionne seul côté client : le serveur n'a pas besoin de l'avoir.

- Identifiant du mod : `betterpingdisplay`
- Version : `1.0.0`
- Auteur du port : Xileon-exe — auteur d'origine : vladmarica (Quintinity)
- Licence : MIT, celle de l'original (voir [LICENSE](LICENSE))
- API mod : 0.2, build Horizon `7ec3f5b` (Nightly 2026-12-13), toolchain Rust 1.99.1
- Côté : `client` seulement

## Installation

1. Copier `betterpingdisplay.hmod` dans `%APPDATA%\horizon\horizon-mods\`.
2. Ajouter `mod.betterpingdisplay:true` dans `%APPDATA%\horizon\horizon-mods.txt`.
3. Redémarrer le jeu, rejoindre un monde ou un serveur, et tenir Tab.

## Réglages

Le fichier est `config/betterpingdisplay-client.toml`, avec le même nom et les mêmes clés que l'original.
Il est écrit avec ses valeurs par défaut au premier lancement, et relu quand il change sur le disque.

| Clé | Défaut | Effet |
|---|---|---|
| `textColor` | `#A0A0A0` | Couleur du texte du ping. Sans effet quand `autoColorText` est `true` |
| `textFormatString` | `%dms` | Format du texte. Doit contenir `%d`, remplacé par la valeur du ping |
| `renderPingBars` | `false` | Dans l'original : dessine aussi les barres de ping. Voir la limite ci-dessous |
| `autoColorText` | `true` | Colore le ping selon la latence (bas = vert, haut = rouge) |

Couleurs automatiques, celles de l'original : `#00E676` à 0 ms, `#D6CD30` à 150 ms, `#E53935` à 300 ms et
au-delà, `#535353` quand la latence est inconnue (valeur négative).

L'interrupteur du mod est un réglage d'Horizon, sur la page du mod dans **Options > Mods** :
**Enable Better Ping Display**, actif par défaut. Éteint, le mod ne dessine plus aucun nombre ; la liste
garde les barres du jeu.

Une touche des **Options > Contrôles** bascule le même réglage en jeu, sous le nom « Toggle ping numbers ».
Elle n'a **aucune touche par défaut** : tant que le joueur n'en choisit pas une, l'appui ne fait rien.
La touche et l'interrupteur lisent et écrivent le même réglage, donc l'écran, la touche et la session
suivante ne peuvent pas se contredire.

La page ne porte **aucune ligne de touche** : la touche se choisit uniquement dans **Options > Contrôles**,
comme n'importe quelle autre liaison.

**Ping Text Size** règle la taille du nombre : 50 %, 75 %, 100 % (le défaut), 125 % ou 150 %. La police du
jeu n'a qu'une taille, donc toute taille autre que 100 % est dessinée par `gui_paint` sous une pose GUI qui
met les glyphes à l'échelle. Le nombre est posé sur des pixels d'écran entiers (`gui_scale`), pour ne jamais
dessiner les glyphes à une position fractionnaire, ce qui rendait le texte flou. Un texte plus petit laisse
plus de place aux pseudos longs.

## Compiler

```sh
cargo horizon-mod build --wasm    # écrit target/horizon-mod/betterpingdisplay.hmod
cargo horizon-mod check
cargo test
cargo fmt --check
cargo clippy --all-targets
```

`cargo horizon-mod check` télécharge le SDK épinglé dans `.horizon/sdk/` (jamais versionné ni empaqueté),
vérifie la compilation pour la machine et pour `wasm32`, puis liste ce que le mod utilise de l'API.

## Choix de portage

Le relevé complet est dans [PARITY.md](PARITY.md). Ce qu'il faut retenir :

- **Le build épinglé n'a pas les crochets dédiés à la liste des joueurs.** Le Mixin de l'original remplace
  l'icône de ping d'une ligne. L'API 0.2 du build `F1BB66F` (nightly du 2026-11-22) n'expose ni
  `tab_list_latency_width` ni `tab_list_latency_draw` : ces deux crochets n'existent que dans un nightly
  plus récent. Le port utilise donc les crochets disponibles : `client_tab_list` (nom, latence et largeur
  du nom de chaque joueur) et `gui_layer_post` sur la couche `minecraft:tab_list` (dessin après la liste).
- **Conséquence visible :** chaque nombre est dessiné dans la case de ping de sa propre ligne, à
  l'intérieur de la ligne du joueur, aligné à droite à un pixel du bord droit. La case fait 13 px et son
  icône reste dessinée sous le nombre : `renderPingBars` n'a donc aucun effet dans ce port. Un nombre plus
  large que 13 px (`1234ms` fait environ 36 px) s'étend vers la gauche sur la fin du nom du joueur le plus
  long, mais il ne sort jamais de sa ligne. Le réglage **Ping Text Size** réduit cette place prise.
- **La géométrie est recopiée du jeu**, pas inventée : largeur d'une ligne = visage de 9 px + nom le
  plus large + case de ping de 13 px, rangées de 9 px, 20 rangées par colonne, 5 px entre deux colonnes,
  marge de 50 px, liste à 10 px du haut, une ligne d'en-tête comptée 9 + 1 px. Ces valeurs viennent du
  code de rendu de la liste du build épinglé (`horizon-client-render/src/tab_list.rs`, `build_layout`).
- **Chaque joueur a sa propre case de ping.** Au-delà de 20 joueurs, la liste passe en plusieurs
  colonnes (la colonne vaut `index / lignes`, comme dans le jeu) et chaque colonne de joueurs a sa
  colonne de pings. C'est la correction de la 0.1.2 : la 0.1.1 dessinait tous les nombres dans une
  seule colonne hors du panneau, donc les joueurs au-delà de la vingtième ligne se superposaient.
- **La colonne ne s'affiche que quand la liste est affichée.** Le crochet `gui_layer_post` tourne à chaque
  image, donc le mod refait le test du jeu : touche de liste des joueurs (`key.playerlist`, avec
  `key.keyboard.tab` en secours), état F1 (`hud_mode`), et règle du jeu qui cache la liste dans un monde
  solo avec un seul joueur (`client_server().integrated_local`). Conséquence voulue : en solo avec un seul
  joueur, tenir Tab n'affiche rien, comme dans le jeu.
- **Le fichier de config est gardé tel quel** : les quatre clés de l'original et leurs commentaires, une
  seule source pour elles. Les réglages de la page **Options > Mods** n'existent pas dans le fichier de
  l'original : l'interrupteur, le choix de la touche et la taille du texte sont des ajouts du port. La
  touche des contrôles écrit le même réglage, pas une seconde valeur.
- **Le formatage du texte est réimplémenté** (`%d`, `%%`, drapeaux `-`/`0` et largeur) parce que Rust n'a
  pas de `String.format` à format variable. L'arrondi des couleurs suit `Math.round` de Java, pas
  `f32::round`, qui arrondit différemment sur les valeurs négatives.
- **L'écran de configuration NeoForge/YACL n'est pas porté** : il dépend de NeoForge et de Yet Another
  Config Lib, qui n'existent pas sur Horizon. Les traductions de l'original sont quand même livrées dans
  `assets/betterpingdisplay/lang/en_us.json`.

## Manifeste

Le schéma de `F1BB66F` refuse tout champ inconnu (`deny_unknown_fields`) et ne connaît pas `ported_from`,
qui existe dans un schéma plus récent : ce champ faisait refuser le `.hmod` par le jeu en 0.1.0. Le crédit de
l'original passe par les champs que ce build accepte : `credits` (vladmarica / Quintinity), `homepage`
(dépôt d'origine), `license` et `license_url` (MIT). Un test unitaire relit `horizon-mod.toml` et échoue sur
tout champ que le schéma épinglé ne connaît pas, et sur toute version qui ne correspond pas à `Cargo.toml`.

## Historique

- `1.0.0` : première version stable, rebuild pour `7ec3f5b` (Nightly 2026-12-13). La page du mod ne
  porte plus de ligne « Toggle key » : la touche se choisit dans **Options > Contrôles**. Le nombre est
  posé sur des pixels d'écran entiers. Les 17 fichiers de langue portent les mêmes 19 clés que `en_us`.
- `0.1.6` : line « Toggle key » retirée de la page du mod ; le nombre est posé sur des pixels d'écran
  entiers.
- `0.1.5` : le nombre de ping est décalé à gauche de l'icône de ping du jeu, qui garde les 11 derniers
  pixels de la ligne : plus de chevauchement. Mêmes réglages, mêmes langues, rebuild pour `11cd443`.
- `0.1.4` : les langues de la cible sont ajoutées (`assets/betterpingdisplay/lang/`, 17 fichiers) :
  `en_gb`, `en_ud`, `de_de`, `es_es`, `es_mx`, `es_ar`, `fr_fr`, `it_it`, `ja_jp`, `ko_kr`, `pt_br`,
  `ru_ru`, `tr_tr`, `uk_ua`, `zh_cn` et `zh_tw`, avec les mêmes clés que `en_us`. `en_ud` est
  retourné avec la table de glyphes du jeu. Le HUD et le code ne changent pas.
- `0.1.2` : nombres placés dans la case de ping de chaque ligne, une case par joueur ; plus de nombres
  superposés sur un serveur très peuplé.
- `0.1.1` : `ported_from` retiré du manifeste (le build épinglé refusait le `.hmod`), colonne cachée
  quand la liste ne s'affiche pas.
- `0.1.0` : premier portage.

## Contenu du dépôt

```
Cargo.toml            crate Rust, SDK épinglé dans [package.metadata.horizon]
Cargo.lock
horizon-mod.toml      manifeste : id, version, côté, licence, ported_from
src/lib.rs            les crochets
src/logic.rs          couleurs, formatage, config et géométrie de la liste, avec les tests unitaires
assets/betterpingdisplay/lang/en_us.json   traductions de l'original
icon.png              logo de l'original, sur un carré transparent
LICENSE               licence MIT de l'original, avec les deux auteurs
PARITY.md             relevé de parité avec l'original
```

## Crédits

- Mod d'origine : [Better Ping Display](https://github.com/vladmarica/better-ping-display) par vladmarica
  (Quintinity), licence MIT, Copyright (c) 2018 Vlad Marica.
- Portage Horizon : Xileon-exe, 2026.
