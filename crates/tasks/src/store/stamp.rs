//! What tells a task from the one a reader read before ([`Store::task_stamp`]), in one small read:
//! a reader that keeps what it made of a task and its thread (the Symphony's gates,
//! `symphony::gates`) asks for it on each of its reads, and reads the task and its thread again
//! only once it moved.

use super::postgres::stamp as pg;
use super::statement::Statement;
use super::{Error, Store};
use crate::cli::machine_work::recorded::Record;
use serde_json::{Value, json};

/// A task as one read found it ([`Store::task_stamp`]): equal to another while nothing
/// [`Store::get`] and [`Store::thread`] read of the task has changed between them, nor the tasks
/// right under it, nor the board's people, nor its map of places.
#[derive(Debug, Clone, PartialEq)]
pub struct TaskStamp(Value);

impl Store {
    /// What tells the task `slug` from the one read before: everything [`Store::get`] makes its
    /// [`super::Task`] from (its row, links, roles and its executors' recorded branches), the
    /// tasks right under it, and its thread's newest line, which stands for [`Store::thread`]; and
    /// the board's people and its map of places, from which a reader of its `owner` stamp says who
    /// decides it ([`TaskStamp::task_deciders`]).
    /// One read of the task's own rows and the people's, none of the board's sessions. `None` for a
    /// slug no task has.
    ///
    /// A reservation lapses by the clock, with no row written, so a stamp does not tell a task
    /// whose reservation lapsed from the one before.
    pub fn task_stamp(&self, slug: &str) -> Result<Option<TaskStamp>, Error> {
        Ok(self.stamp_beside(json!({"slug": slug}))?.0)
    }

    /// [`Store::task_stamp`], and in the same request what [`Store::runs_of`] reads of `tasks` and
    /// `commits`.
    pub fn task_stamp_and_runs(
        &self,
        slug: &str,
        tasks: &[String],
        commits: &[&str],
    ) -> Result<(Option<TaskStamp>, Vec<Record>), Error> {
        let mut vars = super::runs::reading(tasks, commits);
        vars["slug"] = json!(slug);
        let (stamp, runs) = self.stamp_beside(vars)?;
        Ok((stamp, super::runs::records(&runs)))
    }

    /// The stamp of the task `vars` names, and the rows of the runs it asks for.
    fn stamp_beside(&self, vars: Value) -> Result<(Option<TaskStamp>, Vec<Value>), Error> {
        let mut read: Value =
            self.retrying(|| self.read(Statement::from(pg::read()), vars.clone()))?;
        let runs = (read.as_object_mut()).and_then(|read| read.remove("runs"));
        let known = read.get("task").is_some_and(|task| !task.is_null());
        let runs = match runs {
            Some(Value::Array(runs)) => runs,
            _ => Vec::new(),
        };
        Ok((known.then_some(TaskStamp(read)), runs))
    }
}

impl TaskStamp {
    /// The people who held decide anywhere on the board when it was read ([`Store::deciders`]):
    /// none on a board without the step that keeps them, and none where its people cannot be read.
    /// A task's `owner` stamp counts those of them of its owner ([`TaskStamp::task_deciders`]).
    pub fn deciders(&self) -> Vec<String> {
        (self.0.get("people"))
            .and_then(|people| super::people::answered(people).ok())
            .map(|people| people.holding(crate::people::Power::Decide))
            .unwrap_or_default()
    }

    /// The people whose approve meets the `owner` stamp of `task`, the task this stamp is of, as
    /// the board held its people and its map when it was read ([`Store::task_deciders`]): none on
    /// a board without the step that keeps people, and none where they cannot be read, so an
    /// approve it would count is not counted. A board without the map's step maps nothing.
    pub fn task_deciders(&self, task: &super::Task) -> Vec<String> {
        use crate::people::ownership::{Line, Map, Thing, deciders, owning};
        let Some(people) =
            (self.0.get("people")).and_then(|people| super::people::answered(people).ok())
        else {
            return Vec::new();
        };
        if people.members.is_empty() {
            return Vec::new();
        }
        let map = match self.0.get("map") {
            None => Map::default(),
            Some(lines) => match crate::objects::read::<Vec<Line>>(lines) {
                Ok(lines) => Map::of(&lines),
                Err(_) => return Vec::new(),
            },
        };
        let places = Thing::Task(task.slug.clone()).places();
        deciders(&people, &owning(&people, &map, task.group(), &places))
    }
}
