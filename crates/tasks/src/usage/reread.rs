//! Where a re-read counts each call it finds (`tasks reread SESSION`, `crates/tasks/src/cli/
//! commands/reread.rs`): a Claude Code session's calls that no beat handed the board (a workflow's
//! agents before their transcripts were found, a subagent's last answer, anything a beat missed),
//! read once by hand from each transcript's ledger ([`super::transcript::Reread`]).
//!
//! A call counts on the task the session's handle held when it was made, as the threads say it
//! ([`History`], from the claim, hand-over, release and closing lines `stages::roles` replays): an
//! open executor's role before a reviewer's, then by priority and slug, as a beat chooses; the
//! round is 1 and the moves into review that task's thread holds before the call. A call made
//! while it held none counts on no task, in the session's kind.
//!
//! Given by hand ([`ByHand`]: a task, from when, until when), a stretch in which the handle held no
//! task counts on that task instead, in the role it last held there (else its kind): what no beat
//! counted, and what the beats counted on the handle with no task, which moves from there
//! ([`Counted::counted`]). A stretch in which it held another task is refused
//! ([`History::other_held`]).

use super::transcript::Call;
use super::{Spent, Tokens};
use crate::stages::Line;
use std::collections::BTreeMap;

/// A role's rank as a beat ranks it: an executor's before a reviewer's.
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
    /// `handle`'s stretches in the executor's and reviewer's roles on each of `tasks` (slug,
    /// priority, the thread's lines), and each task's moves into review.
    pub fn of(handle: &str, tasks: &[(String, i64, Vec<Line>)]) -> History {
        let into_review = format!("{}review", crate::stages::ARROW);
        let mut history = History::default();
        for (slug, priority, lines) in tasks {
            let replay = crate::stages::roles::replay(lines);
            history.held.extend(
                (replay.spans.into_iter())
                    .filter(|span| span.by == handle && rank(&span.role) < 2)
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

    /// A stretch in which the handle held another task than `slug` between `since` and `until`.
    pub fn other_held(&self, slug: &str, since: f64, until: f64) -> Option<&Held> {
        (self.held.iter()).find(|held| held.slug != slug && held.meets(since, until))
    }

    /// The role the handle held on `slug` last, if any.
    pub fn last_role_on(&self, slug: &str) -> Option<&str> {
        (self.held.iter())
            .filter(|held| held.slug == slug)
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
}

/// Where a re-read puts what it found: each row's gain, what moves from the handle's tokens on no
/// task, and what each task gained.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Counted {
    pub add: BTreeMap<Key, Sum>,
    pub moved: BTreeMap<Key, Sum>,
    /// By task; no task is `""`.
    pub told: BTreeMap<String, Told>,
}

impl Counted {
    /// A call no beat counted: on the task held when it was made, else in the stretch given by
    /// hand on its task, else on no task in `kind`.
    pub fn fresh(&mut self, history: &History, by_hand: Option<&ByHand>, kind: &str, call: &Call) {
        let (slug, role, by_hand) = if let Some(held) = history.holding(call.at) {
            (held.slug.as_str(), held.role.as_str(), false)
        } else if let Some(hand) = by_hand.filter(|hand| hand.covers(call.at)) {
            (hand.slug.as_str(), hand.role.as_str(), true)
        } else {
            ("", kind, false)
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
        let told = self.told.entry(slug.to_string()).or_default();
        if by_hand {
            told.by_hand.add(&call.spent.tokens);
        } else {
            told.thread.add(&call.spent.tokens);
        }
    }

    /// A call a beat counted: made in the stretch given by hand while the handle held no task, it
    /// was counted on no task, and moves to the stretch's task; any other stays where it is.
    pub fn counted(&mut self, history: &History, by_hand: Option<&ByHand>, call: &Call) {
        let Some(hand) = by_hand.filter(|hand| hand.covers(call.at)) else {
            return;
        };
        if history.holding(call.at).is_some() {
            return;
        }
        let round = history.round(&hand.slug, call.at);
        let key = key(&hand.slug, &hand.role, round, &call.spent);
        self.moved
            .entry(key)
            .or_default()
            .add(call.at, &call.spent.tokens);
        let told = self.told.entry(hand.slug.clone()).or_default();
        told.by_hand.add(&call.spent.tokens);
        told.moved.add(&call.spent.tokens);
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
