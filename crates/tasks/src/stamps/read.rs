//! Where each stamp stands at a tip, by its reader (docs/workflow/analysis/needed-stamps.md, "The default
//! catalogue"): [`tests`] from the recorder's runs, [`pictures`] from the task's thread, [`owner_at`]
//! from the thread (the owner's approve, or the board's line by which the task's orchestrator
//! recorded it from chat, [`recorded`]) and the cards the task's branch posted ([`super::posted`]),
//! and [`names`], by
//! which each of them, and the task page's review gate, knows that a line names the tip. A stamp stands on the commit its evidence names alone: evidence naming another,
//! a merge of the default branch included, is stale and reads not met, naming the commit it
//! stood on; but the owner's approve of an earlier commit carries to a tip that only merges of
//! the default branch came after, once a fresh reviewer approves that tip ([`Carry`]). [`needed`]
//! says which stamps a task needs at a tip, from its assessment and the catalogue.
//!
//! They read and decide nothing themselves: the task page's gates (`symphony::gates`) draw them, and
//! the land goes by them ([`crate::land::needs`]), the same readers; [`reds`] names a red run for
//! the land's refusal, and [`at_tip`] and [`newest_of`] what `just tasks runs` prints of the runs
//! [`tests`] reads. A run its runner refused ([`refused`]), or one somebody stopped ([`stopped`]),
//! is no run of its command to any of them: it built and ran nothing, or was not let finish, so it
//! is neither a red nor a green at its commit, and what the command showed there before it still
//! stands.

use super::posted::{self, Approval, Posted};
use super::{Catalogue, Needs, short};
use crate::Message;
use crate::cli::machine_work::recorded::{Phase, Record, Step};
use crate::people::MachinePerson;
use std::path::Path;

/// The route the owner's uploads are served under, `<sha256>.<ext>` after it, whatever the
/// project's artifacts folder is called: the Symphony's `uploads::ROUTE`.
pub const UPLOADS: &str = "/artifacts/uploads/";
/// The extensions of the pictures a page draws, as the uploads' are.
pub const PICTURES: [&str; 5] = ["png", "jpg", "jpeg", "gif", "webp"];
/// Who writes the owner's posts: only the Symphony, as the command line refuses to act as it.
const OWNER: &str = "owner";
/// The word an approve starts with.
const APPROVE: &str = "approve";
/// How the board's line recording the owner's approve said in chat starts, the whole tip after it
/// ([`recorded_line`], [`recorded`]).
const RECORDED: &str = "owner approved ";
/// What follows the tip on such a line, the owner's words quoted after it.
const IN_CHAT: &str = " in chat: ";

/// Where a stamp stands at a tip, by its reader: met or not, and what it read.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reading {
    /// Whether it stands on the tip.
    pub met: bool,
    /// Who gave what it read: a handle, or `owner`.
    pub by: Option<String>,
    /// When, in the board's seconds.
    pub at: Option<f64>,
    /// The commit what it read names: the tip when met, the one it stood on when stale.
    pub commit: Option<String>,
    /// One line saying where it stands.
    pub detail: String,
    /// The thread's line that holds what it read.
    pub line: Option<i64>,
    /// The cards whose owner's approve it stood on, by name, where it stands on cards the task's
    /// branch posted rather than a line of the thread ([`owner_at`]).
    pub cards: Vec<String>,
    /// The session that recorded the owner's approve it read, said in chat to the task's
    /// orchestrator ([`recorded`]): none for a line the owner, or a decider, wrote.
    pub recorded: Option<String>,
    /// Where the `owner` stamp's approve names an earlier commit that only merges of the default
    /// branch came after: what carries it to the tip ([`owner_with_by`]).
    pub carry: Option<Carry>,
}

/// An approve of the owner's, of an earlier commit than the tip, that only merges of the default
/// branch came after (`land::carried::below`): it carries to the tip by itself, or, past a merge
/// settled or changed by hand, once the thread's newest review verdict is a fresh
/// reviewer's approve naming the tip ([`reviewed`]), and the tip waits on that reviewer, never on
/// the owner, until then.
#[derive(Clone, Debug, PartialEq)]
pub struct Carry {
    /// The commit the approve names, a whole id.
    pub from: String,
    /// The reviewer's approve naming the tip, where it carries by one: who gave it, and its line on
    /// the thread; none while none does.
    pub reviewer: Option<(String, i64)>,
}

/// Whether `text` names `tip`, a whole commit id: one of its words that may name a commit
/// ([`crate::land::named`]) is where the tip's id starts.
pub fn names(text: &str, tip: &str) -> bool {
    crate::land::named(text)
        .into_iter()
        .any(|word| tip.starts_with(word))
}

