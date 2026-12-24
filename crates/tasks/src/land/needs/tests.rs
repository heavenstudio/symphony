//! What a land requires of a task at its tip, and the refusal naming what it lacks and who gives it.

use super::*;
use crate::cli::machine_work::recorded::{Phase, Step};
use serde_json::json;
use std::collections::BTreeMap;

const SLUG: &str = "tools/lamp";
const TIP: &str = "4be91c2aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const OTHER: &str = "7c0ffee1bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

fn task(fields: Vec<(&str, serde_json::Value)>) -> Task {
    Task {
        branch: None,
        id: 1,
        slug: SLUG.into(),
        title: "A lamp".into(),
        body: String::new(),
        status: "review".into(),
        priority: 2,
        parent: None,
        created_by: "owner".into(),
        created: 0.0,
        updated: 0.0,
        links: Vec::new(),
        depends: Vec::new(),
        roles: Vec::new(),
        instruction: false,
        fields: BTreeMap::from([(
            crate::red::FIELDS.to_string(),
            (fields.into_iter())
                .map(|(name, value)| (name.to_string(), value))
                .collect(),
        )]),
    }
}

fn assessed(stamps: &[&str], tip: Option<&str>) -> serde_json::Value {
    json!({"stamps": stamps, "tip": tip, "by": "slate-owl", "why": "a store query and its test"})
}

/// A folder outside every repository: the catalogue there is the Symphony's own.
fn nowhere() -> std::path::PathBuf {
    std::env::temp_dir()
}

fn needed(stamps: &[&str], tip: Option<&str>) -> Needed {
    let task = task(vec![(crate::stamps::NEEDS, assessed(stamps, tip))]);
    Needed::of(&task, &nowhere(), Some(TIP)).unwrap()
}

#[test]
fn a_task_needs_its_assessment_even_with_a_legacy_mark_and_the_defaults_with_none() {
    let unassessed = Needed::of(&task(Vec::new()), &nowhere(), Some(TIP)).unwrap();
    assert_eq!(unassessed.stamps, ["review"]);
    assert!(unassessed.review() && unassessed.needs.is_none());
    assert!(
        !unassessed.told(),
        "a land says nothing new of a task as before stamps"
    );
    assert_eq!(unassessed.stale(TIP), None);
    let tests = needed(&["tests"], Some(TIP));
    assert_eq!(tests.stamps, ["tests"]);
    assert!(!tests.review() && tests.told());
    let none = needed(&[], Some(TIP));
    assert!(none.stamps.is_empty() && none.told());
    // On another tip, or from the brief, the defaults stand beside what it names.
    assert_eq!(needed(&["tests"], Some(OTHER)).stamps, ["tests", "review"]);
    assert_eq!(needed(&[], None).stamps, ["review"]);
    // A legacy mark never bypasses the assessment.
    let fast = task(vec![
        ("fast_fix", json!("a one-line fix")),
        (crate::stamps::NEEDS, assessed(&["tests"], Some(TIP))),
    ]);
    let fast = Needed::of(&fast, &nowhere(), Some(TIP)).unwrap();
    assert_eq!(fast.stamps, ["tests"]);
    assert!(fast.needs.is_some() && fast.told());
}

#[test]
fn an_assessment_of_another_tip_or_the_brief_is_stale_saying_whose_and_what_it_read() {
    assert_eq!(needed(&["tests"], Some(TIP)).stale(TIP), None);
    assert_eq!(
        needed(&["tests"], Some(OTHER)).stale(TIP).unwrap(),
        "its assessment by slate-owl read 7c0ffee, not the tip 4be91c2, so the catalogue's \
         defaults stand beside the stamps it names: an assessment lowers what a task needs only \
         on the tip it read"
    );
    assert!(
        (needed(&[], None).stale(TIP).unwrap())
            .starts_with("its assessment by slate-owl read the brief alone, not the tip 4be91c2,")
    );
}

