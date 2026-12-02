use super::*;
use std::collections::BTreeMap;

fn line(id: i64, ts: f64, kind: &str, text: &str) -> Line {
    Line {
        id,
        ts,
        kind: kind.into(),
        text: text.into(),
        sender: "writer".into(),
    }
}

fn system(id: i64, ts: f64, text: &str) -> Line {
    line(id, ts, "system", text)
}

fn spent(model: &str, n: u64) -> Spent {
    Spent {
        model: model.into(),
        speed: "standard".into(),
        tokens: Tokens {
            input: n,
            cache_read: 1000 * n,
            output: 2 * n,
            calls: 1,
            ..Tokens::default()
        },
    }
}

fn call(at: f64, n: u64) -> Call {
    Call {
        at,
        spent: spent("claude-opus-5-5", n),
    }
}

/// `amber` executes `sim/a` from 10 to 50 (handed over to `slate`, lost), moved to review at 30
/// and back; reviews `sim/b` from 60 until it closes at 80; and executes `sim/c`, of a lower
/// priority, from 70 on.
fn history() -> History {
    History::of(
        "amber",
        &[
            (
                "sim/a".into(),
                1,
                vec![
                    system(1, 10.0, "amber claimed it"),
                    system(2, 30.0, "amber moved it in_progress → review"),
                    line(3, 35.0, "verdict", "changes: the jump overshoots"),
                    system(4, 50.0, "slate claimed it, handed over from amber (lost)"),
                    system(5, 55.0, "slate released every role (released)"),
                ],
            ),
            (
                "sim/b".into(),
                1,
                vec![
                    system(1, 60.0, "amber joined as reviewer"),
                    line(2, 80.0, "verdict", "approve: lands as is"),
                ],
            ),
            (
                "sim/c".into(),
                3,
                vec![
                    system(1, 65.0, "amber-heron claimed it"),
                    system(2, 70.0, "amber claimed it"),
                ],
            ),
        ],
    )
}

/// `amber`'s calls, of a key bound to it.
const AMBER: Whose = Whose {
    handle: "amber",
    kind: "worker",
    bound: true,
};

fn found(at: f64, n: u64, was: Was) -> Read {
    Read {
        call: call(at, n),
        was,
        end: 0,
    }
}

fn on(handle: &str, slug: &str, role: &str) -> On {
    On {
        handle: handle.into(),
        slug: slug.into(),
        role: role.into(),
    }
}

fn place(history: &History, by_hand: Option<&ByHand>, at: f64) -> (String, String, i64) {
    let mut counted = Counted::default();
    let placed = counted.place(history, by_hand, &AMBER, &found(at, 1, Was::Fresh));
    let (key, _) = counted.add.into_iter().next().unwrap();
    assert_eq!(placed, Some(on("amber", &key.0, &key.1)));
    (key.0, key.1, key.2)
}

fn p(slug: &str, role: &str, round: i64) -> (String, String, i64) {
    (slug.into(), role.into(), round)
}

#[test]
fn a_call_counts_on_the_task_held_when_it_was_made_in_its_round() {
    let h = history();
    assert_eq!(place(&h, None, 5.0), p("", "worker", 0), "before any claim");
    assert_eq!(
        place(&h, None, 10.0),
        p("sim/a", "executor", 1),
        "at the claim"
    );
    assert_eq!(place(&h, None, 29.0), p("sim/a", "executor", 1));
    assert_eq!(
        place(&h, None, 30.0),
        p("sim/a", "executor", 2),
        "from its move into review on"
    );
    assert_eq!(
        place(&h, None, 50.0),
        p("", "worker", 0),
        "the hand-over ends its hold"
    );
    assert_eq!(place(&h, None, 60.0), p("sim/b", "reviewer", 1));
    // An executor's role before a reviewer's, whatever the priorities.
    assert_eq!(place(&h, None, 75.0), p("sim/c", "executor", 1));
    // Another handle whose name begins with this one's claimed sim/c at 65: not this one.
    assert_eq!(place(&h, None, 66.0), p("sim/b", "reviewer", 1));
    assert_eq!(
        place(&h, None, 1e9),
        p("sim/c", "executor", 1),
        "still held"
    );
}