/// The first word of `text` that may name a commit, as written.
pub fn named(text: &str) -> Option<&str> {
    crate::land::named(text).into_iter().next()
}

/// The first word of `text` that may name a commit of the repository `tip` is in, as written: one
/// longer than its ids, such as a file's SHA-256 beside a SHA-1 tip, is none.
pub fn named_beside<'a>(text: &'a str, tip: &str) -> Option<&'a str> {
    crate::land::named(text)
        .into_iter()
        .find(|word| word.len() <= tip.len())
}

/// The stamps a task with the assessment `needs` needs at `tip`, in the catalogue's order: the
/// assessment's on the tip it read; on another tip, or none (an assessment made from the brief),
/// those and the catalogue's defaults, since an assessment lowers what a task needs only on the
/// tip it read; with no assessment, the defaults. A stamp the catalogue no longer has is none.
pub fn needed(catalogue: &Catalogue, needs: Option<&Needs>, tip: Option<&str>) -> Vec<String> {
    let defaults = catalogue.defaults();
    let Some(needs) = needs else {
        return defaults;
    };
    let on_tip = needs.tip.is_some() && needs.tip.as_deref() == tip;
    let named = |name: &&str| {
        needs.stamps.iter().any(|stamp| stamp == name)
            || (!on_tip && defaults.iter().any(|stamp| stamp == name))
    };
    (catalogue.names().into_iter())
        .filter(named)
        .map(str::to_string)
        .collect()
}

/// When `run` began: started, else queued.
pub fn began(run: &Record) -> f64 {
    run.started_at.unwrap_or(run.queued_at)
}

/// Why the finished `run` is red, `None` when it is green.
pub fn red(run: &Record) -> Option<String> {
    let why = match (run.exit_code, run.signal) {
        (Some(0), _) => return None,
        (Some(code), _) => format!("exit {code}"),
        (None, Some(signal)) => format!("ended by signal {signal}"),
        (None, None) => "ended without a status".into(),
    };
    Some(match failed_by_stop(run) {
        Some(line) => format!("{why}, stopped after a failure: {line}"),
        None => why,
    })
}

/// The exit of a check this machine cannot run and another owes (sysexits' `EX_UNAVAILABLE`).
const OWED: i32 = 69;

/// Whether `run` ran nothing and left its check owed ([`OWED`]): a red, until a run of the same
/// command that did run stands in its place, whichever began first.
fn owed(run: &Record) -> bool {
    run.exit_code == Some(OWED)
}

/// The first failure, of a test or a compile, before somebody stopped `run`, as its log said it.
fn failed_by_stop(run: &Record) -> Option<&str> {
    run.stopped()?.failed.as_deref()
}

/// Whether somebody stopped the finished `run` before it ended by itself
/// ([`crate::runs::stopped::by`]: Ctrl-C, a `kill`), with no failure by then that its log told of:
/// with one it is a red, or a stop would clear a failure.
pub fn stopped(run: &Record) -> bool {
    crate::runs::stopped::by(run.exit_code, run.signal) && failed_by_stop(run).is_none()
}

/// Why a finished attempt supplies no build or test evidence: a command that never started, one
/// that was stopped ([`stopped`]), the runner's refusal ([`crate::runs::refused`]), or a
/// successful empty test selection.
/// The process's exit remains its own; an empty-test reason never hides a failure.
pub fn refused(run: &Record) -> Option<&str> {
    if run.state != Step::Finished {
        return None;
    }
    if run.started_at.is_none() && run.reason.starts_with("its command did not start") {
        return Some(&run.reason);
    }
    if stopped(run) {
        return Some("stopped before it ended");
    }
    run.refused().or_else(|| {
        (run.phase == Phase::Test && run.exit_code == Some(0) && run.signal.is_none())
            .then_some(run.no_tests())
            .flatten()
    })
}

/// `labels` as a line names them, the first `n` and how many more.
fn listed(labels: &[&str]) -> String {
    const SHOWN: usize = 3;
    let mut said = (labels.iter().take(SHOWN))
        .map(|label| format!("`{label}`"))
        .collect::<Vec<_>>()
        .join(", ");
    if labels.len() > SHOWN {
        said.push_str(&format!(" and {} more", labels.len() - SHOWN));
    }
    said
}

/// Recorded argument vectors distinguish two commands sharing an abbreviated wrapper label.
/// Records without argv retain the label contract their recorder used.
pub fn same_command(a: &Record, b: &Record) -> bool {
    fn argv(run: &Record) -> Option<&[String]> {
        (!run.argv().is_empty()).then(|| run.argv())
    }
    a.label == b.label
        && match (argv(a), argv(b)) {
            (Some(left), Some(right)) => {
                left.len() == right.len()
                    && left.iter().zip(right).all(|(left, right)| {
                        argument(left, &a.checkout) == argument(right, &b.checkout)
                    })
            }
            _ => true,
        }
}

