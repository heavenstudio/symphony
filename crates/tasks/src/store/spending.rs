//! The tokens sessions spent ([`crate::usage`]): added by a beat in its own transaction
//! ([`pg::SPEND`]), read back by task and by session.

use super::postgres::spending as pg;
use super::statement::Statement;
use super::{Error, REFUSED, Store};
use crate::health::FINISHED;
use crate::rows::UsageRow;
use crate::stages::{Line, MOVED, into_review};
use crate::usage::reread::{Counted, Key, Sum};
use crate::usage::{Prices, Spend, Spent, Tally};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// What a re-read reads of the board for a handle ([`Store::reread_history`]): its kind, and each
/// task the threads name it on, with the task's priority and its thread's system and verdict lines.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RereadHistory {
    pub kind: String,
    pub tasks: Vec<(String, i64, Vec<Line>)>,
}

/// One row of a re-read's write, as its statement reads it.
fn row((slug, role, round, model, speed): &Key, sum: &Sum) -> Value {
    let t = &sum.tokens;
    json!({"slug": slug, "role": role, "round": round, "model": model, "speed": speed,
           "input": t.input, "cache_write_5m": t.cache_write_5m, "cache_write_1h": t.cache_write_1h,
           "cache_read": t.cache_read, "output": t.output, "calls": t.calls,
           "first": sum.first, "last": sum.last})
}

/// [`pg::SPEND`]'s variables, beside the beat's own.
pub(super) fn vars(vars: &mut Value, spent: &[Spent]) {
    vars["spent"] = json!(spent);
    vars["finished"] = json!(FINISHED);
    vars["moved"] = json!(MOVED);
    vars["into_review"] = json!(into_review());
}

impl Store {
    /// The rows of the tokens spent on `slugs`, by handle, task, role, model, speed and round.
    pub fn spent_on(&self, slugs: &[&str]) -> Result<Vec<UsageRow>, Error> {
        if slugs.is_empty() {
            return Ok(Vec::new());
        }
        self.retrying(|| self.read(Statement::from(pg::spent_on()), json!({"slugs": slugs})))
    }

    /// The rows of the tokens spent on `slugs` ([`Store::spent_on`]) and their tally at `prices`,
    /// a floor where some of their calls have no reader ([`Store::unread_on`]): a task's figures,
    /// its subtasks' with them, as `tasks show` and the task page both say them.
    pub fn tally_on(
        &self,
        slugs: &[&str],
        prices: &Prices,
    ) -> Result<(Vec<UsageRow>, Tally), Error> {
        let spent = self.spent_on(slugs)?;
        let mut tally = Tally::at(&spent, prices);
        tally.floor = self.unread_on(slugs)?;
        Ok((spent, tally))
    }

    /// What each of `slugs` took, its subtasks' with it as its page counts them, and what that
    /// cost at the prices every build embeds: one read however many are asked, which the board's
    /// cards make for those drawn. One that took none is left out; a subtask asked for beside its
    /// parent counts in both.
    pub fn spent_under(&self, slugs: &[&str]) -> Result<BTreeMap<String, Spend>, Error> {
        if slugs.is_empty() {
            return Ok(BTreeMap::new());
        }
        let answer: Value = self.retrying(|| {
            self.read_together(Statement::from(pg::spent_under()), json!({"slugs": slugs}))
        })?;
        let unread = || Error::Db("the tokens' read is not in the board's shape".into());
        let rows: Vec<UsageRow> =
            crate::objects::read(answer.get("rows").ok_or_else(unread)?).map_err(|_| unread())?;
        let mut parents = BTreeMap::new();
        for under in answer
            .get("under")
            .and_then(Value::as_array)
            .ok_or_else(unread)?
        {
            let text = |name: &str| under.get(name).and_then(Value::as_str);
            parents.insert(
                text("slug").ok_or_else(unread)?,
                text("parent").ok_or_else(unread)?,
            );
        }
        let prices = Prices::embedded();
        let mut by: BTreeMap<String, Spend> = BTreeMap::new();
        for row in &rows {
            let spend = row.spend(prices);
            let parent = parents.get(row.slug.as_str()).copied();
            for slug in [Some(row.slug.as_str()), parent].into_iter().flatten() {
                if slugs.contains(&slug) {
                    by.entry(slug.to_owned()).or_default().add(&spend);
                }
            }
        }
        Ok(by)
    }

