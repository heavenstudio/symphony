//! The Settings page's read ([`symphony_api::SettingsPage`]): everything in force for the project
//! at a root, each value with where it was written, as a list of entries in one shape. It reads
//! and never writes, and reaches no outside service: a program an entry needs is looked for on the
//! search path, and the one program it runs is one that describes itself, for its entry alone.
//!
//! The Symphony's own entries come first; then what is not its own, in that same shape
//! ([`described`]): a program's, the answer of one command (the GitHub exchange's, `symphony-github
//! describe`), and each describer's of the plugins the project selects, its class judged so that
//! no describer lowers one.
//!
//! A value of the project file is the one the file writes while the project loads, else its
//! default; while the file does not load the project runs on every default, and the page says so
//! ([`Project::problem`]). The limits, the launch's agent and the roles' models are the board's to
//! read, from the main checkout's file with the local settings file over it
//! (`symphony_board::limits`, `symphony_board::launch::Defaults`), and their sources are named as
//! `just tasks limits` names them.
//!
//! The board's store of preferences is read between the two ([`stored`]): a value it holds in
//! force is named as the store's, with the committed value it stands over, and a local file's
//! value over it says so. The page lists what it writes beside its entries
//! ([`SettingsPage::stored`](symphony_api::SettingsPage)), the settings the store keeps, each with
//! the store's entry and record.
//!
//! Each agent's entry carries its switch (`[agents.launch.on]`), read as the board reads it: on or
//! off with where that comes from, the store's control beside it, whether its program is on this
//! machine and how many of its sessions run. The launch default's switch is drawn with no control
//! and says to pick another default first, and a switch that would turn it off from another place
//! is said not to hold ([`agent`]).
//!
//! A setting's class comes from the lists the local settings file's reader holds
//! (`symphony_board::local::PROTECTED`, `PROTECTED_KEYS`) and from no other list ([`class`]): what
//! that file refuses as holding a command or deciding what lands is reviewed, and every other
//! key of the project file is a preference. The scopes a setting may be written in come from the
//! same reader ([`scopes`]): the board's where its store keeps the key, and the machine's where
//! the local file may hold it.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub mod stored;

use symphony_api::{
    EntryNeed, EntryState, Setting, SettingClass, SettingKind, SettingScope, SettingSource,
    SettingsEntry, SettingsFile, SettingsPage, SettingsSection,
};
use symphony_board::launch::defaults::{AGENTS, Chosen, ON_TABLES, ROLES, Switch, switch_named};
use symphony_board::launch::{Agent, Defaults};
use symphony_board::limits::{self, Written};
use symphony_board::local::{self, Local};
use symphony_board::settings::Stored;
use symphony_board::{alarm, builds};
use toml::Value;

use crate::plugins::Plugins;
use crate::project::{FILE, LOCAL_FILE, PANES, Project, Releases};
use stored::Board;

pub mod described;

/// What of this machine the read looks at: where its programs are found, and how long one that
/// describes itself has to answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Machine {
    /// The machine folder and the search path a program is looked for in.
    pub beyond: builds::Beyond,
    /// The program that drives Herdr's terminals (`HC_BIN`, else `hc`).
    pub hc: String,
    /// How long a program that describes itself has to answer before it is killed and said not
    /// to ([`described::ANSWERS_IN`] wherever the page is read): a test of what the page makes of
    /// an answer waits for it on its own backstop instead ([`Machine::answering_in`]).
    pub answers_in: Duration,
}

impl Default for Machine {
    /// No machine folder, no search path, no `hc`, and [`described::ANSWERS_IN`].
    fn default() -> Machine {
        Machine {
            beyond: builds::Beyond::default(),
            hc: String::new(),
            answers_in: described::ANSWERS_IN,
        }
    }
}

impl Machine {
    /// This process's.
    pub fn of_process() -> Machine {
        Machine {
            beyond: builds::Beyond::of_process(),
            hc: std::env::var("HC_BIN")
                .ok()
                .and_then(|hc| hc.split_whitespace().next().map(str::to_string))
                .unwrap_or_else(|| "hc".into()),
            answers_in: described::ANSWERS_IN,
        }
    }

    /// A search path alone, and `hc` by its name.
    pub fn path(path: Option<OsString>) -> Machine {
        Machine {
            beyond: builds::Beyond {
                machine: None,
                path,
            },
            hc: "hc".into(),
            answers_in: described::ANSWERS_IN,
        }
    }

    /// This machine, a program that describes itself given `within` to answer.
    #[must_use]
    pub fn answering_in(self, within: Duration) -> Machine {
        Machine {
            answers_in: within,
            ..self
        }
    }

    /// `program` as this machine finds it: a path as it is, a name on the search path.
    fn find(&self, program: &str) -> Option<PathBuf> {
        if program.contains('/') {
            let path = PathBuf::from(program);
            return builds::runnable(&path).then_some(path);
        }
        builds::on_path(program, self.beyond.path.as_deref())
    }
}

/// The class of `key` in the top-level table `table` of the project file: reviewed where the
/// local settings file's reader refuses it as holding a command or deciding what lands, the whole
/// table or the key by name, and the table said whole (`key` empty) where it holds a key so
/// refused; a preference otherwise.
pub fn class(table: &str, key: &str) -> SettingClass {
    let reviewed = local::PROTECTED.contains(&table)
        || local::PROTECTED_KEYS
            .iter()
            .any(|(of, keys)| *of == table && (key.is_empty() || keys.contains(&key)));
    if reviewed {
        SettingClass::Reviewed
    } else {
        SettingClass::Preference
    }
}

