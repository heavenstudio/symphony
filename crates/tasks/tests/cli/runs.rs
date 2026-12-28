//! `tasks runs` in a project's checkout on a board of its own, the recorder's runs in a work folder
//! of the test's own (`TASKS_WORK`): each command the task ran at its branch's tip with its newest
//! result, a red then green of one command green with the red said, a run at an earlier tip not
//! shown as this tip's, the project's `[verdicts] check` with no run said; `--tip` reads at another
//! commit; a red run's log named with the tests its end line in the day files says it failed; and
//! its refusals.

use crate::children::Child as _;
use crate::recorder::{SCALE, SCALE_VAR, UNREACHED, git_says, patience};
use crate::slots::in_project;
use crate::{Case, git, scratch};
use std::fs;
use std::path::Path;
use symphony_api::FailedTest;
use symphony_board::cli::machine_work::recorded::{self, FOLDER_VAR, Phase, Record, Run, Step};
use symphony_board::runs::{self, LOCK_WAIT};
use symphony_board::sys::{Command, Stdio, local_minute};

const SLUG: &str = "tools/query";
/// A project whose `[verdicts] check` the regenerator runs on main, as this repository's does.
const MANIFEST: &str = "[project]\nname = \"p\"\n\n[verdicts]\ncheck = [\"just\", \"docs-check\"]\n\n\
                        [land]\ncheck = false\n";

/// A commit on the branch `SLUG` of `root` writing `file`: its id. The main checkout stays on main.
fn commit(root: &Path, file: &str) -> String {
    if git_says(root, &["branch", "--list", SLUG]).is_empty() {
        git(root, &["checkout", "-q", "-b", SLUG]);
    } else {
        git(root, &["checkout", "-q", SLUG]);
    }
    let path = root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, "fn changed() {}\n").unwrap();
    git(root, &["add", file]);
    git(root, &["commit", "-q", "-m", file]);
    let tip = git_says(root, &["rev-parse", "HEAD"]);
    git(root, &["checkout", "-q", "main"]);
    tip
}

/// A run of `label` for `task` at `commit`, by `handle`, kept in `work` as the recorder keeps one
/// that finished with `exit`, begun at `n` thousand seconds and taking `n` seconds.
fn ran(work: &Path, n: u32, task: Option<&str>, label: &str, commit: &str, exit: i32) {
    recorded::keep(work, &finished(n, task, label, commit, exit)).unwrap();
}

/// The record of [`ran`]'s run, not kept.
fn finished(n: u32, task: Option<&str>, label: &str, commit: &str, exit: i32) -> Record {
    let started = 1000.0 * f64::from(n);
    Record {
        version: 1,
        operation_id: format!("{n:032x}"),
        parent_id: None,
        phase: if label.contains("test") {
            Phase::Test
        } else {
            Phase::Build
        },
        label: label.into(),
        state: Step::Finished,
        handle: Some("amber-heron".into()),
        task: task.map(str::to_string),
        checkout: "/checkout".into(),
        branch: Some(SLUG.into()),
        commit: Some(commit.into()),
        machine_id: None,
        host: "host".into(),
        pid: 10,
        child_pid: Some(11),
        queued_at: started,
        started_at: Some(started),
        ended_at: Some(started + f64::from(n)),
        beat_at: started,
        exit_code: Some(exit),
        signal: None,
        reason: String::new(),
        run: None,
        reading: None,
        invocation: None,
    }
}

/// The project, `SLUG` filed and claimed, and the case reading the runs from a work folder of its
/// own: the case, the main checkout and the work folder.
fn project(name: &str) -> (Case, std::path::PathBuf, std::path::PathBuf) {
    let (mut c, root) = in_project(name, MANIFEST);
    let work = scratch(&format!("{name}-work"));
    c.env
        .vars
        .insert(FOLDER_VAR.into(), work.to_string_lossy().into_owned());
    let (orch, exe) = (c.register("orchestrator"), c.register("worker"));
    c.ok(&orch, &["create", SLUG, "A store query"]);
    c.ok(&exe, &["claim", SLUG]);
    (c, root, work)
}

