//! Explicit handoff from the supported T3 delegate tools. A thread id is not a Codex callback.

use super::{Context, Stop};
use crate::store::t3::{Delegate, PREFIX};
use crate::{Store, git, sweep::git::rev};

fn id(value: &str) -> bool {
    (1..=128).contains(&value.len())
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':'))
}

pub(super) fn register(store: &Store, c: &mut Context) -> Result<(), Stop> {
    let slug = c.arg("slug");
    let handle = c.arg("handle");
    let role = c.arg("role");
    if !matches!(role.as_str(), "executor" | "reviewer") {
        return Err(Stop::Refused(
            "T3 registration requires executor or reviewer".into(),
        ));
    }
    let actor = c.actor()?;
    let task_id = c.arg("task_id");
    let thread_id = c.arg("thread_id");
    let model = c.arg("model");
    if !id(&task_id) || !id(&thread_id) || !id(&model) || !model.starts_with("gpt-") {
        return Err(Stop::Refused(
            "expected T3 ids and a Codex GPT model".into(),
        ));
    }
    let requested = c.env.cwd.join(c.arg("worktree"));
    let (worktree, branch) = git::checkout(&requested)
        .filter(|(top, branch)| {
            !branch.is_empty()
                && git::linked(top)
                && requested.canonicalize().as_ref().ok() == Some(top)
                && git::common_dir(top).is_ok_and(|common| {
                    git::common_dir(&c.env.cwd).is_ok_and(|ours| ours == common)
                })
        })
        .ok_or_else(|| {
            Stop::Refused("expected a branch in a separate worktree of this repository".into())
        })?;
    let checkout = worktree
        .to_str()
        .ok_or_else(|| Stop::Refused("worktree path must be UTF-8".into()))?;
    let tip =
        rev(&worktree, "HEAD").ok_or_else(|| Stop::Refused("worktree has no commit".into()))?;
    let added = store.register_t3(
        &actor,
        &Delegate {
            slug: &slug,
            handle: &handle,
            role: &role,
            task_id: &task_id,
            thread_id: &thread_id,
            worktree: checkout,
            branch: &branch,
            model: &model,
            tip: &tip,
        },
    )?;
    c.say(&format!(
        "{} T3 delegate {handle} on {slug}",
        if added {
            "registered"
        } else {
            "already registered"
        }
    ));
    Ok(())
}

pub(super) fn status(store: &Store, c: &mut Context) -> Result<(), Stop> {
    let slug = c.arg("slug");
    store.get(&slug)?;
    for row in store.task_sessions(&slug)? {
        let Some(external) = row
            .restore
            .strip_prefix(PREFIX)
            .filter(|_| crate::store::t3::external(&row))
        else {
            continue;
        };
        if c.parsed.get("handle").is_some_and(|h| h != row.handle) {
            continue;
        }
        let session = store.session(&row.handle)?;
        c.say(&format!(
            "{} {} {} {} {} {} — T3 observation {}; board heartbeat {:?}",
            row.handle,
            row.role,
            external,
            row.model,
            row.branch,
            row.worktree,
            row.closed_why,
            session.health
        ));
    }
    Ok(())
}

pub(super) fn observe(store: &Store, c: &mut Context) -> Result<(), Stop> {
    let state = c.arg("state");
    if !matches!(
        state.as_str(),
        "running" | "waiting" | "completed" | "failed" | "cancelled" | "interrupted"
    ) {
        return Err(Stop::Refused(
            "expected running, waiting, completed, failed, cancelled or interrupted".into(),
        ));
    }
    let changed = store.observe_t3(
        &c.actor()?,
        &c.arg("slug"),
        &c.arg("handle"),
        &c.arg("thread_id"),
        &state,
    )?;
    c.say(if changed {
        "recorded T3 observation"
    } else {
        "already recorded"
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::id;
    #[test]
    fn provider_words_cannot_break_the_binding_or_be_options() {
        assert!(id("delegate-99_42"));
        for word in ["", "two words", "a|b", "é", "abc/def", "abc\nxyz"] {
            assert!(!id(word), "{word:?}");
        }
        assert!(!id(&"a".repeat(129)));
    }
}
