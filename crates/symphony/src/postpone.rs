//! The owner's queue order, kept outside the design documents. It is the board's one order
//! ([`OWNER`]'s, across all devices): a person a board named postpones only a card they decide, and
//! is shown their cards of it ([`crate::owners::theirs`]). The file keeps identities separate for
//! future callers.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use symphony_api::Card;

use crate::plugins::Plugins;
use crate::{Doc, Group, ReviewError, Who};

/// The order's file, in the project's artifacts folder.
pub const FILE: &str = "review-order/postponed.json";

/// Where the order of the project at `root` is kept: [`FILE`] in its artifacts folder.
pub fn order_file(root: &Path) -> PathBuf {
    root.join(crate::project::Project::of(root).artifact(FILE))
}
pub const OWNER: &str = "owner";
pub const DAYS: u64 = 3;
const LIFETIME: u64 = DAYS * 86_400;

#[derive(Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Order {
    owners: BTreeMap<String, BTreeMap<String, Entry>>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Entry {
    path: String,
    group: String,
    owner_lines: Vec<String>,
    until: u64,
    position: u64,
    remaining: BTreeSet<String>,
}

fn problem(path: &Path, error: impl std::fmt::Display) -> ReviewError {
    ReviewError(format!("{}: {error}", path.display()))
}

/// Read and atomically replace the shared state under a file lock, including across preview
/// processes. A malformed file is reported, never reset.
fn update<T>(root: &Path, change: impl FnOnce(&mut Order) -> T) -> Result<(T, bool), ReviewError> {
    let path = order_file(root);
    let dir = path.parent().expect("the state has a parent");
    fs::create_dir_all(dir).map_err(|e| problem(dir, e))?;
    let lock_path = dir.join("lock");
    let held = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&lock_path)
        .map_err(|e| problem(&lock_path, e))?;
    #[expect(
        clippy::disallowed_methods,
        reason = "a waiter-only holder (symphony_board::sys::file_lock): every taker of this lock blocks on it, so a copy a child keeps for a moment delays one and refuses none"
    )]
    held.lock().map_err(|e| problem(&lock_path, e))?;
    let mut order: Order = match fs::read(&path) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| problem(&path, e))?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Order::default(),
        Err(e) => return Err(problem(&path, e)),
    };
    let before = order.clone();
    let result = change(&mut order);
    order.owners.retain(|_, entries| !entries.is_empty());
    let changed = order != before;
    if changed {
        let next = dir.join(format!("postponed.{}.tmp", std::process::id()));
        let bytes = serde_json::to_vec(&order).expect("queue order serializes");
        fs::write(&next, bytes).map_err(|e| problem(&next, e))?;
        fs::rename(&next, &path).map_err(|e| problem(&path, e))?;
    }
    Ok((result, changed))
}

/// Branch proposals with the same slug are independent. Keep existing main preference keys.
pub(crate) fn key(path: &str, slug: &str) -> String {
    if path.starts_with('@') {
        format!("{path}#{slug}")
    } else {
        slug.into()
    }
}

/// Immutable decision metadata and triage order kept by the app's document watcher.
#[derive(Clone, Default)]
pub struct View {
    cards: BTreeMap<String, Entry>,
    waiting: Vec<Card>,
}

impl View {
    pub(crate) fn new(plugins: &Plugins, docs: &[Doc], waiting: &[Card]) -> Self {
        Self {
            cards: eligible(docs, plugins),
            waiting: waiting.to_vec(),
        }
    }

    /// An inherited card on a branch still uses main's active decision and preference entry.
    pub(crate) fn path_for(&self, path: &str, slug: &str) -> Option<&str> {
        self.cards
            .get(&key(path, slug))
            .filter(|entry| entry.path == path)
            .or_else(|| {
                self.cards
                    .get(slug)
                    .filter(|entry| entry.path == crate::dashboard::document_path(path))
            })
            .map(|entry| entry.path.as_str())
    }

