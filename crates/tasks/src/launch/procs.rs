//! What runs under a pane, and whether any of it is work the pane must not lose: the command lines
//! under a process, from `ps`, and the patterns that read them (regular expressions matched by hand as
//! Python's `re` reads them: `\s` is what `str.isspace` calls space, `\w` a letter, digit or
//! underscore).

use super::{Agent, LaunchError, Processes};
use crate::cli::{Env, probes};
use crate::sys::Command;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// How long `ps` may take.
pub const PS_PATIENCE: Duration = Duration::from_secs(30);

/// The command lines of everything running under `pid`, from `ps`. A table `ps` could not give is
/// `LaunchError`: a pane is never called idle on no information.
pub fn descendants(pid: i64) -> Result<Vec<String>, LaunchError> {
    descendants_by(crate::sys::command("ps"), pid, PS_PATIENCE)
}

/// The process table a command in `env` reads: [`descendants`], or on a scratch board (a
/// `TASKS_DATABASE` other than the live one, as every test's is) with `TASKS_PS_TABLE` set,
/// [`listed`] from the file it names, so the command line's tests never read this machine's. On
/// the live board the variable is never read: a stale or leaked one cannot stand in for `ps` there.
pub fn table(env: &Env) -> Box<Processes> {
    match table_file(env) {
        None => Box::new(descendants),
        Some(file) => Box::new(move |pid| listed(&file, pid)),
    }
}

/// The file [`table`] reads in place of `ps`: `TASKS_PS_TABLE`'s, on a scratch board only.
pub fn table_file(env: &Env) -> Option<PathBuf> {
    let scratch = env
        .var("TASKS_DATABASE")
        .is_some_and(|db| db != crate::DATABASE);
    env.var("TASKS_PS_TABLE")
        .filter(|_| scratch)
        .map(PathBuf::from)
}

/// The command lines under `pid` in `file`, which holds a table as `ps -axo pid=,ppid=,command=`
/// prints it. A file that cannot be read, or that lists no process `pid`, is `LaunchError`, as
/// `ps` failing is: a table that does not describe the pane's shell says nothing of what runs there.
pub fn listed(file: &Path, pid: i64) -> Result<Vec<String>, LaunchError> {
    let table = std::fs::read(file)
        .map_err(|why| LaunchError(format!("ps table {}: {why}", file.display())))?;
    under_listed(&String::from_utf8_lossy(&table), pid).ok_or_else(|| {
        LaunchError(format!(
            "ps table {} lists no process {pid}",
            file.display()
        ))
    })
}

/// [`descendants`], the table read from `ps` (a test's stand-in for it, given the time a loaded
/// machine needs in place of [`PS_PATIENCE`]) within `patience`: `-axo pid=,ppid=,command=` is
/// added to it. A table that lists no process `pid` is `LaunchError`, as one `ps` could not give.
pub fn descendants_by(
    mut ps: Command,
    pid: i64,
    patience: Duration,
) -> Result<Vec<String>, LaunchError> {
    ps.args(["-axo", "pid=,ppid=,command="]);
    let done =
        probes::within(&mut ps, patience).map_err(|why| LaunchError(format!("ps: {why}")))?;
    let table = String::from_utf8_lossy(&done.stdout);
    if !done.status.success() || table.trim().is_empty() {
        return Err(LaunchError("ps printed nothing".into()));
    }
    under_listed(&table, pid).ok_or_else(|| LaunchError(format!("ps lists no process {pid}")))
}

/// [`under`], or none when no line of `table` is process `pid`'s own.
fn under_listed(table: &str, pid: i64) -> Option<Vec<String>> {
    table
        .lines()
        .any(|line| columns(line).is_some_and(|(at, _, _)| at == pid))
        .then(|| under(table, pid))
}

/// The command lines under `pid` in `table` (`ps`'s `pid ppid command` lines), each child before
/// what runs under it, the last child's line of descent first, as a stack walks them. Each process
/// is walked once, so a table whose parents loop still ends.
pub fn under(table: &str, pid: i64) -> Vec<String> {
    let mut children: HashMap<i64, Vec<(i64, String)>> = HashMap::new();
    for line in table.lines() {
        let Some((child, parent, command)) = columns(line) else {
            continue;
        };
        children
            .entry(parent)
            .or_default()
            .push((child, command.to_string()));
    }
    let (mut found, mut todo, mut seen) = (Vec::new(), vec![pid], HashSet::from([pid]));
    while let Some(at) = todo.pop() {
        for (child, command) in children.get(&at).into_iter().flatten() {
            if seen.insert(*child) {
                found.push(command.clone());
                todo.push(*child);
            }
        }
    }
    found
}

