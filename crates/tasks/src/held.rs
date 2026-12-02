//! The words of a person who may speak and may not direct agents, held for people until someone
//! who may passes them on (docs/product/analysis/users-and-identity.md, "Words without agent
//! reach", and step 5 of "The way from one owner").
//!
//! A held message is a row of [`crate::schema::HELD`]'s table, never a line of a thread: no read of
//! `message` (an agent's `show`, `inbox` and `wait`, the dispatcher's callbacks, `tasks api`, a
//! search, the timeline, the server's thread and feed, an older build) reads its words. The write
//! that holds it puts a line of the board's on the task's thread to `owner` in the same
//! transaction ([`MARKER`]), which says a message is held and nothing of it: an agent reading the
//! thread is shown it, the person at the machine is told by it as by any line to them, and a
//! person's line after it answers it. The row's key is that line's number, which passing names.
//!
//! Passing it on ([`crate::Store::pass`]) marks the row passed and, in the same transaction, puts
//! its words on the thread under its author's name, marked a person's, to whom it was written,
//! opening or joining the task's ask, as a person's message does: the passer goes first in its
//! text ([`passed_text`]), so the line carries both names and its first word is never `approve`.
//!
//! A comment of theirs on a document ([`OnDocument`]) is a row of the same table with no task:
//! where it was left (a callout after a block, a message on a card), numbered by a counter of its
//! own and keyed `["document", N]`, so it never meets a task's key. Nothing is written into the
//! document's file, no line goes on any thread and no ask is opened. Its pass writes the file
//! through the same save as the owner's comment, the passer first in its words, and then marks the
//! row passed, kept under the checkout it wrote to ([`crate::Store::pass_on_document_into`]).
//!
//! A task they file from the `+` sheet ([`HeldTask`]) is a row of the same table with neither task
//! nor document, numbered by a counter of its own and keyed `["task", N]`
//! (users-and-identity.md, "Who acts on a task"): it is no task until it is passed on, so no
//! agent's read (a list, `show`, `next`, a search, PULL, a callback's lines, the agents API) finds
//! it, its slug included, as none is made yet. Its pass ([`crate::Store::pass_task`]) files it as
//! its author's task in one write, its slug made from its title then ([`slug_of`]), a line of the
//! passer's beside the one that says who created it, and marks the row passed with that slug.

use serde::{Deserialize, Serialize};

/// What the board's line for a held message says before its number (`#N`): no words and no
/// author of it.
pub const MARKER: &str = "a message is held for people: ";

/// A message held for people.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Held {
    /// The number of the board's line that says it is held, its key.
    pub id: i64,
    pub slug: String,
    /// The person who wrote it, by their short name.
    pub author: String,
    pub text: String,
    /// Whom it was written to: a role (`@executor`), a session's handle, or nobody.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    pub at: f64,
    /// Who passed it on, when, and the line it became: none while it is held.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub passed: Option<Passed>,
}

/// A held message passed on.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Passed {
    /// Who passed it: the owner, a person a board named, or a session.
    pub by: String,
    pub at: f64,
    /// The number of the line its words became.
    pub line: i64,
}

/// A comment on a document held for people: a callout left after a block, or a message on a card.
/// Its row is the table's as a task's held message is, with no `slug`, so no read of a task's held
/// messages finds it; its words are written into the document's file only by its pass, which the
/// Symphony's save makes ([`crate::Store::pass_on_document_into`] records it).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OnDocument {
    /// Its number among the comments held on documents, its key.
    pub id: i64,
    /// Where it was left.
    pub document: Place,
    /// The person who wrote it, by their short name.
    pub author: String,
    /// Their words as typed: a callout's title is its first line.
    pub text: String,
    pub at: f64,
    /// Who passed it on, and when: none while it is held.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub passed: Option<PassedOn>,
}