#[test]
fn of_two_tasks_held_in_one_role_the_more_urgent_then_the_first_by_slug_counts() {
    let both = |a: i64, b: i64| {
        History::of(
            "amber",
            &[
                ("sim/b".into(), b, vec![system(1, 1.0, "amber claimed it")]),
                ("sim/a".into(), a, vec![system(1, 1.0, "amber claimed it")]),
            ],
        )
    };
    assert_eq!(place(&both(2, 1), None, 2.0).0, "sim/b");
    assert_eq!(place(&both(1, 2), None, 2.0).0, "sim/a");
    assert_eq!(place(&both(2, 2), None, 2.0).0, "sim/a");
}

#[test]
fn a_stretch_by_hand_takes_only_what_was_made_in_it_while_no_task_was_held() {
    let h = history();
    let hand = ByHand {
        slug: "sim/a".into(),
        role: "executor".into(),
        since: 50.0,
        until: 58.0,
    };
    assert_eq!(place(&h, Some(&hand), 49.0), p("sim/a", "executor", 2));
    assert_eq!(place(&h, Some(&hand), 50.0), p("sim/a", "executor", 2));
    assert_eq!(place(&h, Some(&hand), 58.0), p("sim/a", "executor", 2));
    assert_eq!(place(&h, Some(&hand), 59.0), p("", "worker", 0));
    let mut counted = Counted::default();
    let mut place =
        |at: f64, n: u64, was: Was| counted.place(&h, Some(&hand), &AMBER, &found(at, n, was));
    let moved = Some(on("amber", "sim/a", "executor"));
    assert_eq!(
        place(20.0, 1, Was::Fresh),
        Some(on("amber", "sim/a", "executor"))
    );
    assert_eq!(place(52.0, 2, Was::Fresh), moved);
    // Counted on amber with no task, in the stretch: moved, from the role it was counted in.
    assert_eq!(place(53.0, 4, Was::On(on("amber", "", "helper"))), moved);
    // Counted with no task outside the stretch, on a task whatever its time, or on another
    // handle: it stays where it is.
    assert_eq!(place(40.0, 8, Was::On(on("amber", "", "worker"))), None);
    assert_eq!(place(59.0, 16, Was::On(on("amber", "", "worker"))), None);
    assert_eq!(
        place(54.0, 32, Was::On(on("amber", "sim/b", "reviewer"))),
        None
    );
    assert_eq!(place(55.0, 64, Was::On(on("slate", "", "worker"))), None);
    let told = &counted.told["sim/a"];
    assert_eq!(
        (told.thread.input, told.by_hand.input, told.moved.input),
        (1, 2 + 4, 4)
    );
    assert_eq!(counted.moved.len(), 1);
    let ((key, from), sum) = counted.moved.iter().next().unwrap();
    assert_eq!(
        (key, from.as_str()),
        (&p4("sim/a", "executor", 2), "helper")
    );
    assert_eq!((sum.tokens.input, sum.first, sum.last), (4, 53.0, 53.0));
    assert!(counted.counted_nothing_else(&["sim/a"]));
}

#[test]
fn a_call_counted_before_ledgers_said_where_moves_only_where_no_hold_met_it_until_it_was_counted() {
    let h = history();
    let hand = ByHand {
        slug: "sim/a".into(),
        role: "executor".into(),
        since: 50.0,
        until: 58.0,
    };
    let mut counted = Counted::default();
    let mut place = |whose: &Whose, at: f64, n: u64, before: f64| {
        counted.place(
            &h,
            Some(&hand),
            whose,
            &found(at, n, Was::Unrecorded(before)),
        )
    };
    // Nothing held from 51 until 56, when the last beat that did not say where wrote.
    assert_eq!(
        place(&AMBER, 51.0, 1, 56.0),
        Some(on("amber", "sim/a", "executor"))
    );
    // sim/b held from 60, before that beat: it may have counted it there.
    assert_eq!(place(&AMBER, 52.0, 2, 65.0), None);
    // A key not bound to amber itself may have been counted on another handle.
    let unbound = Whose {
        bound: false,
        ..AMBER
    };
    assert_eq!(place(&unbound, 53.0, 4, 56.0), None);
    // Outside the stretch, nothing is said of it.
    assert_eq!(place(&AMBER, 59.0, 8, 59.5), None);
    let told = &counted.told["sim/a"];
    assert_eq!(
        (told.by_hand.input, told.moved.input, told.left.input),
        (1, 1, 2 + 4)
    );
    let ((_, from), _) = counted.moved.iter().next().unwrap();
    assert_eq!(from, "worker", "from the handle's kind");
    // Without a stretch it is left, unsaid.
    let mut plain = Counted::default();
    assert_eq!(
        plain.place(&h, None, &AMBER, &found(51.0, 1, Was::Unrecorded(56.0))),
        None
    );
    assert!(plain.told.is_empty());
    // What each part told adds up.
    let mut all = BTreeMap::new();
    Counted::told_with(&mut all, &counted.told);
    Counted::told_with(&mut all, &counted.told);
    assert_eq!((all["sim/a"].left.input, all["sim/a"].moved.input), (12, 2));
}

