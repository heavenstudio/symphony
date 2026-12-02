//! A dream due at a land delivered by pull request: the land that closes the task once the host
//! squashed it files the dream as one made here does (`symphony_board::dreams`), among its own
//! lines, the board giving it to the orchestrator that stays, and the next land with it open files
//! none.

use super::*;
use symphony_board::health::LIVE_SECONDS;

/// A delivering project whose default branch, here and on the host, also commits `[dreams] every
/// = 1` and the dream's template.
fn dreaming() -> (Repo, PathBuf) {
    let r = Repo::new();
    write(
        &r.root,
        ".agents/skills/task-orchestrator/dream.md",
        "---\ntitle: A dream of {N}\n---\n\nFrom {FIRST} to {LAST}, since {PREV}.\n",
    );
    project_file(&r, &format!("{DELIVERS}\n[dreams]\nevery = 1\n"));
    let bare = remote(&r);
    (r, bare)
}

#[test]
fn the_land_a_pull_request_delivered_files_the_dream_its_close_made_due() {
    let (r, bare) = dreaming();
    let (people, _, _) = ready(&r, SLUG);
    // An orchestrator that stays: live past the first live line, holding an open task.
    let store = &r.board.store;
    let keeper = r.board.session("orchestrator");
    r.task("sim/other");
    store
        .take_role("sim/other", &keeper, "orchestrator")
        .unwrap();
    r.board.advance(LIVE_SECONDS + 1.0);
    for handle in [&keeper, &people.orch] {
        store.touch(handle).unwrap();
    }
    let (said, result) = landed(&r, SLUG, &people.orch, &Host::new(&r, &bare));
    assert!(
        result
            .unwrap()
            .starts_with(&format!("landed {SLUG} on main at "))
    );
    let day = symphony_board::sys::local_minute(r.board.now())[..10].to_string();
    let dream = format!("dream/{day}");
    assert!(
        said.contains(&format!(
            "land {SLUG}: filed {dream}: a dream is due, 1 counted tasks closed since none: this \
             is the first ([dreams] every = 1); given to {keeper}"
        )),
        "{said}"
    );
    let filed = store.get(&dream).unwrap();
    assert_eq!(filed.holders("orchestrator"), [keeper.as_str()]);
    assert_eq!(
        (
            filed.status.as_str(),
            filed.title.as_str(),
            filed.body.as_str()
        ),
        (
            "ready",
            "A dream of 1",
            "From sim/jump to sim/jump, since none: this is the first."
        )
    );
    // The next delivered land, the dream still open, files none.
    r.board.advance(1.0);
    let next = "sim/fall";
    let (people, _, tip) = in_review(&r, next, "sim/fall.gd");
    assess(&r, next, &people.assessor, &["tests", "review"], &tip);
    ran(&r, next, &tip, "cargo test -p sim", 0);
    approve(&r, next, &format!("{tip}: reads well"));
    let (said, result) = landed(&r, next, &people.orch, &Host::new(&r, &bare));
    assert!(
        result
            .unwrap()
            .starts_with(&format!("landed {next} on main at "))
    );
    assert!(!said.contains("filed "), "{said}");
}