/// An absolute path inside a checkout names the same argument as its relative path there.
/// Keep selectors intact while comparing runs made in different worktrees.
fn argument<'a>(arg: &'a str, checkout: &str) -> &'a str {
    if checkout.is_empty() {
        return arg;
    }
    let checkout = checkout.trim_end_matches('/');
    if arg == checkout {
        return ".";
    }
    let prefix = format!("{checkout}/");
    arg.strip_prefix(prefix.as_str()).unwrap_or(arg)
}

/// The task's runs among `runs` (those whose task `ours` names) that name a commit, oldest first,
/// and of them the newest at `tip` of each command, in the order each was first run there, a run
/// its runner refused ([`refused`]) never one of them, and one that left its check [`owed`] only
/// where no other run of the command is there. `ours` is a `dyn`, so this sort is compiled once
/// and not again for each caller's closure.
fn newest_at<'a>(
    runs: &'a [Record],
    tip: &str,
    ours: &dyn Fn(&str) -> bool,
) -> (Vec<&'a Record>, Vec<&'a Record>) {
    let mut mine: Vec<&Record> = (runs.iter())
        .filter(|run| run.commit.is_some() && run.task.as_deref().is_some_and(ours))
        .collect();
    crate::order::sort_by(&mut mine, &|a, b| began(a).total_cmp(&began(b)));
    let mut newest: Vec<&Record> = Vec::new();
    let ran = |run: &&&Record| run.commit.as_deref() == Some(tip) && refused(run).is_none();
    for run in mine.iter().filter(ran) {
        match newest.iter_mut().find(|kept| same_command(kept, run)) {
            Some(kept) if owed(run) && !owed(kept) => {}
            Some(kept) => *kept = run,
            None => newest.push(run),
        }
    }
    (mine, newest)
}

/// Each command whose newest finished run at `tip`, of the task's (`ours`, as [`tests`] reads
/// them), is red, with why: what keeps the `tests` stamp from standing while nothing still runs,
/// and what a run of the same command, green, at the tip clears.
pub fn reds(runs: &[Record], tip: &str, ours: impl Fn(&str) -> bool) -> Vec<(String, String)> {
    let (_, newest) = newest_at(runs, tip, &ours);
    (newest.iter())
        .filter(|run| run.state == Step::Finished)
        .filter_map(|run| red(run).map(|why| (run.label.clone(), why)))
        .collect()
}

/// One command the task ran at a tip ([`at_tip`]): its newest run there, the one [`tests`] reads,
/// and its runs there before that one, oldest first, none of them refused.
#[derive(Clone, Debug, PartialEq)]
pub struct Command<'a> {
    pub newest: &'a Record,
    pub before: Vec<&'a Record>,
}

/// What the task's runs among `runs` hold at `tip`, those whose task `ours` names, as [`tests`]
/// reads them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AtTip<'a> {
    /// Each command run at the tip, in the order each was first run there.
    pub commands: Vec<Command<'a>>,
    /// Attempts at the tip that supply no build or test evidence ([`refused`]), oldest first.
    pub refused: Vec<&'a Record>,
    /// The task's runs at other commits, oldest first: none of them is the tip's.
    pub elsewhere: Vec<&'a Record>,
}

/// The task's runs among `runs` (those whose task `ours` names) at `tip`, each command's newest
/// with the runs of it there before, and its runs at other commits apart ([`AtTip`]).
pub fn at_tip<'a>(runs: &'a [Record], tip: &str, ours: impl Fn(&str) -> bool) -> AtTip<'a> {
    let (mine, newest) = newest_at(runs, tip, &ours);
    let here = |run: &&Record| run.commit.as_deref() == Some(tip);
    let commands = (newest.into_iter())
        .map(|newest| Command {
            newest,
            before: (mine.iter().copied())
                .filter(|run| here(run) && refused(run).is_none())
                .filter(|run| same_command(run, newest) && !std::ptr::eq(*run, newest))
                .collect(),
        })
        .collect();
    let (at_tip, elsewhere): (Vec<&Record>, Vec<&Record>) = mine.into_iter().partition(here);
    AtTip {
        commands,
        refused: (at_tip.into_iter())
            .filter(|run| refused(run).is_some())
            .collect(),
        elsewhere,
    }
}