#[test]
fn the_lands_line_says_what_it_needs_from_where_and_each_stamp_standing() {
    let met = [(
        "tests".to_string(),
        "Green at 4be91c2: `cargo test`".to_string(),
    )];
    assert_eq!(
        needed(&["tests"], Some(TIP)).line(SLUG, TIP, &met),
        "land tools/lamp: it needs tests at 4be91c2 (its assessment by slate-owl); tests: Green \
         at 4be91c2: `cargo test`"
    );
    assert_eq!(
        needed(&[], Some(TIP)).line(SLUG, TIP, &[]),
        "land tools/lamp: it needs none at 4be91c2 (its assessment by slate-owl)"
    );
    assert_eq!(
        needed(&["tests"], Some(OTHER)).line(SLUG, TIP, &[]),
        "land tools/lamp: it needs tests, review at 4be91c2 (its assessment by slate-owl at \
         7c0ffee and the catalogue's defaults)"
    );
    let unassessed = Needed::of(&task(Vec::new()), &nowhere(), Some(TIP)).unwrap();
    assert_eq!(
        unassessed.line(SLUG, TIP, &[]),
        "land tools/lamp: it needs review at 4be91c2 (the catalogue's defaults, no assessment)"
    );
}

/// Tests stand at the tip from the newest commit under merges of the default branch where they are
/// green, and a newer red or unfinished run, at the tip or between, is the word that counts.
#[test]
fn tests_stand_from_an_earlier_commit_unless_a_newer_run_says_otherwise() {
    const BETWEEN: &str = "e5f6a7b8dddddddddddddddddddddddddddddddd";
    let mut tests = needed(&["tests"], Some(TIP));
    let at = |commit: &str, number: u8, exit: i32| {
        let mut run = run(number, "cargo test -p x", Phase::Test, exit);
        run.commit = Some(commit.into());
        run
    };
    let read = |needed: &Needed, runs: Vec<Record>| {
        let (met, missing) = standing(needed, TIP, &evidence(&[], runs));
        met.into_iter()
            .map(|(_, detail)| (true, detail))
            .chain(missing.into_iter().map(|stamp| (false, stamp.detail)))
            .next()
            .unwrap()
    };
    let green = at(OTHER, 1, 0);
    assert!(!read(&tests, vec![green.clone()]).0, "no merge carries it");
    tests.over = vec![BETWEEN.into(), OTHER.into()];
    assert_eq!(
        read(&tests, vec![green.clone()]),
        (
            true,
            "Green at 7c0ffee: `cargo test -p x`, standing over 2 merges of the default branch"
                .into()
        )
    );
    for newer in [TIP, BETWEEN] {
        let (met, detail) = read(&tests, vec![green.clone(), at(newer, 2, 101)]);
        assert!(!met);
        assert!(
            detail.starts_with(&format!("red at {}: ", &newer[..7])),
            "{detail}"
        );
    }
    let mut going = at(BETWEEN, 2, 0);
    going.state = recorded::Step::Running;
    let (met, detail) = read(&tests, vec![green, going]);
    assert!(
        !met && detail.contains("still going at e5f6a7b"),
        "{detail}"
    );
    // With no run anywhere, what is said is the tip's.
    assert_eq!(
        read(&tests, Vec::new()),
        (false, "No build or test recorded for it at 4be91c2".into())
    );
}

#[test]
fn a_landing_by_its_needed_stamps_names_them_and_the_whole_tip_they_stood_on() {
    let stood = needed(&["tests"], Some(TIP)).stood(TIP);
    assert_eq!(stood, format!("; its needs (tests) stood at {TIP}"));
    assert_eq!(
        needed(&[], Some(TIP)).stood(TIP),
        format!("; its needs (none) stood at {TIP}")
    );
    let line = format!("landed {SLUG} on main at 0123456789ab{stood}; pushed to origin");
    assert_eq!(stood_at(&line), Some(TIP));
    for other in [
        "landed tools/lamp on main at 0123456789ab; pushed to origin",
        "approve: 4be91c2 reads right",
        "its needs (tests) stood at nothing",
    ] {
        assert_eq!(stood_at(other), None, "{other}");
    }
}

#[test]
fn a_task_needing_no_review_is_ready_in_review_blocked_or_done_and_told_to_move_otherwise() {
    for status in ["review", "blocked", "done"] {
        assert_eq!(not_ready(SLUG, status), None, "{status}");
    }
    assert_eq!(
        not_ready(SLUG, "in_progress"),
        Some((
            "tools/lamp is in_progress: it needs no review, so it lands once its executor says \
             the work is ready by moving it to review (`just tasks move tools/lamp review`)"
                .into(),
            Some("@executor")
        ))
    );
    assert_eq!(
        not_ready(SLUG, "cancelled"),
        Some(("tools/lamp is cancelled: nothing of it lands".into(), None))
    );
}

