//! What stands at a tip reached by merges of the default branch alone
//! ([TASKS](../../../../docs/workflow/TASKS.md#the-default-landing), "Merges of the default
//! branch"): the tests, the pictures and the assessment given at a commit A stand at the tip T
//! where every commit after A on T's first-parent line is a merge M of the default branch
//! ([`stood`]):
//!
//! 1. M has two parents and no more, the second a commit the default branch holds
//!    ([`of_default`]).
//! 2. M is git's own merge of the two (`git merge-tree`) but for the conflicts it settles by hand
//!    and the outputs of `[land] generators` ([`settling`]), which the regenerator makes again
//!    after the land. Any other path changed by hand is new work of the task's own, as a commit
//!    is.
//!
//! The approve stands over the same merges where every conflict they settle by hand is in a
//! document ([`document`], [`over`]). Past one settled anywhere else the task needs a reviewer's
//! approve of the settling, whatever its assessment named ([`super::needs`]), and no run.
//!
//! What the task wrote was judged at A, and what the default branch brought where it landed. How
//! the two work together is the release run's to prove, never a land's.

use super::{Settings, git_z, owns, short};
use crate::sweep::git::{ancestor, git, rev, stdout};
use std::path::Path;

/// How many paths a line names of those a merge settles or changes by hand.
const NAMED: usize = 5;

/// The mode of a regular file in a tree: no executable, symbolic link or submodule.
const REGULAR: &str = "100644";

/// The files that instruct agents wherever they lie, never a document here.
const INSTRUCTIONS: [&str; 3] = ["AGENTS.md", "CLAUDE.md", "RULES.md"];

/// The folder whose files are skills, agent instructions too, at any depth.
const SKILLS: &str = "skills";

/// The merges of the default branch an approve stands over ([`over`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Carried {
    /// The merges, newest first: the first is the branch's tip.
    pub merges: Vec<String>,
    /// The commit the approve names: the first parent of the oldest merge.
    pub approved: String,
    /// The documents whose conflicts the merges settle by hand, sorted; none where all are clean.
    pub settled: Vec<String>,
}

