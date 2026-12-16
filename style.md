# Style « Brume jovienne » — guide pour reproduire le look de Jovian

Ce document décrit le design de l'app **Jovian** (notes Markdown, Rust + egui) pour qu'une autre app puisse avoir le même look. Source de vérité dans le code : `app/src/ui/theme.rs` (couleurs, rayons, ombres, durées), `ui/vapeur.rs` (fond animé), `ui/widgets.rs` (composants), `ui/fonts.rs` (polices), `ui/markdown.rs` et `ui/syntax.rs` (rendu du texte et du code).

Les valeurs sont données en hexadécimal et en px (egui : 1 unité = 1 px logique), donc directement réutilisables en CSS, SwiftUI, Qt, etc. La section « Tokens CSS » les regroupe.

---

## 1. Esprit

- **Planète gazeuse verte** : fond vert-noir, larges bandes de vapeur vert lime qui dérivent lentement derrière l'interface, accent lime.
- **Minimaliste, sans distraction** : une page vide, quelques icônes en haut à droite, des panneaux qui flottent.
- **Doux et arrondi** : grands rayons, police ronde (Nunito), pas de bordures dures.
- **Verre teinté** : barre et panneaux semi-transparents, la vapeur se devine derrière.
- **Vivant mais discret** : petites animations (survol, clic, apparition), lueur verte au survol. Jamais de mouvement brusque.
- **Thème sombre uniquement.** Aucune infobulle (elles faisaient ramer l'app).
- **Règle d'or** : aucune couleur, rayon, ombre ou durée en dur dans les composants ; tout vient d'un seul fichier de thème.

---

## 2. Stack et bibliothèques

| Rôle | Choix |
|---|---|
| Langage / UI | Rust ≥ 1.95, `eframe` / `egui` **0.38** (rendu `wgpu`), desktop macOS / Windows / Linux |
| Icônes | `egui-phosphor` 0.15, features `regular` + `fill` (Phosphor Icons : trait fin au repos, **pleine** quand actif) |
| Polices | **Nunito** (texte et interface) + **JetBrains Mono** (code), embarquées via `include_bytes!`, licence SIL OFL |
| Markdown | `pulldown-cmark` 0.13 + rendu maison (pour avoir du vrai gras ; `egui_commonmark` n'en fait pas) |
| Coloration du code | `syntect` 5.3 (`parsing`, `regex-fancy`) + `two-face` 0.5 (~200 syntaxes de `bat`), thème syntect construit depuis `theme::syntax` |
| Autres | `dirs`, `serde_json`, `trash` (corbeille système), `muda` (menu macOS natif) |

Pas de framework de widgets externe : tout est dessiné avec `Painter` / `Frame` / `Mesh`, d'où la cohérence.

```toml
eframe = "0.38"
pulldown-cmark = { version = "0.13", default-features = false }
egui-phosphor = { version = "0.15", features = ["regular", "fill"] }
syntect = { version = "5.3", default-features = false, features = ["parsing", "regex-fancy"] }
two-face = { version = "0.5", default-features = false, features = ["syntect-fancy"] }
```

Si l'autre app n'est pas en egui : garder les **valeurs** (couleurs, tailles, rayons, durées, polices Nunito + JetBrains Mono, icônes Phosphor) et refaire les composants avec la techno de l'app.

---

## 3. Couleurs

Tout est une teinte verte (hue ≈ 90–100°) sur fond presque noir. Les couleurs viennent de l'icône de l'app (bandes lime `#78AC00`, olive `#5A8A00`, ombre `#2C4A00`).

### Fonds et surfaces

| Token | Valeur | Usage |
|---|---|---|
| `VOID` | `#080D05` | Fond de la fenêtre, derrière la vapeur |
| `BAR` | `#0E1609` alpha `0xD8` (≈ 85 %) | Barre du haut (laisse deviner la vapeur) |
| `PANEL` | `#10190A` alpha `0xE0` (≈ 88 %) | Panneaux latéraux (verre teinté) |
| `CARD` | `#172410` | Cartes, menus, fenêtres, bulles |
| `CARD_HOVER` | `#213416` | Carte survolée, bouton survolé |
| `CARD_CURRENT` | `#2B4513` | Élément actif/ouvert, en-tête de tableau, bulle utilisateur |
| `BORDER` | `#263A18` | Traits de contour 1 px |
| `CODE_BG` | `#0F170A` | Blocs de code, code en ligne, tableaux, champs de saisie « extrêmes » |

### Texte

| Token | Valeur | Usage |
|---|---|---|
| `TEXT` | `#E6F0D6` | Texte principal |
| `TEXT_DIM` | `#9DB38A` | Secondaire (citations, libellés, icônes au repos) |
| `TEXT_FAINT` | `#748A64` | Indications (placeholder), commentaires de code |
| `CODE_TEXT` | `#C5E39A` | Texte de code sans catégorie |
| `LINK` | `#7FD8B4` | Liens (vert jade, distinct de l'accent), souligné 1 px |

### Accent

| Token | Valeur | Usage |
|---|---|---|
| `ACCENT` | `#8CC21A` | Bouton actif, curseur de texte, puces, liseré, lueur |
| `ACCENT_BRIGHT` | `#B4E44A` | Titres H1, en-têtes de tableau, survol fort, anneau de focus |
| `ACCENT_DEEP` | `#4E7A0A` | Barres de citation, bordure de survol, séparateurs |
| `ON_ACCENT` | `#0B1205` | Texte/icône posé **sur** l'accent |
| `SELECTION` | `#8CC21A` alpha `0x5A` (≈ 35 %) | Sélection de texte |

### Vapeur (fond animé)

`CLOUD_LIGHT #78AC00`, `CLOUD_MID #5A8A00`, `CLOUD_DARK #2C4A00`.

### États

| Token | Valeur | Usage |
|---|---|---|
| `DANGER` | `#F07A62` | Erreur, suppression, lignes retirées |
| `DANGER_BG` | `#2C140E` | Fond d'erreur, toast d'erreur, pastille de suppression |
| `ADDED_BG` | `#1A2E0A` | Fond des lignes ajoutées (texte en `ACCENT_BRIGHT`) |

### Coloration du code (`theme::syntax`, sur `CODE_BG`)

| Catégorie | Valeur | Remarque |
|---|---|---|
| Mots-clés (`fn`, `if`, `return`…) | `#B4E44A` | = `ACCENT_BRIGHT` |
| Chaînes | `#7FD8B4` | = `LINK` |
| Commentaires | `#748A64` | = `TEXT_FAINT` |
| Nombres, constantes (`true`, `None`) | `#E3C06E` | ambre doux |
| Fonctions | `#D4F09C` | lime pâle |
| Types, classes, attributs, balises | `#7CC8D8` | vert-bleu |
| Opérateurs, ponctuation | `#9DB38A` | = `TEXT_DIM` |

### Contraste (test automatisé `readable_contrast`)

Les couleurs sont validées en WCAG, **y compris sur le fond le plus clair que la vapeur peut produire** (deux bandes superposées au maximum). Minimums garantis : `TEXT` ≥ 7 (sur vapeur, code, carte survolée), `TEXT_DIM` ≥ 4,5, `TEXT_FAINT` ≥ 3 sur vapeur (≥ 4,5 dans le code), `LINK` ≥ 4,5, `ON_ACCENT` sur `ACCENT` ≥ 4,5, `DANGER` sur `DANGER_BG` ≥ 4,5, toutes les couleurs syntaxiques ≥ 4,5 sur `CODE_BG`. **Si on change une couleur, relancer ce test** (dans l'autre app, en écrire un équivalent).

---

## 4. Typographie

- **Texte et interface : Nunito** (variable, axe `wght`). Poids : normal **500**, gras **800**, très gras (grands titres) **900**. Italique : `Nunito-Italic`.
- **Code : JetBrains Mono**, poids 400.
- **Icônes : Phosphor** (`regular`, et `fill` pour l'état actif / survol de la croix).
- egui ne gère pas les graisses : chaque graisse est une famille nommée (`bold`, `italic`, `bold-italic`, `heavy`, `icons-fill`) avec `wght` fixé via `FontTweak::coords`. Les polices d'egui servent de secours (emoji, symboles).

| Style | Taille | Police |
|---|---|---|
| Corps (`BODY_SIZE`) | 18 | Nunito 500 |
| Bouton | 15,5 | Nunito 500 |
| Petit texte | 13 | Nunito 500 |
| Code (`CODE_SIZE`) | 15,5 | JetBrains Mono |
| H1 | 34 | Nunito 900, couleur `ACCENT_BRIGHT` |
| H2 | 27 | Nunito 900 |
| H3 | 22 | Nunito 800 |
| H4 | 20 | Nunito 800 |
| H5+ | 18 | Nunito 800 |
| Titre de carte de note | 16,5 | Nunito 800, centré, tronqué avec « … » |
| Étiquette de bouton court (« MD ») | 13 | Nunito 900 |
| Icônes de la barre | 17 | Phosphor |
| Texte monospace de l'écran d'appel | 11 | JetBrains Mono |

---

## 5. Formes, ombres, lueur

**Rayons** : `SM 8`, `MD 12`, `LG 16`, `XL 22`.
- `SM` : boutons/widgets, blocs de diff. `SM + 2` (10) : boutons d'icône de la barre.
- `MD` : blocs de code et tableaux.
- `LG` : cartes de note, champs de saisie, menus, fenêtres, bulles de chat.
- `XL` : panneaux latéraux, toast, boîtier de l'écran d'appel.
- Bulles de chat : le coin « côté émetteur » est presque droit (`SM / 2` = 4), les trois autres en `LG`.

**Traits** : 1 px `BORDER` partout ; survol : 1 px `ACCENT_DEEP` ; focus clavier : 2 px `ACCENT_BRIGHT` (extérieur pour les boutons, intérieur pour les cartes) ; champ en édition : 1,5 px `ACCENT`.

**Ombre flottante** (panneaux, menus, fenêtres, toast) : décalage `(0, 10)`, flou 28, étalement 0, noir alpha 150.

**Lueur verte** (survol, élément actif) : décalage 0, flou 18, étalement 1, couleur `ACCENT` × (0,45 × force), force de 0 à 1. Boutons : force = max(survol, actif × 0,6). Cartes : max(survol, courant × 0,5). Écran d'appel : 0,35 au repos, jusqu'à ~1 quand Jovian parle.

**Dégradés** : lignes et rectangles dégradés faits avec un maillage de sommets colorés (`fade_line`, `fade_rect`), sans shader. Exemples : bord bas de la barre `ACCENT` avec opacités `[0, 0.15, 0.45]` (s'éclaire vers la droite) ; règle `---` du Markdown `[0, 0.5, 0.8, 0.5, 0]`, 2 px de haut.

---

## 6. Mouvement

| Constante | Valeur | Usage |
|---|---|---|
| `FAST` | 0,12 s | survol des boutons, croix |
| `NORMAL` | 0,22 s | survol des cartes, animation par défaut des widgets |
| `SLOW` | 0,4 s | état « courant », apparitions, onde de clic, panneaux, toast |
| `STAGGER` | 0,04 s | décalage entre deux cartes de note (max 12 cartes décalées) |
| `AMBIENT_FPS` | 30 | images/s de la vapeur et du point « non enregistré » |

Easings : `cubic_out` (apparitions, onde) et `back_out` (état actif qui « gonfle », toast, coche).

Comportements récurrents :
- **Survol d'un bouton** : fond `CARD_HOVER`, lueur, icône `TEXT_DIM` → `TEXT`, icône remontée de 1 px.
- **Clic** : le widget s'enfonce de 1,5 px (rétrécit) + **onde** : cercle `ACCENT_BRIGHT` à 35 % d'opacité qui grandit depuis le point cliqué (rayon = diagonale × `cubic_out`) en 0,4 s en s'effaçant, contour `ACCENT` à 60 %.
- **Actif** : pastille `ACCENT` pleine qui gonfle jusqu'à 108 % puis se pose (`back_out`), icône en `ON_ACCENT` et en version `fill`.
- **Carte de note** : survol → s'éclaircit, monte de 2 px, brille ; courante → fond `CARD_CURRENT`, bordure `ACCENT_DEEP`, liseré lime vertical de 4 px à 7 px du bord gauche qui pousse depuis le centre (hauteur = carte − 20).
- **Apparition d'un contenu** (changement de note/vue) : fondu + montée de 18 px en 0,4 s. **Cartes de la liste** : fondu + glissement de 28 px depuis la droite, en cascade (`STAGGER`).
- **Toast d'erreur** : en bas au centre, remonte de 40 px avec `back_out`, `max_width` 520.
- **Indicateur d'enregistrement** : point lime de 4 px avec halo qui pulse (sinus, 3 rad/s) tant que la note n'est pas enregistrée ; après enregistrement, une coche `fill` `ACCENT_BRIGHT` apparaît (`back_out`) et s'efface en 1,2 s.
- Fenêtre en arrière-plan : la vapeur se fige (aucun repaint).

---

## 7. Fond : la vapeur

Ce qui donne l'ambiance. Dessinée en premier à chaque image, sur la couche de fond ; **tous les panneaux sont transparents** par-dessus (`panel_fill = TRANSPARENT`).

- Fond de fenêtre : `VOID`.
- **9 bandes** diagonales floues, du bas gauche vers le haut droit (axe de la diagonale `(1, -0.62)` normalisé, comme sur l'icône), qui dérivent en travers, ondulent et « respirent ».
- Chaque bande est un maillage : 7 sommets en travers × 29 en longueur (28 segments), couleurs de sommet du transparent au vert puis au transparent, le GPU interpole. ~1 500 sommets au total, aucun shader.
- Profil en travers (position −1…1 → opacité relative) : `-1→0`, `-0.6→0.25`, `-0.25→0.75`, `0→1`, `0.25→0.75`, `0.6→0.25`, `1→0`.
- **Opacité maximale d'une bande : 0,16** (garde la vapeur discrète et le texte lisible ; le test de contraste s'en sert).
- Respiration : largeur × `1 + 0.15·sin(t·0.21 + phase)`. Ondulation : `amplitude · sin(u/λ·2π + t·0.35 + phase)`.
- Dérive : `pos = (offset + vitesse·t) mod (1 + 2·demi-largeur) − moitié`, la bande ressort de l'autre côté.

| # | Couleur | Alpha | Offset | Demi-largeur | Vitesse | Ondul. | Longueur d'onde | Phase |
|---|---|---|---|---|---|---|---|---|
| 1 | DARK | 0.16 | 0.00 | 0.16 | 0.006 | 0.020 | 0.9 | 0.0 |
| 2 | MID | 0.12 | 0.13 | 0.07 | 0.009 | 0.015 | 0.6 | 1.3 |
| 3 | LIGHT | 0.10 | 0.27 | 0.05 | 0.012 | 0.012 | 0.5 | 2.1 |
| 4 | DARK | 0.14 | 0.40 | 0.12 | 0.007 | 0.025 | 1.1 | 0.7 |
| 5 | MID | 0.11 | 0.55 | 0.06 | 0.010 | 0.014 | 0.7 | 3.4 |
| 6 | LIGHT | 0.08 | 0.66 | 0.04 | 0.014 | 0.010 | 0.45 | 4.2 |
| 7 | DARK | 0.15 | 0.78 | 0.14 | 0.005 | 0.022 | 1.0 | 5.0 |
| 8 | MID | 0.10 | 0.90 | 0.05 | 0.011 | 0.016 | 0.55 | 0.4 |
| 9 | LIGHT | 0.07 | 1.02 | 0.035 | 0.013 | 0.011 | 0.4 | 2.8 |

(offsets, demi-largeurs, vitesses, ondulations et longueurs d'onde sont des fractions de la **diagonale** de la fenêtre ; vitesses en diagonale par seconde.)

Interrupteur de performance : `motion::AMBIENT = false` fige la vapeur (si l'app rame au redimensionnement).

Équivalent web : un `<canvas>` ou ~9 `div` en `linear-gradient` transparent → vert → transparent, `filter: blur`, rotés d'environ −32°, animés en translation lente.

---

## 8. Mise en page

### Fenêtre
- Taille initiale **900 × 700**, minimum **400 × 300**.
- **Barre de titre transparente** (macOS : `fullsize_content_view`, titre et barre natifs masqués) : les boutons rouge/jaune/vert restent, la barre est dessinée par l'app.
- Icône d'app : fond vert, bandes lime diagonales (`assets/icon.png`).

### Structure

```
┌──────────────────────────────────────────────────────────┐
│ ░ barre du haut, 40 px, verre BAR        ⊕ ◉ MD ▭ ✎ ● ░ │ ← icônes alignées à DROITE
│──────────── trait lime dégradé 1 px ─────────────────────│
│                                         ┌──────────────┐ │
│   Zone centrale                         │ Panneau      │ │
│   marges 28 × 18                        │ flottant     │ │
│   éditeur OU aperçu Markdown            │ (notes OU    │ │
│   scroll vertical                       │  Ask Jovian) │ │
│                                         └──────────────┘ │
└──────────────────────────────────────────────────────────┘
        toast d'erreur centré en bas, par-dessus
```

- **Barre du haut** : `Panel::top`, hauteur exacte **40**, marge horizontale 10, fond `BAR`, pas de séparateur natif. Trait de 1 px en bas : `ACCENT` avec opacités `[0, 0.15, 0.45]`. Boutons en `right_to_left`, espacés de 6. De droite à gauche : Nouvelle note, Panneau des notes, Aperçu MD (`MD`), Ask Jovian (alien), indicateur d'enregistrement (18 × 28), dossier des notes.
- **Zone centrale** : `CentralPanel` sans cadre, marge intérieure **28 horizontale / 18 verticale**, `ScrollArea` verticale. Éditeur plein champ sans cadre, sans bordure, texte `TEXT`, curseur `ACCENT` 2 px, placeholder `# Nouvelle note` en `TEXT_FAINT`.
- **Panneaux latéraux** (à droite, un seul ouvert à la fois, redimensionnables, repliables avec animation) :
  - Notes : largeur par défaut **320**, plage 200–500.
  - Ask Jovian : par défaut **360**, plage 280–560.
  - Le `Panel` lui-même est transparent avec marges `gauche 4 / droite 10 / haut 10 / bas 10` ; dedans, une **carte flottante** : fond `PANEL`, contour 1 px `BORDER`, rayon `XL` (22), ombre flottante, marge intérieure 10.
- **Liste de notes** : cartes pleine largeur, hauteur **52**, espacement vertical **10**, croix de suppression (28 × 28) à gauche de chaque carte, état vide : icône nuage 34 px `TEXT_FAINT` + « Aucune note » en `TEXT_DIM`.
- **Espacements egui globaux** : `item_spacing (8, 6)`, `button_padding (12, 6)`, `menu_margin 8`, hauteur interactive min **28**.

---

## 9. Composants

**Bouton d'icône** (barre) : 36 × 28, rayon 10, icône 17 px. Repos : transparent, icône `TEXT_DIM`. Survol : fond `CARD_HOVER` + lueur. Actif : pastille `ACCENT`, icône `ON_ACCENT` en version `fill`. Curseur main. Détails d'animation en §6.

**Boutons egui « fantômes »** (menus, boutons standards) : invisibles au repos, teintés `CARD_HOVER` au survol (contour 1 px `ACCENT_DEEP`, texte `ACCENT_BRIGHT`, légère expansion de 1 px), `ACCENT` plein au clic avec texte `ON_ACCENT`. Rayon `SM`.

**Carte** (`note_card`) : voir §6. Fond `CARD` → `CARD_HOVER` → `CARD_CURRENT`, rayon `LG`, bordure 1 px `BORDER` → `ACCENT_DEEP`, titre centré.

**Champ de renommage** : même taille que la carte, fond `CARD_HOVER`, contour 1,5 px `ACCENT`, rayon `LG`, texte centré 16,5 px gras.

**Croix de suppression** : icône `X` 17 px `TEXT_FAINT` ; au survol, pastille `DANGER_BG` de 13 px de rayon apparaît, croix en `DANGER` et version `fill`. Si la suppression a échoué : icône `WARNING` en `DANGER`.

**Menu contextuel** : fond `CARD`, rayon `LG`, contour `BORDER`, ombre flottante, largeur min 150, entrées « icône + 3 espaces + libellé » (ex. `PENCIL_SIMPLE   Renommer`).

**Champ de saisie du chat** : fond `CARD`, rayon `LG`, marge `12 × 8`, hauteur de base 92 (grandit jusqu'à 160 de texte), contour `BORDER` au repos / `ACCENT_DEEP` au focus, placeholder « Demande à Jovian… » en `TEXT_FAINT`.

**Bulles de chat** : utilisateur → fond `CARD_CURRENT`, texte 15 px `TEXT`, coin haut-droit en `SM/2`. Assistant → fond `CARD` + contour `BORDER`, coin haut-gauche en `SM/2`, marge `12 × 10`, rendu Markdown compact (échelle 0,82). Légendes et métadonnées en 13 px `TEXT_FAINT`.

**Bloc de diff** (modification de la note) : fond `CODE_BG`, contour `BORDER`, rayon `SM`, marge 8. Lignes retirées : préfixe « − », `DANGER` sur `DANGER_BG`. Lignes ajoutées : préfixe « + », `ACCENT_BRIGHT` sur `ADDED_BG`.

**Écran d'appel** (Ask Jovian, motif signature) : carte `CARD` en rayon `XL` avec lueur pulsante qui s'intensifie quand Jovian parle, avatar alien derrière une vitre (rayon `LG`), lignes de balayage, parasites (bruit pseudo-aléatoire), vignettage, bande lumineuse `ACCENT_BRIGHT` à 14 % qui défile, indicateurs en monospace 11 px `TEXT` (point rouge `DANGER` qui clignote, barres d'activité `ACCENT`).

**Toast d'erreur** : fond `DANGER_BG`, contour 1 px `DANGER` à 50 %, rayon `XL`, marge `16 × 10`, icône `WARNING_CIRCLE` 18 px `DANGER` + texte 15 px `TEXT`.

---

## 10. Rendu Markdown

Rendu maison (`pulldown-cmark` → `LayoutJob`), options : barré, listes de tâches, tableaux. Échelle 1,0 en aperçu, 0,82 dans le chat.

- Texte `TEXT` ; H1 et en-têtes de tableau `ACCENT_BRIGHT` ; citations `TEXT_DIM` ; liens `LINK` soulignés 1 px ; barré 1,5 px de la couleur du texte.
- **Code en ligne** : JetBrains Mono 15,5, texte `CODE_TEXT`, fond `CODE_BG`.
- **Bloc de code** : fond `CODE_BG`, contour 1 px `BORDER`, rayon `MD` (12), marge 12, nom du langage en haut à droite en 11 px `TEXT_FAINT` monospace, coloration syntect (§3).
- **Citation** : barre verticale de 4 px `ACCENT_DEEP` (coins 2), décalage de 14 px par niveau d'imbrication.
- **Règle `---`** : 2 px, dégradé `ACCENT` `[0, 0.5, 0.8, 0.5, 0]`, 10 px d'air avant, 12 après.
- **Titre H1 uniquement** : « souligné de vapeur », trait de 3 px en dégradé `ACCENT` `[0.9, 0.5, 0]`, 4 px sous le texte, longueur = largeur du titre × 1,2 (min 120 px, sans dépasser le bord), puis 6 px d'air.
- **Tâches** : case `SQUARE` (vide) ou `CHECK_SQUARE` en `fill` (faite), icônes Phosphor, en `ACCENT`.
- **Tableaux** : fond `CODE_BG`, rayon `MD`, en-tête sur `CARD_CURRENT` (coins hauts arrondis), séparateurs 1 px `BORDER` (trait sous l'en-tête en `ACCENT_DEEP`), padding de cellule `12 × 7`, colonnes plafonnées (110 px min) quand la place manque, alignement des colonnes respecté.
- Espacements : 6 px après une liste, 8 px après un bloc, 2 px entre éléments de liste.

---

## 11. Tokens CSS (pour une app web ou Electron/Tauri)

```css
:root {
  /* surfaces */
  --void: #080d05;
  --bar: rgb(14 22 9 / .85);
  --panel: rgb(16 25 10 / .88);
  --card: #172410;
  --card-hover: #213416;
  --card-current: #2b4513;
  --border: #263a18;
  --code-bg: #0f170a;

  /* texte */
  --text: #e6f0d6;
  --text-dim: #9db38a;
  --text-faint: #748a64;
  --code-text: #c5e39a;
  --link: #7fd8b4;

  /* accent */
  --accent: #8cc21a;
  --accent-bright: #b4e44a;
  --accent-deep: #4e7a0a;
  --on-accent: #0b1205;
  --selection: rgb(140 194 26 / .35);

  /* vapeur */
  --cloud-light: #78ac00;
  --cloud-mid: #5a8a00;
  --cloud-dark: #2c4a00;

  /* états */
  --danger: #f07a62;
  --danger-bg: #2c140e;
  --added-bg: #1a2e0a;

  /* syntaxe */
  --syn-keyword: #b4e44a;
  --syn-string: #7fd8b4;
  --syn-comment: #748a64;
  --syn-number: #e3c06e;
  --syn-function: #d4f09c;
  --syn-type: #7cc8d8;
  --syn-punct: #9db38a;

  /* formes */
  --r-sm: 8px; --r-md: 12px; --r-lg: 16px; --r-xl: 22px;
  --shadow-float: 0 10px 28px rgb(0 0 0 / .59);
  --glow: 0 0 18px 1px rgb(140 194 26 / .45);

  /* mouvement */
  --t-fast: .12s; --t-normal: .22s; --t-slow: .4s;

  /* typo */
  --font-ui: "Nunito", system-ui, sans-serif;
  --font-code: "JetBrains Mono", ui-monospace, monospace;
  --fs-body: 18px; --fs-code: 15.5px; --fs-button: 15.5px; --fs-small: 13px;
}

body {
  background: var(--void);
  color: var(--text);
  font: 500 var(--fs-body)/1.5 var(--font-ui);
  color-scheme: dark;
}
::selection { background: var(--selection); }
a { color: var(--link); text-decoration: underline; }
h1 { font: 900 34px var(--font-ui); color: var(--accent-bright); }
h2 { font: 900 27px var(--font-ui); }
h3 { font: 800 22px var(--font-ui); }
code { font: 400 var(--fs-code) var(--font-code); color: var(--code-text); background: var(--code-bg); }
caret-color: var(--accent);
```

---

## 12. Recette pour une autre app egui

1. Copier les trois polices (`Nunito.ttf`, `Nunito-Italic.ttf`, `JetBrainsMono.ttf` + licences OFL) dans `assets/fonts/`, et `ui/fonts.rs` (familles nommées par graisse + Phosphor `regular`/`fill`).
2. Copier `ui/theme.rs` tel quel et appeler `theme::apply(&cc.egui_ctx)` dans `App::new` ; implémenter `clear_color` avec `VOID.to_normalized_gamma_f32()`.
3. Copier `ui/vapeur.rs` et appeler `vapeur::paint(&ctx)` au tout début de `ui()` ; garder `panel_fill = TRANSPARENT`.
4. Copier `ui/widgets.rs` (`icon_button`, `note_card`, `ripple`, `fade_line`, `fade_rect`, `appear`, `save_indicator`) pour les composants.
5. Fenêtre : `with_fullsize_content_view(true)`, `with_titlebar_shown(false)`, `with_title_shown(false)`, taille 900 × 700, min 400 × 300.
6. Mise en page : barre du haut 40 px à droite, panneaux latéraux en cartes flottantes `PANEL` rayon 22, zone centrale marges 28 × 18.
7. Pour du Markdown / du code : copier `ui/markdown.rs` et `ui/syntax.rs`.
8. Copier le test `readable_contrast` et l'adapter aux surfaces de la nouvelle app.
9. Changer l'identité (nom, icône, avatar) en gardant la palette : seule l'icône change, le « verre vert » reste.

### Pièges egui à éviter (déjà rencontrés)
- Le verrou du contexte n'est **pas réentrant** : jamais `ui.input`, `ui.ctx()` ou `ui.data` dans une fermeture `ui.data_mut` / `ui.input` (l'app se fige) ; lire l'heure **avant** `data_mut`.
- `Id::new` est déprécié : utiliser `Id::unique`.
- Un panneau s'élargit si son contenu déborde : `ScrollArea::horizontal` pour les contenus larges, `.wrap()` sur les `Label` en mise en page horizontale.
- Pas d'infobulles.
- Pas de menu Édition natif sur macOS (il volerait ⌘C / ⌘V à egui).
