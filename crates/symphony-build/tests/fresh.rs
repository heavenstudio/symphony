//! `tools/fresh.sh`, `just fresh-check`: the script as this repository has it, in a workspace of the
//! test's own whose crates.io is a folder (Cargo's source replacement, in a Cargo home of the test's
//! own), so nothing is fetched and a new version of a dependency is a folder written there.

use std::path::Path;
use std::process::Output;

use symphony::children::{command, output};

#[path = "../../symphony/tests/common/tree.rs"]
mod tree;
use tree::Tree;

const BROKEN: &str = "compile_error!(\"this version does not compile\");\n";

/// A workspace of `members`, each its name, whether it is published and its dependencies' lines.
fn workspace(members: &[(&str, bool, &str)]) -> Tree {
    let tree = Tree::new();
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/fresh.sh");
    tree.write("tools/fresh.sh", &std::fs::read_to_string(script).unwrap());
    tree.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"3\"\nmembers = [\"crates/*\"]\n",
    );
    for (name, publish, dependencies) in members {
        tree.write(
            &format!("crates/{name}/Cargo.toml"),
            &format!(
                "[package]\nname = \"{name}\"\nversion = \"1.0.0\"\nedition = \"2024\"\n\
                 publish = {publish}\n\n[dependencies]\n{dependencies}"
            ),
        );
        tree.write(&format!("crates/{name}/src/lib.rs"), "");
    }
    std::fs::create_dir_all(tree.path("registry")).unwrap();
    tree.write(
        "home/config.toml",
        &format!(
            "[source.crates-io]\nreplace-with = \"folder\"\n\n[source.folder]\ndirectory = {:?}\n",
            tree.path("registry")
        ),
    );
    tree
}

/// The crate `name` at `version` on the workspace's crates.io.
fn release(tree: &Tree, name: &str, version: &str, source: &str) {
    let folder = format!("registry/{name}-{version}");
    tree.write(
        &format!("{folder}/Cargo.toml"),
        &format!("[package]\nname = \"{name}\"\nversion = \"{version}\"\nedition = \"2024\"\n"),
    );
    tree.write(&format!("{folder}/src/lib.rs"), source);
    tree.write(
        &format!("{folder}/.cargo-checksum.json"),
        "{\"files\":{}}\n",
    );
}

/// The script run in `tree`: its exit code, and what it said on each stream.
fn fresh(tree: &Tree) -> (Option<i32>, String, String) {
    let done = ran(tree, "bash", &["tools/fresh.sh"]);
    (
        done.status.code(),
        String::from_utf8(done.stdout).unwrap(),
        String::from_utf8(done.stderr).unwrap(),
    )
}

fn ran(tree: &Tree, program: &str, args: &[&str]) -> Output {
    output(
        command(program)
            .args(args)
            .current_dir(&tree.root)
            .env("CARGO", env!("CARGO"))
            .env("CARGO_HOME", tree.path("home"))
            .env("CARGO_TARGET_DIR", tree.path("target")),
    )
    .unwrap()
}

/// The next release of a dependency is what a run after it builds with, whatever the workspace's
/// lock file and the run before took; each package it breaks is named, the others checked too.
#[test]
fn a_dependencys_new_release_that_does_not_compile_is_red_naming_each_package_that_takes_it() {
    let tree = workspace(&[
        ("takes-one", true, "one = \"1\"\n"),
        ("takes-two", true, "two = \"1\"\n"),
        ("pinned", true, "one = \"=1.0.0\"\n"),
        ("kept-back", false, "broken = \"1\"\n"),
    ]);
    release(&tree, "one", "1.0.0", "");
    release(&tree, "two", "1.0.0", "");
    release(&tree, "broken", "1.0.0", BROKEN);
    let locked = ran(&tree, env!("CARGO"), &["generate-lockfile"]);
    assert!(locked.status.success(), "{locked:?}");
    let lock = tree.read("Cargo.lock");

    let (code, out, err) = fresh(&tree);
    assert_eq!(code, Some(0), "{out}{err}");
    for name in ["takes-one", "takes-two", "pinned"] {
        assert!(out.contains(&format!("fresh: {name}\n")), "{out}");
    }
    assert!(!out.contains("kept-back"), "{out}");

    release(&tree, "one", "1.0.1", BROKEN);
    release(&tree, "two", "1.0.1", BROKEN);
    let (code, out, err) = fresh(&tree);
    assert_eq!(code, Some(1), "{out}{err}");
    let red = err.lines().last().unwrap();
    let mut named: Vec<&str> = red.rsplit(": ").next().unwrap().split(' ').collect();
    named.sort_unstable();
    assert_eq!(named, ["takes-one", "takes-two"], "{err}");
    assert!(err.contains("this version does not compile"), "{err}");
    assert_eq!(tree.read("Cargo.lock"), lock, "the workspace's own lock");
}

#[test]
fn a_workspace_that_publishes_nothing_is_no_green() {
    let tree = workspace(&[("kept-back", false, "")]);
    let (code, out, err) = fresh(&tree);
    assert_eq!(
        (code, out.as_str(), err.as_str()),
        (
            Some(2),
            "",
            "fresh: this workspace publishes no package: nothing checked\n"
        )
    );
}
