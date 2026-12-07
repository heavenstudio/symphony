//! A fake foreign delegate reported through the same commands a T3 orchestrator uses.

use crate::git;
use crate::recorder::git_says;
use crate::slots::in_project;
use symphony_board::cli::machine_work::recorded::{self, FOLDER_VAR};

#[test]
fn t3_delegate_registration_observation_and_attribution_survive_new_invocations() {
    let (c, root) = in_project("t3-delegate", "[project]\nname = \"p\"\n");
    let slug = "tools/delegate";
    let orch = c.register("orchestrator");
    let worker = c.register("worker");
    let stranger = c.register("worker");
    c.ok(&orch, &["create", slug, "delegated"]);
    c.ok(&worker, &["claim", slug]);
    let checkout = root.join("delegate-wt");
    let dir = checkout.to_str().unwrap();
    let branch = "t3/different-name";
    git(&root, &["worktree", "add", "-q", "-b", branch, dir]);
    let base = git_says(&checkout, &["rev-parse", "HEAD"]);
    let args = [
        "t3-register",
        slug,
        &worker,
        "executor",
        "delegate-1",
        "thread-1",
        dir,
        "gpt-6.2-sol",
    ];
    assert_eq!(c.run_as(&stranger, &args, "").code, 1);
    assert!(c.store().task_sessions(slug).unwrap().is_empty());
    assert_eq!(
        c.run_as(
            &orch,
            &[
                "t3-register",
                slug,
                &stranger,
                "executor",
                "delegate-2",
                "thread-2",
                dir,
                "gpt-6.2-sol"
            ],
            ""
        )
        .code,
        1
    );
    assert!(c.ok(&orch, &args).starts_with("registered"));
    git(&checkout, &["commit", "-q", "--allow-empty", "-m", "work"]);
    let tip = git_says(&checkout, &["rev-parse", "HEAD"]);
    assert_ne!(tip, base);
    assert!(c.ok(&orch, &args).starts_with("already registered"));
    assert!(
        c.ok("", &["t3-status", slug])
            .contains(&format!("delegate-1|thread-1|{base}"))
    );
    assert!(
        c.ok("", &["stamps", slug])
            .contains(&format!("TIP {branch} {tip}"))
    );
    assert!(
        c.ok("", &["runs", slug])
            .contains(&format!("TIP {branch} {tip}"))
    );

    let task = c.store().get(slug).unwrap();
    let board_tip = symphony_board::cli::probes::tips(Some(&root))(&task, None).unwrap();
    assert_eq!(board_tip.commit, tip);

    let mut env = c.env.clone();
    env.cwd.clone_from(&checkout);
    let work = crate::scratch("t3-delegate-runs");
    env.vars
        .insert(FOLDER_VAR.into(), work.to_str().unwrap().into());
    env.vars.insert(
        crate::recorder::SCALE_VAR.into(),
        crate::recorder::SCALE.into(),
    );
    let record = |label| {
        crate::run(
            &env,
            &["run", "--phase", "test", "--label", label, "--", "true"],
            "",
        )
    };
    let run = record("foreign-check");
    assert_eq!(run.code, 0, "{}", run.err);
    let records = recorded::runs(&work);
    assert_eq!(records.len(), 1, "{records:?}");
    assert_eq!(records[0].handle.as_deref(), Some(worker.as_str()));
    assert_eq!(records[0].task.as_deref(), Some(slug));
    assert_eq!(records[0].commit.as_deref(), Some(tip.as_str()));
    assert!(c.store().open_task_sessions().unwrap().is_empty());
    for command in ["close", "restore"] {
        let refusal = c.run_as(&orch, &[command, slug, &worker], "");
        assert_eq!(refusal.code, 1, "{}", refusal.err);
        assert!(
            refusal.err.contains("T3 owns this delegate"),
            "{}",
            refusal.err
        );
    }

    let different = [
        "t3-register",
        slug,
        &worker,
        "executor",
        "delegate-2",
        "thread-2",
        dir,
        "gpt-6.2-sol",
    ];
    assert_eq!(c.run_as(&orch, &different, "").code, 1);
    let observe = |thread, state| ["t3-observe", slug, worker.as_str(), thread, state];
    assert_eq!(
        c.run_as(&orch, &observe("old-thread", "completed"), "")
            .code,
        1
    );
    assert_eq!(
        c.run_as(&stranger, &observe("thread-1", "completed"), "")
            .code,
        1
    );
    c.ok(&orch, &observe("thread-1", "running"));
    assert!(
        c.ok("", &["t3-status", slug])
            .contains("T3 observation running")
    );
    let mut late = c.env.clone();
    let seen = c.store().session(&worker).unwrap().row.last_seen;
    late.vars.insert(
        "TASKS_NOW".into(),
        (seen + symphony_board::health::LIVE_SECONDS + 1.0).to_string(),
    );
    let status = crate::run(&late, &["t3-status", slug, &worker], "");
    assert_eq!(status.code, 0, "{}", status.err);
    assert!(
        status
            .out
            .contains("T3 observation running; board heartbeat Stale"),
        "{}",
        status.out
    );
    c.ok(&orch, &observe("thread-1", "completed"));
    assert_eq!(
        c.ok(&orch, &observe("thread-1", "completed")).trim(),
        "already recorded"
    );
    assert_eq!(c.run_as(&orch, &observe("thread-1", "running"), "").code, 1);
    assert!(
        c.ok("", &["t3-status", slug])
            .contains("T3 observation completed")
    );
    let task = c.store().get(slug).unwrap();
    assert_eq!(task.status, "in_progress");
    assert_eq!(task.holders("executor"), [worker.as_str()]);
    assert!(task.needs().is_none());
    let self_assessment = c.run_as(
        &worker,
        &[
            "needs",
            slug,
            "none",
            "--tip",
            &tip,
            "--why",
            "cannot assess own work",
        ],
        "",
    );
    assert_eq!(self_assessment.code, 1);
    assert!(
        self_assessment.err.contains("executed"),
        "{}",
        self_assessment.err
    );
    c.ok(
        &orch,
        &["say", slug, "Follow-up stays on the board", "--to", &worker],
    );
    assert!(
        c.ok(&worker, &["inbox"])
            .contains("Follow-up stays on the board")
    );

    let no_binding = |label| {
        let run = record(label);
        assert_eq!(run.code, 0, "{}", run.err);
        let records = recorded::runs(&work);
        let late_run = records.iter().find(|r| r.label == label).unwrap();
        assert_eq!(
            (late_run.handle.as_deref(), late_run.task.as_deref()),
            (None, None)
        );
    };
    no_binding("completed-but-still-holding-role");
    c.ok(&worker, &["release", slug]);
    c.ok(&orch, &["create", "tools/reassigned", "new task"]);
    c.ok(&worker, &["claim", "tools/reassigned"]);
    no_binding("old-checkout-after-reassignment");
}

