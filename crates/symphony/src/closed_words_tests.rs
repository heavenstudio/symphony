//! A closed card's words: what they are, which line closes a card, and which words a closing line
//! was given on, over histories built by hand ([`Walk`]) and over a repository's.

use super::*;
use crate::test_tree::Tree;

const PAGE: &str = "docs/DECISIONS.md";
const OTHER: &str = "docs/OTHER.md";
const POSTED: &str = "  [2026-11-01 09:00] agent — Posted.\n";
const APPROVED: &str = "  [2026-11-02 10:00] owner · approved\n";
const DISMISSED: &str = "  [2026-11-02 10:00] owner · dismissed — not needed\n";

/// The card `own` with mark `mark`, words `text` and `lines` under it.
fn card(mark: char, text: &str, lines: &str) -> String {
    format!("- [{mark}] **own** — {text}\n{lines}")
}

/// The one card `text` holds.
fn one(text: &str) -> Decision {
    let cards = parse_decisions(&splitlines(text));
    assert_eq!(cards.len(), 1, "{text}");
    cards.into_iter().next().unwrap()
}

/// A commit of a history built by hand: its name, its parents (none for one outside the range)
/// and each of its pages with its text.
type Commit<'a> = (&'a str, &'a [&'a str], &'a [(&'a str, &'a str)]);

/// A history in the order given, each commit with its parents and its pages' texts.
fn walk(commits: &[Commit]) -> Walk {
    let mut walk = Walk::default();
    let mut parsed = HashMap::new();
    for (commit, parents, pages) in commits {
        let at = walk.cards.entry(commit.to_string()).or_default();
        for (page, text) in *pages {
            add(at, page, text, &mut parsed);
        }
        if !parents.is_empty() {
            walk.order.push((
                commit.to_string(),
                parents.iter().map(|p| p.to_string()).collect(),
            ));
        }
    }
    walk
}

/// The names of the cards `walk` refuses, with the commit whose copy holds their closed words.
fn refused(walk: &Walk) -> Vec<(String, String)> {
    walk.changed()
        .into_iter()
        .map(|changed| (changed.slug, changed.words_at.0))
        .collect()
}

fn none() -> Vec<(String, String)> {
    Vec::new()
}

fn own_at(commit: &str) -> Vec<(String, String)> {
    vec![("own".into(), commit.into())]
}

#[test]
fn a_cards_words_are_its_line_and_the_body_above_its_first_dated_line() {
    let card = one(
        "- [x] **own** —   Two options.  \n    A: wide.\n\n  B: narrow.\n  <!-- review:unseen-owner a b -->\n\
         \x20 [2026-11-01 09:00] agent — Posted.\n  An owner's undated note after it.\n",
    );
    assert_eq!(words(&card), ["Two options.", "A: wide.", "B: narrow."]);
    let answered = one("- [x] **own** — Words.\n  ↳ an agent's undated answer\n  Not words.\n");
    assert_eq!(words(&answered), ["Words."]);
    assert_eq!(words(&one("- [ ] **own** — Words.\n")), ["Words."]);
}

#[test]
fn the_owners_latest_verdict_closes_a_card_when_it_approves_or_dismisses() {
    let closed_by = |lines: &str| closing(&one(&card('x', "W.", lines))).map(|line| line.text);
    assert_eq!(closed_by(APPROVED), Some(String::new()));
    assert_eq!(closed_by(DISMISSED), Some("not needed".into()));
    // A person a board names closes it as the owner does.
    assert_eq!(
        closed_by("  [2026-11-02 10:00] ana · approved — A\n"),
        Some("A".into())
    );
    // A message with no verdict, an agent's answer or its resolved line leave it closed.
    let after = format!(
        "{APPROVED}  [2026-11-02 11:00] owner — and mind the cost\n  [2026-11-02 12:00] agent — Done.\n  [2026-11-02 13:00] agent · resolved\n"
    );
    assert_eq!(closed_by(&after), Some(String::new()));
    // A later question, rejection or reset to pending reopens it.
    for reopened in ["question — which?", "rejected — no", "pending"] {
        let lines = format!("{APPROVED}  [2026-11-03 10:00] owner · {reopened}\n");
        assert_eq!(closed_by(&lines), None, "{reopened}");
    }
    // A rejection, a question or no verdict of the owner's at all close nothing; nor does an
    // agent's auto-approval.
    assert_eq!(
        closed_by("  [2026-11-02 10:00] owner · rejected — no\n"),
        None
    );
    assert_eq!(closed_by(POSTED), None);
    assert_eq!(
        closed_by("  [2026-11-02 10:00] agent · auto-approved — A: as before\n"),
        None
    );
}

