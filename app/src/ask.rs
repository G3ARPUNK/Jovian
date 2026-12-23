//! Ask Jovian: asking Claude questions about the current note.
//!
//! It goes through the Claude Code installed on the machine (`claude -p`), with no API key:
//! it uses the account already signed in. Each question starts a `claude` process that
//! receives the note and the conversation history on its input, and sends back its
//! reply as a JSON stream (`stream-json`), read piece by piece in a thread.
//!
//! Claude has **no tools** (`--tools ""`): it can neither touch files nor run
//! commands. To edit the note, it writes `<modif>` blocks in its reply, which
//! the app applies to the editor's text (`crate::note_edit`).
//!
//! It runs with `--safe-mode`: the user's own Claude Code setup (CLAUDE.md, hooks,
//! plugins, MCP servers) does not change how Jovian behaves.

use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

use eframe::egui;

use crate::i18n::{self, t};

/// Where to get Claude Code (help card, error message).
pub const INSTALL_URL: &str = "https://claude.com/claude-code";

/// Model used. `Some("haiku")` gives faster replies; `None`, the default one chosen
/// in Claude Code (`/model`).
const MODEL: Option<&str> = Some("sonnet");

/// Reply in progress or finished.
#[derive(Clone, Default)]
pub struct Reply {
    pub text: String,
    pub done: bool,
    pub error: Option<String>,
    /// Stopped by the user.
    pub stopped: bool,
}

pub struct Exchange {
    pub question: String,
    pub reply: Arc<Mutex<Reply>>,
    /// Document the question was about (see `JovianApp::doc`): the edits are only
    /// applied if it is still the open one.
    pub doc: u64,
    /// Note edits contained in the reply (see `crate::note_edit`).
    pub edit: EditState,
}

impl Exchange {
    pub fn new(question: String, reply: Arc<Mutex<Reply>>, doc: u64) -> Self {
        Self {
            question,
            reply,
            doc,
            edit: EditState::default(),
        }
    }
}

/// What the reply changed in the note, to show it and allow undoing it.
#[derive(Default)]
pub struct EditState {
    /// The reply is finished and its edits have been applied (or ignored).
    pub processed: bool,
    /// One result per edit block (passage not found…).
    pub results: Vec<Result<(), String>>,
    /// Note before and right after the edits (`None` if nothing changed).
    pub before: Option<String>,
    pub after: Option<String>,
    /// Edits undone by the user.
    pub undone: bool,
}

impl EditState {
    /// Undo is possible as long as the note has not changed since (otherwise it would erase
    /// what was written afterwards).
    pub fn can_undo(&self, note: &str) -> bool {
        !self.undone && self.before.is_some() && self.after.as_deref() == Some(note)
    }

    /// Restores the note to how it was before the edits.
    pub fn undo(&mut self, note: &mut String) {
        if self.can_undo(note)
            && let Some(before) = &self.before
        {
            note.clone_from(before);
            self.undone = true;
        }
    }
}

/// Conversation with Jovian, and the running `claude` process if there is one.
#[derive(Default)]
pub struct Ask {
    pub exchanges: Vec<Exchange>,
    child: Option<Arc<Mutex<Option<Child>>>>,
}

impl Ask {
    /// A reply is arriving.
    pub fn busy(&self) -> bool {
        self.exchanges
            .last()
            .is_some_and(|e| !e.reply.lock().is_ok_and(|r| r.done))
    }

    /// Asks `question` about the note `note` (heading `title`), open as document `doc`.
    pub fn send(
        &mut self,
        question: String,
        note: &str,
        title: Option<&str>,
        doc: u64,
        ctx: &egui::Context,
    ) {
        let history: Vec<(String, String)> = self
            .exchanges
            .iter()
            .filter_map(|e| {
                let reply = e.reply.lock().ok()?;
                (reply.done && reply.error.is_none() && !reply.text.is_empty())
                    .then(|| (e.question.clone(), crate::note_edit::summarize(&reply.text)))
            })
            .collect();
        let prompt = build_prompt(note, title, &history, &question);
        let reply = Arc::new(Mutex::new(Reply::default()));
        self.exchanges
            .push(Exchange::new(question, reply.clone(), doc));

        let child = Arc::new(Mutex::new(None));
        self.child = Some(child.clone());
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = run(&prompt, &reply, &child, &ctx);
            if let Ok(mut r) = reply.lock() {
                if let Err(e) = result
                    && !r.stopped
                {
                    r.error = Some(e);
                }
                r.done = true;
            }
            ctx.request_repaint();
        });
    }

    /// Interrupts the reply in progress.
    pub fn stop(&mut self) {
        if let Some(last) = self.exchanges.last()
            && let Ok(mut r) = last.reply.lock()
            && !r.done
        {
            r.stopped = true;
        }
        if let Some(child) = self.child.take()
            && let Ok(mut child) = child.lock()
            && let Some(child) = child.as_mut()
        {
            let _ = child.kill();
        }
    }

    /// Clears the conversation.
    pub fn clear(&mut self) {
        self.stop();
        self.exchanges.clear();
    }
}

