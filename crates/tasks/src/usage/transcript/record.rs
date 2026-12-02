//! Where the beats counted what a key's ledger read, and a re-read's hold on a ledger.
//!
//! A ledger says, span by span of its transcript, where each beat that took its calls counted them
//! ([`On`]: the handle, the task, none for no task, and the role, as the board's beat answered it).
//! A span runs from the one before's end (or the transcript's start) to its own `to`, and holds the
//! calls whose first line ends in it; side by side spans on the same place are one. The calls a
//! beat read that nobody took yet (`pending`) begin at `pending_from`, after the last span. A
//! ledger kept before ledgers said this gets, at its first read since, one span to its offset whose
//! calls beats counted before its last write, where no record says ([`Was::Unrecorded`]).
//!
//! A re-read ([`Reread`]) reads every call of the transcript with where it was counted, or that it
//! was not ([`Was::Fresh`]), and keeps, when the board took what it counted, where each call stands
//! now, so a second re-read finds what the first counted or moved, and what it passed over.

use super::{FileLock, Kept, SEEN, Spent, found, safe, walk};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Where a beat, or a re-read, counted calls: on `handle`'s row of `slug` (empty: no task) in
/// `role`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct On {
    pub handle: String,
    pub slug: String,
    pub role: String,
}

/// A stretch of a ledger's transcript up to `to`, and where its calls were counted: `on` the
/// board, or by beats before `unrecorded` (seconds since the epoch) that said nowhere.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Span {
    to: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    on: Option<On>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    unrecorded: Option<f64>,
}

/// When a span that says neither where nor before when its calls were counted had them counted:
/// at any time, the furthest bound, so no hold since their making is passed over.
const ANY_TIME: f64 = f64::MAX;

impl Span {
    fn was(&self) -> Was {
        match (&self.on, self.unrecorded) {
            (Some(on), _) => Was::On(on.clone()),
            (None, Some(before)) => Was::Unrecorded(before),
            (None, None) => Was::Unrecorded(ANY_TIME),
        }
    }

    /// A span to `to` of calls counted as `was`; a fresh call kept is one counted at any time
    /// (none is: a re-read keeps where it put each).
    fn of(to: u64, was: &Was) -> Span {
        let (on, unrecorded) = match was {
            Was::On(on) => (Some(on.clone()), None),
            Was::Unrecorded(before) => (None, Some(*before)),
            Was::Fresh => (None, Some(ANY_TIME)),
        };
        Span { to, on, unrecorded }
    }
}

/// Where a call a re-read found was counted.
#[derive(Debug, Clone, PartialEq)]
pub enum Was {
    /// By no beat: it is the re-read's to count.
    Fresh,
    /// As its ledger recorded it.
    On(On),
    /// By a beat before this time (seconds since the epoch), in a ledger that did not say where.
    Unrecorded(f64),
}

/// The seconds since the epoch of `at`.
fn seconds(at: SystemTime) -> f64 {
    at.duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0.0, |at| at.as_secs_f64())
}

/// When the ledger `file` was last written, in seconds since the epoch; none when it cannot say.
pub(super) fn written(file: &Path) -> Option<f64> {
    fs::metadata(file)
        .and_then(|m| m.modified())
        .ok()
        .map(seconds)
}

impl Kept {
    /// Keep where its spans stand from here on: a ledger kept before ledgers said it gets one span
    /// to its offset whose calls beats counted before `before`, its last write; one read from its
    /// start, none.
    pub(super) fn recording(&mut self, before: f64) {
        if self.counted.is_none() {
            self.counted = Some(if self.offset == 0 {
                Vec::new()
            } else {
                vec![Span {
                    to: self.offset,
                    on: None,
                    unrecorded: Some(before),
                }]
            });
        }
    }

    /// Read again from the start (another transcript, or the same one shorter): no span, and no
    /// place the calls not taken begin.
    pub(super) fn restart(&mut self) {
        self.offset = 0;
        self.seen.clear();
        self.counted = Some(Vec::new());
        self.pending_from = None;
    }

    /// A beat closed: with no call read or waiting (`calls` false), the last span runs on to the
    /// offset; one the board took counts them all `on` it, those waiting with them; one it did not
    /// leaves them waiting from `from`, where the read began, unless some waited already.
    pub(super) fn closed(&mut self, from: u64, calls: bool, waited: bool, on: Option<On>) {
        let to = self.offset;
        let spans = self.counted.get_or_insert_with(Vec::new);
        match (calls, on) {
            (false, _) => {
                if let Some(last) = spans.last_mut() {
                    last.to = last.to.max(to);
                }
                self.pending_from = None;
            }
            (true, Some(on)) => {
                if waited && self.pending_from.is_none() {
                    // Kept before ledgers said where the calls not taken begin: some of those its
                    // first span holds are counted now, which that span then says.
                    let now = seconds(SystemTime::now());
                    for span in spans.iter_mut().filter(|span| span.on.is_none()) {
                        span.unrecorded = Some(now);
                    }
                }
                push(spans, to, &Was::On(on));
                self.pending_from = None;
            }
            (true, None) => {
                if !waited {
                    self.pending_from = Some(from);
                }
            }
        }
    }