    pub fn act(
        &self,
        root: &Path,
        owner: &str,
        path: &str,
        slug: &str,
        action: &str,
        now: u64,
    ) -> Result<bool, ReviewError> {
        act_with_cards(root, owner, path, slug, action, now, || {
            Ok(Cards::Shown(&self.cards))
        })
    }

    pub fn waiting(&self, root: &Path, owner: &str, now: u64) -> Result<Vec<Card>, ReviewError> {
        let mut waiting = self.waiting.clone();
        let positions = apply_cards(root, owner, &self.cards, &mut waiting, now)?;
        // Group-local slots are useful to callers of apply, but the mixed queue combines
        // groups. Restore the owner's global Later order before interleaving categories.
        symphony_board::order::sort_by_key(&mut waiting, &|card| {
            positions.get(&key(&card.doc, &card.slug)).copied()
        });
        Ok(mixed(waiting))
    }
}

/// The queue's order. The cards that wait on no other (the roots) take turns by document folder,
/// oldest first within each; postponed ones keep their preference order after the rest, and
/// timestamp ties retain triage order. At a root's turn comes its group, every card joined to it
/// by what one waits on ([`Card::after`]), whatever its folder or time: the group's roots in their
/// turn, so two that one card waits on are listed together, each followed by the cards it is the
/// last of theirs to come before, a chain depth first and cards under one card in the order above.
/// A card no root leads to, which only a cycle makes and the server's edges carry none, comes last.
pub(crate) fn mixed(mut waiting: Vec<Card>) -> Vec<Card> {
    symphony_board::order::sort_by(&mut waiting, &|a, b| {
        a.postponed.cmp(&b.postponed).then_with(|| {
            if a.postponed {
                std::cmp::Ordering::Equal
            } else {
                a.posted.cmp(&b.posted)
            }
        })
    });
    let group = Groups::of(&waiting);
    let mut categories: BTreeMap<&str, std::collections::VecDeque<usize>> = BTreeMap::new();
    for at in (0..waiting.len()).filter(|at| group.parents[*at].is_empty()) {
        categories
            .entry(symphony_api::queue_category(&waiting[at].doc))
            .or_default()
            .push_back(at);
    }
    let mut turns = Vec::new();
    while !categories.is_empty() {
        categories.retain(|_, roots| {
            turns.extend(roots.pop_front());
            !roots.is_empty()
        });
    }
    let mut order = Vec::with_capacity(waiting.len());
    let mut placed = vec![false; waiting.len()];
    for root in &turns {
        if !placed[*root] {
            let members = group.joined(*root);
            for first in turns.iter().filter(|at| members.contains(at)) {
                group.place(*first, &mut placed, &mut order);
            }
        }
    }
    order.extend((0..waiting.len()).filter(|at| !placed[*at]));
    let mut cards: Vec<Option<Card>> = waiting.into_iter().map(Some).collect();
    order
        .into_iter()
        .filter_map(|at| cards[at].take())
        .collect()
}

/// What each card of a queue waits on and what waits on it, by their places in it, in its order.
struct Groups {
    parents: Vec<Vec<usize>>,
    children: Vec<Vec<usize>>,
}

impl Groups {
    fn of(waiting: &[Card]) -> Self {
        let mut at: BTreeMap<String, usize> = BTreeMap::new();
        at.extend(waiting.iter().enumerate().map(|(i, card)| (card.key(), i)));
        let parents: Vec<Vec<usize>> = (waiting.iter().enumerate())
            .map(|(i, card)| {
                let mut found = BTreeSet::new();
                found.extend(card.after.iter().filter_map(|key| at.get(key)).copied());
                found.remove(&i);
                found.into_iter().collect()
            })
            .collect();
        let mut children = vec![Vec::new(); waiting.len()];
        for (child, of) in parents.iter().enumerate() {
            for parent in of {
                children[*parent].push(child);
            }
        }
        Self { parents, children }
    }

