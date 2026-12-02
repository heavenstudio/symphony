use super::*;
use crate::usage::transcript::{Ledger, On};
use serde_json::json;
use std::fs;
use std::io::Write as _;
use std::path::PathBuf;

/// A folder of the test's own, removed when it ends.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let dir = std::env::temp_dir().join(format!("usage-pi-{}-{name}", std::process::id()));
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

fn append(path: &Path, lines: &[Value]) {
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    for line in lines {
        writeln!(file, "{line}").unwrap();
    }
}

/// A Pi session header, made at `at`, branched from `parent` when it names one.
fn header(at: &str, parent: Option<&str>) -> Value {
    let mut line = json!({"type": "session", "version": 3, "id": "0b5e-ss10n", "timestamp": at,
        "cwd": "/w/repo"});
    if let Some(parent) = parent {
        line["parentSession"] = json!(parent);
    }
    line
}

/// An assistant message as Pi writes one through pi-claude-bridge: its usage priced at 0 by Pi.
fn assistant(id: &str, at: &str, usage: Value) -> Value {
    json!({"type": "message", "id": id, "parentId": "p", "timestamp": at, "message": {
        "role": "assistant", "content": [{"type": "text", "text": "\"usage\" in the text"}],
        "api": "claude-bridge", "provider": "claude-bridge", "model": "claude-sonnet-5-5",
        "usage": usage, "stopReason": "toolUse", "timestamp": 1, "durationMs": 900}})
}

