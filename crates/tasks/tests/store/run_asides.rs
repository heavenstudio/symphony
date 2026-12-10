//! Run decisions on a real scratch board: caller authority, history and atomic audit/field writes.

use super::common::{Fixture, Seed, refused};
use serde_json::json;
use symphony_board::NewTask;
use symphony_board::cli::machine_work::recorded::Record;
use symphony_board::stamps::run_asides::{Aside, of};

const SLUG: &str = "tools/query";
const TIP: &str = "4be91c2aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const MAIN: &str = "7c0ffee1bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

fn run(n: u32, task: &str, tip: &str, exit: i32) -> Record {
    serde_json::from_value(json!({
        "version": 1, "operation_id": format!("{n:032x}"), "phase": "test",
        "state": "finished", "label": "just check", "task": task, "commit": tip,
        "checkout": "/checkout", "host": "host", "pid": 1,
        "queued_at": f64::from(n), "started_at": f64::from(n),
        "ended_at": f64::from(n) + 1.0, "beat_at": f64::from(n),
        "exit_code": exit, "reason": ""
    }))
    .unwrap()
}

fn aside() -> Aside {
    Aside {
        task: SLUG.into(),
        run: format!("{:032x}", 1),
        tip: TIP.into(),
        by: "spoofed-author".into(),
        why: format!("fails on main at {MAIN} without this branch"),
        main: Some(MAIN.into()),
    }
}

fn worked() -> (Fixture, String, String) {
    let f = Fixture::new(Seed::default());
    let (orch, exe) = (f.session("orchestrator"), f.session("worker"));
    f.task_with(NewTask::new(SLUG, "A change", &orch));
    f.store.take_role(SLUG, &orch, "orchestrator").unwrap();
    f.store.claim(SLUG, &exe).unwrap();
    (f, orch, exe)
}

#[test]
fn owner_reviewer_and_current_orchestrator_keep_every_decision_and_derive_its_author() {
    let (f, orch, exe) = worked();
    let reviewer = f.session("reviewer");
    f.store.move_to(SLUG, "review", &exe).unwrap();
    f.store.take_role(SLUG, &reviewer, "reviewer").unwrap();
    f.store
        .set_field(SLUG, "plugin", "kept", &json!(23), &orch)
        .unwrap();
    let red = run(1, SLUG, TIP, 1);
    for actor in [&orch, &reviewer, "owner"] {
        let task = f
            .store
            .set_run_aside(&aside(), actor, std::slice::from_ref(&red))
            .unwrap();
        let all = of(&task.fields, SLUG);
        assert_eq!(all.last().unwrap().by, actor);
        assert_eq!(task.fields["plugin"]["kept"], json!(23));
        let line = f.store.thread(SLUG).unwrap().pop().unwrap();
        assert_eq!(line.sender, actor);
        assert_eq!(line.kind, "system");
        assert!(
            line.text
                .contains(&format!("by {actor}: fails on main at {MAIN}"))
        );
        assert!(!line.text.contains("spoofed-author"));
    }
    assert_eq!(of(&f.store.get(SLUG).unwrap().fields, SLUG).len(), 3);
    assert_eq!(red.exit_code, Some(1));
    let named = f.other().for_machine("stefano");
    let task = named.set_run_aside(&aside(), "stefano", &[red]).unwrap();
    assert_eq!(of(&task.fields, SLUG).last().unwrap().by, "stefano");
}

#[test]
fn executor_and_unrelated_sessions_cannot_decide_even_after_the_executor_becomes_orchestrator() {
    let (f, orch, exe) = worked();
    let outsider = f.session("orchestrator");
    let unrelated_reviewer = f.session("reviewer");
    let runs = [run(1, SLUG, TIP, 1)];
    let before = f.said(SLUG);
    for actor in [&exe, &outsider, &unrelated_reviewer, "unknown"] {
        assert!(f.store.set_run_aside(&aside(), actor, &runs).is_err());
    }
    assert_eq!(f.said(SLUG), before);
    assert!(of(&f.store.get(SLUG).unwrap().fields, SLUG).is_empty());
    f.store.release(SLUG, &exe, Some("executor")).unwrap();
    f.store.hand_over(SLUG, &orch, &exe).unwrap();
    assert!(
        refused(f.store.set_run_aside(&aside(), &exe, &runs)).contains("even after a role change")
    );
    assert!(
        refused(f.store.set_run_aside(&aside(), &orch, &runs)).contains("current orchestrator")
    );
    assert!(of(&f.store.get(SLUG).unwrap().fields, SLUG).is_empty());
}

