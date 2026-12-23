# Jovian

Minimalist Markdown note-taking app in Rust (egui/eframe 0.38, Rust ≥ 1.95, `wgpu` renderer), for macOS, Windows and Linux. Notes are `.md` files in `~/Documents/Jovian/notes/`; any other text file on disk can also be opened and edited. A single crate: `jovian` (`app/`). The repository is meant to be public (MIT license). The `README.md` stays short: description, icon, features, Ask Jovian (setup, privacy), building, license.

## Rules

- **Languages**: code comments and documentation (README, CLAUDE.md) in **English**. Replies to the owner in **French**. The interface (labels, messages, Jovian's system prompt) exists in **French and English** (`i18n.rs`): every new string goes in both tables.
- **Minimalism**: no plugin system, every feature is built into the code, in its own module when possible.
- Before handing back: `cargo fmt`, `cargo clippy --all-targets` (no warnings), `cargo test`. CI (`.github/workflows/ci.yml`) runs them on macOS, Windows and Linux.
- Visual checks are done by the owner. If you launch the app, stop **only your own process** (by its PID), never `pkill jovian`.
- All visual values (colors, radii, shadows, durations) live in `app/src/ui/theme.rs`, nowhere else. The `readable_contrast` test (WCAG contrast, including over the vapour) may fail when a color changes: that is intended.
- Keep this file up to date when a feature or the structure changes, describing the current state (no history).

## Features

- Top bar: Ask Jovian (alien), notes folder, open a file, MD preview, notes panel, new note. macOS menu (About, Hide, Quit).
- Keyboard shortcuts (`shortcuts.rs`, ⌘ = Ctrl on Windows / Linux), going through the same code as the buttons (`JovianApp::act`): ⌘S save, ⌘F search bar (⌘F again closes it like its cross), ⌘L notes panel with the focus in its search (already open: only the focus), ⌘? Ask Jovian with the focus in the question field (again: closes it), ⌘N new note, ⌘⇧N open a file. ⌘? is the logical `?` key (any layout). While the confirmation window is open, only ⌘S works.
- Unsaved changes are never lost silently: opening another note or file, a new note, closing the window or ⌘Q first shows a confirmation (Enregistrer / Ne pas enregistrer / Annuler; Enter saves, Escape cancels). While it is open the editor loses the keyboard focus (egui's `Modal` keeps it otherwise), and gets it back afterwards. Moving a note to the trash does not ask.
- External files: any text file (Markdown, plain text, scripts, config) opens with the "open a file" button (system picker) or by dropping it onto the window ("Déposer pour ouvrir" veil). Refused if not readable (not UTF-8, null byte, over 10 MB). ⌘S saves it in place. The MD preview only affects `.md` / `.markdown`. They do not appear in the notes panel.
- Plain-text editor: ⌘S saves, ⌘Z word by word, right-click on a selection → Bold, Italic, Code, Heading, Subheading. Selecting with the mouse near the top or bottom scrolls the page (`edge_scroll`, settings in `theme::motion`). ⌘F opens a floating search bar: match count, Enter / Shift+Enter or arrows to move, matches highlighted, Escape (or ⌘F again) closes and selects the current match (switches the MD preview off).
- MD preview: home-made rendering (headings, real bold, tables, highlighted code, links opened in the default browser). Only `http(s)://`, `www.` and `mailto:` links are clickable (`browser::target`); on Windows they open through `rundll32 url.dll`, never `cmd`.
- Notes panel: search field at the top (title and content, case-insensitive, focused when the panel opens, Escape clears), open, cross → trash, right-click → Rename.
- **Ask Jovian**: chat with Claude about the current note; Jovian can also edit the note (with undo). Edits only apply to the note the question was about (each open document has an id, `JovianApp::doc`), even if the panel was closed meanwhile; otherwise the card says nothing changed. If Claude Code cannot be found, a help card (install, run `claude`, `/login`, Réessayer) replaces the conversation; sign-in errors are turned into a clear instruction (`ask::explain`).
- Interface language: French if the system language starts with `fr`, English otherwise (`sys-locale`, read once at startup). No setting, no button.
- "Brume jovienne" theme: green like the icon, animated vapour in the background, embedded Nunito + JetBrains Mono fonts.
- To check visually: the shortcuts (⌘L, ⌘?, ⌘N, ⌘⇧N, ⌘F twice; ⌘? on AZERTY), Ask Jovian (and its help card), note edits, Rename, opening / dropping external files, edge scrolling, the confirmation window (including ⌘Q and the red button), ⌘F, the notes search, the English interface. If the app lags on hover while resizing: `theme::motion::AMBIENT = false`, then try the `glow` renderer.
- Ideas not done yet: theme choice, cloud, sharing.

## Important technical points

- **Ask Jovian** (`ask.rs`, `ui/ask_panel.rs`): no API key, the app runs the installed Claude Code: `claude -p --output-format stream-json --verbose --include-partial-messages --safe-mode --tools "" --strict-mcp-config --no-session-persistence --system-prompt <Jovian>`. The note, history and question go through standard input; no tools, no saved session, none of the user's Claude Code customizations. `find_claude` also searches outside the `PATH` (app launched from the Finder); for an npm install on Windows it uses the `claude.exe` inside the package, as `claude.cmd` cannot take the multi-line prompt. On Windows the process starts with `CREATE_NO_WINDOW`. Model: `ask::MODEL`.
- **Unsaved changes** (`app.rs`): actions that replace the text go through `JovianApp::request` with a `Pending` (Open, NewNote, Close); if dirty, `ui/confirm.rs` (`egui::Modal`) asks. Closing is caught in `App::logic` (it also runs while minimized): `close_requested` + dirty → `CancelClose`. The macOS Quit item is a custom `MenuItem` (⌘Q) sending `ViewportCommand::Close`, because muda's predefined Quit ends the app without a close request.
- **Shortcuts** (`shortcuts.rs`): `shortcuts::read` consumes them most specific first, since egui ignores an extra Shift (⌘⇧N before ⌘N). `JovianApp::shortcuts` maps them to `act` (top bar actions), `open_find` / `close_find`, `AskPanel::focus_input`.
- **⌘F** (`find.rs`, `ui/find_bar.rs`): `find::matches` gives case-insensitive byte ranges, kept in a `find::Cache` (recomputed only when the text or query changes); while the bar is open the editor uses a `TextEdit::layouter` (`highlighted` in `app.rs`) with `theme::FIND_MATCH` / `FIND_CURRENT` backgrounds; the editor has a fixed id (`editor_id`) to get the focus back.
- **Note edits** (`note_edit.rs`): Claude writes `<modif><avant>…</avant><apres>…</apres></modif>` or `<reecrire>…</reecrire>` (format in `SYSTEM_PROMPT`), applied to the editor's text when the reply ends. In a CRLF file, the edits follow its line endings.
- **Languages** (`i18n.rs`): `Strings` has one field per string, filled in `FR` and `EN` (the compiler refuses a missing translation); strings with parameters are functions (`i18n::save_error`…). `i18n::t()` gives the current table; without `i18n::init()` (tests) the language is French. The edit tags (`<modif>`, `<avant>`, `<apres>`, `<reecrire>`) are the same in both languages.
- Real calls to Claude are ignored tests: `cargo test -- --ignored`.
- **Platforms**: a release build on Windows has no console (`windows_subsystem`). On Wayland, winit supports neither file drag and drop nor the window icon.
- **egui pitfalls**:
  - The context lock is not reentrant: never `ui.input`, `ui.ctx()` or `ui.data` inside a `ui.data_mut` / `ui.input` closure, or the app freezes (test `click_does_not_freeze`).
  - `Id::new` is deprecated: use `Id::unique`.
  - A panel widens if its content overflows: put wide content in a `ScrollArea::horizontal` and `.wrap()` on `Label`s in horizontal layouts.
  - Right-click clears the selection: `JovianApp::editor_menu` restores the one from the previous frame; `format.rs` works in bytes.
  - For links, request the hand cursor after `text_with_links`. No simulated clicks in tests (it would open Firefox).
  - While a mouse selection is in progress, the app forces the editor's scroll offset (`drag_scroll`), otherwise egui's scroll-to-cursor fights the edge scrolling and stutters.
- **Markdown**: `pulldown-cmark` + home-made rendering (`ui/markdown.rs`), because `egui_commonmark` has no real bold. Highlighting: `syntect` + `two-face` (`ui/syntax.rs`, theme built from `theme::syntax`).
- Variable **fonts**: each weight is a named family with `wght` fixed (`ui/fonts.rs`).
- File picker: `rfd` (synchronous call; XDG portal on Linux, no GTK). Drag and drop: `i.raw.dropped_files` / `hovered_files` read in `JovianApp::drop_files`. Reading goes through `files::read_text` (notes included).
- No native Edit menu (it would steal ⌘C / ⌘V from egui). Trash via `trash` (`NSFileManager` on macOS).
- **File names**: taken from the first heading (`# My Title` → `my-title.md`, otherwise `note-<timestamp>.md`, `-2` suffix if taken). A heading is 1 to 6 `#` then a space, outside ``` / ~~~ blocks (`#hashtag` is not one). Names are capped at 120 bytes and Windows device names (`con`, `com1`…) get a `-note` suffix. Renaming changes the heading, then the file.
- **Notes list**: `notes::list` reads every note (title, lowercase search text). It is only called when the panel is open and `notes_stale` is set (startup, save, rename, delete, opening the panel).
- **Editor undo**: opening a document or a new note clears egui's undo history (`reset_undo`), since the editor id is fixed.
- Icons generated from `icon.png` by `scripts/make-icons.sh`; `scripts/bundle-macos.sh` builds `Jovian.app`.

## Structure

```
app/src/main.rs, app.rs   startup; main screen, ⌘S, ⌘Z, ⌘F, notes, right-click, drag and drop, confirmation
app/src/ask.rs            Ask Jovian (calling Claude Code)
app/src/note_edit.rs      note edits by Jovian
app/src/notes.rs          notes folder: listing, saving, renaming, trash
app/src/files.rs          external text files: reading, Markdown or not, picker
app/src/find.rs           ⌘F: finding matches in the text
app/src/shortcuts.rs      keyboard shortcuts
app/src/format.rs         formatting of the selection
app/src/browser.rs        opening links (default browser)
app/src/i18n.rs           interface languages (French, English)
app/src/menu.rs           macOS menu (muda)
app/src/ui/               theme, vapeur, widgets, topbar, sidebar, ask_panel, confirm, find_bar, markdown, syntax, fonts
app/build.rs, app/assets/ Windows icon; icons, fonts, jovian.png
scripts/                  make-icons.sh, bundle-macos.sh
```

## Owner's vision

A personal notes app, extremely minimalist and distraction-free: a blank page, a few buttons at the top right, ⌘S to save as `.md` in a local folder. The original idea was a modular app made of plugins; it was dropped for simplicity, and the planned features (text, Claude, themes, cloud, sharing) are built directly into the app.
