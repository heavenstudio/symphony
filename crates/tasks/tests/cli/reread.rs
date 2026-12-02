//! `tasks reread SESSION`: a session's calls that no beat counted, counted once by hand on the task
//! its handle held when each was made, and, given by hand, a stretch in which it held none counted
//! on one task (`symphony_board::usage::reread`).

use crate::common::NOW;
use crate::{Ran, env, run, scratch};
use serde_json::{Value, json};
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use symphony_board::cli::Env;
use symphony_board::usage::reread::utc;
use symphony_board::usage::transcript::Reread;

/// An assistant line of message `id` made `t` seconds after `NOW`, worth `n` as the beat's tests
/// count it: `n` uncached, `1000 n` read from the cache, `2 n` out.
fn assistant(id: &str, n: u64, t: f64) -> String {
    json!({"type": "assistant", "timestamp": utc(NOW + t), "message": {"id": id,
        "model": "claude-opus-5-5", "usage": {"input_tokens": n, "cache_read_input_tokens": 1000 * n,
        "output_tokens": 2 * n, "speed": "standard"}}})
    .to_string()
}

fn append(path: &Path, lines: &[String]) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    for line in lines {
        writeln!(file, "{line}").unwrap();
    }
}

fn worth(n: u64, calls: u64) -> Value {
    json!({"input": n, "cache_write_5m": 0, "cache_write_1h": 0, "cache_read": 1000 * n,
           "output": 2 * n, "calls": calls})
}

/// A board with a usage folder of its own, its clock `t` seconds after `NOW`.
struct Board {
    env: Env,
    dir: PathBuf,
}

impl Board {
    fn new(name: &str) -> Board {
        let dir = scratch(name);
        let mut env = env();
        env.vars.insert(
            "TASKS_USAGE".into(),
            dir.join("usage").to_string_lossy().into_owned(),
        );
        Board { env, dir }
    }

    fn at(&mut self, t: f64) -> &mut Board {
        self.env
            .vars
            .insert("TASKS_NOW".into(), (NOW + t).to_string());
        self
    }

    fn run(&self, args: &[&str]) -> Ran {
        run(&self.env, args, "")
    }

    fn ok(&self, args: &[&str]) -> String {
        let ran = self.run(args);
        assert_eq!(ran.code, 0, "{args:?}: {}", ran.err);
        ran.out.trim().to_string()
    }

    fn refused(&self, args: &[&str]) -> String {
        let ran = self.run(args);
        assert_eq!(ran.code, 1, "{args:?}: {} {}", ran.out, ran.err);
        ran.err
    }

    fn beat(&self, event: &Value) {
        let ran = run(&self.env, &["beat"], &event.to_string());
        assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    }

    /// The session's own transcript.
    fn main(&self) -> PathBuf {
        self.dir.join("s-1.jsonl")
    }

    /// A tool call of session `s-1`, or of its subagent `agent`, that a board command may bind.
    fn call(&self, agent: Option<&str>, command: Option<&str>) -> Value {
        let mut event = json!({"hook_event_name": "PostToolUse", "tool_name": "Read",
                               "session_id": "s-1", "transcript_path": self.main(),
                               "cwd": "/somewhere"});
        if let Some(command) = command {
            event["tool_name"] = json!("Bash");
            event["hook_event_name"] = json!("PreToolUse");
            event["tool_input"] = json!({"command": command});
        }
        if let Some(agent) = agent {
            event["agent_id"] = json!(agent);
        }
        event
    }

    fn tokens(&self, slug: &str) -> Value {
        let shown: Value = serde_json::from_str(&self.ok(&["show", slug, "--json"])).unwrap();
        shown["tokens"]["total"].clone()
    }

    /// Every token the board holds of `handle`, on any task or none.
    fn spent_by(&self, handle: &str) -> Value {
        let agents: Value = serde_json::from_str(&self.ok(&["agents", "--json", "--all"])).unwrap();
        let agents = agents["agents"].as_array().cloned().unwrap_or_default();
        let agent = agents.into_iter().find(|a| a["handle"] == handle).unwrap();
        agent["tokens"].clone()
    }

