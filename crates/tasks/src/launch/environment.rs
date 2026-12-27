//! The variables a launched agent is started with. hc gives a terminal's program the environment of
//! hc's core: the login session's, or that of the shell the core was started from
//! (`hc server start`, `hc server restart --fresh`), every token it exports included. So a launch
//! and a restore start the agent behind one step ([`KEEP_NAMED`]) that drops every variable no
//! list here names, then becomes the agent: [`EVERY`] agent's, the board's own ([`BOARD`] and
//! [`symphony_env::ALL`]), the agent's ([`own`]) and the project's, `[agents.launch] env` in the
//! main checkout's committed `symphony.toml` ([`added`]). A name ending in `*` is every name it begins.
//!
//! The step is given names alone: a value on a command line is one any process listing shows.

use super::{Agent, LaunchError};
use crate::on_review::MANIFEST;
use crate::sweep::git::succeeds;
use std::path::Path;
use toml::Value;

/// `sh` and its script, the names kept (spaces between) and then the agent's command line after
/// it. `awk` prints each name that is not kept, never a value, and `env -u` starts the program
/// without them; where `awk` cannot run, nothing starts. Each step becomes the next (`exec`), so
/// the agent keeps the pid and the terminal's foreground. [`past`] reads past it.
pub const KEEP_NAMED: [&str; 3] = [
    "sh",
    "-c",
    r#"set -f; IFS='
'; drop=$(awk 'BEGIN { count = split(ARGV[1], kept, " "); for (name in ENVIRON) { keep = 0; for (i = 1; i <= count; i++) { start = kept[i]; if (sub(/\*$/, "", start) ? index(name, start) == 1 : name == start) keep = 1 }; if (!keep) print name } }' "$0") || exit; for name in $drop; do set -- -u "$name" "$@"; done; exec env "$@""#,
];

/// What any agent needs of a login session: where its programs, folders and temporary files are,
/// its language and terminal, the SSH agent and the desktop it reaches, and how the network is
/// reached (a proxy, a certificate authority).
const EVERY: &[&str] = &[
    "PATH",
    "HOME",
    "USER",
    "LOGNAME",
    "SHELL",
    "PWD",
    "OLDPWD",
    "SHLVL",
    "_",
    "TMPDIR",
    "XDG_*",
    "LANG",
    "LANGUAGE",
    "LC_*",
    "TZ",
    "__CF_USER_TEXT_ENCODING",
    "TERM",
    "TERM_PROGRAM",
    "TERM_PROGRAM_VERSION",
    "TERMINFO",
    "COLORTERM",
    "PAGER",
    "GIT_PAGER",
    "GH_PAGER",
    "SSH_AUTH_SOCK",
    "DISPLAY",
    "WAYLAND_DISPLAY",
    "XAUTHORITY",
    "DBUS_SESSION_BUS_ADDRESS",
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "ALL_PROXY",
    "NO_PROXY",
    "http_proxy",
    "https_proxy",
    "all_proxy",
    "no_proxy",
    "SSL_CERT_FILE",
    "SSL_CERT_DIR",
    "NODE_EXTRA_CA_CERTS",
];

/// The board's, and those of the terminal it starts the agent in (`OSC7577_TOKEN`: how hc knows
/// the resume command it is told is this terminal's). The Symphony's others are
/// [`symphony_env::ALL`], by name and not by `SYMPHONY_*`, which a hosted board's URL, password
/// included, may begin with.
const BOARD: &[&str] = &[
    "TASKS_*",
    "HC_*",
    "OSC7577_TOKEN",
    "HERDR_APP_BIN",
    "SYMPHONY_MACHINE_DIR",
];

/// The agent's own, its key among them where it reads one from the environment. Pi's are Claude
/// Code's too, which its bridge runs; another provider's key is the project's to name.
const fn own(agent: Agent) -> &'static [&'static str] {
    match agent {
        Agent::Codex => &["CODEX_*", "OPENAI_*"],
        Agent::Claude => &["CLAUDE_*", "ANTHROPIC_*"],
        Agent::Pi => &["PI_*", "CLAUDE_*", "ANTHROPIC_*"],
    }
}

/// The step before `agent`'s command line in a project that adds `added`.
pub(super) fn step(agent: Agent, added: &[String]) -> impl Iterator<Item = String> {
    let kept: Vec<&str> = (EVERY.iter().chain(BOARD).chain(own(agent)).copied())
        .chain(symphony_env::ALL.iter().map(|var| var.name))
        .chain(added.iter().map(String::as_str))
        .collect();
    KEEP_NAMED
        .into_iter()
        .map(String::from)
        .chain([kept.join(" ")])
}

/// `argv` past the step and the names it keeps, where it begins with them.
pub fn past(argv: &[String]) -> &[String] {
    match argv.split_at_checked(KEEP_NAMED.len()) {
        Some((step, [_, run @ ..])) if step == KEEP_NAMED => run,
        _ => argv,
    }
}

/// The variables the project whose main checkout is `root` adds, as its head has them committed: an
/// edit nobody committed, which nobody reviewed, adds none. None with no file there.
pub(super) fn added(root: &Path) -> Result<Vec<String>, LaunchError> {
    let at = format!("HEAD:{MANIFEST}");
    if !succeeds(root, &["cat-file", "-e", &at]) {
        return Ok(Vec::new());
    }
    let refused = |why: String| LaunchError(format!("{at}: {why}"));
    let text = super::git(root, &["show", &at])?;
    let file: toml::Table = toml::from_str(&text).map_err(|error| refused(error.to_string()))?;
    let written = (file.get("agents"))
        .and_then(|agents| agents.get("launch"))
        .and_then(|launch| launch.get("env"));
    names(written).map_err(refused)
}

/// `written`, the project file's `[agents.launch] env`, as the board and the Symphony's load of the
/// file both take it: the names it lists, none where it is left out.
///
/// # Errors
///
/// For a value that is no list, and an entry that is no variable's name, or a `*` with no name
/// before it, which would keep them all. The entry is told by its place, never repeated: it may be
/// a value written there by mistake.
pub fn names(written: Option<&Value>) -> Result<Vec<String>, String> {
    let Some(written) = written else {
        return Ok(Vec::new());
    };
    let Value::Array(entries) = written else {
        return Err(format!(
            "[agents.launch] env is a {}; it is a list of variables' names",
            written.type_str()
        ));
    };
    (entries.iter().enumerate())
        .map(|(at, entry)| {
            (entry.as_str().filter(|name| is_name(name)))
                .map(String::from)
                .ok_or_else(|| {
                    format!(
                        "[agents.launch] env entry {} is no variable's name: letters, digits and \
                         _, then * for every name it begins, and never a value",
                        at + 1
                    )
                })
        })
        .collect()
}

fn is_name(entry: &str) -> bool {
    let name = entry.strip_suffix('*').unwrap_or(entry);
    name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}