impl Drop for Ask {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Starts `claude`, sends it `prompt` and fills `reply` as it goes.
fn run(
    prompt: &str,
    reply: &Mutex<Reply>,
    slot: &Mutex<Option<Child>>,
    ctx: &egui::Context,
) -> Result<(), String> {
    let exe = find_claude().ok_or_else(|| i18n::claude_not_found(INSTALL_URL))?;
    let mut cmd = Command::new(exe);
    cmd.args([
        "-p",
        "--output-format",
        "stream-json",
        "--verbose",
        "--include-partial-messages",
        "--safe-mode",
        "--tools",
        "",
        "--strict-mcp-config",
        "--no-session-persistence",
        "--system-prompt",
        t().system_prompt,
    ]);
    if let Some(model) = MODEL {
        cmd.args(["--model", model]);
    }
    // Started from the notes folder (and not from a code project).
    let dir = crate::notes::notes_dir();
    if dir.is_dir() {
        cmd.current_dir(dir);
    }
    // Windows: without this flag, a console window pops up for every question.
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(crate::i18n::cannot_start_claude)?;

    let mut stdin = child.stdin.take().ok_or(t().no_pipe)?;
    let stdout = child.stdout.take().ok_or(t().no_pipe)?;
    let mut stderr = child.stderr.take().ok_or(t().no_pipe)?;
    // Keep the process reachable for "Stop". `stop` sets `stopped` before taking the
    // slot lock: checking it under that lock means a Stop clicked during startup is
    // never missed (either it finds the child here, or we see `stopped`).
    if let Ok(mut s) = slot.lock() {
        if reply.lock().is_ok_and(|r| r.stopped) {
            let _ = child.kill();
        }
        *s = Some(child);
    }
    // The input is written in a thread: a very long note could otherwise block.
    let prompt = prompt.to_owned();
    std::thread::spawn(move || {
        let _ = stdin.write_all(prompt.as_bytes());
    });
    let stderr_reader = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = stderr.read_to_end(&mut bytes);
        String::from_utf8_lossy(&bytes).into_owned()
    });

    let mut final_error = None;
    for line in BufReader::new(stdout).split(b'\n') {
        let Ok(line) = line else {
            // Unreadable output: end the process, otherwise it could block writing to a
            // pipe nobody reads, and `wait` below would never return.
            if let Ok(mut s) = slot.lock()
                && let Some(child) = s.as_mut()
            {
                let _ = child.kill();
            }
            break;
        };
        match parse_line(&String::from_utf8_lossy(&line)) {
            Some(Chunk::Text(t)) => {
                if let Ok(mut r) = reply.lock() {
                    r.text.push_str(&t);
                }
                ctx.request_repaint();
            }
            Some(Chunk::Result { text, is_error }) => {
                if is_error {
                    final_error = Some(text);
                } else if let Ok(mut r) = reply.lock()
                    && r.text.is_empty()
                {
                    r.text = text;
                }
            }
            None => {}
        }
    }

    let status = slot
        .lock()
        .ok()
        .and_then(|mut s| s.take())
        .and_then(|mut c| c.wait().ok());
    let stderr = stderr_reader.join().unwrap_or_default();
    if let Some(e) = final_error {
        return Err(explain(e));
    }
    match status {
        Some(s) if !s.success() && reply.lock().is_ok_and(|r| r.text.is_empty()) => {
            let detail = stderr.trim();
            Err(if detail.is_empty() {
                crate::i18n::claude_stopped(s)
            } else {
                explain(last_lines(detail, 6))
            })
        }
        _ => Ok(()),
    }
}

