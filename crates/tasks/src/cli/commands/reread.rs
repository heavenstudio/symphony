//! `reread SESSION [--on SLUG --since WHEN [--until WHEN]] [--dry-run]`: a Claude Code session's
//! calls that no beat handed the board, counted once by hand ([`crate::usage::reread`]). Never run
//! by a beat: it reads every transcript of the session, which a beat must not. A dry run reads all
//! of it and says what it would count, writing nothing and moving no ledger.
//!
//! The session is named by its id, the key its beats were bound by; its own transcript is the one
//! its ledger names, so only a session whose beats read it here can be re-read, and nothing of
//! another project's folders is. Its handle is the one the key was bound to. Each of its
//! transcripts ([`transcript::of_session`]) but those of a subagent bound to another handle, whose
//! calls are that handle's, is read from its ledger ([`Reread`]), [`BATCH`] at a time, each batch
//! written in one transaction and its ledgers moved to their ends after it, so a batch the board
//! did not take is read again by the next re-read and none is counted twice. The last batch's
//! write also puts a line on each task it counted on, by the actor, saying what it counted, of
//! which session and from when.

use super::{Context, Stop};
use crate::Store;
use crate::usage::reread::{ByHand, Counted, History, Told, seconds, utc};
use crate::usage::transcript::{self, Reread, Unread};
use crate::usage::{Tokens, amount};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// How many transcripts one write takes: their ledgers' locks are held until it is written.
pub const BATCH: usize = 64;

/// What the re-read met, beside what it counted.
#[derive(Debug, Default)]
struct Met {
    read: usize,
    bytes: u64,
    others: usize,
    busy: usize,
    ledgers: usize,
    gone: usize,
}

pub(super) fn reread(store: &Store, c: &mut Context) -> Result<(), Stop> {
    let actor = c.actor()?;
    let key = c.arg("session");
    if !transcript::safe(&key) {
        return Err(Stop::Refused(format!(
            "{key:?} is no Claude Code session's id: letters, digits, - and _"
        )));
    }
    let on = c.parsed.get("on").map(str::to_string);
    let when = |name: &str| -> Result<Option<f64>, Stop> {
        c.parsed
            .get(name)
            .map(|text| {
                seconds(text).ok_or_else(|| {
                    Stop::Refused(format!(
                        "--{name} {text}: a time as 2026-12-01T13:12:36Z (an offset in place of Z \
                         is read) or seconds since the epoch"
                    ))
                })
            })
            .transpose()
    };
    let (since, until) = (when("since")?, when("until")?);
    if on.is_some() != since.is_some() || (until.is_some() && on.is_none()) {
        return Err(Stop::Refused(
            "--on SLUG and --since WHEN come together (--until WHEN with them): a stretch counted \
             by hand names its task and when it began"
                .into(),
        ));
    }
    let folder = super::super::beat::usage_folder(c.env, &c.env.cwd).ok_or_else(|| {
        Stop::Refused("this board reads no transcript: no usage folder (TASKS_USAGE)".into())
    })?;
    let session = transcript::kept_transcript(&folder, &key).ok_or_else(|| {
        Stop::Refused(format!(
            "no beat of session {key} read its transcript here ({}): only a session the board's \
             beats read is re-read",
            folder.display()
        ))
    })?;
    let handle = store.handle_of_key(&key)?.ok_or_else(|| {
        Stop::Refused(format!(
            "no session on the board was ever bound to {key}: its calls have no handle to count on"
        ))
    })?;
    let read = store.reread_history(&handle, on.as_deref())?;
    let history = History::of(&handle, &read.tasks);
    let now = c.clock.now();
    let by_hand = match (&on, since) {
        (Some(slug), Some(since)) => Some(by_hand(&history, &read, slug, since, until, now)?),
        _ => None,
    };
    let dry = c.parsed.flag("dry_run");
    if let Some(slug) = on.as_ref().filter(|_| !dry) {
        let task = store.get(slug)?;
        let orchestrates =
            (task.roles.iter()).any(|role| role.handle == actor && role.role == "orchestrator");
        if !orchestrates {
            return Err(Stop::Refused(format!(
                "{actor} does not orchestrate {slug}: a stretch is counted on a task by hand by \
                 its orchestrator"
            )));
        }
    }
    let others: BTreeMap<String, String> = (store.bound_agents()?.into_iter())
        .filter(|(bound, _)| *bound != handle)
        .map(|(bound, agent)| (agent, bound))
        .collect();
    let mut files: Vec<(String, PathBuf)> = transcript::of_session(&session);
    let mut met = Met::default();
    files.retain(|(agent, _)| {
        let theirs = others.contains_key(agent);
        met.others += usize::from(theirs);
        !theirs
    });
    let mut told: BTreeMap<String, Told> = BTreeMap::new();
    let batches: Vec<&[(String, PathBuf)]> = files.chunks(BATCH).collect();
    for (at, batch) in batches.iter().enumerate() {
        let mut held = Vec::new();
        let mut counted = Counted::default();
        for (agent, path) in *batch {
            match Reread::open(&folder, agent, path, by_hand.is_some()) {
                Ok(one) => {
                    met.read += 1;
                    met.bytes += std::fs::metadata(path).map_or(0, |m| m.len());
                    for call in one.fresh.iter().chain(&one.waiting) {
                        counted.fresh(&history, by_hand.as_ref(), &read.kind, call);
                    }
                    for call in &one.counted {
                        counted.counted(&history, by_hand.as_ref(), call);
                    }
                    held.push(one);
                }
                Err(Unread::Busy) => met.busy += 1,
                Err(Unread::Ledger) => met.ledgers += 1,
                Err(Unread::Transcript) => met.gone += 1,
            }
        }
        for (slug, gained) in &counted.told {
            let all = told.entry(slug.clone()).or_default();
            all.thread.add(&gained.thread);
            all.by_hand.add(&gained.by_hand);
            all.moved.add(&gained.moved);
        }
        let lines = if at + 1 == batches.len() {
            lines(&actor, &key, &handle, &told, by_hand.as_ref())
        } else {
            Vec::new()
        };
        let written = if dry {
            Ok(())
        } else {
            store.record_reread(&actor, &handle, &read.kind, &counted, &lines, on.as_deref())
        };
        let taken = written.is_ok() && !dry;
        for one in held {
            one.close(taken);
        }
        written?;
    }
    let mut out = said(&key, &handle, &told, &met, by_hand.as_ref());
    if dry {
        out.push_str("\n  a dry run: nothing written, no ledger moved, no line posted");
    }
    c.say(&out);
    Ok(())
}

