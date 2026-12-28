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

/// What every red ends with.
const OUTSIDE: &str = "An outside release may have done it with nothing changed here \
                       (docs/workflow/RELEASES.md, \"A published package builds without a lock file\")";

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
    // In the order Cargo lists the workspace's packages, which is no promise.
    let red = err.lines().last().unwrap();
    let said = |packages: &str, crates: &str| {
        format!(
            "fresh: red: no build with the newest dependencies the manifest allows: {packages}. \
             Does not compile: {crates}. {OUTSIDE}"
        )
    };
    assert!(
        [
            said("takes-one takes-two", "one 1.0.1, two 1.0.1"),
            said("takes-two takes-one", "two 1.0.1, one 1.0.1"),
        ]
        .contains(&red.to_string()),
        "{err}"
    );
    assert!(err.contains("this version does not compile"), "{err}");
    assert_eq!(tree.read("Cargo.lock"), lock, "the workspace's own lock");
}

/// A crate two of the packages take is named once, and one the lock holds at two versions by both.
#[test]
fn a_red_names_each_crate_once_with_every_version_it_may_be() {
    let tree = workspace(&[
        ("first", true, "one = \"2\"\n"),
        ("second", true, "one = \"2\"\n"),
    ]);
    release(&tree, "one", "1.0.0", "");
    release(&tree, "one", "2.0.0", BROKEN);
    let manifest = tree.read("registry/one-2.0.0/Cargo.toml");
    tree.write(
        "registry/one-2.0.0/Cargo.toml",
        &format!("{manifest}\n[dependencies]\nolder = {{ package = \"one\", version = \"1\" }}\n"),
    );
    let (code, out, err) = fresh(&tree);
    assert_eq!(code, Some(1), "{out}{err}");
    assert!(
        err.ends_with(&format!(
            ". Does not compile: one 1.0.0 or 2.0.0. {OUTSIDE}\n"
        )),
        "{err}"
    );
}

/// A dependency no version of which can be taken is red with no crate to name: none was compiled.
#[test]
fn a_dependency_that_does_not_resolve_is_red_and_says_no_crate_failed_to_compile() {
    let tree = workspace(&[("lost", true, "missing = \"1\"\n")]);
    let (code, out, err) = fresh(&tree);
    assert_eq!(code, Some(1), "{out}{err}");
    assert_eq!(
        err.lines().last().unwrap(),
        format!(
            "fresh: red: no build with the newest dependencies the manifest allows: lost. {OUTSIDE}"
        )
    );
}

/// With crates.io out of reach (a proxy nothing answers at) no compile failure is claimed for a
/// package that needs it; one that needs nothing of it is checked all the same, and its red stands.
#[test]
fn a_crates_io_not_reached_is_said_as_that_and_is_neither_green_nor_a_compile_failure() {
    const UNREAD: &str = "fresh: not checked, as crates.io was not reached: far. Nothing is known \
                          of them: run it again (docs/workflow/RELEASES.md, \"A published package \
                          builds without a lock file\")";
    let tree = workspace(&[("far", true, "one = \"1\"\n"), ("near", true, "")]);
    tree.write(
        "home/config.toml",
        "[http]\nproxy = \"http://127.0.0.1:9\"\n\n[net]\nretry = 0\n",
    );
    let (code, out, err) = fresh(&tree);
    assert_eq!(code, Some(2), "{out}{err}");
    assert_eq!(err.lines().last(), Some(UNREAD), "{err}");
    assert!(!err.contains("fresh: red"), "{err}");
    assert!(!out.contains("every published package"), "{out}");

    tree.write("crates/near/src/lib.rs", BROKEN);
    let (code, out, err) = fresh(&tree);
    assert_eq!(code, Some(1), "{out}{err}");
    assert!(err.contains(UNREAD), "{err}");
    assert!(
        err.ends_with(&format!(
            "allows: near. Does not compile: near 1.0.0. {OUTSIDE}\n"
        )),
        "{err}"
    );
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