/// Pi's usage of the four kinds, its cost all 0 as Pi's catalogue gives a bridged model's.
fn usage(input: u64, write: u64, read: u64, output: u64) -> Value {
    json!({"input": input, "output": output, "cacheRead": read, "cacheWrite": write,
        "totalTokens": input + write + read + output, "reasoning": 0, "cost": {"input": 0,
        "output": 0, "cacheRead": 0, "cacheWrite": 0, "total": 0, "totalFromProvider": false}})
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

fn spent(model: &str, tokens: Tokens) -> Spent {
    Spent {
        model: model.into(),
        speed: SPEED.into(),
        tokens,
    }
}

fn sonnet(tokens: Tokens) -> Spent {
    spent("claude-sonnet-5-5", tokens)
}

/// One beat's read of `key`'s ledger, the board taking what it hands.
fn beat(ledgers: &Path, key: &str, transcript: &Path) -> Vec<Spent> {
    let ledger = Ledger::open(ledgers, key, transcript).expect("the ledger is free");
    let spent = ledger.spent().to_vec();
    ledger.close(Some(On::default()));
    spent
}

const AT: &str = "2026-12-01T20:28:00.000Z";

#[test]
fn a_pi_session_file_counts_each_model_call_once_and_reads_only_what_it_gained() {
    let folder = Folder::new("session");
    let (ledgers, file) = (folder.path("usage"), folder.path("2026_0b5e.jsonl"));
    let user = json!({"type": "message", "id": "u1", "parentId": null, "timestamp": AT,
        "message": {"role": "user", "content": "/skill:work trial/pi HANDLE"}});
    let tool = json!({"type": "message", "id": "t1", "parentId": "a1", "timestamp": AT,
        "message": {"role": "toolResult", "toolCallId": "c1", "content": [], "usage": {}}});
    append(
        &file,
        &[
            header(AT, None),
            json!({"type": "model_change", "id": "mc", "parentId": null, "timestamp": AT,
                "provider": "claude-bridge", "modelId": "claude-sonnet-5-5"}),
            user,
            assistant("a1", AT, usage(2, 7_922, 1_757, 86)),
            tool,
            assistant("a2", AT, usage(2, 597, 9_679, 129)),
        ],
    );
    assert_eq!(
        beat(&ledgers, "pi-1", &file),
        [sonnet(tokens(4, 8_519, 0, 11_436, 215, 2))]
    );
    assert_eq!(beat(&ledgers, "pi-1", &file), []);
    // A restored session appends to the same file: the next beat reads on from where it stopped,
    // a usage entry beside the conversation among it.
    let warm = json!({"type": "usage", "id": "w1", "parentId": "a2", "timestamp": AT,
        "kind": "cache_warm", "provider": "anthropic", "model": "claude-opus-5-5",
        "usage": usage(0, 0, 9_000, 1)});
    append(&file, &[assistant("a3", AT, usage(1, 0, 10_000, 40)), warm]);
    assert_eq!(
        beat(&ledgers, "pi-1", &file),
        [
            spent("claude-opus-5-5", tokens(0, 0, 0, 9_000, 1, 1)),
            sonnet(tokens(1, 0, 0, 10_000, 40, 1)),
        ]
    );
}

#[test]
fn a_model_call_splits_its_cache_writes_by_what_the_provider_says_of_the_hour() {
    let call_of = |usage: Value| call(&assistant("a1", AT, usage), None).map(|(_, s)| s.tokens);
    let mut split = usage(1, 1_000, 0, 1);
    split["cacheWrite1h"] = json!(600);
    assert_eq!(call_of(split), Some(tokens(1, 400, 600, 0, 1, 1)));
    // An hour's part beyond the whole is the whole, never a five-minute part below nothing.
    let mut over = usage(1, 100, 0, 1);
    over["cacheWrite1h"] = json!(500);
    assert_eq!(call_of(over), Some(tokens(1, 0, 100, 0, 1, 1)));
    // A count Pi leaves out, or writes null, is none of that kind.
    assert_eq!(
        call_of(json!({"output": 7, "cacheWrite1h": null})),
        Some(tokens(0, 0, 0, 0, 7, 1))
    );
    // Reasoning is a part of the output, never added to it, and Pi's cost is never read.
    let mut thought = usage(0, 0, 0, 50);
    thought["reasoning"] = json!(30);
    thought["cost"]["total"] = json!(9.5);
    assert_eq!(call_of(thought), Some(tokens(0, 0, 0, 0, 50, 1)));
}

#[test]
fn only_an_assistant_message_or_a_usage_entry_with_its_kinds_whole_is_a_call() {
    let id_of = |line: &Value| call(line, None).map(|(id, _)| id);
    assert_eq!(
        id_of(&assistant("a1", AT, usage(1, 0, 0, 1))),
        Some("a1".into())
    );
    let mut no_model = assistant("a2", AT, usage(1, 0, 0, 1));
    no_model["message"]["model"] = Value::Null;
    assert_eq!(
        call(&no_model, None).map(|(_, s)| s.model),
        Some(String::new())
    );
    let user = json!({"type": "message", "id": "u1", "timestamp": AT,
        "message": {"role": "user", "content": "hi", "usage": usage(1, 0, 0, 1)}});
    let compaction = json!({"type": "compaction", "id": "c1", "timestamp": AT, "summary": "s",
        "firstKeptEntryId": "a1", "tokensBefore": 9, "usage": usage(5, 0, 0, 5)});
    let unnamed = assistant("", AT, usage(1, 0, 0, 1));
    let mut no_id = assistant("x", AT, usage(1, 0, 0, 1));
    no_id.as_object_mut().unwrap().remove("id");
    let mut no_usage = assistant("a3", AT, Value::Null);
    let failed = assistant("a4", AT, usage(0, 0, 0, 0));
    let mut fraction = assistant("a5", AT, usage(1, 0, 0, 1));
    fraction["message"]["usage"]["input"] = json!(1.5);
    let mut named_by_number = assistant("a6", AT, usage(1, 0, 0, 1));
    named_by_number["message"]["model"] = json!(5);
    no_usage["message"]["usage"] = json!("none");
    for line in [
        user,
        compaction,
        unnamed,
        no_id,
        no_usage,
        failed,
        fraction,
        named_by_number,
        json!({"type": "session", "id": "s"}),
        json!({"id": "a7", "message": {"role": "assistant", "usage": usage(1, 0, 0, 1)}}),
    ] {
        assert_eq!(id_of(&line), None, "{line}");
    }
}

#[test]
fn a_branched_session_passes_over_the_entries_it_took_from_its_parent() {
    let folder = Folder::new("branched");
    let (ledgers, file) = (folder.path("usage"), folder.path("2026_b2.jsonl"));
    let made = "2026-12-01T21:00:00.000Z";
    append(
        &file,
        &[
            header(made, Some("/sessions/2026_0b5e.jsonl")),
            assistant("a1", "2026-12-01T20:28:00.000Z", usage(2, 7_922, 1_757, 86)),
            assistant("a2", "2026-12-01T20:59:59.999Z", usage(2, 597, 9_679, 129)),
        ],
    );
    assert_eq!(forked_at(&file).as_deref(), Some(made));
    assert_eq!(beat(&ledgers, "pi-b", &file), []);
    // What it does after it was made is its own; an entry that says no time is not.
    let mut timeless = assistant("a4", made, usage(9, 0, 0, 9));
    timeless.as_object_mut().unwrap().remove("timestamp");
    append(
        &file,
        &[assistant("a3", made, usage(1, 0, 100, 10)), timeless],
    );
    assert_eq!(
        beat(&ledgers, "pi-b", &file),
        [sonnet(tokens(1, 0, 0, 100, 10, 1))]
    );
}

#[test]
fn a_file_is_branched_only_by_a_session_header_naming_its_parent() {
    let folder = Folder::new("headers");
    let at = |lines: &[Value]| {
        let file = folder.path("f.jsonl");
        let _ = fs::remove_file(&file);
        append(&file, lines);
        forked_at(&file)
    };
    assert_eq!(at(&[header(AT, Some("/p.jsonl"))]).as_deref(), Some(AT));
    assert_eq!(at(&[header(AT, None)]), None);
    assert_eq!(at(&[header(AT, Some(""))]), None);
    let mut untimed = header(AT, Some("/p.jsonl"));
    untimed.as_object_mut().unwrap().remove("timestamp");
    assert_eq!(at(&[untimed]), None);
    let mut other = header(AT, Some("/p.jsonl"));
    other["type"] = json!("message");
    assert_eq!(at(&[other]), None);
    // A Claude Code transcript's first line, and a file there is none of.
    assert_eq!(
        at(&[json!({"type": "user", "parentSession": "x", "timestamp": AT})]),
        None
    );
    assert_eq!(forked_at(&folder.path("none.jsonl")), None);
    let empty = folder.path("empty.jsonl");
    fs::write(&empty, "").unwrap();
    assert_eq!(forked_at(&empty), None);
}
