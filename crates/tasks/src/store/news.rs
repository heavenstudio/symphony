//! What `tasks wait` polls between its looks ([`Store::news`]): whether a look could find anything
//! for the waiting session, by one indexed read. A look reads the whole board, so it is made only
//! for a change the session could hear of: a board with dozens of waiters makes a look for the one
//! a write is for, and none for a heartbeat.

use super::postgres::news as pg;
use super::statement::Statement;
use super::{Error, Store};
use serde::Deserialize;
use serde_json::{Value, json};

/// The board as one poll of a waiting session found it.
#[derive(Clone, Debug, Deserialize)]
pub struct News {
    /// Moves with every write that changes a board input, but a heartbeat and the waiter's own.
    mark: u64,
    here: bool,
    address: Option<String>,
    /// Whether a line queued for it is due: one a look could not print.
    due: bool,
    /// None only as the statement answers, where the mark stood still.
    heard: Option<Heard>,
}

/// What a session could hear: its statement says each part ([`pg::news`]).
#[derive(Clone, Debug, Deserialize, PartialEq)]
struct Heard {
    watches: bool,
    tasks: Value,
    said: Option<i64>,
}

impl News {
    /// Whether a look now could say what one made at `before` did not.
    pub fn since(&self, before: &News) -> bool {
        self.due
            || (self.here, &self.address) != (before.here, &before.address)
            || self.heard != before.heard
            || (self.watches() && self.mark != before.mark)
    }

    /// Whether the session hears of more than its own tasks and posts: any write is news to it, and
    /// it looks at a steady pace besides, as some of that changes with time alone.
    pub fn watches(&self) -> bool {
        self.heard.as_ref().is_none_or(|heard| heard.watches)
    }
}

impl Store {
    /// The board as `handle`'s poll finds it now. What the session could hear is read only where a
    /// write came since `before`, the poll before this one.
    pub fn news(&self, handle: &str, before: Option<&News>) -> Result<News, Error> {
        let vars = json!({"handle": handle, "now": self.now(), "chat": false,
            "mark": before.map(|before| before.mark)});
        let mut news: News =
            self.retrying(|| self.read(Statement::from(pg::news()), vars.clone()))?;
        if news.heard.is_none() {
            news.heard = before.and_then(|before| before.heard.clone());
        }
        Ok(news)
    }
}