/// The stretch given by hand, checked against the threads: refused when it ends before it begins
/// or meets a stretch in which the handle held another task. Its role is the one the handle held on
/// `slug` last, else its kind.
fn by_hand(
    history: &History,
    read: &crate::store::RereadHistory,
    slug: &str,
    since: f64,
    until: Option<f64>,
    now: f64,
) -> Result<ByHand, Stop> {
    let until = until.unwrap_or(now);
    if until < since {
        return Err(Stop::Refused(format!(
            "--until {} is before --since {}",
            utc(until),
            utc(since)
        )));
    }
    if let Some(other) = history.other_held(slug, since, until) {
        return Err(Stop::Refused(format!(
            "the session held {} as its {} from {}{}: a stretch counted by hand is one in which it \
             held no other task",
            other.slug,
            other.role,
            utc(other.from),
            other
                .to
                .map_or_else(String::new, |to| format!(" to {}", utc(to)))
        )));
    }
    let role = history.last_role_on(slug).unwrap_or(&read.kind);
    Ok(ByHand {
        slug: slug.to_string(),
        role: role.to_string(),
        since,
        until,
    })
}

/// `tokens` in a line: `N calls, T tokens`.
fn worth(tokens: &Tokens) -> String {
    format!(
        "{} call{}, {} tokens",
        tokens.calls,
        if tokens.calls == 1 { "" } else { "s" },
        amount(tokens.total())
    )
}

/// The line each task the re-read counted on gets, by the actor.
fn lines(
    actor: &str,
    key: &str,
    handle: &str,
    told: &BTreeMap<String, Told>,
    by_hand: Option<&ByHand>,
) -> Vec<(String, String)> {
    let mut lines = Vec::new();
    for (slug, told) in told.iter().filter(|(slug, _)| !slug.is_empty()) {
        let mut parts = Vec::new();
        if told.thread.calls > 0 {
            parts.push(format!(
                "{} that no beat had counted, made while {handle} held this task",
                worth(&told.thread)
            ));
        }
        if let Some(hand) = by_hand.filter(|hand| hand.slug == *slug && told.by_hand.calls > 0) {
            parts.push(format!(
                "{} made from {} to {} while it held no task, counted here by hand as {} ({} of \
                 them moved from {handle}'s tokens on no task)",
                worth(&told.by_hand),
                utc(hand.since),
                utc(hand.until),
                hand.role,
                told.moved.calls
            ));
        }
        if !parts.is_empty() {
            lines.push((
                slug.clone(),
                format!(
                    "{actor} re-read the transcripts of {handle}'s session {key}: {}",
                    parts.join("; and ")
                ),
            ));
        }
    }
    lines
}

/// What the command prints: what it read, and what each task gained.
fn said(
    key: &str,
    handle: &str,
    told: &BTreeMap<String, Told>,
    met: &Met,
    by_hand: Option<&ByHand>,
) -> String {
    let mut out = format!(
        "read {} transcript{} of {handle}'s session {key} ({}B)",
        met.read,
        if met.read == 1 { "" } else { "s" },
        amount(met.bytes)
    );
    for (slug, told) in told {
        let name = if slug.is_empty() { "no task" } else { slug };
        out.push_str(&format!(
            "\n  {name}: {} by the thread",
            worth(&told.thread)
        ));
        if by_hand.is_some_and(|hand| hand.slug == *slug) {
            out.push_str(&format!(
                ", {} by hand ({} moved from no task)",
                worth(&told.by_hand),
                worth(&told.moved)
            ));
        }
    }
    if told.is_empty() {
        out.push_str("\n  nothing that no beat had counted");
    }
    for (n, what) in [
        (
            met.others,
            "of a subagent bound to another handle, left to it",
        ),
        (met.busy, "whose ledger a beat held: re-read it again"),
        (
            met.ledgers,
            "whose ledger does not read: what it held is lost",
        ),
        (met.gone, "gone or unreadable"),
    ] {
        if n > 0 {
            out.push_str(&format!(
                "\n  {n} transcript{} {what}",
                if n == 1 { "" } else { "s" }
            ));
        }
    }
    out
}
