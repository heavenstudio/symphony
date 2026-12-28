//! What a land requires of a task (docs/workflow/analysis/needed-stamps.md, "The land's check"): the stamps
//! it needs at its branch's tip, each read there by the board's own reader ([`crate::stamps::read`]),
//! never a copy of one.
//!
//! 1. **Which stamps** ([`Needed::of`]): the newest assessment's, on the tip it read; on another
//!    tip, or none (made from the brief), those and the catalogue's defaults; with no assessment,
//!    the defaults ([`read::needed`]).
//! 2. **Ready**: where `review` is needed, done by an approve, the land's approval check as before
//!    stamps; where it is not, in review or blocked, or done by an approve ([`not_ready`]).
//! 3. **Standing on the tip** ([`standing`]): `review` by the land's approval check, each other
//!    stamp by its reader. A missing one refuses, naming each and who gives it ([`refusal`]).
//!
//! What stands at a commit that merges of the default branch alone came after, the assessment
//! among it, stands at the tip ([`Needed::over`], [`super::carried`]); where one of them settles by
//! hand a conflict outside documents, `review` is needed whatever the assessment names.
//!
//! The task's gate decisions ([`crate::gates`]) are read with them: a waiver for the tip lifts its
//! stamp there ([`Needed::of`]), one for another tip lifts nothing and the refusal names it, and
//! each raise must be carried in its file at the tip ([`raises`]).

use super::{carried, short};
use crate::cli::Env;
use crate::cli::machine_work::recorded::{self, Record};
use crate::gates::{self, Decision, Kind, Limit, grouped};
use crate::stamps::read::Reading;
use crate::stamps::{Catalogue, Needs, family, read, said};
use crate::{Held, Message, Store, Task};
use std::path::{Path, PathBuf};

/// The stamp the land's own approval check reads: a fresh reviewer's approve covering the tip.
pub const REVIEW: &str = "review";
/// The stamp a task's recorded runs at the tip meet.
pub const TESTS: &str = "tests";
/// The stamp a post naming the tip and showing a picture meets.
pub const PICTURES: &str = "pictures";
/// The stamp the owner's approve of the tip meets.
pub const OWNER: &str = "owner";

/// The stamps a land requires of a task at its branch's tip, and the assessment they came from.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Needed {
    /// In the catalogue's order.
    pub stamps: Vec<String>,
    /// The task's assessment, when one was written.
    pub needs: Option<Needs>,
    /// The task's gate decisions that stand ([`crate::Task::gates`]).
    pub decisions: Vec<Decision>,
    /// The waivers that lifted a stamp at the tip, which `stamps` leaves out.
    pub waived: Vec<Decision>,
    /// The waivers of a stamp it needs given for another tip, which lift nothing there.
    pub elsewhere: Vec<Decision>,
    /// The commits whose stamps stand at the tip over merges of the default branch, newest first
    /// ([`carried::stood`]).
    pub over: Vec<String>,
    /// Why `review` is needed though the assessment named none: the merge that settles a conflict
    /// by hand, and the files ([`carried::stood`]).
    pub settled: Option<String>,
}

impl Needed {
    /// What `task` needs at `tip` (its branch's; none before it has one), from the catalogue the
    /// main checkout `main` commits ([`Catalogue::of`]) and its assessment ([`read::needed`]). Each
    /// task is judged by its assessment and the catalogue.
    ///
    /// A waiver among its gate decisions for `tip` lifts its stamp; one for another tip lifts
    /// nothing ([`gates::waivers`]).
    pub fn of(task: &Task, main: &Path, tip: Option<&str>) -> Result<Needed, String> {
        Needed::under(task, main, "HEAD", tip)
    }

    /// [`Needed::of`] by the catalogue the commit `commit` holds ([`Catalogue::committed`]), not
    /// the main checkout's head: what the task needed before its own merge moved that head.
    pub fn under(
        task: &Task,
        main: &Path,
        commit: &str,
        tip: Option<&str>,
    ) -> Result<Needed, String> {
        Needed::over_merges(task, main, commit, commit, tip)
    }

