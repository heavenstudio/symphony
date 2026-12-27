//! The variables an agent's process holds: the command line a launch or a restore gave hc, run in an
//! environment as an owner's shell may have it, with a stand-in for the agent that prints the names
//! it was given. Every value here is made up.

use crate::children::Child as _;
use crate::common::refused;
use crate::{PROGRAMS, World, git};
use std::collections::BTreeSet;
use std::fs;
use symphony_board::launch::hc::Hc;
use symphony_board::launch::{Ask, restore};
use symphony_board::sys::{Command, output};

/// What the terminal's program inherits beside `PATH`.
const HELD: [(&str, &str); 18] = [
    ("HOME", "/nowhere"),
    ("LC_ALL", "C"),
    ("SSH_AUTH_SOCK", "/nowhere/agent"),
    ("HC_TERMINAL_ID", "t9"),
    ("SYMPHONY_WT_DIR", "/nowhere/wt"),
    ("ANTHROPIC_API_KEY", "not-a-key"),
    ("CLAUDE_CODE_OAUTH_TOKEN", "not-a-token"),
    ("OPENAI_API_KEY", "not-a-key"),
    ("CODEX_API_KEY", "not-a-key"),
    ("PI_OFFLINE", "1"),
    ("LAMP_HOME", "/nowhere/lamps"),
    ("KILN_HEAT", "3"),
    // What no list names: a made-up token, one beginning as a kept name does, a hosted board's
    // address, one whose value looks like a kept variable's line, and one a shell cannot unset.
    ("LAMP_WORKS_TOKEN", "not-a-token"),
    ("HOME_TOKEN", "not-a-token"),
    ("SYMPHONY_DATABASE_URL", "not-an-address"),
    ("LAMP_NOTE", "one\nHOME=two"),
    ("LAMP_HOME_TOKEN", "not-a-token"),
    ("LAMP.TOKEN%%", "not-a-token"),
];

/// Each of [`HELD`] the agent the last `hc run` started holds, its stand-in run by that command
/// line as hc runs it; and that every argument reached it.
fn holds(w: &World) -> BTreeSet<&'static str> {
    let run = w.calls_of(&["run"]).pop().unwrap();
    let argv = &run[run.iter().position(|a| a == "--").unwrap() + 1..];
    let programs = w.dir().join(PROGRAMS);
    let seen = w.dir().join("seen");
    for agent in ["claude", "codex", "pi"] {
        let script = format!(
            "#!/bin/sh\nprintf '%s\\n' \"$@\" >'{0}.args'\nawk 'BEGIN {{ for (n in ENVIRON) print \
             n }}' >'{0}'\n",
            seen.display()
        );
        fs::write(programs.join(agent), script).unwrap();
    }
    let done = output(
        Command::of(&argv[0])
            .args(&argv[1..])
            .cleared()
            .env("PATH", format!("{}:/usr/bin:/bin", programs.display()))
            .envs(HELD),
    )
    .unwrap();
    assert!(done.status.success(), "{done:?}");
    let given = fs::read_to_string(seen.with_extension("args")).unwrap();
    let program = symphony_board::launch::hc::program(argv);
    assert!(
        given.ends_with(&format!("{}\n", program[1..].join("\n"))),
        "{given}"
    );
    let names = fs::read_to_string(&seen).unwrap();
    assert!(names.lines().any(|name| name == "TASKS_SESSION"), "{names}");
    HELD.iter()
        .map(|(name, _)| *name)
        .filter(|name| names.lines().any(|held| held == *name))
        .collect()
}

