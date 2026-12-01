//! `tasks experiment` as the command line holds to it: off until the project file turns it on;
//! open with what it is judged by and what its trial changes, refused for what it lacks; listed
//! and shown with its figures now; a task filed under it showing its arm and what that arm runs,
//! `limits` naming the trial's model; read by hand when no read is due; and ended by hand.

use crate::slots::in_project;
use serde_json::Value;

const ON: &str = "\
[experiments]
on = true
read_every = 10
ceiling = 40
";

#[test]
fn an_experiment_is_off_until_the_project_file_turns_it_on() {
    let (c, _root) = in_project("experiment-off", "[project]\nid = \"proj\"\n");
    let orch = c.register("orchestrator");
    c.ok(&orch, &["create", "dream/night-1", "A dream"]);
    let ran = c.run_as(
        &orch,
        &[
            "experiment",
            "open",
            "reviewer-sonnet",
            "--from",
            "dream/night-1",
            "--measure",
            "cost",
            "--model",
            "reviewer=sonnet",
        ],
        "",
    );
    assert_eq!(ran.code, 1, "{}{}", ran.out, ran.err);
    assert!(
        ran.err.starts_with("✖ experiments are off here: the main checkout's symphony.toml sets [experiments] on = true"),
        "{}",
        ran.err
    );
    assert_eq!(
        c.ok(&orch, &["experiment"]),
        "no experiment: `just tasks experiment open NAME` opens one\n"
    );
}

#[test]
fn an_experiment_opens_shows_its_arms_and_ends_by_hand() {
    let (c, _root) = in_project("experiment-on", ON);
    let orch = c.register("orchestrator");
    c.ok(&orch, &["create", "dream/night-1", "A dream"]);
    let open = |extra: &[&str]| {
        let mut args = vec!["experiment", "open", "reviewer-sonnet"];
        args.extend_from_slice(extra);
        c.run_as(&orch, &args, "")
    };
    for (extra, why) in [
        (
            &["--measure", "cost", "--model", "reviewer=sonnet"][..],
            "✖ --from names the task whose finding it tries",
        ),
        (
            &["--from", "dream/night-1", "--model", "reviewer=sonnet"][..],
            "✖ --measure names what it is judged by: cost, sent-back or lead",
        ),
        (
            &["--from", "dream/night-1", "--measure", "cost"][..],
            "✖ a trial changes something",
        ),
        (
            &[
                "--from",
                "dream/night-1",
                "--measure",
                "cost",
                "--lines",
                "a",
                "--lines-file",
                "-",
            ][..],
            "✖ --lines and --lines-file both give the lines: give one",
        ),
        (
            &[
                "--from",
                "dream/never",
                "--measure",
                "cost",
                "--model",
                "reviewer=sonnet",
            ][..],
            "✖ no task 'dream/never' to open it from",
        ),
    ] {
        let ran = open(extra);
        assert_eq!(ran.code, 1, "{extra:?}: {}{}", ran.out, ran.err);
        assert!(ran.err.starts_with(why), "{extra:?}: {}", ran.err);
    }
    let ran = c.run_as(
        &orch,
        &[
            "experiment",
            "open",
            "Not A Name",
            "--from",
            "dream/night-1",
            "--measure",
            "cost",
            "--model",
            "reviewer=sonnet",
        ],
        "",
    );
    assert!(
        ran.err.starts_with("✖ an experiment's name is one word"),
        "{}",
        ran.err
    );
    let ran = c.run_as(&orch, &["experiment", "begin", "x"], "");
    assert!(
        ran.err
            .starts_with("✖ experiment takes no action (the list), show NAME"),
        "{}",
        ran.err
    );
    assert_eq!(
        c.ok(&orch, &["experiment"]),
        "no experiment: `just tasks experiment open NAME` opens one\n"
    );
    // Opened, with the lines for its trial briefs from stdin.
    let ran = c.run_as(
        &orch,
        &[
            "experiment",
            "open",
            "reviewer-sonnet",
            "--from",
            "dream/night-1",
            "--measure",
            "cost",
            "--model",
            "reviewer=sonnet",
            "--lines-file",
            "-",
            "--keep-at-ceiling",
            "trial",
        ],
        "Name the test first.\n",
    );
    assert_eq!(ran.code, 0, "{}", ran.err);
    let line = "reviewer-sonnet: trial reviewer on sonnet; lines in the brief, judged by cost (guard \
                sent-back), from dream/night-1; open, 0 landed at its last reading";
    assert_eq!(
        ran.out,
        format!(
            "opened {line}: each top-level task filed from now on is put in an arm by its slug's hash\n"
        )
    );
    assert_eq!(c.ok(&orch, &["experiment"]), format!("{line}\n"));
    let shown = c.ok(&orch, &["experiment", "show", "reviewer-sonnet"]);
    for part in [
        "; read every 10 landed tasks, a winner named at 95 %, ended with no difference at 40, keeping trial\n",
        "  trial: the reviewer runs on sonnet\n",
        "  trial: its briefs gain\n    Name the test first.\n",
        "  now: 0 landed; cost: control 0 at",
    ] {
        assert!(shown.contains(part), "{part}\n{shown}");
    }
    let json: Value =
        serde_json::from_str(&c.ok(&orch, &["experiment", "show", "reviewer-sonnet", "--json"]))
            .unwrap();
    assert_eq!(json["trial"]["models"]["reviewer"], "sonnet");
    assert_eq!(json["settings"]["read_every"], 10);
    assert!(
        json["settings"].get("on").is_none(),
        "a record keeps the rule's terms alone"
    );
    assert_eq!(json["now"]["landed"], 0);
    let listed: Value = serde_json::from_str(&c.ok(&orch, &["experiment", "--json"])).unwrap();
    assert_eq!(listed[0]["name"], "reviewer-sonnet");
    // A task filed now takes its arm and says what that arm runs; limits names the trial's model.
    let mut said = Vec::new();
    for i in 0..8 {
        let slug = format!("work/filed-{i}");
        c.ok(&orch, &["create", &slug, "Filed"]);
        let shown = c.ok(&orch, &["show", &slug]);
        let arm = symphony_board::experiment::arm_of(&slug);
        let line = if arm == "trial" {
            "\n  arm: trial (experiment reviewer-sonnet: reviewer on sonnet; lines in the brief)\n"
        } else {
            "\n  arm: control (experiment reviewer-sonnet: reviewer on sonnet; lines in the brief)\n"
        };
        assert!(shown.contains(line), "{shown}");
        said.push(arm);
    }
    assert!(
        said.contains(&"trial") && said.contains(&"control"),
        "{said:?}"
    );
    // A slice says the arm it runs on is its top-level task's.
    let trial = (0..8)
        .map(|i| format!("work/filed-{i}"))
        .find(|slug| symphony_board::experiment::arm_of(slug) == "trial")
        .unwrap();
    let slice = format!("{trial}/slice");
    c.ok(&orch, &["create", &slice, "A slice", "--parent", &trial]);
    let shown = c.ok(&orch, &["show", &slice]);
    assert!(
        shown.contains(&format!(
            "\n  arm: trial, {trial}'s (experiment reviewer-sonnet: reviewer on sonnet; lines in \
             the brief)\n"
        )),
        "{shown}"
    );
    let limits = c.ok(&orch, &["limits"]);
    assert!(
        limits.ends_with(
            "EXPERIMENT reviewer-sonnet: a trial task's reviewer runs on sonnet while it is open \
             (just tasks experiment show reviewer-sonnet)\n"
        ),
        "{limits}"
    );
    let ran = c.run_as(
        &orch,
        &["create", "work/by-hand", "By hand", "--arm", "faster"],
        "",
    );
    assert_eq!(ran.code, 1, "{}{}", ran.out, ran.err);
    assert!(
        ran.err.contains("--arm is refused while it is"),
        "{}",
        ran.err
    );
    assert_eq!(
        c.ok(&orch, &["experiment", "read"]),
        "no read of reviewer-sonnet is due: 0 of its tasks landed, its last reading at 0, one every 10\n"
    );
    // Ended by hand: control kept, and the orchestrator of the task it came from told.
    let ran = c.run_as(&orch, &["experiment", "end", "reviewer-sonnet"], "");
    assert!(
        ran.err
            .starts_with("✖ an experiment ended by hand says why"),
        "{}",
        ran.err
    );
    let ended = c.ok(
        &orch,
        &[
            "experiment",
            "end",
            "reviewer-sonnet",
            "--why",
            "the dream was wrong",
        ],
    );
    assert!(
        ended.starts_with("Experiment reviewer-sonnet ended: control kept, ended by hand (0 landed tasks). Why: the dream was wrong."),
        "{ended}"
    );
    assert!(
        c.ok(&orch, &["experiment"])
            .ends_with("; ended: control kept, ended by hand\n")
    );
    let shown = c.ok(&orch, &["experiment", "show", "reviewer-sonnet"]);
    assert!(
        shown.contains(&format!(
            " by {orch}: control kept, ended by hand: the dream was wrong\n"
        )),
        "{shown}"
    );
    assert!(
        !shown.contains("  now: "),
        "an ended one is not read now: {shown}"
    );
    assert_eq!(
        c.ok(&orch, &["experiment", "read"]),
        "no experiment is open: nothing to read\n"
    );
    assert!(!c.ok(&orch, &["limits"]).contains("EXPERIMENT"));
    c.ok(
        &orch,
        &["create", "work/by-hand", "By hand", "--arm", "faster"],
    );
}

