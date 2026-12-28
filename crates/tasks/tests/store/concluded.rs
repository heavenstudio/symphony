//! A top-level task that concluded with a result and no diff, closed as concluded by the post on its
//! thread that holds the result (`close_concluded`): by its executor or orchestrator in any open
//! status, only naming a post of its own thread, never on a subtask, and never as an approve a
//! landing or a move back to review would go by. It counts as done where the board counts work.

use crate::common::{Fixture, Seed, refused, task};
use symphony_board::rows::TaskRow;
use symphony_board::{approved, concluded_line, orchestration};

/// The task that concluded.
const SLUG: &str = "tools/trial";
/// Another task, whose thread holds a post too.
const OTHER: &str = "tools/other";

/// `SLUG` in `status`, which `ochre-owl` orchestrates and `amber-heron` executes; `brisk-finch`
/// reviews it, `calm-vole` holds nothing and `dun-hare` filed it.
fn board(status: &str) -> Fixture {
    let filed = TaskRow {
        id: 2,
        created_by: "dun-hare".into(),
        ..task(SLUG, status)
    };
    Fixture::new(
        Seed::default()
            .session("ochre-owl")
            .session("amber-heron")
            .session("brisk-finch")
            .session("calm-vole")
            .session("dun-hare")
            .task(OTHER, "in_progress")
            .task_row(filed)
            .role(SLUG, "ochre-owl", "orchestrator")
            .role(SLUG, "amber-heron", "executor")
            .role(SLUG, "brisk-finch", "reviewer"),
    )
}

/// `board(status)` with the executor's result posted on `SLUG`'s thread: the board and the post's
/// number.
fn posted(status: &str) -> (Fixture, i64) {
    let f = board(status);
    let post = (f.store)
        .say(SLUG, "amber-heron", "measured: not adopted", None)
        .unwrap();
    (f, post.id)
}

#[test]
fn its_executor_closes_it_as_concluded_and_the_thread_names_the_post() {
    let (f, post) = posted("in_progress");
    f.advance(5.0);
    let task = f
        .store
        .close_concluded(SLUG, "amber-heron", post, " cargo-gc not adopted \n")
        .unwrap();
    assert_eq!(task.status, "done");
    let thread = f.store.thread(SLUG).unwrap();
    let last = thread.last().unwrap();
    assert_eq!(
        (
            last.sender.as_str(),
            last.kind.as_str(),
            last.text.clone(),
            last.recipient.as_deref()
        ),
        (
            "amber-heron",
            "verdict",
            format!(
                "concluded by #{post}, which holds its result; closed by amber-heron: cargo-gc \
                 not adopted"
            ),
            None
        )
    );
    assert_eq!(
        last.text,
        concluded_line(post, "amber-heron", "cargo-gc not adopted")
    );
    // It is no approve: none stands on the task once it is closed.
    assert!(approved(&thread).is_none());
}

#[test]
fn its_orchestrator_closes_it_in_any_open_status_naming_anyones_post() {
    for status in [
        "backlog",
        "concept",
        "design",
        "ready",
        "in_progress",
        "review",
        "blocked",
    ] {
        let f = board(status);
        // The owner's post holds a result as well as a session's.
        let post = f.store.say(SLUG, "owner", "the numbers", None).unwrap();
        let task = f
            .store
            .close_concluded(SLUG, "ochre-owl", post.id, "measured")
            .unwrap();
        assert_eq!(task.status, "done", "{status}");
        assert_eq!(
            f.said(SLUG).last().unwrap(),
            &concluded_line(post.id, "ochre-owl", "measured"),
            "{status}"
        );
    }
}

#[test]
fn no_other_session_closes_it_its_filer_and_reviewer_included() {
    let (f, post) = posted("in_progress");
    let before = f.rows();
    let board = f.store.board_command();
    for who in ["calm-vole", "dun-hare", "brisk-finch"] {
        assert_eq!(
            refused(f.store.close_concluded(SLUG, who, post, "x")),
            format!(
                "{who} is not {SLUG}'s executor or orchestrator, which alone close it as \
                 concluded; its orchestrator takes the role first: {board} role {SLUG} \
                 orchestrator"
            )
        );
    }
    assert_eq!(
        refused(f.store.close_concluded(SLUG, "no-such", post, "x")),
        f.no_session("no-such")
    );
    assert_eq!(f.rows(), before, "nothing is written");
}

#[test]
fn only_a_post_on_its_own_thread_holds_its_result() {
    let (f, post) = posted("in_progress");
    let board = f.store.board_command();
    let elsewhere = (f.store)
        .say(OTHER, "amber-heron", "a result of another task", None)
        .unwrap();
    // A system line on its thread, its move to review, and a verdict, the changes that sent it
    // back to work.
    f.store.move_to(SLUG, "review", "amber-heron").unwrap();
    f.store
        .verdict(SLUG, "brisk-finch", "changes", "again")
        .unwrap();
    let thread = f.store.thread(SLUG).unwrap();
    let system = thread.iter().find(|m| m.kind == "system").unwrap();
    let verdict = thread.iter().rfind(|m| m.kind == "verdict").unwrap();
    let before = f.rows();
    for missing in [elsewhere.id, post + 1000, 0, -1] {
        assert_eq!(
            refused(f.store.close_concluded(SLUG, "amber-heron", missing, "x")),
            format!(
                "#{missing} is no line of {SLUG}'s thread: a task is closed as concluded by the \
                 post on its own thread that holds its result ({board} say {SLUG} TEXT posts it)"
            )
        );
    }
    for (line, kind, by) in [
        (verdict.id, "verdict", "brisk-finch"),
        (system.id, "system", system.sender.as_str()),
    ] {
        assert_eq!(
            refused(f.store.close_concluded(SLUG, "amber-heron", line, "x")),
            format!(
                "#{line} on {SLUG}'s thread is a {kind} line by {by}, not a post: a task is \
                 closed as concluded by the post that holds its result"
            )
        );
    }
    assert_eq!(f.rows(), before, "nothing is written");
    assert_eq!(f.store.get(SLUG).unwrap().status, "in_progress");
}

