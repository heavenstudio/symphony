//! What a dry run says of every worktree: its size, the tasks tied to it and their stage, whether
//! its HEAD is in main, and what a sweep would do with it and why, then what the main checkout holds
//! set aside and a total of what a sweep would free, which a sweep on the same state frees; a
//! worktree with tracked edits or commits not in main is listed with its size and never removed.
//! And the branch a removed worktree had checked out, deleted once merged, unless its task's
//! standing approve still needs it. A pass that removes says every worktree it keeps but the main
//! checkout, with why, whichever rule kept it, and its summary counts them.

use crate::common::{GONE, Seed};
use crate::{IDLE_HOURS, Repo, git, text, write};
use std::path::Path;
use symphony_board::health::LIVE_SECONDS;
use symphony_board::sweep::size;

/// The dry run's line for `wt`.
fn row(said: &str, wt: &Path) -> String {
    let start = format!("worktree {}: ", wt.display());
    let found: Vec<&str> = said.lines().filter(|l| l.starts_with(&start)).collect();
    assert_eq!(found.len(), 1, "{start}\n{said}");
    found[0].to_string()
}

/// The one line a pass that removes says of `wt`: `kept PATH: WHY` or `removed PATH (…)`.
fn said_of(said: &str, wt: &Path) -> String {
    let (kept, removed) = (
        format!("kept {}: ", wt.display()),
        format!("removed {} (", wt.display()),
    );
    let found: Vec<&str> = said
        .lines()
        .filter(|l| l.starts_with(&kept) || l.starts_with(&removed))
        .collect();
    assert_eq!(found.len(), 1, "{}\n{said}", wt.display());
    found[0].to_string()
}

/// That no line of `said` but the summary names the main checkout at `root`.
fn root_unsaid(said: &str, root: &Path) {
    let shown = format!("{} ", root.display());
    let colon = format!("{}:", root.display());
    assert!(
        !said
            .lines()
            .any(|l| l.contains(&shown) || l.contains(&colon)),
        "{said}"
    );
}

#[test]
fn a_dry_run_says_every_worktree_and_what_a_sweep_would_free() {
    let r = Repo::with(
        Seed::default()
            .task("sim/gone", "done")
            .task("sim/edits", "done")
            .task("sim/ahead", "done")
            .task("sim/review", "review"),
    );
    let gone = r.merged("gone", "sim/gone");
    let edits = r.merged("edits", "sim/edits");
    write(
        &edits,
        "sim/world.gd",
        "extends RefCounted\n# not committed\n",
    );
    let ahead = r.add("ahead", Some("sim/ahead"), "main");
    r.commit(&ahead, "extends RefCounted\n# one\n");
    r.commit(&ahead, "extends RefCounted\n# two\n");
    let review = r.merged("review", "sim/review");
    write(&review, ".target/debug/deps/libwork.rlib", "compiled\n");
    let target = size::bytes(&review.join(".target"));

    let done = r.sweep_with(|o| o.dry_run = true);
    let said = text(&done);
    let held = [&gone, &edits, &ahead, &review].map(|wt| size::bytes(wt));
    let shown = held.map(size::shown);
    assert_eq!(
        row(&said, &r.root),
        format!(
            "worktree {}: no task; merged into main; kept: the main checkout",
            r.root.display()
        )
    );
    assert!(
        row(&said, &gone).starts_with(&format!(
            "worktree {}: {}; task sim/gone (done); merged into main; would remove: on sim/gone at ",
            gone.display(),
            shown[0]
        )),
        "{said}"
    );
    assert_eq!(
        row(&said, &edits),
        format!(
            "worktree {}: {}; task sim/edits (done); merged into main; kept for an orchestrator to \
             decide: holds files that did not land: sim/world.gd",
            edits.display(),
            shown[1]
        )
    );
    assert_eq!(
        row(&said, &ahead),
        format!(
            "worktree {}: {}; task sim/ahead (done); not merged: 2 commits not in main; kept for an \
             orchestrator to decide: its HEAD is not in main",
            ahead.display(),
            shown[2]
        )
    );
    assert_eq!(
        row(&said, &review),
        format!(
            "worktree {}: {}; task sim/review (review); merged into main; kept: task sim/review is \
             review; would clear its build output {} ({}): task sim/review is review; nothing ran \
             there for an hour",
            review.display(),
            shown[3],
            review.join(".target").display(),
            size::shown(target)
        )
    );
    assert_eq!(done.freed, held[0] + target, "{said}");
    assert!(
        said.ends_with(&format!(
            "; would clear 1 build folder of idle work; would free {} of the {} its 4 worktrees \
             measured hold",
            size::shown(held[0] + target),
            size::shown(held.iter().sum())
        )),
        "{said}"
    );
    for wt in [&gone, &edits, &ahead, &review] {
        assert!(wt.is_dir(), "a dry run removes nothing");
    }
    assert!(review.join(".target").is_dir(), "a dry run clears nothing");

    // The sweep itself, on the same state: it removes the one, and neither the edits nor the
    // commits not in main, clears the same build folder, and frees what the dry run said.
    let real = r.sweep_with(|_| {});
    let said = text(&real);
    r.assert_removed(&gone, &said);
    for wt in [&edits, &ahead, &review] {
        r.assert_kept(wt, &said);
    }
    let removed = |sweep: &symphony_board::sweep::Sweep| -> Vec<_> {
        sweep.removed.iter().map(|(path, _)| path.clone()).collect()
    };
    assert_eq!(removed(&real), removed(&done), "{said}");
    assert_eq!(real.cleared, done.cleared, "{said}");
    assert_eq!(real.freed, done.freed, "{said}");
    assert!(
        said.ends_with(&format!(
            "; cleared 1 build folder of idle work; freed {}",
            size::shown(done.freed)
        )),
        "{said}"
    );
    assert_eq!(
        git(&r.root, &["rev-parse", "sim/ahead"]),
        git(&ahead, &["rev-parse", "HEAD"])
    );
}

