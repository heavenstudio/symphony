//! Who writes a board: each program that opens it to write keeps a line in the `writer` table
//! (`writer:[host, path]`), naming the program, where it is, the schema it was built at, its host and
//! when it was last seen, so `tasks migrate` can name each writer the move would leave behind before
//! it moves anything ([`Store::writers_behind`]).
//!
//! The line arrives with schema [`SINCE`]: a build below it never writes one, and a board below it
//! has no table to hold one. It is read in the opening's one read of the board's schema
//! (`postgres::writers::OPENING`) and written only when it is missing, names another schema, or is
//! [`EVERY`] old, so a board command adds no request in the common case and "last seen" is good to the hour. A writer
//! refused a board behind its build (a project's live board that only `tasks migrate` moves) still
//! writes its line, so a rebuilt writer stops counting as behind once it has run; one refused a board
//! ahead of its build writes nothing, refused before any write. The table is schemaless and its line
//! is written without the schema guard, as builds of other schemas write it; it has no event, so a
//! line written moves no board marker. Its times are this machine's clock ([`seen_now`]).
//!
//! A program an installed release holds is named by its path (`releases/NAME/bin/PROGRAM`,
//! [`release_of`]), so the lines say which releases work the board, from any machine: a command of
//! an older one says so ([`Store::older_release`]), its newer read in the opening's one read, and a
//! release's refresh names the hosts still behind it ([`hosts_behind`]).

use super::statement::Statement;
use super::{Failure, Store};
use crate::board_health::ago;
use crate::schema::{Access, Schema};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

/// The schema the record arrives with: a build below it writes no line.
pub const SINCE: i64 = 18;
// A build whose schema is below the record's would write no line at all.
const _: () = assert!(crate::schema::VERSION >= SINCE);

/// How old a line is, in seconds, before an opening writes it again: an hour.
pub const EVERY: f64 = 3600.0;

/// How recently a writer was seen, in seconds, for `tasks migrate` to count it: a week.
pub const RECENT: f64 = 7.0 * 24.0 * 3600.0;

/// How recently a release was seen, in seconds, for it to count as one that works the board: a day,
/// so one gone back from stops being the newest a day after its last command.
const WORKS: f64 = 24.0 * 3600.0;

/// The time a line is seen at and a migrate reads lines by: this machine's clock, never a store's
/// own ([`super::Clock`], which a test or `TASKS_NOW` pins), since a line says when a program on
/// the machine last ran, and an opening never reads the store's clock: a rule's first read of it is
/// its own.
pub(super) fn seen_now() -> f64 {
    super::now()
}

/// A program that opens a board, as its line names it: its file name and where it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    pub name: String,
    pub path: String,
}

impl Program {
    /// This process's: the executable it runs, its links resolved, else the name it was started by.
    pub fn this() -> Program {
        static THIS: OnceLock<Program> = OnceLock::new();
        THIS.get_or_init(|| {
            let exe = std::env::current_exe()
                .ok()
                .map(|exe| exe.canonicalize().unwrap_or(exe))
                .or_else(|| std::env::args_os().next().map(Into::into));
            match exe {
                Some(exe) => Program::at(&exe),
                None => Program::named("unknown", "unknown"),
            }
        })
        .clone()
    }

    /// The program at `path`, named by its file name.
    pub fn at(path: &Path) -> Program {
        let name = path.file_name().unwrap_or(path.as_os_str());
        Program::named(&name.to_string_lossy(), &path.to_string_lossy())
    }

    pub fn named(name: &str, path: &str) -> Program {
        Program {
            name: name.into(),
            path: path.into(),
        }
    }
}

/// A writer's line, as the board keeps it.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Writer {
    /// The program's file name.
    pub program: String,
    /// Where the program is, on `host`.
    pub path: String,
    pub host: String,
    /// The schema the program was built at.
    pub schema: i64,
    /// When it last opened the board to write, by this machine's clock ([`seen_now`]).
    pub seen: f64,
}

/// What the opening's read found of its own line: no table to hold one (a board below [`SINCE`], or
/// not made yet), or the table and the line in it, if any.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Line {
    NoTable,
    Held(Option<Kept>),
}

/// The part of a line that says whether to write it again.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub(super) struct Kept {
    schema: i64,
    seen: f64,
}

