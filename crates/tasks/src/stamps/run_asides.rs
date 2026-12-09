//! A recorded decision about one red operation at one task tip. Validation and readers are
//! independent of who may give the decision; no command writes these until that authority is
//! decided (docs/workflow/analysis/needed-stamps.md, `red-run-authority`). A decision supplies no
//! green evidence. Its thread record, tests-stamp detail and landing line retain who and why.

use super::{read, short};
use crate::Message;
use crate::cli::machine_work::recorded::{self, Record, Step};
use serde::{Deserialize, Serialize};

const PREFIX: &str = "run-aside: ";
/// A dedicated board-written kind: ordinary messages and system lines may contain quoted data,
/// and must never be interpreted as a decision.
pub const KIND: &str = "run_aside";

/// One decision, bound to a task, an operation and a whole commit, never to a command label alone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Aside {
    pub task: String,
    pub run: String,
    pub tip: String,
    pub by: String,
    pub why: String,
    /// A claimed failing commit on the default branch, resolved by the writer before validation.
    pub main: Option<String>,
}

fn sha(text: &str) -> bool {
    matches!(text.len(), 40 | 64) && text.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// Resolve a claimed baseline to a full commit on the project's default branch. A writer uses
/// this before validating recorded results; a task's own head is not a baseline on main.
pub fn main_commit(repo: &std::path::Path, default: &str, named: &str) -> Result<String, String> {
    let commit = crate::sweep::git::rev(repo, &format!("{named}^{{commit}}"))
        .ok_or_else(|| format!("no commit {named} for the main claim"))?;
    let branch = format!("refs/heads/{default}");
    if !crate::sweep::git::succeeds(repo, &["merge-base", "--is-ancestor", &commit, &branch]) {
        return Err(format!("{} is not on {default}", short(&commit)));
    }
    Ok(commit)
}

impl Aside {
    /// Check the binding and the newest recorded result of the same command at the claimed
    /// baseline, where present. A green, unfinished or unstarted baseline cannot prove a failure.
    /// This validates evidence alone, and grants nobody permission to write a decision.
    pub fn checked<'a>(
        &self,
        runs: &'a [Record],
        tip: &str,
        ours: &dyn Fn(&str) -> bool,
    ) -> Result<(&'a Record, String), String> {
        if !sha(&self.tip)
            || self.tip != tip
            || !recorded::nonce(&self.run)
            || !ours(&self.task)
            || self.by.trim().is_empty()
            || self.why.trim().is_empty()
            || self.why.len() > recorded::MAX_TEXT
        {
            return Err(
                "a run decision needs one full tip, one operation, a named actor and a reason"
                    .into(),
            );
        }
        let run = runs
            .iter()
            .find(|run| run.operation_id == self.run)
            .ok_or("the recorded operation is not available")?;
        if run.commit.as_deref() != Some(tip)
            || !run.task.as_deref().is_some_and(ours)
            || run.state != Step::Finished
            || read::red(run).is_none()
            || read::refused(run).is_some()
        {
            return Err("the operation must be a finished red of this task at this tip".into());
        }
        let at_tip = read::at_tip(runs, tip, ours);
        if !at_tip
            .commands
            .iter()
            .any(|command| command.newest.operation_id == self.run)
        {
            return Err("a newer run of this command stands at the tip".into());
        }
        let baseline = match &self.main {
            None => "no main claim".into(),
            Some(main) => {
                if !sha(main) || main == tip {
                    return Err("a main claim names another full commit".into());
                }
                match read::newest_like(runs, main, run) {
                    None => format!(
                        "no recorded result of `{}` on main at {}",
                        run.label,
                        short(main)
                    ),
                    Some(baseline)
                        if baseline.state == Step::Finished && read::red(baseline).is_some() =>
                    {
                        format!("main {} red in run {}", short(main), baseline.operation_id)
                    }
                    Some(_) => {
                        return Err(format!(
                            "the newest recorded result of `{}` on main at {} is not a finished red",
                            run.label,
                            short(main)
                        ));
                    }
                }
            }
        };
        Ok((run, baseline))
    }

    /// The auditable thread record a writer may post only after checking its caller's authority.
    pub fn line(&self, runs: &[Record], ours: &dyn Fn(&str) -> bool) -> Result<String, String> {
        let detail = self.detail(runs, &self.tip, ours)?;
        Ok(format!(
            "{detail}\n{PREFIX}{}",
            serde_json::to_string(self).expect("a decision is JSON")
        ))
    }

    fn detail(
        &self,
        runs: &[Record],
        tip: &str,
        ours: &dyn Fn(&str) -> bool,
    ) -> Result<String, String> {
        let (run, baseline) = self.checked(runs, tip, ours)?;
        Ok(format!(
            "`{}` run {} set aside at {} by {}: {}; {baseline}",
            run.label,
            self.run,
            short(tip),
            self.by,
            self.why
        ))
    }
}

/// Valid decisions on the thread that still apply to the newest runs at `tip`. Plain chat
/// cannot give a decision, and a record copied from another task or actor cannot apply.
pub fn applied(
    thread: &[Message],
    runs: &[Record],
    tip: &str,
    ours: &dyn Fn(&str) -> bool,
) -> Vec<Aside> {
    let mut applied: Vec<Aside> = Vec::new();
    for post in thread.iter().filter(|post| post.kind == KIND) {
        let Some(text) = post
            .text
            .lines()
            .last()
            .and_then(|line| line.strip_prefix(PREFIX))
        else {
            continue;
        };
        let Ok(aside) = serde_json::from_str::<Aside>(text) else {
            continue;
        };
        if aside.by != post.sender
            || aside.task != post.slug
            || aside.checked(runs, tip, ours).is_err()
        {
            continue;
        }
        if let Some(old) = applied.iter_mut().find(|old| old.run == aside.run) {
            *old = aside;
        } else {
            applied.push(aside);
        }
    }
    applied
}

/// The reasons that remain part of the tests stamp and the landing line.
pub fn details(
    asides: &[Aside],
    runs: &[Record],
    tip: &str,
    ours: &dyn Fn(&str) -> bool,
) -> Vec<String> {
    asides
        .iter()
        .filter_map(|aside| aside.detail(runs, tip, ours).ok())
        .collect()
}

/// The suffix kept in a completed landing's thread line, for local, hosted and workflow lands.
pub fn landed(store: &crate::Store, env: &crate::cli::Env, slug: &str, tip: &str) -> String {
    let thread = store.thread(slug).unwrap_or_default();
    if !thread.iter().any(|post| post.kind == KIND) {
        return String::new();
    }
    let runs = recorded::folder(env)
        .map(|folder| recorded::runs(&folder))
        .unwrap_or_default();
    let family = super::family(store, slug);
    let ours = |task: &str| family.iter().any(|slug| slug == task);
    let asides = applied(&thread, &runs, tip, &ours);
    details(&asides, &runs, tip, &ours)
        .into_iter()
        .map(|detail| format!("; {detail}"))
        .collect()
}