/// The scopes `key` of the table `path` leads to may be written in: the project's; the board's
/// where its store keeps it, which is where the page writes it; and the machine's too where the
/// local settings file may hold it, as the board's judge of both places says
/// ([`local::Place::keeps`]).
pub fn scopes(path: &[&str], key: &str) -> Vec<SettingScope> {
    let mut scopes = vec![SettingScope::Project];
    if local::Place::Store.keeps(path, key) {
        scopes.push(SettingScope::Board);
    }
    if local::Place::File.keeps(path, key) {
        scopes.push(SettingScope::Machine);
    }
    scopes
}

/// A source no file wrote: the default, with what it is.
fn default(what: &str) -> SettingSource {
    SettingSource {
        scope: None,
        said: if what.is_empty() {
            "default".into()
        } else {
            format!("default: {what}")
        },
        file: None,
        line: None,
        over: None,
    }
}

/// `written`, as the board names a setting in force, as a source: the board's store's or the local
/// file's when its name opens it, else the project file's, named before it.
fn source(written: &Written) -> SettingSource {
    if written.at.starts_with(symphony_board::settings::SAID) {
        return SettingSource {
            scope: Some(SettingScope::Board),
            said: written.said(),
            file: None,
            line: None,
            over: None,
        };
    }
    let local = written.at.starts_with(LOCAL_FILE);
    let (scope, file, said) = if local {
        (SettingScope::Machine, LOCAL_FILE, written.said())
    } else {
        (
            SettingScope::Project,
            FILE,
            format!("{FILE} {}", written.said()),
        )
    };
    SettingSource {
        scope: Some(scope),
        said,
        file: Some(file.into()),
        line: written.line.and_then(|line| u32::try_from(line).ok()),
        over: None,
    }
}

/// A value as the page shows it: text as it is, a number, `on` or `off`, a list's texts with
/// spaces between (a command reads as typed), and a table by its keys.
fn shown(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Integer(n) => n.to_string(),
        Value::Float(f) => f.to_string(),
        Value::Boolean(true) => "on".into(),
        Value::Boolean(false) => "off".into(),
        Value::Datetime(when) => when.to_string(),
        Value::Array(items) => items.iter().map(shown).collect::<Vec<_>>().join(" "),
        Value::Table(table) => table.keys().cloned().collect::<Vec<_>>().join(", "),
    }
}

/// A project file as written: its text, for the lines, and its tables. Empty while there is no
/// file or it does not load, so every value reads as its default.
#[derive(Default)]
struct FileRead {
    text: String,
    table: toml::Table,
}

impl FileRead {
    fn of(text: Option<String>) -> FileRead {
        let text = text.unwrap_or_default();
        let table = toml::from_str(&text).unwrap_or_default();
        FileRead { text, table }
    }

    /// What the file writes for `key` of the table `path` leads to.
    fn get(&self, path: &[&str], key: &str) -> Option<&Value> {
        let mut table = &self.table;
        for name in path {
            table = table.get(*name)?.as_table()?;
        }
        table.get(key)
    }

    /// Where `key` is written, spelt `at`, or none when the file does not write it.
    fn written(&self, at: &str, path: &[&str], key: &str) -> Option<Written> {
        self.get(path, key).map(|_| Written {
            at: at.into(),
            line: limits::line(&self.text, path, key),
        })
    }

    /// `key` of the table `path` leads to as a setting: the value the file writes, else `unset`,
    /// what holds with none written.
    fn setting(
        &self,
        path: &[&str],
        key: &str,
        name: &str,
        kind: SettingKind,
        unset: &str,
    ) -> Setting {
        let at = format!("[{}] {key}", path.join("."));
        let value = self.get(path, key);
        Setting {
            name: name.into(),
            kind,
            value: value.map_or_else(|| unset.to_string(), shown),
            choices: Vec::new(),
            source: self
                .written(&at, path, key)
                .map_or_else(|| default(""), |written| source(&written)),
            scopes: scopes(path, key),
            class: class(path.first().copied().unwrap_or_default(), key),
            key: at,
        }
    }

    /// The top-level table `table` whole, said as `sentence`: on the line its header stands on,
    /// or the default with none written.
    fn sentence(&self, table: &str, name: &str, sentence: String) -> Setting {
        // A list of tables is spelt as the file spells one.
        let at = match self.table.get(table) {
            Some(Value::Array(_)) => format!("[[{table}]]"),
            _ if table == "entrypoints" => format!("[[{table}]]"),
            _ => format!("[{table}]"),
        };
        Setting {
            name: name.into(),
            kind: SettingKind::Sentence,
            value: sentence,
            choices: Vec::new(),
            source: self.written(&at, &[], table).map_or_else(
                || default(&format!("no {at} written")),
                |written| source(&written),
            ),
            scopes: vec![SettingScope::Project],
            class: class(table, ""),
            key: at,
        }
    }
}

/// An entry with a name, and nothing else yet: no page draws an entry's `about`, so the Symphony's
/// own entries write none.
fn entry(id: &str, name: &str) -> SettingsEntry {
    SettingsEntry {
        id: id.into(),
        name: name.into(),
        about: String::new(),
        state: None,
        needs: Vec::new(),
        settings: Vec::new(),
        source: None,
    }
}