/// The newest run of the command `label` at `tip` among `runs`, whoever ran it, but one its runner
/// refused ([`refused`]): how the task page's check gate reads the project's `[verdicts] check`
/// there (`symphony::gates::check`).
pub fn newest_of<'a>(runs: &'a [Record], tip: &str, label: &str) -> Option<&'a Record> {
    (runs.iter())
        .filter(|run| run.label == label && run.commit.as_deref() == Some(tip))
        .filter(|run| refused(run).is_none())
        .max_by(|a, b| began(a).total_cmp(&began(b)))
}

/// The newest recorded baseline attempt of the actual command, including its arguments where
/// recorded, for checking a claim about a red run on main.
pub fn newest_like<'a>(runs: &'a [Record], tip: &str, command: &Record) -> Option<&'a Record> {
    runs.iter()
        .filter(|run| {
            run.commit
                .as_deref()
                .is_some_and(|commit| commit.eq_ignore_ascii_case(tip))
                && same_command(run, command)
        })
        .filter(|run| refused(run).is_none())
        .max_by(|a, b| began(a).total_cmp(&began(b)))
}

/// The `tests` stamp at `tip`, from `runs`, the recorder's, of which those whose task `ours` names
/// are the task's (its own, or work under it): met when the newest run at the tip of each build
/// and test command the task ran there is green, and one test run at least is among them; not met
/// while one is red ([`reds`]), still going or queued, or none ran at the tip, the last run
/// elsewhere named, or the command a runner refused there ([`refused`]), which is no run of it.
pub fn tests(runs: &[Record], tip: &str, ours: impl Fn(&str) -> bool) -> Reading {
    tests_ignoring(runs, tip, &ours, &[])
}

/// The same stamp, with validated, auditable decisions about individual red operations. The
/// decision itself supplies no test run and never changes the recorded process result.
pub fn tests_with_asides(
    runs: &[Record],
    tip: &str,
    ours: impl Fn(&str) -> bool,
    decisions: &[super::run_asides::Aside],
) -> Reading {
    let asides = super::run_asides::applied(decisions, runs, tip, &ours);
    let ids: Vec<String> = asides.iter().map(|aside| aside.run.clone()).collect();
    let mut reading = tests_ignoring(runs, tip, &ours, &ids);
    for detail in super::run_asides::details(&asides, runs, tip, &ours) {
        reading.detail.push_str(&format!("; {detail}"));
    }
    reading
}

/// Reds after the same decisions the tests stamp reads, for refusals and hosted evidence.
pub fn reds_with_asides(
    runs: &[Record],
    tip: &str,
    ours: impl Fn(&str) -> bool,
    decisions: &[super::run_asides::Aside],
) -> Vec<(String, String)> {
    let asides = super::run_asides::applied(decisions, runs, tip, &ours);
    let (_, newest) = newest_at(runs, tip, &ours);
    newest
        .into_iter()
        .filter(|run| !asides.iter().any(|aside| aside.run == run.operation_id))
        .filter(|run| run.state == Step::Finished)
        .filter_map(|run| red(run).map(|why| (run.label.clone(), why)))
        .collect()
}

fn tests_ignoring(
    runs: &[Record],
    tip: &str,
    ours: &dyn Fn(&str) -> bool,
    ignored: &[String],
) -> Reading {
    let (mine, mut newest) = newest_at(runs, tip, ours);
    // Select each command's newest attempt before setting one aside: an older red of the same
    // command must not resurface, nor may an older decision dismiss its new run.
    newest.retain(|run| !ignored.contains(&run.operation_id));
    let at_tip = short(tip);
    let Some(last) = newest.iter().max_by(|a, b| began(a).total_cmp(&began(b))) else {
        if !ignored.is_empty() {
            return Reading {
                commit: Some(tip.into()),
                detail: format!(
                    "No test evidence at {at_tip}: setting a red aside supplies no green run"
                ),
                ..Reading::default()
            };
        }
        let here = |run: &&&Record| run.commit.as_deref() == Some(tip);
        if let Some(run) = mine.iter().rfind(here) {
            return Reading {
                by: run.handle.clone(),
                at: run.ended_at.or(Some(began(run))),
                commit: Some(tip.to_string()),
                detail: format!(
                    "No build or test evidence at {at_tip}: `{}` did not qualify ({})",
                    run.label,
                    refused(run).unwrap_or_default()
                ),
                ..Reading::default()
            };
        }
        return match mine.iter().rfind(|run| refused(run).is_none()) {
            Some(last) => {
                let commit = last.commit.clone().unwrap_or_default();
                Reading {
                    by: last.handle.clone(),
                    at: last.ended_at.or(Some(began(last))),
                    detail: format!(
                        "No build or test at {at_tip}: the last ran at {}",
                        short(&commit)
                    ),
                    commit: Some(commit),
                    ..Reading::default()
                }
            }
            None => Reading {
                commit: Some(tip.to_string()),
                detail: format!("No build or test recorded for it at {at_tip}"),
                ..Reading::default()
            },
        };
    };
    let reading = |met: bool, detail: String| Reading {
        met,
        by: last.handle.clone(),
        at: last.ended_at.or(Some(began(last))),
        commit: Some(tip.to_string()),
        detail,
        ..Reading::default()
    };
    let reds: Vec<(&str, String)> = (newest.iter())
        .filter(|run| run.state == Step::Finished)
        .filter_map(|run| red(run).map(|why| (run.label.as_str(), why)))
        .collect();
    if let Some((label, why)) = reds.first() {
        let more = match reds.len() {
            1 => String::new(),
            n => format!(" ({} more red)", n - 1),
        };
        return reading(false, format!("`{label}` red at {at_tip}: {why}{more}"));
    }
    let going: Vec<&str> = (newest.iter())
        .filter(|run| run.state != Step::Finished)
        .map(|run| run.label.as_str())
        .collect();
    if !going.is_empty() {
        return reading(false, format!("{} still going at {at_tip}", listed(&going)));
    }
    let labels: Vec<&str> = newest.iter().map(|run| run.label.as_str()).collect();
    if !newest.iter().any(|run| run.phase == Phase::Test) {
        return reading(
            false,
            format!(
                "No test ran at {at_tip}: {} green, no test among them",
                listed(&labels)
            ),
        );
    }
    reading(true, format!("Green at {at_tip}: {}", listed(&labels)))
}

