<p align="center">
  <img src="icon.png" alt="Jovian icon" width="160">
</p>

# Jovian

A minimalist, distraction-free Markdown notes app, written in Rust.

Runs on macOS, Windows and Linux. A blank page, a few buttons at the top right, and ⌘S to save. Notes are plain `.md` files stored in `~/Documents/Jovian/notes/`, and Jovian can also open and edit any other text file on your disk.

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
- **Ask Jovian** (the alien): a cosmic video call with Jovian, who answers questions about the current note and can edit it for you (with undo). Optional, see below.
- **"Brume jovienne" theme**: green like the icon, with slowly drifting vapour in the background and the Nunito and JetBrains Mono fonts built in.

The interface is in French or English, following the system language.

## Ask Jovian

Jovian is powered by Claude, through [Claude Code](https://claude.com/claude-code) installed on your computer. The rest of the app works without it.

1. Install Claude Code (a recent version).
2. Run `claude` once in a terminal and sign in (`/login`).
3. Click the alien. No API key to enter in the app.

**Privacy**: when you ask a question, the open note, the conversation and your question are sent to Anthropic through your Claude Code account, and count towards its usage. Nothing is sent otherwise. Jovian has no tools (it cannot read your files or run commands) and ignores your Claude Code customizations.

## Building

There are no prebuilt downloads: you build Jovian from source. You need Git and Rust 1.95 or newer, installed with [rustup](https://rustup.rs) (on Windows, run `rustup-init.exe` and let it install the Visual Studio C++ build tools).

On Linux, install the build libraries first. On Debian or Ubuntu:

```sh
sudo apt install build-essential pkg-config libxkbcommon-dev libwayland-dev libx11-dev libgl1-mesa-dev
```

Then:

```sh
git clone https://github.com/G3ARPUNK/Jovian.git
cd Jovian
cargo run --release -p jovian      # build and start
```

The executable is `target/release/jovian` (`target\release\jovian.exe` on Windows). Without `--release`, the build is faster but the app is slower.

### macOS

```sh
./scripts/bundle-macos.sh            # creates target/release/Jovian.app
./scripts/bundle-macos.sh --install  # also copies it to /Applications
```

### Windows

`jovian.exe` has its icon embedded and can be copied anywhere.

### Linux

- The "open a file" button needs an XDG desktop portal (present on GNOME, KDE and most desktops).
- On Wayland, dropping files onto the window does not work, and the window has no icon of its own (limits of the windowing library). Use the "open a file" button.

## Development

```sh
cargo test                   # tests
cargo test -- --ignored      # tests that really call Claude
cargo clippy --all-targets
```

To change the icon, replace `icon.png` (square, transparent background), then run `./scripts/make-icons.sh` on macOS to regenerate the icons for every platform.

## License

[MIT](LICENSE). The bundled Nunito and JetBrains Mono fonts are under the [SIL Open Font License](app/assets/fonts).