fn state(word: &str, on: Option<bool>, why: impl Into<String>) -> Option<EntryState> {
    Some(EntryState {
        word: word.into(),
        on,
        why: why.into(),
    })
}

/// Whether this machine has `program`, as an entry's need; `missing` is what its absence means.
fn program(machine: &Machine, program: &str, missing: &str) -> EntryNeed {
    let found = machine.find(program);
    EntryNeed {
        what: format!("the {program} program"),
        met: found.is_some(),
        said: match found {
            Some(path) => format!("Found on this machine: {}.", path.display()),
            None => format!("Not found on this machine: {missing}."),
        },
    }
}

/// The settings of the project at `root`, as `machine` finds its programs, from its files alone:
/// a board never told anything.
pub fn page(root: &Path, machine: &Machine) -> SettingsPage {
    page_with(root, machine, &Board::default())
}

/// The settings of the project at `root`, as `machine` finds its programs, with what `board`, its
/// board, holds: the store's entries between the project file and the local file, and the commits
/// of the project file waiting for delivery.
pub fn page_with(root: &Path, machine: &Machine, board_held: &Board) -> SettingsPage {
    let main = builds::main_of(root);
    let project = Project::of(root);
    let problem = Project::problem(root);
    let project_file = root.join(FILE);
    let board_file = main.join(FILE);
    let local_file = local::path_beside(&board_file);
    let text = std::fs::read_to_string(&project_file).ok();
    let mut problems = Vec::new();
    if let Some(problem) = &problem {
        problems.push(format!(
            "{problem}; the project runs on every default until it loads"
        ));
    }
    // What the file writes counts only while the project loads: else every value is its default.
    let file = FileRead::of(text.clone().filter(|_| problem.is_none()));
    // The board's own reading: the main checkout's file, whatever the project's load says.
    let board_text = std::fs::read_to_string(&board_file).unwrap_or_default();
    let board = FileRead::of(Some(board_text));
    let stored = board_held.stored();
    let read = limits::read_with(&board_file, &stored);
    problems.extend(read.problems.iter().cloned());
    let held = local::beside(&board_file).ok().flatten();
    let defaults = Defaults::configured_with(&main, &stored).unwrap_or_else(|problem| {
        problems.push(format!(
            "{problem}; the launch and the models read as the board's own"
        ));
        Defaults::default()
    });
    let files = vec![
        SettingsFile {
            name: FILE.into(),
            scope: SettingScope::Project,
            path: project_file.display().to_string(),
            found: text.is_some(),
        },
        SettingsFile {
            name: LOCAL_FILE.into(),
            scope: SettingScope::Machine,
            path: local_file.display().to_string(),
            found: local_file.is_file(),
        },
    ];
    let sections = vec![
        SettingsSection {
            id: "integrations".into(),
            title: "Integrations and tools".into(),
            entries: vec![
                agent(
                    machine,
                    &defaults,
                    &board,
                    board_held,
                    Agent::Claude,
                    "Claude Code",
                ),
                agent(
                    machine,
                    &defaults,
                    &board,
                    board_held,
                    Agent::Codex,
                    "Codex",
                ),
                agent(machine, &defaults, &board, board_held, Agent::Pi, "Pi"),
                herdr(machine, &file, &project, &stored),
                described::program(machine, &main, &described::GITHUB),
                plugins(&file, &project),
            ]
            .into_iter()
            .chain(described::plugins(&Plugins::at(&project, root), root))
            .collect(),
        },
        SettingsSection {
            id: "models".into(),
            title: "Models and limits".into(),
            entries: vec![
                launch(&board, &defaults, held.as_ref(), &stored),
                models(&board, &defaults, held.as_ref(), &stored),
                limits_entry(&board, &read, &stored),
                alarm_entry(&read),
            ],
        },
        SettingsSection {
            id: "project".into(),
            title: "The project".into(),
            entries: vec![
                identity(&file, &project),
                documents(&file, &project),
                look(&file),
                dreams(&board),
            ],
        },
        SettingsSection {
            id: "reviewed".into(),
            title: "Reviewed settings".into(),
            entries: vec![
                landing(&file, &project),
                commands(&file),
                stamps(&board),
                experiments(&board),
                releases(&file),
                workflow(&file),
            ],
        },
        SettingsSection {
            id: "device".into(),
            title: "This device".into(),
            entries: vec![appearance()],
        },
    ];
    let stored = stored::list(
        &sections,
        board_held,
        held.as_ref(),
        &project.default_branch,
    );
    SettingsPage {
        files,
        problems,
        sections,
        stored,
    }
}

