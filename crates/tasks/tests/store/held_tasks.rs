//! Tasks held for people (`symphony_board::held::HeldTask`, `Store::hold_task`, `Store::pass_task`):
//! the quick task of a person who may speak and may not direct agents is a row of the held table
//! keyed apart from every held message and comment, and no task: no read of the board's tasks, no
//! search, no `next`, no inbox and no callback carries its words or its slug. A receipt holds it
//! once. Its pass files it in one write as its author's task, under the slug they asked for or one
//! made from its title then, numbered past one that is taken, with the passer's line after the
//! one that says who created it; the row is marked passed once, and the board gives the task an
//! orchestrator as it gives an owner's quick task. A board without the step holds nothing and
//! refuses a hold.

use super::callbacks::Listener;
use super::common::{Fixture, NOW, Seed, refused};
use symphony_board::Store;
use symphony_board::held::{AskedTask, HeldTask, PassedTask};
use symphony_board::people::Power;
use symphony_board::schema::{ADDED, HELD};

/// The words every case holds, which no agent's read may carry.
const TITLE: &str = "Lamps on the wide page";
const BODY: &str = "141 lamps\nFar too many to validate.";

/// The session that adds people.
const BY: &str = "amber-heron";

/// The receipt of the `+` sheet's save that held it.
const RECEIPT: &str = "0123456789abcdef0123456789abcdef";

/// A board with `tools/x`, an orchestrator on it, `ana`, who may speak and not direct agents, and
/// `stefano`, who may do both.
struct Board {
    f: Fixture,
    orchestrator: String,
}

fn board() -> Board {
    let f = Fixture::new(Seed::default().session(BY));
    let orchestrator = f.session("orchestrator");
    f.task("tools/x");
    f.store
        .take_role("tools/x", &orchestrator, "orchestrator")
        .unwrap();
    f.store.add_person("ana", &[], &[Power::Speak], BY).unwrap();
    f.store
        .add_person("stefano", &[], &[Power::Speak, Power::DirectAgents], BY)
        .unwrap();
    Board { f, orchestrator }
}

/// The task `ana` asks for, with no slug of its own.
fn asked() -> AskedTask {
    AskedTask {
        title: TITLE.into(),
        body: BODY.into(),
        priority: 1,
        links: vec!["docs/a.md#topic".into()],
        slug: None,
    }
}

impl Board {
    /// A store on the board writing for `name`, as the Symphony makes for a person it admitted.
    fn person(&self, name: &str) -> Store {
        self.f.other().for_person(name)
    }

    /// `ana`'s task `task`, held under `receipt`.
    fn held(&self, task: &AskedTask, receipt: Option<&str>) -> HeldTask {
        self.person("ana").hold_task("ana", task, receipt).unwrap()
    }

    /// Every slug, title and body the board's tasks have, and every line of their threads.
    fn agents_read(&self) -> String {
        let board = self.f.store.board().unwrap();
        let mut read = String::new();
        for task in &board.tasks {
            read.push_str(&format!("{} {} {}\n", task.slug, task.title, task.body));
            for line in self.f.store.thread(&task.slug).unwrap() {
                read.push_str(&line.text);
                read.push('\n');
            }
        }
        read
    }
}

