//! A red operation set aside by the task's owner, independent reviewer or current orchestrator.
//! Past executors of it or its work subtasks remain excluded after any role change. The reserved
//! field and its audit line are written together; the run keeps its original result.

use crate::cli::machine_work::recorded::Record;
use crate::orchestration::marked_unlanded;
use crate::stamps::run_asides::{Aside, of};
use crate::store::{Change, Error, Say, Store, Task, refused};

impl Store {
    /// Record `asked` with `actor` as its author, retaining earlier decisions and its audit line.
    /// The caller supplies the recorded runs and resolves any main claim to a full commit on the
    /// default branch before this write (`tasks aside-run` does both). Validation checks the
    /// newest matching baseline result now, the exact red operation and tip, and task ownership.
    /// Only the task's owner, fresh reviewer or current orchestrator may write it; any session
    /// that executed the task or work under it is excluded, whatever role it holds now.
    pub fn set_run_aside(
        &self,
        asked: &Aside,
        actor: &str,
        runs: &[Record],
    ) -> Result<Task, Error> {
        let slug = asked.task.as_str();
        let held = self.ever_held(slug)?;
        let family = crate::stamps::family(self, slug);
        let held_open = self.held_short_of_terminal(slug)?;
        let person = self.is_person(actor);
        let owner = self.is_machine(actor)
            || (person
                && self
                    .task_deciders(&self.get(slug)?)
                    .contains(&actor.to_string()));
        let written = Aside {
            by: actor.into(),
            why: asked.why.trim().into(),
            ..asked.clone()
        };
        self.rule(slug, actor, |view| {
            if !person {
                view.actor(actor)?;
            }
            let task = view.task(slug)?;
            if task.status == "cancelled"
                || (task.status == "done"
                    && !held_open
                    && marked_unlanded(&task.status, &task.fields).is_none())
            {
                return Err(refused(format!(
                    "{slug} is {}: a run decision is for a task with a land still to come",
                    task.status
                )));
            }
            let orchestrates = view.holds(actor, "orchestrator");
            let reviewer = view.holds(actor, "reviewer")
                && held.unfresh(actor, &task.created_by, orchestrates).is_none();
            if held.executed.contains(actor) || view.holds(actor, "executor") {
                return Err(refused(format!(
                    "{actor} executed {slug}: an executor cannot set its red aside, even after a role change"
                )));
            }
            if !owner && !orchestrates && !reviewer {
                return Err(refused(format!(
                    "{actor} cannot set a red aside on {slug}: only its owner, independent reviewer or current orchestrator may"
                )));
            }
            let line = written
                .line(runs, &|task| family.iter().any(|ours| ours == task))
                .map_err(refused)?;
            let mut all = of(&task.fields, slug);
            all.push(written.clone());
            Ok(Change {
                run_asides: Some(serde_json::to_value(&all).expect("run decisions are JSON")),
                say: Say::system(line),
                ..Change::default()
            })
        })
    }
}