#[test]
fn t3_cancelled_delegate_does_not_cancel_the_board_task_or_accept_another_end() {
    let (c, root) = in_project("t3-cancel", "[project]\nname = \"p\"\n");
    let slug = "tools/cancelled";
    let orch = c.register("orchestrator");
    let worker = c.register("worker");
    let reviewer = c.register("reviewer");
    c.ok(&orch, &["create", slug, "delegated"]);
    c.ok(&worker, &["claim", slug]);
    c.ok(&worker, &["move", slug, "review"]);
    c.ok(&reviewer, &["role", slug, "reviewer"]);
    let checkout = root.join("cancel-wt");
    let dir = checkout.to_str().unwrap();
    let register = |dir| {
        [
            "t3-register",
            slug,
            reviewer.as_str(),
            "reviewer",
            "delegate-2",
            "thread-2",
            dir,
            "gpt-6.2-sol",
        ]
    };
    assert_eq!(
        c.run_as(&orch, &register(root.to_str().unwrap()), "").code,
        1
    );
    git(&root, &["worktree", "add", "-q", "-b", "t3/cancel", dir]);
    c.ok(&orch, &register(dir));
    c.ok(
        &orch,
        &["t3-observe", slug, &reviewer, "thread-2", "cancelled"],
    );
    let refused = c.run_as(
        &orch,
        &["t3-observe", slug, &reviewer, "thread-2", "completed"],
        "",
    );
    assert_eq!(refused.code, 1, "{}", refused.err);
    assert!(
        c.ok("", &["t3-status", slug])
            .contains("T3 observation cancelled")
    );
    let task = c.store().get(slug).unwrap();
    assert_eq!(task.status, "review");
    assert!(task.branch.is_none());
    assert_eq!(task.holders("reviewer"), [reviewer.as_str()]);
}