/// One of the agents a launch starts: its switch (`[agents.launch.on]`) as the board reads it
/// with `defaults`, on or off and where from, whether its program is here and how many of the
/// board's sessions it runs (`board_held`). The launch default is on whatever a switch says: its
/// switch is drawn with no control, saying to pick another default first, and one written off in
/// another place is said not to hold.
fn agent(
    machine: &Machine,
    defaults: &Defaults,
    board: &FileRead,
    board_held: &Board,
    agent: Agent,
    name: &str,
) -> SettingsEntry {
    let own = defaults.launch_default() == agent;
    let off = defaults.switched_off(agent);
    let mut switch = Setting {
        key: switch_named(agent.name()),
        name: "The board starts it".into(),
        kind: SettingKind::Switch,
        value: if off.is_some() { "off" } else { "on" }.into(),
        choices: Vec::new(),
        source: switch_source(
            board,
            &board_held.stored(),
            defaults.on[agent].as_ref(),
            agent,
        ),
        scopes: scopes(&ON_TABLES, agent.name()),
        class: class("agents", "launch"),
    };
    // Its state's reasons, each a sentence: what an On alone already says is said by none.
    let mut why = Vec::new();
    if own {
        why.push("The launch default: pick another default first to turn it off.".to_string());
    } else if let Some(off) = off {
        why.push(format!("Turned off ({}).", off.said()));
    }
    if own {
        // No control: the store refuses its switch turned off, and the files may write it on.
        switch.scopes.retain(|scope| *scope != SettingScope::Board);
        switch.source = SettingSource {
            over: defaults.overruled().map(|_| match &defaults.on[agent] {
                Some(written) => format!("off ({}), which does not hold", written.said()),
                None => "none written".into(),
            }),
            ..default("the launch default, which cannot be off")
        };
        if let Some(overruled) = defaults.overruled() {
            why.push(format!("{overruled}."));
        }
    }
    let running =
        (board_held.running.as_ref()).map(|counts| counts.as_ref().map(|counts| counts[agent]));
    match running {
        Some(Ok(running)) => why.push(match (running, off.is_some()) {
            (0, _) => "None of its sessions runs now.".to_string(),
            (1, false) => "One of its sessions runs now.".to_string(),
            (1, true) => "One of its sessions runs now, and keeps running.".to_string(),
            (n, false) => format!("{n} of its sessions run now."),
            (n, true) => format!("{n} of its sessions run now, and keep running."),
        }),
        Some(Err(problem)) => {
            why.push(format!(
                "How many of its sessions run cannot be read: {problem}."
            ));
        }
        None => {}
    }
    SettingsEntry {
        state: state(
            if off.is_some() { "Off" } else { "On" },
            Some(off.is_none()),
            why.join(" "),
        ),
        needs: vec![program(
            machine,
            agent.name(),
            "a launch of it here is refused",
        )],
        settings: vec![switch],
        ..entry(agent.name(), name)
    }
}

/// Where the switch `written` (none: none written) of `agent` in force comes from, as the page
/// says a source: the local file's over the store's (`stored`), the store's over the committed
/// one, each with what it stands over; or the default, on (Pi's, off).
fn switch_source(
    board: &FileRead,
    stored: &Stored,
    written: Option<&Switch>,
    agent: Agent,
) -> SettingSource {
    let Some(written) = written else {
        if !agent.on_unwritten() {
            return default("off, as no switch is written");
        }
        return default("on, as no switch is written");
    };
    let agent_name = agent.name();
    let mut from = source(&written.at);
    let shown = |on: bool| if on { "on" } else { "off" };
    let committed = || match board.get(&ON_TABLES, agent_name) {
        Some(Value::Boolean(on)) => {
            let at = board
                .written(&switch_named(agent_name), &ON_TABLES, agent_name)
                .map(|written| source(&written).said)
                .unwrap_or_default();
            format!("{} ({at})", shown(*on))
        }
        _ => "none written".into(),
    };
    let key = symphony_board::launch::defaults::switch_key(agent_name);
    let in_store = stored.held.on[agent].filter(|_| stored.holds(&key));
    from.over = match (from.scope, in_store) {
        (Some(SettingScope::Machine), Some(on)) => {
            Some(format!("{} ({})", shown(on), Stored::written(&key).said()))
        }
        (Some(SettingScope::Board | SettingScope::Machine), _) => Some(committed()),
        _ => None,
    };
    from
}

/// Herdr's panes: `[agents] panes`, the board's store's over the project file's.
fn herdr(machine: &Machine, file: &FileRead, project: &Project, stored: &Stored) -> SettingsEntry {
    let in_force = stored.panes(&project.agents.panes);
    let on = in_force == PANES[0];
    let mut panes = file.setting(
        &["agents"],
        "panes",
        "What agents' terminals run in",
        SettingKind::Choice,
        &project.agents.panes,
    );
    panes.choices = PANES.iter().map(|pane| (*pane).to_string()).collect();
    const KEY: &str = "agents.panes";
    if stored.holds(KEY) {
        let over = match file.get(&["agents"], "panes") {
            Some(committed) => format!("{:?} ({})", shown(committed), panes.source.said),
            None => format!("its default, {:?}", project.agents.panes),
        };
        panes.value = in_force.to_string();
        panes.source = SettingSource {
            over: Some(over),
            ..source(&Stored::written(KEY))
        };
    }
    SettingsEntry {
        state: state(
            if on { "On" } else { "Off" },
            Some(on),
            // On or Off says where agents' terminals open; what Off lacks is its need's.
            "",
        ),
        needs: vec![program(
            machine,
            &machine.hc,
            "no terminal opens in Herdr here",
        )],
        settings: vec![panes],
        ..entry("herdr", "Herdr panes")
    }
}

/// The project's plugins: `[plugins]`.
fn plugins(file: &FileRead, project: &Project) -> SettingsEntry {
    let count = project.plugins.len();
    let processes = project.plugin_processes.len();
    SettingsEntry {
        state: state(
            &match count {
                0 => "None selected".to_string(),
                n => format!("{n} selected"),
            },
            None,
            match count {
                0 => String::new(),
                _ => format!(
                    "{}; {processes} from a process of its own, the rest linked into the host.",
                    project.plugins.join(", ")
                ),
            },
        ),
        settings: vec![
            file.setting(
                &["plugins"],
                "crates",
                "The plugins selected",
                SettingKind::List,
                "none",
            ),
            file.setting(
                &["plugins"],
                "process",
                "The plugins answering from a process of their own",
                SettingKind::List,
                "none",
            ),
            file.setting(
                &["plugins"],
                "timing",
                "Record each plugin call's time",
                SettingKind::Switch,
                "off",
            ),
        ],
        ..entry("plugins", "Plugins")
    }
}

