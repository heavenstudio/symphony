//! A board command of an installed release says on stderr that a newer one works the board, its
//! output and its exit as they were.

use crate::children::Child as _;
use crate::{Case, scratch};
use std::path::PathBuf;

#[test]
fn a_command_of_an_older_release_names_the_newer_and_how_to_take_it_and_answers_all_the_same() {
    let c = Case::new();
    let machine = scratch("older-release").canonicalize().unwrap();
    let installed = |release: &str| -> PathBuf {
        let bin = machine.join("releases").join(release).join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::copy(env!("CARGO_BIN_EXE_tasks"), bin.join("tasks")).unwrap();
        bin.join("tasks")
    };
    let list = |program: &PathBuf| {
        let mut command = std::process::Command::of(program);
        command
            .args(["list"])
            .envs(&c.env.vars)
            .current_dir(&machine);
        let ran = command.output().unwrap();
        assert!(ran.status.success(), "{ran:?}");
        assert_eq!(ran.stdout, c.ok("", &["list"]).as_bytes());
        String::from_utf8(ran.stderr).unwrap()
    };
    let (old, new) = (
        installed("release-2026-12-22"),
        installed("release-2026-12-24"),
    );
    assert_eq!(list(&old), "", "none newer has run here");
    assert_eq!(list(&new), "");
    let said = list(&old);
    assert_eq!(said.lines().count(), 1, "{said}");
    let folder = machine.display();
    assert!(
        said.starts_with(&format!(
            "⚠ this command is release-2026-12-22's, older than release-2026-12-24, which works this \
             board too: install release-2026-12-24 in {folder}/releases and point {folder}/current \
             at it ("
        )),
        "{said}"
    );
}