    /// Every card joined to `root` by what one waits on, either way.
    fn joined(&self, root: usize) -> BTreeSet<usize> {
        let mut members = BTreeSet::new();
        let mut next = vec![root];
        while let Some(at) = next.pop() {
            if members.insert(at) {
                next.extend(self.parents[at].iter().chain(&self.children[at]).copied());
            }
        }
        members
    }

    /// `at`, then each card waiting on it whose other parents came before, each followed by its own.
    fn place(&self, at: usize, placed: &mut [bool], order: &mut Vec<usize>) {
        placed[at] = true;
        order.push(at);
        for child in &self.children[at] {
            if !placed[*child] && self.parents[*child].iter().all(|parent| placed[*parent]) {
                self.place(*child, placed, order);
            }
        }
    }
}

fn eligible(docs: &[Doc], plugins: &Plugins) -> BTreeMap<String, Entry> {
    let entries = docs.iter().flat_map(|doc| {
        doc.decisions.iter().filter_map(|card| {
            let group = card.group(plugins);
            matches!(group, Group::Decide | Group::Confirm).then(|| {
                (
                    key(&doc.path, &card.slug),
                    Entry {
                        path: doc.path.clone(),
                        group: group.key().into(),
                        owner_lines: card
                            .entries()
                            .into_iter()
                            .filter(|e| e.who == Who::Owner)
                            .map(|e| format!("{:?}", e))
                            .collect(),
                        until: 0,
                        position: 0,
                        remaining: BTreeSet::new(),
                    },
                )
            })
        })
    });
    let mut eligible = BTreeMap::new();
    for (key, entry) in entries {
        eligible.insert(key, entry);
    }
    eligible
}

fn prune(order: &mut Order, cards: &BTreeMap<String, Entry>, now: u64) {
    for entries in order.owners.values_mut() {
        entries.retain(|slug, entry| {
            cards.get(slug).is_some_and(|card| {
                entry.path == card.path
                    && entry.group == card.group
                    && entry.owner_lines == card.owner_lines
            }) && now < entry.until
        });
        for entry in entries.values_mut() {
            entry.remaining.retain(|slug| {
                cards
                    .get(slug)
                    .is_some_and(|card| card.group == entry.group)
            });
        }
        entries.retain(|_, entry| !entry.remaining.is_empty());
    }
}

/// Apply only to slots of the same computed group. Classification and triage remain untouched.
pub fn apply(
    root: &Path,
    owner: &str,
    docs: &[Doc],
    waiting: &mut [Card],
    now: u64,
) -> Result<(), ReviewError> {
    let cards = eligible(docs, &Plugins::of(root).reading(root, docs));
    apply_cards(root, owner, &cards, waiting, now).map(|_| ())
}

fn apply_cards(
    root: &Path,
    owner: &str,
    cards: &BTreeMap<String, Entry>,
    waiting: &mut [Card],
    now: u64,
) -> Result<BTreeMap<String, u64>, ReviewError> {
    if !order_file(root)
        .try_exists()
        .map_err(|e| problem(&order_file(root), e))?
    {
        return Ok(BTreeMap::new());
    }
    let (reordered, _) = update(root, |order| {
        prune(order, cards, now);
        let entries = order.owners.get(owner);
        let mut reordered = waiting.to_vec();
        for group in ["decide", "confirm"] {
            let slots: Vec<_> = reordered
                .iter()
                .enumerate()
                .filter(|(_, card)| {
                    cards
                        .get(&key(&card.doc, &card.slug))
                        .is_some_and(|meta| meta.group == group)
                })
                .map(|(i, _)| i)
                .collect();
            let mut values: Vec<_> = slots.iter().map(|i| reordered[*i].clone()).collect();
            for card in &mut values {
                card.postponed = entries
                    .is_some_and(|entries| entries.contains_key(&key(&card.doc, &card.slug)));
            }
            symphony_board::order::sort_by_key(&mut values, &|card| {
                entries
                    .and_then(|entries| entries.get(&key(&card.doc, &card.slug)))
                    .map_or((false, 0), |entry| (true, entry.position))
            });
            for (slot, card) in slots.into_iter().zip(values) {
                reordered[slot] = card;
            }
        }
        let mut positions = BTreeMap::new();
        positions.extend(
            entries
                .into_iter()
                .flat_map(|entries| entries.iter())
                .map(|(id, entry)| (id.clone(), entry.position)),
        );
        (reordered, positions)
    })?;
    waiting.clone_from_slice(&reordered.0);
    Ok(reordered.1)
}

