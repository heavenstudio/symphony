//! What stood at a commit standing at the head a pull request delivers, over merges of the default
//! branch (docs/workflow/TASKS.md, "Merges of the default branch"): the evidence published says the
//! commit and the merges, and nothing is given again but a reviewer's approve of a conflict settled
//! by hand outside documents. Which merges carry is `sweep/land_carried.rs`'s to try.

use super::*;
use symphony_board::land::dispatch_by;
use symphony_board::land::evidence::{Snapshot, Standing};

const CODE: &str = "sim/jump.gd";

/// The host's main moves `file` to `text`, fetched here; the main checkout stays where it was.
fn main_moves(r: &Repo, bare: &Path, file: &str, text: &str) {
    let other = r.dir.join("elsewhere");
    if !other.exists() {
        let (from, to) = (bare.to_string_lossy(), other.to_string_lossy());
        git(&r.dir, &["clone", "-q", &from, &to]);
        for (key, value) in [("user.email", "o@example.com"), ("user.name", "o")] {
            git(&other, &["config", key, value]);
        }
    }
    write(&other, file, text);
    git(&other, &["add", "-A"]);
    git(&other, &["commit", "-qm", &format!("main moved {file}")]);
    git(&other, &["push", "-q", "origin", "main"]);
    git(&r.root, &["fetch", "-q", "origin"]);
}

/// The remote's main merged into the branch at `wt`, `files` written before the merge is
/// committed: the new head.
fn merged(wt: &Path, files: &[(&str, &str)]) -> String {
    use crate::children::Child as _;
    // A conflict ends `git merge` red, the merge left to settle and commit.
    symphony_board::sys::output(
        symphony_board::sys::Command::of("git")
            .args(["merge", "-q", "--no-ff", "--no-commit", "origin/main"])
            .current_dir(wt),
    )
    .unwrap();
    for (file, text) in files {
        write(wt, file, text);
    }
    git(wt, &["add", "-A"]);
    git(wt, &["commit", "-qm", "Merge main"]);
    head(wt, "HEAD")
}

fn read(r: &Repo) -> Snapshot {
    let mut env = r.env(&r.root);
    (env.vars).insert(FOLDER_VAR.into(), work(r).to_string_lossy().into_owned());
    evidence::of(&r.board.store, &env, SLUG, None).unwrap()
}

fn dispatched(r: &Repo, actor: &str, host: &dyn Transport) -> Result<String, Stop> {
    let mut env = r.env(&r.root);
    (env.vars).insert(FOLDER_VAR.into(), work(r).to_string_lossy().into_owned());
    dispatch_by(&r.board.store, &env, SLUG, actor, &mut Vec::new(), host)
}

fn stamp(read: &Snapshot, name: &str) -> (Standing, String, Vec<String>) {
    let stamp = read.stamps.iter().find(|stamp| stamp.name == name).unwrap();
    (stamp.standing, stamp.detail.clone(), stamp.evidence.clone())
}

#[test]
fn what_stood_at_a_commit_is_delivered_over_merges_of_main_with_nothing_given_again() {
    let (r, bare) = delivering();
    let (people, wt, tip) = in_review(&r, SLUG, CODE);
    let stamps = ["tests", "review", "pictures"];
    assess(&r, SLUG, &people.assessor, &stamps, &tip);
    ran(&r, SLUG, &tip, "cargo test -p sim", 0);
    let shot = format!("{tip}: artifacts/{SLUG}/wide.png");
    r.board.store.say(SLUG, &people.exe, &shot, None).unwrap();
    approve(&r, SLUG, &format!("{tip}: reads well"));
    let before = read(&r);
    assert!(before.eligible, "{:?}", before.blocking);

    let here = head(&r.root, "main");
    main_moves(&r, &bare, "sim/first.gd", "extends Object\n");
    merged(&wt, &[]);
    main_moves(&r, &bare, "sim/second.gd", "extends Object\n");
    let top = merged(&wt, &[]);
    assert_eq!(
        head(&r.root, "main"),
        here,
        "main here is behind the merges"
    );

    let after = read(&r);
    assert!(after.eligible && after.assessed, "{:?}", after.blocking);
    assert_eq!(after.head, top);
    assert_eq!(after.assessment.as_ref().unwrap().tip, Some(tip.clone()));
    let since = "standing over 2 merges of the default branch";
    for name in ["tests", "pictures"] {
        let (standing, detail, evidence) = stamp(&after, name);
        assert_eq!(standing, Standing::Met);
        assert!(
            detail.contains(&tip[..7]) && detail.ends_with(since),
            "{detail}"
        );
        assert_eq!(
            evidence,
            stamp(&before, name).2,
            "{name} stands on the same"
        );
        assert!(!evidence.is_empty(), "{name}");
    }
    let review = stamp(&after, "review").1;
    let over = format!("naming {}, which stands over 2 merges of main", &tip[..7]);
    assert!(review.contains(&over), "{review}");
    let waived = stamp(&after, "owner").1;
    let by = format!("of {} at {}, {since}: ", people.assessor, &tip[..7]);
    assert!(waived.contains(&by), "{waived}");

    // A red run at the head is newer word of the tests.
    ran(&r, SLUG, &top, "cargo test -p sim", 1);
    let red = read(&r);
    assert!(!red.eligible && red.blocking[0].starts_with("tests: red at"));
    ran(&r, SLUG, &top, "cargo test -p sim", 0);

    // The land a person runs reads the same, and the task stays approved.
    let host = Host::new(&r, &bare);
    landed(&r, SLUG, &people.orch, &host).1.unwrap();
    assert_eq!(host.request("merge")["head"], top.as_str());
    assert_eq!(Receipt::read(&lands(&r), SLUG).unwrap().head, top);
}

