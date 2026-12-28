//! The closes of a task with no work of its own, by its executor or orchestrator, with no reviewer's
//! verdict: `just tasks done SLUG NOTE --covered-by OTHER`, a task whose work landed with another
//! task's branch, closed as covered by that landing ([`close`], [`Store::close_covered`], whose
//! module doc says why it is no approve), and `just tasks done SLUG NOTE --result POST`, a
//! top-level task that concluded with a result and no diff, closed as concluded by the post on its
//! thread that holds it ([`conclude`], [`Store::close_concluded`]). The board cannot see the
//! repository, so these read it first, from a checkout of it, as a move back to review does
//! (`crate::land::reopenable`): for a covered close, the commit `OTHER`'s landing names is on the
//! default branch; for either, `SLUG` has no work of its own the default branch lacks where the
//! board records its executors working ([`places`]): commits on its branches, at a worktree's HEAD
//! (a detached one too), or changes in a worktree no commit holds. Such work needs its own review
//! and land, so the close refuses, naming it. A task approved and not landed closes as covered only
//! by a landing that holds its approved tip ([`held_by`]). What the board records nothing of, it
//! cannot read: the closer checks that.

use crate::cli::Env;
use crate::land::{self, Settings};
use crate::orchestration::unlanded;
use crate::stamps::short;
use crate::sweep::git::{ancestor, git, rev, stdout};
use crate::sweep::trigger;
use crate::{Error, Store, Task};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// How many of a branch's own commits, or of a worktree's changed paths, a refusal names, the rest
/// counted.
const NAMED: usize = 5;

/// Where the board records an executor of a task working: a worktree's top folder and the branch
/// checked out there ("" when detached).
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    /// The executor's session.
    pub handle: String,
    pub worktree: String,
    pub branch: String,
}

/// The places the board records for `slug`'s executors: each executor launch of it (`tasks launch`,
/// `restore`), and the in-process binding of each session that executed it or a work subtask under
/// it ([`Store::ever_executed`]), where the beat hook keeps the checkout its last tool call ran in,
/// as `just tasks agents` shows it. A session that left keeps no binding to read.
pub fn places(store: &Store, slug: &str) -> Result<Vec<Place>, Error> {
    let mut places: Vec<Place> = (store.task_sessions(slug)?.into_iter())
        .filter(|launch| launch.role == "executor")
        .map(|launch| Place {
            handle: launch.handle,
            worktree: launch.worktree,
            branch: launch.branch,
        })
        .collect();
    let executed = store.ever_executed(slug)?;
    places.extend(
        (store.agent_bindings()?.into_iter())
            .filter(|(handle, bound)| {
                bound.in_process && !bound.worktree.is_empty() && executed.contains(handle)
            })
            .map(|(handle, bound)| Place {
                handle,
                worktree: bound.worktree,
                branch: bound.branch,
            }),
    );
    Ok(places)
}

/// `slug` closed by `handle` as covered by `other`'s landing, with `note`, once the repository `env`
/// runs in says the landing's commit is on its default branch and `slug` has no work of its own
/// there ([`no_work_of_its_own`]), and, of a task approved and not landed, that the landing holds
/// its approved tip ([`held_by`]). Refused, with nothing written, from outside a checkout of the
/// repository, as the board cannot tell any of it there.
pub fn close(
    store: &Store,
    env: Option<&Env>,
    slug: &str,
    other: &str,
    handle: &str,
    note: &str,
) -> Result<Task, Error> {
    let named = store.covering(other)?;
    let task = store.get(slug)?;
    let repository = Repository::of(env, || {
        Error::Refused(format!(
            "{slug} is closed as covered only from a checkout of its repository, which says \
             whether {other}'s landing is on the default branch and what {slug}'s own branch holds"
        ))
    })?;
    let default = &repository.default;
    let commit = rev(&repository.main, &format!("{named}^{{commit}}"))
        .filter(|commit| ancestor(&repository.main, commit, &repository.tip()))
        .ok_or_else(|| {
            Error::Refused(format!(
                "{other}'s landing names {named}, which {default} does not hold: {slug} is closed \
                 as covered only by a landing on {default}"
            ))
        })?;
    if unlanded(&task).is_some() {
        held_by(store, &repository, slug, other, &commit)?;
    }
    let closing = format!("a close as covered by {other}");
    no_work_of_its_own(store, &repository, &task, &closing)?;
    store.close_covered(slug, handle, other, &commit, note)
}

