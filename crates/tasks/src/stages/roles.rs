//! Recorded role holds for historical addresses. Unlike `holds`, these include orchestration,
//! end at closure and retain exact boundary ids and clocks instead of normalising timestamps.
//! No session or current role row is evidence here.

use super::{CLOSED, EVERY_ROLE, Event, JOINED, Line, RELEASED, event};
use std::collections::{BTreeMap, BTreeSet};

/// One recorded role stretch. Regressing clocks keep their recorded values and mark the stretch
/// uncertain, so a consumer cannot turn them into a definite duration or historical endpoint.
#[derive(Clone, Debug, PartialEq)]
pub struct Span {
    pub by: String,
    pub role: String,
    pub from: f64,
    pub from_id: i64,
    pub to: Option<f64>,
    pub to_id: Option<i64>,
    pub uncertain: bool,
}

/// What the recorded lines prove, independent of today's task and session rows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Replay {
    pub spans: Vec<Span>,
    pub closed: bool,
    /// Conflicting duplicates or non-finite clocks make the source unsuitable for resolution.
    pub uncertain: bool,
    /// Recorded closure/reopening boundaries in id order: `(id, exact time, closed)`.
    pub edges: Vec<(i64, f64, bool)>,
}

fn role(word: &str) -> bool {
    matches!(word, "orchestrator" | "executor" | "reviewer")
}

fn handle(word: &str) -> bool {
    !word.is_empty() && !word.chars().any(char::is_whitespace)
}

impl Replay {
    /// Whether the recorded task was closed at this message id.
    pub fn closed_at(&self, id: i64) -> bool {
        self.edges
            .iter()
            .take_while(|(at, _, _)| *at <= id)
            .last()
            .is_some_and(|(_, _, closed)| *closed)
    }
    fn end(&mut self, by: Option<&str>, role: Option<&str>, line: &Line) {
        for span in self.spans.iter_mut().filter(|span| {
            span.to_id.is_none()
                && by.is_none_or(|by| span.by == by)
                && role.is_none_or(|role| span.role == role)
        }) {
            span.to = Some(line.ts);
            span.to_id = Some(line.id);
            span.uncertain |= line.ts < span.from;
        }
    }

    fn start(&mut self, by: &str, role: &str, line: &Line, uncertain: bool) {
        if !self.closed
            && !self
                .spans
                .iter()
                .any(|span| span.to_id.is_none() && span.by == by && span.role == role)
        {
            self.spans.push(Span {
                by: by.into(),
                role: role.into(),
                from: line.ts,
                from_id: line.id,
                to: None,
                to_id: None,
                uncertain,
            });
        }
    }
}

/// Replay unique ids in write order. Duplicate joins do not split holds. A move only ends the
/// holders it explicitly names; several known holders remain several. Closure suspends held roles
/// until a recorded reopening starts another stretch. A missing assignment supplies no holder.
pub fn replay(lines: &[Line]) -> Replay {
    let mut result = Replay::default();
    let mut ordered = BTreeMap::new();
    for line in lines {
        if let Some(previous) = ordered.insert(line.id, line) {
            result.uncertain |= previous != line;
        }
    }
    let mut held: BTreeSet<(String, String)> = BTreeSet::new();
    let mut latest = f64::NEG_INFINITY;
    for line in ordered.values().copied() {
        if !line.ts.is_finite() {
            result.uncertain = true;
            continue;
        }
        let backwards = line.ts < latest;
        if backwards {
            for span in result.spans.iter_mut().filter(|span| span.to_id.is_none()) {
                span.uncertain = true;
            }
        }
        latest = latest.max(line.ts);
        let read = event(line);
        if let Some(Event::Move { from, to }) = read.as_ref()
            && CLOSED.contains(from)
            && !CLOSED.contains(to)
        {
            result.closed = false;
            result.edges.push((line.id, line.ts, false));
            for (by, role) in &held {
                result.start(by, role, line, backwards);
            }
        }
        if matches!(read, Some(Event::Close { .. }))
            || matches!(read, Some(Event::Move { to, .. }) if CLOSED.contains(&to))
        {
            result.end(None, None, line);
            result.closed = true;
            result.edges.push((line.id, line.ts, true));
        }
        let mut starts = Vec::new();
        let mut ends = Vec::new();
        if let Some(Event::Claim { by, handed }) = read {
            ends.extend(handed.into_iter().map(|by| (by, Some("executor"))));
            starts.push((by, "executor"));
        }
        if line.kind == "system" {
            if let Some((by, word)) = line
                .text
                .split_once(JOINED)
                .filter(|(by, word)| handle(by) && role(word))
            {
                starts.push((by, word));
            }
            if let Some((by, rest)) = line.text.split_once(RELEASED).filter(|(by, _)| handle(by)) {
                let word = rest.split_once(" (").map_or(rest, |(word, _)| word);
                if word == EVERY_ROLE {
                    ends.push((by, None));
                } else if role(word) {
                    ends.push((by, Some(word)));
                }
            }
            if let Some((from, to)) = crate::orchestration::moved(&line.text)
                .filter(|(from, to)| handle(to) && from.iter().all(|by| handle(by)))
            {
                ends.extend(from.into_iter().map(|by| (by, Some("orchestrator"))));
                starts.push((to, "orchestrator"));
            }
        }
        for (by, role) in ends {
            result.end(Some(by), role, line);
            held.retain(|(holder, word)| holder != by || role.is_some_and(|role| word != role));
        }
        for (by, role) in starts {
            if !handle(by) {
                continue;
            }
            held.insert((by.into(), role.into()));
            result.start(by, role, line, backwards);
        }
    }
    if result.uncertain {
        for span in &mut result.spans {
            span.uncertain = true;
        }
    }
    result
}

