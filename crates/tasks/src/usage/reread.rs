//! Where a re-read counts each call it finds (`tasks reread SESSION`, `crates/tasks/src/cli/
//! commands/reread.rs`): a Claude Code session's calls that no beat handed the board (a workflow's
//! agents before their transcripts were found, a subagent's last answer, anything a beat missed),
//! read once by hand from each transcript's ledger ([`super::transcript::Reread`]).
//!
//! A call no beat counted counts on the task the session's handle held when it was made, as the
//! threads say it ([`History`], from the claim, hand-over, join, release, reservation and closing
//! lines `stages::roles` replays, a task created for the session a reservation among them): an
//! open executor's role before a reviewer's, before a reservation,
//! then by priority and slug, as a beat chooses; the round is 1 and the moves into review that
//! task's thread holds before the call. A call made while it held none counts on no task, in the
//! session's kind.
//!
//! Given by hand ([`ByHand`]: a task, from when, until when), a stretch counts on that task, in the
//! role the handle last worked there (else its kind): what no beat counted, made while the threads
//! say it held no task, and what its ledger says the beats counted on the handle with no task,
//! which moves from there, never judged by its time against the threads ([`Counted::place`]). A
//! stretch in which it held another task, a reservation included, is refused
//! ([`History::other_held`]).
//!
//! Each call is kept by the hour its transcript gives it too ([`Hours`]): what it adds to the
//! tokens of the role it counts in now, and, moved, what it takes from the role it was counted in,
//! by the millisecond it was made, which the day files place in their hours
//! ([`crate::reports::reread`]).

use super::transcript::{Call, On, Read, Was};
use super::{Spent, Tokens};
use crate::stages::Line;
use std::collections::BTreeMap;

/// A role's rank as a beat ranks it: an executor's before a reviewer's, before a reservation.
fn rank(role: &str) -> u8 {
    match role {
        "executor" => 0,
        "reviewer" => 1,
        _ => 2,
    }
}

/// One stretch in which the handle held a role on a task, as its thread says.
#[derive(Debug, Clone, PartialEq)]
pub struct Held {
    pub slug: String,
    pub role: String,
    pub from: f64,
    /// When it let it go; none while it holds it still.
    pub to: Option<f64>,
    /// The task's priority now, which orders tasks held side by side.
    pub priority: i64,
}

impl Held {
    fn holds(&self, at: f64) -> bool {
        self.from <= at && self.to.is_none_or(|to| at < to)
    }

    fn meets(&self, since: f64, until: f64) -> bool {
        self.from <= until && self.to.is_none_or(|to| since < to)
    }
}

/// What the threads say a handle held, and when each of those tasks moved into review.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct History {
    pub held: Vec<Held>,
    reviews: BTreeMap<String, Vec<f64>>,
}

impl History {
    /// `handle`'s stretches in the executor's and reviewer's roles and its reservations on each
    /// of `tasks` (slug, priority, the thread's lines), and each task's moves into review: every
    /// role a beat counts on, as the orchestrator's is not.
    pub fn of(handle: &str, tasks: &[(String, i64, Vec<Line>)]) -> History {
        let into_review = format!("{}review", crate::stages::ARROW);
        let mut history = History::default();
        for (slug, priority, lines) in tasks {
            let replay = crate::stages::roles::replay(lines);
            let reserved = crate::stages::roles::reservations(lines);
            history.held.extend(
                (replay.spans.into_iter().chain(reserved))
                    .filter(|span| span.by == handle && span.role != "orchestrator")
                    .map(|span| Held {
                        slug: slug.clone(),
                        role: span.role,
                        from: span.from,
                        to: span.to,
                        priority: *priority,
                    }),
            );
            let moves = lines.iter().filter(|line| {
                line.kind == "system"
                    && line.text.contains(crate::stages::MOVED)
                    && line.text.ends_with(&into_review)
            });
            history
                .reviews
                .insert(slug.clone(), moves.map(|line| line.ts).collect());
        }
        history
    }

    /// The role and task held at `at`, as a beat picks one; none: it held no task.
    fn holding(&self, at: f64) -> Option<&Held> {
        (self.held.iter())
            .filter(|held| held.holds(at))
            .min_by(|a, b| {
                (rank(&a.role), a.priority, &a.slug).cmp(&(rank(&b.role), b.priority, &b.slug))
            })
    }

    /// `slug`'s round at `at`: 1 and its moves into review before then.
    fn round(&self, slug: &str, at: f64) -> i64 {
        let before = self.reviews.get(slug).map_or(0, |moves| {
            moves.iter().filter(|moved| **moved <= at).count()
        });
        1 + i64::try_from(before).unwrap_or(i64::MAX - 1)
    }

