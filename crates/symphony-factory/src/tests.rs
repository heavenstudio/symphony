#![forbid(unsafe_code)]
use crate::Factory;
use serde_json::{Value, json};

pub(super) struct Database(pub(super) std::path::PathBuf);

impl Database {
    pub(super) fn new() -> Self {
        let nonce: String = rusqlite::Connection::open_in_memory()
            .unwrap()
            .query_row("SELECT lower(hex(randomblob(16)))", [], |r| r.get(0))
            .unwrap();
        let dir = std::env::temp_dir().join(format!("symphony-factory-{nonce}"));
        std::fs::create_dir(&dir).unwrap();
        Self(dir.join("factory.sqlite"))
    }
}

impl Drop for Database {
    fn drop(&mut self) {
        for suffix in ["", "-wal", "-shm"] {
            let path = self.0.with_file_name(format!("factory.sqlite{suffix}"));
            match std::fs::remove_file(path) {
                Ok(()) => (),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                Err(e) => panic!("fixture cleanup: {e}"),
            }
        }
        std::fs::remove_dir(self.0.parent().unwrap()).unwrap();
    }
}

fn call(factory: &mut Factory, value: &Value) -> Value {
    serde_json::from_str(
        &factory
            .execute(&value.to_string())
            .expect("valid test fixture"),
    )
    .expect("valid test fixture")
}

fn setup() -> (Factory, String, Value) {
    let mut factory = Factory::open(":memory:").expect("valid test fixture");
    let authority = call(&mut factory, &json!({"version":1,"op":"list"}))["factory"]
        .as_str()
        .expect("valid test fixture")
        .to_owned();
    let task = call(&mut factory,&json!({"version":1,"op":"create","factory":authority,"request_id":"create-1","title":"Note","body":"  élève ships  "}))["result"]["task"].clone();
    (factory, authority, task)
}

#[test]
fn durable_tasks_messages_and_approved_worker_results_reopen() {
    let fixture = Database::new();
    let path = &fixture.0;
    let mut factory = Factory::open(&path).expect("valid test fixture");
    let authority = call(&mut factory, &json!({"version":1,"op":"list"}))["factory"].clone();
    let created = call(
        &mut factory,
        &json!({"version":1,"factory":authority,"op":"create","request_id":"durable-create","title":"Release","body":"ship it"}),
    );
    let id = created["result"]["task"]["id"].clone();
    call(
        &mut factory,
        &json!({"version":1,"factory":authority,"op":"message","request_id":"message","task":id,"expected_revision":1,"text":"Please polish"}),
    );
    let preview = call(
        &mut factory,
        &json!({"version":1,"factory":authority,"op":"preview","task":id}),
    );
    assert_eq!(preview["result"]["after"], "Ship it.");
    let apply = json!({"version":1,"factory":authority,"op":"apply","request_id":"approval","task":id,"expected_revision":2,"after":"Ship it."});
    let receipt = call(&mut factory, &apply);
    assert_eq!(receipt["result"]["task"]["revision"], 3);
    drop(factory);
    let mut reopened = Factory::open(&path).expect("valid test fixture");
    assert_eq!(call(&mut reopened, &apply), receipt);
    let thread = call(
        &mut reopened,
        &json!({"version":1,"factory":authority,"op":"thread","task":id}),
    );
    assert_eq!(thread["result"]["task"]["body"], "Ship it.");
    assert_eq!(
        thread["result"]["messages"]
            .as_array()
            .expect("valid test fixture")
            .len(),
        3
    );
    drop(reopened);
}

#[test]
fn wrong_authority_stale_revision_and_modified_approval_write_nothing() {
    let (mut f, a, t) = setup();
    let before = call(
        &mut f,
        &json!({"version":1,"factory":a,"op":"thread","task":t["id"]}),
    );
    for c in [
        &json!({"version":1,"factory":"another-factory","op":"message","request_id":"x","task":t["id"],"expected_revision":1,"text":"no"}),
        &json!({"version":1,"factory":a,"op":"apply","request_id":"x","task":t["id"],"expected_revision":2,"after":"Élève ships."}),
        &json!({"version":1,"factory":a,"op":"apply","request_id":"x","task":t["id"],"expected_revision":1,"after":"unapproved content"}),
    ] {
        assert!(f.execute(&c.to_string()).is_err());
    }
    assert_eq!(
        call(
            &mut f,
            &json!({"version":1,"factory":a,"op":"thread","task":t["id"]})
        ),
        before
    );
    let result = call(
        &mut f,
        &json!({"version":1,"factory":a,"op":"apply","request_id":"x","task":t["id"],"expected_revision":1,"after":"Élève ships."}),
    );
    assert_eq!(result["result"]["task"]["body"], "Élève ships.");
    assert!(f.execute(&json!({"version":1,"factory":a,"op":"apply","request_id":"x","task":t["id"],"expected_revision":1,"after":"other"}).to_string()).unwrap_err().contains("already used"));
}

