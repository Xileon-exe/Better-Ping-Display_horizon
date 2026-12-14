# Parité — Better Ping Display (original) → portage Horizon

Relevé d'une ligne par comportement de l'original (branche `1.21.x`, version 1.2.0), avec son état dans
le port. Rien n'est retiré en silence.

États : **porté** (même comportement), **approximé** (comportement proche, écart décrit), **bloqué**
(l'API du build épinglé ne le permet pas), **hors portée** (n'a pas de sens sur Horizon).

Build de référence : API 0.2, Horizon `F1BB66F` (nightly du 2026-11-22, jeu 26.3), toolchain 1.99.1.

## Contexte : les crochets de la liste des joueurs

L'original est un Mixin sur `PlayerTabOverlay` : il remplace l'appel `renderPingIcon` d'une ligne et
agrandit la case de ping de `13` à `58` px. L'API 0.2 **de ce build** n'a aucun crochet pour cette liste :

- `tab_list_latency_width` et `tab_list_latency_draw`, qui font exactement ce travail, existent dans un
  nightly plus récent du dépôt Horizon, pas dans `F1BB66F` ;
- `hud_layer_bounds("minecraft:tab_list")`, qui donnerait la boîte de la liste, n'existe pas non plus ici ;
- ce qui existe : `ClientHost::client_tab_list()` (nom affiché, latence, mode de jeu de chaque joueur,
  dans l'ordre dessiné), `GUI_LAYER_POST` sur `minecraft:tab_list`, et un `DrawContext` pour mesurer et
  dessiner du texte.

Le port emploie donc la seule voie possible ici : lire la liste, recopier la géométrie du jeu, dessiner
après la couche de la liste.

## Afficher le ping en nombre dans la liste des joueurs

| Comportement de l'original | État | Détail |
|---|---|---|
| Afficher le ping de chaque joueur en nombre | porté | Une ligne de texte par joueur listé, dessinée par `gui_layer_post` sur `minecraft:tab_list`. |
| Texte dans la case de ping de la ligne du joueur | porté | Chaque nombre est aligné à droite juste avant l'icône de ping du jeu, qui garde les 11 derniers pixels de sa ligne ; le nombre s'arrête 2 px avant le bord droit. Le texte ne sort jamais de la ligne : s'il est plus large que la place libre, il s'arrête au bord gauche du contenu de la ligne (après le visage). |
| Remplacer l'icône de ping de la ligne | approximé | Aucun crochet ne retire l'icône : elle reste à sa place, et le nombre est dessiné à sa gauche, plus aucun chevauchement. Cause exacte : `tab_list_latency_draw` absent du build `F1BB66F`. |
| Élargir la case de ping (13 → 58 px) | bloqué | La largeur de la liste est calculée par le jeu ; aucun crochet ne la change. Cause exacte : `tab_list_latency_width` absent du build `F1BB66F`. Un nombre plus large que la place libre recouvre donc la fin du nom du joueur le plus long, sans jamais quitter sa ligne ni toucher l'icône. |
| Plus de 20 joueurs (plusieurs colonnes) | porté | La liste répartit les joueurs en colonnes (20 rangées au plus, `index / lignes` comme dans le jeu) et chaque colonne de joueurs a sa propre colonne de pings. Deux nombres ne peuvent donc plus se superposer : la 0.1.1 les dessinait tous dans une seule colonne hors du panneau, et les joueurs au-delà de la vingtième ligne tombaient sur la même position. |
| Ombre portée sous le texte | porté | L'original appelle `GuiGraphics.drawString(font, texte, x, y, couleur)`, qui dessine une ombre ; le port passe `shadow = true`. |
| Lire la latence de chaque joueur (`PlayerInfo.getLatency`) | porté | `client_tab_list().entries[].latency`, même valeur (moyenne lissée par le serveur, négative si inconnue). |
| Afficher aussi le joueur local | porté | La liste du client contient le joueur local ; il a sa ligne comme les autres. |
| Afficher quand la latence est inconnue (par ex. `-1ms` en gris) | porté | Aucun test de signe avant le dessin, comme dans l'original. |
| Ordre des lignes | porté | `client_tab_list()` donne les entrées dans l'ordre dessiné par le jeu. |
| Position des lignes | approximé | Recopiée du code de rendu du build épinglé : 10 px du haut, 9 px par ligne, 20 lignes par colonne, 5 px entre deux colonnes, 9 + 1 px par ligne d'en-tête ; la case de ping est la fin de chaque ligne. Un objectif `list` (score à droite des noms) élargit les lignes sans que le mod puisse le lire : les cases sont alors un peu à gauche de la bonne position. |
| Largeur de nom pour le calcul | porté | `ClientHost::text_width` sur le texte affiché de chaque joueur, la même mesure que le jeu. |
| Colonne de visage | approximé | Le jeu ajoute 9 px quand il dessine les têtes (mode en ligne). Le port le suppose toujours vrai ; un serveur hors mode en ligne décale les nombres de 9 px vers la droite. Cette information n'est pas lisible par un mod. |
| Écran étroit, liste à plusieurs colonnes | porté | Les rangées sont réparties en colonnes au-delà de 20 joueurs, comme le jeu, et la colonne est ramenée dans l'écran. |
| Ne dessiner que quand la liste est affichée | porté | `gui_layer_post` tourne à chaque image ; le mod refait le test du jeu : `ClientHost::mapping("key.playerlist")` (`down`, secours `is_key_down("key.keyboard.tab")`), `hud_mode() == AllVisible` pour F1, et `client_server().integrated_local` avec au plus un joueur listé pour le cas solo. |
| Liste affichée par un objectif `list` dans un monde solo | approximé | Le jeu montre la liste dans un monde solo quand un objectif `list` existe, même avec un seul joueur ; ce build ne permet pas de lire cet objectif, donc le mod garde la colonne cachée dans ce cas précis. Rien ne s'affiche au lieu de nombres sans liste. |

## Couleur du texte

| Comportement de l'original | État | Détail |
|---|---|---|
| Couleur selon la latence (`autoColorText = true`) | porté | `PingColors` recopié : `#00E676` à 0 ms → `#D6CD30` à 150 ms → `#E53935` à 300 ms, gris `#535353` si négatif. |
| Interpolation par canal, arrondi de Java | porté | `Math.round(x)` = `floor(x + 0.5)` réimplémenté ; `f32::round` arrondit différemment sur les négatifs. |
| Couleur fixe `textColor` quand `autoColorText` est faux | porté | Même `#A0A0A0` par défaut, alpha `0xFF000000` appliqué comme dans l'original. |
| Couleur hexadécimale validée (`#` + hexadécimal, `Integer.parseInt`) | porté | Même validation, moins de 6 chiffres et alpha compris. Une valeur refusée garde son défaut. |

## Format du texte

| Comportement de l'original | État | Détail |
|---|---|---|
| `textFormatString` avec `%d` remplacé par le ping | porté | `%d` remplacé par la latence, `%%` donne `%`, drapeaux `-`, `0` et largeur (`%5d`, `%-5d`, `%05d`) comme Java. |
| Format refusé s'il ne contient pas `%d` | porté | Même validation ; un format sans `%d` garde le défaut `%dms`. |
| Deux `%d` dans le format | approximé | Java lève `MissingFormatArgumentException` et casse la ligne ; le port remplace chaque `%d` par la même valeur, pour ne jamais casser l'affichage. |
| Conversion inconnue (`%s`, `%f`…) | approximé | Java lève une exception pendant le dessin ; le port laisse le texte tel quel (`%s` reste `%s`). |
| Texte libre autour de `%d` | porté | Repris tel quel. |

## Fichier de configuration

| Comportement de l'original | État | Détail |
|---|---|---|
| `config/betterpingdisplay-client.toml` | porté | Même nom, mêmes clés, même ordre, mêmes commentaires. |
| Défauts `#A0A0A0` / `%dms` / `false` / `true` | porté | Identiques. |
| Relecture à chaud quand le fichier change | porté | `config_reloading`, comme `ModConfigEvent.Reloading`. |
| `renderPingBars` (dessiner aussi les barres) | bloqué | Les barres du jeu sont toujours dessinées ici : l'option est lue et conservée, mais elle n'a aucun effet visible. Cause exacte : `Flow::Cancel` n'existe que sur `tab_list_latency_draw`, absent de ce build. |
| Écran de configuration NeoForge (`ConfigurationScreen`) et YACL (`YaclConfigScreenFactory`) | bloqué | Dépendent de NeoForge et de Yet Another Config Lib ; Horizon n'expose ni l'un ni l'autre. Le fichier reste modifiable à la main ; la page Options > Mods porte à la place l'interrupteur, le choix de la touche et la taille du texte. |
| Interrupteur du mod (absent de l'original) | ajout du port | `SettingSpec::toggle("enabled")`, actif par défaut, sur la page Options > Mods. Éteint, `gui_layer_post` ne dessine rien. Une touche des Options > Contrôles (`KeyRegistration::new("toggle", "key.keyboard.unknown")`, donc sans touche par défaut) bascule le même réglage par `consume_click` et `set_setting`. |
| Choix de la touche (absent de l'original) | ajout du port, partiel | `SettingSpec::choice("toggle_key")` : la première option garde la liaison des Options > Contrôles, les autres (`F6` à `F12`, `G`, `H`, `J`, `K`, `L`, `N`, `M`, aucune) sont lues par `is_key_down` avec une bascule par appui. Un choix montre la touche active et permet de la changer sans quitter la page ; ce build n'a pas de widget de capture et aucun appel n'écrit une liaison, donc une touche libre n'est pas assignable ici (elle l'est dans Options > Contrôles). |
| Taille du texte du ping (absente de l'original) | ajout du port | `SettingSpec::choice("ping_text_size")` : 50, 75, 100 (défaut), 125 ou 150 %. La police du jeu n'a qu'une taille : hors 100 %, les glyphes sont dessinés par `gui_paint` sous une pose `PoseOp::Scale`, centrés sur la rangée de 9 px. |
| Traductions de l'écran de config (`betterpingdisplay.configuration.*`) | porté | Vingt-deux clés : les neuf de l'original, le libellé et l'explication de l'interrupteur, le libellé de la touche (`betterpingdisplay.key.toggle`), et les dix du choix de touche et de la taille. Dans les dix-sept langues livrées. |

## Divers

| Comportement de l'original | État | Détail |
|---|---|---|
| Mod client seul, serveur vanilla accepté | porté | `side = "client"` dans le manifeste ; aucun crochet serveur, aucune dépendance de serveur. |
| Licence MIT conservée, auteur d'origine crédité | porté | Texte de la licence inchangé, avec `Copyright (c) 2018 Vlad Marica` et `Copyright (c) 2026 Xileon-exe (Horizon port)`. Le crédit passe par `credits`, `homepage`, `license` et `license_url` : `ported_from` existe dans un schéma plus récent mais pas dans celui de `F1BB66F`, qui refuse tout champ inconnu. |
| Le manifeste ne porte que des champs connus du schéma épinglé | porté | Test unitaire `the_manifest_holds_only_fields_the_pinned_schema_knows`, plus `the_manifest_version_matches_the_crate` : un champ inconnu ou une version qui ne suit pas `Cargo.toml` fait échouer `cargo test`. |
| Icône du mod | porté | `icon.png` : le logo de l'original (234 × 94) centré sur un carré transparent de 234 × 234. |

## Évolution d'API qui débloquerait le reste

Livrer dans le build épinglé les deux crochets `tab_list_latency_width` (largeur de la case de ping) et
`tab_list_latency_draw` (dessin dans la case, `Flow::Cancel` pour cacher les barres), qui existent déjà
dans un nightly plus récent du dépôt Horizon : avec eux, le texte remplace l'icône dans la ligne et
`renderPingBars` reprend son sens.

## Vérification

- `cargo horizon-mod build --wasm`, `cargo horizon-mod check`, `cargo test`, `cargo fmt --check`,
  `cargo clippy --all-targets` : voir le récapitulatif de livraison.
- Les tests unitaires de `src/logic.rs` couvrent les trois couleurs d'ancrage, l'arrondi de Java, le format
  `%d` et ses drapeaux, la validation des couleurs, la lecture du fichier de config, la visibilité de la
  liste (touche, F1, monde solo), la géométrie de la liste (une ligne, en-tête, quatre colonnes, écran
  étroit), le placement du texte dans la case de ping (alignement à droite, ping à quatre chiffres sur un
  nom long, aucune position partagée sur une liste de 80 joueurs), et le manifeste contre les champs du
  schéma épinglé.
- Le rendu en jeu n'a pas pu être observé ici : aucun client Horizon n'est disponible dans cet
  environnement. À vérifier en jeu : Tab dans un monde, puis chacun des quatre réglages.
- Note de test : dans un monde solo avec un seul joueur, le jeu n'affiche pas la liste des joueurs, même
  avec Tab tenu. Ce n'est pas un défaut du mod, et la colonne reste cachée dans ce cas. Il faut un serveur,
  ou un monde solo avec un invité, pour voir la liste et donc la colonne.