#[test]
fn a_native_t3_thread_and_task_id_each_have_one_binding_per_board() {
    registration_race(false);
}

#[test]
fn only_one_nonterminal_t3_delegate_owns_a_checkout_and_receives_its_runs() {
    registration_race(true);
}

fn registration_race(shared_checkout: bool) {
    let fixture = if shared_checkout {
        "t3-checkout-race"
    } else {
        "t3-identity-race"
    };
    let (c, root) = in_project(fixture, "[project]\nname = \"p\"\n");
    let ids = [
        ("tools/first", "task:first"),
        ("tools/second", "task:second"),
    ];
    let actors = ids.map(|(slug, _)| {
        let orch = c.register("orchestrator");
        let worker = c.register("worker");
        c.ok(&orch, &["create", slug, slug]);
        c.ok(&worker, &["claim", slug]);
        (orch, worker)
    });
    let paths = [root.join("first-wt"), root.join("second-wt")];
    git(
        &root,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "t3/first",
            paths[0].to_str().unwrap(),
        ],
    );
    if !shared_checkout {
        git(
            &root,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                "t3/second",
                paths[1].to_str().unwrap(),
            ],
        );
    }
    let checkout = |i: usize| &paths[if shared_checkout { 0 } else { i }];
    let thread = |i: usize| {
        if shared_checkout {
            ["thread:first", "thread:second"][i]
        } else {
            "thread:shared"
        }
    };
    let gate = std::sync::Barrier::new(2);
    let attempt = |i: usize, task_id, thread_id| {
        let (orch, worker) = &actors[i];
        c.run_as(
            orch,
            &[
                "t3-register",
                ids[i].0,
                worker,
                "executor",
                task_id,
                thread_id,
                checkout(i).to_str().unwrap(),
                "gpt-6.2-sol",
            ],
            "",
        )
    };
    let thread = &thread;
    let answers = std::thread::scope(|scope| {
        let gate = &gate;
        let attempt = &attempt;
        let launch = |i: usize| {
            scope.spawn(move || {
                gate.wait();
                attempt(i, ids[i].1, thread(i))
            })
        };
        let first = launch(0);
        let second = launch(1);
        [first.join().unwrap(), second.join().unwrap()]
    });
    let winner = usize::from(answers[0].code != 0);
    let loser = 1 - winner;
    assert_eq!(answers[winner].code, 0, "{}", answers[winner].err);
    assert_eq!(answers[loser].code, 1, "{}", answers[loser].err);
    assert!(
        answers[loser].err.contains(if shared_checkout {
            "checkout already has a nonterminal T3 delegate"
        } else {
            "different binding"
        }),
        "{}",
        answers[loser].err
    );
    assert!(
        attempt(winner, ids[winner].1, thread(winner))
            .out
            .contains("already registered")
    );
    assert_eq!(attempt(loser, ids[winner].1, "thread:different").code, 1);
    assert!(c.store().task_sessions(ids[loser].0).unwrap().is_empty());
    if !shared_checkout {
        return;
    }

    let mut env = c.env.clone();
    env.cwd.clone_from(checkout(winner));
    let folder = crate::scratch("shared-t3-runs");
    env.vars
        .insert(FOLDER_VAR.into(), folder.to_str().unwrap().into());
    env.vars.insert(
        crate::recorder::SCALE_VAR.into(),
        crate::recorder::SCALE.into(),
    );
    let record = |label| {
        let run = crate::run(
            &env,
            &["run", "--phase", "test", "--label", label, "--", "true"],
            "",
        );
        assert_eq!(run.code, 0, "{}", run.err);
    };
    let (orch, worker) = &actors[winner];
    c.ok(
        orch,
        &[
            "t3-observe",
            ids[winner].0,
            worker,
            thread(winner),
            "running",
        ],
    );
    record("first-owner");
    // Neither losing the role nor switching branches releases the physical checkout.
    c.ok(worker, &["release", ids[winner].0]);
    git(checkout(winner), &["switch", "-q", "-c", "t3/renamed"]);
    assert!(
        attempt(loser, ids[loser].1, thread(loser))
            .err
            .contains("checkout already has a nonterminal T3 delegate")
    );
    git(checkout(winner), &["switch", "-q", "t3/first"]);
    c.ok(
        orch,
        &[
            "t3-observe",
            ids[winner].0,
            worker,
            thread(winner),
            "completed",
        ],
    );
    record("unowned");
    assert_eq!(attempt(loser, ids[winner].1, "thread:different").code, 1);
    assert_eq!(attempt(loser, ids[loser].1, thread(loser)).code, 0);
    assert!(
        attempt(winner, ids[winner].1, thread(winner))
            .out
            .contains("already registered")
    );
    record("next-owner");
    let runs = recorded::runs(&folder);
    for (label, owner) in [
        ("first-owner", Some(winner)),
        ("unowned", None),
        ("next-owner", Some(loser)),
    ] {
        let run = runs.iter().find(|run| run.label == label).unwrap();
        assert_eq!(
            run.handle.as_deref(),
            owner.map(|i| actors[i].1.as_str()),
            "{label}"
        );
        assert_eq!(run.task.as_deref(), owner.map(|i| ids[i].0), "{label}");
    }
}

