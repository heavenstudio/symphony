//! A finished session: one that holds no open work, every task it or a session under it holds a role
//! on done and landed or cancelled. An addressed post keeps nothing of it, and its close names the
//! post; one whose task waits on its land still holds open work, which a post keeps. What its own
//! tooling left running under it (a language server, a `tasks wait`) keeps nothing either, while
//! under open work, a task waiting on its land included, it is work as before; a build or a test
//! is work under either.

use super::{Agent, FINISHED, How, restore, terminals};
use crate::World;
use crate::last_look::changes_at_get;
use crate::screen::kept_only;
use std::cell::Cell;
use symphony_board::Message;
use symphony_board::launch::Ask;
use symphony_board::launch::reap::{CHANGED, Closed, IDLE_HOUR, IDLE_ONCE, Kept, Sweep};

/// What runs under a finished agent that only its tooling left: Claude Code's caffeinate, the
/// clangd its plugin starts, and a `tasks wait` the Bash tool left, with the recipe's shell and the
/// board's binary under it, as `ps` showed them on the live board.
const TOOLING: [&str; 6] = [
    "caffeinate -i -t 300",
    "/Library/Developer/CommandLineTools/usr/bin/clangd --background-index",
    "/bin/zsh -c source /Users/me/.claude/shell-snapshots/snapshot-zsh-1-x.sh 2>/dev/null || true \
     && eval 'just tasks wait --timeout 1800 --as x' < /dev/null && pwd -P >| /tmp/claude-1-cwd",
    "just tasks wait --timeout 1800 --as x",
    "sh -cu symphony_board() { if [ \"${1-}\" = run ]; then echo \"just tasks refuses run\" >&2; \
     exit 2; fi; }; symphony_board \"$@\"; tools/rs-bin.sh tasks \"$@\" tasks wait",
    "/Users/me/repo/.target/rs-bin/tasks wait --timeout 1800 --as x",
];

/// How a task an executor held ends: landed after its approve, or cancelled.
#[derive(Clone, Copy, Debug)]
enum End {
    Landed,
    Cancelled,
}

impl World {
    /// An executor of `slug`, which then ended as `end`: its handle.
    fn finished_executor(&self, slug: &str, end: End) -> String {
        let handle = self.executor_on("in_progress", slug);
        self.ends(slug, &handle, end);
        handle
    }

    /// An executor the board launched on `slug` and that claimed it, its terminal idle: its handle
    /// and its terminal.
    fn launched_executor(&self, slug: &str) -> (String, String) {
        let ask = Ask {
            kind: Some("claude".into()),
            ..self.ask(slug)
        };
        let s = self.try_launch(&ask).unwrap().row;
        self.edit_terminal(&s.pane, |t| {
            t.insert("status".into(), "idle".into());
        });
        self.store().claim(slug, &s.handle).unwrap();
        (s.handle, s.pane)
    }

    /// `slug`, in progress under `handle`, ends as `end`.
    fn ends(&self, slug: &str, handle: &str, end: End) {
        let store = self.store();
        match end {
            End::Landed => {
                store.move_to(slug, "review", handle).unwrap();
                let reviewer = self.f.session("reviewer");
                store.take_role(slug, &reviewer, "reviewer").unwrap();
                store.verdict(slug, &reviewer, "approve", "ok").unwrap();
                self.lands(slug);
            }
            End::Cancelled => {
                store.move_to(slug, "cancelled", handle).unwrap();
            }
        }
    }

    /// `slug`, approved, landed: its landing closes it.
    fn lands(&self, slug: &str) {
        self.store()
            .landed(slug, &self.orch, "landed at abc1234", true, &["done"])
            .unwrap();
    }

    /// The sweep that closes the idle terminal of `handle`, its work finished, though `post` waits
    /// for it: its close names the post, with its restore line on `slug`'s thread.
    fn closes_naming(&self, terminal: &str, handle: &str, slug: &str, post: &Message) {
        let why = format!(
            "{FINISHED}, though an addressed post #{} on {} waits for its answer",
            post.id, post.slug
        );
        let line = restore(slug, handle);
        let closed = Closed {
            pane: terminal.into(),
            handle: handle.into(),
            why: why.clone(),
            restore: line.clone(),
        };
        assert_eq!(self.sweep().closed, [closed]);
        assert!(!self.has_terminal(terminal));
        assert_eq!(
            self.f.said(slug).last(),
            Some(&format!(
                "closed the pane of {handle} ({why}); restore: {line}"
            ))
        );
    }

