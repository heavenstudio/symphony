//! An experiment: one change tried on half the tasks filed while it is open, kept or dropped by
//! its figures at a stated confidence, with nobody asked (docs/workflow/TASKS.md, experiments;
//! the design, docs/workflow/analysis/dreaming.md, tried: an experiment).
//!
//! - **Its record** ([`Experiment`]) is one row of the table [`TABLE`], an additive step of the
//!   board's contract ([`crate::schema::EXPERIMENTS`]), whole in its `doc`: who opened it from
//!   which task, its measure and that measure's guard ([`Measure::guard`]), what its trial arm
//!   changes ([`Trial`]), the arm kept at the ceiling, the [`Settings`] in force when it opened,
//!   every reading and how it ended. One is open at a time. The store's side is
//!   `store/experiments.rs`.
//! - **The arm at filing.** While one is open, each top-level task the board files is given an
//!   arm in the filing's own write ([`takes`], [`arm_of`]): [`TRIAL`] where the first bit of the
//!   SHA-256 of its slug is 1, else [`CONTROL`], written as the arm label ([`crate::arm`]) with
//!   [`MARK`] naming the experiment; a trial task's brief gains the trial's lines ([`briefed`]).
//!   The write reads the open experiment and makes both itself, in its one round trip
//!   (`store/postgres/experiments.rs`); [`arm_of`] and [`briefed`] say what it makes.
//! - **What differs**: a role's model on the trial arm ([`Trial::models`], [`model_for`]) and
//!   lines added to its briefs; control is what every task gets today.
//! - **The figures** ([`Landed`], [`figures`]) and **the rule** ([`rule`]) decide it at each set
//!   point ([`Experiment::due`], [`Experiment::read`]).
//!
//! Nothing here reads the board, the clock or a file but [`Settings::of`]: the store and the
//! command line give it what they read.

mod record;
pub mod rule;

use crate::Task;
use crate::launch::Defaults;
use crate::quote::repr;
use rule::Gap;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::Path;

/// The table an experiment is a row of.
pub const TABLE: &str = "experiments";
/// The board field naming the experiment a task's arm is of, beside the arm ([`crate::arm::MARK`]).
pub const MARK: &str = "experiment";
/// The arm that gets what every task gets today.
pub const CONTROL: &str = "control";
/// The arm that gets the change.
pub const TRIAL: &str = "trial";
/// The roles whose model a trial may change: never the orchestrator, who serves both arms.
pub const ROLES: [&str; 3] = ["executor", "reviewer", "assessor"];
/// The slugs no arm is given to: the regenerator's builds and the owner's saves, which are no
/// agent's work, and the loop's own tasks, which would try it on itself. Kept for a consumer
/// that reads it (RULES.md `code/consumer-api-two-releases`): the board asks [`takes`], which
/// reads the one classifier ([`crate::dreams::counts`]). It may go by a task of its own in a
/// release after the first that carries [`takes`] so, once no consumer's default branch reads it.
pub const LEFT_OUT: [&str; 4] = [
    crate::land::regenerate::SLUGS,
    crate::counted::SAVES,
    crate::dreams::DREAM.prefix,
    crate::dreams::REFACTOR_REVIEW.prefix,
];
/// The line a trial task's brief gains its lines under, the experiment's name after it.
pub const LINES_HEAD: &str = "**Experiment, trial arm:";

/// What an experiment is judged by. Every one is better lower.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Measure {
    /// The log of a landed task's cost at the board's prices, its subtasks' with it.
    Cost,
    /// 1 where review sent the task back at least once, else 0.
    SentBack,
    /// The log of its time from filing to close.
    Lead,
}

impl Measure {
    pub const ALL: [Measure; 3] = [Measure::Cost, Measure::SentBack, Measure::Lead];

