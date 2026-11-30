//! A session whose task is done or cancelled, its pane closed by any close (the idle sweep,
//! `finish`, `cleanup`): the restore line that close recorded resumes its conversation, to be
//! asked. The restore takes no execution attempt, as a closed task takes none, gives no role and
//! leaves the task as it was; the session closes again as any finished one does.

use super::{last_program, restored};
use crate::attempts::attempts;
use crate::common::refused;
use crate::{Hooked, World};
use serde_json::json;
use std::cell::Cell;
use symphony_board::launch::{Ask, Started, launch};
use symphony_board::rows::TaskSessionRow;
use symphony_board::{Error, Task};

/// How the executor's task ends: approved and landed, or cancelled.
#[derive(Clone, Copy, Debug)]
enum End {
    Landed,
    Cancelled,
}

impl End {
    fn status(self) -> &'static str {
        match self {
            End::Landed => "done",
            End::Cancelled => "cancelled",
        }
    }
}

/// The close that takes its pane.
#[derive(Clone, Copy, Debug)]
enum By {
    /// The idle sweep, at its second idle look.
    Sweep,
    /// `finish`, as the task's move to done or cancelled runs it.
    Finish,
    /// `just tasks cleanup`.
    Cleanup,
}

impl World {
    /// A Claude executor that claimed sim/jump, idle in its terminal, the task then ended as
    /// `end`: its record.
    fn ended_executor(&self, end: End) -> TaskSessionRow {
        let s = self
            .try_launch(&Ask {
                kind: Some("claude".into()),
                ..self.ask("sim/jump")
            })
            .unwrap()
            .row;
        self.idle(&s.pane);
        let store = self.store();
        store.claim("sim/jump", &s.handle).unwrap();
        match end {
            End::Landed => {
                store.move_to("sim/jump", "review", &s.handle).unwrap();
                let reviewer = self.f.session("reviewer");
                store.take_role("sim/jump", &reviewer, "reviewer").unwrap();
                store
                    .verdict("sim/jump", &reviewer, "approve", "ok")
                    .unwrap();
                store
                    .landed("sim/jump", &self.orch, "landed at abc1234", true, &["done"])
                    .unwrap();
            }
            End::Cancelled => {
                store.move_to("sim/jump", "cancelled", &s.handle).unwrap();
            }
        }
        s
    }

    fn idle(&self, terminal: &str) {
        self.edit_terminal(terminal, |t| {
            t.insert("status".into(), json!("idle"));
        });
    }

    /// `by` closes the terminal of `s`: the line that restores it, as its record keeps it.
    fn closes_by(&self, by: By, s: &TaskSessionRow) -> String {
        match by {
            By::Sweep => {
                self.sweep_through(&self.hc());
                let swept = self.sweep_through(&self.hc());
                assert_eq!(swept.closed.len(), 1, "{swept:?}");
            }
            By::Finish => assert_eq!(self.finish("sim/jump").len(), 1),
            By::Cleanup => assert_eq!(self.clean(false, &[]).len(), 1),
        }
        assert!(!self.has_terminal(&s.pane), "{by:?}");
        let [record] = <[_; 1]>::try_from(self.store().task_sessions("sim/jump").unwrap()).unwrap();
        assert!(record.closed.is_some(), "{by:?}");
        record.restore
    }

    /// Run `line`, a `just tasks restore SLUG HANDLE` a close recorded, as the command does.
    fn run_restore(&self, line: &str) -> Result<Vec<Started>, Error> {
        let words: Vec<&str> = line.split(' ').collect();
        let [_, _, _, slug, handle] = <[&str; 5]>::try_from(words.as_slice())
            .unwrap_or_else(|_| panic!("a restore line names its task and handle: {line:?}"));
        assert_eq!(words[..3], ["just", "tasks", "restore"], "{line:?}");
        restored(self, slug, Some(handle))
    }
}

/// What a restore must leave of a task as it was.
#[derive(Debug, PartialEq)]
struct Held {
    status: String,
    /// Who holds which role, since when, until when. A role's health is read from its holder's
    /// beats, not written: a resumed session is live again.
    roles: Vec<(String, String, f64, Option<f64>)>,
    fields: serde_json::Value,
}

fn held(task: &Task) -> Held {
    Held {
        status: task.status.clone(),
        roles: (task.roles.iter())
            .map(|r| (r.handle.clone(), r.role.clone(), r.since, r.expires))
            .collect(),
        fields: serde_json::to_value(&task.fields).unwrap(),
    }
}

