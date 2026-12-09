# AGENTS.md : Jovian

Ce fichier s'adresse aux assistants IA (Claude Code, Codex, Cursor…) qui travaillent dans ce dépôt. Il contient le plan, l'avancement et les détails techniques. Le `README.md` reste court : description, icône et guide de compilation, rien d'autre.

## Règles de travail

- Le propriétaire du projet parle **français** : réponses, commentaires de code et documentation en français.
- **Après chaque modification**, mettre à jour la section « Avancement » ci-dessous, et la structure du code si elle change. Ne modifier le `README.md` que si la description, l'icône ou la compilation changent.
- Ne pas réécrire la section « Plan d'origine » : c'est la vision du propriétaire. On peut seulement y ajouter des remarques à côté.
- Avant de rendre la main : `cargo fmt`, `cargo clippy --all-targets` (aucun avertissement), `cargo test`.
- Les vérifications visuelles sont faites par le propriétaire. Si tu lances l'app pour tester, arrête **seulement ton processus** (par son PID), jamais avec `pkill jovian`, qui fermerait aussi l'instance qu'il est en train d'utiliser.
- Minimalisme : le cœur doit rester le plus simple possible. Toute fonctionnalité en plus a vocation à devenir un plugin.

## Avancement

**MVP : terminé. Système de plugins : terminé et validé. Trois plugins : Supprimer, Dossier, Texte (à valider visuellement).**

