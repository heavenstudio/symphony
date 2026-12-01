//! Confirm an uncertain transaction by its immutable save receipt.

use super::super::Failure;
use serde_json::{Value, json};

/// Keep an unconfirmed outcome pending so the composer retains its draft.
pub(in crate::save) fn pending(error: &str) -> Value {
    json!({"pending": true, "error": error})
}

/// Recover a confirmed task when only its fingerprint remains in the local receipt: one filed, or
/// one `by` holds under it ([`held`]).
pub(in crate::save) fn recover(
    store: &symphony_board::Store,
    by: &str,
    receipt: &str,
) -> Result<Option<Value>, Failure> {
    let slugs = store.owner_saved(receipt)?;
    match slugs.as_slice() {
        [] => Ok((store.held_task_saved(by, receipt)?).map(|saved| held(&saved))),
        [slug] => Ok(Some(json!({"slug":slug}))),
        _ => Err(Failure {
            status: 503,
            error: format!("task save {receipt}: ambiguous task list {slugs:?}"),
        }),
    }
}

fn found(
    store: &symphony_board::Store,
    new: &symphony_board::NewTask,
    receipt: &str,
) -> Result<bool, Failure> {
    match store.get(&new.slug) {
        Ok(task) if crate::taskview::is_quick_task(&task, receipt, &new.by) => Ok(true),
        Ok(_) => Err(format!(
            "task {} already belongs to another save; your text is kept",
            new.slug
        )
        .into()),
        Err(symphony_board::Error::Refused(_)) => Ok(false),
        Err(error) => Err(error.into()),
    }
}

/// What a save answers of the task `saved` held for people: its number while it is held, and once
/// passed on the slug of the task it became, as a task filed answers.
fn held(saved: &symphony_board::held::HeldTask) -> Value {
    match &saved.passed {
        Some(passed) => json!({"slug": passed.slug}),
        None => json!({"held": saved.id}),
    }
}

/// Hold the task `record` asks for, under the save `receipt`, for people: its author may not direct
/// agents ([`symphony_board::Store::hold_task`]). A receipt holds its task once, so a first try and
/// a check send the same write; a write whose outcome is uncertain is read back by its receipt, and
/// stays pending where that read fails too.
pub(in crate::save) fn hold(
    store: &symphony_board::Store,
    record: &super::journal::Record,
    receipt: &str,
) -> Result<Value, Failure> {
    match store.hold_task(record.by(), &record.asked(), Some(receipt)) {
        Ok(saved) => Ok(held(&saved)),
        Err(error) => match store.held_task_saved(record.by(), receipt) {
            Ok(Some(saved)) => Ok(held(&saved)),
            Ok(None) if matches!(error, symphony_board::Error::Refused(_)) => Err(error.into()),
            Ok(None) => Ok(pending(&error.to_string())),
            Err(check) => Ok(pending(&check.to_string())),
        },
    }
}

/// Whether this call starts a save or checks an already dispatched intent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::save) enum Attempt {
    First,
    Check,
}

/// Return a confirmed slug or pending outcome, reading an uncertain write back first.
pub(in crate::save) fn create(
    store: &symphony_board::Store,
    new: &symphony_board::NewTask,
    receipt: &str,
    attempt: Attempt,
) -> Result<Value, Failure> {
    let saved = || json!({"slug":new.slug});
    if attempt == Attempt::Check {
        match found(store, new, receipt) {
            Ok(true) => return Ok(saved()),
            Ok(false) => {}
            Err(error) if error.status == 503 => return Ok(pending(&error.error)),
            Err(error) => return Err(error),
        }
    }
    // The slug guard, immutable receipt, task and creation message share one transaction.
    match store.persist_owner_task(new, receipt) {
        Ok(_) => Ok(saved()),
        Err(error) => match found(store, new, receipt) {
            Ok(true) => Ok(saved()),
            Ok(false) if matches!(error, symphony_board::Error::Refused(_)) => Err(error.into()),
            Ok(false) => Ok(pending(&error.to_string())),
            Err(check) if check.status == 503 => Ok(pending(&check.error)),
            Err(check) => Err(check),
        },
    }
}

#[cfg(test)]
mod tests {
    //! What a quick task held for people answers ([`hold`], [`recover`]): its number while held,
    //! the same for the same receipt, the slug once passed on, and a refusal with nothing held.

    use super::super::journal;
    use super::*;
    use crate::taskview::page_tests::store_fixture::Fixture;
    use crate::test_tree::Tree;
    use symphony_board::people::Power;

    /// A save's answer, or the test's failure saying why it was refused.
    fn ok<T>(saved: Result<T, Failure>) -> T {
        saved.unwrap_or_else(|failure| panic!("refused ({}): {}", failure.status, failure.error))
    }

    /// `ana`'s save record of a task titled `title` under `identity`, held for people.
    fn record(tree: &Tree, identity: &str, title: &str) -> journal::Record {
        let new = symphony_board::NewTask {
            title: title.into(),
            body: "the header is cut off".into(),
            priority: 2,
            by: "ana".into(),
            ..symphony_board::NewTask::default()
        };
        let payload = json!({"title": title});
        ok(journal::reserve(
            &tree.root, identity, "", &payload, &new, false, true,
        ))
    }

    #[test]
    fn a_held_save_answers_its_number_the_same_again_and_the_slug_once_passed_on() {
        let (f, tree) = (Fixture::empty(), Tree::new());
        f.store
            .add_person("ana", &[], &[Power::Speak], "owner")
            .unwrap();
        let ana = f.other().for_person("ana");
        let receipt = "a".repeat(32);
        let held = record(&tree, &receipt, "Phone header");
        let first = ok(hold(&ana, &held, &receipt));
        let id = first["held"].as_i64().expect("held");
        assert_eq!(ok(hold(&ana, &held, &receipt)), first, "held once");
        assert_eq!(ok(recover(&ana, "ana", &receipt)), Some(first));
        assert_eq!(f.store.held_tasks().unwrap().len(), 1);
        // Another's receipt, or the same one under another name, recovers nothing.
        assert_eq!(ok(recover(&ana, "ana", &"b".repeat(32))), None);
        assert_eq!(ok(recover(&ana, "bo", &receipt)), None);
        f.store.pass_task(id, "owner").unwrap();
        let passed = json!({"slug": "inbox/phone-header"});
        assert_eq!(ok(hold(&ana, &held, &receipt)), passed);
        assert_eq!(ok(recover(&ana, "ana", &receipt)), Some(passed));
        assert!(f.store.held_tasks().unwrap().is_empty());
    }

    #[test]
    fn a_hold_the_board_refuses_is_refused_with_nothing_held() {
        let (f, tree) = (Fixture::empty(), Tree::new());
        f.store
            .add_person("ana", &[], &[Power::Speak], "owner")
            .unwrap();
        let ana = f.other().for_person("ana");
        let receipt = "c".repeat(32);
        let refused = hold(&ana, &record(&tree, &receipt, "  "), &receipt).unwrap_err();
        assert_eq!(
            (refused.status, refused.error.as_str()),
            (400, "a task needs a title: nothing was written")
        );
        assert!(f.store.held_tasks().unwrap().is_empty());
        assert_eq!(ok(recover(&ana, "ana", &receipt)), None);
    }
}