#[test]
fn a_subtask_closes_into_its_parent_not_as_concluded() {
    let row = TaskRow {
        id: 3,
        parent: Some(SLUG.into()),
        ..task("tools/trial/m", "in_progress")
    };
    let f = Fixture::new(
        Seed::default()
            .session("amber-heron")
            .task(SLUG, "in_progress")
            .task_row(row)
            .role("tools/trial/m", "amber-heron", "executor"),
    );
    let post = (f.store)
        .say("tools/trial/m", "amber-heron", "measured", None)
        .unwrap();
    assert_eq!(
        refused(
            f.store
                .close_concluded("tools/trial/m", "amber-heron", post.id, "x")
        ),
        format!(
            "tools/trial/m is a subtask: its executor closes it into its parent with {} done \
             tools/trial/m NOTE, not as concluded",
            f.store.board_command()
        )
    );
    assert_eq!(f.store.get("tools/trial/m").unwrap().status, "in_progress");
}

#[test]
fn a_finished_or_missing_task_is_not_closed_nor_one_without_a_note() {
    for status in ["done", "cancelled"] {
        let (f, post) = posted(status);
        assert_eq!(
            refused(f.store.close_concluded(SLUG, "amber-heron", post, "x")),
            format!(
                "{SLUG} is {status}: only an open task, or one approved and not landed, is closed \
                 as concluded"
            )
        );
    }
    let (f, post) = posted("in_progress");
    assert_eq!(
        refused(f.store.close_concluded(SLUG, "amber-heron", post, " \n")),
        "closing a task needs a note saying what came of it"
    );
    assert_eq!(
        refused(f.store.close_concluded("no/task", "amber-heron", post, "x")),
        "no task 'no/task'"
    );
    assert_eq!(f.store.get(SLUG).unwrap().status, "in_progress");
}

/// An approved task no landing has closed is closed where it stands: its mark is lifted, one line is
/// written, and its reviewer hears nothing. It is not closed twice.
#[test]
fn an_approved_task_is_closed_as_concluded_with_no_line_to_its_reviewer() {
    let (f, post) = posted("review");
    f.store
        .verdict(SLUG, "brisk-finch", "approve", "the release is out")
        .unwrap();
    assert!(orchestration::unlanded(&f.store.get(SLUG).unwrap()).is_some());
    let (said, heard) = (
        f.said(SLUG).len(),
        f.store.inbox("brisk-finch").unwrap().len(),
    );
    let close = || f.store.close_concluded(SLUG, "ochre-owl", post, "released");
    let task = close().unwrap();
    assert_eq!(
        (task.status.as_str(), orchestration::unlanded(&task)),
        ("done", None)
    );
    assert_eq!(f.said(SLUG).len(), said + 1);
    assert_eq!(f.store.inbox("brisk-finch").unwrap().len(), heard);
    assert!(approved(&f.store.thread(SLUG).unwrap()).is_none());
    assert!(refused(close()).starts_with("tools/trial is done: only an open task"));
}

/// An approve given before, on a task sent back to review since, does not stand once the task is
/// closed as concluded; with none before, a landing finds none either, and it never goes back to
/// review.
#[test]
fn no_approve_stands_on_a_concluded_task() {
    let (f, post) = posted("review");
    f.store
        .verdict(SLUG, "brisk-finch", "approve", "abc1234: good")
        .unwrap();
    f.store.move_to(SLUG, "review", "brisk-finch").unwrap();
    assert!(approved(&f.store.thread(SLUG).unwrap()).is_some());
    f.store
        .close_concluded(SLUG, "amber-heron", post, "no diff after all")
        .unwrap();
    let (task, thread) = (f.store.get(SLUG).unwrap(), f.store.thread(SLUG).unwrap());
    assert!(approved(&thread).is_none());
    assert_eq!(
        symphony_board::land::approval(&task, &thread).map(|a| a.by),
        Err(format!(
            "{SLUG} was closed after its approval: concluded by #{post}, which holds its result; \
             closed by amber-heron: no diff after all"
        ))
    );
    for who in ["amber-heron", "brisk-finch", "ochre-owl"] {
        assert_eq!(
            refused(f.store.move_to(SLUG, "review", who)),
            format!(
                "{SLUG} is done: only an approved task no landing has closed goes back to review, \
                 for a fresh approve of its new tip"
            )
        );
    }
    let (f, post) = posted("in_progress");
    f.store
        .close_concluded(SLUG, "amber-heron", post, "x")
        .unwrap();
    let (task, thread) = (f.store.get(SLUG).unwrap(), f.store.thread(SLUG).unwrap());
    assert_eq!(
        symphony_board::land::approval(&task, &thread).map(|a| a.by),
        Err(format!(
            "{SLUG} is done with no approving verdict from a reviewer"
        ))
    );
}