    pub fn name(self) -> &'static str {
        match self {
            Measure::Cost => "cost",
            Measure::SentBack => "sent-back",
            Measure::Lead => "lead",
        }
    }

    /// The measure `name` names; the refusal lists them.
    pub fn named(name: &str) -> Result<Measure, String> {
        (Measure::ALL.into_iter())
            .find(|measure| measure.name() == name)
            .ok_or_else(|| {
                format!(
                    "an experiment is judged by cost, sent-back or lead, not {}",
                    repr(name)
                )
            })
    }

    /// The measure that must not worsen while this one improves, as each can be bought by doing
    /// less: cost falls when review is skipped, which sends more back; fewer are sent back when
    /// tasks are made dearer; a shorter lead by less care.
    pub fn guard(self) -> Measure {
        match self {
            Measure::Cost | Measure::Lead => Measure::SentBack,
            Measure::SentBack => Measure::Cost,
        }
    }

    /// An arm's `mean` on it as a line says it: a cost and a lead as the typical task's (the mean
    /// of the logs taken back), in dollars and hours, the share sent back in percent.
    pub fn shown(self, mean: f64) -> String {
        match self {
            Measure::Cost => format!("${:.2}", mean.exp()),
            Measure::SentBack => format!("{:.0} % sent back", mean * 100.0),
            Measure::Lead => format!("{:.1} h", mean.exp() / 3600.0),
        }
    }

    /// A landed task's figure on it; none for a cost where nothing was recorded.
    pub fn of(self, task: &Landed) -> Option<f64> {
        match self {
            Measure::Cost => task.cost.filter(|cost| *cost > 0.0).map(f64::ln),
            Measure::SentBack => Some(if task.sent_back { 1.0 } else { 0.0 }),
            // A second at least, so a task closed as it was filed has a log.
            Measure::Lead => Some(task.lead_seconds.max(1.0).ln()),
        }
    }
}

/// What the trial arm changes: a role's model, lines added to its tasks' briefs, or both.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trial {
    /// The model each role named runs on, by role ([`ROLES`]).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub models: BTreeMap<String, String>,
    /// What a trial task's brief gains, under a line naming the experiment.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub lines: String,
}

impl Trial {
    /// `ROLE=MODEL` pairs and lines as a trial, refused where it changes nothing, names a role
    /// that is not [`ROLES`]' or a model that is empty, or names a role twice.
    pub fn of(models: &[String], lines: &str) -> Result<Trial, String> {
        let mut trial = Trial {
            lines: lines.trim().to_string(),
            ..Trial::default()
        };
        for pair in models {
            let Some((role, model)) = pair.split_once('=') else {
                return Err(format!("--model takes ROLE=MODEL, not {}", repr(pair)));
            };
            let (role, model) = (role.trim(), model.trim());
            if !ROLES.contains(&role) {
                return Err(format!(
                    "a trial changes the model of the executor, the reviewer or the assessor, \
                     never {}: one orchestrator serves both arms",
                    repr(role)
                ));
            }
            if model.is_empty() {
                return Err(format!("--model {role}= names no model"));
            }
            if trial.models.insert(role.into(), model.into()).is_some() {
                return Err(format!("--model names the {role}'s model twice"));
            }
        }
        if trial.models.is_empty() && trial.lines.is_empty() {
            return Err(
                "a trial changes something: a role's model (--model ROLE=MODEL), lines for its \
                 briefs (--lines or --lines-file), or both"
                    .into(),
            );
        }
        Ok(trial)
    }

    /// What it changes, in a few words: `reviewer on sonnet; lines in the brief`.
    pub fn said(&self) -> String {
        let mut said: Vec<String> = (self.models.iter())
            .map(|(role, model)| format!("{role} on {model}"))
            .collect();
        if !self.lines.is_empty() {
            said.push("lines in the brief".into());
        }
        said.join("; ")
    }
}

/// `[experiments]` in the project file: whether one may be opened, and the rule's terms, kept on
/// each experiment's record as they were when it opened.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    /// Whether an experiment may be opened; none written is off. Never written on a record, which
    /// reads it as on: the experiment was opened while it was.
    #[serde(skip_serializing, default = "opened")]
    pub on: bool,
    /// The confidence a winner is named at.
    pub confidence: f64,
    /// The experiment's landed tasks between two reads.
    pub read_every: u32,
    /// Its landed tasks at which, with no answer, it ends with no difference seen.
    pub ceiling: u32,
}

/// What a record's [`Settings::on`] reads as.
fn opened() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            on: false,
            confidence: 0.95,
            read_every: 25,
            ceiling: 300,
        }
    }
}

impl Settings {
    /// The table of the project file they are written in.
    pub const TABLE: &str = "experiments";
    /// Its keys, in the order the documents name them.
    pub const KEYS: [&str; 4] = ["on", "confidence", "read_every", "ceiling"];

