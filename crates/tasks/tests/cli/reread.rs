//! `tasks reread SESSION`: a session's calls that no beat counted, counted once by hand on the task
//! its handle held when each was made, and, given by hand, a stretch in which it held none counted
//! on one task (`symphony_board::usage::reread`).

use crate::common::NOW;
use crate::{Ran, env, run, scratch};
use serde_json::{Value, json};
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use symphony_api::reports::{ReportDay, TokenSum};
use symphony_board::ReportRead;
use symphony_board::cli::Env;
use symphony_board::reports::{self, HOUR, day_start};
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

    /// The session's own ledger made as a beat before ledgers said where kept it, last written `t`
    /// seconds after `NOW` by the board's clock.
    fn kept_before_ledgers_said_where(&self, t: f64) {
        let file = self.dir.join("usage/s-1.json");
        let mut kept: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
        let fields = kept.as_object_mut().unwrap();
        assert!(fields.remove("counted").is_some());
        fields.remove("pending_from");
        fs::write(&file, kept.to_string()).unwrap();
        let at = std::time::UNIX_EPOCH + std::time::Duration::from_secs_f64(NOW + t);
        fs::File::options()
            .write(true)
            .open(&file)
            .unwrap()
            .set_modified(at)
            .unwrap();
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
    // That handle leaves: its subagent's calls stay its own (the review's first probe).
    b.at(4030.0).ok(&["leave", "--as", &g]);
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
    // By hand again: what was moved is not moved twice, and the subagent of the handle that left
    // is still its own.
    let again = b.at(5030.0).ok(&[&by_hand[..], &["--as", &orch]].concat());
    assert!(
        again.contains("1 transcript of a subagent bound to another handle"),
        "{again}"
    );
    assert_eq!(b.tokens("sim/jump"), all);
    assert_eq!(b.spent_by(&h), all);
    assert_eq!(b.spent_by(&g), worth(64, 1));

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

/// The day file of `NOW`'s day as the roll-up two hours on wrote it: the hour before that holds
/// `sums`, the others since `NOW` none, and its `usage` is the board's sums then.
fn rolled_up(folder: &Path, sums: &[TokenSum]) -> ReportDay {
    let now = NOW + 2.0 * HOUR;
    let mut day = reports::day("sim", day_start(NOW), now, now, &ReportRead::default());
    for hour in &mut day.hours {
        if hour.start >= NOW {
            hour.tokens = Some(if hour.start == NOW + HOUR {
                sums.to_vec()
            } else {
                Vec::new()
            });
        }
    }
    day.usage = Some(sums.to_vec());
    reports::write(folder, &day).unwrap();
    day
}

fn opus(role: &str, n: u64, calls: u64) -> TokenSum {
    TokenSum {
        role: role.into(),
        round: 0,
        model: "claude-opus-5-5".into(),
        speed: "standard".into(),
        input: n,
        cache_write_5m: 0,
        cache_write_1h: 0,
        cache_read: 1000 * n,
        output: 2 * n,
        calls,
    }
}

/// Where the board keeps day files, a re-read puts each call it counted in the hour it was made:
/// a call it moved out of the hour and the role the roll-up gave it, one no beat counted beside it,
/// and the newest file's sums moved by both, so the next roll-up's difference counts neither again.
/// A dry run puts nothing there, and a second re-read nothing more.
#[test]
fn a_reread_puts_its_calls_in_the_day_files_each_in_the_hour_it_was_made() {
    let mut b = Board::new("reread-days");
    let folder = b.dir.join("reports");
    b.env.vars.insert(
        "SYMPHONY_REPORTS".into(),
        folder.to_string_lossy().into_owned(),
    );
    let orch = b.at(0.0).ok(&["register", "--kind", "orchestrator"]);
    b.ok(&["--as", &orch, "create", "sim/jump", "Jump"]);
    let h = b.ok(&["register", "--kind", "worker"]);
    b.at(10.0).ok(&["--as", &h, "claim", "sim/jump"]);
    b.beat(&b.call(None, Some(&format!("just tasks show sim/jump --as {h}"))));
    b.at(50.0).ok(&["--as", &h, "release", "sim/jump"]);
    // An hour on, its own call, counted by its beat on no task, and its workflow's agent's, by none.
    append(&b.main(), &[assistant("m1", 2, HOUR + 60.0)]);
    b.at(HOUR + 60.0);
    b.beat(&b.call(None, None));
    let agent = b.dir.join("s-1/subagents/workflows/wf_1/agent-w1.jsonl");
    append(&agent, &[assistant("w1", 8, HOUR + 120.0)]);
    let rolled = rolled_up(&folder, &[opus("worker", 2, 1)]);
    let read = || reports::read(&folder, &rolled.day).unwrap().unwrap();

    let by_hand = [
        "reread",
        "s-1",
        "--on",
        "sim/jump",
        "--since",
        &utc(NOW + 50.0),
    ];
    let dry = b
        .at(2.0 * HOUR + 600.0)
        .ok(&[&by_hand[..], &["--dry-run", "--as", &orch]].concat());
    assert!(
        dry.contains(
            "\n  the day files: would put 2 calls, 10k tokens in the hours they were made, \
             taking 1 call, 2k tokens from the hours and roles that held them before\n"
        ),
        "{dry}"
    );
    assert_eq!(read(), rolled, "a dry run writes no day file");
    let said = b.ok(&[&by_hand[..], &["--as", &orch]].concat());
    assert!(
        said.ends_with(
            "\n  the day files: put 2 calls, 10k tokens in the hours they were made, taking 1 \
             call, 2k tokens from the hours and roles that held them before"
        ),
        "{said}"
    );
    let file = read();
    let hour = |at: f64| (file.hours.iter()).find(|hour| hour.start == at).unwrap();
    assert_eq!(
        hour(NOW + HOUR).tokens,
        Some(vec![opus("executor", 2 + 8, 2)]),
        "both calls in their hour, as the executor's, the worker's gone"
    );
    assert_eq!(hour(NOW).tokens, Some(vec![]));
    assert_eq!(hour(NOW - HOUR).tokens, None, "an hour unknown stays so");
    assert_eq!(
        file.usage,
        Some(vec![opus("worker", 0, 0), opus("executor", 2 + 8, 2)]),
        "the sums the next roll-up takes from: the board's own now"
    );
    assert_eq!(b.spent_by(&h), worth(2 + 8, 2));

    let again = b
        .at(2.0 * HOUR + 700.0)
        .ok(&[&by_hand[..], &["--as", &orch]].concat());
    assert!(!again.contains("the day files"), "{again}");
    assert_eq!(read(), file, "a second re-read puts nothing more");
}

#[test]
fn a_part_whose_day_file_the_reread_cannot_read_is_not_written_to_the_board_either() {
    let mut b = Board::new("reread-days-unread");
    let folder = b.dir.join("reports");
    b.env.vars.insert(
        "SYMPHONY_REPORTS".into(),
        folder.to_string_lossy().into_owned(),
    );
    let orch = b.at(0.0).ok(&["register", "--kind", "orchestrator"]);
    b.ok(&["--as", &orch, "create", "sim/jump", "Jump"]);
    let h = b.ok(&["register", "--kind", "worker"]);
    b.at(10.0).ok(&["--as", &h, "claim", "sim/jump"]);
    b.beat(&b.call(None, Some(&format!("just tasks show sim/jump --as {h}"))));
    let before = b.spent_by(&h);
    let agent = b.dir.join("s-1/subagents/agent-a1.jsonl");
    append(&agent, &[assistant("a1", 8, 20.0)]);
    let rolled = rolled_up(&folder, &[]);
    let path = folder.join(format!("{}.json", rolled.day));
    std::fs::write(&path, "{").unwrap();
    let why = format!(
        "{}: EOF while parsing an object at line 1 column 1",
        path.display()
    );

    let dry = b
        .at(HOUR)
        .ok(&["reread", "s-1", "--dry-run", "--as", &orch]);
    assert!(
        dry.contains(&format!(
            "\n  the day files could not be read ({why}): a run would stop before the board takes \
             anything"
        )),
        "{dry}"
    );
    let refused = b.refused(&["reread", "s-1", "--as", &orch]);
    assert!(
        refused.contains(&format!(
            "the day files could not take this part ({why}), so the board did not either\nwritten \
             before it stopped"
        )),
        "{refused}"
    );
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "{",
        "left as it was"
    );
    assert_eq!(b.spent_by(&h), before, "nothing of the part is counted");

    // Once the file reads, the next run counts the call, its ledger unmoved, and places it.
    reports::write(&folder, &rolled).unwrap();
    let said = b.ok(&["reread", "s-1", "--as", &orch]);
    assert!(
        said.ends_with("\n  the day files: put 1 call, 8k tokens in the hours they were made"),
        "{said}"
    );
    assert_eq!(b.spent_by(&h), worth(8, 1));

    // Files that cannot be written once the board took the part are said; the board keeps it.
    use std::os::unix::fs::PermissionsExt;
    let mode = |mode| std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(mode));
    append(
        &b.dir.join("s-1/subagents/agent-a2.jsonl"),
        &[assistant("a2", 4, 30.0)],
    );
    let file = reports::read(&folder, &rolled.day).unwrap();
    mode(0o555).unwrap();
    let said = b.run(&["reread", "s-1", "--as", &orch]);
    mode(0o755).unwrap();
    assert_eq!(said.code, 0, "{}", said.err);
    assert!(
        said.out.contains(&format!(
            "\n  the day files could not be written once the board took a part ({}",
            folder.display()
        )) && said
            .out
            .ends_with("): its calls may count twice in their hours\n"),
        "{}",
        said.out
    );
    assert_eq!(reports::read(&folder, &rolled.day).unwrap(), file);
    assert_eq!(b.spent_by(&h), worth(8 + 4, 2));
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
fn a_session_of_more_transcripts_than_one_write_takes_is_written_in_parts_each_with_its_line() {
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
    // Each part's write carries the line of what it counted: the first re-read's two, the
    // second's one, for the part that read the ledger held before.
    assert_eq!(told.len(), 3, "{told:?}");
    assert!(told[0].contains(" (part 1 of 2): 61 calls, "), "{told:?}");
    assert!(told[1].contains(" (part 2 of 2): 7 calls, "), "{told:?}");
    assert!(told[2].contains(" (part 1 of 2): 1 call, "), "{told:?}");
}

