//! A task's landing line: the verdict a landing closes its task with, `landed SLUG on DEFAULT at
//! SHA`, written by [`landed_line`] alone and read back by [`LandingLine`] alone, so a change to its
//! words is made here once and no reader is left behind. Each land writes it and says after it what
//! is its own: the land here (`crate::land`) how the task was found ready, a delivered head
//! (`crate::land::delivery`) its pull request, a workflow's (`crate::land::adapter`) `, by its
//! workflow (ID)`. A consuming project's own land, through [`super::Store::landed`], writes its own
//! line, which may say more after the commit (`landed BRANCH on main at SHA; stamps counted: …`).
//!
//! Every reader of a landed task goes through [`landing`], the commit the thread's last verdict
//! names when it is a landing's line; a land run again asks whether the line is of its task, on its
//! default branch or at its merge ([`LandingLine::of`], [`LandingLine::on`], [`LandingLine::at`]).
//! What counts landings by their verdicts reads [`LANDED`] (`crate::reports::LANDED`, which the
//! release candidate reads too). One reader is in SQL and changes with the words by hand: the
//! board's read of the landings posted on a thread (`Store::landings_posted`), which matches
//! `landed SLUG on main`.

use super::Message;

/// What starts every landing's line.
pub(crate) const LANDED: &str = "landed ";

/// How a landing line of `slug` on `default` starts, before its commit: `landed SLUG on DEFAULT`,
/// and with an empty `default` how one of `slug` on any branch does.
fn start(slug: &str, default: &str) -> String {
    format!("{LANDED}{slug} on {default}")
}

/// The landing line of `slug`, landed on `default` at `merge`: `landed SLUG on DEFAULT at SHA`, the
/// commit shortened to its first 12 characters. What a land says after it is its own.
pub(crate) fn landed_line(slug: &str, default: &str, merge: &str) -> String {
    format!(
        "{} at {}",
        start(slug, default),
        &merge[..merge.len().min(12)]
    )
}

/// A line read as a landing's ([`landed_line`]): one that starts [`LANDED`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LandingLine<'a>(&'a str);

impl<'a> LandingLine<'a> {
    /// `text` as a landing's line; none when it does not start as one.
    pub(crate) fn read(text: &'a str) -> Option<Self> {
        text.starts_with(LANDED).then_some(Self(text))
    }

    /// Whether it is `slug`'s, on whichever branch: `landed SLUG on `.
    pub(crate) fn of(self, slug: &str) -> bool {
        self.on(slug, "")
    }

    /// Whether it is `slug`'s on `default`: it starts `landed SLUG on DEFAULT`.
    pub(crate) fn on(self, slug: &str, default: &str) -> bool {
        self.0.starts_with(&start(slug, default))
    }

    /// Whether it is the line `slug`'s landing on `default` at `merge` writes
    /// ([`landed_line`]), whatever it says after.
    pub(crate) fn at(self, slug: &str, default: &str, merge: &str) -> bool {
        self.0.starts_with(&landed_line(slug, default, merge))
    }

    /// The commit it names: the first its first line names after its first ` at `.
    pub(crate) fn commit(self) -> Option<&'a str> {
        let first = self.0[LANDED.len()..].lines().next()?;
        let (_, at) = first.split_once(" at ")?;
        crate::land::named(at).first().copied()
    }
}

