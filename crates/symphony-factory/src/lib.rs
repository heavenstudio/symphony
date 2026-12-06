//! Personal factory authority. Native clients supply a private database path and JSON commands;
//! no network, process, hosted identity or shared board is involved. See the crate README.
#![deny(unsafe_code)]

use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};
use std::path::Path;

mod ffi;

#[cfg(test)]
mod tests;

/// One connection to an app-owned factory. Open a separate connection for another thread.
pub struct Factory {
    db: Connection,
}

// JSON revisions must remain exact in JavaScript clients as well as native clients.
const MAX_REVISION: i64 = 9_007_199_254_740_991;

const SCHEMA: &str = "
CREATE TABLE factory(identity TEXT PRIMARY KEY NOT NULL);
INSERT INTO factory VALUES(lower(hex(randomblob(16))));
CREATE TABLE tasks(id TEXT PRIMARY KEY NOT NULL, title TEXT NOT NULL,
    body TEXT NOT NULL, revision INTEGER NOT NULL CHECK(revision > 0));
CREATE TABLE messages(id INTEGER PRIMARY KEY, task TEXT NOT NULL REFERENCES tasks(id),
    kind TEXT NOT NULL, text TEXT NOT NULL);
CREATE TABLE receipts(id TEXT PRIMARY KEY NOT NULL, request TEXT NOT NULL, result TEXT NOT NULL);
PRAGMA user_version=1;";

impl Factory {
    /// The caller chooses an application-private path. New databases get their own identity.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, String> {
        let mut db = Connection::open(path).map_err(|e| e.to_string())?;
        db.execute_batch(
            "PRAGMA foreign_keys=ON; PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL;",
        )
        .map_err(|e| e.to_string())?;
        let tx = db
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .map_err(|e| e.to_string())?;
        let version: i64 = tx
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        match version {
            0 => tx.execute_batch(SCHEMA).map_err(|e| e.to_string())?,
            1 => (),
            _ => return Err(format!("Unsupported factory schema {version}")),
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(Self { db })
    }

    /// Versioned JSON protocol shared by native renderers. Errors never commit partial writes.
    pub fn execute(&mut self, request: &str) -> Result<String, String> {
        if request.len() > 65_536 {
            return Err("Request exceeds 65536 bytes".into());
        }
        let mut command: Value = serde_json::from_str(request).map_err(|e| e.to_string())?;
        command.sort_all_objects();
        if command.get("version").and_then(Value::as_u64) != Some(1) {
            return Err("Unsupported protocol version".into());
        }
        let tx = self
            .db
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .map_err(|e| e.to_string())?;
        let result = dispatch(&tx, &command)?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(result.to_string())
    }
}

fn text<'a>(command: &'a Value, key: &str, max: usize) -> Result<&'a str, String> {
    command
        .get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty() && s.len() <= max && !s.contains('\0'))
        .ok_or_else(|| format!("{key} must contain 1–{max} bytes"))
}

fn identity(db: &Connection) -> rusqlite::Result<String> {
    db.query_row("SELECT identity FROM factory", [], |r| r.get(0))
}

fn task(db: &Connection, id: &str) -> rusqlite::Result<Value> {
    db.query_row(
        "SELECT id,title,body,revision FROM tasks WHERE id=?1",
        [id],
        |r| {
            Ok(
                json!({"id":r.get::<_,String>(0)?, "title":r.get::<_,String>(1)?,
            "body":r.get::<_,String>(2)?, "revision":r.get::<_,i64>(3)?}),
            )
        },
    )
}

fn event(db: &Connection, id: &str, kind: &str, message: &str) -> rusqlite::Result<()> {
    db.execute(
        "INSERT INTO messages(task,kind,text) VALUES(?1,?2,?3)",
        params![id, kind, message],
    )?;
    Ok(())
}

/// The bundled deterministic worker: trim whitespace, uppercase the initial Unicode character,
/// and append punctuation. This edits the task's own document, never an arbitrary filesystem path.
fn edit(body: &str) -> String {
    let body = body.trim();
    let mut chars = body.chars();
    let mut result = chars
        .next()
        .map(char::to_uppercase)
        .map(Iterator::collect::<String>)
        .unwrap_or_default();
    result.push_str(chars.as_str());
    if !result.ends_with(['.', '!', '?']) {
        result.push('.');
    }
    result
}

