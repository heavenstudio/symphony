//! What stood at a commit standing at a tip reached from it by clean merges of the default branch
//! alone (docs/workflow/TASKS.md, "Merges of the default branch"), in scratch repositories on a
//! board of their own: a task approved, assessed, tested and pictured at A lands after two merges
//! of main with nothing given again; a red run at the merge refuses it. What keeps the merges from
//! carrying (a conflict settled by hand, a commit of the task's own, a merge of a commit main does
//! not hold, a merge that changes a path that did not conflict) is tried where it is decided, on
//! [`covered`]'s answer and [`Needed::of`]'s over a repository, and once through the land.

use super::stamps::{assess, green, in_review, landed_by, ran, told};
use super::*;
use symphony_board::cli::machine_work::recorded::Phase;
use symphony_board::land::needs::Needed;
use symphony_board::land::{Approval, Covered, covered};

const CODE: &str = "sim/world.gd";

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
fn main_moves(r: &Repo, file: &str, text: &str) -> String {
    write(&r.root, file, text);
    git(&r.root, &["add", "-A"]);
    git(&r.root, &["commit", "-qm", &format!("main moved {file}")]);
    head(&r.root, "main")
}

/// `rev` merged into the branch at `wt`, `files` written before the merge is committed: the merge.
fn merged(wt: &Path, rev: &str, files: &[(&str, &str)]) -> String {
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
/// tells the executor to merge and land again, with no reviewer, and it lands on the approve of A
/// once a test run is green at the tip, though its needs name none, and not before.
#[test]
fn conflicts_in_documents_settled_by_merges_land_on_the_approve_it_had() {
    const DOC: &str = "docs/WORLD.md";
    let r = Repo::new();
    manifest(&r, "");
    main_moves(&r, DOC, "The world.\n");
    let wt = branch(&r, SLUG, DOC, "The world, in 2D.\n");
    let tip = head(&wt, "HEAD");
    let people = approved(&r, SLUG, &format!("{tip}: read it"));
    let moved = main_moves(&r, DOC, "The world, round.\n");
    let refused = landed_by(&r, SLUG, &people.orch).1.unwrap_err();
    assert_eq!(
        told(&r, SLUG),
        (
            format!(
                "land refused: {SLUG} conflicts with main at {}: {DOC}. Merge main into {SLUG}, \
                 settling the conflict in those documents and changing nothing else, run its \
                 tests at the new tip through the project's recorded recipes, and land it again: \
                 its approve stands over that merge, so {SLUG} stays as it is and no reviewer \
                 reads it again. A change beyond those conflicts, or a move back to review, asks \
                 for a fresh approve of the new tip",
                &moved[..7]
            ),
            Some("@executor".into())
        ),
        "{refused}"
    );
    let first = merged(&wt, "main", &[(DOC, "The world, round, in 2D.\n")]);
    main_moves(&r, DOC, "The world, round and blue.\n");
    let second = merged(&wt, "main", &[(DOC, "The world, round and blue, in 2D.\n")]);
    // The tests of A are of another tip here, as before a merge was settled by hand.
    green(&r, SLUG, &tip);
    let refused = landed_by(&r, SLUG, &people.orch).1.unwrap_err();
    assert!(
        refused.contains(&format!(
            "tests (No build or test at {}: the last ran at {})",
            &second[..7],
            &tip[..7]
        )),
        "{refused}"
    );
    assert_eq!(r.board.store.get(SLUG).unwrap().status, "done");
    green(&r, SLUG, &second);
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
    assert!(
        refused.ends_with(&format!("settles by hand a conflict in {SKILL}")),
        "{refused}"
    );
}

/// A conflict settled by hand is new work of the task's own: the land sends the merge to its
/// reviewer, the path named, whatever clean merges of main came after it, and no other stamp given
/// before it stands, the tests' among them.
#[test]
fn a_merge_that_settles_a_conflict_by_hand_goes_back_to_its_reviewer() {
    let r = Repo::new();
    let (wt, tip) = branched(&r);
    let people = approved(&r, SLUG, &format!("{tip}: read it"));
    main_moves(&r, CODE, "extends Object\n");
    let by_hand = merged(&wt, "main", &[(CODE, "extends Node2D # and Object\n")]);
    let moved = main_moves(&r, "sim/other.gd", "extends Object\n");
    let top = merged(&wt, "main", &[]);
    let refused = landed_by(&r, SLUG, &people.orch).1.unwrap_err();
    assert_eq!(
        refused,
        format!(
            "{SLUG}'s tip {} is merges of the default branch over its approved commit, but its \
             merge {} settles by hand a conflict in {CODE}",
            &top[..7],
            &by_hand[..7]
        )
    );
    assert_eq!(head(&r.root, "main"), moved, "main stays where it was");
    assert_eq!(told(&r, SLUG).1.as_deref(), Some("@reviewer"));
    let task = r.board.store.get(SLUG).unwrap();
    assert_eq!(task.status, "review");
    let needed = Needed::of(&task, &r.root, Some(&top)).unwrap();
    assert_eq!(
        needed.over,
        [by_hand.as_str()],
        "nothing given at the tip A"
    );
    // Approved itself, the merge stands under the clean one after it.
    assert!(matches!(answer(&r, &wt, &by_hand), Ok(Covered::Merged(_))));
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
    assert!(
        refused.ends_with(&format!("settles by hand a conflict in {CODE}")),
        "{refused}"
    );
}

/// A conflict in a generator's outputs is the land's to settle, by main's side, so a merge that
/// settled one there stands; one in a source beside it is by hand all the same.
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
    assert!(
        refused.ends_with(&format!("settles by hand a conflict in {CODE}")),
        "{refused}"
    );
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