/// Whether `text` shows a picture: a file with a picture's extension ([`PICTURES`]) under
/// `folder` (the task's artifacts folder, `artifacts/SLUG/`, named where a path starts: the text's
/// start, a `/` or a character no file name holds) or an upload ([`UPLOADS`]).
pub fn shows_picture(text: &str, folder: &str) -> bool {
    let in_name = |c: char| c.is_alphanumeric() || "-_.".contains(c);
    [folder, UPLOADS].into_iter().any(|prefix| {
        text.match_indices(prefix).any(|(at, _)| {
            if !prefix.starts_with('/') && text[..at].chars().next_back().is_some_and(in_name) {
                return false;
            }
            let path = text[at + prefix.len()..]
                .split(|c: char| c.is_whitespace() || "()[]<>`\"',".contains(c))
                .next()
                .unwrap_or_default()
                .trim_end_matches(['.', ':', ';', '!', '?']);
            path.rsplit_once('.').is_some_and(|(name, extension)| {
                !name.is_empty() && PICTURES.contains(&extension.to_ascii_lowercase().as_str())
            })
        })
    })
}

/// The task `slug`'s artifacts folder under the project's, `artifacts`: where its pictures go.
pub fn folder(artifacts: &str, slug: &str) -> String {
    format!("{}/{slug}/", artifacts.trim_end_matches('/'))
}

/// The `pictures` stamp at `tip`, from the task's `thread`: met by a post naming the tip and
/// showing at least one picture under `folder` ([`folder`]) or uploaded ([`shows_picture`]); not
/// met while the newest such post names another commit or none, or there is none.
pub fn pictures(thread: &[Message], tip: &str, folder: &str) -> Reading {
    let shown =
        (thread.iter()).filter(|post| post.kind != "system" && shows_picture(&post.text, folder));
    let at_tip = short(tip);
    let Some((post, reading)) = newest(shown, tip, |post| &post.text, |post| post.sender.clone())
    else {
        return Reading {
            commit: Some(tip.to_string()),
            detail: format!("No picture posted at {at_tip}"),
            ..Reading::default()
        };
    };
    let detail = match (reading.met, reading.commit.as_deref()) {
        (true, _) => format!("Pictures at {at_tip}, posted by {}", post.sender),
        (false, Some(commit)) => format!("Pictures posted at {}, none at {at_tip}", short(commit)),
        (false, None) => format!("Pictures posted naming no commit, none at {at_tip}"),
    };
    Reading { detail, ..reading }
}