#[test]
fn aside_run_checks_the_main_claim_and_records_the_callers_authority_at_the_current_tip() {
    let (c, root, work) = project("aside-run");
    let main = git_says(&root, &["rev-parse", "main"]);
    let tip = commit(&root, "src/query.rs");
    let task = c.store().get(SLUG).unwrap();
    let orch = task.holders("orchestrator")[0].to_string();
    let exe = task.holders("executor")[0].to_string();
    let outsider = c.register("orchestrator");
    ran(&work, 1, Some("release/main"), "just check", &main, 0);
    ran(&work, 2, Some(SLUG), "just check", &tip, 1);
    ran(&work, 3, Some(SLUG), "just test-rs -p q", &tip, 0);
    let id = format!("{:032x}", 2);
    let why = format!("fails on main at `{}`, without this branch", &main[..8]);
    let args = ["aside-run", SLUG, &id, "--tip", &tip[..8], "--why", &why];
    let before = c.ok("", &["show", SLUG]);
    let contradicted = c.run_as(&orch, &args, "");
    assert_eq!(contradicted.code, 1);
    assert!(contradicted.err.contains("not a finished red"));
    ran(&work, 4, Some("release/main"), "just check", &main, 1);
    for (actor, why) in [
        (exe.as_str(), "executed"),
        (outsider.as_str(), "only its owner"),
        ("owner", "owner acts from the Symphony"),
    ] {
        let refused = c.run_as(actor, &args, "");
        assert_eq!(refused.code, 1, "{}", refused.err);
        assert!(refused.err.contains(why), "{}", refused.err);
    }
    assert_eq!(c.ok("", &["show", SLUG]), before);
    let ids = c.ok("", &["runs", SLUG, "--ids"]);
    assert!(ids.contains(&format!("RUN {id}: `just check`")));
    assert!(ids.contains("TESTS not met"));
    let stale = c.run_as(
        &orch,
        &["aside-run", SLUG, &id, "--tip", &main, "--why", &why],
        "",
    );
    assert_eq!(stale.code, 1);
    assert!(stale.err.contains("not the task's current evidence tip"));
    let forged_main = c.run_as(
        &orch,
        &[
            "aside-run",
            SLUG,
            &id,
            "--tip",
            &tip,
            "--why",
            "baseline",
            "--main",
            &tip,
        ],
        "",
    );
    assert_eq!(forged_main.code, 1);
    assert!(forged_main.err.contains("is not on main"));
    let done = c.ok(&orch, &args);
    assert!(done.contains(&format!("set aside at {} by {orch}", &tip[..7])));
    let printed = c.ok("", &["runs", SLUG]);
    assert!(printed.contains("TESTS met"), "{printed}");
    assert!(printed.contains(&why));
    assert!(printed.contains("red    build  just check"), "{printed}");
    let task = c.store().get(SLUG).unwrap();
    let decisions = symphony_board::stamps::run_asides::of(&task.fields, SLUG);
    assert_eq!(decisions[0].by, orch);
    assert_eq!(decisions[0].main.as_deref(), Some(main.as_str()));
    assert!(
        c.ok("", &["show", SLUG])
            .contains(&format!("by {orch}: {why}"))
    );
}

/// Another machine's runs, the red and the one on main a reason names, which the board alone keeps.
#[test]
fn aside_run_sets_aside_a_red_another_machine_recorded_by_the_run_on_main_it_recorded() {
    let (c, root, _) = project("aside-run-elsewhere");
    let main = git_says(&root, &["rev-parse", "main"]);
    let tip = commit(&root, "src/query.rs");
    let store = c.store();
    let orch = store.get(SLUG).unwrap().holders("orchestrator")[0].to_string();
    let run = |n, task, commit: &str, exit| {
        let run = finished(n, Some(task), "just check", commit, exit);
        store.keep_run(&run).unwrap();
        run.operation_id
    };
    let red = run(2, SLUG, &tip, 1);
    run(1, "release/main", &main, 0);
    let why = format!("fails on main at `{}`", &main[..8]);
    let args = ["aside-run", SLUG, &red, "--tip", &tip, "--why", &why];
    let green = c.run_as(&orch, &args, "");
    assert!(green.err.contains("not a finished red"), "{}", green.err);
    run(3, "release/main", &main, 1);
    assert!(c.ok(&orch, &args).contains("set aside at"));
}

