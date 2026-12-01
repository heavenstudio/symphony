//! A card the owner closed keeps the words they closed (docs/workflow/REVIEW.md, "Versions and
//! waiting decisions"): `symphony-status --lint` refuses a checkout whose card says other words than
//! the ones its closing line was given on.
//!
//! A card is closed when the latest of the owner's verdicts under it approves or dismisses it
//! ([`closing`]); its words are its line and the body above its first dated line ([`words`]), never
//! the lines said under it, so a reply, a tidy's `[r]` and the owner's own save change none. The
//! words the owner closed are those of the copy they read: the copy of the commit before the
//! first commit of the branch holding the closing line, or, for a line the default branch holds,
//! the newest copy of it the checkout merged, so a change main made itself is main's and never
//! refuses the checkout. A branch's page draws a posted card as its branch
//! posted it, so a verdict saved into a worktree whose agent is rewriting the card is on the
//! committed words, and a draft's on its own. The checkout's files are the tip, on top of its
//! HEAD commit, so an uncommitted rewrite the owner's verdict met is refused before it is
//! committed, and a later commit that puts the closed words back passes. Cards are matched by
//! name across the pages that changed, so a card moved unchanged passes.
//!
//! Only what the checkout added to the default branch is judged: the commits HEAD has that the
//! default branch lacks, and the files. A checkout on the default branch judges its uncommitted
//! edits alone, and one with no fork from it (no default branch, no repository) none. The lint is
//! in no save path, so the owner's verdict never waits for it.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;

use symphony_docs::syntax;

use crate::branches::{blobs, git};
use crate::project::Project;
use crate::register::{Decision, Entry, State, Who, parse_decisions, unseen_reply};
use crate::text::{read_text, splitlines};

/// The name the checkout's files go by in a [`Walk`]: the tip, on top of HEAD.
const FILES: &str = "the checkout's files";

/// One card whose words are not the ones its owner's closing line was given on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Changed {
    /// The page holding the card at the tip, project-relative.
    pub file: String,
    /// Its 1-based line there.
    pub line: usize,
    pub slug: String,
    /// The owner's line that closed it, as written: `[2026-11-11 10:00] owner · approved`.
    pub closed: String,
    /// The commit whose copy holds the words the owner closed, and the page holding it there.
    pub words_at: (String, String),
}

impl Changed {
    /// The lint's line for it: where, what and what to do instead.
    pub fn line(&self) -> String {
        let (commit, page) = &self.words_at;
        let commit = commit.get(..12).unwrap_or(commit);
        format!(
            "{}:{}: card {} says other words than the owner closed ({}); put back the words of {commit}:{page} and say the change as an agent line on it, or in a new card",
            self.file, self.line, self.slug, self.closed
        )
    }
}

/// A card's words: its line's text and the body above its first dated line (or `↳` answer),
/// each line trimmed, blank and hidden lines left out.
pub(crate) fn words(card: &Decision) -> Vec<String> {
    let body = card
        .raw
        .iter()
        .take_while(|line| {
            syntax::entry_line(line).is_none() && !line.trim_start().starts_with('↳')
        })
        .filter(|line| unseen_reply(line).is_none())
        .map(|line| line.trim().to_string())
        .filter(|line| !line.is_empty());
    std::iter::once(card.text.trim().to_string())
        .chain(body)
        .collect()
}

/// The owner's line that closes `card`: the latest of the owner's verdicts under it, when it
/// approves or dismisses. A later question, rejection or reset to pending reopens it; a message
/// with no verdict leaves it closed.
pub(crate) fn closing(card: &Decision) -> Option<Entry> {
    let last = card.entries().into_iter().rev().find(|entry| {
        entry.who == Who::Owner && entry.verdict.as_deref().and_then(State::parse).is_some()
    })?;
    let state = last.verdict.as_deref().and_then(State::parse)?;
    matches!(state, State::Approved | State::Dismissed).then_some(last)
}

/// A page's cards by name, each with the page holding it: the first of a name wins.
type Cards = HashMap<String, (String, Decision)>;

/// The history a checkout added to the default branch: the commits in order, parents before
/// children, the checkout's files last ([`FILES`], on top of HEAD), each with its parents, and the
/// cards of the pages that changed at each of them and their parents.
#[derive(Default)]
pub(crate) struct Walk {
    pub(crate) order: Vec<(String, Vec<String>)>,
    pub(crate) cards: HashMap<String, Cards>,
}

impl Walk {
    /// The copy of `slug` at `commit`, with the page holding it; none where it is not among the
    /// pages read.
    fn copy(&self, commit: &str, slug: &str) -> Option<&(String, Decision)> {
        self.cards.get(commit)?.get(slug)
    }

    /// The cards of the tip whose words are not the ones their closing line was given on.
    pub(crate) fn changed(&self) -> Vec<Changed> {
        let Some((tip, _)) = self.order.last() else {
            return Vec::new();
        };
        let Some(cards) = self.cards.get(tip) else {
            return Vec::new();
        };
        let mut found: Vec<Changed> = cards
            .iter()
            .filter_map(|(slug, (file, card))| {
                let line = closing(card)?;
                let (at, closed) = self.closed_words(slug, &line)?;
                (closed != words(card)).then(|| Changed {
                    file: file.clone(),
                    line: card.line,
                    slug: slug.clone(),
                    closed: said(&line),
                    words_at: at,
                })
            })
            .collect();
        symphony_board::order::sort_by(&mut found, &|a, b| {
            (&a.file, a.line).cmp(&(&b.file, b.line))
        });
        found
    }

