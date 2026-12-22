//! The owner's approve of an earlier tip carried over merges of the default branch
//! (docs/workflow/TASKS.md, "Needed stamps"), in scratch repositories on a board of their own:
//! which commits an approve carries from, walking down a tip's first-parent line ([`below`]); and
//! the land of a task the owner approved before main conflicted with it: over a merge that settles
//! the conflict alone the approve stands by itself; one that changes another path too waits on a
//! fresh reviewer's approve, never on the owner, and lands on it; a commit of the task's own after the approve asks the owner again;
//! and an approve no fresh reviewer gave carries nothing.

use super::stamps::{assess, green, in_review, landed_by, told};
use super::*;
use symphony_board::land::carried::below;
use symphony_board::land::evidence::{self, Standing};
use symphony_board::land::needs::Evidence;

/// Main moves `file` to `text` its own way: its new tip.
fn main_moves(r: &Repo, file: &str, text: &str) -> String {
    write(&r.root, file, text);
    git(&r.root, &["add", "-A"]);
    git(&r.root, &["commit", "-qm", &format!("main moved {file}")]);
    head(&r.root, "main")
}

/// `rev` merged into the branch checked out at `wt` by its executor, each of `files` written before
/// the merge is committed, which settles a conflict by hand: the merge.
fn merged_in(wt: &Path, rev: &str, files: &[(&str, &str)]) -> String {
    // A conflict ends `git merge` red, the merge left to settle and commit.
    symphony_board::sys::output(
        symphony_board::sys::Command::of("git")
            .args(["merge", "-q", "--no-ff", "--no-commit", rev])
            .current_dir(wt),
    )
    .unwrap();
    for (file, text) in files {
        write(wt, file, text);
    }
    git(wt, &["add", "-A"]);
    git(wt, &["commit", "-qm", &format!("Merge {rev}")]);
    head(wt, "HEAD")
}

/// A commit of the branch's own at `wt` writing `file`: the new tip.
fn own(wt: &Path, file: &str, text: &str) -> String {
    write(wt, file, text);
    git(wt, &["add", "-A"]);
    git(wt, &["commit", "-qm", &format!("more work on {file}")]);
    head(wt, "HEAD")
}

/// The commits an approve carries from to `tip` in `r`, as the owner's reader reads them.
fn carried_from(r: &Repo, tip: &str) -> Vec<String> {
    let main = head(&r.root, "main");
    let fork = git(&r.root, &["merge-base", &main, tip]);
    below(&r.root, &main, &fork, tip).unwrap()
}

/// What counts as a merge of main: a commit of two parents whose second main holds, settled by git
/// or by hand. The walk passes each down to the first commit that is none, of the task's own, and
/// never one main holds; a merge of a branch main does not hold ends it at once.
#[test]
fn an_approve_carries_from_the_commits_only_merges_of_main_came_after() {
    let r = Repo::new();
    manifest(&r, "");
    let wt = branch(&r, SLUG, "sim/jump.gd", "extends Node\n");
    let approved = head(&wt, "HEAD");
    assert!(carried_from(&r, &approved).is_empty(), "no merge since");
    // Git's own merge of main, then one whose conflict the executor settled by hand.
    main_moves(&r, "sim/world.gd", "extends Node\n");
    let clean = merged_in(&wt, "main", &[]);
    assert_eq!(carried_from(&r, &clean), std::slice::from_ref(&approved));
    main_moves(&r, "sim/jump.gd", "extends Node2D\n");
    let settled = merged_in(&wt, "main", &[("sim/jump.gd", "extends CharacterBody2D\n")]);
    assert_eq!(
        head(&wt, "HEAD^2"),
        head(&r.root, "main"),
        "a merge of main"
    );
    assert_eq!(
        carried_from(&r, &settled),
        [clean.clone(), approved.clone()]
    );
    // A commit of the task's own: nothing carries to it, and past it nothing below.
    let mine = own(&wt, "sim/dash.gd", "extends Node\n");
    assert!(carried_from(&r, &mine).is_empty());
    main_moves(&r, "sim/sky.gd", "extends Node\n");
    let after = merged_in(&wt, "main", &[]);
    assert_eq!(carried_from(&r, &after), std::slice::from_ref(&mine));
    // A merge of a branch main does not hold is no merge of main.
    let side = r.add("side", Some("side"), "main");
    own(&side, "sim/side.gd", "extends Node\n");
    let other = merged_in(&wt, "side", &[]);
    assert!(carried_from(&r, &other).is_empty());
    // A branch with no commit of its own: its merge of main carries from no commit main holds.
    let empty = r.add(
        "empty",
        Some("ui/empty"),
        &format!("{}^", head(&r.root, "main")),
    );
    main_moves(&r, "sim/sea.gd", "extends Node\n");
    let bare = merged_in(&empty, "main", &[]);
    assert!(carried_from(&r, &bare).is_empty());
}