/// Later, Undo, or opening a card. No register write, verdict, callback, or board task is made.
/// Returns whether the queue's visible order or postponed marks changed. Recording a visit
/// that leaves postponed cards in place needs no document scan or snapshot refresh.
pub fn act(
    root: &Path,
    owner: &str,
    path: &str,
    slug: &str,
    action: &str,
    now: u64,
) -> Result<bool, ReviewError> {
    // Only a Later reads the documents, and only once its action is known to be one.
    act_with_cards(root, owner, path, slug, action, now, || {
        let mut docs = crate::board::scan(root)?;
        let plugins = Plugins::of(root);
        crate::dashboard::merge_decisions(
            &mut docs,
            &crate::branches::branch_cards(root),
            &plugins,
        );
        Ok(Cards::Read(eligible(&docs, &plugins.reading(root, &docs))))
    })
}

/// The three things a card's action is.
const ACTIONS: [&str; 3] = ["later", "undo", "seen"];

/// `action` on the owner's card `slug` of `path`: a Later against the waiting `cards` its reader
/// was shown ([`later`]), an Undo or a visit against the order kept alone.
fn act_with_cards<'a>(
    root: &Path,
    owner: &str,
    path: &str,
    slug: &str,
    action: &str,
    now: u64,
    cards: impl FnOnce() -> Result<Cards<'a>, ReviewError>,
) -> Result<bool, ReviewError> {
    if !ACTIONS.contains(&action) {
        return Err(ReviewError("action must be later, undo, or seen".into()));
    }
    let id = key(path, slug);
    match action {
        "later" => later(root, owner, path, slug, &id, now, cards()?.waiting()),
        "undo" => kept(root, owner, |entries| {
            entries.get(&id).is_some_and(|entry| entry.path == path)
                && entries.remove(&id).is_some()
        }),
        // A visit that cannot be recorded is said and costs the reader nothing.
        _ => kept(root, owner, |entries| {
            let before = entries.len();
            passed(entries, &id);
            entries.retain(|_, entry| !entry.remaining.is_empty());
            entries.len() != before
        })
        .or_else(|error| {
            eprintln!("· could not record card visit {slug}: {error}");
            Ok(false)
        }),
    }
}

/// The waiting cards a Later is judged against: its reader's own, or the ones read for it.
enum Cards<'a> {
    Shown(&'a BTreeMap<String, Entry>),
    Read(BTreeMap<String, Entry>),
}

impl Cards<'_> {
    fn waiting(&self) -> &BTreeMap<String, Entry> {
        match self {
            Cards::Shown(cards) => cards,
            Cards::Read(cards) => cards,
        }
    }
}

/// `change` made to the entries `owner` keeps, saying whether it changed any; false, with nothing
/// written, where no order is kept yet or the owner keeps none.
fn kept(
    root: &Path,
    owner: &str,
    change: impl FnOnce(&mut BTreeMap<String, Entry>) -> bool,
) -> Result<bool, ReviewError> {
    let file = order_file(root);
    if !file.try_exists().map_err(|e| problem(&file, e))? {
        return Ok(false);
    }
    update(root, |order| {
        order.owners.get_mut(owner).is_some_and(change)
    })
    .map(|(changed, _)| changed)
}