    /// The words the owner's `line` closed on the card `slug`, with the commit and the page whose
    /// copy holds them. Where the default branch holds the line, they are its newest copy the
    /// checkout holds (the default-branch parent the checkout merged last, else where it forked):
    /// the tip is read against main as main is, so main's own later change is main's, never the
    /// checkout's. Otherwise the checkout gave it: at its first commit holding the line, the first
    /// parent's copy (the posted copy the owner read), else its own (a draft the owner closed).
    fn closed_words(&self, slug: &str, line: &Entry) -> Option<((String, String), Vec<String>)> {
        let holds = |copy: &&(String, Decision)| copy.1.entries().contains(line);
        let range: HashSet<&str> = self.order.iter().map(|(c, _)| c.as_str()).collect();
        let mains = self
            .order
            .iter()
            .rev()
            .flat_map(|(_, parents)| parents)
            .find(|p| !range.contains(p.as_str()) && self.copy(p, slug).filter(holds).is_some());
        let from = match mains {
            Some(main) => main,
            None => {
                let (first, parents) = self
                    .order
                    .iter()
                    .find(|(commit, _)| self.copy(commit, slug).filter(holds).is_some())?;
                (parents.first())
                    .filter(|parent| self.copy(parent, slug).is_some())
                    .unwrap_or(first)
            }
        };
        let (page, card) = self.copy(from, slug)?;
        Some(((from.clone(), page.clone()), words(card)))
    }
}

/// The owner's line as the lint names it: its stamp, who and its verdict.
fn said(line: &Entry) -> String {
    let stamp = line
        .ts
        .as_deref()
        .map(|ts| format!("[{ts}] "))
        .unwrap_or_default();
    let verdict = line.verdict.as_deref().unwrap_or_default();
    format!("{stamp}{} · {verdict}", line.name)
}

/// The cards of the checkout at `root` whose words are not the ones the owner closed: the lint's
/// check. Empty when the checkout has no fork from the default branch; an error when git could
/// not say what it added.
pub fn changed(root: &Path) -> Result<Vec<Changed>, String> {
    Ok(walk(root)?.map(|walk| walk.changed()).unwrap_or_default())
}

/// The [`Walk`] of the checkout at `root`, none with no fork from the default branch.
fn walk(root: &Path) -> Result<Option<Walk>, String> {
    let project = Project::of(root);
    let main = format!("refs/heads/{}", project.default_branch);
    let Some(base) = git(root, &["merge-base", &main, "HEAD"]) else {
        return Ok(None);
    };
    let base = base.trim();
    let failed = |what: &str| format!("git could not say {what}");
    let folders = project.pathspecs();
    let mut args = vec!["diff", "--name-only", "--no-renames", base, "--"];
    args.extend(folders.iter().map(String::as_str));
    let pages: BTreeSet<String> = git(root, &args)
        .ok_or_else(|| failed("which pages the checkout changed"))?
        .lines()
        .filter(|name| project.is_page(name))
        .map(str::to_string)
        .collect();
    if pages.is_empty() {
        return Ok(None);
    }
    let listed = git(
        root,
        &[
            "rev-list",
            "--topo-order",
            "--reverse",
            "--parents",
            "HEAD",
            "--not",
            &main,
            &format!("--remotes=*/{}", project.default_branch),
        ],
    )
    .ok_or_else(|| failed("which commits the checkout added"))?;
    let head = git(root, &["rev-parse", "HEAD"])
        .ok_or_else(|| failed("the checkout's HEAD"))?
        .trim()
        .to_string();
    let mut order: Vec<(String, Vec<String>)> = listed
        .lines()
        .filter_map(|line| {
            let mut ids = line.split_whitespace().map(str::to_string);
            Some((ids.next()?, ids.collect()))
        })
        .collect();
    order.push((FILES.to_string(), vec![head]));
    let commits: BTreeSet<&String> = order
        .iter()
        .flat_map(|(commit, parents)| std::iter::once(commit).chain(parents))
        .filter(|commit| *commit != FILES)
        .collect();
    let specs: Vec<String> = commits
        .iter()
        .flat_map(|commit| pages.iter().map(move |page| format!("{commit}:{page}")))
        .collect();
    let texts = blobs(root, &specs).ok_or_else(|| failed("what the pages held"))?;
    let mut parsed: HashMap<String, Vec<Decision>> = HashMap::new();
    let mut cards: HashMap<String, Cards> = HashMap::new();
    let mut texts = texts.into_iter();
    for commit in commits {
        let at = cards.entry(commit.clone()).or_default();
        for page in &pages {
            let text = texts.next().unwrap_or_default();
            add(at, page, &text, &mut parsed);
        }
    }
    let at = cards.entry(FILES.to_string()).or_default();
    for page in &pages {
        let text = read_text(&root.join(page)).unwrap_or_default();
        add(at, page, &text, &mut parsed);
    }
    Ok(Some(Walk { order, cards }))
}

/// Adds the cards of `text`, the page `page`, to `at`, a name already there kept: a page's text is
/// parsed once however many commits hold it.
fn add(at: &mut Cards, page: &str, text: &str, parsed: &mut HashMap<String, Vec<Decision>>) {
    if text.is_empty() {
        return;
    }
    let cards = parsed
        .entry(text.to_string())
        .or_insert_with(|| parse_decisions(&splitlines(text)));
    for card in cards.iter() {
        at.entry(card.slug.clone())
            .or_insert_with(|| (page.to_string(), card.clone()));
    }
}

#[cfg(test)]
#[path = "closed_words_tests.rs"]
mod tests;