#[test]
fn a_closing_verdict_met_by_an_uncommitted_rewrite_is_refused_naming_the_posted_copy() {
    let posted = card(' ', "Proposal.", POSTED);
    let rewritten = card('x', "Rewritten.", &format!("{POSTED}{APPROVED}"));
    let history = walk(&[
        ("base", &[], &[(PAGE, "# D\n")]),
        ("c1", &["base"], &[(PAGE, &posted)]),
        (FILES, &["c1"], &[(PAGE, &rewritten)]),
    ]);
    assert_eq!(refused(&history), own_at("c1"));
    let found = &history.changed()[0];
    assert_eq!(
        found.line(),
        "docs/DECISIONS.md:1: card own says other words than the owner closed \
         ([2026-11-02 10:00] owner · approved); put back the words of c1:docs/DECISIONS.md and say \
         the change as an agent line on it, or in a new card"
    );
    // The same commit committed, and the checkout's files as it left them: still refused.
    let committed = walk(&[
        ("base", &[], &[(PAGE, "# D\n")]),
        ("c1", &["base"], &[(PAGE, &posted)]),
        ("c2", &["c1"], &[(PAGE, &rewritten)]),
        (FILES, &["c2"], &[(PAGE, &rewritten)]),
    ]);
    assert_eq!(refused(&committed), own_at("c1"));
}

#[test]
fn a_dismissed_card_keeps_its_words_as_an_approved_one_does() {
    let history = walk(&[
        ("base", &[], &[(PAGE, &card(' ', "Proposal.", POSTED))]),
        (
            FILES,
            &["base"],
            &[(
                PAGE,
                &card('~', "Other words.", &format!("{POSTED}{DISMISSED}")),
            )],
        ),
    ]);
    assert_eq!(refused(&history), own_at("base"));
}

#[test]
fn the_owners_save_a_reply_a_tidy_and_a_move_change_no_words() {
    let posted = card(' ', "Proposal.", POSTED);
    let saved = card('x', "Proposal.", &format!("{POSTED}{APPROVED}"));
    let tidied = card(
        'r',
        "Proposal.",
        &format!(
            "{POSTED}{APPROVED}  [2026-11-02 11:00] agent — Applied.\n  [2026-11-02 12:00] agent · resolved\n"
        ),
    );
    for tip in [saved.clone(), tidied.clone()] {
        let history = walk(&[
            ("base", &[], &[(PAGE, "# D\n")]),
            ("c1", &["base"], &[(PAGE, &posted)]),
            (FILES, &["c1"], &[(PAGE, &tip)]),
        ]);
        assert_eq!(refused(&history), none(), "{tip}");
    }
    // Moved to another page with its words, then tidied there.
    let moved = walk(&[
        ("base", &[], &[(PAGE, &posted), (OTHER, "# O\n")]),
        ("c1", &["base"], &[(PAGE, &saved), (OTHER, "# O\n")]),
        (
            FILES,
            &["c1"],
            &[(PAGE, "# D\n"), (OTHER, &format!("# O\n\n{tidied}"))],
        ),
    ]);
    assert_eq!(refused(&moved), none());
    // Indentation and blank lines around the words are no change of them.
    let reflowed = walk(&[
        (
            "base",
            &[],
            &[(PAGE, &card(' ', "Proposal.", &format!("  Body.\n{POSTED}")))],
        ),
        (
            FILES,
            &["base"],
            &[(
                PAGE,
                &card(
                    'x',
                    "Proposal. ",
                    &format!("\n      Body.\n{POSTED}{APPROVED}"),
                ),
            )],
        ),
    ]);
    assert_eq!(refused(&reflowed), none());
}