/// A `ps` line's pid, ppid and command, as `line.split(None, 2)` reads it.
fn columns(line: &str) -> Option<(i64, i64, &str)> {
    let rest = line.trim_start_matches(space);
    let (pid, rest) = rest.split_once(space)?;
    let rest = rest.trim_start_matches(space);
    let (ppid, rest) = rest.split_once(space)?;
    let command = rest.trim_start_matches(space);
    if command.is_empty() {
        return None;
    }
    Some((number(pid)?, number(ppid)?, command))
}

fn number(digits: &str) -> Option<i64> {
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

/// Why a pane running these commands must stay, or None when nothing in them is work: the first
/// command a protected pattern matches, else the first that is a shell (a shell started a command:
/// that command is work) or is not the agent or one of its helper servers.
pub fn busy_reason(commands: &[String]) -> Option<String> {
    protected(commands).or_else(|| {
        commands
            .iter()
            .find(|c| shell(c) || !harmless(c))
            .map(|c| format!("runs {}", head(c)))
    })
}

/// [`busy_reason`] for the processes under an agent the idle sweep looks at: a helper Claude Code
/// keeps (caffeinate) and a board command or monitor are not work either.
pub fn reap_busy_reason(commands: &[String]) -> Option<String> {
    reap_busy_but(commands, |_| false)
}

/// [`reap_busy_reason`] for an agent whose session holds no open work: what its own tooling left
/// running ([`tooling`]) is not work either. Anything else still is: a build or a test, any
/// command it ran, and first of all what a pane must never lose.
pub fn finished_busy_reason(commands: &[String]) -> Option<String> {
    reap_busy_but(commands, tooling)
}

/// [`reap_busy_reason`], `also` not work besides.
fn reap_busy_but(commands: &[String], also: Matcher) -> Option<String> {
    protected(commands).or_else(|| {
        commands
            .iter()
            .filter(|c| {
                codex_exec(&c.to_ascii_lowercase()) || (!helper(c) && !board(c) && !also(c))
            })
            .find(|c| shell(c) || !harmless(c))
            .map(|c| format!("runs {}", head(c)))
    })
}

/// What an agent's own tooling leaves running under it, each command by its own line: a language
/// server ([`language_server`]), or a board command (a `tasks wait`, a monitor) in a form
/// [`board`] does not read ([`board_elsewhere`]). A build or a test is neither: no build or test
/// program carries a language server's name, and what a shell runs is a line of its own, judged
/// apart from the shell's.
pub fn tooling(command: &str) -> bool {
    language_server(command) || board_elsewhere(command)
}

/// The language servers Claude Code's plugins start, by their program's name, and the servers two
/// of them start under them (rust-analyzer's proc-macro server, TypeScript's `tsserver` and its
/// typings installer).
const LANGUAGE_SERVERS: [&str; 9] = [
    "clangd",
    "gopls",
    "jdtls",
    "intelephense",
    "csharp-ls",
    "rust-analyzer",
    "rust-analyzer-proc-macro-srv",
    "tsserver.js",
    "typingsInstaller.js",
];

/// How the names of the other language servers end: `typescript-language-server`,
/// `lua-language-server`, `pyright-langserver`, `sourcekit-lsp`, `kotlin-lsp`, `ruby-lsp`.
const LANGUAGE_SERVER_ENDINGS: [&str; 3] = ["-language-server", "-langserver", "-lsp"];

/// The interpreters a language server's script runs under: its line names the interpreter first,
/// then the script.
const INTERPRETERS: [&str; 7] = ["node", "bun", "deno", "python", "python3", "ruby", "dotnet"];

/// An interpreter's options after which what follows is code to run, not a script.
const CODE_OPTIONS: [&str; 6] = ["-c", "-e", "--eval", "-p", "--print", "-m"];

/// Node's options that take a value, as the pinned Node's `node --help` marks them (`=...`), each
/// alias on its line: written `--require=VALUE` an option is one word, written apart its value is
/// the next word, never the script. The code options among them are [`CODE_OPTIONS`]; one marked
/// `[=...]` (`--inspect`, `--inspect-brk`, `--inspect-wait`, `--force-fips`) takes a value only
/// after `=`. The help lists `--experimental-default-config-file` on `--config-file=...`'s line,
/// but it takes none (it reads `node.config.json` where node starts), so it is not here. A V8
/// option `--help` does not list takes its value after `=`.
const NODE_VALUE_OPTIONS: [&str; 85] = [
    "--allow-fs-read",
    "--allow-fs-write",
    "--bench-isolation",
    "--bench-name-pattern",
    "--bench-reporter",
    "--bench-reporter-destination",
    "--bench-samples",
    "--bench-warmup",
    "--build-sea",
    "--build-snapshot-config",
    "-C",
    "--conditions",
    "--experimental-config-file",
    "--config-file",
    "--cpu-prof-dir",
    "--cpu-prof-interval",
    "--cpu-prof-name",
    "--diagnostic-dir",
    "--disable-proto",
    "--disable-warning",
    "--dns-result-order",
    "--env-file",
    "--env-file-if-exists",
    "--loader",
    "--experimental-loader",
    "--experimental-package-map",
    "--experimental-sea-config",
    "--experimental-test-tag-filter",
    "--heap-prof-dir",
    "--heap-prof-interval",
    "--heap-prof-name",
    "--heapsnapshot-near-heap-limit",
    "--heapsnapshot-signal",
    "--icu-data-dir",
    "--import",
    "--input-type",
    "--debug-port",
    "--inspect-port",
    "--inspect-publish-uid",
    "--localstorage-file",
    "--max-http-header-size",
    "--max-old-space-size-percentage",
    "--network-family-autoselection-attempt-timeout",
    "--openssl-config",
    "--process-timeout",
    "--redirect-warnings",
    "--report-directory",
    "--report-dir",
    "--report-filename",
    "--report-signal",
    "-r",
    "--require",
    "--run",
    "--secure-heap",
    "--secure-heap-min",
    "--snapshot-blob",
    "--test-concurrency",
    "--test-coverage-branches",
    "--test-coverage-exclude",
    "--test-coverage-functions",
    "--test-coverage-include",
    "--test-coverage-lines",
    "--test-global-setup",
    "--experimental-test-isolation",
    "--test-isolation",
    "--test-name-pattern",
    "--test-random-seed",
    "--test-reporter",
    "--test-reporter-destination",
    "--test-rerun-failures",
    "--test-shard",
    "--test-skip-pattern",
    "--test-timeout",
    "--title",
    "--tls-cipher-list",
    "--tls-keylog",
    "--trace-event-categories",
    "--trace-event-file-pattern",
    "--trace-require-module",
    "--unhandled-rejections",
    "--use-largepages",
    "--v8-pool-size",
    "--vfs-load",
    "--watch-kill-signal",
    "--watch-path",
];

/// The script an interpreter's line runs, `words` its words in order, the first its program: the
/// place and the word of the first argument past the interpreter's own options, as the interpreter
/// reads them. An option is a word starting `-` (`--title=x/pi` one word); one of node's that takes
/// its value apart ([`NODE_VALUE_OPTIONS`], on a `node` line alone) takes the next word with it;
/// after `--` the next word is the script whatever it is; and `-` (stdin) and an empty word (an
/// empty argv word, which `ps` shows as a doubled space) are the script as any other is. None
/// where a code option comes first ([`CODE_OPTIONS`]) or the line ends before a script. The one
/// walk [`pi_script`] and [`language_server`] read an interpreter's line by.
fn script<'a>(words: impl IntoIterator<Item = &'a str>) -> Option<(usize, &'a str)> {
    let mut words = words.into_iter().enumerate();
    let (_, program) = words.next()?;
    let values: &[&str] = if runs(program, "node") {
        &NODE_VALUE_OPTIONS
    } else {
        &[]
    };
    while let Some((at, word)) = words.next() {
        match word {
            code if CODE_OPTIONS.contains(&code) => return None,
            "--" => return words.next(),
            value if values.contains(&value) => {
                words.next()?;
            }
            option if option.starts_with('-') && option != "-" => {}
            script => return Some((at, script)),
        }
    }
    None
}

