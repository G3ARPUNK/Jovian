//! Ask Jovian : poser des questions à Claude sur la note en cours.
//!
//! On passe par le Claude Code installé sur la machine (`claude -p`), sans clé d'API :
//! il utilise le compte déjà connecté. Chaque question lance un processus `claude` qui
//! reçoit sur son entrée la note et l'historique de la conversation, et renvoie sa
//! réponse en flux JSON (`stream-json`), lu morceau par morceau dans un thread.
//!
//! Claude n'a **aucun outil** (`--tools ""`) : il lit la note qu'on lui donne et
//! répond, il ne peut ni modifier de fichier ni lancer de commande.

use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

use eframe::egui;

/// Modèle utilisé. `None` : celui choisi par défaut dans Claude Code (`/model`).
/// Ex. `Some("haiku")` pour des réponses plus rapides.
const MODEL: Option<&str> = Some("sonnet"); // ou "sonnet", "opus"

/// Personnalité et consignes de Jovian.
const SYSTEM_PROMPT: &str = "Tu est un assistant dans mon app de note privée apellée Jovian. Tu aides la personne \
à réfléchir à la note qu'elle est en train d'écrire : réponds aux questions, explique, \
résume, propose des idées ou des corrections. Réponds en français (sauf si on te parle une \
autre langue), de façon concise et chaleureuse, Tu dois utiliser du Markdown simple (listes, gras, code). Tu ne peux pas modifier \
la note toi-même : si tu proposes un changement, écris le texte à copier.";

/// Réponse en cours ou terminée.
#[derive(Clone, Default)]
pub struct Reply {
    pub text: String,
    pub done: bool,
    pub error: Option<String>,
    /// Arrêtée par l'utilisateur.
    pub stopped: bool,
}

pub struct Exchange {
    pub question: String,
    pub reply: Arc<Mutex<Reply>>,
}

/// Conversation avec Jovian, et le processus `claude` en cours s'il y en a un.
#[derive(Default)]
pub struct Ask {
    pub exchanges: Vec<Exchange>,
    child: Option<Arc<Mutex<Option<Child>>>>,
}

impl Ask {
    /// Une réponse est en train d'arriver.
    pub fn busy(&self) -> bool {
        self.exchanges
            .last()
            .is_some_and(|e| !e.reply.lock().is_ok_and(|r| r.done))
    }

    /// Pose `question` sur la note `note` (titre `title`).
    pub fn send(&mut self, question: String, note: &str, title: Option<&str>, ctx: &egui::Context) {
        let history: Vec<(String, String)> = self
            .exchanges
            .iter()
            .filter_map(|e| {
                let reply = e.reply.lock().ok()?;
                (reply.done && reply.error.is_none() && !reply.text.is_empty())
                    .then(|| (e.question.clone(), reply.text.clone()))
            })
            .collect();
        let prompt = build_prompt(note, title, &history, &question);
        let reply = Arc::new(Mutex::new(Reply::default()));
        self.exchanges.push(Exchange {
            question,
            reply: reply.clone(),
        });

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

    /// Interrompt la réponse en cours.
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

    /// Efface la conversation.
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

/// Lance `claude`, lui envoie `prompt` et remplit `reply` au fur et à mesure.
fn run(
    prompt: &str,
    reply: &Mutex<Reply>,
    slot: &Mutex<Option<Child>>,
    ctx: &egui::Context,
) -> Result<(), String> {
    let exe = find_claude().ok_or(
        "Claude Code est introuvable. Installe-le (https://claude.com/claude-code), \
         puis connecte-toi en lançant `claude` une fois dans un terminal.",
    )?;
    let mut cmd = Command::new(exe);
    cmd.args([
        "-p",
        "--output-format",
        "stream-json",
        "--verbose",
        "--include-partial-messages",
        "--tools",
        "",
        "--strict-mcp-config",
        "--no-session-persistence",
        "--system-prompt",
        SYSTEM_PROMPT,
    ]);
    if let Some(model) = MODEL {
        cmd.args(["--model", model]);
    }
    // Lancé depuis le dossier des notes (et pas depuis un projet de code).
    let dir = crate::notes::notes_dir();
    if dir.is_dir() {
        cmd.current_dir(dir);
    }
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Impossible de lancer Claude Code : {e}"))?;

    let mut stdin = child.stdin.take().ok_or("pas d'entrée")?;
    let stdout = child.stdout.take().ok_or("pas de sortie")?;
    let mut stderr = child.stderr.take().ok_or("pas de sortie d'erreur")?;
    // Arrêt demandé avant même le lancement.
    if reply.lock().is_ok_and(|r| r.stopped) {
        let _ = child.kill();
    }
    // Garder le processus accessible pour « Arrêter ».
    if let Ok(mut s) = slot.lock() {
        *s = Some(child);
    }
    // L'entrée est écrite dans un thread : une très longue note pourrait sinon bloquer.
    let prompt = prompt.to_owned();
    std::thread::spawn(move || {
        let _ = stdin.write_all(prompt.as_bytes());
    });
    let stderr_reader = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = stderr.read_to_string(&mut s);
        s
    });