impl Carried {
    /// What the land says of it after naming the approve: the merges of the branch `default` it
    /// stands over, and the documents they settle by hand.
    pub fn said(&self, default: &str) -> String {
        let settled = if self.settled.is_empty() {
            String::new()
        } else {
            let documents = listed(&self.settled);
            format!(", settling conflicts in documents alone ({documents})")
        };
        format!(
            "naming {}, which stands over {} ({}){settled}",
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
pub(super) fn listed(paths: &[String]) -> String {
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

/// The commits whose tests, pictures and assessment stand at `tip` (the module's doc), newest
/// first, and what the newest merge over them that settles by hand a conflict no approve given
/// before it stands over settled ([`Settling::said`]): none past a merge that changes by hand a path that did not conflict, or one git
/// cannot read.
pub fn stood(dir: &Path, base: &str, fork: &str, tip: &str) -> (Vec<String>, Option<String>) {
    let (mut commits, mut unread) = (Vec::new(), None);
    for merge in line(dir, base, fork, tip).unwrap_or_default() {
        let Ok(settled) = settling(dir, &merge.id, &merge.ours, &merge.theirs) else {
            break;
        };
        unread = unread.or_else(|| settled.said(&merge.id));
        commits.push(merge.ours);
    }
    (commits, unread)
}

/// Those of [`below`] from which the owner's approve carries to `tip` by itself, newest first:
/// none past a merge settled or changed by hand, or one git cannot read.
pub fn standing(dir: &Path, base: &str, fork: &str, tip: &str) -> Vec<String> {
    (line(dir, base, fork, tip).unwrap_or_default().into_iter())
        .take_while(|merge| clean(dir, &merge.id, &merge.ours, &merge.theirs))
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
        settled.extend(by_hand(dir, &merge.id, &merge.ours, &merge.theirs).map_err(Some)?);
    }
    crate::order::sort_by(&mut settled, &Ord::cmp);
    settled.dedup();
    Ok(Carried {
        approved: line[at].ours.clone(),
        merges: line.into_iter().map(|merge| merge.id).collect(),
        settled,
    })
}

/// Whether the merge `id` of `theirs` into `ours` is clean: git's own, nothing in it by hand but
/// in the generators' outputs.
pub(crate) fn clean(dir: &Path, id: &str, ours: &str, theirs: &str) -> bool {
    settling(dir, id, ours, theirs).is_ok_and(|settled| settled.all.is_empty())
}

/// The conflicts a merge settles by hand, sorted.
struct Settling {
    all: Vec<String>,
    /// Those in no document ([`document`]), which its reviewer reads.
    unread: Vec<String>,
}

impl Settling {
    /// What a reviewer reads of the merge `id`; none where it settles nothing but documents.
    fn said(&self, id: &str) -> Option<String> {
        (!self.unread.is_empty()).then(|| {
            format!(
                "its merge {} settles by hand a conflict in {}: its reviewer reads that settling \
                 alone",
                short(id),
                listed(&self.unread)
            )
        })
    }
}

/// The lines (`FILE:LINE`) that still read as a conflict mark ([`marked`]) at `tip`, in the files
/// whose conflicts the merges of the default branch, at `base`, on its first-parent line settled by
/// hand, but the generators' outputs; else why git could not say.
pub fn marks(dir: &Path, base: &str, tip: &str) -> Result<Vec<String>, String> {
    let range = format!("{base}..{tip}");
    let args = ["log", "--first-parent", "--merges", "--format=%P", &range];
    let merges = stdout(dir, &args).ok_or_else(|| format!("git cannot read {}", short(tip)))?;
    let mut settled = Vec::new();
    for parents in merges.lines() {
        let parents: Vec<&str> = parents.split_whitespace().collect();
        if let Some((ours, theirs)) = of_default(dir, base, &parents) {
            settled.extend(merged(dir, ours, theirs)?.1);
        }
    }
    let generators = Settings::of(dir)?.generators;
    settled.retain(|path| !generators.iter().any(|made| owns(&made.outputs, path)));
    crate::order::sort_by(&mut settled, &Ord::cmp);
    settled.dedup();
    let mut found = Vec::new();
    for path in settled {
        // A path the tip holds no file at has no line to read.
        let Some(text) = stdout(dir, &["cat-file", "blob", &format!("{tip}:{path}")]) else {
            continue;
        };
        found.extend(
            (text.lines().enumerate())
                .filter(|(_, line)| marked(line))
                .map(|(at, _)| format!("{path}:{}", at + 1)),
        );
    }
    Ok(found)
}

/// Whether `line` is one git writes around a conflict: seven of a mark, alone or before a label.
fn marked(line: &str) -> bool {
    ["<<<<<<<", "|||||||", "=======", ">>>>>>>"]
        .iter()
        .filter_map(|mark| line.strip_prefix(mark))
        .any(|rest| rest.is_empty() || rest.starts_with(' '))
}

/// The documents whose conflicts the merge `id` of `theirs` into `ours` settles by hand; else why
/// an approve does not stand over it.
fn by_hand(dir: &Path, id: &str, ours: &str, theirs: &str) -> Result<Vec<String>, String> {
    let settled = settling(dir, id, ours, theirs)?;
    settled.said(id).map_or(Ok(settled.all), Err)
}

/// What the merge `id` of `theirs` into `ours` settles by hand, where it is git's own merge of the
/// two elsewhere, but for the outputs of the generators the checkout `dir` has committed
/// ([`Settings::of`]); else why nothing given before it stands.
fn settling(dir: &Path, id: &str, ours: &str, theirs: &str) -> Result<Settling, String> {
    let cannot = |why: String| format!("its merge {} cannot be read ({why})", short(id));
    let generators = Settings::of(dir).map_err(cannot)?.generators;
    let written = |path: &String| !generators.iter().any(|made| owns(&made.outputs, path));
    let (tree, mut settled) = merged(dir, ours, theirs).map_err(cannot)?;
    settled.retain(written);
    let regular = regular(dir, id, &settled).map_err(cannot)?;
    let unread: Vec<String> = (settled.iter())
        .filter(|path| !document(path) || !regular.contains(path))
        .cloned()
        .collect();
    let args = ["diff", "--name-only", "--no-renames", "-z", &tree, id];
    let mut changed = git_z(dir, &args).map_err(cannot)?;
    changed.retain(|path| written(path) && !settled.contains(path));
    if !changed.is_empty() {
        return Err(format!(
            "its merge {} changes {} where the two did not conflict",
            short(id),
            listed(&changed)
        ));
    }
    Ok(Settling {
        all: settled,
        unread,
    })
}

/// Whether `path` names a document whose conflict an executor settles unread: a Markdown file by
/// its extension that instructs no agent, so none under a `skills` folder and none named as a
/// guide or the rules ([`INSTRUCTIONS`]), where a wrong settling misleads every agent and no test
/// says so.
pub fn document(path: &str) -> bool {
    let path = Path::new(path);
    let markdown = path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("md"));
    let instructs = path
        .file_name()
        .is_some_and(|name| INSTRUCTIONS.iter().any(|guide| name == *guide))
        || path
            .parent()
            .is_some_and(|folder| folder.components().any(|part| part.as_os_str() == SKILLS));
    markdown && !instructs
}

/// Those of `paths` the commit `tip` holds as a regular file ([`REGULAR`]) in `dir`.
fn regular(dir: &Path, tip: &str, paths: &[String]) -> Result<Vec<String>, String> {
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    let mut args = vec!["ls-tree", "-z", tip, "--"];
    args.extend(paths.iter().map(String::as_str));
    // Each entry is `MODE TYPE OBJECT<TAB>PATH`.
    Ok((git_z(dir, &args)?.iter())
        .filter_map(|entry| entry.split_once('\t'))
        .filter(|(meta, _)| meta.split(' ').next() == Some(REGULAR))
        .map(|(_, path)| path.to_string())
        .collect())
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
