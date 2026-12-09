//! Skill layout checks on private project trees, through the docs-audit command too.

use super::audit;
use crate::test_tree::Tree;
use std::os::unix::fs::symlink;

fn errors(tree: &Tree) -> Vec<String> {
    let mut errors = Vec::new();
    audit(&tree.root, &mut errors);
    errors
}

fn audited_by_cli(tree: &Tree) -> (i32, String) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let args = [
        "--check".to_string(),
        "--root".into(),
        tree.root.display().to_string(),
    ];
    let code = crate::docs_audit::main(&args, &mut out, &mut err);
    (code, String::from_utf8(err).unwrap())
}

#[test]
fn absent_skills_and_links_into_the_projects_skills_pass() {
    let tree = Tree::new();
    assert!(errors(&tree).is_empty());
    tree.write(".agents/skills/work/SKILL.md", "# Work\n");
    std::fs::create_dir_all(tree.path(".claude/skills")).unwrap();
    assert!(errors(&tree).is_empty());
    symlink(
        "../../.agents/skills/work",
        tree.path(".claude/skills/work"),
    )
    .unwrap();
    assert!(errors(&tree).is_empty());
    symlink(
        tree.path(".agents/skills/work"),
        tree.path(".claude/skills/absolute"),
    )
    .unwrap();
    assert!(errors(&tree).is_empty());
}

#[test]
fn real_files_and_directories_are_reported_in_order_and_left_intact() {
    let tree = Tree::new();
    tree.write(".claude/skills/work/SKILL.md", "# Own work\n");
    tree.write(".claude/skills/loose.md", "# Loose\n");
    let found = errors(&tree);
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found[0].starts_with(".claude/skills/loose.md:"));
    assert!(found[1].starts_with(".claude/skills/work:"));
    assert!(found.iter().all(|error| error.contains(".agents/skills")));
    assert_eq!(tree.read(".claude/skills/work/SKILL.md"), "# Own work\n");
    assert_eq!(tree.read(".claude/skills/loose.md"), "# Loose\n");

    // The public audit reports this for a consuming project too, not only Symphony itself.
    let (code, err) = audited_by_cli(&tree);
    assert_eq!(code, 1);
    assert!(err.contains(".claude/skills/loose.md:"), "{err}");
    assert!(err.contains(".claude/skills/work:"), "{err}");
}

#[test]
fn broken_external_and_file_links_are_reported_without_following_them() {
    let tree = Tree::new();
    let outside = Tree::new();
    outside.write("work/SKILL.md", "# Outside\n");
    tree.write(".agents/skills/work/SKILL.md", "# Work\n");
    std::fs::create_dir_all(tree.path(".claude/skills")).unwrap();
    for (name, target) in [
        ("broken", tree.path(".agents/skills/missing")),
        ("external", outside.path("work")),
        ("file", tree.path(".agents/skills/work/SKILL.md")),
    ] {
        symlink(target, tree.path(&format!(".claude/skills/{name}"))).unwrap();
    }
    assert_eq!(errors(&tree).len(), 3);
    assert_eq!(outside.read("work/SKILL.md"), "# Outside\n");
}

#[test]
fn linking_the_whole_folder_stays_inside_the_projects_skills() {
    for external in [false, true] {
        let tree = Tree::new();
        let outside = Tree::new();
        tree.write(".agents/skills/work/SKILL.md", "# Work\n");
        std::fs::create_dir_all(tree.path(".claude")).unwrap();
        let target = if external {
            outside.root.clone()
        } else {
            tree.path(".agents/skills")
        };
        symlink(target, tree.path(".claude/skills")).unwrap();
        assert_eq!(errors(&tree).is_empty(), !external);
    }
    let tree = Tree::new();
    tree.write(".claude/skills", "not a folder");
    assert_eq!(errors(&tree).len(), 1);
}

#[test]
fn a_whole_folder_link_checks_child_links_and_allows_stored_skill_directories() {
    let tree = Tree::new();
    tree.write("docs/README.md", "# Project\n");
    let outside = Tree::new();
    outside.write("work/SKILL.md", "# Outside\n");
    tree.write(".agents/skills/work/SKILL.md", "# Work\n");
    std::fs::create_dir_all(tree.path(".claude")).unwrap();
    symlink("../.agents/skills", tree.path(".claude/skills")).unwrap();
    symlink("work", tree.path(".agents/skills/alias")).unwrap();
    assert!(errors(&tree).is_empty());
    assert_eq!(audited_by_cli(&tree), (0, String::new()));

    let invalid = [
        ("broken", tree.path(".agents/skills/missing")),
        ("external", outside.path("work")),
        ("file", tree.path(".agents/skills/work/SKILL.md")),
        ("loop", tree.path(".agents/skills/loop")),
    ];
    for (name, target) in &invalid {
        symlink(target, tree.path(&format!(".agents/skills/{name}"))).unwrap();
    }
    let found = errors(&tree);
    assert_eq!(found.len(), invalid.len(), "{found:?}");
    let (code, err) = audited_by_cli(&tree);
    assert_eq!(code, 1, "{err}");
    for ((name, target), error) in invalid.iter().zip(found) {
        let path = format!(".claude/skills/{name}");
        assert!(error.starts_with(&format!("{path}:")), "{error}");
        assert!(err.contains(&format!("{path}:")), "{err}");
        assert_eq!(std::fs::read_link(tree.path(&path)).unwrap(), *target);
    }
    assert_eq!(tree.read(".agents/skills/work/SKILL.md"), "# Work\n");
    assert_eq!(outside.read("work/SKILL.md"), "# Outside\n");
}

#[test]
fn a_linked_agents_folder_cannot_hide_skills_outside_the_project() {
    let tree = Tree::new();
    let outside = Tree::new();
    outside.write("work/SKILL.md", "# Outside\n");
    std::fs::create_dir_all(tree.path(".agents")).unwrap();
    std::fs::create_dir_all(tree.path(".claude/skills")).unwrap();
    symlink(&outside.root, tree.path(".agents/skills")).unwrap();
    symlink(
        "../../.agents/skills/work",
        tree.path(".claude/skills/work"),
    )
    .unwrap();
    assert_eq!(errors(&tree).len(), 1);
}
