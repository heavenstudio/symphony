//! Task creation and its optional immutable owner-save receipt share one transaction.

use super::red::{filing, named};
use super::{
    BEFORE_WORK, Error, NewTask, OWNER, REFUSED, Store, Task, no_task, plain_slug, refused, repr,
};
use crate::store::postgres::{Pg, work as pg};
use crate::store::statement::Statement;
use serde_json::{Value, json};
use std::fmt::Write as _;

impl Store {
    /// A new task, on the record. `assignee`: a session reserved without a lapse.
    pub fn create(&self, new: &NewTask) -> Result<Task, Error> {
        self.create_with_receipt(new, None, None, true, None)
    }

    /// [`Store::create`], the task filed on `arm` ([`crate::arm`]): the label is written with the
    /// task, in its one transaction, and no write changes it after.
    pub fn create_in_arm(&self, new: &NewTask, arm: &str) -> Result<Task, Error> {
        let arm = crate::arm::named(arm).map_err(refused)?;
        self.create_with_receipt(new, None, Some(arm), true, None)
    }

    /// The slugs of the owner's tasks saved under `receipt` ([`Store::create_owner_task`]), and of
    /// the person's this store writes for ([`Store::for_person`]), two at most: none when the save
    /// never reached the board, one when it did, and two when the receipt does not say which task
    /// it made.
    pub fn owner_saved(&self, receipt: &str) -> Result<Vec<String>, Error> {
        let read = || Statement::from(pg::OWNER_SAVED);
        let person = self.person.as_deref().filter(|name| self.is_person(name));
        let vars = json!({"receipt": receipt, "by_person": person});
        self.retrying(|| self.read(read(), vars.clone()))
    }

    /// Create an owner's task with an opaque save receipt in the task's private fields: one the
    /// owner files, or a person this store writes for ([`Store::is_person`]).
    /// The receipt, task and creation message commit together; edits retain the receipt. Then the
    /// board gives it an orchestrator ([`Store::give_filed`]): a give that fails is said on stderr
    /// and fails nothing, the task saved, and the board's next read of the whole board gives it
    /// ([`Store::give_if_due`]).
    pub fn create_owner_task(&self, new: &NewTask, receipt: &str) -> Result<Task, Error> {
        let made = self.owner_task(new, receipt, true)?;
        match self.give_filed(&made.slug, OWNER, None) {
            Ok(_) => Ok(self.get(&made.slug).unwrap_or(made)),
            Err(error) => {
                eprintln!("{}: no orchestrator was given it yet: {error}", made.slug);
                Ok(made)
            }
        }
    }

    /// Commit the owner's receipt, task and creation message without waiting for orchestration
    /// or callback delivery. A server clock must dispatch this board's callbacks.
    /// The durable unowned task is picked up by [`Store::give_if_due`] on the next whole-board
    /// read, including after a restart. Call [`Store::create_owner_task`] to give it immediately.
    pub fn persist_owner_task(&self, new: &NewTask, receipt: &str) -> Result<Task, Error> {
        self.owner_task(new, receipt, false)
    }

    fn owner_task(&self, new: &NewTask, receipt: &str, deliver: bool) -> Result<Task, Error> {
        if !self.is_person(&new.by) || receipt.is_empty() {
            return Err(refused(format!(
                "owner task receipt {} requires actor owner and a nonempty receipt; actor is {}",
                repr(receipt),
                repr(&new.by)
            )));
        }
        self.create_with_receipt(new, Some(receipt), None, deliver, None)
    }