    /// `[experiments]` of the project file `text`, every key it leaves out its default; refused,
    /// naming the key, where a value is not what its key takes.
    pub fn parse(text: &str) -> Result<Settings, String> {
        let file: toml::Table =
            toml::from_str(text).map_err(|e| format!("symphony.toml: {}", e.message()))?;
        let mut settings = Settings::default();
        let Some(table) = file.get(Self::TABLE) else {
            return Ok(settings);
        };
        let table = table
            .as_table()
            .ok_or_else(|| "symphony.toml: [experiments] is a table".to_string())?;
        let named = |key: &str| format!("symphony.toml: [experiments] {key}");
        for (key, value) in table {
            match key.as_str() {
                "on" => {
                    settings.on = value
                        .as_bool()
                        .ok_or_else(|| format!("{} is true or false", named(key)))?;
                }
                "confidence" => {
                    let confidence = (value.as_float())
                        .filter(|c| *c > 0.5 && *c < 1.0)
                        .ok_or_else(|| {
                            format!(
                                "{} is a number above 0.5 and below 1, such as 0.95",
                                named(key)
                            )
                        })?;
                    settings.confidence = confidence;
                }
                "read_every" | "ceiling" => {
                    let count = (value.as_integer())
                        .and_then(|n| u32::try_from(n).ok())
                        .filter(|n| *n >= 1)
                        .ok_or_else(|| {
                            format!("{} is a whole number of tasks, at least 1", named(key))
                        })?;
                    if key == "read_every" {
                        settings.read_every = count;
                    } else {
                        settings.ceiling = count;
                    }
                }
                other => {
                    return Err(format!(
                        "{} is no key of the table, which takes {}",
                        named(other),
                        Self::KEYS.join(", ")
                    ));
                }
            }
        }
        if settings.ceiling < settings.read_every {
            return Err(format!(
                "{} is at least read_every ({}), or no read comes before it",
                named("ceiling"),
                settings.read_every
            ));
        }
        Ok(settings)
    }

    /// The settings the project file at `path` writes: the defaults, off, where there is none.
    pub fn of(path: &Path) -> Result<Settings, String> {
        match std::fs::read_to_string(path) {
            Ok(text) => Settings::parse(&text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Settings::default()),
            Err(e) => Err(format!("{}: {e}", path.display())),
        }
    }
}

/// How an experiment ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum End {
    /// The measure was read better in the arm kept.
    Winner,
    /// The guard was read worse in the trial, and control kept: the guard only vetoes.
    Guard,
    /// Its landed tasks reached the ceiling with no answer: no difference seen.
    Ceiling,
    /// Ended by hand, control kept.
    ByHand,
}

impl End {
    /// What it means, as a line says it.
    pub fn said(self) -> &'static str {
        match self {
            End::Winner => "the measure read better in it",
            End::Guard => "the guard read worse in the trial",
            End::Ceiling => "the ceiling came with no difference seen",
            End::ByHand => "ended by hand",
        }
    }
}

/// One read of the arms at a set point.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reading {
    pub at: f64,
    /// The experiment's landed tasks then.
    pub landed: usize,
    pub measure: Gap,
    pub guard: Gap,
    /// The arm the read kept and the end it came to; none: it runs on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kept: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<End>,
}

/// How it ended.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ended {
    pub at: f64,
    pub kept: String,
    pub end: End,
    /// Who ended it: the session whose land made the read, or ended it by hand.
    pub by: String,
    /// Why, for one ended by hand.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub why: String,
}

/// An experiment's record, as its row keeps it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Experiment {
    pub name: String,
    pub opened: f64,
    pub by: String,
    /// The task whose finding it tries.
    pub from: String,
    pub measure: Measure,
    pub guard: Measure,
    pub trial: Trial,
    /// The arm kept when the ceiling comes with no answer.
    pub keep_at_ceiling: String,
    pub settings: Settings,
    #[serde(default)]
    pub readings: Vec<Reading>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended: Option<Ended>,
}

/// One landed task of an experiment, as its figures read it.
#[derive(Clone, Debug, PartialEq)]
pub struct Landed {
    pub slug: String,
    pub arm: String,
    /// Its cost in dollars at the board's prices, its subtasks' with it; none where nothing was
    /// recorded.
    pub cost: Option<f64>,
    pub sent_back: bool,
    pub lead_seconds: f64,
}

/// Each arm's figures on `measure`: control's, then trial's.
pub fn figures(tasks: &[Landed], measure: Measure) -> [Vec<f64>; 2] {
    let of = |arm: &str| -> Vec<f64> {
        (tasks.iter())
            .filter(|task| task.arm == arm)
            .filter_map(|task| measure.of(task))
            .collect()
    };
    [of(CONTROL), of(TRIAL)]
}