/// Whether `command` runs a language server ([`LANGUAGE_SERVERS`], [`LANGUAGE_SERVER_ENDINGS`]): its
/// program, or the script an interpreter of [`INTERPRETERS`] runs ([`script`]), has one's name,
/// wherever it is.
pub fn language_server(command: &str) -> bool {
    let named = |path: &str| {
        let name = path.rsplit('/').next().unwrap_or(path);
        LANGUAGE_SERVERS.contains(&name)
            || (LANGUAGE_SERVER_ENDINGS.iter())
                .any(|end| name.len() > end.len() && name.ends_with(end))
    };
    let program = command.split(space).next().unwrap_or("");
    named(program)
        || (first_word_is(program, &INTERPRETERS)
            && script(command.split(space)).is_some_and(|(_, script)| named(script)))
}

/// A board command in the forms [`board`] does not read: `just tasks` quoted, as the shell an agent
/// runs a command in names it (Claude Code's `eval 'just tasks wait …'`), and the board's binary run
/// by its path wherever it is installed (a build `rs-bin.sh` keeps, a release in the machine
/// folder, one on PATH), that path the line's program ([`program_path`]), never one of its
/// arguments.
pub fn board_elsewhere(command: &str) -> bool {
    let quoted = starts(command, "just").any(|at| {
        before(command, at).is_some_and(|c| c == '\'' || c == '"') && just_tasks_at(command, at)
    });
    let installed = program_path(command).is_some_and(|program| program.ends_with("/tasks"));
    quoted || installed
}