/// The release whose folder holds the program at `path`, `…/releases/NAME/bin/PROGRAM`: none for
/// any other build.
pub fn release_of(path: &str) -> Option<&str> {
    let mut parts = path.rsplit('/').skip(1);
    let (bin, name, releases) = (parts.next()?, parts.next()?, parts.next()?);
    (bin == "bin" && releases == "releases" && cut(name).is_some()).then_some(name)
}

/// When the release `name` was cut, `release-DAY` or `release-DAY.N`: its day, then its number that
/// day.
fn cut(name: &str) -> Option<(&str, u32)> {
    let rest = name.strip_prefix("release-")?;
    let (day, number) = rest.split_once('.').unwrap_or((rest, "1"));
    let dated = day.len() == 10
        && (day.bytes().enumerate()).all(|(at, byte)| {
            if at == 4 || at == 7 {
                byte == b'-'
            } else {
                byte.is_ascii_digit()
            }
        });
    let number = number.parse().ok()?;
    dated.then_some((day, number))
}

/// The writers of `lines` on hosts other than `host` that a release older than `release` last ran
/// on, seen in the day before `now`: each host's last line of a release, by host, unless a `tasks`
/// of a checkout's build ran there since. Any other program outside a release (`symphony-github`, a
/// project's own) runs beside whichever `tasks` the host has, so its line says nothing of it.
pub fn hosts_behind(lines: Vec<Writer>, release: &str, host: &str, now: f64) -> Vec<Writer> {
    let mut last: BTreeMap<String, Writer> = BTreeMap::new();
    for line in lines {
        let tells = release_of(&line.path).is_some() || line.program == "tasks";
        if line.host == host || now - line.seen > WORKS || !tells {
            continue;
        }
        if last
            .get(&line.host)
            .is_none_or(|kept| kept.seen < line.seen)
        {
            last.insert(line.host.clone(), line);
        }
    }
    last.into_values()
        .filter(|line| release_of(&line.path).is_some_and(|own| cut(own) < cut(release)))
        .collect()
}

/// The opening's read's variables, for `program` on `host`: with `since`, from when the releases
/// that work the board are read, for a release's own program alone.
pub(super) fn opening_vars(program: &Program, host: &str) -> Value {
    let mut vars = json!({"host": host, "path": program.path});
    if release_of(&program.path).is_some() {
        vars["since"] = json!(seen_now() - WORKS);
    }
    vars
}

/// The newest release that works the board, as the same read answered, where it is newer than the
/// one `program` is of.
pub(super) fn newer(answer: &[Value], program: &Program) -> Option<String> {
    let own = cut(release_of(&program.path)?)?;
    let paths = answer.last()?.get(3)?.as_array()?;
    (paths.iter())
        .filter_map(|path| release_of(path.as_str()?))
        .filter(|name| cut(name) > Some(own))
        .max_by_key(|name| cut(name))
        .map(str::to_string)
}

/// What a command of the release at `path` says where `newer` works the board: both, and how its
/// machine takes the newer.
fn older(path: &str, newer: &str) -> Option<String> {
    let own = release_of(path)?;
    let (machine, _) = path.rsplit_once("/releases/")?;
    Some(format!(
        "this command is {own}'s, older than {newer}, which works this board too: install {newer} \
         in {machine}/releases and point {machine}/current at it ({}, docs/workflow/RELEASES.md, \
         \"Another machine that works a board\")",
        env!("CARGO_PKG_REPOSITORY")
    ))
}

/// The board's version, the line and the board's additive steps `postgres::writers::OPENING`
/// answered with.
pub(super) fn opened(answer: &[Value]) -> (Option<i64>, Line, i64) {
    let read = answer.last().and_then(Value::as_array);
    let found = read.and_then(|read| read.first()).and_then(Value::as_i64);
    let line = match read.and_then(|read| read.get(1)) {
        Some(Value::Bool(false)) => Line::NoTable,
        Some(kept) => Line::Held(crate::objects::read(kept).ok()),
        None => Line::NoTable,
    };
    let additions = (read.and_then(|read| read.get(2)))
        .and_then(Value::as_i64)
        .unwrap_or(0);
    (found, line, additions)
}

