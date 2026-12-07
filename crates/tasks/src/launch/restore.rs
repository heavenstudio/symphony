//! Resume recorded agent conversations while holding their session against concurrent closes.
//!
//! A session of an open task comes back to go on with its skill, as the execution attempt its
//! restore admits ([`super::attempts`]). One whose task is done or cancelled comes back to be asked
//! (a follow-up question, a post that waited): a closed task takes no attempt (the coordinator's
//! rule, [`stages::CLOSED`]), so its terminal starts with none, its first message names the task's
//! status and says the restore gave it no role ([`told`]), and the restore writes nothing of the
//! task: its status, roles and fields stay as they were, so no verdict or land goes by it. Its
//! terminal closes as any finished session's does ([`super::reap`]). So the restore line every
//! close records holds for a finished session too.

use super::attempts::Local;
use super::hc::{self, Hc, text_of};
use super::{
    Agent, GONE, LaunchError, Machine, Start, Started, agent_of, branch_exists, claude_args,
    cleanup, codex_args, git, gone, live_executor_in, pi_args, prompt_text, skill, start_confirmed,
    stream,
};
use crate::rows::TaskSessionRow;
use crate::stages;
use crate::store::unanswered::restorable;
use crate::{Error, Store, Task};
use std::collections::HashSet;
use std::path::Path;

/// Reopen every closed session of `slug` (or `handle`'s), and every open one whose pane is gone,
/// where it was, in a new terminal, resuming its conversation: to go on with its skill, or, where
/// `slug` is done or cancelled, to be asked ([`told`]).
pub fn restore(
    store: &Store,
    hc: &dyn Hc,
    m: &Machine,
    slug: &str,
    handle: Option<&str>,
    tab: Option<&str>,
) -> Result<Vec<Started>, Error> {
    let mut recorded = store.task_sessions(slug)?;
    let external = crate::store::t3::external;
    if recorded
        .iter()
        .any(|r| external(r) && handle.is_none_or(|h| h == r.handle))
        && !recorded
            .iter()
            .any(|r| !external(r) && handle.is_none_or(|h| h == r.handle))
    {
        return Err(Error::Refused(
            "T3 owns this delegate; restore it in T3, not in a terminal".into(),
        ));
    }
    recorded.retain(|r| !external(r));
    if let Some(handle) = handle
        && !recorded.iter().any(|s| s.handle == handle)
    {
        return Err(Error::Refused(format!(
            "{handle} has no recorded session on {slug}"
        )));
    }
    if recorded.is_empty() {
        return Err(Error::Refused(format!(
            "{slug} has no recorded sessions: it was not launched with `just tasks launch`"
        )));
    }
    let running: HashSet<String> = if recorded.iter().any(|s| s.closed.is_none()) {
        live_addresses(hc)?
    } else {
        HashSet::new()
    };
    let mut restored = Vec::new();
    for s in &recorded {
        if handle.is_some_and(|h| s.handle != h) || (s.closed.is_none() && !gone(&s.pane, &running))
        {
            continue;
        }
        restored.push(holding(store, hc, m, s, tab, &|task| Ok(told(task, s)))?);
    }
    Ok(restored)
}

/// What a restore tells `session`, by `task` as the restore read it: on an open task, to go on
/// with its skill; on a closed one, to answer on its thread what it is asked there, and, for the
/// executor of a task approved and not landed ([`crate::orchestration::unlanded`]), whose land may
/// still need its branch ([`super::approved`]), to mend that branch when asked. Never to claim,
/// move, give a verdict on or land anything.
fn told(task: &Task, session: &TaskSessionRow) -> String {
    let (handle, slug) = (&session.handle, &task.slug);
    let Some(status) = closed(task) else {
        return format!(
            "You were restored after your pane was closed. First run `just tasks callback --as \
             {handle}`, then `just tasks inbox --as {handle}` and continue /{} {slug}.",
            skill(&session.role)
        );
    };
    let unlanded = crate::orchestration::unlanded(task).is_some();
    let (status, mend) = if unlanded && session.role == "executor" {
        (
            "done, approved and not landed",
            " Mend your own branch when its land or its orchestrator asks (settle a conflict, a \
             red check at the approved tip) and post the tip.",
        )
    } else {
        (status, "")
    };
    format!(
        "You were restored after your pane was closed, to be asked: {slug} is {status}, and this \
         restore gave you no role on it. First run `just tasks callback --as {handle}`, then `just \
         tasks inbox --as {handle}`, and answer on its thread what you are asked there.{mend} \
         Claim, move, give a verdict on or land nothing."
    )
}