#[test]
fn a_dispatch_leaves_an_approve_that_stands_and_sends_back_one_a_settling_keeps_from_it() {
    let (r, bare) = delivering();
    let (people, wt, tip) = ready(&r, SLUG);
    let host = Host::new(&r, &bare).arming(Arms::Always);
    // Another check the host requires stays pending, so no head merges between the two merges.
    host.waits();
    let status = || r.board.store.get(SLUG).unwrap().status;
    main_moves(&r, &bare, "sim/first.gd", "extends Object\n");
    let clean = merged(&wt, &[]);
    dispatched(&r, &people.orch, &host).unwrap();
    assert_eq!(status(), "done");
    let published = host.request("publish");
    assert_eq!(published["head"], clean.as_str());
    assert_eq!(published["snapshot"]["eligible"], true);

    main_moves(&r, &bare, CODE, "extends Object\n");
    let settled = merged(&wt, &[(CODE, "extends Node # and Object\n")]);
    dispatched(&r, &people.orch, &host).unwrap();
    assert_eq!(status(), "review");
    let sent_back = (r.board.said(SLUG).into_iter())
        .find(|line| line.starts_with("land ") && line.contains("is back in review"))
        .unwrap();
    assert!(
        sent_back.contains(&format!(
            "it names {}); {SLUG} is back in review. Its reviewer approves it naming it",
            &tip[..7]
        )),
        "{sent_back}"
    );
    let waits = read(&r);
    assert!(waits.assessed && !waits.eligible);
    assert_eq!(waits.blocking.len(), 1, "{:?}", waits.blocking);
    assert!(waits.blocking[0].starts_with("review: "), "{waits:?}");

    let reviewer = r.board.store.get(SLUG).unwrap();
    let reviewer = reviewer.holders("reviewer")[0].to_string();
    let text = format!("{settled}: read the settling");
    (r.board.store.verdict(SLUG, &reviewer, "approve", &text)).unwrap();
    dispatched(&r, &people.orch, &host).unwrap();
    assert_eq!(status(), "done");
    let published = host.request("publish");
    assert_eq!(published["head"], settled.as_str());
    assert_eq!(published["snapshot"]["eligible"], true);
}

#[test]
fn a_settling_needs_a_reviewer_where_none_was_needed_and_a_commit_of_its_own_everything() {
    let (r, bare) = delivering();
    let (people, wt, tip) = in_review(&r, SLUG, CODE);
    assess(&r, SLUG, &people.assessor, &["tests"], &tip);
    ran(&r, SLUG, &tip, "cargo test -p sim", 0);
    assert!(read(&r).eligible);
    main_moves(&r, &bare, CODE, "extends Object\n");
    let settled = merged(&wt, &[(CODE, "extends Node # and Object\n")]);
    let waits = read(&r);
    assert_eq!(waits.blocking.len(), 1, "{:?}", waits.blocking);
    let why = format!(
        "its merge {} settles by hand a conflict in {CODE}",
        &settled[..7]
    );
    assert!(waits.blocking[0].contains(&why), "{:?}", waits.blocking);
    approve(&r, SLUG, &format!("{settled}: read the settling"));
    assert!(read(&r).eligible);

    write(&wt, CODE, "extends Node3D\n");
    git(&wt, &["commit", "-qam", "one more thing"]);
    let own = read(&r);
    assert!(!own.assessed && !own.eligible);
    for name in ["tests", "review", "pictures", "owner"] {
        assert_eq!(stamp(&own, name).0, Standing::Missing, "{name}");
    }
}