#[test]
fn a_read_that_is_due_says_what_it_read_and_what_the_end_kept() {
    let (c, _root) = in_project(
        "experiment-read",
        "[experiments]\non = true\nread_every = 1\nceiling = 1\n",
    );
    let orch = c.register("orchestrator");
    let worker = c.register("worker");
    c.ok(&orch, &["create", "dream/night-1", "A dream"]);
    c.ok(&orch, &["role", "dream/night-1", "orchestrator"]);
    c.ok(
        &orch,
        &[
            "experiment",
            "open",
            "plainer-briefs",
            "--from",
            "dream/night-1",
            "--measure",
            "lead",
            "--lines",
            "Say less.",
        ],
    );
    c.ok(&orch, &["create", "work/one", "One"]);
    c.ok(&worker, &["claim", "work/one"]);
    let store = c.store();
    store
        .landed(
            "work/one",
            &worker,
            "landed on main",
            false,
            &["in_progress"],
        )
        .unwrap();
    let read = c.ok(&orch, &["experiment", "read"]);
    let lines: Vec<&str> = read.lines().collect();
    assert!(
        lines[0].starts_with("experiment plainer-briefs: 1 landed; lead: "),
        "{read}"
    );
    assert!(
        lines[0].ends_with("; control kept: the ceiling came with no difference seen"),
        "{read}"
    );
    assert!(
        lines[1].starts_with(
            "Experiment plainer-briefs ended: control kept, the ceiling came with no difference \
             seen (1 landed tasks)."
        ),
        "{read}"
    );
    assert_eq!(lines.len(), 2, "control kept: nothing more to do: {read}");
    assert_eq!(
        c.ok(&orch, &["experiment", "read"]),
        "no experiment is open: nothing to read\n"
    );
}