#[test]
fn a_rewrite_after_the_close_is_refused_and_putting_the_words_back_passes() {
    let posted = card(' ', "Proposal.", POSTED);
    let closed = card('x', "Proposal.", &format!("{POSTED}{APPROVED}"));
    let later = card(
        'x',
        "Proposal, now cheaper.",
        &format!("{POSTED}{APPROVED}"),
    );
    let history = |tip: &str| {
        walk(&[
            ("base", &[], &[(PAGE, "# D\n")]),
            ("c1", &["base"], &[(PAGE, &posted)]),
            ("c2", &["c1"], &[(PAGE, &closed)]),
            ("c3", &["c2"], &[(PAGE, &later)]),
            (FILES, &["c3"], &[(PAGE, tip)]),
        ])
    };
    assert_eq!(refused(&history(&later)), own_at("c1"));
    // A body line added is a change of its words too.
    let body = card(
        'x',
        "Proposal.",
        &format!("  And cheaper.\n{POSTED}{APPROVED}"),
    );
    assert_eq!(refused(&history(&body)), own_at("c1"));
    // The closed words put back, the change said as an agent line: passed.
    let answered =
        format!("{closed}  [2026-11-03 09:00] agent — It is cheaper now: half the cost.\n");
    assert_eq!(refused(&history(&answered)), none());
}

#[test]
fn a_rewrite_committed_before_the_owner_read_it_is_the_one_they_closed() {
    let history = walk(&[
        ("base", &[], &[(PAGE, "# D\n")]),
        ("c1", &["base"], &[(PAGE, &card(' ', "Proposal.", POSTED))]),
        ("c2", &["c1"], &[(PAGE, &card(' ', "Revised.", POSTED))]),
        (
            FILES,
            &["c2"],
            &[(PAGE, &card('x', "Revised.", &format!("{POSTED}{APPROVED}")))],
        ),
    ]);
    assert_eq!(refused(&history), none());
}

#[test]
fn a_draft_the_owner_closed_keeps_the_words_it_was_committed_with() {
    let closed = card('x', "Draft.", &format!("{POSTED}{APPROVED}"));
    let history = walk(&[
        ("base", &[], &[(PAGE, "# D\n")]),
        ("c1", &["base"], &[(PAGE, &closed)]),
        (FILES, &["c1"], &[(PAGE, &closed)]),
    ]);
    assert_eq!(refused(&history), none());
    let rewritten = card('x', "Draft, rewritten.", &format!("{POSTED}{APPROVED}"));
    let later = walk(&[
        ("base", &[], &[(PAGE, "# D\n")]),
        ("c1", &["base"], &[(PAGE, &closed)]),
        (FILES, &["c1"], &[(PAGE, &rewritten)]),
    ]);
    assert_eq!(refused(&later), own_at("c1"));
}

#[test]
fn a_card_the_owner_reopened_may_change_its_words() {
    let reopened = format!("{POSTED}{APPROVED}  [2026-11-03 10:00] owner · pending\n");
    let history = walk(&[
        (
            "base",
            &[],
            &[(
                PAGE,
                &card('x', "Proposal.", &format!("{POSTED}{APPROVED}")),
            )],
        ),
        (
            FILES,
            &["base"],
            &[(PAGE, &card(' ', "Revised.", &reopened))],
        ),
    ]);
    assert_eq!(refused(&history), none());
    // Approved again on the revised words: those are the ones it keeps.
    let again = format!("{reopened}  [2026-11-04 10:00] owner · approved\n");
    let closed_again = walk(&[
        (
            "base",
            &[],
            &[(
                PAGE,
                &card('x', "Proposal.", &format!("{POSTED}{APPROVED}")),
            )],
        ),
        (
            "c1",
            &["base"],
            &[(PAGE, &card(' ', "Revised.", &reopened))],
        ),
        (FILES, &["c1"], &[(PAGE, &card('x', "Revised.", &again))]),
    ]);
    assert_eq!(refused(&closed_again), none());
}

#[test]
fn a_merge_that_lays_mains_closing_line_on_the_branchs_words_is_refused() {
    let main_closed = card('x', "Proposal.", &format!("{POSTED}{APPROVED}"));
    let revised = card(' ', "Revised.", POSTED);
    let history = |merged: &str| {
        walk(&[
            ("base", &[], &[(PAGE, &card(' ', "Proposal.", POSTED))]),
            ("m1", &[], &[(PAGE, &main_closed)]),
            ("c1", &["base"], &[(PAGE, &revised)]),
            ("c2", &["c1", "m1"], &[(PAGE, merged)]),
            (FILES, &["c2"], &[(PAGE, merged)]),
        ])
    };
    let branchs_words = card('x', "Revised.", &format!("{POSTED}{APPROVED}"));
    assert_eq!(refused(&history(&branchs_words)), own_at("m1"));
    // Main's words kept, as the owner closed them: passed.
    assert_eq!(refused(&history(&main_closed)), none());
}