/// What the board's store holds in force for `key` of the table `path` leads to, as the page
/// shows it: none where it holds no entry in force, or one written empty.
fn stored_value(stored: &Stored, path: &[&str], key: &str) -> Option<String> {
    let at = format!("{}.{key}", path.join("."));
    let held = &stored.held;
    let value = match path {
        ["agents", "launch"] => local::LAUNCH
            .iter()
            .position(|known| *known == key)
            .and_then(|at| held.launch[at].clone()),
        ["agents", "models"] => held.model_of(key).map(str::to_string),
        _ => None,
    };
    value.filter(|value| stored.holds(&at) && !value.trim().is_empty())
}

/// What stands over the committed settings: the local file where one is read, and the board's
/// store.
#[derive(Clone, Copy)]
struct Over<'a> {
    local: Option<&'a Local>,
    stored: &'a Stored,
}

/// A setting the board reads with the board's store and then the local file over the committed
/// one: the local file's value and line where it writes one that is not empty, over the store's
/// where it holds one, else over the committed one's when that is written; else the store's, over
/// the committed value; else the committed one's; else `unset`, said by `chosen`.
fn overridden(
    board: &FileRead,
    Over { local, stored }: Over<'_>,
    (at, path, key): (&str, &[&str], &str),
    name: &str,
    kind: SettingKind,
    value: Option<String>,
    unset: (&str, &str),
) -> Setting {
    let committed = board.written(at, path, key).map(|written| source(&written));
    let store_key = format!("{}.{key}", path.join("."));
    let in_store = stored_value(stored, path, key);
    let local = local.filter(|local| stored::local_writes(local, &store_key));
    let source = match (local, &in_store, committed) {
        (Some(local), in_store, committed) => SettingSource {
            over: match in_store {
                Some(in_store) => Some(format!(
                    "{in_store:?} ({})",
                    Stored::written(&store_key).said()
                )),
                None => committed.map(|committed| committed.said),
            },
            ..source(&local.written(at, path, key))
        },
        (None, Some(_), committed) => SettingSource {
            over: Some(match (board.get(path, key), committed) {
                (Some(value), Some(committed)) => {
                    format!("{:?} ({})", shown(value), committed.said)
                }
                _ => "none written".into(),
            }),
            ..source(&Stored::written(&store_key))
        },
        (None, None, Some(committed)) if value.is_some() => committed,
        _ => default(unset.1),
    };
    Setting {
        key: at.into(),
        name: name.into(),
        kind,
        value: value.unwrap_or_else(|| unset.0.into()),
        choices: Vec::new(),
        source,
        scopes: scopes(path, key),
        class: class(path.first().copied().unwrap_or_default(), key),
    }
}

const LAUNCH: [&str; 2] = ["agents", "launch"];
const MODELS: [&str; 2] = ["agents", "models"];

/// What a launch starts when its caller names none: `[agents] launch`.
fn launch(
    board: &FileRead,
    defaults: &Defaults,
    held: Option<&Local>,
    stored: &Stored,
) -> SettingsEntry {
    let resolved = defaults.resolve(None, None);
    let over = Over {
        local: held,
        stored,
    };
    let mut agent = overridden(
        board,
        over,
        ("[agents] launch default", &LAUNCH, "default"),
        "The agent a launch starts",
        SettingKind::Choice,
        defaults.agent.map(|agent| agent.name().to_string()),
        (Agent::BOARDS.name(), "the board's own"),
    );
    agent.choices = AGENTS.iter().map(|agent| (*agent).to_string()).collect();
    SettingsEntry {
        settings: vec![
            agent,
            overridden(
                board,
                over,
                ("[agents] launch model", &LAUNCH, "model"),
                "Its model",
                SettingKind::Text,
                defaults.model.clone(),
                (
                    &resolved.model,
                    &format!("the board's own for {}", resolved.agent),
                ),
            ),
            overridden(
                board,
                over,
                ("[agents] launch effort", &LAUNCH, "effort"),
                "Its effort",
                SettingKind::Text,
                defaults.effort.clone(),
                (
                    resolved.effort.as_deref().unwrap_or("the agent's own"),
                    &format!("the board's own for {}", resolved.agent),
                ),
            ),
        ],
        ..entry("launch", "What a launch starts")
    }
}

/// The model each role runs on: `[agents.models]`, else where the board takes it from.
fn models(
    board: &FileRead,
    defaults: &Defaults,
    held: Option<&Local>,
    stored: &Stored,
) -> SettingsEntry {
    let over = Over {
        local: held,
        stored,
    };
    let settings = ROLES
        .iter()
        .map(|role| {
            let (agent, model, chosen) = defaults.model_of(role);
            let at = format!("[agents.models] {role}");
            let name = format!("The {role}'s model");
            let written = |value: Option<String>, unset: (&str, &str)| {
                overridden(
                    board,
                    over,
                    (&at, &MODELS, role),
                    &name,
                    SettingKind::Text,
                    value,
                    unset,
                )
            };
            let model = model.unwrap_or_default();
            match chosen {
                Chosen::Role => written(Some(model), ("", "")),
                Chosen::Launch => written(None, (&model, "[agents] launch model")),
                Chosen::Board => written(None, (&model, &format!("the board's own for {agent}"))),
                Chosen::Smallest => {
                    written(None, (&model, &format!("the smallest {agent} offers")))
                }
                Chosen::Starter => written(None, ("not set", "whoever starts one chooses")),
            }
        })
        .collect();
    SettingsEntry {
        settings,
        ..entry("models", "The model each role runs on")
    }
}

