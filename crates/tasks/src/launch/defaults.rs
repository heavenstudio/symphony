//! What a launch starts when its caller names no agent or model: the project's `[agents] launch` in
//! the main checkout's `symphony.toml` (`default`, the agent, `codex`, `claude` or `pi`; `model`;
//! `effort`), read there as `[board] on_review` is, else the board's own: Codex on [`CODEX_MODEL`]
//! at effort [`CODEX_EFFORT`], Claude on [`CLAUDE_MODEL`] at its own effort, Pi on [`PI_MODEL`] at
//! its own thinking level. A `--kind` or `--model` the caller gives wins. The project's model and
//! effort go with its agent (Codex when it names none): a caller naming another agent gets the
//! board's model and effort for that one, never a model that agent does not run.
//!
//! The model each role runs on is `[agents.models]` (`orchestrator`, `executor`, `reviewer`,
//! `assessor`, each a model of the project's agent): a launch of an executor or a reviewer takes
//! its role's, else `[agents] launch`'s model, else the board's own; `just tasks limits` prints each
//! role's and where it came from ([`Defaults::model_of`]), so an agent starting a subagent reads the
//! setting. A board launch never starts an orchestrator: with no model written for it, whoever
//! starts one chooses. The assessor ([`crate::stamps`]), whose decision is which of a few stamps
//! apply, runs with none written on the smallest model its agent offers ([`smallest`]: Claude's
//! [`CLAUDE_SMALLEST`]; for Codex the board names none, so `[agents] launch`'s model, else the
//! board's own). Only those two tables are read; the rest of the file is the Symphony's, which
//! refuses a role it does not know.
//!
//! An agent can be turned off: `[agents.launch.on]` holds a switch for each agent ([`ON`]), `false`
//! off, and none written is none off but Pi ([`PI`]), which is off unless a switch turns it on. A
//! launch, the staffing pass and a restore start no agent that is off ([`Defaults::off`],
//! `super::off`); its files stay installed, so on again is the switch alone. The launch default
//! cannot be off: a file that turns off the default it names (or, naming none, the board's own)
//! does not load ([`Defaults::parse`], [`crate::local`]), the board's store refuses the same write,
//! and where the layers disagree (a default written over an older switch) the default wins and its
//! switch does not hold ([`Defaults::overruled`]). Each switch keeps where it was written
//! ([`Switch`]), which a refusal names; Pi's, written nowhere, is [`PI_UNWRITTEN`]. The project
//! file's Pi switch also turns on what `symphony init` installs for Pi: the extension a Pi agent
//! starts with only where it is there (`super::off`).

use super::Agent;
use crate::limits::{self, Written};
use crate::on_review::MANIFEST;
use serde::Deserialize;
use std::path::Path;
use std::sync::LazyLock;
use toml::Value;

/// The roles a model is written for, in the order `tasks limits` prints them.
pub const ROLES: [&str; 4] = ["orchestrator", "executor", "reviewer", ASSESSOR];
/// The role that writes a task's needs ([`crate::stamps`]), a role in name only.
pub const ASSESSOR: &str = "assessor";
/// Claude's smallest model, the assessor's with none written.
pub const CLAUDE_SMALLEST: &str = "haiku";

/// The names of the agents a launch can start, in [`Agent::ALL`]'s order, the first the board's
/// own: each [`Agent::name`].
pub const AGENTS: [&str; Agent::COUNT] = {
    let mut names = [""; Agent::COUNT];
    let mut at = 0;
    while at < Agent::COUNT {
        names[at] = Agent::ALL[at].name();
        at += 1;
    }
    names
};
/// Pi's name ([`Agent::Pi`]), the agent whose switch, `[agents.launch.on] pi`, is off when left out
/// ([`PI_UNWRITTEN`]). In the project file it also turns on what `symphony init` installs for Pi
/// (`crates/symphony/src/init.rs`).
pub const PI: &str = Agent::Pi.name();
/// The board's model for Codex.
pub const CODEX_MODEL: &str = "gpt-6.1-sol";
/// The board's model for Claude.
pub const CLAUDE_MODEL: &str = "sonnet";
/// The board's model for Pi: Claude's, through pi-claude-bridge on the sign-in `claude` has, the
/// way to Claude a project installs for Pi ([Pi](../../../../docs/operations/PI.md)). A project
/// whose Pi reaches another provider names its model, as `provider/id`.
pub const PI_MODEL: &str = "claude-bridge/claude-sonnet-5-5";
/// The board's effort for Codex; Claude keeps its own unless the project names one.
pub const CODEX_EFFORT: &str = "xhigh";

/// The key of `[agents] launch` holding each agent's switch: `[agents.launch.on]`.
pub const ON: &str = "on";
/// The tables that lead to the switches, as the project file names them.
pub const ON_TABLES: [&str; 3] = ["agents", "launch", ON];

/// The switch of `agent` as a problem, `tasks limits` and the Settings page name it:
/// `[agents.launch.on] codex`.
pub fn switch_named(agent: &str) -> String {
    format!("[{}] {agent}", ON_TABLES.join("."))
}

/// The switch of `agent` as the board's store keys it: `agents.launch.on.codex`.
pub fn switch_key(agent: &str) -> String {
    format!("{}.{agent}", ON_TABLES.join("."))
}

/// One agent's switch as the settings in force write it: whether it is on, and where it was
/// written (`[agents.launch.on] codex, line 9` for the project file, the store's or the local
/// file's name before that for theirs).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Switch {
    pub on: bool,
    pub at: Written,
}

impl Switch {
    /// Where it was written, as a refusal names it: the project file's name before a setting it
    /// writes, the store's and the local file's as they are said.
    pub fn said(&self) -> String {
        let said = self.at.said();
        if said.starts_with('[') {
            format!("{MANIFEST} {said}")
        } else {
            said
        }
    }

    /// Whether it is Pi's switch where none is written ([`PI_UNWRITTEN`]), which is that one
    /// switch itself: off, though nobody turned it off.
    pub(crate) fn unwritten(&self) -> bool {
        std::ptr::eq(self, &*PI_UNWRITTEN)
    }
}

/// The project's `[agents] launch` and `[agents.models]`: each `None` leaves the board's own.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Defaults {
    /// The agent `[agents] launch default` names: an [`Agent`], so a word that is no agent's is
    /// refused where it is read ([`launch_agent`]) and never held for a launch to read as another.
    pub agent: Option<Agent>,
    pub model: Option<String>,
    pub effort: Option<String>,
    /// `[agents.models]`: the model each role runs on.
    pub models: Models,
    /// `[agents.launch.on]`: each agent's switch, in [`AGENTS`]' order (`on[agent]`, [`Agent`]);
    /// none where nothing writes one, which is on, but Pi's, which is off ([`PI_UNWRITTEN`]).
    pub on: [Option<Switch>; Agent::COUNT],
}

/// Pi's switch where nothing writes one: off, said as where it would be written.
pub static PI_UNWRITTEN: LazyLock<Switch> = LazyLock::new(|| Switch {
    on: false,
    at: Written {
        at: format!(
            "its switch {} written nowhere, which leaves it off",
            switch_named(PI)
        ),
        line: None,
    },
});

