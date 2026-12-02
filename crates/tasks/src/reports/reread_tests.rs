use super::*;
use crate::ReportRead;
use crate::reports::spend::{base, fill, gained};
use crate::reports::{DAY, HOUR, day, day_start};
use crate::usage::reread::{Hour, Made};
use std::collections::BTreeMap;
use symphony_api::reports::ReportHour;

/// A day well after the epoch, at its first second.
const D: f64 = 20_000.0 * DAY;

/// `n` calls of `n` input tokens each, read `10 n` from the cache.
fn calls(n: u64) -> Tokens {
    Tokens {
        input: n,
        cache_read: 10 * n,
        calls: n,
        ..Tokens::default()
    }
}

fn sum(role: &str, n: u64) -> TokenSum {
    sum_of(role, "m", "standard", &calls(n))
}

fn hour_of(at: f64, role: &str) -> Hour {
    #[expect(clippy::cast_possible_truncation, reason = "a test's hour")]
    let start = ((at / HOUR).floor() * HOUR) as i64;
    (start, role.into(), "m".into(), "standard".into())
}

fn made_of(at: f64, role: &str) -> Made {
    #[expect(clippy::cast_possible_truncation, reason = "a test's millisecond")]
    let ms = (at * 1000.0).floor() as i64;
    (ms, role.into(), "m".into(), "standard".into())
}

/// Hours a re-read made: `added` and `taken`, each a time, a role and a count of calls.
fn hours(added: &[(f64, &str, u64)], taken: &[(f64, &str, u64)]) -> Hours {
    let mut hours = Hours::default();
    for (at, role, n) in added {
        (hours.added.entry(hour_of(*at, role)))
            .or_default()
            .add(&calls(*n));
    }
    for (at, role, n) in taken {
        (hours.taken.entry(made_of(*at, role)))
            .or_default()
            .add(&calls(*n));
    }
    hours
}

/// A day file of `D` + `day` days whose hours from its first hold `tokens` (none: unknown), read
/// at `read` with `usage`.
fn file(
    day: f64,
    tokens: &[Option<Vec<TokenSum>>],
    read: f64,
    usage: Option<Vec<TokenSum>>,
) -> ReportDay {
    let start = D + day * DAY;
    ReportDay {
        day: symphony_api::run_day(start),
        start,
        read,
        until: read,
        hours: (tokens.iter().enumerate())
            .map(|(at, tokens)| ReportHour {
                start: start + HOUR * f64::from(u32::try_from(at).unwrap()),
                tokens: tokens.clone(),
                ..ReportHour::default()
            })
            .collect(),
        usage,
        ..ReportDay::default()
    }
}

/// Each known hour's sums as a test says them, file by file and hour by hour, by role in an hour:
/// (its hour of the day, the role, the calls).
fn told(files: &[ReportDay]) -> Vec<(i64, String, u64)> {
    let mut told = Vec::new();
    for file in files {
        for hour in &file.hours {
            #[expect(clippy::cast_possible_truncation, reason = "a test's hour")]
            let at = ((hour.start / HOUR) as i64).rem_euclid(24);
            let mut sums: Vec<(i64, String, u64)> = (hour.tokens.iter().flatten())
                .map(|sum| (at, sum.role.clone(), sum.calls))
                .collect();
            crate::order::sort_by(&mut sums, &|a: &(i64, String, u64), b| a.1.cmp(&b.1));
            told.extend(sums);
        }
    }
    told
}

fn said(hours: &[(i64, &str, u64)]) -> Vec<(i64, String, u64)> {
    (hours.iter())
        .map(|(at, role, n)| (*at, role.to_string(), *n))
        .collect()
}

#[test]
fn a_call_is_put_in_its_own_hour_and_one_whose_hour_is_unknown_or_held_by_no_file_is_left() {
    let mut files = vec![file(
        0.0,
        &[None, Some(vec![sum("worker", 1)]), Some(vec![])],
        D + 3.0 * HOUR,
        Some(vec![sum("worker", 9)]),
    )];
    let made = hours(
        &[
            (D + HOUR + 60.0, "executor", 2),
            (D + 2.0 * HOUR + 1.0, "executor", 3),
            (D + 30.0, "executor", 4),
            (D + 5.0 * HOUR, "executor", 5),
            (D - 1.0, "executor", 6),
        ],
        &[],
    );
    let placed = place(&mut files, Some(0), &made);
    assert_eq!(
        told(&files),
        said(&[(1, "executor", 2), (1, "worker", 1), (2, "executor", 3)])
    );
    assert_eq!(
        (placed.placed.calls, placed.left.calls, placed.taken.calls),
        (5, 15, 0)
    );
    assert_eq!(
        placed.placed.cache_read, 50,
        "every kind of token with its calls"
    );
    assert_eq!(
        files[0].usage,
        Some(vec![sum("worker", 9), sum("executor", 5)]),
        "the base keeps what was put in, so the next difference counts it no more"
    );
}

