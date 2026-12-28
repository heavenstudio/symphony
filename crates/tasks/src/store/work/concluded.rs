//! A top-level task that concluded with a result and no diff of its own (a measurement, a one-off
//! run, a question answered), closed as concluded by the post on its own thread that holds its
//! result ([`Store::close_concluded`]): by its executor or its orchestrator, with no reviewer's
//! verdict, as nothing of its own is left to judge or to land. Without it such a task could only be
//! cancelled, and the record would count finished work as abandoned.
//!
//! It is the sibling of the close as covered by another's landing (`super::covered`): the close
//! names the post as that one names the landing, and is no approve. Its line is the task's last
//! verdict, so no approve stands once it is closed: a landing finds none to go by
//! (`crate::land::approval`) and a move back to review none to reopen ([`super::approved`]). It
//! counts as done where the board counts work done: the replay closes a task on any verdict but
//! `changes` (`crate::stages`), so `tasks stats` gives it a lead time and a day and the reports an
//! hour's `done`. A subtask closes by its executor's `done` instead, into its parent. The board
//! cannot see the repository: the command line reads it first (`crate::covering::conclude`), for a
//! branch or worktree of the task's own with work the default branch lacks.

use super::{Change, Error, Say, Store, Task, refused};
use crate::health::FINISHED;
use crate::orchestration::marked_unlanded;
use serde_json::Value;

/// What starts the line a concluded close leaves on the thread, as its verdict, before the post's
/// number.
pub const CONCLUDED: &str = "concluded by #";

/// The roles whose holder closes a task as concluded, as for a covered close.
const CLOSERS: [&str; 2] = ["executor", "orchestrator"];

/// The kind of line a result is: a post, never the board's own line or a verdict.
const POST: &str = "msg";

/// The command that closes `slug` as concluded by the post holding its result, as `board`
/// ([`Store::board_command`]) reaches it: what a refusal of another way to close it names.
pub(crate) fn concluded_command(board: &str, slug: &str) -> String {
    format!("{board} done {slug} NOTE --result POST")
}

/// What refuses a concluded close of `slug`, a subtask: its executor's `done` closes it into its
/// parent, whose own close or landing carries what came of it.
pub(crate) fn subtask_refusal(board: &str, slug: &str) -> Error {
    refused(format!(
        "{slug} is a subtask: its executor closes it into its parent with {board} done {slug} \
         NOTE, not as concluded"
    ))
}

/// The line a concluded close writes as `slug`'s verdict: the post holding its result, who closed
/// it and what came of it.
pub fn concluded_line(post: i64, handle: &str, note: &str) -> String {
    format!(
        "{CONCLUDED}{post}, which holds its result; closed by {handle}: {}",
        note.trim()
    )
}

/// What a concluded close's line says ([`concluded_line`]), read back by [`concluded_by`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConcludedLine<'a> {
    /// The number of the post on the task's thread that holds its result.
    pub post: i64,
    /// Who closed it.
    pub closer: &'a str,
    pub note: &'a str,
}

/// The parts of `text` when it is a concluded close's line ([`concluded_line`]); none for any
/// other.
pub fn concluded_by(text: &str) -> Option<ConcludedLine<'_>> {
    let rest = text.strip_prefix(CONCLUDED)?;
    let (post, rest) = rest.split_once(", which holds its result; closed by ")?;
    let (closer, note) = rest.split_once(": ")?;
    // The number alone, as the close writes it: no sign, no other word.
    if !post.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(ConcludedLine {
        post: post.parse().ok()?,
        closer,
        note,
    })
}

