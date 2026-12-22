//! The owner's approve said in chat, recorded by the task's orchestrator on the real store
//! ([`symphony_board::Store::record_owner_approve`]): a line of the board's under the recorder's
//! handle, which the `owner` stamp's reader takes as the owner's approve of the tip; refused, as a
//! gate decision is, to a session that executed the task or work under it, reviews it or gave it a
//! verdict, or does not orchestrate it, and without the owner's words or a whole tip.

use super::common::{Fixture, Seed, refused};
use symphony_board::NewTask;
use symphony_board::stamps::read;

const TIP: &str = "1a2b3c4d5e6f7a8b9c0d1a2b3c4d5e6f7a8b9c0d";
const WORDS: &str = "approved, but those two things need fixing";

/// `slug` filed and orchestrated by `orch`, claimed by `exe`.
fn worked(f: &Fixture, slug: &str, orch: &str, exe: &str) {
    f.task_with(NewTask::new(slug, "A change", orch));
    f.store.take_role(slug, orch, "orchestrator").unwrap();
    f.store.claim(slug, exe).unwrap();
}

#[test]
fn the_orchestrator_records_the_owners_approve_as_a_line_the_owner_stamp_takes() {
    let f = Fixture::new(Seed::default());
    let (orch, exe) = (f.session("orchestrator"), f.session("worker"));
    worked(&f, "app/page", &orch, &exe);
    let before = f.store.get("app/page").unwrap();
    assert!(!read::owner(&f.store.thread("app/page").unwrap(), TIP).met);
    // The tip as given, whatever its case and space; the words trimmed, quoted as said.
    let task = f
        .store
        .record_owner_approve(
            "app/page",
            &orch,
            &format!(" {} ", TIP.to_uppercase()),
            &format!("  {WORDS}\n"),
        )
        .unwrap();
    let thread = f.store.thread("app/page").unwrap();
    let last = thread.last().unwrap();
    assert_eq!(
        (last.sender.as_str(), last.kind.as_str(), last.text.as_str()),
        (
            orch.as_str(),
            "system",
            format!("owner approved {TIP} in chat: \"{WORDS}\"; recorded by {orch}").as_str()
        )
    );
    let reading = read::owner(&thread, TIP);
    assert!(reading.met);
    assert_eq!(
        (
            reading.by.as_deref(),
            reading.recorded.as_deref(),
            reading.line
        ),
        (Some("owner"), Some(orch.as_str()), Some(last.id))
    );
    assert_eq!(
        reading.detail,
        format!("Approved by the owner at 1a2b3c4, recorded from chat by {orch}")
    );
    // Nothing else of the task moved, and no field was written: no waiver, no decision.
    assert_eq!(
        (task.status.as_str(), task.fields.clone()),
        (before.status.as_str(), before.fields.clone())
    );
    assert!(task.gates().is_empty());
    // A SHA-256 repository's tip is recorded and read whole.
    let sha256 = "2b3c4d5e".repeat(8);
    f.store
        .record_owner_approve("app/page", &orch, &sha256, WORDS)
        .unwrap();
    let thread = f.store.thread("app/page").unwrap();
    assert_eq!(read::recorded(thread.last().unwrap()), Some(&*sha256));
    assert!(read::owner(&thread, &sha256).met);
}