#[test]
fn aside_run_refuses_missing_records_no_repository_and_unknown_commits() {
    let (c, root, _) = project("aside-run-refusals");
    let task = c.store().get(SLUG).unwrap();
    let orch = task.holders("orchestrator")[0].to_string();
    let id = format!("{:032x}", 99);
    let base = git_says(&root, &["rev-parse", "main"]);
    let no_branch = c.run_as(
        &orch,
        &["aside-run", SLUG, &id, "--tip", &base, "--why", "reason"],
        "",
    );
    assert_eq!(no_branch.code, 1);
    assert!(no_branch.err.contains("no branch"));
    let tip = commit(&root, "src/query.rs");
    let args = ["aside-run", SLUG, &id, "--tip", &tip, "--why", "reason"];
    let missing = c.run_as(&orch, &args, "");
    assert_eq!(missing.code, 1);
    assert!(missing.err.contains("recorded operation is not available"));
    for (option, value) in [("--tip", "no-such-tip"), ("--main", "no-such-main")] {
        let mut words = args.to_vec();
        if option == "--tip" {
            words[4] = value;
        } else {
            words.extend([option, value]);
        }
        let refused = c.run_as(&orch, &words, "");
        assert_eq!(refused.code, 1);
        assert!(refused.err.contains("no commit"), "{}", refused.err);
    }
    let mut outside = Case::new();
    outside.env.vars = c.env.vars.clone();
    let refused = outside.run_as(&orch, &args, "");
    assert_eq!(refused.code, 1);
    assert!(refused.err.contains("runs in a checkout"));
    assert!(
        symphony_board::stamps::run_asides::of(&c.store().get(SLUG).unwrap().fields, SLUG)
            .is_empty()
    );
}

#[test]
fn runs_says_each_command_at_the_tip_and_the_check_with_no_run_there() {
    let (c, root, work) = project("runs-tip");
    let earlier = commit(&root, "src/query.rs");
    let tip = commit(&root, "tests/query.rs");
    let task = Some(SLUG);
    // At the earlier tip: green, and not this tip's.
    ran(&work, 1, task, "just test-rs -p q", &earlier, 0);
    // At the tip: a green, and a red then green of one command.
    ran(&work, 2, task, "just lint-rs", &tip, 0);
    ran(&work, 3, task, "just test-rs -p q", &tip, 101);
    ran(&work, 4, task, "just test-rs -p q", &tip, 0);
    // Another task's at the tip is not this one's.
    ran(
        &work,
        5,
        Some("tools/other"),
        "just test-rs -p other",
        &tip,
        1,
    );
    let short = |commit: &str| commit[..7].to_string();
    let at = |n: f64| local_minute(1000.0 * n + n);
    assert_eq!(
        c.ok("", &["runs", SLUG]),
        [
            format!("TIP {SLUG} {tip}"),
            format!("RUNS at {}, each command's newest run there:", short(&tip)),
            format!(
                "  green  build  just lint-rs       {}  2 s  amber-heron",
                at(2.0)
            ),
            format!(
                "  green  test   just test-rs -p q  {}  4 s  amber-heron  1 earlier here, 1 red",
                at(4.0)
            ),
            format!(
                "TESTS met: Green at {}: `just lint-rs`, `just test-rs -p q`",
                short(&tip)
            ),
            format!(
                "CHECK `just docs-check`, the project's [verdicts] check: no run at {}",
                short(&tip)
            ),
            format!(
                "ELSEWHERE 1 run of the task at other commits, the newest at {}, {}: none is this \
                 tip's",
                short(&earlier),
                at(1.0)
            ),
            String::new(),
        ]
        .join("\n")
    );
    // The check run at the tip, by no task's session, is the check's as its gate reads it.
    ran(&work, 6, None, "just docs-check", &tip, 0);
    let out = c.ok("", &["runs", SLUG]);
    assert!(
        out.contains(&format!(
            "\nCHECK `just docs-check`, the project's [verdicts] check: green at {}, {}, by \
             amber-heron\n",
            short(&tip),
            at(6.0)
        )),
        "{out}"
    );
    // Read at the earlier commit, by --tip as a prefix: its run is the tip's, the others elsewhere.
    let out = c.ok("", &["runs", SLUG, "--tip", &earlier[..9]]);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines[0], format!("TIP {earlier} (--tip)"));
    assert_eq!(
        lines[2],
        format!(
            "  green  test  just test-rs -p q  {}  1 s  amber-heron",
            at(1.0)
        )
    );
    assert_eq!(
        lines[4],
        format!(
            "CHECK `just docs-check`, the project's [verdicts] check: no run at {}",
            short(&earlier)
        )
    );
    assert!(
        lines[5].starts_with("ELSEWHERE 3 runs of the task at other commits, the newest at "),
        "{out}"
    );
}

