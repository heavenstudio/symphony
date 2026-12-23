//! `wait`: what a callback would push the session, printed on its own output once there is any
//! ([`Store::collect_callbacks`]), so a session with no channel runs it as a background command
//! and runs it again when it exits. A look reads the whole board, so it is made only when a poll,
//! one indexed read ([`Store::news`]), finds a change the session could hear of; and at least every
//! [`LOOK_SECONDS`] by a session that hears of what changes with time alone (a child going quiet, a
//! PULL falling due: [`News::watches`]), every [`IDLE_LOOK_SECONDS`] by any other. Waiting is the
//! session's sign of life, as a monitor's is: it beats for it every [`BEAT_SECONDS`], so an
//! orchestrator waiting on its board is not called stale for it. Each look gives the open tasks no
//! orchestrator holds, once the waiting orchestrator has been live past the first live line
//! ([`Store::give_if_due`]), and its GIVEN line is then what the look prints.

use super::{Context, Stop};
use crate::Store;
use crate::store::News;

/// How long it waits between polls.
const POLL_SECONDS: f64 = 2.0;
/// The longest a session that hears of what time changes goes without a look, and any session whose
/// last look another dispatcher's lease kept from it.
const LOOK_SECONDS: f64 = 15.0;
/// The longest any other session goes without a look, should a poll miss what it could hear.
const IDLE_LOOK_SECONDS: f64 = 300.0;
/// How often it beats for the session: the monitor's beat.
const BEAT_SECONDS: f64 = 20.0;

/// The last look: when it was made, the poll it answered or, since, the newest that found nothing,
/// and whether it reached the session.
struct Look {
    at: f64,
    news: News,
    reached: bool,
}

impl Look {
    /// Whether `news`, a poll at `now`, asks for another.
    fn over(&self, news: &News, now: f64) -> bool {
        let longest = match news.watches() || !self.reached {
            true => LOOK_SECONDS,
            false => IDLE_LOOK_SECONDS,
        };
        news.since(&self.news) || now - self.at >= longest
    }
}

pub(super) fn run(store: &Store, c: &mut Context) -> Result<(), Stop> {
    let me = c.actor()?;
    let p = c.parsed;
    let timeout = p.get("timeout").map(|_| p.float("timeout", 0.0));
    if timeout.is_some_and(|seconds| !seconds.is_finite() || seconds < 0.0) {
        return Err(Stop::Refused(
            "--timeout is a number of seconds, 0 or more".into(),
        ));
    }
    let started = store.now();
    let mut last: Option<Look> = None;
    let mut beat: Option<f64> = None;
    loop {
        if beat.is_none_or(|at| store.now() - at >= BEAT_SECONDS) {
            store.touch(&me)?;
            beat = Some(store.now());
        }
        // Read before the look it asks for: what is written meanwhile is news to the next poll.
        let news = store.news(&me, last.as_ref().map(|look| &look.news))?;
        match &mut last {
            Some(look) if !look.over(&news, store.now()) => look.news = news,
            _ => {
                // Each text printed whole and flushed before the look records it delivered.
                let out = &mut *c.out;
                let mut print = |text: &str| writeln!(out, "{text}").and_then(|()| out.flush());
                let (printed, reached) = store.collect_callbacks(&me, c.env, &mut print)?;
                if printed > 0 {
                    return Ok(());
                }
                let at = store.now();
                last = Some(Look { at, news, reached });
            }
        }
        let waited = store.now() - started;
        if let Some(timeout) = timeout
            && waited >= timeout
        {
            c.say(&format!("WAIT nothing changed in {timeout} s"));
            return Ok(());
        }
        let step = timeout.map_or(POLL_SECONDS, |timeout| POLL_SECONDS.min(timeout - waited));
        c.clock.wait(step, &mut *c.input, &mut *c.err);
    }
}