/// `task`'s status where it is closed (done or cancelled): a status that takes no execution
/// attempt, the coordinator's own rule.
fn closed(task: &Task) -> Option<&str> {
    let status = task.status.as_str();
    stages::CLOSED.contains(&status).then_some(status)
}

/// The reviewers recorded on `slug` that never said `just tasks leave`, newest first: those a
/// reviewer launch goes back to ([`resume_reviewer`]). A quiet one whose task went back to
/// `in_progress` reads left by its health, and is one of them.
pub(super) fn recorded_reviewers(store: &Store, slug: &str) -> Result<Vec<TaskSessionRow>, Error> {
    let mut stayed = Vec::new();
    for record in store.task_sessions(slug)?.into_iter().rev() {
        if record.role != "reviewer" || crate::store::t3::external(&record) {
            continue;
        }
        let left = match store.session(&record.handle) {
            Ok(session) => session.row.left_at.is_some(),
            Err(Error::Refused(_)) => true,
            Err(problem) => return Err(problem),
        };
        if !left {
            stayed.push(record);
        }
    }
    Ok(stayed)
}

/// What a reviewer launch on `slug` does with its recorded reviewers ([`recorded_reviewers`]):
/// refused while one still runs in a terminal (its handle's, or the one its open record names),
/// naming it and the launch's `--beside WHY`; the newest with a conversation a restore can resume
/// ([`restorable`]) is resumed ([`resume_reviewer`]); none, and a new reviewer starts.
pub(super) fn reviewer_to_resume(
    store: &Store,
    hc: &dyn Hc,
    slug: &str,
) -> Result<Option<TaskSessionRow>, Error> {
    let recorded = recorded_reviewers(store, slug)?;
    let live = if recorded.iter().any(|r| r.closed.is_none()) {
        live_addresses(hc)?
    } else {
        HashSet::new()
    };
    for record in recorded {
        let open_in =
            (record.closed.is_none() && live.contains(&record.pane)).then(|| record.pane.clone());
        if let Some(terminal) = running_as(hc, &record.handle)?.or(open_in) {
            let (board, handle) = (store.board_command(), &record.handle);
            return Err(Error::Refused(format!(
                "{handle} reviews {slug} and still runs in terminal {terminal}: give it the new tip \
                 on the thread ({board} say {slug} TEXT --to @reviewer), or close it ({board} close \
                 {slug} {handle}) and launch again to resume it, or launch another beside it \
                 saying why ({board} launch {slug} --role reviewer --beside WHY)"
            )));
        }
        if restorable(&record) {
            return Ok(Some(record));
        }
    }
    Ok(None)
}

/// Resume `record`, the reviewer a launch on its task goes back to ([`reviewer_to_resume`]): its
/// own conversation, under its own handle, in its recorded worktree and on its model, in a new
/// terminal, as a restore resumes it, told `/review-task SLUG HANDLE` (then `prompt`): its skill
/// judges the new tip from there and takes the role again unless it holds it.
pub(super) fn resume_reviewer(
    store: &Store,
    hc: &dyn Hc,
    m: &Machine,
    record: &TaskSessionRow,
    prompt: &str,
    tab: Option<&str>,
) -> Result<Started, Error> {
    let agent = agent_of(&record.claude_session);
    let text = prompt_text(&record.slug, &record.handle, prompt, agent, &record.role);
    // A task that closed since its launch read it resumes no reviewer, as it takes no attempt.
    let told = |task: &Task| match closed(task) {
        Some(status) => Err(Error::Refused(format!(
            "{} is {status}: no reviewer is resumed on it",
            task.slug
        ))),
        None => Ok(text.clone()),
    };
    holding(store, hc, m, record, tab, &told)
}

/// What a restore tells its session, by its task as the restore reads it, or why it restores none.
type Told<'a> = &'a dyn Fn(&Task) -> Result<String, Error>;

