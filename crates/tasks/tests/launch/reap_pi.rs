//! A sweep reads a Pi agent's terminal as it reads Claude Code's: idle twice with its work
//! finished, it is closed and its conversation kept for a restore by `--session`; what runs under
//! Pi that is Pi, or the Claude Code its bridge runs, is no work, and a tool it runs is.

use super::*;

/// A Pi agent's terminal of this board for `handle`, as hc shows one: Herdr names its agent `pi`
/// and its foreground is Node running Pi's script.
fn pi_terminal(w: &World, handle: &str, status: &str, procs: &[&str]) -> String {
    w.agent(Agent {
        status,
        procs,
        extra: json!({"agent": "pi", "argv": ["env", "TASKS_SESSION=x", "pi", "--approve",
            "--session-id", "0b5e", "/skill:work sim/jump x"]}),
        by: By::Label,
        ..Agent::named(handle)
    })
}

#[test]
fn a_finished_idle_pi_agent_is_closed_and_its_conversation_restored_by_its_session() {
    let w = World::new();
    w.pi_on();
    let s = w.try_launch(&w.pi("sim/jump")).unwrap().row;
    let store = w.store();
    store.claim("sim/jump", &s.handle).unwrap();
    store.move_to("sim/jump", "review", &s.handle).unwrap();
    let reviewer = w.f.session("reviewer");
    store.take_role("sim/jump", &reviewer, "reviewer").unwrap();
    store
        .verdict("sim/jump", &reviewer, "approve", "ok")
        .unwrap();
    // At work on its first message from the start, as Pi is: kept.
    w.sweep();
    w.sweep();
    assert!(w.has_terminal(&s.pane));
    w.edit_terminal(&s.pane, |t| {
        t.insert("status".into(), "idle".into());
    });
    w.sweep();
    let second = w.sweep();
    assert_eq!(terminals(&second), [s.pane.as_str()]);
    let [closed] = <[_; 1]>::try_from(store.sessions_of(&s.handle).unwrap()).unwrap();
    assert!(closed.closed.is_some());
    assert_eq!(
        closed.claude_session, s.claude_session,
        "its pi: conversation kept"
    );
    assert_eq!(closed.restore, restore("sim/jump", &s.handle));
    let [again] = <[_; 1]>::try_from(
        restore_session(store, &w.hc(), &w.machine(), "sim/jump", None, None).unwrap(),
    )
    .unwrap();
    let run = w.calls_of(&["run"]).pop().unwrap();
    let at = run
        .iter()
        .position(|a| a == "--session")
        .expect("reopened by its session");
    assert_eq!(run[at + 1], "00000001-0000-4000-8000-000000000000");
    assert_eq!(again.row.claude_session, s.claude_session);
}

#[test]
fn pi_and_the_claude_code_its_bridge_runs_are_no_work_and_a_tool_pi_runs_is() {
    let w = World::new();
    let handle = w.executor_on("done", "sim/jump");
    let terminal = pi_terminal(
        &w,
        &handle,
        "idle",
        &[
            "node /opt/homebrew/bin/pi --approve --session-id 0b5e",
            "/usr/local/bin/pi --session 0b5e",
            "claude --print --output-format stream-json",
            "node /x/mcp-server.js",
        ],
    );
    w.twice(How::default());
    assert!(!w.has_terminal(&terminal));
    // A worker with no task closes as one with its work finished does, but for what it runs.
    for command in [
        "cargo build",
        "node --test tests/x.test.mjs",
        "node -e pi",
        "just verify",
    ] {
        let handle = w.f.session("worker");
        let terminal = pi_terminal(&w, &handle, "idle", &["node /opt/homebrew/bin/pi", command]);
        w.twice(How::default());
        assert!(w.has_terminal(&terminal), "{command}");
    }
}

#[test]
fn a_working_pi_agent_is_kept() {
    let w = World::new();
    let handle = w.executor_on("done", "sim/jump");
    let terminal = pi_terminal(&w, &handle, "working", &[]);
    w.kept(&terminal, How::default());
}