/// What a restored session of a task that ended `status` is told.
fn asked(handle: &str, status: &str) -> String {
    format!(
        "You were restored after your pane was closed, to be asked: sim/jump is {status}, and this \
         restore gave you no role on it. First run `just tasks callback --as {handle}`, then `just \
         tasks inbox --as {handle}`, and answer on its thread what you are asked there. Claim, \
         move, give a verdict on or land nothing."
    )
}

/// What a restored executor of sim/jump, approved and not landed, is told: its land may still
/// need its branch.
fn mends(handle: &str) -> String {
    format!(
        "You were restored after your pane was closed, to be asked: sim/jump is done, approved and \
         not landed, and this restore gave you no role on it. First run `just tasks callback --as \
         {handle}`, then `just tasks inbox --as {handle}`, and answer on its thread what you are \
         asked there. Mend your own branch when its land or its orchestrator asks (settle a \
         conflict, a red check at the approved tip) and post the tip. Claim, move, give a verdict \
         on or land nothing."
    )
}

#[test]
fn every_close_of_a_finished_session_records_a_restore_that_resumes_it_to_be_asked() {
    for by in [By::Sweep, By::Finish, By::Cleanup] {
        for end in [End::Landed, End::Cancelled] {
            let case = format!("{by:?} of a task {end:?}");
            let w = World::new();
            let s = w.ended_executor(end);
            let line = w.closes_by(by, &s);
            assert_eq!(
                line,
                format!("just tasks restore sim/jump {}", s.handle),
                "{case}"
            );
            let task = w.store().get("sim/jump").unwrap();
            let history = attempts(&w, "sim/jump");

            let [again] = <[_; 1]>::try_from(w.run_restore(&line).unwrap()).unwrap();
            assert!(again.resumed, "{case}");
            assert_eq!(
                last_program(&w)[..3],
                ["claude", "--resume", s.claude_session.as_str()],
                "{case}"
            );
            assert_eq!(
                w.sent(&again.row.pane),
                [asked(&s.handle, end.status())],
                "{case}"
            );
            assert_eq!(w.live(), [again.row.pane.as_str()], "{case}");
            assert_eq!(again.row.closed, None, "{case}");
            assert_eq!(again.row.worktree, s.worktree, "{case}");
            // No attempt: the history is as the close left it, with none live.
            assert_eq!(attempts(&w, "sim/jump"), history, "{case}");
            assert_eq!(
                w.store().live_attempts("sim/jump").unwrap(),
                Vec::<String>::new(),
                "{case}"
            );
            // No role, no status, no field: the task is as it was.
            assert_eq!(
                held(&w.store().get("sim/jump").unwrap()),
                held(&task),
                "{case}"
            );
        }
    }
}

#[test]
fn a_restored_finished_session_closes_again_once_idle_and_its_line_restores_it_again() {
    let w = World::new();
    let s = w.ended_executor(End::Landed);
    let line = w.closes_by(By::Sweep, &s);
    let [again] = <[_; 1]>::try_from(w.run_restore(&line).unwrap()).unwrap();
    w.idle(&again.row.pane);
    let line = w.closes_by(By::Sweep, &again.row);
    assert_eq!(line, format!("just tasks restore sim/jump {}", s.handle));
    let [third] = <[_; 1]>::try_from(w.run_restore(&line).unwrap()).unwrap();
    assert_eq!(w.sent(&third.row.pane), [asked(&s.handle, "done")]);
    assert_eq!(attempts(&w, "sim/jump").len(), 1, "the launch's alone");
}

