//! Persistence, scoped approvals and transport authorization with synthetic conversations.
use super::*;
use crate::testing::{Tree, at_the_machine, open_gate};
use axum::body::Body;
use axum::extract::ConnectInfo;
use serde_json::{Value, json};
use std::net::SocketAddr;

#[tokio::test]
async fn delivery_is_ordered_durable_and_idempotent() {
    let (machine, project) = (Tree::new(), Tree::new());
    let open = || Session::open(&machine.root, &project.root, "task");
    let thread = open().unwrap();
    assert!(open().is_err(), "another server cannot drive the same task");
    let (first, second) = tokio::join!(
        thread.start("once", "Inspect example"),
        thread.start("once", "Inspect example")
    );
    assert_ne!(first.unwrap(), second.unwrap());
    assert!(thread.start("once", "Replacement").await.is_err());
    assert!(thread.start("next", "Overlapping").await.is_err());
    thread.bind("native-only").await.unwrap();
    thread.bind("native-only").await.unwrap();
    assert!(thread.bind("other").await.is_err());
    thread.item("turn:item", "tool", "Reading").await.unwrap();
    thread.item("turn:item", "tool", "Read").await.unwrap();
    let revision = thread.snapshot()["revision"].as_u64().unwrap();
    thread.item("turn:item", "tool", "Read").await.unwrap();
    assert_eq!(thread.snapshot()["revision"], revision);
    thread
        .item("turn:reply", "assistant", "Example found")
        .await
        .unwrap();
    thread.end("Turn complete", false).await.unwrap();
    let saved = thread.snapshot();
    assert_eq!(
        saved["events"],
        json!([
            {"kind":"user","text":"Inspect example"}, {"kind":"tool","text":"Read"},
            {"kind":"assistant","text":"Example found"}, {"kind":"status","text":"Turn complete"}
        ])
    );
    assert!(!saved.to_string().contains("native-only"));
    drop(thread);
    let restored = open().unwrap();
    assert_eq!(restored.snapshot(), saved);
    assert!(!restored.start("once", "Inspect example").await.unwrap());
    let other_task = Session::open(&machine.root, &project.root, "other").unwrap();
    assert!(other_task.native_id().await.is_none());
    let another = Tree::new();
    let other_project = Session::open(&machine.root, &another.root, "task").unwrap();
    assert_eq!(other_project.snapshot()["events"], json!([]));
}

async fn pending(thread: &Session) -> String {
    let wait = async {
        loop {
            let snapshot = thread.snapshot();
            if let Some(id) = snapshot["pending"]["id"].as_str() {
                return id.to_owned();
            }
            thread.watch(snapshot["revision"].as_u64().unwrap()).await;
        }
    };
    tokio::time::timeout(
        test_time::backstop(std::time::Duration::from_secs(30)),
        wait,
    )
    .await
    .unwrap()
}

#[tokio::test]
async fn approve_or_deny_only_the_current_request_and_expire_it_on_restart() {
    let (machine, project) = (Tree::new(), Tree::new());
    let open = || Session::open(&machine.root, &project.root, "task");
    let thread = open().unwrap();
    assert!(thread.approval("unbound", "Read").await.is_err());
    let mut last = String::new();
    for (nonce, allow) in [("one", true), ("two", false)] {
        thread.start(nonce, "Review example").await.unwrap();
        let (result, id) = tokio::join!(thread.approval("native-request", "Read example"), async {
            let id = pending(&thread).await;
            assert_ne!(id, last);
            assert!(thread.decide(&last, true).await.is_err());
            thread.decide(&id, allow).await.unwrap();
            assert!(thread.decide(&id, !allow).await.is_err());
            id
        });
        assert_eq!(result.unwrap(), allow);
        assert_eq!(
            thread
                .request_approval("native-request", "Read example")
                .await
                .unwrap(),
            None
        );
        last = id;
        thread.end("Turn complete", false).await.unwrap();
    }
    thread.start("three", "New turn").await.unwrap();
    let request = thread.approval("native-request", "Read another example");
    let expired = tokio::select! {
        result = request => panic!("approval resolved early: {result:?}"),
        id = pending(&thread) => id,
    };
    drop(thread);
    let recovered = open().unwrap();
    let snapshot = recovered.snapshot();
    assert_eq!(snapshot["busy"], false);
    assert!(snapshot["pending"].is_null());
    assert!(recovered.decide(&expired, true).await.is_err());
    assert!(!recovered.start("three", "New turn").await.unwrap());
    assert!(
        snapshot["events"].as_array().unwrap().last().unwrap()["text"]
            .as_str()
            .unwrap()
            .contains("stopped")
    );
}