/// Restore `session`, telling it what `told` says, held for the whole restore as a close holds it:
/// neither starts while the other runs, and each of its writes lands only while it still holds it.
fn holding(
    store: &Store,
    hc: &dyn Hc,
    m: &Machine,
    session: &TaskSessionRow,
    tab: Option<&str>,
    told: Told<'_>,
) -> Result<Started, Error> {
    let hold = store.take_session(&session.handle, "a restore")?;
    let started = restore_one(store, hc, m, session, tab, hold, told);
    let released = store.release_session(&session.handle, hold);
    let started = started?;
    released?;
    Ok(started)
}

/// Restore `session`, closed or in a pane that is gone, while it holds it, its first message what
/// `told` says of its task. On an open task it is an execution attempt; on a closed one, none.
fn restore_one(
    store: &Store,
    hc: &dyn Hc,
    machine: &Machine,
    session: &TaskSessionRow,
    tab: Option<&str>,
    hold: u64,
    told: Told<'_>,
) -> Result<Started, Error> {
    let slug = session.slug.as_str();
    if !restorable(session) {
        return Err(Error::Refused(format!(
            "{} has no recorded conversation id: its conversation cannot be resumed (start it again \
             with `just tasks launch`)",
            session.handle
        )));
    }
    // An agent turned off, or whose program this machine lacks, is not started again: its record
    // stays closed ([`super::off`]).
    let agent = agent_of(&session.claude_session);
    if let Some(why) = machine.refusing(store, agent)? {
        return Err(Error::Refused(format!(
            "no restore of {}: {why}",
            session.handle
        )));
    }
    // Through a recipe an agent runs unasked, a record names a folder it makes again and starts an
    // agent in: only one in the project ([`super::Bounds`]), whenever the record was written, and
    // used as the check resolved it, not resolved again.
    let worktree = match &machine.bounds {
        Some(bounds) => bounds
            .admit(
                &format!("{}'s recorded worktree", session.handle),
                Path::new(&session.worktree),
            )
            .map_err(Error::Refused)?
            .to_string_lossy()
            .into_owned(),
        None => session.worktree.clone(),
    };
    if let Some(terminal) = running_as(hc, &session.handle)? {
        return Err(Error::Refused(format!(
            "{} still runs in terminal {terminal}: close it before restoring",
            session.handle
        )));
    }
    if let Some(handle) = live_executor_in(store, Path::new(&session.worktree))?
        && handle != session.handle
    {
        return Err(Error::Refused(format!(
            "{} has live executor {handle}: cannot restore another agent there",
            session.worktree
        )));
    }
    if session.closed.is_none() {
        // A pane that is gone (a herdr pane from before hc): its closure is said first, once:
        // a close that recorded it meanwhile said it already.
        store.close_task_session_as(
            session,
            GONE,
            &cleanup::restore_line(slug, &session.handle),
            hold,
        )?;
    }
    if !Path::new(&worktree).is_dir() {
        if !session.branch.is_empty() && branch_exists(&machine.root, &session.branch) {
            git(
                &machine.root,
                &["worktree", "add", &worktree, &session.branch],
            )?;
        } else {
            git(
                &machine.root,
                &["worktree", "add", "--detach", &worktree, "main"],
            )?;
        }
    }
    // A Pi agent the board could not hear is not started again: its record stays closed.
    if let Some(why) = super::off::unheard(agent.name(), Path::new(&worktree)) {
        return Err(Error::Refused(format!(
            "no restore of {}: {why}",
            session.handle
        )));
    }
    let conversation = super::bare(&session.claude_session);
    if !store.renew_session(&session.handle, hold)? {
        return Err(Error::Refused(format!(
            "another close or a restore of {} took its session over, so the restore starts no \
             terminal",
            session.handle
        )));
    }
    let local = Local::new(store, hc, crate::workflow::board_service("restore"));
    let task = store.get(slug)?;
    let text = told(&task)?;
    let text = text.as_str();
    let args = match agent {
        Agent::Codex => {
            let mut args = codex_args(&session.model, None, &session.handle, machine);
            args.extend(["resume".into(), conversation.into()]);
            args
        }
        // Its message goes on its command line too ([`pi_args`]).
        Agent::Pi => pi_args(&session.model, None, ["--session", conversation], text),
        Agent::Claude => claude_args(
            &session.model,
            None,
            &session.handle,
            &machine.mode,
            ["--resume", &session.claude_session],
        ),
    };
    // A closed task takes no attempt: its session comes back to be asked, outside the history.
    let attempt = match closed(&task) {
        Some(_) => None,
        None => Some(
            local
                .follow(
                    &task,
                    &session.role,
                    &session.handle,
                    &worktree,
                    text,
                    conversation,
                )?
                .id,
        ),
    };
    let mut terminal = String::new();
    // The terminal this restore started and cannot use goes, and its attempt, if any, ends
    // cancelled. The problem is what the caller must hear.
    let abandon = |terminal: &str, why: &str| match &attempt {
        Some(attempt) => {
            let _ = local.abandon(attempt, hc, terminal, why);
        }
        None if !terminal.is_empty() => {
            let _ = hc.close(terminal);
        }
        None => {}
    };
    let started = start_confirmed(
        hc,
        machine,
        &mut terminal,
        &Start {
            cwd: &worktree,
            handle: &session.handle,
            stream: tab
                .filter(|t| !t.is_empty())
                .unwrap_or(stream(&session.role)),
            agent,
            resumed_codex: agent == Agent::Codex,
            args,
            text,
        },
        attempt.as_deref().map(|id| (&local, id)),
    );
    let message = started
        .and_then(|message| {
            if let Some(attempt) = &attempt {
                local.running(attempt, Some(conversation))?;
            }
            Ok(message)
        })
        .inspect_err(|problem| abandon(&terminal, &problem.to_string()))?;
    // Reopened and revived only while the restore still holds the session and the record is the
    // one read: else the record says what holds, the terminal this one started goes, and it
    // records nothing.
    let reopened = store.reopen_task_session_as(session, &terminal, hold);
    if !matches!(reopened, Ok(true)) {
        let why = match reopened {
            Err(Error::Refused(why)) => why,
            Err(problem) => {
                abandon(&terminal, &problem.to_string());
                return Err(problem);
            }
            Ok(_) => format!("{}'s record changed", session.handle),
        };
        abandon(&terminal, &format!("{why} while it was restored"));
        return Err(Error::Refused(format!(
            "{why} while it was restored, so the restore records nothing and terminal \
             {terminal}, which it started, is killed"
        )));
    }
    if message == super::startup::Message::Working {
        let thread = session
            .claude_session
            .strip_prefix(crate::launch::CODEX)
            .expect("a resumed Codex turn");
        let delivery = match hc.queue_codex(thread, text) {
            Ok(()) => {
                "restore message queued for when it is idle; delivery is not yet confirmed".into()
            }
            Err(problem) => format!(
                "restore message queue was not confirmed: {problem}; do not resend without checking the conversation"
            ),
        };
        return Err(Error::Refused(format!(
            "{} resumed in terminal {terminal} and is still working; kept alive with its record reopened; {delivery}",
            session.handle
        )));
    }
    let row = store
        .task_sessions(slug)?
        .into_iter()
        .find(|x| x.handle == session.handle)
        .ok_or_else(|| {
            Error::Refused(format!(
                "{} has no recorded session on {slug}",
                session.handle
            ))
        })?;
    Ok(Started { row, resumed: true })
}

/// The addresses of this board's live terminals.
fn live_addresses(hc: &dyn Hc) -> Result<HashSet<String>, LaunchError> {
    Ok(hc
        .terminals()?
        .iter()
        .filter(|t| text_of(t, "state") == "live")
        .map(|t| text_of(t, "address"))
        .collect())
}

/// The live terminal `handle` still runs in, by its name or its `symphony.handle` label, if any.
fn running_as(hc: &dyn Hc, handle: &str) -> Result<Option<String>, LaunchError> {
    let labelled = hc.listed(&[format!("{}={handle}", hc::HANDLE_LABEL)], false)?;
    let named = hc.live()?;
    Ok(labelled
        .iter()
        .chain(named.iter().filter(|t| text_of(t, "name") == handle))
        .map(|t| text_of(t, "address"))
        .next())
}