#[test]
fn a_held_task_is_a_row_of_its_own_no_agents_read_carries() {
    let b = board();
    let listener = Listener::new(b.f.store.database().database());
    b.f.store
        .callback(
            &b.orchestrator,
            Some(&format!("uds:{}", listener.path.display())),
            false,
            false,
        )
        .unwrap();
    let before = b.f.store.board().unwrap().tasks.len();
    let held = b.held(
        &AskedTask {
            title: format!("  {TITLE}  "),
            body: format!("\n{BODY}\n"),
            ..asked()
        },
        Some(RECEIPT),
    );
    assert_eq!(
        held,
        HeldTask {
            id: held.id,
            task: asked(),
            author: "ana".into(),
            receipt: Some(RECEIPT.into()),
            at: NOW,
            passed: None,
        },
        "kept trimmed"
    );

    // No task is made: the board's tasks, their threads, a search, `next`, an inbox and a
    // callback carry nothing of it, its slug included.
    let board = b.f.store.board().unwrap();
    assert_eq!(board.tasks.len(), before);
    let read = b.agents_read();
    for words in ["lamps", "inbox/"] {
        assert!(!read.to_lowercase().contains(words), "{read}");
    }
    assert!(b.f.store.search("lamps").unwrap().is_empty());
    let worker = b.f.session("worker");
    assert!(
        (b.f.store.next_for(&worker).unwrap()).is_none_or(|task| !task.title.contains("Lamps"))
    );
    let inbox = b.f.store.inbox(&b.orchestrator).unwrap();
    assert!(
        inbox.iter().all(|line| !line.text.contains("amps")),
        "{inbox:?}"
    );
    b.f.store.dispatch_callbacks().unwrap();
    let heard = listener.drain(&b.f, &worker, &b.orchestrator);
    assert!(heard.iter().all(|line| !line.contains("amps")), "{heard:?}");

    // Nor do a task's held messages, nor the comments held on documents.
    assert_eq!(b.f.store.held_on("tools/x").unwrap(), []);
    assert_eq!(b.f.store.held_count("tools/x").unwrap(), 0);
    assert_eq!(b.f.store.held_on_documents().unwrap(), []);
    assert_eq!(b.f.store.held_comment(held.id).unwrap(), None);

    // People's reads find it whole.
    assert_eq!(b.f.store.held_tasks().unwrap(), std::slice::from_ref(&held));
    assert_eq!(b.f.store.held_task(held.id).unwrap(), Some(held.clone()));
    assert_eq!(b.f.store.held_task(held.id + 1).unwrap(), None);
    assert_eq!(
        b.f.store.held_task_saved("ana", RECEIPT).unwrap(),
        Some(held.clone())
    );
    assert_eq!(b.f.store.held_task_saved("rui", RECEIPT).unwrap(), None);
    assert_eq!(b.f.store.held_task_saved("ana", "other").unwrap(), None);
}

#[test]
fn a_receipt_holds_its_task_once_and_each_hold_is_numbered_apart() {
    let b = board();
    let first = b.held(&asked(), Some(RECEIPT));
    let again = b.held(
        &AskedTask {
            title: "Other words".into(),
            ..asked()
        },
        Some(RECEIPT),
    );
    assert_eq!(again, first, "the receipt's task, held once");
    let other = b.held(&asked(), Some("fedcba9876543210fedcba9876543210"));
    let none = b.held(&asked(), None);
    let empty = b.held(&asked(), Some(""));
    assert_eq!(other.id, first.id + 1, "numbered by a counter of its own");
    assert_eq!(none.id, other.id + 1);
    assert_eq!(
        (none.receipt.as_deref(), empty.receipt.as_deref()),
        (None, None)
    );
    assert_ne!(empty.id, none.id, "no receipt holds nothing once");
    assert_eq!(b.f.store.held_tasks().unwrap(), [first, other, none, empty]);
}

