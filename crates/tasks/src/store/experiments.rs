//! The board's experiments ([`crate::experiment`]): one row a record, keyed by its name, whole in
//! its `doc`, in the table an additive step of this contract defines
//! ([`crate::schema::EXPERIMENTS`]), and the row keyed `["open"]` naming the open one, which every
//! open and end writes so two never pass each other. A board without the step reads as one with none, and
//! an open there is refused before anything is sent. A filing reads the open one in its own write
//! (`work/owner_task.rs`, `postgres::experiments::ARMED`), never here.
//!
//! A read ([`Store::read_experiment`]) is made where one is due: it counts the open experiment's
//! landed tasks, reads their figures, judges them by the rule and writes the reading fenced on the
//! readings it read, so two lands that make the same read at once write it once. One that ends it
//! applies what it kept and tells the orchestrator of the task that opened it, once.

use super::postgres::experiments as pg;
use super::statement::Statement;
use super::{Error, Failure, Store, refused};
use crate::experiment::{CONTROL, End, Ended, Experiment, Landed, TABLE, TRIAL};
use crate::launch::Defaults;
use crate::stages::{Facts, stages};
use crate::{Task, schema};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;

/// The additive step that defines [`TABLE`], counted from 1: 0 once a breaking step made the
/// table the contract's own, which every board of it has.
fn step() -> i64 {
    let at = schema::ADDED
        .iter()
        .position(|step| step.tables.contains(&TABLE));
    at.map_or(0, |at| i64::try_from(at + 1).unwrap_or(i64::MAX))
}

/// A picodollar, the price table's unit, in dollars, by which a landed task's cost is multiplied:
/// not [`crate::usage::price::in_dollars`], whose division differs from this product in the last
/// bit for some totals (about one in eight), and an experiment keeps each reading's means on its
/// record, so its figures stay as every reading before them was made.
const PICO: f64 = 1e-12;

/// What a read that was due did: the record after it, and each line it says.
#[derive(Clone, Debug, PartialEq)]
pub struct ExperimentRead {
    pub experiment: Experiment,
    pub said: Vec<String>,
}

impl Store {
    /// Every experiment, newest first: one read, which finds none on a board without the step.
    pub fn experiments(&self) -> Result<Vec<Experiment>, Error> {
        self.retrying(|| {
            let read = self.request(Statement::from(pg::ALL), json!({})).map(Some);
            let Some(found) = self.absent_board(read, None)? else {
                return Ok(Vec::new());
            };
            Experiment::of_list(found.last().unwrap_or(&Value::Null))
                .map_err(|e| Failure::Stop(Error::Db(format!("an experiment's record: {e}"))))
        })
    }

    /// The open experiment, if one is: what a launch and a due read start from (a filing reads it
    /// in its own write, `postgres::experiments::ARMED`).
    pub fn open_experiment(&self) -> Result<Option<Experiment>, Error> {
        self.retrying(|| {
            let read = self.request(Statement::from(pg::OPEN), json!({})).map(Some);
            let Some(found) = self.absent_board(read, None)? else {
                return Ok(None);
            };
            Experiment::of_optional(found.last().unwrap_or(&Value::Null))
                .map_err(|e| Failure::Stop(Error::Db(format!("an experiment's record: {e}"))))
        })
    }

    /// The experiment `name`; refused where the board has none of that name.
    pub fn experiment(&self, name: &str) -> Result<Experiment, Error> {
        (self.experiments()?.into_iter())
            .find(|experiment| experiment.name == name)
            .ok_or_else(|| {
                refused(format!(
                    "no experiment is named {}",
                    crate::quote::repr(name)
                ))
            })
    }

    /// Opens `experiment`, its record whole. Refused, with nothing written, on a board without the
    /// step, while another is open, for a name used before and for a task the board does not hold
    /// as the one it is opened from.
    pub fn open_new_experiment(&self, experiment: &Experiment) -> Result<(), Error> {
        if self.additions()? < step() {
            return Err(refused(
                "experiments are not on this board yet: its schema lacks the step that adds \
                 them, which the project's own build of the board adds at its next command: \
                 nothing was opened"
                    .into(),
            ));
        }
        let vars = json!({
            "name": experiment.name, "from": experiment.from,
            "doc": experiment.to_value(),
        });
        let answer: Value = self.retrying(|| {
            self.transact_dispatch(
                Statement::from(pg::open()).naming(&[TABLE]),
                vars.clone(),
                false,
            )
        })?;
        match answer.get("refused").and_then(Value::as_str) {
            None => Ok(()),
            Some("open") => Err(refused(format!(
                "the experiment {} is open, and one is open at a time: nothing was opened",
                answer.get("name").and_then(Value::as_str).unwrap_or("?")
            ))),
            Some("taken") => Err(refused(format!(
                "an experiment was named {} before: name this one otherwise",
                crate::quote::repr(&experiment.name)
            ))),
            Some(_) => Err(refused(format!(
                "no task {} to open it from: --from names the task whose finding it tries",
                crate::quote::repr(&experiment.from)
            ))),
        }
    }