    /// `new` filed, with the owner's save `receipt`, on `arm`, its callbacks delivered in the write
    /// where `deliver`; where `passing`, a held task's pass: its author, `new.by`, files it as a
    /// person whichever person this store writes for, and its row is marked passed in the same
    /// write ([`Store::pass_task`]).
    pub(in crate::store) fn create_with_receipt(
        &self,
        new: &NewTask,
        receipt: Option<&str>,
        arm: Option<&str>,
        deliver: bool,
        passing: Option<&Passing<'_>>,
    ) -> Result<Task, Error> {
        if !plain_slug(&new.slug) {
            return Err(refused(format!(
                "slug {} must look like area/short-name (lowercase, digits, dashes)",
                repr(&new.slug)
            )));
        }
        let title = new.title.trim();
        if title.is_empty() {
            return Err(refused("a task needs a title".into()));
        }
        if !BEFORE_WORK.contains(&new.status.as_str()) {
            return Err(refused(format!(
                "a new task starts as {}, not {}",
                BEFORE_WORK.join(", "),
                repr(&new.status)
            )));
        }
        if !(0..=4).contains(&new.priority) {
            return Err(refused("priority runs 0 (most urgent) to 4".into()));
        }
        let red = (new.red.as_deref()).map(|what| named(&new.slug, what));
        let red = red.transpose()?;
        // A red's filing names `red` unless it names a kind of its own, so a filer that names none,
        // or runs a build that takes none, files its reds of that kind ([`crate::kind`]).
        let kind = match new.kind.as_deref() {
            Some(kind) => Some(crate::kind::named(kind).map_err(refused)?),
            None => red.map(|_| crate::kind::RED),
        };
        let group = new
            .group
            .as_deref()
            .map(str::trim)
            .filter(|g| !g.is_empty());
        if let Some(group) = group
            && group != crate::people::ownership::MACHINE
            && !symphony_docs::syntax::is_short_name(group)
        {
            return Err(refused(format!(
                "a task is filed for a group's or a person's short name, or owner, not {}",
                repr(group)
            )));
        }
        let parent = new.parent.as_deref().filter(|p| !p.is_empty());
        if new.instruction && parent.is_none() {
            return Err(refused(
                "an instruction task is a subtask: it needs a parent".into(),
            ));
        }
        // While an experiment is open the board gives a top-level task its arm, and a trial task
        // the trial's lines, in this filing's one write, on the open experiment that write reads
        // ([`crate::experiment`], `postgres::experiments::ARMED`): one opened or ended as it files
        // gives the task its arm or none, which no figure of an open experiment reads wrongly. An
        // arm given by hand is refused in that write while one is open, whatever the task. An
        // owner's task, filed with a receipt, takes none and reads nothing, so its one creating
        // transaction acknowledges it as before; a held task passed on is a person's quick task as
        // one filed at once is, and takes none either, receipt or not. A task that may take none
        // and has no arm given (a subtask, a slug left out) files as it did before experiments.
        let personal = receipt.is_some() || passing.is_some();
        let takes = !personal && crate::experiment::takes(&new.slug, parent);
        let trying = takes || (!personal && arm.is_some());
        let needed: Vec<Value> = new
            .depends
            .iter()
            .map(String::as_str)
            .chain(parent)
            .map(|other| json!({"slug": other, "missing": format!("{REFUSED}{}", no_task(other))}))
            .collect();
        let links: Vec<Value> = new
            .links
            .iter()
            .map(|l| ("doc", l))
            .chain(new.depends.iter().map(|d| ("dep", d)))
            .map(|(kind, target)| json!({"kind": kind, "target": target}))
            .collect();
        let mut said = format!("{}{}", crate::stages::CREATED, new.by);
        if let Some(assignee) = &new.assignee {
            let _ = write!(said, " for {assignee}");
        }
        let file_as = |placing: Option<crate::workflow::Transition>| {
            let creating = pg::Creating {
                acts: !self.is_person(&new.by) && passing.is_none(),
                receipt: receipt.is_some(),
                red: red.is_some(),
                arm: arm.is_some(),
                trying,
                kind: kind.is_some(),
                group: group.is_some(),
                placed: placing.is_some(),
                passed: passing.is_some(),
            };
            let names: &'static [&'static str] = if passing.is_some() {
                &crate::store::postgres::held::TABLES
            } else {
                &[]
            };
            let present: &'static [&'static str] = if trying {
                &[crate::experiment::TABLE]
            } else {
                &[]
            };
            let body = || {
                Statement::from(Pg::script(pg::create(&creating)))
                    .posting()
                    .naming(names)
                    .reading_where_present(present)
            };
            let mut vars = self.acting(
                &new.by,
                (self.clock)(),
                json!({
                    "slug": new.slug, "title": title, "body": new.body, "status": new.status,
                    "priority": new.priority, "parent": parent, "instruction": new.instruction,
                    "needed": needed, "links": links, "assignee": new.assignee, "said": said,
                    "owner_save": receipt, "red": red, "arm": arm,
                    "kind": kind,
                    "group": group,
                    "taken": format!("{REFUSED}task {} already exists", new.slug),
                    "unassignable": new.assignee.as_ref()
                        .map(|a| format!("{REFUSED}no session {} to assign it to", repr(a))),
                    "unplaced": format!("{REFUSED}{UNPLACED}"),
                    "placed": placing.as_ref().map(crate::workflow::Transition::position),
                    "placing": placing,
                }),
            );
            if red.is_some()
                && let (Some(vars), Value::Object(filer)) = (vars.as_object_mut(), filing(&new.by))
            {
                vars.extend(filer);
            }
            if trying {
                vars["takes"] = takes.into();
                vars["armed"] = format!(
                    "{REFUSED}the experiment %s is open, so the board gives each task its arm: \
                     --arm is refused while it is"
                )
                .into();
                // The body's characters a trial brief keeps before its lines, so it is sent once
                // and trimmed as `briefed` trims it, whatever whitespace ends it.
                vars["kept"] = new.body.trim_end().chars().count().into();
                vars["trial_head"] = format!("{} %s.**", crate::experiment::LINES_HEAD).into();
            }
            if let Some(passing) = passing {
                // The task and its first line are its author's, a person's whoever passes it.
                vars["by_person"] = new.by.clone().into();
                vars["held"] = passing.id.into();
                vars["passer"] = passing.by.into();
                vars["passed_line"] = crate::held::PASSED_BY.into();
                vars["none_held"] =
                    format!("{REFUSED}{}", crate::held::none_held_task(passing.id)).into();
                vars["passed_already"] = format!(
                    "{REFUSED}task #{} was passed on already, by %s: nothing was written",
                    passing.id
                )
                .into();
            }
            self.retrying(|| self.written_statement(body(), vars.clone(), &new.slug, deliver))
        };
        // Filed as the board's own in its one write; a board with a custom workflow active refuses
        // that in the same write, and the task is filed again at the workflow's initial pair.
        match file_as(None) {
            Err(Error::Refused(why)) if why == UNPLACED => file_as(self.placing(new)?),
            filed => filed,
        }
    }
}

/// A held task's pass a filing makes ([`Store::pass_task`]): the held task's number, and who
/// passes it on.
pub(in crate::store) struct Passing<'a> {
    pub(in crate::store) id: i64,
    pub(in crate::store) by: &'a str,
}

/// The refusal of a filing written as the board's own while a custom workflow is active, which
/// files it again at the workflow's initial pair (`postgres::work::create`).
const UNPLACED: &str = "a custom workflow is active, which starts the task at its initial pair";