/// The switch of `agent` in force in `on`: the one written, else, for the one agent off where
/// none is ([`Agent::on_unwritten`], Pi), [`PI_UNWRITTEN`]; none for another agent with none
/// written, which is on.
fn in_force(on: &[Option<Switch>; Agent::COUNT], agent: Agent) -> Option<&Switch> {
    on[agent]
        .as_ref()
        .or_else(|| (!agent.on_unwritten()).then(|| &*PI_UNWRITTEN))
}

/// `[agents.models]`: the model of the project's agent each role runs on; `None` is no model
/// written for it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Models {
    pub orchestrator: Option<String>,
    pub executor: Option<String>,
    pub reviewer: Option<String>,
    pub assessor: Option<String>,
}

impl Models {
    /// The model written for `role`, one of [`ROLES`]; none for another word.
    pub fn of(&self, role: &str) -> Option<&str> {
        match role {
            "orchestrator" => self.orchestrator.as_deref(),
            "executor" => self.executor.as_deref(),
            "reviewer" => self.reviewer.as_deref(),
            ASSESSOR => self.assessor.as_deref(),
            _ => None,
        }
    }

    /// `model` written for `role`, one of [`ROLES`]; another word writes nothing.
    pub fn set(&mut self, role: &str, model: &str) {
        let slot = match role {
            "orchestrator" => &mut self.orchestrator,
            "executor" => &mut self.executor,
            "reviewer" => &mut self.reviewer,
            ASSESSOR => &mut self.assessor,
            _ => return,
        };
        *slot = Some(model.to_string());
    }
}

/// The smallest model `agent` offers, as the board names it: the assessor's with none written.
/// None for Codex, whose smallest the board does not name, and a word that is no agent's
/// ([`Agent::smallest`]).
pub fn smallest(agent: &str) -> Option<&'static str> {
    Agent::named(agent).and_then(Agent::smallest)
}

/// Where a role's model comes from ([`Defaults::model_of`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chosen {
    /// `[agents.models] ROLE`.
    Role,
    /// `[agents] launch`'s model: what a board launch starts.
    Launch,
    /// The board's own model for the agent ([`Agent::board_model`]).
    Board,
    /// The smallest the agent offers ([`smallest`]): the assessor's with none written.
    Smallest,
    /// None: whoever starts it chooses (an orchestrator, which no board launch starts).
    Starter,
}

/// What a launch starts: the agent, its model and its effort, `None` leaving the agent's own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolved {
    /// One of [`AGENTS`].
    pub agent: &'static str,
    pub model: String,
    pub effort: Option<String>,
}

impl Resolved {
    /// `claude on opus`, `codex on gpt-6.1-sol (effort xhigh)`.
    pub fn said(&self) -> String {
        match &self.effort {
            Some(effort) => format!("{} on {} (effort {effort})", self.agent, self.model),
            None => format!("{} on {}", self.agent, self.model),
        }
    }
}

#[derive(Default, Deserialize)]
struct Manifest {
    #[serde(default)]
    agents: Agents,
}

#[derive(Default, Deserialize)]
struct Agents {
    #[serde(default)]
    launch: Launch,
}

#[derive(Default, Deserialize)]
struct Launch {
    default: Option<String>,
    model: Option<String>,
    effort: Option<String>,
}

/// `[agents.models]` as written, read apart from `[agents] launch`, so a problem with either names
/// its own table.
#[derive(Default, Deserialize)]
struct ModelsManifest {
    #[serde(default)]
    agents: ModelsAgents,
}

#[derive(Default, Deserialize)]
struct ModelsAgents {
    #[serde(default)]
    models: WrittenModels,
}

#[derive(Default, Deserialize)]
struct WrittenModels {
    orchestrator: Option<String>,
    executor: Option<String>,
    reviewer: Option<String>,
    assessor: Option<String>,
}

/// A value written empty is none.
fn given(value: Option<String>) -> Option<String> {
    value.filter(|v| !v.trim().is_empty())
}

/// The setting [`agent`] judges, as the project file names it in a refusal.
pub const AGENT_KEY: &str = "[agents] launch default";

/// `written`, the agent `[agents] launch default` names, as every reader of it takes it: a launch
/// here, the local file's and the board store's reader ([`crate::local`]) and the Symphony's load
/// of the project file. None when it names none or a blank one, which leaves the board's own
/// ([`AGENTS`]' first); else one of [`AGENTS`].
///
/// # Errors
///
/// For an agent no launch starts, naming `key`, the setting as its reader names it.
pub fn agent(key: &str, written: Option<&str>) -> Result<Option<&'static str>, String> {
    Ok(launch_agent(key, written)?.map(Agent::name))
}

/// [`agent`], as the agent itself.
///
/// # Errors
///
/// As [`agent`]'s.
pub(crate) fn launch_agent(key: &str, written: Option<&str>) -> Result<Option<Agent>, String> {
    let Some(named) = written.filter(|named| !named.trim().is_empty()) else {
        return Ok(None);
    };
    match Agent::named(named) {
        Some(known) => Ok(Some(known)),
        None => Err(format!(
            "{key} {named:?} is not one of {}",
            AGENTS.join(", ")
        )),
    }
}

/// `value`, written for the key `key` of `[agents.launch.on]` and named `name` in a problem, as
/// every reader of it takes it: the place in [`AGENTS`] of the agent it switches, and whether it is
/// on. The project file's readers, the local file's and the board store's ([`crate::local`]) all
/// judge it here.
///
/// # Errors
///
/// A key that is no agent a launch starts, and a value that is no switch, naming `name`.
pub fn switch(name: &str, key: &str, value: &Value) -> Result<(usize, bool), String> {
    let Some(agent) = Agent::named(key) else {
        return Err(format!(
            "{name} is not an agent a launch starts: it is one of {}",
            AGENTS.join(", ")
        ));
    };
    Ok((agent.index(), on_off(name, value)?))
}

/// `value`, named `name` in a problem, as a switch: whether it is on.
///
/// # Errors
///
/// A value that is no switch, naming `name`.
fn on_off(name: &str, value: &Value) -> Result<bool, String> {
    match value {
        Value::Boolean(on) => Ok(*on),
        other => Err(format!(
            "{name} is {}; a switch is true (on) or false (off)",
            limits::shown(other)
        )),
    }
}

/// Why the switch `named` cannot turn off `agent`, the launch default as `chosen` says where it
/// comes from: every place that refuses it says this.
pub fn default_off(named: &str, agent: &str, chosen: &str) -> String {
    format!(
        "{named} turns off {agent}, the launch default ({chosen}), which cannot be off: pick \
         another default first"
    )
}

/// The agent `text`, a project file, names as the launch default, read alone and loosely: none
/// where it names none, one no launch starts, or the text is no TOML (its own reader says why).
pub fn written_agent(text: &str) -> Option<&'static str> {
    let file: toml::Table = toml::from_str(text).ok()?;
    let named = file
        .get("agents")?
        .get("launch")?
        .get("default")?
        .as_str()?;
    agent(AGENT_KEY, Some(named)).ok().flatten()
}