#[test]
fn a_moved_call_is_taken_from_its_own_hour_then_the_hours_after_it_then_those_before() {
    let tokens = |worker: u64| Some(vec![sum("worker", worker), sum("reviewer", 1)]);
    let mut files = vec![
        file(-1.0, &vec![tokens(1); 24], D, Some(vec![sum("worker", 99)])),
        file(
            0.0,
            &[tokens(2), tokens(3), tokens(2)],
            D + 3.0 * HOUR,
            Some(vec![sum("worker", 99)]),
        ),
    ];
    // Eight from hour 1: its own three, hour 2's two, hour 0's two, then the day before's last.
    let made = hours(
        &[(D + HOUR, "executor", 8)],
        &[(D + HOUR + 5.0, "worker", 8)],
    );
    let placed = place(&mut files, Some(1), &made);
    assert_eq!(
        told(&files[1..]),
        said(&[
            (0, "reviewer", 1),
            (1, "executor", 8),
            (1, "reviewer", 1),
            (2, "reviewer", 1)
        ]),
        "an hour's sum that falls to nothing goes; another role's stays"
    );
    assert_eq!(
        told(&files[..1])[44..],
        said(&[(22, "reviewer", 1), (22, "worker", 1), (23, "reviewer", 1)])
    );
    assert_eq!(placed.taken.calls, 8);
    assert_eq!(
        files[1].usage,
        Some(vec![sum("worker", 91), sum("executor", 8)]),
        "less what was taken, with what was put in"
    );
    assert_eq!(
        files[0].usage,
        Some(vec![sum("worker", 99)]),
        "only the base's sums move"
    );
}

#[test]
fn a_moved_call_made_at_or_after_the_last_read_is_in_no_hour_and_none_is_taken_for_it() {
    // Another session's worker calls in every hour; a roll-up read at 02:00:05, so hour 2 holds
    // what it shared to its first five seconds.
    let others = |n: u64| Some(vec![sum("worker", n)]);
    let mut files = vec![file(
        0.0,
        &[others(4), others(4), others(1)],
        D + 2.0 * HOUR + 5.0,
        Some(vec![sum("worker", 9)]),
    )];
    let made = hours(
        &[(D + 2.0 * HOUR, "executor", 4)],
        &[
            (D + 2.0 * HOUR + 4.999, "worker", 1),
            (D + 2.0 * HOUR + 5.0, "worker", 1),
            (D + 2.0 * HOUR + 600.0, "worker", 2),
        ],
    );
    let placed = place(&mut files, Some(0), &made);
    assert_eq!(
        told(&files),
        said(&[(0, "worker", 4), (1, "worker", 4), (2, "executor", 4)]),
        "only the call made before the read is taken, and from its own hour"
    );
    assert_eq!(placed.taken.calls, 1);
    assert_eq!(
        files[0].usage,
        Some(vec![sum("worker", 8), sum("executor", 4)]),
        "the board's loss of the others keeps them out of the next difference"
    );
    // No base: the last read of any file; no file: none is taken.
    let mut files = vec![
        file(-1.0, &[others(4)], D - DAY + HOUR, None),
        file(0.0, &[others(4), others(4)], D + 2.0 * HOUR, None),
    ];
    let made = hours(
        &[],
        &[(D + HOUR, "worker", 1), (D + 2.0 * HOUR, "worker", 1)],
    );
    assert_eq!(place(&mut files, None, &made).taken.calls, 1);
    assert_eq!(
        told(&files[1..]),
        said(&[(0, "worker", 4), (1, "worker", 3)])
    );
    assert_eq!(place(&mut [], None, &made), Placed::default());
}

#[test]
fn a_take_of_a_role_the_base_holds_no_sum_of_leaves_the_base_as_it_is() {
    // A board put back from a copy since: the hours hold the worker's call, the base none of it.
    let mut files = vec![file(
        0.0,
        &[Some(vec![sum("worker", 1), sum("executor", 4)])],
        D + HOUR,
        Some(vec![sum("executor", 4)]),
    )];
    let placed = place(&mut files, Some(0), &hours(&[], &[(D, "worker", 1)]));
    assert_eq!(told(&files), said(&[(0, "executor", 4)]));
    assert_eq!((placed.taken.calls, placed.placed.calls), (1, 0));
    assert_eq!(files[0].usage, Some(vec![sum("executor", 4)]));
}