/// The path a process line names its program by, when it names it by one: its first word, from a
/// `/` or a `.`. `ps` joins the arguments with spaces, so a path with a space in it reads as two
/// words: macOS's `Application Support`, where the machine folder is kept by default, is read as
/// one, and any other such path is not the program's, which keeps what it runs work.
fn program_path(command: &str) -> Option<&str> {
    if !command.starts_with(['/', '.']) {
        return None;
    }
    let mut end = 0;
    loop {
        end += command[end..].find(space).unwrap_or(command.len() - end);
        if command[..end].ends_with("/Application") && command[end..].starts_with(" Support/") {
            end += " Support".len();
            continue;
        }
        return Some(&command[..end]);
    }
}

/// Whether `just` at `at` in `command` begins `just tasks` or `just tasks-attach`, ending a word.
fn just_tasks_at(command: &str, at: usize) -> bool {
    let rest = &command[at + 4..];
    let tasks = rest.trim_start_matches(space);
    if tasks.len() == rest.len() || !tasks.starts_with("tasks") {
        return false;
    }
    let end = command.len() - tasks.len() + 5;
    ends(command, end) || (command[end..].starts_with("-attach") && ends(command, end + 7))
}

/// Whether a command line is of a kind.
type Matcher = fn(&str) -> bool;

/// What a pane must never lose: the first matching command names why.
const PROTECTED: [(&str, Matcher); 4] = [
    ("a verify", verify),
    ("a test run", test_run),
    ("a land", land),
    ("the Symphony", symphony_app),
];

fn protected(commands: &[String]) -> Option<String> {
    commands.iter().find_map(|command| {
        PROTECTED
            .iter()
            .find(|(_, matches)| matches(command))
            .map(|(why, _)| format!("runs {why} ({})", head(command)))
    })
}

/// The first 60 characters, which a reason quotes.
fn head(command: &str) -> String {
    command.chars().take(60).collect()
}

/// `(?:^|[\s/])verify(?:-full)?(?:\s|$)`
pub fn verify(command: &str) -> bool {
    word_with(command, "verify", "-full")
}

/// `run_sim_tests|run_tool_suites|test[-_](?:sim|render|tools)|tests/run_|\bgodot\b`
pub fn test_run(command: &str) -> bool {
    const NAMES: [&str; 9] = [
        "run_sim_tests",
        "run_tool_suites",
        "test-sim",
        "test_sim",
        "test-render",
        "test_render",
        "test-tools",
        "test_tools",
        "tests/run_",
    ];
    NAMES.iter().any(|name| command.contains(name))
        || starts(command, "godot").any(|at| {
            before(command, at).is_none_or(|c| !word(c))
                && after(command, at + 5).is_none_or(|c| !word(c))
        })
}

/// `(?:^|[\s/])land(?:\.py)?(?:\s|$)`
pub fn land(command: &str) -> bool {
    word_with(command, "land", ".py")
}

/// The Symphony recipe or the native server command.
pub fn symphony_app(command: &str) -> bool {
    starts(command, "just symphony").any(|at| ends(command, at + "just symphony".len()))
        || first_word_is(command, &["symphony-server"])
}

