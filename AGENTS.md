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

**MVP : terminé. Système de plugins : retiré. Les trois anciens plugins (Supprimer, Dossier, Texte) sont intégrés à l'app.**

| Fonctionnalité | État |
| --- | --- |
| Fenêtre sombre, barre de titre intégrée | ✅ |
| Boutons en haut à droite : dossier, MD, panneau des notes, nouvelle note | ✅ |
| Éditeur de texte Markdown | ✅ |
| ⌘S : enregistre en `.md` dans `~/Documents/Jovian/notes/` | ✅ |
| Panneau des notes : liste et réouverture | ✅ |
| Rendu MD : titres en grand, vrai gras et vrai italique, barré, listes, code, citations | ✅ |
| Survol des notes du panneau : éclaircissement progressif, curseur main, contour au clavier (Tab) | ✅ |
| Icône de l'app : macOS (`.app`), Windows (`.exe`), Linux (fenêtre) | ✅ |
| Lenteur quand la souris passe sur les boutons du haut pendant un redimensionnement | ⚠️ infobulles supprimées, à revérifier. Si ça rame encore, piste suivante : passer au rendu `glow` (OpenGL) au lieu de `wgpu`. |
| Menu macOS Jovian : À propos, Masquer, Quitter | ✅ |
| **Supprimer** : croix à droite de chaque note du panneau, met le fichier à la **corbeille** (récupérable). Si la note ouverte est supprimée, l'éditeur repart d'une note vide. En cas d'échec, un avertissement remplace la croix et l'erreur s'affiche en bas. | ✅ (intégré, à vérifier) |
| **Dossier** : bouton dossier dans la barre du haut, ouvre `~/Documents/Jovian/notes` (Finder, Explorateur, `xdg-open`) | ✅ (intégré, à vérifier) |
| **Texte** : clic droit sur une sélection → Gras, Italique, Code, Titre, Sous-titre. Réappliquer retire la mise en forme. Code sur plusieurs lignes → bloc ```. | ✅ (intégré, à vérifier, testé unitairement) |
| Système de plugins (fenêtre Jovian → Plugins…, recompilation et relance) | 🗑️ retiré : `plugin-api/`, `plugins-host/` et `plugins/` supprimés |
| Autres idées du plan (claude, thèmes, cloud, share) | ⏳ pas commencées, à intégrer directement dans l'app si on les fait |

## Choix techniques

- Interface : **egui / eframe 0.38**, qui demande Rust 1.95 au minimum. Rendu graphique `wgpu`, le choix par défaut d'eframe.
- Rendu Markdown : **maison**, avec `pulldown-cmark` (`app/src/ui/markdown.rs`). `egui_commonmark` a été abandonné : dans egui, « strong » change seulement la couleur du texte, donc il ne produit pas de vrai gras.
- Police : **Helvetica Neue** de macOS (`/System/Library/Fonts/HelveticaNeue.ttc`). Les faces 0 à 3 sont normal, gras, italique et gras italique. Chacune est enregistrée comme une famille egui nommée (`app/src/ui/fonts.rs`). Si le fichier manque, l'app utilise la police par défaut d'egui.
- Pas d'infobulles : elles faisaient ramer l'app au survol, et le propriétaire n'en veut pas.
- Pas de système de plugins : il a existé (crates recompilées par l'app elle-même), puis a été retiré pour garder l'app simple. Toutes les fonctionnalités sont dans la crate `jovian` (`app/`), seule membre du workspace.
- Menu natif macOS avec `muda` (`app/src/menu.rs`). Pas de menu Édition natif : il intercepterait ⌘C et ⌘V avant egui.
- Corbeille avec la crate `trash`. Sur macOS, elle passe par `NSFileManager` au lieu du Finder (AppleScript), qui demanderait une autorisation (`notes::trash`).
- Icônes : générées depuis `icon.png` par `scripts/make-icons.sh`. L'icône est intégrée au binaire (`with_icon`), en `.icns` dans `Jovian.app` (`scripts/bundle-macos.sh`) et en `.ico` dans l'exécutable Windows (`app/build.rs` + `winresource`). Les icônes des boutons viennent d'`egui-phosphor`.

### Clic droit de l'éditeur

egui déplace le curseur dès qu'on appuie sur un bouton de la souris, même le droit, ce qui efface la sélection. L'app garde donc la sélection de l'image précédente et la remet au moment du clic droit (`JovianApp::editor_menu`). Les actions de mise en forme sont dans `app/src/format.rs` : elles travaillent sur la sélection **en octets** et la mettent à jour ; l'app la réapplique ensuite dans l'éditeur.

### Nom des fichiers de notes

Le nom vient du premier titre de la note : `# Mon Titre` devient `mon-titre.md`. Sans titre, c'est `note-<horodatage>.md`. Si le nom est déjà pris, un suffixe `-2`, `-3`… est ajouté. Une note déjà enregistrée est simplement mise à jour.

### Structure du code

```
app/src/main.rs          lancement et configuration de la fenêtre, icône
app/src/app.rs           écran principal, ⌘S, ouverture, création et suppression des notes, clic droit
app/src/notes.rs         dossier des notes, lecture, écriture, corbeille, ouverture du dossier (+ tests)
app/src/format.rs        mise en forme Markdown de la sélection : gras, italique, code, titres (+ tests)
app/src/menu.rs          barre de menus macOS (muda)
app/src/ui/topbar.rs     barre du haut et ses boutons
app/src/ui/sidebar.rs    panneau des notes (bouton personnalisé avec survol, croix de suppression)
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

> Remarque (décembre 2026) : le système de plugins a été retiré pour garder l'app simple. Supprimer, Dossier et Texte sont maintenant intégrés directement dans l'app ; les autres idées ci-dessous le seraient aussi.

Le plus grand objectif de cette app soit que elle soit très modulable pour être la moin distrayante que possible. Le minimalisme extrème de l'app de base est voulu pour que l'on puisse la perfectionner en créant ses propres plugins et en les ajoutant ou enlevant a volonté. Etant donné que l'app est en Rust il faut trouver un moyen de rendre les plugins faciles a enlever et rajouter mais en gardant la compilation de l'app.

Les plugins peuvent être choisis dans un menu (par exemple sur sur -> Jovian -> paramètres -> plugins dans la bare des tâches. On peut coches les plugins, (détécte les plugins glissés dans un dossier plugin a coté du dossier des fichiers .md) et ensuite un petit bouton redemarrer pour activer ou desctiver les plugins selectionnés.)

Idées de plugins de base:

Plugin texte: Ajoute un petit bouton en haut pour personnaliser le texte. Il permet de mettre en italique, en gras, barré etc.

Plugin claude: ajoute un petit bouton qui ouvre un menu a coté avec claude code directement ouvert dans la page .md pour des modifications ia rapides.

Plugin themes: Ajoute des thèmes pour changer la couleur de l'app.

Plugin cloud: Permet de choisir si sauvegarder localement ou sur un cloud avec le command + s.

Plugin Share: ajoute un bouton partager qui permet d'envoyer la page par mail, discord, ou meme simplement exporter le fichier autre part.