    /// The sweep keeps the idle terminal of `handle` for `post`, then once more.
    fn kept_for(&self, terminal: &str, handle: &str, post: &Message) {
        let why = format!(
            "an addressed post #{} on {} waits for its answer",
            post.id, post.slug
        );
        assert_eq!(self.sweep(), kept_only(terminal, handle, &why, true));
        assert_eq!(self.sweep(), kept_only(terminal, handle, &why, false));
        assert!(self.has_terminal(terminal));
    }
}

/// The first sweep that finds `terminal` of `handle` idle, its work finished.
fn idle_once(terminal: &str, handle: &str) -> Sweep {
    Sweep {
        idle: vec![handle.into()],
        ..kept_only(terminal, handle, IDLE_ONCE, true)
    }
}

#[test]
fn a_post_to_an_agent_whose_tasks_are_all_finished_keeps_nothing_and_its_close_names_it() {
    for end in [End::Landed, End::Cancelled] {
        let w = World::new();
        let (handle, terminal) = w.launched_executor("sim/jump");
        w.ends("sim/jump", &handle, end);
        assert!(
            symphony_board::orchestration::unlanded(&w.store().get("sim/jump").unwrap()).is_none(),
            "{end:?}"
        );
        let post = w
            .store()
            .say("sim/jump", "owner", "one more thing", Some(&handle))
            .unwrap();
        assert_eq!(w.sweep(), idle_once(&terminal, &handle), "{end:?}");
        w.closes_naming(&terminal, &handle, "sim/jump", &post);
        // Its record closed with its restore line, as every close's.
        let [s] = <[_; 1]>::try_from(w.store().sessions_of(&handle).unwrap()).unwrap();
        assert!(s.closed.is_some(), "{end:?}");
        assert_eq!(s.restore, restore("sim/jump", &handle), "{end:?}");
    }
}

#[test]
fn another_agents_note_on_a_task_it_holds_no_role_on_keeps_it_only_while_its_own_is_open() {
    // #23794: one executor's note to another, on a task the other held no role on.
    let w = World::new();
    w.task("sim/other", None);
    let other = w.executor_on("in_progress", "sim/other");
    let handle = w.executor_on("done", "sim/jump");
    let note = w
        .store()
        .say(
            "sim/other",
            &other,
            "whoever lands second merges main",
            Some(&handle),
        )
        .unwrap();
    let terminal = w.agent(Agent::named(&handle));
    // Approved and not landed, its task is still open work: the note keeps it, past the hour too.
    w.kept_for(&terminal, &handle, &note);
    w.f.advance(2.0 * IDLE_HOUR);
    assert_eq!(w.sweep().closed, []);
    w.lands("sim/jump");
    assert_eq!(w.sweep(), idle_once(&terminal, &handle));
    w.closes_naming(&terminal, &handle, "sim/jump", &note);
}

#[test]
fn a_post_keeps_an_agent_holding_open_work_through_a_session_under_it_until_that_finishes() {
    let w = World::new();
    let parent = w.finished_executor("sim/jump", End::Landed);
    let child = w.sub_session("worker", &parent);
    w.task("sim/other", None);
    w.store().claim("sim/other", &child).unwrap();
    let post = w
        .store()
        .say("sim/jump", "owner", "and the trace line", Some(&parent))
        .unwrap();
    let terminal = w.agent(Agent::named(&parent));
    w.kept_for(&terminal, &parent, &post);
    w.store().move_to("sim/other", "cancelled", &child).unwrap();
    assert_eq!(w.sweep(), idle_once(&terminal, &parent));
    w.closes_naming(&terminal, &parent, "sim/jump", &post);
}

