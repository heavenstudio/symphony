use super::*;
use serde_json::json;
use std::cell::Cell;
use std::io::Write as _;

/// A folder of the test's own, removed when it ends.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let dir = std::env::temp_dir().join(format!("usage-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Folder(dir)
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// An assistant line of message `id`, as Claude Code writes one for each content block.
fn assistant(id: &str, input: u64, five: u64, hour: u64, read: u64, output: u64) -> String {
    json!({
        "type": "assistant", "sessionId": "s-1", "isSidechain": false,
        "message": {
            "id": id, "model": "claude-opus-5-5", "role": "assistant",
            "content": [{"type": "text", "text": "\"usage\" in the text"}],
            "usage": {
                "input_tokens": input,
                "cache_creation_input_tokens": five + hour,
                "cache_read_input_tokens": read,
                "output_tokens": output,
                "cache_creation": {"ephemeral_5m_input_tokens": five, "ephemeral_1h_input_tokens": hour},
                "service_tier": "standard", "speed": "standard", "fallback_credit": null,
            },
        },
    })
    .to_string()
}

fn append(path: &Path, text: &str) {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    file.write_all(text.as_bytes()).unwrap();
}

fn tokens(input: u64, five: u64, hour: u64, read: u64, output: u64, calls: u64) -> Tokens {
    Tokens {
        input,
        cache_write_5m: five,
        cache_write_1h: hour,
        cache_read: read,
        output,
        calls,
    }
}

fn opus(t: Tokens) -> Spent {
    Spent {
        model: "claude-opus-5-5".into(),
        speed: "standard".into(),
        tokens: t,
    }
}

/// Where a beat of handle `h` counted with no task held.
fn nowhere() -> On {
    on("h", "", "worker")
}

fn on(handle: &str, slug: &str, role: &str) -> On {
    On {
        handle: handle.into(),
        slug: slug.into(),
        role: role.into(),
    }
}

/// One beat's read of `key`'s ledger: what it hands the board, the board taking it (on `h` with no
/// task) or not.
fn beat(ledgers: &Path, key: &str, transcript: &Path, recorded: bool) -> Vec<Spent> {
    beat_on(ledgers, key, transcript, recorded.then(nowhere))
}

/// One beat's read of `key`'s ledger, the board counting it where `on` says, or not taking it.
fn beat_on(ledgers: &Path, key: &str, transcript: &Path, on: Option<On>) -> Vec<Spent> {
    let ledger = Ledger::open(ledgers, key, transcript).expect("the ledger is free");
    let spent = ledger.spent().to_vec();
    ledger.close(on);
    spent
}

#[test]
fn a_beat_reads_only_what_the_transcript_gained_and_counts_each_message_once() {
    let folder = Folder::new("gained");
    let (ledgers, transcript) = (folder.path("usage"), folder.path("s-1.jsonl"));
    let user = json!({"type": "user", "message": {"role": "user", "content": "hi"}}).to_string();
    append(
        &transcript,
        &format!(
            "{user}\n{}\n{}\n",
            assistant("m1", 2, 100, 0, 1_000, 10),
            assistant("m1", 2, 100, 0, 1_000, 10)
        ),
    );
    assert_eq!(
        beat(&ledgers, "agent-1", &transcript, true),
        [opus(tokens(2, 100, 0, 1_000, 10, 1))]
    );
    assert_eq!(beat(&ledgers, "agent-1", &transcript, true), []);
    // The message's last line comes after the beat that counted it: it counts no more.
    append(
        &transcript,
        &format!(
            "{}\n{}\n",
            assistant("m1", 2, 100, 0, 1_000, 10),
            assistant("m2", 1, 0, 50, 1_100, 20)
        ),
    );
    assert_eq!(
        beat(&ledgers, "agent-1", &transcript, true),
        [opus(tokens(1, 0, 50, 1_100, 20, 1))]
    );
}

/// The lines a fork inherits as Claude Code writes them: the parent's message `call_by`, its Agent
/// call `toolu_fork`, and the result that answers it, which carries the fork's directive.
fn forked_from(call_by: &str) -> String {
    let call = json!({"type": "assistant", "message": {"id": call_by, "model": "claude-opus-5-5",
        "content": [{"type": "tool_use", "id": "toolu_fork", "name": "Agent", "input": {}}],
        "usage": {"input_tokens": 1, "output_tokens": 1}}});
    let result = json!({"type": "user", "message": {"role": "user", "content": [
        {"type": "tool_result", "tool_use_id": "toolu_fork", "content": "forked"},
        {"type": "text", "text": "Your directive: triage group D"}]}});
    format!("{call}\n{result}\n")
}

fn meta(transcript: &Path, text: &str) {
    let name = transcript.file_name().unwrap().to_str().unwrap();
    let name = name.strip_suffix(".jsonl").unwrap();
    fs::write(transcript.with_file_name(format!("{name}.meta.json")), text).unwrap();
}

#[test]
fn a_forks_inherited_history_is_passed_over_up_to_the_result_of_the_call_that_made_it() {
    let folder = Folder::new("fork");
    let (ledgers, transcript) = (folder.path("usage"), folder.path("agent-f1.jsonl"));
    meta(
        &transcript,
        r#"{"agentType": "fork", "isFork": true, "toolUseId": "toolu_fork",
            "parentAgentId": "p1"}"#,
    );
    // Its parent's history, under the parent's ids: the first beat reads it, and counts nothing.
    append(
        &transcript,
        &format!("{}\n", assistant("p1", 5, 0, 0, 50, 5)),
    );
    assert_eq!(beat(&ledgers, "f1", &transcript, true), []);
    let result = forked_from("p2");
    let (call, answer) = result.split_at(result.find('\n').unwrap() + 1);
    append(&transcript, call);
    assert_eq!(beat(&ledgers, "f1", &transcript, true), []);
    // The result that answers the parent's call ends it: what follows is the fork's own.
    append(
        &transcript,
        &format!("{answer}{}\n", assistant("f1", 1, 10, 0, 100, 1)),
    );
    assert_eq!(
        beat(&ledgers, "f1", &transcript, true),
        [opus(tokens(1, 10, 0, 100, 1, 1))]
    );
    // A later result of a call of the same id is the fork's own line, counted as any other.
    append(
        &transcript,
        &format!("{answer}{}\n", assistant("f2", 2, 0, 0, 200, 2)),
    );
    assert_eq!(
        beat(&ledgers, "f1", &transcript, true),
        [opus(tokens(2, 0, 0, 200, 2, 1))]
    );
}