#[test]
fn validates_inputs_and_separates_factory_and_task_identity() {
    let (mut f, a, t) = setup();
    for c in [
        &json!({}),
        &json!({"version":2,"op":"list"}),
        &json!({"version":1,"factory":a,"op":"unknown"}),
        &json!({"version":1,"factory":a,"op":"create","request_id":"bad","title":" ","body":"x"}),
        &json!({"version":1,"factory":a,"op":"create","request_id":"bad","title":"bad\u{0000}","body":"x"}),
        &json!({"version":1,"factory":a,"op":"message","request_id":"bad","task":t["id"],"text":"x","expected_revision":0}),
        &json!({"version":1,"factory":a,"op":"thread","task":"missing"}),
        &json!({"version":1,"factory":a,"op":"create","request_id":"bad","title":"x".repeat(241),"body":"x"}),
    ] {
        assert!(f.execute(&c.to_string()).is_err(), "{c}");
    }
    assert!(f.execute("not JSON").is_err());
    assert!(f.execute(&"x".repeat(65_537)).is_err());
    let (_, other, _) = setup();
    assert_ne!(a, other);
    let next = call(
        &mut f,
        &json!({"version":1,"factory":a,"op":"create","request_id":"create-2","title":"Second","body":"Done!"}),
    );
    assert_ne!(next["result"]["task"]["id"], t["id"]);
    let id = next["result"]["task"]["id"].clone();
    assert!(f.execute(&json!({"version":1,"factory":a,"op":"apply","request_id":"noop","task":id,"expected_revision":1,"after":"Done!"}).to_string()).unwrap_err().contains("already meets"));
}

#[test]
fn rejects_future_schema_and_failed_open() {
    assert!(Factory::open("/no/such/symphony/factory.sqlite").is_err());
    let fixture = Database::new();
    let path = &fixture.0;
    let db = rusqlite::Connection::open(&path).expect("valid test fixture");
    db.execute_batch("PRAGMA user_version=2")
        .expect("valid test fixture");
    drop(db);
    assert!(
        Factory::open(&path)
            .err()
            .expect("valid test fixture")
            .contains("Unsupported factory schema 2")
    );
}

#[test]
fn reordered_json_replays_the_same_receipt() {
    let (mut factory, authority, task) = setup();
    let command = format!(
        r#"{{"version":1,"op":"message","factory":"{authority}","task":{},"expected_revision":1,"text":"hello","request_id":"reordered"}}"#,
        task["id"]
    );
    let reordered = format!(
        r#"{{"request_id":"reordered","text":"hello","expected_revision":1,"task":{},"factory":"{authority}","op":"message","version":1}}"#,
        task["id"]
    );
    assert_eq!(
        factory.execute(&command).unwrap(),
        factory.execute(&reordered).unwrap()
    );
}

#[test]
fn an_event_failure_rolls_back_document_and_receipt() {
    let (mut factory, authority, task) = setup();
    factory.db.execute_batch("CREATE TRIGGER refuse_event BEFORE INSERT ON messages BEGIN SELECT RAISE(ABORT, 'fixture refusal'); END;").unwrap();
    let command = json!({"version":1,"op":"apply","factory":authority,"task":task["id"],"expected_revision":1,"after":"Élève ships.","request_id":"rollback"});
    assert!(
        factory
            .execute(&command.to_string())
            .unwrap_err()
            .contains("fixture refusal")
    );
    let stored = call(
        &mut factory,
        &json!({"version":1,"op":"thread","factory":authority,"task":task["id"]}),
    );
    assert_eq!(stored["result"]["task"], task);
    factory
        .db
        .execute_batch("DROP TRIGGER refuse_event")
        .unwrap();
    assert_eq!(
        call(&mut factory, &command)["result"]["task"]["revision"],
        2
    );
}

#[test]
fn worker_handles_unicode_and_existing_punctuation() {
    for (input, expected) in [
        ("hello?", "Hello?"),
        ("hello!", "Hello!"),
        ("hello.", "Hello."),
        (" ßeta ", "SSeta."),
        ("🦊 draft", "🦊 draft."),
        ("A", "A."),
    ] {
        assert_eq!(crate::edit(input), expected);
    }
}