#[test]
fn a_red_run_that_kept_a_log_names_it_and_the_tests_its_end_line_says_it_failed() {
    let (c, root, work) = project("runs-failed");
    let tip = commit(&root, "tests/query.rs");
    let folder = scratch("runs-failed-runs");
    let label = "just test-rs -p q";
    let log = "logs/1970-01-01/a.log";
    let mut red = finished(3, Some(SLUG), label, &tip, 101);
    red.host = symphony_board::sys::hostname();
    red.run = Some(Run {
        pipeline: "test-rs".into(),
        step: None,
        trigger: "amber-heron".into(),
        project: None,
        tree: None,
        dirty: Some(false),
        rerun_of: None,
        cpu_s: None,
        cpu_partial: None,
        runs: Some(folder.display().to_string()),
        log: Some(log.into()),
        log_bytes: None,
        refused: None,
        argv: Vec::new(),
        no_tests: None,
        selects_checks: false,
    });
    recorded::keep(&work, &red).unwrap();
    // Its end line, as its recorder wrote it from its log: seven tests failed.
    let mut end = runs::line(&red).unwrap();
    end.failed = Some(
        (1..=7)
            .map(|i| FailedTest {
                suite: Some("tests/q.rs (q)".into()),
                name: format!("query::case_{i}"),
                line: "assertion `left == right` failed".into(),
            })
            .collect(),
    );
    runs::append(&folder, &end, red.ended_at.unwrap(), LOCK_WAIT).unwrap();
    let out = c.ok("", &["runs", SLUG]);
    let lines: Vec<&str> = out.lines().collect();
    let first = lines.iter().position(|line| line.contains("LOG")).unwrap();
    let mut expected = vec![format!(
        "  LOG of the red `{label}` at {}, what failed is at its end: {}",
        local_minute(3003.0),
        folder.join(log).display()
    )];
    expected.extend((1..=5).map(|i| format!("    failed query::case_{i} in tests/q.rs (q)")));
    expected.push("    and 2 more failed".into());
    assert_eq!(lines[first..first + expected.len()], expected, "{out}");
    assert!(
        lines[first + expected.len()].starts_with("TESTS not met"),
        "{out}"
    );
    // Another machine's, whose log is there.
    red.operation_id = format!("{:032x}", 4);
    red.started_at = Some(4000.0);
    red.host = "elsewhere".into();
    c.store().keep_run(&red).unwrap();
    let out = c.ok("", &["runs", SLUG]);
    let there = format!("{} on elsewhere\n", folder.join(log).display());
    assert!(out.contains(&there), "{out}");
}

#[test]
fn runs_with_nothing_recorded_says_so_and_names_no_check_the_project_lacks() {
    let (mut c, root) = in_project("runs-none", "[project]\nname = \"p\"\n");
    let work = scratch("runs-none-work");
    c.env
        .vars
        .insert(FOLDER_VAR.into(), work.to_string_lossy().into_owned());
    let orch = c.register("orchestrator");
    c.ok(&orch, &["create", SLUG, "A store query"]);
    let tip = commit(&root, "src/query.rs");
    assert_eq!(
        c.ok("", &["runs", SLUG]),
        format!(
            "TIP {SLUG} {tip}\nRUNS none at {at}: no build or test of the task is recorded \
             there\nTESTS not met: No build or test recorded for it at {at}\n",
            at = &tip[..7]
        )
    );
}

#[test]
fn runs_is_refused_with_no_task_no_tip_to_read_or_no_repository() {
    let (c, root, _) = project("runs-refused");
    let refused = |c: &Case, args: &[&str]| -> String {
        let ran = c.run_as("", args, "");
        assert_eq!(ran.code, 1, "{args:?}: {}", ran.out);
        ran.err
    };
    assert_eq!(
        refused(&c, &["runs", SLUG]),
        format!(
            "✖ no branch {SLUG} in {}: name the commit to read with --tip\n",
            root.display()
        )
    );
    assert_eq!(
        refused(&c, &["runs", SLUG, "--tip", "nosuchcommit"]),
        format!(
            "✖ --tip nosuchcommit names no commit in {}\n",
            root.display()
        )
    );
    assert!(
        refused(&c, &["runs", "tools/missing"]).contains("tools/missing"),
        "a task the board does not hold"
    );
    let mut outside = Case::new();
    outside.env.vars = c.env.vars.clone();
    assert_eq!(
        refused(&outside, &["runs", SLUG]),
        "✖ tasks runs runs in a checkout of the task's repository: the tip it reads runs at is a \
         commit there\n"
    );
}

/// `tasks run` of `command` for [`SLUG`] at `tip` on `c`'s board, or where `vars` say, recording in
/// the work folder `work`: another machine's, as far as a reader in `c`'s can tell.
fn recorder(c: &Case, work: &Path, tip: &str, vars: &[(&str, &str)], command: &[&str]) -> Command {
    let mut run = Command::of(env!("CARGO_BIN_EXE_tasks"));
    run.args(["run", "--phase", "test", "--label", "just test"])
        .args(["--task", SLUG, "--branch", SLUG, "--commit", tip, "--"])
        .args(command)
        .envs(&c.env.vars)
        .envs(vars.iter().copied())
        .env(SCALE_VAR, SCALE)
        .env(FOLDER_VAR, work)
        .env("SYMPHONY_MACHINE_DIR", work.join("machine"))
        .env_remove(recorded::PARENT_VAR)
        .env_remove(recorded::PIPELINE_VAR)
        .current_dir(work)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    run
}

