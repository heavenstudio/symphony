//! A Pi session file's model calls, read beside Claude Code's lines by the transcript reader
//! ([`super::transcript`]): Pi's extension names its session file as the beat's transcript
//! ([Pi](../../../../docs/operations/PI.md)), so a Pi session's tokens stand on its task as a
//! Claude Code session's do.
//!
//! Each model call is one entry of the file, under an `id` of its own: an assistant message
//! (`"type":"message"`, `message.role` `assistant`, by `message.model` and `message.usage`), or a
//! usage entry (`"type":"usage"`, a call Pi makes beside the conversation, such as keeping the
//! cache warm, by its `model` and `usage`). Pi's usage names `input` (the uncached remainder),
//! `cacheRead`, `cacheWrite` and `output` (thinking included); `cacheWrite1h`, the part written
//! for an hour, where the provider says it, and the rest of `cacheWrite` is the five-minute kind.
//! Pi's speed is the standard one. Pi's own `cost` is not read: the board prices every kind's
//! tokens from its own table ([`super::price`]), as Pi's catalogue prices no model that answers
//! through pi-claude-bridge and gives those calls a cost of 0. A call that counted no token (one
//! that failed before the provider answered) is no call. The summaries of a compaction or a
//! branch carry a usage but name no model, and are not counted.
//!
//! Through pi-claude-bridge each turn is a Claude Code session too, under `~/.claude/projects/`,
//! which no beat names (the bridge loads the user's settings alone, never the project's hooks):
//! the turn is counted once, from Pi's line.
//!
//! A branched or forked session file (its header, the first line, names a `parentSession`) begins
//! with the entries it took from its parent, under their ids and times, which the parent's beats
//! count: read from its start, its entries older than its header are passed over ([`forked_at`]).

use super::{Spent, Tokens};
use serde_json::Value;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

/// The speed a Pi call is priced at: Pi names none.
const SPEED: &str = "standard";

/// The time a branched or forked Pi session file was made, its header's `timestamp`, when the
/// file at `transcript` is one: its first line is a Pi session header naming a `parentSession`.
/// None for any other file, or one whose first line cannot be read.
pub(super) fn forked_at(transcript: &Path) -> Option<String> {
    let mut first = Vec::new();
    BufReader::new(File::open(transcript).ok()?)
        .read_until(b'\n', &mut first)
        .ok()?;
    let header: Value = serde_json::from_slice(&first).ok()?;
    let parent = header["parentSession"].as_str().filter(|p| !p.is_empty());
    let at = header["timestamp"].as_str().filter(|at| !at.is_empty())?;
    (header["type"] == "session" && parent.is_some()).then(|| at.to_string())
}

/// `line`, read as a Pi session entry, when it is a model call: its entry id and what it spent.
/// An entry made before `forked` (a branched file's inherited one, [`forked_at`]) is none, and so
/// is one whose usage holds another kind than Pi writes there (a count that is no whole number, a
/// model that is no text, a usage that is no object), or that counted no token.
pub(super) fn call(line: &Value, forked: Option<&str>) -> Option<(String, Spent)> {
    let (model, usage) = match line["type"].as_str()? {
        "message" if line["message"]["role"] == "assistant" => {
            (&line["message"]["model"], &line["message"]["usage"])
        }
        "usage" => (&line["model"], &line["usage"]),
        _ => return None,
    };
    let id = line["id"].as_str().filter(|id| !id.is_empty())?;
    if let Some(forked) = forked
        && line["timestamp"].as_str().is_none_or(|at| at < forked)
    {
        return None;
    }
    if !usage.is_object() {
        return None;
    }
    let model = super::transcript::or_null(model, Value::as_str)?.unwrap_or_default();
    let n = |count: &Value| {
        super::transcript::or_null(count, Value::as_u64).map(Option::unwrap_or_default)
    };
    let written = n(&usage["cacheWrite"])?;
    let hour = n(&usage["cacheWrite1h"])?.min(written);
    let tokens = Tokens {
        input: n(&usage["input"])?,
        cache_write_5m: written - hour,
        cache_write_1h: hour,
        cache_read: n(&usage["cacheRead"])?,
        output: n(&usage["output"])?,
        calls: 1,
    };
    if tokens.total() == 0 {
        return None;
    }
    Some((
        id.to_string(),
        Spent {
            model: model.to_string(),
            speed: SPEED.into(),
            tokens,
        },
    ))
}

#[cfg(test)]
#[path = "pi_tests.rs"]
mod tests;