/// The gap between the arms on `measure`.
pub fn gap(tasks: &[Landed], measure: Measure) -> Gap {
    let [control, trial] = figures(tasks, measure);
    Gap::of(&control, &trial, measure == Measure::SentBack)
}

impl Experiment {
    /// The experiment `name` as `tasks experiment open` records it: opened at `opened` by `by`
    /// from the task `from`, judged by `measure` and guarded by its guard ([`Measure::guard`]),
    /// its trial `trial` under `settings`, keeping [`CONTROL`] at the ceiling, with no reading
    /// and no end. A record that keeps the trial at the ceiling sets it over this one.
    pub fn new(
        name: &str,
        opened: f64,
        by: &str,
        from: &str,
        measure: Measure,
        trial: Trial,
        settings: Settings,
    ) -> Experiment {
        Experiment {
            name: name.into(),
            opened,
            by: by.into(),
            from: from.into(),
            measure,
            guard: measure.guard(),
            trial,
            keep_at_ceiling: CONTROL.into(),
            settings,
            readings: Vec::new(),
            ended: None,
        }
    }

    /// Whether it is open.
    pub fn open(&self) -> bool {
        self.ended.is_none()
    }

    /// The landed tasks its last reading saw: 0 before any.
    pub(crate) fn last_read(&self) -> usize {
        self.readings.last().map_or(0, |reading| reading.landed)
    }

    /// Whether a read is due with `landed` of its tasks landed: open, and the next multiple of
    /// `read_every` since its last reading reached.
    pub fn due(&self, landed: usize) -> bool {
        let every = usize::try_from(self.settings.read_every.max(1)).unwrap_or(usize::MAX);
        self.open() && landed >= self.last_read().saturating_add(every)
    }

    /// The read of its arms from `tasks`, its landed tasks, at `at`: what the rule concludes.
    pub fn read(&self, tasks: &[Landed], at: f64) -> Reading {
        let (measure, guard) = (gap(tasks, self.measure), gap(tasks, self.guard));
        let judged = rule::judge(
            &measure,
            &guard,
            tasks.len(),
            &self.settings,
            &self.keep_at_ceiling,
        );
        Reading {
            at,
            landed: tasks.len(),
            measure,
            guard,
            kept: judged.map(|(arm, _)| arm.to_string()),
            end: judged.map(|(_, end)| end),
        }
    }

    /// The model the trial runs `role` on, while it is open and changes that role's.
    pub fn trial_model(&self, role: &str) -> Option<&str> {
        (self.open().then_some(&self.trial.models))
            .and_then(|models| models.get(role))
            .map(String::as_str)
    }

    /// One line of what it is: `NAME: trial reviewer on sonnet, judged by cost (guard sent-back),
    /// from SLUG; open, 40 landed`.
    pub fn line(&self) -> String {
        let state = match &self.ended {
            None => format!("open, {} landed at its last reading", self.last_read()),
            Some(ended) => format!("ended: {} kept, {}", ended.kept, ended.end.said()),
        };
        format!(
            "{}: trial {}, judged by {} (guard {}), from {}; {state}",
            self.name,
            self.trial.said(),
            self.measure.name(),
            self.guard.name(),
            self.from
        )
    }

    /// What a reading says, in a line: each arm's tasks and mean on the measure and the guard,
    /// the rule's figure for each, and what it concluded.
    pub fn reading_line(&self, reading: &Reading) -> String {
        let gap = |measure: Measure, gap: &Gap| {
            format!(
                "{}: control {} at {}, trial {} at {}, Λ {}",
                measure.name(),
                gap.control.n,
                measure.shown(gap.control.mean),
                gap.trial.n,
                measure.shown(gap.trial.mean),
                gap.lambda.map_or_else(|| "-".into(), ratio)
            )
        };
        let concluded = match (&reading.kept, reading.end) {
            (Some(kept), Some(end)) => format!("{kept} kept: {}", end.said()),
            _ => format!(
                "runs on (Λ {:.0} names a winner at {} %)",
                rule::threshold(self.settings.confidence),
                self.settings.confidence * 100.0
            ),
        };
        format!(
            "{} landed; {}; {}; {concluded}",
            reading.landed,
            gap(self.measure, &reading.measure),
            gap(self.guard, &reading.guard)
        )
    }
}

