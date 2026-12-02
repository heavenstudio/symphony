use super::*;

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

fn place(history: &History, by_hand: Option<&ByHand>, at: f64) -> (String, String, i64) {
    let mut counted = Counted::default();
    counted.fresh(history, by_hand, "worker", &call(at, 1));
    let (key, _) = counted.add.into_iter().next().unwrap();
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
    counted.fresh(&h, Some(&hand), "worker", &call(20.0, 1));
    counted.fresh(&h, Some(&hand), "worker", &call(52.0, 2));
    counted.counted(&h, Some(&hand), &call(53.0, 4));
    // Counted by a beat outside the stretch, or while a task was held: it stays where it is.
    counted.counted(&h, Some(&hand), &call(40.0, 8));
    counted.counted(&h, Some(&hand), &call(59.0, 16));
    let told = &counted.told["sim/a"];
    assert_eq!(
        (told.thread.input, told.by_hand.input, told.moved.input),
        (1, 2 + 4, 4)
    );
    assert_eq!(counted.moved.len(), 1);
    let (key, sum) = counted.moved.iter().next().unwrap();
    assert_eq!(key, &p4("sim/a", "executor", 2));
    assert_eq!((sum.tokens.input, sum.first, sum.last), (4, 53.0, 53.0));
    assert!(counted.counted_nothing_else(&["sim/a"]));
    // A stretch over a time the task itself was held: what a beat counted on it then stays.
    let over = ByHand { since: 5.0, ..hand };
    let mut counted = Counted::default();
    counted.counted(&h, Some(&over), &call(20.0, 1));
    counted.counted(&h, Some(&over), &call(7.0, 2));
    assert_eq!(
        counted.moved.values().map(|s| s.tokens.input).sum::<u64>(),
        2
    );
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
    for (at, model) in [(5.0, "a"), (2.0, "a"), (9.0, "a"), (1.0, "b")] {
        counted.fresh(
            &h,
            None,
            "orchestrator",
            &Call {
                at,
                spent: spent(model, 1),
            },
        );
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