    /// Where the call whose first line ends at `end` was counted, as the spans and the calls
    /// waiting say; none where neither says.
    fn was(&self, end: u64) -> Option<Was> {
        let spans = self.counted.as_deref().unwrap_or_default();
        if let Some(span) = spans.iter().find(|span| end <= span.to) {
            return Some(span.was());
        }
        self.pending_from
            .filter(|from| end > *from && end <= self.offset)
            .map(|_| Was::Fresh)
    }
}

/// `spans` with the calls up to `to` counted as `was`: the last span runs on to `to` where it says
/// the same.
fn push(spans: &mut Vec<Span>, to: u64, was: &Was) {
    match spans.last_mut() {
        Some(last) if last.was() == *was => last.to = last.to.max(to),
        _ => spans.push(Span::of(to, was)),
    }
}

/// One model call a re-read found ([`Reread`]): when it was made, its line's `timestamp` (seconds
/// since the epoch; a line with none, or none that reads, takes the call's before it in the same
/// transcript, the first the ledger's time), and its tokens.
#[derive(Debug, Clone, PartialEq)]
pub struct Call {
    pub at: f64,
    pub spent: Spent,
}

/// A call a re-read found, where it was counted, and where its first line ends.
#[derive(Debug, Clone, PartialEq)]
pub struct Read {
    pub call: Call,
    pub was: Was,
    /// Where its first line ends in its transcript.
    pub end: u64,
}

/// Why a re-read did not read a transcript ([`Reread::open`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unread {
    /// A beat of its key holds its ledger now.
    Busy,
    /// Its ledger is there but does not parse or cannot be read: what it held is lost, never
    /// counted twice, as a beat treats it.
    Ledger,
    /// The transcript is not there, or cannot be read.
    Transcript,
}

/// A re-read's hold on one key's ledger ([`crate::usage::reread`]): each call its transcript holds,
/// with where it was counted ([`Read`]), read from its start when asked for all of them (`whole`)
/// or when the ledger holds calls not taken, else from where the ledger stopped. Calls the ledger
/// holds as not taken that this transcript does not account for (from a transcript it read
/// before) come last, at the ledger's time, as fresh. Closed with where each call stands now, the
/// ledger moves to the transcript's end, says that, and holds nothing waiting, so no beat or
/// re-read after counts any of it again.
#[derive(Debug)]
pub struct Reread {
    _lock: FileLock,
    file: PathBuf,
    kept: Kept,
    pub reads: Vec<Read>,
    /// The reads begin at the transcript's start, not at where the ledger stopped.
    whole: bool,
}

