//! What each open card waits on ([`waits_on`]), as the queue's tree is read.

use super::*;
use crate::register::parse_decisions;

/// The cards of `text`, one a line, each in the document `doc`.
fn cards(doc: &'static str, text: &str) -> Vec<(&'static str, Decision)> {
    let lines: Vec<String> = text
        .lines()
        .map(|line| format!("- [ ] **{line}"))
        .collect();
    (parse_decisions(&lines).into_iter())
        .map(|card| (doc, card))
        .collect()
}

/// What each card of `open` waits on, by slug.
fn edges(open: &[(&str, Decision)]) -> Vec<(String, Vec<String>)> {
    let read: Vec<(&str, &Decision)> = open.iter().map(|(doc, card)| (*doc, card)).collect();
    (waits_on(&read).into_iter().enumerate())
        .map(|(at, parents)| {
            (
                open[at].1.slug.clone(),
                (parents.into_iter())
                    .map(|parent| open[parent].1.slug.clone())
                    .collect(),
            )
        })
        .collect()
}

fn says(pairs: &[(&str, &[&str])]) -> Vec<(String, Vec<String>)> {
    (pairs.iter())
        .map(|(slug, parents)| {
            (
                slug.to_string(),
                parents.iter().map(|p| p.to_string()).collect(),
            )
        })
        .collect()
}

#[test]
fn a_card_waits_on_what_its_after_or_depends_line_names_and_what_names_it_in_blocks() {
    let open = cards(
        "docs/A.md",
        "first** — Read first.\n\
         trigger** — When. *After:* first.\n\
         kinds** — What. Not needed if **first** is A. *After:* first, trigger.\n\
         old** — An older line. *Depends:* first.\n\
         gate** — Before both. *Blocks:* first, old.\n\
         held** — Behind one gate. *Gates:* kinds",
    );
    assert_eq!(
        edges(&open),
        says(&[
            ("first", &["gate"]),
            ("trigger", &["first"]),
            ("kinds", &["first", "trigger", "held"]),
            ("old", &["first", "gate"]),
            ("gate", &[]),
            ("held", &[]),
        ])
    );
    assert!(waits_on(&[]).is_empty());
}

#[test]
fn a_slug_naming_no_open_card_itself_or_a_bold_name_is_no_edge() {
    let open = cards(
        "docs/A.md",
        "lone** — *After:* answered-long-ago.\n\
         selfish** — *After:* selfish.\n\
         bold** — *After:* **lone**.\n\
         twice** — *After:* lone, lone. *Depends:* lone.\n\
         spoilt** — *After:* lone and more.",
    );
    assert_eq!(
        edges(&open),
        says(&[
            ("lone", &[]),
            ("selfish", &[]),
            ("bold", &[]),
            ("twice", &["lone"]),
            ("spoilt", &[]),
        ])
    );
}

#[test]
fn a_cycles_cards_wait_on_none_of_it_and_keep_an_edge_out_of_it() {
    let open = cards(
        "docs/A.md",
        "root** — Answer first.\n\
         a** — *After:* b, root.\n\
         b** — *After:* a.\n\
         x** — *After:* y.\n\
         y** — *After:* z.\n\
         z** — *After:* x.\n\
         tail** — *After:* z.",
    );
    assert_eq!(
        edges(&open),
        says(&[
            ("root", &[]),
            ("a", &["root"]),
            ("b", &[]),
            ("x", &[]),
            ("y", &[]),
            ("z", &[]),
            ("tail", &["z"]),
        ])
    );
}

#[test]
fn a_slug_names_the_card_of_its_own_branch_before_one_elsewhere() {
    let mut open = cards("docs/A.md", "shared** — Main's.\nmain-child** — *After:* shared.");
    open.extend(cards(
        "@design~policy/docs/A.md",
        "shared** — The branch's.\nbranch-child** — *After:* shared, main-child.",
    ));
    open.extend(cards(
        "@other~task/docs/B.md",
        "far-child** — *After:* shared.",
    ));
    let read: Vec<(&str, &Decision)> = open.iter().map(|(doc, card)| (*doc, card)).collect();
    // main's child takes main's card, the branch's its own, and a third branch's, with none of
    // its own, the first.
    assert_eq!(
        waits_on(&read),
        [vec![], vec![0], vec![], vec![1, 2], vec![0]]
    );
    assert_eq!(scope_of("@design~policy/docs/A.md"), "design~policy");
    assert_eq!(scope_of("docs/A.md"), "");
    assert_eq!(scope_of("@lonely"), "");
}
