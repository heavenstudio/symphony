//! `tasks owner-ok` in a project's checkout: the task's orchestrator records the owner's approve
//! said in chat, of the tip `--tip` names resolved whole in the main checkout, which must be the
//! task's branch's tip there; refused for another commit, with no branch, with no words, to its
//! executor and outside a repository.

use crate::recorder::git_says;
use crate::slots::in_project;
use crate::{Case, git};
use std::fs;

const WORDS: &str = "approved, but those two things need fixing";

#[test]
fn the_orchestrator_records_the_owners_approve_of_the_branchs_tip_and_nothing_else() {
    let (c, root) = in_project("owner-ok", "[project]\nname = \"p\"\n");
    let (orch, exe) = (c.register("orchestrator"), c.register("worker"));
    c.ok(&orch, &["create", "app/page", "A page"]);
    c.ok(&exe, &["claim", "app/page"]);
    let ran = |who: &str, args: &[&str]| {
        let mut all = vec!["owner-ok", "app/page"];
        all.extend_from_slice(args);
        c.run_as(who, &all, "")
    };
    let main = git_says(&root, &["rev-parse", "main"]);
    let no_branch = ran(&orch, &["--tip", &main, "--words", WORDS]);
    assert_eq!(
        (no_branch.code, no_branch.err),
        (
            1,
            format!(
                "✖ no branch app/page in {}: the owner approves a task's branch's tip\n",
                root.display()
            )
        )
    );
    git(&root, &["checkout", "-q", "-b", "app/page"]);
    fs::write(root.join("page.txt"), "a page\n").unwrap();
    git(&root, &["add", "page.txt"]);
    git(&root, &["commit", "-q", "-m", "the page"]);
    let tip = git_says(&root, &["rev-parse", "HEAD"]);
    git(&root, &["checkout", "-q", "main"]);
    // A commit that is not the branch's tip, and a name that is no commit, are refused.
    let stale = ran(&orch, &["--tip", &main[..9], "--words", WORDS]);
    assert_eq!(
        (stale.code, stale.err),
        (
            1,
            format!(
                "✖ --tip {} is {}, not the tip of app/page, {}: the owner's approve is of the tip \
                 they saw, and a branch that moved since holds a commit they did not\n",
                &main[..9],
                &main[..7],
                &tip[..7]
            )
        )
    );
    let nowhere = ran(&orch, &["--tip", "no-such-tip", "--words", WORDS]);
    assert_eq!(
        (nowhere.code, nowhere.err),
        (
            1,
            format!(
                "✖ --tip no-such-tip names no commit in {}\n",
                root.display()
            )
        )
    );
    let silent = ran(&orch, &["--tip", &tip, "--words", " "]);
    assert_eq!(
        (silent.code, silent.err.as_str()),
        (
            1,
            "✖ the owner's approve recorded from chat quotes the owner's words as said (--words \
             WORDS)\n"
        )
    );
    // Its executor records none.
    let own = ran(&exe, &["--tip", &tip, "--words", WORDS]);
    assert_eq!(
        (own.code, own.err),
        (
            1,
            format!(
                "✖ {exe} executed app/page: the owner's approve said in chat is recorded by its \
                 orchestrator, never by its executor or its reviewer\n"
            )
        )
    );
    // Its orchestrator records it, by a short name of the tip resolved whole.
    let recorded = ran(&orch, &["--tip", &tip[..8], "--words", WORDS]);
    assert_eq!(
        (recorded.code, recorded.out),
        (
            0,
            format!(
                "app/page: the owner's approve of {} recorded, the owner's words quoted and you \
                 named on its thread\n",
                &tip[..7]
            )
        )
    );
    let line = format!("owner approved {tip} in chat: \"{WORDS}\"; recorded by {orch}");
    assert!(c.ok("", &["show", "app/page"]).contains(&line));
    // Outside a repository there is no tip to read.
    let mut outside = Case::new();
    outside.env.vars = c.env.vars.clone();
    let ran = outside.run_as(
        &orch,
        &["owner-ok", "app/page", "--tip", &tip, "--words", WORDS],
        "",
    );
    assert_eq!(
        (ran.code, ran.err.as_str()),
        (
            1,
            "✖ tasks owner-ok runs in a checkout of the task's repository: the tip it records is \
             read from the main checkout\n"
        )
    );
}

#[test]
fn owner_ok_needs_its_tip_and_the_owners_words() {
    let c = Case::new();
    for (args, missing) in [
        (&["owner-ok", "a/b", "--words", "w"][..], "--tip"),
        (&["owner-ok", "a/b", "--tip", "1a2b"], "--words"),
    ] {
        let ran = c.run_as("x", args, "");
        assert_eq!(ran.code, 2, "{args:?}: {}", ran.err);
        assert!(
            ran.err.ends_with(&format!(
                "just tasks owner-ok: error: the following arguments are required: {missing}\n"
            )),
            "{}",
            ran.err
        );
    }
    let help = c.run_as("", &["owner-ok", "--help"], "");
    assert!(
        help.out
            .starts_with("usage: just tasks owner-ok [-h] [--as ACTOR] --tip TIP --words WORDS slug\n\nAs the task's orchestrator, record the owner's approve"),
        "{}",
        help.out
    );
}
