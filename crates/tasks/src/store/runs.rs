//! The runs the board's machines recorded, in the table of [`crate::schema::RUNS`]: written by a
//! recorder alone (`cli/recorder.rs`), with the ends a board command sends for one that could not
//! ([`recorded::send`]), and read beside a work folder's own ([`recorded::with_board`]).

use super::postgres::{Pg, runs as pg};
use super::statement::Statement;
use super::{Error, Failure, Store};
use crate::cli::machine_work::recorded::{self, Record};
use serde_json::{Value, json};

/// How long a run stays on the board after it was last written, in seconds: past any tip still
/// waiting to land.
pub(crate) const KEEP_RUNS: f64 = 30.0 * 24.0 * 3600.0;

impl Store {
    /// `record` as its operation is now, by one try: said again at its recorder's next time.
    pub(crate) fn run_once(&self, record: &Record) -> Result<(), Error> {
        match self.write_run(record) {
            Ok(()) => Ok(()),
            Err(Failure::Again) => Err(Error::Db("the board moved under it".into())),
            Err(Failure::Stop(error)) => Err(error),
        }
    }

    /// `record` as its operation is now, kept on the board however often another write passes it.
    /// Refused on a board without the step.
    pub fn keep_run(&self, record: &Record) -> Result<(), Error> {
        self.retrying(|| self.write_run(record))
    }

    fn write_run(&self, record: &Record) -> Result<(), Failure> {
        let vars = json!({"id": record.operation_id, "record": record, "keep": KEEP_RUNS});
        let write = Statement::from(Pg::script(pg::WRITE)).naming(&pg::TABLES);
        self.transact::<bool>(write, vars).map(|_| ())
    }

    /// The runs the board keeps for `tasks`, and those at `commits` whoever ran them: an
    /// unfinished one only while its recorder said it goes on within [`recorded::RETAIN`]. A
    /// row this build cannot read as a run is passed over. None on a board without the step.
    pub fn runs_of(&self, tasks: &[String], commits: &[&str]) -> Result<Vec<Record>, Error> {
        let vars = reading(tasks, commits);
        let rows: Vec<Value> = self.retrying(|| {
            let read = Statement::from(Pg::script(pg::READ)).reading_where_present(&pg::TABLES);
            self.read(read, vars.clone())
        })?;
        Ok(records(&rows))
    }
}

/// The variables of a read of the runs of `tasks` and those at `commits`.
pub(super) fn reading(tasks: &[String], commits: &[&str]) -> Value {
    json!({"tasks": tasks, "commits": commits, "going": recorded::RETAIN})
}

/// The runs `rows` hold, one this build cannot read as a run passed over.
pub(super) fn records(rows: &[Value]) -> Vec<Record> {
    (rows.iter())
        .filter_map(|row| crate::objects::read::<Record>(row).ok())
        .filter(|run| run.valid(&run.operation_id))
        .collect()
}