/// What a merge writes that settles the page's conflict and changes another path by hand.
const BY_HAND: [(&str, &str); 2] = [
    ("ui/page.gd", "extends Container\n"),
    ("ui/hand.gd", "extends Node\n"),
];

/// The owner approved the task's tip, main then conflicted with it, and its executor settled the
/// conflict and nothing else: it lands on that approve and the tests of that tip, no reviewer's
/// approve and no run asked for.
#[test]
fn the_owners_approve_stands_over_a_merge_that_settles_its_conflict_alone() {
    let r = Repo::new();
    manifest(&r, "");
    let slug = "ui/kept-look";
    let (staff, approved) = in_review(&r, slug, &[("ui/page.gd", "extends Node\n")]);
    (r.board.store)
        .say(slug, "owner", &format!("approve {approved}"), None)
        .unwrap();
    assess(&r, slug, &staff.assessor, &["tests", "owner"], &approved);
    green(&r, slug, &approved);
    main_moves(&r, "ui/page.gd", "extends Control\n");
    let wt = r.dir.join(slug.replace('/', "-"));
    let tip = merged_in(&wt, "main", &BY_HAND[..1]);
    let (said, result) = landed_by(&r, slug, &staff.orch);
    result.unwrap();
    assert!(
        said.contains(&format!(
            "owner: Approved by the owner at {}, carried over 1 merge of the default branch to \
             {}\n",
            &approved[..7],
            &tip[..7]
        )),
        "{said}"
    );
    assert_eq!(head(&r.root, "main^2"), tip);
}

/// The card's case: the owner approved the task's tip, main then conflicted with it and its
/// executor settled the conflict, changing another path too. The land waits on a fresh reviewer's approve of the
/// merge, said to the orchestrator, the task neither held nor waiting on the owner; once one
/// approves it, it lands on the owner's approve of the earlier tip, its evidence standing on the
/// owner's line and the reviewer's, and on neither where the board cannot say whose that approve is.
#[test]
fn the_owners_approve_carries_over_a_conflicted_merge_once_a_fresh_reviewer_approves_it() {
    let r = Repo::new();
    manifest(&r, "");
    let slug = "ui/approved-look";
    let (staff, approved) = in_review(&r, slug, &[("ui/page.gd", "extends Node\n")]);
    let store = &r.board.store;
    store
        .say(slug, "owner", &format!("approve {approved}"), None)
        .unwrap();
    main_moves(&r, "ui/page.gd", "extends Control\n");
    let wt = r.dir.join(slug.replace('/', "-"));
    let tip = merged_in(&wt, "main", &BY_HAND);
    assess(&r, slug, &staff.assessor, &["tests", "owner"], &tip);
    green(&r, slug, &tip);
    let before = head(&r.root, "main");
    let (_, result) = landed_by(&r, slug, &staff.orch);
    let (from, at) = (&approved[..7], &tip[..7]);
    let line = format!(
        "{slug} lacks at its tip {at} what it needs: owner (Approved by the owner at {from}, \
         carried over 1 merge of the default branch to {at} once a fresh reviewer approves it), \
         which a fresh reviewer gives at that tip"
    );
    assert_eq!(result, Err(line.clone()));
    assert_eq!(head(&r.root, "main"), before, "main stays where it was");
    assert_eq!(
        told(&r, slug),
        (
            format!(
                "land refused: {line}. Staff a fresh reviewer for it in review, which approves \
                 naming {at}: the owner's approve of an earlier tip carries to it then, and the \
                 owner is not asked again"
            ),
            Some("@orchestrator".into())
        )
    );
    assert_eq!(store.get(slug).unwrap().status, "review", "held on nobody");
    let rev = r.board.session("reviewer");
    store.take_role(slug, &rev, "reviewer").unwrap();
    store
        .verdict(
            slug,
            &rev,
            "approve",
            &format!("{tip}: the merge keeps the page"),
        )
        .unwrap();
    // What a pull request's checks publish stands on the owner's line and the reviewer's.
    let thread = store.thread(slug).unwrap();
    let line = |sender: &str, kind: &str| {
        (thread.iter())
            .rfind(|post| post.sender == sender && post.kind == kind)
            .map(|post| format!("thread:{}", post.id))
            .unwrap()
    };
    let read = evidence::of(store, &r.env(&r.root), slug, Some(&tip)).unwrap();
    let owner = (read.stamps.iter())
        .find(|stamp| stamp.name == "owner")
        .unwrap();
    assert_eq!(owner.standing, Standing::Met, "{}", owner.detail);
    assert_eq!(
        owner.evidence,
        [line("owner", "msg"), line(&rev, "verdict")]
    );
    // Where the board cannot say who held the task's roles, nobody is taken for a fresh reviewer.
    let unread = Evidence {
        thread: &thread,
        runs: Vec::new(),
        ours: vec![slug.into()],
        folder: symphony_board::stamps::read::folder("artifacts", slug),
        main: r.root.clone(),
        deciders: Vec::new(),
        machine: None,
        held: None,
    }
    .owner(&thread, &tip);
    assert!(!unread.met);
    assert!(
        unread.detail.ends_with(&format!(
            "which {rev} approved; whose approve {rev}'s is, the board cannot say"
        )),
        "{}",
        unread.detail
    );
    let (said, result) = landed_by(&r, slug, &staff.orch);
    assert!(
        said.contains(&format!(
            "owner: Approved by the owner at {from}, carried over 1 merge of the default branch \
             to {at}, which {rev} approved"
        )),
        "{said}"
    );
    result.unwrap();
    assert_eq!(head(&r.root, "main^2"), tip);
    assert_eq!(store.get(slug).unwrap().status, "done");
}