#[test]
fn a_dry_run_says_what_the_main_checkout_holds_set_aside() {
    let r = Repo::with(Seed::default().task("sim/a", "done"));
    let swept = symphony_board::sweep::swept(&r.root, "artifacts");
    let said = text(&r.sweep_with(|o| o.dry_run = true));
    assert!(
        said.contains(&format!(
            "\nset aside in {}: 0 B, under its 5 GB cap ([board] swept_cap_gb), the evidence of removed \
             worktrees, which the sweep never removes\n",
            swept.display()
        )),
        "{said}"
    );
    let wt = r.merged("a", "sim/a");
    write(&wt, "artifacts/a/shot.png", "a picture\n");
    let said = r.sweep();
    r.assert_removed(&wt, &said);
    assert!(
        !said.contains("set aside in "),
        "a real sweep says it in no line: {said}"
    );
    let held = size::bytes(&swept);
    assert!(held > 0);
    let said = text(&r.sweep_with(|o| o.dry_run = true));
    assert!(
        said.contains(&format!(
            "set aside in {}: {}, under its 5 GB cap ([board] swept_cap_gb), the evidence of removed \
             worktrees, which the sweep never removes",
            swept.display(),
            size::shown(held)
        )),
        "{said}"
    );
}

#[test]
fn a_done_tasks_branch_its_approve_still_stands_on_stays_and_it_cannot_go_back_to_review() {
    // Merged by hand while its approve stands, no land closed it: the guard against sending back
    // to review what is on main reads the branch's tip, so the branch stays with the worktree gone.
    let r = Repo::with(
        Seed::default()
            .session("ivory-lark")
            .task("sim/a", "review")
            .role("sim/a", "ivory-lark", "reviewer"),
    );
    r.board
        .store
        .verdict("sim/a", "ivory-lark", "approve", "good")
        .unwrap();
    assert_eq!(r.board.store.get("sim/a").unwrap().status, "done");
    let wt = r.merged("a", "sim/a");
    let done = r.sweep_with(|_| {});
    let said = text(&done);
    r.assert_removed(&wt, &said);
    assert_eq!(r.branch("sim/a"), "sim/a", "{said}");
    assert!(done.left_branches.is_empty(), "{said}");
    assert!(
        said.contains(
            "kept branch sim/a: task sim/a is done by an approve no landing has closed, and what \
             keeps it from going back to review once its tip is on main is that tip"
        ),
        "{said}"
    );
    let refused = symphony_board::land::reopenable(&r.board.store, Some(&r.env(&r.root)), "sim/a")
        .unwrap_err()
        .to_string();
    assert!(
        refused.contains("is on main already, landed or merged by hand"),
        "{refused}"
    );
}

