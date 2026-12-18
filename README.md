<p align="center">
  <img src="icon.png" alt="Jovian icon" width="160">
</p>

# Jovian

A minimalist, distraction-free Markdown notes app, written in Rust.

A blank page, a few buttons at the top right, and ⌘S to save. Notes are plain `.md` files stored in `~/Documents/Jovian/notes/`, and Jovian can also open and edit any other text file on your disk.

<p align="center">
  <img src="Image1.png" alt="Editor" width="45%">
  <img src="Image2.png" alt="Markdown preview and notes panel" width="45%">
</p>

## Features

- **Editor**: plain-text editing, ⌘S to save, ⌘Z undoes word by word, ⌘F to search the note (matches highlighted). Right-click a selection to make it bold, italic, code, a heading or a subheading. Selecting text near the top or bottom edge scrolls the page.
- **Keyboard shortcuts** (Ctrl on Windows / Linux): ⌘N new note, ⌘⇧N open a file, ⌘L notes search, ⌘? Ask Jovian, ⌘F search the note (press again to close).
- **Never lose your text**: opening another note, creating one or quitting with unsaved changes asks first whether to save them.
- **Markdown preview** (MD button): headings, bold, tables, task lists, syntax-highlighted code blocks (~200 languages) and links that open in your default browser.
- **Notes panel**: lists your notes with a search field (titles and content); click to open, the cross moves a note to the trash, right-click to rename it.
- **Open any text file**: Markdown, plain text, scripts, config files… with the open-file button or by dropping the file onto the window. It is saved in place, like in any text editor. The MD preview only applies to Markdown files.
- **Ask Jovian** (the alien): a cosmic video call with Jovian, who answers questions about the current note and can edit it for you (with undo). Powered by Claude: [Claude Code](https://claude.com/claude-code) must be installed and signed in (run `claude` once in a terminal). No API key needed; if Claude Code is missing, the panel explains how to set it up.
- **"Brume jovienne" theme**: green like the icon, with slowly drifting vapour in the background and the Nunito and JetBrains Mono fonts built in.

The interface is in French or English, following the system language.

## Building

**Requirements**: Rust 1.95 or newer, installed with [rustup](https://rustup.rs):

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

On Linux, you also need the windowing libraries. On Debian or Ubuntu:

```sh
sudo apt install libxkbcommon-dev libwayland-dev libx11-dev libgl1-mesa-dev
```

**Run it**:

```sh
cargo run -p jovian                # development build (fast to compile, slower app)
cargo run --release -p jovian      # optimized build, for everyday use
cargo build --release -p jovian    # build only: target/release/jovian
```

**macOS app** (`Jovian.app`, with its icon):

```sh
./scripts/bundle-macos.sh            # creates target/release/Jovian.app
./scripts/bundle-macos.sh --install  # also copies it to /Applications
```

**Windows**: `cargo build --release -p jovian` produces `target\release\jovian.exe` with the icon embedded. Build on Windows itself.

**Linux**: `cargo build --release -p jovian`. The icon shows in the window and the taskbar.

**Tests**: `cargo test`. The tests that really call Claude are skipped by default: `cargo test -- --ignored`.

**Changing the icon**: replace `icon.png` (square, transparent background), then run `./scripts/make-icons.sh` on macOS to regenerate the icons for every platform.
