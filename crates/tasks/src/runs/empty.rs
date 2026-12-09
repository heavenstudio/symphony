//! Successful test commands that report no tests: all Cargo suites have zero executed tests,
//! or a selecting recipe owes a completed-check report and supplies none. Unknown output proves
//! neither: selecting recipes declare their contract. A process exit remains its own.

use std::fs::OpenOptions;
use std::path::{Path, PathBuf};

/// A selecting wrapper appends `ran` and a newline here after a selected check succeeds.
pub const REPORT_VAR: &str = "SYMPHONY_CHECK_REPORT";

/// A report unique to one operation, beside its record and lease.
pub fn report(folder: &Path, id: &str) -> PathBuf {
    folder
        .join(crate::cli::machine_work::recorded::OPERATIONS)
        .join(format!("{id}.checks"))
}

/// At least one selected check completed, including a check that prints nothing.
pub fn completed(path: &Path) -> bool {
    use std::io::Read as _;
    let Ok(file) = super::regular(path, OpenOptions::new().read(true)) else {
        return false;
    };
    let mut line = String::new();
    file.take(4096).read_to_string(&mut line).is_ok() && line.lines().any(|line| line == "ran")
}

/// Why a successful command ran no tests, when every Cargo suite says zero executed tests.
/// An incomplete suite is not evidence of an empty run; its actual failure stays a failure.
pub fn read(log: &Path) -> Option<String> {
    let tests = super::suites::read(log)?;
    tests
        .suites
        .iter()
        .all(|suite| !suite.error && suite.passed == 0 && suite.failed == 0)
        .then(|| "no tests ran: every reported suite has zero executed tests".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn only_complete_suites_with_zero_executed_tests_are_empty() {
        let dir = super::super::tests::scratch("empty-tests");
        let log = dir.join("log");
        for (text, empty) in [
            ("", false),
            ("quiet check succeeded", false),
            ("symphony: no tests ran: clean tree\n", false),
            ("symphony: no tests ran: \n", false),
            (
                "     Running tests/a.rs (/tmp/a-hash)\nrunning 0 tests\ntest result: ok. 0 passed; 0 failed; 2 ignored; 0 measured; 9 filtered out; finished in 0.00s\n",
                true,
            ),
            (
                "     Running tests/a.rs (/tmp/a-hash)\nrunning 0 tests\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 9 filtered out; finished in 0.00s\n     Running tests/b.rs (/tmp/b-hash)\nrunning 1 test\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n",
                false,
            ),
            (
                "     Running tests/a.rs (/tmp/a-hash)\nsymphony: no tests ran: skipped step\n",
                false,
            ),
        ] {
            fs::write(&log, text).unwrap();
            assert_eq!(read(&log).is_some(), empty, "{text}");
        }
        assert_eq!(read(&dir.join("absent")), None);
        let link = dir.join("link");
        std::os::unix::fs::symlink(&log, &link).unwrap();
        assert_eq!(read(&link), None);
        assert!(!completed(&link));
        for (text, expected) in [("", false), ("ran\n", true), ("running\n", false)] {
            fs::write(&log, text).unwrap();
            assert_eq!(completed(&log), expected);
        }
    }
}