    /// The tokens each of `handles` spent, all told, and what they cost at the prices every build
    /// embeds, each row priced by its own model and speed; one that spent none is left out.
    pub fn spent_by(&self, handles: &[&str]) -> Result<BTreeMap<String, Spend>, Error> {
        if handles.is_empty() {
            return Ok(BTreeMap::new());
        }
        let rows: Vec<UsageRow> = self
            .retrying(|| self.read(Statement::from(pg::spent_by()), json!({"handles": handles})))?;
        let prices = Prices::embedded();
        let mut by = BTreeMap::new();
        for row in &rows {
            by.entry(row.handle.clone())
                .or_insert_with(Spend::default)
                .add(&row.spend(prices));
        }
        Ok(by)
    }

    /// Whether some of the calls made on `slugs` have no reader: a session launched on one of them
    /// is a Codex agent's, with no reader or only an on-demand T3 rollout reading. One read however
    /// many are asked.
    pub fn unread_on(&self, slugs: &[&str]) -> Result<bool, Error> {
        if slugs.is_empty() {
            return Ok(false);
        }
        let vars = json!({"slugs": slugs, "unread": crate::usage::UNREAD});
        self.retrying(|| self.read_together(Statement::from(pg::unread_on()), vars.clone()))
    }

    /// The handle the key `key` (a Claude Code session's or agent's id) was bound to: one still on
    /// the board, else the last that left; none when no session was bound to it.
    pub fn handle_of_key(&self, key: &str) -> Result<Option<String>, Error> {
        self.retrying(|| {
            self.read_together(Statement::from(pg::handle_of_key()), json!({"agent": key}))
        })
    }

    /// What a re-read of `handle`'s session needs of the board ([`RereadHistory`]): every task the
    /// threads name it on, and `on`, given by hand, whether they do or not.
    pub fn reread_history(&self, handle: &str, on: Option<&str>) -> Result<RereadHistory, Error> {
        let answer: Value = self.retrying(|| {
            self.read_together(
                Statement::from(pg::reread_history()),
                json!({"handle": handle, "on": on}),
            )
        })?;
        let unread = || Error::Db("the re-read's history is not in the board's shape".into());
        let mut history = RereadHistory {
            kind: answer["kind"].as_str().unwrap_or("worker").to_string(),
            tasks: Vec::new(),
        };
        for task in answer["tasks"].as_array().ok_or_else(unread)? {
            let lines = (task["lines"].as_array().ok_or_else(unread)?.iter())
                .map(super::report_lines::line_of)
                .collect::<Option<Vec<Line>>>()
                .ok_or_else(unread)?;
            history.tasks.push((
                task["slug"].as_str().ok_or_else(unread)?.to_string(),
                task["priority"].as_i64().unwrap_or(2),
                lines,
            ));
        }
        Ok(history)
    }

    /// A re-read of `handle`'s session written by `actor` in one transaction: each row's gain added,
    /// what the beats counted on the handle with no task (each in the role it was counted in)
    /// moved to the stretch given by hand, and each of `lines` (a task and its words) put on that
    /// task's thread by `actor`.
    /// Refused, writing nothing, where the handle's tokens on no task hold less than moves, and,
    /// given by hand (`on`), to an actor who does not orchestrate that task.
    pub fn record_reread(
        &self,
        actor: &str,
        handle: &str,
        counted: &Counted,
        lines: &[(String, String)],
        on: Option<&str>,
    ) -> Result<(), Error> {
        let rows = |sums: &BTreeMap<Key, Sum>| -> Vec<Value> {
            sums.iter().map(|(key, sum)| row(key, sum)).collect()
        };
        let moved: Vec<Value> = (counted.moved.iter())
            .map(|((key, from), sum)| {
                let mut row = row(key, sum);
                row["from"] = json!(from);
                row
            })
            .collect();
        let lines: Vec<Value> = (lines.iter())
            .map(|(slug, text)| json!({"slug": slug, "text": text}))
            .collect();
        let vars = self.acting(
            actor,
            (self.clock)(),
            json!({
                "handle": handle, "on": on, "add": rows(&counted.add),
                "moved": moved, "lines": lines,
                "not_orchestrating": format!(
                    "{REFUSED}{actor} does not orchestrate {}: a stretch is counted on a task by \
                     hand by its orchestrator", on.unwrap_or_default()
                ),
                "short": format!(
                    "{REFUSED}{handle}'s tokens on no task hold less than the beats' calls this \
                     moves: nothing was written"
                ),
            }),
        );
        let pg = pg::reread();
        let posts = !lines.is_empty();
        self.retrying(|| {
            self.transact::<Value>(
                Statement::from(pg.clone()).posting_when(posts),
                vars.clone(),
            )
        })
        .map(|_| ())
    }
}