/// The commit a landing's line on `thread` names: the thread's last verdict, when it starts
/// `landed `, and the first commit its first line names after its first ` at `. The Symphony's land
/// writes `landed SLUG on DEFAULT at SHA`; a consuming project's own, through
/// [`super::Store::landed`], may say more after the commit (`landed BRANCH on main at SHA; stamps
/// counted: …`).
pub fn landing(thread: &[Message]) -> Option<&str> {
    let last = thread.iter().rev().find(|m| m.kind == "verdict")?;
    LandingLine::read(&last.text)?.commit()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn verdict(text: &str) -> Message {
        Message {
            id: 1,
            slug: "a/b".into(),
            sender: "lander".into(),
            recipient: None,
            kind: "verdict".into(),
            text: text.into(),
            ts: 1.0,
        }
    }

    fn said(kind: &str, text: &str) -> Message {
        Message {
            kind: kind.into(),
            ..verdict(text)
        }
    }

    #[test]
    fn a_landing_names_the_commit_after_its_at() {
        for (text, commit) in [
            (
                "landed a/b on main at 3e0c66192471; pushed to origin",
                "3e0c66192471",
            ),
            ("landed a/b on trunk at 3e0c661", "3e0c661"),
            // A consuming project's own land, through `Store::landed`: its branch, which may look
            // like a commit, and the stamps it counted after the commit.
            (
                "landed review/abc1234 on main at 0e97e33aa123; stamps counted: certificate, \
                 nightly, dependency",
                "0e97e33aa123",
            ),
            (
                "landed a/b on main at 3e0c66192471, finishing a land interrupted after its merge",
                "3e0c66192471",
            ),
            (
                "landed a/b on main at 3e0c66192471\nmore at 1234567",
                "3e0c66192471",
            ),
        ] {
            assert_eq!(landing(&[verdict(text)]), Some(commit), "{text}");
        }
    }

    #[test]
    fn only_a_landing_that_is_the_last_verdict_names_one() {
        for text in [
            "landed a/b on main",
            "landed a/b on main at nothing",
            "approve: 3e0c66192471",
            "done: landed at 3e0c66192471",
            "covered by c/d, whose landing at 3e0c66192471 holds its work; closed by x: y",
        ] {
            assert_eq!(landing(&[verdict(text)]), None, "{text}");
        }
        let landed = verdict("landed a/b on main at 3e0c661");
        // A verdict after the landing is the last; a post or a system line is no verdict.
        assert_eq!(landing(&[landed.clone(), verdict("changes: again")]), None);
        assert_eq!(
            landing(&[
                landed,
                said("msg", "landed x on main at 1234567"),
                said("system", "x moved it done → review"),
            ]),
            Some("3e0c661")
        );
        assert_eq!(landing(&[]), None);
    }

    #[test]
    fn the_line_names_the_task_the_branch_and_the_commit_shortened_to_twelve() {
        let sha = "3e0c66192471f00dfeed5eed0123456789abcdef";
        assert_eq!(
            landed_line("tools/lamp", "main", sha),
            "landed tools/lamp on main at 3e0c66192471"
        );
        // A commit already short, or none (a receipt that names none), is kept whole.
        assert_eq!(
            landed_line("a/b", "trunk", "3e0c661"),
            "landed a/b on trunk at 3e0c661"
        );
        assert_eq!(landed_line("a/b", "main", ""), "landed a/b on main at ");
    }

    #[test]
    fn the_line_written_reads_back_as_its_tasks_on_its_branch_at_its_commit() {
        let sha = "3e0c66192471f00dfeed5eed0123456789abcdef";
        for line in [
            landed_line("tools/lamp", "main", sha),
            format!(
                "{}, by its workflow (tools/lamp@5)",
                landed_line("tools/lamp", "main", sha)
            ),
            format!(
                "{}; pushed to origin",
                landed_line("tools/lamp", "main", sha)
            ),
        ] {
            let read = LandingLine::read(&line).expect(&line);
            assert!(read.of("tools/lamp"), "{line}");
            assert!(read.on("tools/lamp", "main"), "{line}");
            assert!(read.at("tools/lamp", "main", sha), "{line}");
            assert!(read.at("tools/lamp", "main", "3e0c66192471"), "{line}");
            assert_eq!(read.commit(), Some("3e0c66192471"), "{line}");
        }
    }

    #[test]
    fn a_line_of_another_task_branch_or_commit_is_not_this_ones() {
        let line = landed_line("tools/lamp", "main", "3e0c66192471");
        let read = LandingLine::read(&line).expect("a landing line");
        // A slug that only starts the same, or one the line's slug starts.
        for slug in ["tools/lamp-post", "tools", "tools/lam", "review/lamp"] {
            assert!(!read.of(slug), "{slug}");
            assert!(!read.on(slug, "main"), "{slug}");
        }
        assert!(!read.on("tools/lamp", "trunk"));
        assert!(!read.at("tools/lamp", "trunk", "3e0c66192471"));
        assert!(!read.at("tools/lamp", "main", "0e97e33aa123"));
        // As the readers took it before: a branch is matched by how the line starts, so one that
        // starts with the default's name is read as on it.
        let longer = landed_line("tools/lamp", "mainline", "3e0c66192471");
        assert!(LandingLine::read(&longer).is_some_and(|read| read.on("tools/lamp", "main")));
    }

    #[test]
    fn only_a_line_starting_landed_is_read_and_its_commit_comes_after_its_landed() {
        for text in [
            "",
            "landed",
            "Landed a/b on main at 3e0c661",
            " landed a/b on main at 3e0c661",
            "approve: landed a/b on main at 3e0c661",
            "land a/b: landed a/b on main at 3e0c661",
        ] {
            assert_eq!(LandingLine::read(text), None, "{text:?}");
        }
        // The ` at ` searched for is the one after `landed `: the space ending the word does not
        // start it.
        for text in [
            "landed at 3e0c661",
            "landed ",
            "landed \nat 3e0c661 at 1234567",
        ] {
            let read = LandingLine::read(text).expect(text);
            assert_eq!(read.commit(), None, "{text:?}");
            assert!(!read.of("a/b"), "{text:?}");
        }
        assert_eq!(
            LandingLine::read("landed x at 3e0c661 on main").and_then(LandingLine::commit),
            Some("3e0c661")
        );
    }
}
