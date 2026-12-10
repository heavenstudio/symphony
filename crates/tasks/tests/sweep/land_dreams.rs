//! The recurring tasks a land files at their counts (`symphony_board::dreams`), in a
//! scratch repository whose project file sets them: the land that reaches a count files the task
//! from its template and says so among its own lines, none while one is open, the count going on
//! from its filing; what the count leaves out; a refactor review counted from its newest report
//! where the board holds none; a release candidate with its shipped brief; both due at one land;
//! and a project that sets no count, where
//! nothing is ever filed. The board's clock is moved on a second before each close, so each is
//! after the last.

use super::*;
use symphony_board::NewTask;
use symphony_board::dreams::{DREAM, Look, REFACTOR_REVIEW, RELEASE_CANDIDATE, file_due};

/// The templates on main, where init installs them: the dream's with the project's own words
/// beside it, the refactor review's alone.
fn templates(r: &Repo) {
    let folder = ".agents/skills/task-orchestrator";
    write(
        &r.root,
        &format!("{folder}/dream.md"),
        "---\ntitle: A dream: the last {N}\n---\n\nRead since {PREV}, from {FIRST} to {LAST}; \
         write docs/history/dreams/{DATE}.md.\n",
    );
    write(
        &r.root,
        &format!("{folder}/dream.project.md"),
        "---\nlink: docs/dreaming.md#The dream\n---\n\n**Ours.** Evidence.\n",
    );
    write(
        &r.root,
        &format!("{folder}/refactor-review.md"),
        "---\ntitle: A refactor review: the last {N}\n---\n\nSince {PREV}, to {LAST}.\n",
    );
    write(
        &r.root,
        &format!("{folder}/release-candidate.md"),
        include_str!("../../../symphony/shipped/skills/task-orchestrator/release-candidate.md"),
    );
    git(&r.root, &["add", "-A"]);
    git(&r.root, &["commit", "-qm", "the templates"]);
}

/// The project file setting `counts`, then the templates: a project with dreams on.
fn dreaming(r: &Repo, counts: &str) {
    manifest(r, &format!("\n[dreams]\n{counts}"));
    templates(r);
}

/// `slug` worked on a branch of its own, approved and landed by its orchestrator: what the land
/// said.
fn land_one(r: &Repo, slug: &str) -> String {
    r.board.advance(1.0);
    let wt = branch(
        r,
        slug,
        &format!("{}.txt", slug.replace('/', "-")),
        "work\n",
    );
    let tip = head(&wt, "HEAD");
    let people = approved(r, slug, &format!("covers {tip}, good"));
    r.board.advance(1.0);
    let (said, result) = landed(r, slug, &people.orch);
    result.unwrap_or_else(|why| panic!("{why}\n{said}"));
    said
}

/// `slug` filed and done by its reviewer's approve, with no land: a close.
fn closed(r: &Repo, slug: &str) {
    r.board.advance(1.0);
    approved(r, slug, "good");
}

/// `slug`, already on the board, claimed, reviewed and approved: done.
fn finished(r: &Repo, slug: &str) {
    r.board.advance(1.0);
    let store = &r.board.store;
    let (exe, rev) = (r.board.session("worker"), r.board.session("reviewer"));
    store.claim(slug, &exe).unwrap();
    store.move_to(slug, "review", &exe).unwrap();
    store.take_role(slug, &rev, "reviewer").unwrap();
    store.verdict(slug, &rev, "approve", "good").unwrap();
}

/// The board's day, as a land names the task it files.
fn day(r: &Repo) -> String {
    symphony_board::sys::local_minute(r.board.now())[..10].to_string()
}

/// The top-level tasks of `look` on the board.
fn of_kind(r: &Repo, look: &Look) -> Vec<String> {
    let tasks = r.board.store.tasks(None).unwrap();
    (tasks.into_iter())
        .filter(|task| task.parent.is_none() && look.holds(&task.slug))
        .map(|task| task.slug)
        .collect()
}