#[tokio::test]
async fn identical_provider_ids_on_two_tasks_cannot_cross_approve() {
    let (machine, project) = (Tree::new(), Tree::new());
    let left = Session::open(&machine.root, &project.root, "a").unwrap();
    let right = Session::open(&machine.root, &project.root, "b").unwrap();
    for thread in [&left, &right] {
        thread.start("nonce", "Review").await.unwrap();
    }
    let first = left.request_approval("r", "Review").await.unwrap().unwrap();
    let second = right
        .request_approval("r", "Review")
        .await
        .unwrap()
        .unwrap();
    assert_ne!(first, second);
    assert!(left.decide(&second, true).await.is_err());
    assert!(right.decide(&first, true).await.is_err());
    left.expire_approval("other").await.unwrap();
    assert_eq!(left.snapshot()["pending"]["id"], first);
    left.expire_approval("r").await.unwrap();
    assert!(left.wait_approval(&first).await.is_err());
    assert!(left.request_approval("r", "Review").await.is_err());
    assert!(
        right
            .request_approval("r", "Different action")
            .await
            .is_err()
    );
    assert_eq!(right.snapshot()["pending"]["id"], second);
}

#[test]
fn malformed_turns_are_refused() {
    assert!(valid_send("abc-123_", "hello"));
    for nonce in ["", "a/b", "line\nbreak"] {
        assert!(!valid_send(nonce, "hello"));
    }
    for text in [" ".to_owned(), "a".repeat(16 * 1024 + 1)] {
        assert!(!valid_send("ok", &text));
    }
    for invalid in [
        json!({"action":"approve","request":"x","allow":"yes","slug":"a"}),
        json!({"action":"send","nonce":"ok","text":"hi","threadId":"elsewhere","slug":"a"}),
        json!({"action":"open","slug":"a","scope":"other"}),
        json!({"action":"watch","revision":-1,"slug":"a"}),
        json!({"action":"other","slug":"a"}),
        json!({"action":"open"}),
        json!([]),
    ] {
        assert!(Asked::parse(invalid.to_string().as_bytes()).is_none());
    }
    assert!(Asked::parse(b"{").is_none());
}

fn post(shared: &Shared, fields: Value, peer: &str) -> Request {
    let request = Request::post(ROUTE)
        .header(header::HOST, "127.0.0.1:8123")
        .header(header::ORIGIN, "http://127.0.0.1:8123")
        .body(Body::from(fields.to_string()))
        .unwrap();
    let mut request = at_the_machine(shared, request);
    request
        .extensions_mut()
        .insert(ConnectInfo(peer.parse::<SocketAddr>().unwrap()));
    request
}

#[tokio::test]
async fn local_task_gate_checks_each_action_before_opening_the_provider() {
    let project = Tree::checkout();
    let shared = Shared::new(1, 8123, &project.root, None, open_gate());
    for action in ["open", "watch", "send", "approve"] {
        let fields = json!({"slug":"sample/task","action":action});
        let elsewhere = answer(&shared, "", post(&shared, fields.clone(), "203.0.113.9:42")).await;
        assert_eq!(elsewhere.status(), StatusCode::FORBIDDEN);
        let another_tree = answer(
            &shared,
            "@other",
            post(&shared, fields.clone(), "127.0.0.1:42"),
        )
        .await;
        assert_eq!(another_tree.status(), StatusCode::FORBIDDEN);
        let mut unmarked = post(&shared, fields.clone(), "127.0.0.1:42");
        unmarked.extensions_mut().remove::<crate::front::Admitted>();
        assert_eq!(
            answer(&shared, "", unmarked).await.status(),
            StatusCode::FORBIDDEN
        );
        let mut named = post(&shared, fields.clone(), "127.0.0.1:42");
        let actor = crate::front::Admitted::actor(named.extensions()).unwrap();
        named
            .extensions_mut()
            .insert(crate::front::Admitted::Named {
                actor,
                origin: None,
            });
        assert_eq!(
            answer(&shared, "", named).await.status(),
            StatusCode::FORBIDDEN
        );
        let mut cross_origin = post(&shared, fields, "127.0.0.1:42");
        cross_origin
            .headers_mut()
            .insert(header::ORIGIN, "http://elsewhere.invalid".parse().unwrap());
        assert_eq!(
            crate::write::answer(&shared, cross_origin).await.status(),
            StatusCode::FORBIDDEN
        );
    }
    let request = post(
        &shared,
        json!({"slug":"sample/task","action":"open"}),
        "127.0.0.1:42",
    );
    assert_eq!(
        crate::write::answer(&shared, request).await.status(),
        StatusCode::SERVICE_UNAVAILABLE
    );
    assert!(shared.codex.0.lock().recover().is_empty());
}