#[test]
fn a_merge_bringing_mains_words_the_owner_closed_again_passes() {
    let first = format!("{POSTED}{APPROVED}");
    let reset = format!("{first}  [2026-11-03 10:00] owner · pending\n");
    let again = format!("{reset}  [2026-11-04 10:00] owner · approved\n");
    let history = walk(&[
        ("base", &[], &[(PAGE, &card('x', "Proposal.", &first))]),
        ("m1", &[], &[(PAGE, &card('x', "Revised on main.", &again))]),
        (
            "c1",
            &["base"],
            &[(
                PAGE,
                &format!("{}\n# More\n", card('x', "Proposal.", &first)),
            )],
        ),
        (
            "c2",
            &["c1", "m1"],
            &[(PAGE, &card('x', "Revised on main.", &again))],
        ),
        (
            FILES,
            &["c2"],
            &[(PAGE, &card('x', "Revised on main.", &again))],
        ),
    ]);
    assert_eq!(refused(&history), none());
}

#[test]
fn main_rewording_a_card_it_closed_is_mains_and_a_branch_rewrite_after_the_merge_is_refused() {
    let closed = format!("{POSTED}{APPROVED}");
    let page = |own: &str, other: &str| {
        format!(
            "{}
## Later

- [ ] **other** — {other}
",
            card('x', own, &closed)
        )
    };
    let history = |tip: &str| {
        walk(&[
            ("base", &[], &[(PAGE, &page("Proposal.", "Another."))]),
            // Main rewords it after the fork with no new verdict line.
            ("m1", &[], &[(PAGE, &page("Reworded on main.", "Another."))]),
            // The branch changes another card on the page, then merges main.
            (
                "c1",
                &["base"],
                &[(PAGE, &page("Proposal.", "Another, revised."))],
            ),
            (
                "c2",
                &["c1", "m1"],
                &[(PAGE, &page("Reworded on main.", "Another, revised."))],
            ),
            (FILES, &["c2"], &[(PAGE, tip)]),
        ])
    };
    assert_eq!(
        refused(&history(&page("Reworded on main.", "Another, revised."))),
        none()
    );
    // A rewrite of the branch's own after the merge is held to main's newest words.
    assert_eq!(
        refused(&history(&page(
            "Rewritten on the branch.",
            "Another, revised."
        ))),
        own_at("m1")
    );
    // Before the merge the fork's words are main's, and the branch keeps them.
    let unmerged = walk(&[
        ("base", &[], &[(PAGE, &page("Proposal.", "Another."))]),
        (
            "c1",
            &["base"],
            &[(PAGE, &page("Proposal.", "Another, revised."))],
        ),
        (
            FILES,
            &["c1"],
            &[(PAGE, &page("Proposal.", "Another, revised."))],
        ),
    ]);
    assert_eq!(refused(&unmerged), none());
}

#[test]
fn an_empty_history_refuses_nothing() {
    assert_eq!(refused(&Walk::default()), none());
}

/// A repository on `main` at `tree`, each command's output.
fn git_in(tree: &Tree, args: &[&str]) -> String {
    let done = symphony_board::sys::output(
        symphony_board::sys::Command::new("git")
            .args([
                "-c",
                "commit.gpgsign=false",
                "-c",
                "user.name=T",
                "-c",
                "user.email=t@example.com",
            ])
            .args(args)
            .current_dir(&tree.root)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null"),
    )
    .unwrap();
    assert!(done.status.success(), "{args:?}: {done:?}");
    String::from_utf8(done.stdout).unwrap()
}

fn committed(tree: &Tree, subject: &str) {
    git_in(tree, &["add", "-A"]);
    git_in(tree, &["commit", "-qm", subject]);
}

#[test]
fn a_checkout_with_no_fork_from_the_default_branch_is_not_judged() {
    let tree = Tree::new();
    tree.write(PAGE, &card('x', "Rewritten.", APPROVED));
    assert_eq!(changed(&tree.root), Ok(Vec::new()));
    // A repository with nothing committed has no fork either.
    git_in(&tree, &["init", "-q", "-b", "main"]);
    assert_eq!(changed(&tree.root), Ok(Vec::new()));
}

