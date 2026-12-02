//! `tools/clippy-linux.sh`, `just lint-rs`'s clippy for Linux, in a tree of the test's own: the
//! script as this repository has it, over a stand-in `tools/cargo.sh` that writes what it was asked
//! and where, a stand-in `rustc` whose sysroot the test lays out and a stand-in `uname` naming the
//! host. On macOS it runs Cargo's clippy for the target once the target's standard library is in
//! the sysroot, and says how to install it when it is not; on any other host it does nothing.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

#[path = "../../symphony/tests/common/tree.rs"]
mod tree;
use tree::Tree;

const TARGET: &str = "aarch64-unknown-linux-gnu";

/// The script and its stand-ins in a tree of their own, with a sysroot holding the host's library.
struct Fixture {
    tree: Tree,
}

impl Fixture {
    /// `uname -s` says `host`; the stand-in Cargo exits with `cargo_exit`.
    fn new(host: &str, cargo_exit: i32) -> Fixture {
        let tree = Tree::new();
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/clippy-linux.sh");
        executable(
            &tree,
            "tools/clippy-linux.sh",
            &fs::read_to_string(script).unwrap(),
        );
        executable(
            &tree,
            "tools/cargo.sh",
            &format!(
                "#!/bin/sh\npwd -P > \"$0.cwd\"\nprintf '%s\\n' \"$@\" > \"$0.args\"\nexit {cargo_exit}\n"
            ),
        );
        executable(
            &tree,
            "bin/uname",
            &format!("#!/bin/sh\n[ \"$*\" = -s ] || exit 9\necho {host}\n"),
        );
        let sysroot = tree.path("sysroot");
        executable(
            &tree,
            "bin/rustc",
            &format!(
                "#!/bin/sh\necho ran >> \"$0.ran\"\n[ \"$*\" = '--print sysroot' ] || exit 9\necho '{}'\n",
                sysroot.display()
            ),
        );
        fs::create_dir_all(sysroot.join("lib/rustlib/aarch64-apple-darwin/lib")).unwrap();
        Fixture { tree }
    }

    /// The sysroot holds the target's standard library, as `rustup target add` leaves it.
    fn with_target(self) -> Fixture {
        fs::create_dir_all(self.target_folder().join("lib")).unwrap();
        self
    }

    fn target_folder(&self) -> PathBuf {
        self.tree.path(&format!("sysroot/lib/rustlib/{TARGET}"))
    }

    /// The script run from a folder outside its tree, with the stand-ins first on PATH.
    fn run(&self) -> Output {
        Command::new(self.tree.path("tools/clippy-linux.sh"))
            .current_dir(std::env::temp_dir())
            .env_clear()
            .env(
                "PATH",
                format!("{}:/usr/bin:/bin", self.tree.path("bin").display()),
            )
            .stdin(Stdio::null())
            .output()
            .unwrap()
    }

    /// What the stand-in Cargo was asked, one argument a line, if it ran.
    fn cargo_args(&self) -> Option<String> {
        fs::read_to_string(self.tree.path("tools/cargo.sh.args")).ok()
    }

    fn rustc_ran(&self) -> bool {
        self.tree.path("bin/rustc.ran").exists()
    }
}

/// Write `text` at `rel` in `tree`, executable.
fn executable(tree: &Tree, rel: &str, text: &str) {
    let path = tree.write(rel, text);
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn on_macos_with_the_target_it_runs_the_workspaces_clippy_for_linux_from_its_root() {
    let f = Fixture::new("Darwin", 0).with_target();
    let ran = f.run();
    assert!(ran.status.success(), "{ran:?}");
    assert_eq!(
        f.cargo_args().as_deref(),
        Some(
            "clippy\n--workspace\n--all-targets\n--locked\n--target\naarch64-unknown-linux-gnu\n\
             --\n-D\nwarnings\n"
        )
    );
    assert_eq!(
        f.tree.read("tools/cargo.sh.cwd").trim_end(),
        fs::canonicalize(&f.tree.root).unwrap().to_str().unwrap()
    );
}

#[test]
fn a_red_clippy_is_a_red_step_with_its_own_status() {
    let f = Fixture::new("Darwin", 101).with_target();
    let ran = f.run();
    assert_eq!(ran.status.code(), Some(101), "{ran:?}");
    assert!(f.cargo_args().is_some());
}

#[test]
fn on_macos_without_the_target_it_fails_saying_how_to_install_it_and_runs_nothing() {
    // No folder for the target, and a folder without its library: neither is installed.
    for partial in [false, true] {
        let f = Fixture::new("Darwin", 0);
        if partial {
            fs::create_dir_all(f.target_folder().join("bin")).unwrap();
        }
        let ran = f.run();
        assert_eq!(ran.status.code(), Some(2), "{ran:?}");
        let said = String::from_utf8(ran.stderr).unwrap();
        let root = fs::canonicalize(&f.tree.root).unwrap();
        for words in [
            format!("the standard library for {TARGET} in the pinned toolchain"),
            format!("({})", f.tree.path("sysroot").display()),
            format!("Install it once, from {}:\n", root.display()),
            format!("    rustup target add {TARGET}\n"),
        ] {
            assert!(said.contains(&words), "{words:?} not in {said:?}");
        }
        assert_eq!(f.cargo_args(), None, "clippy ran without the target");
    }
}

#[test]
fn elsewhere_than_macos_it_does_nothing() {
    let f = Fixture::new("Linux", 0).with_target();
    let ran = f.run();
    assert!(ran.status.success(), "{ran:?}");
    assert!(ran.stdout.is_empty() && ran.stderr.is_empty(), "{ran:?}");
    assert_eq!(f.cargo_args(), None);
    assert!(
        !f.rustc_ran(),
        "the toolchain was asked on a host that runs no step"
    );
}

#[test]
fn a_toolchain_that_cannot_say_its_sysroot_fails_the_step_and_runs_nothing() {
    let f = Fixture::new("Darwin", 0).with_target();
    executable(
        &f.tree,
        "bin/rustc",
        "#!/bin/sh\necho 'no toolchain' >&2\nexit 1\n",
    );
    let ran = f.run();
    assert!(!ran.status.success(), "{ran:?}");
    assert!(
        String::from_utf8(ran.stderr)
            .unwrap()
            .contains("no toolchain")
    );
    assert_eq!(f.cargo_args(), None);
}
