//! The owner's verdict on a branch's card is taken at once, whatever its agent has uncommitted in
//! the worktree that holds the document: an approve, a dismissal, a rejection or a question, on a
//! card whose own lines the agent is changing, on a card beside that edit in the same file, and on
//! a draft. Each shows at once, stays through the agent's next save and commit, and reaches main
//! with the branch. A closing verdict keeps the words the owner read: the lint refuses the agent's
//! rewrite under it until the agent puts them back ([`symphony::closed_words`]).

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::json;
use symphony::register::State;

use super::posted::{card, register, shown, write};
use super::saving::branch_page;
use super::{DOC, branch, command, commit, isolated, post, repository};

/// The agent's branch and its page's scope.
const BRANCH: &str = "tools/edit";
const SCOPE: &str = "tools~edit";

/// The branch's page of the document, as the scan keys it.
fn branch_doc() -> String {
    format!("@{SCOPE}/{DOC}")
}

/// The states the scan holds for `slugs` on the page `page`: what the queue, the counts and the
/// card's mark read.
fn scanned(root: &Path, page: &str, slugs: &[&str]) -> Vec<State> {
    let seen = shown(root, &BTreeSet::new());
    let cards = seen.snapshot.pages.get(page).cloned().unwrap_or_default();
    slugs
        .iter()
        .map(|slug| {
            cards
                .iter()
                .find(|card| card.slug == *slug)
                .unwrap_or_else(|| panic!("{page} holds no {slug}: {cards:?}"))
                .state
        })
        .collect()
}

/// The states main's file at `root` holds for `slugs`, once the branch landed: what main's page draws.
fn on_main(root: &Path, slugs: &[&str]) -> Vec<State> {
    let text = std::fs::read_to_string(root.join(DOC)).unwrap();
    let cards = symphony::register::parse_decisions(&text.lines().collect::<Vec<_>>());
    slugs
        .iter()
        .map(|slug| {
            cards
                .iter()
                .find(|card| card.slug == *slug)
                .unwrap_or_else(|| panic!("main holds no {slug}:\n{text}"))
                .state
        })
        .collect()
}

/// The states the branch's page at `wt` draws for `slugs`.
fn drawn(root: &Path, wt: &Path, slugs: &[&str]) -> Vec<String> {
    let page = branch_page(root, wt, SCOPE);
    slugs
        .iter()
        .map(|slug| {
            page.cards
                .iter()
                .find(|card| card.slug == *slug)
                .unwrap_or_else(|| panic!("the page draws no {slug}"))
                .state
                .clone()
        })
        .collect()
}

/// The branch landed: one merge commit of it on main.
fn land(root: &Path, day: u8) {
    command(
        root,
        &[
            "-c",
            "commit.gpgsign=false",
            "merge",
            "-q",
            "--no-ff",
            "-m",
            "Merge branch 'tools/edit'",
            BRANCH,
        ],
        day,
    );
}

/// The owner's line `state` writes, with `note` after it.
fn owner_line(state: State, note: &str) -> String {
    let line = format!("owner · {}", state.as_str());
    if note.is_empty() {
        line
    } else {
        format!("{line} — {note}")
    }
}

/// Whether the owner's `state` leaves its card waiting on an agent rather than closed.
fn waits_on_agent(state: State) -> bool {
    matches!(state, State::Rejected | State::Question)
}

/// The cards of the checkout at `wt` the lint refuses for saying other words than the owner closed.
fn closed_changed(wt: &Path) -> Vec<String> {
    symphony::closed_words::changed(wt)
        .unwrap()
        .into_iter()
        .map(|changed| changed.slug)
        .collect()
}