/// Where on a document a comment was left.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    /// The document's route (`docs/…/X.md`).
    pub path: String,
    /// The checkout's scope the page was of (a worktree's id), none for the project's own; once
    /// passed by [`crate::Store::pass_on_document_into`], the checkout its pass wrote to, and the
    /// project's own once a sweep removed that worktree ([`crate::Store::held_landed`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    /// A callout's kind (`comment`, `question`, `decision`), or [`MESSAGE`] for a card's message.
    pub kind: String,
    /// The card, for a message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card: Option<String>,
    /// The block a callout was left after.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub block: Option<Block>,
}

/// The kind of a held message on a card.
pub const MESSAGE: &str = "message";

/// The block of a document a callout was left after, as the file held it then: what its pass finds
/// again once the file moved.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Block {
    /// Its key, `section:ANCHOR:N`: the heading it sits under and its place there.
    pub key: String,
    /// Its last line then (1-based), which the callout went after.
    pub line: i64,
    /// Its lines then.
    pub text: String,
}

/// A held comment on a document passed on.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PassedOn {
    /// Who passed it: the owner, or a person a board named.
    pub by: String,
    pub at: f64,
}

/// A task filed by a person who may speak and may not direct agents, held for people until someone
/// who may passes it on ([`crate::Store::hold_task`]): no task yet, only what its pass files.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HeldTask {
    /// Its number among the held tasks, its key.
    pub id: i64,
    /// What its pass files.
    pub task: AskedTask,
    /// The person who filed it, by their short name: the task's creator once it is passed on.
    pub author: String,
    /// The save receipt of the filing that held it, which the task its pass files keeps as an
    /// owner's quick task keeps its own: none where its filer gave none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receipt: Option<String>,
    pub at: f64,
    /// Who passed it on, when, and the task it became: none while it is held.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub passed: Option<PassedTask>,
}

/// What a held task files once passed on: its author's words, and the slug they asked for.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskedTask {
    pub title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub body: String,
    /// 0, the most urgent, to 4.
    pub priority: i64,
    /// The documents it implements.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<String>,
    /// The slug its author asked for: none to make one from its title at the pass ([`slug_of`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}

/// A held task passed on.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PassedTask {
    /// Who passed it: the owner, or a person a board named.
    pub by: String,
    pub at: f64,
    /// The slug of the task it became.
    pub slug: String,
}

/// What the passer's line on a held task's task says before their name, after the one that says
/// who created it.
pub const PASSED_BY: &str = "passed on by ";

/// Why a pass of the held task `id` is refused where no task is held by that number.
pub fn none_held_task(id: i64) -> String {
    format!("no task #{id} is held for people: nothing was written")
}

/// The slug a quick task with no slug of its own is filed under, made from its `title`:
/// `inbox/` and its words lowercased, each run of anything but ASCII letters and digits a dash,
/// at most 40 characters of them; `inbox/task` where none is left.
pub fn slug_of(title: &str) -> String {
    let mut words = String::new();
    for c in title.to_lowercase().chars() {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            words.push(c);
        } else if !words.ends_with('-') {
            words.push('-');
        }
    }
    let words: String = words.trim_matches('-').chars().take(40).collect();
    let words = words.trim_matches('-');
    format!("inbox/{}", if words.is_empty() { "task" } else { words })
}

/// What a person's message on a task's thread became (`Store::say_or_hold_as`).
#[derive(Clone, Debug, PartialEq)]
pub enum Said {
    /// A line of the thread, as the owner's is.
    Line(crate::Message),
    /// Held for people: its writer may not direct agents.
    Held(Held),
}

/// Whether `row` may be a line a held message is of, the board's that says one is held or the
/// person's its words became: what a reader that draws them for people reads them for.
pub fn may_be_of_one(row: &crate::rows::MessageRow) -> bool {
    row.person || (row.recipient.as_deref() == Some("owner") && row.text.starts_with(MARKER))
}