fn run(id: u8, label: &str, phase: Phase, exit: i32) -> Record {
    let started = 1000.0 * f64::from(id);
    Record {
        version: 1,
        operation_id: format!("{id:032x}"),
        parent_id: None,
        phase,
        label: label.into(),
        state: Step::Finished,
        handle: Some("amber".into()),
        task: Some(SLUG.into()),
        checkout: "/checkout".into(),
        branch: Some(SLUG.into()),
        commit: Some(TIP.into()),
        machine_id: None,
        host: "host".into(),
        pid: 10,
        child_pid: Some(11),
        queued_at: started - 5.0,
        started_at: Some(started),
        ended_at: Some(started + 60.0),
        beat_at: started,
        exit_code: Some(exit),
        signal: None,
        reason: String::new(),
        run: None,
        reading: None,
        invocation: None,
    }
}

fn evidence<'a>(thread: &'a [Message], runs: Vec<Record>) -> Evidence<'a> {
    Evidence {
        thread,
        runs,
        ours: vec![SLUG.into()],
        folder: crate::stamps::read::folder("artifacts", SLUG),
        main: std::path::PathBuf::from("/nowhere"),
        deciders: Vec::new(),
        machine: None,
        held: None,
    }
}

fn post(id: i64, sender: &str, text: &str) -> Message {
    Message {
        id,
        slug: SLUG.into(),
        sender: sender.into(),
        recipient: None,
        kind: "msg".into(),
        text: text.into(),
        ts: 100.0 * f64::from(u16::try_from(id).expect("a small id")),
    }
}

#[test]
fn each_stamp_but_review_is_read_at_the_tip_by_its_reader() {
    let all = needed(&["tests", "review", "pictures", "owner"], Some(TIP));
    let thread = [
        post(1, "amber", &format!("{TIP}: artifacts/{SLUG}/wide.png")),
        post(2, "owner", &format!("approve {TIP}")),
    ];
    let green = vec![run(1, "cargo test -p x", Phase::Test, 0)];
    let (met, missing) = standing(&all, TIP, &evidence(&thread, green));
    assert!(missing.is_empty(), "{missing:?}");
    let names: Vec<&str> = met.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        names,
        ["tests", "pictures", "owner"],
        "review is the approval's"
    );
    // Nothing at the tip: each is missing, its reader's words its detail.
    let (met, missing) = standing(&all, TIP, &evidence(&[], Vec::new()));
    assert!(met.is_empty());
    assert_eq!(
        missing,
        [
            Missing {
                name: "tests".into(),
                detail: "No build or test recorded for it at 4be91c2".into(),
                reviewer: false
            },
            Missing {
                name: "pictures".into(),
                detail: format!(
                    "No picture posted at 4be91c2; what counts is one post with {TIP} and the \
                     whole path of each picture, a file under artifacts/{SLUG}/"
                ),
                reviewer: false
            },
            Missing {
                name: "owner".into(),
                detail: "Waits on the owner's approve of 4be91c2".into(),
                reviewer: false
            },
        ]
    );
}

#[test]
fn a_stray_red_run_is_named_with_what_clears_it_and_a_green_rerun_of_it_does() {
    let tests = needed(&["tests"], Some(TIP));
    let mut runs = vec![
        run(1, "cargo test -p x --test typo", Phase::Test, 101),
        run(2, "cargo test -p x", Phase::Test, 0),
        run(3, "cargo build -p x", Phase::Build, 1),
    ];
    let (_, missing) = standing(&tests, TIP, &evidence(&[], runs.clone()));
    assert_eq!(
        missing,
        [Missing {
            name: "tests".into(),
            detail: "red at 4be91c2: `cargo test -p x --test typo` (exit 101), `cargo build -p x` \
                     (exit 1); the newest qualifying run of each command counts: run that command green \
                     at 4be91c2, or record an authorized decision naming the red run, tip, actor \
                     and reason; setting a red aside supplies no green test evidence; record the checks closest \
                     to the change, not the whole suite; already green at this tip: `cargo test -p x`"
                .into(),
            reviewer: false
        }]
    );
    // The same commands run again, green, at the tip: the newest of each counts.
    runs.push(run(4, "cargo test -p x --test typo", Phase::Test, 0));
    runs.push(run(5, "cargo build -p x", Phase::Build, 0));
    let (met, missing) = standing(&tests, TIP, &evidence(&[], runs));
    assert!(missing.is_empty(), "{missing:?}");
    assert_eq!(met[0].0, "tests");
}