/// `key` of `[limits]` as `held` holds it, as the page shows it: a number, or `unset` for none.
fn limit(held: &limits::Limits, key: &str, unset: &str) -> String {
    let none = |value: Option<usize>| value.map_or_else(|| unset.to_string(), |n| n.to_string());
    match key {
        limits::SLOTS => none(held.orchestrator_slots),
        limits::TASKS => held.orchestrator_tasks.to_string(),
        limits::LOW => held.low_volume.to_string(),
        _ => none(held.machine_agents),
    }
}

/// The work-in-progress limits: `[limits]`, as the board reads them.
fn limits_entry(board: &FileRead, read: &limits::Read, stored: &Stored) -> SettingsEntry {
    let rows = [
        (
            limits::SLOTS,
            "Tasks in progress an orchestrator holds",
            "no cap",
        ),
        (
            limits::TASKS,
            "Open tasks an orchestrator holds the role on",
            "",
        ),
        (
            limits::LOW,
            "Open slots below which an orchestrator hears low volume",
            "",
        ),
        (
            limits::MACHINE_AGENTS,
            "Agents this machine runs",
            "no limit",
        ),
    ];
    // What the project file alone holds, which a stored or a local value stands over.
    let committed = limits::parse(FILE, &board.text);
    let settings = rows
        .into_iter()
        .map(|(key, name, unset)| {
            let at = format!("[{}] {key}", limits::TABLE);
            let value = limit(&read.limits, key, unset);
            let mut from = read.written.get(key).map_or_else(|| default(unset), source);
            let store_key = format!("{}.{key}", limits::TABLE);
            let in_store = stored
                .held
                .limits
                .get(key)
                .filter(|_| stored.holds(&store_key));
            let written = committed
                .written
                .get(key)
                .map(|written| source(written).said);
            from.over = match (from.scope, in_store) {
                // A local file's value holds over the store's, else over the committed one.
                (Some(SettingScope::Machine), Some(n)) => {
                    Some(format!("{n} ({})", Stored::written(&store_key).said()))
                }
                (Some(SettingScope::Machine), None) => written,
                // The store's over the committed value, or its default.
                (Some(SettingScope::Board), _) => {
                    let was = limit(&committed.limits, key, unset);
                    Some(match written {
                        Some(written) => format!("{was} ({written})"),
                        None if was.is_empty() => "its default".into(),
                        None => format!("its default, {was}"),
                    })
                }
                _ => None,
            };
            Setting {
                key: at,
                name: name.into(),
                kind: SettingKind::Number,
                value,
                choices: Vec::new(),
                source: from,
                scopes: scopes(&[limits::TABLE], key),
                class: class(limits::TABLE, key),
            }
        })
        .collect();
    SettingsEntry {
        settings,
        ..entry("limits", "Work-in-progress limits")
    }
}

/// The pipeline alarm's thresholds: `[board]`'s three, as the board reads them.
fn alarm_entry(read: &limits::Read) -> SettingsEntry {
    let alarm = read.limits.alarm;
    let names = [
        "Review over this many times the work in progress raises it",
        "Hours review stays over the ratio before it raises",
        "Hours review stays at or under it before it clears",
    ];
    let settings = alarm::KEYS
        .iter()
        .zip([alarm.ratio, alarm.raise_hours, alarm.clear_hours])
        .zip(names)
        .map(|((key, value), name)| Setting {
            key: format!("[board] {key}"),
            name: name.into(),
            kind: SettingKind::Number,
            value: value.to_string(),
            choices: Vec::new(),
            source: read.written.get(key).map_or_else(|| default(""), source),
            scopes: scopes(&["board"], key),
            class: class("board", key),
        })
        .collect();
    SettingsEntry {
        settings,
        ..entry("alarm", "The pipeline alarm")
    }
}