/// The session a line gives the task's reservation to: a reservation's (`plum reserved it`), or
/// a creation's for an assignee (`created by jade for plum`, [`super::CREATED`]), which the
/// creation's write reserves the task for; none for any other line.
pub fn reserves(line: &Line) -> Option<&str> {
    if line.kind != "system" {
        return None;
    }
    let text = line.text.as_str();
    let by = text.strip_suffix(super::RESERVED).or_else(|| {
        let (_, assignee) = text.strip_prefix(super::CREATED)?.rsplit_once(" for ")?;
        Some(assignee)
    })?;
    handle(by).then_some(by)
}

/// Each reservation the lines say (role `reserved`, [`reserves`]), in id order, from its line
/// until a line ends it: a claim, its holder's or another's (which lapses it first), another
/// session's reservation, its holder's release of it or of every role, or the task's closing. A
/// reservation's lapse writes no line, and its row counts as held until a line says it went, so a
/// span runs on until one does.
pub fn reservations(lines: &[Line]) -> Vec<Span> {
    let mut ordered = BTreeMap::new();
    for line in lines {
        ordered.entry(line.id).or_insert(line);
    }
    let mut spans: Vec<Span> = Vec::new();
    let end = |spans: &mut Vec<Span>, line: &Line, by: Option<&str>| {
        for span in (spans.iter_mut()).filter(|span| span.to.is_none()) {
            if by.is_none_or(|by| span.by == by) {
                span.to = Some(line.ts);
                span.to_id = Some(line.id);
            }
        }
    };
    for line in ordered.values().copied() {
        let read = event(line);
        if matches!(read, Some(Event::Close { .. } | Event::Claim { .. }))
            || matches!(read, Some(Event::Move { to, .. }) if CLOSED.contains(&to))
        {
            end(&mut spans, line, None);
            continue;
        }
        if line.kind != "system" {
            continue;
        }
        if let Some(by) = reserves(line) {
            let others: Vec<String> = (spans.iter())
                .filter(|span| span.to.is_none() && span.by != by)
                .map(|span| span.by.clone())
                .collect();
            for other in &others {
                end(&mut spans, line, Some(other));
            }
            if !spans.iter().any(|span| span.to.is_none() && span.by == by) {
                spans.push(Span {
                    by: by.into(),
                    role: "reserved".into(),
                    from: line.ts,
                    from_id: line.id,
                    to: None,
                    to_id: None,
                    uncertain: false,
                });
            }
        } else if let Some((by, rest)) = line.text.split_once(RELEASED).filter(|(by, _)| handle(by))
        {
            let word = rest.split_once(" (").map_or(rest, |(word, _)| word);
            if word == EVERY_ROLE || word == "reserved" {
                end(&mut spans, line, Some(by));
            }
        }
    }
    spans
}

#[cfg(test)]
mod tests;