/// The card `id` is no longer one any postponed card of `entries` waits behind.
fn passed(entries: &mut BTreeMap<String, Entry>, id: &str) {
    for entry in entries.values_mut() {
        entry.remaining.remove(id);
    }
}

/// The owner's card `id` (`slug` of `path`) postponed among the waiting `cards`: it comes back
/// after the cards of its group that wait now, or once its lifetime ends.
fn later(
    root: &Path,
    owner: &str,
    path: &str,
    slug: &str,
    id: &str,
    now: u64,
    cards: &BTreeMap<String, Entry>,
) -> Result<bool, ReviewError> {
    let card = cards
        .get(id)
        .filter(|card| card.path == path)
        .ok_or_else(|| ReviewError(format!("no card waiting on you at {path}#{slug}")))?;
    update(root, |order| {
        prune(order, cards, now);
        let entries = order.owners.entry(owner.into()).or_default();
        passed(entries, id);
        let mut remaining = BTreeSet::new();
        remaining.extend(
            (cards.iter())
                .filter(|(candidate, meta)| {
                    candidate.as_str() != id
                        && meta.group == card.group
                        && !entries.contains_key(*candidate)
                })
                .map(|(id, _)| id.clone()),
        );
        let position = entries
            .values()
            .map(|entry| entry.position)
            .max()
            .unwrap_or(0)
            .saturating_add(1);
        entries.insert(
            id.to_string(),
            Entry {
                until: now.saturating_add(LIFETIME),
                position,
                remaining,
                ..card.clone()
            },
        );
        prune(order, cards, now);
    })
    .map(|(_, changed)| changed)
}

/// An owner answer clears the entry immediately, including when the marker stays pending.
/// A branch proposal's id includes its scoped document; main retains the bare slug.
pub fn answered(root: &Path, owner: &str, id: &str) -> Result<(), ReviewError> {
    if !order_file(root).exists() {
        return Ok(());
    }
    update(root, |order| {
        if let Some(entries) = order.owners.get_mut(owner) {
            entries.remove(id);
            for entry in entries.values_mut() {
                entry.remaining.remove(id);
            }
            entries.retain(|_, entry| !entry.remaining.is_empty());
        }
    })
    .map(|_| ())
}

/// Cheap timer check: an actual expiry triggers a refresh of the cached queue.
pub fn expired(root: &Path, now: u64) -> bool {
    fs::read(order_file(root))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Order>(&bytes).ok())
        .is_some_and(|order| {
            order
                .owners
                .values()
                .flat_map(|entries| entries.values())
                .any(|entry| now >= entry.until)
        })
}

pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[cfg(test)]
mod collection_tests {
    use super::*;

    fn card(slug: &str, category: &str, postponed: bool) -> Card {
        serde_json::from_value(serde_json::json!({
            "slug":slug, "doc":format!("docs/{category}/A.md"), "doc_title":"A",
            "title":slug, "why":"", "postponed":postponed
        }))
        .unwrap()
    }

    #[test]
    fn mixed_preserves_triage_and_later_ties_while_interleaving_categories() {
        let cards = vec![
            card("later-first", "one", true),
            card("ordinary-first", "one", false),
            card("other-first", "two", false),
            card("ordinary-second", "one", false),
            card("later-second", "one", true),
            card("other-later", "two", true),
        ];
        assert_eq!(
            mixed(cards)
                .iter()
                .map(|card| card.slug.as_str())
                .collect::<Vec<_>>(),
            [
                "ordinary-first",
                "other-first",
                "ordinary-second",
                "other-later",
                "later-first",
                "later-second"
            ]
        );
        assert!(mixed(Vec::new()).is_empty());
        assert_eq!(mixed(vec![card("only", "one", false)])[0].slug, "only");
    }

