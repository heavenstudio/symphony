//! The owner's approve of a task's tip said in chat, recorded by its orchestrator (docs/workflow/TASKS.md,
//! "Needed stamps"): one line of the board's on the task's thread, which the `owner` stamp's one
//! reader takes as the owner's approve of that tip ([`crate::stamps::read::recorded`]).
//!
//! It is no waiver and no decision of the orchestrator's: the stamp is met by the owner's word, and
//! the line says so, the tip whole, the owner's words quoted and the recorder named
//! ([`recorded_line`]). Nothing on the board can tell that the owner said them: the record is the
//! check, read on the thread, the task's page and its timeline as the owner's word recorded by that
//! session, never as a line the owner typed. Who may record it is the gate decisions' rule
//! ([`super::gates::Facts::ruled`]): the task's orchestrator, never a session that executed it or
//! work under it, reviews it or gave it a verdict.

use super::gates::NotIts;
use crate::stamps::read::recorded_line;
use crate::store::{Change, Error, Say, Store, Task, refused};

/// How a refusal to a session that executed or reviews the task ends.
const NOT_ITS: &str = "the owner's approve said in chat is recorded by its orchestrator, never by \
                       its executor or its reviewer";

impl Store {
    /// Records the owner's approve of `slug`'s tip `tip`, a whole commit, said in chat to its
    /// orchestrator `handle`, who quotes the owner's `words` as said: a line of the board's on its
    /// thread under `handle` ([`recorded_line`]), nothing else written. That `tip` is the task's
    /// branch's is the caller's to read, in the repository (`tasks owner-ok`). Refused: no
    /// words; a tip that is no whole commit; a task cancelled, or done with no land still to come;
    /// and a recorder that executed the task or work under it, reviews it or gave it a verdict, or
    /// does not orchestrate it ([`super::gates::Facts::ruled`]).
    pub fn record_owner_approve(
        &self,
        slug: &str,
        handle: &str,
        tip: &str,
        words: &str,
    ) -> Result<Task, Error> {
        let words = words.trim();
        if words.is_empty() {
            return Err(refused(
                "the owner's approve recorded from chat quotes the owner's words as said (--words \
                 WORDS)"
                    .into(),
            ));
        }
        let tip = tip.trim();
        if tip.len() != 40 || !tip.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(refused(format!(
                "the owner's approve names the tip it is of, whole: not {tip:?}"
            )));
        }
        let line = recorded_line(&tip.to_ascii_lowercase(), words, handle);
        let facts = self.orchestrators_facts(slug, handle)?;
        self.rule(slug, handle, |view| {
            facts.ruled(view, slug, handle).map_err(|not| {
                not.said(|why| match why {
                    NotIts::Cancelled => format!(
                        "{slug} is cancelled: the owner's approve is for an open task's land"
                    ),
                    NotIts::Landed => format!(
                        "{slug} is done, and no land of it is still to come: the owner's approve \
                         is for a task's land"
                    ),
                    NotIts::Executed => format!("{handle} executed {slug}: {NOT_ITS}"),
                    NotIts::Reviews => format!("{handle} reviews {slug}: {NOT_ITS}"),
                    NotIts::NotOrchestrating => format!(
                        "{handle} does not orchestrate {slug}: the owner's approve said in chat \
                         is recorded by its orchestrator"
                    ),
                })
            })?;
            Ok(Change {
                say: Say::system(line.clone()),
                ..Change::default()
            })
        })
    }
}