    fn thread(&self, slug: &str) -> Vec<String> {
        let shown: Value = serde_json::from_str(&self.ok(&["show", slug, "--json"])).unwrap();
        (shown["thread"].as_array().unwrap().iter())
            .map(|line| line["text"].as_str().unwrap_or_default().to_string())
            .collect()
    }
}

impl Drop for Board {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn a_reread_counts_what_no_beat_did_on_the_task_held_then_and_by_hand_a_stretch_held_by_none() {
    let mut b = Board::new("reread");
    let orch = b.at(0.0).ok(&["register", "--kind", "orchestrator"]);
    b.ok(&["--as", &orch, "create", "sim/jump", "Jump"]);
    let h = b.ok(&["register", "--kind", "worker"]);
    b.at(10.0).ok(&["--as", &h, "claim", "sim/jump"]);
    b.beat(&b.call(None, Some(&format!("just tasks show sim/jump --as {h}"))));
    let main = b.main();
    let runs = b.dir.join("s-1").join("subagents").join("workflows");
    let (w1, w2) = (
        runs.join("wf_1").join("agent-w1.jsonl"),
        runs.join("wf_2").join("agent-w2.jsonl"),
    );
    // The session's own call while it held the task, counted by its beat.
    append(&main, &[assistant("m1", 1, 20.0)]);
    b.at(20.0);
    b.beat(&b.call(None, None));
    assert_eq!(b.tokens("sim/jump"), worth(1, 1));
    // Quiet for an hour, it is lost; another claims the task from it and lets it go.
    let g = b.at(4000.0).ok(&["register", "--kind", "worker"]);
    b.ok(&["--as", &g, "claim", "sim/jump"]);
    b.at(4010.0).ok(&["--as", &g, "release", "sim/jump"]);
    // A subagent bound to that other handle, whose calls are its own.
    let theirs = b.dir.join("s-1").join("subagents").join("agent-gx.jsonl");
    append(&theirs, &[assistant("gx1", 64, 4020.0)]);
    b.at(4020.0);
    b.beat(&b.call(Some("gx"), Some(&format!("just tasks inbox --as {g}"))));
    // The session goes on holding no task: its beats count its calls on none.
    append(&main, &[assistant("m2", 2, 4100.0)]);
    b.at(4100.0);
    b.beat(&b.call(None, None));
    assert_eq!(b.tokens("sim/jump"), worth(1, 1));
    // Its workflows' agents, whose calls no beat read.
    append(
        &w1,
        &[assistant("w1a", 4, 30.0), assistant("w1b", 8, 4200.0)],
    );
    append(&w2, &[assistant("w2a", 16, 4300.0)]);

    let said = b.at(5000.0).ok(&["reread", "s-1", "--as", &orch]);
    assert!(
        said.starts_with(&format!("read 3 transcripts of {h}'s session s-1 (1kB)")),
        "{said}"
    );
    assert!(
        said.contains("\n  sim/jump: 1 call, 4k tokens by the thread"),
        "{said}"
    );
    assert!(
        said.contains("\n  no task: 2 calls, 24k tokens by the thread"),
        "{said}"
    );
    assert!(
        said.contains("1 transcript of a subagent bound to another handle"),
        "{said}"
    );
    assert_eq!(b.tokens("sim/jump"), worth(1 + 4, 2));
    let all = worth(1 + 2 + 4 + 8 + 16, 5);
    assert_eq!(b.spent_by(&h), all);
    assert_eq!(b.spent_by(&g), worth(64, 1), "its subagent's, once");
    let line = format!(
        "{orch} re-read the transcripts of {h}'s session s-1: 1 call, 4k tokens that no beat \
         had counted, made while {h} held this task"
    );
    assert!(
        b.thread("sim/jump").contains(&line),
        "{:?}",
        b.thread("sim/jump")
    );
    // Again: nothing new, nothing counted twice, no line.
    let said = b.at(5010.0).ok(&["reread", "s-1", "--as", &orch]);
    assert!(said.ends_with("\n  nothing that no beat had counted\n  1 transcript of a subagent bound to another handle, left to it"), "{said}");
    assert_eq!(b.spent_by(&h), all);