| Fonctionnalité | État |
| --- | --- |
| Fenêtre sombre, barre de titre intégrée | ✅ |
| Boutons en haut à droite : MD, panneau des notes, nouvelle note | ✅ |
| Éditeur de texte Markdown | ✅ |
| ⌘S : enregistre en `.md` dans `~/Documents/Jovian/notes/` | ✅ |
| Panneau des notes : liste et réouverture | ✅ |
| Rendu MD : titres en grand, vrai gras et vrai italique, barré, listes, code, citations | ✅ |
| Survol des notes du panneau : éclaircissement progressif, curseur main, contour au clavier (Tab) | ✅ |
| Icône de l'app : macOS (`.app`), Windows (`.exe`), Linux (fenêtre) | ✅ |
| Lenteur quand la souris passe sur les boutons du haut pendant un redimensionnement | ⚠️ infobulles supprimées, à revérifier. Si ça rame encore, piste suivante : passer au rendu `glow` (OpenGL) au lieu de `wgpu`. |
| Menu macOS Jovian → Plugins… (⌘,), fenêtre avec cases à cocher | ✅ |
| Confirmer : recompilation en release (≈ 1,3 s) puis relance automatique, bundle `.app` compris | ✅ |
| Une seule instance après la relance | ✅ |
| Échec de compilation : journal affiché, `plugins-host` et `Cargo.lock` restaurés | ✅ |
| Fenêtre des plugins impossible à fermer pendant une compilation (la relance serait perdue) | ✅ (à vérifier) |
| Plugin de test `indicateur` | 🗑️ retiré une fois le système validé |
| Plugin **Supprimer** (`plugins/supprimer`) : croix à droite de chaque note du panneau, met le fichier à la **corbeille** (récupérable). Si la note ouverte est supprimée, l'éditeur repart d'une note vide. | ✅ (à vérifier) |
| Plugin **Dossier** (`plugins/dossier`) : bouton dossier dans la barre du haut, ouvre `~/Documents/Jovian/notes` (Finder, Explorateur, `xdg-open`) | ✅ (à vérifier) |
| Plugin **Texte** (`plugins/texte`) : clic droit sur une sélection → Gras, Italique, Code, Titre, Sous-titre. Réappliquer retire la mise en forme. Code sur plusieurs lignes → bloc ```. | ✅ (à vérifier, testé unitairement) |
| Autres plugins du plan (claude, thèmes, cloud, share) | ⏳ pas commencés |

## Choix techniques

- Interface : **egui / eframe 0.38**, qui demande Rust 1.95 au minimum. Rendu graphique `wgpu`, le choix par défaut d'eframe.
- Rendu Markdown : **maison**, avec `pulldown-cmark` (`app/src/ui/markdown.rs`). `egui_commonmark` a été abandonné : dans egui, « strong » change seulement la couleur du texte, donc il ne produit pas de vrai gras.
- Police : **Helvetica Neue** de macOS (`/System/Library/Fonts/HelveticaNeue.ttc`). Les faces 0 à 3 sont normal, gras, italique et gras italique. Chacune est enregistrée comme une famille egui nommée (`app/src/ui/fonts.rs`). Si le fichier manque, l'app utilise la police par défaut d'egui.
- Pas d'infobulles : elles faisaient ramer l'app au survol, et le propriétaire n'en veut pas.
- Plugins : **recompilés dans l'app**, rien n'est chargé dynamiquement. Au lieu de features Cargo, qu'il faudrait déclarer à la main pour chaque plugin, l'app **génère la crate `plugins-host/`**, qui dépend des plugins cochés (voir « Système de plugins » ci-dessous).
- Menu natif macOS avec `muda` (`app/src/menu.rs`). Pas de menu Édition natif : il intercepterait ⌘C et ⌘V avant egui.
- Icônes : générées depuis `icon.png` par `scripts/make-icons.sh`. L'icône est intégrée au binaire (`with_icon`), en `.icns` dans `Jovian.app` (`scripts/bundle-macos.sh`) et en `.ico` dans l'exécutable Windows (`app/build.rs` + `winresource`).

## Système de plugins

```
plugins/<dossier>/      un plugin = une crate (dans le workspace via plugins/*)
plugins-host/           crate GÉNÉRÉE : dépend des plugins activés, expose ENABLED et load()
app/src/plugins.rs      découverte, génération de plugins-host, cargo build, relance
app/src/ui/plugins_window.rs   fenêtre « Plugins » (fenêtre native séparée)
```

Déroulement, quand on clique sur **Confirmer** dans la fenêtre :
1. Si la note a des changements non enregistrés, elle est enregistrée.
2. L'app réécrit `plugins-host/Cargo.toml` et `plugins-host/src/lib.rs` (fonction `host_files`).
3. Elle lance `cargo build --release -p jovian` dans un thread. Cargo est trouvé via `env!("CARGO")`, et les sources du dépôt via `env!("CARGO_MANIFEST_DIR")`, tous deux figés à la compilation.
4. **Succès** : l'app se relance (`relaunch`), puis l'ancienne instance quitte aussitôt avec `std::process::exit(0)`. La fenêtre est retirée **avant** la relance : sinon elle renverrait `Relaunch` à chaque image et lancerait plusieurs instances.
   - Depuis un `Jovian.app` : le binaire du bundle est remplacé (copie puis renommage), puis le bundle est rouvert avec `open -n`.
   - Sinon : lancement de `target/release/jovian`.
5. **Échec** : `plugins-host/` et `Cargo.lock` sont restaurés, et le journal de compilation s'affiche.

`plugins-host/` est **commité**, sinon un clone neuf ne compilerait pas. Il change à chaque Confirmer. Le test `generator_matches_committed_host` vérifie que le générateur reproduit exactement la version commitée.

### Créer un plugin

1. Créer `plugins/mon-plugin/Cargo.toml` :
   ```toml
   [package]
   name = "mon-plugin"
   version = "0.1.0"
   edition = "2024"
   description = "Ce que fait le plugin (affiché dans la fenêtre Plugins)."

   [package.metadata.jovian]
   name = "Mon plugin"   # nom affiché

   [dependencies]
   jovian-plugin-api = { path = "../../plugin-api" }
   ```
2. Dans `src/lib.rs`, exposer `pub fn plugin() -> Box<dyn Plugin>` et implémenter le trait `Plugin` (`plugin-api/src/lib.rs`). Toutes ses méthodes sont optionnelles ; le nom et la description affichés viennent du `Cargo.toml` :
   - `toolbar_ui(ui, text)` : ajoute des éléments dans la barre du haut, avec accès au texte de la note ;
   - `note_ui(ui, path) -> bool` : ajoute des éléments à droite de chaque note du panneau (disposition de droite à gauche) ; retourner `true` si le fichier a été modifié ou supprimé (la liste est rechargée) ;
   - `has_editor_menu()` + `editor_menu(ui, editor)` : menu du clic droit sur du texte sélectionné. `Editor` donne le texte et la sélection **en octets** ; le plugin met la sélection à jour s'il modifie le texte, puis appelle `ui.close()` ;
   - `on_save(text)` : intercepte ⌘S ; retourner `true` si le plugin a géré l'enregistrement lui-même.

   `jovian_plugin_api::notes_dir()` donne le dossier des notes (le cœur utilise la même fonction). Un plugin peut avoir ses propres dépendances (ex. `trash` pour Supprimer, `egui-phosphor` pour les icônes, déjà chargées par le cœur).

   Détail du clic droit : egui déplace le curseur dès qu'on appuie sur un bouton de la souris, même le droit, ce qui efface la sélection. L'app garde donc la sélection de l'image précédente et la remet au moment du clic droit (`JovianApp::editor_menu`).
3. Le plugin apparaît dans Jovian → Plugins… Le cocher, puis Confirmer.
4. Si un plugin a besoin d'un nouveau point d'accroche (menu, panneau, raccourci…), ajouter une méthode avec une implémentation vide par défaut au trait `Plugin`, puis l'appeler dans `app/src/app.rs`.

Exemple de code : la documentation en tête de `plugin-api/src/lib.rs`. Elle est compilée par `cargo test`, donc toujours à jour.

Le dossier `plugins/` doit toujours exister (d'où `plugins/.gitkeep`) : sans lui, le glob `plugins/*` du workspace fait échouer toute compilation. De même, un dossier de plugin sans `src/lib.rs` casse la compilation de tout le workspace.

### Nom des fichiers de notes

Le nom vient du premier titre de la note : `# Mon Titre` devient `mon-titre.md`. Sans titre, c'est `note-<horodatage>.md`. Si le nom est déjà pris, un suffixe `-2`, `-3`… est ajouté. Une note déjà enregistrée est simplement mise à jour.

### Structure du code

```
plugin-api/src/lib.rs    trait Plugin (API des plugins)
plugins-host/            crate générée : plugins activés (ne pas modifier à la main)
plugins/                 plugins (.gitkeep obligatoire) : supprimer, dossier, texte (+ tests)
app/src/main.rs          lancement et configuration de la fenêtre, icône
app/src/app.rs           écran principal, ⌘S, ouverture et création des notes, fenêtre des plugins
app/src/notes.rs         lecture et écriture dans ~/Documents/Jovian/notes (+ tests)
app/src/plugins.rs       découverte, génération de plugins-host, recompilation, relance (+ tests)
app/src/menu.rs          barre de menus macOS (muda)
app/src/ui/plugins_window.rs  fenêtre « Plugins »
app/src/ui/topbar.rs     barre du haut et ses boutons
app/src/ui/sidebar.rs    panneau des notes (bouton personnalisé avec survol)
app/src/ui/markdown.rs   rendu Markdown
app/src/ui/fonts.rs      polices (normal, gras, italique)
app/build.rs             icône de l'exécutable Windows
app/assets/              icônes générées (png, icns, ico)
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

Le plus grand objectif de cette app soit que elle soit très modulable pour être la moin distrayante que possible. Le minimalisme extrème de l'app de base est voulu pour que l'on puisse la perfectionner en créant ses propres plugins et en les ajoutant ou enlevant a volonté. Etant donné que l'app est en Rust il faut trouver un moyen de rendre les plugins faciles a enlever et rajouter mais en gardant la compilation de l'app.

Les plugins peuvent être choisis dans un menu (par exemple sur sur -> Jovian -> paramètres -> plugins dans la bare des tâches. On peut coches les plugins, (détécte les plugins glissés dans un dossier plugin a coté du dossier des fichiers .md) et ensuite un petit bouton redemarrer pour activer ou desctiver les plugins selectionnés.)

Idées de plugins de base:

Plugin texte: Ajoute un petit bouton en haut pour personnaliser le texte. Il permet de mettre en italique, en gras, barré etc.

Plugin claude: ajoute un petit bouton qui ouvre un menu a coté avec claude code directement ouvert dans la page .md pour des modifications ia rapides.

Plugin themes: Ajoute des thèmes pour changer la couleur de l'app.

Plugin cloud: Permet de choisir si sauvegarder localement ou sur un cloud avec le command + s.

Plugin Share: ajoute un bouton partager qui permet d'envoyer la page par mail, discord, ou meme simplement exporter le fichier autre part.