/// The review's second probe: a call made while the handle held no task, counted by the first beat
/// after it claimed the task again, is where that beat put it; a stretch by hand over its time
/// moves it no more.
#[test]
fn a_call_a_beat_counted_on_a_task_stays_there_whatever_its_time() {
    let mut b = Board::new("reread-lag");
    let orch = b.at(0.0).ok(&["register", "--kind", "orchestrator"]);
    b.ok(&["--as", &orch, "create", "sim/jump", "Jump"]);
    let h = b.ok(&["register", "--kind", "worker"]);
    b.at(10.0).ok(&["--as", &h, "claim", "sim/jump"]);
    b.beat(&b.call(None, Some(&format!("just tasks show sim/jump --as {h}"))));
    b.at(50.0).ok(&["--as", &h, "release", "sim/jump"]);
    let w1 = b.dir.join("s-1/subagents/workflows/wf_1/agent-w1.jsonl");
    append(&w1, &[assistant("w1a", 8, 100.0)]);
    b.at(200.0).ok(&["--as", &h, "claim", "sim/jump"]);
    // The first beat of the workflow's agent, after the claim, counts w1a on the task.
    b.at(300.0);
    b.beat(&b.call(Some("w1"), None));
    assert_eq!(b.tokens("sim/jump"), worth(8, 1));
    b.at(400.0).ok(&["--as", &h, "release", "sim/jump"]);
    let since = utc(NOW + 50.0);
    let said = b.at(500.0).ok(&[
        "reread", "s-1", "--on", "sim/jump", "--since", &since, "--as", &orch,
    ]);
    assert!(
        said.contains("\n  nothing that no beat had counted"),
        "{said}"
    );
    assert_eq!(b.tokens("sim/jump"), worth(8, 1), "once");
    assert_eq!(b.spent_by(&h), worth(8, 1));
}

