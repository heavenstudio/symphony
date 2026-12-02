//! `[experiments]`: whether the board's experiments may be opened and the terms of the rule that
//! decides them, which the board reads itself from the main checkout's committed file when one is
//! opened (`symphony_board::experiment::Settings`). Each key is known here by name, so a misspelt
//! one is refused by name and line as any key the Symphony does not know; a value the board would
//! refuse is refused by a load and the lint as the board says it, while the running project reads
//! on.

use super::{folder, parsed, refused};
use crate::Tree;
use symphony::lint::project_problems;
use symphony::project::{FILE, Project};

#[test]
fn the_experiments_table_is_a_setting_and_changes_nothing_else() {
    let written = "[experiments]\non = true\nconfidence = 0.9\nread_every = 20\nceiling = 400\n";
    assert_eq!(parsed(written).unwrap(), parsed("").unwrap());
    assert_eq!(parsed("[experiments]\n").unwrap(), parsed("").unwrap());
}

#[test]
fn a_key_it_does_not_take_or_a_value_the_board_would_refuse_is_refused_as_it_says_it() {
    assert_eq!(
        refused("[experiments]\non = true\nlooks = 3\n"),
        "symphony.toml: [experiments] looks (line 3) is not a setting the Symphony knows"
    );
    for (written, said) in [
        (
            "[experiments]\non = \"yes\"\n",
            "symphony.toml: [experiments] on is true or false",
        ),
        (
            "[experiments]\nconfidence = 0.5\n",
            "symphony.toml: [experiments] confidence is a number above 0.5 and below 1, such as 0.95",
        ),
        (
            "[experiments]\nread_every = 0\n",
            "symphony.toml: [experiments] read_every is a whole number of tasks, at least 1",
        ),
        (
            "[experiments]\nread_every = 50\nceiling = 25\n",
            "symphony.toml: [experiments] ceiling is at least read_every (50), or no read comes before it",
        ),
    ] {
        assert_eq!(refused(written), said, "{written}");
    }
}

#[test]
fn the_lint_names_a_term_the_board_would_refuse_and_the_running_project_reads_the_rest() {
    let tree = Tree::new();
    let root = folder(&tree, "Lamp Works");
    std::fs::write(
        root.join(FILE),
        "[project]\nname = \"Lamp\"\n\n[experiments]\nconfidence = 2\n",
    )
    .unwrap();
    let said =
        "symphony.toml: [experiments] confidence is a number above 0.5 and below 1, such as 0.95";
    assert_eq!(project_problems(&root), [said]);
    assert_eq!(Project::load(&root).unwrap_err(), said);
    assert_eq!(Project::of(&root).name, "Lamp");
}