/// A stamp's evidence among `posts`, a thread's oldest first, at `tip`: the newest post naming the
/// tip, met; else the newest of them, not met, its commit the one it names (none when it names
/// none); `None` with no post. `naming` is the part of a post that names its commit, `by` says who
/// gave it; the caller words the detail.
fn newest<'a>(
    mut posts: impl DoubleEndedIterator<Item = &'a Message> + Clone,
    tip: &str,
    naming: impl Fn(&'a Message) -> &'a str,
    by: impl Fn(&Message) -> String,
) -> Option<(&'a Message, Reading)> {
    let (post, met) = match posts.clone().rfind(|post| names(naming(post), tip)) {
        Some(post) => (post, true),
        None => (posts.next_back()?, false),
    };
    let commit = if met {
        Some(tip)
    } else {
        named_beside(naming(post), tip)
    };
    let reading = Reading {
        met,
        by: Some(by(post)),
        at: Some(post.ts),
        commit: commit.map(str::to_string),
        detail: String::new(),
        line: Some(post.id),
        ..Reading::default()
    };
    Some((post, reading))
}

/// Whether `post` is the owner's approve: a line of the owner's whose first word is `approve`.
pub fn owner_approves(post: &Message) -> bool {
    approves_by(post, &[])
}

/// Whether `post` is an approve the `owner` stamp takes from the task's `deciders`, those of its
/// owner who hold decide and the person at the machine ([`crate::Store::task_deciders`],
/// [`crate::people::with_machine`]): a line of the owner's or of one of them, whose first word is
/// `approve`. A line under a decider's name is theirs: a person's or a group's name is never a
/// session's handle, nor a handle a person's name ([`crate::people::refused_name`],
/// [`crate::Store::register`]), a person's name stays their profile's across a removal
/// ([`crate::people::Profiles`]), and the board's own lines are `system`. A person who may not
/// decide writes no line that reads as one ([`crate::Store::say_or_hold_as`]), so a grant of decide
/// finds none of theirs to count.
pub fn approves_by(post: &Message, deciders: &[String]) -> bool {
    let whose = post.sender == OWNER || deciders.contains(&post.sender);
    whose && post.kind != "system" && reads_as_approve(&post.text)
}

/// The board's line recording the owner's approve of `tip`, a whole commit, said in chat to the
/// task's orchestrator `by`, the owner's `words` quoted as given: `owner approved TIP in chat:
/// "WORDS"; recorded by HANDLE` (`crate::Store::record_owner_approve`), which [`recorded`] reads.
pub fn recorded_line(tip: &str, words: &str, by: &str) -> String {
    format!("{RECORDED}{tip}{IN_CHAT}\"{words}\"; recorded by {by}")
}

/// The whole tip the line `post` records the owner's approve of, said in chat ([`recorded_line`]):
/// the board's own line (`system`, which no session and no person writes as it likes) under a
/// session's handle, never the owner's, whose text starts `owner approved `, a whole commit's id
/// after it and then ` in chat: `. None for any other line. The tip is that word alone: a commit the
/// owner's quoted words name is none it records.
pub fn recorded(post: &Message) -> Option<&str> {
    if post.kind != "system" || post.sender == OWNER {
        return None;
    }
    let rest = post.text.strip_prefix(RECORDED)?;
    let (tip, _) = rest.split_once(IN_CHAT)?;
    crate::land::whole(tip).then_some(tip)
}

/// Whether a line saying `text` reads as an approve under a decider's name: its first word, before
/// a space or a colon, is `approve`, in any case.
pub fn reads_as_approve(text: &str) -> bool {
    (text.trim_start())
        .split(|c: char| c.is_whitespace() || c == ':')
        .next()
        .unwrap_or_default()
        .eq_ignore_ascii_case(APPROVE)
}

/// The `owner` stamp at `tip`, the one reader every caller goes by: met by the owner's approve
/// naming the tip on the task's `thread` ([`owner`]), else by the owner's approve of every card the
/// task's branch posted, with nothing but the owner's lines and merges of the default branch after
/// it, read from git in the main checkout `main` ([`posted::read`]). [`owner_at_by`] reads it on a
/// board whose people may decide.
pub fn owner_at(thread: &[Message], tip: &str, main: &Path) -> Reading {
    owner_at_by(thread, tip, main, &[], None)
}

/// [`owner_at`] for a task whose `deciders` are those of its owner who hold decide
/// ([`crate::Store::task_deciders`]): an approve of theirs meets it as the owner's does, on the
/// thread ([`approves_by`]) and on the cards ([`posted::read_by`]). Their powers and the task's
/// owner are the board's now, so a revoke withdraws an approve given while they held it, and a
/// grant counts one given before it: the server refused their decision while they lacked the
/// power, so no such line was written through it. The person at the machine (`machine`), once
/// they gave themselves a name, is among `deciders` ([`crate::people::with_machine`]) and is named
/// by how they are shown in what it says ([`MachinePerson::said`]).
pub fn owner_at_by(
    thread: &[Message],
    tip: &str,
    main: &Path,
    deciders: &[String],
    machine: Option<&MachinePerson>,
) -> Reading {
    owner_with_by(thread, tip, deciders, machine, || {
        posted::read_by(main, tip, deciders)
    })
}