/// A reservation is a hold: a stretch by hand meeting one on another task is refused, and the
/// calls made while it held one alone count on it.
#[test]
fn a_reservation_on_another_task_refuses_a_stretch_by_hand_that_meets_it() {
    let mut b = Board::new("reread-reserved");
    let orch = b.at(0.0).ok(&["register", "--kind", "orchestrator"]);
    b.ok(&["--as", &orch, "create", "sim/jump", "Jump"]);
    b.ok(&["--as", &orch, "create", "sim/next", "Next"]);
    let h = b.ok(&["register", "--kind", "worker"]);
    b.at(10.0);
    b.beat(&b.call(None, Some(&format!("just tasks show sim/jump --as {h}"))));
    b.at(100.0).ok(&["--as", &h, "reserve", "sim/next"]);
    let w1 = b.dir.join("s-1/subagents/workflows/wf_1/agent-w1.jsonl");
    append(&w1, &[assistant("w1a", 8, 150.0)]);
    let by_hand = |since: f64, until: f64| {
        vec![
            "reread".to_string(),
            "s-1".into(),
            "--on".into(),
            "sim/jump".into(),
            "--since".into(),
            utc(NOW + since),
            "--until".into(),
            utc(NOW + until),
            "--dry-run".into(),
            "--as".into(),
            orch.clone(),
        ]
    };
    let args = by_hand(20.0, 120.0);
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let held = b.at(200.0).refused(&args);
    assert!(
        held.contains(&format!(
            "the session held a reservation on sim/next from {}",
            utc(NOW + 100.0)
        )),
        "{held}"
    );
    let args = by_hand(20.0, 90.0);
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let said = b.ok(&args);
    assert!(
        said.contains("\n  sim/next: 1 call, 8k tokens by the thread"),
        "{said}"
    );
}

