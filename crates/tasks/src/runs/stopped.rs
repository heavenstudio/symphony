//! Which ends are a stop by somebody ([`by`]), and what such a run's log says had failed by then
//! (docs/workflow/TASKS.md, *What clears a red run*), read once as the run ended ([`read`]): the
//! first failure, by the line its runner says it with as it happens ([`failure`]), since a stop
//! comes before the report [`super::suites`] reads. With one the run stays a red, so a stop
//! clears no failure.

use super::regular;
use crate::cli::machine_work::recorded::Stopped;
use std::fs::OpenOptions;
use std::io::{BufRead as _, BufReader};
use std::path::Path;

/// How many characters of the failure's line are kept.
const WIDTH: usize = 240;

/// Whether a command that ended so was stopped by somebody: SIGINT or SIGTERM, or the exit a shell
/// reports one by (130, 143). A SIGKILL is none: the system's for want of memory and a timeout's
/// last one look the same.
pub fn by(exit_code: Option<i32>, signal: Option<i32>) -> bool {
    matches!(
        (exit_code, signal),
        (_, Some(2 | 15)) | (Some(130 | 143), None)
    )
}

/// What the log at `log` says: none when it is no regular file or cannot be read, so nothing tells
/// whether anything had failed. It is read through no link and never waits on a FIFO.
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
            let failed = Some(super::kept(line, WIDTH));
            return Some(Stopped { failed });
        }
    }
}

/// Whether `line`, its indent cut, may be a runner's of a failure. It errs toward one: a run held
/// red for a line that was none is run again, and a failure missed is cleared.
///
/// - rustc's `error[CODE]` and Cargo's `error: could not compile`, after which Cargo goes on. No
///   other `error:`, as `just` says one of the stop itself.
/// - libtest's `FAILED`, wherever it stands.
/// - nextest's status before its ` [`: `FAIL`, `TIMEOUT` or a signal's name, alone or among others
///   (`FAIL + LEAK`, `TRY 1 FAIL`), but the SIGINT and SIGTERM by which the stop ended a test.
/// - vitest's `FAIL ` and `× `.
/// - TAP's `not ok`, as node's runner says it, but one marked `# TODO` or `# SKIP`.
fn failure(line: &str) -> bool {
    let status = line.split_once(" [").is_some_and(|(status, _)| {
        status.split([' ', '-']).any(|word| {
            matches!(word, "FAIL" | "TIMEOUT")
                || (word.starts_with("SIG") && !matches!(word, "SIGINT" | "SIGTERM"))
        })
    });
    status
        || line.contains("FAILED")
        || ["error[", "error: could not compile", "FAIL ", "× "]
            .iter()
            .any(|start| line.starts_with(start))
        || (line.starts_with("not ok ") && !line.contains(" # TODO") && !line.contains(" # SKIP"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn a_stop_is_an_interrupt_or_a_terminate_alone() {
        for (exit, signal) in [
            (Some(130), None),
            (Some(143), None),
            (None, Some(libc::SIGINT)),
            (None, Some(libc::SIGTERM)),
        ] {
            assert!(by(exit, signal), "{exit:?} {signal:?}");
        }
        for (exit, signal) in [
            (Some(0), None),
            (Some(2), None),
            (Some(15), None),
            (Some(101), None),
            (Some(124), None),
            (Some(129), None),
            (Some(137), None),
            (None, Some(libc::SIGHUP)),
            (None, Some(libc::SIGKILL)),
            (None, Some(libc::SIGSEGV)),
            (None, None),
        ] {
            assert!(!by(exit, signal), "{exit:?} {signal:?}");
        }
    }

    #[test]
    fn a_stopped_runs_log_says_the_first_failure_or_that_there_was_none() {
        let dir = super::super::tests::scratch("stopped-tests");
        let log = dir.join("log");
        let read_of = |text: &str| {
            fs::write(&log, text).unwrap();
            read(&log).expect("a log that reads").failed
        };
        for line in [
            "error[E0308]: mismatched types",
            "error: could not compile `c` (lib) due to 1 previous error",
            "test a::b ... FAILED",
            "a::b --- FAILED",
            "FAILED",
            "        FAIL [   0.012s] (1/1) c t",
            " FAIL + LEAK [   0.012s] (1/1) c t",
            "   LEAK-FAIL [   0.012s] (1/1) c t",
            "  TRY 1 FAIL [   0.012s] (1/1) c t",
            "     TIMEOUT [ 300.002s] (1/9) c t",
            "     SIGABRT [   0.012s] (1/1) c t",
            "     SIGSEGV [   0.012s] (1/1) c t",
            "     SIGTRAP [   0.012s] (1/1) c t",
            "      SIGILL [   0.012s] (1/1) c t",
            "     SIGKILL [   0.012s] (1/1) c t",
            " FAIL  src/a.test.ts > says why",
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
            "        PASS [   0.012s] (1/1) c t",
            "     SIGTERM [   0.012s] (1/1) c t",
            "      SIGINT [   0.012s] (1/1) c t",
            "   ✓ says why 12ms",
            "ok 2 - says why",
            "not ok 2 - says why # TODO later",
            "not ok 2 - says why # SKIP here",
            "error: recipe `test-rs` was terminated on line 62 by signal 15",
        ] {
            assert_eq!(read_of(line), None, "{line}");
        }
        let long = read_of(&format!("not ok 1 - {}", "é".repeat(WIDTH))).unwrap();
        assert_eq!(long.chars().count(), WIDTH);
        let controls = read_of("test a::\0b\u{7} ... FAILED\n");
        assert_eq!(controls.as_deref(), Some("test a::b ... FAILED"));
        assert_eq!(read(&dir.join("absent")), None);
    }
}