#[test]
fn no_session_that_executed_or_reviews_it_or_does_not_orchestrate_it_records_the_owners_approve() {
    let f = Fixture::new(Seed::default());
    let (orch, exe) = (f.session("orchestrator"), f.session("worker"));
    let (rev, judged, slice, outsider) = (
        f.session("reviewer"),
        f.session("reviewer"),
        f.session("worker"),
        f.session("orchestrator"),
    );
    worked(&f, "app/page", &orch, &exe);
    f.task_with(NewTask {
        parent: Some("app/page".into()),
        ..NewTask::new("app/page/slice", "A slice", &orch)
    });
    f.store.claim("app/page/slice", &slice).unwrap();
    // One reviewer holds the role; another gave a verdict and let the role go.
    f.store.move_to("app/page", "review", &exe).unwrap();
    f.store.take_role("app/page", &judged, "reviewer").unwrap();
    f.store
        .verdict("app/page", &judged, "changes", "look again")
        .unwrap();
    f.store
        .release("app/page", &judged, Some("reviewer"))
        .unwrap();
    f.store.take_role("app/page", &rev, "reviewer").unwrap();
    let before = f.said("app/page");
    let tail = "the owner's approve said in chat is recorded by its orchestrator, never by its \
                executor or its reviewer";
    let record = |who: &str| f.store.record_owner_approve("app/page", who, TIP, WORDS);
    for (who, did) in [
        (&exe, "executed"),
        (&slice, "executed"),
        (&rev, "reviews"),
        (&judged, "reviews"),
    ] {
        assert_eq!(
            refused(record(who)),
            format!("{who} {did} app/page: {tail}"),
            "{did}"
        );
    }
    assert_eq!(
        refused(record(&outsider)),
        format!(
            "{outsider} does not orchestrate app/page: the owner's approve said in chat is \
             recorded by its orchestrator"
        )
    );
    assert_eq!(refused(record("nobody")), f.no_session("nobody"));
    // What it records is refused before who records it is read.
    for words in ["", "  \n "] {
        assert_eq!(
            refused(f.store.record_owner_approve("app/page", &rev, TIP, words)),
            "the owner's approve recorded from chat quotes the owner's words as said (--words \
             WORDS)"
        );
    }
    for tip in ["1a2b3c4", "", "zz2b3c4d5e6f7a8b9c0d1a2b3c4d5e6f7a8b9c0d"] {
        assert_eq!(
            refused(f.store.record_owner_approve("app/page", &orch, tip, WORDS)),
            format!("the owner's approve names the tip it is of, whole: not {tip:?}")
        );
    }
    assert_eq!(f.said("app/page"), before, "no line");
    // Its orchestrator records it. Handed the role, its executor is refused still.
    f.store
        .record_owner_approve("app/page", &orch, TIP, WORDS)
        .unwrap();
    f.store.hand_over("app/page", &orch, &exe).unwrap();
    assert_eq!(
        refused(f.store.record_owner_approve("app/page", &exe, TIP, WORDS)),
        format!("{exe} executed app/page: {tail}")
    );
    // A task cancelled takes none.
    f.store.move_to("app/page", "cancelled", &exe).unwrap();
    assert_eq!(
        refused(f.store.record_owner_approve("app/page", &exe, TIP, WORDS)),
        "app/page is cancelled: the owner's approve is for an open task's land"
    );
}

#[test]
fn an_approved_task_takes_the_owners_approve_until_it_lands() {
    let f = Fixture::new(Seed::default());
    let (orch, exe, rev) = (
        f.session("orchestrator"),
        f.session("worker"),
        f.session("reviewer"),
    );
    worked(&f, "app/page", &orch, &exe);
    f.store.move_to("app/page", "review", &exe).unwrap();
    f.store.take_role("app/page", &rev, "reviewer").unwrap();
    f.store
        .verdict("app/page", &rev, "approve", &format!("{TIP}: reads well"))
        .unwrap();
    // Done by its approve, its land waits on the owner: the orchestrator records their word.
    assert_eq!(f.store.get("app/page").unwrap().status, "done");
    f.store
        .record_owner_approve("app/page", &orch, TIP, WORDS)
        .unwrap();
    f.store
        .landed(
            "app/page",
            &orch,
            "landed app/page on main",
            false,
            &["done"],
        )
        .unwrap();
    assert_eq!(
        refused(f.store.record_owner_approve("app/page", &orch, TIP, WORDS)),
        "app/page is done, and no land of it is still to come: the owner's approve is for a \
         task's land"
    );
}