    // By hand, the stretch from the hand-over on counts on the task: by its orchestrator alone,
    // naming when it began.
    let since = utc(NOW + 4000.0);
    let by_hand = ["reread", "s-1", "--on", "sim/jump", "--since", &since];
    let not_its = b.refused(&[&by_hand[..], &["--as", &h]].concat());
    assert!(
        not_its.contains(&format!("{h} does not orchestrate sim/jump")),
        "{not_its}"
    );
    for half in [
        &["reread", "s-1", "--on", "sim/jump", "--as", &orch][..],
        &["reread", "s-1", "--since", &since, "--as", &orch],
        &["reread", "s-1", "--until", &since, "--as", &orch],
    ] {
        assert!(b.refused(half).contains("come together"), "{half:?}");
    }
    let wrong = b.refused(&[
        "reread", "s-1", "--on", "sim/jump", "--since", "soon", "--as", &orch,
    ]);
    assert!(
        wrong.contains("--since soon: a time as 2026-12-01T13:12:36Z"),
        "{wrong}"
    );
    let backwards = b.refused(&[&by_hand[..], &["--until", &utc(NOW), "--as", &orch]].concat());
    assert!(backwards.contains("is before --since"), "{backwards}");
    // A dry run says what it would count, to anyone, and writes nothing.
    let dry = b
        .at(5015.0)
        .ok(&[&by_hand[..], &["--dry-run", "--as", &h]].concat());
    assert!(
        dry.ends_with("\n  a dry run: nothing written, no ledger moved, no line posted"),
        "{dry}"
    );
    assert!(
        dry.contains("3 calls, 26k tokens by hand (3 calls, 26k tokens moved from no task)"),
        "{dry}"
    );
    assert_eq!(b.tokens("sim/jump"), worth(1 + 4, 2));
    let said = b.at(5020.0).ok(&[&by_hand[..], &["--as", &orch]].concat());
    assert!(
        said.contains("\n  sim/jump: 0 calls, 0 tokens by the thread, 3 calls, 26k tokens by hand (3 calls, 26k tokens moved from no task)"),
        "{said}"
    );
    assert_eq!(b.tokens("sim/jump"), all, "every call of the session, once");
    assert_eq!(b.spent_by(&h), all, "moved, not added");
    assert_eq!(b.spent_by(&g), worth(64, 1));
    let line = format!(
        "{orch} re-read the transcripts of {h}'s session s-1: 3 calls, 26k tokens made from {} \
         to {} while it held no task, counted here by hand as executor (3 of them moved from \
         {h}'s tokens on no task)",
        utc(NOW + 4000.0),
        utc(NOW + 5020.0)
    );
    assert!(
        b.thread("sim/jump").contains(&line),
        "{:?}",
        b.thread("sim/jump")
    );
    // By hand again: what was moved is not moved twice.
    b.at(5030.0).ok(&[&by_hand[..], &["--as", &orch]].concat());
    assert_eq!(b.tokens("sim/jump"), all);
    assert_eq!(b.spent_by(&h), all);