#[test]
fn revisions_are_bounded_and_failures_leave_no_message_or_receipt() {
    let (mut f, a, t) = setup();
    for revision in [
        json!(-1),
        json!(0),
        json!(1.5),
        json!("1"),
        json!(null),
        json!(crate::MAX_REVISION + 1),
        json!(u64::MAX),
    ] {
        let command = json!({"version":1,"op":"message","factory":a,"task":t["id"],"expected_revision":revision,"text":"hello","request_id":"bounded"});
        assert!(
            f.execute(&command.to_string())
                .unwrap_err()
                .contains("exact positive JSON integer")
        );
    }
    f.db.execute("UPDATE tasks SET revision=?1", [crate::MAX_REVISION - 1])
        .unwrap();
    let command = json!({"version":1,"op":"message","factory":a,"task":t["id"],"expected_revision":crate::MAX_REVISION - 1,"text":"last","request_id":"last"});
    let receipt = call(&mut f, &command);
    assert_eq!(receipt["result"]["task"]["revision"], crate::MAX_REVISION);
    assert_eq!(call(&mut f, &command), receipt);
    for op in ["message", "apply"] {
        let command = json!({"version":1,"op":op,"factory":a,"task":t["id"],"expected_revision":crate::MAX_REVISION,"text":"overflow","after":"Élève ships.","request_id":"overflow"});
        assert_eq!(
            f.execute(&command.to_string()).unwrap_err(),
            "Task revision limit reached"
        );
    }
    assert_eq!(
        f.db.query_row("SELECT count(*) FROM messages", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        2
    );
    assert_eq!(
        f.db.query_row("SELECT count(*) FROM receipts", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        2
    );
}

#[test]
fn competing_connections_share_authority_and_replay_one_write() {
    let fixture = Database::new();
    let mut f = Factory::open(&fixture.0).unwrap();
    let a = call(&mut f, &json!({"version":1,"op":"list"}))["factory"].clone();
    let created = call(
        &mut f,
        &json!({"version":1,"op":"create","factory":a,"request_id":"create","title":"Task","body":"draft"}),
    );
    let id = created["result"]["task"]["id"].clone();
    let mut other = Factory::open(&fixture.0).unwrap();
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
    let command = json!({"version":1,"op":"message","factory":a,"task":id,"request_id":"race","expected_revision":1,"text":"once"});
    let b = barrier.clone();
    let c = command.clone();
    let thread = std::thread::spawn(move || {
        b.wait();
        other.execute(&c.to_string())
    });
    barrier.wait();
    let first = f.execute(&command.to_string());
    let second = thread.join().unwrap();
    // A busy result is retryable; a committed command is always replayable.
    for result in [&first, &second] {
        if let Err(error) = result {
            assert!(
                error.contains("locked") || error.contains("busy"),
                "{error}"
            );
        }
    }
    assert!(first.is_ok() || second.is_ok());
    let replay = call(&mut f, &command);
    for result in [first, second].into_iter().flatten() {
        assert_eq!(serde_json::from_str::<Value>(&result).unwrap(), replay);
    }
    assert_eq!(replay["result"]["task"]["revision"], 2);
    let mut stale = command.clone();
    stale["request_id"] = json!("different-write");
    assert_eq!(
        f.execute(&stale.to_string()).unwrap_err(),
        "Stale task revision"
    );
    let thread = call(
        &mut f,
        &json!({"version":1,"op":"thread","factory":a,"task":id}),
    );
    assert_eq!(thread["result"]["messages"].as_array().unwrap().len(), 2);
    let other_fixture = Database::new();
    let mut foreign = Factory::open(&other_fixture.0).unwrap();
    assert_eq!(
        foreign.execute(&command.to_string()).unwrap_err(),
        "Wrong factory authority"
    );
}

#[test]
fn sqlite_lock_and_receipt_failure_are_atomic_and_retryable() {
    let fixture = Database::new();
    let mut f = Factory::open(&fixture.0).unwrap();
    let a = call(&mut f, &json!({"version":1,"op":"list"}))["factory"].clone();
    let command = json!({"version":1,"op":"create","factory":a,"request_id":"retry","title":"Task","body":"draft"});
    let lock = rusqlite::Connection::open(&fixture.0).unwrap();
    lock.execute_batch("BEGIN IMMEDIATE").unwrap();
    f.db.busy_timeout(std::time::Duration::ZERO).unwrap();
    assert!(
        f.execute(&command.to_string())
            .unwrap_err()
            .contains("locked")
    );
    lock.execute_batch("ROLLBACK").unwrap();
    f.db.execute_batch("CREATE TRIGGER refuse_receipt BEFORE INSERT ON receipts BEGIN SELECT RAISE(ABORT, 'receipt refusal'); END;").unwrap();
    assert!(
        f.execute(&command.to_string())
            .unwrap_err()
            .contains("receipt refusal")
    );
    assert_eq!(
        call(&mut f, &json!({"version":1,"op":"list"}))["tasks"],
        json!([])
    );
    assert_eq!(
        f.db.query_row("SELECT count(*) FROM messages", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        0
    );
    f.db.execute_batch("DROP TRIGGER refuse_receipt").unwrap();
    assert_eq!(call(&mut f, &command)["result"]["task"]["revision"], 1);
}