#[test]
fn review_pins_evidence_to_the_acknowledged_delivery_not_the_t3_ref() {
    use symphony_board::land::delivery::{Binding, Journal, Stage};

    let (c, root) = in_project("t3-review-tip", "[project]\nname = \"p\"\n");
    let slug = "tools/review-tip";
    let orch = c.register("orchestrator");
    let worker = c.register("worker");
    c.ok(&orch, &["create", slug, slug]);
    c.ok(&worker, &["claim", slug]);
    let path = root.join("review-wt");
    let dir = path.to_str().unwrap();
    git(
        &root,
        &["worktree", "add", "-q", "-b", "t3/review-tip", dir],
    );
    c.ok(
        &orch,
        &[
            "t3-register",
            slug,
            &worker,
            "executor",
            "task:review",
            "thread:review",
            dir,
            "gpt-6.2-sol",
        ],
    );
    git(&path, &["commit", "-q", "--allow-empty", "-m", "published"]);
    let published = git_says(&path, &["rev-parse", "HEAD"]);
    git(&root, &["branch", slug, &published]);
    c.ok(&worker, &["move", slug, "review"]);
    git(
        &path,
        &["commit", "-q", "--allow-empty", "-m", "ahead of delivery"],
    );
    let ahead = git_says(&path, &["rev-parse", "HEAD"]);
    for command in ["stamps", "runs"] {
        assert!(
            c.ok("", &[command, slug])
                .contains(&format!("TIP {slug} {published}"))
        );
    }

    let folder = symphony_board::sweep::trigger::folder(&root.join(".git"))
        .join(symphony_board::land::FOLDER);
    std::fs::create_dir_all(&folder).unwrap();
    let mut journal = Journal {
        slug: slug.into(),
        operation: "test".into(),
        stage: Stage::Eligible,
        head: published.clone(),
        base_observed: String::new(),
        revision: String::new(),
        title: String::new(),
        body: String::new(),
        by: orch,
        closes: vec![],
        stood: String::new(),
        binding: Some(Binding {
            repository: 1,
            name: "test/project".into(),
            pull: 1,
            url: "https://example.test/pull/1".into(),
        }),
        squash: None,
        held: None,
        import: None,
        green: None,
        armed: false,
    };
    let store = c.store();
    let ack = |journal: &Journal| {
        let visit = store
            .thread(slug)
            .unwrap()
            .into_iter()
            .rev()
            .find(|m| m.kind == "system" && m.text.ends_with(" → review"))
            .unwrap()
            .id;
        let mut value = serde_json::to_value(journal).unwrap();
        value["review_publication"] = serde_json::json!({"visit": visit, "head": journal.head});
        std::fs::write(
            Journal::path(&folder, slug),
            serde_json::to_vec(&value).unwrap(),
        )
        .unwrap();
        visit
    };
    let sees = |expected: &str| {
        for command in ["stamps", "runs"] {
            assert!(
                c.ok("", &[command, slug])
                    .contains(&format!("TIP {slug} {expected}"))
            );
        }
        let task = store.get(slug).unwrap();
        assert_eq!(
            symphony_board::cli::probes::tips_on(Some(&root), &store)(&task, None)
                .unwrap()
                .commit,
            expected
        );
    };

    // A legacy journal with no visit cannot claim it. Publication then pins this visit even
    // after both local refs move.
    journal.write(&folder).unwrap();
    git(&root, &["branch", "-f", slug, &ahead]);
    sees(&ahead);
    let first_visit = ack(&journal);
    sees(&published);

    // The next publication is prepared and the host drops its answer. Neither the new
    // candidate in the journal nor a retry may become the acknowledged head until acceptance.
    let mut pending = journal.clone();
    pending.head.clone_from(&ahead);
    pending.stage = Stage::Prepared;
    pending.revision = "replacement".into();
    pending.write(&folder).unwrap();
    sees(&published);
    pending.write(&folder).unwrap();
    sees(&published);
    pending.stage = Stage::Eligible;
    assert_eq!(ack(&pending), first_visit);
    sees(&ahead);

    let reviewer = c.register("reviewer");
    c.ok(&reviewer, &["role", slug, "reviewer"]);
    c.ok(&reviewer, &["verdict", slug, "changes", "try again"]);
    // Keep the first visit's disarmed journal, as left_review does.
    pending.write(&folder).unwrap();
    git(&root, &["branch", "-f", slug, &published]);
    c.ok(&worker, &["move", slug, "review"]);
    sees(&published);

    journal.stage = Stage::Eligible;
    assert_ne!(ack(&journal), first_visit);
    git(&root, &["branch", "-f", slug, &ahead]);
    sees(&published);
}