/// `[agents.launch.on]` of `text`, the project file at `path`: each switch it writes, with its
/// line. Text that is no TOML writes none (its own reader says why).
///
/// # Errors
///
/// A switch [`switch`] refuses, or an `on` that is no table, naming the file and the line.
fn switches(path: &str, text: &str) -> Result<[Option<Switch>; Agent::COUNT], String> {
    let mut on: [Option<Switch>; Agent::COUNT] = Default::default();
    let Ok(file) = toml::from_str::<toml::Table>(text) else {
        return Ok(on);
    };
    let Some(written) = (file.get("agents"))
        .and_then(|agents| agents.get("launch"))
        .and_then(|launch| launch.get(ON))
    else {
        return Ok(on);
    };
    let Value::Table(written) = written else {
        let at = Written {
            at: format!("[agents.launch] {ON}"),
            line: limits::line(text, &["agents", "launch"], ON),
        };
        return Err(format!(
            "{path}: {} is {}; it is a table of each agent's switch",
            at.named(),
            limits::shown(written)
        ));
    };
    for (key, value) in written {
        let at = Written {
            at: switch_named(key),
            line: limits::line(text, &ON_TABLES, key),
        };
        let (agent, is_on) =
            switch(&at.named(), key, value).map_err(|why| format!("{path}: {why}"))?;
        on[agent] = Some(Switch { on: is_on, at });
    }
    Ok(on)
}

impl Defaults {
    /// The `[agents] launch` of the manifest at `root`, with the local file beside it over it
    /// ([`crate::local`]): the board's own when the file, the table or a key is missing. A file
    /// that does not parse, or a `default` that is no agent a launch starts, is an error naming
    /// the file.
    pub fn configured(root: &Path) -> Result<Defaults, String> {
        Self::configured_with(root, &crate::settings::Stored::default())
    }