/// The owner's `state`, with `note`, on two posted cards of a branch whose agent has an edit of the
/// document uncommitted: `own`, whose own lines that edit changes (its text rewritten and a line of
/// the agent's added), and `beside`, which it leaves alone in the same file. Each is taken at once
/// and shows at once, the agent's edit kept; the agent's next save and commit keep both, and the
/// land brings them to main. A closing verdict was given on the posted words, so the lint refuses
/// the rewrite under it, and the agent's next save puts those words back and says its rewrite in
/// its line; under a rejection or a question the card is open and its rewrite passes.
pub(super) fn a_verdict_under_an_uncommitted_edit(state: State, note: &str) {
    let tree = repository();
    tree.write(DOC, &register(&card("main-card", ' ', "")));
    commit(&tree.root, "base", 1);
    let wt = branch(&tree, BRANCH, "edit");
    let posted = card("main-card", ' ', "") + &card("own", ' ', "") + &card("beside", ' ', "");
    write(&wt, &posted);
    commit(&wt, "post two cards", 2);
    // The agent is changing `own`, uncommitted.
    let agent_line = "  [2026-11-11 10:00] agent — Still changing it.\n";
    write(
        &wt,
        &(card("main-card", ' ', "")
            + &card("own", ' ', agent_line).replace("Proposal own.", "Rewritten own.")
            + &card("beside", ' ', "")),
    );
    let slugs = ["own", "beside"];

    let saves = symphony::save::Saves::start(&tree.root);
    for slug in slugs {
        let saved = post(
            &saves,
            SCOPE,
            "/api/decision",
            json!({"path":DOC, "slug":slug, "state":state.as_str(), "note":note}),
        );
        assert_eq!(saved["ok"], true, "{slug}: {saved}");
    }
    saves.close();

    // In the worktree's file at once, the agent's edit kept.
    let file = std::fs::read_to_string(wt.join(DOC)).unwrap();
    let mark = state.mark();
    assert!(
        file.contains(&format!("- [{mark}] **own** — Rewritten own.\n")),
        "{file}"
    );
    assert!(file.contains(agent_line), "{file}");
    assert!(
        file.contains(&format!("- [{mark}] **beside** — Proposal beside.\n")),
        "{file}"
    );
    assert_eq!(file.matches(&owner_line(state, note)).count(), 2, "{file}");
    // Shown at once: on the branch's page, and by the scan the queue reads.
    assert_eq!(drawn(&tree.root, &wt, &slugs), [state.as_str(); 2]);
    assert_eq!(scanned(&tree.root, &branch_doc(), &slugs), [state; 2]);
    let seen = shown(&tree.root, &BTreeSet::new());
    let names = slugs.map(String::from);
    assert!(
        names.iter().all(|slug| !seen.waiting.contains(slug)),
        "{:?}",
        seen.waiting
    );
    let waiting = names.iter().filter(|slug| seen.agent.contains(*slug));
    let waits = waits_on_agent(state);
    assert_eq!(
        waiting.count(),
        if waits { names.len() } else { 0 },
        "{:?}",
        seen.agent
    );
    // The lint refuses the rewrite a closing verdict met: the owner closed the posted words.
    assert_eq!(
        closed_changed(&wt),
        if waits {
            vec![]
        } else {
            vec!["own".to_string()]
        }
    );

    // The agent's next save reads the file as it is and changes its own words: under a closing
    // verdict it puts back the words the owner closed and says its rewrite in its line. Its commit
    // keeps the owner's.
    let (words, answer) = if waits {
        ("Rewritten own.", "Changed it.")
    } else {
        (
            "Proposal own.",
            "Rewritten own. is said here, the words you closed kept.",
        )
    };
    let now = std::fs::read_to_string(wt.join(DOC)).unwrap();
    std::fs::write(
        wt.join(DOC),
        now.replace("Still changing it.", answer)
            .replace("**own** — Rewritten own.", &format!("**own** — {words}")),
    )
    .unwrap();
    commit(&wt, "the agent's rewrite", 3);
    assert_eq!(closed_changed(&wt), Vec::<String>::new());
    let head = command(&wt, &["show", &format!("HEAD:{DOC}")], 3);
    assert!(head.contains(&format!("agent — {answer}")), "{head}");
    assert_eq!(head.matches(&owner_line(state, note)).count(), 2, "{head}");
    assert_eq!(scanned(&tree.root, &branch_doc(), &slugs), [state; 2]);

    // Landed, main holds them.
    land(&tree.root, 4);
    let main = std::fs::read_to_string(tree.path(DOC)).unwrap();
    assert!(
        main.contains(&format!("- [{mark}] **own** — {words}\n")),
        "{main}"
    );
    assert_eq!(main.matches(&owner_line(state, note)).count(), 2, "{main}");
    assert_eq!(on_main(&tree.root, &slugs), [state; 2]);
}

/// The owner's approval and dismissal of drafts, cards the agent has not committed at all: taken
/// at once, shown on the branch's page, and in no queue; committed, they post the cards closed,
/// and the land brings them to main.
pub(super) fn a_verdict_on_a_draft_is_taken_at_once() {
    isolated("a_verdict_on_a_draft_is_taken_at_once", |_| {
        let tree = repository();
        tree.write(DOC, &register(&card("main-card", ' ', "")));
        commit(&tree.root, "base", 1);
        let wt = branch(&tree, BRANCH, "edit");
        let slugs = ["approved-draft", "dismissed-draft"];
        let states = [State::Approved, State::Dismissed];
        write(
            &wt,
            &(card("main-card", ' ', "") + &card(slugs[0], ' ', "") + &card(slugs[1], ' ', "")),
        );

        let saves = symphony::save::Saves::start(&tree.root);
        for (slug, state) in slugs.iter().zip(states) {
            post(
                &saves,
                SCOPE,
                "/api/decision",
                json!({"path":DOC, "slug":slug, "state":state.as_str(), "note":""}),
            );
        }
        saves.close();

        let file = std::fs::read_to_string(wt.join(DOC)).unwrap();
        for (slug, state) in slugs.iter().zip(states) {
            assert!(
                file.contains(&format!("- [{}] **{slug}**", state.mark())),
                "{file}"
            );
        }
        assert_eq!(drawn(&tree.root, &wt, &slugs), states.map(State::as_str));
        let seen = shown(&tree.root, &BTreeSet::new());
        for slug in slugs {
            let slug = slug.to_string();
            assert!(
                !seen.waiting.contains(&slug) && !seen.agent.contains(&slug),
                "{:?} {:?}",
                seen.waiting,
                seen.agent
            );
        }

        // Committed, the cards are posted closed.
        commit(&wt, "post the drafts", 2);
        assert_eq!(scanned(&tree.root, &branch_doc(), &slugs), states);
        land(&tree.root, 3);
        assert_eq!(on_main(&tree.root, &slugs), states);
    });
}
