//! What stands at a tip reached by merges of the default branch alone
//! ([TASKS](../../../../docs/workflow/TASKS.md#the-default-landing), "Merges of the default
//! branch"): each stamp given at a commit A, the review and the assessment among them, stands at
//! the tip T where every commit after A on T's first-parent line is a merge M of the default
//! branch:
//!
//! 1. M has two parents and no more, the second a commit the default branch holds
//!    ([`of_default`]).
//! 2. M differs from git's own merge of the two (`git merge-tree`) in the paths that conflicted
//!    alone, whatever they are ([`settles`]). One that changes another path holds a change of the
//!    task's own, as a commit does.
//!
//! What the task wrote was judged at A, and what the default branch brought where it landed. How
//! the two work together is the release run's to prove, never a land's.

use super::{git_z, short};
use crate::sweep::git::{ancestor, git, rev, stdout};
use std::path::Path;

/// How many paths a line names of those a merge settles or changes.
const NAMED: usize = 5;

/// The merges of the default branch an approve stands over ([`over`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Carried {
    /// The merges, newest first: the first is the branch's tip.
    pub merges: Vec<String>,
    /// The commit the approve names: the first parent of the oldest merge.
    pub approved: String,
    /// The paths whose conflicts the merges settle, sorted; none where git merged them all alone.
    pub settled: Vec<String>,
}

impl Carried {
    /// What the land says of it after naming the approve: the merges of the branch `default` it
    /// stands over, and what they settle.
    pub fn said(&self, default: &str) -> String {
        let settled = if self.settled.is_empty() {
            "git's own".to_string()
        } else {
            format!("settling conflicts in {} alone", listed(&self.settled))
        };
        format!(
            "naming {}, which stands over {} ({}), {settled}",
            short(&self.approved),
            merges(self.merges.len(), default),
            (self.merges.iter().map(|merge| short(merge)))
                .collect::<Vec<_>>()
                .join(", ")
        )
    }
}

/// `n` merges of the branch `default`, in words.
pub fn merges(n: usize, default: &str) -> String {
    match n {
        1 => format!("1 merge of {default}"),
        n => format!("{n} merges of {default}"),
    }
}

/// `paths` as a line names them: the first few, and how many more.
fn listed(paths: &[String]) -> String {
    let mut said = paths
        .iter()
        .take(NAMED)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    if paths.len() > NAMED {
        said.push_str(&format!(" and {} more", paths.len() - NAMED));
    }
    said
}

/// A merge of the default branch on a tip's first-parent line ([`line`]).
struct Merge {
    id: String,
    /// Its first parent, on the task's side.
    ours: String,
    /// Its second, a commit the default branch holds.
    theirs: String,
}

/// The parents `parents` of a commit in `dir` as a merge of the default branch, at `base`, into
/// its first: two and no more, the second a commit the default branch holds, whatever the merge
/// settled and by whose hand. None for any other commit.
pub fn of_default<'a>(dir: &Path, base: &str, parents: &[&'a str]) -> Option<(&'a str, &'a str)> {
    let [ours, theirs] = parents[..] else {
        return None;
    };
    ancestor(dir, theirs, base).then_some((ours, theirs))
}

/// The merges of the default branch, at `base`, that end `tip`'s first-parent line past `fork`
/// (where the branch left the default branch), newest first, down to the first commit that is
/// none ([`of_default`]). None where git could not say.
fn line(dir: &Path, base: &str, fork: &str, tip: &str) -> Option<Vec<Merge>> {
    let exclude = format!("^{fork}");
    let line = stdout(
        dir,
        &["log", "--first-parent", "--format=%H %P", tip, &exclude],
    )?;
    let line: Vec<Vec<&str>> = (line.lines())
        .map(|commit| commit.split_whitespace().collect())
        .collect();
    let mut found = Vec::new();
    for (at, commit) in line.iter().enumerate() {
        let Some((ours, theirs)) = of_default(dir, base, commit.get(1..).unwrap_or_default())
        else {
            break;
        };
        // The first parent past the fork is the default branch's, none of the task's.
        if line.get(at + 1).and_then(|next| next.first()) != Some(&ours) {
            break;
        }
        found.push(Merge {
            id: commit[0].to_string(),
            ours: ours.to_string(),
            theirs: theirs.to_string(),
        });
    }
    Some(found)
}

/// The commits below `tip` in `dir` that only merges of the default branch, at `base`, came after
/// ([`of_default`]), newest first, whatever those merges change: each one's first parent, past
/// `fork` (where the branch left the default branch). None where git could not say.
pub fn below(dir: &Path, base: &str, fork: &str, tip: &str) -> Option<Vec<String>> {
    let line = line(dir, base, fork, tip)?;
    Some(line.into_iter().map(|merge| merge.ours).collect())
}

