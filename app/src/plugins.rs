//! Gestion des plugins : découverte dans `plugins/`, génération de la crate
//! `plugins-host`, recompilation de l'app en release et relance.

use std::fs;
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

/// Un plugin trouvé dans `plugins/<dossier>/`.
#[derive(Clone, Debug)]
pub struct PluginInfo {
    /// Nom de la crate (`[package] name`), utilisé dans `plugins-host`.
    pub crate_name: String,
    /// Nom affiché (`[package.metadata.jovian] name`, sinon le nom de la crate).
    pub display_name: String,
    pub description: String,
    /// Nom du dossier dans `plugins/`.
    pub dir_name: String,
}

/// Racine du dépôt Jovian, figée à la compilation.
pub fn repo_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("app/ est dans le dépôt")
        .to_path_buf()
}

/// Plugins compilés dans ce binaire.
pub fn compiled() -> &'static [&'static str] {
    jovian_plugins_host::ENABLED
}

/// Liste les plugins de `plugins_dir`, triés par nom affiché.
pub fn discover(plugins_dir: &Path) -> Vec<PluginInfo> {
    let Ok(entries) = fs::read_dir(plugins_dir) else {
        return Vec::new();
    };
    let mut plugins: Vec<PluginInfo> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let dir_name = entry.file_name().to_string_lossy().into_owned();
            let manifest = fs::read_to_string(entry.path().join("Cargo.toml")).ok()?;
            parse_manifest(&manifest, dir_name)
        })
        .collect();
    plugins.sort_by_key(|p| p.display_name.to_lowercase());
    plugins
}

fn parse_manifest(manifest: &str, dir_name: String) -> Option<PluginInfo> {
    let doc: toml::Table = manifest.parse().ok()?;
    let package = doc.get("package")?.as_table()?;
    let crate_name = package.get("name")?.as_str()?.to_owned();
    let display_name = package
        .get("metadata")
        .and_then(|m| m.get("jovian"))
        .and_then(|j| j.get("name"))
        .and_then(|n| n.as_str())
        .unwrap_or(&crate_name)
        .to_owned();
    let description = package
        .get("description")
        .and_then(|d| d.as_str())
        .unwrap_or_default()
        .to_owned();
    Some(PluginInfo {
        crate_name,
        display_name,
        description,
        dir_name,
    })
}

const HEADER: &str = "Généré par Jovian (Jovian → Plugins…). Ne pas modifier à la main.";

/// Contenu de `plugins-host/Cargo.toml` et `plugins-host/src/lib.rs` pour ces plugins.
pub fn host_files(enabled: &[PluginInfo]) -> (String, String) {
    let mut cargo = format!(
        "# {HEADER}\n[package]\nname = \"jovian-plugins-host\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n\
         [dependencies]\njovian-plugin-api = {{ path = \"../plugin-api\" }}\n"
    );
    for p in enabled {
        cargo += &format!(
            "{} = {{ path = \"../plugins/{}\" }}\n",
            p.crate_name, p.dir_name
        );
    }

    let names: Vec<String> = enabled
        .iter()
        .map(|p| format!("\"{}\"", p.crate_name))
        .collect();
    let calls: Vec<String> = enabled
        .iter()
        .map(|p| format!("        {}::plugin(),\n", p.crate_name.replace('-', "_")))
        .collect();
    let body = if calls.is_empty() {
        "    Vec::new()\n".to_owned()
    } else {
        format!("    vec![\n{}    ]\n", calls.concat())
    };
    let lib = format!(
        "// {HEADER}\n\nuse jovian_plugin_api::Plugin;\n\n\
         pub const ENABLED: &[&str] = &[{}];\n\n\
         /// Crée les plugins activés.\n\
         pub fn load() -> Vec<Box<dyn Plugin>> {{\n{body}}}\n",
        names.join(", ")
    );
    (cargo, lib)
}

/// Copie des fichiers modifiés par une recompilation, pour pouvoir les restaurer en cas d'échec.
struct Backup(Vec<(PathBuf, Option<Vec<u8>>)>);

impl Backup {
    fn take(paths: &[PathBuf]) -> Self {
        Self(
            paths
                .iter()
                .map(|p| (p.clone(), fs::read(p).ok()))
                .collect(),
        )
    }