/// A commit of the task's own after the owner's approve ends the carry: the owner is asked again,
/// whatever a reviewer approved since.
#[test]
fn a_commit_of_the_tasks_own_after_the_owners_approve_asks_the_owner_again() {
    let r = Repo::new();
    manifest(&r, "");
    let slug = "ui/changed-look";
    let (staff, approved) = in_review(&r, slug, &[("ui/page.gd", "extends Node\n")]);
    let store = &r.board.store;
    store
        .say(slug, "owner", &format!("approve {approved}"), None)
        .unwrap();
    let wt = r.dir.join(slug.replace('/', "-"));
    own(&wt, "ui/more.gd", "extends Node\n");
    main_moves(&r, "ui/other.gd", "extends Node\n");
    let tip = merged_in(&wt, "main", &[]);
    assess(&r, slug, &staff.assessor, &["tests", "owner"], &tip);
    green(&r, slug, &tip);
    let rev = r.board.session("reviewer");
    store.take_role(slug, &rev, "reviewer").unwrap();
    store
        .verdict(slug, &rev, "approve", &format!("{tip}: read it"))
        .unwrap();
    let refused = landed_by(&r, slug, &staff.orch).1.unwrap_err();
    let (from, at) = (&approved[..7], &tip[..7]);
    assert_eq!(
        refused,
        format!(
            "{slug} lacks at its tip {at} what it needs: owner (The owner approved {from}, not the \
             tip {at}), which the owner gives on the task's page, or in chat for its orchestrator \
             to record (tasks owner-ok)"
        )
    );
}

/// The reviewer's approve an owner's approve carries by is held to the land's rule for an approve:
/// one an older board took from the task's executor carries nothing, and the land waits on a fresh
/// reviewer. The owner's approve said in chat carries as the page's does.
#[test]
fn an_approve_no_fresh_reviewer_gave_carries_the_owners_approve_nowhere() {
    let r = Repo::new();
    manifest(&r, "");
    let slug = "ui/said-look";
    let (staff, approved) = in_review(&r, slug, &[("ui/page.gd", "extends Node\n")]);
    let store = &r.board.store;
    store
        .record_owner_approve(slug, &staff.orch, &approved, "approved")
        .unwrap();
    main_moves(&r, "ui/page.gd", "extends Control\n");
    let wt = r.dir.join(slug.replace('/', "-"));
    let tip = merged_in(&wt, "main", &BY_HAND);
    assess(&r, slug, &staff.assessor, &["tests", "owner"], &tip);
    green(&r, slug, &tip);
    // The executor's approve of its own merge, as an older board took one.
    store
        .landed(
            slug,
            &staff.exe,
            &format!("approve: {tip}: mine"),
            true,
            &["review"],
        )
        .unwrap();
    let refused = landed_by(&r, slug, &staff.orch).1.unwrap_err();
    let (from, at, exe) = (&approved[..7], &tip[..7], &staff.exe);
    assert_eq!(
        refused,
        format!(
            "{slug} lacks at its tip {at} what it needs: owner (Approved by the owner at {from}, \
             recorded from chat by {}, carried over 1 merge of the default branch to {at}, which \
             {exe} approved; {slug}'s approve is {exe}'s, which executed it or work under it: a \
             fresh reviewer, one that did not write or execute it, approves it), which a fresh \
             reviewer gives at that tip",
            staff.orch
        )
    );
    assert_eq!(told(&r, slug).1.as_deref(), Some("@orchestrator"));
}
