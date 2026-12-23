//! What `tasks wait` polls between its looks (`Store::news`): one read, which says a look could
//! find something for the session after each write the session could hear of, and nothing after
//! any other.

use super::common::{Fixture, Seed};
use super::pushes::sent;
use symphony_board::cli::Env;
use symphony_board::{NewSession, News};

/// `sim/mine`, which `worker` executes, `sim/other`, which `other` does, and each one's handle.
fn board() -> (Fixture, String, String) {
    let f = Fixture::new(Seed::default());
    let (worker, other) = (f.session("worker"), f.session("worker"));
    for (slug, who) in [("sim/mine", &worker), ("sim/other", &other)] {
        f.task(slug);
        f.store.claim(slug, who).unwrap();
    }
    (f, worker, other)
}

/// Whether `act`, done by another process, is news to `handle`, in one read either way.
fn tells(f: &Fixture, handle: &str, act: impl FnOnce(&symphony_board::Store)) -> bool {
    let before = f.store.news(handle, None).unwrap();
    act(&f.elsewhere());
    let mut after: Option<News> = None;
    let read = sent(f, || {
        after = Some(f.store.news(handle, Some(&before)).unwrap());
    });
    assert_eq!(read, (1, 0));
    let after = after.unwrap();
    let again = f.store.news(handle, Some(&after)).unwrap();
    assert!(!again.since(&after), "news once: {after:?}, {again:?}");
    after.since(&before)
}

#[test]
fn a_write_a_worker_could_hear_of_is_news() {
    let (f, me, other) = board();
    assert!(
        tells(&f, &me, |s| {
            s.say("sim/other", &other, "to you", Some(&me)).unwrap();
        }),
        "a post to it on another's task"
    );
    assert!(
        tells(&f, &me, |s| {
            s.say("sim/mine", &other, "to whoever works", Some("@executor"))
                .unwrap();
        }),
        "a post to its role"
    );
    assert!(
        tells(&f, &me, |s| {
            s.say("sim/mine", "owner", "the owner's word", None)
                .unwrap();
        }),
        "the owner's word on its task"
    );
    let reviewer = f.session("reviewer");
    assert!(
        tells(&f, &me, |s| {
            s.move_to("sim/mine", "review", &me).unwrap();
        }),
        "its task's status"
    );
    assert!(
        tells(&f, &me, |s| {
            s.take_role("sim/mine", &reviewer, "reviewer").unwrap();
        }),
        "a role on its task"
    );
    assert!(
        tells(&f, &me, |s| {
            s.verdict("sim/mine", &reviewer, "changes", "one thing")
                .unwrap();
        }),
        "a verdict on its task"
    );
    f.task("sim/next");
    assert!(
        tells(&f, &me, |s| {
            s.reserve("sim/next", &me, 3600.0).unwrap();
        }),
        "a task reserved for it"
    );
    assert!(
        tells(&f, &me, |s| {
            s.callback(&me, Some("codex:abcdef01"), false, false)
                .unwrap();
        }),
        "a channel of its own"
    );
    assert!(
        tells(&f, &me, |s| {
            s.leave(&me).unwrap();
        }),
        "its leaving"
    );
}

#[test]
fn a_write_a_worker_could_not_hear_of_is_no_news() {
    let (f, me, other) = board();
    assert!(!tells(&f, &me, |_| {}), "nothing");
    f.advance(1.0);
    assert!(
        !tells(&f, &me, |s| {
            for handle in [&me, &other] {
                s.touch(handle).unwrap();
            }
        }),
        "heartbeats, its own too"
    );
    assert!(
        !tells(&f, &me, |s| {
            s.say("sim/other", &other, "to nobody here", Some("@orchestrator"))
                .unwrap();
            s.say("sim/other", "owner", "the owner's word", None)
                .unwrap();
            s.move_to("sim/other", "review", &other).unwrap();
        }),
        "another's task"
    );
    assert!(
        !tells(&f, &me, |s| {
            s.say("sim/mine", &me, "its own line", None).unwrap();
        }),
        "its own line"
    );
}

/// Any write is news to a session that hears of more than its own tasks and posts, but a
/// heartbeat, and it says so, as it looks at a steady pace besides.
#[test]
fn a_session_that_watches_the_board_hears_every_write_but_a_heartbeat() {
    let (f, me, other) = board();
    assert!(!f.store.news(&me, None).unwrap().watches());
    let orchestrator = f.session("orchestrator");
    let holder = f.session("worker");
    f.task("sim/held");
    f.store
        .take_role("sim/held", &holder, "orchestrator")
        .unwrap();
    let booked = f.session("worker");
    f.task("sim/booked");
    f.store.reserve("sim/booked", &booked, 3600.0).unwrap();
    for (n, who) in [orchestrator, holder, booked].iter().enumerate() {
        assert!(f.store.news(who, None).unwrap().watches(), "watcher {n}");
        assert!(
            tells(&f, who, |s| {
                s.say("sim/other", &other, "a line", None).unwrap();
            }),
            "watcher {n}"
        );
        f.advance(1.0);
        assert!(!tells(&f, who, |s| s.touch(&other).unwrap()), "watcher {n}");
    }
}

/// One look of `tasks wait` for `handle`: the texts printed, and whether time alone may give the
/// next one something.
fn look(
    f: &Fixture,
    handle: &str,
    print: &mut dyn FnMut(&str) -> std::io::Result<()>,
) -> (usize, bool) {
    f.store
        .collect_callbacks(handle, &Env::of_process(), print)
        .unwrap()
}

/// A child going quiet is no write: its parent's look says to look again at a steady pace, as does
/// one that another dispatcher's lease kept from its session.
#[test]
fn a_look_says_when_time_alone_may_give_the_next_one_something() {
    let (f, me, other) = board();
    let mut hush = |_: &str| Ok(());
    look(&f, &me, &mut hush);
    assert_eq!(look(&f, &me, &mut hush), (0, false));
    let child = f.session_with(NewSession {
        parent: Some(me.clone()),
        ..NewSession::new("worker")
    });
    assert!(look(&f, &me, &mut hush).1, "a child");
    f.store.leave(&child).unwrap();
    look(&f, &me, &mut hush);
    assert_eq!(look(&f, &me, &mut hush), (0, false), "the child left");
    f.store
        .say("sim/other", &other, "to you", Some(&me))
        .unwrap();
    let lease = f.store.raw();
    (lease.row("callback_lease", me.as_str()))
        .set(serde_json::json!({"until": f.now() + 60.0}))
        .unwrap();
    assert_eq!(look(&f, &me, &mut hush), (0, true), "its lease is held");
}

#[test]
fn a_line_a_look_could_not_print_is_news_once_its_retry_is_due() {
    let (f, me, other) = board();
    let look = |print: &mut dyn FnMut(&str) -> std::io::Result<()>| look(&f, &me, print);
    look(&mut |_| Ok(()));
    f.store
        .say("sim/other", &other, "to you", Some(&me))
        .unwrap();
    let before = f.store.news(&me, None).unwrap();
    look(&mut |_| Err(std::io::ErrorKind::BrokenPipe.into()));
    let now = || f.store.news(&me, Some(&before)).unwrap().since(&before);
    assert!(!now(), "its retry is not due");
    f.advance(6.0);
    assert!(now(), "its retry is due");
    let mut said = String::new();
    look(&mut |text| {
        said.push_str(text);
        Ok(())
    });
    assert!(said.contains("to you"), "{said}");
    assert!(!now(), "said");
}