/// A run somebody stopped holds no land, and a red of its command before it still does.
#[test]
fn a_stopped_run_holds_no_land_and_hides_no_red_before_it() {
    let tests = needed(&["tests"], Some(TIP));
    let other = run(1, "cargo test -p x", Phase::Test, 0);
    let halted = run(3, "cargo test -p y", Phase::Test, 143);
    let (met, missing) = standing(
        &tests,
        TIP,
        &evidence(&[], vec![other.clone(), halted.clone()]),
    );
    assert!(missing.is_empty(), "{missing:?}");
    assert_eq!(met[0].0, "tests");
    let red = run(2, "cargo test -p y", Phase::Test, 101);
    let (_, missing) = standing(&tests, TIP, &evidence(&[], vec![other, red, halted]));
    assert!(
        missing[0]
            .detail
            .starts_with("red at 4be91c2: `cargo test -p y` (exit 101); "),
        "{missing:?}"
    );
}

#[test]
fn a_refusal_names_each_missing_stamp_and_who_gives_it() {
    let missing = |names: &[&str]| -> Vec<Missing> {
        (names.iter())
            .map(|name| Missing {
                name: name.to_string(),
                detail: format!("no {name}"),
                reviewer: false,
            })
            .collect()
    };
    assert_eq!(
        refusal(SLUG, TIP, &missing(&["tests", "pictures", "owner"])),
        (
            "tools/lamp lacks at its tip 4be91c2 what it needs: tests (no tests) and pictures (no \
             pictures), which its executor gives at that tip; owner (no owner), which the owner \
             gives on the task's page, or in chat for its orchestrator to record (tasks owner-ok)"
                .into(),
            "@executor"
        )
    );
    assert_eq!(
        refusal(SLUG, TIP, &missing(&["owner"])),
        (
            "tools/lamp lacks at its tip 4be91c2 what it needs: owner (no owner), which the owner \
             gives on the task's page, or in chat for its orchestrator to record (tasks owner-ok)"
                .into(),
            "@orchestrator"
        )
    );
    assert!(owner_alone(&missing(&["owner"])));
    for names in [&["tests", "owner"][..], &["pictures"], &[]] {
        assert!(!owner_alone(&missing(names)), "{names:?}");
    }
}

/// An owner's approve of an earlier commit that carries to the tip once a fresh reviewer approves
/// it is the reviewer's to give: the refusal names a fresh reviewer, to the orchestrator, and the
/// task waits on no owner.
#[test]
fn a_carried_owners_approve_waits_on_a_fresh_reviewer_and_never_on_the_owner() {
    let carried = Missing {
        name: "owner".into(),
        detail: "carried once a fresh reviewer approves it".into(),
        reviewer: true,
    };
    let tests = Missing {
        name: "tests".into(),
        detail: "no tests".into(),
        reviewer: false,
    };
    let alone = std::slice::from_ref(&carried);
    assert_eq!(
        refusal(SLUG, TIP, alone),
        (
            "tools/lamp lacks at its tip 4be91c2 what it needs: owner (carried once a fresh \
             reviewer approves it), which a fresh reviewer gives at that tip"
                .into(),
            "@orchestrator"
        )
    );
    assert!(reviewer_alone(alone) && !owner_alone(alone));
    let both = [tests.clone(), carried.clone()];
    assert_eq!(
        refusal(SLUG, TIP, &both),
        (
            "tools/lamp lacks at its tip 4be91c2 what it needs: tests (no tests), which its \
             executor gives at that tip; owner (carried once a fresh reviewer approves it), which \
             a fresh reviewer gives at that tip"
                .into(),
            "@executor"
        )
    );
    assert!(!reviewer_alone(&both) && !owner_alone(&both));
    assert!(!reviewer_alone(&[]) && !reviewer_alone(&[tests]));
}

/// The land reads the `owner` stamp by its reader, and with no carry it is that reading whatever
/// the board says of the task's people.
#[test]
fn the_lands_owner_reading_is_the_readers_where_nothing_carries() {
    let thread = [post(2, "owner", &format!("approve {TIP}"))];
    let read = evidence(&thread, Vec::new());
    let main = std::path::Path::new("/nowhere");
    assert_eq!(
        read.owner(&thread, TIP),
        crate::stamps::read::owner_at_by(&thread, TIP, main, &[], None)
    );
    assert!(!read.owner(&thread, OTHER).met);
}