/// A part whose write is refused stops the run: the parts before it are written, each with its
/// line, and the run says what they wrote; its own ledgers are left as they were.
#[test]
fn a_part_refused_stops_the_run_and_says_what_the_parts_before_it_wrote() {
    let mut b = Board::new("reread-stopped");
    let orch = b.at(0.0).ok(&["register", "--kind", "orchestrator"]);
    b.ok(&["--as", &orch, "create", "sim/jump", "Jump"]);
    let h = b.ok(&["register", "--kind", "worker"]);
    b.at(10.0).ok(&["--as", &h, "claim", "sim/jump"]);
    b.beat(&b.call(None, Some(&format!("just tasks show sim/jump --as {h}"))));
    let run = b.dir.join("s-1/subagents/workflows/wf_1");
    for n in 0..70 {
        let id = format!("w{n:03}");
        append(
            &run.join(format!("agent-{id}.jsonl")),
            &[assistant(&id, 1, 30.0)],
        );
    }
    // The last agent's ledger says a beat counted its call on the handle with no task, in a role
    // of which the board holds nothing: moving it is refused.
    let last = run.join("agent-w069.jsonl");
    let end = fs::metadata(&last).unwrap().len();
    let ledger = json!({"transcript": last, "offset": end, "seen": ["w069"],
        "counted": [{"to": end, "on": {"handle": h, "slug": "", "role": "ghost"}}]});
    fs::write(b.dir.join("usage/w069.json"), ledger.to_string()).unwrap();
    let since = utc(NOW + 20.0);
    let stopped = b.at(100.0).refused(&[
        "reread", "s-1", "--on", "sim/jump", "--since", &since, "--as", &orch,
    ]);
    assert!(stopped.contains("hold less than"), "{stopped}");
    assert!(
        stopped.contains("written before it stopped, each part with its line on the thread: read"),
        "{stopped}"
    );
    assert!(stopped.contains("\n  sim/jump: 63 calls, "), "{stopped}");
    assert_eq!(b.tokens("sim/jump"), worth(63, 63));
    let lines = b.thread("sim/jump");
    let told: Vec<&String> = lines.iter().filter(|l| l.contains("re-read")).collect();
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(told[0].contains(" (part 1 of 2): 63 calls, "), "{told:?}");
    // The part refused is read again by the next run, as nothing of it was written.
    fs::write(b.dir.join("usage/w069.json"), "{}").unwrap();
    let next = b.at(110.0).ok(&[
        "reread", "s-1", "--on", "sim/jump", "--since", &since, "--as", &orch,
    ]);
    assert!(next.contains("\n  sim/jump: 7 calls, "), "{next}");
    assert_eq!(b.tokens("sim/jump"), worth(70, 70));
}

