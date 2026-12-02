//! A Claude Code transcript's token usage, read a beat at a time: what the file gained since the
//! last beat of the same key, never the whole file again (a long session's runs to tens of
//! megabytes, and the beat holds up a tool call). A Pi session file is read the same way, a line
//! at a time, each line read as Claude Code's or as Pi's by what it holds ([`super::pi`]).
//!
//! Each assistant message's usage is on every line Claude Code writes for it (one per content
//! block), the same on each: a message id counts once. Its kinds are kept apart as a price tells
//! them apart: `input_tokens` (the uncached remainder), `cache_creation_input_tokens` split by
//! lifetime (`cache_creation.ephemeral_5m_input_tokens` and `ephemeral_1h_input_tokens`; what they
//! leave, or all of it with no split, is the five-minute kind), `cache_read_input_tokens` and
//! `output_tokens`, by `message.model` and `usage.speed`. A `<synthetic>` message is no model call.
//!
//! What a key read is kept in its [`Ledger`], `KEY.json` in the usage folder (`symphony/tasks/usage/`
//! in the git common dir, beside the bound keys): the transcript, the offset after the last whole
//! line read, the last message ids counted, what was read that the board has not taken (a
//! subagent's calls before a board command binds it), handed again at the next beat, and where
//! the board counted what it took, as each beat's answer said it ([`record`]). A beat of the
//! key holds `KEY.lock` while it reads, hands and keeps: a second beat of the same key meanwhile
//! (two tool calls side by side) reads nothing, and the next beat after reads what it left.
//!
//! A fork (a subagent whose `agent-ID.meta.json` beside its transcript says `"isFork": true`)
//! begins its transcript with its parent's history, under the parent's message ids, which the
//! parent's own beats count: read from its start, a fork's transcript is passed over up to the
//! tool result that answers the parent's call that made it (the meta's `toolUseId`), the last line
//! it inherited, and counted from there.
//!
//! What cannot be read is never counted twice: a ledger that does not parse starts again at the
//! transcript's end, so what it held is lost, not repeated, and is never removed. A ledger is
//! removed, when a new one is made, only once nothing wrote to it for 7 days and the transcript it
//! names is gone: a session resumed after a week reads on from where it stopped.

mod record;

pub use record::{Call, On, Read, Reread, Unread, Was};

use super::{Spent, Tokens, merged};
use crate::sys::FileLock;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::HashSet;
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// The usage folder's name, in `symphony/tasks/` of the git common dir.
pub const FOLDER: &str = "usage";

/// The most one beat reads, give or take a line: a transcript first read whole is read over as
/// many beats as it takes.
pub const READ_AT_MOST: u64 = 32 << 20;

/// How many of the last message ids counted a ledger keeps: a message whose lines a beat read
/// only some of has the rest read by the next, and counts once.
const SEEN: usize = 32;

/// How long a ledger nothing wrote to stays.
const PRUNE_AFTER: Duration = Duration::from_secs(7 * 24 * 3600);

/// How often a new ledger prunes the folder ([`prune_due`]): a workflow of a thousand agents
/// starts a thousand keys, and the folder holds every key of the last weeks.
const PRUNE_EVERY: Duration = Duration::from_secs(3600);

/// The file in the usage folder whose time is the last prune's; no key holds a dot.
const PRUNED: &str = "pruned.at";

/// The transcript of the session making the tool call `event` is of: for a subagent's call (an
/// `agent_id`), its own, `agent-AGENT_ID.jsonl` (the event's `agent_transcript_path`, else
/// `SESSION/subagents/` beside the session's `transcript_path`, where [`Ledger::open`] looks in a
/// workflow's folder for one that is not there: [`found`]), never its parent's; for a full
/// session's, `transcript_path`. None when the event names none, or a path that is not absolute.
pub fn of_event(event: &Map<String, Value>) -> Option<PathBuf> {
    let named = |field: &str| {
        event
            .get(field)
            .and_then(Value::as_str)
            .filter(|path| !path.is_empty())
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    };
    let agent = event
        .get("agent_id")
        .and_then(Value::as_str)
        .filter(|agent| !agent.is_empty());
    let Some(agent) = agent else {
        return named("transcript_path");
    };
    if !safe(agent) {
        return None;
    }
    let own = format!("agent-{agent}.jsonl");
    let is_own = |path: &PathBuf| path.file_name().is_some_and(|name| *name == *own);
    if let Some(path) = named("agent_transcript_path").filter(is_own) {
        return Some(path);
    }
    let session = named("transcript_path")?;
    if is_own(&session) {
        return Some(session);
    }
    let stem = session.file_stem()?.to_owned();
    Some(session.with_file_name(stem).join("subagents").join(own))
}