fn dispatch(db: &Connection, c: &Value) -> Result<Value, String> {
    let factory = identity(db).map_err(|e| e.to_string())?;
    let op = text(c, "op", 32)?;
    if op == "list" {
        let mut query = db
            .prepare("SELECT id FROM tasks ORDER BY rowid")
            .map_err(|e| e.to_string())?;
        let rows = query
            .query_map([], |r| r.get::<_, String>(0))
            .map_err(|e| e.to_string())?;
        let tasks = rows
            .map(|id| task(db, &id?))
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(|e| e.to_string())?;
        return Ok(json!({"version":1,"factory":factory,"tasks":tasks}));
    }
    if text(c, "factory", 32)? != factory {
        return Err("Wrong factory authority".into());
    }
    if !matches!(op, "create" | "thread" | "message" | "preview" | "apply") {
        return Err("Unknown operation".into());
    }
    let writing = matches!(op, "create" | "message" | "apply");
    let canonical = c.to_string();
    let request_id = if writing {
        text(c, "request_id", 128)?
    } else {
        ""
    };
    if writing {
        let prior: Option<(String, String)> = db
            .query_row(
                "SELECT request,result FROM receipts WHERE id=?1",
                [request_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        if let Some((request, result)) = prior {
            if request != canonical {
                return Err("Request ID already used for another command".into());
            }
            return serde_json::from_str(&result).map_err(|e| e.to_string());
        }
    }
    let value = operation(db, c, op)?;
    let result = json!({"version":1,"factory":factory,"result":value});
    if writing {
        db.execute(
            "INSERT INTO receipts(id,request,result) VALUES(?1,?2,?3)",
            params![request_id, canonical, result.to_string()],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(result)
}

fn operation(db: &Connection, c: &Value, op: &str) -> Result<Value, String> {
    let value = if op == "create" {
        let title = text(c, "title", 240)?;
        let body = text(c, "body", 16384)?;
        let id: String = db
            .query_row("SELECT lower(hex(randomblob(16)))", [], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        db.execute(
            "INSERT INTO tasks(id,title,body,revision) VALUES(?1,?2,?3,1)",
            params![id, title, body],
        )
        .map_err(|e| e.to_string())?;
        event(db, &id, "created", title).map_err(|e| e.to_string())?;
        json!({"task":task(db,&id).map_err(|e|e.to_string())?})
    } else {
        let id = text(c, "task", 32)?;
        let record = task(db, id).map_err(|e| e.to_string())?;
        match op {
            "thread" => {
                let mut q = db
                    .prepare("SELECT id,kind,text FROM messages WHERE task=?1 ORDER BY id")
                    .map_err(|e| e.to_string())?;
                let rows = q.query_map([id], |r| Ok(json!({"id":r.get::<_,i64>(0)?,"kind":r.get::<_,String>(1)?,"text":r.get::<_,String>(2)?}))).map_err(|e|e.to_string())?;
                json!({"task":record,"messages":rows.collect::<rusqlite::Result<Vec<_>>>().map_err(|e|e.to_string())?})
            }
            "preview" => {
                json!({"task":record,"after":edit(record["body"].as_str().ok_or("Invalid stored body")?)})
            }
            "message" | "apply" => {
                let revision = c
                    .get("expected_revision")
                    .and_then(Value::as_i64)
                    .filter(|n| (1..=MAX_REVISION).contains(n))
                    .ok_or("expected_revision must be an exact positive JSON integer")?;
                if record["revision"].as_i64() != Some(revision) {
                    return Err("Stale task revision".into());
                }
                if revision == MAX_REVISION {
                    return Err("Task revision limit reached".into());
                }
                if op == "message" {
                    event(db, id, "message", text(c, "text", 16384)?).map_err(|e| e.to_string())?;
                    db.execute("UPDATE tasks SET revision=revision+1 WHERE id=?1", [id])
                        .map_err(|e| e.to_string())?;
                } else {
                    let next = edit(record["body"].as_str().ok_or("Invalid stored body")?);
                    if text(c, "after", 32768)? != next {
                        return Err("Displayed edit does not match local worker".into());
                    }
                    if record["body"] == next {
                        return Err("Document already meets the local rule".into());
                    }
                    db.execute(
                        "UPDATE tasks SET body=?1,revision=revision+1 WHERE id=?2",
                        params![next, id],
                    )
                    .map_err(|e| e.to_string())?;
                    event(db, id, "applied", &next).map_err(|e| e.to_string())?;
                }
                json!({"task":task(db,id).map_err(|e|e.to_string())?})
            }
            _ => return Err("Unknown operation".into()),
        }
    };
    Ok(value)
}