/// What a hour of `counted` says: its first second, role and the input of its calls.
/// Each key's first element (an hour's first second, or a millisecond), its role and its input.
fn by_hour(hours: &BTreeMap<Hour, Tokens>) -> Vec<(i64, &str, u64)> {
    (hours.iter())
        .map(|((start, role, _, _), tokens)| (*start, role.as_str(), tokens.input))
        .collect()
}

#[test]
fn what_a_call_adds_is_kept_by_the_hour_it_was_made_in_and_what_a_move_takes_by_its_millisecond() {
    let h = history();
    let hand = ByHand {
        slug: "sim/a".into(),
        role: "executor".into(),
        since: 50.0,
        until: 8000.0,
    };
    let mut counted = Counted::default();
    let mut place = |whose: &Whose, at: f64, n: u64, was: Was| {
        counted.place(&h, Some(&hand), whose, &found(at, n, was))
    };
    // No beat counted them: on the task held then (sim/c from 70), else the stretch's, else none.
    place(&AMBER, 5.0, 1, Was::Fresh);
    place(&AMBER, 52.0, 2, Was::Fresh);
    place(&AMBER, 3700.0, 4, Was::Fresh);
    // Moved from the role each was counted in, made in the hour and the millisecond each was made.
    place(&AMBER, 3601.0, 8, Was::On(on("amber", "", "helper")));
    place(&AMBER, 53.0004, 16, Was::Unrecorded(56.0));
    // Left where it is: on a task, another handle's, or one a hold may have met.
    place(&AMBER, 54.0, 32, Was::On(on("amber", "sim/b", "reviewer")));
    place(&AMBER, 55.0, 64, Was::On(on("slate", "", "worker")));
    place(&AMBER, 57.0, 128, Was::Unrecorded(65.0));
    assert_eq!(
        by_hour(&counted.hours.added),
        [
            (0, "executor", 2 + 16),
            (0, "worker", 1),
            (3600, "executor", 4 + 8)
        ]
    );
    assert_eq!(
        by_hour(&counted.hours.taken),
        [(53_000, "worker", 16), (3_601_000, "helper", 8)]
    );
    let models: Vec<&str> = (counted.hours.added.keys())
        .map(|(_, _, model, _)| model.as_str())
        .collect();
    assert_eq!(models, ["claude-opus-5-5"; 3], "by model and speed too");
    // The parts of one re-read add up.
    let mut all = Hours::default();
    all.with(&counted.hours);
    all.with(&counted.hours);
    assert_eq!(
        by_hour(&all.taken),
        [(53_000, "worker", 32), (3_601_000, "helper", 16)]
    );
    assert_eq!(all.added.len(), 3);
}

fn p4(slug: &str, role: &str, round: i64) -> Key {
    (
        slug.into(),
        role.into(),
        round,
        "claude-opus-5-5".into(),
        "standard".into(),
    )
}

impl Counted {
    fn counted_nothing_else(&self, slugs: &[&str]) -> bool {
        self.told.keys().all(|slug| slugs.contains(&slug.as_str()))
    }
}