#[test]
fn the_land_reaching_the_count_files_the_dream_none_while_it_is_open_and_the_count_goes_on() {
    let r = Repo::new();
    dreaming(&r, "every = 3\n");
    let store = &r.board.store;
    // The last dream, done: the window opens at its filing.
    closed(&r, "dream/2026-01-01");
    // What the count leaves out, each closed in the window: the regenerator's, a save, the loop's
    // own, a cancelled task and a subtask.
    closed(&r, "generated/outputs-at-3b1875dd162f-c1572f6");
    closed(&r, "docs/owner-save-1");
    closed(&r, "refactor-review/2026-01-01");
    r.task("app/dropped");
    store.move_to("app/dropped", "cancelled", "owner").unwrap();
    r.task("app/parent");
    store
        .create(&NewTask {
            parent: Some("app/parent".into()),
            instruction: true,
            ..NewTask::new("app/parent/slice", "A slice", "owner")
        })
        .unwrap();
    let exe = r.board.session("worker");
    store.claim("app/parent/slice", &exe).unwrap();
    store.done("app/parent/slice", &exe, "sliced").unwrap();
    assert_eq!(store.get("app/parent/slice").unwrap().status, "done");

    for slug in ["app/one", "app/two"] {
        let said = land_one(&r, slug);
        assert!(!said.contains("dream"), "{said}");
    }
    let third = land_one(&r, "app/three");
    let slug = format!("dream/{}", day(&r));
    assert!(
        third.contains(&format!(
            "land app/three: filed {slug}: a dream is due, 3 counted tasks closed since \
             dream/2026-01-01 ([dreams] every = 3); "
        )),
        "{third}"
    );
    assert_eq!(third.matches("filed ").count(), 1, "{third}");
    let dream = store.get(&slug).unwrap();
    assert_eq!(
        (dream.status.as_str(), dream.title.as_str(), dream.priority),
        ("ready", "A dream: the last 3", 2)
    );
    assert_eq!(
        dream.body,
        format!(
            "Read since dream/2026-01-01, from app/one to app/three; write \
             docs/history/dreams/{}.md.\n\n**Ours.** Evidence.",
            day(&r)
        )
    );
    assert_eq!(dream.links, ["docs/dreaming.md#The dream"]);
    // Filed and nothing else: no thread hears of it but its own, and no refactor review, which
    // this project counts none of.
    for landed in ["app/one", "app/two", "app/three"] {
        let thread = store.thread(landed).unwrap();
        assert!(
            !thread.iter().any(|m| m.text.contains("dream")),
            "{thread:?}"
        );
    }
    assert!(
        of_kind(&r, &REFACTOR_REVIEW)
            .iter()
            .all(|s| s.ends_with("2026-01-01"))
    );

    // While it is open, a fourth land files none.
    let fourth = land_one(&r, "app/four");
    assert!(!fourth.contains("filed "), "{fourth}");
    // Closed, the count goes on from its filing: app/four was its first.
    finished(&r, &slug);
    let fifth = land_one(&r, "app/five");
    assert!(!fifth.contains("filed "), "{fifth}");
    let sixth = land_one(&r, "app/six");
    let next = format!("{slug}-2");
    assert!(
        sixth.contains(&format!(
            "land app/six: filed {next}: a dream is due, 3 counted tasks closed since {slug} \
             ([dreams] every = 3); "
        )),
        "{sixth}"
    );
    assert!((store.get(&next).unwrap().body).starts_with(&format!(
        "Read since {slug}, from app/four to app/six; write docs/history/dreams/{}-2.md.",
        day(&r)
    )));
    assert_eq!(of_kind(&r, &DREAM).len(), 3);
}

#[test]
fn a_refactor_review_with_none_on_the_board_is_counted_from_its_newest_reports_landing() {
    let r = Repo::new();
    dreaming(&r, "refactor_every = 25\n");
    // Closed before the last review's report landed: its window's, not the next one's.
    closed(&r, "app/a");
    closed(&r, "app/b");
    r.board.advance(1.0);
    let report = "docs/history/refactor-reviews/2026-12-02.md";
    write(&r.root, report, "# A refactor review\n");
    git(&r.root, &["add", "-A"]);
    let committed = symphony_board::sys::output(
        symphony_board::sys::git()
            .current_dir(&r.root)
            .env("GIT_COMMITTER_DATE", format!("{} +0000", r.board.now()))
            .args(["commit", "-qm", "the last review's report"]),
    )
    .unwrap();
    assert!(committed.status.success(), "{committed:?}");
    // Each of the next 24 counted closes, asked after it as a land would ask, files nothing.
    for n in 1..25 {
        closed(&r, &format!("app/after-{n:02}"));
        assert_eq!(
            file_due(&r.board.store, &r.root, "main"),
            [""; 0],
            "after {n}"
        );
    }
    assert!(of_kind(&r, &REFACTOR_REVIEW).is_empty());
    // The 25th, a land, files the next review.
    let said = land_one(&r, "app/z");
    let slug = format!("refactor-review/{}", day(&r));
    assert!(
        said.contains(&format!(
            "land app/z: filed {slug}: a refactor review is due, 25 counted tasks closed since \
             {report} ([dreams] refactor_every = 25); "
        )),
        "{said}"
    );
    let review = r.board.store.get(&slug).unwrap();
    assert_eq!(review.title, "A refactor review: the last 25");
    assert_eq!(review.body, format!("Since {report}, to app/z."));
    assert!(review.links.is_empty());
    assert!(of_kind(&r, &DREAM).is_empty(), "no dream is counted here");
}

