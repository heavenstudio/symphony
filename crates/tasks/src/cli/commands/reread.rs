//! `reread SESSION [--on SLUG --since WHEN [--until WHEN]] [--dry-run]`: a Claude Code session's
//! calls that no beat handed the board, counted once by hand ([`crate::usage::reread`]). Never run
//! by a beat: it reads every transcript of the session, which a beat must not. A dry run reads all
//! of it and says what it would count, writing nothing and moving no ledger.
//!
//! The session is named by its id, the key its beats were bound by; its own transcript is the one
//! its ledger names, so only a session whose beats read it here can be re-read, and nothing of
//! another project's folders is. Its handle is the one the key was bound to. Each of its
//! transcripts ([`transcript::of_session`]) but those of a subagent bound to another handle, left
//! or not, whose calls are that handle's ([`Store::bound_keys`]), is read from its ledger
//! ([`Reread`]), [`BATCH`] at a time. Each batch is written in one transaction with a line on each
//! task it counted on, by the actor, saying what it counted, of which session and from when (the
//! part, of how many, where there are more), and its ledgers then keep where each call counts now,
//! so a batch the board did not take is read again by the next re-read and none is counted twice.
//! A write refused stops the run, which says what the parts before it wrote.
//!
//! Where the board keeps day files ([`crate::reports::folder`]), each batch's calls are placed in
//! them, each in the hour it was made ([`crate::reports::reread`]), under their lock
//! ([`crate::reports::hold`]), which waits out a roll-up: the files are read and the calls placed,
//! the board takes the batch, and the files are written. A batch whose files cannot be read, or
//! whose lock cannot be taken, is not written to the board either, and the run stops there, as on
//! a write refused, so nothing is counted twice. Files that cannot be written once the board took
//! the batch are said: its calls may count twice in their hours. A dry run says what the files
//! would take.

use super::{Context, Stop};
use crate::Store;
use crate::reports::reread::{Placed, placing};
use crate::usage::reread::{ByHand, Counted, History, Hours, Told, Whose, seconds, utc};
use crate::usage::transcript::{self, On, Reread, Unread};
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
    let bound = store.bound_keys()?;
    let mut files: Vec<(String, PathBuf)> = transcript::of_session(&session);
    let mut met = Met::default();
    files.retain(|(agent, _)| {
        let theirs = agent != &key && bound.get(agent).is_some_and(|bound| *bound != handle);
        met.others += usize::from(theirs);
        !theirs
    });
    let mut told: BTreeMap<String, Told> = BTreeMap::new();
    // The day files, where the board keeps them: a folder no roll-up made holds none.
    let days = crate::reports::folder(c.env)
        .ok()
        .filter(|folder| folder.is_dir());
    let mut placed = Placed::default();
    let mut unplaced: Vec<String> = Vec::new();
    let mut every = Hours::default();
    let batches: Vec<&[(String, PathBuf)]> = files.chunks(BATCH).collect();
    for (at, batch) in batches.iter().enumerate() {
        let mut held = Vec::new();
        let mut counted = Counted::default();
        for (agent, path) in *batch {
            match Reread::open(&folder, agent, path, by_hand.is_some()) {
                Ok(one) => {
                    met.read += 1;
                    met.bytes += std::fs::metadata(path).map_or(0, |m| m.len());
                    let whose = Whose {
                        handle: &handle,
                        kind: &read.kind,
                        bound: bound.get(agent) == Some(&handle),
                    };
                    let placed: Vec<Option<On>> = (one.reads.iter())
                        .map(|found| counted.place(&history, by_hand.as_ref(), &whose, found))
                        .collect();
                    held.push((one, placed));
                }
                Err(Unread::Busy) => met.busy += 1,
                Err(Unread::Ledger) => met.ledgers += 1,
                Err(Unread::Transcript) => met.gone += 1,
            }
        }
        let part = (batches.len() > 1).then_some((at + 1, batches.len()));
        let lines = lines(&actor, &key, &handle, &counted.told, by_hand.as_ref(), part);
        let written = if dry {
            every.with(&counted.hours);
            Ok(())
        } else {
            // Under the day files' lock, so no roll-up reads the board between this write and the
            // files'; placed before the board takes the part, which it does not where they cannot.
            let files = days.as_deref().map(|folder| -> Result<_, String> {
                let lock = crate::reports::hold(folder)?;
                Ok((
                    folder,
                    lock,
                    placing(folder, c.clock.now(), &counted.hours)?,
                ))
            });
            match files.transpose() {
                Err(why) => Err(format!(
                    "the day files could not take this part ({why}), so the board did not either"
                )),
                Ok(files) => {
                    let written =
                        (store.record_reread(&actor, &handle, &counted, &lines, on.as_deref()))
                            .map_err(|error| error.to_string());
                    if let (Ok(()), Some((folder, _, placing))) = (&written, &files) {
                        match placing.write(folder) {
                            Ok(()) => placed.with(&placing.placed),
                            Err(why) => unplaced.push(why),
                        }
                    }
                    drop(files);
                    written
                }
            }
        };
        let taken = written.is_ok() && !dry;
        for (one, placed) in held {
            one.close(taken.then_some(&placed[..]));
        }
        if let Err(error) = written {
            let done = said(&key, &handle, &told, &met, by_hand.as_ref());
            return Err(Stop::Refused(format!(
                "{error}\nwritten before it stopped, each part with its line on the thread: {done}"
            )));
        }
        Counted::told_with(&mut told, &counted.told);
    }
    let mut out = said(&key, &handle, &told, &met, by_hand.as_ref());
    if dry && let Some(folder) = days.as_deref() {
        match placing(folder, c.clock.now(), &every) {
            Ok(would) => placed = would.placed,
            Err(why) => unplaced.push(why),
        }
    }
    out.push_str(&in_days(&placed, &unplaced, dry));
    if dry {
        out.push_str("\n  a dry run: nothing written, no ledger moved, no line posted");
    }
    c.say(&out);
    Ok(())
}