/// The REPL helper server Codex is configured to keep running (`mcp_servers.node_repl` in
/// `~/.codex/config.toml`), by that exact path: no other `node_repl` is a helper, and a `node` only
/// as [`CODEX_CUA_NODE`] running [`CODEX_CUA_REPL`].
pub const CODEX_REPL: &str = "/Applications/ChatGPT.app/Contents/Resources/cua_node/bin/node_repl";

/// The node the ChatGPT app bundles beside [`CODEX_REPL`]. It is a helper only running
/// [`CODEX_CUA_REPL`]: no other script under it, and no other `node`, is.
pub const CODEX_CUA_NODE: &str = "/Applications/ChatGPT.app/Contents/Resources/cua_node/bin/node";

/// The ChatGPT app's computer-use REPL, by that exact module path: Codex keeps it running under
/// [`CODEX_CUA_NODE`] in every session, and it starts its own [`CODEX_REPL`].
pub const CODEX_CUA_REPL: &str = "/Applications/ChatGPT.app/Contents/Resources/cua_node/lib/node_modules/@oai/cua-repl/bin/cua-repl.mjs";

/// The helper Codex runs under each session from its standalone release (0.167.0 on: twelve idle
/// Codex agents were found kept for it), by the release's layout:
/// `HOME/.codex/packages/standalone/releases/VERSION/bin/codex-code-mode-host`
/// ([`codex_release_helper`]). The name alone, or anywhere else on a path, is no helper.
pub const CODEX_CODE_MODE_HOST: &str = "codex-code-mode-host";

/// The folder of Codex's standalone releases, one folder per version, under a home folder.
const CODEX_RELEASES: &str = "/.codex/packages/standalone/releases/";

/// Whether `program` is [`CODEX_CODE_MODE_HOST`] in the `bin` folder of one version folder of
/// Codex's standalone releases ([`CODEX_RELEASES`]) under an absolute home folder: any version, so
/// an upgrade still matches, but one folder of it, and no `.`, `..` or empty part on the path.
fn codex_release_helper(program: &str) -> bool {
    let Some(release) = program
        .strip_suffix(CODEX_CODE_MODE_HOST)
        .and_then(|folder| folder.strip_suffix("/bin/"))
    else {
        return false;
    };
    let Some((home, version)) = release.rsplit_once(CODEX_RELEASES) else {
        return false;
    };
    let plain = |part: &str| !part.is_empty() && part != "." && part != "..";
    home.strip_prefix('/')
        .is_some_and(|home| home.split('/').all(plain))
        && !version.contains('/')
        && plain(version)
}

/// Codex's helpers, each by its exact path and with whatever arguments follow: [`CODEX_REPL`],
/// [`CODEX_CUA_NODE`] running [`CODEX_CUA_REPL`] as its first argument, and
/// [`CODEX_CODE_MODE_HOST`] of a standalone release.
fn codex_helper(command: &str) -> bool {
    let mut words = command.split(space);
    match words.next() {
        Some(CODEX_REPL) => true,
        Some(CODEX_CUA_NODE) => words.next() == Some(CODEX_CUA_REPL),
        Some(program) => codex_release_helper(program),
        None => false,
    }
}

/// `^(?:\S*/)?(?:claude|codex)(?:\s|$)|(?:^|[\s/@_-])mcp(?:[-_.\s]|$)`, ignoring case, but never a
/// `codex exec` job; or one of Codex's helpers by its exact path ([`CODEX_REPL`], and
/// [`CODEX_CUA_NODE`] running [`CODEX_CUA_REPL`]) or release layout ([`CODEX_CODE_MODE_HOST`]);
/// or Pi itself ([`pi`]), judged on the line as written, as every reader of Pi's line judges it:
/// node's options differ by case (`-C` takes a value, `-c` runs no script). The agent and its
/// helper servers.
pub fn harmless(command: &str) -> bool {
    let lower = command.to_ascii_lowercase();
    // Codex exec jobs are work even when their parent agent is idle.
    if codex_exec(&lower) {
        return false;
    }
    codex_helper(command)
        || pi(command)
        || first_word_is(&lower, &[Agent::Claude.name(), Agent::Codex.name()])
        || starts(&lower, "mcp").any(|at| {
            before(&lower, at).is_none_or(|c| space(c) || "/@_-".contains(c))
                && after(&lower, at + 3).is_none_or(|c| space(c) || "-_.".contains(c))
        })
}