#[test]
fn a_moved_call_no_hour_holds_is_taken_by_no_file_and_the_base_keeps_it() {
    // The hours hold two of the role, the next none; three made before the last roll-up's read
    // were moved: one a beat counted after that read.
    let mut files = vec![file(
        0.0,
        &[Some(vec![sum("worker", 2)]), Some(vec![])],
        D + 2.0 * HOUR,
        Some(vec![sum("worker", 2)]),
    )];
    let made = hours(&[(D, "executor", 3)], &[(D, "worker", 3)]);
    let placed = place(&mut files, Some(0), &made);
    assert_eq!(told(&files), said(&[(0, "executor", 3)]));
    assert_eq!(placed.taken.calls, 2);
    assert_eq!(
        files[0].usage,
        Some(vec![sum("worker", 0), sum("executor", 3)]),
        "what no hour held is the next difference's to leave out"
    );
    // No base: the files' sums alone move.
    let mut files = vec![file(0.0, &[Some(vec![sum("worker", 2)])], D + HOUR, None)];
    place(&mut files, None, &made);
    assert_eq!(
        (told(&files), files[0].usage.clone()),
        (said(&[(0, "executor", 3)]), None)
    );
    // Nothing to place moves nothing.
    let before = files.clone();
    assert_eq!(
        place(&mut files, Some(0), &Hours::default()),
        Placed::default()
    );
    assert_eq!(files, before);
}

/// A board's `usage` table summed and the day files the roll-ups wrote of it, rolled up as
/// `symphony::reports::roll_up` does.
#[derive(Default)]
struct Sim {
    usage: BTreeMap<String, Tokens>,
    files: Vec<ReportDay>,
}

impl Sim {
    fn sums(&self) -> Vec<TokenSum> {
        (self.usage.iter())
            .map(|(role, tokens)| sum_of(role, "m", "standard", tokens))
            .collect()
    }

    /// A beat counting `n` calls in `role`.
    fn beat(&mut self, role: &str, n: u64) {
        self.usage.entry(role.into()).or_default().add(&calls(n));
    }

    /// The roll-up at `now`: yesterday's file while it is not final, then today's.
    fn roll_up(&mut self, now: f64) {
        let today = day_start(now);
        let kept: Vec<ReportDay> = (self.files.iter())
            .filter(|file| file.start >= today - DAY)
            .cloned()
            .collect();
        let gained = base(&kept, today - DAY)
            .map(|at| {
                let last = &kept[at];
                gained(
                    last.usage.as_deref().unwrap_or_default(),
                    last.read,
                    &self.sums(),
                    now,
                )
            })
            .unwrap_or_default();
        let yesterday = kept.iter().find(|file| file.start == today - DAY);
        let days = if yesterday.is_some_and(|file| file.closed) {
            vec![today]
        } else {
            vec![today - DAY, today]
        };
        for start in days {
            let mut written = day(
                "sim",
                start,
                now.min(start + DAY),
                now,
                &ReportRead::default(),
            );
            fill(
                &mut written,
                &self.sums(),
                kept.iter().find(|f| f.start == start),
                &gained,
            );
            self.files.retain(|file| file.start != start);
            self.files.push(written);
        }
        crate::order::sort_by(&mut self.files, &|a: &ReportDay, b| {
            a.start.total_cmp(&b.start)
        });
    }

    /// A re-read at `now`: the board takes `hours`' calls, and the files place them.
    fn reread(&mut self, now: f64, hours: &Hours) {
        for ((_, role, _, _), tokens) in &hours.added {
            self.usage.entry(role.clone()).or_default().add(tokens);
        }
        for ((_, role, _, _), tokens) in &hours.taken {
            let row = self.usage.entry(role.clone()).or_default();
            row.input -= tokens.input;
            row.cache_read -= tokens.cache_read;
            row.calls -= tokens.calls;
        }
        let at = base(&self.files, day_start(now) - DAY);
        place(&mut self.files, at, hours);
    }
}