/// The project's name, id and folders: `[project]`, `[agents] worktrees` and `[board]`'s own.
fn identity(file: &FileRead, project: &Project) -> SettingsEntry {
    let text = SettingKind::Text;
    SettingsEntry {
        settings: vec![
            file.setting(
                &["project"],
                "name",
                "The name the pages show",
                text,
                &project.name,
            ),
            file.setting(
                &["project"],
                "id",
                "Its id, the address it is served under",
                text,
                &project.id,
            ),
            file.setting(
                &["project"],
                "default_branch",
                "The branch tasks land on",
                text,
                &project.default_branch,
            ),
            file.setting(
                &["project"],
                "register",
                "The decision register",
                text,
                &project.register,
            ),
            file.setting(
                &["project"],
                "artifacts",
                "The folder of served and private files",
                text,
                &project.artifacts,
            ),
            file.setting(
                &["project"],
                "cargo",
                "The command that runs Cargo for a rebuild",
                SettingKind::List,
                "the Symphony's own",
            ),
            file.setting(
                &["agents"],
                "worktrees",
                "The folder of a land's worktrees",
                text,
                "in the git common dir",
            ),
            file.setting(
                &["board"],
                "guide",
                "The board's guide",
                text,
                project.board.guide(),
            ),
            file.setting(
                &["board"],
                "swept_cap_gb",
                "Gigabytes of swept evidence kept before a check is asked",
                SettingKind::Number,
                "5",
            ),
            file.setting(
                &["board"],
                "sweep_disposable",
                "Ignored paths that go with a merged worktree",
                SettingKind::List,
                "the board's own",
            ),
            file.setting(
                &["board"],
                "own_sweep",
                "Whether a server of its own sweeps idle sessions",
                SettingKind::Switch,
                "off",
            ),
            file.setting(
                &["board"],
                "stale_writer_hours",
                "Hours an unused build holds the board's move",
                SettingKind::Number,
                "24",
            ),
            file.setting(
                &["board"],
                "slot_locks",
                "The folder of the project's test-slot locks",
                text,
                "none",
            ),
            file.setting(
                &["board"],
                "machine_wip",
                "Machines given build and test advice",
                SettingKind::List,
                "none",
            ),
        ],
        ..entry("identity", "Name and folders")
    }
}

/// What the project serves: `[[entrypoints]]`, said as a sentence.
fn documents(file: &FileRead, project: &Project) -> SettingsEntry {
    let served = project
        .entrypoints
        .iter()
        .map(|entry| format!("{}/ at /{}", entry.folder.trim_end_matches('/'), entry.url))
        .collect::<Vec<_>>()
        .join(", ");
    SettingsEntry {
        settings: vec![file.sentence(
            "entrypoints",
            "The folders served",
            format!("Serves {served}."),
        )],
        ..entry("documents", "Documents")
    }
}

/// The project's look: `[theme]`.
fn look(file: &FileRead) -> SettingsEntry {
    let text = SettingKind::Text;
    SettingsEntry {
        settings: vec![
            file.setting(
                &["theme"],
                "package",
                "The theme package",
                text,
                "the Symphony's own",
            ),
            file.setting(
                &["theme"],
                "name",
                "The name in the tab",
                text,
                "the package's, else the project's",
            ),
            file.setting(
                &["theme"],
                "icon",
                "The icon of the header and the tab",
                text,
                "the package's, else the Symphony's mark",
            ),
            file.setting(
                &["theme"],
                "stylesheet",
                "A stylesheet served after the package's",
                text,
                "none",
            ),
            file.setting(
                &["theme"],
                "tokens",
                "The tokens set over the package's",
                SettingKind::List,
                "none",
            ),
            file.setting(
                &["theme"],
                "layouts",
                "The regions given a variant",
                SettingKind::List,
                "none",
            ),
        ],
        ..entry("theme", "Theme")
    }
}

/// The counts at which a land files a dream and a refactor review: `[dreams]`, as the board reads
/// it at each land, from the main checkout's file alone.
fn dreams(board: &FileRead) -> SettingsEntry {
    let none = "0, none filed";
    SettingsEntry {
        settings: vec![
            board.setting(
                &["dreams"],
                "every",
                "Counted tasks closed between two dreams",
                SettingKind::Number,
                none,
            ),
            board.setting(
                &["dreams"],
                "refactor_every",
                "Counted tasks closed between two refactor reviews",
                SettingKind::Number,
                none,
            ),
            board.setting(
                &["dreams"],
                "release_every",
                "Counted tasks closed between two release candidates",
                SettingKind::Number,
                none,
            ),
        ],
        ..entry("dreams", "Dreams, refactor reviews and release candidates")
    }
}