/// Refused unless `landing`, the commit of `other`'s on the default branch, holds the tip `slug`'s
/// standing approve is of: the first commit the approve names, never a later one where the
/// repository lacks it, or, where it names none, the tip of the branch named as the slug.
fn held_by(
    store: &Store,
    repository: &Repository,
    slug: &str,
    other: &str,
    landing: &str,
) -> Result<(), Error> {
    let (main, default) = (&repository.main, &repository.default);
    let thread = store.thread(slug)?;
    let named =
        crate::approved(&thread).and_then(|approve| land::named(&approve.text).into_iter().next());
    let tip = match named {
        Some(word) => rev(main, &format!("{word}^{{commit}}")).ok_or_else(|| {
            format!("{slug}'s approve is of {word}, a commit this repository no longer has")
        }),
        None => rev(main, &format!("refs/heads/{slug}")).ok_or_else(|| {
            format!("{slug}'s approve names no commit, and it has no branch {slug}")
        }),
    }
    .map_err(|why| {
        Error::Refused(format!(
            "{why}: nothing says its approved tip is on {default}"
        ))
    })?;
    if ancestor(main, &tip, landing) {
        return Ok(());
    }
    let approved = short(&tip);
    Err(Error::Refused(if ancestor(main, &tip, &repository.tip()) {
        format!(
            "{slug}'s approved tip {approved} is on {default}, but not in {other}'s landing at \
                 {}: name the task whose landing holds it",
            short(landing)
        )
    } else {
        format!(
            "{slug}'s approved tip {approved} is not in {default}'s history: it has not landed, or \
             only a squash took it there, which no close as covered by {other} can tell"
        )
    }))
}

/// `slug`, top-level, closed by `handle` as concluded by `post`, the post on its thread that holds
/// its result, with `note`, once the repository `env` runs in says it has no work of its own
/// ([`no_work_of_its_own`]): a task with a diff is reviewed and landed, never concluded. A subtask
/// is refused before the repository is read, as its executor's `done` closes it into its parent.
/// Refused, with nothing written, from outside a checkout of the repository; the board checks the
/// roles, the status and the post ([`Store::close_concluded`]).
pub fn conclude(
    store: &Store,
    env: Option<&Env>,
    slug: &str,
    post: i64,
    handle: &str,
    note: &str,
) -> Result<Task, Error> {
    let task = store.get(slug)?;
    if task.parent.is_some() {
        return Err(crate::store::subtask_refusal(&store.board_command(), slug));
    }
    let repository = Repository::of(env, || {
        Error::Refused(format!(
            "{slug} is closed as concluded only from a checkout of its repository, which says \
             what {slug}'s own branch holds"
        ))
    })?;
    no_work_of_its_own(store, &repository, &task, "a close as concluded")?;
    store.close_concluded(slug, handle, post, note)
}

/// The repository a close reads: its common dir, its main checkout and the default branch there.
struct Repository {
    common: PathBuf,
    main: PathBuf,
    default: String,
}

impl Repository {
    /// The repository `env` runs in; `unknown` outside a checkout of one, and what its project
    /// file says is wrong where the default branch cannot be read from it.
    fn of(env: Option<&Env>, unknown: impl Fn() -> Error) -> Result<Repository, Error> {
        let common = env
            .and_then(|env| crate::git::common_dir(&env.cwd).ok())
            .ok_or_else(&unknown)?;
        let main = trigger::main_checkout(&common).ok_or_else(&unknown)?;
        let main = main.to_path_buf();
        let default = Settings::of(&main).map_err(Error::Refused)?.default_branch;
        Ok(Repository {
            common,
            main,
            default,
        })
    }

    /// The default branch's ref.
    fn tip(&self) -> String {
        format!("refs/heads/{}", self.default)
    }
}