/// Once `tasks runs SLUG` as `c` prints a row of `just test` in `state`.
#[track_caller]
fn until_reads(c: &Case, state: &str) {
    let mut last = String::new();
    let read = test_time::until(format!("`just test` {state}"), patience(), || {
        last = c.ok("", &["runs", SLUG]);
        (last.lines())
            .any(|line| line.trim_start().starts_with(state) && line.contains("just test"))
            .then_some(())
    });
    assert!(read.is_ok(), "never {state}: {last}");
}

#[test]
fn a_run_recorded_in_another_work_folder_reads_the_same_while_it_goes_on_and_once_it_ended() {
    let (c, root, _) = project("runs-elsewhere");
    let tip = commit(&root, "src/query.rs");
    let there = scratch("runs-elsewhere-there");
    let release = there.join("release");
    let wait = "while [ ! -e \"$0\" ]; do sleep 0.02; done";
    let command = ["sh", "-c", wait, release.to_str().unwrap()];
    let mut child = recorder(&c, &there, &tip, &[], &command).spawn().unwrap();
    until_reads(&c, "running");
    fs::write(&release, "").unwrap();
    assert!(child.wait().unwrap().success());
    until_reads(&c, "green");
    assert!(c.ok("", &["runs", SLUG]).contains("TESTS met"));
}

#[test]
fn an_end_the_board_could_not_be_told_is_sent_by_the_next_command_that_reaches_it() {
    let (mut c, root, here) = project("runs-unsent");
    let tip = commit(&root, "src/query.rs");
    let there = scratch("runs-unsent-there");
    let mut child = (recorder(&c, &there, &tip, &UNREACHED, &["true"]).spawn()).unwrap();
    assert!(child.wait().unwrap().success());
    let waiting = || {
        let kept = fs::read_dir(there.join(recorded::UNSENT));
        kept.map_or(0, |files| files.count())
    };
    let left = test_time::until("its end left to send", patience(), || {
        (waiting() == 1).then_some(())
    });
    left.unwrap();
    assert!(!c.ok("", &["runs", SLUG]).contains("just test"), "not told");
    // Any command of the machine that recorded it.
    let folder = |c: &mut Case, work: &Path| {
        let work = work.to_string_lossy().into_owned();
        c.env.vars.insert(FOLDER_VAR.into(), work);
    };
    folder(&mut c, &there);
    c.ok("", &["show", SLUG]);
    assert_eq!(waiting(), 0);
    folder(&mut c, &here);
    until_reads(&c, "green");
}

#[test]
fn an_end_whose_data_the_board_refuses_is_said_once_and_the_one_after_it_is_sent() {
    let (mut c, root, here) = project("runs-refused");
    let tip = commit(&root, "src/query.rs");
    let there = scratch("runs-refused-there");
    // A NUL, which PostgreSQL's jsonb refuses.
    let refused = Record {
        reason: "FAILED \0".into(),
        ..finished(1, Some(SLUG), "just test\n first", &tip, 1)
    };
    let taken = finished(2, Some(SLUG), "just test second", &tip, 0);
    for end in [&refused, &taken] {
        recorded::unsent(&there, end).unwrap();
    }
    let folder = |c: &mut Case, work: &Path| {
        let work = work.to_string_lossy().into_owned();
        c.env.vars.insert(FOLDER_VAR.into(), work);
    };
    folder(&mut c, &there);
    let said = c.run_as("", &["show", SLUG], "");
    assert_eq!(said.code, 0, "{}", said.err);
    let lines: Vec<&str> = said.err.lines().collect();
    let [line] = lines[..] else {
        panic!("one line: {}", said.err);
    };
    for part in [
        &*refused.operation_id,
        "`just test first`, by amber-heron, for tools/query",
        "(SQLSTATE 22P05)",
    ] {
        assert!(line.contains(part), "{part}: {line}");
    }
    let waiting = fs::read_dir(there.join(recorded::UNSENT)).unwrap();
    assert_eq!(waiting.count(), 0);
    assert_eq!(c.run_as("", &["show", SLUG], "").err, "", "said once");
    folder(&mut c, &here);
    let read = c.ok("", &["runs", SLUG]);
    assert!(read.contains("just test second"), "{read}");
    assert!(!read.contains("just test first"), "{read}");
}
