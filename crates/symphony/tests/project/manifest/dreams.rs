//! `[dreams]`: the counts at which a land files recurring tasks, which the board reads
//! itself from the main checkout's committed file at each land (`symphony_board::dreams::Settings`).
//! Each key is known here by name, so a misspelt one is refused by name and line as any key the
//! Symphony does not know; a value the board would refuse is refused by a load and the lint as the
//! board says it, while the running project reads on.

use super::{folder, parsed, refused};
use crate::Tree;
use symphony::lint::project_problems;
use symphony::project::{FILE, Project};

#[test]
fn the_dreams_table_is_a_setting_and_changes_nothing_else() {
    let written = "[dreams]\nevery = 50\nrefactor_every = 25\nrelease_every = 10\n";
    assert_eq!(parsed(written).unwrap(), parsed("").unwrap());
    assert_eq!(
        parsed("[dreams]\nevery = 0\n").unwrap(),
        parsed("").unwrap()
    );
}

#[test]
fn a_key_it_does_not_take_or_a_count_the_board_would_refuse_is_refused_as_it_says_it() {
    assert_eq!(
        refused("[dreams]\nevery = 50\nrefactor = 25\n"),
        "symphony.toml: [dreams] refactor (line 3) is not a setting the Symphony knows"
    );
    for (written, said) in [
        (
            "[dreams]\nevery = -1\n",
            "symphony.toml: [dreams] every is a whole number of tasks, 0 for none",
        ),
        (
            "[dreams]\nrefactor_every = \"25\"\n",
            "symphony.toml: [dreams] refactor_every is a whole number of tasks, 0 for none",
        ),
        (
            "[dreams]\nrelease_every = 2.5\n",
            "symphony.toml: [dreams] release_every is a whole number of tasks, 0 for none",
        ),
    ] {
        assert_eq!(refused(written), said, "{written}");
    }
}

#[test]
fn the_lint_names_a_count_the_board_would_refuse_and_the_running_project_reads_the_rest() {
    let tree = Tree::new();
    let root = folder(&tree, "Lamp Works");
    std::fs::write(
        root.join(FILE),
        "[project]\nname = \"Lamp\"\n\n[dreams]\nevery = 2.5\n",
    )
    .unwrap();
    let said = "symphony.toml: [dreams] every is a whole number of tasks, 0 for none";
    assert_eq!(project_problems(&root), [said]);
    assert_eq!(Project::load(&root).unwrap_err(), said);
    assert_eq!(Project::of(&root).name, "Lamp");
}