/// The text of the line `text`, passed on by `by`, becomes: the passer first, so the line carries
/// both names, and so its first word is never `approve`, which an approve's reading takes
/// (`crate::stamps::read::approves_by`).
pub fn passed_text(by: &str, text: &str) -> String {
    format!("[passed on by {by}] {text}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_passed_line_starts_with_its_passer_never_with_the_words() {
        assert_eq!(
            passed_text("stefano", "approve 1a2b3c4"),
            "[passed on by stefano] approve 1a2b3c4"
        );
    }

    #[test]
    fn a_quick_tasks_slug_is_its_titles_words_lowercased_and_dashed_forty_at_most() {
        for (title, slug) in [
            ("Lamps on the wide page", "inbox/lamps-on-the-wide-page"),
            ("  --Fix: the  HEADER!!  ", "inbox/fix-the-header"),
            ("Café crème 2", "inbox/caf-cr-me-2"),
            ("", "inbox/task"),
            ("¿¡ !?", "inbox/task"),
            (
                "a very long title that runs well past forty characters of words",
                "inbox/a-very-long-title-that-runs-well-past-fo",
            ),
            // Cut where a dash would end it, the dash goes.
            (
                "abcdefghij abcdefghij abcdefghij abcdef ij",
                "inbox/abcdefghij-abcdefghij-abcdefghij-abcdef",
            ),
        ] {
            assert_eq!(slug_of(title), slug, "{title:?}");
        }
    }

    #[test]
    fn a_held_task_reads_back_as_written_its_unset_fields_left_out() {
        let held = HeldTask {
            id: 3,
            task: AskedTask {
                title: "Lamps".into(),
                priority: 2,
                ..AskedTask::default()
            },
            author: "ana".into(),
            receipt: None,
            at: 10.0,
            passed: Some(PassedTask {
                by: "stefano".into(),
                at: 11.0,
                slug: "inbox/lamps".into(),
            }),
        };
        let json = serde_json::to_value(&held).expect("a held task serializes");
        assert_eq!(
            json["task"],
            serde_json::json!({"title": "Lamps", "priority": 2}),
            "{json}"
        );
        assert!(json.get("receipt").is_none(), "{json}");
        assert_eq!(serde_json::from_value::<HeldTask>(json).ok(), Some(held));
        let unknown = serde_json::json!({
            "id": 1, "task": {"title": "x", "priority": 2}, "author": "ana", "at": 1.0,
            "more": true
        });
        assert!(serde_json::from_value::<HeldTask>(unknown).is_err());
        assert_eq!(
            none_held_task(4),
            "no task #4 is held for people: nothing was written"
        );
    }

    #[test]
    fn a_held_row_reads_back_as_written_and_refuses_a_field_it_does_not_know() {
        let held = Held {
            id: 7,
            slug: "t/a".into(),
            author: "ana".into(),
            text: "a picture, please".into(),
            to: None,
            at: 10.0,
            passed: Some(Passed {
                by: "owner".into(),
                at: 11.0,
                line: 9,
            }),
        };
        let json = serde_json::to_value(&held).expect("a held row serializes");
        assert!(json.get("to").is_none(), "{json}");
        assert_eq!(serde_json::from_value::<Held>(json).ok(), Some(held));
        let unknown = serde_json::json!({
            "id": 1, "slug": "t/a", "author": "ana", "text": "x", "at": 1.0, "more": true
        });
        assert!(serde_json::from_value::<Held>(unknown).is_err());
    }

    #[test]
    fn a_line_may_be_of_a_held_message_only_as_a_persons_or_the_boards_line_to_owner_saying_so() {
        let line = |recipient: Option<&str>, text: &str, person: bool| crate::rows::MessageRow {
            id: 1,
            slug: "t/a".into(),
            sender: "board".into(),
            recipient: recipient.map(String::from),
            kind: "msg".into(),
            text: text.into(),
            ts: 1.0,
            person,
        };
        let marker = format!("{MARKER}#4");
        for (row, may) in [
            (line(Some("owner"), &marker, false), true),
            (line(None, "[passed on by owner] Cut", true), true),
            (line(Some("@executor"), &marker, false), false),
            (line(None, &marker, false), false),
            (
                line(Some("owner"), &format!("said: {marker}"), false),
                false,
            ),
            (line(Some("owner"), "Ready", false), false),
        ] {
            assert_eq!(may_be_of_one(&row), may, "{row:?}");
        }
    }
}