/// What a land does and how the owner's saves are committed: `[land]` and `[verdicts]`.
fn landing(file: &FileRead, project: &Project) -> SettingsEntry {
    let land = &project.land;
    let named = |generators: &[crate::project::Generator]| match generators {
        [] => "no generator".to_string(),
        [one] => format!("one generator, {}", one.name),
        many => format!(
            "{} generators, {}",
            many.len(),
            many.iter()
                .map(|g| g.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ),
    };
    let delivery = match file.get(&["land"], "delivery") {
        Some(command) => format!("delivered by `{}`", shown(command)),
        None => "merged here".to_string(),
    };
    let verdicts = &project.verdicts;
    let check = match verdicts.check.as_slice() {
        [] => "no check".to_string(),
        command => format!("checked by `{}`", command.join(" ")),
    };
    SettingsEntry {
        settings: vec![
            file.sentence(
                "land",
                "What a land does",
                format!(
                    "{}; {} {}; {}; {}.",
                    if land.check {
                        "Runs the check"
                    } else {
                        "No check"
                    },
                    if land.push { "pushes" } else { "does not push" },
                    project.default_branch,
                    named(&land.generators),
                    delivery
                ),
            ),
            file.sentence(
                "verdicts",
                "How the owner's saves are committed",
                format!(
                    "A generated branch is {check}; {}.",
                    named(&verdicts.generators)
                ),
            ),
        ],
        ..entry("landing", "Landing")
    }
}

/// The commands and programs the board runs, and where its store is: `[board]`'s reviewed keys.
fn commands(file: &FileRead) -> SettingsEntry {
    let rows = [
        ("on_review", "Started when a task moves to review"),
        ("on_land", "Started once a land closed a task"),
        ("machine_work_reader", "The project's machine-work reader"),
        (
            "postgresql",
            "The folder of the machine's PostgreSQL programs",
        ),
        ("external_postgresql", "A hosted board's PostgreSQL"),
        ("assessments", "The folder of landing assessments"),
    ];
    SettingsEntry {
        settings: rows
            .into_iter()
            .map(|(key, name)| file.setting(&["board"], key, name, SettingKind::List, "none"))
            .collect(),
        ..entry("commands", "The board's commands")
    }
}

/// The stamps a land can require: `[stamps]`, as the board reads its catalogue.
fn stamps(board: &FileRead) -> SettingsEntry {
    use symphony_board::stamps::Catalogue;
    let said = match Catalogue::parse(&board.text) {
        Ok(catalogue) => {
            let names = catalogue.names().join(", ");
            if catalogue.written {
                format!("The project's: {names}.")
            } else {
                format!("The Symphony's four: {names}.")
            }
        }
        Err(problem) => format!("Cannot be read: {problem}."),
    };
    SettingsEntry {
        settings: vec![board.sentence("stamps", "Stamps a land can require", said)],
        ..entry("stamps", "Stamps")
    }
}

/// The board's experiments: `[experiments]`, as the board reads it when one opens.
fn experiments(board: &FileRead) -> SettingsEntry {
    let said = match symphony_board::experiment::Settings::parse(&board.text) {
        Ok(settings) if settings.on => format!(
            "On: a winner named at {} %, read every {} landed tasks, no difference seen at {}.",
            settings.confidence * 100.0,
            settings.read_every,
            settings.ceiling
        ),
        Ok(_) => "Off: no experiment is opened.".to_string(),
        Err(problem) => format!("Cannot be read: {problem}."),
    };
    SettingsEntry {
        settings: vec![board.sentence("experiments", "Experiments decided by their figures", said)],
        ..entry("experiments", "Experiments")
    }
}

/// The release run: `[releases]`.
fn releases(file: &FileRead) -> SettingsEntry {
    let number = SettingKind::Number;
    SettingsEntry {
        settings: vec![
            file.setting(
                &["releases"],
                "every_landings",
                "Landings before a release run starts",
                number,
                &Releases::EVERY_LANDINGS.to_string(),
            ),
            file.setting(
                &["releases"],
                "refresh",
                "A green release refreshes the machine",
                SettingKind::Switch,
                "on",
            ),
            file.setting(
                &["releases"],
                "publish",
                "A green release publishes on crates.io",
                SettingKind::Switch,
                "off",
            ),
            file.setting(
                &["releases"],
                "github",
                "The command asked for its GitHub Release",
                SettingKind::List,
                "none",
            ),
            file.setting(
                &["releases"],
                "rulesets",
                "The command a run runs as its rulesets check",
                SettingKind::List,
                "none",
            ),
            file.setting(
                &["releases"],
                "hosted",
                "The command that verifies a run on GitHub's machines",
                SettingKind::List,
                "none",
            ),
            file.setting(
                &["releases"],
                "hosted_every_minutes",
                "Least minutes between the starts of two hosted runs",
                number,
                &Releases::HOSTED_EVERY_MINUTES.to_string(),
            ),
            file.setting(
                &["releases"],
                "candidate_reruns",
                "Red reruns a release candidate takes",
                number,
                &Releases::CANDIDATE_RERUNS.to_string(),
            ),
            file.setting(
                &["releases"],
                "candidate_hours",
                "Hours a release candidate is held",
                number,
                &Releases::CANDIDATE_HOURS.to_string(),
            ),
            file.setting(
                &["releases"],
                "passed_alone_output_bytes",
                "Bytes of a test's output a passed-alone task keeps",
                number,
                &Releases::PASSED_ALONE_OUTPUT_BYTES.to_string(),
            ),
        ],
        ..entry("releases", "Releases")
    }
}

/// The delivery workflow: `[workflow]`, said as a sentence with where it is written, naming its
/// `[[workflow_mappings]]` and `[[workflow_authorities]]`. All three decide what lands, so the
/// local file's lists hold them reviewed ([`class`]).
fn workflow(file: &FileRead) -> SettingsEntry {
    let written = |table: &str| file.get(&[], table).is_some();
    let also = match (
        written("workflow_mappings"),
        written("workflow_authorities"),
    ) {
        (true, true) => ", with mappings and approval authorities",
        (true, false) => ", with mappings",
        (false, true) => ", with approval authorities",
        (false, false) => "",
    };
    let said = if written("workflow") {
        format!("The project's own{also}.")
    } else {
        format!("The board's own, built-in v1{also}.")
    };
    SettingsEntry {
        settings: vec![file.sentence("workflow", "The workflow tasks move by", said)],
        ..entry("workflow", "Workflow")
    }
}

/// The device's appearance, which the browser keeps: no file writes it.
fn appearance() -> SettingsEntry {
    SettingsEntry {
        settings: vec![Setting {
            key: "appearance".into(),
            name: "The theme of this project's pages here".into(),
            kind: SettingKind::Text,
            value: "kept in this browser".into(),
            choices: Vec::new(),
            source: SettingSource {
                scope: Some(SettingScope::Device),
                said: "this browser, set from the header's Appearance".into(),
                file: None,
                line: None,
                over: None,
            },
            scopes: vec![SettingScope::Device],
            class: SettingClass::Preference,
        }],
        ..entry("appearance", "Appearance")
    }
}
