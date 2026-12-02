//! Main-checkout source tracking and staged server/client builds. Socket and HTTP lifetimes belong
//! to the server; client publication can be rolled back until its replacement is ready.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::Duration;
use symphony_board::sys::{Child, Command, FileLock, Stdio};

const POLL: Duration = Duration::from_millis(50);
const BUILD_GRACE: Duration = Duration::from_secs(2);

/// `file`'s lock, tried again until it is free, held until what this answers drops.
///
/// Lock waits must observe shutdown too: a stopper may hold the startup lock while waiting for
/// this server to end. A kernel-blocking lock in the reload worker would deadlock that stop.
pub fn lock_until(mut file: File, stopping: impl Fn() -> bool) -> Result<FileLock, String> {
    loop {
        if stopping() {
            return Err("reload cancelled by shutdown".into());
        }
        file = match FileLock::attempt(file) {
            Ok(held) => return Ok(held),
            Err((file, TryLockError::WouldBlock)) => {
                #[expect(
                    clippy::disallowed_methods,
                    reason = "no-timed-waits baseline: tries a file lock again until it is free, where a blocking lock is the event"
                )]
                std::thread::sleep(POLL);
                file
            }
            Err((_, TryLockError::Error(problem))) => return Err(problem.to_string()),
        };
    }
}

/// The launcher, cargo and rustc inherit one process group of this build's own. Keep its leader
/// unreaped through cancellation, so its pid cannot be recycled before the last group signal.
struct BuildProcess {
    child: Child,
    reaped: bool,
}

impl BuildProcess {
    fn cancel(&mut self) {
        if self.reaped {
            return;
        }
        let group = libc::pid_t::try_from(self.child.id()).expect("a native child pid fits pid_t");
        // SAFETY: process_group(0) made this owned child the leader. No other server or build
        // joins it. The unreaped leader reserves this group id throughout both signals.
        unsafe { libc::killpg(group, libc::SIGTERM) };
        #[expect(
            clippy::disallowed_methods,
            reason = "no-timed-waits baseline: a grace between two signals, where the child's end is the event"
        )]
        std::thread::sleep(BUILD_GRACE);
        // The launcher may already have ended while a compiler ignores TERM. Kill the whole
        // owned group before reaping the leader, including children that inherited pipe/lock fds.
        unsafe { libc::killpg(group, libc::SIGKILL) };
        let _ = self.child.wait();
        self.reaped = true;
    }
}

impl Drop for BuildProcess {
    fn drop(&mut self) {
        self.cancel();
    }
}

fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let done = symphony_board::sys::output(crate::children::git().args(args).current_dir(root))
        .map_err(|e| e.to_string())?;
    if !done.status.success() {
        return Err(String::from_utf8_lossy(&done.stderr).trim().into());
    }
    Ok(String::from_utf8_lossy(&done.stdout).trim().into())
}

/// Reject a branch checkout even when somebody explicitly names it as a server's root.
pub fn main_only(root: &Path) -> Result<(), String> {
    let trees = git(root, &["worktree", "list", "--porcelain"])?;
    let main = trees
        .lines()
        .next()
        .and_then(|s| s.strip_prefix("worktree "));
    if main.map(Path::new).and_then(|p| p.canonicalize().ok()) != root.canonicalize().ok()
        || git(root, &["symbolic-ref", "--quiet", "--short", "HEAD"])?
            != crate::project::Project::of(root).default_branch
    {
        return Err(format!(
            "{} is not the main checkout on main",
            root.display()
        ));
    }
    Ok(())
}

fn files(path: &Path, into: &mut BTreeSet<PathBuf>) -> Result<(), String> {
    if path.is_dir() {
        for entry in fs::read_dir(path).map_err(|e| format!("{}: {e}", path.display()))? {
            files(&entry.map_err(|e| e.to_string())?.path(), into)?;
        }
    } else if path.is_file() {
        into.insert(path.into());
    }
    Ok(())
}

