//! What the carried approve says and reads without a repository: the merges themselves are
//! `tests/sweep/land_carried.rs`'s.

use super::*;

#[test]
fn the_land_names_the_approved_commit_and_the_merges() {
    let carried = |merges: &[char]| Carried {
        merges: (merges.iter())
            .map(|id| id.to_string().repeat(40))
            .collect(),
        approved: "a".repeat(40),
    };
    assert_eq!(
        carried(&['d', 'c']).said("main"),
        "naming aaaaaaa, which stands over 2 merges of main (ddddddd, ccccccc)"
    );
    assert_eq!(
        carried(&['c']).said("trunk"),
        "naming aaaaaaa, which stands over 1 merge of trunk (ccccccc)"
    );
}

#[test]
fn a_line_names_the_first_paths_and_how_many_more() {
    let paths: Vec<String> = (1..=7).map(|n| format!("src/{n}.rs")).collect();
    assert_eq!(listed(&paths[..2]), "src/1.rs, src/2.rs");
    assert_eq!(
        listed(&paths),
        "src/1.rs, src/2.rs, src/3.rs, src/4.rs, src/5.rs and 2 more"
    );
}

#[test]
fn a_merge_of_the_default_branch_has_two_parents_and_no_more() {
    // Read before git is asked: a commit of one parent, or of three, is no merge of it.
    let nowhere = Path::new("/nowhere");
    assert_eq!(of_default(nowhere, "main", &["a"]), None);
    assert_eq!(of_default(nowhere, "main", &[]), None);
    assert_eq!(of_default(nowhere, "main", &["a", "b", "c"]), None);
    // Two, the second one git cannot place on the default branch: none either.
    assert_eq!(of_default(nowhere, "main", &["a", "b"]), None);
}

#[test]
fn nothing_stands_at_a_tip_git_cannot_read() {
    let nowhere = Path::new("/nowhere");
    assert!(standing(nowhere, "main", "main", "a").is_empty());
    assert_eq!(before(nowhere, "main", "a"), "main");
    assert_eq!(over(nowhere, "main", "a", &["b".into()]), Err(None));
}
