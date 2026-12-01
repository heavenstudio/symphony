//! A task's needs, written by its assessor ([`crate::stamps`]): the board's own field
//! `fields._board.needs`, each change a line on the task's thread, in one write.
//!
//! The assessor is a role in name only, never a role row: the write itself holds the rule a
//! reviewer's verdict is held to ([`Held::unfresh`], with no fast fix's exception), so a session
//! that executed the task or work under it, orchestrates or orchestrated it, or filed it, writes
//! none, and any other session may.

use crate::land::regenerate::Pending;
use crate::stamps::{Catalogue, Needs};
use crate::store::{Change, Error, Say, Store, Task, refused};
use crate::{Held, Unfresh};

/// The refusal of `handle`'s needs on `slug`, for what makes it no assessor of it (`why`).
fn unfresh(slug: &str, handle: &str, why: Unfresh) -> String {
    let did = match why {
        Unfresh::Executed => "executed",
        Unfresh::Orchestrated => "orchestrated",
        Unfresh::Filed => "filed",
    };
    format!(
        "{handle} {did} {slug}: its needs are its assessor's, a session that never executed, \
         orchestrated or filed it, which its orchestrator starts as a session of its own"
    )
}

impl Store {
    /// Writes `slug`'s needs (`needs`, written by `needs.by`), the stamps it names checked against
    /// `catalogue` ([`Catalogue::needs`]: [`crate::stamps::NONE`] alone for none), with a line on its
    /// thread saying them, the tip read and what it needed before: its last assessment's stamps,
    /// else the catalogue's defaults ([`Needs::line`]). Refused: an empty reason, a stamp the
    /// catalogue lacks, an import named with no tip or not as a whole commit, a task cancelled or
    /// done, and a writer that executed the task or work under it, orchestrates or orchestrated
    /// it, or filed it ([`Held::unfresh`]). A task its reviewer approved and no landing has closed
    /// ([`crate::orchestration::unlanded`]) is assessed as open work is: it reads done, and its
    /// land is still to make, of a head an assessor may not have read yet.
    pub fn set_needs(
        &self,
        slug: &str,
        catalogue: &Catalogue,
        needs: &Needs,
    ) -> Result<Task, Error> {
        self.write_needs(slug, catalogue, needs, None)
    }

    /// The regenerator's needs of the task its record `made` names, at the commit it made, by `by`,
    /// a session of the kind that files its tasks ([`crate::red::FILER`]), for the reason `why`:
    /// `tests` alone, as [`crate::land::regenerate::assessed`] decided in code from what that
    /// commit changes, never by a reading of it. The same write and line as [`Store::set_needs`],
    /// without the assessor's rule, as the regenerator filed and executed the task; refused for any
    /// task the record does not name, to a writer of another kind, and where an assessment of the
    /// head stands already, read in the same write, so none is ever written over.
    pub(crate) fn set_needs_made(
        &self,
        slug: &str,
        catalogue: &Catalogue,
        made: &Pending,
        by: &str,
        why: &str,
    ) -> Result<Task, Error> {
        if made.slug != slug {
            return Err(refused(format!(
                "the regenerator writes the needs of {}, the task its record names, alone: not \
                 {slug}, which an assessor reads",
                made.slug
            )));
        }
        let needs = Needs {
            stamps: vec![crate::land::needs::TESTS.into()],
            tip: Some(made.head.clone()),
            by: by.into(),
            why: why.into(),
            import: None,
        };
        self.write_needs(slug, catalogue, &needs, Some(made))
    }

    /// The needs written, their writer held to the assessor's rule, or, for the regenerator's
    /// commit `made`, of the kind that files its tasks.
    fn write_needs(
        &self,
        slug: &str,
        catalogue: &Catalogue,
        needs: &Needs,
        made: Option<&Pending>,
    ) -> Result<Task, Error> {
        let handle = needs.by.as_str();
        let why = needs.why.trim();
        if why.is_empty() {
            return Err(refused(
                "an assessment says why (--why WHY): one line for each stamp it left out or added"
                    .into(),
            ));
        }
        let stamps = catalogue.needs(&needs.stamps).map_err(refused)?;
        let named = |field: &Option<String>| {
            (field.as_deref())
                .map(str::trim)
                .filter(|named| !named.is_empty())
                .map(str::to_string)
        };
        let (tip, import) = (named(&needs.tip), named(&needs.import));
        if let Some(import) = &import {
            if tip.is_none() {
                return Err(refused(
                    "an import is named at the head the assessment read (--tip TIP): it binds \
                     that head to the upstream commit it imports"
                        .into(),
                ));
            }
            if import.len() != 40 || !import.chars().all(|c| c.is_ascii_hexdigit()) {
                return Err(refused(format!(
                    "an import names its upstream commit whole, not {import:?}"
                )));
            }
        }
        let written = Needs {
            stamps,
            tip,
            by: handle.into(),
            why: why.into(),
            import,
        };
        let value = serde_json::to_value(&written).expect("needs are JSON");
        let held: Held = self.ever_held(slug)?;
        let defaults = catalogue.defaults();
        self.rule(slug, handle, |view| {
            view.actor(handle)?;
            let task = view.task(slug)?;
            let unlanded =
                crate::orchestration::marked_unlanded(&task.status, &task.fields).is_some();
            if task.status == "cancelled" || (task.status == "done" && !unlanded) {
                return Err(refused(format!(
                    "{slug} is {}: only an open task, or one approved and not landed, is assessed",
                    task.status
                )));
            }
            let orchestrates = view.holds(handle, "orchestrator");
            if let Some(made) = made {
                let kind = view.session(handle).map(|row| row.kind.as_str());
                if kind != Some(crate::red::FILER) {
                    return Err(refused(format!(
                        "{handle} is no session of the regenerator's: the needs of what it made \
                         are its own, else an assessor's"
                    )));
                }
                // Read in the write itself, so an assessment that came while the regenerator read
                // the head is never written over.
                if let Some(read) = Needs::of(&task.fields)
                    .filter(|read| read.tip.as_deref() == Some(made.head.as_str()))
                {
                    return Err(refused(format!(
                        "{} assessed {slug} at {} already: an assessment of its head is never \
                         written over",
                        read.by,
                        crate::stamps::short(&made.head)
                    )));
                }
            } else if let Some(why) = held.unfresh(handle, &task.created_by, orchestrates) {
                return Err(refused(unfresh(slug, handle, why)));
            }
            let was = Needs::of(&task.fields).map_or_else(|| defaults.clone(), |n| n.stamps);
            Ok(Change {
                needs: Some(value.clone()),
                say: Say::system(written.line(&was)),
                ..Change::default()
            })
        })
    }
}

#[cfg(test)]
mod tests;