#[test]
fn t3_addressed_inbox_and_overdue_advice_follow_observation_and_heartbeat() {
    use crate::Case;
    use symphony_board::cli::pull::digest_with_tips;

    let (c, root) = in_project("t3-inbox", "[project]\nname = \"p\"\n");
    let slug = "tools/inbox";
    let orch = c.register("orchestrator");
    let worker = c.register("worker");
    c.ok(&orch, &["create", slug, "addressed work"]);
    c.ok(&worker, &["claim", slug]);
    let checkout = root.join("inbox-wt");
    let dir = checkout.to_str().unwrap();
    git(&root, &["worktree", "add", "-q", "-b", "t3/inbox", dir]);
    c.ok(
        &orch,
        &[
            "t3-register",
            slug,
            &worker,
            "executor",
            "delegate",
            "thread",
            dir,
            "gpt-6.2-sol",
        ],
    );
    c.ok(&orch, &["t3-observe", slug, &worker, "thread", "running"]);

    let clock = c.store().now();
    let at = |offset: f64| {
        let mut env = c.env.clone();
        env.vars
            .insert("TASKS_NOW".into(), (clock + offset).to_string());
        Case { env }
    };
    let post = |c: &Case, body| c.ok(&orch, &["say", slug, body, "--to", &worker]);
    let warnings = |c: &Case| {
        c.store()
            .thread(slug)
            .unwrap()
            .into_iter()
            .filter(|msg| msg.text.contains("reaches no live executor"))
            .map(|msg| msg.text)
            .collect::<Vec<_>>()
    };
    let advice = |c: &Case| {
        let store = c.store();
        digest_with_tips(&store, &[], None, None, store.now(), &[])
            .unwrap()
            .lines()
            .join("\n")
    };
    let check = |text: &str, state: &str, heartbeat: &str| {
        assert!(
            text.contains(&format!(
                "T3 observation {state}, board heartbeat {heartbeat}"
            )),
            "{text}"
        );
        assert!(
            text.contains(&format!("just tasks t3-status {slug} {worker}")),
            "{text}"
        );
        assert!(
            text.contains(&format!("just tasks inbox --as {worker}")),
            "{text}"
        );
        assert!(text.contains("arrange a new delegate in T3"), "{text}");
        assert!(
            !text.contains("just tasks restore") && !text.contains("just tasks launch"),
            "{text}"
        );
    };

    post(&c, "first addressed post");
    assert!(warnings(&c).is_empty());
    assert!(c.ok(&worker, &["inbox"]).contains("first addressed post"));

    let old = at(1801.0);
    old.store().touch(&worker).unwrap();
    assert!(!advice(&old).contains("  unanswered "));
    let stale = at(1901.0);
    post(&stale, "stale heartbeat post");
    check(&warnings(&stale)[0], "running", "stale");
    assert!(!advice(&stale).contains("  unanswered "));
    let lost = at(2402.0);
    let lines = advice(&lost);
    assert!(lines.contains("  unanswered "), "{lines}");
    check(&lines, "running", "lost");

    lost.store().touch(&worker).unwrap();
    lost.ok(&orch, &["t3-observe", slug, &worker, "thread", "completed"]);
    post(&lost, "completed delegate post");
    check(&warnings(&lost)[1], "completed", "live");
    let lines = advice(&lost);
    assert!(lines.contains("  unanswered "), "{lines}");
    check(&lines, "completed", "live");

    // Following a handoff must not revive a native launch suggestion, even if a terminal
    // successor's board heartbeat has not expired yet.
    lost.store().leave(&worker).unwrap();
    let next = lost.register("worker");
    lost.ok(&next, &["claim", slug]);
    let next_dir = root.join("next-wt");
    let next_dir = next_dir.to_str().unwrap();
    git(&root, &["worktree", "add", "-q", "-b", "t3/next", next_dir]);
    lost.ok(
        &orch,
        &[
            "t3-register",
            slug,
            &next,
            "executor",
            "next-delegate",
            "next-thread",
            next_dir,
            "gpt-6.2-sol",
        ],
    );
    lost.ok(
        &orch,
        &["t3-observe", slug, &next, "next-thread", "waiting"],
    );
    let lines = advice(&lost);
    assert!(lines.contains(&format!("--to {next}")), "{lines}");
    lost.ok(&orch, &["t3-observe", slug, &next, "next-thread", "failed"]);
    let lines = advice(&lost);
    assert!(
        lines.contains("T3 observation failed, board heartbeat live"),
        "{lines}"
    );
    assert!(
        lines.contains(&format!("just tasks t3-status {slug} {next}")),
        "{lines}"
    );
    assert!(
        !lines.contains("just tasks restore") && !lines.contains("just tasks launch"),
        "{lines}"
    );
}

