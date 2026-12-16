# Jovian

App de prise de notes Markdown minimaliste en Rust (egui/eframe 0.38, Rust ≥ 1.95, rendu `wgpu`), pour macOS, Windows et Linux. Les notes sont des fichiers `.md` dans `~/Documents/Jovian/notes/`. Une seule crate : `jovian` (`app/`). Le `README.md` reste court : description, icône, compilation.

## Règles

- Tout en **français** : réponses, commentaires, documentation.
- **Minimalisme** : pas de système de plugins, chaque fonctionnalité est intégrée au code, dans son propre module si possible.
- Avant de rendre la main : `cargo fmt`, `cargo clippy --all-targets` (aucun avertissement), `cargo test`.
- Les vérifications visuelles sont faites par le propriétaire. Si tu lances l'app, arrête **seulement ton processus** (par son PID), jamais `pkill jovian`.
- Toutes les valeurs visuelles (couleurs, rayons, ombres, durées) sont dans `app/src/ui/theme.rs`, nulle part ailleurs. Le test `readable_contrast` (contraste WCAG, y compris sur la vapeur) peut échouer si on change une couleur : c'est voulu.
- Tenir ce fichier à jour quand une fonctionnalité ou la structure change, en décrivant l'état actuel (pas d'historique).

## Fonctionnalités

- Barre du haut : Ask Jovian (alien), dossier des notes, ouvrir un fichier, aperçu MD, panneau des notes, nouvelle note. Menu macOS (À propos, Masquer, Quitter).
- Fichiers externes : n'importe quel fichier texte (Markdown, texte, scripts, config) s'ouvre avec le bouton « ouvrir un fichier » (sélecteur du système) ou en le glissant dans la fenêtre (voile « Déposer pour ouvrir »). Refusé s'il n'est pas lisible (pas UTF-8, octet nul, plus de 10 Mo). ⌘S l'enregistre sur place. L'aperçu MD n'agit que sur `.md` / `.markdown`. Ils n'apparaissent pas dans le panneau des notes.
- Éditeur en texte brut : ⌘S enregistre, ⌘Z mot par mot, clic droit sur une sélection → Gras, Italique, Code, Titre, Sous-titre. Sélectionner à la souris près du haut ou du bas fait défiler la page (`edge_scroll`, réglages dans `theme::motion`).
- Aperçu MD : rendu maison (titres, vrai gras, tableaux, code coloré, liens cliquables vers Firefox).
- Panneau des notes : ouvrir, croix → corbeille, clic droit → Renommer.
- **Ask Jovian** : discussion avec Claude sur la note en cours ; Jovian peut aussi modifier la note (avec annulation).
- Thème « Brume jovienne » : vert comme l'icône, vapeur animée en fond, polices Nunito + JetBrains Mono embarquées.
- À valider visuellement : Ask Jovian, modification de la note, Renommer, ouverture / glisser de fichiers externes. Si l'app rame au survol pendant un redimensionnement : `theme::motion::AMBIENT = false`, puis essayer le rendu `glow`.
- Idées pas encore faites : choix de thèmes, cloud, partage.

## Points techniques importants

- **Ask Jovian** (`ask.rs`, `ui/ask_panel.rs`) : pas de clé d'API, l'app lance le Claude Code installé : `claude -p --output-format stream-json --verbose --include-partial-messages --tools "" --strict-mcp-config --no-session-persistence --system-prompt <Jovian>`. La note, l'historique et la question passent sur l'entrée standard ; aucun outil, aucune session enregistrée. `find_claude` cherche aussi hors du `PATH` (app lancée depuis le Finder). Modèle : `ask::MODEL`.
- **Modifs de la note** (`note_edit.rs`) : Claude écrit `<modif><avant>…</avant><apres>…</apres></modif>` ou `<reecrire>…</reecrire>` (format dans `SYSTEM_PROMPT`), appliqués au texte de l'éditeur à la fin de la réponse.
- Les vrais appels à Claude sont des tests ignorés : `cargo test -- --ignored`.
- **Pièges egui** :
  - Le verrou du contexte n'est pas réentrant : jamais `ui.input`, `ui.ctx()` ou `ui.data` dans une fermeture `ui.data_mut` / `ui.input`, sinon l'app se fige (test `click_does_not_freeze`).
  - `Id::new` est déprécié : utiliser `Id::unique`.
  - Un panneau s'élargit si son contenu déborde : mettre les contenus larges dans un `ScrollArea::horizontal` et `.wrap()` sur les `Label` en mise en page horizontale.
  - Le clic droit efface la sélection : `JovianApp::editor_menu` remet celle de l'image précédente ; `format.rs` travaille en octets.
  - Pour les liens, demander le curseur main après `text_with_links`. Pas de clic simulé dans les tests (ça ouvrirait Firefox).
- **Markdown** : `pulldown-cmark` + rendu maison (`ui/markdown.rs`), parce que `egui_commonmark` ne fait pas de vrai gras. Coloration : `syntect` + `two-face` (`ui/syntax.rs`, thème tiré de `theme::syntax`).
- **Polices** variables : chaque graisse est une famille nommée avec `wght` fixé (`ui/fonts.rs`).
- Sélecteur de fichiers : `rfd` (appel synchrone ; portail XDG sous Linux, sans GTK). Glisser-déposer : `i.raw.dropped_files` / `hovered_files` lus dans `JovianApp::drop_files`.
- Pas de menu Édition natif (il volerait ⌘C / ⌘V à egui). Corbeille via `trash` (`NSFileManager` sur macOS).
- **Noms de fichiers** : tirés du premier titre (`# Mon Titre` → `mon-titre.md`, sinon `note-<horodatage>.md`, suffixe `-2` si pris). Renommer change le titre puis le fichier.
- Icônes générées depuis `icon.png` par `scripts/make-icons.sh` ; `scripts/bundle-macos.sh` crée `Jovian.app`.

## Structure

```
app/src/main.rs, app.rs   lancement ; écran principal, ⌘S, ⌘Z, notes, clic droit
app/src/ask.rs            Ask Jovian (appel à Claude Code)
app/src/note_edit.rs      modifications de la note par Jovian
app/src/notes.rs          fichiers : lecture, écriture, renommage, corbeille
app/src/files.rs          fichiers texte externes : lecture, Markdown ou non, sélecteur
app/src/format.rs         mise en forme de la sélection
app/src/browser.rs        ouverture des liens
app/src/menu.rs           menu macOS (muda)
app/src/ui/               theme, vapeur, widgets, topbar, sidebar, ask_panel, markdown, syntax, fonts
app/build.rs, app/assets/ icône Windows ; icônes, polices, jovian.png
scripts/                  make-icons.sh, bundle-macos.sh
```

## Vision du propriétaire

Une app de notes personnelle, extrêmement minimaliste et sans distraction : une page vide, quelques boutons en haut à droite, ⌘S pour enregistrer en `.md` dans un dossier local. L'idée de départ était une app modulaire faite de plugins ; elle a été abandonnée pour la simplicité, et les fonctionnalités prévues (texte, Claude, thèmes, cloud, partage) sont intégrées directement à l'app.
