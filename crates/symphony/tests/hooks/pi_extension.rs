//! The Symphony's Pi extension (`crates/symphony/shipped/pi/symphony.ts`), which `symphony init`
//! installs where a project turns Pi on: its beats, the board's messages through its socket and its
//! shutdown, against a stand-in of Pi's extension API, by `pi_extension.test.mjs` beside this file
//! on the client's pinned Node (`tools/node.sh`, as the root guide's acceptance needs it). No Pi
//! runs.

use crate::support::repo;
use std::process::Command;

#[test]
fn the_pi_extension_beats_for_each_call_and_turns_each_board_message_into_a_turn() {
    let root = repo();
    let test = root.join("crates/symphony/tests/hooks/pi_extension.test.mjs");
    let done = Command::new(root.join("tools/node.sh"))
        .args(["node", "--test", "--test-reporter=spec"])
        .arg(&test)
        .current_dir(&root)
        .output()
        .expect("tools/node.sh runs");
    assert!(
        done.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&done.stdout),
        String::from_utf8_lossy(&done.stderr)
    );
}