#[test]
fn a_transcript_whose_meta_names_no_fork_or_cannot_be_read_is_read_whole() {
    for (key, said) in [
        (
            "plain",
            Some(r#"{"agentType": "general-purpose", "toolUseId": "toolu_fork"}"#),
        ),
        ("unnamed", Some(r#"{"isFork": true}"#)),
        ("broken", Some("{")),
        ("none", None),
    ] {
        let folder = Folder::new(&format!("meta-{key}"));
        let (ledgers, transcript) = (folder.path("usage"), folder.path("agent-a1.jsonl"));
        if let Some(said) = said {
            meta(&transcript, said);
        }
        append(&transcript, &forked_from("p2"));
        assert_eq!(
            beat(&ledgers, "a1", &transcript, true),
            [opus(tokens(1, 0, 0, 0, 1, 1))],
            "{key}"
        );
    }
}

#[test]
fn a_meta_names_a_fork_only_by_true_and_the_call_by_its_text() {
    let folder = Folder::new("meta-kinds");
    let transcript = folder.path("agent-a1.jsonl");
    for (said, until) in [
        (
            r#"{"isFork": true, "toolUseId": "toolu_fork"}"#,
            Some("toolu_fork"),
        ),
        (r#"{"isFork": "true", "toolUseId": "toolu_fork"}"#, None),
        (r#"{"isFork": 1, "toolUseId": "toolu_fork"}"#, None),
        (r#"{"isFork": false, "toolUseId": "toolu_fork"}"#, None),
        (r#"{"isFork": true, "toolUseId": 5}"#, None),
        (r#"{"isFork": true, "toolUseId": ""}"#, None),
    ] {
        meta(&transcript, said);
        assert_eq!(inherited_until(&transcript).as_deref(), until, "{said}");
    }
    assert_eq!(inherited_until(&folder.path("s-1.txt")), None);
}

#[test]
fn a_line_that_is_not_text_is_passed_over_and_what_follows_is_read() {
    let folder = Folder::new("bytes");
    let (ledgers, transcript) = (folder.path("usage"), folder.path("s-1.jsonl"));
    let mut bytes = b"{\"type\": \"assistant\", \"usage\": \"\xff\"}\n".to_vec();
    bytes.extend(format!("{}\n", assistant("m1", 1, 0, 0, 10, 1)).into_bytes());
    fs::write(&transcript, bytes).unwrap();
    assert_eq!(
        beat(&ledgers, "k", &transcript, true),
        [opus(tokens(1, 0, 0, 10, 1, 1))]
    );
}

#[test]
fn a_line_still_being_written_is_read_whole_at_the_next_beat() {
    let folder = Folder::new("partial");
    let (ledgers, transcript) = (folder.path("usage"), folder.path("s-1.jsonl"));
    let line = assistant("m1", 3, 0, 0, 500, 7);
    let (head, tail) = line.split_at(line.len() / 2);
    append(&transcript, head);
    assert_eq!(beat(&ledgers, "k", &transcript, true), []);
    append(&transcript, &format!("{tail}\n"));
    assert_eq!(
        beat(&ledgers, "k", &transcript, true),
        [opus(tokens(3, 0, 0, 500, 7, 1))]
    );
}

#[test]
fn what_the_board_did_not_take_is_handed_again_with_what_came_after() {
    let folder = Folder::new("pending");
    let (ledgers, transcript) = (folder.path("usage"), folder.path("s-1.jsonl"));
    append(
        &transcript,
        &format!("{}\n", assistant("m1", 1, 10, 0, 100, 1)),
    );
    // Not bound yet: the board takes nothing, and the ledger keeps it.
    assert_eq!(
        beat(&ledgers, "k", &transcript, false),
        [opus(tokens(1, 10, 0, 100, 1, 1))]
    );
    append(
        &transcript,
        &format!("{}\n", assistant("m2", 2, 20, 0, 200, 2)),
    );
    assert_eq!(
        beat(&ledgers, "k", &transcript, true),
        [opus(tokens(3, 30, 0, 300, 3, 2))]
    );
    assert_eq!(beat(&ledgers, "k", &transcript, true), []);
}

#[test]
fn kinds_models_and_speeds_are_kept_apart_and_synthetic_messages_are_no_calls() {
    let folder = Folder::new("kinds");
    let (ledgers, transcript) = (folder.path("usage"), folder.path("s-1.jsonl"));
    let fast = json!({"type": "assistant", "message": {"id": "f1", "model": "claude-opus-5-5",
        "usage": {"input_tokens": 5, "output_tokens": 6, "speed": "fast"}}});
    // A write with no split is the five-minute kind; one the split leaves part of, that part too.
    let unsplit = json!({"type": "assistant", "message": {"id": "u1", "model": "claude-haiku-4-5",
        "usage": {"input_tokens": 1, "cache_creation_input_tokens": 40, "output_tokens": 2}}});
    let short = json!({"type": "assistant", "message": {"id": "p1", "model": "claude-haiku-4-5",
        "usage": {"cache_creation_input_tokens": 30, "output_tokens": 1,
                  "cache_creation": {"ephemeral_5m_input_tokens": 0, "ephemeral_1h_input_tokens": 20}}}});
    let synthetic = json!({"type": "assistant", "message": {"id": "x1", "model": "<synthetic>",
        "usage": {"input_tokens": 0, "output_tokens": 0}}});
    let summary = json!({"type": "summary", "usage": "x", "assistant": "y"});
    append(
        &transcript,
        &format!(
            "{fast}\n{unsplit}\n{short}\n{synthetic}\n{summary}\nnot json \"assistant\" \"usage\"\n"
        ),
    );
    let haiku = |t: Tokens| Spent {
        model: "claude-haiku-4-5".into(),
        speed: "standard".into(),
        tokens: t,
    };
    assert_eq!(
        beat(&ledgers, "k", &transcript, true),
        [
            haiku(tokens(1, 50, 20, 0, 3, 2)),
            Spent {
                model: "claude-opus-5-5".into(),
                speed: "fast".into(),
                tokens: tokens(5, 0, 0, 0, 6, 1),
            },
        ]
    );
}

#[test]
fn a_field_of_another_kind_passes_its_line_over_and_a_null_one_reads_as_absent() {
    let base = || {
        json!({"type": "assistant", "message": {"id": "m1", "model": "claude-opus-5-5",
            "usage": {"input_tokens": 1, "cache_creation_input_tokens": 30, "cache_read_input_tokens": 3,
                      "output_tokens": 4, "speed": "fast",
                      "cache_creation": {"ephemeral_5m_input_tokens": 10, "ephemeral_1h_input_tokens": 20}}}})
    };
    let read = |line: &Value| message(line.to_string().as_bytes());
    let fast = |t: Tokens| Spent {
        model: "claude-opus-5-5".into(),
        speed: "fast".into(),
        tokens: t,
    };
    assert_eq!(
        read(&base()),
        Some(("m1".into(), fast(tokens(1, 10, 20, 3, 4, 1))))
    );
    let usage = ["message", "usage"];
    let split = ["message", "usage", "cache_creation"];
    for (at, key, value) in [
        (&usage[..], "input_tokens", json!("1")),
        (&usage[..], "output_tokens", json!(4.5)),
        (&usage[..], "cache_read_input_tokens", json!(-3)),
        (&usage[..], "cache_creation_input_tokens", json!(true)),
        (&split[..], "ephemeral_1h_input_tokens", json!("20")),
        (&usage[..], "cache_creation", json!(30)),
        (&usage[..], "speed", json!(1)),
        (&["message"][..], "model", json!(["claude-opus-5-5"])),
        (&["message"][..], "id", json!(7)),
        (&["message"][..], "usage", json!("none")),
        (&[][..], "type", json!(["assistant"])),
    ] {
        let mut line = base();
        let mut field = &mut line;
        for step in at {
            field = &mut field[*step];
        }
        field[key] = value.clone();
        assert_eq!(read(&line), None, "{key} = {value}");
    }
    let mut nulls = base();
    for key in ["input_tokens", "cache_creation", "speed"] {
        nulls["message"]["usage"][key] = Value::Null;
    }
    nulls["message"]["model"] = Value::Null;
    // No split: the cache write is the five-minute kind; no speed: standard; no model: "".
    assert_eq!(
        read(&nulls),
        Some((
            "m1".into(),
            Spent {
                model: String::new(),
                speed: "standard".into(),
                tokens: tokens(0, 30, 0, 3, 4, 1),
            }
        ))
    );
}

#[test]
fn a_second_beat_of_the_key_meanwhile_reads_nothing_and_the_next_reads_what_it_left() {
    let folder = Folder::new("held");
    let (ledgers, transcript) = (folder.path("usage"), folder.path("s-1.jsonl"));
    append(
        &transcript,
        &format!("{}\n", assistant("m1", 1, 0, 0, 0, 1)),
    );
    let first = Ledger::open(&ledgers, "k", &transcript).unwrap();
    assert!(Ledger::open(&ledgers, "k", &transcript).is_none());
    // Another key is its own.
    assert_eq!(
        beat(&ledgers, "other", &transcript, true),
        [opus(tokens(1, 0, 0, 0, 1, 1))]
    );
    first.close(Some(nowhere()));
    append(
        &transcript,
        &format!("{}\n", assistant("m2", 2, 0, 0, 0, 2)),
    );
    assert_eq!(
        beat(&ledgers, "k", &transcript, true),
        [opus(tokens(2, 0, 0, 0, 2, 1))]
    );
}

#[test]
fn a_closed_ledger_lets_its_key_go_though_a_child_started_meanwhile_holds_its_lock_still() {
    let folder = Folder::new("inherited");
    let (ledgers, transcript) = (folder.path("usage"), folder.path("s-1.jsonl"));
    append(
        &transcript,
        &format!("{}\n", assistant("m1", 1, 0, 0, 0, 1)),
    );
    let first = Ledger::open(&ledgers, "k", &transcript).unwrap();
    // What a child forked now holds until its exec closes it: the same open lock.
    let inherited = first._lock.file().try_clone().unwrap();
    first.close(Some(nowhere()));
    append(
        &transcript,
        &format!("{}\n", assistant("m2", 2, 0, 0, 0, 2)),
    );
    assert_eq!(
        beat(&ledgers, "k", &transcript, true),
        [opus(tokens(2, 0, 0, 0, 2, 1))]
    );
    drop(inherited);
}

#[test]
fn a_ledger_that_does_not_parse_starts_at_the_end_and_counts_nothing_again() {
    let folder = Folder::new("corrupt");
    let (ledgers, transcript) = (folder.path("usage"), folder.path("s-1.jsonl"));
    append(
        &transcript,
        &format!("{}\n", assistant("m1", 1, 0, 0, 0, 1)),
    );
    fs::create_dir_all(&ledgers).unwrap();
    fs::write(ledgers.join("k.json"), "{cut sh").unwrap();
    assert_eq!(beat(&ledgers, "k", &transcript, true), []);
    append(
        &transcript,
        &format!("{}\n", assistant("m2", 2, 0, 0, 0, 2)),
    );
    assert_eq!(
        beat(&ledgers, "k", &transcript, true),
        [opus(tokens(2, 0, 0, 0, 2, 1))]
    );
}

#[test]
fn another_transcript_or_a_shorter_one_is_read_from_its_start() {
    let folder = Folder::new("another");
    let ledgers = folder.path("usage");
    let (one, two) = (folder.path("one.jsonl"), folder.path("two.jsonl"));
    append(&one, &format!("{}\n", assistant("m1", 1, 0, 0, 0, 1)));
    append(&two, &format!("{}\n", assistant("n1", 4, 0, 0, 0, 4)));
    assert_eq!(beat(&ledgers, "k", &one, true).len(), 1);
    assert_eq!(
        beat(&ledgers, "k", &two, true),
        [opus(tokens(4, 0, 0, 0, 4, 1))]
    );
    // Replaced by a shorter file: its start is new.
    let shorter = assistant("z", 1, 0, 0, 0, 0);
    assert!(shorter.len() < assistant("n1", 4, 0, 0, 0, 4).len());
    fs::write(&two, format!("{shorter}\n")).unwrap();
    assert_eq!(
        beat(&ledgers, "k", &two, true),
        [opus(tokens(1, 0, 0, 0, 0, 1))]
    );
}

#[test]
fn a_transcript_longer_than_one_read_is_read_over_several_beats() {
    let folder = Folder::new("long");
    let (ledgers, transcript) = (folder.path("usage"), folder.path("s-1.jsonl"));
    let padding = "x".repeat(usize::try_from(READ_AT_MOST / 2).unwrap());
    let filler = json!({"type": "user", "message": {"content": padding}}).to_string();
    append(
        &transcript,
        &format!("{filler}\n{filler}\n{}\n", assistant("m1", 1, 0, 0, 0, 1)),
    );
    assert_eq!(beat(&ledgers, "k", &transcript, true), []);
    assert_eq!(
        beat(&ledgers, "k", &transcript, true),
        [opus(tokens(1, 0, 0, 0, 1, 1))]
    );
}

#[test]
fn a_missing_transcript_hands_only_what_waited() {
    let folder = Folder::new("missing");
    let ledgers = folder.path("usage");
    assert_eq!(beat(&ledgers, "k", &folder.path("gone.jsonl"), true), []);
    assert!(Ledger::open(&ledgers, "../k", &folder.path("gone.jsonl")).is_none());
}

#[test]
fn a_subagents_transcript_is_its_own_never_its_parents() {
    let event = |pairs: Value| pairs.as_object().unwrap().clone();
    let main = "/h/.claude/projects/-r/s-1.jsonl";
    assert_eq!(
        of_event(&event(
            json!({"session_id": "s-1", "transcript_path": main})
        )),
        Some(PathBuf::from(main))
    );
    assert_eq!(
        of_event(&event(
            json!({"agent_id": "a1", "session_id": "s-1", "transcript_path": main})
        )),
        Some(PathBuf::from(
            "/h/.claude/projects/-r/s-1/subagents/agent-a1.jsonl"
        ))
    );
    let own = "/h/.claude/projects/-r/s-1/subagents/agent-a1.jsonl";
    assert_eq!(
        of_event(&event(json!({"agent_id": "a1", "transcript_path": own}))),
        Some(PathBuf::from(own))
    );
    assert_eq!(
        of_event(&event(json!({"agent_id": "a1", "transcript_path": main,
                                "agent_transcript_path": "/elsewhere/agent-a1.jsonl"}))),
        Some(PathBuf::from("/elsewhere/agent-a1.jsonl"))
    );
    // Another agent's path is not this one's.
    assert_eq!(
        of_event(&event(json!({"agent_id": "a1", "transcript_path": main,
                                "agent_transcript_path": "/elsewhere/agent-b2.jsonl"}))),
        Some(PathBuf::from(
            "/h/.claude/projects/-r/s-1/subagents/agent-a1.jsonl"
        ))
    );
    for refused in [
        json!({"agent_id": "../a1", "transcript_path": main}),
        json!({"session_id": "s-1", "transcript_path": "relative.jsonl"}),
        json!({"session_id": "s-1"}),
        json!({"agent_id": "a1"}),
    ] {
        assert_eq!(of_event(&event(refused.clone())), None, "{refused}");
    }
}

#[test]
fn a_new_ledger_prunes_those_left_a_week_whose_transcript_is_gone() {
    let folder = Folder::new("prune");
    let ledgers = folder.path("usage");
    fs::create_dir_all(&ledgers).unwrap();
    let (kept, gone) = (folder.path("kept.jsonl"), folder.path("gone.jsonl"));
    append(&kept, &format!("{}\n", assistant("m1", 1, 0, 0, 10, 1)));
    // Each as a beat left it: the transcript read to its end.
    let naming = |transcript: &Path| {
        serde_json::to_string(&Kept {
            transcript: transcript.to_string_lossy().into_owned(),
            offset: fs::metadata(transcript).map_or(0, |m| m.len()),
            ..Kept::default()
        })
        .unwrap()
    };
    for (name, text) in [
        ("old.json", naming(&gone)),
        ("old.lock", String::new()),
        ("resumed.json", naming(&kept)),
        ("resumed.lock", String::new()),
        ("broken.json", "{".into()),
        ("lone.lock", String::new()),
        ("new.json", naming(&gone)),
        ("new.lock", String::new()),
    ] {
        fs::write(ledgers.join(name), text).unwrap();
    }
    let week = SystemTime::now() + PRUNE_AFTER;
    let fresh = |name: &str| {
        let file = File::options()
            .write(true)
            .open(ledgers.join(name))
            .unwrap();
        file.set_modified(week).unwrap();
    };
    fresh("new.json");
    prune(&ledgers, week);
    let mut left: Vec<String> = fs::read_dir(&ledgers)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    crate::order::sort_by(&mut left, &Ord::cmp);
    assert_eq!(
        left,
        [
            "broken.json",
            "new.json",
            "new.lock",
            "resumed.json",
            "resumed.lock"
        ],
        "a week idle, only the ledger whose transcript is gone goes, with its lock"
    );
    // The session resumed after its week reads on from where its ledger stopped.
    append(&kept, &format!("{}\n", assistant("m2", 2, 0, 0, 20, 2)));
    assert_eq!(
        beat(&ledgers, "resumed", &kept, true),
        [opus(tokens(2, 0, 0, 20, 2, 1))]
    );
}

/// `line` with its `timestamp` set to `at`, seconds since the epoch.
fn at(line: &str, at: f64) -> String {
    let mut value: Value = serde_json::from_str(line).unwrap();
    value["timestamp"] = json!(super::super::reread::utc(at));
    value.to_string()
}

/// A session's folder in the real layout: `PROJECT/s-1.jsonl`, its subagents' and its workflows'.
struct Session {
    folder: Folder,
}

impl Session {
    fn new(name: &str) -> Session {
        let folder = Folder::new(name);
        fs::create_dir_all(folder.path("s-1/subagents/workflows")).unwrap();
        Session { folder }
    }

    fn main(&self) -> PathBuf {
        self.folder.path("s-1.jsonl")
    }

    /// Where a beat of subagent `agent` looks first: beside the session's transcript.
    fn named(&self, agent: &str) -> PathBuf {
        self.folder
            .path(&format!("s-1/subagents/agent-{agent}.jsonl"))
    }

    /// A workflow agent's transcript in run `run`.
    fn workflow(&self, run: &str, agent: &str) -> PathBuf {
        let folder = self.folder.path(&format!("s-1/subagents/workflows/{run}"));
        fs::create_dir_all(&folder).unwrap();
        folder.join(format!("agent-{agent}.jsonl"))
    }

    fn ledgers(&self) -> PathBuf {
        self.folder.path("usage")
    }
}

#[test]
fn a_workflow_agents_transcript_is_found_in_its_run_once_and_kept_by_its_ledger() {
    let s = Session::new("workflow");
    let own = s.workflow("wf_2", "w1");
    s.workflow("wf_1", "other");
    append(&own, &format!("{}\n", assistant("w1", 1, 0, 0, 10, 1)));
    assert_eq!(found(&s.named("w1"), ""), own);
    assert_eq!(
        beat(&s.ledgers(), "w1", &s.named("w1"), true),
        [opus(tokens(1, 0, 0, 10, 1, 1))]
    );
    // Its runs can no longer be listed, its path still be reached: the ledger's is taken as is.
    let runs = s.folder.path("s-1/subagents/workflows");
    let mode = |bits: u32| {
        use std::os::unix::fs::PermissionsExt as _;
        fs::set_permissions(&runs, fs::Permissions::from_mode(bits)).unwrap();
    };
    mode(0o100);
    append(&own, &format!("{}\n", assistant("w2", 2, 0, 0, 20, 2)));
    let read = beat(&s.ledgers(), "w1", &s.named("w1"), true);
    let unlisted = found(&s.named("w1"), "");
    mode(0o755);
    assert_eq!(read, [opus(tokens(2, 0, 0, 20, 2, 1))]);
    assert_eq!(
        unlisted,
        s.named("w1"),
        "with no ledger, the run is looked for"
    );
    // A path a ledger kept is taken only for this subagent of this session.
    let elsewhere = s.folder.path("agent-w1.jsonl");
    append(&elsewhere, "");
    assert_eq!(found(&s.named("w1"), elsewhere.to_str().unwrap()), own);
    // A plain subagent's transcript, where the event puts it, is never looked for elsewhere.
    append(&s.named("p1"), "");
    assert_eq!(found(&s.named("p1"), ""), s.named("p1"));
    // Nor is a session's own, or a file no subagents' folder holds.
    assert_eq!(found(&s.main(), ""), s.main());
    assert_eq!(found(&s.folder.path("agent-w1.jsonl"), ""), elsewhere);
}

#[test]
fn a_ledger_that_named_where_the_event_put_a_workflow_agent_reads_its_run_from_its_start() {
    let s = Session::new("stale");
    fs::create_dir_all(s.ledgers()).unwrap();
    // As every workflow agent's beats left it before its transcript was found: read nothing.
    let stale = json!({"transcript": s.named("w1"), "offset": 0, "seen": [], "pending": []});
    fs::write(s.ledgers().join("w1.json"), stale.to_string()).unwrap();
    let own = s.workflow("wf_1", "w1");
    append(
        &own,
        &format!(
            "{}\n{}\n",
            assistant("w1", 1, 0, 0, 0, 1),
            assistant("w2", 2, 0, 0, 0, 2)
        ),
    );
    assert_eq!(
        beat(&s.ledgers(), "w1", &s.named("w1"), true),
        [opus(tokens(3, 0, 0, 0, 3, 2))]
    );
}

#[test]
fn a_beat_of_one_of_a_thousand_workflow_agents_reads_its_own_transcript_alone() {
    let s = Session::new("thousand");
    for run in 0..20 {
        s.workflow(&format!("wf_{run:02}"), "none");
    }
    for n in 0..1000 {
        let own = s.workflow("wf_big", &format!("a{n}"));
        append(
            &own,
            &format!("{}\n", assistant(&format!("m{n}"), 1, 0, 0, 0, 1)),
        );
    }
    let mut all = Tokens::default();
    let listed = LISTINGS.with(Cell::get);
    for n in 0..1000 {
        let agent = format!("a{n}");
        let read = beat(&s.ledgers(), &agent, &s.named(&agent), true);
        assert_eq!(read, [opus(tokens(1, 0, 0, 0, 1, 1))], "{agent}");
        all.add(&read[0].tokens);
    }
    assert_eq!(all.calls, 1000);
    // Each agent's first beat listed the workflows folder once.
    assert_eq!(LISTINGS.with(Cell::get) - listed, 1000);
    // A beat after reads nothing again, each ledger holding its own file's end, and lists nothing.
    let kept = fs::read_to_string(s.ledgers().join("a7.json")).unwrap();
    assert!(kept.contains("wf_big/agent-a7.jsonl"), "{kept}");
    let listed = LISTINGS.with(Cell::get);
    for n in 0..1000 {
        let agent = format!("a{n}");
        assert_eq!(
            beat(&s.ledgers(), &agent, &s.named(&agent), true),
            [],
            "{agent}"
        );
    }
    assert_eq!(LISTINGS.with(Cell::get), listed);
}

#[test]
fn a_sessions_transcripts_are_its_own_its_subagents_and_its_workflows_agents() {
    let s = Session::new("listed");
    append(&s.main(), "");
    for agent in ["b2", "a1"] {
        append(&s.named(agent), "");
        meta(&s.named(agent), "{}");
    }
    let w = s.workflow("wf_1", "w1");
    append(&w, "");
    append(&w.with_file_name("journal.jsonl"), "");
    append(&s.workflow("wf_0", "w0"), "");
    let keys: Vec<String> = of_session(&s.main())
        .into_iter()
        .map(|(key, path)| {
            assert!(path.is_file(), "{}", path.display());
            key
        })
        .collect();
    assert_eq!(keys, ["s-1", "a1", "b2", "w0", "w1"]);
    let lone = Folder::new("lone");
    append(&lone.path("s-9.jsonl"), "");
    assert_eq!(of_session(&lone.path("s-9.jsonl")).len(), 1);
    assert!(of_session(&lone.path("bad name.jsonl")).is_empty());
}

/// Each call a re-read found: its time, its input tokens and where it was counted.
fn reads(one: &Reread) -> Vec<(f64, u64, Was)> {
    (one.reads.iter())
        .map(|read| (read.call.at, read.call.spent.tokens.input, read.was.clone()))
        .collect()
}

/// The input tokens of the calls a re-read found that no beat counted.
fn fresh(one: &Reread) -> Vec<u64> {
    (one.reads.iter())
        .filter(|read| read.was == Was::Fresh)
        .map(|read| read.call.spent.tokens.input)
        .collect()
}

/// The ledger's modification time, seconds since the epoch.
fn written_at(ledger: &Path) -> f64 {
    fs::metadata(ledger)
        .unwrap()
        .modified()
        .unwrap()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_secs_f64()
}

#[test]
fn a_reread_reads_each_call_with_its_time_and_where_it_was_counted_and_keeps_where_it_put_it() {
    let s = Session::new("reread");
    let ledgers = s.ledgers();
    let transcript = s.main();
    let user = json!({"type": "user", "timestamp": "2026-12-01T00:00:00Z"}).to_string();
    append(
        &transcript,
        &format!(
            "{}\n{}\n{user}\n",
            at(&assistant("m1", 1, 0, 0, 0, 1), 100.0),
            at(&assistant("m2", 2, 0, 0, 0, 2), 200.0),
        ),
    );
    // A beat took m1 and m2 with no task held; one after it did not take m3.
    beat(&ledgers, "s-1", &transcript, true);
    append(
        &transcript,
        &format!("{}\n", at(&assistant("m3", 4, 0, 0, 0, 4), 300.0)),
    );
    beat(&ledgers, "s-1", &transcript, false);
    // Written after the last beat, the last with no time of its own.
    append(
        &transcript,
        &format!(
            "{}\n{}\n",
            at(&assistant("m4", 8, 0, 0, 0, 8), 400.0),
            assistant("m5", 16, 0, 0, 0, 16)
        ),
    );
    let one = Reread::open(&ledgers, "s-1", &transcript, true).unwrap();
    assert_eq!(
        reads(&one),
        [
            (100.0, 1, Was::On(nowhere())),
            (200.0, 2, Was::On(nowhere())),
            (300.0, 4, Was::Fresh),
            (400.0, 8, Was::Fresh),
            (400.0, 16, Was::Fresh)
        ]
    );
    // A second re-read meanwhile, or a beat, finds the key held.
    assert_eq!(
        Reread::open(&ledgers, "s-1", &transcript, false).unwrap_err(),
        Unread::Busy
    );
    assert!(Ledger::open(&ledgers, "s-1", &transcript).is_none());
    // Not taken: the ledger is as it was, and a re-read not asked for all of it reads all the
    // same, as calls wait not taken.
    one.close(None);
    let again = Reread::open(&ledgers, "s-1", &transcript, false).unwrap();
    assert_eq!(again.reads.len(), 5);
    assert_eq!(fresh(&again), [4, 8, 16]);
    let task = on("h", "a", "executor");
    let placed = [
        None,
        Some(on("h", "b", "executor")),
        Some(task.clone()),
        Some(task.clone()),
        Some(task.clone()),
    ];
    again.close(Some(&placed));
    // Taken: no beat or re-read after counts any of it again, each call kept where it was put.
    assert_eq!(beat(&ledgers, "s-1", &transcript, true), []);
    append(
        &transcript,
        &format!(
            "{}\n{}\n",
            at(&assistant("m5", 16, 0, 0, 0, 16), 500.0),
            at(&assistant("m6", 32, 0, 0, 0, 32), 600.0)
        ),
    );
    let last = Reread::open(&ledgers, "s-1", &transcript, true).unwrap();
    assert_eq!(
        reads(&last),
        [
            (100.0, 1, Was::On(nowhere())),
            (200.0, 2, Was::On(on("h", "b", "executor"))),
            (300.0, 4, Was::On(task.clone())),
            (400.0, 8, Was::On(task.clone())),
            (400.0, 16, Was::On(task.clone())),
            (600.0, 32, Was::Fresh)
        ],
        "m5 once"
    );
    // A re-read from where the ledger stopped reads only what is new.
    drop(last);
    let plain = Reread::open(&ledgers, "s-1", &transcript, false).unwrap();
    assert_eq!(reads(&plain), [(600.0, 32, Was::Fresh)]);
    plain.close(Some(&[Some(nowhere())]));
    let whole = Reread::open(&ledgers, "s-1", &transcript, true).unwrap();
    assert_eq!(whole.reads[5].was, Was::On(nowhere()));
    assert_eq!(whole.reads[4].was, Was::On(task));
}

#[test]
fn a_ledger_says_where_each_beat_counted_whatever_the_calls_times() {
    let s = Session::new("spans");
    let ledgers = s.ledgers();
    let transcript = s.main();
    let call = |id: &str, input: u64, time: f64| {
        append(
            &transcript,
            &format!("{}\n", at(&assistant(id, input, 0, 0, 0, 1), time)),
        );
    };
    // Made at 100 with no task held, the first beat after a claim, at 300, counts it on the task:
    // the ledger says so, the call's time notwithstanding.
    call("w1", 1, 100.0);
    let jump = on("h", "sim/jump", "executor");
    beat_on(&ledgers, "s-1", &transcript, Some(jump.clone()));
    call("w2", 2, 400.0);
    beat_on(&ledgers, "s-1", &transcript, Some(nowhere()));
    // A beat that read nothing keeps the last place running on.
    append(&transcript, &format!("{}\n", json!({"type": "user"})));
    beat_on(&ledgers, "s-1", &transcript, None);
    // Not taken, then taken by a later beat with what came after: both where that one counted.
    call("w3", 4, 500.0);
    beat_on(&ledgers, "s-1", &transcript, None);
    call("w4", 8, 600.0);
    beat_on(&ledgers, "s-1", &transcript, None);
    call("w5", 16, 700.0);
    let review = on("h", "sim/jump", "reviewer");
    beat_on(&ledgers, "s-1", &transcript, Some(review.clone()));
    // Another handle's.
    call("w6", 32, 800.0);
    let theirs = on("g", "", "worker");
    beat_on(&ledgers, "s-1", &transcript, Some(theirs.clone()));
    let one = Reread::open(&ledgers, "s-1", &transcript, true).unwrap();
    assert_eq!(
        reads(&one),
        [
            (100.0, 1, Was::On(jump)),
            (400.0, 2, Was::On(nowhere())),
            (500.0, 4, Was::On(review.clone())),
            (600.0, 8, Was::On(review.clone())),
            (700.0, 16, Was::On(review)),
            (800.0, 32, Was::On(theirs))
        ]
    );
}

#[test]
fn a_ledger_kept_before_ledgers_said_where_reads_its_calls_as_counted_before_its_last_write() {
    let s = Session::new("old");
    let ledgers = s.ledgers();
    let transcript = s.main();
    append(
        &transcript,
        &format!(
            "{}\n{}\n{}\n",
            at(&assistant("m1", 1, 0, 0, 0, 1), 100.0),
            at(&assistant("m2", 2, 0, 0, 0, 2), 200.0),
            at(&assistant("m3", 4, 0, 0, 0, 4), 300.0)
        ),
    );
    // As a beat before this change kept it: to the transcript's end, m3 not taken.
    let end = fs::metadata(&transcript).unwrap().len();
    fs::create_dir_all(&ledgers).unwrap();
    let ledger = ledgers.join("s-1.json");
    let old = json!({
        "transcript": transcript.to_string_lossy(), "offset": end, "seen": ["m1", "m2", "m3"],
        "pending": [opus(tokens(4, 0, 0, 0, 4, 1))], "inherited": null, "forked": null,
    });
    fs::write(&ledger, old.to_string()).unwrap();
    let then = written_at(&ledger);
    let one = Reread::open(&ledgers, "s-1", &transcript, false).unwrap();
    assert_eq!(
        reads(&one),
        [
            (100.0, 1, Was::Unrecorded(then)),
            (200.0, 2, Was::Unrecorded(then)),
            (300.0, 4, Was::Fresh)
        ],
        "read whole, as calls wait: the last it holds as not taken are fresh"
    );
    drop(one);
    // A beat that takes what waited says the first span's calls were counted by then.
    append(
        &transcript,
        &format!("{}\n", at(&assistant("m4", 8, 0, 0, 0, 8), 400.0)),
    );
    let before = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_secs_f64();
    assert_eq!(
        beat(&ledgers, "s-1", &transcript, true),
        [opus(tokens(12, 0, 0, 0, 12, 2))]
    );
    let after = Reread::open(&ledgers, "s-1", &transcript, true).unwrap();
    let found = reads(&after);
    let Was::Unrecorded(counted_by) = found[0].2 else {
        panic!("{found:?}");
    };
    assert!(counted_by >= before, "{counted_by} {before}");
    assert_eq!(found[2].2, Was::Unrecorded(counted_by));
    assert_eq!(found[3], (400.0, 8, Was::On(nowhere())));
    drop(after);
    // One whose calls all were taken, the beat after reads on and keeps that span as it was.
    let s = Session::new("old-taken");
    let (ledgers, transcript) = (s.ledgers(), s.main());
    append(
        &transcript,
        &format!("{}\n", at(&assistant("m1", 1, 0, 0, 0, 1), 100.0)),
    );
    fs::create_dir_all(&ledgers).unwrap();
    let ledger = ledgers.join("s-1.json");
    let end = fs::metadata(&transcript).unwrap().len();
    let old = json!({"transcript": transcript.to_string_lossy(), "offset": end, "seen": ["m1"]});
    fs::write(&ledger, old.to_string()).unwrap();
    let then = written_at(&ledger);
    append(
        &transcript,
        &format!("{}\n", at(&assistant("m2", 2, 0, 0, 0, 2), 200.0)),
    );
    assert_eq!(
        beat(&ledgers, "s-1", &transcript, true),
        [opus(tokens(2, 0, 0, 0, 2, 1))]
    );
    let one = Reread::open(&ledgers, "s-1", &transcript, true).unwrap();
    assert_eq!(
        reads(&one),
        [
            (100.0, 1, Was::Unrecorded(then)),
            (200.0, 2, Was::On(nowhere()))
        ]
    );
    // Placed by a re-read, it says where from then on; one left keeps what it said.
    one.close(Some(&[None, Some(on("h", "a", "executor"))]));
    let again = Reread::open(&ledgers, "s-1", &transcript, true).unwrap();
    assert_eq!(
        reads(&again),
        [
            (100.0, 1, Was::Unrecorded(then)),
            (200.0, 2, Was::On(on("h", "a", "executor")))
        ]
    );
}

#[test]
fn a_reread_hands_what_waited_from_another_transcript_at_its_ledgers_time() {
    let s = Session::new("waited");
    let ledgers = s.ledgers();
    let (old, new) = (s.folder.path("old.jsonl"), s.main());
    append(&old, &format!("{}\n", assistant("o1", 1, 0, 0, 0, 1)));
    beat(&ledgers, "s-1", &old, false);
    append(
        &new,
        &format!("{}\n", at(&assistant("n1", 2, 0, 0, 0, 2), 50.0)),
    );
    let then = written_at(&ledgers.join("s-1.json"));
    let one = Reread::open(&ledgers, "s-1", &new, false).unwrap();
    assert_eq!(reads(&one), [(50.0, 2, Was::Fresh), (then, 1, Was::Fresh)]);
    one.close(Some(&[Some(nowhere()), Some(nowhere())]));
    let kept = fs::read_to_string(ledgers.join("s-1.json")).unwrap();
    assert!(kept.contains("\"pending\":[]"), "{kept}");
}

#[test]
fn a_reread_reads_a_fork_from_its_own_calls_and_says_what_it_could_not_read() {
    let s = Session::new("fork");
    let ledgers = s.ledgers();
    let fork = s.named("f1");
    meta(
        &fork,
        r#"{"isFork": true, "toolUseId": "toolu_fork", "parentAgentId": "p1"}"#,
    );
    append(
        &fork,
        &format!(
            "{}\n{}{}\n",
            assistant("p1", 5, 0, 0, 0, 5),
            forked_from("p2"),
            at(&assistant("f1", 1, 0, 0, 0, 1), 10.0)
        ),
    );
    let one = Reread::open(&ledgers, "f1", &fork, true).unwrap();
    assert_eq!(fresh(&one), [1], "the parent's two calls passed over");
    one.close(Some(&[Some(nowhere())]));
    assert_eq!(
        Reread::open(&ledgers, "g1", &s.named("g1"), false).unwrap_err(),
        Unread::Transcript
    );
    fs::write(ledgers.join("b1.json"), "{").unwrap();
    append(&s.named("b1"), "");
    assert_eq!(
        Reread::open(&ledgers, "b1", &s.named("b1"), false).unwrap_err(),
        Unread::Ledger
    );
    assert_eq!(
        Reread::open(&ledgers, "../x", &s.named("b1"), false).unwrap_err(),
        Unread::Ledger
    );
    assert_eq!(kept_transcript(&ledgers, "f1"), Some(fork));
    assert_eq!(kept_transcript(&ledgers, "b1"), None);
    assert_eq!(kept_transcript(&ledgers, "zz"), None);
    assert_eq!(kept_transcript(&ledgers, "../f1"), None);
}

#[test]
fn a_new_ledger_prunes_the_folder_at_most_once_an_hour() {
    let folder = Folder::new("prune-due");
    let ledgers = folder.path("usage");
    fs::create_dir_all(&ledgers).unwrap();
    let gone = folder.path("gone.jsonl");
    let old = |key: &str| {
        let text = serde_json::to_string(&Kept {
            transcript: gone.to_string_lossy().into_owned(),
            ..Kept::default()
        })
        .unwrap();
        let file = ledgers.join(format!("{key}.json"));
        fs::write(&file, text).unwrap();
        let week_ago = SystemTime::now() - PRUNE_AFTER - Duration::from_secs(60);
        File::options()
            .write(true)
            .open(&file)
            .unwrap()
            .set_modified(week_ago)
            .unwrap();
    };
    old("first");
    beat(&ledgers, "k1", &gone, true);
    assert!(
        !ledgers.join("first.json").exists(),
        "the first new key prunes"
    );
    old("second");
    beat(&ledgers, "k2", &gone, true);
    assert!(
        ledgers.join("second.json").exists(),
        "the next within the hour does not"
    );
    let hour_ago = SystemTime::now() - PRUNE_EVERY - Duration::from_secs(60);
    File::options()
        .write(true)
        .open(ledgers.join(PRUNED))
        .unwrap()
        .set_modified(hour_ago)
        .unwrap();
    beat(&ledgers, "k3", &gone, true);
    assert!(
        !ledgers.join("second.json").exists(),
        "an hour on, one does"
    );
}

#[test]
fn what_a_reread_passed_over_a_second_finds_where_the_beat_left_it() {
    let s = Session::new("moved");
    let ledgers = s.ledgers();
    let transcript = s.main();
    for (id, input, time) in [("m1", 1, 100.0), ("m2", 2, 200.0)] {
        append(
            &transcript,
            &format!("{}\n", at(&assistant(id, input, 0, 0, 0, 1), time)),
        );
    }
    beat(&ledgers, "s-1", &transcript, true);
    // A first stretch moves m2 and passes m1 over.
    let first = Reread::open(&ledgers, "s-1", &transcript, true).unwrap();
    first.close(Some(&[None, Some(on("h", "a", "executor"))]));
    let second = Reread::open(&ledgers, "s-1", &transcript, true).unwrap();
    assert_eq!(
        reads(&second),
        [
            (100.0, 1, Was::On(nowhere())),
            (200.0, 2, Was::On(on("h", "a", "executor")))
        ]
    );
    // A second moves m1; a third finds both moved.
    second.close(Some(&[Some(on("h", "b", "executor")), None]));
    let third = Reread::open(&ledgers, "s-1", &transcript, true).unwrap();
    assert_eq!(
        reads(&third),
        [
            (100.0, 1, Was::On(on("h", "b", "executor"))),
            (200.0, 2, Was::On(on("h", "a", "executor")))
        ]
    );
    // Another transcript under the key starts again.
    let other = s.folder.path("other.jsonl");
    append(&other, &format!("{}\n", assistant("o1", 4, 0, 0, 0, 4)));
    third.close(None);
    beat(&ledgers, "s-1", &other, true);
    let fourth = Reread::open(&ledgers, "s-1", &other, true).unwrap();
    assert_eq!(fourth.reads.len(), 1);
    assert_eq!(fourth.reads[0].was, Was::On(nowhere()));
}

#[test]
fn a_transcript_written_again_shorter_is_reread_from_its_start_and_a_ledger_that_does_not_read_is_said()
 {
    let s = Session::new("shorter");
    let ledgers = s.ledgers();
    let transcript = s.main();
    append(
        &transcript,
        &format!(
            "{}\n{}\n",
            assistant("m1", 1, 0, 0, 0, 1),
            assistant("m2", 2, 0, 0, 0, 2)
        ),
    );
    beat(&ledgers, "s-1", &transcript, true);
    let by_hand = Reread::open(&ledgers, "s-1", &transcript, true).unwrap();
    by_hand.close(Some(&[None, None]));
    // Written again from nothing, shorter than where the ledger stopped.
    fs::write(&transcript, format!("{}\n", assistant("m3", 4, 0, 0, 0, 4))).unwrap();
    let again = Reread::open(&ledgers, "s-1", &transcript, true).unwrap();
    assert_eq!(reads(&again).len(), 1);
    assert_eq!(fresh(&again), [4]);
    drop(again);
    // A ledger that is no file is no ledger a re-read can trust.
    let named = ledgers.join("w9.json");
    fs::create_dir_all(&named).unwrap();
    assert!(matches!(
        Reread::open(&ledgers, "w9", &transcript, false),
        Err(Unread::Ledger)
    ));
}

#[test]
fn a_span_that_says_neither_where_nor_when_reads_as_counted_at_any_time() {
    let s = Session::new("any-time");
    let (ledgers, transcript) = (s.ledgers(), s.main());
    append(
        &transcript,
        &format!("{}\n", at(&assistant("m1", 1, 0, 0, 0, 1), 100.0)),
    );
    fs::create_dir_all(&ledgers).unwrap();
    let end = fs::metadata(&transcript).unwrap().len();
    let kept = json!({"transcript": transcript.to_string_lossy(), "offset": end, "seen": ["m1"],
                      "counted": [{"to": end}]});
    fs::write(ledgers.join("s-1.json"), kept.to_string()).unwrap();
    let one = Reread::open(&ledgers, "s-1", &transcript, true).unwrap();
    assert_eq!(reads(&one), [(100.0, 1, Was::Unrecorded(f64::MAX))]);
    // A span of another shape is no ledger.
    drop(one);
    let odd = json!({"transcript": transcript.to_string_lossy(), "offset": end,
                     "counted": [{"to": end, "odd": 1}]});
    fs::write(ledgers.join("s-1.json"), odd.to_string()).unwrap();
    assert_eq!(
        Reread::open(&ledgers, "s-1", &transcript, true).unwrap_err(),
        Unread::Ledger
    );
}

#[test]
fn an_old_ledger_that_read_nothing_says_nothing_and_a_fresh_call_left_unplaced_reads_as_counted() {
    let s = Session::new("old-empty");
    let (ledgers, transcript) = (s.ledgers(), s.main());
    append(
        &transcript,
        &format!("{}\n", at(&assistant("m1", 1, 0, 0, 0, 1), 100.0)),
    );
    fs::create_dir_all(&ledgers).unwrap();
    // As a beat before this change kept it when it read nothing: every call is fresh.
    let kept = json!({"transcript": transcript.to_string_lossy(), "offset": 0});
    fs::write(ledgers.join("s-1.json"), kept.to_string()).unwrap();
    let one = Reread::open(&ledgers, "s-1", &transcript, true).unwrap();
    assert_eq!(reads(&one), [(100.0, 1, Was::Fresh)]);
    // Placed nowhere, it is kept as counted before the close, never fresh again.
    let before = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_secs_f64();
    one.close(Some(&[None]));
    let again = Reread::open(&ledgers, "s-1", &transcript, true).unwrap();
    let Was::Unrecorded(counted) = again.reads[0].was else {
        panic!("{:?}", again.reads);
    };
    assert!(counted >= before, "{counted} {before}");
}