    /// A stretch in which the handle held another task than `slug`, a reservation included,
    /// between `since` and `until`.
    pub fn other_held(&self, slug: &str, since: f64, until: f64) -> Option<&Held> {
        (self.held.iter()).find(|held| held.slug != slug && held.meets(since, until))
    }

    /// A stretch in which the handle held any task, a reservation included, between `since` and
    /// `until`.
    pub fn held_any(&self, since: f64, until: f64) -> Option<&Held> {
        (self.held.iter()).find(|held| held.meets(since, until))
    }

    /// The role the handle held on `slug` last, if any: a reservation only where it held no other.
    pub fn last_role_on(&self, slug: &str) -> Option<&str> {
        let on = |held: &&Held| held.slug == slug;
        let worked = self
            .held
            .iter()
            .filter(on)
            .any(|held| held.role != "reserved");
        (self.held.iter())
            .filter(on)
            .filter(|held| !worked || held.role != "reserved")
            .max_by(|a, b| a.from.total_cmp(&b.from))
            .map(|held| held.role.as_str())
    }
}

/// A stretch given by hand: the calls the handle made from `since` until `until` while it held no
/// task count on `slug`, in `role`.
#[derive(Debug, Clone, PartialEq)]
pub struct ByHand {
    pub slug: String,
    pub role: String,
    pub since: f64,
    pub until: f64,
}

impl ByHand {
    fn covers(&self, at: f64) -> bool {
        self.since <= at && at <= self.until
    }
}

/// A row a re-read adds to, or moves to from the handle's tokens on no task: its task, role,
/// round, model and speed.
pub type Key = (String, String, i64, String, String);

/// What a re-read gives one row: its tokens, and when the first and the last of its calls were
/// made.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Sum {
    pub tokens: Tokens,
    pub first: f64,
    pub last: f64,
}

impl Sum {
    fn add(&mut self, at: f64, tokens: &Tokens) {
        if self.tokens.calls == 0 && self.tokens.total() == 0 {
            (self.first, self.last) = (at, at);
        }
        self.first = self.first.min(at);
        self.last = self.last.max(at);
        self.tokens.add(tokens);
    }
}

/// What a task gained by a re-read, as its line on the thread says it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Told {
    /// Counted by the threads: made while the handle held it.
    pub thread: Tokens,
    /// Counted by hand: made in the stretch given by hand, while it held no task.
    pub by_hand: Tokens,
    /// Of what was counted by hand, what the beats had counted on the handle with no task.
    pub moved: Tokens,
    /// Made in the stretch given by hand and counted by beats that did not say where, which the
    /// re-read cannot show were counted on no task: left where they are.
    pub left: Tokens,
}

/// Whose calls a re-read reads: the handle's, in its kind; `bound`, of a key bound to the handle
/// itself, as a key read from a ledger kept before ledgers said where its beats counted must be
/// for its calls to move ([`Counted::place`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Whose<'a> {
    pub handle: &'a str,
    pub kind: &'a str,
    pub bound: bool,
}

/// A row moved to: its key, and the role of the row on no task it moves from.
pub type Moved = (Key, String);

/// Where a call stands in the day files: the first second of the hour it was made in (seconds since
/// the epoch), its role, model and speed.
pub type Hour = (i64, String, String, String);

/// Where a moved call stands in the day files: the millisecond it was made in (since the epoch),
/// the role it was counted in, its model and speed. Finer than its hour, as the day files take out
/// of their hours only a call made before the last roll-up's read ([`crate::reports::reread`]).
pub type Made = (i64, String, String, String);

/// What a re-read changed of the tokens by role, model and speed: what it `added` to the role a
/// call counts in now (one no beat counted, or one moved), by the hour each was made in, and what
/// it `taken` from the role a moved call was counted in before, by the millisecond.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Hours {
    pub added: BTreeMap<Hour, Tokens>,
    pub taken: BTreeMap<Made, Tokens>,
}

impl Hours {
    /// `other`'s added to these.
    pub fn with(&mut self, other: &Hours) {
        for (mine, theirs) in [
            (&mut self.added, &other.added),
            (&mut self.taken, &other.taken),
        ] {
            for (key, tokens) in theirs {
                mine.entry(key.clone()).or_default().add(tokens);
            }
        }
    }

