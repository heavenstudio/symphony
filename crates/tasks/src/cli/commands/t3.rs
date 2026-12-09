//! Explicit handoff from the supported T3 delegate tools. A thread id is not a Codex callback.

use super::{Context, Stop};
use crate::store::t3::{Delegate, PREFIX, TERMINAL_OBSERVATIONS, is_terminal_observation};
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
    if !matches!(state.as_str(), "running" | "waiting") && !is_terminal_observation(&state) {
        let [first @ .., last] = TERMINAL_OBSERVATIONS;
        return Err(Stop::Refused(format!(
            "expected running, waiting, {} or {last}",
            first.join(", ")
        )));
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

// The provider owns the rollout location. Look only in its dated sessions tree for an
// exact ID, and decline ambiguous paths instead of selecting by modification time.
fn rollout(home: &std::path::Path, codex: &str) -> Option<std::path::PathBuf> {
    fn directories(
        path: &std::path::Path,
        digits: usize,
    ) -> impl Iterator<Item = std::path::PathBuf> + use<> {
        std::fs::read_dir(path)
            .into_iter()
            .flatten()
            .filter_map(move |entry| {
                let entry = entry.ok()?;
                let name = entry.file_name();
                let name = name.to_str()?;
                (name.len() == digits
                    && name.bytes().all(|b| b.is_ascii_digit())
                    && entry.file_type().ok()?.is_dir())
                .then(|| entry.path())
            })
    }
    let suffix = format!("-{codex}.jsonl");
    let days = directories(&home.join("sessions"), 4)
        .flat_map(|year| directories(&year, 2))
        .flat_map(|month| directories(&month, 2));
    let mut matches = days
        .flat_map(|day| std::fs::read_dir(day).into_iter().flatten().flatten())
        .filter(|entry| {
            entry.file_type().is_ok_and(|kind| kind.is_file())
                && entry
                    .file_name()
                    .to_str()
                    .is_some_and(|name| name.starts_with("rollout-") && name.ends_with(&suffix))
        });
    let found = matches.next()?.path();
    matches.next().is_none().then_some(found)
}

fn record_usage(
    store: &Store,
    env: &super::Env,
    actor: &str,
    slug: &str,
    explicit: Option<&str>,
) -> Result<Option<u64>, Stop> {
    let session = || -> Option<_> {
        let thread = env.var("T3CODE_THREAD_ID").filter(|v| id(v))?;
        let codex = env.var("CODEX_THREAD_ID").filter(|v| id(v))?;
        let path = if let Some(explicit) = explicit {
            env.cwd.join(explicit)
        } else {
            let home = env
                .var("CODEX_HOME")
                .map(std::path::PathBuf::from)
                .or_else(|| {
                    env.var("HOME")
                        .map(|home| std::path::Path::new(home).join(".codex"))
                })?;
            rollout(&home, codex)?
        };
        let (top, branch) = git::checkout(&env.cwd)?;
        let file = std::fs::File::open(path).ok()?;
        let calls = crate::usage::codex::read(std::io::BufReader::new(file), codex, top.to_str()?)?;
        (!calls.is_empty()).then_some((thread, codex, top, branch, calls))
    };
    let Some((thread, codex, top, branch, calls)) = session() else {
        return Ok(None);
    };
    let added = store.record_t3_usage(
        actor,
        crate::store::t3::Usage {
            slug,
            thread,
            codex,
            checkout: top.to_str().unwrap_or_default(),
            branch: &branch,
            calls: &calls,
        },
    )?;
    Ok(Some(added))
}

pub(super) fn usage(store: &Store, c: &mut Context) -> Result<(), Stop> {
    let added = record_usage(
        store,
        c.env,
        &c.actor()?,
        &c.arg("slug"),
        c.parsed.get("transcript"),
    )?;
    c.say(&added.map_or_else(
        || "Codex usage unavailable; no calls recorded".into(),
        |count| format!("recorded {count} new Codex usage calls"),
    ));
    Ok(())
}

/// Usage never gates a working transition. Only the explicit command reports refusals.
pub(super) fn sample_usage(store: &Store, c: &Context, actor: &str, slug: &str) {
    let _ = record_usage(store, c.env, actor, slug, None);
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