/// A reading whose owner's approve of `OTHER` carries to the tip, met by `reviewer`'s approve of it
/// as the reader gives it, or waiting on one with none.
fn carried(reviewer: Option<&str>) -> crate::stamps::read::Reading {
    crate::stamps::read::Reading {
        met: reviewer.is_some(),
        by: Some("owner".into()),
        commit: Some(TIP.into()),
        detail: "Approved by the owner at 7c0ffee, carried over 1 merge".into(),
        line: Some(2),
        carry: Some(crate::stamps::read::Carry {
            from: OTHER.into(),
            reviewer: reviewer.map(|reviewer| (reviewer.to_string(), 5)),
        }),
        ..crate::stamps::read::Reading::default()
    }
}

/// `task()` held by `roles` now, each a `(handle, role)`.
fn holding(roles: &[(&str, &str)]) -> Task {
    let mut task = task(Vec::new());
    task.roles = (roles.iter())
        .map(|(handle, role)| crate::Role {
            handle: (*handle).into(),
            role: (*role).into(),
            since: 0.0,
            expires: None,
            health: crate::Health::Live,
        })
        .collect();
    task
}

fn held(executed: &[&str], orchestrated: &[&str]) -> Held {
    let set = |handles: &[&str]| handles.iter().map(|handle| handle.to_string()).collect();
    Held {
        executed: set(executed),
        orchestrated: set(orchestrated),
    }
}

/// A reading with no carry, or a carry still waiting on a reviewer, is the reader's as it is, and
/// asks nobody who held the task's roles.
#[test]
fn a_reading_no_reviewers_approve_carries_is_the_readers_and_reads_no_roles() {
    let unasked = || -> Option<(Task, Held)> { panic!("who held the roles is not asked") };
    let plain = crate::stamps::read::Reading {
        met: true,
        detail: "Approved by the owner at 4be91c2".into(),
        ..crate::stamps::read::Reading::default()
    };
    assert_eq!(owner_carried(plain.clone(), unasked), plain);
    let waits = carried(None);
    assert_eq!(owner_carried(waits.clone(), unasked), waits);
}

/// The reviewer's approve a carry is met by counts as the land counts an approve: a fresh
/// reviewer's stands; one that executed the task or work under it, orchestrates it now or did, or
/// filed it, meets nothing, saying why, nor does one whose roles the board cannot say.
#[test]
fn a_carry_is_met_only_by_an_approve_the_lands_rule_takes() {
    let fresh = || Some((holding(&[("ochre", "orchestrator")]), held(&[], &["ochre"])));
    assert_eq!(
        owner_carried(carried(Some("lucid-heron")), fresh),
        carried(Some("lucid-heron"))
    );
    let detail =
        |why: &str| format!("Approved by the owner at 7c0ffee, carried over 1 merge; {why}");
    let cases = [
        (
            "amber",
            holding(&[]),
            held(&["amber"], &[]),
            "tools/lamp's approve is amber's, which executed it or work under it: a fresh \
             reviewer, one that did not write or execute it, approves it",
        ),
        (
            "ochre",
            holding(&[("ochre", "orchestrator")]),
            held(&[], &[]),
            "tools/lamp's approve is ochre's, which orchestrated it: a fresh reviewer approves it",
        ),
        (
            "taupe",
            holding(&[("ochre", "orchestrator")]),
            held(&[], &["taupe", "ochre"]),
            "tools/lamp's approve is taupe's, which orchestrated it: a fresh reviewer approves it",
        ),
        (
            "owner",
            holding(&[]),
            held(&[], &[]),
            "tools/lamp's approve is owner's, which filed it: a fresh reviewer approves it",
        ),
    ];
    for (reviewer, task, held, why) in cases {
        let reading = owner_carried(carried(Some(reviewer)), || Some((task, held)));
        assert_eq!(
            (reading.met, reading.detail.as_str()),
            (false, detail(why).as_str()),
            "{reviewer}"
        );
        assert_eq!(
            Reading {
                met: true,
                detail: carried(Some(reviewer)).detail,
                ..reading
            },
            carried(Some(reviewer)),
            "{reviewer}: nothing else of the reading moves"
        );
    }
    let unread = owner_carried(carried(Some("lucid-heron")), || None);
    assert_eq!(
        (unread.met, unread.detail),
        (
            false,
            detail("whose approve lucid-heron's is, the board cannot say")
        )
    );
}