/// Turns Claude Code's sign-in and outdated-version errors into a clear instruction;
/// other errors are kept.
fn explain(error: String) -> String {
    let lower = error.to_lowercase();
    let signed_out = ["/login", "not logged in", "invalid api key"]
        .iter()
        .any(|hint| lower.contains(hint));
    if signed_out {
        t().login_help.to_owned()
    } else if lower.contains("unknown option") {
        t().update_help.to_owned()
    } else {
        error
    }
}

/// Whether the `claude` executable can be found (see `find_claude`).
pub fn claude_available() -> bool {
    find_claude().is_some()
}

fn last_lines(text: &str, n: usize) -> String {
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(n)..].join("\n")
}

/// Looks for the `claude` executable. An app launched from the Finder does not have the
/// terminal's `PATH`: so the usual install folders are checked too.
fn find_claude() -> Option<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    if let Some(home) = dirs::home_dir() {
        dirs.push(home.join(".local/bin"));
        dirs.push(home.join(".claude/local"));
        dirs.push(home.join(".npm-global/bin"));
        dirs.push(home.join(".bun/bin"));
    }
    if cfg!(windows) {
        // Where `npm install -g` puts its commands.
        dirs.extend(dirs::config_dir().map(|d| d.join("npm")));
    } else {
        dirs.extend(["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"].map(PathBuf::from));
    }
    dirs.iter().find_map(|d| claude_in(d, cfg!(windows)))
}

/// The `claude` executable of folder `dir`. On Windows, npm only puts a `claude.cmd`
/// script there, which cannot receive the multi-line system prompt: the real program
/// it calls, inside the npm package, is used instead.
fn claude_in(dir: &Path, windows: bool) -> Option<PathBuf> {
    if !windows {
        return Some(dir.join("claude")).filter(|p| p.is_file());
    }
    let native = dir.join("claude.exe");
    if native.is_file() {
        return Some(native);
    }
    if !dir.join("claude.cmd").is_file() {
        return None;
    }
    let package = dir.join("node_modules/@anthropic-ai/claude-code/bin/claude.exe");
    Some(package).filter(|p| p.is_file())
}

/// Text sent to Claude: the note, the previous exchanges, then the question.
fn build_prompt(
    note: &str,
    title: Option<&str>,
    history: &[(String, String)],
    question: &str,
) -> String {
    let mut p = String::new();
    p.push_str(&i18n::prompt_note_intro(title));
    if note.trim().is_empty() {
        p.push_str(t().prompt_note_empty);
        p.push_str("\n\n");
    } else {
        p.push_str(i18n::colon());
        p.push_str("\n\n<note>\n");
        p.push_str(note);
        p.push_str("\n</note>\n\n");
    }
    if !history.is_empty() {
        p.push_str(t().prompt_history);
        p.push_str("\n\n");
        for (q, a) in history {
            p.push_str(&format!(
                "<question>\n{q}\n</question>\n<reponse>\n{a}\n</reponse>\n\n"
            ));
        }
    }
    p.push_str(t().prompt_question);
    p.push_str("\n\n");
    p.push_str(question);
    p
}

#[derive(Debug, PartialEq)]
enum Chunk {
    /// Piece of the reply.
    Text(String),
    /// End: complete reply, or error message.
    Result { text: String, is_error: bool },
}