    /// As [`Defaults::configured`], with what the board's store holds (`stored`,
    /// [`crate::Store::stored`]) over the committed settings and under the local file: the order
    /// every setting is read in ([`crate::settings`]).
    pub fn configured_with(
        root: &Path,
        stored: &crate::settings::Stored,
    ) -> Result<Defaults, String> {
        let path = root.join(MANIFEST);
        let committed = match std::fs::read_to_string(&path) {
            Ok(text) => Self::parse(&path.display().to_string(), &text),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Defaults::default()),
            Err(error) => Err(format!("cannot read {}: {error}", path.display())),
        }?;
        // A local file that is refused is read by nobody, and said where the limits are read
        // ([`crate::limits::read_at`]), on every command.
        let committed = committed.over_stored(stored);
        Ok(match crate::local::beside(&path) {
            Ok(Some(local)) => committed.over(&local),
            _ => committed,
        })
    }

    /// These, the committed settings, with what the board's store holds in force in their place,
    /// each switch named as the store's.
    pub fn over_stored(self, stored: &crate::settings::Stored) -> Defaults {
        self.over_held(&stored.held, &|agent| {
            crate::settings::Stored::written(&switch_key(agent))
        })
    }

    /// These, the committed settings, with what the local file `local` writes in their place
    /// ([`crate::local::Local::over`]); a value it writes empty is none, as in the project file. A
    /// switch it writes is named with that file and its line.
    pub fn over(self, local: &crate::local::Local) -> Defaults {
        self.over_held(local, &|agent| {
            local.written(&switch_named(agent), &ON_TABLES, agent)
        })
    }

    /// These with what `held` writes in their place, a switch it writes said to be written `at`.
    fn over_held(mut self, held: &crate::local::Local, at: &dyn Fn(&str) -> Written) -> Defaults {
        for agent in Agent::ALL {
            if let Some(on) = held.on[agent] {
                self.on[agent] = Some(Switch {
                    on,
                    at: at(agent.name()),
                });
            }
        }
        let mut named = self.agent.map(|agent| agent.name().to_string());
        let models = &mut self.models;
        held.over(
            [&mut named, &mut self.model, &mut self.effort],
            [
                &mut models.orchestrator,
                &mut models.executor,
                &mut models.reviewer,
                &mut models.assessor,
            ],
        );
        // The agent written there is one [`launch_agent`] takes, as its reader checked: one it
        // refuses is never read, and the layer under it holds, as a refused file or entry's does.
        if let Ok(agent) = launch_agent(AGENT_KEY, named.as_deref()) {
            self.agent = agent;
        }
        for value in [
            &mut self.model,
            &mut self.effort,
            &mut models.orchestrator,
            &mut models.executor,
            &mut models.reviewer,
            &mut models.assessor,
        ] {
            *value = given(value.take());
        }
        self
    }

    /// `text`, the manifest at `path`, as [`Defaults::configured`] reads it: what the Symphony's
    /// load and lint of the project file refuse it for too.
    ///
    /// # Errors
    ///
    /// Text that is no TOML, a launch default no launch starts, a switch that is no agent's or no
    /// switch, and one turning off the default the file names (or, naming none, the board's own),
    /// each naming `path`.
    pub fn parse(path: &str, text: &str) -> Result<Defaults, String> {
        let manifest: Manifest =
            toml::from_str(text).map_err(|error| format!("{path}: [agents] launch: {error}"))?;
        let launch = manifest.agents.launch;
        let agent = launch_agent(AGENT_KEY, launch.default.as_deref())
            .map_err(|why| format!("{path}: {why}"))?;
        let written: ModelsManifest =
            toml::from_str(text).map_err(|error| format!("{path}: [agents.models]: {error}"))?;
        let models = written.agents.models;
        let on = switches(path, text)?;
        let own = agent.unwrap_or(Agent::BOARDS);
        if let Some(switch) = in_force(&on, own).filter(|switch| !switch.on) {
            let chosen = match agent {
                Some(_) => limits::Written {
                    at: AGENT_KEY.into(),
                    line: limits::line(text, &["agents", "launch"], "default"),
                }
                .said(),
                None => "the board's own".into(),
            };
            if switch.unwritten() {
                return Err(format!(
                    "{path}: {own} is the launch default ({chosen}), which cannot be off, and no \
                     {} is written, which leaves it off: turn it on ({own} = true) or pick \
                     another default",
                    switch_named(own.name())
                ));
            }
            return Err(format!(
                "{path}: {}",
                default_off(&switch.at.named(), own.name(), &chosen)
            ));
        }
        Ok(Defaults {
            agent,
            model: given(launch.model),
            effort: given(launch.effort),
            models: Models {
                orchestrator: given(models.orchestrator),
                executor: given(models.executor),
                reviewer: given(models.reviewer),
                assessor: given(models.assessor),
            },
            on,
        })
    }

    /// The launch default's name: the agent written, else the board's own ([`AGENTS`]' first).
    pub fn default_agent(&self) -> &'static str {
        self.launch_default().name()
    }

    /// The launch default: the agent written, else the board's own ([`Agent::BOARDS`]), which only
    /// none written leaves.
    pub fn launch_default(&self) -> Agent {
        self.agent.unwrap_or(Agent::BOARDS)
    }

    /// The switch that turns the agent named `agent` off, where one does
    /// ([`Defaults::switched_off`]): none for a word that is no agent's.
    pub fn off(&self, agent: &str) -> Option<&Switch> {
        self.switched_off(Agent::named(agent)?)
    }

    /// The switch that turns `agent` off, where one does: none for an agent on, one no switch is
    /// written for, and the launch default, which wins over its switch ([`Defaults::overruled`]).
    pub fn switched_off(&self, agent: Agent) -> Option<&Switch> {
        if agent == self.launch_default() {
            return None;
        }
        in_force(&self.on, agent).filter(|switch| !switch.on)
    }

    /// The switch in force that would turn off the launch default, where the layers disagree (a
    /// default written over an older switch, in another place): it does not hold, the default
    /// winning, and `tasks limits` and the Settings page say so in these words.
    pub fn overruled(&self) -> Option<String> {
        let own = self.launch_default();
        let switch = in_force(&self.on, own).filter(|switch| !switch.on)?;
        if switch.unwritten() {
            return Some(format!(
                "{own} is off where no {} is written, which does not hold: {own} is the launch \
                 default, which wins",
                switch_named(own.name())
            ));
        }
        Some(format!(
            "{} turns off {own} ({}), which does not hold: {own} is the launch default, which \
             wins; pick another default to turn it off",
            switch_named(own.name()),
            switch.said()
        ))
    }

    /// `[agents] launch`'s `default`, `model` and `effort` as these hold them, in
    /// [`crate::local::LAUNCH`]'s order: what `tasks limits` says a stored one stands over.
    pub(crate) fn launch(&self) -> [Option<&str>; 3] {
        [
            self.agent.map(Agent::name),
            self.model.as_deref(),
            self.effort.as_deref(),
        ]
    }

    /// Whether the project names any of the three.
    fn named(&self) -> bool {
        self.agent.is_some() || self.model.is_some() || self.effort.is_some()
    }

    /// What a launch asking for `kind` (`--kind`: `codex`, `pi`, or Claude for `claude`, `worker`
    /// and `reviewer`) and `model` (`--model`; empty is none) starts here. A kind that is no
    /// agent's is refused before (`--kind`'s choices, [`super::launch`]), and leaves the project's
    /// own here.
    pub fn resolve(&self, kind: Option<&str>, model: Option<&str>) -> Resolved {
        self.resolve_as(None, kind, model)
    }

    /// [`Defaults::resolve`] for a launch taking `role` on its task: the model `[agents.models]`
    /// writes for the role, when the launch starts the project's agent and its caller names none,
    /// else, for an assessor, the smallest its agent offers ([`smallest`]), else `[agents]
    /// launch`'s, else the board's own.
    pub fn resolve_as(
        &self,
        role: Option<&str>,
        kind: Option<&str>,
        model: Option<&str>,
    ) -> Resolved {
        let own = self.launch_default();
        let agent = kind.and_then(Agent::of_kind).unwrap_or(own);
        let ours = agent == own;
        let role_model = role
            .and_then(|role| self.models.of(role))
            .map(str::to_string);
        let model = model
            .filter(|m| !m.trim().is_empty())
            .map(str::to_string)
            .or_else(|| role_model.filter(|_| ours))
            .or_else(|| {
                (role == Some(ASSESSOR))
                    .then(|| agent.smallest().map(str::to_string))
                    .flatten()
            })
            .or_else(|| self.model.clone().filter(|_| ours))
            .unwrap_or_else(|| agent.board_model().to_string());
        let effort = self
            .effort
            .clone()
            .filter(|_| ours)
            .or_else(|| agent.board_effort().map(str::to_string));
        Resolved {
            agent: agent.name(),
            model,
            effort,
        }
    }

    /// The project's agent, the model `role` (one of [`ROLES`]) runs on with it, and where that
    /// comes from: `[agents.models] ROLE`; else, for an assessor, the smallest the agent offers
    /// ([`smallest`]); else, for an executor, a reviewer or an assessor, `[agents] launch`'s model,
    /// then the board's own; for an orchestrator, none, as whoever starts one chooses. What `just
    /// tasks limits` prints, and an agent starting a subagent passes.
    pub fn model_of(&self, role: &str) -> (&'static str, Option<String>, Chosen) {
        let own = self.launch_default();
        let agent = own.name();
        if let Some(model) = self.models.of(role) {
            return (agent, Some(model.to_string()), Chosen::Role);
        }
        if role == ROLES[0] {
            return (agent, None, Chosen::Starter);
        }
        if let Some(model) = own.smallest().filter(|_| role == ASSESSOR) {
            return (agent, Some(model.to_string()), Chosen::Smallest);
        }
        match &self.model {
            Some(model) => (agent, Some(model.clone()), Chosen::Launch),
            None => (agent, Some(own.board_model().to_string()), Chosen::Board),
        }
    }

    /// What `launch --help` says a bare launch in the project at `root` starts, and where that
    /// comes from, then each agent turned off, which no launch starts.
    pub fn said_at(root: &Path) -> String {
        let path = root.join(MANIFEST);
        let defaults = match Self::configured(root) {
            Ok(defaults) => defaults,
            Err(problem) => return format!("here a launch is refused: {problem}\n"),
        };
        let mut said = if defaults.named() {
            format!(
                "here a bare launch starts {}, from [agents] launch in {}\n",
                defaults.resolve(None, None).said(),
                path.display()
            )
        } else {
            format!(
                "here a bare launch starts {}, the board's own: no [agents] launch in {}\n",
                defaults.resolve(None, None).said(),
                path.display()
            )
        };
        for agent in Agent::ALL {
            // Pi off where nothing turns it on is how a project starts, and goes unsaid.
            if let Some(switch) = defaults.switched_off(agent).filter(|s| !s.unwritten()) {
                said.push_str(&format!(
                    "{agent} is turned off ({}): a launch of it is refused\n",
                    switch.said()
                ));
            }
        }
        said
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(text: &str) -> Defaults {
        Defaults::parse("symphony.toml", text).unwrap()
    }

    fn resolved(agent: &'static str, model: &str, effort: Option<&str>) -> Resolved {
        Resolved {
            agent,
            model: model.into(),
            effort: effort.map(str::to_string),
        }
    }

    #[test]
    fn the_table_names_each_default_or_leaves_the_boards_own() {
        for (text, expected) in [
            ("", Defaults::default()),
            ("[project]\nname = \"x\"\n", Defaults::default()),
            ("[agents]\npanes = \"hc\"\n", Defaults::default()),
            (
                "[agents]\nlaunch = { default = \"\", model = \" \", effort = \"\" }\n",
                Defaults::default(),
            ),
            (
                "[agents]\npanes = \"hc\"\nlaunch = { default = \"claude\", model = \"opus\" }\n",
                Defaults {
                    agent: Some(Agent::Claude),
                    model: Some("opus".into()),
                    effort: None,
                    models: Models::default(),
                    on: Default::default(),
                },
            ),
            (
                "[agents.launch]\ndefault = \"codex\"\neffort = \"high\"\nother = 1\n",
                Defaults {
                    agent: Some(Agent::Codex),
                    model: None,
                    effort: Some("high".into()),
                    models: Models::default(),
                    on: Default::default(),
                },
            ),
        ] {
            assert_eq!(parsed(text), expected, "{text}");
        }
    }

    #[test]
    fn the_launch_agent_is_one_of_the_agents_none_unwritten_or_blank_and_any_other_refused() {
        assert_eq!(agent(AGENT_KEY, None), Ok(None));
        for blank in ["", " ", "\t"] {
            assert_eq!(agent(AGENT_KEY, Some(blank)), Ok(None), "{blank:?}");
        }
        for known in AGENTS {
            assert_eq!(agent(AGENT_KEY, Some(known)), Ok(Some(known)));
        }
        for unknown in ["gemini", "Claude", " codex", "codex ", "claude-code"] {
            assert_eq!(
                agent(AGENT_KEY, Some(unknown)),
                Err(format!(
                    "[agents] launch default {unknown:?} is not one of codex, claude, pi"
                )),
                "{unknown:?}"
            );
        }
        // The setting is named as its reader names it.
        assert_eq!(
            agent("[agents.launch] default (line 2)", Some("gemini")),
            Err(
                "[agents.launch] default (line 2) \"gemini\" is not one of codex, claude, pi"
                    .into()
            )
        );
    }

    #[test]
    fn an_unknown_agent_or_a_broken_file_is_an_error_naming_the_file() {
        assert_eq!(
            Defaults::parse(
                "/r/symphony.toml",
                "[agents.launch]\ndefault = \"gemini\"\n"
            ),
            Err(
                "/r/symphony.toml: [agents] launch default \"gemini\" is not one of codex, claude, pi"
                    .into()
            )
        );
        for text in ["[agents.launch]\nmodel = 4\n", "[agents\n"] {
            let problem = Defaults::parse("/r/symphony.toml", text).unwrap_err();
            assert!(
                problem.starts_with("/r/symphony.toml: [agents] launch: "),
                "{problem}"
            );
        }
    }

    #[test]
    fn a_project_naming_nothing_starts_the_boards_own_agent_and_model() {
        let none = Defaults::default();
        for (kind, model, expected) in [
            (
                None,
                None,
                resolved("codex", CODEX_MODEL, Some(CODEX_EFFORT)),
            ),
            (
                Some("codex"),
                None,
                resolved("codex", CODEX_MODEL, Some("xhigh")),
            ),
            (Some("claude"), None, resolved("claude", CLAUDE_MODEL, None)),
            (Some("worker"), None, resolved("claude", "sonnet", None)),
            (
                Some("reviewer"),
                Some("opus"),
                resolved("claude", "opus", None),
            ),
            (None, Some("m"), resolved("codex", "m", Some("xhigh"))),
            (
                None,
                Some(""),
                resolved("codex", CODEX_MODEL, Some("xhigh")),
            ),
        ] {
            assert_eq!(none.resolve(kind, model), expected, "{kind:?} {model:?}");
        }
    }

    #[test]
    fn the_projects_agent_model_and_effort_win_over_the_boards_and_flags_over_both() {
        let claude = Defaults {
            agent: Some(Agent::Claude),
            model: Some("opus".into()),
            effort: Some("high".into()),
            ..Defaults::default()
        };
        for (kind, model, expected) in [
            (None, None, resolved("claude", "opus", Some("high"))),
            (
                Some("claude"),
                None,
                resolved("claude", "opus", Some("high")),
            ),
            (
                Some("reviewer"),
                None,
                resolved("claude", "opus", Some("high")),
            ),
            (
                None,
                Some("sonnet"),
                resolved("claude", "sonnet", Some("high")),
            ),
            // Another agent never takes the project's model or effort: they are Claude's.
            (
                Some("codex"),
                None,
                resolved("codex", CODEX_MODEL, Some("xhigh")),
            ),
            (
                Some("codex"),
                Some("m"),
                resolved("codex", "m", Some("xhigh")),
            ),
        ] {
            assert_eq!(claude.resolve(kind, model), expected, "{kind:?} {model:?}");
        }
    }

    #[test]
    fn a_model_or_effort_without_an_agent_goes_with_the_boards_agent() {
        let codex = parsed("[agents.launch]\nmodel = \"gpt-x\"\neffort = \"medium\"\n");
        assert_eq!(
            codex.resolve(None, None),
            resolved("codex", "gpt-x", Some("medium"))
        );
        assert_eq!(
            codex.resolve(Some("claude"), None),
            resolved("claude", CLAUDE_MODEL, None)
        );
        let agent_only = parsed("[agents.launch]\ndefault = \"claude\"\n");
        assert_eq!(
            agent_only.resolve(None, None),
            resolved("claude", CLAUDE_MODEL, None)
        );
    }

    #[test]
    fn a_resolved_launch_is_said_with_its_effort_when_it_has_one() {
        assert_eq!(resolved("claude", "opus", None).said(), "claude on opus");
        assert_eq!(
            resolved("codex", "gpt-6.1-sol", Some("xhigh")).said(),
            "codex on gpt-6.1-sol (effort xhigh)"
        );
    }

    #[test]
    fn the_help_says_what_a_bare_launch_starts_and_where_that_comes_from() {
        let dir = std::env::temp_dir().join(format!("launch-defaults-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(MANIFEST).display().to_string();
        assert_eq!(
            Defaults::said_at(&dir),
            format!(
                "here a bare launch starts codex on gpt-6.1-sol (effort xhigh), the board's own: \
                 no [agents] launch in {path}\n"
            )
        );
        std::fs::write(
            dir.join(MANIFEST),
            "[agents]\nlaunch = { default = \"claude\", model = \"opus\" }\n",
        )
        .unwrap();
        assert_eq!(
            Defaults::said_at(&dir),
            format!("here a bare launch starts claude on opus, from [agents] launch in {path}\n")
        );
        // A file there that cannot be read is no file missing.
        let unreadable = dir.join("unreadable");
        std::fs::create_dir_all(unreadable.join(MANIFEST)).unwrap();
        let problem = Defaults::configured(&unreadable).unwrap_err();
        assert!(
            problem.starts_with(&format!(
                "cannot read {}: ",
                unreadable.join(MANIFEST).display()
            )),
            "{problem}"
        );
        std::fs::write(dir.join(MANIFEST), "[agents.launch]\ndefault = \"x\"\n").unwrap();
        assert_eq!(
            Defaults::said_at(&dir),
            format!(
                "here a launch is refused: {path}: [agents] launch default \"x\" is not one of \
                 codex, claude, pi\n"
            )
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_models_table_names_each_roles_model_and_an_empty_one_is_none() {
        assert_eq!(parsed("").models, Models::default());
        let models = parsed(
            "[agents.models]\norchestrator = \"fable\"\nexecutor = \"opus\"\nreviewer = \" \"\nassessor = \"haiku-x\"\nother = \"x\"\n",
        )
        .models;
        assert_eq!(
            models,
            Models {
                orchestrator: Some("fable".into()),
                executor: Some("opus".into()),
                reviewer: None,
                assessor: Some("haiku-x".into()),
            }
        );
        assert_eq!(models.of("executor"), Some("opus"));
        assert_eq!(models.of("reviewer"), None);
        assert_eq!(models.of("assessor"), Some("haiku-x"));
        assert_eq!(models.of("worker"), None, "no role of that name");
        let problem =
            Defaults::parse("/r/symphony.toml", "[agents.models]\nexecutor = 4\n").unwrap_err();
        assert!(
            problem.starts_with("/r/symphony.toml: [agents.models]: "),
            "{problem}"
        );
    }

    #[test]
    fn a_launch_takes_its_roles_model_then_the_launch_model_then_the_boards() {
        let project = parsed(
            "[agents]\nlaunch = { default = \"claude\", model = \"opus\" }\n[agents.models]\nexecutor = \"fable\"\n",
        );
        for (role, kind, model, expected) in [
            (
                Some("executor"),
                None,
                None,
                resolved("claude", "fable", None),
            ),
            (
                Some("reviewer"),
                None,
                None,
                resolved("claude", "opus", None),
            ),
            (None, None, None, resolved("claude", "opus", None)),
            (
                Some("executor"),
                None,
                Some("sonnet"),
                resolved("claude", "sonnet", None),
            ),
            (
                Some("executor"),
                Some("worker"),
                None,
                resolved("claude", "fable", None),
            ),
            // Another agent never takes the project's role model: it is the project's agent's.
            (
                Some("executor"),
                Some("codex"),
                None,
                resolved("codex", CODEX_MODEL, Some(CODEX_EFFORT)),
            ),
        ] {
            assert_eq!(
                project.resolve_as(role, kind, model),
                expected,
                "{role:?} {kind:?} {model:?}"
            );
        }
        // No model written for the role nor the launch: the board's own.
        let bare = parsed("[agents.models]\nreviewer = \"gpt-x\"\n");
        assert_eq!(
            bare.resolve_as(Some("executor"), None, None),
            resolved("codex", CODEX_MODEL, Some(CODEX_EFFORT))
        );
        assert_eq!(
            bare.resolve_as(Some("reviewer"), None, None),
            resolved("codex", "gpt-x", Some(CODEX_EFFORT))
        );
    }

    #[test]
    fn each_roles_model_is_said_with_where_it_comes_from() {
        let project = parsed(
            "[agents]\nlaunch = { default = \"claude\", model = \"opus\" }\n[agents.models]\nreviewer = \"sonnet\"\n",
        );
        assert_eq!(
            project.model_of("orchestrator"),
            ("claude", None, Chosen::Starter)
        );
        assert_eq!(
            project.model_of("executor"),
            ("claude", Some("opus".into()), Chosen::Launch)
        );
        assert_eq!(
            project.model_of("reviewer"),
            ("claude", Some("sonnet".into()), Chosen::Role)
        );
        let none = Defaults::default();
        assert_eq!(
            none.model_of("executor"),
            ("codex", Some(CODEX_MODEL.into()), Chosen::Board)
        );
        let claude = parsed(
            "[agents.launch]\ndefault = \"claude\"\n[agents.models]\norchestrator = \"fable\"\n",
        );
        assert_eq!(
            claude.model_of("reviewer"),
            ("claude", Some(CLAUDE_MODEL.into()), Chosen::Board)
        );
        assert_eq!(
            claude.model_of("orchestrator"),
            ("claude", Some("fable".into()), Chosen::Role)
        );
    }

    #[test]
    fn the_assessor_runs_on_the_smallest_model_its_agent_offers_unless_one_is_written() {
        // Claude's smallest, over [agents] launch's model, which an executor or a reviewer takes.
        let claude = parsed("[agents]\nlaunch = { default = \"claude\", model = \"opus\" }\n");
        assert_eq!(
            claude.model_of("assessor"),
            ("claude", Some(CLAUDE_SMALLEST.into()), Chosen::Smallest)
        );
        assert_eq!(
            claude.resolve_as(Some("assessor"), None, None),
            resolved("claude", CLAUDE_SMALLEST, None)
        );
        assert_eq!(
            claude.resolve_as(Some("reviewer"), None, None),
            resolved("claude", "opus", None)
        );
        // Written for the role, it wins; a model the caller names wins over both.
        let written = parsed(
            "[agents]\nlaunch = { default = \"claude\" }\n[agents.models]\nassessor = \"sonnet\"\n",
        );
        assert_eq!(
            written.model_of("assessor"),
            ("claude", Some("sonnet".into()), Chosen::Role)
        );
        assert_eq!(
            written.resolve_as(Some("assessor"), None, Some("opus")),
            resolved("claude", "opus", None)
        );
        // Codex's smallest the board does not name: [agents] launch's model, else the board's own.
        assert_eq!(smallest("codex"), None);
        assert_eq!(
            Defaults::default().model_of("assessor"),
            ("codex", Some(CODEX_MODEL.into()), Chosen::Board)
        );
        let codex = parsed("[agents.launch]\nmodel = \"gpt-x\"\n");
        assert_eq!(
            codex.model_of("assessor"),
            ("codex", Some("gpt-x".into()), Chosen::Launch)
        );
        assert_eq!(
            codex.resolve_as(Some("assessor"), None, None),
            resolved("codex", "gpt-x", Some(CODEX_EFFORT))
        );
        // A Codex project's assessor started on Claude runs on Claude's smallest.
        assert_eq!(
            codex.resolve_as(Some("assessor"), Some("claude"), None),
            resolved("claude", CLAUDE_SMALLEST, None)
        );
    }

    fn switched(on: bool, at: &str, line: Option<usize>) -> Option<Switch> {
        Some(Switch {
            on,
            at: limits::Written {
                at: at.into(),
                line,
            },
        })
    }

    #[test]
    fn no_switch_written_is_every_agent_on_but_pi() {
        for text in [
            "",
            "[agents.launch]
default = \"claude\"\n",
            "[agents.launch.on]\n",
        ] {
            let defaults = parsed(text);
            assert_eq!(defaults.on, [None, None, None], "{text}");
            for agent in ["codex", "claude"] {
                assert_eq!(defaults.off(agent), None, "{text} {agent}");
            }
            assert_eq!(defaults.off(PI), Some(&*PI_UNWRITTEN), "{text}");
            assert_eq!(defaults.overruled(), None, "{text}");
        }
    }

    #[test]
    fn each_switch_is_read_with_its_line_and_an_agent_turned_off_is_off() {
        let defaults = parsed(
            "[agents.launch]\ndefault = \"claude\"\n\n[agents.launch.on]\ncodex = false\nclaude = true\n",
        );
        assert_eq!(
            defaults.on,
            [
                switched(false, "[agents.launch.on] codex", Some(5)),
                switched(true, "[agents.launch.on] claude", Some(6)),
                None,
            ]
        );
        let off = defaults.off("codex").unwrap();
        assert_eq!(off.said(), "symphony.toml [agents.launch.on] codex, line 5");
        assert_eq!(defaults.off("claude"), None);
        assert_eq!(defaults.off("gemini"), None, "no such agent");
        // Written inline, the same.
        let inline =
            parsed("[agents]\nlaunch = { default = \"claude\", on = { codex = false } }\n");
        assert_eq!(
            inline.on[0],
            switched(false, "[agents.launch.on] codex", Some(2))
        );
    }

    #[test]
    fn a_file_that_turns_off_its_own_default_does_not_load_saying_to_pick_another_first() {
        for (text, problem) in [
            (
                "[agents.launch.on]\ncodex = false\n",
                "/r/symphony.toml: [agents.launch.on] codex (line 2) turns off codex, the launch \
                 default (the board's own), which cannot be off: pick another default first",
            ),
            (
                "[agents.launch]\ndefault = \"claude\"\n[agents.launch.on]\nclaude = false\n",
                "/r/symphony.toml: [agents.launch.on] claude (line 4) turns off claude, the launch \
                 default ([agents] launch default, line 2), which cannot be off: pick another \
                 default first",
            ),
        ] {
            assert_eq!(
                Defaults::parse("/r/symphony.toml", text),
                Err(problem.to_string()),
                "{text}"
            );
        }
        // The other agent, turned off, and the default turned on: it loads.
        assert!(
            Defaults::parse(
                "/r/symphony.toml",
                "[agents.launch.on]\ncodex = true\nclaude = false\n"
            )
            .is_ok()
        );
    }

    #[test]
    fn a_switch_that_is_no_agent_or_no_switch_is_refused_with_its_line() {
        for (text, problem) in [
            (
                "[agents.launch.on]\ngemini = false\n",
                "/r/symphony.toml: [agents.launch.on] gemini (line 2) is not an agent a launch \
                 starts: it is one of codex, claude, pi",
            ),
            (
                "[agents.launch.on]\ncodex = \"off\"\n",
                "/r/symphony.toml: [agents.launch.on] codex (line 2) is \"off\"; a switch is true \
                 (on) or false (off)",
            ),
            (
                "[agents.launch]\non = \"codex\"\n",
                "/r/symphony.toml: [agents.launch] on (line 2) is \"codex\"; it is a table of each \
                 agent's switch",
            ),
        ] {
            assert_eq!(
                Defaults::parse("/r/symphony.toml", text),
                Err(problem.to_string()),
                "{text}"
            );
        }
    }

    #[test]
    fn pi_is_off_until_its_switch_turns_it_on_and_its_switch_is_read_as_the_others_are() {
        let unwritten = parsed("[agents.launch.on]\nclaude = true\n");
        let off = unwritten.off(PI).unwrap();
        assert_eq!(
            off.said(),
            "its switch [agents.launch.on] pi written nowhere, which leaves it off"
        );
        let on = parsed("[agents.launch.on]\npi = true\n");
        assert_eq!(on.on[2], switched(true, "[agents.launch.on] pi", Some(2)));
        assert_eq!(on.off(PI), None);
        let written_off = parsed("[agents.launch.on]\npi = false\nclaude = false\n");
        assert_eq!(
            written_off.off(PI).map(Switch::said).as_deref(),
            Some("symphony.toml [agents.launch.on] pi, line 2")
        );
        assert_eq!(
            written_off.off("claude").map(Switch::said).as_deref(),
            Some("symphony.toml [agents.launch.on] claude, line 3")
        );
        assert_eq!(
            Defaults::parse("/r/symphony.toml", "[agents.launch.on]\npi = \"on\"\n"),
            Err(
                "/r/symphony.toml: [agents.launch.on] pi (line 2) is \"on\"; a switch is true \
                 (on) or false (off)"
                    .to_string()
            )
        );
        // The places that keep the other agents' switches keep Pi's, third.
        assert_eq!(
            switch("[agents.launch.on] pi", PI, &Value::Boolean(true)),
            Ok((2, true))
        );
    }

    #[test]
    fn pi_is_the_launch_default_only_where_its_switch_turns_it_on() {
        let on = parsed("[agents.launch]\ndefault = \"pi\"\n[agents.launch.on]\npi = true\n");
        assert_eq!(on.default_agent(), PI);
        assert_eq!(on.off(PI), None);
        assert_eq!(on.overruled(), None);
        for (text, problem) in [
            (
                "[agents.launch]\ndefault = \"pi\"\n",
                "/r/symphony.toml: pi is the launch default ([agents] launch default, line 2), \
                 which cannot be off, and no [agents.launch.on] pi is written, which leaves it \
                 off: turn it on (pi = true) or pick another default",
            ),
            (
                "[agents.launch]\ndefault = \"pi\"\n[agents.launch.on]\npi = false\n",
                "/r/symphony.toml: [agents.launch.on] pi (line 4) turns off pi, the launch default \
                 ([agents] launch default, line 2), which cannot be off: pick another default \
                 first",
            ),
        ] {
            assert_eq!(
                Defaults::parse("/r/symphony.toml", text),
                Err(problem.to_string()),
                "{text}"
            );
        }
        // A default another place writes over a project that turns no Pi on: the default wins.
        let mut layered = parsed("");
        layered.agent = Some(Agent::Pi);
        assert_eq!(layered.off(PI), None);
        assert_eq!(
            layered.overruled().as_deref(),
            Some(
                "pi is off where no [agents.launch.on] pi is written, which does not hold: pi is \
                 the launch default, which wins"
            )
        );
    }

    #[test]
    fn only_pis_switch_written_nowhere_is_unwritten_and_a_copy_of_it_is_not() {
        assert!(PI_UNWRITTEN.unwritten());
        assert!(parsed("").off(PI).is_some_and(Switch::unwritten));
        // The same words written somewhere are a switch someone wrote.
        let copy = Switch {
            on: PI_UNWRITTEN.on,
            at: PI_UNWRITTEN.at.clone(),
        };
        assert!(!copy.unwritten());
        let written = parsed("[agents.launch.on]\npi = false\n");
        assert!(!written.off(PI).unwrap().unwritten());
    }

    #[test]
    fn a_kind_names_its_agent_and_a_word_that_is_none_names_none() {
        for (kind, agent) in [
            ("claude", Some("claude")),
            ("worker", Some("claude")),
            ("reviewer", Some("claude")),
            ("codex", Some("codex")),
            ("pi", Some(PI)),
            ("gemini", None),
            ("orchestrator", None),
            ("", None),
            ("Claude", None),
        ] {
            assert_eq!(Agent::of_kind(kind).map(Agent::name), agent, "{kind:?}");
        }
        // Every agent a launch starts is named by its own word.
        for agent in AGENTS {
            assert_eq!(Agent::of_kind(agent).map(Agent::name), Some(agent));
        }
    }

    #[test]
    fn a_pi_launch_takes_its_model_and_effort_as_the_others_do_and_the_board_names_its_own() {
        let claude = parsed(
            "[agents]\nlaunch = { default = \"claude\", model = \"opus\" }\n[agents.models]\nexecutor = \"fable\"\n",
        );
        assert_eq!(
            claude.resolve_as(Some("executor"), Some(PI), None),
            resolved(PI, PI_MODEL, None),
            "another agent's models are not Pi's"
        );
        assert_eq!(
            claude.resolve_as(Some("executor"), Some(PI), Some("openai/gpt-x")),
            resolved(PI, "openai/gpt-x", None)
        );
        assert_eq!(
            claude.resolve_as(Some("assessor"), Some(PI), None),
            resolved(PI, PI_MODEL, None),
            "the board names no smallest of Pi's"
        );
        let pi = parsed(
            "[agents.launch]\ndefault = \"pi\"\nmodel = \"claude-bridge/claude-opus-5-5\"\neffort = \"high\"\n\
             [agents.launch.on]\npi = true\n[agents.models]\nreviewer = \"claude-bridge/claude-fable-5-2\"\n",
        );
        assert_eq!(
            pi.resolve_as(Some("executor"), None, None),
            resolved(PI, "claude-bridge/claude-opus-5-5", Some("high"))
        );
        assert_eq!(
            pi.resolve_as(Some("reviewer"), None, None),
            resolved(PI, "claude-bridge/claude-fable-5-2", Some("high"))
        );
        assert_eq!(
            pi.model_of("assessor"),
            (
                PI,
                Some("claude-bridge/claude-opus-5-5".into()),
                Chosen::Launch
            )
        );
        assert_eq!(
            pi.resolve_as(Some("executor"), Some("claude"), None),
            resolved("claude", CLAUDE_MODEL, None)
        );
        assert_eq!(smallest(PI), None);
        // A kind that names no agent leaves the project's own here: the launch refuses it first.
        assert_eq!(pi.resolve(Some("gemini"), None).agent, PI);
    }

    #[test]
    fn the_help_says_pi_off_only_where_a_switch_turns_it_off() {
        let dir = std::env::temp_dir().join(format!("launch-defaults-pi-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join(MANIFEST),
            "[agents.launch]\ndefault = \"claude\"\n",
        )
        .unwrap();
        assert!(!Defaults::said_at(&dir).contains("pi is turned off"));
        std::fs::write(
            dir.join(MANIFEST),
            "[agents.launch]\ndefault = \"claude\"\n[agents.launch.on]\npi = false\n",
        )
        .unwrap();
        assert!(Defaults::said_at(&dir).ends_with(
            "pi is turned off (symphony.toml [agents.launch.on] pi, line 4): a launch of it is \
             refused\n"
        ));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn where_the_layers_disagree_the_default_wins_and_its_switch_does_not_hold() {
        // A default written over a switch an older place turned off.
        let mut defaults = parsed("[agents.launch]\ndefault = \"codex\"\n");
        defaults.on[0] = switched(false, "the board's store [agents.launch.on] codex", None);
        assert_eq!(defaults.off("codex"), None, "the default starts");
        assert_eq!(
            defaults.overruled().as_deref(),
            Some(
                "[agents.launch.on] codex turns off codex (the board's store [agents.launch.on] \
                 codex), which does not hold: codex is the launch default, which wins; pick \
                 another default to turn it off"
            )
        );
        // The other agent turned off holds.
        defaults.agent = Some(Agent::Claude);
        assert_eq!(defaults.overruled(), None);
        assert_eq!(
            defaults.off("codex").map(Switch::said).as_deref(),
            Some("the board's store [agents.launch.on] codex")
        );
    }

    #[test]
    fn the_store_and_the_local_file_write_switches_over_the_committed_ones_named_by_their_place() {
        let committed =
            parsed("[agents.launch]\ndefault = \"claude\"\n[agents.launch.on]\ncodex = false\n");
        let mut held = crate::local::Local::default();
        held.on = [Some(true), None, None];
        let stored = crate::settings::Stored {
            held,
            keys: vec!["agents.launch.on.codex".into()],
            problems: Vec::new(),
        };
        let over = committed.clone().over_stored(&stored);
        assert_eq!(
            over.on[0],
            switched(true, "the board's store [agents.launch.on] codex", None),
            "on again is the switch alone"
        );
        assert_eq!(over.off("codex"), None);
        let local = crate::local::parse(
            Path::new("/r/symphony.local.toml"),
            "[agents.launch.on]\ncodex = false\n",
        )
        .unwrap();
        let over = over.over(&local);
        assert_eq!(
            over.off("codex").map(Switch::said).as_deref(),
            Some("symphony.local.toml [agents.launch.on] codex, line 2")
        );
        assert_eq!(over.on[1], None, "a switch left out keeps what it was");
    }

    #[test]
    fn the_help_names_each_agent_turned_off() {
        let dir = std::env::temp_dir().join(format!("launch-defaults-off-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join(MANIFEST),
            "[agents.launch]\ndefault = \"claude\"\n[agents.launch.on]\ncodex = false\n",
        )
        .unwrap();
        let path = dir.join(MANIFEST).display().to_string();
        assert_eq!(
            Defaults::said_at(&dir),
            format!(
                "here a bare launch starts claude on sonnet, from [agents] launch in {path}\ncodex \
                 is turned off (symphony.toml [agents.launch.on] codex, line 4): a launch of it is \
                 refused\n"
            )
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A word that is no agent's never becomes another agent: each reader refuses it, and one put
    /// in a place by hand, past its reader, is left out, the layer under it holding, as a refused
    /// file or entry is; a blank one is none written, the board's own.
    #[test]
    fn a_launch_default_no_reader_takes_leaves_the_layer_under_it() {
        let held = |word: &str| {
            let mut held = crate::local::Local::default();
            held.launch[0] = Some(word.into());
            held
        };
        let stored = |word: &str| crate::settings::Stored {
            held: held(word),
            keys: vec!["agents.launch.default".into()],
            problems: Vec::new(),
        };
        let claude = parsed("[agents.launch]\ndefault = \"claude\"\n");
        for word in ["cluade", "Claude", " pi"] {
            for over in [
                claude.clone().over(&held(word)),
                claude.clone().over_stored(&stored(word)),
            ] {
                assert_eq!(over.agent, Some(Agent::Claude), "{word:?}");
                assert_eq!(over.launch_default(), Agent::Claude, "{word:?}");
            }
            let none = Defaults::default().over(&held(word));
            assert_eq!(none.agent, None, "{word:?}");
        }
        for (word, agent) in [("pi", Some(Agent::Pi)), ("", None), (" ", None)] {
            assert_eq!(claude.clone().over(&held(word)).agent, agent, "{word:?}");
            assert_eq!(claude.clone().over_stored(&stored(word)).agent, agent);
        }
        // The launch default is the agent held, the board's own only where none is.
        for agent in Agent::ALL {
            let held = Defaults {
                agent: Some(agent),
                ..Defaults::default()
            };
            assert_eq!(held.launch_default(), agent);
            assert_eq!(held.default_agent(), agent.name());
            assert_eq!(held.launch()[0], Some(agent.name()));
        }
        assert_eq!(Defaults::default().launch_default(), Agent::BOARDS);
    }

    #[test]
    fn the_launch_default_is_read_alone_and_loosely() {
        assert_eq!(written_agent(""), None);
        assert_eq!(
            written_agent("[agents.launch]\ndefault = \"claude\"\n"),
            Some("claude")
        );
        assert_eq!(
            written_agent("[agents.launch]\ndefault = \"gemini\"\n"),
            None
        );
        assert_eq!(written_agent("[agents\n"), None);
        assert_eq!(switch_named("codex"), "[agents.launch.on] codex");
        assert_eq!(switch_key("codex"), "agents.launch.on.codex");
    }
}
