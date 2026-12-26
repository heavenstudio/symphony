//! Each stamp's reader at a tip and at a later commit, and which stamps a task needs at a tip.

use super::*;
use crate::stamps::Catalogue;

const TIP: &str = "4be91c2aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const LATER: &str = "7c0ffee1bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const SLUG: &str = "tools/x";
const FOLDER: &str = "artifacts/tools/x/";

fn post(id: i64, kind: &str, sender: &str, text: &str) -> Message {
    Message {
        id,
        slug: SLUG.into(),
        sender: sender.into(),
        recipient: None,
        kind: kind.into(),
        text: text.into(),
        ts: 100.0 * f64::from(u16::try_from(id).expect("a small id")),
    }
}

fn strings(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

fn assessed(stamps: &[&str], tip: Option<&str>) -> Needs {
    Needs {
        stamps: strings(stamps),
        tip: tip.map(str::to_string),
        by: "slate-owl".into(),
        why: "a store query and its test".into(),
        import: None,
    }
}

#[test]
fn a_line_names_the_tip_by_its_whole_id_or_a_word_it_starts_with() {
    assert!(names(&format!("approve: {TIP}: green"), TIP));
    assert!(names("approve 4be91c2: read it", TIP));
    assert!(names("at 4be91c2aaaa.", TIP));
    // Too short, another commit, a word that is no commit, upper case: none names it.
    for text in [
        "4be91c",
        "approve 7c0ffee1",
        "defaced",
        "4BE91C2",
        "",
        "x4be91c2",
    ] {
        assert!(!names(text, TIP), "{text:?}");
    }
    assert_eq!(named("approve: 7c0ffee1, then 4be91c2"), Some("7c0ffee1"));
    assert_eq!(named("approve: looks good"), None);
}

#[test]
fn a_task_needs_its_assessments_stamps_on_the_tip_it_read_and_the_defaults_back_elsewhere() {
    let catalogue = Catalogue::symphony();
    assert_eq!(needed(&catalogue, None, Some(TIP)), ["review"]);
    assert_eq!(needed(&catalogue, None, None), ["review"]);
    // On the tip it read, an assessment lowers what the task needs: none at all, or tests alone.
    let none = assessed(&[], Some(TIP));
    assert_eq!(
        needed(&catalogue, Some(&none), Some(TIP)),
        Vec::<String>::new()
    );
    let tests = assessed(&["tests"], Some(TIP));
    assert_eq!(needed(&catalogue, Some(&tests), Some(TIP)), ["tests"]);
    // A commit after it, a branch gone, or an assessment of the brief brings the defaults back.
    assert_eq!(
        needed(&catalogue, Some(&tests), Some(LATER)),
        ["tests", "review"]
    );
    assert_eq!(needed(&catalogue, Some(&tests), None), ["tests", "review"]);
    let brief = assessed(&["owner", "tests"], None);
    assert_eq!(
        needed(&catalogue, Some(&brief), Some(TIP)),
        ["tests", "review", "owner"]
    );
    // An assessment adds what it names wherever it stands, in the catalogue's order.
    let all = assessed(&["owner", "pictures", "review", "tests"], Some(TIP));
    assert_eq!(
        needed(&catalogue, Some(&all), Some(TIP)),
        ["tests", "review", "pictures", "owner"]
    );
    // A stamp the catalogue no longer has is none; a project's defaults are its own.
    let written = Catalogue::parse("[stamps.tests]\ndefault = true\n").unwrap();
    let gone = assessed(&["review", "pictures"], Some(TIP));
    assert_eq!(
        needed(&written, Some(&gone), Some(TIP)),
        Vec::<String>::new()
    );
    assert_eq!(needed(&written, Some(&gone), Some(LATER)), ["tests"]);
    assert_eq!(needed(&written, None, Some(TIP)), ["tests"]);
}

/// A run of `label` for `task` at `commit` as the recorder keeps it, begun at `id` thousand
/// seconds, finished with `exit` unless `state` says otherwise.
fn run(
    id: u8,
    task: &str,
    label: &str,
    phase: Phase,
    commit: &str,
    state: Step,
    exit: i32,
) -> Record {
    let started = 1000.0 * f64::from(id);
    Record {
        version: 1,
        operation_id: format!("{id:032x}"),
        parent_id: None,
        phase,
        label: label.into(),
        state,
        handle: Some(format!("agent-{id}")),
        task: Some(task.into()),
        checkout: "/checkout".into(),
        branch: Some(SLUG.into()),
        commit: Some(commit.into()),
        machine_id: None,
        host: "host".into(),
        pid: 10,
        child_pid: (state != Step::Queued).then_some(11),
        queued_at: started - 5.0,
        started_at: (state != Step::Queued).then_some(started),
        ended_at: (state == Step::Finished).then_some(started + 60.0),
        beat_at: started,
        exit_code: (state == Step::Finished).then_some(exit),
        signal: None,
        reason: String::new(),
        run: None,
        reading: None,
        invocation: None,
    }
}

fn ours(task: &str) -> bool {
    task == SLUG || task == "tools/x/work"
}

use Phase::{Build, Test};
use Step::{Finished, Queued, Running};

#[test]
fn tests_are_met_by_the_newest_run_of_each_command_at_the_tip_green_with_a_test_among_them() {
    let runs = [
        run(1, SLUG, "just test-rs", Test, TIP, Finished, 101),
        run(2, SLUG, "just lint-rs", Build, TIP, Finished, 0),
        // Work under it counts, and its rerun of the test is the newest: green.
        run(3, "tools/x/work", "just test-rs", Test, TIP, Finished, 0),
        // Another task's run, and one of no task, at the same commit, count for nothing.
        run(4, "tools/y", "just test-rs", Test, TIP, Finished, 1),
    ];
    let mut unattributed = run(5, SLUG, "just test-rs", Test, TIP, Finished, 1);
    unattributed.task = None;
    let runs = [runs.as_slice(), &[unattributed]].concat();
    let reading = tests(&runs, TIP, ours);
    assert_eq!(
        reading,
        Reading {
            met: true,
            by: Some("agent-3".into()),
            at: Some(3060.0),
            commit: Some(TIP.into()),
            detail: "Green at 4be91c2: `just test-rs`, `just lint-rs`".into(),
            line: None,
            ..Reading::default()
        }
    );
}

#[test]
fn tests_read_at_a_later_commit_are_stale_naming_the_commit_they_last_ran_at() {
    let runs = [
        run(1, SLUG, "just test-rs", Test, TIP, Finished, 0),
        run(2, SLUG, "just lint-rs", Build, TIP, Finished, 0),
    ];
    assert!(tests(&runs, TIP, ours).met);
    let stale = tests(&runs, LATER, ours);
    assert_eq!(
        stale,
        Reading {
            met: false,
            by: Some("agent-2".into()),
            at: Some(2060.0),
            commit: Some(TIP.into()),
            detail: "No build or test at 7c0ffee: the last ran at 4be91c2".into(),
            line: None,
            ..Reading::default()
        }
    );
    let none = tests(&[], TIP, ours);
    assert!(!none.met);
    assert_eq!(none.detail, "No build or test recorded for it at 4be91c2");
    assert_eq!(none.commit.as_deref(), Some(TIP));
}

#[test]
fn tests_are_missing_while_a_command_is_red_still_going_or_no_test_ran() {
    let red = [
        run(1, SLUG, "just test-rs", Test, TIP, Finished, 0),
        run(2, SLUG, "just lint-rs", Build, TIP, Finished, 101),
        run(3, SLUG, "just verify", Test, TIP, Finished, 2),
    ];
    let reading = tests(&red, TIP, ours);
    assert!(!reading.met);
    assert_eq!(
        reading.detail,
        "`just lint-rs` red at 4be91c2: exit 101 (1 more red)"
    );
    let mut signalled = run(1, SLUG, "just test-rs", Test, TIP, Finished, 0);
    signalled.exit_code = None;
    signalled.signal = Some(11);
    assert_eq!(
        tests(&[signalled.clone()], TIP, ours).detail,
        "`just test-rs` red at 4be91c2: ended by signal 11"
    );
    signalled.signal = None;
    assert_eq!(
        tests(&[signalled], TIP, ours).detail,
        "`just test-rs` red at 4be91c2: ended without a status"
    );
    // A red rerun green is green; one still going or queued is not yet.
    let going = [
        run(1, SLUG, "just lint-rs", Build, TIP, Finished, 1),
        run(2, SLUG, "just lint-rs", Build, TIP, Finished, 0),
        run(3, SLUG, "just test-rs", Test, TIP, Running, 0),
        run(4, SLUG, "just client-check", Test, TIP, Queued, 0),
    ];
    let reading = tests(&going, TIP, ours);
    assert!(!reading.met);
    assert_eq!(
        reading.detail,
        "`just test-rs`, `just client-check` still going at 4be91c2"
    );
    let builds = [
        run(1, SLUG, "just lint-rs", Build, TIP, Finished, 0),
        run(2, SLUG, "just symphony-ui-dist", Build, TIP, Finished, 0),
        run(3, SLUG, "a", Build, TIP, Finished, 0),
        run(4, SLUG, "b", Build, TIP, Finished, 0),
    ];
    let reading = tests(&builds, TIP, ours);
    assert!(!reading.met);
    assert_eq!(
        reading.detail,
        "No test ran at 4be91c2: `just lint-rs`, `just symphony-ui-dist`, `a` and 1 more green, \
         no test among them"
    );
}

/// `run` as its recorder keeps it once its log said its runner refused it with `line`.
fn refusal(mut run: Record, line: &str) -> Record {
    let said = serde_json::json!({"pipeline": "test", "trigger": "owner", "refused": line});
    run.run = Some(serde_json::from_value(said).unwrap());
    run
}

const USAGE: &str = "error: unexpected argument 'owner_words' found";

#[test]
fn an_empty_success_supplies_no_green_and_never_clears_an_earlier_red() {
    let label = "just selected --only hooks";
    let mut empty = run(2, SLUG, label, Test, TIP, Finished, 0);
    empty.run = Some(serde_json::from_value(serde_json::json!({
        "pipeline": "test", "trigger": "owner", "no_tests": "no selected check reported completion"
    })).unwrap());
    assert!(!tests(std::slice::from_ref(&empty), TIP, ours).met);
    let red = run(1, SLUG, label, Test, TIP, Finished, 1);
    assert_eq!(
        reds(&[red.clone(), empty.clone()], TIP, ours),
        [(label.into(), "exit 1".into())]
    );
    let other = run(3, SLUG, "cargo test --test focused", Test, TIP, Finished, 0);
    assert!(tests(&[empty.clone(), other], TIP, ours).met);
    // A forged empty reason on a failed command must not hide its failure.
    empty.exit_code = Some(1);
    assert_eq!(refused(&empty), None);
    assert!(!tests(&[empty], TIP, ours).met);
}

/// A command its runner refused is no run of it at the tip: no red where the other runs are
/// green, no green that could stand for a test, and nothing that clears a real red.
#[test]
fn a_run_its_runner_refused_is_neither_a_red_nor_a_green_at_the_tip() {
    let typed = "just test-rs --test hooks own_names owner_words";
    let never_ran = refusal(run(3, SLUG, typed, Test, TIP, Finished, 1), USAGE);
    assert_eq!(refused(&never_ran), Some(USAGE));
    assert_eq!(red(&never_ran).as_deref(), Some("exit 1"));
    let green = [
        run(1, SLUG, "just lint-rs", Build, TIP, Finished, 0),
        run(2, SLUG, "just test-rs", Test, TIP, Finished, 0),
        never_ran.clone(),
    ];
    let reading = tests(&green, TIP, ours);
    assert!(reading.met, "{reading:?}");
    assert_eq!(
        reading.detail,
        "Green at 4be91c2: `just lint-rs`, `just test-rs`"
    );
    assert_eq!(reading.by.as_deref(), Some("agent-2"));
    assert_eq!(reds(&green, TIP, ours), []);
    // The same record without its refusal is the red it was: exit 1 alone tells nothing.
    let mut plain = green.clone();
    plain[2].run = None;
    assert_eq!(
        tests(&plain, TIP, ours).detail,
        format!("`{typed}` red at 4be91c2: exit 1")
    );
    // A failing test, a compile error, a timeout, a crash and a SIGKILL are reds beside it, whatever
    // it says.
    for (exit, signal, why) in [
        (Some(101), None, "exit 101"),
        (Some(124), None, "exit 124"),
        (Some(137), None, "exit 137"),
        (None, Some(9), "ended by signal 9"),
        (None, Some(11), "ended by signal 11"),
    ] {
        let mut failed = run(4, SLUG, "just test-rs -p board", Test, TIP, Finished, 0);
        (failed.exit_code, failed.signal) = (exit, signal);
        let runs = [green.as_slice(), &[failed]].concat();
        let reading = tests(&runs, TIP, ours);
        assert!(!reading.met);
        assert_eq!(
            reading.detail,
            format!("`just test-rs -p board` red at 4be91c2: {why}")
        );
        assert_eq!(
            reds(&runs, TIP, ours),
            [("just test-rs -p board".to_string(), why.to_string())]
        );
    }
    // It clears no red of its own command, and stands for no green of it either: the run of the
    // command before it there is still its newest.
    let after_red = [
        run(1, SLUG, typed, Test, TIP, Finished, 101),
        never_ran.clone(),
    ];
    assert_eq!(
        tests(&after_red, TIP, ours).detail,
        format!("`{typed}` red at 4be91c2: exit 101")
    );
    let after_green = [
        run(1, SLUG, typed, Test, TIP, Finished, 0),
        never_ran.clone(),
    ];
    assert!(tests(&after_green, TIP, ours).met);
    // A package Cargo does not find, as a reviewer typed it at a green tip on 2026-12-01, is no
    // red there; nor does it clear a red of the command beside it.
    let mistyped = refusal(
        run(
            3,
            SLUG,
            "just test-rs -p symphony --test hooks",
            Test,
            TIP,
            Finished,
            101,
        ),
        "error: package ID specification `symphony` did not match any packages",
    );
    let green_then = [green[0].clone(), green[1].clone(), mistyped.clone()];
    assert!(tests(&green_then, TIP, ours).met);
    assert_eq!(reds(&green_then, TIP, ours), []);
    let red_then = [
        run(1, SLUG, "just test-rs", Test, TIP, Finished, 101),
        mistyped,
    ];
    assert_eq!(
        reds(&red_then, TIP, ours),
        [("just test-rs".to_string(), "exit 101".to_string())]
    );
    // Alone at the tip it is no test run there, and the reading says what was typed.
    let alone = [
        run(1, SLUG, "just test-rs", Test, LATER, Finished, 0),
        never_ran.clone(),
    ];
    let reading = tests(&alone, TIP, ours);
    assert!(!reading.met);
    assert_eq!(
        reading.detail,
        format!("No build or test evidence at 4be91c2: `{typed}` did not qualify ({USAGE})")
    );
    assert_eq!(reading.commit.as_deref(), Some(TIP));
    let builds = [
        run(1, SLUG, "just lint-rs", Build, TIP, Finished, 0),
        never_ran.clone(),
    ];
    assert_eq!(
        tests(&builds, TIP, ours).detail,
        "No test ran at 4be91c2: `just lint-rs` green, no test among them"
    );
    // Refused at another commit, it is not the last the task ran there.
    let elsewhere = [
        run(1, SLUG, "just test-rs", Test, LATER, Finished, 0),
        refusal(run(2, SLUG, typed, Test, LATER, Finished, 1), USAGE),
    ];
    let reading = tests(&elsewhere, TIP, ours);
    assert_eq!(
        reading.detail,
        "No build or test at 4be91c2: the last ran at 7c0ffee"
    );
    assert_eq!(reading.by.as_deref(), Some("agent-1"));
    // A refusal is read of a finished run alone.
    let mut going = never_ran.clone();
    going.state = Running;
    assert_eq!(refused(&going), None);
    // The check's gate reads its newest run that ran, and the runs at the tip name it apart.
    let check = [
        run(1, SLUG, typed, Test, TIP, Finished, 0),
        never_ran.clone(),
    ];
    assert_eq!(
        newest_of(&check, TIP, typed).unwrap().handle.as_deref(),
        Some("agent-1")
    );
    assert!(newest_of(&[never_ran], TIP, typed).is_none());
    let found = at_tip(&after_red, TIP, ours);
    assert_eq!(numbered(&found), (vec![(1, vec![])], vec![]));
    assert_eq!(found.refused, [&after_red[1]]);
    let found = at_tip(&elsewhere, TIP, ours);
    assert_eq!(numbered(&found), (vec![], vec![1, 2]));
    assert!(found.refused.is_empty());
}

/// A run somebody stopped, by its signal or as a shell reports one, is no run of its command at the
/// tip: it holds nothing, supplies no green and hides no red before it.
#[test]
fn a_run_somebody_stopped_is_neither_a_red_nor_a_green_at_the_tip() {
    let label = "just test-rs -p board";
    for (exit, signal) in [(Some(143), None), (None, Some(15)), (Some(130), None)] {
        let mut halted = run(3, SLUG, label, Test, TIP, Finished, 0);
        (halted.exit_code, halted.signal) = (exit, signal);
        // Another command's green stands beside it.
        let beside = [
            run(1, SLUG, "just test-rs", Test, TIP, Finished, 0),
            halted.clone(),
        ];
        let reading = tests(&beside, TIP, ours);
        assert!(reading.met, "{reading:?}");
        assert_eq!(reading.detail, "Green at 4be91c2: `just test-rs`");
        assert_eq!(reds(&beside, TIP, ours), []);
        assert_eq!(at_tip(&beside, TIP, ours).refused, [&beside[1]]);
        // The run of the same command before it still stands, a red as a green.
        let after = |exit| {
            [
                run(1, SLUG, label, Test, TIP, Finished, exit),
                halted.clone(),
            ]
        };
        assert!(tests(&after(0), TIP, ours).met);
        assert_eq!(
            tests(&after(101), TIP, ours).detail,
            format!("`{label}` red at 4be91c2: exit 101")
        );
        assert_eq!(
            reds(&after(101), TIP, ours),
            [(label.to_string(), "exit 101".to_string())]
        );
        // Alone it is no test run there.
        let reading = tests(&[halted], TIP, ours);
        assert!(!reading.met);
        assert_eq!(
            reading.detail,
            format!(
                "No build or test evidence at 4be91c2: `{label}` did not qualify (stopped before \
                 it ended)"
            )
        );
    }
}

/// The Mac's run began a minute before the build machine wrote the same check as owed, and ended
/// green after it: the debt was paid, and the stamp read it as red.
#[test]
fn a_check_owed_elsewhere_stands_over_no_green_of_it_whichever_began_first() {
    let label = "just check --mac";
    let debt = |id| run(id, SLUG, label, Test, TIP, Finished, 69);
    let ran = |state, exit| run(2, SLUG, label, Test, TIP, state, exit);
    for owed in [debt(1), debt(3)] {
        let at = |state, exit| [ran(state, exit), owed.clone()];
        assert!(tests(&at(Finished, 0), TIP, ours).met);
        assert_eq!(reds(&at(Finished, 0), TIP, ours), []);
        // A run that failed there or is still going pays nothing.
        assert!(!tests(&at(Finished, 101), TIP, ours).met);
        assert!(!tests(&at(Running, 0), TIP, ours).met);
        // A run stopped before it ended pays nothing, nor does another command's or another
        // commit's green.
        let elsewhere = run(2, SLUG, label, Test, "0ther", Finished, 0);
        let other = run(2, SLUG, "just check", Test, TIP, Finished, 0);
        for beside in [ran(Finished, 143), elsewhere, other] {
            assert_eq!(
                reds(&[beside, owed.clone()], TIP, ours),
                [(label.to_string(), "exit 69".to_string())]
            );
        }
    }
    // Any other red that began after a green is the newest, and stands.
    let later = run(3, SLUG, label, Test, TIP, Finished, 1);
    assert_eq!(
        reds(&[ran(Finished, 0), later], TIP, ours),
        [(label.to_string(), "exit 1".to_string())]
    );
}

/// A stop once something had failed clears no failure: the run is a red, over a green before it too,
/// and the same run whose log told of none is passed over.
#[test]
fn a_run_stopped_after_a_failure_is_a_red_naming_it() {
    use crate::cli::machine_work::recorded::{Invocation, Stopped};
    let label = "just test-rs -p board";
    let before = run(1, SLUG, label, Test, TIP, Finished, 0);
    let halted = |failed: Option<&str>| {
        let mut halted = run(2, SLUG, label, Test, TIP, Finished, 143);
        halted.invocation = Some(Invocation {
            stopped: Some(Stopped {
                failed: failed.map(str::to_string),
            }),
            ..Invocation::default()
        });
        [before.clone(), halted]
    };
    let why = "exit 143, stopped after a failure: test a ... FAILED";
    let failed = halted(Some("test a ... FAILED"));
    assert!(!tests(&failed, TIP, ours).met);
    assert_eq!(
        reds(&failed, TIP, ours),
        [(label.to_string(), why.to_string())]
    );
    assert!(tests(&halted(None), TIP, ours).met);
}

/// What [`at_tip`] holds, by operation number: each command's newest and the runs before it, then
/// the runs elsewhere.
fn numbered(found: &AtTip<'_>) -> (Vec<(u8, Vec<u8>)>, Vec<u8>) {
    let n = |run: &Record| u8::from_str_radix(&run.operation_id, 16).unwrap();
    let commands = (found.commands.iter())
        .map(|command| {
            (
                n(command.newest),
                command.before.iter().map(|r| n(r)).collect(),
            )
        })
        .collect();
    (commands, found.elsewhere.iter().map(|r| n(r)).collect())
}

#[test]
fn at_the_tip_each_command_is_its_newest_run_with_those_before_and_other_commits_apart() {
    let runs = [
        run(4, SLUG, "just test-rs", Test, TIP, Finished, 0),
        run(1, SLUG, "just test-rs", Test, LATER, Finished, 0),
        run(2, SLUG, "just test-rs", Test, TIP, Finished, 101),
        run(3, SLUG, "just lint-rs", Build, TIP, Finished, 0),
        // Work under it counts; another task's, and one of no commit, do not.
        run(5, "tools/x/work", "just test-rs", Test, TIP, Running, 0),
        run(6, "tools/y", "just lint-rs", Build, TIP, Finished, 1),
    ];
    let mut no_commit = run(7, SLUG, "just test-rs", Test, TIP, Finished, 0);
    no_commit.commit = None;
    let runs = [runs.as_slice(), &[no_commit]].concat();
    // In the order each command was first run at the tip, begun times deciding, not the files'.
    assert_eq!(
        numbered(&at_tip(&runs, TIP, ours)),
        (vec![(5, vec![2, 4]), (3, vec![])], vec![1])
    );
    assert_eq!(
        numbered(&at_tip(&runs, LATER, ours)),
        (vec![(1, vec![])], vec![2, 3, 4, 5])
    );
    assert_eq!(at_tip(&[], TIP, ours), AtTip::default());
}

#[test]
fn the_newest_run_of_a_command_at_the_tip_is_whoever_ran_it() {
    let check = "just symphony-cli docs-audit --check";
    let mut unattributed = run(3, SLUG, check, Test, TIP, Finished, 1);
    unattributed.task = None;
    let runs = [
        run(1, SLUG, check, Test, TIP, Finished, 0),
        run(2, "tools/y", check, Test, LATER, Finished, 0),
        unattributed,
        run(4, SLUG, "just lint-rs", Build, TIP, Finished, 0),
    ];
    let newest = newest_of(&runs, TIP, check).unwrap();
    assert_eq!((newest.task.as_deref(), newest.exit_code), (None, Some(1)));
    assert_eq!(
        newest_of(&runs, LATER, check).unwrap().handle.as_deref(),
        Some("agent-2")
    );
    assert!(newest_of(&runs, TIP, "just verify").is_none());
    assert!(newest_of(&[], TIP, check).is_none());
}

#[test]
fn a_picture_is_a_file_under_the_tasks_artifacts_folder_or_an_upload() {
    for shown in [
        "artifacts/tools/x/wide.png",
        "Before and after at 4be91c2: artifacts/tools/x/phone-dark.PNG, artifacts/tools/x/b.jpg.",
        "/Users/me/wt/artifacts/tools/x/shots/a.webp",
        "![wide](/artifacts/uploads/0123abcd.png)",
        "http://127.0.0.1:8765/artifacts/uploads/0123abcd.jpg",
        "`artifacts/tools/x/a.jpeg`",
        "(artifacts/tools/x/a.gif)",
    ] {
        assert!(shows_picture(shown, FOLDER), "{shown:?}");
    }
    for not in [
        "artifacts/tools/x/",
        "artifacts/tools/x/notes.md",
        "artifacts/tools/x/.png",
        "artifacts/tools/y/wide.png",
        "artifacts/tools/x-2/wide.png",
        "my-artifacts/tools/x/wide.png",
        "[report](/artifacts/uploads/0123abcd.pdf)",
        "wide.png",
    ] {
        assert!(!shows_picture(not, FOLDER), "{not:?}");
    }
    assert_eq!(folder("artifacts", SLUG), FOLDER);
    assert_eq!(folder("out/", SLUG), "out/tools/x/");
}

#[test]
fn pictures_are_met_by_a_post_naming_the_tip_and_stale_at_a_later_commit() {
    let thread = [
        post(
            1,
            "msg",
            "teal-merlin",
            "Wide and phone at 4be91c2: artifacts/tools/x/wide.png",
        ),
        // The board's own line and a post with no picture count for nothing.
        post(
            2,
            "system",
            "board",
            "artifacts/tools/x/wide.png at 7c0ffee1",
        ),
        post(3, "msg", "teal-merlin", "tip 7c0ffee1: tests green"),
    ];
    let met = pictures(&thread, TIP, FOLDER);
    assert_eq!(
        met,
        Reading {
            met: true,
            by: Some("teal-merlin".into()),
            at: Some(100.0),
            commit: Some(TIP.into()),
            detail: "Pictures at 4be91c2, posted by teal-merlin".into(),
            line: Some(1),
            ..Reading::default()
        }
    );
    let stale = pictures(&thread, LATER, FOLDER);
    assert!(!stale.met);
    assert_eq!(stale.commit.as_deref(), Some("4be91c2"));
    assert_eq!(stale.detail, "Pictures posted at 4be91c2, none at 7c0ffee");
    assert_eq!(stale.line, Some(1));
    // An upload, named by its 64 hex digits, which name no commit, stands on none.
    let upload = format!("![a]({UPLOADS}{}.png)", "ab12".repeat(16));
    let unnamed = [post(4, "msg", "owner", &upload)];
    let reading = pictures(&unnamed, TIP, FOLDER);
    assert!(!reading.met);
    assert_eq!(reading.commit, None);
    assert_eq!(
        reading.detail,
        "Pictures posted naming no commit, none at 4be91c2"
    );
    let none = pictures(&[], TIP, FOLDER);
    assert_eq!(
        (none.met, none.detail.as_str()),
        (false, "No picture posted at 4be91c2")
    );
}

#[test]
fn the_owners_stamp_is_the_owners_approve_naming_the_tip_and_stale_at_a_later_commit() {
    let thread = [
        // Another's approve, a word in the middle and the board's record are no owner's approve.
        post(1, "msg", "slate-owl", &format!("approve {TIP}")),
        post(2, "msg", "owner", "I approve 4be91c2"),
        post(3, "system", "owner", "approve 4be91c2"),
        post(4, "msg", "owner", &format!("approve {TIP}")),
    ];
    assert!(!owner_approves(&thread[0]) && !owner_approves(&thread[1]));
    assert!(!owner_approves(&thread[2]) && owner_approves(&thread[3]));
    assert!(owner_approves(&post(
        5,
        "msg",
        "owner",
        "Approve: 4be91c2, looks right"
    )));
    assert_eq!(
        owner(&thread, TIP),
        Reading {
            met: true,
            by: Some("owner".into()),
            at: Some(400.0),
            commit: Some(TIP.into()),
            detail: "Approved by the owner at 4be91c2".into(),
            line: Some(4),
            ..Reading::default()
        }
    );
    let stale = owner(&thread, LATER);
    assert!(!stale.met);
    assert_eq!(stale.commit.as_deref(), Some(TIP));
    assert_eq!(
        stale.detail,
        "The owner approved 4be91c2, not the tip 7c0ffee"
    );
    let unnamed = owner(&[post(6, "msg", "owner", "approve")], TIP);
    assert_eq!(
        (unnamed.met, unnamed.detail.as_str()),
        (
            false,
            "The owner approved naming no commit, not the tip 4be91c2"
        )
    );
    let none = owner(&thread[..3], TIP);
    assert_eq!(
        (none.met, none.by, none.detail.as_str()),
        (false, None, "Waits on the owner's approve of 4be91c2")
    );
}

/// The owner's approve said in chat and recorded by the task's orchestrator is the board's line
/// under the recorder's handle: it meets the stamp at the tip it names as the owner's, the reading
/// naming who recorded it, and is stale at a later commit as the owner's own line is.
#[test]
fn the_owners_approve_recorded_from_chat_meets_the_stamp_as_the_owners_naming_its_recorder() {
    let line = recorded_line(
        TIP,
        "approved, but those two things need fixing",
        "coral-badger",
    );
    assert_eq!(
        line,
        format!(
            "owner approved {TIP} in chat: \"approved, but those two things need fixing\"; \
             recorded by coral-badger"
        )
    );
    let thread = [post(4, "system", "coral-badger", &line)];
    assert_eq!(recorded(&thread[0]), Some(TIP));
    assert!(!owner_approves(&thread[0]), "no line the owner typed");
    let met = owner(&thread, TIP);
    assert_eq!(
        met,
        Reading {
            met: true,
            by: Some("owner".into()),
            at: Some(400.0),
            commit: Some(TIP.into()),
            detail: "Approved by the owner at 4be91c2, recorded from chat by coral-badger".into(),
            line: Some(4),
            cards: Vec::new(),
            recorded: Some("coral-badger".into()),
            carry: None,
        }
    );
    // On a board whose deciders are others, it is still the owner's.
    let deciders = ["ana".to_string()];
    assert_eq!(owner_by(&thread, TIP, &deciders, None), met);
    let stale = owner(&thread, LATER);
    assert_eq!(
        (stale.met, stale.commit.as_deref(), stale.detail.as_str()),
        (
            false,
            Some(TIP),
            "The owner approved 4be91c2, recorded from chat by coral-badger, not the tip 7c0ffee"
        )
    );
    assert_eq!(stale.recorded.as_deref(), Some("coral-badger"));
    // The person at the machine is named as they are shown.
    let machine = MachinePerson {
        name: "stefano".into(),
        shown: "stefano".into(),
    };
    assert_eq!(
        owner_by(&thread, TIP, &[], Some(&machine)).detail,
        "Approved by stefano at 4be91c2, recorded from chat by coral-badger"
    );
    // The owner's own approve of the tip after it stands as theirs, no recorder named.
    let typed = [
        thread[0].clone(),
        post(5, "msg", "owner", &format!("approve {TIP}")),
    ];
    let theirs = owner(&typed, TIP);
    assert_eq!(
        (theirs.line, theirs.recorded),
        (Some(5), None),
        "the newest approve naming the tip"
    );
}

/// Only the board's own line, under a session's handle, starting as the board writes it and naming
/// a whole commit, records the owner's approve; the tip is the word it names, never a commit the
/// owner's quoted words name.
#[test]
fn only_the_boards_line_records_the_owners_approve_and_its_tip_is_the_word_it_names() {
    let line = recorded_line(TIP, "ship it", "coral-badger");
    for (kind, sender, text) in [
        // A session's own post saying the same, the owner's board line, and others' shapes.
        ("msg", "coral-badger", line.as_str()),
        ("verdict", "coral-badger", line.as_str()),
        ("system", "owner", line.as_str()),
        (
            "system",
            "coral-badger",
            "owner approved 4be91c2 in chat: \"ok\"; recorded by x",
        ),
        (
            "system",
            "coral-badger",
            &format!("owner approved {TIP}: \"ok\""),
        ),
        (
            "system",
            "coral-badger",
            &format!("owner approved {}g in chat: \"ok\"", &TIP[..39]),
        ),
        (
            "system",
            "coral-badger",
            &format!("gate pictures waived at {TIP}: ok; by x"),
        ),
        ("system", "coral-badger", "owner approved é"),
    ] {
        let post = post(4, kind, sender, text);
        assert_eq!(recorded(&post), None, "{kind} {sender} {text}");
        assert!(!owner(&[post], TIP).met, "{kind} {sender} {text}");
    }
    // Words quoting another commit name none it records: at that commit it is stale.
    let quoting = recorded_line(TIP, "approve 7c0ffee, the later one", "coral-badger");
    let thread = [post(4, "system", "coral-badger", &quoting)];
    assert!(owner(&thread, TIP).met);
    let later = owner(&thread, LATER);
    assert_eq!((later.met, later.commit.as_deref()), (false, Some(TIP)));
}

/// A decider's approve on the thread meets the stamp as the owner's does, named as theirs; one
/// who holds no decide, or a line of the board's under their name, is no approve. Who decides is
/// the board's now: the same approve meets it only while its sender is among `deciders`.
#[test]
fn a_deciders_approve_on_the_thread_meets_the_owners_stamp_and_only_while_they_decide() {
    let deciders = ["ana".to_string()];
    let theirs = post(4, "msg", "ana", &format!("approve {TIP}"));
    assert!(approves_by(&theirs, &deciders));
    assert!(!approves_by(&theirs, &[]), "a revoke withdraws it");
    assert!(!owner_approves(&theirs));
    assert!(!approves_by(
        &post(5, "system", "ana", &format!("approve {TIP}")),
        &deciders
    ));
    assert!(!approves_by(
        &post(6, "msg", "bob", &format!("approve {TIP}")),
        &deciders
    ));
    assert!(approves_by(
        &post(7, "msg", "owner", &format!("approve {TIP}")),
        &deciders
    ));
    let met = owner_by(std::slice::from_ref(&theirs), TIP, &deciders, None);
    assert_eq!(
        met,
        Reading {
            met: true,
            by: Some("ana".into()),
            at: Some(400.0),
            commit: Some(TIP.into()),
            detail: "Approved by ana at 4be91c2".into(),
            line: Some(4),
            ..Reading::default()
        }
    );
    let stale = owner_by(std::slice::from_ref(&theirs), LATER, &deciders, None);
    assert_eq!(
        (stale.met, stale.detail.as_str()),
        (false, "ana approved 4be91c2, not the tip 7c0ffee")
    );
    let unnamed = owner_by(&[post(8, "msg", "ana", "approve")], TIP, &deciders, None);
    assert_eq!(
        unnamed.detail,
        "ana approved naming no commit, not the tip 4be91c2"
    );
    let waits = owner_by(&[], TIP, &deciders, None);
    assert_eq!(
        (waits.met, waits.detail.as_str()),
        (
            false,
            "Waits on an approve of the owner's or a decider's of 4be91c2"
        )
    );
    assert_eq!(
        owner_by(std::slice::from_ref(&theirs), TIP, &[], None),
        owner(std::slice::from_ref(&theirs), TIP)
    );
    // Her approve of the cards, read for a board where she decides, is named hers.
    let cards = owner_with_by(&[], TIP, &deciders, None, || Approval {
        posted: Posted::Approved {
            cards: strings(&["layout"]),
        },
        by: "ana".into(),
        merged: Vec::new(),
        stands: 0,
    });
    assert_eq!(
        (cards.met, cards.by.as_deref(), cards.detail.as_str()),
        (
            true,
            Some("ana"),
            "Approved by ana on card layout, at 4be91c2"
        )
    );
    let changed = owner_with_by(&[], TIP, &deciders, None, || Approval {
        posted: Posted::Changed {
            cards: strings(&["layout"]),
            commit: LATER.into(),
        },
        by: "ana".into(),
        merged: Vec::new(),
        stands: 0,
    });
    assert!(
        changed.detail.ends_with(
            "; ana's approve of card layout came before 7c0ffee, which \
                                   changes more than the owner's lines"
        ),
        "{}",
        changed.detail
    );
    let nowhere = std::path::Path::new("/nowhere");
    assert!(owner_at_by(std::slice::from_ref(&theirs), TIP, nowhere, &deciders, None).met);
    assert!(!owner_at_by(std::slice::from_ref(&theirs), TIP, nowhere, &[], None).met);
}

/// The one reader of the `owner` stamp: the thread's approve of the tip first, the cards the branch
/// posted asked only without it; met by the cards, it names them and stands on no thread line.
#[test]
fn the_owners_stamp_is_met_by_the_thread_or_else_by_the_cards_the_branch_posted() {
    let approve = [post(4, "msg", "owner", &format!("approve {TIP}"))];
    let cards = |names: &[&str]| Posted::Approved {
        cards: strings(names),
    };
    // The thread's approve of the tip stands without asking the cards.
    let thread = owner_with(&approve, TIP, || panic!("the cards are not asked"));
    assert_eq!(thread, owner(&approve, TIP));
    // No approve of the tip on the thread: the cards' approve stands, naming them.
    for thread in [
        &[][..],
        &[post(5, "msg", "owner", &format!("approve {LATER}"))],
    ] {
        assert_eq!(
            owner_with(thread, TIP, || cards(&["layout"])),
            Reading {
                met: true,
                by: Some("owner".into()),
                at: None,
                commit: Some(TIP.into()),
                detail: "Approved by the owner on card layout, at 4be91c2".into(),
                line: None,
                cards: strings(&["layout"]),
                recorded: None,
                carry: None,
            }
        );
    }
    let two = owner_with(&[], TIP, || cards(&["layout", "colour"]));
    assert_eq!(
        two.detail,
        "Approved by the owner on cards layout, colour, at 4be91c2"
    );
    // Nothing of the cards: the thread's reading as it is.
    assert_eq!(owner_with(&[], TIP, || Posted::Nothing), owner(&[], TIP));
    // An approve of the cards a commit came after: the thread's reading, saying which commit.
    let changed = owner_with(&[], TIP, || Posted::Changed {
        cards: strings(&["layout"]),
        commit: LATER.into(),
    });
    assert_eq!(
        (changed.met, changed.cards.len(), changed.detail.as_str()),
        (
            false,
            0,
            "Waits on the owner's approve of 4be91c2; the owner's approve of card layout came \
             before 7c0ffee, which changes more than the owner's lines"
        )
    );
    // `owner_at` reads the cards in the checkout it names; none there, the thread's reading.
    let nowhere = std::path::Path::new("/nowhere");
    assert_eq!(owner_at(&[], TIP, nowhere), owner(&[], TIP));
    assert!(owner_at(&approve, TIP, nowhere).met);
}

/// The person at the machine, once named, is named by how they are shown in every sentence the
/// `owner` stamp's reading says of their approve, written under `owner` or under their name; it
/// waits on their approve by that name while nobody else decides, and on nobody named while others
/// do.
#[test]
fn the_owner_stamp_names_the_machines_person_by_how_they_are_shown() {
    let stefano = crate::people::MachinePerson {
        name: "stefano".into(),
        shown: "Stefano".into(),
    };
    let machine = Some(&stefano);
    let alone = strings(&["stefano"]);
    for by in ["owner", "stefano"] {
        let theirs = [post(4, "msg", by, &format!("approve {TIP}"))];
        let met = owner_by(&theirs, TIP, &alone, machine);
        assert_eq!(
            (met.met, met.by.as_deref(), met.detail.as_str()),
            (true, Some(by), "Approved by Stefano at 4be91c2")
        );
        let stale = owner_by(&theirs, LATER, &alone, machine);
        assert_eq!(
            stale.detail,
            "Stefano approved 4be91c2, not the tip 7c0ffee"
        );
    }
    assert_eq!(
        owner_by(&[], TIP, &alone, machine).detail,
        "Waits on Stefano's approve of 4be91c2"
    );
    assert_eq!(
        owner_by(&[], TIP, &strings(&["ana", "stefano"]), machine).detail,
        "Waits on an approve of the owner's or a decider's of 4be91c2"
    );
    assert_eq!(
        owner_by(&[], TIP, &[], None).detail,
        "Waits on the owner's approve of 4be91c2",
        "while they gave no name, as before"
    );
    let cards = owner_with_by(&[], TIP, &alone, machine, || Approval {
        posted: Posted::Approved {
            cards: strings(&["layout"]),
        },
        by: "owner".into(),
        merged: Vec::new(),
        stands: 0,
    });
    assert_eq!(
        cards.detail,
        "Approved by Stefano on card layout, at 4be91c2"
    );
    let changed = owner_with_by(&[], TIP, &alone, machine, || Approval {
        posted: Posted::Changed {
            cards: strings(&["layout"]),
            commit: LATER.into(),
        },
        by: "owner".into(),
        merged: Vec::new(),
        stands: 0,
    });
    assert!(
        changed.detail.ends_with("; Stefano's approve of card layout came before 7c0ffee, which changes more than the owner's lines"),
        "{}",
        changed.detail
    );
}

/// The commit the owner approved before the merges of the default branch that make the tip.
const EARLIER: &str = "a1b2c3d4cccccccccccccccccccccccccccccccc";
/// A merge of the default branch between [`EARLIER`] and the tip.
const BETWEEN: &str = "e5f6a7b8dddddddddddddddddddddddddddddddd";

/// What git says of the tip where the cards say nothing: `merged` the commits only merges of the
/// default branch came after, none of which an approve carries from by itself.
fn merges(merged: &[&str]) -> Approval {
    Approval {
        posted: Posted::Nothing,
        by: "owner".into(),
        merged: strings(merged),
        stands: 0,
    }
}

/// Over clean merges the owner's approve carries by itself, met with no reviewer; past one settled
/// or changed by hand, it waits on one as below.
#[test]
fn the_owners_approve_carries_by_itself_as_far_as_the_merges_let_it() {
    let read = |from: &str| {
        let approve = [post(4, "msg", "owner", &format!("approve {from}"))];
        owner_with_by(&approve, TIP, &[], None, || Approval {
            stands: 1,
            ..merges(&[BETWEEN, EARLIER])
        })
    };
    let met = read(BETWEEN);
    assert_eq!(
        (met.met, met.commit.as_deref(), met.detail.as_str()),
        (
            true,
            Some(TIP),
            "Approved by the owner at e5f6a7b, carried over 1 merge of the default branch to \
             4be91c2"
        )
    );
    let waits = read(EARLIER);
    assert!(!waits.met);
    assert!(waits.detail.ends_with("once a fresh reviewer approves it"));
}

/// A fresh reviewer's verdict on the thread.
fn verdict(id: i64, text: &str) -> Message {
    post(id, "verdict", "teal-merlin", text)
}

/// The owner's approve of an earlier commit carries to a tip only merges of the default branch
/// came after: it waits on a fresh reviewer's approve of the tip, never on the owner, and stands
/// once the thread's newest review verdict is one.
#[test]
fn the_owners_approve_carries_over_merges_of_the_default_branch_once_a_reviewer_approves_the_tip() {
    let approve = post(4, "msg", "owner", &format!("approve {}", &EARLIER[..7]));
    let carried = |thread: &[Message]| owner_with(thread, TIP, || Posted::Nothing);
    let read = |thread: &[Message], merged: &[&str]| {
        owner_with_by(thread, TIP, &[], None, || merges(merged))
    };
    // A merge settled by hand, no reviewer's approve of it yet: it waits on one.
    let waits = read(std::slice::from_ref(&approve), &[EARLIER]);
    assert_eq!(
        waits,
        Reading {
            met: false,
            by: Some("owner".into()),
            at: Some(400.0),
            commit: Some(EARLIER.into()),
            detail: "Approved by the owner at a1b2c3d, carried over 1 merge of the default branch \
                     to 4be91c2 once a fresh reviewer approves it"
                .into(),
            line: Some(4),
            cards: Vec::new(),
            recorded: None,
            carry: Some(Carry {
                from: EARLIER.into(),
                reviewer: None,
            }),
        }
    );
    // A fresh reviewer's approve naming the tip: it stands there.
    let reviewed = [
        approve.clone(),
        verdict(5, &format!("approve: {TIP}: the merge keeps the page")),
    ];
    let met = read(&reviewed, &[EARLIER]);
    assert_eq!(
        (
            met.met,
            met.commit.as_deref(),
            met.line,
            met.detail.as_str()
        ),
        (
            true,
            Some(TIP),
            Some(4),
            "Approved by the owner at a1b2c3d, carried over 1 merge of the default branch to \
             4be91c2, which teal-merlin approved"
        )
    );
    assert_eq!(
        met.carry.and_then(|carry| carry.reviewer),
        Some(("teal-merlin".into(), 5))
    );
    // Two merges since: the approve of the commit below both carries, as one of the first does.
    let two = read(&reviewed, &[BETWEEN, EARLIER]);
    assert!(two.met, "{}", two.detail);
    assert!(two.detail.contains("over 2 merges of the default branch"));
    let first = [
        post(4, "msg", "owner", &format!("approve {BETWEEN}")),
        reviewed[1].clone(),
    ];
    assert!(read(&first, &[BETWEEN, EARLIER]).met);
    // A commit of the task's own after the approve: nothing carries, the owner is asked again.
    let asked = read(&reviewed, &[]);
    assert_eq!(
        (asked.met, asked.carry.clone(), asked.detail.as_str()),
        (
            false,
            None,
            "The owner approved a1b2c3d, not the tip 4be91c2"
        )
    );
    assert_eq!(asked, carried(&reviewed));
    // A commit below the one the walk ended on is none it carries from.
    assert_eq!(read(&reviewed, &[BETWEEN]).carry, None);
}

/// Only the thread's newest review verdict, an approve naming the tip, is the reviewer's approve an
/// owner's approve carries by: one of an earlier commit, a changes after it, a message saying
/// approve, or an approve naming no commit, and it waits on a reviewer still.
#[test]
fn only_the_newest_review_verdict_approving_the_tip_carries_the_owners_approve() {
    let approve = post(4, "msg", "owner", &format!("approve {EARLIER}"));
    let approves = |text: &str| verdict(5, text);
    let tip = format!("approve: {TIP}: read the merge");
    assert_eq!(reviewed(&[approves(&tip)], TIP).map(|v| v.id), Some(5));
    for thread in [
        vec![approves(&format!("approve: {EARLIER}: read the work"))],
        vec![
            approves(&tip),
            verdict(6, "changes: the merge lost a field"),
        ],
        vec![post(5, "msg", "teal-merlin", &tip)],
        vec![approves("approve: read it")],
        vec![approves(&format!("approved {TIP}"))],
        vec![],
    ] {
        assert_eq!(reviewed(&thread, TIP), None, "{thread:?}");
        let mut thread = thread;
        thread.insert(0, approve.clone());
        let reading = owner_with_by(&thread, TIP, &[], None, || merges(&[EARLIER]));
        assert!(!reading.met, "{thread:?}");
        assert!(
            reading
                .detail
                .ends_with("once a fresh reviewer approves it")
        );
    }
    // A landing's line or a done after the approve is no review verdict: the approve stands.
    let landed = [
        approves(&tip),
        verdict(6, "done: landed tools/x on main at 0123456789ab"),
    ];
    assert_eq!(reviewed(&landed, TIP).map(|v| v.id), Some(5));
}

/// The owner's approve recorded from chat, and a decider's, carry as the owner's own line does:
/// each named as its reading names it at the tip, the reviewer last.
#[test]
fn an_approve_recorded_from_chat_or_a_deciders_carries_as_the_owners_does() {
    let review = verdict(6, &format!("approve: {TIP}: read the merge"));
    let chat = post(
        4,
        "system",
        "coral-badger",
        &recorded_line(EARLIER, "approved", "coral-badger"),
    );
    let read = |thread: &[Message], deciders: &[String]| {
        owner_with_by(thread, TIP, deciders, None, || merges(&[EARLIER]))
    };
    let recorded = read(&[chat.clone(), review.clone()], &[]);
    assert_eq!(
        (
            recorded.met,
            recorded.recorded.as_deref(),
            recorded.detail.as_str()
        ),
        (
            true,
            Some("coral-badger"),
            "Approved by the owner at a1b2c3d, recorded from chat by coral-badger, carried over \
             1 merge of the default branch to 4be91c2, which teal-merlin approved"
        )
    );
    let waits = read(std::slice::from_ref(&chat), &[]);
    assert_eq!((waits.met, waits.line), (false, Some(4)));
    let deciders = strings(&["ana"]);
    let hers = post(5, "msg", "ana", &format!("approve {EARLIER}"));
    let theirs = read(&[hers.clone(), review.clone()], &deciders);
    assert_eq!(
        (theirs.met, theirs.by.as_deref()),
        (true, Some("ana")),
        "{}",
        theirs.detail
    );
    assert!(
        theirs
            .detail
            .starts_with("Approved by ana at a1b2c3d, carried")
    );
    // Her approve while she decides nothing carries nothing.
    assert_eq!(read(&[hers, review], &[]).carry, None);
}

/// The thread's approve of the tip, and the cards' approve, stand before any carry: neither asks
/// a reviewer. Cards a commit came after leave the carry to stand, else say that commit.
#[test]
fn an_approve_of_the_tip_or_of_the_cards_stands_before_a_carry() {
    let earlier = post(4, "msg", "owner", &format!("approve {EARLIER}"));
    let tip = post(5, "msg", "owner", &format!("approve {TIP}"));
    let both = [earlier.clone(), tip];
    let direct = owner_with_by(&both, TIP, &[], None, || merges(&[EARLIER]));
    assert_eq!((direct.met, direct.carry), (true, None));
    let cards = owner_with_by(std::slice::from_ref(&earlier), TIP, &[], None, || {
        Approval {
            posted: Posted::Approved {
                cards: strings(&["layout"]),
            },
            ..merges(&[EARLIER])
        }
    });
    assert_eq!((cards.met, cards.carry, cards.cards.len()), (true, None, 1));
    let changed = |merged: &[&str]| {
        owner_with_by(std::slice::from_ref(&earlier), TIP, &[], None, || {
            Approval {
                posted: Posted::Changed {
                    cards: strings(&["layout"]),
                    commit: LATER.into(),
                },
                ..merges(merged)
            }
        })
    };
    assert!(changed(&[EARLIER]).carry.is_some());
    assert!(
        changed(&[])
            .detail
            .ends_with("which changes more than the owner's lines")
    );
}

fn decision(red: &Record) -> super::super::run_asides::Aside {
    super::super::run_asides::Aside {
        task: SLUG.into(),
        run: red.operation_id.clone(),
        tip: TIP.into(),
        by: "fresh-reader".into(),
        why: format!("fails on main at {LATER} without this branch"),
        main: Some(LATER.into()),
    }
}

fn recorded_decision(
    aside: &super::super::run_asides::Aside,
    runs: &[Record],
) -> super::super::run_asides::Aside {
    aside.line(runs, &ours).unwrap();
    aside.clone()
}

#[test]
fn a_baseline_red_is_set_aside_at_one_tip_with_who_why_and_focused_green_evidence() {
    let baseline = run(1, "release/main", "just check", Test, LATER, Finished, 1);
    let red = run(2, SLUG, "just check", Test, TIP, Finished, 1);
    let focus = run(3, SLUG, "cargo test --test focused", Test, TIP, Finished, 0);
    let mut runs = vec![baseline, red.clone(), focus];
    let aside = decision(&red);
    let decisions = [recorded_decision(&aside, &runs)];
    assert!(!tests(&runs, TIP, ours).met);
    let reading = tests_with_asides(&runs, TIP, ours, &decisions);
    assert!(reading.met, "{reading:?}");
    assert!(
        reading
            .detail
            .contains("set aside at 4be91c2 by fresh-reader")
    );
    assert!(reading.detail.contains(&aside.why));
    assert!(reading.detail.contains("main 7c0ffee red in run"));
    assert!(reds_with_asides(&runs, TIP, ours, &decisions).is_empty());
    assert_eq!(
        runs[1].exit_code,
        Some(1),
        "the recorded failure remains red"
    );
    // Setting a red aside never supplies a green test; a build alone cannot replace it either.
    assert!(!tests_with_asides(&runs[..2], TIP, ours, &decisions).met);
    runs[2].phase = Build;
    assert!(!tests_with_asides(&runs, TIP, ours, &decisions).met);
    runs[2].phase = Test;
    // A new attempt of the same command needs its own decision.
    runs.push(run(4, SLUG, "just check", Test, TIP, Finished, 1));
    assert!(!tests_with_asides(&runs, TIP, ours, &decisions).met);
    runs.pop();
    // So does the same check owed to another machine after it.
    let debt = run(4, SLUG, "just check", Test, TIP, Finished, 69);
    runs.push(debt.clone());
    assert!(!tests_with_asides(&runs, TIP, ours, &decisions).met);
    assert_eq!(
        reds_with_asides(&runs, TIP, ours, &decisions),
        [("just check".to_string(), "exit 69".to_string())]
    );
    let owed = [recorded_decision(&decision(&debt), &runs)];
    assert!(tests_with_asides(&runs, TIP, ours, &owed).met);
    runs.pop();
    // The newest recorded baseline result is authoritative, including an unfinished rerun.
    let upper = super::super::run_asides::Aside {
        main: Some(LATER.to_ascii_uppercase()),
        ..aside.clone()
    };
    assert!(upper.checked(&runs, TIP, &ours).is_ok());
    for state in [Finished, Running, Queued] {
        runs.push(run(5, "release/main", "just check", Test, LATER, state, 0));
        assert!(!tests_with_asides(&runs, TIP, ours, &decisions).met);
        assert!(upper.checked(&runs, TIP, &ours).is_err());
        assert!(
            aside
                .checked(&runs, TIP, &ours)
                .unwrap_err()
                .contains("not a finished red")
        );
        runs.pop();
    }
    let mut unknown = run(5, "release/main", "just check", Test, LATER, Finished, 0);
    unknown.exit_code = None;
    runs.push(unknown);
    assert!(
        aside.checked(&runs, TIP, &ours).is_err(),
        "a lost recorder is no proof of a baseline failure"
    );
    runs.pop();
    runs.push(run(
        6,
        "release/main",
        "just check",
        Test,
        &LATER.to_ascii_uppercase(),
        Finished,
        0,
    ));
    assert!(
        aside.checked(&runs, TIP, &ours).is_err(),
        "the same commit with uppercase hex is still the recorded green baseline"
    );
    runs.pop();
    assert!(!tests_with_asides(&runs, LATER, ours, &decisions).met);
}

#[test]
fn a_run_decision_refuses_bad_bindings_and_only_reads_the_reserved_field() {
    use super::super::run_asides::{FIELD, of};
    use std::collections::BTreeMap;
    let red = run(1, SLUG, "just check", Test, TIP, Finished, 1);
    let focus = run(2, SLUG, "cargo test focused", Test, TIP, Finished, 0);
    let runs = [red.clone(), focus];
    let aside = decision(&red);
    let recorded = recorded_decision(&aside, &runs);
    assert!(
        aside
            .line(&runs, &ours)
            .unwrap()
            .contains("no recorded result of `just check` on main at 7c0ffee")
    );
    let fields = |namespace: &str, value| {
        BTreeMap::from([(
            namespace.to_string(),
            BTreeMap::from([(FIELD.to_string(), value)]),
        )])
    };
    let data = serde_json::json!([aside]);
    assert_eq!(
        of(&fields("_board", data.clone()), SLUG),
        std::slice::from_ref(&aside)
    );
    assert!(of(&fields("plugin", data.clone()), SLUG).is_empty());
    assert!(
        of(&fields("_board", serde_json::json!(data.to_string())), SLUG).is_empty(),
        "quoted JSON grants nothing"
    );
    assert!(
        of(
            &fields("_board", serde_json::json!({"unrecognized": true})),
            SLUG
        )
        .is_empty()
    );
    assert!(
        of(&fields("_board", data), "tools/other").is_empty(),
        "a decision stays with its task"
    );
    for invalid in [
        super::super::run_asides::Aside {
            why: " ".into(),
            ..aside.clone()
        },
        super::super::run_asides::Aside {
            by: "".into(),
            ..aside.clone()
        },
        super::super::run_asides::Aside {
            tip: "short".into(),
            ..aside.clone()
        },
        super::super::run_asides::Aside {
            main: Some("short".into()),
            ..aside.clone()
        },
        super::super::run_asides::Aside {
            main: Some(TIP.into()),
            ..aside.clone()
        },
        super::super::run_asides::Aside {
            run: "unknown".into(),
            ..aside.clone()
        },
        super::super::run_asides::Aside {
            run: format!("{:032x}", 99),
            ..aside.clone()
        },
        super::super::run_asides::Aside {
            run: runs[1].operation_id.clone(),
            ..aside.clone()
        },
    ] {
        assert!(invalid.checked(&runs, TIP, &ours).is_err(), "{invalid:?}");
    }
    let elsewhere = [Record {
        task: Some("tools/elsewhere".into()),
        ..red
    }];
    assert!(aside.checked(&elsewhere, TIP, &ours).is_err());
    // No main claim is distinct from a claim that could not be corroborated.
    let unclaimed = super::super::run_asides::Aside {
        main: None,
        why: "the invocation was mistaken".into(),
        ..aside.clone()
    };
    assert!(
        unclaimed
            .line(&runs, &ours)
            .unwrap()
            .contains("no main claim")
    );
    // The latest decision for the same operation is the one that is shown.
    let updated = super::super::run_asides::Aside {
        why: "a more precise reason".into(),
        ..aside
    };
    let reading = tests_with_asides(
        &runs,
        TIP,
        ours,
        &[recorded, recorded_decision(&updated, &runs)],
    );
    assert!(reading.met);
    assert!(reading.detail.contains("a more precise reason"));
    assert!(!reading.detail.contains("fails on main at"));
}

#[test]
fn a_reason_claiming_main_is_checked_even_without_a_separate_baseline_field() {
    use super::super::run_asides::Aside;
    let red = run(1, SLUG, "just check", Test, TIP, Finished, 1);
    let mut baseline = run(2, "release/main", "just check", Test, LATER, Finished, 0);
    let inferred = Aside {
        main: None,
        ..decision(&red)
    };
    assert_eq!(inferred.main_claim(), Some(LATER));
    assert!(
        inferred
            .checked(&[red.clone(), baseline.clone()], TIP, &ours)
            .unwrap_err()
            .contains("not a finished red")
    );
    baseline.exit_code = Some(1);
    let runs = [red.clone(), baseline];
    assert!(inferred.checked(&runs, TIP, &ours).is_ok());
    let shortened = Aside {
        why: format!("fails on main at `{}`, without this branch", &LATER[..7]),
        ..decision(&red)
    };
    assert!(shortened.checked(&runs, TIP, &ours).is_ok());
    let unresolved = Aside {
        main: None,
        ..shortened
    };
    assert_eq!(unresolved.main_claim(), Some(&LATER[..7]));
    assert!(unresolved.checked(&runs, TIP, &ours).is_err());
    let contradicted = Aside {
        main: Some(EARLIER.into()),
        ..inferred
    };
    assert_eq!(
        contradicted.checked(&runs, TIP, &ours).unwrap_err(),
        "the reason and the main claim name different commits"
    );
}

#[test]
fn abbreviated_labels_cannot_hide_different_recorded_arguments() {
    let recorded = |mut run: Record, arg: &str| {
        run.run = Some(
            serde_json::from_value(
                serde_json::json!({"pipeline": "test", "trigger": "owner", "argv": ["check", arg]}),
            )
            .unwrap(),
        );
        run
    };
    let red = recorded(run(1, SLUG, "just check", Test, TIP, Finished, 1), "--all");
    let other = recorded(
        run(2, SLUG, "just check", Test, TIP, Finished, 0),
        "--focused",
    );
    assert!(!same_command(&red, &other));
    assert!(!tests(&[red.clone(), other.clone()], TIP, ours).met);
    let rerun = recorded(run(3, SLUG, "just check", Test, TIP, Finished, 0), "--all");
    assert!(tests(&[red.clone(), other, rerun], TIP, ours).met);
    let baseline = recorded(
        run(4, "release/main", "just check", Test, LATER, Finished, 0),
        "--focused",
    );
    assert!(newest_like(&[baseline], LATER, &red).is_none());
}

#[test]
fn baseline_commands_match_across_checkout_paths_without_losing_selectors() {
    let recorded = |mut run: Record, checkout: &str, arg: &str| {
        run.checkout = checkout.into();
        run.run = Some(serde_json::from_value(serde_json::json!({"pipeline": "test", "trigger": "owner", "argv": ["just", "--justfile", format!("{checkout}/justfile"), "check", arg]})).unwrap());
        run
    };
    let red = recorded(
        run(1, SLUG, "just check", Test, TIP, Finished, 1),
        "/worktree",
        "--all",
    );
    let main = recorded(
        run(2, "release/main", "just check", Test, LATER, Finished, 0),
        "/main",
        "--all",
    );
    assert!(same_command(&red, &main));
    let asides = [decision(&red)];
    let focus = run(3, SLUG, "cargo test focused", Test, TIP, Finished, 0);
    let runs = [red.clone(), main, focus];
    assert!(asides[0].checked(&runs, TIP, &ours).is_err());
    assert!(
        !tests_with_asides(&runs, TIP, ours, &asides).met,
        "a recorded green on main contradicts the claim even across checkout paths"
    );
    let other = recorded(
        run(3, "release/main", "just check", Test, LATER, Finished, 0),
        "/main",
        "--focused",
    );
    assert!(!same_command(&red, &other));
    assert_eq!(argument("/worktree", "/worktree/"), ".");
    assert_eq!(
        argument("/worktree-old/justfile", "/worktree"),
        "/worktree-old/justfile"
    );
    assert_eq!(argument("/absolute", ""), "/absolute");
}