/// Pi, the agent: its program `pi`, or the Node that runs its script, as the script's
/// `#!/usr/bin/env node` starts it, read past node's own options as node reads them: a command
/// [`pi_script`] reads as Pi's, its words split at each space (`ps` joins argv with one, so an
/// empty argv word is an empty word here). What Pi's tools run under it is not Pi, and stays work.
pub fn pi(command: &str) -> bool {
    pi_script(command.split(space)).is_some()
}

/// The one reading of Pi's command line, `words` its words in order: where the words Pi reads
/// start, `0` for Pi run itself (its first word `pi`, wherever it is installed), else the place of
/// its script (`pi`) where the Node that runs it (the first word, `node`) finds its script past its
/// own options ([`script`]); none for a line that is not Pi's, an empty first word or one whose
/// script is not `pi` (an option's value, `-`, an empty word) among them: what [`pi`] reads, and
/// where `hc::conversation` reads a Pi line from.
pub(crate) fn pi_script<'a>(words: impl IntoIterator<Item = &'a str>) -> Option<usize> {
    let mut words = words.into_iter().peekable();
    let first = *words.peek()?;
    if runs(first, Agent::Pi.name()) {
        return Some(0);
    }
    if !runs(first, "node") {
        return None;
    }
    let (at, script) = script(words)?;
    runs(script, Agent::Pi.name()).then_some(at)
}

/// Whether `word`, one word of a command line, runs the program `name` wherever it is installed:
/// `name` itself, or a path ending `/name`.
fn runs(word: &str, name: &str) -> bool {
    word == name
        || word
            .strip_suffix(name)
            .is_some_and(|path| path.ends_with('/'))
}

/// `^(?:\S*/)?(?:zsh|bash|sh|dash|fish)(?:\s|$)`
pub fn shell(command: &str) -> bool {
    first_word_is(command, &["zsh", "bash", "sh", "dash", "fish"])
}

/// `^(?:\S*/)?caffeinate(?:\s|$)`: Claude Code keeps the machine awake with it.
pub fn helper(command: &str) -> bool {
    first_word_is(command, &["caffeinate"])
}

/// Only the first positional word can name exec/e; option values and resume prompts are not jobs.
fn codex_exec(lower: &str) -> bool {
    if !first_word_is(lower, &[Agent::Codex.name()]) {
        return false;
    }
    // ps flattens argv, which can contain a literal unmatched quote. In that case still read the
    // leading command rather than losing a real exec because of a quote later in its prompt.
    let words = probes::split(lower).unwrap_or_else(|_| {
        lower
            .split(space)
            .filter(|word| !word.is_empty())
            .map(str::to_owned)
            .collect()
    });
    let mut args = words.iter().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            // The delimiter ends subcommand parsing; all following words are prompt text.
            "--" => return false,
            // Codex's global options with a separate value (codex --help). -C is lowercased too.
            "-c"
            | "--config"
            | "-p"
            | "--profile"
            | "-m"
            | "--model"
            | "--cd"
            | "-s"
            | "--sandbox"
            | "-a"
            | "--ask-for-approval"
            | "-i"
            | "--image"
            | "--enable"
            | "--disable"
            | "--remote"
            | "--remote-auth-token-env"
            | "--local-provider"
            | "--add-dir" => {
                let _ = args.next();
            }
            // Flags and options with attached values (--profile=e, -pe) consume no next word.
            option if option.starts_with('-') && option != "-" => {}
            command => return matches!(command, "exec" | "e"),
        }
    }
    false
}

/// A board command or monitor, or the binary they run: a build of it named by its hash, wherever a
/// project keeps it, or the link the hook runs.
/// `(?:^|[\s/])just\s+tasks(?:-attach)?(?:\s|$)`
/// `|(?:^|/)(?:tasks-[0-9a-f]{16}|\.target/bin/tasks)(?:\s|$)`
pub fn board(command: &str) -> bool {
    let after_word = |at: usize| before(command, at).is_none_or(|c| space(c) || c == '/');
    let after_slash = |at: usize| before(command, at).is_none_or(|c| c == '/');
    let just_tasks = starts(command, "just").any(|at| after_word(at) && just_tasks_at(command, at));
    let prefix = "tasks-";
    let built = starts(command, prefix).any(|at| {
        let hash = &command.as_bytes()[at + prefix.len()..];
        after_slash(at)
            && hash.len() >= 16
            && hash[..16]
                .iter()
                .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
            && ends(command, at + prefix.len() + 16)
    });
    let linked =
        starts(command, ".target/bin/tasks").any(|at| after_slash(at) && ends(command, at + 17));
    just_tasks || built || linked
}