impl Reread {
    /// `key`'s ledger in `folder` held, and `transcript` read ([`Reread`]). A key no beat kept a
    /// ledger for is read whole as fresh.
    pub fn open(
        folder: &Path,
        key: &str,
        transcript: &Path,
        whole: bool,
    ) -> Result<Reread, Unread> {
        if !safe(key) {
            return Err(Unread::Ledger);
        }
        fs::create_dir_all(folder).map_err(|_| Unread::Ledger)?;
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(folder.join(format!("{key}.lock")))
            .map_err(|_| Unread::Ledger)?;
        let lock = FileLock::try_hold(lock)
            .map_err(|_| Unread::Ledger)?
            .ok_or(Unread::Busy)?;
        let file = folder.join(format!("{key}.json"));
        let mut kept = match fs::read(&file) {
            Ok(bytes) => crate::objects::parse::<Kept>(&bytes).ok_or(Unread::Ledger)?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Kept::default(),
            Err(_) => return Err(Unread::Ledger),
        };
        let then = written(&file).unwrap_or(0.0);
        let transcript = found(transcript, &kept.transcript);
        let path = transcript.to_string_lossy().into_owned();
        if kept.transcript != path {
            kept.transcript = path;
            kept.restart();
        }
        let len = fs::metadata(&transcript)
            .map_err(|_| Unread::Transcript)?
            .len();
        if len < kept.offset {
            kept.restart();
        }
        kept.recording(then);
        let waiting: u64 = kept.pending.iter().map(|one| one.tokens.calls).sum();
        let whole = whole || waiting > 0;
        let mut ids: HashSet<String> = HashSet::new();
        let mut at = then;
        let mut order = Vec::new();
        let mut reads = Vec::new();
        if whole {
            let mut start = Kept {
                transcript: kept.transcript.clone(),
                ..Kept::default()
            };
            let hand = timed(&mut reads, &mut order, &mut ids, &mut at, |end| {
                kept.was(end).unwrap_or(Was::Unrecorded(then))
            });
            walk(&transcript, &mut start, kept.offset, hand).map_err(|_| Unread::Transcript)?;
        } else {
            // Read from the offset alone: the last ids counted say what the next lines repeat.
            ids.extend(kept.seen.iter().cloned());
        }
        let before = reads.len();
        let mut read = Vec::new();
        let hand = timed(&mut reads, &mut read, &mut ids, &mut at, |_| Was::Fresh);
        walk(&transcript, &mut kept, u64::MAX, hand).map_err(|_| Unread::Transcript)?;
        if waiting > 0 && kept.pending_from.is_none() {
            // Kept before ledgers said where the calls not taken begin: the last of those read, as
            // many as it holds, else all it holds, from elsewhere, at its time.
            let not_taken = usize::try_from(waiting).unwrap_or(usize::MAX);
            if not_taken <= before {
                for one in &mut reads[before - not_taken..before] {
                    one.was = Was::Fresh;
                }
            } else {
                let end = kept.offset;
                reads.extend(kept.pending.iter().map(|one| Read {
                    call: Call {
                        at: then,
                        spent: one.clone(),
                    },
                    was: Was::Fresh,
                    end,
                }));
            }
        }
        kept.seen.extend(read);
        let over = kept.seen.len().saturating_sub(SEEN);
        kept.seen.drain(..over);
        Ok(Reread {
            _lock: lock,
            file,
            kept,
            reads,
            whole,
        })
    }

    /// Unless the board did not take what was counted (`placed` none, which leaves the ledger as it
    /// was), keep where each of [`Reread::reads`] stands now, `placed` beside it (none: where it
    /// was), move the ledger to the transcript's end with nothing waiting, written as a beat writes
    /// it; then let the key go. A fresh call placed nowhere is kept as counted before now.
    pub fn close(mut self, placed: Option<&[Option<On>]>) {
        let Some(placed) = placed else {
            return;
        };
        let now = seconds(SystemTime::now());
        let mut spans = if self.whole {
            Vec::new()
        } else {
            self.kept.counted.take().unwrap_or_default()
        };
        for (index, read) in self.reads.iter().enumerate() {
            let was = match (placed.get(index).cloned().flatten(), &read.was) {
                (Some(on), _) => Was::On(on),
                (None, Was::Fresh) => Was::Unrecorded(now),
                (None, was) => was.clone(),
            };
            push(&mut spans, read.end, &was);
        }
        if let Some(last) = spans.last_mut() {
            last.to = last.to.max(self.kept.offset);
        }
        self.kept.counted = Some(spans);
        self.kept.pending.clear();
        self.kept.pending_from = None;
        let Ok(text) = serde_json::to_vec(&self.kept) else {
            return;
        };
        let staged = self
            .file
            .with_extension(format!("json.{}", std::process::id()));
        if fs::write(&staged, text).is_err() || fs::rename(&staged, &self.file).is_err() {
            let _ = fs::remove_file(&staged);
        }
    }
}

/// A [`walk`]'s hand that keeps each call once in `into`, with its time ([`Call`]; `at` the time
/// of the call before), where it was counted (`was`, by where its first line ends), and its id in
/// `order`.
fn timed<'a>(
    into: &'a mut Vec<Read>,
    order: &'a mut Vec<String>,
    ids: &'a mut HashSet<String>,
    at: &'a mut f64,
    was: impl Fn(u64) -> Was + 'a,
) -> impl FnMut(String, &[u8], Spent, u64) + 'a {
    move |id, line, spent, end| {
        if let Some(time) = stamp(line) {
            *at = time;
        }
        if ids.insert(id.clone()) {
            order.push(id);
            into.push(Read {
                call: Call { at: *at, spent },
                was: was(end),
                end,
            });
        }
    }
}

/// A transcript line's `timestamp` (`2026-12-01T16:03:11.353Z`), in seconds since the epoch.
fn stamp(line: &[u8]) -> Option<f64> {
    #[derive(Deserialize)]
    struct Stamped<'a> {
        #[serde(borrow)]
        timestamp: Option<&'a str>,
    }
    let line: Stamped = serde_json::from_slice(line).ok()?;
    crate::usage::reread::seconds(line.timestamp?)
}
