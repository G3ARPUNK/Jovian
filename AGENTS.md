# AGENTS.md : Jovian

Ce fichier s'adresse aux assistants IA (Claude Code, Codex, Cursor…) qui travaillent dans ce dépôt. Il contient le plan, l'avancement et les détails techniques. Le `README.md` reste court : description, icône et guide de compilation, rien d'autre.

## Règles de travail

- Le propriétaire du projet parle **français** : réponses, commentaires de code et documentation en français.
- **Après chaque modification**, mettre à jour la section « Avancement » ci-dessous, et la structure du code si elle change. Ne modifier le `README.md` que si la description, l'icône ou la compilation changent.
- Ne pas réécrire la section « Plan d'origine » : c'est la vision du propriétaire. On peut seulement y ajouter des remarques à côté.
- Avant de rendre la main : `cargo fmt`, `cargo clippy --all-targets` (aucun avertissement), `cargo test`.
- Les vérifications visuelles sont faites par le propriétaire. Si tu lances l'app pour tester, arrête **seulement ton processus** (par son PID), jamais avec `pkill jovian`, qui fermerait aussi l'instance qu'il est en train d'utiliser.
- Minimalisme : l'app doit rester la plus simple possible. Il n'y a plus de système de plugins : chaque fonctionnalité est intégrée directement au code, dans son propre module quand c'est possible.

## Avancement

**MVP : terminé. Système de plugins : retiré (Supprimer, Dossier, Texte intégrés). Thème « Brume jovienne » : fait. Ask Jovian : fait, à valider visuellement. Jovian modifie la note : fait, à valider visuellement.**