    /// [`Needed::of`] over merges of the default branch as it is at `default`, which may be ahead
    /// of the main checkout's: what a delivery by pull request goes by ([`super::evidence`]).
    pub fn at_head(task: &Task, main: &Path, default: &str, head: &str) -> Result<Needed, String> {
        Needed::over_merges(task, main, "HEAD", default, Some(head))
    }

    /// What `task` needs at `tip` by the catalogue at `commit`, what stood below merges of the
    /// default branch, at `default`, standing there.
    fn over_merges(
        task: &Task,
        main: &Path,
        commit: &str,
        default: &str,
        tip: Option<&str>,
    ) -> Result<Needed, String> {
        let (over, unread) = tip.map_or_else(Default::default, |tip| {
            let base = carried::before(main, default, tip);
            carried::stood(main, &base, &base, tip)
        });
        let mut needed = Needed::read(task, main, commit, tip, over)?;
        // Where the owner's approve is needed, its own reader asks the reviewer for it over such a
        // merge, unless the owner approved the tip itself ([`read::Carry`]).
        if unread.is_some() && !needed.review() && !needed.has(OWNER) {
            needed.stamps.push(REVIEW.to_string());
            needed.settled = unread;
        }
        Ok(needed)
    }

    fn read(
        task: &Task,
        main: &Path,
        commit: &str,
        tip: Option<&str>,
        over: Vec<String>,
    ) -> Result<Needed, String> {
        let catalogue = Catalogue::committed(main, commit)?;
        let needs = task.needs();
        // An assessment of a commit that stands at the tip is read as one of the tip.
        let read = (needs.as_ref().and_then(|needs| needs.tip.as_deref()))
            .filter(|read| over.iter().any(|commit| commit == read));
        let mut stamps = read::needed(&catalogue, needs.as_ref(), read.or(tip));
        let decisions = task.gates();
        let (here, elsewhere) = gates::waivers(&decisions, &catalogue, &stamps, tip);
        let (waived, elsewhere): (Vec<Decision>, Vec<Decision>) = (
            here.into_iter().cloned().collect(),
            elsewhere.into_iter().cloned().collect(),
        );
        stamps.retain(|stamp| !waived.iter().any(|waiver| waiver.gate == *stamp));
        Ok(Needed {
            stamps,
            needs,
            decisions,
            waived,
            elsewhere,
            over,
            settled: None,
        })
    }

    /// Whether it needs a fresh reviewer's approve.
    pub fn review(&self) -> bool {
        self.has(REVIEW)
    }

    fn has(&self, name: &str) -> bool {
        self.stamps.iter().any(|stamp| stamp == name)
    }

    /// What a line adds of a stamp that stands at the commit `read` of [`Needed::over`]: the
    /// merges it stands over.
    pub(super) fn merges_since(&self, read: &str) -> Option<String> {
        let at = self.over.iter().position(|commit| commit == read)?;
        Some(format!(
            ", standing over {}",
            carried::merges(at + 1, "the default branch")
        ))
    }

    /// Whether the land says what the task needs: it was assessed, or needs more than `review`,
    /// the one stamp a land went by before stamps.
    pub fn told(&self) -> bool {
        self.needs.is_some() || self.stamps != [REVIEW] || !self.waived.is_empty()
    }

    /// Why its assessment does not stand on `tip`: it read another commit, or the brief alone, so
    /// the catalogue's defaults stand beside the stamps it names. None with no assessment, or one
    /// that does.
    pub fn stale(&self, tip: &str) -> Option<String> {
        let needs = self.needs.as_ref()?;
        let read = match needs.tip.as_deref() {
            Some(read) if read == tip || self.merges_since(read).is_some() => return None,
            Some(read) => short(read).to_string(),
            None => "the brief alone".into(),
        };
        Some(format!(
            "its assessment by {} read {read}, not the tip {}, so the catalogue's defaults stand \
             beside the stamps it names: an assessment lowers what a task needs only on the tip it \
             read",
            needs.by,
            short(tip)
        ))
    }