#[test]
fn t3_codex_usage_books_only_new_complete_calls_to_each_bound_role_and_round() {
    use serde_json::{Value, json};
    use std::io::Write;

    let (c, root) = in_project("t3-codex-usage", "[project]\nname = \"p\"\n");
    let slug = "tools/codex-meter";
    let orch = c.register("orchestrator");
    let worker = c.register("worker");
    let reviewer = c.register("reviewer");
    c.ok(&orch, &["create", slug, "codex usage"]);
    c.ok(&worker, &["claim", slug]);
    let event = |total: u64| {
        json!({"type":"event_msg","payload":{"type":"token_count","info":{
            "total_token_usage":{"total_tokens":total},
            "last_token_usage":{"input_tokens":10,"cached_input_tokens":7,
                "output_tokens":2,"reasoning_output_tokens":1,"total_tokens":12}
        }}})
    };
    let prepare = |actor: &str, role: &str, t3: &str, codex: &str| {
        let checkout = root.join(t3);
        let dir = checkout.to_str().unwrap();
        git(&root, &["worktree", "add", "-q", "-b", t3, dir]);
        c.ok(
            &orch,
            &["t3-register", slug, actor, role, t3, t3, dir, "gpt-6.2-sol"],
        );
        let home = checkout.join("codex-home");
        let day = home.join("sessions/2026/12/07");
        std::fs::create_dir_all(&day).unwrap();
        let rollout = day.join(format!("rollout-fixture-{codex}.jsonl"));
        let mut file = std::fs::File::create(&rollout).unwrap();
        writeln!(
            file,
            "{}",
            json!({"type":"session_meta","payload":{
                "id":codex,"cwd":dir,"model_provider":"openai"
            }})
        )
        .unwrap();
        writeln!(
            file,
            "{}",
            json!({"type":"turn_context","payload":{"model":"gpt-observed"}})
        )
        .unwrap();
        let mut env = c.env.clone();
        env.cwd = checkout;
        env.vars
            .insert("CODEX_HOME".into(), home.to_str().unwrap().into());
        env.vars.insert("T3CODE_THREAD_ID".into(), t3.into());
        env.vars.insert("CODEX_THREAD_ID".into(), codex.into());
        (env, rollout, file)
    };
    let read = |env: &symphony_board::cli::Env, path: &std::path::Path, actor: &str| {
        crate::run(
            env,
            &["t3-usage", slug, path.to_str().unwrap(), "--as", actor],
            "",
        )
    };
    let (env, path, mut file) = prepare(&worker, "executor", "t3-worker", "codex-worker");
    assert!(read(&env, &path, &worker).out.contains("unavailable"));
    assert!(c.store().spent_on(&[slug]).unwrap().is_empty());
    assert!(c.store().unread_on(&[slug]).unwrap());

    writeln!(file, "{}", event(12)).unwrap();
    writeln!(file, "{}", event(12)).unwrap();
    write!(file, "{}", event(24)).unwrap(); // no complete second call yet
    let mut wrong = env.clone();
    wrong
        .vars
        .insert("CODEX_THREAD_ID".into(), "other-codex".into());
    assert!(read(&wrong, &path, &worker).out.contains("unavailable"));
    wrong
        .vars
        .insert("CODEX_THREAD_ID".into(), "codex-worker".into());
    wrong
        .vars
        .insert("T3CODE_THREAD_ID".into(), "other-t3".into());
    assert_eq!(read(&wrong, &path, &worker).code, 1);
    let first = read(&env, &path, &worker);
    assert_eq!(first.code, 0, "{}", first.err);
    assert!(first.out.contains("1 new"));
    assert!(read(&env, &path, &worker).out.contains("0 new"));
    writeln!(file).unwrap();
    writeln!(file, "{}", event(48)).unwrap(); // a gap is not a call
    writeln!(file, "{}", event(60)).unwrap();
    assert!(read(&env, &path, &worker).out.contains("2 new"));

    writeln!(file, "{}", event(72)).unwrap();
    let moved = crate::run(&env, &["move", slug, "review", "--as", &worker], "");
    assert_eq!(moved.code, 0, "{}", moved.err);
    assert_eq!(read(&env, &path, &worker).code, 1);
    c.ok(&reviewer, &["role", slug, "reviewer"]);
    let (env, path, mut file) = prepare(&reviewer, "reviewer", "t3-reviewer", "codex-reviewer");
    writeln!(file, "{}", event(12)).unwrap();
    let review = read(&env, &path, &reviewer);
    assert_eq!(review.code, 0, "{}", review.err);
    assert!(review.out.contains("1 new"));
    let rows = c.store().spent_on(&[slug]).unwrap();
    assert_eq!(rows.len(), 2);
    for (role, handle, round, calls) in [
        ("executor", worker.as_str(), 1, 4),
        ("reviewer", reviewer.as_str(), 2, 1),
    ] {
        let row = rows.iter().find(|r| r.role == role).unwrap();
        assert_eq!(
            (row.slug.as_str(), row.handle.as_str(), row.round),
            (slug, handle, round)
        );
        assert_eq!(
            (row.calls, row.input, row.cache_read, row.output),
            (calls, 3 * calls, 7 * calls, 2 * calls)
        );
        assert_eq!(
            (row.model.as_str(), row.speed.as_str()),
            ("gpt-observed", "unknown")
        );
    }
    let (rows, tally) = c
        .store()
        .tally_on(&[slug], symphony_board::usage::Prices::embedded())
        .unwrap();
    let report: Value = tally.json(&rows, symphony_board::usage::Prices::embedded());
    assert_eq!(report["floor"], true);
    assert_eq!(report["cost"]["unpriced"][0]["tokens"]["calls"], 5);
    c.ok(
        &orch,
        &["t3-observe", slug, &reviewer, "t3-reviewer", "completed"],
    );
    writeln!(file, "{}", event(24)).unwrap();
    assert_eq!(read(&env, &path, &reviewer).code, 1);
    assert_eq!(
        c.store()
            .spent_on(&[slug])
            .unwrap()
            .iter()
            .map(|r| r.calls)
            .sum::<u64>(),
        5
    );
}

