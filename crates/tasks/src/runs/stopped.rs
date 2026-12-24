//! What the log of a run somebody stopped says of its tests by then (docs/workflow/TASKS.md, *What
//! clears a red run*), read once as the run ended ([`read`]): the first test that had failed, by
//! the line its runner says it with as it fails ([`failure`]), since a stop comes before the
//! report [`super::suites`] reads. With one the run stays a red, so a stop clears no failure.

use super::regular;
use crate::cli::machine_work::recorded::Stopped;
use std::fs::OpenOptions;
use std::io::{BufRead as _, BufReader};
use std::path::Path;

/// How many characters of the failure's line are kept.
const WIDTH: usize = 240;

/// What the log at `log` says: none when it is no regular file or cannot be read, so nothing tells
/// whether a test had failed. It is read through no link and never waits on a FIFO.
pub fn read(log: &Path) -> Option<Stopped> {
    let file = regular(log, OpenOptions::new().read(true)).ok()?;
    let mut reader = BufReader::new(file);
    let mut bytes = Vec::new();
    loop {
        bytes.clear();
        if reader.read_until(b'\n', &mut bytes).ok()? == 0 {
            return Some(Stopped { failed: None });
        }
        let line = String::from_utf8_lossy(&bytes);
        let line = line.trim();
        if failure(line) {
            let failed = Some(line.chars().take(WIDTH).collect());
            return Some(Stopped { failed });
        }
    }
}

/// Whether `line`, its indent cut, is a runner's of a test that failed: libtest's
/// `test NAME ... FAILED` (`FAILED` alone after a serial test's output), nextest's `FAIL [`,
/// `TIMEOUT [`, `SIGABRT [` or `SIGSEGV [` and the test, vitest's `× NAME`, or TAP's `not ok`, as
/// node's runner says it, but one marked `# TODO` or `# SKIP`. nextest's `SIGTERM [` and the like
/// are tests the stop itself ended.
fn failure(line: &str) -> bool {
    line == "FAILED"
        || (line.starts_with("test ") && line.ends_with(" ... FAILED"))
        || ["FAIL [", "TIMEOUT [", "SIGABRT [", "SIGSEGV [", "× "]
            .iter()
            .any(|start| line.starts_with(start))
        || (line.starts_with("not ok ") && !line.contains(" # TODO") && !line.contains(" # SKIP"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn a_stopped_runs_log_says_the_first_test_that_had_failed_or_that_none_had() {
        let dir = super::super::tests::scratch("stopped-tests");
        let log = dir.join("log");
        let read_of = |text: &str| {
            fs::write(&log, text).unwrap();
            read(&log).expect("a log that reads").failed
        };
        for line in [
            "test a::b ... FAILED",
            "FAILED",
            "        FAIL [   0.012s] (1/1) c t",
            "     TIMEOUT [ 300.002s] (1/9) c t",
            "     SIGABRT [   0.012s] (1/1) c t",
            "     SIGSEGV [   0.012s] (1/1) c t",
            "   × says why 12ms",
            "    not ok 2 - says why",
        ] {
            let text = format!("test a::a ... ok\r\n{line}\r\ntest a::c ... FAILED\n");
            assert_eq!(read_of(&text).as_deref(), Some(line.trim()));
        }
        for line in [
            "",
            "test a::b ... ok",
            "test a::b has been running for over 60 seconds",
            "it said FAILED",
            "        PASS [   0.012s] (1/1) c t",
            "     SIGTERM [   0.012s] (1/1) c t",
            "   ✓ says why 12ms",
            "ok 2 - says why",
            "not ok 2 - says why # TODO later",
            "not ok 2 - says why # SKIP here",
            "error: could not compile `c`",
        ] {
            assert_eq!(read_of(line), None, "{line}");
        }
        let long = read_of(&format!("not ok 1 - {}", "é".repeat(WIDTH))).unwrap();
        assert_eq!(long.chars().count(), WIDTH);
        assert_eq!(read(&dir.join("absent")), None);
    }
}