    /// `after` written over `before`, while it is open and holds the readings `before` holds:
    /// whether it was.
    fn write_experiment(&self, before: &Experiment, after: &Experiment) -> Result<bool, Error> {
        let vars = json!({
            "name": before.name, "readings": before.readings.len(),
            "doc": after.to_value(),
        });
        self.retrying(|| {
            self.transact_dispatch(
                Statement::from(pg::write()).naming(&[TABLE]),
                vars.clone(),
                false,
            )
        })
    }

    /// How many top-level tasks of the experiment `name` are done.
    pub fn landed_in(&self, name: &str) -> Result<usize, Error> {
        self.retrying(|| self.read(Statement::from(pg::LANDED), json!({"name": name})))
    }

    /// The landed tasks of `experiment`, each with its figures: its arm, its cost with its
    /// subtasks' at the board's prices, whether review sent it back and its lead. One read of the
    /// tasks made since it opened ([`Store::stage_records`]) and one of what they spent.
    pub fn experiment_landed(&self, experiment: &Experiment) -> Result<Vec<Landed>, Error> {
        let now = self.now();
        let mut landed = Vec::new();
        for record in self.stage_records(experiment.opened)? {
            let ours = record.experiment.as_deref() == Some(experiment.name.as_str());
            let arm = (record.arm.as_deref()).filter(|arm| [CONTROL, TRIAL].contains(arm));
            let (Some(arm), true, "done") = (arm, ours, record.status.as_str()) else {
                continue;
            };
            let facts = Facts {
                status: &record.status,
                created: record.created,
                updated: record.updated,
            };
            let replayed = stages(facts, &record.lines, now);
            landed.push(Landed {
                arm: arm.to_string(),
                cost: None,
                sent_back: replayed.bounces > 0,
                lead_seconds: replayed.lead_seconds(record.created).unwrap_or(0.0),
                slug: record.slug,
            });
        }
        let slugs: Vec<&str> = landed.iter().map(|task| task.slug.as_str()).collect();
        let spent = self.spent_under(&slugs)?;
        for task in &mut landed {
            #[allow(clippy::cast_precision_loss)]
            let dollars = spent.get(&task.slug).map(|s| s.cost.total() as f64 * PICO);
            task.cost = dollars.filter(|dollars| *dollars > 0.0);
        }
        Ok(landed)
    }

    /// The read of the open experiment that is due, as `by` (the session whose land asks, or a
    /// command by hand): none where none is open or no set point was reached since its last
    /// reading, or where another read wrote the same one first. One that ends it applies what
    /// it kept ([`Store::keep_experiment`]); `project_file` is the main checkout's, which a model
    /// written to the board's store is judged against.
    pub fn read_experiment(
        &self,
        by: &str,
        project_file: &Path,
    ) -> Result<Option<ExperimentRead>, Error> {
        let Some(open) = self.open_experiment()? else {
            return Ok(None);
        };
        if !open.due(self.landed_in(&open.name)?) {
            return Ok(None);
        }
        let tasks = self.experiment_landed(&open)?;
        let now = self.now();
        let reading = open.read(&tasks, now);
        let mut after = open.clone();
        after.readings.push(reading.clone());
        if let (Some(kept), Some(end)) = (&reading.kept, reading.end) {
            after.ended = Some(Ended {
                at: now,
                kept: kept.clone(),
                end,
                by: by.to_string(),
                why: String::new(),
            });
        }
        if !self.write_experiment(&open, &after)? {
            return Ok(None);
        }
        let mut said = vec![format!(
            "experiment {}: {}",
            after.name,
            after.reading_line(&reading)
        )];
        if after.ended.is_some() {
            said.extend(self.keep_experiment(&after, by, project_file));
        }
        Ok(Some(ExperimentRead {
            experiment: after,
            said,
        }))
    }

    /// Ends the open experiment `name` by hand as `by`, keeping control, `why` on its record, and
    /// tells the orchestrator of the task that opened it. Refused where it is not open or `why`
    /// says nothing.
    pub fn end_experiment(&self, name: &str, by: &str, why: &str) -> Result<ExperimentRead, Error> {
        let why = why.trim();
        if why.is_empty() {
            return Err(refused(
                "an experiment ended by hand says why: --why TEXT".into(),
            ));
        }
        let before = self.experiment(name)?;
        if !before.open() {
            return Err(refused(format!("the experiment {name} has ended already")));
        }
        let mut after = before.clone();
        after.ended = Some(Ended {
            at: self.now(),
            kept: CONTROL.into(),
            end: End::ByHand,
            by: by.to_string(),
            why: why.to_string(),
        });
        if !self.write_experiment(&before, &after)? {
            return Err(refused(format!(
                "the experiment {name} was read or ended while this ended it: nothing was written; \
                 its record now is `just tasks experiment show {name}`"
            )));
        }
        let said = self.keep_experiment(&after, by, Path::new(""));
        Ok(ExperimentRead {
            experiment: after,
            said,
        })
    }