/// What the day files took of the calls, as the command says it: those put in their hours, those
/// taken from the hours that held them before, and those left to the next roll-up; then the files
/// a dry run could not read, or a run could not write once the board took a part. Nothing where
/// they took and left none.
fn in_days(placed: &Placed, unplaced: &[String], dry: bool) -> String {
    let (put, take) = if dry {
        ("would put", "would take")
    } else {
        ("put", "took")
    };
    let held = "from the hours and roles that held them before";
    let mut parts = Vec::new();
    match (placed.placed.calls > 0, placed.taken.calls > 0) {
        (true, true) => parts.push(format!(
            "{put} {} in the hours they were made, taking {} {held}",
            worth(&placed.placed),
            worth(&placed.taken)
        )),
        (true, false) => parts.push(format!(
            "{put} {} in the hours they were made",
            worth(&placed.placed)
        )),
        (false, true) => parts.push(format!("{take} {} {held}", worth(&placed.taken))),
        (false, false) => {}
    }
    if placed.left.calls > 0 {
        parts.push(format!(
            "{} made in hours no day file holds, left to the next roll-up",
            worth(&placed.left)
        ));
    }
    let mut out = if parts.is_empty() {
        String::new()
    } else {
        format!("\n  the day files: {}", parts.join("; "))
    };
    for why in unplaced {
        out.push_str(&if dry {
            format!(
                "\n  the day files could not be read ({why}): a run would stop before the board \
                 takes anything"
            )
        } else {
            format!(
                "\n  the day files could not be written once the board took a part ({why}): its \
                 calls may count twice in their hours"
            )
        });
    }
    out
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
        let held = if other.role == "reserved" {
            format!("a reservation on {}", other.slug)
        } else {
            format!("{} as its {}", other.slug, other.role)
        };
        return Err(Stop::Refused(format!(
            "the session held {held} from {}{}: a stretch counted by hand is one in which it held \
             no other task",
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

/// The line each task one part of the re-read counted on gets, by the actor: the part, of how
/// many, where there are more.
fn lines(
    actor: &str,
    key: &str,
    handle: &str,
    told: &BTreeMap<String, Told>,
    by_hand: Option<&ByHand>,
    part: Option<(usize, usize)>,
) -> Vec<(String, String)> {
    let part = part.map_or_else(String::new, |(at, of)| format!(" (part {at} of {of})"));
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
            if told.left.calls > 0 {
                parts.push(format!(
                    "{} made then left where beats counted them before they said where",
                    worth(&told.left)
                ));
            }
        }
        if !parts.is_empty() {
            lines.push((
                slug.clone(),
                format!(
                    "{actor} re-read the transcripts of {handle}'s session {key}{part}: {}",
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
            if told.left.calls > 0 {
                out.push_str(&format!(
                    "; {} of the stretch left where beats counted them before ledgers said where",
                    worth(&told.left)
                ));
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn calls(n: u64) -> Tokens {
        Tokens {
            input: 1000 * n,
            calls: n,
            ..Tokens::default()
        }
    }

    fn placed(placed: u64, taken: u64, left: u64) -> Placed {
        Placed {
            placed: calls(placed),
            taken: calls(taken),
            left: calls(left),
        }
    }

    #[test]
    fn the_day_files_line_names_only_what_they_took_and_left() {
        let none: &[String] = &[];
        assert_eq!(in_days(&placed(0, 0, 0), none, false), "");
        assert_eq!(
            in_days(&placed(2, 1, 0), none, false),
            "\n  the day files: put 2 calls, 2k tokens in the hours they were made, taking 1 call, \
             1k tokens from the hours and roles that held them before"
        );
        assert_eq!(
            in_days(&placed(2, 0, 3), none, true),
            "\n  the day files: would put 2 calls, 2k tokens in the hours they were made; 3 calls, \
             3k tokens made in hours no day file holds, left to the next roll-up"
        );
        assert_eq!(
            in_days(&placed(0, 1, 2), none, false),
            "\n  the day files: took 1 call, 1k tokens from the hours and roles that held them \
             before; 2 calls, 2k tokens made in hours no day file holds, left to the next roll-up"
        );
        assert_eq!(
            in_days(&placed(0, 1, 0), none, true),
            "\n  the day files: would take 1 call, 1k tokens from the hours and roles that held \
             them before"
        );
    }

    #[test]
    fn files_a_dry_run_could_not_read_or_a_run_could_not_write_are_said_after_what_they_took() {
        let why = [
            "r/2026-12-02.json: EOF".to_string(),
            "r/2026-12-01.json: denied".into(),
        ];
        assert_eq!(
            in_days(&placed(0, 0, 0), &why[..1], true),
            "\n  the day files could not be read (r/2026-12-02.json: EOF): a run would stop before \
             the board takes anything"
        );
        let unwritten = "\n  the day files could not be written once the board took a part \
                         (r/2026-12-02.json: EOF): its calls may count twice in their hours\n  the \
                         day files could not be written once the board took a part \
                         (r/2026-12-01.json: denied): its calls may count twice in their hours";
        assert_eq!(in_days(&placed(0, 0, 0), &why, false), unwritten);
        assert_eq!(
            in_days(&placed(1, 0, 0), &why, false),
            format!(
                "\n  the day files: put 1 call, 1k tokens in the hours they were made{unwritten}"
            )
        );
    }
}
