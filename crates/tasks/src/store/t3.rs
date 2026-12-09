//! Registration and observations for T3-owned delegates. A task session records the checkout,
//! but never owns a terminal. The opaque T3 recovery reference is in `restore`, leaving the
//! native conversation and pane empty for older terminal readers. `closed` says there is no open
//! pane, not that T3 finished. `closed_why` keeps the last observation. No observation changes
//! a task's roles, status or stamps.

use super::postgres::t3 as pg;
use super::statement::Statement;
use super::{Error, REFUSED, Store};
use serde_json::json;

pub(crate) const PREFIX: &str = "t3:";
pub(crate) const TERMINAL_OBSERVATIONS: [&str; 4] =
    ["completed", "failed", "cancelled", "interrupted"];

pub(crate) fn is_terminal_observation(state: &str) -> bool {
    TERMINAL_OBSERVATIONS.contains(&state)
}

pub(crate) fn external(row: &crate::rows::TaskSessionRow) -> bool {
    row.pane.is_empty() && row.claude_session.is_empty() && row.restore.starts_with(PREFIX)
}

pub(crate) fn terminal(row: &crate::rows::TaskSessionRow) -> bool {
    is_terminal_observation(&row.closed_why)
}

pub(crate) fn inbox_recovery(
    row: &crate::rows::TaskSessionRow,
    health: crate::health::Health,
) -> String {
    let slug = &row.slug;
    let handle = &row.handle;
    let state = &row.closed_why;
    let health = health.as_str();
    format!(
        "T3 observation {state}, board heartbeat {health}; check just tasks t3-status {slug} {handle} and just tasks inbox --as {handle}; if the delegate is unavailable and work remains, arrange a new delegate in T3"
    )
}

pub(crate) struct Delegate<'a> {
    pub slug: &'a str,
    pub handle: &'a str,
    pub role: &'a str,
    pub task_id: &'a str,
    pub thread_id: &'a str,
    pub worktree: &'a str,
    pub branch: &'a str,
    pub model: &'a str,
    pub tip: &'a str,
}

impl Store {
    pub(crate) fn register_t3(&self, actor: &str, d: &Delegate<'_>) -> Result<bool, Error> {
        let vars = self.acting(actor, self.now(), json!({
            "actor": actor, "task_id": d.task_id, "thread_id": d.thread_id, "slug": d.slug, "handle": d.handle, "role": d.role,
            "branch": d.branch,
            "worktree": d.worktree, "model": d.model,
            "binding": format!("{PREFIX}{}|{}|{}", d.task_id, d.thread_id, d.tip),
            "denied": format!("{REFUSED}only the task's orchestrator may register a delegate holding its assigned role"),
            "conflict": format!("{REFUSED}this handle or T3 delegate already has a different binding on this board"),
            "checkout_conflict": format!("{REFUSED}this checkout already has a nonterminal T3 delegate on this board"),
            "said": format!("registered T3 delegate {} as {} (task {}, thread {}, branch {}, initial tip {})",
                d.handle, d.role, d.task_id, d.thread_id, d.branch, d.tip),
        }));
        self.retrying(|| self.transact(Statement::from(pg::register()).posting(), vars.clone()))
    }

    pub(crate) fn observe_t3(
        &self,
        actor: &str,
        slug: &str,
        handle: &str,
        thread: &str,
        state: &str,
    ) -> Result<bool, Error> {
        let vars = self.acting(actor, self.now(), json!({
            "slug": slug, "handle": handle, "thread": thread, "state": state,
            "denied": format!("{REFUSED}only the task's orchestrator may report a T3 observation"),
            "missing": format!("{REFUSED}no matching T3 delegate for this handle and thread"),
            "ended": format!("{REFUSED}this T3 delegate already has a terminal observation"),
            "said": format!("T3 delegate {handle} ({thread}) observed {state}"),
        }));
        self.retrying(|| self.transact(Statement::from(pg::observe()).posting(), vars.clone()))
    }
}

pub(crate) struct Usage<'a> {
    pub slug: &'a str,
    pub thread: &'a str,
    pub codex: &'a str,
    pub checkout: &'a str,
    pub branch: &'a str,
    pub calls: &'a [crate::usage::codex::Call],
}

impl Store {
    pub(crate) fn record_t3_usage(&self, actor: &str, u: Usage<'_>) -> Result<u64, Error> {
        let vars = self.acting(actor, self.now(), json!({
            "slug": u.slug, "thread": u.thread, "codex": u.codex,
            "checkout": u.checkout, "branch": u.branch, "calls": u.calls,
            "moved": crate::stages::MOVED, "into_review": crate::stages::into_review(),
            "denied": format!("{REFUSED}usage requires the live T3 delegate holding its original working role at its registered checkout"),
            "conflict": format!("{REFUSED}the Codex rollout or T3 delegate already has a different usage binding"),
        }));
        self.retrying(|| self.transact(Statement::from(pg::usage()), vars.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::is_terminal_observation;

    #[test]
    fn terminal_observations_have_exact_spellings() {
        for state in ["completed", "failed", "cancelled", "interrupted"] {
            assert!(is_terminal_observation(state), "{state}");
        }
        for state in [
            "running",
            "waiting",
            "unobserved",
            "",
            "canceled",
            "Completed",
        ] {
            assert!(!is_terminal_observation(state), "{state}");
        }
    }
}