/// [`owner_at`], what the cards the branch posted say asked of `posted` only where the thread
/// names no approve of the tip: for a reader that keeps it for a tip ([`posted::read`] asks git).
/// Met by the cards, it says so, naming them; where a commit after their approve keeps them from
/// standing, the thread's reading says which.
pub fn owner_with(thread: &[Message], tip: &str, posted: impl FnOnce() -> Posted) -> Reading {
    owner_with_by(thread, tip, &[], None, || Approval {
        posted: posted(),
        by: OWNER.into(),
        merged: Vec::new(),
        stands: 0,
    })
}

/// [`owner_with`] for a task whose `deciders` are those of its owner who hold decide
/// ([`owner_at_by`]), `posted` saying who gave the cards' newest approve. Neither the thread nor the
/// cards meeting it, an approve on the thread of a commit that only merges of the default branch
/// came after (`posted` names them) carries to the tip ([`carried`]).
pub fn owner_with_by(
    thread: &[Message],
    tip: &str,
    deciders: &[String],
    machine: Option<&MachinePerson>,
    posted: impl FnOnce() -> Approval,
) -> Reading {
    let reading = owner_by(thread, tip, deciders, machine);
    if reading.met {
        return reading;
    }
    let Approval {
        posted,
        by,
        merged,
        stands,
    } = posted();
    if let Posted::Approved { cards } = posted {
        return Reading {
            met: true,
            detail: format!(
                "Approved by {} on {}, at {}",
                MachinePerson::said(&by, machine),
                on(&cards),
                short(tip)
            ),
            by: Some(by),
            commit: Some(tip.to_string()),
            cards,
            ..Reading::default()
        };
    }
    if let Some(carried) = carried(thread, tip, deciders, machine, (&merged, stands)) {
        return carried;
    }
    match posted {
        Posted::Nothing | Posted::Approved { .. } => reading,
        Posted::Changed { cards, commit } => Reading {
            detail: format!(
                "{}; {}'s approve of {} came before {}, which changes more than the owner's lines",
                reading.detail,
                MachinePerson::said(&by, machine),
                on(&cards),
                short(&commit)
            ),
            ..reading
        },
    }
}

/// `cards` as a reading names them: `card NAME`, `cards NAME, OTHER`.
pub fn on(cards: &[String]) -> String {
    match cards {
        [card] => format!("card {card}"),
        _ => format!("cards {}", cards.join(", ")),
    }
}

/// The `owner` stamp at `tip` from the task's `thread` alone: met by the owner's approve naming the
/// tip, a line of the owner's ([`owner_approves`]), which its page posts (`approve FULL_SHA`) or the
/// owner writes, or the board's line by which the task's orchestrator recorded the owner's approve
/// of the tip said in chat ([`recorded`]), the owner's still and never a waiver, the reading naming
/// who recorded it; not met while the newest names another commit or none, or there is none.
/// [`owner_at`] reads the cards the task posted beside it.
pub fn owner(thread: &[Message], tip: &str) -> Reading {
    owner_by(thread, tip, &[], None)
}

/// [`owner`] for a task whose `deciders` are those of its owner who hold decide ([`owner_at_by`]):
/// their approve counts as the owner's ([`approves_by`]), the reading naming whose it was, the
/// person at the machine (`machine`) by how they are shown ([`MachinePerson::said`]). It waits on
/// their approve by that name while nobody else decides, and on one of the owner's or a decider's,
/// naming nobody, while others do.
pub fn owner_by(
    thread: &[Message],
    tip: &str,
    deciders: &[String],
    machine: Option<&MachinePerson>,
) -> Reading {
    let given = (thread.iter()).filter(|post| approves(post, deciders));
    let at_tip = short(tip);
    let Some((post, reading)) = newest(given, tip, naming, whose) else {
        let others =
            (deciders.iter()).any(|name| machine.is_none_or(|machine| *name != machine.name));
        let waits = if others {
            "an approve of the owner's or a decider's".to_string()
        } else {
            format!("{}'s approve", MachinePerson::said(OWNER, machine))
        };
        return Reading {
            commit: Some(tip.to_string()),
            detail: format!("Waits on {waits} of {at_tip}"),
            ..Reading::default()
        };
    };
    let by = reading.by.clone().unwrap_or_default();
    // A sentence starts with the owner as `The owner`, and with a person's name as it is.
    let first = MachinePerson::first(&by, machine);
    let (recorder, from_chat) = from_chat(post);
    let detail = match (reading.met, reading.commit.as_deref()) {
        (true, _) => format!(
            "Approved by {} at {at_tip}{from_chat}",
            MachinePerson::said(&by, machine)
        ),
        (false, Some(commit)) => format!(
            "{first} approved {}{from_chat}, not the tip {at_tip}",
            short(commit)
        ),
        (false, None) => format!("{first} approved naming no commit, not the tip {at_tip}"),
    };
    Reading {
        detail,
        recorded: recorder,
        ..reading
    }
}

