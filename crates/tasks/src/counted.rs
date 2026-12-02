//! Which closes a count of agents' work counts, told by a task's slug alone: the one reading the
//! release cadence (`symphony-build release`, docs/workflow/RELEASES.md "The count") and the land's
//! count of dreams and refactor reviews ([`crate::dreams`]) share. What the regenerator made and a
//! document save delivered as a task of its own are no agent's work; every other slug is.

/// The slugs a document save is delivered under, each a task of its own (the Symphony's
/// `commit::pending::BRANCHES`, which this crate does not link: the release cadence, which links
/// both, holds them equal).
pub const SAVES: &str = "docs/owner-save-";

/// What brought a close or a landing, told by its slug.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A task agents worked, a red's fix among them: the one a count counts.
    Worked,
    /// What the regenerator made of the default branch (`generated/outputs-at-…`,
    /// [`crate::land::regenerate::SLUGS`]): a build of what landed before it.
    Generated,
    /// A document save delivered as a task of its own (`docs/owner-save-N`, [`SAVES`]): the
    /// owner's, or an agent's replies and tidies kept the same way.
    Saved,
}

impl Kind {
    /// The kind of the close or landing of `slug`: the regenerator's and a save's by the names they
    /// are filed under, the board's dispatch's reading too; any other an agent's work.
    pub fn of(slug: &str) -> Kind {
        if slug.starts_with(crate::land::regenerate::SLUGS) {
            Kind::Generated
        } else if slug.starts_with(SAVES) {
            Kind::Saved
        } else {
            Kind::Worked
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slug_is_the_regenerators_a_saves_or_an_agents_by_its_prefix_alone() {
        for (slug, kind) in [
            ("app/task-page-approve-at-the-gate", Kind::Worked),
            ("tests/release-red-verify", Kind::Worked),
            ("dream/2026-12-01", Kind::Worked),
            ("refactor-review/2026-12-01", Kind::Worked),
            ("docs/owner-saves-explained", Kind::Worked),
            ("generated/a-file", Kind::Worked),
            ("generated/outputs-at-3b1875dd162f-c1572f6", Kind::Generated),
            ("docs/owner-save-660", Kind::Saved),
        ] {
            assert_eq!(Kind::of(slug), kind, "{slug}");
        }
    }
}