fn crate_directories(root: &Path, app: impl AsRef<Path>) -> Result<BTreeSet<PathBuf>, String> {
    let root = root
        .canonicalize()
        .map_err(|e| format!("{}: {e}", root.display()))?;
    static PATHS: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(r#"\bpath\s*=\s*["']([^"']+)["']"#).expect("a constant path expression")
    });
    let mut pending = vec![root.join(app)];
    let mut seen = BTreeSet::new();
    while let Some(folder) = pending.pop() {
        let folder = folder
            .canonicalize()
            .map_err(|e| format!("{}: {e}", folder.display()))?;
        if !folder.starts_with(&root) || !seen.insert(folder.clone()) {
            continue;
        }
        let manifest = folder.join("Cargo.toml");
        let text =
            fs::read_to_string(&manifest).map_err(|e| format!("{}: {e}", manifest.display()))?;
        for capture in PATHS.captures_iter(&text) {
            let dependency = folder.join(&capture[1]);
            if dependency.join("Cargo.toml").is_file() {
                pending.push(dependency);
            }
        }
    }
    Ok(seen)
}

/// The server's package and its transitive local crates, including path build dependencies. The
/// client is no crate: its sources are [`client_inputs`]'.
pub fn source_directories(root: &Path) -> Result<BTreeSet<PathBuf>, String> {
    let sdk = workspace(root);
    let server = sdk.join("apps/symphony-server");
    let mut directories = if server.join("Cargo.toml").is_file() {
        crate_directories(root, &server)?
    } else if root.join("apps/symphony-host/Cargo.toml").is_file() {
        crate_directories(root, "apps/symphony-host")?
    } else {
        return Err(format!(
            "{}: no owned server or host manifest",
            server.display()
        ));
    };
    if sdk != root && root.join("apps/symphony-host/Cargo.toml").is_file() {
        directories.extend(crate_directories(root, "apps/symphony-host")?);
    }
    Ok(directories)
}

fn crate_inputs(
    directories: BTreeSet<PathBuf>,
    inputs: &mut BTreeSet<PathBuf>,
) -> Result<(), String> {
    for folder in directories {
        inputs.insert(folder.join("Cargo.toml"));
        files(&folder.join("src"), inputs)?;
        files(&folder.join("build.rs"), inputs)?;
        files(&folder.join("client/public"), inputs)?;
    }
    Ok(())
}

/// The source workspace owned by this root: its own server package wins over a nested kit.
pub fn workspace(root: &Path) -> PathBuf {
    if root.join("apps/symphony-server/Cargo.toml").is_file() {
        root.into()
    } else {
        root.join("symphony")
    }
}

/// The client's package in the source workspace: the web client (React, built by Vite).
pub const CLIENT_PACKAGE: &str = "apps/symphony-web";

/// What the client's package holds that is no source of its build: the packages npm installed, the
/// install's lock, and what a build or a coverage run of a developer's own leaves there (its
/// `.gitignore`'s entries).
pub const CLIENT_OUTPUTS: [&str; 4] = ["node_modules", ".install", "dist", "coverage"];

/// Whether `path`, under the client's package `web`, is a source of its build: not one of
/// [`CLIENT_OUTPUTS`] or under one, and no guide (`*.md`).
pub fn client_source(web: &Path, path: &Path) -> bool {
    let Ok(inner) = path.strip_prefix(web) else {
        return false;
    };
    let first = inner.components().next().map(|part| part.as_os_str());
    !CLIENT_OUTPUTS
        .iter()
        .any(|name| first == Some(name.as_ref()))
        && path.extension().is_none_or(|extension| extension != "md")
}

fn client_inputs(root: &Path, inputs: &mut BTreeSet<PathBuf>) -> Result<(), String> {
    let sdk = workspace(root);
    let web = sdk.join(CLIENT_PACKAGE);
    if web.is_dir() {
        for entry in fs::read_dir(&web).map_err(|e| format!("{}: {e}", web.display()))? {
            let path = entry.map_err(|e| e.to_string())?.path();
            if client_source(&web, &path) {
                files(&path, inputs)?;
            }
        }
        inputs.retain(|path| !path.starts_with(&web) || client_source(&web, path));
    }
    // The shell carries the server's notice styles, and the recipe, the launchers and the pinned
    // Node's runner configure the build as well as Vite itself.
    for name in [
        "apps/symphony-server/src/notices.css",
        "tools/node.sh",
        "tools/rs-bin.sh",
        "tools/check_lock.sh",
    ] {
        files(&sdk.join(name), inputs)?;
    }
    for name in [
        "justfile",
        "tools/rs-bin.sh",
        "tools/cargo.sh",
        "tools/test-rs.sh",
        "tools/check_lock.sh",
        "symphony/justfile",
    ] {
        files(&root.join(name), inputs)?;
    }
    Ok(())
}