#[test]
fn a_branchs_commits_and_files_are_judged_and_mains_history_is_not() {
    let tree = Tree::new();
    git_in(&tree, &["init", "-q", "-b", "main"]);
    // Main changed a closed card's words before this rule: its history is not the branch's.
    tree.write(
        PAGE,
        &card('x', "Proposal.", &format!("{POSTED}{APPROVED}")),
    );
    committed(&tree, "base");
    tree.write(
        PAGE,
        &card('x', "Changed on main.", &format!("{POSTED}{APPROVED}")),
    );
    committed(&tree, "main's own change");
    assert_eq!(changed(&tree.root), Ok(Vec::new()));
    // On main, an uncommitted rewrite of it is judged on HEAD's words.
    tree.write(
        PAGE,
        &card('x', "Uncommitted.", &format!("{POSTED}{APPROVED}")),
    );
    let found = changed(&tree.root).unwrap();
    assert_eq!(
        (found.len(), found[0].slug.as_str(), found[0].file.as_str()),
        (1, "own", PAGE)
    );
    git_in(&tree, &["checkout", "-q", "--", PAGE]);

    // A branch posts a card; the owner approves it while its agent rewrites it uncommitted.
    git_in(&tree, &["checkout", "-q", "-b", "tools/edit"]);
    let mine = |mark: char, text: &str, lines: &str| {
        format!(
            "{}\n- [{mark}] **mine** — {text}\n{lines}",
            card('x', "Changed on main.", &format!("{POSTED}{APPROVED}"))
        )
    };
    tree.write(PAGE, &mine(' ', "Posted words.", POSTED));
    committed(&tree, "post");
    let posted = git_in(&tree, &["rev-parse", "HEAD"]).trim().to_string();
    tree.write(
        PAGE,
        &mine('x', "Rewritten.", &format!("{POSTED}{APPROVED}")),
    );
    let refused_mine = |tree: &Tree| {
        changed(&tree.root)
            .unwrap()
            .into_iter()
            .map(|c| (c.slug, c.line, c.words_at))
            .collect::<Vec<_>>()
    };
    // Line 5: `own`'s three lines and a blank one above it.
    let expected = vec![("mine".to_string(), 5, (posted.clone(), PAGE.to_string()))];
    assert_eq!(refused_mine(&tree), expected);
    committed(&tree, "the agent's rewrite under the owner's approve");
    assert_eq!(refused_mine(&tree), expected);
    // Its words put back and the change said as an agent line: passed, committed or not.
    let answered =
        format!("{POSTED}{APPROVED}  [2026-11-03 09:00] agent — Rewritten: say so here.\n");
    tree.write(PAGE, &mine('x', "Posted words.", &answered));
    assert_eq!(refused_mine(&tree), vec![]);
    committed(&tree, "the closed words back");
    assert_eq!(refused_mine(&tree), vec![]);
}

#[test]
fn a_closed_card_main_rewords_after_the_fork_is_mains_once_the_branch_merges_main() {
    let tree = Tree::new();
    git_in(&tree, &["init", "-q", "-b", "main"]);
    let closed = format!("{POSTED}{APPROVED}");
    let page = |own: &str, other: &str| {
        format!(
            "{}\n## Later\n\nSome prose between.\n\n- [ ] **other** — {other}\n",
            card('x', own, &closed)
        )
    };
    tree.write(PAGE, &page("Proposal.", "Another."));
    committed(&tree, "base");
    // The branch changes another card on the page.
    git_in(&tree, &["checkout", "-q", "-b", "tools/edit"]);
    tree.write(PAGE, &page("Proposal.", "Another, revised."));
    committed(&tree, "the branch's own change");
    // Main rewords the closed card with no new verdict line, and the branch merges main.
    git_in(&tree, &["checkout", "-q", "main"]);
    tree.write(PAGE, &page("Reworded on main.", "Another."));
    committed(&tree, "main's own change");
    let main = git_in(&tree, &["rev-parse", "HEAD"]).trim().to_string();
    git_in(&tree, &["checkout", "-q", "tools/edit"]);
    git_in(&tree, &["merge", "-q", "--no-edit", "main"]);
    assert_eq!(
        tree.read(PAGE),
        page("Reworded on main.", "Another, revised.")
    );
    assert_eq!(changed(&tree.root), Ok(Vec::new()));
    // The branch rewording it after the merge is refused, naming main's words to put back.
    tree.write(PAGE, &page("Rewritten on the branch.", "Another, revised."));
    let found = changed(&tree.root).unwrap();
    assert_eq!(
        found
            .into_iter()
            .map(|c| (c.slug, c.words_at))
            .collect::<Vec<_>>(),
        vec![("own".to_string(), (main, PAGE.to_string()))]
    );
}
