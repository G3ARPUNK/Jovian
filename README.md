<p align="center">
  <img src="icon.png" alt="Icône de Jovian" width="160">
</p>

# Jovian

Une app de prise de notes en Markdown, minimaliste et sans distraction, écrite en Rust.

Une page vide, quelques boutons en haut à droite (dossier des notes, rendu Markdown, liste des notes, nouvelle note) et ⌘S pour enregistrer. Les notes sont de simples fichiers `.md`, rangés dans `~/Documents/Jovian/notes/`.

Un clic droit sur du texte sélectionné permet de le mettre en gras, en italique, en code, en titre ou en sous-titre. Dans la liste des notes, la croix à droite d'une note la met à la corbeille, et un clic droit permet de la renommer.

Le bouton **Ask Jovian** (l'alien) ouvre un appel vidéo cosmique avec Jovian : on lui pose des questions sur la note en cours, et Claude répond. Il faut que [Claude Code](https://claude.com/claude-code) soit installé et connecté (lancer `claude` une fois dans un terminal).

## Compiler l'app

**Prérequis** : installer Rust 1.95 ou plus récent avec [rustup](https://rustup.rs) :

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Sur Linux, il faut aussi les bibliothèques de fenêtrage. Sur Debian ou Ubuntu :
`sudo apt install libxkbcommon-dev libwayland-dev libx11-dev libgl1-mesa-dev`

**Pendant le développement** (compilation rapide, app plus lente) :

```sh
cargo run -p jovian
```

**Version optimisée** (plus rapide et plus fluide, à utiliser au quotidien) :

```sh
cargo run --release -p jovian      # compile et lance
cargo build --release -p jovian    # compile seulement : target/release/jovian
```

**App macOS avec son icône** (`Jovian.app`) :

```sh
./scripts/bundle-macos.sh            # crée target/release/Jovian.app
./scripts/bundle-macos.sh --install  # crée l'app et la copie dans /Applications
```

**Windows** : `cargo build --release -p jovian` produit `target\release\jovian.exe`, avec l'icône déjà intégrée. Il faut compiler sur Windows même.

**Linux** : `cargo build --release -p jovian`. L'icône s'affiche dans la fenêtre et la barre des tâches.

**Changer l'icône** : remplace `icon.png` (carré, fond transparent), puis lance `./scripts/make-icons.sh` (sur macOS) pour régénérer les icônes de toutes les plateformes.