    /// The land's line saying what `slug` needs at `tip` and from where, then each stamp of `met`
    /// that stands, with its reader's detail.
    pub fn line(&self, slug: &str, tip: &str, met: &[(String, String)]) -> String {
        let whose = match &self.needs {
            Some(needs) if needs.tip.as_deref() == Some(tip) => {
                format!("its assessment by {}", needs.by)
            }
            Some(needs) => format!(
                "its assessment by {} {}{}",
                needs.by,
                needs.read(),
                (needs
                    .tip
                    .as_deref()
                    .and_then(|read| self.merges_since(read)))
                .unwrap_or_else(|| " and the catalogue's defaults".into())
            ),
            None => "the catalogue's defaults, no assessment".into(),
        };
        let mut line = format!(
            "land {slug}: it needs {} at {} ({whose})",
            said(&self.stamps),
            short(tip)
        );
        for (name, detail) in met {
            line.push_str(&format!("; {name}: {detail}"));
        }
        for waiver in &self.waived {
            line.push_str(&format!(
                "; {} waived by the gate decision of {}: {}",
                waiver.gate, waiver.by, waiver.why
            ));
        }
        line
    }

    /// What a missing stamp `name`'s detail adds where a waiver of it was given for another tip
    /// than `tip`: that it lifts nothing here.
    fn waived_elsewhere(&self, name: &str, tip: &str) -> Option<String> {
        let waiver = self.elsewhere.iter().find(|waiver| waiver.gate == name)?;
        Some(format!(
            "its waiver by {} was for {}, not the tip {}: a waiver is for one tip alone",
            waiver.by,
            short(waiver.tip.as_deref().unwrap_or_default()),
            short(tip)
        ))
    }

    /// What the landing's line of a task that needed no review adds: the stamps it needed and the
    /// whole `tip` they stood on, the commit its land vouched for, as an approve names one. The
    /// release run's candidate moves to it as to an approved commit ([`stood_at`]).
    pub fn stood(&self, tip: &str) -> String {
        format!("{STOOD}{}{STOOD_AT}{tip}", said(&self.stamps))
    }
}

/// How a landing's line says the stamps a task needed and the tip they stood on ([`Needed::stood`]).
const STOOD: &str = "; its needs (";
const STOOD_AT: &str = ") stood at ";

/// The tip a landing's `line` says the needed stamps stood on ([`Needed::stood`]); none on any
/// other line, an approve's or a landing's that went by one among them.
pub fn stood_at(line: &str) -> Option<&str> {
    let (_, rest) = line.split_once(STOOD)?;
    let (_, rest) = rest.split_once(STOOD_AT)?;
    super::named(rest).first().copied()
}

/// Why a task in `status` that needs no review is not ready to land, said to whom; none when it is
/// (in review or blocked: its executor's move to review says the work is ready). A task done is
/// judged by whether an approve stands on it, as the approval check reads it.
pub fn not_ready(slug: &str, status: &str) -> Option<(String, Option<&'static str>)> {
    match status {
        "review" | "blocked" | "done" => None,
        "cancelled" => Some((format!("{slug} is cancelled: nothing of it lands"), None)),
        _ => Some((
            format!(
                "{slug} is {status}: it needs no review, so it lands once its executor says the \
                 work is ready by moving it to review (`just tasks move {slug} review`)"
            ),
            Some("@executor"),
        )),
    }
}

/// What the stamps a land reads stand on.
pub struct Evidence<'a> {
    pub thread: &'a [Message],
    /// The recorder's runs, including history only when `tests` is needed.
    pub runs: Vec<Record>,
    /// The task and the work under it, whose runs are its own ([`family`]).
    pub ours: Vec<String>,
    /// The task's artifacts folder, where its pictures go ([`read::folder`]).
    pub folder: String,
    /// The main checkout, where the `owner` stamp reads the cards the task's branch posted
    /// ([`read::owner_at`]).
    pub main: PathBuf,
    /// The people of the task's owner who hold decide, and the person at the machine by the name
    /// they gave themselves ([`crate::people::with_machine`]), whose approve meets the `owner` stamp
    /// as the owner's does ([`read::owner_at_by`], [`Store::task_deciders`]): read only when `owner`
    /// is needed, and none of the board's where the task, the board's people or its map cannot be
    /// read, so the owner's approve, under either name, alone meets it then.
    pub deciders: Vec<String>,
    /// The person at the machine, once they gave themselves a name, read from the machine folder
    /// the land's environment names ([`crate::people::machine_person_in`]): among the deciders,
    /// and named by how they are shown in what the `owner` stamp's reading says.
    pub machine: Option<crate::people::MachinePerson>,
    /// The task and who held its roles ([`Store::ever_held`]), by which the reviewer's approve an
    /// owner's approve carries to the tip by is held to the land's rule for an approve
    /// ([`super::independent`]): read only when `owner` is needed, and none where the board cannot
    /// be read, when no carry stands.
    pub held: Option<(Task, Held)>,
}

