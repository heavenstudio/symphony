//! `just docs-check` runs this target's checks of what a tracked text holds (docs/workflow/CHECKS.md,
//! "A doc") by naming each, `NAME::`, after its line's `--`. A filter is matched against a test's
//! path as text, so one that names no module here matches nothing and its run passes: every filter
//! is held to a module this target declares, so a module renamed or removed is red here rather than
//! quietly left out of every doc's check.

use crate::support::repo as workspace;
use std::collections::BTreeSet;

/// The filters the `docs-check` recipe of `justfile` passes this target: the words after ` -- ` on
/// the line of its body that names `--test hooks`. None when there is no such recipe or line.
fn filters(justfile: &str) -> Option<Vec<String>> {
    justfile
        .lines()
        .skip_while(|line| !line.starts_with("docs-check:"))
        .skip(1)
        .take_while(|line| line.starts_with([' ', '\t']))
        .find(|line| line.contains("--test hooks "))
        .and_then(|line| line.split_once(" -- "))
        .map(|(_, tail)| tail.split_whitespace().map(str::to_string).collect())
}

/// The modules a target's `main` declares from a file of their own (`mod NAME;`), by name.
fn modules(main: &str) -> BTreeSet<String> {
    main.lines()
        .filter_map(|line| line.trim().strip_prefix("mod ")?.strip_suffix(';'))
        .map(str::to_string)
        .collect()
}

/// What is wrong with `filters` as the modules they must each name: one that is not `NAME::`, one
/// naming no module of `modules`, or none at all, which runs every test of the target.
fn strays(filters: &[String], modules: &BTreeSet<String>) -> Vec<String> {
    if filters.is_empty() {
        return vec!["no filter: the recipe runs the whole target".to_string()];
    }
    filters
        .iter()
        .filter_map(|filter| match filter.strip_suffix("::") {
            Some(name) if modules.contains(name) => None,
            Some(name) => Some(format!("{filter}: no module {name} in the hooks target")),
            None => Some(format!(
                "{filter}: not NAME::, so it matches inside any test's path"
            )),
        })
        .collect()
}

fn owned(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| word.to_string()).collect()
}

#[test]
fn each_filter_docs_check_passes_the_hooks_target_is_one_of_its_modules() {
    let root = workspace();
    let read = |file: &str| {
        std::fs::read_to_string(root.join(file)).unwrap_or_else(|e| panic!("{file}: {e}"))
    };
    let filters = filters(&read("justfile"))
        .expect("the justfile's docs-check recipe runs the hooks target with filters after --");
    let modules = modules(&read("crates/symphony/tests/hooks/main.rs"));
    assert!(modules.contains("docs_check"), "{modules:?}");
    assert_eq!(strays(&filters, &modules), Vec::<String>::new());
}

#[test]
fn the_filters_are_read_from_the_docs_check_recipe_alone() {
    let justfile = "\
test-rs *ARGS:
    @cargo test -p symphony-app --test hooks -- not_these::

# A comment.
docs-check:
    @just symphony-cli docs-audit --check
    @just --justfile f test-rs -p symphony-app --test hooks -- one:: two::

other:
    @just test-rs -p symphony-app --test hooks -- nor_these::
";
    assert_eq!(filters(justfile), Some(owned(&["one::", "two::"])));
}

#[test]
fn a_docs_check_without_the_hooks_line_or_none_at_all_has_no_filters() {
    let without = "\
docs-check:
    @just symphony-cli docs-audit --check

after:
    @just test-rs -p symphony-app --test hooks -- one::
";
    assert_eq!(filters(without), None);
    assert_eq!(filters("lint-rs:\n    @cargo clippy\n"), None);
    let no_separator = "docs-check:\n    @just test-rs -p symphony-app --test hooks one\n";
    assert_eq!(filters(no_separator), None);
    let nothing_after = "docs-check:\n    @just test-rs -p symphony-app --test hooks -- \n";
    assert_eq!(filters(nothing_after), Some(Vec::new()));
}

#[test]
fn a_module_is_one_declared_from_a_file_of_its_own() {
    let main = "\
//! mod in_a_comment;
mod one;
#[path = \"../elsewhere.rs\"]
mod two;
mod inline {
    mod nested;
}
fn mod_like() {}
";
    assert_eq!(
        modules(main),
        BTreeSet::from(["one", "two", "nested"].map(str::to_string))
    );
}

#[test]
fn a_filter_is_red_unless_it_is_a_module_of_the_target_followed_by_two_colons() {
    let modules = BTreeSet::from(["card_homes", "size_lines"].map(str::to_string));
    assert_eq!(
        strays(&owned(&["card_homes::", "size_lines::"]), &modules),
        Vec::<String>::new()
    );
    assert_eq!(
        strays(
            &owned(&["card_home::", "size_lines", "size_lines::a_test"]),
            &modules
        ),
        [
            "card_home::: no module card_home in the hooks target",
            "size_lines: not NAME::, so it matches inside any test's path",
            "size_lines::a_test: not NAME::, so it matches inside any test's path",
        ]
    );
    assert_eq!(
        strays(&[], &modules),
        ["no filter: the recipe runs the whole target"]
    );
}