/// Those of [`below`] whose stamps stand at `tip` (the module's doc), newest first: none past a
/// merge that changes a path git merged alone, or one git cannot read.
pub fn standing(dir: &Path, base: &str, fork: &str, tip: &str) -> Vec<String> {
    (line(dir, base, fork, tip).unwrap_or_default().into_iter())
        .take_while(|merge| settles(dir, &merge.id, &merge.ours, &merge.theirs).is_ok())
        .map(|merge| merge.ours)
        .collect()
}

/// The default branch, at `base`, as it was before the merge that brought `tip` in (the first
/// parent of the oldest commit on its first-parent line that holds `tip`), so what stands at a
/// tip reads the same once it landed; `base` where it does not hold `tip`, or git could not say.
pub fn before(dir: &Path, base: &str, tip: &str) -> String {
    let landed = || {
        let range = format!("{tip}..{base}");
        let after = stdout(
            dir,
            &["rev-list", "--first-parent", "--ancestry-path", &range],
        )?;
        rev(dir, &format!("{}^1^{{commit}}", after.lines().last()?))
    };
    (ancestor(dir, tip, base).then(landed).flatten()).unwrap_or_else(|| base.to_string())
}

/// Whether an approve naming one of the commits `named` stands at `tip` in the checkout `dir`,
/// `base` the default branch's tip: the merges it stands over. Otherwise nothing where a commit
/// that is no merge of the default branch came after each commit named, the approve's ordinary
/// reading then; or why one of the merges keeps it from standing.
pub fn over(
    dir: &Path,
    base: &str,
    tip: &str,
    named: &[String],
) -> Result<Carried, Option<String>> {
    let mut line = line(dir, base, base, tip).ok_or(None)?;
    let at = (line.iter())
        .position(|merge| named.contains(&merge.ours))
        .ok_or(None)?;
    line.truncate(at + 1);
    let mut settled = Vec::new();
    for merge in &line {
        settled.extend(settles(dir, &merge.id, &merge.ours, &merge.theirs).map_err(Some)?);
    }
    crate::order::sort_by(&mut settled, &Ord::cmp);
    settled.dedup();
    Ok(Carried {
        approved: line[at].ours.clone(),
        merges: line.into_iter().map(|merge| merge.id).collect(),
        settled,
    })
}

/// The paths whose conflicts the merge `id` of `theirs` into `ours` settles, where it differs from
/// git's own merge of the two in those alone; else why it does not stand as a merge.
pub(crate) fn settles(
    dir: &Path,
    id: &str,
    ours: &str,
    theirs: &str,
) -> Result<Vec<String>, String> {
    let cannot = |why: String| {
        format!(
            "what its merge {} settles cannot be read ({why})",
            short(id)
        )
    };
    let (tree, conflicted) = merged(dir, ours, theirs).map_err(cannot)?;
    let args = ["diff", "--name-only", "--no-renames", "-z", &tree, id];
    let beside: Vec<String> = (git_z(dir, &args).map_err(cannot)?.into_iter())
        .filter(|path| !conflicted.contains(path))
        .collect();
    if beside.is_empty() {
        return Ok(conflicted);
    }
    Err(format!(
        "its merge {} changes {} where the two did not conflict",
        short(id),
        listed(&beside)
    ))
}

/// Git's own merge of `ours` and `theirs` in `dir`, nothing checked out: its tree, which holds
/// conflict markers where both changed a text and one side's version of any other conflict, and
/// the paths it leaves in conflict, sorted, each once.
fn merged(dir: &Path, ours: &str, theirs: &str) -> Result<(String, Vec<String>), String> {
    let args = [
        "merge-tree",
        "--write-tree",
        "--name-only",
        "-z",
        ours,
        theirs,
    ];
    let done = git(dir, &args).ok_or_else(|| format!("git cannot run in {}", dir.display()))?;
    // The tree, then each conflicted path, then an empty field before git's messages.
    let out = String::from_utf8_lossy(&done.stdout);
    let mut fields = out.split('\0');
    let tree = fields.next().unwrap_or_default().trim().to_string();
    let mut conflicted: Vec<String> = fields
        .take_while(|field| !field.is_empty())
        .map(str::to_string)
        .collect();
    crate::order::sort_by(&mut conflicted, &Ord::cmp);
    conflicted.dedup();
    // 0 is a clean merge and 1 one with conflicts, the tree written either way; a status that
    // disagrees with the paths listed is not one to go by.
    let read = match done.status.code() {
        Some(0) => conflicted.is_empty(),
        Some(1) => !conflicted.is_empty(),
        _ => false,
    };
    if !read || tree.is_empty() {
        let said = String::from_utf8_lossy(&done.stderr);
        let said = said.lines().find(|l| !l.trim().is_empty());
        return Err(format!(
            "git merge-tree: {}",
            said.map_or("its answer cannot be read", str::trim)
        ));
    }
    Ok((tree, conflicted))
}

#[cfg(test)]
mod tests;
