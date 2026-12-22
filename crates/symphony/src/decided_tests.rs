//! What the owner's lines under a card say of a block on it, how a line that decides nothing is
//! told, and when a held task's thread is read again.

use super::*;

const MAIN: &str = "docs/DECISIONS.md";
const BRANCH: &str = "@app~x/docs/DECISIONS.md";

/// The cards of a register whose card `layout` carries `lines` under it.
fn cards(lines: &str) -> Vec<Decision> {
    let text = format!(
        "# Decisions\n\n<!-- register:start -->\n\
         - [ ] **layout** — Wider or narrower?\n{lines}\
         - [ ] **lamp** — Lamp A or B?\n  [2026-11-20 03:00] owner · approved — A\n\
         <!-- register:end -->\n"
    );
    let lines: Vec<&str> = text.lines().collect();
    crate::register::parse_decisions(&lines)
}

fn at(stamp: &str) -> f64 {
    crate::verdicts::epoch(stamp).unwrap()
}

fn line(stamp: &str, verdict: Option<&str>, text: &str) -> OwnerLine {
    OwnerLine {
        by: "owner".into(),
        page: MAIN.into(),
        stamp: stamp.into(),
        at: at(stamp),
        verdict: verdict.map(str::to_string),
        text: text.into(),
    }
}

#[test]
fn said_keeps_the_owners_dated_lines_of_every_copy_once_oldest_first() {
    let main = cards(
        "  [2026-11-20 04:10] agent — Posted for the board task `app/x`.\n\
         \x20 [2026-11-20 04:20] owner · approved — wider\n",
    );
    // The branch's copy carries main's line and one of its own, older.
    let branch = cards(
        "  [2026-11-20 04:20] owner · approved — wider\n\
         \x20 [2026-11-20 04:15] owner — which screens?\n",
    );
    let read = said(
        main.iter()
            .map(|card| (MAIN, card))
            .chain(branch.iter().map(|card| (BRANCH, card))),
    );
    let layout = &read["layout"];
    assert_eq!(
        layout
            .iter()
            .map(|l| (
                l.page.as_str(),
                l.stamp.as_str(),
                l.verdict.as_deref(),
                l.text.as_str()
            ))
            .collect::<Vec<_>>(),
        [
            (BRANCH, "2026-11-20 04:15", None, "which screens?"),
            (MAIN, "2026-11-20 04:20", Some("approved"), "wider"),
        ]
    );
    assert_eq!(layout[1].at, at("2026-11-20 04:20"));
    assert_eq!(
        read["lamp"].len(),
        1,
        "one line, though both copies carry it"
    );
    // An agent's line is none of the owner's, and a card nobody answered says nothing.
    let quiet = said(
        cards("  [2026-11-20 04:10] agent — Posted.\n")
            .iter()
            .map(|c| (MAIN, c)),
    );
    assert!(!quiet.contains_key("layout"));
}

#[test]
fn an_owners_line_with_no_time_it_reads_as_is_left_out() {
    let undated = cards(
        "  [2026-13-40 04:10] owner · approved — a month that is none\n  \
         [2026-11-20 04:20] owner · rejected — no\n",
    );
    let read = said(undated.iter().map(|card| (MAIN, card)));
    let stamps: Vec<&str> = read["layout"].iter().map(|l| l.stamp.as_str()).collect();
    assert_eq!(stamps, ["2026-11-20 04:20"]);
}

#[test]
fn a_verdict_since_the_block_decides_the_card_in_its_word() {
    let block = at("2026-11-20 04:00") + 30.0;
    for (verdict, word) in [
        ("approved", "approve"),
        ("rejected", "reject"),
        ("dismissed", "dismiss"),
    ] {
        let lines = [line("2026-11-20 04:20", Some(verdict), "")];
        assert_eq!(
            super::word(&lines, block),
            Word::Decided(word, "owner"),
            "{verdict}"
        );
    }
    // In the block's own minute too: the owner's stamp says the minute alone.
    let lines = [line("2026-11-20 04:00", Some("approved"), "")];
    assert_eq!(
        super::word(&lines, block),
        Word::Decided("approve", "owner")
    );
}