    fn restore(&self) {
        for (path, content) in &self.0 {
            match content {
                Some(bytes) => {
                    let _ = fs::write(path, bytes);
                }
                None => {
                    let _ = fs::remove_file(path);
                }
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BuildStatus {
    Running,
    Succeeded,
    Failed,
}

/// État partagé entre le thread de compilation et l'interface.
pub struct BuildState {
    pub status: BuildStatus,
    pub log: Vec<String>,
}

pub type SharedBuild = Arc<Mutex<BuildState>>;

/// Écrit `plugins-host` pour `enabled` puis lance `cargo build --release -p jovian`
/// dans un thread. En cas d'échec, `plugins-host` et `Cargo.lock` sont restaurés.
pub fn start_rebuild(enabled: &[PluginInfo], ctx: eframe::egui::Context) -> SharedBuild {
    let repo = repo_dir();
    let host = repo.join("plugins-host");
    let cargo_toml = host.join("Cargo.toml");
    let lib_rs = host.join("src").join("lib.rs");
    let backup = Backup::take(&[cargo_toml.clone(), lib_rs.clone(), repo.join("Cargo.lock")]);

    let state = Arc::new(Mutex::new(BuildState {
        status: BuildStatus::Running,
        log: Vec::new(),
    }));

    let (cargo_content, lib_content) = host_files(enabled);
    if let Err(e) =
        fs::write(&cargo_toml, cargo_content).and_then(|_| fs::write(&lib_rs, lib_content))
    {
        backup.restore();
        {
            let mut s = state.lock().unwrap();
            s.status = BuildStatus::Failed;
            s.log
                .push(format!("Impossible d'écrire plugins-host : {e}"));
        }
        return state;
    }

    let shared = state.clone();
    std::thread::spawn(move || {
        let ok = run_cargo(&repo, &shared, &ctx).unwrap_or_else(|e| {
            shared
                .lock()
                .unwrap()
                .log
                .push(format!("Impossible de lancer cargo : {e}"));
            false
        });
        if !ok {
            backup.restore();
        }
        shared.lock().unwrap().status = if ok {
            BuildStatus::Succeeded
        } else {
            BuildStatus::Failed
        };
        ctx.request_repaint();
    });
    state
}

fn run_cargo(repo: &Path, state: &SharedBuild, ctx: &eframe::egui::Context) -> io::Result<bool> {
    // Chemin de cargo figé à la compilation : fonctionne même lancé depuis le Finder,
    // où ~/.cargo/bin n'est pas dans le PATH. On ajoute aussi son dossier au PATH
    // pour que cargo trouve rustc.
    let cargo = env!("CARGO");
    let mut path = std::env::var_os("PATH").unwrap_or_default();
    let mut dirs: Vec<PathBuf> = Path::new(cargo)
        .parent()
        .map(Path::to_path_buf)
        .into_iter()
        .collect();
    if let Some(home) = dirs::home_dir() {
        dirs.push(home.join(".cargo").join("bin"));
    }
    dirs.extend(std::env::split_paths(&path));
    if let Ok(joined) = std::env::join_paths(dirs) {
        path = joined;
    }

    let mut child = Command::new(cargo)
        .args(["build", "--release", "-p", "jovian", "--color", "never"])
        .current_dir(repo)
        .env("PATH", path)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()?;

    if let Some(stderr) = child.stderr.take() {
        // `map_while` : une erreur de lecture arrête juste le journal, on attend quand même cargo.
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            state.lock().unwrap().log.push(line);
            ctx.request_repaint();
        }
    }
    Ok(child.wait()?.success())
}

/// Lance la nouvelle version de l'app. L'appelant ferme ensuite l'instance actuelle.
///
/// - Depuis un `Jovian.app` : le nouveau binaire remplace celui du bundle, puis le bundle est rouvert.
/// - Sinon : lance directement `target/release/jovian`.
pub fn relaunch() -> io::Result<()> {
    let built = repo_dir()
        .join("target")
        .join("release")
        .join(format!("jovian{}", std::env::consts::EXE_SUFFIX));
    let exe = std::env::current_exe()?;

    if let Some(bundle) = enclosing_app_bundle(&exe) {
        // Copie puis renommage : le binaire en cours d'exécution n'est jamais modifié sur place.
        let tmp = exe.with_extension("new");
        fs::copy(&built, &tmp)?;
        fs::rename(&tmp, &exe)?;
        Command::new("open").arg("-n").arg(bundle).spawn()?;
    } else {
        Command::new(&built).spawn()?;
    }
    Ok(())
}

/// `…/Jovian.app` si `exe` est `…/Jovian.app/Contents/MacOS/jovian`.
fn enclosing_app_bundle(exe: &Path) -> Option<PathBuf> {
    let bundle = exe.parent()?.parent()?.parent()?;
    let is_bundle =
        bundle.extension().is_some_and(|e| e == "app") && exe.parent()?.file_name()? == "MacOS";
    is_bundle.then(|| bundle.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(crate_name: &str, dir: &str) -> PluginInfo {
        PluginInfo {
            crate_name: crate_name.into(),
            display_name: crate_name.into(),
            description: String::new(),
            dir_name: dir.into(),
        }
    }

    #[test]
    fn manifest_metadata() {
        let m = r#"
            [package]
            name = "mon-plugin"
            description = "Fait un truc"
            [package.metadata.jovian]
            name = "Mon Plugin"
        "#;
        let p = parse_manifest(m, "dossier".into()).unwrap();
        assert_eq!(p.crate_name, "mon-plugin");
        assert_eq!(p.display_name, "Mon Plugin");
        assert_eq!(p.description, "Fait un truc");

        let p = parse_manifest("[package]\nname = \"x\"", "x".into()).unwrap();
        assert_eq!(p.display_name, "x");
        assert!(parse_manifest("pas du toml [", "x".into()).is_none());
    }

    #[test]
    fn discovery() {
        let dir = std::env::temp_dir().join(format!("jovian-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        for (folder, manifest) in [
            (
                "b",
                "[package]\nname = \"plugin-b\"\n[package.metadata.jovian]\nname = \"Zèbre\"",
            ),
            ("a", "[package]\nname = \"plugin-a\"\ndescription = \"A\""),
        ] {
            fs::create_dir_all(dir.join(folder)).unwrap();
            fs::write(dir.join(folder).join("Cargo.toml"), manifest).unwrap();
        }
        fs::create_dir_all(dir.join("sans-manifest")).unwrap();
        fs::write(dir.join(".gitkeep"), "").unwrap();

        let found = discover(&dir);
        let names: Vec<&str> = found.iter().map(|p| p.display_name.as_str()).collect();
        assert_eq!(names, ["plugin-a", "Zèbre"]);
        assert_eq!(found[1].dir_name, "b");
        fs::remove_dir_all(&dir).unwrap();

        assert!(discover(Path::new("/dossier/inexistant")).is_empty());
    }

    #[test]
    fn host_generation() {
        let a = info("outil", "outil");
        let b = info("mon-plugin", "dossier");
        let (cargo, lib) = host_files(&[a, b]);
        assert!(cargo.contains("outil = { path = \"../plugins/outil\" }"));
        assert!(cargo.contains("mon-plugin = { path = \"../plugins/dossier\" }"));
        assert!(lib.contains("pub const ENABLED: &[&str] = &[\"outil\", \"mon-plugin\"];"));
        assert!(lib.contains("mon_plugin::plugin(),"));
        assert!(cargo.parse::<toml::Table>().is_ok());

        let (_, empty) = host_files(&[]);
        assert!(empty.contains("&[]") && empty.contains("Vec::new()"));
    }

    /// Le générateur reproduit exactement la crate `plugins-host` du dépôt (aux espaces près,
    /// car `cargo fmt` reformate `lib.rs`) : ce que la fenêtre écrit compile donc.
    #[test]
    fn generator_matches_committed_host() {
        let repo = repo_dir();
        let available = discover(&repo.join("plugins"));
        let enabled: Vec<PluginInfo> = available
            .into_iter()
            .filter(|p| compiled().contains(&p.crate_name.as_str()))
            .collect();
        assert_eq!(enabled.len(), compiled().len());

        let (cargo, lib) = host_files(&enabled);
        let squash = |s: &str| s.split_whitespace().collect::<String>().replace(",]", "]");
        let committed_cargo = fs::read_to_string(repo.join("plugins-host/Cargo.toml")).unwrap();
        let committed_lib = fs::read_to_string(repo.join("plugins-host/src/lib.rs")).unwrap();
        assert_eq!(cargo, committed_cargo);
        assert_eq!(squash(&lib), squash(&committed_lib));
    }

    #[test]
    fn bundle_detection() {
        let exe = Path::new("/Applications/Jovian.app/Contents/MacOS/jovian");
        assert_eq!(
            enclosing_app_bundle(exe),
            Some(PathBuf::from("/Applications/Jovian.app"))
        );
        assert_eq!(
            enclosing_app_bundle(Path::new("/x/target/release/jovian")),
            None
        );
    }
}