/// The transcript `key`'s ledger in `folder` names, where its beats read last: read without
/// holding the key. None for a key no beat kept a ledger for, or one that does not parse.
pub fn kept_transcript(folder: &Path, key: &str) -> Option<PathBuf> {
    if !safe(key) {
        return None;
    }
    let kept: Kept = crate::objects::parse(&fs::read(folder.join(format!("{key}.json"))).ok()?)?;
    (!kept.transcript.is_empty()).then(|| PathBuf::from(kept.transcript))
}

/// Whether `key` can name a file: letters, digits, `_` and `-`, as every agent and session id is.
pub fn safe(key: &str) -> bool {
    !key.is_empty()
        && key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// What a key's beats have read of its transcript ([`Ledger`]'s file).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    transcript: String,
    offset: u64,
    seen: Vec<String>,
    pending: Vec<Spent>,
    /// A fork's: the parent's tool call whose result ends what the fork inherited, while the read
    /// has not passed it.
    inherited: Option<String>,
    /// A branched Pi session file's: when it was made, before which its entries are its parent's
    /// ([`super::pi::forked_at`]).
    forked: Option<String>,
    /// Where the beats counted what was read, span by span, up to where the calls not taken begin
    /// ([`record`]); none in a ledger kept before ledgers said it.
    counted: Option<Vec<record::Span>>,
    /// Where the calls not taken begin, when this ledger saw them begin.
    pending_from: Option<u64>,
}

/// One beat's hold on a key's ledger: what it read, to hand the board, and where the next read
/// starts once it is closed.
///
/// The key is let go by name as it drops, not by closing the file alone ([`FileLock`]): a child
/// started meanwhile holds the same open lock until its exec, refusing the next beat of the key.
#[derive(Debug)]
pub struct Ledger {
    _lock: FileLock,
    file: PathBuf,
    kept: Kept,
    spent: Vec<Spent>,
    /// Where this beat's read began.
    from: u64,
    /// Calls not taken waited from a beat before.
    waited: bool,
}

