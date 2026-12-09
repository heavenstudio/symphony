//! A recorded decision about one red operation at one task tip. Validation and readers are
//! independent of who may give the decision; no command writes these until that authority is
//! decided (docs/workflow/analysis/needed-stamps.md, `red-run-authority`). A decision supplies no
//! green evidence. Its reserved task field, audit line, tests detail and landing retain who and why.

use super::{read, short};
use crate::cli::machine_work::recorded::{self, Record, Step};
use serde::{Deserialize, Serialize};

/// The board's reserved task field, beside its assessments and gate decisions.
pub const FIELD: &str = "run_asides";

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
    /// The explicit baseline, or a commit named by the canonical `main at COMMIT` reason.
    /// A writer resolves this through `main_commit` before keeping the decision.
    pub fn main_claim(&self) -> Option<&str> {
        self.main.as_deref().or_else(|| self.reason_main())
    }

    fn reason_main(&self) -> Option<&str> {
        let (_, after) = self.why.split_once("main at ")?;
        let word = after
            .split_whitespace()
            .next()?
            .trim_matches(['`', '\'', '"', ',', '.', ';', ':', '(', ')', '[', ']']);
        (matches!(word.len(), 7..=64) && word.bytes().all(|byte| byte.is_ascii_hexdigit()))
            .then_some(word)
    }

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
        if let (Some(explicit), Some(mentioned)) = (self.main.as_deref(), self.reason_main()) {
            if !explicit
                .to_ascii_lowercase()
                .starts_with(&mentioned.to_ascii_lowercase())
            {
                return Err("the reason and the main claim name different commits".into());
            }
        }
        let baseline = match self.main_claim() {
            None => "no main claim".into(),
            Some(main) => {
                if !sha(main) || main.eq_ignore_ascii_case(tip) {
                    return Err("a main claim names another full commit".into());
                }
                let main = main.to_ascii_lowercase();
                match read::newest_like(runs, &main, run) {
                    None => format!(
                        "no recorded result of `{}` on main at {}",
                        run.label,
                        short(&main)
                    ),
                    Some(baseline)
                        if baseline.state == Step::Finished
                            && read::red(baseline).is_some()
                            && (baseline.exit_code.is_some() || baseline.signal.is_some()) =>
                    {
                        format!("main {} red in run {}", short(&main), baseline.operation_id)
                    }
                    Some(_) => {
                        return Err(format!(
                            "the newest recorded result of `{}` on main at {} is not a finished red",
                            run.label,
                            short(&main)
                        ));
                    }
                }
            }
        };
        Ok((run, baseline))
    }

    /// The auditable thread record a writer may post only after checking its caller's authority.
    pub fn line(&self, runs: &[Record], ours: &dyn Fn(&str) -> bool) -> Result<String, String> {
        self.detail(runs, &self.tip, ours)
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

/// Decisions kept in the reserved board field, bound to the task that holds them. Ordinary
/// messages, quoted JSON and a plugin's field never grant a decision.
pub fn of(
    fields: &std::collections::BTreeMap<
        String,
        std::collections::BTreeMap<String, serde_json::Value>,
    >,
    slug: &str,
) -> Vec<Aside> {
    fields
        .get(crate::red::FIELDS)
        .and_then(|board| board.get(FIELD))
        .and_then(|value| serde_json::from_value::<Vec<Aside>>(value.clone()).ok())
        .unwrap_or_default()
        .into_iter()
        .filter(|aside| aside.task == slug)
        .collect()
}

/// Recorded decisions that still apply to the newest red runs at this tip. The newest
/// decision about an operation is the one shown.
pub fn applied(
    decisions: &[Aside],
    runs: &[Record],
    tip: &str,
    ours: &dyn Fn(&str) -> bool,
) -> Vec<Aside> {
    let mut applied: Vec<Aside> = Vec::new();
    for aside in decisions
        .iter()
        .filter(|aside| aside.checked(runs, tip, ours).is_ok())
    {
        if let Some(old) = applied.iter_mut().find(|old| old.run == aside.run) {
            *old = aside.clone();
        } else {
            applied.push(aside.clone());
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
    let decisions = store
        .get(slug)
        .map(|task| of(&task.fields, slug))
        .unwrap_or_default();
    if decisions.is_empty() {
        return String::new();
    }
    let runs = recorded::folder(env)
        .map(|folder| recorded::runs(&folder))
        .unwrap_or_default();
    let family = super::family(store, slug);
    let ours = |task: &str| family.iter().any(|slug| slug == task);
    let asides = applied(&decisions, &runs, tip, &ours);
    details(&asides, &runs, tip, &ours)
        .into_iter()
        .map(|detail| format!("; {detail}"))
        .collect()
}