    // A stretch in which the session held another task is refused, one before it is not.
    b.ok(&["--as", &orch, "create", "sim/other", "Other"]);
    b.at(6000.0).ok(&["--as", &h, "claim", "sim/other"]);
    let held = b
        .at(7000.0)
        .refused(&[&by_hand[..], &["--as", &orch]].concat());
    assert!(
        held.contains(&format!(
            "the session held sim/other as its executor from {}",
            utc(NOW + 6000.0)
        )),
        "{held}"
    );
    b.ok(&[
        &by_hand[..],
        &["--until", &utc(NOW + 5500.0), "--as", &orch],
    ]
    .concat());
    assert_eq!(b.tokens("sim/jump"), all);
}

#[test]
fn a_session_no_beat_read_or_nobody_was_bound_to_is_refused() {
    let mut b = Board::new("reread-refused");
    let orch = b.at(0.0).ok(&["register", "--kind", "orchestrator"]);
    let never = b.refused(&["reread", "s-1", "--as", &orch]);
    assert!(
        never.contains("no beat of session s-1 read its transcript here"),
        "{never}"
    );
    assert!(
        b.refused(&["reread", "../s-1", "--as", &orch])
            .contains("no Claude Code session's id")
    );
    // Its beats read its transcript, but no board command bound it.
    append(&b.main(), &[assistant("m1", 1, 0.0)]);
    b.beat(&b.call(None, None));
    let unbound = b.refused(&["reread", "s-1", "--as", &orch]);
    assert!(
        unbound.contains("no session on the board was ever bound to s-1"),
        "{unbound}"
    );
    let mut plain = b.env.clone();
    plain.vars.remove("TASKS_USAGE");
    let ran = run(&plain, &["reread", "s-1", "--as", &orch], "");
    assert_eq!(ran.code, 1);
    assert!(ran.err.contains("no usage folder"), "{}", ran.err);
}

#[test]
fn a_session_of_more_transcripts_than_one_write_takes_is_written_in_batches_and_told_once() {
    let mut b = Board::new("reread-batches");
    let orch = b.at(0.0).ok(&["register", "--kind", "orchestrator"]);
    b.ok(&["--as", &orch, "create", "sim/jump", "Jump"]);
    let h = b.ok(&["register", "--kind", "worker"]);
    b.at(10.0).ok(&["--as", &h, "claim", "sim/jump"]);
    b.beat(&b.call(None, Some(&format!("just tasks show sim/jump --as {h}"))));
    append(&b.main(), &[assistant("m1", 1, 20.0)]);
    b.at(20.0);
    b.beat(&b.call(None, None));
    // A workflow of more agents than one write takes, one of whose ledgers does not read.
    let run = b.dir.join("s-1/subagents/workflows/wf_1");
    // More than the 64 one write takes (`reread::BATCH`).
    let agents = 70;
    for n in 0..agents {
        let id = format!("w{n:03}");
        append(
            &run.join(format!("agent-{id}.jsonl")),
            &[assistant(&id, 1, 30.0)],
        );
    }
    fs::write(b.dir.join("usage/w000.json"), "not a ledger").unwrap();
    // A beat holds another's ledger meanwhile: passed over, for the next re-read.
    let usage = b.dir.join("usage");
    let w001 = run.join("agent-w001.jsonl");
    let beating = Reread::open(&usage, "w001", &w001, false).unwrap();
    let said = b.at(100.0).ok(&["reread", "s-1", "--as", &orch]);
    assert!(
        said.contains("\n  1 transcript whose ledger a beat held: re-read it again"),
        "{said}"
    );
    drop(beating);
    let next = b.at(110.0).ok(&["reread", "s-1", "--as", &orch]);
    assert!(next.contains("\n  sim/jump: 1 call, "), "{next}");
    // Every agent's call but the one whose ledger does not read, over the two re-reads.
    let counted: u64 = agents - 1;
    let read = agents - 1;
    assert!(
        said.starts_with(&format!("read {read} transcripts of {h}'s session s-1")),
        "{said}"
    );
    assert!(
        said.contains(&format!("\n  sim/jump: {} calls, ", counted - 1)),
        "every agent's call once, the main one's beat's kept: {said}"
    );
    assert!(
        said.contains("\n  1 transcript whose ledger does not read: what it held is lost"),
        "{said}"
    );
    assert_eq!(b.tokens("sim/jump"), worth(1 + counted, 1 + counted));
    let lines = b.thread("sim/jump");
    let told: Vec<&String> = lines.iter().filter(|l| l.contains("re-read")).collect();
    assert_eq!(
        told.len(),
        2,
        "one line for each re-read, whatever its batches: {told:?}"
    );
    assert!(
        told[0].contains(&format!(": {} calls, ", counted - 1)),
        "{told:?}"
    );
    assert!(told[1].contains(": 1 call, "), "{told:?}");
}