impl Store {
    /// `slug`, top-level and open, or approved and not landed, closed as concluded by `post`, the
    /// number of a post on its own thread that holds its result: by `handle`, its executor or its
    /// orchestrator (the roles held on it), with `note` saying what came of it. The thread's line,
    /// its verdict, names the post and who closed it ([`concluded_line`]), and the task is done. It
    /// is no approve, and no session's verdict: a fresh reviewer's approve is still the only one a
    /// landing goes by. Whether `slug` has work of its own the default branch lacks is the
    /// repository's to say (`crate::covering::conclude`, which runs this).
    pub fn close_concluded(
        &self,
        slug: &str,
        handle: &str,
        post: i64,
        note: &str,
    ) -> Result<Task, Error> {
        if note.trim().is_empty() {
            return Err(refused(
                "closing a task needs a note saying what came of it".into(),
            ));
        }
        // A post is never changed nor taken back, so it is read once, before the write's rule.
        let thread = self.thread(slug)?;
        let result = thread.iter().find(|line| line.id == post);
        let board = self.board_command();
        let line = concluded_line(post, handle, note);
        self.rule(slug, handle, |view| {
            view.actor(handle)?;
            let task = view.task(slug)?;
            let approved = marked_unlanded(&task.status, &task.fields).is_some();
            if FINISHED.contains(&task.status.as_str()) && !approved {
                return Err(refused(format!(
                    "{slug} is {}: only an open task, or one approved and not landed, is closed as \
                     concluded",
                    task.status
                )));
            }
            if task.parent.is_some() {
                return Err(subtask_refusal(&board, slug));
            }
            if !CLOSERS.iter().any(|role| view.holds(handle, role)) {
                return Err(refused(format!(
                    "{handle} is not {slug}'s executor or orchestrator, which alone close it as \
                     concluded; its orchestrator takes the role first: {board} role {slug} \
                     orchestrator"
                )));
            }
            match result {
                None => Err(refused(format!(
                    "#{post} is no line of {slug}'s thread: a task is closed as concluded by the \
                     post on its own thread that holds its result ({board} say {slug} TEXT posts \
                     it)"
                ))),
                Some(said) if said.kind != POST => Err(refused(format!(
                    "#{post} on {slug}'s thread is a {} line by {}, not a post: a task is closed \
                     as concluded by the post that holds its result",
                    said.kind, said.sender
                ))),
                Some(_) => Ok(Change {
                    status: (!approved).then(|| "done".into()),
                    say: Some(Say {
                        kind: "verdict",
                        text: line.clone(),
                        recipient: None,
                    }),
                    // No longer approved and waiting for its land.
                    unlanded: approved.then_some(Value::Null),
                    ..Change::default()
                }),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_names_the_post_and_who_closed_it() {
        assert_eq!(
            concluded_line(26071, "slate-tern", "  cargo-gc not adopted \n"),
            "concluded by #26071, which holds its result; closed by slate-tern: cargo-gc not \
             adopted"
        );
    }

    #[test]
    fn a_concluded_line_reads_back_into_its_parts_and_no_other_line_does() {
        let line = concluded_line(7, "slate-tern", "a: b\nc");
        assert_eq!(
            concluded_by(&line),
            Some(ConcludedLine {
                post: 7,
                closer: "slate-tern",
                note: "a: b\nc",
            })
        );
        for text in [
            "approve: good",
            "done: integrated",
            "landed a/b on main at 3e0c66192471",
            "covered by a/b, whose landing at 3e0c661 holds its work; closed by h: n",
            "concluded by #7",
            "concluded by #7, which holds its result",
            "concluded by #x7, which holds its result; closed by h: n",
            "concluded by #+7, which holds its result; closed by h: n",
            "concluded by #, which holds its result; closed by h: n",
            "concluded by #99999999999999999999, which holds its result; closed by h: n",
        ] {
            assert_eq!(concluded_by(text), None, "{text}");
        }
    }

    #[test]
    fn the_command_and_the_subtask_refusal_name_the_board() {
        assert_eq!(
            concluded_command("B", "a/b"),
            "B done a/b NOTE --result POST"
        );
        assert_eq!(
            subtask_refusal("B", "a/b/c"),
            Error::Refused(
                "a/b/c is a subtask: its executor closes it into its parent with B done a/b/c \
                 NOTE, not as concluded"
                    .into()
            )
        );
    }
}