#[test]
fn a_rows_sum_keeps_its_first_and_last_call_and_models_apart() {
    let h = History::default();
    let mut counted = Counted::default();
    let whose = Whose {
        kind: "orchestrator",
        ..AMBER
    };
    for (at, model) in [(5.0, "a"), (2.0, "a"), (9.0, "a"), (1.0, "b")] {
        let read = Read {
            call: Call {
                at,
                spent: spent(model, 1),
            },
            was: Was::Fresh,
            end: 0,
        };
        counted.place(&h, None, &whose, &read);
    }
    let sums: Vec<(String, u64, f64, f64)> = (counted.add.iter())
        .map(|(key, sum)| (key.3.clone(), sum.tokens.calls, sum.first, sum.last))
        .collect();
    assert_eq!(sums, [("a".into(), 3, 2.0, 9.0), ("b".into(), 1, 1.0, 1.0)]);
    assert_eq!(counted.add.keys().next().unwrap().1, "orchestrator");
    assert_eq!(counted.told[""].thread.calls, 4);
}

#[test]
fn another_task_held_in_the_stretch_is_named_and_the_last_role_on_one_is_kept() {
    let h = history();
    assert_eq!(h.other_held("sim/a", 50.0, 59.0), None);
    let other = h.other_held("sim/a", 50.0, 60.0).unwrap();
    assert_eq!((other.slug.as_str(), other.from), ("sim/b", 60.0));
    assert_eq!(h.other_held("sim/b", 0.0, 5.0), None);
    assert_eq!(h.other_held("sim/b", 0.0, 10.0).unwrap().slug, "sim/a");
    // A hold that ended before the stretch is not in it.
    assert_eq!(h.other_held("sim/c", 81.0, 90.0), None);
    assert_eq!(h.other_held("sim/x", 1e9, 1e9 + 1.0).unwrap().slug, "sim/c");
    assert_eq!(h.last_role_on("sim/a"), Some("executor"));
    assert_eq!(h.last_role_on("sim/b"), Some("reviewer"));
    assert_eq!(h.last_role_on("sim/x"), None);
    // The orchestrator's role is no task's work.
    let orchestrating = History::of(
        "amber",
        &[(
            "sim/o".into(),
            1,
            vec![system(1, 1.0, "amber joined as orchestrator")],
        )],
    );
    assert!(orchestrating.held.is_empty());
}

#[test]
fn a_reservation_is_a_hold_from_its_line_until_a_line_ends_it() {
    let h = History::of(
        "amber",
        &[
            (
                "sim/r".into(),
                1,
                vec![
                    system(1, 10.0, "amber reserved it"),
                    system(2, 20.0, "amber claimed it"),
                ],
            ),
            (
                "sim/s".into(),
                2,
                vec![
                    system(1, 30.0, "amber reserved it"),
                    system(2, 35.0, "amber reserved it"),
                    system(3, 40.0, "amber released reserved (released)"),
                    system(4, 50.0, "amber reserved it"),
                    system(5, 55.0, "slate reserved it"),
                    system(6, 60.0, "amber reserved it"),
                    system(7, 65.0, "amber moved it ready → cancelled"),
                ],
            ),
            (
                "sim/t".into(),
                3,
                vec![
                    system(1, 70.0, "amber reserved it"),
                    system(2, 75.0, "amber released every role (left)"),
                    system(3, 80.0, "amber reserved it"),
                    line(4, 85.0, "verdict", "done: nothing to do"),
                    system(5, 90.0, "amber reserved it"),
                    system(6, 91.0, "a b reserved it"),
                ],
            ),
        ],
    );
    let spans: Vec<(&str, &str, f64, Option<f64>)> = (h.held.iter())
        .map(|held| (held.slug.as_str(), held.role.as_str(), held.from, held.to))
        .collect();
    assert_eq!(
        spans,
        [
            ("sim/r", "executor", 20.0, None),
            ("sim/r", "reserved", 10.0, Some(20.0)),
            ("sim/s", "reserved", 30.0, Some(40.0)),
            ("sim/s", "reserved", 50.0, Some(55.0)),
            ("sim/s", "reserved", 60.0, Some(65.0)),
            ("sim/t", "reserved", 70.0, Some(75.0)),
            ("sim/t", "reserved", 80.0, Some(85.0)),
            ("sim/t", "reserved", 90.0, None),
        ]
    );
    // A call made while it held a reservation alone counts on it, as a beat counts it.
    assert_eq!(place(&h, None, 12.0), p("sim/r", "reserved", 1));
    assert_eq!(place(&h, None, 25.0), p("sim/r", "executor", 1));
    // A stretch on another task meeting a reservation is refused; on its own task it is not.
    let other = h.other_held("sim/x", 41.0, 49.0).unwrap();
    assert_eq!(
        (other.slug.as_str(), other.role.as_str()),
        ("sim/r", "executor")
    );
    let h = History {
        held: h
            .held
            .into_iter()
            .filter(|held| held.slug != "sim/r")
            .collect(),
        ..h
    };
    assert_eq!(h.other_held("sim/x", 41.0, 49.0), None);
    assert_eq!(h.other_held("sim/x", 41.0, 50.0).unwrap().slug, "sim/s");
    assert_eq!(h.other_held("sim/s", 41.0, 60.0), None);
    assert_eq!(h.held_any(56.0, 59.0), None);
    assert_eq!(h.held_any(56.0, 60.0).unwrap().slug, "sim/s");
    assert_eq!(h.last_role_on("sim/s"), Some("reserved"));
}