impl<'a> Evidence<'a> {
    /// The evidence of the task `slug`, its `thread` read, for the stamps `needed`: the runs of the
    /// work folder the recorder keeps for `env`'s board ([`recorded::folder`]) and those the board
    /// keeps of every machine ([`Store::runs_of`]), and the tasks whose
    /// runs are the task's; the artifacts folder the main checkout `main` names; the task's
    /// deciders, read only when `owner` is needed.
    pub fn of(
        store: &Store,
        env: &Env,
        main: &Path,
        slug: &str,
        thread: &'a [Message],
        needed: &Needed,
    ) -> Evidence<'a> {
        let ours = family(store, slug);
        let board = store.runs_of(&ours, &[]).unwrap_or_default();
        let folder = recorded::folder(env);
        let runs = if needed.has(TESTS) {
            recorded::everywhere(folder.as_deref(), board)
        } else {
            recorded::going_everywhere(folder.as_deref(), board)
        };
        let artifacts = crate::project::artifacts(main).unwrap_or_else(|| "artifacts".into());
        // The person at the machine decides on every board, under the name they gave themselves
        // as under `owner`, which no row says.
        let (deciders, machine, held) = if needed.has(OWNER) {
            let machine = crate::people::machine_person_in(|name| {
                env.var(name).map(std::ffi::OsString::from)
            });
            let held = (store.get(slug).ok()).zip(store.ever_held(slug).ok());
            (
                crate::people::with_machine(store.task_deciders_of(slug), machine.as_ref()),
                machine,
                held,
            )
        } else {
            (Vec::new(), None, None)
        };
        Evidence {
            thread,
            runs,
            ours,
            folder: read::folder(&artifacts, slug),
            main: main.to_path_buf(),
            deciders,
            machine,
            held,
        }
    }

    /// The `owner` stamp at `tip` as the land reads it ([`read::owner_at_by`]), a carried approve
    /// held to the land's rule for an approve ([`owner_carried`]).
    pub fn owner(&self, thread: &[Message], tip: &str) -> Reading {
        let machine = self.machine.as_ref();
        let reading = read::owner_at_by(thread, tip, &self.main, &self.deciders, machine);
        owner_carried(reading, || self.held.clone())
    }

    /// A live run at this exact tip holds the land independently of the tests stamp. Every
    /// unfinished operation counts, even an older invocation of the same command.
    pub(super) fn in_flight(&self, tip: &str) -> Option<String> {
        in_flight(&self.runs, tip, &self.ours)
    }
}

/// Read only live work, not stamps or history, when the host already made the merge.
pub(super) fn live_at(store: &Store, env: &Env, slug: &str, tip: &str) -> Option<String> {
    let board = store.runs_of(&[], &[tip]).unwrap_or_default();
    let runs: Vec<_> = recorded::going_everywhere(recorded::folder(env).as_deref(), board)
        .into_iter()
        .filter(|run| run.commit.as_deref() == Some(tip))
        .collect();
    if runs.is_empty() {
        return None;
    }
    in_flight(&runs, tip, &family(store, slug))
}

