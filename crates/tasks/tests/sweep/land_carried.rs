//! What stood at a commit standing at a tip reached from it by merges of the default branch alone
//! (docs/workflow/TASKS.md, "Merges of the default branch"), in scratch repositories on a board of
//! their own: a task approved, assessed, tested and pictured at A lands after two merges of main
//! with nothing given again, and after one settled by hand once a verdict names it; a red run at
//! the merge refuses it. What keeps the merges from carrying (a commit of the task's own, a merge of a commit main does
//! not hold, a merge that changes a path that did not conflict) is tried where it is decided, on
//! [`covered`]'s answer and [`Needed::of`]'s over a repository, and once through the land.

use super::stamps::{assess, green, in_review, landed_by, ran, told};
use super::*;
use symphony_board::cli::machine_work::recorded::Phase;
use symphony_board::land::needs::Needed;
use symphony_board::land::regenerate;
use symphony_board::land::{Approval, Covered, covered};

const CODE: &str = "sim/world.gd";

/// How the refusal of an approve ends that a conflict settled by hand in `file` came after.
fn settled(file: &str) -> String {
    format!("settles by hand a conflict in {file}: its reviewer reads that settling alone")
}

/// A repository whose main holds [`CODE`], and `SLUG`'s branch changing it: the worktree and the
/// tip, on no board.
fn branched(r: &Repo) -> (PathBuf, String) {
    manifest(r, "");
    main_moves(r, CODE, "extends Node\n");
    let wt = branch(r, SLUG, CODE, "extends Node2D\n");
    let tip = head(&wt, "HEAD");
    (wt, tip)
}

/// Main moves `file` to `text` its own way: its new tip.
pub(super) fn main_moves(r: &Repo, file: &str, text: &str) -> String {
    write(&r.root, file, text);
    git(&r.root, &["add", "-A"]);
    git(&r.root, &["commit", "-qm", &format!("main moved {file}")]);
    head(&r.root, "main")
}