/// The rule's ratio as a line says it: two decimals, or a power of ten past ten thousand.
fn ratio(lambda: f64) -> String {
    if lambda < 1e4 {
        format!("{lambda:.2}")
    } else {
        format!("{lambda:.1e}")
    }
}

/// `name` as an experiment's name: a word as an arm's is ([`crate::arm::named`]).
pub fn named(name: &str) -> Result<&str, String> {
    crate::arm::named(name).map_err(|_| {
        format!(
            "an experiment's name is one word of lowercase letters, digits and dashes, at most \
             {} long, not {}",
            crate::arm::LONGEST,
            repr(name)
        )
    })
}

/// The arm the task filed as `slug` is put in: [`TRIAL`] where the first bit of the SHA-256 of
/// the slug is 1, else [`CONTROL`]. Anyone can check it, and nobody chooses it.
pub fn arm_of(slug: &str) -> &'static str {
    if Sha256::digest(slug.as_bytes())[0] & 0x80 == 0 {
        CONTROL
    } else {
        TRIAL
    }
}

/// Whether a task filed as `slug` under `parent` is put in an arm while an experiment is open: a
/// top-level task of an agent's work, as the land's count of dreams reads it
/// ([`crate::dreams::counts`]): never the regenerator's, a save or the loop's own.
pub fn takes(slug: &str, parent: Option<&str>) -> bool {
    parent.is_none() && crate::dreams::counts(slug)
}

/// `body` as a trial task of `experiment` is filed with it: the trial's lines after it, as its
/// record keeps them ([`Trial::of`] trims them), under a line naming the experiment; as it is where
/// the trial adds none.
pub fn briefed(body: &str, experiment: &Experiment) -> String {
    let lines = experiment.trial.lines.as_str();
    if lines.is_empty() {
        return body.to_string();
    }
    let head = format!("{LINES_HEAD} {}.**", experiment.name);
    if body.trim().is_empty() {
        format!("{head}\n{lines}")
    } else {
        format!("{}\n\n{head}\n{lines}", body.trim_end())
    }
}

/// The model a launch of `role` takes from `experiment` on a task the board put in `arm` under the
/// experiment named `of`: the trial's for that role while it is open, where the task is a trial
/// task of it, else none. An arm given by hand, or one of an experiment before, takes none.
pub fn model_for<'a>(
    experiment: Option<&'a Experiment>,
    of: Option<&str>,
    arm: Option<&str>,
    role: &str,
) -> Option<&'a str> {
    experiment
        .filter(|experiment| arm == Some(TRIAL) && of == Some(experiment.name.as_str()))
        .and_then(|experiment| experiment.trial_model(role))
}

/// The most parents a task's line is walked up to find its top-level task: past it the task
/// reached stands for it, so a line read as a loop ends.
pub const LINE: usize = 32;

/// The top-level task whose arm `task` runs on: itself where it has no parent, else the top of
/// its line of parents, each found by `find`. A subtask takes no arm of its own and gives no
/// figure, as its parent's holds its work, but runs on its parent's arm. Where a parent cannot be
/// found, the last task found stands for it.
pub fn top_level<'a>(task: &'a Task, find: impl Fn(&str) -> Option<&'a Task>) -> &'a Task {
    let mut top = task;
    for _ in 0..LINE {
        match top.parent.as_deref().and_then(&find) {
            Some(parent) => top = parent,
            None => break,
        }
    }
    top
}

/// `defaults` as a launch on `task` takes them under `open`, the open experiment: the trial's
/// model for each role it changes, as `[agents.models]` writes a role's, where `task` is a trial
/// task of it ([`model_for`]); as they are for any other task. `task` is the top-level task of
/// the one launched ([`top_level`]).
pub fn launched(defaults: Defaults, open: Option<&Experiment>, task: &Task) -> Defaults {
    launched_on(defaults, open, task.experiment(), task.arm())
}

/// [`launched`] for a task the board put in `arm` under the experiment named `of`.
pub(crate) fn launched_on(
    mut defaults: Defaults,
    open: Option<&Experiment>,
    of: Option<&str>,
    arm: Option<&str>,
) -> Defaults {
    for role in ROLES {
        if let Some(model) = model_for(open, of, arm, role) {
            defaults.models.set(role, model);
        }
    }
    defaults
}

#[cfg(test)]
#[path = "experiment_tests.rs"]
mod tests;