/// The acceptance: a session's calls from 22:00 to midnight, its own counted by its beats as a
/// worker's while it held no task, and its workflow's agents' by none; a re-read moves its own to
/// the task as an executor's and adds the agents'. Another session's beats go on meanwhile, as a
/// worker's of the same model, which no move may take for the session's own. Whenever
/// the re-read runs, between the roll-ups that count the beats of its hours, just before or just
/// after the one that does, or the next day with the day before final, each hour ends holding the
/// calls made in it, each once, in the role they count in now; and a board put back from a copy
/// still gains nothing.
#[test]
fn a_reread_on_either_side_of_a_roll_up_leaves_each_hour_its_own_calls_once() {
    let at = |hour: f64| D + hour * HOUR;
    // (when made, counted by a beat as a worker's at once, or by none; how many).
    let session = [
        (at(-2.0) + 600.0, true, 2),
        (at(-2.0) + 900.0, false, 3),
        (at(-1.0) + 600.0, true, 1),
        (at(-1.0) + 1200.0, false, 4),
    ];
    let mut reread = Hours::default();
    for (when, beat, n) in session {
        (reread.added.entry(hour_of(when, "executor")))
            .or_default()
            .add(&calls(n));
        if beat {
            (reread.taken.entry(made_of(when, "worker")))
                .or_default()
                .add(&calls(n));
        }
    }
    let expected = said(&[
        (22, "executor", 5),
        (22, "worker", 7),
        (23, "executor", 5),
        (23, "worker", 7),
        (0, "worker", 7),
        (1, "worker", 7),
        (2, "worker", 7),
    ]);
    let times = [
        at(-1.0) + 1800.0,
        at(0.0) - 0.5,
        at(0.0) + 0.5,
        at(1.0) + 1800.0,
    ];
    for when in times {
        let mut sim = Sim::default();
        sim.beat("worker", 1);
        sim.roll_up(at(-2.0));
        let mut done = false;
        for hour in -2..3 {
            let start = at(f64::from(hour));
            for (made, beat, n) in session {
                if beat && start <= made && made < start + HOUR {
                    sim.beat("worker", n);
                }
            }
            if !done && when < start + HOUR {
                sim.reread(when, &reread);
                done = true;
            }
            sim.beat("worker", 7);
            sim.roll_up(start + HOUR);
        }
        let hours = (when - D) / HOUR;
        assert_eq!(told(&sim.files), expected, "the re-read at hour {hours}");
        assert!(sim.files[0].closed, "the day before is final: {hours}");
        // A board put back from a copy gains nothing, and the hours keep what they hold.
        sim.usage.clear();
        sim.roll_up(at(4.0));
        assert_eq!(told(&sim.files), expected, "a fall gains nothing: {hours}");
    }
}

#[test]
fn the_files_are_read_placed_and_written_a_final_one_too_and_a_dry_run_writes_none() {
    let folder = std::env::temp_dir().join(format!("symphony-reread-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let mut yesterday = file(-1.0, &vec![Some(vec![sum("worker", 1)]); 24], D, None);
    yesterday.closed = true;
    let today = file(
        0.0,
        &[Some(vec![]), Some(vec![])],
        D + HOUR,
        Some(vec![sum("worker", 5)]),
    );
    // A day no file holds yet, the day before yesterday's.
    for written in [&yesterday, &today] {
        super::super::write(&folder, written).unwrap();
    }
    let read = |day: &ReportDay| super::super::read(&folder, &day.day).unwrap().unwrap();
    let made = hours(
        &[(D - 600.0, "executor", 1), (D - 2.0 * DAY, "executor", 2)],
        &[(D - 600.0, "worker", 1)],
    );
    let now = D + HOUR + 30.0;
    let placing = placing(&folder, now, &made).unwrap();
    assert_eq!(
        (read(&yesterday), read(&today)),
        (yesterday.clone(), today.clone()),
        "nothing is written until the board has taken the part"
    );
    placing.write(&folder).unwrap();
    let placed = placing.placed;
    assert_eq!(
        (placed.placed.calls, placed.left.calls, placed.taken.calls),
        (1, 2, 1)
    );
    let final_one = read(&yesterday);
    assert!(final_one.closed);
    assert_eq!(final_one.hours[23].tokens, Some(vec![sum("executor", 1)]));
    assert_eq!(
        read(&today).usage,
        Some(vec![sum("worker", 4), sum("executor", 1)]),
        "today's is the base, the last read"
    );
    // A file that does not read is the error; one that cannot be written too, after those before it.
    std::fs::write(folder.join(format!("{}.json", today.day)), "not a day").unwrap();
    let refused = super::placing(&folder, now, &made).unwrap_err();
    assert!(refused.contains(&today.day), "{refused}");
    assert_eq!(read(&yesterday), final_one);
    let mut unwritten = today.clone();
    unwritten.day = "blocked".into();
    std::fs::create_dir_all(folder.join("blocked.json/in")).unwrap();
    let partly = Placing {
        placed: Placed::default(),
        changed: vec![yesterday.clone(), unwritten],
    };
    assert!(partly.write(&folder).is_err());
    assert_eq!(read(&yesterday), yesterday, "the one before it is written");
    std::fs::remove_dir_all(&folder).unwrap();
}