/// `rev` merged into the branch at `wt`, `files` written before the merge is committed: the merge.
pub(super) fn merged(wt: &Path, rev: &str, files: &[(&str, &str)]) -> String {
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

/// What the land's own rule ([`covered`]) answers of `SLUG`'s tip in `wt` over main as it is, under
/// an approve naming `approved`.
fn answer(r: &Repo, wt: &Path, approved: &str) -> Result<Covered, String> {
    let approval = Approval {
        by: "a-reviewer".into(),
        at: 0.0,
        text: format!("{approved}: read it"),
        review_from: None,
    };
    let (base, tip) = (head(&r.root, "main"), head(wt, "HEAD"));
    covered(&r.root, SLUG, &base, &tip, &approval)
}

/// The approve of `approved` does not stand at the tip in `wt`: a refusal starting with `line`.
#[track_caller]
fn assert_unread(r: &Repo, wt: &Path, approved: &str, line: &str) {
    let refused = answer(r, wt, approved).unwrap_err();
    assert!(refused.starts_with(line), "{refused}");
}

/// The owner's case: approved, assessed, tested and pictured at A, the branch then merged main
/// twice without a conflict. It lands with nothing reviewed, assessed or run again, its lines
/// saying what each stood over. A red run at the merge is newer word of the tests, and refuses
/// until the command runs green.
#[test]
fn a_task_stamped_at_a_commit_lands_over_two_merges_of_main_with_nothing_given_again() {
    let r = Repo::new();
    manifest(&r, "");
    let (staff, tip) = in_review(&r, SLUG, &[(CODE, "extends Node2D\n")]);
    let store = &r.board.store;
    let wt = r.dir.join(SLUG.replace('/', "-"));
    let stamps = ["tests", "review", "pictures"];
    assess(&r, SLUG, &staff.assessor, &stamps, &tip);
    let rev = r.board.session("reviewer");
    store.take_role(SLUG, &rev, "reviewer").unwrap();
    store
        .verdict(SLUG, &rev, "approve", &format!("{tip}: read it"))
        .unwrap();
    green(&r, SLUG, &tip);
    let shot = format!("{tip}: artifacts/{SLUG}/wide.png");
    store.say(SLUG, &staff.exe, &shot, None).unwrap();

    main_moves(&r, "sim/first.gd", "extends Object\n");
    let first = merged(&wt, "main", &[]);
    main_moves(&r, "sim/second.gd", "extends Object\n");
    let second = merged(&wt, "main", &[]);

    // The merge's own red run is newer than A's green one, and the same command green clears it.
    ran(&r, SLUG, &second, "cargo test -p sim", Phase::Test, 101);
    let refused = landed_by(&r, SLUG, &staff.orch).1.unwrap_err();
    assert!(
        refused.contains(&format!("tests (red at {}", &second[..7])),
        "{refused}"
    );
    green(&r, SLUG, &second);
    let needed = |r: &Repo| Needed::of(&store.get(SLUG).unwrap(), &r.root, Some(&second)).unwrap();
    assert_eq!(needed(&r).over, [first.clone(), tip.clone()]);

    let (said, result) = landed_by(&r, SLUG, &staff.orch);
    result.unwrap();
    let since = "standing over 2 merges of the default branch";
    for line in [
        format!(
            "naming {}, which stands over 2 merges of main ({}, {})",
            &tip[..7],
            &second[..7],
            &first[..7]
        ),
        format!(
            "it needs tests, review, pictures at {} (its assessment by {} at {}, {since})",
            &second[..7],
            staff.assessor,
            &tip[..7]
        ),
        format!(
            "pictures: Pictures at {}, posted by {}, {since}",
            &tip[..7],
            staff.exe
        ),
    ] {
        assert!(said.contains(&line), "{line}\nin {said}");
    }
    assert_eq!(head(&r.root, "main^2"), second);
    assert!(
        last(&r, SLUG).contains(&format!(
            "; its approve of {} stands over 2 merges of main",
            &tip[..7]
        )),
        "{}",
        last(&r, SLUG)
    );
}

/// The tests green at A stand at the merge with no run there, and a task whose assessment at A
/// needs no review lands from review over the merge, no default stamp back.
#[test]
fn the_tests_and_the_assessment_of_a_commit_stand_over_a_merge_of_main() {
    let r = Repo::new();
    manifest(&r, "");
    let (staff, tip) = in_review(&r, SLUG, &[("sim/jump.gd", "extends Node\n")]);
    assess(&r, SLUG, &staff.assessor, &["tests"], &tip);
    main_moves(&r, "sim/other.gd", "extends Object\n");
    let merge = merged(&r.dir.join(SLUG.replace('/', "-")), "main", &[]);
    // With no run anywhere the tests are missing at the tip.
    let refused = landed_by(&r, SLUG, &staff.orch).1.unwrap_err();
    assert!(
        refused.contains(&format!(
            "tests (No build or test recorded for it at {}",
            &merge[..7]
        )),
        "{refused}"
    );
    green(&r, SLUG, &tip);
    let (said, result) = landed_by(&r, SLUG, &staff.orch);
    result.unwrap();
    assert!(
        said.contains(&format!("; tests: Green at {}: ", &tip[..7]))
            && said.contains(", standing over 1 merge of the default branch\n"),
        "{said}"
    );
    assert_eq!(head(&r.root, "main^2"), merge);
}

/// Conflicts in documents alone, settled by hand in one merge of main after another: the refusal
/// tells the executor to merge and land again, and it lands on the approve, the assessment and the
/// tests of A, with nothing read or run again.
#[test]
fn conflicts_in_documents_settled_by_merges_land_on_the_approve_it_had() {
    const DOC: &str = "docs/WORLD.md";
    let r = Repo::new();
    manifest(&r, "");
    main_moves(&r, DOC, "The world.\n");
    let wt = branch(&r, SLUG, DOC, "The world, in 2D.\n");
    let tip = head(&wt, "HEAD");
    let people = approved(&r, SLUG, &format!("{tip}: read it"));
    let assessor = r.board.session("reviewer");
    assess(&r, SLUG, &assessor, &["tests", "review"], &tip);
    green(&r, SLUG, &tip);
    let moved = main_moves(&r, DOC, "The world, round.\n");
    let refused = landed_by(&r, SLUG, &people.orch).1.unwrap_err();
    assert_eq!(
        told(&r, SLUG),
        (
            format!(
                "land refused: {SLUG} conflicts with main at {}: {DOC}. Merge main into {SLUG}, \
                 settling the conflict in those documents and changing nothing else, and land it \
                 again: its approve and its tests stand over that merge, so {SLUG} stays as it is \
                 and nothing is read or run again. A change beyond those conflicts, or a move \
                 back to review, asks for a fresh approve of the new tip",
                &moved[..7]
            ),
            Some("@executor".into())
        ),
        "{refused}"
    );
    let first = merged(&wt, "main", &[(DOC, "The world, round, in 2D.\n")]);
    main_moves(&r, DOC, "The world, round and blue.\n");
    let second = merged(&wt, "main", &[(DOC, "The world, round and blue, in 2D.\n")]);
    let (said, result) = landed_by(&r, SLUG, &people.orch);
    result.unwrap();
    assert!(
        said.contains(&format!(
            "naming {}, which stands over 2 merges of main ({}, {}), settling conflicts in \
             documents alone ({DOC})",
            &tip[..7],
            &second[..7],
            &first[..7]
        )),
        "{said}"
    );
    assert_eq!(head(&r.root, "main^2"), second);
}

/// Each mark git writes around a conflict is found by its file and line in a file a merge settled,
/// under a commit of the task's own too, until one takes it out; no other line is, nor any in a
/// file no merge settled, in a generator's outputs or in one the settling deleted.
#[test]
fn a_mark_left_in_a_file_a_merge_settled_is_named_by_its_line() {
    const DOC: &str = "docs/WORLD.md";
    const GONE: &str = "docs/GONE.md";
    const MADE: &str = "gen/out.txt";
    let r = Repo::new();
    let generator = "{ name = \"the bundle\", outputs = \"gen/\", command = [\"true\"] }";
    manifest(&r, &format!("\n[land]\ngenerators = [{generator}]\n"));
    let wt = branch(&r, SLUG, DOC, "The world, in 2D.\n");
    let all = "<<<<<<< HEAD\n||||||| base\n=======\n>>>>>>> main\n";
    for (file, text) in [(GONE, "ours\n"), (MADE, "ours\n"), ("docs/MERGING.md", all)] {
        write(&wt, file, text);
    }
    git(&wt, &["add", "-A"]);
    git(&wt, &["commit", "-qm", "how a merge reads"]);
    let own = head(&wt, "HEAD");
    for file in [DOC, GONE, MADE] {
        main_moves(&r, file, "main's\n");
    }
    let marks = || {
        let (base, tip) = (head(&r.root, "main"), head(&wt, "HEAD"));
        symphony_board::land::carried::marks(&r.root, &base, &tip).unwrap()
    };
    assert!(marks().is_empty(), "no merge settled anything");
    let settle = |text: &str| {
        git(&wt, &["reset", "-q", "--hard", &own]);
        merged(&wt, "main", &[(DOC, text), (GONE, "both\n"), (MADE, all)]);
        fs::remove_file(wt.join(GONE)).unwrap();
        git(&wt, &["add", "-A"]);
        git(&wt, &["commit", "-q", "--amend", "--no-edit"]);
    };
    for mark in ["<<<<<<< HEAD", "||||||| 1a2b3c4", "=======", ">>>>>>> main"] {
        settle(&format!("The world.\n\n{mark}\nRound.\n"));
        assert_eq!(marks(), [format!("{DOC}:3")], "{mark}");
    }
    write(&wt, "sim/jump.gd", "extends Node\n");
    git(&wt, &["add", "-A"]);
    git(&wt, &["commit", "-qm", "a commit of its own"]);
    assert_eq!(marks(), [format!("{DOC}:3")], "under a later commit");
    write(&wt, DOC, "The world.\n\nRound.\n");
    git(&wt, &["commit", "-qam", "settled"]);
    assert!(marks().is_empty(), "taken out by a later commit");
    settle("======\n========\n=======x\n ======= \n> > >>>>>>>\n");
    assert!(marks().is_empty(), "no line git writes");

    let nowhere = symphony_board::land::carried::marks(&r.root, "main", "no-such-commit");
    assert!(nowhere.unwrap_err().starts_with("git cannot read"));
}

/// The approve stands over a merge that settles a document, which nobody reads: with a mark left
/// in it the land refuses, says so to the executor and leaves main where it was.
#[test]
fn a_document_settled_with_its_marks_left_in_does_not_land() {
    const DOC: &str = "docs/WORLD.md";
    let r = Repo::new();
    manifest(&r, "");
    let wt = branch(&r, SLUG, DOC, "The world, in 2D.\n");
    let tip = head(&wt, "HEAD");
    let people = approved(&r, SLUG, &format!("{tip}: read it"));
    let moved = main_moves(&r, DOC, "The world, round.\n");
    let marked = "<<<<<<< HEAD\nThe world, in 2D.\n=======\nThe world, round.\n>>>>>>> main\n";
    let merge = merged(&wt, "main", &[(DOC, marked)]);
    assert!(matches!(answer(&r, &wt, &tip), Ok(Covered::Merged(_))));
    let refused = landed_by(&r, SLUG, &people.orch).1.unwrap_err();
    assert_eq!(
        refused,
        format!(
            "{SLUG}'s tip {} still holds conflict marks where it settled a merge: {DOC}:1, \
             {DOC}:3, {DOC}:5",
            &merge[..7]
        )
    );
    assert_eq!(told(&r, SLUG).1.as_deref(), Some("@executor"));
    assert_eq!(head(&r.root, "main"), moved);
}

/// A guide, the rules and a skill instruct every agent, so a conflict there is no document's: the
/// merge that settles it goes to its reviewer.
#[test]
fn a_merge_that_settles_a_skill_by_hand_goes_back_to_its_reviewer() {
    const SKILL: &str = "skills/jump/SKILL.md";
    let r = Repo::new();
    manifest(&r, "");
    main_moves(&r, SKILL, "Jump.\n");
    let wt = branch(&r, SLUG, SKILL, "Jump high.\n");
    let tip = head(&wt, "HEAD");
    main_moves(&r, SKILL, "Jump far.\n");
    merged(&wt, "main", &[(SKILL, "Jump high and far.\n")]);
    let refused = answer(&r, &wt, &tip).unwrap_err();
    assert!(refused.ends_with(&settled(SKILL)), "{refused}");
}

/// The owner's case: approved, assessed, tested and pictured at A, the executor then settled a
/// conflict with main by hand. The land sends the merge to its reviewer, the path named, whatever
/// clean merge of main came after it, and lands once a verdict names the merged tip, on the tests
/// and the pictures of A, with no run recorded at any merge.
#[test]
fn a_conflict_settled_by_hand_lands_on_its_reviewers_verdict_alone() {
    let r = Repo::new();
    let (wt, tip) = branched(&r);
    let people = approved(&r, SLUG, &format!("{tip}: read it"));
    let store = &r.board.store;
    let assessor = r.board.session("reviewer");
    assess(&r, SLUG, &assessor, &["tests", "review", "pictures"], &tip);
    green(&r, SLUG, &tip);
    let shot = format!("{tip}: artifacts/{SLUG}/wide.png");
    store.say(SLUG, &people.exe, &shot, None).unwrap();
    main_moves(&r, CODE, "extends Object\n");
    let by_hand = merged(&wt, "main", &[(CODE, "extends Node2D # and Object\n")]);
    let moved = main_moves(&r, "sim/other.gd", "extends Object\n");
    let top = merged(&wt, "main", &[]);
    let refused = landed_by(&r, SLUG, &people.orch).1.unwrap_err();
    assert_eq!(
        refused,
        format!(
            "{SLUG}'s tip {} is merges of the default branch over its approved commit, but its \
             merge {} {}",
            &top[..7],
            &by_hand[..7],
            settled(CODE)
        )
    );
    assert_eq!(head(&r.root, "main"), moved, "main stays where it was");
    assert_eq!(told(&r, SLUG).1.as_deref(), Some("@reviewer"));
    assert_eq!(store.get(SLUG).unwrap().status, "review");
    // Approved itself, the merge stands under the clean one after it.
    assert!(matches!(answer(&r, &wt, &by_hand), Ok(Covered::Merged(_))));

    let text = format!("{top}: read the settling");
    store.verdict(SLUG, &people.rev, "approve", &text).unwrap();
    let (said, result) = landed_by(&r, SLUG, &people.orch);
    result.unwrap();
    let since = "standing over 2 merges of the default branch";
    for stands in ["tests: Green at", "pictures: Pictures at"] {
        assert!(
            said.contains(&format!("; {stands} {}", &tip[..7])) && said.contains(since),
            "{stands}: {said}"
        );
    }
    assert_eq!(head(&r.root, "main^2"), top);
}

/// A task its assessment asked no review of needs one of the settling, and its tests stand.
#[test]
fn a_conflict_settled_by_hand_needs_a_reviewer_where_none_was_needed() {
    let r = Repo::new();
    manifest(&r, "");
    main_moves(&r, CODE, "extends Node\n");
    let (staff, tip) = in_review(&r, SLUG, &[(CODE, "extends Node2D\n")]);
    assess(&r, SLUG, &staff.assessor, &["tests"], &tip);
    green(&r, SLUG, &tip);
    main_moves(&r, CODE, "extends Object\n");
    let wt = r.dir.join(SLUG.replace('/', "-"));
    let top = merged(&wt, "main", &[(CODE, "extends Node2D # and Object\n")]);
    let refused = landed_by(&r, SLUG, &staff.orch).1.unwrap_err();
    let why = format!("; its merge {} {}", &top[..7], settled(CODE));
    assert!(refused.ends_with(&why), "{refused}");
    assert_eq!(told(&r, SLUG).1.as_deref(), Some("@orchestrator"));

    let store = &r.board.store;
    let rev = r.board.session("reviewer");
    store.take_role(SLUG, &rev, "reviewer").unwrap();
    let text = format!("{top}: read the settling");
    store.verdict(SLUG, &rev, "approve", &text).unwrap();
    landed_by(&r, SLUG, &staff.orch).1.unwrap();
    assert_eq!(head(&r.root, "main^2"), top);
}

/// A commit of the task's own after a settled merge, or a path the merge changed that did not
/// conflict, clears the tests: a verdict naming the tip does not stand for them.
#[test]
fn a_change_beyond_the_settling_needs_its_tests_again() {
    let r = Repo::new();
    let (wt, tip) = branched(&r);
    let needed = |r: &Repo, wt: &Path| {
        let approve = approved(r, SLUG, &format!("{}: read it", head(wt, "HEAD")));
        assess(r, SLUG, &r.board.session("reviewer"), &["tests"], &tip);
        green(r, SLUG, &tip);
        landed_by(r, SLUG, &approve.orch).1.unwrap_err()
    };
    main_moves(&r, CODE, "extends Object\n");
    let settling = [(CODE, "extends Node2D # and Object\n")];
    let merge = merged(&wt, "main", &settling);
    write(&wt, CODE, "extends Node3D\n");
    git(&wt, &["commit", "-qam", "one more thing"]);
    let refused = needed(&r, &wt);
    assert!(refused.contains("tests (No build or test at"), "{refused}");

    // The same settling with a path beside it changed by hand.
    git(&wt, &["reset", "-q", "--hard", &format!("{merge}^1")]);
    merged(
        &wt,
        "main",
        &[settling[0], ("sim/hidden.gd", "extends Node3D\n")],
    );
    let tip = head(&wt, "HEAD");
    let task = r.board.store.get(SLUG).unwrap();
    let over = Needed::of(&task, &r.root, Some(&tip)).unwrap().over;
    assert!(over.is_empty(), "{over:?}");
}

/// A conflict git leaves no marker for, a change that met a deletion, is settled by hand too,
/// though the merge holds what git's own tree does.
#[test]
fn a_merge_that_keeps_code_main_deleted_goes_back_to_its_reviewer() {
    let r = Repo::new();
    let (wt, tip) = branched(&r);
    fs::remove_file(r.root.join(CODE)).unwrap();
    git(&r.root, &["add", "-A"]);
    git(&r.root, &["commit", "-qm", "main deleted the world"]);
    merged(&wt, "main", &[(CODE, "extends Node2D\n")]);
    let refused = answer(&r, &wt, &tip).unwrap_err();
    assert!(refused.ends_with(&settled(CODE)), "{refused}");
}

/// What a merge of main holds in a generator's outputs, settling a conflict or beside none, lands
/// where it merges clean, until the regenerator makes them of main's sources.
#[test]
fn what_a_merge_holds_in_generated_outputs_lands_until_they_are_made_again() {
    const MADE: &str = "gen/out.txt";
    for (theirs, by_hand) in [("main's, again\n", MADE), ("main's\n", "gen/hand.txt")] {
        let r = Repo::new();
        let script = format!("rm -rf gen && mkdir gen && cp {CODE} {MADE}");
        let generator = format!(
            "{{ name = \"the bundle\", outputs = \"gen/\", command = [\"sh\", \"-c\", \"{script}\"] }}"
        );
        manifest(&r, &format!("\n[land]\ngenerators = [{generator}]\n"));
        main_moves(&r, MADE, "main's\n");
        let wt = branch(&r, SLUG, MADE, "the branch's\n");
        let tip = head(&wt, "HEAD");
        let people = approved(&r, SLUG, &format!("{tip}: good"));
        main_moves(&r, CODE, "extends Node\n");
        if theirs != "main's\n" {
            main_moves(&r, MADE, theirs);
        }
        let merge = merged(&wt, "main", &[(by_hand, "by hand\n")]);
        let line = landed(&r, SLUG, &people.orch).1.unwrap();
        assert!(!line.contains("generated paths"), "{line}");
        assert_eq!(head(&r.root, "main^2"), merge);
        let shown = |path: &str| git(&r.root, &["show", &format!("main:{path}")]);
        assert_eq!(shown(by_hand), "by hand");

        let made = regenerate::run(&r.board.store, &r.env(&r.root), &mut Vec::new());
        made.unwrap();
        assert_eq!(shown(MADE), "extends Node");
        assert_eq!(
            git(
                &r.root,
                &["ls-tree", "-r", "--name-only", "main", "--", "gen"]
            ),
            MADE
        );
    }
}

/// A generator's outputs are made again after the land, so a merge that settled a conflict in one
/// stands; one in a source beside it is by hand all the same.
#[test]
fn a_merge_whose_conflicts_are_all_in_generated_outputs_stands() {
    const MADE: &str = "gen/out.txt";
    let r = Repo::new();
    let generator = "{ name = \"the bundle\", outputs = \"gen/\", command = [\"true\"] }";
    manifest(&r, &format!("\n[land]\ngenerators = [{generator}]\n"));
    main_moves(&r, MADE, "main's\n");
    main_moves(&r, CODE, "extends Node\n");
    let wt = branch(&r, SLUG, MADE, "the branch's\n");
    let tip = head(&wt, "HEAD");
    main_moves(&r, MADE, "main's, made again\n");
    merged(&wt, "main", &[(MADE, "both\n")]);
    assert!(matches!(answer(&r, &wt, &tip), Ok(Covered::Merged(_))));

    write(&wt, CODE, "extends Node2D\n");
    git(&wt, &["commit", "-qam", "the world too"]);
    let tip = head(&wt, "HEAD");
    main_moves(&r, MADE, "main's, once more\n");
    main_moves(&r, CODE, "extends Object\n");
    let files = [(MADE, "all\n"), (CODE, "extends Node2D # and Object\n")];
    merged(&wt, "main", &files);
    let refused = answer(&r, &wt, &tip).unwrap_err();
    assert!(refused.ends_with(&settled(CODE)), "{refused}");
}

/// A commit beyond the merge, or between the approved commit and the merge, is the task's own:
/// back to its reviewer, and nothing given before it stands.
#[test]
fn a_commit_of_the_tasks_own_after_the_approved_one_clears_what_stood() {
    let r = Repo::new();
    let (wt, tip) = branched(&r);
    main_moves(&r, "sim/first.gd", "extends Object\n");
    let merge = merged(&wt, "main", &[]);
    assert!(matches!(answer(&r, &wt, &tip), Ok(Covered::Merged(_))));
    write(&wt, CODE, "extends Node3D\n");
    git(&wt, &["commit", "-qam", "one more thing"]);
    let own = head(&wt, "HEAD");
    let line = |n: usize| format!("{SLUG} has {n} commits after the approved {}: ", &tip[..7]);
    assert_unread(&r, &wt, &tip, &line(3));
    main_moves(&r, "sim/other.gd", "extends Object\n");
    merged(&wt, "main", &[]);
    assert_unread(&r, &wt, &tip, &line(5));
    assert!(answer(&r, &wt, &merge).is_err());
    assert!(matches!(answer(&r, &wt, &own), Ok(Covered::Merged(_))));
}

/// The approved commit merged into main's, main first, is no merge made on the approved commit.
#[test]
fn a_merge_made_on_mains_commit_goes_back_to_its_reviewer() {
    let r = Repo::new();
    let (wt, tip) = branched(&r);
    main_moves(&r, "sim/other.gd", "extends Object\n");
    git(&wt, &["checkout", "-q", "--detach", "main"]);
    let merge = merged(&wt, &tip, &[]);
    git(&wt, &["checkout", "-q", "-B", SLUG, &merge]);
    let line = format!("{SLUG} has 2 commits after the approved {}: ", &tip[..7]);
    assert_unread(&r, &wt, &tip, &line);
}

/// A merge of a branch main does not hold brings commits no land read.
#[test]
fn a_merge_of_a_commit_main_does_not_hold_goes_back_to_its_reviewer() {
    let r = Repo::new();
    let (wt, tip) = branched(&r);
    let other = r.add("other", Some("sim/other"), "main");
    write(&other, "sim/other.gd", "extends Object\n");
    git(&other, &["add", "-A"]);
    git(&other, &["commit", "-qm", "work nobody landed"]);
    merged(&wt, "sim/other", &[]);
    let line = format!("{SLUG} has 2 commits after the approved {}: ", &tip[..7]);
    assert_unread(&r, &wt, &tip, &line);
}

/// A merge without a conflict that changes a path by hand all the same holds a change nobody read.
#[test]
fn a_merge_that_changes_a_path_that_did_not_conflict_goes_back_to_its_reviewer() {
    let r = Repo::new();
    let (wt, tip) = branched(&r);
    main_moves(&r, "sim/other.gd", "extends Object\n");
    merged(&wt, "main", &[("sim/hidden.gd", "extends Node3D\n")]);
    let refused = answer(&r, &wt, &tip).unwrap_err();
    assert!(
        refused.ends_with("changes sim/hidden.gd where the two did not conflict"),
        "{refused}"
    );
}