/// The `-n HANDLE` (or `--name HANDLE`) a command line names first:
/// `(?:^|\s)(?:-n|--name)\s+(\S+)`.
pub fn named(command: &str) -> Option<&str> {
    command.char_indices().find_map(|(at, _)| {
        if !before(command, at).is_none_or(space) {
            return None;
        }
        let rest = &command[at..];
        let flag = ["-n", "--name"].iter().find_map(|flag| {
            let value = rest.strip_prefix(flag)?;
            let trimmed = value.trim_start_matches(space);
            (trimmed.len() < value.len()).then_some(trimmed)
        })?;
        let name = flag.split(space).next().unwrap_or("");
        (!name.is_empty()).then_some(name)
    })
}

/// `\s` as Python's `re` reads it in a str pattern.
pub fn space(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

/// `\w` as Python's `re` reads it in a str pattern.
fn word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// `^(?:\S*/)?NAME(?:\s|$)` for each of `names`: the first word is the name, or a path ending in it.
fn first_word_is(command: &str, names: &[&str]) -> bool {
    let first = command.split(space).next().unwrap_or("");
    names.iter().any(|name| runs(first, name))
}

/// `(?:^|[\s/])NAME(?:SUFFIX)?(?:\s|$)`.
fn word_with(command: &str, name: &str, suffix: &str) -> bool {
    starts(command, name).any(|at| {
        let end = at + name.len();
        before(command, at).is_none_or(|c| space(c) || c == '/')
            && (ends(command, end)
                || (command[end..].starts_with(suffix) && ends(command, end + suffix.len())))
    })
}

/// Each place in `text` where `needle` starts, overlapping or not.
fn starts<'t>(text: &'t str, needle: &'t str) -> impl Iterator<Item = usize> + 't {
    text.char_indices()
        .map(|(at, _)| at)
        .filter(move |&at| text[at..].starts_with(needle))
}

fn before(text: &str, at: usize) -> Option<char> {
    text[..at].chars().next_back()
}

fn after(text: &str, at: usize) -> Option<char> {
    text[at..].chars().next()
}

/// `(?:\s|$)` at `at`.
fn ends(text: &str, at: usize) -> bool {
    after(text, at).is_none_or(space)
}

#[cfg(test)]
mod tests {
    use super::{NODE_VALUE_OPTIONS, harmless, pi, pi_script};

    fn place(line: &str) -> Option<usize> {
        pi_script(line.split(super::space))
    }

    #[test]
    fn pis_line_is_read_once_as_where_the_words_it_reads_start() {
        for (line, expected) in [
            ("pi --session-id s1", Some(0)),
            ("/opt/pi/bin/pi", Some(0)),
            ("node /usr/local/bin/pi --approve", Some(1)),
            ("node pi ", Some(1)),
            (
                "/usr/local/bin/node --no-warnings /x/pi --session-id s1",
                Some(2),
            ),
            ("node --inspect --no-warnings pi", Some(3)),
            // An option that takes its value only after `=` takes none apart.
            ("node --inspect=9229 /x/pi", Some(2)),
            ("node --force-fips /x/pi", Some(2)),
            // Listed on `--config-file=...`'s line, it takes no value.
            ("node --experimental-default-config-file /x/pi", Some(2)),
            // An option written with its value is one word.
            ("node --require=./hook.js /x/pi", Some(2)),
            ("node --conditions=dev -r ./hook.js /x/pi", Some(4)),
            // `--` ends node's options: the next word is the script.
            ("node -- /x/pi --session s", Some(2)),
            ("node --no-warnings -- pi", Some(3)),
            // No Pi: none of these runs its script.
            ("", None),
            (" pi", None),
            ("node", None),
            ("node --no-warnings", None),
            ("node -e pi", None),
            ("node --eval pi", None),
            ("node -p pi", None),
            ("node --print pi", None),
            ("node -c pi", None),
            ("node -/pi", None),
            ("node /x/server.js pi", None),
            ("nodejs /x/pi", None),
            ("/x/pi-claude-bridge", None),
            ("my/pi-agent", None),
            // An option's value is no script, written with it or apart.
            ("node --title=x/pi s.js", None),
            ("node --require=/x/pi s.js", None),
            ("node --require", None),
            ("node -r", None),
            // `-` is node's script read from stdin, and `--` makes the next word the script.
            ("node - pi", None),
            ("node -- -x pi", None),
            ("node --", None),
            // An empty argv word (`ps` shows it as a doubled space) is node's script, as `-` is;
            // an empty first word is no program.
            ("node  pi", None),
            ("node --no-warnings  /x/pi", None),
            (" node pi", None),
        ] {
            assert_eq!(place(line), expected, "{line:?}");
            assert_eq!(pi(line), expected.is_some(), "{line:?}");
            assert_eq!(harmless(line), expected.is_some(), "{line:?}");
        }
    }

    /// Each option node takes a value after, both ways round: its value before Pi's script is no
    /// script, and Pi's script as its value is no Pi.
    #[test]
    fn each_option_node_takes_a_value_after_takes_the_next_word() {
        for option in NODE_VALUE_OPTIONS {
            // `harmless`, which decides what a pane may close on, reads each as `pi` does.
            let before = format!("node {option} ./hook.js /x/pi --session s1");
            assert_eq!(place(&before), Some(3), "{before:?}");
            assert!(harmless(&before), "{before:?}");
            let inside = format!("node {option} /x/pi server.js --session s1");
            assert_eq!(place(&inside), None, "{inside:?}");
            assert!(!harmless(&inside), "{inside:?}");
            let joined = format!("node {option}=/x/pi /x/pi");
            assert_eq!(place(&joined), Some(2), "{joined:?}");
            assert!(harmless(&joined), "{joined:?}");
        }
    }

    /// Node's own `--help` names each option it takes a value after once, a code option none of
    /// them: no option is read both ways.
    #[test]
    fn the_options_taking_a_value_are_each_named_once_and_none_runs_code() {
        let mut seen = std::collections::HashSet::new();
        for option in NODE_VALUE_OPTIONS {
            assert!(seen.insert(option), "{option} twice");
            assert!(option.starts_with('-') && !option.contains('='), "{option}");
            assert!(!super::CODE_OPTIONS.contains(&option), "{option}");
        }
    }

    /// `hc::conversation` reads a Pi line from where [`pi_script`] places its script, so it names a
    /// Pi conversation only on a line [`pi`] calls Pi's: node's own options before the script
    /// included, an option's value never the script.
    #[test]
    fn a_conversation_is_read_from_pis_script_wherever_pi_finds_it() {
        let argv = |line: &str| line.split(' ').map(str::to_string).collect::<Vec<_>>();
        let conversation = |line: &str| crate::launch::hc::conversation(&argv(line));
        for (line, expected) in [
            ("node /x/pi --session-id s1", Some("pi:s1")),
            ("node --no-warnings /x/pi --session-id s1", Some("pi:s1")),
            (
                "/usr/bin/node --inspect --no-warnings pi --session s2",
                Some("pi:s2"),
            ),
            // An option's value apart is skipped, and the script after it found.
            ("node --require ./hook.js /x/pi --session X", Some("pi:X")),
            (
                "node -C dev --import=./i.mjs /x/pi --session Y",
                Some("pi:Y"),
            ),
            ("node -- /x/pi --session Z", Some("pi:Z")),
        ] {
            assert_eq!(conversation(line).as_deref(), expected, "{line}");
            assert!(pi(line), "{line}");
        }
        for line in [
            "node --title=x/pi s.js --session X",
            "node -/pi --session X",
            "node -e pi --session X",
            "node --no-warnings /x/server.js pi --session X",
            // Pi's script as an option's value is no script.
            "node --require /x/pi s.js --session X",
            // An empty argv word is node's script: Pi is its argument, and runs nowhere.
            "node  /x/pi --session s3",
            "node - /x/pi --session s3",
        ] {
            assert_eq!(conversation(line), None, "{line}");
            assert!(!pi(line), "{line}");
        }
        // Pi's line with no conversation in it names none, though it is Pi's.
        assert!(pi("node --no-warnings /x/pi --approve"));
        assert_eq!(conversation("node --no-warnings /x/pi --approve"), None);
    }
}