#[test]
fn a_pass_files_the_task_as_its_authors_with_both_names_and_marks_the_row_once() {
    let b = board();
    // An orchestrator that stays, its callback registered, to which the board gives the task.
    let listener = Listener::new(b.f.store.database().database());
    b.f.store
        .callback(
            &b.orchestrator,
            Some(&format!("uds:{}", listener.path.display())),
            false,
            false,
        )
        .unwrap();
    let held = b.held(&asked(), Some(RECEIPT));
    let stefano = b.person("stefano");
    let task = stefano.pass_task(held.id, "stefano").unwrap();
    let slug = "inbox/lamps-on-the-wide-page";
    assert_eq!(task.slug, slug);
    assert_eq!(
        (
            task.title.as_str(),
            task.body.as_str(),
            task.status.as_str()
        ),
        (TITLE, BODY, "concept")
    );
    assert_eq!((task.priority, task.created_by.as_str()), (1, "ana"));
    assert_eq!(task.fields["_symphony"]["owner_save"], RECEIPT);
    assert_eq!(task.links, ["docs/a.md#topic"]);
    let lines: Vec<_> = (b.f.store.thread_rows(slug).unwrap().into_iter())
        .map(|line| (line.sender, line.kind, line.text, line.person))
        .collect();
    assert_eq!(
        lines,
        [
            ("ana".into(), "system".into(), "created by ana".into(), true),
            (
                "stefano".into(),
                "system".into(),
                "passed on by stefano".into(),
                false
            ),
        ]
    );
    let passed = HeldTask {
        passed: Some(PassedTask {
            by: "stefano".into(),
            at: NOW,
            slug: slug.into(),
        }),
        ..held.clone()
    };
    assert_eq!(b.f.store.held_task(held.id).unwrap(), Some(passed.clone()));
    assert_eq!(b.f.store.held_tasks().unwrap(), []);
    assert_eq!(
        b.f.store.held_task_saved("ana", RECEIPT).unwrap(),
        Some(passed)
    );
    // Its filer's save, checked again, finds the task the pass filed.
    assert_eq!(b.person("ana").owner_saved(RECEIPT).unwrap(), [slug]);
    // The receipt holds nothing again once it was passed on.
    assert_eq!(b.held(&asked(), Some(RECEIPT)).id, held.id);
    assert_eq!(b.f.store.held_tasks().unwrap(), []);

    // A pass is made once: the second is refused, naming who passed it, and writes nothing.
    let tasks = b.f.store.board().unwrap().tasks.len();
    assert_eq!(
        refused(b.f.store.pass_task(held.id, "owner")),
        format!(
            "task #{} was passed on already, by stefano: nothing was written",
            held.id
        )
    );
    assert_eq!(
        refused(b.f.store.pass_task(held.id + 1, "owner")),
        format!(
            "no task #{} is held for people: nothing was written",
            held.id + 1
        )
    );
    assert_eq!(b.f.store.board().unwrap().tasks.len(), tasks);

    // The board gives it an orchestrator as it gives an owner's quick task.
    // Its orchestrator, connected long enough to be given work, as the server's clock reads it.
    b.f.advance(symphony_board::health::LIVE_SECONDS + 1.0);
    b.f.store.touch(&b.orchestrator).unwrap();
    let board = b.f.store.board().unwrap();
    assert!(b.f.store.give_if_due(&board), "the give is due");
    let task = b.f.store.get(slug).unwrap();
    assert!(
        (task.roles.iter()).any(|r| r.handle == b.orchestrator && r.role == "orchestrator"),
        "{:?}",
        task.roles
    );
}

#[test]
fn a_pass_takes_the_asked_slug_or_the_titles_and_numbers_past_one_taken() {
    let b = board();
    let asked_for = b.held(
        &AskedTask {
            slug: Some("tools/lamps".into()),
            ..asked()
        },
        None,
    );
    let from_title = b.held(&asked(), None);
    let twice = b.held(&asked(), None);
    let owner = &b.f.store;
    assert_eq!(
        owner.pass_task(asked_for.id, "owner").unwrap().slug,
        "tools/lamps"
    );
    assert_eq!(
        owner.pass_task(from_title.id, "owner").unwrap().slug,
        "inbox/lamps-on-the-wide-page"
    );
    assert_eq!(
        owner.pass_task(twice.id, "owner").unwrap().slug,
        "inbox/lamps-on-the-wide-page-2"
    );
    // A slug asked for and taken since is numbered past, as a title's is.
    let taken = b.held(
        &AskedTask {
            slug: Some("tools/x".into()),
            ..asked()
        },
        None,
    );
    assert_eq!(
        owner.pass_task(taken.id, "owner").unwrap().slug,
        "tools/x-2"
    );
    // Filed without a receipt, the task keeps none.
    let task = owner.get("tools/lamps").unwrap();
    assert!(!task.fields.contains_key("_symphony"), "{:?}", task.fields);
}

/// A pass finds no free slug once the asked one and the 49 numbered after it (`-2` to `-50`) are
/// all taken: refused, naming them, with nothing written; the held task stays held.
#[test]
fn a_pass_whose_slug_and_every_numbered_one_are_taken_is_refused() {
    let b = board();
    numbered_through_fifty(&b, "tools/lamps");
    let held = b.held(
        &AskedTask {
            slug: Some("tools/lamps".into()),
            ..asked()
        },
        None,
    );
    let tasks = b.f.store.tasks(None).unwrap().len();
    assert_eq!(
        refused(b.f.store.pass_task(held.id, "owner")),
        "tools/lamps and the 49 slugs numbered after it are taken: nothing was written"
    );
    assert_eq!(b.f.store.tasks(None).unwrap().len(), tasks, "nothing filed");
    assert_eq!(b.f.store.held_tasks().unwrap(), [held]);
}