#[test]
fn executing_a_work_slice_also_excludes_a_later_orchestrator() {
    let (f, orch, _) = worked();
    let slice = f.session("worker");
    f.task_with(NewTask {
        parent: Some(SLUG.into()),
        ..NewTask::new("tools/query/slice", "A slice", &orch)
    });
    f.store.claim("tools/query/slice", &slice).unwrap();
    f.store.hand_over(SLUG, &orch, &slice).unwrap();
    assert!(
        refused(
            f.store
                .set_run_aside(&aside(), &slice, &[run(1, SLUG, TIP, 1)])
        )
        .contains("executed tools/query")
    );
}

#[test]
fn validation_refusals_leave_no_field_or_audit_and_an_approved_task_remains_eligible_for_decisions()
{
    let (f, orch, exe) = worked();
    let runs = [run(1, SLUG, TIP, 1), run(2, "release/main", MAIN, 0)];
    let before = f.said(SLUG);
    assert!(refused(f.store.set_run_aside(&aside(), &orch, &runs)).contains("not a finished red"));
    for asked in [
        Aside {
            why: " ".into(),
            ..aside()
        },
        Aside {
            run: format!("{:032x}", 99),
            ..aside()
        },
        Aside {
            tip: MAIN.into(),
            ..aside()
        },
    ] {
        assert!(f.store.set_run_aside(&asked, &orch, &runs[..1]).is_err());
    }
    assert_eq!(f.said(SLUG), before);
    assert!(of(&f.store.get(SLUG).unwrap().fields, SLUG).is_empty());
    let rev = f.session("reviewer");
    f.store.move_to(SLUG, "review", &exe).unwrap();
    f.store.take_role(SLUG, &rev, "reviewer").unwrap();
    f.store
        .verdict(SLUG, &rev, "approve", &format!("{TIP}: good"))
        .unwrap();
    assert_eq!(
        f.store
            .set_run_aside(&aside(), &rev, &runs[..1])
            .unwrap()
            .status,
        "done"
    );
    f.store
        .landed(SLUG, &orch, "landed tools/query on main", false, &["done"])
        .unwrap();
    assert!(
        refused(f.store.set_run_aside(&aside(), "owner", &runs[..1]))
            .contains("a land still to come")
    );
    f.task("tools/cancelled");
    f.store
        .move_to("tools/cancelled", "cancelled", "owner")
        .unwrap();
    let cancelled = Aside {
        task: "tools/cancelled".into(),
        ..aside()
    };
    assert!(
        refused(f.store.set_run_aside(&cancelled, "owner", &runs[..1]))
            .contains("a land still to come")
    );
}

#[test]
fn the_tasks_named_owner_may_decide_but_a_person_without_ownership_may_not() {
    use symphony_board::people::Power;
    let (f, _, _) = worked();
    f.store
        .add_person("ana", &[], &[Power::Decide], "owner")
        .unwrap();
    f.store
        .add_person("bo", &[], &[Power::Speak], "owner")
        .unwrap();
    f.store.hand_task(SLUG, "ana", "owner").unwrap();
    let runs = [run(1, SLUG, TIP, 1)];
    assert!(
        f.other()
            .for_person("ana")
            .set_run_aside(&aside(), "ana", &runs)
            .is_ok()
    );
    assert!(
        f.other()
            .for_person("bo")
            .set_run_aside(&aside(), "bo", &runs)
            .is_err()
    );
}