    let mut final_error = None;
    for line in BufReader::new(stdout).lines() {
        let Ok(line) = line else { break };
        match parse_line(&line) {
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
        return Err(e);
    }
    match status {
        Some(s) if !s.success() && reply.lock().is_ok_and(|r| r.text.is_empty()) => {
            let detail = stderr.trim();
            Err(if detail.is_empty() {
                format!("Claude Code s'est arrêté ({s}).")
            } else {
                last_lines(detail, 6)
            })
        }
        _ => Ok(()),
    }
}

fn last_lines(text: &str, n: usize) -> String {
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(n)..].join("\n")
}

/// Cherche l'exécutable `claude`. Une app lancée depuis le Finder n'a pas le `PATH` du
/// terminal : on regarde donc aussi les dossiers d'installation habituels.
fn find_claude() -> Option<PathBuf> {
    let name = if cfg!(windows) {
        "claude.exe"
    } else {
        "claude"
    };
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    if let Some(home) = dirs::home_dir() {
        dirs.push(home.join(".local/bin"));
        dirs.push(home.join(".claude/local"));
        dirs.push(home.join(".npm-global/bin"));
        dirs.push(home.join(".bun/bin"));
    }
    dirs.extend(["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"].map(PathBuf::from));
    dirs.into_iter().map(|d| d.join(name)).find(|p| p.is_file())
}

/// Texte envoyé à Claude : la note, les échanges précédents, puis la question.
pub fn build_prompt(
    note: &str,
    title: Option<&str>,
    history: &[(String, String)],
    question: &str,
) -> String {
    let mut p = String::new();
    p.push_str("Voici la note ouverte dans Jovian");
    if let Some(title) = title {
        p.push_str(&format!(" (« {title} »)"));
    }
    if note.trim().is_empty() {
        p.push_str(" : elle est vide pour l'instant.\n\n");
    } else {
        p.push_str(" :\n\n<note>\n");
        p.push_str(note);
        p.push_str("\n</note>\n\n");
    }
    if !history.is_empty() {
        p.push_str("Échanges précédents :\n\n");
        for (q, a) in history {
            p.push_str(&format!(
                "<question>\n{q}\n</question>\n<reponse>\n{a}\n</reponse>\n\n"
            ));
        }
    }
    p.push_str("Nouvelle question :\n\n");
    p.push_str(question);
    p
}

#[derive(Debug, PartialEq)]
enum Chunk {
    /// Morceau de réponse.
    Text(String),
    /// Fin : réponse complète, ou message d'erreur.
    Result { text: String, is_error: bool },
}

/// Lit une ligne du flux `stream-json` de Claude Code.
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

    /// Vrai appel à Claude Code (lent, utilise le compte connecté) : lancé seulement avec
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