#[test]
fn a_verdict_from_before_the_block_decides_nothing() {
    let lines = [
        line("2026-11-20 03:00", Some("rejected"), "too wide"),
        line("2026-11-20 03:30", None, "try again"),
    ];
    assert_eq!(word(&lines, at("2026-11-20 04:00")), Word::Said(Vec::new()));
}

#[test]
fn his_newest_verdict_is_the_cards_and_a_line_without_one_leaves_it() {
    let block = at("2026-11-20 04:00");
    // Approved, then a word more: still approved.
    let lines = [
        line("2026-11-20 04:10", Some("approved"), "wider"),
        line("2026-11-20 04:12", None, "and taller"),
    ];
    assert_eq!(word(&lines, block), Word::Decided("approve", "owner"));
    // Approved, then set back to pending: undecided, and only the pending line is told.
    let lines = [
        line("2026-11-20 04:10", Some("approved"), "wider"),
        line("2026-11-20 04:12", Some("pending"), "on second thought"),
    ];
    assert_eq!(word(&lines, block), Word::Said(vec![&lines[1]]));
    // A question, then a rejection: decided.
    let lines = [
        line("2026-11-20 04:10", Some("question"), "why?"),
        line("2026-11-20 04:12", Some("rejected"), "no"),
    ];
    assert_eq!(word(&lines, block), Word::Decided("reject", "owner"));
}

#[test]
fn lines_that_decide_nothing_are_each_told_and_an_empty_one_is_not() {
    let block = at("2026-11-20 04:00");
    let lines = [
        line("2026-11-20 04:10", None, "which screens?"),
        line("2026-11-20 04:11", Some("question"), ""),
        line("2026-11-20 04:12", None, ""),
    ];
    assert_eq!(word(&lines, block), Word::Said(vec![&lines[0], &lines[1]]));
    assert_eq!(word(&[], block), Word::Said(Vec::new()));
}

#[test]
fn a_line_is_told_with_its_card_stamp_and_page_under_a_key_of_what_it_says() {
    let said = line("2026-11-20 04:10", None, "which screens?");
    let (text, key) = told("layout", &said, None);
    assert_eq!(
        text,
        "the owner on card layout [2026-11-20 04:10] (docs/DECISIONS.md#layout), deciding \
         nothing, so it stays blocked on decision:layout: which screens?"
    );
    assert!(key.starts_with("decided:layout:2026-11-20 04:10:"), "{key}");
    assert_eq!(
        told("layout", &said, None).1,
        key,
        "the same line, the same key"
    );
    let other = line("2026-11-20 04:10", None, "which pages?");
    assert_ne!(told("layout", &other, None).1, key);
    let asked = line("2026-11-20 04:10", Some("question"), "which screens?");
    assert_ne!(
        told("layout", &asked, None).1,
        key,
        "a verdict word changes what it says"
    );
    assert!(
        told("layout", &asked, None)
            .0
            .ends_with("decision:layout: question — which screens?")
    );
    assert!(
        told(
            "layout",
            &line("2026-11-20 04:10", Some("pending"), ""),
            None
        )
        .0
        .ends_with(": pending")
    );
    // A long line is cut: the card has the rest.
    let long = line("2026-11-20 04:10", None, &"é".repeat(400));
    let (text, _) = told("layout", &long, None);
    assert!(
        text.ends_with(&format!(": {}…", "é".repeat(WORDS))),
        "{text}"
    );
    assert!(!text.contains(&"é".repeat(WORDS + 1)));
}