fn common_inputs(root: &Path) -> Result<BTreeSet<PathBuf>, String> {
    let mut inputs = BTreeSet::new();
    for name in [
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        ".cargo",
        "symphony/Cargo.toml",
        "symphony/Cargo.lock",
        "symphony/.cargo",
        "symphony/rust-toolchain.toml",
    ] {
        files(&root.join(name), &mut inputs)?;
    }
    Ok(inputs)
}

fn hash_files(root: &Path, inputs: BTreeSet<PathBuf>) -> Result<String, String> {
    let mut hash = Sha256::new();
    for path in inputs {
        let name = path
            .strip_prefix(root)
            .map_err(|e| e.to_string())?
            .to_string_lossy();
        let bytes = fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        hash.update(name.len().to_le_bytes());
        hash.update(name.as_bytes());
        hash.update(bytes.len().to_le_bytes());
        hash.update(bytes);
    }
    Ok(hash
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

/// Hash both products' build inputs. Runtime documents belong to the read hub.
pub fn fingerprint(root: &Path) -> Result<String, String> {
    main_only(root)?;
    let mut inputs = common_inputs(root)?;
    crate_inputs(source_directories(root)?, &mut inputs)?;
    client_inputs(root, &mut inputs)?;
    hash_files(root, inputs)
}

/// Separate client identity lets a server-only reload reuse its installed release bundle.
pub fn client_fingerprint(root: &Path) -> Result<String, String> {
    main_only(root)?;
    let mut inputs = common_inputs(root)?;
    client_inputs(root, &mut inputs)?;
    hash_files(root, inputs)
}

const CLIENT_INSTALLED: &str = "client-installed.json";

#[derive(Serialize, Deserialize)]
struct ClientInstalled {
    source: String,
    distribution: String,
}

fn distribution(public: &Path) -> Result<String, String> {
    let mut inputs = BTreeSet::new();
    files(public, &mut inputs)?;
    if !public.join("index.html").is_file() {
        return Err(format!(
            "{}: client build has no index.html",
            public.display()
        ));
    }
    hash_files(public, inputs)
}

/// A missing or manually changed bundle cannot inherit another distribution's source stamp.
pub fn installed_client_source(home: &Path) -> Option<String> {
    let stamp: ClientInstalled =
        serde_json::from_slice(&fs::read(home.join(CLIENT_INSTALLED)).ok()?).ok()?;
    (distribution(&home.join("client/public")).ok()? == stamp.distribution).then_some(stamp.source)
}

fn copy_assets(from: &Path, to: &Path) -> Result<(), String> {
    if !from.is_dir() {
        return Ok(());
    }
    fs::create_dir_all(to).map_err(|e| format!("{}: {e}", to.display()))?;
    for entry in fs::read_dir(from).map_err(|e| format!("{}: {e}", from.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let dest = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_assets(&entry.path(), &dest)?;
        } else {
            fs::copy(entry.path(), &dest).map_err(|e| format!("{}: {e}", dest.display()))?;
        }
    }
    Ok(())
}

/// The installed client's builds and the list of them, `builds.json`, copied into the folder a
/// client build publishes over (`to`), so its publication keeps the newest of them (`KEEP` in
/// `cli/publish.rs`) as it would over the installed client itself.
fn copy_installed(from: &Path, to: &Path) -> Result<(), String> {
    copy_assets(&from.join("assets"), &to.join("assets"))?;
    let builds = from.join(crate::cli::BUILDS);
    if builds.is_file() {
        fs::create_dir_all(to).map_err(|e| format!("{}: {e}", to.display()))?;
        let dest = to.join(crate::cli::BUILDS);
        fs::copy(&builds, &dest).map_err(|e| format!("{}: {e}", dest.display()))?;
    }
    Ok(())
}

/// Own a scratch bundle and, after publication, the old bundle needed for startup rollback.
pub struct ClientUpdate {
    stage: PathBuf,
    home: PathBuf,
    stamp: ClientInstalled,
    previous_stamp: Option<Vec<u8>>,
    published: bool,
    committed: bool,
}

impl ClientUpdate {
    pub fn publish(&mut self) -> Result<(), String> {
        let public = self.home.join("client/public");
        fs::create_dir_all(public.parent().expect("public has a parent"))
            .map_err(|e| e.to_string())?;
        crate::cli::publish_client(&self.stage.join("public"), &public)
            .map_err(|e| format!("could not publish client {}: {e}", public.display()))?;
        self.published = true;
        Ok(())
    }

    /// Called only after the replacement is ready. An unstamped successful install is safe:
    /// the next reload will rebuild it rather than assume that an unknown bundle is current.
    pub fn stamp(&self) -> Result<(), String> {
        let next = self
            .home
            .join(format!("{CLIENT_INSTALLED}.{}", std::process::id()));
        let bytes = serde_json::to_vec(&self.stamp).map_err(|e| e.to_string())?;
        fs::write(&next, bytes)
            .and_then(|()| fs::rename(&next, self.home.join(CLIENT_INSTALLED)))
            .map_err(|e| format!("{}: {e}", next.display()))
    }

    pub fn commit(&mut self) {
        self.committed = true;
    }
}

impl Drop for ClientUpdate {
    fn drop(&mut self) {
        if self.published && !self.committed {
            let public = self.home.join("client/public");
            let previous = self.stage.join("public");
            let result = if previous.exists() {
                crate::cli::publish_client(&previous, &public)
            } else {
                fs::rename(&public, &previous)
            };
            if let Err(why) = result {
                eprintln!("· Symphony reload: could not restore previous client: {why}");
                return; // Retain the old bundle for recovery.
            }
            let stamp = self.home.join(CLIENT_INSTALLED);
            let restored = match &self.previous_stamp {
                Some(bytes) => fs::write(&stamp, bytes),
                None if stamp.exists() => fs::remove_file(&stamp),
                None => Ok(()),
            };
            if let Err(why) = restored {
                eprintln!("· Symphony reload: could not restore previous client stamp: {why}");
            }
        }
        let _ = fs::remove_dir_all(&self.stage);
    }
}

/// Serialize builds/installations separately from the startup lock (a server keeps serving while
/// cargo holds its shared build-folder lock). All callers use main's wrapper and main's sources.
pub fn build(
    root: &Path,
    home: &Path,
    stopping: impl Fn() -> bool,
) -> Result<Option<ClientUpdate>, String> {
    main_only(root)?;
    let lock = home.join("reload-build.lock");
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&lock)
        .map_err(|e| format!("{}: {e}", lock.display()))?;
    let _held = lock_until(file, &stopping).map_err(|e| format!("{}: {e}", lock.display()))?;
    main_only(root)?;
    if stopping() {
        return Err("reload cancelled by shutdown".into());
    }
    let source = client_fingerprint(root)?;
    let client = if builds_client(root) && installed_client_source(home).as_deref() != Some(&source)
    {
        let stage = home.join(format!(".reload-client.{}", std::process::id()));
        // Only this reload worker owns its staging directory, including after a failed attempt.
        fs::create_dir(&stage).map_err(|e| format!("{}: {e}", stage.display()))?;
        let mut client = ClientUpdate {
            stage,
            home: home.into(),
            stamp: ClientInstalled {
                source,
                distribution: String::new(),
            },
            previous_stamp: fs::read(home.join(CLIENT_INSTALLED)).ok(),
            published: false,
            committed: false,
        };
        // Existing tabs can request an older module after the new index has been published.
        copy_installed(&home.join("client/public"), &client.stage.join("public"))?;
        run_build(
            client_build(&client.stage),
            root,
            "Symphony client",
            &stopping,
        )?;
        client.stamp.distribution = distribution(&client.stage.join("public"))?;
        Some(client)
    } else {
        None
    };
    run_build(server_build(root, home), root, "symphony-server", stopping)?;
    Ok(client)
}

/// Whether a reload of `root` builds the client and stamps its install ([`build`]): the source
/// workspace holds the client's package. A consumer's immutable dependency already embeds its
/// matching release: its lockfile participates in [`fingerprint`], but it owns no client sources
/// or client build recipe.
pub fn builds_client(root: &Path) -> bool {
    workspace(root)
        .join(CLIENT_PACKAGE)
        .join("package.json")
        .is_file()
}

/// The client's release bundle, written under `stage` by main's recipe.
fn client_build(stage: &Path) -> Command {
    let mut command = Command::new("just");
    command.arg("symphony-ui-dist").arg(stage);
    command
}

/// The server binary, installed under `home` by the command main's `[project] cargo` names, else by
/// the Symphony's own workspace's `tools/cargo.sh`, else by plain `cargo`.
fn server_build(root: &Path, home: &Path) -> Command {
    server_build_by(root, home, &crate::project::Project::of(root).cargo)
}

/// [`server_build`] by `cargo`, the words of the command that runs Cargo (empty: the default). A
/// program named with a folder is the checkout's own; a bare name is found on `PATH`.
fn server_build_by(root: &Path, home: &Path, cargo: &[String]) -> Command {
    let standalone = root.join("apps/symphony-server/Cargo.toml").is_file();
    let (program, words) = match cargo {
        [program, words @ ..] => (program.as_str(), words),
        [] if standalone => ("tools/cargo.sh", &[][..]),
        [] => ("cargo", &[][..]),
    };
    let mut command = Command::new(if Path::new(program).components().count() > 1 {
        root.join(program)
    } else {
        PathBuf::from(program)
    });
    command
        .args(words)
        .args([
            "install",
            "--quiet",
            "--locked",
            "--force",
            "--path",
            if root.join("apps/symphony-server/Cargo.toml").is_file() {
                "apps/symphony-server"
            } else if root.join("apps/symphony-host/Cargo.toml").is_file() {
                "apps/symphony-host"
            } else {
                "symphony/apps/symphony-server"
            },
            "--bin",
            "symphony-server",
            "--root",
        ])
        .arg(home);
    command
}

/// Run one build from `root` in a process group of its own, its diagnostics the error when it fails,
/// without its starter's session ([`crate::children`]). It starts without a fork and inherits only
/// its streams (symphony_board::sys::Command): macOS's accept marks a connection close-on-exec in a
/// second call, and a build started between the two would hold that client's connection open for
/// its whole run.
fn run_build(
    mut command: Command,
    root: &Path,
    product: &str,
    stopping: impl Fn() -> bool,
) -> Result<(), String> {
    // Read to its end once the build has ended: a child another thread spawns meanwhile must not
    // hold its writer, so it is made close-on-exec (symphony_board::sys::pipe) and only the build gets it.
    let (mut stderr, writer) =
        symphony_board::sys::pipe().map_err(|e| format!("could not build {product}: {e}"))?;
    let child = crate::children::sessionless(&mut command)
        .current_dir(root)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(writer)
        .process_group(0)
        .spawn()
        .map_err(|e| format!("could not build {product}: {e}"))?;
    let mut process = BuildProcess {
        child,
        reaped: false,
    };
    eprintln!(
        "· Symphony reload: {product} build pid {} started",
        process.child.id()
    );
    // Drain concurrently: compiler diagnostics can exceed a pipe's capacity while we wait.
    let reader = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        stderr.read_to_end(&mut bytes).map(|_| bytes)
    });
    let result = loop {
        if stopping() {
            process.cancel();
            break Err("reload cancelled by shutdown".to_string());
        }
        match process.child.try_wait() {
            Ok(Some(status)) => {
                process.reaped = true;
                break Ok(status);
            }
            #[expect(
                clippy::disallowed_methods,
                reason = "no-timed-waits baseline: looks again for its child's end, where a wait on the child is the event"
            )]
            Ok(None) => std::thread::sleep(POLL),
            Err(problem) => {
                process.cancel();
                break Err(format!("could not wait for Symphony build: {problem}"));
            }
        }
    };
    let stderr = reader
        .join()
        .map_err(|_| "build diagnostic reader panicked")?
        .map_err(|e| format!("could not read build diagnostics: {e}"))?;
    let status = result?;
    if !status.success() {
        return Err(format!(
            "{product} build {}: {}",
            status,
            String::from_utf8_lossy(&stderr)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        ));
    }
    if stopping() {
        return Err("reload cancelled by shutdown".into());
    }
    Ok(())
}

#[cfg(test)]
#[path = "reload/build_tests.rs"]
mod build_tests;