#[test]
fn t3_codex_usage_waiting_on_a_terminal_observation_does_not_book_calls() {
    use serde_json::json;

    let (c, root) = in_project("t3-codex-usage-race", "[project]\nname = \"p\"\n");
    let slug = "tools/codex-race";
    let orch = c.register("orchestrator");
    let worker = c.register("worker");
    c.ok(&orch, &["create", slug, "codex usage race"]);
    c.ok(&worker, &["claim", slug]);

    let checkout = root.join("racing-delegate");
    let dir = checkout.to_str().unwrap();
    git(
        &root,
        &["worktree", "add", "-q", "-b", "racing-delegate", dir],
    );
    c.ok(
        &orch,
        &[
            "t3-register",
            slug,
            &worker,
            "executor",
            "delegate-race",
            "thread-race",
            dir,
            "gpt-6.2-sol",
        ],
    );
    let rollout = checkout.join("rollout.jsonl");
    crate::append(&rollout, &[
        json!({"type":"session_meta","payload":{
            "id":"codex-race","cwd":dir,"model_provider":"openai"
        }}).to_string(),
        json!({"type":"event_msg","payload":{"type":"token_count","info":{
            "total_token_usage":{"total_tokens":12},
            "last_token_usage":{"input_tokens":10,"cached_input_tokens":7,"output_tokens":2,"total_tokens":12}
        }}}).to_string(),
    ]);
    let mut env = c.env.clone();
    env.cwd = checkout;
    env.vars
        .insert("T3CODE_THREAD_ID".into(), "thread-race".into());
    env.vars
        .insert("CODEX_THREAD_ID".into(), "codex-race".into());

    // Observation has the task lock but waits here on its binding. Usage takes its snapshot
    // and queues on the unchanged task row before observation can update the binding.
    let (observed, usage) = crate::pg_lifecycle::ordered_row_writes(
        &env,
        "SELECT id FROM task_session WHERE slug = 'tools/codex-race' FOR UPDATE",
        || {
            c.run_as(
                &orch,
                &["t3-observe", slug, &worker, "thread-race", "completed"],
                "",
            )
        },
        || {
            crate::run(
                &env,
                &["t3-usage", slug, rollout.to_str().unwrap(), "--as", &worker],
                "",
            )
        },
    );
    assert_eq!(observed.code, 0, "{}", observed.err);
    assert_eq!(usage.code, 1, "{} {}", usage.out, usage.err);
    assert!(
        usage.err.contains("usage requires the live T3 delegate"),
        "{}",
        usage.err
    );
    assert!(c.store().spent_on(&[slug]).unwrap().is_empty());
}