#[test]
fn the_whys_name_the_card_and_verdict_or_the_commit_approved() {
    assert_eq!(
        decided_why("layout", "reject", "owner", None),
        "the owner decided layout (reject)"
    );
    let tip = "1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b";
    assert_eq!(
        approved_why("owner", &[], tip, None),
        "the owner approved 1a2b3c4"
    );
    assert_eq!(
        approved_why("owner", &[], "abc", None),
        "the owner approved abc"
    );
    assert_eq!(
        approved_why("owner", &["layout".into()], tip, None),
        "the owner approved card layout, at 1a2b3c4"
    );
    assert_eq!(
        approved_why("ana", &["layout".into(), "colour".into()], tip, None),
        "ana approved cards layout, colour, at 1a2b3c4"
    );
}

/// [`line`] of `by`'s, a person a board named.
fn theirs(by: &str, stamp: &str, verdict: Option<&str>, text: &str) -> OwnerLine {
    OwnerLine {
        by: by.into(),
        ..line(stamp, verdict, text)
    }
}

#[test]
fn a_persons_lines_are_kept_by_name_and_decide_and_are_told_as_theirs() {
    let main = cards(
        "  [2026-11-20 04:10] ana · approved — wider\n  [2026-11-20 04:10] owner · approved — wider\n",
    );
    let said = said(main.iter().map(|card| (MAIN, card)));
    let by: Vec<&str> = said["layout"].iter().map(|line| line.by.as_str()).collect();
    assert_eq!(
        by,
        ["ana", "owner"],
        "two people's same words in one minute are two lines"
    );
    let block = at("2026-11-20 04:00");
    let lines = [theirs("ana", "2026-11-20 04:10", Some("approved"), "")];
    assert_eq!(word(&lines, block), Word::Decided("approve", "ana"));
    assert_eq!(
        decided_why("layout", "approve", "ana", None),
        "ana decided layout (approve)"
    );
    // Told as hers, under a key of her own, while the owner's key reads as it always has.
    let hers = theirs("ana", "2026-11-20 04:10", None, "which screens?");
    let mine = line("2026-11-20 04:10", None, "which screens?");
    let (text, key) = told("layout", &hers, None);
    assert!(
        text.starts_with("ana on card layout [2026-11-20 04:10]"),
        "{text}"
    );
    assert_ne!(key, told("layout", &mine, None).1);
    assert!(
        told("layout", &mine, None)
            .0
            .starts_with("the owner on card layout")
    );
}

fn post(id: i64, sender: &str, kind: &str, text: &str) -> Message {
    Message {
        id,
        slug: "app/x".into(),
        sender: sender.into(),
        recipient: None,
        kind: kind.into(),
        text: text.into(),
        ts: id as f64,
    }
}

/// The owner's approve on the thread, with no checkout to read cards in: it counts where it names
/// the tip, the why naming that commit. The cards' own are the server's tests
/// (`apps/symphony-server/src/live/decided_tests.rs`).
#[test]
fn the_owners_approve_counts_where_it_names_the_tip() {
    let tip = "1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b";
    let other = "9f8e7d6c5b4a39281706f5e4d3c2b1a098765432";
    let nowhere = Path::new("/nowhere");
    let approves = |thread: &[Message]| approves(thread, tip, nowhere, &[], None, unasked);
    assert_eq!(
        approves(&[post(1, "owner", "msg", &format!("approve {tip}"))]).as_deref(),
        Some("the owner approved 1a2b3c4")
    );
    // A decider's approve counts while they decide, and is said as theirs.
    let hers = [post(1, "ana", "msg", &format!("approve {tip}"))];
    let deciders = ["ana".to_string()];
    assert_eq!(
        super::approves(&hers, tip, nowhere, &deciders, None, unasked).as_deref(),
        Some("ana approved 1a2b3c4")
    );
    assert_eq!(approves(&hers), None, "no decide, no approve");
    // The owner's approve said in chat, recorded by the task's orchestrator, ends the hold as the
    // owner's, the line naming who recorded it; recorded for another commit it ends nothing.
    let said = |of: &str| symphony_board::stamps::read::recorded_line(of, "ship it", "orch");
    assert_eq!(
        approves(&[post(1, "orch", "system", &said(tip))]).as_deref(),
        Some("the owner approved 1a2b3c4, recorded from chat by orch")
    );
    for thread in [
        vec![post(1, "orch", "system", &said(other))],
        vec![post(1, "orch", "msg", &said(tip))],
        vec![post(1, "owner", "msg", &format!("approve {other}"))],
        vec![post(1, "orch", "msg", &format!("approve {tip}"))],
        vec![post(1, "owner", "system", &format!("approve {tip}"))],
        vec![post(1, "owner", "msg", "looks good")],
        Vec::new(),
    ] {
        assert_eq!(approves(&thread), None, "{thread:?}");
    }
}

