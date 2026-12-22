//! What the carried approve says and reads without a repository: the merges themselves are
//! `tests/sweep/land_carried.rs`'s.

use super::*;

#[test]
fn a_document_is_a_markdown_file_by_its_extension() {
    for path in [
        "docs/DECISIONS.md",
        "README.MD",
        "a b/notes.md",
        "docs/skills.md",
        "docs/RULES-of-thumb.md",
    ] {
        assert!(document(path), "{path}");
    }
    for path in [
        "src/land.rs",
        "docs/md",
        "docs/notes.md.rs",
        "notes.mdx",
        "md",
        ".md/config",
        "symphony.toml",
        // What instructs agents: a guide, the rules, a skill, wherever they lie.
        "RULES.md",
        "AGENTS.md",
        "crates/tasks/AGENTS.md",
        "CLAUDE.md",
        ".agents/skills/work/SKILL.md",
        "crates/symphony/shipped/skills/work/finish.md",
        "skills/notes.md",
    ] {
        assert!(!document(path), "{path}");
    }
}

#[test]
fn the_land_names_the_approved_commit_the_merges_and_what_they_settle() {
    let carried = |merges: &[char], settled: &[&str]| Carried {
        merges: (merges.iter())
            .map(|id| id.to_string().repeat(40))
            .collect(),
        approved: "a".repeat(40),
        settled: settled.iter().map(|path| path.to_string()).collect(),
    };
    assert_eq!(
        carried(&['d', 'c'], &["docs/A.md", "docs/B.md"]).said("main"),
        "naming aaaaaaa, which stands over 2 merges of main (ddddddd, ccccccc), settling \
         conflicts in documents alone (docs/A.md, docs/B.md)"
    );
    assert_eq!(
        carried(&['c'], &[]).said("trunk"),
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