/// Whether a writer of `schema` whose line is `line` writes it again at `now`.
pub(super) fn due(line: &Line, schema: i64, now: f64) -> bool {
    match line {
        Line::NoTable => false,
        Line::Held(None) => true,
        Line::Held(Some(kept)) => kept.schema != schema || now - kept.seen >= EVERY,
    }
}

/// The writers of `lines` behind `target` seen since `now` less [`RECENT`], `program` on `host` left
/// out (the migrate itself, rebuilt at `target` since its line was written): by program, host and
/// path.
pub(super) fn behind(
    lines: Vec<Writer>,
    target: i64,
    now: f64,
    program: &Program,
    host: &str,
) -> Vec<Writer> {
    let mut behind: Vec<Writer> = lines
        .into_iter()
        .filter(|line| line.schema < target && now - line.seen <= RECENT)
        .filter(|line| !(line.host == host && line.path == program.path))
        .collect();
    crate::order::sort_by(&mut behind, &|a, b| {
        (&a.program, &a.host, &a.path).cmp(&(&b.program, &b.host, &b.path))
    });
    behind
}

/// `tasks migrate`'s refusal to move `board` (as a refusal names it) to `target` while `behind`, never
/// empty, would be left behind, said at `now`.
pub(super) fn left_behind(board: &str, target: i64, behind: &[Writer], now: f64) -> String {
    let each: Vec<String> = behind
        .iter()
        .map(|w| {
            format!(
                "{} at schema {} ({} on {}, last seen {} ago)",
                w.program,
                w.schema,
                w.path,
                w.host,
                ago(now - w.seen)
            )
        })
        .collect();
    format!(
        "{board} has {} seen in the last week behind schema {target}, the one this migrate moves it \
         to, and each would be refused the board from then on: {}. Nothing was moved: rebuild each at \
         schema {target} and run it once, which records it, then `just tasks migrate` again; or \
         `just tasks migrate --leave-behind` moves it now and leaves them refused",
        match behind.len() {
            1 => "a writer".to_string(),
            n => format!("{n} writers"),
        },
        each.join("; ")
    )
}

impl Store {
    /// The one line a command says as this store's program is of a release older than the newest
    /// that works the board: none for the newest, or for a build that is no release's.
    pub fn older_release(&self) -> Option<String> {
        older(&self.program, self.newer.as_deref()?)
    }

    /// Every writer's line on this board, none where the table, or the board's database itself, is
    /// not there: one read.
    pub fn writers(&self) -> Result<Vec<Writer>, super::Error> {
        self.retrying(|| self.writer_lines())
    }

    fn writer_lines(&self) -> Result<Vec<Writer>, Failure> {
        let lines = Statement::from(super::postgres::writers::LINES);
        let read = self.request(lines, json!({})).map(Some);
        let Some(found) = self.absent_board(read, None)? else {
            return Ok(Vec::new());
        };
        let lines = found.last().cloned().unwrap_or(Value::Null);
        crate::objects::read(&lines)
            .map_err(|e| Failure::Stop(super::Error::Db(format!("a writer's line: {e}"))))
    }

    /// The writers seen in the last week that are behind `target`, the schema a migrate moves this
    /// board to, `program` (the migrate's) left out, as [`seen_now`] reads the time.
    pub(super) fn writers_behind(
        &self,
        target: i64,
        program: &Program,
    ) -> Result<Vec<Writer>, Failure> {
        let lines = self.writer_lines()?;
        Ok(behind(lines, target, seen_now(), program, &self.host))
    }

    /// `program`'s line, as a build of `schema` opening this board for `access`, written when `line`
    /// says it is due ([`due`]). Only a writer of [`SINCE`] or later writes one, and a line that is
    /// not written leaves the opening as it was: the board is opened all the same.
    pub(super) fn record_writer(
        &self,
        program: &Program,
        schema: &Schema,
        access: Access,
        line: &Line,
    ) {
        if access != Access::Write || schema.version() < SINCE {
            return;
        }
        let now = seen_now();
        if !due(line, schema.version(), now) {
            return;
        }
        let _ = self.request(
            Statement::from(super::postgres::writers::WRITE_LINE),
            json!({
                "host": self.host,
                "path": program.path,
                "program": program.name,
                "schema": schema.version(),
                "seen": now,
            }),
        );
    }
}

#[cfg(test)]
#[path = "writers_tests.rs"]
mod tests;