/// The owner's approve carried to the tip over merges of the default branch ends the hold naming
/// the commit approved and the tip it carries to, recorded from chat or not; carried while no
/// reviewer approved the tip yet, it ends nothing.
#[test]
fn an_approve_carried_to_the_tip_ends_the_hold_naming_both_commits() {
    use symphony_board::stamps::read::Carry;
    let tip = "1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b";
    let earlier = "9f8e7d6c5b4a39281706f5e4d3c2b1a098765432";
    let carried = Reading {
        met: true,
        by: Some("owner".into()),
        commit: Some(tip.into()),
        carry: Some(Carry {
            from: earlier.into(),
            reviewer: Some(("teal-merlin".into(), 5)),
        }),
        ..Reading::default()
    };
    assert_eq!(
        stands(&carried, tip, None).as_deref(),
        Some("the owner approved 9f8e7d6, carried to 1a2b3c4")
    );
    let recorded = Reading {
        recorded: Some("orch".into()),
        ..carried.clone()
    };
    assert_eq!(
        stands(&recorded, tip, None).as_deref(),
        Some("the owner approved 9f8e7d6, recorded from chat by orch, carried to 1a2b3c4")
    );
    let waits = Reading {
        met: false,
        ..carried
    };
    assert_eq!(stands(&waits, tip, None), None);
}

/// Asked who held a task's roles where no approve carries: it is never asked.
fn unasked() -> Option<(Task, Held)> {
    panic!("who held the task's roles is asked only for a carried approve")
}

/// The task `app/x`, filed by `quiet-plover`, held by `roles` now, each a `(handle, role)`.
fn holding(roles: &[(&str, &str)]) -> Task {
    Task {
        branch: None,
        id: 1,
        slug: "app/x".into(),
        title: "x".into(),
        body: String::new(),
        status: "blocked".into(),
        priority: 1,
        parent: None,
        created_by: "quiet-plover".into(),
        created: 1.0,
        updated: 1.0,
        links: Vec::new(),
        depends: Vec::new(),
        roles: (roles.iter())
            .map(|(handle, role)| symphony_board::Role {
                handle: (*handle).into(),
                role: (*role).into(),
                since: 1.0,
                expires: None,
                health: symphony_board::Health::Live,
            })
            .collect(),
        instruction: false,
        fields: BTreeMap::new(),
    }
}