    /// A card of the folder `category` posted at `posted`, waiting on the cards `after` names by slug
    /// in the same folder's document, or by key where one holds a `#`.
    fn waits(slug: &str, category: &str, posted: &str, after: &[&str]) -> Card {
        let mut card = card(slug, category, false);
        card.posted = Some(posted.into());
        card.after = (after.iter())
            .map(|named| {
                if named.contains('#') {
                    named.to_string()
                } else {
                    format!("docs/{category}/A.md#{named}")
                }
            })
            .collect();
        card
    }

    fn slugs(cards: Vec<Card>) -> Vec<String> {
        mixed(cards).into_iter().map(|card| card.slug).collect()
    }

    #[test]
    fn a_roots_waiting_cards_come_under_it_whatever_their_folder_or_time() {
        // The dreaming cards: three posted before the card they wait on, one in another folder,
        // and roots of two folders taking turns around them.
        let cards = vec![
            waits("board", "product", "2026-11-11 19:42", &[]),
            waits("trigger", "workflow", "2026-12-01 09:20", &["first-step"]),
            waits("kinds", "workflow", "2026-12-01 09:20", &["first-step"]),
            waits("settings", "product", "2026-11-20 06:55", &[]),
            waits(
                "save",
                "product",
                "2026-11-20 06:55",
                &["docs/workflow/A.md#first-step"],
            ),
            waits(
                "experiments",
                "workflow",
                "2026-11-01 08:00",
                &["first-step"],
            ),
            waits("first-step", "workflow", "2026-12-01 09:21", &[]),
            waits("later-flow", "workflow", "2026-12-02 10:00", &[]),
        ];
        assert_eq!(
            slugs(cards),
            [
                "board",
                "first-step",
                "experiments",
                "save",
                "trigger",
                "kinds",
                "settings",
                "later-flow"
            ]
        );
    }

    #[test]
    fn two_roots_one_card_waits_on_are_listed_together_with_it_under_the_later() {
        let cards = vec![
            waits("names", "design", "2026-11-11 20:30", &[]),
            waits("boards", "product", "2026-11-12 10:00", &[]),
            waits(
                "phone",
                "design",
                "2026-11-11 20:30",
                &["names", "appearance"],
            ),
            waits("other", "design", "2026-11-12 09:00", &[]),
            waits("appearance", "design", "2026-11-13 08:00", &[]),
            waits("solo", "design", "2026-11-14 08:00", &["appearance"]),
        ];
        // appearance comes up from its own turn to sit beside names, and phone under it, the later
        // of the two, beside solo in their posted order.
        assert_eq!(
            slugs(cards),
            ["names", "appearance", "phone", "solo", "boards", "other"]
        );
    }

    #[test]
    fn a_chain_steps_down_depth_first_and_a_card_under_two_follows_its_later_parent() {
        let cards = vec![
            waits("root", "product", "2026-11-23 12:45", &[]),
            waits("middle", "product", "2026-11-23 12:45", &["root"]),
            waits("sibling", "product", "2026-11-23 12:46", &["root"]),
            waits("deep", "product", "2026-11-26 08:34", &["middle"]),
            waits("both", "product", "2026-11-23 12:44", &["root", "sibling"]),
        ];
        assert_eq!(slugs(cards), ["root", "middle", "deep", "sibling", "both"]);
    }