/// The task `base` and those numbered after it, `-2` to `-50`, on `b`'s board.
fn numbered_through_fifty(b: &Board, base: &str) {
    b.f.task(base);
    for n in 2..=50 {
        b.f.task(&format!("{base}-{n}"));
    }
}

#[test]
fn a_hold_or_a_pass_that_cannot_be_made_writes_nothing() {
    let b = board();
    let ana = b.person("ana");
    for (task, said) in [
        (
            AskedTask {
                title: "  ".into(),
                ..asked()
            },
            "a task needs a title",
        ),
        (
            AskedTask {
                priority: 5,
                ..asked()
            },
            "priority runs 0 (most urgent) to 4",
        ),
        (
            AskedTask {
                priority: -1,
                ..asked()
            },
            "priority runs 0 (most urgent) to 4",
        ),
        (
            AskedTask {
                slug: Some("Not A Slug".into()),
                ..asked()
            },
            "slug 'Not A Slug' must look like area/short-name",
        ),
    ] {
        let why = refused(ana.hold_task("ana", &task, None));
        assert!(why.starts_with(said), "{task:?}: {why}");
        assert!(why.ends_with("nothing was written"), "{why}");
    }
    for (store, author) in [
        (&b.f.store, "owner"),
        (&b.f.store, "ana"),
        (&b.f.other().for_machine("rui"), "rui"),
    ] {
        let why = refused(store.hold_task(author, &asked(), None));
        assert!(
            why.starts_with(&format!(
                "only a person's words are held, and '{author}' writes as no person here"
            )),
            "{why}"
        );
    }
    assert_eq!(b.f.store.held_tasks().unwrap(), []);

    // A pass is a person's: a store that writes for nobody refuses one under another's name.
    let held = b.held(&asked(), None);
    let why = refused(b.f.store.pass_task(held.id, "stefano"));
    assert!(
        why.starts_with("a held task is passed on by a person, and 'stefano' writes as no person"),
        "{why}"
    );
    assert_eq!(b.f.store.held_tasks().unwrap(), [held]);
}

#[test]
fn a_held_task_and_a_comment_held_on_a_document_never_meet() {
    let b = board();
    let ana = b.person("ana");
    let place = symphony_board::held::Place {
        path: "docs/a.md".into(),
        scope: None,
        kind: symphony_board::held::MESSAGE.into(),
        card: Some("one".into()),
        block: None,
    };
    let comment = ana.hold_on_document("ana", BODY, &place).unwrap();
    let task = b.held(&asked(), None);
    assert_eq!(task.id, comment.id, "each numbered by its own counter");
    assert_eq!(b.f.store.held_tasks().unwrap(), std::slice::from_ref(&task));
    assert_eq!(
        b.f.store.held_on_documents().unwrap(),
        std::slice::from_ref(&comment)
    );
    // A pass of one is no pass of the other.
    b.f.store.pass_on_document(comment.id, "owner").unwrap();
    assert_eq!(b.f.store.held_tasks().unwrap(), std::slice::from_ref(&task));
    b.f.store.pass_task(task.id, "owner").unwrap();
    let comment = b.f.store.held_comment(comment.id).unwrap().unwrap();
    assert_eq!(
        comment.passed.map(|passed| passed.by).as_deref(),
        Some("owner")
    );
}

#[test]
fn a_board_without_the_step_takes_no_hold_and_reads_none() {
    let b = board();
    let held = b.held(&asked(), Some(RECEIPT));
    // Made before the board loses the step: a store that opens it now adds the step again.
    let ana = b.person("ana");
    let step = ADDED.iter().position(|step| *step == HELD).unwrap();
    (b.f.store.raw().row("meta", "additions"))
        .set(serde_json::json!({"version": step}))
        .unwrap();
    for why in [
        refused(ana.hold_task("ana", &asked(), None)),
        refused(b.f.store.pass_task(held.id, "owner")),
    ] {
        assert!(why.contains("this write names `held_message`"), "{why}");
        assert!(why.contains("nothing was written"), "{why}");
    }
    assert_eq!(b.f.store.held_task(held.id).unwrap().unwrap().passed, None);
    assert!(b.f.store.get("inbox/lamps-on-the-wide-page").is_err());
}