#[test]
fn a_clear_is_said_on_its_own_worktrees_line_inside_the_main_checkout_too() {
    // Claude Code makes its agents' worktrees inside the main checkout's folder.
    let r = Repo::with(Seed::default().task("sim/review", "review"));
    let wt = r.add(
        "repo/.claude/worktrees/agent-a5a6",
        Some("sim/review"),
        "main",
    );
    write(&wt, ".target/debug/deps/libwork.rlib", "compiled\n");
    let done = r.sweep_with(|o| {
        o.dry_run = true;
        o.now = Box::new(|| crate::common::NOW + 7200.0);
    });
    let said = text(&done);
    assert!(
        row(&said, &wt).ends_with(&format!(
            "kept: task sim/review is review; would clear its build output {} ({}): task \
             sim/review is review; nothing ran there for an hour",
            wt.join(".target").display(),
            size::shown(done.cleared[0].bytes)
        )),
        "{said}"
    );
    assert!(
        row(&said, &r.root).ends_with("kept: the main checkout"),
        "{said}"
    );
}

#[test]
fn a_removed_worktrees_merged_branch_goes_with_it() {
    let r = Repo::with(Seed::default().task("sim/a", "done"));
    let wt = r.merged("a", "sim/a");

    let dry = text(&r.sweep_with(|o| o.dry_run = true));
    assert!(
        dry.contains("would delete branch sim/a (merged into main, its worktree removed)")
            && dry.contains("; would delete 1 merged branch of removed worktrees"),
        "{dry}"
    );
    assert_eq!(r.branch("sim/a"), "+ sim/a", "a dry run deletes nothing");

    let said = r.sweep();
    r.assert_removed(&wt, &said);
    assert_eq!(r.branch("sim/a"), "", "{said}");
    assert!(
        said.contains("deleted branch sim/a (merged into main, its worktree removed)")
            && said.contains("; deleted 1 merged branch of removed worktrees"),
        "{said}"
    );
}

#[test]
fn a_branch_that_moved_after_its_worktree_went_stays() {
    // Between the removal and the deletion, the branch is moved to a commit not in main: what was
    // judged merged is no longer what it names.
    let r = Repo::with(Seed::default().task("sim/a", "done"));
    let wt = r.merged("a", "sim/a");
    let elsewhere = r.add("elsewhere", None, "main");
    r.commit(&elsewhere, "extends RefCounted\n# elsewhere\n");
    let moved_to = git(&elsewhere, &["rev-parse", "HEAD"]);
    let (root, to) = (r.root.clone(), moved_to.clone());
    let done = r.sweep_with(|o| {
        o.pause = Box::new(move |stage, what| {
            if stage == "delete" && what == "sim/a" {
                git(&root, &["branch", "-f", "sim/a", &to]);
            }
        });
    });
    let said = text(&done);
    r.assert_removed(&wt, &said);
    assert_eq!(git(&r.root, &["rev-parse", "sim/a"]), moved_to, "{said}");
    assert!(done.left_branches.is_empty(), "{said}");
}

#[test]
fn a_pass_says_every_worktree_it_keeps_and_why_whatever_rule_kept_it() {
    let r = Repo::with(
        Seed::default()
            .task("sim/landed", "done")
            .task("sim/approved", "done"),
    );
    // A finished task whose agent's terminal is still open: its session is bound there, stale.
    let bound = r.merged("bound", "sim/landed");
    let handle = r.bind(&bound);
    // Done by an approve no landing has closed yet: its head is in no history of main.
    let unlanded = r.add("unlanded", Some("sim/approved"), "main");
    r.commit(&unlanded, "extends RefCounted\n# approved\n");
    let fresh = r.detached("fresh");
    let outer = r.detached("outer");
    let inner = outer.join("build/inner");
    let at = inner.to_str().unwrap();
    git(&r.root, &["worktree", "add", "-q", "--detach", at, "main"]);
    write(&inner, "notes.txt", "keeps the inner one\n");
    let vanished = r.detached("vanished");
    std::fs::remove_dir_all(&vanished).unwrap();
    let goes = r.merged("goes", "sim/goes");
    r.idle(&[&fresh]);
    r.board.advance(LIVE_SECONDS + 60.0);
    assert_eq!(r.board.health(&handle).as_str(), "stale");

    let done = r.sweep_now(|_| {});
    let said = text(&done);
    let line = |wt: &Path, why: &str| format!("kept {}: {why}", wt.display());
    assert_eq!(
        said_of(&said, &bound),
        line(
            &bound,
            &format!("session {handle} is bound there, live or stale")
        )
    );
    assert_eq!(
        said_of(&said, &unlanded),
        line(
            &unlanded,
            "its HEAD is not in main, for an orchestrator to decide"
        )
    );
    // The minutes are as long as the machine took to get here.
    let touched = said_of(&said, &fresh);
    assert!(
        touched.starts_with(&line(&fresh, "touched "))
            && touched.ends_with(" min ago, within the 2 h window of recent activity"),
        "{said}"
    );
    assert_eq!(
        said_of(&said, &outer),
        line(&outer, "another worktree is inside it")
    );
    assert_eq!(
        said_of(&said, &vanished),
        line(
            &vanished,
            "its folder is gone; git worktree prune forgets it"
        )
    );
    assert!(said_of(&said, &inner).starts_with("kept "), "{said}");
    assert!(
        said_of(&said, &goes).starts_with(&format!("removed {} (", goes.display())),
        "{said}"
    );
    root_unsaid(&said, &r.root);
    assert_eq!(done.held.len(), 5, "{said}");
    assert!(
        done.summary()
            .contains("; kept 1 merged for files that did not land; kept 5 for other reasons"),
        "{said}"
    );
}