    /// The millisecond `at` falls in, and the role, model and speed.
    fn made(at: f64, role: &str, spent: &Spent) -> Made {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a millisecond since the epoch is far inside an i64"
        )]
        let ms = (at * 1000.0).floor() as i64;
        (
            ms,
            role.to_string(),
            spent.model.clone(),
            spent.speed.clone(),
        )
    }

    fn of(at: f64, role: &str, spent: &Spent) -> Hour {
        use crate::reports::HOUR;
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a second since the epoch is far inside an i64"
        )]
        let start = ((at / HOUR).floor() * HOUR) as i64;
        (
            start,
            role.to_string(),
            spent.model.clone(),
            spent.speed.clone(),
        )
    }
}

/// Where a re-read puts what it found: each row's gain, what moves from the handle's tokens on no
/// task, what each task gained, and all of it by the hour each call was made in.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Counted {
    pub add: BTreeMap<Key, Sum>,
    pub moved: BTreeMap<Moved, Sum>,
    /// By task; no task is `""`.
    pub told: BTreeMap<String, Told>,
    pub hours: Hours,
}

impl Counted {
    /// One call a re-read found, by where its ledger says it was counted, and where it counts now
    /// ([`On`]), none where it stays:
    /// - counted by no beat: on the task the handle held when it was made, else in the stretch
    ///   given by hand on its task, else on no task in the handle's kind ([`Counted::fresh`]);
    /// - counted on the handle with no task, made in the stretch given by hand: moved to the
    ///   stretch's task, from the role it was counted in;
    /// - counted by beats that did not say where (a ledger kept before ledgers said it), made in
    ///   the stretch: moved, from the handle's kind, where the key is bound to the handle and the
    ///   handle held nothing, no reservation either, from the call until the last of those beats,
    ///   as then each beat that could have counted it counted it on the handle with no task;
    ///   else left where it is, and said ([`Told::left`]);
    /// - any other stays where it is: on a task, or another handle's.
    pub fn place(
        &mut self,
        history: &History,
        by_hand: Option<&ByHand>,
        whose: &Whose,
        read: &Read,
    ) -> Option<On> {
        let call = &read.call;
        let hand = by_hand.filter(|hand| hand.covers(call.at));
        match (&read.was, hand) {
            (Was::Fresh, _) => Some(self.fresh(history, by_hand, whose, call)),
            (Was::On(on), Some(hand)) if on.handle == whose.handle && on.slug.is_empty() => {
                Some(self.moved(history, hand, whose.handle, &on.role, call))
            }
            (Was::Unrecorded(before), Some(hand)) => {
                if whose.bound && history.held_any(call.at, *before).is_none() {
                    Some(self.moved(history, hand, whose.handle, whose.kind, call))
                } else {
                    let told = self.told.entry(hand.slug.clone()).or_default();
                    told.left.add(&call.spent.tokens);
                    None
                }
            }
            _ => None,
        }
    }

    /// A call no beat counted: on the task held when it was made, else in the stretch given by
    /// hand on its task, else on no task in the handle's kind.
    fn fresh(
        &mut self,
        history: &History,
        by_hand: Option<&ByHand>,
        whose: &Whose,
        call: &Call,
    ) -> On {
        let (slug, role, by_hand) = if let Some(held) = history.holding(call.at) {
            (held.slug.as_str(), held.role.as_str(), false)
        } else if let Some(hand) = by_hand.filter(|hand| hand.covers(call.at)) {
            (hand.slug.as_str(), hand.role.as_str(), true)
        } else {
            ("", whose.kind, false)
        };
        let round = if slug.is_empty() {
            0
        } else {
            history.round(slug, call.at)
        };
        let key = key(slug, role, round, &call.spent);
        self.add
            .entry(key)
            .or_default()
            .add(call.at, &call.spent.tokens);
        (self.hours.added)
            .entry(Hours::of(call.at, role, &call.spent))
            .or_default()
            .add(&call.spent.tokens);
        let told = self.told.entry(slug.to_string()).or_default();
        if by_hand {
            told.by_hand.add(&call.spent.tokens);
        } else {
            told.thread.add(&call.spent.tokens);
        }
        On {
            handle: whose.handle.to_string(),
            slug: slug.to_string(),
            role: role.to_string(),
        }
    }