/// A ledger kept before ledgers said where its beats counted: a stretch by hand moves what they
/// counted only where the handle held nothing from the call until the ledger's last write, as then
/// every beat counted it on no task; it leaves the rest and says so; and a second run moves none
/// of it again.
#[test]
fn a_ledger_kept_before_ledgers_said_where_moves_only_what_no_hold_met_and_never_twice() {
    let mut b = Board::new("reread-old");
    let orch = b.at(0.0).ok(&["register", "--kind", "orchestrator"]);
    b.ok(&["--as", &orch, "create", "sim/jump", "Jump"]);
    let h = b.ok(&["register", "--kind", "worker"]);
    b.at(10.0);
    b.beat(&b.call(None, Some(&format!("just tasks show sim/jump --as {h}"))));
    append(&b.main(), &[assistant("m1", 1, 20.0)]);
    b.at(20.0);
    b.beat(&b.call(None, None));
    b.at(25.0).ok(&["--as", &h, "claim", "sim/jump"]);
    b.at(26.0).ok(&["--as", &h, "release", "sim/jump"]);
    append(&b.main(), &[assistant("m2", 2, 30.0)]);
    b.at(30.0);
    b.beat(&b.call(None, None));
    assert_eq!(b.spent_by(&h), worth(1 + 2, 2), "both on no task");
    b.kept_before_ledgers_said_where(40.0);
    let since = utc(NOW + 15.0);
    let by_hand = [
        "reread", "s-1", "--on", "sim/jump", "--since", &since, "--as", &orch,
    ];
    let said = b.at(50.0).ok(&by_hand);
    // m1: the task held at 25 may have been where a beat until 40 counted it, so it stays; m2:
    // nothing held from 30 to 40, so it was counted on no task, and moves.
    assert!(
        said.contains(
            "\n  sim/jump: 0 calls, 0 tokens by the thread, 1 call, 2k tokens by hand (1 call, 2k \
             tokens moved from no task); 1 call, 1k tokens of the stretch left where beats \
             counted them before ledgers said where"
        ),
        "{said}"
    );
    assert_eq!(b.tokens("sim/jump"), worth(2, 1));
    assert_eq!(b.spent_by(&h), worth(1 + 2, 2), "moved, not added");
    let lines = b.thread("sim/jump");
    let told: Vec<&String> = lines.iter().filter(|l| l.contains("re-read")).collect();
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(
        told[0].ends_with(
            "; and 1 call, 1k tokens made then left where beats counted them before they said where"
        ),
        "{told:?}"
    );
    // Again: m2 is where the first run put it, m1 where it was.
    let again = b.at(60.0).ok(&by_hand);
    assert!(
        again.contains("1 call, 1k tokens of the stretch left"),
        "{again}"
    );
    assert_eq!(b.tokens("sim/jump"), worth(2, 1));
    assert_eq!(b.spent_by(&h), worth(1 + 2, 2));
    assert_eq!(
        b.thread("sim/jump").len(),
        lines.len(),
        "nothing counted, no line"
    );
}