/// What every agent holds of [`HELD`], with `own`.
fn every(own: &[&'static str]) -> BTreeSet<&'static str> {
    let mut names = BTreeSet::from([
        "HOME",
        "LC_ALL",
        "SSH_AUTH_SOCK",
        "HC_TERMINAL_ID",
        "SYMPHONY_WT_DIR",
    ]);
    names.extend(own);
    names
}

const CLAUDE: [&str; 2] = ["ANTHROPIC_API_KEY", "CLAUDE_CODE_OAUTH_TOKEN"];

fn asked(w: &World, kind: &str) -> Ask {
    match kind {
        "pi" => {
            w.pi_on();
            w.pi("sim/jump")
        }
        kind => Ask {
            kind: Some(kind.into()),
            ..w.ask("sim/jump")
        },
    }
}

#[test]
fn a_launched_agent_holds_its_own_key_and_no_variable_the_lists_do_not_name() {
    for (kind, own) in [
        ("claude", &CLAUDE[..]),
        ("codex", &["OPENAI_API_KEY", "CODEX_API_KEY"]),
        ("pi", &[CLAUDE[0], CLAUDE[1], "PI_OFFLINE"]),
    ] {
        let w = World::new();
        w.try_launch(&asked(&w, kind)).unwrap();
        assert_eq!(holds(&w), every(own), "{kind}");
    }
}

#[test]
fn a_restored_agent_holds_what_a_launched_one_does() {
    let w = World::new();
    let s = w.try_launch(&asked(&w, "claude")).unwrap().row;
    w.hc().close(&s.pane).unwrap();
    w.store()
        .close_task_session(&s.slug, &s.handle, "idle", "restore line")
        .unwrap();
    restore(w.store(), &w.hc(), &w.machine(), "sim/jump", None, None).unwrap();
    assert_eq!(w.calls_of(&["run"]).len(), 2);
    assert_eq!(holds(&w), every(&CLAUDE));
}

/// The project file adding `env`, written in the main checkout and not committed.
fn adds(w: &World, env: &str) {
    let text = format!("[agents.launch]\nenv = {env}\n");
    fs::write(w.repo.join("symphony.toml"), text).unwrap();
}

fn commit(w: &World) {
    git(&w.repo, &["add", "symphony.toml"]);
    git(&w.repo, &["commit", "-q", "-m", "variables"]);
}

#[test]
fn a_project_adds_a_variable_by_its_name_or_by_what_its_name_begins_with() {
    let w = World::new();
    adds(&w, r#"["LAMP_HOME", "KILN_*"]"#);
    commit(&w);
    w.try_launch(&asked(&w, "claude")).unwrap();
    let own = [CLAUDE[0], CLAUDE[1], "LAMP_HOME", "KILN_HEAT"];
    assert_eq!(holds(&w), every(&own));
}

#[test]
fn a_name_nobody_committed_is_not_passed_in_a_new_file_or_a_changed_one() {
    let w = World::new();
    adds(&w, r#"["LAMP_WORKS_TOKEN"]"#);
    w.try_launch(&asked(&w, "claude")).unwrap();
    assert_eq!(holds(&w), every(&CLAUDE));

    let w = World::new();
    adds(&w, r#"["LAMP_HOME"]"#);
    commit(&w);
    adds(&w, r#"["LAMP_HOME", "LAMP_WORKS_TOKEN"]"#);
    git(&w.repo, &["add", "symphony.toml"]);
    w.try_launch(&asked(&w, "claude")).unwrap();
    assert_eq!(holds(&w), every(&[CLAUDE[0], CLAUDE[1], "LAMP_HOME"]));
}

#[test]
fn a_project_that_writes_a_value_starts_nothing_and_the_refusal_does_not_repeat_it() {
    let w = World::new();
    adds(&w, r#"["LAMP_HOME", "LAMP_WORKS_TOKEN=not-a-token"]"#);
    commit(&w);
    assert_eq!(
        refused(w.try_launch(&asked(&w, "claude"))),
        "HEAD:symphony.toml: [agents.launch] env entry 2 is no variable's name: letters, digits \
         and _, then * for every name it begins, and never a value"
    );
    assert!(w.calls_of(&["run"]).is_empty());
}