/// Run the real write handler and native stdio adapter against a deterministic local executable.
/// A child test process has its own machine directory and PATH; the real Codex never sees a turn.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_task_route_sends_decides_and_redelivers_through_native_stdio() {
    use crate::testing::{
        board::{Fixture, Seed},
        store_on,
    };
    use std::os::unix::fs::PermissionsExt as _;
    const CHILD: &str = "SYMPHONY_TEST_TASK_THREAD";
    if std::env::var_os(CHILD).is_none() {
        let tree = Tree::new();
        let script = tree.write("bin/codex", r#"#!/bin/sh
set -eu
test -z "${CODEX_THREAD_ID-}${HC_SCOPE-}${SYMPHONY_TEST_BROKER_TOKEN-}${OPENAI_API_KEY-}"
read -r initialize
printf '%s\n' '{"id":1,"result":{}}'
read -r initialized
read -r start
if printf '%s\n' "$start" | jq -e '.method == "thread/read"' >/dev/null; then
    printf '%s\n' '{"id":2,"result":{"thread":{"id":"fixture","turns":[{"id":"recovered-turn","status":"completed","items":[{"id":"last","type":"agentMessage","text":"Recovered after restart"}]}]}}}'
    exit 0
fi
printf '%s\n' "$start" | jq -c '{id:2,result:{thread:{id:"fixture",turns:[]},approvalPolicy:.params.approvalPolicy,approvalsReviewer:"user",sandbox:{type:"readOnly",networkAccess:false}}}'
read -r turn
printf '%s\n' '{"id":17,"method":"item/commandExecution/requestApproval","params":{"threadId":"fixture","turnId":"turn","itemId":"tool","command":"pwd","cwd":"/fixture"}}'
printf '%s\n' '{"id":3,"result":{"turn":{"id":"turn"}}}'
read -r decision
printf '%s\n' "$decision" | jq -ce 'select(.id == 17 and .result.decision == "accept")' >/dev/null
printf '%s\n' '{"method":"turn/completed","params":{"threadId":"fixture","turn":{"id":"turn","status":"completed","items":[{"id":"reply","type":"agentMessage","text":"Fixture complete"}]}}}'
read -r eof || :
printf '%s\n' "flushed" > fixture-flushed
"#);
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o700)).unwrap();
        let mut path = vec![std::path::PathBuf::from("."), tree.path("bin")];
        path.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap()));
        let path = std::env::join_paths(path).unwrap();
        crate::testing::child_with(
            CHILD,
            "codex_thread::tests::the_task_route_sends_decides_and_redelivers_through_native_stdio",
            &[
                ("PATH", path.to_str().unwrap()),
                ("CODEX_THREAD_ID", "starter-thread"),
                ("HC_SCOPE", "starter-pane"),
                ("SYMPHONY_TEST_BROKER_TOKEN", "synthetic-connector-token"),
                ("OPENAI_API_KEY", "synthetic-provider-token"),
                (
                    symphony::machine::DIR_ENV,
                    tree.path("machine").to_str().unwrap(),
                ),
            ],
        );
        return;
    }
    let tree = Tree::checkout();
    let project_program = tree.write("codex", "#!/bin/sh\nexit 77\n");
    std::fs::set_permissions(&project_program, std::fs::Permissions::from_mode(0o700)).unwrap();
    let shared = Shared::new(1, 8123, &tree.root, None, open_gate());
    let board = Fixture::new(
        Seed::default()
            .task("demo/thread", "ready")
            .task("demo/other", "ready"),
    );
    let mut hub = crate::live::Hub::new(&tree.root, &tree.root);
    let database = board.other_database();
    hub.connect_reader = Box::new(move |_| Ok(store_on(&database)));
    assert!(shared.api.set(Arc::new(hub)).is_ok());
    let ask = async |slug: &str, mut fields: Value| {
        fields["slug"] = json!(slug);
        let response = crate::write::answer(&shared, post(&shared, fields, "127.0.0.1:42")).await;
        let status = response.status();
        let bytes = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
        (status, serde_json::from_slice::<Value>(&bytes).unwrap())
    };
    let task = "demo/thread";
    assert_eq!(
        ask("demo/missing", json!({"action":"open"})).await.0,
        StatusCode::NOT_FOUND
    );
    let (status, empty) = ask(task, json!({"action":"open"})).await;
    assert_eq!(status, StatusCode::OK, "{empty}");
    assert_eq!(empty["events"], json!([]));
    let send = json!({"action":"send","text":"Review a synthetic example","nonce":"only-once"});
    let (status, mut view) = ask(task, send.clone()).await;
    assert_eq!(status, StatusCode::OK, "{view}");
    let flow = async {
        while view["pending"].is_null() {
            assert_eq!(view["busy"], true, "{view}");
            let (status, next) =
                ask(task, json!({"action":"watch","revision":view["revision"]})).await;
            assert_eq!(status, StatusCode::OK, "{next}");
            view = next;
        }
        assert_eq!(view["pending"]["text"], "Working directory: /fixture\npwd");
        let decision = json!({"action":"approve","request":view["pending"]["id"],"allow":true});
        assert_eq!(
            ask("demo/other", decision.clone()).await.0,
            StatusCode::CONFLICT
        );
        assert_eq!(ask(task, decision.clone()).await.0, StatusCode::OK);
        assert_eq!(ask(task, decision).await.0, StatusCode::CONFLICT);
        while view["busy"] == true {
            let (status, next) =
                ask(task, json!({"action":"watch","revision":view["revision"]})).await;
            assert_eq!(status, StatusCode::OK, "{next}");
            view = next;
        }
    };
    tokio::time::timeout(
        test_time::backstop(std::time::Duration::from_secs(60)),
        flow,
    )
    .await
    .unwrap();
    assert!(
        view["events"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["text"] == "Fixture complete"),
        "{view}"
    );
    assert_eq!(tree.read("fixture-flushed"), "flushed\n");
    assert_eq!(ask(task, send).await.1, view);
    assert_eq!(
        ask("demo/other", json!({"action":"open"})).await.1["events"],
        json!([])
    );
    // A previous server saved an in-flight turn and approval, then stopped before receiving
    // the final native item. Reopening reconciles the real read path without starting a turn.
    let other = "demo/other";
    let task = board.store.get(other).unwrap();
    let binding = format!("{}:{}:{other}", task.id, task.created.to_bits());
    let interrupted = shared
        .codex
        .open(&symphony::machine::dir().unwrap(), &tree.root, &binding)
        .unwrap();
    interrupted.start("old", "Review prior work").await.unwrap();
    interrupted.bind("fixture").await.unwrap();
    let stale_request = interrupted
        .request_approval("stale", "Read")
        .await
        .unwrap()
        .unwrap();
    drop(interrupted);
    let (status, recovered) = ask(other, json!({"action":"open"})).await;
    assert_eq!(status, StatusCode::OK, "{recovered}");
    assert_eq!(recovered["busy"], false);
    assert!(recovered["pending"].is_null());
    assert!(
        recovered["events"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["text"] == "Recovered after restart"),
        "{recovered}"
    );
    assert_eq!(
        ask(
            other,
            json!({"action":"approve","request":stale_request,"allow":true})
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    assert_eq!(ask(other, json!({"action":"open"})).await.1, recovered);
    shared.stop();
}