#[test]
fn a_released_agent_holds_no_open_work_and_a_post_to_it_keeps_nothing() {
    let w = World::new();
    let (handle, terminal) = w.launched_executor("sim/jump");
    w.store().release("sim/jump", &handle, None).unwrap();
    assert_eq!(w.store().get("sim/jump").unwrap().status, "ready");
    let post = w
        .store()
        .say("sim/jump", "owner", "why did you let it go?", Some(&handle))
        .unwrap();
    assert_eq!(w.sweep(), idle_once(&terminal, &handle));
    w.closes_naming(&terminal, &handle, "sim/jump", &post);
}

#[test]
fn a_dry_run_names_the_post_a_finished_agents_close_leaves_to_a_restore() {
    let w = World::new();
    let handle = w.finished_executor("sim/jump", End::Cancelled);
    let post = w
        .store()
        .say("sim/jump", "owner", "one more thing", Some(&handle))
        .unwrap();
    let terminal = w.agent(Agent::named(&handle));
    w.sweep();
    let dry = w.sweep_as(How {
        dry: true,
        ..How::default()
    });
    let why = format!(
        "{FINISHED}, though an addressed post #{} on sim/jump waits for its answer",
        post.id
    );
    let would = Closed {
        pane: terminal.clone(),
        handle,
        why,
        restore: String::new(),
    };
    assert_eq!(dry.closed, [would]);
    assert!(w.has_terminal(&terminal));
}

#[test]
fn a_finished_agents_language_server_and_tasks_wait_keep_nothing_but_a_build_keeps_it() {
    for end in [End::Landed, End::Cancelled] {
        let w = World::new();
        let handle = w.finished_executor("sim/jump", end);
        let terminal = w.agent(Agent {
            procs: &TOOLING,
            ..Agent::named(&handle)
        });
        assert_eq!(
            terminals(&w.twice(How::default())),
            [terminal.as_str()],
            "{end:?}"
        );

        let w = World::new();
        let handle = w.finished_executor("sim/jump", end);
        let mut building = TOOLING.to_vec();
        building.push("cargo test -p symphony-board");
        let terminal = w.agent(Agent {
            procs: &building,
            ..Agent::named(&handle)
        });
        let why = "it runs cargo test -p symphony-board";
        assert_eq!(
            w.sweep(),
            kept_only(&terminal, &handle, why, true),
            "{end:?}"
        );
        assert_eq!(
            w.sweep(),
            kept_only(&terminal, &handle, why, false),
            "{end:?}"
        );
        assert!(w.has_terminal(&terminal), "{end:?}");
    }
}

/// How the reap reads clangd under an agent holding open work: work, as it ever was.
const CLANGD: &str = "it runs /Library/Developer/CommandLineTools/usr/bin/clangd --backgro";

#[test]
fn an_approved_agent_whose_task_waits_on_its_land_keeps_its_tooling_as_work_until_it_lands() {
    let w = World::new();
    let handle = w.executor_on("done", "sim/jump");
    let terminal = w.agent(Agent {
        procs: &TOOLING,
        ..Agent::named(&handle)
    });
    // No role holds it, yet its task is open work: what runs under it is read as before.
    assert_eq!(w.sweep(), kept_only(&terminal, &handle, CLANGD, true));
    w.f.advance(2.0 * IDLE_HOUR);
    assert_eq!(w.sweep(), kept_only(&terminal, &handle, CLANGD, false));
    assert!(w.has_terminal(&terminal));
    // Landed, its work is finished: its tooling keeps nothing, and it closes after its idle wait.
    w.lands("sim/jump");
    assert_eq!(terminals(&w.twice(How::default())), [terminal.as_str()]);
    assert!(!w.has_terminal(&terminal));
}

