//! The runs the board's machines recorded (`Store::keep_run`, `Store::runs_of`): each as its
//! recorder last said it, never back from its end; read by task, by commit and by the commit of
//! main an aside names; one that goes on no longer once nobody has said so for an hour; none, and
//! no other command hindered, on a board without the step.

use crate::common::{Fixture, HOST, NOW, Seed, database, refused};
use serde_json::json;
use symphony_board::cli::machine_work::recorded::{Phase, RETAIN, Record, Step};
use symphony_board::live::Live;
use symphony_board::schema::{ADDED, RUNS};
use symphony_board::{Opening, Schema, Store};

const TIP: &str = "1111111111111111111111111111111111111111";
const MAIN: &str = "2222222222222222222222222222222222222222";

/// The run numbered `n` for `task` at `commit`: finished with `exit`, or still running.
fn run(n: u32, task: &str, commit: &str, exit: Option<i32>) -> Record {
    Record {
        version: 1,
        operation_id: format!("{n:032x}"),
        parent_id: None,
        phase: Phase::Test,
        label: "just test".into(),
        state: if exit.is_some() {
            Step::Finished
        } else {
            Step::Running
        },
        handle: Some("amber-heron".into()),
        task: Some(task.into()),
        checkout: "/checkout".into(),
        branch: None,
        commit: Some(commit.into()),
        machine_id: None,
        host: "elsewhere".into(),
        pid: 10,
        child_pid: Some(11),
        queued_at: 1000.0,
        started_at: Some(1000.0),
        ended_at: exit.map(|_| 1010.0),
        beat_at: 1005.0,
        exit_code: exit,
        signal: None,
        reason: String::new(),
        run: None,
        reading: None,
        invocation: None,
    }
}

fn of(store: &Store, tasks: &[&str], commits: &[&str]) -> Vec<Record> {
    let tasks: Vec<String> = tasks.iter().map(|task| task.to_string()).collect();
    store.runs_of(&tasks, commits).unwrap()
}

#[test]
fn a_run_reads_as_its_recorder_last_said_it_and_never_goes_back_from_its_end() {
    let f = Fixture::new(Seed::default());
    let going = run(1, "p/a", TIP, None);
    f.store.keep_run(&going).unwrap();
    assert_eq!(of(&f.store, &["p/a"], &[]), std::slice::from_ref(&going));
    // Finished by a sweep, which cannot say how its command ended; then by its own recorder.
    let mut swept = run(1, "p/a", TIP, Some(0));
    swept.exit_code = None;
    let ended = run(1, "p/a", TIP, Some(1));
    for (said, stands) in [
        (&swept, &swept),
        (&going, &swept),
        (&ended, &ended),
        (&swept, &ended),
        (&going, &ended),
        (&run(1, "p/a", TIP, Some(0)), &ended),
    ] {
        f.store.keep_run(said).unwrap();
        assert_eq!(of(&f.store, &["p/a"], &[]), std::slice::from_ref(stands));
    }
}

#[test]
fn runs_are_read_by_task_by_commit_and_by_the_commit_of_main_an_aside_names() {
    let f = Fixture::new(Seed::default());
    f.task("p/a");
    let (a, b) = (run(1, "p/a", TIP, Some(0)), run(2, "p/b", TIP, Some(0)));
    let main = run(3, "p/c", MAIN, Some(1));
    for run in [&a, &b, &main] {
        f.store.keep_run(run).unwrap();
    }
    assert_eq!(of(&f.store, &["p/a"], &[]), std::slice::from_ref(&a));
    assert_eq!(of(&f.store, &["p/a"], &[TIP]), [a.clone(), b]);
    assert_eq!(of(&f.store, &[], &[MAIN]), std::slice::from_ref(&main));
    f.store
        .raw()
        .row("task", "p/a")
        .set(json!({"fields": {"_board": {"run_asides": [{"main": MAIN}]}}}))
        .unwrap();
    assert_eq!(of(&f.store, &["p/a"], &[]), [a, main]);
}

#[test]
fn a_run_goes_on_only_while_it_was_said_within_the_hour_and_an_old_row_goes() {
    let f = Fixture::new(Seed::default());
    let (going, done) = (run(1, "p/a", TIP, None), run(2, "p/a", TIP, Some(0)));
    for run in [&going, &done] {
        f.store.keep_run(run).unwrap();
        let row = f.store.raw().row("run", run.operation_id.as_str());
        row.add("at", -(RETAIN + 1.0)).unwrap();
    }
    assert_eq!(
        of(&f.store, &["p/a"], &[]),
        std::slice::from_ref(&done),
        "its end stands"
    );
    f.store.keep_run(&going).unwrap();
    assert_eq!(of(&f.store, &["p/a"], &[]), [going.clone(), done.clone()]);
    let row = f.store.raw().row("run", done.operation_id.as_str());
    row.add("at", -31.0 * 24.0 * 3600.0).unwrap();
    let next = run(3, "p/a", TIP, Some(0));
    f.store.keep_run(&next).unwrap();
    assert_eq!(of(&f.store, &["p/a"], &[]), [going, next]);
}

/// The board of a build before the step, and this one, which may not move a project's live board
/// its repository commits no source of.
#[test]
fn a_board_without_the_step_keeps_no_run_and_reads_none() {
    let db = database();
    let step = ADDED.iter().position(|step| *step == RUNS).unwrap();
    let schema = Schema::of_this_contract(i64::try_from(step).unwrap());
    let open = |how: &Opening| {
        Store::opening_on(
            db.another(),
            Box::new(|| NOW),
            Box::new(|_| false),
            HOST,
            how,
        )
        .unwrap()
    };
    open(&Opening::write().at(schema));
    let common = std::env::temp_dir().join(format!("runs-{}", db.database()));
    std::fs::create_dir_all(&common).unwrap();
    let live = Live {
        project: "fixture".into(),
        common: common.clone(),
    };
    let store = open(&Opening::write().live(Some(live)));
    assert_eq!(of(&store, &["p/a"], &[TIP]), []);
    refused(store.keep_run(&run(1, "p/a", TIP, Some(0))));
    let _ = std::fs::remove_dir_all(common);
}