impl Ledger {
    /// `key`'s ledger in `folder`, holding what `transcript` gained since the last beat and what
    /// the board did not take then; none when another beat of the key holds it, or the key or the
    /// folder cannot hold one.
    pub fn open(folder: &Path, key: &str, transcript: &Path) -> Option<Ledger> {
        if !safe(key) {
            return None;
        }
        fs::create_dir_all(folder).ok()?;
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(folder.join(format!("{key}.lock")))
            .ok()?;
        let lock = FileLock::try_hold(lock).ok().flatten()?;
        let file = folder.join(format!("{key}.json"));
        let before = record::written(&file).unwrap_or_else(|| {
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .map_or(0.0, |at| at.as_secs_f64())
        });
        let kept: Option<Kept> = match fs::read(&file) {
            Ok(bytes) => crate::objects::parse(&bytes),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                prune_due(folder, SystemTime::now());
                Some(Kept::default())
            }
            // There, but not to be read now: read nothing rather than all of it again.
            Err(_) => return None,
        };
        let transcript = &found(
            transcript,
            kept.as_ref().map_or("", |kept| &kept.transcript),
        );
        let path = transcript.to_string_lossy().into_owned();
        let mut kept = kept.unwrap_or_else(|| Kept {
            // Unreadable: start at the end, so nothing it held is counted again.
            transcript: path.clone(),
            offset: fs::metadata(transcript).map_or(0, |m| m.len()),
            ..Kept::default()
        });
        if kept.transcript != path {
            kept.transcript = path;
            kept.restart();
        }
        if fs::metadata(transcript).is_ok_and(|m| m.len() < kept.offset) {
            kept.restart();
        }
        kept.recording(before);
        let (from, waited) = (kept.offset, !kept.pending.is_empty());
        let read = read(transcript, &mut kept).unwrap_or_default();
        let spent = merged(kept.pending.iter().cloned().chain(read));
        Some(Ledger {
            _lock: lock,
            file,
            kept,
            spent,
            from,
            waited,
        })
    }

    /// What to hand the board: what the board did not take at the last beat, and what the
    /// transcript gained since, by model and speed.
    pub fn spent(&self) -> &[Spent] {
        &self.spent
    }

    /// Keep where the next read starts, and, where the board took what was read, where it counted
    /// it (`on`, [`record`]), else what was read, to hand again; then let the key go. The ledger is
    /// replaced whole (written beside it, then renamed), so a beat killed meanwhile leaves the one
    /// before; one that cannot be written leaves it too, and the next beat reads again what this
    /// one read.
    pub fn close(mut self, on: Option<On>) {
        let calls = !self.spent.is_empty();
        let taken = on.is_some();
        self.kept.closed(self.from, calls, self.waited, on);
        self.kept.pending = if taken || !calls {
            Vec::new()
        } else {
            std::mem::take(&mut self.spent)
        };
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

/// The usage of each message `transcript` gained after `kept`'s offset, reading whole lines up to
/// about [`READ_AT_MOST`] bytes; `kept` moves on past them. A transcript shorter than the offset
/// is another file: it is read from its start. Read from its start, a fork's passes over what it
/// inherited ([`inherited_until`]).
fn read(transcript: &Path, kept: &mut Kept) -> std::io::Result<Vec<Spent>> {
    let mut seen: HashSet<String> = kept.seen.iter().cloned().collect();
    let (mut ids, mut spent) = (Vec::new(), Vec::new());
    walk(transcript, kept, READ_AT_MOST, |id, _, one, _| {
        if seen.insert(id.clone()) {
            ids.push(id);
            spent.push(one);
        }
    })?;
    kept.seen.extend(ids);
    let over = kept.seen.len().saturating_sub(SEEN);
    kept.seen.drain(..over);
    Ok(spent)
}

/// Each model call `transcript` holds after `kept`'s offset, handed to `each` with its id, its line
/// and the offset after it, read in whole lines up to about `most` bytes; `kept` moves on past them. A transcript
/// shorter than the offset is another file: it is read from its start. Read from its start, a
/// fork's passes over what it inherited ([`inherited_until`]). A message's every line is handed:
/// the caller counts an id once.
fn walk(
    transcript: &Path,
    kept: &mut Kept,
    most: u64,
    mut each: impl FnMut(String, &[u8], Spent, u64),
) -> std::io::Result<()> {
    let mut file = File::open(transcript)?;
    let len = file.metadata()?.len();
    if len < kept.offset {
        kept.restart();
    }
    if kept.offset == 0 {
        kept.inherited = inherited_until(transcript);
        kept.forked = super::pi::forked_at(transcript);
    }
    file.seek(SeekFrom::Start(kept.offset))?;
    let mut lines = BufReader::new(file);
    let mut line = Vec::new();
    let mut read = 0;
    while read < most {
        line.clear();
        let took = lines.read_until(b'\n', &mut line)?;
        if took == 0 || line.last() != Some(&b'\n') {
            break; // the end, or a line still being written: the next beat reads it whole
        }
        let took = u64::try_from(took).unwrap_or(u64::MAX);
        read += took;
        kept.offset += took;
        if let Some(call) = &kept.inherited {
            if answers(&line, call) {
                kept.inherited = None;
            }
            continue;
        }
        if let Some((id, one)) = model_call(&line, kept.forked.as_deref()) {
            each(id, &line, one, kept.offset);
        }
    }
    Ok(())
}

/// The folder in a session's `subagents/` that holds a workflow's runs, one folder each
/// (`wf_ID/`), each agent of a run with its transcript there (`agent-ID.jsonl`).
pub const WORKFLOWS: &str = "workflows";

/// Where a subagent's transcript is: `named` when it is there; else, for one named
/// `SESSION/subagents/agent-ID.jsonl` (where the event puts it), the same file name where the
/// ledger found it last (`kept`, in the same `subagents/`), else in a workflow's run
/// (`subagents/workflows/RUN/`), else `named`. A workflow's agents beat with no transcript path of
/// their own, so each is looked for once, its runs listed then, and its ledger keeps where it is.
pub fn found(named: &Path, kept: &str) -> PathBuf {
    if named.is_file() {
        return named.to_path_buf();
    }
    let Some((subagents, name)) = named
        .parent()
        .filter(|folder| folder.file_name().is_some_and(|it| it == "subagents"))
        .zip(named.file_name())
    else {
        return named.to_path_buf();
    };
    let kept = Path::new(kept);
    if kept.file_name() == Some(name) && kept.starts_with(subagents) && kept.is_file() {
        return kept.to_path_buf();
    }
    #[cfg(test)]
    LISTINGS.with(|n| n.set(n.get() + 1));
    let runs = fs::read_dir(subagents.join(WORKFLOWS))
        .into_iter()
        .flatten();
    runs.flatten()
        .map(|run| run.path().join(name))
        .find(|path| path.is_file())
        .unwrap_or_else(|| named.to_path_buf())
}

#[cfg(test)]
thread_local! {
    /// How many times [`found`] listed a workflows folder on this thread.
    pub(crate) static LISTINGS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Every transcript of the Claude Code session whose own is `session` (`SESSION.jsonl`), each with
/// the key its beats read it by: its own (the session's id), each subagent's in `SESSION/subagents/`
/// and each of a workflow's agents' in `SESSION/subagents/workflows/RUN/`, by its agent id. Listed
/// in that order, each folder's by name; a folder that is not there lists nothing.
pub fn of_session(session: &Path) -> Vec<(String, PathBuf)> {
    let mut all = Vec::new();
    let Some(id) = session
        .file_name()
        .and_then(|name| name.to_str())
        .and_then(|name| name.strip_suffix(".jsonl"))
        .filter(|id| safe(id))
    else {
        return all;
    };
    all.push((id.to_string(), session.to_path_buf()));
    let subagents = session.with_file_name(id).join("subagents");
    let agents = |folder: &Path| {
        let mut found: Vec<(String, PathBuf)> = fs::read_dir(folder)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| {
                let name = entry.file_name().into_string().ok()?;
                let agent = name.strip_prefix("agent-")?.strip_suffix(".jsonl")?;
                (safe(agent) && entry.path().is_file()).then(|| (agent.to_string(), entry.path()))
            })
            .collect();
        crate::order::sort_by(&mut found, &|a, b| a.0.cmp(&b.0));
        found
    };
    all.extend(agents(&subagents));
    let mut runs: Vec<PathBuf> = fs::read_dir(subagents.join(WORKFLOWS))
        .into_iter()
        .flatten()
        .flatten()
        .map(|run| run.path())
        .filter(|run| run.is_dir())
        .collect();
    crate::order::sort_by(&mut runs, &|a, b| a.cmp(b));
    for run in runs {
        all.extend(agents(&run));
    }
    all
}

/// The parent's tool call whose result ends what `transcript` inherited, when it is a fork's: its
/// `agent-ID.meta.json` says `"isFork": true` and names the call (`toolUseId`). None for any other
/// transcript, or a meta that cannot be read, which is read whole.
fn inherited_until(transcript: &Path) -> Option<String> {
    let name = transcript.file_name()?.to_str()?.strip_suffix(".jsonl")?;
    let meta = fs::read_to_string(transcript.with_file_name(format!("{name}.meta.json"))).ok()?;
    let meta: Value = serde_json::from_slice(meta.as_bytes()).ok()?;
    let call = meta["toolUseId"].as_str().filter(|call| !call.is_empty())?;
    (meta["isFork"] == true).then(|| call.to_string())
}

/// Whether `line` is the tool result that answers `call`: the user line ending a fork's inheritance.
fn answers(line: &[u8], call: &str) -> bool {
    let Ok(text) = std::str::from_utf8(line) else {
        return false;
    };
    if !text.contains(call) || !text.contains("\"tool_result\"") {
        return false;
    }
    let Ok(line) = serde_json::from_slice::<Value>(text.as_bytes()) else {
        return false;
    };
    let content = &line["message"]["content"];
    line["type"] == "user"
        && content.as_array().is_some_and(|blocks| {
            blocks
                .iter()
                .any(|block| block["type"] == "tool_result" && block["tool_use_id"] == call)
        })
}

/// One transcript line: a model call's id and usage, when it is one, a Claude Code assistant
/// message's or a Pi session's entry ([`super::pi::call`], `forked` its file's fork time). A line
/// that names neither an assistant nor a usage entry is passed over unparsed, by the standard
/// library's search, which is optimised in every build: most of a transcript is tool results, and
/// the hook's build is a debug one. One that does is read as a `serde_json::Value`, which every
/// build parses anyway, so `tasks` carries no deserializer of its own for it; it is passed over
/// when a field read here holds another kind than Claude Code writes there (a count that is no
/// whole number, a model or a speed that is no text, a usage or a split that is no object).
fn model_call(line: &[u8], forked: Option<&str>) -> Option<(String, Spent)> {
    let line = std::str::from_utf8(line).ok()?;
    if !line.contains("\"usage\"")
        || !(line.contains("\"assistant\"") || line.contains("\"type\":\"usage\""))
    {
        return None;
    }
    let line: Value = serde_json::from_slice(line.as_bytes()).ok()?;
    if line["type"] != "assistant" {
        return super::pi::call(&line, forked);
    }
    let (message, usage) = (&line["message"], &line["message"]["usage"]);
    if !usage.is_object() {
        return None;
    }
    let id = message["id"].as_str()?;
    let model = or_null(&message["model"], Value::as_str)?.unwrap_or_default();
    if id.is_empty() || model == "<synthetic>" {
        return None;
    }
    let n = |count: &Value| or_null(count, Value::as_u64).map(Option::unwrap_or_default);
    let written = n(&usage["cache_creation_input_tokens"])?;
    let split = &usage["cache_creation"];
    let (five, hour) = match or_null(split, Value::as_object)? {
        None => (written, 0),
        Some(_) => {
            let five = n(&split["ephemeral_5m_input_tokens"])?;
            let hour = n(&split["ephemeral_1h_input_tokens"])?;
            (five + written.saturating_sub(five + hour), hour)
        }
    };
    let speed = or_null(&usage["speed"], Value::as_str)?
        .filter(|speed| !speed.is_empty())
        .unwrap_or("standard");
    Some((
        id.to_string(),
        Spent {
            model: model.to_string(),
            speed: speed.to_string(),
            tokens: Tokens {
                input: n(&usage["input_tokens"])?,
                cache_write_5m: five,
                cache_write_1h: hour,
                cache_read: n(&usage["cache_read_input_tokens"])?,
                output: n(&usage["output_tokens"])?,
                calls: 1,
            },
        },
    ))
}

/// A line as [`model_call`] reads it in a file that is no branched Pi session's.
#[cfg(test)]
fn message(line: &[u8]) -> Option<(String, Spent)> {
    model_call(line, None)
}

/// `value` as `kind` reads it: `Some(None)` when it is absent or null, and none at all when it holds
/// another kind, which passes its line over.
pub(super) fn or_null<'a, T>(
    value: &'a Value,
    kind: fn(&'a Value) -> Option<T>,
) -> Option<Option<T>> {
    if value.is_null() {
        Some(None)
    } else {
        kind(value).map(Some)
    }
}

/// [`prune`] `folder`, unless it was pruned less than [`PRUNE_EVERY`] before `now` ([`PRUNED`]'s
/// time): a new key's beat lists the folder at most that often, whatever the keys it holds.
fn prune_due(folder: &Path, now: SystemTime) {
    let marker = folder.join(PRUNED);
    let recent = fs::metadata(&marker)
        .and_then(|m| m.modified())
        .is_ok_and(|at| now.duration_since(at).is_ok_and(|age| age < PRUNE_EVERY));
    let marked = || {
        File::create(&marker)
            .and_then(|file| file.set_modified(now))
            .is_ok()
    };
    if !recent && marked() {
        prune(folder, now);
    }
}

/// Remove from `folder` each ledger, and its lock, nothing wrote to for [`PRUNE_AFTER`] by `now`
/// whose transcript is gone, so no beat reads it again; a lock with no ledger by its own age. A
/// ledger whose transcript is still there is kept however old (a session resumed reads on from it),
/// and so is one that does not parse, which stands for the transcript's end.
fn prune(folder: &Path, now: SystemTime) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    let old = |path: &Path| {
        fs::metadata(path)
            .and_then(|m| m.modified())
            .is_ok_and(|at| now.duration_since(at).is_ok_and(|age| age >= PRUNE_AFTER))
    };
    // The ledger parses and its transcript is not there: no beat will read it again.
    let gone = |ledger: &Path| {
        let kept = fs::read(ledger)
            .ok()
            .and_then(|bytes| crate::objects::parse::<Kept>(&bytes));
        kept.is_some_and(|kept| {
            !kept.transcript.is_empty()
                && fs::symlink_metadata(&kept.transcript)
                    .is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound)
        })
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if let Some(key) = name.strip_suffix(".json") {
            if old(&path) && gone(&path) {
                let _ = fs::remove_file(&path);
                let _ = fs::remove_file(folder.join(format!("{key}.lock")));
            }
        } else if let Some(key) = name.strip_suffix(".lock")
            && !folder.join(format!("{key}.json")).exists()
            && old(&path)
        {
            let _ = fs::remove_file(&path);
        }
    }
}

#[cfg(test)]
#[path = "transcript_tests.rs"]
mod tests;