#[test]
fn a_task_approved_while_the_close_looks_keeps_the_pane_its_tooling_now_works_in() {
    // The second get is the close's first look; the third, its own right before the kill, after
    // the closure is recorded.
    for nth in [2, 3] {
        let w = World::new();
        w.task("sim/other", None);
        let (handle, terminal) = w.worker("sim/jump", Some("cancelled"));
        let pid = w.pid_of(&terminal);
        w.run_under(pid, &TOOLING);
        assert_eq!(w.sweep_through(&w.hc()).idle, std::slice::from_ref(&handle));
        // The agent meanwhile executes a task to its approve, which waits on its land: open work,
        // though no role holds it, so its tooling is work again.
        let gets = Cell::new(0);
        let approved = |_: &str| w.finish_task("sim/other", &handle, "done");
        let swept = w.sweep_through(&changes_at_get(&w, nth, &approved, &gets));
        assert_eq!(gets.get(), nth, "{swept:?}");
        assert_eq!(swept, kept_only(&terminal, &handle, CHANGED, true), "{nth}");
        assert!(w.has_terminal(&terminal), "{nth}");
        assert_eq!(w.calls_of(&["kill"]), Vec::<Vec<String>>::new());
        let [open] = <[_; 1]>::try_from(w.store().task_sessions("sim/jump").unwrap()).unwrap();
        assert_eq!(open.closed, None, "{nth}: its record opened again");
    }
}

#[test]
fn an_agent_holding_open_work_keeps_todays_reading_of_what_runs_under_it() {
    let w = World::new();
    let handle = w.executor_on("review", "sim/jump");
    let terminal = w.agent(Agent {
        procs: &TOOLING,
        ..Agent::named(&handle)
    });
    let why = "it runs /Library/Developer/CommandLineTools/usr/bin/clangd --backgro";
    assert_eq!(w.sweep(), kept_only(&terminal, &handle, why, true));
    w.f.advance(2.0 * IDLE_HOUR);
    let swept = w.sweep();
    assert_eq!(swept.closed, []);
    assert_eq!(
        swept.kept,
        [Kept {
            pane: terminal.clone(),
            handle,
            why: why.into(),
            idle: true,
            told: false,
        }]
    );
}

#[test]
fn a_build_started_while_the_close_looks_keeps_a_finished_agents_pane() {
    let w = World::new();
    let (handle, terminal) = w.worker("sim/jump", Some("done"));
    w.lands("sim/jump");
    let pid = w.pid_of(&terminal);
    w.run_under(pid, &TOOLING);
    assert_eq!(w.sweep_through(&w.hc()).idle, std::slice::from_ref(&handle));
    // The third get is the close's own, after the closure is recorded.
    let gets = Cell::new(0);
    let build = |_: &str| {
        let mut building = TOOLING.to_vec();
        building.push("cargo build");
        w.run_under(pid, &building);
    };
    let hooked = changes_at_get(&w, 3, &build, &gets);
    let why = "work started under it: runs cargo build";
    assert_eq!(
        w.sweep_through(&hooked),
        kept_only(&terminal, &handle, why, true)
    );
    assert!(w.has_terminal(&terminal));
    let [open] = <[_; 1]>::try_from(w.store().task_sessions("sim/jump").unwrap()).unwrap();
    assert_eq!(open.closed, None, "its record opened again");
    // The build ended, its tooling still there: it waits its idle wait again, then closes.
    w.run_under(pid, &TOOLING);
    assert_eq!(w.sweep_through(&w.hc()).idle, [handle]);
    assert_eq!(w.sweep_through(&w.hc()).closed.len(), 1);
    assert!(!w.has_terminal(&terminal));
}

#[test]
fn an_interrupted_close_naming_a_post_is_retried_without_repeating_its_thread_line() {
    let w = World::new();
    let handle = w.finished_executor("sim/jump", End::Cancelled);
    let post = w
        .store()
        .say("sim/jump", "owner", "one more thing", Some(&handle))
        .unwrap();
    let terminal = w.agent(Agent::named(&handle));
    w.sweep();
    let before = w.f.said("sim/jump").len();
    super::sweep_stopped_before_its_kill(&w);
    assert!(w.has_terminal(&terminal));
    assert_eq!(w.f.said("sim/jump").len(), before + 1);
    let recorded = w.store().sessions_of(&handle).unwrap();
    // The retry knows the record as its own close, the post named in it, and writes no other.
    w.closes_naming(&terminal, &handle, "sim/jump", &post);
    assert_eq!(w.store().sessions_of(&handle).unwrap(), recorded);
    assert_eq!(w.f.said("sim/jump").len(), before + 1);
}