fn in_flight(runs: &[Record], tip: &str, ours: &[String]) -> Option<String> {
    let runs: Vec<_> = runs
        .iter()
        .filter(|run| {
            run.state != recorded::Step::Finished
                && run.commit.as_deref() == Some(tip)
                && run.task.as_ref().is_some_and(|task| ours.contains(task))
        })
        .map(|run| {
            let by = run.handle.as_deref().unwrap_or("an unrecorded session");
            let detail = if run.state == recorded::Step::Queued {
                format!("is queued by {by}")
            } else {
                format!("is still running, started by {by}")
            };
            format!("`{}` (run {}) {detail}", run.label, run.operation_id)
        })
        .collect();
    (!runs.is_empty()).then(|| format!("recorded work at {}: {}", short(tip), runs.join("; ")))
}

/// Native refusal for work that has yet to finish, independent of which stamps are needed.
pub(super) fn running_refusal(line: String) -> super::Refusal {
    super::Refusal::to(
        line,
        "@executor",
        "Let the recorded work finish, then land it again".into(),
    )
}

/// The `owner` stamp `reading` as a land goes by it: where an owner's approve carries to the tip
/// by a reviewer's approve ([`read::Carry`]), met only where the land's rule for an approve takes
/// that reviewer's ([`super::independent`]), by the task and who held its roles (`held`, asked
/// only then, [`Store::ever_held`]); not met, saying why, where it is none a fresh reviewer gave,
/// or `held` cannot say whose it is. Any other reading is as it was. The land, the task page's
/// gate and the end of a hold on the owner's approve read a carry by this one rule, so none of
/// them takes an approve another refuses.
pub fn owner_carried(reading: Reading, held: impl FnOnce() -> Option<(Task, Held)>) -> Reading {
    let Some((reviewer, _)) = (reading.carry.as_ref()).and_then(|carry| carry.reviewer.clone())
    else {
        return reading;
    };
    let approve = super::Approval {
        by: reviewer,
        at: 0.0,
        text: String::new(),
        review_from: None,
    };
    let unfresh = match held() {
        Some((task, held)) => super::independent(&task, &approve, &held).err(),
        None => Some(format!(
            "whose approve {}'s is, the board cannot say",
            approve.by
        )),
    };
    match unfresh {
        None => reading,
        Some(why) => Reading {
            met: false,
            detail: format!("{}; {why}", reading.detail),
            ..reading
        },
    }
}

/// A stamp the task needs that does not stand at the tip: its name, and why, from its reader.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Missing {
    pub name: String,
    pub detail: String,
    /// Whether a fresh reviewer's approve of the tip gives it: the `owner` stamp, where the owner's
    /// approve of an earlier commit carries to the tip once one does ([`read::Carry`]), so the
    /// task waits on a reviewer and never on the owner.
    pub reviewer: bool,
}

/// What clears a red run of the `tests` stamp, after the red commands at `tip` are named.
fn clears(tip: &str) -> String {
    format!(
        "the newest qualifying run of each command counts: run that command green at {}, or \
         record an authorized decision naming the red run, tip, actor and reason; setting a red \
         aside supplies no green test evidence",
        short(tip)
    )
}