/// Refused, naming what it found, while `task` has work of its own the repository's default branch
/// lacks where the board records its executors working ([`places`]): a commit on the branch named
/// as its slug, on its own branch or on one recorded for an executor, at the HEAD of a linked
/// worktree of theirs (a detached one too), or a change in such a worktree that no commit holds.
/// That work needs its own review and land, not `closing` (what the refusal calls the close).
fn no_work_of_its_own(
    store: &Store,
    repository: &Repository,
    task: &Task,
    closing: &str,
) -> Result<(), Error> {
    let (slug, main, default) = (&task.slug, &repository.main, &repository.default);
    let tip = repository.tip();
    let places = places(store, slug)?;
    let own = |what: String| {
        Error::Refused(format!(
            "{what}: that work needs its own review and land, not {closing}"
        ))
    };
    let mut branches = vec![slug.clone()];
    for branch in task.branch.iter().chain(places.iter().map(|p| &p.branch)) {
        if !branch.is_empty() && !branches.contains(branch) {
            branches.push(branch.clone());
        }
    }
    for branch in &branches {
        let reference = format!("refs/heads/{branch}");
        if rev(main, &reference).is_none() {
            continue;
        }
        let commits = commits(main, &tip, &reference).map_err(Error::Refused)?;
        if !commits.is_empty() {
            return Err(own(format!(
                "{slug} has a branch of its own, {branch}, with {} {default} does not hold ({})",
                counted(commits.len(), "commit"),
                listed(&commits)
            )));
        }
    }
    let common = (repository.common.canonicalize()).unwrap_or_else(|_| repository.common.clone());
    let mut seen = BTreeSet::new();
    for place in &places {
        let worktree = Path::new(&place.worktree);
        let ours = crate::git::linked(worktree)
            && crate::git::checkout_common_dir(worktree).as_ref() == Some(&common);
        if !ours || !seen.insert(place.worktree.as_str()) {
            continue;
        }
        let at = format!(
            "{slug}'s executor {} works in {}",
            place.handle, place.worktree
        );
        let commits = commits(worktree, &tip, "HEAD").map_err(Error::Refused)?;
        if !commits.is_empty() {
            let on = stdout(worktree, &["symbolic-ref", "--quiet", "--short", "HEAD"])
                .map(|branch| branch.trim().to_string())
                .filter(|branch| !branch.is_empty())
                .unwrap_or_else(|| "a detached HEAD".to_string());
            return Err(own(format!(
                "{at}, on {on}, with {} {default} does not hold ({})",
                counted(commits.len(), "commit"),
                listed(&commits)
            )));
        }
        let changed = uncommitted(worktree).map_err(Error::Refused)?;
        if !changed.is_empty() {
            return Err(Error::Refused(format!(
                "{at}, which holds changes no commit has ({}: {}): commit them for their own \
                 review and land, or drop them, before {closing}",
                counted(changed.len(), "path"),
                listed(&changed)
            )));
        }
    }
    Ok(())
}

/// The commits of `reference` that `tip` (the default branch) does not hold, read in `dir`, oldest
/// first, each as its short hash and subject. A log git cannot give is the line saying so, never
/// taken for none.
fn commits(dir: &Path, tip: &str, reference: &str) -> Result<Vec<String>, String> {
    let range = format!("{tip}..{reference}");
    let args = ["log", "--reverse", "--format=%h %s", &range, "--"];
    let done = git(dir, &args)
        .filter(|done| done.status.success())
        .ok_or_else(|| format!("git {} failed in {}", args.join(" "), dir.display()))?;
    Ok(lines(&String::from_utf8_lossy(&done.stdout)))
}

/// The paths worktree `dir` holds changes of that no commit has: tracked changes and untracked
/// files git does not ignore, read without refreshing its index, which another agent may be
/// writing. A status git cannot give is the line saying so.
fn uncommitted(dir: &Path) -> Result<Vec<String>, String> {
    let args = ["status", "--porcelain", "--untracked-files=normal"];
    let text = stdout(dir, &args)
        .ok_or_else(|| format!("git {} failed in {}", args.join(" "), dir.display()))?;
    Ok(lines(&text)
        .iter()
        .map(|line| line.get(3..).unwrap_or(line).to_string())
        .collect())
}

fn lines(text: &str) -> Vec<String> {
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(String::from)
        .collect()
}

/// `n` `what`s, in words: "1 commit", "2 commits".
fn counted(n: usize, what: &str) -> String {
    if n == 1 {
        format!("1 {what}")
    } else {
        format!("{n} {what}s")
    }
}

/// The first [`NAMED`] of `items`, and how many more.
fn listed(items: &[String]) -> String {
    let mut said: Vec<&str> = items.iter().take(NAMED).map(String::as_str).collect();
    let more = items.len().saturating_sub(NAMED);
    let rest = format!("and {more} more");
    if more > 0 {
        said.push(&rest);
    }
    said.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_names_five_and_counts_the_rest() {
        let items: Vec<String> = (1..=7).map(|n| format!("c{n}")).collect();
        assert_eq!(listed(&items[..1]), "c1");
        assert_eq!(listed(&items[..5]), "c1, c2, c3, c4, c5");
        assert_eq!(listed(&items), "c1, c2, c3, c4, c5, and 2 more");
        assert_eq!(counted(1, "commit"), "1 commit");
        assert_eq!(counted(7, "path"), "7 paths");
    }
}