    /// A call the beats counted on `handle` with no task in `from`, moved to the stretch's task.
    fn moved(
        &mut self,
        history: &History,
        hand: &ByHand,
        handle: &str,
        from: &str,
        call: &Call,
    ) -> On {
        let round = history.round(&hand.slug, call.at);
        let key = key(&hand.slug, &hand.role, round, &call.spent);
        self.moved
            .entry((key, from.to_string()))
            .or_default()
            .add(call.at, &call.spent.tokens);
        (self.hours.added)
            .entry(Hours::of(call.at, &hand.role, &call.spent))
            .or_default()
            .add(&call.spent.tokens);
        (self.hours.taken)
            .entry(Hours::made(call.at, from, &call.spent))
            .or_default()
            .add(&call.spent.tokens);
        let told = self.told.entry(hand.slug.clone()).or_default();
        told.by_hand.add(&call.spent.tokens);
        told.moved.add(&call.spent.tokens);
        On {
            handle: handle.to_string(),
            slug: hand.slug.clone(),
            role: hand.role.clone(),
        }
    }

    /// What each task gained, `other`'s added to this one's.
    pub fn told_with(told: &mut BTreeMap<String, Told>, other: &BTreeMap<String, Told>) {
        for (slug, gained) in other {
            let all = told.entry(slug.clone()).or_default();
            all.thread.add(&gained.thread);
            all.by_hand.add(&gained.by_hand);
            all.moved.add(&gained.moved);
            all.left.add(&gained.left);
        }
    }
}

fn key(slug: &str, role: &str, round: i64, spent: &Spent) -> Key {
    (
        slug.to_string(),
        role.to_string(),
        round,
        spent.model.clone(),
        spent.speed.clone(),
    )
}

/// `text` as seconds since the epoch: a number of them, or a time as RFC 3339 writes it
/// (`2026-12-01T13:12:36Z`, `2026-12-01T10:12:36.250-03:00`; a space for the `T`). None for anything
/// else, a field out of its range among them.
pub fn seconds(text: &str) -> Option<f64> {
    let text = text.trim();
    if let Ok(n) = text.parse::<f64>() {
        return n.is_finite().then_some(n);
    }
    let b = text.as_bytes();
    let digits = |from: usize, to: usize| -> Option<i64> {
        let part = text.get(from..to)?;
        part.bytes()
            .all(|c| c.is_ascii_digit())
            .then(|| part.parse().ok())?
    };
    if b.len() < 20 || b[4] != b'-' || b[7] != b'-' || !matches!(b[10], b'T' | b't' | b' ') {
        return None;
    }
    if b[13] != b':' || b[16] != b':' {
        return None;
    }
    let (year, month, day) = (digits(0, 4)?, digits(5, 7)?, digits(8, 10)?);
    let (hour, minute, second) = (digits(11, 13)?, digits(14, 16)?, digits(17, 19)?);
    let mut at = 19;
    let mut fraction = 0.0;
    if b.get(at) == Some(&b'.') {
        let end = (at + 1..b.len())
            .find(|i| !b[*i].is_ascii_digit())
            .unwrap_or(b.len());
        fraction = text.get(at..end)?.parse::<f64>().ok()?;
        at = end;
    }
    let offset = match text.get(at..)? {
        "Z" | "z" => 0,
        zone if zone.len() == 6 && matches!(zone.as_bytes()[0], b'+' | b'-') => {
            if zone.as_bytes()[3] != b':' {
                return None;
            }
            let (h, m) = (digits(at + 1, at + 3)?, digits(at + 4, at + 6)?);
            if h > 23 || m > 59 {
                return None;
            }
            let sign = if zone.starts_with('-') { -1 } else { 1 };
            sign * (h * 3600 + m * 60)
        }
        _ => return None,
    };
    let days_in = |month: i64| match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    if !(1..=12).contains(&month) || day < 1 || day > days_in(month) {
        return None;
    }
    if hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    let whole = days(year, month, day) * 86_400 + hour * 3600 + minute * 60 + second - offset;
    #[expect(
        clippy::cast_precision_loss,
        reason = "seconds since the epoch of any time a transcript holds"
    )]
    Some(whole as f64 + fraction)
}

/// The days from 1970-01-01 to the proleptic Gregorian date (Howard Hinnant's `days_from_civil`).
fn days(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let yoe = year - era * 400;
    let doy = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// `at`, seconds since the epoch, as a thread line says a time: its UTC second,
/// `2026-12-01T13:12:36Z`.
pub fn utc(at: f64) -> String {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a time in seconds is far inside i64"
    )]
    let second = at.floor() as i64;
    let day = second.rem_euclid(86_400);
    format!(
        "{}T{:02}:{:02}:{:02}Z",
        symphony_api::run_day(at),
        day / 3600,
        day % 3600 / 60,
        day % 60
    )
}

#[cfg(test)]
#[path = "reread_tests.rs"]
mod tests;