/// The `tests` stamp's detail where it does not stand at `tip`: each red command, with what
/// clears it, else the reader's own words.
fn tests_missing(
    evidence: &Evidence<'_>,
    tip: &str,
    detail: String,
    asides: &[crate::stamps::run_asides::Aside],
) -> String {
    let ours = |task: &str| evidence.ours.iter().any(|ours| ours == task);
    let reds = read::reds_with_asides(&evidence.runs, tip, ours, asides);
    if reds.is_empty() {
        return detail;
    }
    let named: Vec<String> = (reds.iter())
        .map(|(label, why)| format!("`{label}` ({why})"))
        .collect();
    let mut detail = format!(
        "red at {}: {}; {}",
        short(tip),
        named.join(", "),
        clears(tip)
    );
    let green: Vec<&str> = read::at_tip(&evidence.runs, tip, ours)
        .commands
        .iter()
        .filter(|command| {
            command.newest.state == recorded::Step::Finished && read::red(command.newest).is_none()
        })
        .map(|command| command.newest.label.as_str())
        .collect();
    detail.push_str("; record the checks closest to the change, not the whole suite");
    if !green.is_empty() {
        detail.push_str(&format!(
            "; already green at this tip: {}",
            green
                .iter()
                .map(|label| format!("`{label}`"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    detail
}

/// Whether a command the task ran at `at` is red there, with no decision setting it aside, or has
/// yet to finish.
fn unsettled(
    evidence: &Evidence<'_>,
    at: &str,
    asides: &[crate::stamps::run_asides::Aside],
) -> bool {
    let ours = |task: &str| evidence.ours.iter().any(|ours| ours == task);
    !read::reds_with_asides(&evidence.runs, at, ours, asides).is_empty()
        || (read::at_tip(&evidence.runs, at, ours).commands.iter())
            .any(|command| command.newest.state != recorded::Step::Finished)
}

/// Each stamp of `needed` but `review` (the land's own approval check) read at `tip` by its
/// reader, else at the commits that stand there ([`Needed::over`]): those that stand, with the
/// reader's detail, and those that do not.
pub fn standing(
    needed: &Needed,
    tip: &str,
    evidence: &Evidence<'_>,
) -> (Vec<(String, String)>, Vec<Missing>) {
    standing_with_asides(needed, tip, evidence, &[])
}

/// Task-aware standing, including decisions read from the reserved board field. The existing
/// `Evidence` and `standing` interface remains available to callers with no decisions.
pub fn standing_with_asides(
    needed: &Needed,
    tip: &str,
    evidence: &Evidence<'_>,
    asides: &[crate::stamps::run_asides::Aside],
) -> (Vec<(String, String)>, Vec<Missing>) {
    let (mut met, mut missing) = (Vec::new(), Vec::new());
    for name in needed.stamps.iter().filter(|name| *name != REVIEW) {
        let read = |at: &str| match name.as_str() {
            TESTS => Some(read::tests_with_asides(
                &evidence.runs,
                at,
                |task| evidence.ours.iter().any(|ours| ours == task),
                asides,
            )),
            PICTURES => Some(read::pictures(evidence.thread, at, &evidence.folder)),
            // Its reader carries the approve itself ([`read::Carry`]).
            OWNER if at == tip => Some(evidence.owner(evidence.thread, at)),
            _ => None,
        };
        let Some(reading) = read(tip) else { continue };
        // Not at the tip, it stands at the newest commit under merges of the default branch where
        // it does; a run there or at the tip that is red or unfinished is newer word of the tests.
        let mut at = tip;
        let mut stood = reading.met.then_some(reading.detail.clone());
        for from in &needed.over {
            if stood.is_some() || (name == TESTS && unsettled(evidence, at, asides)) {
                break;
            }
            at = from;
            stood = read(from).filter(|reading| reading.met).map(|reading| {
                let since = needed.merges_since(from).unwrap_or_default();
                format!("{}{since}", reading.detail)
            });
        }
        if let Some(detail) = stood {
            met.push((name.clone(), detail));
        } else {
            let mut detail = match name.as_str() {
                TESTS if unsettled(evidence, at, asides) => {
                    let detail = read(at).map_or(reading.detail, |reading| reading.detail);
                    tests_missing(evidence, at, detail, asides)
                }
                // The form that counts, with no picture's path in it: this line is posted on the
                // thread the stamp is read from, where a path would itself be the picture.
                PICTURES => format!(
                    "{}; what counts is one post with {tip} and the whole path of each picture, a \
                     file under {}",
                    reading.detail, evidence.folder
                ),
                _ => reading.detail,
            };
            if let Some(elsewhere) = needed.waived_elsewhere(name, tip) {
                detail = format!("{detail}; {elsewhere}");
            }
            missing.push(Missing {
                name: name.clone(),
                detail,
                reviewer: reading.carry.is_some(),
            });
        }
    }
    (met, missing)
}

/// Each raise among `decisions` read in the checkout `dir` at the tip `tip` and on the default
/// branch at `base` ([`gates::at`]): carried, where the tip's file sets the limit to the number
/// decided; not carried, where the tip holds the default branch's number still or one below it,
/// which lands, the decision having raised nothing and a limit lowered needing none; else the
/// refusal, a number above the default branch's that no decision gave, or a limit the tip or the
/// default branch no longer sets once. Said as the landing's line says each.
pub fn raises(
    dir: &Path,
    base: &str,
    tip: &str,
    decisions: &[Decision],
) -> Result<Vec<String>, String> {
    let mut said = Vec::new();
    for decision in decisions.iter().filter(|d| d.kind == Kind::Raise) {
        let to = decision.to.unwrap_or_default();
        let decided = format!("{} by {}", decision.said(), decision.by);
        let limit = Limit::parse(&decision.gate)?;
        let held = gates::at(dir, tip, &limit)
            .map_err(|why| format!("{decided}, but at the tip {}: {why}", short(tip)))?;
        if held == to {
            said.push(format!("{decided}, carried at {}", short(tip)));
            continue;
        }
        match gates::at(dir, base, &limit) {
            Ok(main) if held == main => {
                said.push(format!(
                    "{decided}, not carried: the tip {} holds {} as the default branch does",
                    short(tip),
                    grouped(held)
                ));
                continue;
            }
            Ok(main) if held < main => {
                said.push(format!(
                    "{decided}, not carried: the tip {} lowers it to {}, below the default \
                     branch's {}, which needs no decision",
                    short(tip),
                    grouped(held),
                    grouped(main)
                ));
                continue;
            }
            _ => {}
        }
        return Err(format!(
            "{decided}, but the tip {} sets it to {}, which no decision gave: a raise lands at \
             the number decided",
            short(tip),
            grouped(held)
        ));
    }
    Ok(said)
}

/// Whether the owner's approve is all `missing` holds: the task then waits on the owner alone. An
/// owner's approve that carries to the tip once a reviewer approves it ([`Missing::reviewer`])
/// waits on that reviewer.
pub fn owner_alone(missing: &[Missing]) -> bool {
    !missing.is_empty() && (missing.iter()).all(|stamp| stamp.name == OWNER && !stamp.reviewer)
}

/// Whether a fresh reviewer's approve of the tip is all `missing` holds ([`Missing::reviewer`]).
pub fn reviewer_alone(missing: &[Missing]) -> bool {
    !missing.is_empty() && missing.iter().all(|stamp| stamp.reviewer)
}

/// The refusal of a land of `slug` at `tip` for the stamps `missing`: the one line naming each and
/// who gives it (`tests` and `pictures` its executor, at the tip; `owner` the owner, on the task's
/// page, or a fresh reviewer at the tip where the owner's approve of an earlier commit carries to
/// it), and whom the thread's post is to: its executor when a stamp of its is missing, else its
/// orchestrator, which follows the task while it waits on the owner or staffs its reviewer.
pub fn refusal(slug: &str, tip: &str, missing: &[Missing]) -> (String, &'static str) {
    let said = |of: &dyn Fn(&Missing) -> bool| {
        (missing.iter())
            .filter(|stamp| of(stamp))
            .map(|stamp| format!("{} ({})", stamp.name, stamp.detail))
            .collect::<Vec<_>>()
    };
    let executors = said(&|stamp| stamp.name != OWNER);
    let reviewers = said(&|stamp| stamp.name == OWNER && stamp.reviewer);
    let owners = said(&|stamp| stamp.name == OWNER && !stamp.reviewer);
    let mut parts = Vec::new();
    if !executors.is_empty() {
        parts.push(format!(
            "{}, which its executor gives at that tip",
            executors.join(" and ")
        ));
    }
    if !reviewers.is_empty() {
        parts.push(format!(
            "{}, which a fresh reviewer gives at that tip",
            reviewers.join(" and ")
        ));
    }
    if !owners.is_empty() {
        parts.push(format!(
            "{}, which the owner gives on the task's page, or in chat for its orchestrator to \
             record (tasks owner-ok)",
            owners.join(" and ")
        ));
    }
    let to = if executors.is_empty() {
        "@orchestrator"
    } else {
        "@executor"
    };
    (
        format!(
            "{slug} lacks at its tip {} what it needs: {}",
            short(tip),
            parts.join("; ")
        ),
        to,
    )
}

#[cfg(test)]
mod tests;