/// Reads one line of Claude Code's `stream-json` stream.
fn parse_line(line: &str) -> Option<Chunk> {
    let v: serde_json::Value = serde_json::from_str(line).ok()?;
    match v.get("type")?.as_str()? {
        "stream_event" => {
            let delta = v.get("event")?.get("delta")?;
            if delta.get("type")?.as_str()? != "text_delta" {
                return None;
            }
            Some(Chunk::Text(delta.get("text")?.as_str()?.to_owned()))
        }
        "result" => Some(Chunk::Result {
            text: v
                .get("result")
                .and_then(|r| r.as_str())
                .unwrap_or_default()
                .to_owned(),
            is_error: v.get("is_error").and_then(|e| e.as_bool()).unwrap_or(false),
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_stream() {
        let delta = r#"{"type":"stream_event","event":{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"bonjour terrien"}},"session_id":"x"}"#;
        assert_eq!(
            parse_line(delta),
            Some(Chunk::Text("bonjour terrien".into()))
        );
        let start = r#"{"type":"stream_event","event":{"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}}"#;
        assert_eq!(parse_line(start), None);
        let result = r#"{"type":"result","subtype":"success","is_error":false,"result":"bonjour terrien","session_id":"x"}"#;
        assert_eq!(
            parse_line(result),
            Some(Chunk::Result {
                text: "bonjour terrien".into(),
                is_error: false
            })
        );
        assert_eq!(parse_line(r#"{"type":"system","subtype":"init"}"#), None);
        assert_eq!(parse_line("pas du json"), None);
    }

    #[test]
    fn sign_in_errors_are_explained() {
        assert_eq!(
            explain("Invalid API key · Please run /login".into()),
            t().login_help
        );
        assert_eq!(explain("Not logged in".into()), t().login_help);
        assert_eq!(explain("réseau coupé".into()), "réseau coupé");
        assert_eq!(
            explain("error: unknown option '--safe-mode'".into()),
            t().update_help
        );
    }

    #[test]
    fn finds_native_and_npm_installs() {
        let dir = std::env::temp_dir().join(format!("jovian-claude-{}", std::process::id()));
        let bin = dir.join("node_modules/@anthropic-ai/claude-code/bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(bin.join("claude.exe"), "").unwrap();
        // The package alone, without the npm command: not an install.
        assert_eq!(claude_in(&dir, true), None);
        std::fs::write(dir.join("claude.cmd"), "").unwrap();
        assert_eq!(claude_in(&dir, true), Some(bin.join("claude.exe")));
        std::fs::write(dir.join("claude.exe"), "").unwrap();
        assert_eq!(claude_in(&dir, true), Some(dir.join("claude.exe")));
        assert_eq!(claude_in(&dir, false), None);
        std::fs::write(dir.join("claude"), "").unwrap();
        assert_eq!(claude_in(&dir, false), Some(dir.join("claude")));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Real call to Claude Code (slow, uses the signed-in account): only run with
    /// `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn real_claude_roundtrip() {
        let ctx = egui::Context::default();
        let mut ask = Ask::default();
        ask.send(
            "Quel est le titre de ma note ? Réponds juste par le titre.".into(),
            "# Planète verte\nNotes sur Jovian.",
            Some("Planète verte"),
            0,
            &ctx,
        );
        let start = std::time::Instant::now();
        while ask.busy() && start.elapsed().as_secs() < 120 {
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        let reply = ask.exchanges[0].reply.lock().unwrap().clone();
        assert!(reply.done, "pas de réponse en 2 minutes");
        assert_eq!(reply.error, None);
        println!("Réponse de Jovian : {}", reply.text);
        assert!(reply.text.to_lowercase().contains("planète verte"));
    }

    /// Real call: Jovian must reply with an edit block that applies to the
    /// note. Only run with `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn real_claude_edits_note() {
        let ctx = egui::Context::default();
        let mut ask = Ask::default();
        let mut note = String::from("# Courses\n- lait\n- pain");
        ask.send(
            "Remplace le pain par des pommes dans ma note.".into(),
            &note,
            Some("Courses"),
            0,
            &ctx,
        );
        let start = std::time::Instant::now();
        while ask.busy() && start.elapsed().as_secs() < 120 {
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        let reply = ask.exchanges[0].reply.lock().unwrap().clone();
        assert!(reply.done, "pas de réponse en 2 minutes");
        assert_eq!(reply.error, None);
        println!("Réponse de Jovian : {}", reply.text);
        let ops = crate::note_edit::ops(&reply.text);
        assert!(!ops.is_empty(), "aucun bloc de modification");
        let results = crate::note_edit::apply(&mut note, &ops);
        assert!(results.iter().all(Result::is_ok), "{results:?}");
        println!("Note modifiée :\n{note}");
        assert!(note.to_lowercase().contains("pomme"));
        assert!(!note.contains("pain"));
    }

    #[test]
    fn prompt_contains_note_history_and_question() {
        let history = [("Q1".to_owned(), "R1".to_owned())];
        let p = build_prompt("# Courses\n- lait", Some("Courses"), &history, "Q2");
        assert!(p.contains("« Courses »"));
        assert!(p.contains("<note>\n# Courses\n- lait\n</note>"));
        assert!(p.find("R1").unwrap() < p.find("Q2").unwrap());
        assert!(build_prompt("  ", None, &[], "?").contains("vide"));
    }
}