/// Whether `post` is an approve the `owner` stamp reads: the owner's or a decider's line
/// ([`approves_by`]), or the board's line recording the owner's approve said in chat
/// ([`recorded`]).
fn approves(post: &Message, deciders: &[String]) -> bool {
    approves_by(post, deciders) || recorded(post).is_some()
}

/// The words of an approve that name its commit: a recorded approve's one tip, whatever the
/// owner's quoted words name; else the whole line.
fn naming(post: &Message) -> &str {
    recorded(post).unwrap_or(&post.text)
}

/// Whose approve `post` is: a recorded one is the owner's, else its sender's.
fn whose(post: &Message) -> String {
    match recorded(post) {
        Some(_) => OWNER.to_string(),
        None => post.sender.clone(),
    }
}

/// Who recorded the approve `post` from chat, and what a reading says of it after the commit:
/// `, recorded from chat by HANDLE`, the owner having typed no line of it; none and nothing for a
/// line of the owner's or a decider's.
fn from_chat(post: &Message) -> (Option<String>, String) {
    let recorder = recorded(post).map(|_| post.sender.clone());
    let said = (recorder.as_deref()).map_or(String::new(), |recorder| {
        format!(", recorded from chat by {recorder}")
    });
    (recorder, said)
}

/// The reviewer's approve an owner's approve carries to `tip` by ([`Carry`]): the thread's newest
/// review verdict, an approve or a changes, where it is an approve naming the tip, as the task
/// page's review gate reads the last round. The board takes a verdict from a fresh reviewer alone
/// (`Held::unfresh`), and a land holds the one it goes by to that rule again
/// (`land::independent`).
pub fn reviewed<'a>(thread: &'a [Message], tip: &str) -> Option<&'a Message> {
    let verdict = |text: &str, word: &str| crate::stages::verdict_is(text, word);
    let last = (thread.iter()).rfind(|post| {
        post.kind == "verdict" && (verdict(&post.text, "approve") || verdict(&post.text, "changes"))
    })?;
    (verdict(&last.text, "approve") && names(&last.text, tip)).then_some(last)
}

/// The `owner` stamp at `tip` by the newest approve on the `thread` ([`approves`]) naming one of
/// the commits `merged`, those below the tip that only merges of the default branch came after
/// (`land::carried::below`): carried over those merges, met by itself from one of the first
/// `stands` ([`Approval::stands`]); from one past them, once a fresh reviewer's approve names the
/// tip ([`reviewed`]), else waiting on one, never on the owner. None where no approve names one of
/// them: a commit of the task's own after the approve, and the owner is asked again.
fn carried(
    thread: &[Message],
    tip: &str,
    deciders: &[String],
    machine: Option<&MachinePerson>,
    (merged, stands): (&[String], usize),
) -> Option<Reading> {
    let (post, at) = (thread.iter().rev())
        .filter(|post| approves(post, deciders))
        .find_map(|post| {
            let at = merged.iter().position(|from| names(naming(post), from))?;
            Some((post, at))
        })?;
    let from = merged[at].clone();
    let by = whose(post);
    let (recorder, from_chat) = from_chat(post);
    let merges = crate::land::carried::merges(at + 1, "the default branch");
    let alone = at < stands;
    let reviewer = (!alone).then(|| reviewed(thread, tip)).flatten();
    let reviewer = reviewer.map(|verdict| (verdict.sender.clone(), verdict.id));
    let then = match &reviewer {
        _ if alone => String::new(),
        Some((reviewer, _)) => format!(", which {reviewer} approved"),
        None => " once a fresh reviewer approves it".into(),
    };
    let met = alone || reviewer.is_some();
    // Met, it stands on the tip; waiting, on the commit the owner approved.
    let commit = if met { tip.to_string() } else { from.clone() };
    Some(Reading {
        met,
        at: Some(post.ts),
        commit: Some(commit),
        detail: format!(
            "Approved by {} at {}{from_chat}, carried over {merges} to {}{then}",
            MachinePerson::said(&by, machine),
            short(&from),
            short(tip)
        ),
        by: Some(by),
        line: Some(post.id),
        cards: Vec::new(),
        recorded: recorder,
        carry: Some(Carry { from, reviewer }),
    })
}

#[cfg(test)]
mod tests;
