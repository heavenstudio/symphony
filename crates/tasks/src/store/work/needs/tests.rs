//! The regenerator's write of what its own task needs ([`Store::set_needs_made`]): the one write of
//! needs a session that filed the task makes, held to the task its record names and to a session
//! of the kind that files the regenerator's tasks.

use super::*;
use crate::NewTask;
use crate::land::regenerate::Made;
use crate::red::FILER;
use crate::store_fixture::{Fixture, refused};

const SLUG: &str = "generated/outputs-at-3b1875dd162f-c1572f6";
const TIP: &str = "3b1875dd162f0febfbd13231d10c5c4d5241d8fb";
const HEAD: &str = "c1572f65fc62c563209c5e47c886c11194c9df46";
const WHY: &str = "tests: the regenerator's commit of its outputs alone";

/// The regenerator's record of what it made, delivered as `SLUG`.
fn made() -> Pending {
    Pending {
        slug: SLUG.into(),
        tip: TIP.into(),
        head: HEAD.into(),
        made: vec![Made {
            generator: "the client distribution".into(),
            key: None,
        }],
    }
}

/// A board holding `SLUG` filed and claimed by a session of the regenerator's, as it files what
/// it made, beside `other`, a task of its own: the board and the regenerator's session.
fn filed(other: &str) -> (Fixture, String) {
    let f = Fixture::empty();
    let filer = f.session(FILER);
    f.task_with(NewTask::new(
        SLUG,
        "Regenerate the client distribution",
        &filer,
    ));
    f.store.claim(SLUG, &filer).unwrap();
    f.task(other);
    (f, filer)
}

#[test]
fn the_regenerator_writes_tests_alone_at_the_commit_it_made_for_the_task_it_filed() {
    let (f, filer) = filed("app/other");
    let catalogue = Catalogue::symphony();
    let task = (f.store)
        .set_needs_made(SLUG, &catalogue, &made(), &filer, WHY)
        .unwrap();
    assert_eq!(
        task.needs(),
        Some(Needs {
            stamps: vec!["tests".into()],
            tip: Some(HEAD.into()),
            by: filer.clone(),
            why: WHY.into(),
            import: None,
        })
    );
    assert_eq!(
        f.said(SLUG).last().unwrap(),
        &format!("needs tests at c1572f6 (was review): {WHY}; by {filer}")
    );
    // The same session as an assessor is refused: it filed and executes the task.
    let needs = Needs {
        by: filer.clone(),
        ..task.needs().unwrap()
    };
    let error = refused(f.store.set_needs(SLUG, &catalogue, &needs));
    assert!(
        error.starts_with(&format!("{filer} executed {SLUG}")),
        "{error}"
    );
}

#[test]
fn a_task_the_record_does_not_name_is_refused_and_keeps_its_needs() {
    let (f, filer) = filed("app/other");
    let error = refused((f.store).set_needs_made(
        "app/other",
        &Catalogue::symphony(),
        &made(),
        &filer,
        WHY,
    ));
    assert_eq!(
        error,
        format!(
            "the regenerator writes the needs of {SLUG}, the task its record names, alone: not \
             app/other, which an assessor reads"
        )
    );
    assert_eq!(f.store.get("app/other").unwrap().needs(), None);
}

#[test]
fn a_session_of_another_kind_is_refused_for_the_task_the_record_names() {
    let (f, _) = filed("app/other");
    let worker = f.session("worker");
    let error =
        refused((f.store).set_needs_made(SLUG, &Catalogue::symphony(), &made(), &worker, WHY));
    assert_eq!(
        error,
        format!(
            "{worker} is no session of the regenerator's: the needs of what it made are its own, \
             else an assessor's"
        )
    );
    assert_eq!(f.store.get(SLUG).unwrap().needs(), None);
}

#[test]
fn it_is_held_to_what_any_assessment_is_a_reason_a_known_stamp_and_an_open_task() {
    let (f, filer) = filed("app/other");
    let catalogue = Catalogue::symphony();
    let error = refused(
        f.store
            .set_needs_made(SLUG, &catalogue, &made(), &filer, " "),
    );
    assert!(error.starts_with("an assessment says why"), "{error}");
    // A project's own catalogue with no `tests` stamp.
    let own = Catalogue::parse("[stamps.review]\ndefault = true\n").unwrap();
    let error = refused(f.store.set_needs_made(SLUG, &own, &made(), &filer, WHY));
    assert!(error.contains("tests"), "{error}");
    f.store
        .move_with(SLUG, "cancelled", &filer, Some("stale"))
        .unwrap();
    let error = refused(
        f.store
            .set_needs_made(SLUG, &catalogue, &made(), &filer, WHY),
    );
    assert_eq!(
        error,
        format!(
            "{SLUG} is cancelled: only an open task, or one approved and not landed, is assessed"
        )
    );
}

#[test]
fn an_assessment_of_the_head_is_read_in_the_write_and_never_written_over() {
    let (f, filer) = filed("app/other");
    let catalogue = Catalogue::symphony();
    let assessor = f.session("reviewer");
    let assessed = |tip: &str| Needs {
        stamps: vec!["tests".into(), "review".into()],
        tip: Some(tip.into()),
        by: assessor.clone(),
        why: "review: read it".into(),
        import: None,
    };
    // An assessment of another commit is no reading of this head: the regenerator writes its own.
    f.store.set_needs(SLUG, &catalogue, &assessed(TIP)).unwrap();
    let task = (f.store)
        .set_needs_made(SLUG, &catalogue, &made(), &filer, WHY)
        .unwrap();
    assert_eq!(
        task.needs().map(|needs| needs.stamps),
        Some(vec!["tests".into()])
    );
    // One of the head, written after the regenerator read the task, stands.
    f.store
        .set_needs(SLUG, &catalogue, &assessed(HEAD))
        .unwrap();
    let said = f.said(SLUG).len();
    let error = refused(
        f.store
            .set_needs_made(SLUG, &catalogue, &made(), &filer, WHY),
    );
    assert_eq!(
        error,
        format!(
            "{assessor} assessed {SLUG} at c1572f6 already: an assessment of its head is never \
             written over"
        )
    );
    assert_eq!(f.store.get(SLUG).unwrap().needs(), Some(assessed(HEAD)));
    assert_eq!(f.said(SLUG).len(), said);
}