#[test]
fn on_a_task_approved_and_not_landed_its_executor_may_mend_its_branch_and_its_reviewer_answers() {
    // What `approved` says of an executor whose terminal closed while its task waits on its land:
    // it is restored first, though its task reads done, and may be asked to mend its branch.
    let w = World::new();
    let claude = |role: &str| Ask {
        role: role.into(),
        kind: Some("claude".into()),
        ..w.ask("sim/jump")
    };
    let executor = w.try_launch(&claude("executor")).unwrap().row;
    w.store().claim("sim/jump", &executor.handle).unwrap();
    w.store()
        .move_to("sim/jump", "review", &executor.handle)
        .unwrap();
    let reviewer = w.try_launch(&claude("reviewer")).unwrap().row;
    w.store()
        .verdict("sim/jump", &reviewer.handle, "approve", "ok")
        .unwrap();
    let task = w.store().get("sim/jump").unwrap();
    assert!(symphony_board::orchestration::unlanded(&task).is_some());
    w.idle(&executor.pane);
    w.idle(&reviewer.pane);
    assert_eq!(w.clean(false, &[]).len(), 2);
    for (s, told) in [
        (&executor, mends(&executor.handle)),
        (&reviewer, asked(&reviewer.handle, "done")),
    ] {
        let records = w.store().task_sessions("sim/jump").unwrap();
        let record = records.iter().find(|r| r.handle == s.handle).unwrap();
        assert!(record.closed.is_some(), "{}", s.role);
        let [again] = <[_; 1]>::try_from(w.run_restore(&record.restore).unwrap()).unwrap();
        assert_eq!(w.sent(&again.row.pane), [told], "{}", s.role);
    }
    assert_eq!(held(&w.store().get("sim/jump").unwrap()), held(&task));
    assert_eq!(attempts(&w, "sim/jump").len(), 2, "the launches' alone");
}

#[test]
fn an_unconfirmed_restore_of_a_finished_session_kills_its_terminal_and_records_nothing() {
    let mut w = World::new();
    let s = w.ended_executor(End::Cancelled);
    let line = w.closes_by(By::Finish, &s);
    let before = w.store().task_sessions("sim/jump").unwrap();
    let history = attempts(&w, "sim/jump");
    w.set("FAKE_HC_DEAF", "1");
    let problem = refused(w.run_restore(&line));
    let address = w
        .calls_of(&["rm"])
        .pop()
        .map(|c| c[1].clone())
        .expect("the new terminal was removed");
    assert_ne!(address, s.pane);
    assert_eq!(
        problem,
        format!(
            "the agent in terminal {address} did not start working on its first message (its \
             status when it went in: idle)"
        )
    );
    assert_eq!(w.calls_of(&["kill", &address]).len(), 1);
    assert!(w.addresses().is_empty());
    assert_eq!(w.store().task_sessions("sim/jump").unwrap(), before);
    assert_eq!(attempts(&w, "sim/jump"), history);
}

#[test]
fn a_reviewer_launch_on_a_task_that_closed_meanwhile_resumes_no_reviewer() {
    let w = World::new();
    let executor = w.f.session("worker");
    w.store().claim("sim/jump", &executor).unwrap();
    w.store().move_to("sim/jump", "review", &executor).unwrap();
    let ask = Ask {
        role: "reviewer".into(),
        kind: Some("claude".into()),
        ..w.ask("sim/jump")
    };
    let s = w.try_launch(&ask).unwrap().row;
    let line = {
        w.idle(&s.pane);
        w.close(&s.handle).unwrap().restore
    };
    assert_eq!(line, format!("just tasks restore sim/jump {}", s.handle));
    // The task is cancelled once the launch has read it open: right after its first hc call.
    let cancelled = Cell::new(false);
    let hc = Hooked {
        after: Box::new(|_| {
            if !cancelled.replace(true) {
                w.store()
                    .move_to("sim/jump", "cancelled", &executor)
                    .unwrap();
            }
        }),
        ..Hooked::new(&w)
    };
    let runs = w.calls_of(&["run"]).len();
    assert_eq!(
        refused(launch(w.store(), &hc, &w.machine(), &ask)),
        "sim/jump is cancelled: no reviewer is resumed on it"
    );
    assert!(cancelled.get());
    assert_eq!(w.calls_of(&["run"]).len(), runs, "no terminal started");
    let [record] = <[_; 1]>::try_from(w.store().task_sessions("sim/jump").unwrap()).unwrap();
    assert!(record.closed.is_some());
}

#[test]
fn a_restore_of_a_finished_session_whose_run_hc_refuses_starts_nothing_and_reopens_nothing() {
    let mut w = World::new();
    let s = w.ended_executor(End::Landed);
    let line = w.closes_by(By::Cleanup, &s);
    let before = w.store().task_sessions("sim/jump").unwrap();
    let history = attempts(&w, "sim/jump");
    w.set("FAKE_HC_FAIL", "run");
    assert_eq!(
        refused(w.run_restore(&line)),
        "hc run: fake_failure: run failed"
    );
    assert!(w.addresses().is_empty());
    assert_eq!(w.store().task_sessions("sim/jump").unwrap(), before);
    assert_eq!(attempts(&w, "sim/jump"), history);
}