    #[test]
    fn later_on_a_root_takes_its_group_and_on_one_of_two_moves_it_after_the_other() {
        let mut cards = vec![
            waits("first", "one", "2026-11-01 08:00", &[]),
            waits("under", "one", "2026-11-01 08:00", &["first"]),
            waits("second", "two", "2026-11-02 08:00", &[]),
            waits("left", "one", "2026-11-03 08:00", &[]),
            waits("right", "one", "2026-11-04 08:00", &[]),
            waits("shared", "one", "2026-11-04 08:00", &["left", "right"]),
        ];
        assert_eq!(
            slugs(cards.clone()),
            ["first", "under", "second", "left", "right", "shared"]
        );
        cards[0].postponed = true;
        cards[3].postponed = true;
        assert_eq!(
            slugs(cards),
            ["right", "left", "shared", "second", "first", "under"]
        );
        // A waiting card's own Later, from its page, puts it after the cards beside it.
        let mut beside = vec![
            waits("root", "one", "2026-11-01 08:00", &[]),
            waits("put-off", "one", "2026-11-01 08:00", &["root"]),
            waits("kept", "one", "2026-11-02 08:00", &["root"]),
        ];
        beside[1].postponed = true;
        assert_eq!(slugs(beside), ["root", "kept", "put-off"]);
    }

    #[test]
    fn a_card_waiting_on_no_card_listed_is_a_root_and_one_no_root_leads_to_comes_last() {
        let cards = vec![
            waits("gone", "one", "2026-11-01 08:00", &["answered", "gone"]),
            waits("ping", "two", "2026-11-01 08:00", &["pong"]),
            waits("pong", "two", "2026-11-01 08:00", &["ping"]),
            waits("plain", "two", "2026-11-02 08:00", &[]),
        ];
        assert_eq!(slugs(cards), ["gone", "plain", "ping", "pong"]);
    }

    #[test]
    fn shared_card_order_has_bounded_comparisons_and_reports_cpu_cost() {
        let count = 1024;
        let mut rows: Vec<_> = (0..count)
            .rev()
            .map(|index| {
                let mut row = card(&index.to_string(), "one", false);
                row.posted = Some((index % 31).to_string());
                row
            })
            .collect();
        let mut expected = rows.clone();
        let (_, standard_cpu) = test_time::cpu::spent(|| {
            #[expect(
                clippy::disallowed_methods,
                reason = "the standard sort this test holds the shared sorter to"
            )]
            expected.sort_by(|a, b| a.posted.cmp(&b.posted));
        });
        let comparisons = std::cell::Cell::new(0);
        let (_, shared_cpu) = test_time::cpu::spent(|| {
            symphony_board::order::sort_by(&mut rows, &|a, b| {
                comparisons.set(comparisons.get() + 1);
                a.posted.cmp(&b.posted)
            });
        });
        assert_eq!(rows, expected);
        assert!(comparisons.get() < count * 64);
        eprintln!(
            "card sort: n={count}, payload_bytes={}, position_bytes={}, comparisons={}, standard_thread_cpu={standard_cpu:?}, shared_thread_cpu={shared_cpu:?}; positions also use the standard usize sort scratch",
            std::mem::size_of::<Card>(),
            count * std::mem::size_of::<usize>(),
            comparisons.get()
        );
    }

    #[test]
    fn eligibility_keeps_lexical_keys_and_the_last_copy_of_a_card() {
        let doc = |text: &str| Doc {
            path: "docs/A.md".into(),
            comments: Vec::new(),
            decisions: crate::register::parse_decisions(&text.lines().collect::<Vec<_>>()),
        };
        let cards = eligible(
            &[
                doc("- [ ] **z** — Last key.\n- [ ] **a** — First copy.\n"),
                doc(
                    "- [?] **a** — Last copy.\n  [2026-10-20 11:00] owner · question — Newer.\n  [2026-10-20 12:00] agent — Answer.\n- [x] **done** — Settled.\n",
                ),
            ],
            &Plugins::default(),
        );
        let keys: Vec<_> = cards.keys().map(String::as_str).collect();
        assert_eq!(keys, ["a", "z"]);
        assert_eq!(cards["a"].owner_lines.len(), 1);
        assert!(cards["a"].owner_lines[0].contains("Newer."));
        assert!(!cards["a"].owner_lines[0].contains("Older."));
        assert!(eligible(&[], &Plugins::default()).is_empty());
    }
}
