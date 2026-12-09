<p align="center">
  <img src="icon.png" alt="Icône de Jovian" width="160">
</p>

# Jovian

Une app de prise de notes en Markdown, minimaliste et sans distraction, écrite en Rust.

Une page vide, trois boutons en haut à droite (rendu Markdown, liste des notes, nouvelle note) et ⌘S pour enregistrer. Les notes sont de simples fichiers `.md`, rangés dans `~/Documents/Jovian/notes/`. Tout le reste est fait pour être ajouté par des plugins.

Les plugins se gèrent dans **Jovian → Plugins…** (⌘,). On coche ceux qu'on veut, puis on confirme : l'app se recompile en quelques secondes et se relance. Il faut donc que Rust soit installé (voir ci-dessous) et que le dossier du projet reste à sa place sur la machine.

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