| Fonctionnalité | État |
| --- | --- |
| Fenêtre sombre, barre de titre intégrée | ✅ |
| **Thème « Brume jovienne »** (vert comme l'icône) : vapeur animée en fond, polices Nunito + JetBrains Mono, boutons et cartes animés, bulle d'erreur, Markdown restylé (voir « Thème » plus bas) | ✅ |
| Boutons en haut à droite : dossier, MD, panneau des notes, nouvelle note | ✅ |
| Éditeur de texte Markdown | ✅ |
| **⌘Z mot par mot** dans l'éditeur (avant : tout le passage tapé sans pause d'1 s était annulé d'un coup) | ✅ |
| ⌘S : enregistre en `.md` dans `~/Documents/Jovian/notes/` | ✅ |
| Panneau des notes : liste et réouverture | ✅ |
| Rendu MD : titres en grand, vrai gras et vrai italique, barré, listes, code, citations, **tableaux** (en-tête vert, alignement `:---:`, colonnes trop larges qui passent à la ligne, défilement horizontal s'il reste trop large) | ✅ |
| **Coloration des blocs de code** (aperçu MD et Ask Jovian) : ~200 langages (Rust, Swift, Dockerfile, TypeScript, Python, TOML…), couleurs du thème, nom du langage en haut à droite du bloc. Bloc sans langage ou inconnu : une seule couleur. | ✅ |
| **Liens cliquables** dans l'aperçu MD et Ask Jovian : main au survol, clic → **Firefox** (navigateur par défaut si Firefox est absent ; `mailto:` → app par défaut). Les liens relatifs (`note.md`) et ceux des tableaux ne sont pas cliquables. Le texte reste sélectionnable. | ✅ |
| Survol des notes du panneau : éclaircissement, lueur verte et carte qui monte, curseur main, contour au clavier (Tab) | ✅ |
| Icône de l'app : macOS (`.app`), Windows (`.exe`), Linux (fenêtre) | ✅ |
| Lenteur quand la souris passe sur les boutons du haut pendant un redimensionnement | ⚠️ infobulles supprimées, à revérifier (la vapeur animée redessine maintenant en continu à 30 i/s). Si ça rame : `theme::motion::AMBIENT = false`, puis piste suivante : rendu `glow` (OpenGL) au lieu de `wgpu`. |
| Menu macOS Jovian : À propos, Masquer, Quitter | ✅ |
| **Ask Jovian** : bouton alien à gauche de MD, panneau à droite (un seul des deux panneaux à la fois) avec un écran d'appel vidéo animé (Jovian derrière une vitre, balayage, parasites, indicateurs), la conversation et un champ de question. Claude reçoit la note en cours avec chaque question. Entrée envoie, Maj+Entrée va à la ligne, bouton Stop pendant la réponse, « Nouvelle conversation ». Les bulles de réponse ont une largeur fixe : un contenu trop large défile à l'intérieur au lieu de déborder. Le champ de question grandit avec le texte (jusqu'à ~7 lignes, puis il défile) et la conversation rétrécit pour lui laisser la place : avant, une longue question sortait du panneau par le bas. | ✅ (testé de bout en bout avec Claude Code, à vérifier visuellement) |
| **Jovian modifie la note** : sur demande, Jovian ajoute, supprime, remplace du texte ou réécrit la note. Les changements s'appliquent à la fin de la réponse, dans l'éditeur (point « non enregistré », ⌘S pour enregistrer). Une carte par modification dans la conversation (lignes retirées en rouge, ajoutées en vert), et « Annuler les modifications » tant que la note n'a pas changé depuis. | ✅ (testé de bout en bout avec Claude Code, à vérifier visuellement) |
| **Supprimer** : croix à droite de chaque note du panneau, met le fichier à la **corbeille** (récupérable). Si la note ouverte est supprimée, l'éditeur repart d'une note vide. En cas d'échec, un avertissement remplace la croix et l'erreur s'affiche dans une bulle en bas. | ✅ |
| **Renommer** : clic droit sur une note du panneau → Renommer. Un champ remplace la carte ; Entrée ou clic ailleurs valide, Échap annule. Le premier titre de la note devient le nouveau nom (ajouté en haut s'il n'y en a pas) et le fichier est renommé pareil (`mon-titre.md`, suffixe `-2` si pris). Si c'est la note ouverte, l'éditeur suit sans perdre les changements non enregistrés. | ✅ (testé, à vérifier visuellement) |
| **Dossier** : bouton dossier dans la barre du haut, ouvre `~/Documents/Jovian/notes` (Finder, Explorateur, `xdg-open`) | ✅ (intégré, à vérifier) |
| **Texte** : clic droit sur une sélection → Gras, Italique, Code, Titre, Sous-titre. Réappliquer retire la mise en forme. Code sur plusieurs lignes → bloc ```. | ✅ |
| Système de plugins (fenêtre Jovian → Plugins…, recompilation et relance) | 🗑️ retiré : `plugin-api/`, `plugins-host/` et `plugins/` supprimés |
| Autres idées du plan (claude, choix de thèmes, cloud, share) | ⏳ pas commencées, à intégrer directement dans l'app si on les fait |

## Choix techniques

- Interface : **egui / eframe 0.38**, qui demande Rust 1.95 au minimum. Rendu graphique `wgpu`, le choix par défaut d'eframe.
- Rendu Markdown : **maison**, avec `pulldown-cmark` (`app/src/ui/markdown.rs`). `egui_commonmark` a été abandonné : dans egui, « strong » change seulement la couleur du texte, donc il ne produit pas de vrai gras. Les tableaux (option `ENABLE_TABLES`) sont dessinés à la main (`Renderer::show_table`) : chaque case est mise en page à part, et `column_cap` partage la largeur disponible entre les colonnes trop larges, sans descendre sous 110 px (au-delà, le tableau défile).
- Coloration du code : **`syntect`** (moteur de Sublime Text) avec les syntaxes de `bat` fournies par **`two-face`**, intégrées au binaire (rien n'est téléchargé ; +3,3 Mo, binaire release ≈ 21,7 Mo). Regex en pur Rust (`regex-fancy`), aucun thème Sublime : `ui/syntax.rs` construit un thème syntect à partir de `theme::syntax` (catégories → couleurs). Les syntaxes sont chargées au premier bloc de code (`OnceLock`, ~0,1 s une seule fois), et chaque bloc coloré est gardé dans le cache d'egui (`FrameCache`) pour ne pas recolorer à chaque image. Pas d'italique pour les commentaires : JetBrains Mono n'est embarquée qu'en droit. L'éditeur (texte brut) n'est pas coloré.
- Polices **embarquées** dans le binaire (`app/assets/fonts/`, licence OFL) : **Nunito** (texte et interface, ronde mais lisible) et **JetBrains Mono** (code). Ce sont des polices variables : egui ne gère pas les graisses, donc chaque graisse (normal 500, gras 800, très gras 900, italiques) est enregistrée comme une famille nommée avec l'axe `wght` fixé par `FontTweak::coords` (`app/src/ui/fonts.rs`). Un test vérifie que le gras est bien plus large que le normal. Avant, c'était Helvetica Neue lue dans le système, absente sous Windows et Linux.
- Pas d'infobulles : elles faisaient ramer l'app au survol, et le propriétaire n'en veut pas.
- Pas de système de plugins : il a existé (crates recompilées par l'app elle-même), puis a été retiré pour garder l'app simple. Toutes les fonctionnalités sont dans la crate `jovian` (`app/`), seule membre du workspace.
- Menu natif macOS avec `muda` (`app/src/menu.rs`). Pas de menu Édition natif : il intercepterait ⌘C et ⌘V avant egui.
- Corbeille avec la crate `trash`. Sur macOS, elle passe par `NSFileManager` au lieu du Finder (AppleScript), qui demanderait une autorisation (`notes::trash`).
- Icônes : générées depuis `icon.png` par `scripts/make-icons.sh`. L'icône est intégrée au binaire (`with_icon`), en `.icns` dans `Jovian.app` (`scripts/bundle-macos.sh`) et en `.ico` dans l'exécutable Windows (`app/build.rs` + `winresource`). Les icônes des boutons viennent d'`egui-phosphor` (variantes normale et pleine, feature `fill`).

### Thème « Brume jovienne »

Une planète gazeuse verte, comme l'icône. **Toutes les valeurs visuelles** (couleurs, rayons, ombres, durées, tailles de titres) sont dans `app/src/ui/theme.rs` : ne pas coder de couleur ailleurs. `theme::apply` règle aussi les widgets egui standard (menus, boutons, sélection, curseur), qui suivent donc le thème sans retouche.

- **Vapeur** (`ui/vapeur.rs`) : 9 bandes vertes floues en diagonale, qui ondulent et dérivent derrière toute l'interface. Ce sont des `Mesh` aux couleurs de sommet dégradées, sans shader. Redessinées à 30 i/s seulement quand la fenêtre a le focus. Les panneaux sont donc transparents ou semi-transparents. Tout couper : `theme::motion::AMBIENT = false`.
- **Animations** (`ui/widgets.rs`) : lueur verte au survol, enfoncement et onde lumineuse au clic, pastille lime qui gonfle sur le bouton actif (icône pleine), cartes de notes qui montent au survol et apparaissent l'une après l'autre à l'ouverture du panneau, panneau qui glisse (`Panel::show_collapsible`), contenu qui monte en fondu quand on change de note ou d'affichage, point « non enregistré » qui pulse puis coche après ⌘S, bulle d'erreur qui monte avec un rebond.
- **Lisibilité** : le test `readable_contrast` calcule le contraste WCAG des paires importantes, y compris le texte posé sur la vapeur la plus claire possible (`vapeur::MAX_ALPHA`). Changer une couleur peut donc faire échouer `cargo test`, c'est voulu.
- `Id::new` est déprécié dans egui 0.38 : utiliser `Id::unique` (même hachage, stable d'une image à l'autre).
- **Piège** : le verrou du contexte egui n'est pas réentrant. Ne jamais appeler `ui.input(...)`, `ui.ctx()…` ou `ui.data(...)` **à l'intérieur** d'une fermeture `ui.data_mut(|d| …)` / `ui.input(|i| …)` : l'app se fige (ça a figé chaque clic sur un bouton). Lire les valeurs avant. Le test `click_does_not_freeze` simule de vrais clics pour l'attraper.

### Ask Jovian

`app/src/ask.rs` (logique) et `app/src/ui/ask_panel.rs` (panneau). Pas de clé d'API : l'app lance le **Claude Code installé** sur la machine, avec le compte déjà connecté :

```
claude -p --output-format stream-json --verbose --include-partial-messages \
       --tools "" --strict-mcp-config --no-session-persistence --system-prompt <Jovian>
```

- La note, les échanges précédents et la question sont envoyés sur l'entrée standard (`build_prompt`). La conversation est gardée par l'app et renvoyée à chaque question : aucune session n'est enregistrée dans Claude Code (`--no-session-persistence`) et Claude voit toujours la version actuelle de la note.
- **Aucun outil** (`--tools ""`) : Claude ne touche à aucun fichier et ne lance aucune commande. Lancé depuis le dossier des notes.
- **Modifier la note** (`app/src/note_edit.rs`) : Claude écrit dans sa réponse des blocs `<modif><avant>passage exact</avant><apres>nouveau texte</apres></modif>` (`<avant>` vide : ajout à la fin ; `<apres>` vide : suppression) ou `<reecrire>note entière</reecrire>`. Le format est expliqué dans `SYSTEM_PROMPT`. Le panneau les applique **au texte de l'éditeur**, pas au fichier (la note peut ne pas être enregistrée), une seule fois quand la réponse est terminée (`AskPanel::apply_edits`) ; une réponse arrêtée ou en erreur ne change rien. Le passage cherché doit être exact (tolérance : espaces et retours à la ligne autour) ; sinon la carte affiche « Passage introuvable ». `split` découpe la réponse en texte, blocs et bloc en cours d'écriture, pour ne jamais afficher les balises. L'historique renvoyé à Claude remplace les blocs par `[modification de la note appliquée]` (`summarize`). Annuler : `EditState::undo`, seulement si la note est encore exactement celle d'après la modification.
- La réponse arrive par morceaux (`content_block_delta` / `text_delta`), lus dans un thread ; la dernière ligne (`"type":"result"`) signale la fin ou une erreur (`parse_line`).
- Une app lancée depuis le Finder n'a pas le `PATH` du terminal : `find_claude` regarde aussi `~/.local/bin`, `~/.claude/local`, `/opt/homebrew/bin`, `/usr/local/bin`…
- Modèle : `ask::MODEL = Some("sonnet")`. `None` : celui de Claude Code par défaut ; `Some("haiku")` pour des réponses plus rapides.
- Image : `app/assets/jovian.png` (copie réduite à 640 px de `jovian.png`), chargée en texture avec `eframe::icon_data::from_png_bytes`.
- Tests : `parses_stream`, `prompt_contains_note_history_and_question`, `panel_renders_in_every_state`, `wide_reply_stays_inside_panel`, `reply_edits_note_and_undo_restores_it` (le panneau dans tous ses états, sans appeler Claude), les tests de `note_edit`, et `real_claude_roundtrip` / `real_claude_edits_note`, de **vrais** appels ignorés par défaut : `cargo test -- --ignored`.
- Débordement : un panneau egui s'élargit tout seul si son contenu est plus large que lui. Chaque réponse est donc dans un `ScrollArea::horizontal` (elle garde la largeur de la bulle et ne défile que si un élément ne peut pas passer à la ligne), et les tableaux ont le leur. Les bulles de question sont dans une mise en page horizontale (alignées à droite), où egui ne fait pas passer le texte à la ligne : leur `Label` a donc `.wrap()`, sinon une longue question élargit le panneau et toutes les bulles sortent du cadre. Le test `wide_reply_stays_inside_panel` (longue question, tableau, code, carte de modification) vérifie que le panneau ne grandit pas et qu'aucun texte ne sort à gauche ni à droite.
- Champ de question : il grandit avec le texte jusqu'à `INPUT_MAX_TEXT`, puis défile. Sa hauteur est mesurée à la main (`fonts_mut` → `layout`) et passée en `min_scrolled_height` : sans ça, la zone de défilement ne prend que la place restante en bas du panneau et le champ ne grandit jamais. La hauteur du cadre est gardée d'une image à l'autre (`input_height`) pour que la conversation lui laisse la place. Test : `long_question_stays_inside_panel`.
- Le champ de l'éditeur ne prend plus le focus tout seul si un autre champ l'a (sinon il volerait celui d'Ask Jovian quand la note est vide).

### Liens

`Renderer` note la place de chaque lien dans le texte du bloc (`links`, en octets) ; `text_with_links` met en page avec `Label::layout_in_ui`, trouve le lien sous la souris (`link_at` : `Galley::cursor_from_pos`) et dessine avec `LabelSelectionState::label_text_selection` pour garder la sélection. La main doit être demandée **après** cette fonction, qui remet sinon le curseur de texte (le test `hovering_a_link_shows_the_hand` l'attrape). Ouverture : `app/src/browser.rs` (`BROWSER = "Firefox"`, `open -a Firefox` sur macOS, repli sur le navigateur par défaut), dans un thread. Pas de clic simulé dans les tests : il ouvrirait vraiment Firefox.

### Clic droit de l'éditeur

egui déplace le curseur dès qu'on appuie sur un bouton de la souris, même le droit, ce qui efface la sélection. L'app garde donc la sélection de l'image précédente et la remet au moment du clic droit (`JovianApp::editor_menu`). Les actions de mise en forme sont dans `app/src/format.rs` : elles travaillent sur la sélection **en octets** et la mettent à jour ; l'app la réapplique ensuite dans l'éditeur.

### Annulation (⌘Z)

L'annulation d'egui ne crée un point de retour qu'après 1 s sans taper (ou toutes les 30 s) : en écrivant d'une traite, ⌘Z effaçait tout. `app::word_undo_point` ajoute un point à chaque espace, Entrée ou collage, via `TextEditState::undoer` / `set_undoer` (l'annuleur est partagé par `Arc` avec l'état gardé par egui). Test : `undo_removes_one_word`.

### Nom des fichiers de notes

Le nom vient du premier titre de la note : `# Mon Titre` devient `mon-titre.md`. Sans titre, c'est `note-<horodatage>.md`. Si le nom est déjà pris, un suffixe `-2`, `-3`… est ajouté. Une note déjà enregistrée est simplement mise à jour. Renommer (`notes::rename`) suit la même règle : le titre change (`notes::set_heading`), puis le fichier prend le nom correspondant ; il garde son nom si seule la casse change.

### Structure du code

```
app/src/main.rs          lancement et configuration de la fenêtre, icône
app/src/app.rs           écran principal, ⌘S, ⌘Z mot par mot, ouverture, création et suppression des notes, clic droit (+ test)
app/src/ask.rs           Ask Jovian : lance Claude Code, lit sa réponse en flux (+ tests)
app/src/note_edit.rs     modifications de la note par Jovian : lecture des blocs <modif>, application (+ tests)
app/src/browser.rs       ouverture des liens dans Firefox (ou le navigateur par défaut) (+ test)
app/src/notes.rs         dossier des notes, lecture, écriture, renommage, corbeille, ouverture du dossier (+ tests)
app/src/format.rs        mise en forme Markdown de la sélection : gras, italique, code, titres (+ tests)
app/src/menu.rs          barre de menus macOS (muda)
app/src/ui/theme.rs      thème : couleurs, rayons, ombres, durées, style des widgets egui (+ test de contraste)
app/src/ui/vapeur.rs     vapeur animée en fond (+ test)
app/src/ui/widgets.rs    composants : bouton icône, carte de note, champ de renommage, croix, indicateur d'enregistrement, ligne dégradée
app/src/ui/ask_panel.rs  panneau Ask Jovian : écran d'appel animé, conversation, cartes de modification, Annuler, saisie (+ tests)
app/src/ui/topbar.rs     barre du haut et ses boutons
app/src/ui/sidebar.rs    panneau des notes, clic droit → Renommer (+ test)
app/src/ui/syntax.rs     coloration des blocs de code (syntect + two-face), thème tiré de theme::syntax (+ tests)
app/src/ui/markdown.rs   rendu Markdown, tableaux et blocs de code colorés compris (taille normale, ou compacte pour Ask Jovian) (+ test)
app/src/ui/fonts.rs      polices embarquées et graisses (+ test)
app/build.rs             icône de l'exécutable Windows
app/assets/              icônes générées (png, icns, ico), polices (fonts/, licences OFL), jovian.png (Ask Jovian)
scripts/make-icons.sh    génère les icônes à partir de icon.png
scripts/bundle-macos.sh  crée Jovian.app
```

## Plan d'origine

### Intro

Jovian sera mon app de prise de notes personelle.
Language: Rust
Structure modulaire ou tout est un plugin.
Language du texte: Markdown

### MVP

Coeur de l'app (sans aucun plugin)
Une page vide, en haut a droite le bouton pour créer une nouvelle note et un peu a gauche celui pour ouvrir le menu dépliant des notes.
Encore un peu a gauche il y a le bouton pour afficher le markdown avec son format visuel (Titre écrit en grand etc.)

![Image1](Image1.png)

![Image2](Image2.png)

Faire command + s permet de sauvegarder le texte au format .md, le mettre dans un dossier local. Ensuite, ces mêmes fichiers peuvent êtres re-ouverts depuis le fameux menu dépliant en haut a droite.

Ceci est le MVP du project.

### Plugins

> Remarque (décembre 2026) : le système de plugins a été retiré pour garder l'app simple. Supprimer, Dossier et Texte sont maintenant intégrés directement dans l'app ; les autres idées ci-dessous le seraient aussi.

Le plus grand objectif de cette app soit que elle soit très modulable pour être la moin distrayante que possible. Le minimalisme extrème de l'app de base est voulu pour que l'on puisse la perfectionner en créant ses propres plugins et en les ajoutant ou enlevant a volonté. Etant donné que l'app est en Rust il faut trouver un moyen de rendre les plugins faciles a enlever et rajouter mais en gardant la compilation de l'app.

Les plugins peuvent être choisis dans un menu (par exemple sur sur -> Jovian -> paramètres -> plugins dans la bare des tâches. On peut coches les plugins, (détécte les plugins glissés dans un dossier plugin a coté du dossier des fichiers .md) et ensuite un petit bouton redemarrer pour activer ou desctiver les plugins selectionnés.)

Idées de plugins de base:

Plugin texte: Ajoute un petit bouton en haut pour personnaliser le texte. Il permet de mettre en italique, en gras, barré etc.

Plugin claude: ajoute un petit bouton qui ouvre un menu a coté avec claude code directement ouvert dans la page .md pour des modifications ia rapides.

Plugin themes: Ajoute des thèmes pour changer la couleur de l'app.

Plugin cloud: Permet de choisir si sauvegarder localement ou sur un cloud avec le command + s.

Plugin Share: ajoute un bouton partager qui permet d'envoyer la page par mail, discord, ou meme simplement exporter le fichier autre part.