/// The review's third probe: a task created for the session is reserved for it, as its creation
/// line says. A stretch by hand meeting it on another task is refused, and a call no beat counted,
/// made while the session held it alone, counts on it as a beat would have.
#[test]
fn a_task_created_for_the_session_is_a_reservation_the_reread_reads() {
    let mut b = Board::new("reread-created-for");
    let orch = b.at(0.0).ok(&["register", "--kind", "orchestrator"]);
    b.ok(&["--as", &orch, "create", "sim/jump", "Jump"]);
    let h = b.ok(&["register", "--kind", "worker"]);
    b.at(10.0);
    b.beat(&b.call(None, Some(&format!("just tasks show sim/jump --as {h}"))));
    b.at(100.0)
        .ok(&["--as", &orch, "create", "sim/other", "Other", "--for", &h]);
    append(&b.main(), &[assistant("m1", 4, 120.0)]);
    b.at(120.0);
    b.beat(&b.call(None, None));
    assert_eq!(b.tokens("sim/other"), worth(4, 1), "a beat counts on it");
    let w1 = b.dir.join("s-1/subagents/workflows/wf_1/agent-w1.jsonl");
    append(&w1, &[assistant("w1a", 8, 130.0)]);
    let since = utc(NOW + 50.0);
    let held = b.at(200.0).refused(&[
        "reread", "s-1", "--on", "sim/jump", "--since", &since, "--as", &orch,
    ]);
    assert!(
        held.contains(&format!(
            "the session held a reservation on sim/other from {}",
            utc(NOW + 100.0)
        )),
        "{held}"
    );
    let said = b.ok(&["reread", "s-1", "--as", &orch]);
    assert!(
        said.contains("\n  sim/other: 1 call, 8k tokens by the thread"),
        "{said}"
    );
    assert_eq!(b.tokens("sim/other"), worth(4 + 8, 2));
    assert_eq!(b.tokens("sim/jump"), worth(0, 0));
}

/// An old ledger's call is left where it is when a task created for the session reserved one
/// between the call and the ledger's last write, as a beat then may have counted it there: here
/// one did, and moving it would count it twice.
#[test]
fn a_reservation_made_at_creation_keeps_an_old_ledgers_call_where_it_is() {
    let mut b = Board::new("reread-old-created");
    let orch = b.at(0.0).ok(&["register", "--kind", "orchestrator"]);
    b.ok(&["--as", &orch, "create", "sim/base", "Base"]);
    let h = b.ok(&["register", "--kind", "worker"]);
    b.at(10.0);
    b.beat(&b.call(None, Some(&format!("just tasks show sim/base --as {h}"))));
    for (id, n, t) in [("m0", 8, 12.0), ("m1", 1, 20.0)] {
        append(&b.main(), &[assistant(id, n, t)]);
        b.at(t);
        b.beat(&b.call(None, None));
    }
    b.at(25.0)
        .ok(&["--as", &orch, "create", "sim/jump", "Jump", "--for", &h]);
    append(&b.main(), &[assistant("m2", 2, 30.0)]);
    b.at(30.0);
    b.beat(&b.call(None, None));
    assert_eq!(
        b.tokens("sim/jump"),
        worth(2, 1),
        "m2's beat counted it there"
    );
    assert_eq!(b.spent_by(&h), worth(8 + 1 + 2, 3));
    b.kept_before_ledgers_said_where(40.0);
    let lines = b.thread("sim/jump").len();
    let said = b.at(50.0).ok(&[
        "reread",
        "s-1",
        "--on",
        "sim/jump",
        "--since",
        &utc(NOW + 15.0),
        "--as",
        &orch,
    ]);
    assert!(
        said.contains(
            "(0 calls, 0 tokens moved from no task); 2 calls, 3k tokens of the stretch left where \
             beats counted them before ledgers said where"
        ),
        "{said}"
    );
    assert_eq!(b.tokens("sim/jump"), worth(2, 1), "m2 once");
    assert_eq!(b.spent_by(&h), worth(8 + 1 + 2, 3));
    assert_eq!(
        b.thread("sim/jump").len(),
        lines,
        "nothing counted, no line"
    );
}