#[test]
fn a_pass_says_where_main_is_checked_out_and_that_it_runs_there() {
    let r = Repo::new();
    git(&r.root, &["checkout", "-q", "--detach"]);
    let on_main = r.detached("on-main");
    git(&on_main, &["checkout", "-q", "main"]);
    let here = r.detached("here");
    r.idle(&[]);
    Repo::age(&r.root, IDLE_HOURS);
    let said = text(&r.sweep_from(&here, |_| {}));
    assert_eq!(
        said_of(&said, &on_main),
        format!("kept {}: main is checked out there", on_main.display())
    );
    assert_eq!(
        said_of(&said, &here),
        format!("kept {}: the sweep runs there", here.display())
    );
    root_unsaid(&said, &r.root);
    assert!(said.ends_with("; kept 2 for other reasons"), "{said}");
}

#[test]
fn a_worktree_that_changed_while_the_sweep_looked_is_said() {
    let r = Repo::new();
    let wt = r.merged("changing", "sim/changing");
    let at = wt.clone();
    let done = r.sweep_with(move |o| {
        o.pause = Box::new(move |stage, what| {
            if stage == "remove" && Path::new(what) == at {
                write(&at, "notes.txt", "came while the sweep looked\n");
            }
        });
    });
    let said = text(&done);
    r.assert_kept(&wt, &said);
    assert_eq!(
        said_of(&said, &wt),
        format!(
            "kept {}: it changed while the sweep looked; the next pass reads it again",
            wt.display()
        )
    );
}

#[test]
fn a_dry_run_says_a_worktree_held_in_its_row_alone() {
    let r = Repo::new();
    let wt = r.detached("unmerged");
    r.commit(&wt, "extends RefCounted\n# more\n");
    let done = r.sweep_with(|o| o.dry_run = true);
    let said = text(&done);
    assert!(
        !said
            .lines()
            .any(|l| l.starts_with(&format!("kept {}", wt.display()))),
        "{said}"
    );
    assert!(
        row(&said, &wt).ends_with("kept for an orchestrator to decide: its HEAD is not in main"),
        "{said}"
    );
    assert!(
        done.summary()
            .contains("; kept 1 for other reasons; would free "),
        "{said}"
    );
}

#[test]
fn a_finished_tasks_worktree_is_said_while_its_agents_session_holds_it_and_goes_once_it_left() {
    // The terminal of an agent whose task is done left open: its session answers, stale, until
    // the terminal closes, and the worktree goes at the first pass after.
    let r = Repo::with(Seed::default().task("sim/landed", "done"));
    let wt = r.merged("landed", "sim/landed");
    let handle = r.bind(&wt);
    r.board.advance(LIVE_SECONDS + 60.0);
    let said = r.sweep();
    r.assert_kept(&wt, &said);
    assert_eq!(
        said_of(&said, &wt),
        format!(
            "kept {}: session {handle} is bound there, live or stale",
            wt.display()
        )
    );
    r.board.advance(GONE);
    assert_eq!(r.board.health(&handle).as_str(), "left");
    let said = r.sweep();
    r.assert_removed(&wt, &said);
    assert!(said.contains("removed 1 of 2 worktrees"), "{said}");
    assert!(!said.contains("for other reasons"), "{said}");
}