/// The owner's approve carried to the tip over a merge of the default branch, read in the
/// repository: over a clean one it ends the hold by itself; over one changed by hand, once a
/// reviewer's approve of the tip stands that the land takes (`land::needs::owner_carried`): one by
/// the session that orchestrates the task since, which the land refuses, ends nothing, nor does
/// one whose roles the board cannot say.
#[test]
fn a_carried_approve_ends_the_hold_only_by_a_reviewers_approve_the_land_takes() {
    use crate::gates::tests::git;
    let tree = crate::test_tree::Tree::new();
    let root = tree.root.as_path();
    let commit = |file: &str| {
        tree.write(file, file);
        git(root, &["add", file]);
        git(root, &["commit", "-q", "-m", file]);
        git(root, &["rev-parse", "HEAD"])
    };
    git(root, &["init", "-q", "-b", "main"]);
    commit("a.txt");
    git(root, &["checkout", "-q", "-b", "app/x"]);
    let approved = commit("b.txt");
    git(root, &["checkout", "-q", "main"]);
    commit("c.txt");
    git(root, &["checkout", "-q", "app/x"]);
    git(
        root,
        &["merge", "-q", "--no-ff", "-m", "Merge main", "main"],
    );
    let clean = git(root, &["rev-parse", "HEAD"]);
    let owners = [post(1, "owner", "msg", &format!("approve {approved}"))];
    assert_eq!(
        approves(&owners, &clean, root, &[], None, unasked),
        Some(format!(
            "the owner approved {}, carried to {}",
            &approved[..7],
            &clean[..7]
        ))
    );
    tree.write("hand.txt", "by hand");
    git(root, &["add", "hand.txt"]);
    git(root, &["commit", "-q", "--amend", "--no-edit"]);
    let tip = git(root, &["rev-parse", "HEAD"]);
    assert_eq!(approves(&owners, &tip, root, &[], None, unasked), None);
    let thread = [
        post(1, "owner", "msg", &format!("approve {approved}")),
        post(
            2,
            "lucid-heron",
            "verdict",
            &format!("approve: {tip}: holds"),
        ),
    ];
    let ends =
        |held: &dyn Fn() -> Option<(Task, Held)>| approves(&thread, &tip, root, &[], None, held);
    assert_eq!(
        ends(&|| Some((holding(&[("ochre", "orchestrator")]), Held::default()))),
        Some(format!(
            "the owner approved {}, carried to {}",
            &approved[..7],
            &tip[..7]
        ))
    );
    let orchestrates = holding(&[("lucid-heron", "orchestrator")]);
    assert_eq!(
        ends(&|| Some((orchestrates.clone(), Held::default()))),
        None
    );
    assert_eq!(ends(&|| None), None);
}

/// The person at the machine, once named, ends a block by an approve under their name as under
/// `owner`, and every line telling of their word names them by how they are shown; the key a line
/// is told once under is the one it had.
#[test]
fn the_machines_persons_word_is_told_and_counted_by_how_they_are_shown() {
    let stefano = MachinePerson {
        name: "stefano".into(),
        shown: "Stefano".into(),
    };
    let machine = Some(&stefano);
    let tip = "1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b";
    let nowhere = Path::new("/nowhere");
    let deciders = symphony_board::people::with_machine(Vec::new(), machine);
    for by in ["owner", "stefano"] {
        let theirs = [post(1, by, "msg", &format!("approve {tip}"))];
        assert_eq!(
            approves(&theirs, tip, nowhere, &deciders, machine, unasked).as_deref(),
            Some("Stefano approved 1a2b3c4"),
            "{by}"
        );
        assert_eq!(
            decided_why("layout", "approve", by, machine),
            "Stefano decided layout (approve)"
        );
    }
    let mine = line("2026-11-20 04:10", None, "which screens?");
    let (text, key) = told("layout", &mine, machine);
    assert!(
        text.starts_with("Stefano on card layout [2026-11-20 04:10]"),
        "{text}"
    );
    assert_eq!(
        key,
        told("layout", &mine, None).1,
        "told once, named or not"
    );
    assert_eq!(
        approved_why("ana", &[], tip, machine),
        "ana approved 1a2b3c4",
        "anyone else by their short name"
    );
}

#[test]
fn a_held_tasks_thread_is_read_when_the_board_wrote_a_line_or_a_while_went_by() {
    let mut kept = Kept::default();
    let now = 1_800_000_000.0;
    assert!(kept.due("app/x", 7, now), "never read");
    assert!(!kept.due("app/x", 7, now + 1.0), "nothing written since");
    assert!(kept.due("app/x", 8, now + 2.0), "a line written since");
    assert!(!kept.due("app/x", 8, now + 2.0 + RESCAN_SECONDS - 1.0));
    assert!(
        kept.due("app/x", 8, now + 2.0 + RESCAN_SECONDS),
        "a while went by"
    );
    assert!(kept.due("app/x", 8, now), "the clock went back");
    assert!(kept.due("app/y", 8, now), "each task its own");
}