#[test]
fn the_last_role_on_a_task_is_one_it_worked_before_a_reservation() {
    let h = History::of(
        "amber",
        &[(
            "sim/r".into(),
            1,
            vec![
                system(1, 10.0, "amber claimed it"),
                system(2, 20.0, "amber released executor (released)"),
                system(3, 30.0, "amber reserved it"),
            ],
        )],
    );
    assert_eq!(h.last_role_on("sim/r"), Some("executor"));
}

#[test]
fn a_time_is_read_as_rfc_3339_writes_it_or_as_seconds() {
    for (text, at) in [
        ("2026-12-01T13:12:36Z", 1_796_130_756.0),
        ("2026-12-01T10:12:36-03:00", 1_796_130_756.0),
        ("2026-12-01 16:12:36+03:00", 1_796_130_756.0),
        ("2026-12-01t13:12:36z", 1_796_130_756.0),
        ("2026-12-01T13:12:36.250Z", 1_796_130_756.25),
        ("1970-01-01T00:00:00Z", 0.0),
        ("2000-02-29T00:00:00Z", 951_782_400.0),
        ("2026-04-30T00:00:00Z", 1_777_507_200.0),
        ("1969-12-31T23:59:59Z", -1.0),
        ("1796130756.5", 1_796_130_756.5),
        (" 12 ", 12.0),
    ] {
        assert_eq!(seconds(text), Some(at), "{text}");
    }
    for text in [
        "",
        "today",
        "inf",
        "NaN",
        "2026-12-01",
        "2026-12-01T13:12:36",
        "2026-12-01T13:12:36+0300",
        "2026-12-01T13:12:36+24:00",
        "2026-13-01T13:12:36Z",
        "2026-02-29T13:12:36Z",
        "2026-04-31T13:12:36Z",
        "2026-12-01T13:12-36Z",
        "2026-12-01T13-12:36Z",
        "2026-12-01T13:12:36+03-00",
        "2026-12-32T13:12:36Z",
        "2026-12-01T24:00:00Z",
        "2026-12-01T13:60:00Z",
        "2026-12-01X13:12:36Z",
        "2026/12/01T13:12:36Z",
        "2026-12-01T13:12:36.Z",
        "2026-1a-01T13:12:36Z",
        "+026-12-01T13:12:36Z",
    ] {
        assert_eq!(seconds(text), None, "{text}");
    }
}

#[test]
fn a_time_is_said_as_its_utc_second() {
    assert_eq!(utc(1_796_130_756.9), "2026-12-01T13:12:36Z");
    assert_eq!(utc(0.0), "1970-01-01T00:00:00Z");
    assert_eq!(utc(951_782_399.0), "2000-02-28T23:59:59Z");
    for at in [0.0, 951_782_400.0, 1_796_130_756.0, 4_107_542_399.0] {
        assert_eq!(seconds(&utc(at)), Some(at));
    }
}