#[test]
fn both_due_at_one_land_are_both_filed_and_a_second_ask_files_neither() {
    let r = Repo::new();
    dreaming(&r, "every = 2\nrefactor_every = 2\n");
    closed(&r, "app/a");
    // Neither of its kind on the board, nor a report: each counts from the board's start.
    let said = land_one(&r, "app/b");
    let (dream, review) = (
        format!("dream/{}", day(&r)),
        format!("refactor-review/{}", day(&r)),
    );
    for (slug, name, key) in [
        (&dream, "dream", "every"),
        (&review, "refactor review", "refactor_every"),
    ] {
        assert!(
            said.contains(&format!(
                "land app/b: filed {slug}: a {name} is due, 2 counted tasks closed since none: \
                 this is the first ([dreams] {key} = 2); "
            )),
            "{said}"
        );
    }
    // Asked again, as a second land waiting on the lock would ask: each is open, so none is filed.
    assert_eq!(file_due(&r.board.store, &r.root, "main"), [""; 0]);
    assert_eq!(of_kind(&r, &DREAM), [dream]);
    assert_eq!(of_kind(&r, &REFACTOR_REVIEW), [review]);
}

#[test]
fn a_release_candidate_is_filed_at_the_count_with_its_filled_brief() {
    let r = Repo::new();
    dreaming(&r, "release_every = 2\n");
    closed(&r, "dream/previous");
    closed(&r, "refactor-review/previous");
    let first = land_one(&r, "app/first");
    assert!(!first.contains("filed release-candidate/"), "{first}");
    assert!(of_kind(&r, &RELEASE_CANDIDATE).is_empty());

    let second = land_one(&r, "app/second");
    let date = day(&r);
    let slug = format!("release-candidate/{date}");
    assert!(
        second.contains(&format!(
            "land app/second: filed {slug}: a release candidate is due"
        )),
        "{second}"
    );
    let candidate = r.board.store.get(&slug).unwrap();
    assert_eq!(
        candidate.title,
        format!("Release candidate {date} after 2 counted tasks")
    );
    assert!(candidate.body.starts_with(&format!(
        "This is `{slug}`. The count opened at none: this is the first, and runs from\napp/first to app/second."
    )));
    assert_eq!(of_kind(&r, &DREAM), ["dream/previous"]);
    assert_eq!(of_kind(&r, &REFACTOR_REVIEW), ["refactor-review/previous"]);
    assert_eq!(file_due(&r.board.store, &r.root, "main"), [""; 0]);
}

#[test]
fn a_project_that_sets_no_count_files_nothing_however_many_close() {
    let r = Repo::new();
    manifest(&r, "");
    templates(&r);
    for slug in ["app/a", "app/b", "app/c"] {
        closed(&r, slug);
    }
    let said = land_one(&r, "app/d");
    assert!(
        !said.contains("dream")
            && !said.contains("refactor")
            && !said.contains("release-candidate"),
        "{said}"
    );
    assert!(of_kind(&r, &DREAM).is_empty() && of_kind(&r, &REFACTOR_REVIEW).is_empty());
    assert!(of_kind(&r, &RELEASE_CANDIDATE).is_empty());
    // A count of 0 is none as well.
    manifest(
        &r,
        "\n[dreams]\nevery = 0\nrefactor_every = 0\nrelease_every = 0\n",
    );
    assert_eq!(file_due(&r.board.store, &r.root, "main"), [""; 0]);
    // A count the board cannot read files nothing, and says why.
    manifest(&r, "\n[dreams]\nrelease_every = 2.5\n");
    assert_eq!(
        file_due(&r.board.store, &r.root, "main"),
        [
            "⚠ [dreams] was not read, so nothing was filed: symphony.toml: [dreams] release_every is a \
          whole number of tasks, 0 for none"
        ]
    );
}

#[test]
fn a_due_one_whose_template_cannot_be_read_is_said_and_filed_by_a_later_land() {
    let r = Repo::new();
    manifest(&r, "\n[dreams]\nevery = 1\n");
    let said = land_one(&r, "app/a");
    assert!(
        said.contains(
            "land app/a: ⚠ a dream is due, 1 counted tasks closed since none: this is the first \
             ([dreams] every = 1), but its template .agents/skills/task-orchestrator/dream.md \
             cannot be read ("
        ),
        "{said}"
    );
    assert!(
        said.contains("`symphony init` installs it; nothing was filed"),
        "{said}"
    );
    assert!(of_kind(&r, &DREAM).is_empty());
    templates(&r);
    let later = land_one(&r, "app/b");
    assert!(
        later.contains(&format!(
            "land app/b: filed dream/{}: a dream is due, 2 counted tasks",
            day(&r)
        )),
        "{later}"
    );
}