    /// What an end of `experiment` applies, as `by`: a trial model kept written to the board's
    /// store as its role's model, and one post to the orchestrator of the task it was opened
    /// from saying what was kept and what follows. Each line says what was done, or what could
    /// not be, which a failure leaves to the orchestrator: the record is written already.
    fn keep_experiment(
        &self,
        experiment: &Experiment,
        by: &str,
        project_file: &Path,
    ) -> Vec<String> {
        let Some(ended) = &experiment.ended else {
            return Vec::new();
        };
        let mut said = Vec::new();
        if ended.kept == TRIAL {
            for (role, model) in &experiment.trial.models {
                let key = format!("agents.models.{role}");
                let value = toml::Value::String(model.clone());
                said.push(match self.store_setting(&key, &value, by, project_file) {
                    Ok(_) => format!(
                        "the {role} runs on {model} for every task now: [agents.models] {role} in \
                         the board's store"
                    ),
                    Err(why) => format!("⚠ the {role}'s model {model} was not written: {why}"),
                });
            }
            if !experiment.trial.lines.is_empty() {
                said.push(
                    "its trial lines are a committed change: file them as a task into the \
                     template that carries them"
                        .into(),
                );
            }
        }
        let reading = (experiment.readings.last())
            .map(|reading| format!(" Its last reading: {}.", experiment.reading_line(reading)))
            .unwrap_or_default();
        let why = if ended.why.is_empty() {
            String::new()
        } else {
            format!(" Why: {}.", ended.why)
        };
        let joined = said.join("; ");
        let mut first = joined.chars();
        let then = match first.next() {
            None => " Nothing changes for the tasks that follow.".to_string(),
            Some(initial) => format!(" {}{}.", initial.to_uppercase(), first.as_str()),
        };
        let text = format!(
            "Experiment {} ended: {} kept, {} ({} landed tasks).{why}{reading}{then}",
            experiment.name,
            ended.kept,
            ended.end.said(),
            experiment.last_read(),
        );
        let key = format!("experiment:{}:ended", experiment.name);
        if let Err(why) = self.tell_orchestrator_once(&experiment.from, &text, &key) {
            said.push(format!(
                "⚠ the orchestrator of {} was not told: {why}",
                experiment.from
            ));
        }
        said.insert(0, text);
        said
    }

    /// `defaults` as a launch on the task `slug` takes them ([`crate::experiment::launched`]):
    /// the trial's model for a role it changes, on a trial task of the open experiment or a
    /// subtask of one. One read where none is open or its trial changes no model, and its line's
    /// top besides ([`Store::top_level_task`]).
    pub fn launching_on(&self, defaults: Defaults, slug: &str) -> Result<Defaults, Error> {
        let Some(open) = self.open_experiment()? else {
            return Ok(defaults);
        };
        if open.trial.models.is_empty() {
            return Ok(defaults);
        }
        let top = self.top_level_task(slug)?;
        Ok(crate::experiment::launched_on(
            defaults,
            Some(&open),
            top.experiment(),
            top.arm(),
        ))
    }

    /// The top-level task `slug` runs its arm under ([`crate::experiment::top_level`]): itself
    /// where it has no parent, else the top of its line of parents. One read of the line's slugs
    /// and fields, whatever its depth, and never their roles or the sessions on them, which a
    /// task's arm is no part of. Refused where the board holds no task `slug`.
    pub fn top_level_task(&self, slug: &str) -> Result<TopLevel, Error> {
        let vars = json!({"slug": slug, "line": crate::experiment::LINE});
        let top: Option<TopLevel> =
            self.retrying(|| self.read(Statement::from(pg::TOP_LEVEL), vars.clone()))?;
        top.ok_or_else(|| super::work::no_task(slug))
    }
}

/// The task a task runs its arm on ([`Store::top_level_task`]), as far as its arm needs it: its
/// slug and its own fields, which hold its arm and the experiment it is of.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct TopLevel {
    pub slug: String,
    pub fields: Fields,
}

impl TopLevel {
    /// The arm it was filed on, when it was filed on one ([`crate::arm::marked`]).
    pub fn arm(&self) -> Option<&str> {
        crate::arm::marked(&self.fields)
    }

    /// The experiment its arm is of, when the board gave it one.
    pub fn experiment(&self) -> Option<&str> {
        experiment_of(&self.fields)
    }
}

/// A task's own fields: plugin, then field, then its value.
type Fields = BTreeMap<String, BTreeMap<String, Value>>;

/// The experiment a task's `fields` say its arm is of ([`crate::experiment::MARK`]).
fn experiment_of(fields: &Fields) -> Option<&str> {
    (fields.get(crate::red::FIELDS))
        .and_then(|board| board.get(crate::experiment::MARK))
        .and_then(Value::as_str)
}

impl Task {
    /// The experiment its arm is of, when the board gave it one ([`crate::experiment::MARK`]).
    pub fn experiment(&self) -> Option<&str> {
        experiment_of(&self.fields)
    }
}
