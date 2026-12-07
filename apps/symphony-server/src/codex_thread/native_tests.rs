use super::*;
use crate::testing::Tree;
use std::io::Cursor;

fn from_frames(frames: &[Value]) -> Wire {
    let mut input = Vec::new();
    for frame in frames {
        serde_json::to_writer(&mut input, frame).unwrap();
        input.push(b'\n');
    }
    Wire {
        line: vec![],
        reader: BufReader::new(Box::new(Cursor::new(input))),
        writer: Box::new(tokio::io::sink()),
    }
}

fn opened() -> Value {
    json!({"thread":{"id":"task-thread","turns":[]},"approvalPolicy":approval_policy(),
        "approvalsReviewer":"user","sandbox":{"type":"readOnly","networkAccess":false}})
}

#[tokio::test]
async fn start_scopes_streams_and_replays_only_supported_items() {
    let root = Tree::new();
    let session = Session::open(&root.root, &root.root, "fixture").unwrap();
    let tool = json!({"id":"i2","type":"commandExecution","command":"pwd","status":"completed","aggregatedOutput":"private output"});
    let assistant = json!({"id":"i1","type":"agentMessage","text":"Ready."});
    let turn = json!({"id":"turn-1","status":"completed","items":[assistant,tool,{"id":"u","type":"userMessage"}]});
    let mut wire = from_frames(&[
        json!({"id":1,"result":{}}),
        json!({"id":2,"result":opened()}),
        json!({"method":"item/agentMessage/delta","params":{"threadId":"task-thread","turnId":"turn-1","itemId":"i1","delta":"Re"}}),
        json!({"id":3,"result":{"turn":{"id":"turn-1"}}}),
        json!({"method":"item/agentMessage/delta","params":{"threadId":"other","turnId":"turn-1","itemId":"secret","delta":"another thread"}}),
        json!({"method":"item/agentMessage/delta","params":{"threadId":"task-thread","turnId":"stale","itemId":"secret","delta":"another turn"}}),
        json!({"method":"turn/completed","params":{"threadId":"task-thread","turn":turn}}),
    ]);
    let (writer, mut output) = tokio::io::duplex(8192);
    wire.writer = Box::new(writer);
    drive(
        &mut wire,
        &root.root,
        "task/fixture",
        &session,
        "r1",
        "hello",
    )
    .await
    .unwrap();
    drop(wire);
    let mut written = String::new();
    output.read_to_string(&mut written).await.unwrap();
    let commands = written
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(
        commands
            .iter()
            .map(|m| m["method"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["initialize", "initialized", "thread/start", "turn/start"]
    );
    assert_eq!(commands[3]["params"]["clientUserMessageId"], "r1");
    assert_eq!(
        commands[3]["params"]["input"],
        json!([{"type":"text","text":"Symphony task: task/fixture"},{"type":"text","text":"hello"}])
    );
    replay(&session, &json!({"turns":[turn]})).await.unwrap();
    assert_eq!(session.native_id().await.as_deref(), Some("task-thread"));
    assert_eq!(
        session.snapshot()["events"],
        json!([{"kind":"assistant","text":"Ready."},{"kind":"tool","text":"Command · completed"}])
    );
}

#[tokio::test]
async fn requires_the_same_thread_and_confirmed_settings_before_sending() {
    let root = Tree::new();
    let session = Session::open(&root.root, &root.root, "fixture").unwrap();
    session.bind("owned-thread").await.unwrap();
    let mut other = opened();
    for (key, value) in [
        (
            "sandbox",
            json!({"type":"workspaceWrite","networkAccess":false}),
        ),
        ("sandbox", json!({"type":"readOnly","networkAccess":true})),
        ("approvalPolicy", json!("on-request")),
        ("approvalsReviewer", json!("auto_review")),
    ] {
        let mut changed = opened();
        changed[key] = value;
        assert!(check_settings(&changed).is_err());
    }
    let mut wire = from_frames(&[json!({"id":1,"result":{}}), json!({"id":2,"result":other})]);
    assert!(
        drive(
            &mut wire,
            &root.root,
            "task/fixture",
            &session,
            "r",
            "hello"
        )
        .await
        .unwrap_err()
        .contains("another thread")
    );
    other["thread"] =
        json!({"id":"owned-thread","turns":[{"id":"old","items":[],"status":"inProgress"}]});
    let mut wire = from_frames(&[json!({"id":1,"result":{}}), json!({"id":2,"result":other})]);
    assert!(
        drive(
            &mut wire,
            &root.root,
            "task/fixture",
            &session,
            "r",
            "hello"
        )
        .await
        .unwrap_err()
        .contains("active turn")
    );
}

#[tokio::test]
async fn approval_applies_to_one_bound_command_and_unknown_requests_fail_closed() {
    let root = Tree::new();
    let session = Session::open(&root.root, &root.root, "fixture").unwrap();
    session.start("r1", "answer").await.unwrap();
    let mut params = json!({"threadId":"t","turnId":"n","itemId":"shell","approvalId":"once","command":"pwd","cwd":"/fixture/one"});
    let mut frames =
        vec![json!({"method":"item/commandExecution/requestApproval","id":"ours","params":params})];
    let duplicate = frames[0].clone();
    params["threadId"] = json!("other");
    frames.push(
        json!({"method":"item/commandExecution/requestApproval","id":"foreign","params":params}),
    );
    params["threadId"] = json!("t");
    params["networkApprovalContext"] = json!({"host":"example.com"});
    frames.push(
        json!({"method":"item/commandExecution/requestApproval","id":"network","params":params}),
    );
    frames.push(json!({"method":"other/request","id":"other","params":params}));
    frames.push(json!({"method":"turn/completed","params":{"threadId":"t","turn":{"id":"n","status":"interrupted"}}}));
    // The peer withholds turn completion until it has seen the actual user decision.
    let (app, peer) = tokio::io::duplex(8192);
    let (read, write) = tokio::io::split(app);
    let mut wire = Wire {
        line: vec![],
        reader: BufReader::new(Box::new(read)),
        writer: Box::new(write),
    };
    let native = async {
        let (reader, mut writer) = tokio::io::split(peer);
        let mut reader = BufReader::new(reader);
        let mut replies = vec![];
        for (index, frame) in frames.iter().enumerate() {
            let line = format!("{frame}\n");
            writer.write_all(line.as_bytes()).await.unwrap();
            if index == 0 {
                // Both a queued duplicate and a duplicate after the accept are silent.
                writer.write_all(line.as_bytes()).await.unwrap();
            }
            if index < frames.len() - 1 {
                let mut reply = String::new();
                reader.read_line(&mut reply).await.unwrap();
                replies.push(serde_json::from_str::<Value>(&reply).unwrap());
                if index == 0 {
                    writer
                        .write_all(format!("{duplicate}\n").as_bytes())
                        .await
                        .unwrap();
                }
            }
        }
        replies
    };
    let decide = async {
        loop {
            let state = session.snapshot();
            if let Some(id) = state["pending"]["id"].as_str() {
                assert_eq!(
                    state["pending"]["text"],
                    "Working directory: /fixture/one\npwd"
                );
                session.decide(id, true).await.unwrap();
                break;
            }
            session.watch(state["revision"].as_u64().unwrap()).await;
        }
    };
    let (result, replies, ()) =
        tokio::time::timeout(test_time::backstop(Duration::from_secs(30)), async {
            tokio::join!(
                observe(&mut wire, &session, "t", "n", vec![]),
                native,
                decide
            )
        })
        .await
        .unwrap();
    assert!(result.unwrap_err().contains("interrupted"));
    assert_eq!(
        replies[0],
        json!({"id":"ours","result":{"decision":"accept"}})
    );
    assert_eq!(
        replies[1],
        json!({"id":"foreign","result":{"decision":"decline"}})
    );
    assert_eq!(
        replies[2],
        json!({"id":"network","result":{"decision":"decline"}})
    );
    assert_eq!(replies[3]["error"]["code"], -32601);
}

#[tokio::test]
async fn an_approval_cannot_change_working_directory() {
    let root = Tree::new();
    let session = Session::open(&root.root, &root.root, "fixture").unwrap();
    session.start("r1", "answer").await.unwrap();
    let original = json!({"method":"item/commandExecution/requestApproval","id":3,
        "params":{"threadId":"t","turnId":"n","itemId":"shell","command":"cat note","cwd":"/fixture/one"}});
    let mut changed = original.clone();
    changed["params"]["cwd"] = json!("/fixture/two");
    let mut wire = from_frames(&[]);
    let error = observe(&mut wire, &session, "t", "n", vec![original, changed])
        .await
        .unwrap_err();
    assert!(error.contains("changed the action"));
    assert_eq!(
        session.snapshot()["pending"]["text"],
        "Working directory: /fixture/one\ncat note"
    );
}

#[tokio::test]
async fn bad_wire_and_provider_errors_stay_local() {
    for (method, msg) in [
        ("thread/read", "saved task thread"),
        ("turn/start", "sign-in"),
        ("initialize", "installed Codex"),
    ] {
        let mut wire = from_frames(&[json!({"id":9,"error":{"message":"server private text"}})]);
        let error = wire
            .request(9, method, Value::Null, None)
            .await
            .unwrap_err();
        assert!(error.contains(msg));
        assert!(!error.contains("private"));
    }
    assert_eq!(from_frames(&[]).next().await.unwrap_err(), DISCONNECTED);
    let mut wire = from_frames(&[json!({"id":3,"result":{}})]);
    assert_eq!(
        wire.request(2, "thread/start", Value::Null, None)
            .await
            .unwrap_err(),
        INVALID
    );
    for field in ["additionalPermissions", "sandboxPermissions"] {
        let mut permission = json!({"command":"pwd","itemId":"i","cwd":"/fixture"});
        permission[field] = json!({"network":true});
        assert!(approvable(&permission).is_none());
    }
    for cwd in [Value::Null, json!("relative"), json!("/fixture\nother")] {
        assert!(approvable(&json!({"command":"pwd","itemId":"i","cwd":cwd})).is_none());
    }
    assert!(identifier(&json!("../other")).is_err());
    assert!(
        approvable(&json!({"kind":"writeStdin","command":"x","itemId":"s","cwd":"/fixture"}))
            .is_none()
    );
}

#[tokio::test]
async fn a_withdrawn_request_or_disconnected_child_releases_its_approval() {
    let root = Tree::new();
    let session = Session::open(&root.root, &root.root, "fixture").unwrap();
    session.start("r1", "hi").await.unwrap();
    for withdraw in [false, true] {
        let mut frames = vec![
            json!({"method":"item/commandExecution/requestApproval","id":3,
            "params":{"threadId":"t","turnId":"turn","itemId":if withdraw {"second"} else {"first"},"command":"pwd","cwd":"/fixture"}}),
        ];
        if withdraw {
            frames.push(
                json!({"method":"serverRequest/resolved","params":{"threadId":"t","requestId":3}}),
            );
            frames.push(json!({"method":"turn/completed","params":{"threadId":"t","turn":{"id":"turn","status":"completed"}}}));
        }
        let mut wire = from_frames(&frames);
        let result = observe(&mut wire, &session, "t", "turn", vec![]).await;
        assert_eq!(result.is_ok(), withdraw);
        assert!(session.snapshot()["pending"].is_null());
    }
}

#[tokio::test(start_paused = true)]
async fn an_unanswered_control_request_times_out_without_resending() {
    let (reader, _peer) = tokio::io::duplex(1024);
    let mut wire = from_frames(&[]);
    wire.reader = BufReader::new(Box::new(reader));
    let error = wire
        .request(3, "turn/start", Value::Null, None)
        .await
        .unwrap_err();
    assert!(error.contains("timed out"));
}

#[tokio::test]
async fn a_provider_and_its_helpers_use_only_absolute_host_search_directories() {
    use std::os::unix::fs::PermissionsExt as _;
    const CHILD: &str = "SYMPHONY_TEST_CODEX_PATH_CHILD";
    const ROOT: &str = "SYMPHONY_TEST_CODEX_PATH_ROOT";
    if std::env::var_os(CHILD).is_none() {
        let tree = Tree::new();
        for (name, script) in [
            ("codex", "#!/bin/sh\necho checkout-provider\n"),
            ("relative-bin/codex", "#!/bin/sh\necho relative-provider\n"),
            (
                "host-bin/codex",
                "#!/bin/sh\nprintf 'host %s\\n' \"$PATH\"\n",
            ),
        ] {
            let path = tree.write(name, script);
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
        let host = tree.path("host-bin");
        let path = std::env::join_paths([
            Path::new("."),
            Path::new("relative-bin"),
            Path::new(""),
            host.as_path(),
        ])
        .unwrap();
        crate::testing::child_with(
            CHILD,
            "codex_thread::native::tests::a_provider_and_its_helpers_use_only_absolute_host_search_directories",
            &[
                (ROOT, tree.root.to_str().unwrap()),
                ("PATH", path.to_str().unwrap()),
            ],
        );
        return;
    }
    let root = std::path::PathBuf::from(std::env::var_os(ROOT).unwrap());
    // Only this single-test child changes its cwd; both relative entries now contain a real executable.
    std::env::set_current_dir(&root).unwrap();
    let (exit, mut wire) = Wire::launch(&root).unwrap();
    let mut line = String::new();
    wire.reader.read_line(&mut line).await.unwrap();
    close(exit, wire).await.unwrap();
    assert_eq!(line, format!("host {}\n", root.join("host-bin").display()));
}

/// This child publishes its own PID and then stops. Closing its input cannot make it exit.
/// SIGKILL can always end it, including when its owner is cancelled during the grace period.
async fn stopped_provider() -> (Exit, Wire, i32) {
    let mut command = symphony_board::sys::command("/bin/sh");
    command.args(["-c", r#"echo "$$"; kill -STOP "$$""#]);
    let (exit, mut wire) = Wire::spawn(command).unwrap();
    let pid: i32 = serde_json::from_value(wire.next().await.unwrap()).unwrap();
    assert!(pid > 0);
    (exit, wire, pid)
}

fn assert_reaped(pid: i32) {
    test_time::until_true(
        format!("Codex fixture PID {pid} reaped"),
        test_time::backstop(Duration::from_secs(30)),
        || {
            // SAFETY: signal zero probes the fixture's PID without sending a signal. A zombie
            // still exists; ESRCH means the OS has also removed its process-table entry.
            (unsafe { libc::kill(pid, 0) } == -1)
                && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
        },
    )
    .unwrap_or_else(|stall| panic!("{stall}"));
}

#[tokio::test]
async fn closing_a_stopped_provider_expires_then_kills_and_reaps_it() {
    let (exit, wire, pid) = stopped_provider().await;
    tokio::time::pause();
    // Compare the two deadlines on the same paused timer wheel. Reading elapsed wall-clock
    // units instead can include the wheel's millisecond rounding at wakeup.
    let closing = close(exit, wire);
    tokio::pin!(closing);
    tokio::select! {
        biased;
        deadline = tokio::time::timeout(Duration::from_secs(5), std::future::pending::<()>()) => {
            assert!(deadline.is_err());
        },
        result = &mut closing => panic!("closed before the five-second deadline: {result:?}"),
    };
    assert_eq!(
        futures_util::FutureExt::now_or_never(closing),
        Some(Ok(())),
        "closure is due on the five-second deadline"
    );
    assert_reaped(pid);
}

#[tokio::test]
async fn cancelling_during_grace_kills_and_reaps_the_provider() {
    let (exit, wire, pid) = stopped_provider().await;
    tokio::select! {
        biased;
        result = close(exit, wire) => panic!("stopped provider exited during grace: {result:?}"),
        () = std::future::ready(()) => (),
    };
    assert_reaped(pid);
}
