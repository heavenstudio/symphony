//! Task-scoped registration and runtime observations for T3 delegates.

use super::{Pg, act, logged};
use crate::store::t3::TERMINAL_OBSERVATIONS;

fn terminal_literals() -> String {
    // Only fixed vocabulary values enter the SQL. Keep IN/NOT IN so NULL stays unknown.
    format!("'{}'", TERMINAL_OBSERVATIONS.join("', '"))
}

pub(in crate::store) fn register() -> Pg<'static> {
    // The fenced registration checks the physical checkout independently of branch, role and
    // heartbeat. A terminal observation releases the checkout but not either provider ID.
    Pg::script(format!(
        "<<register_>>
DECLARE prior_ task_session;
BEGIN
{}
PERFORM 1 FROM task WHERE slug = v ->> 'slug' FOR UPDATE;
IF NOT EXISTS (SELECT 1 FROM role WHERE slug = v ->> 'slug'
                 AND handle = v ->> 'actor' AND role = 'orchestrator') OR
   NOT EXISTS (SELECT 1 FROM session WHERE handle = v ->> 'handle' AND left_at IS NULL)
THEN RAISE EXCEPTION '%', v ->> 'denied'; END IF;
SELECT * INTO prior_ FROM task_session WHERE id = jsonb_build_array(v -> 'slug', v -> 'handle');
IF FOUND THEN
    IF split_part(substr(prior_.restore, 4), '|', 1) = v ->> 'task_id'
        AND split_part(prior_.restore, '|', 2) = v ->> 'thread_id'
        AND starts_with(prior_.restore, 't3:') AND prior_.pane = '' AND prior_.claude_session = '' AND prior_.role = v ->> 'role'
        AND prior_.branch = v ->> 'branch' AND prior_.worktree = v ->> 'worktree'
        AND prior_.model = v ->> 'model'
    THEN board_answer := 'false'; EXIT register_; END IF;
    RAISE EXCEPTION '%', v ->> 'conflict';
END IF;
IF NOT EXISTS (SELECT 1 FROM role WHERE slug = v ->> 'slug'
        AND handle = v ->> 'handle'
        AND (expires IS NULL OR expires > (v ->> 'now')::double precision)
        AND (role = v ->> 'role' OR (role = 'reserved' AND v ->> 'role' = 'executor')))
THEN RAISE EXCEPTION '%', v ->> 'denied'; END IF;
-- Fence board-wide native identity under REPEATABLE READ. The loser retries its snapshot
-- before inspecting bindings, including ones written on a different task.
INSERT INTO counter (id, last) VALUES (to_jsonb('t3-registration'::text), 1)
    ON CONFLICT (id) DO UPDATE SET last = counter.last + 1;
IF EXISTS (SELECT 1 FROM task_session WHERE pane = '' AND claude_session = ''
        AND starts_with(restore, 't3:') AND (split_part(substr(restore, 4), '|', 1) = v ->> 'task_id'
            OR split_part(restore, '|', 2) = v ->> 'thread_id'))
THEN RAISE EXCEPTION '%', v ->> 'conflict'; END IF;
IF EXISTS (SELECT 1 FROM task_session WHERE worktree = v ->> 'worktree'
        AND pane = '' AND claude_session = '' AND starts_with(restore, 't3:')
        AND closed_why NOT IN ({terminal}))
THEN RAISE EXCEPTION '%', v ->> 'checkout_conflict'; END IF;
INSERT INTO task_session (id, slug, handle, role, claude_session, worktree, branch, pane, model, started, closed, closed_why, restore)
VALUES (jsonb_build_array(v -> 'slug', v -> 'handle'), v ->> 'slug', v ->> 'handle',
    v ->> 'role', '', v ->> 'worktree', v ->> 'branch', '', v ->> 'model',
    (v ->> 'now')::double precision, (v ->> 'now')::double precision, 'unobserved', v ->> 'binding');
{}
board_answer := 'true';
END register_;",
        act(),
        logged("v ->> 'slug'", "v ->> 'actor'", "'system'", "v ->> 'said'", "NULL"),
        terminal = terminal_literals(),
    ))
}

pub(in crate::store) fn observe() -> Pg<'static> {
    Pg::script(format!(
        "<<observe_>>
DECLARE prior_ task_session;
BEGIN
{}
PERFORM 1 FROM task WHERE slug = v ->> 'slug' FOR UPDATE;
IF NOT EXISTS (SELECT 1 FROM role WHERE slug = v ->> 'slug'
                 AND handle = v ->> 'actor' AND role = 'orchestrator')
THEN RAISE EXCEPTION '%', v ->> 'denied'; END IF;
SELECT * INTO prior_ FROM task_session WHERE id = jsonb_build_array(v -> 'slug', v -> 'handle')
    FOR UPDATE;
IF NOT FOUND OR NOT starts_with(prior_.restore, 't3:') OR prior_.pane <> '' OR prior_.claude_session <> ''
    OR split_part(prior_.restore, '|', 2) <> v ->> 'thread'
THEN RAISE EXCEPTION '%', v ->> 'missing'; END IF;
IF prior_.closed_why = v ->> 'state' THEN board_answer := 'false'; EXIT observe_; END IF;
IF prior_.closed_why IN ({terminal})
THEN RAISE EXCEPTION '%', v ->> 'ended'; END IF;
UPDATE task_session SET closed_why = v ->> 'state' WHERE id = prior_.id;
{}
board_answer := 'true';
END observe_;",
        act(),
        logged(
            "v ->> 'slug'",
            "v ->> 'actor'",
            "'system'",
            "v ->> 'said'",
            "NULL"
        ),
        terminal = terminal_literals(),
    ))
}

/// Checkpoint the owning rollout and add its new calls in the same transaction. The task lock
/// serializes this write with moves and registration. Lock the binding next, as observations do.
/// An observation can commit without changing the task row, so the binding lock is what forces
/// a stale repeatable-read snapshot to retry. The source counter fences reuse across bindings.
pub(in crate::store) fn usage() -> Pg<'static> {
    Pg::script(format!(
        "<<codex_usage_>>
DECLARE prior_ task_session; status_ text; round_ bigint; source_ jsonb; binding_ jsonb;
    offset_ bigint; next_ bigint; added_ bigint;
BEGIN
{}
SELECT status INTO status_ FROM task WHERE slug = v ->> 'slug' FOR UPDATE;
SELECT * INTO prior_ FROM task_session WHERE id = jsonb_build_array(v -> 'slug', v -> 'actor')
    FOR UPDATE;
IF NOT FOUND OR NOT starts_with(prior_.restore, 't3:') OR prior_.pane <> '' OR prior_.claude_session <> ''
    OR split_part(prior_.restore, '|', 2) <> v ->> 'thread'
    OR prior_.worktree <> v ->> 'checkout' OR prior_.branch <> v ->> 'branch'
    OR prior_.closed_why IN ({terminal})
    OR NOT ((prior_.role = 'executor' AND status_ = 'in_progress')
         OR (prior_.role = 'reviewer' AND status_ = 'review'))
    OR NOT EXISTS (SELECT 1 FROM role WHERE slug = prior_.slug AND handle = prior_.handle
                   AND role = prior_.role AND (expires IS NULL OR expires > (v ->> 'now')::double precision))
THEN RAISE EXCEPTION '%', v ->> 'denied'; END IF;

source_ := jsonb_build_array('codex-usage-source', v -> 'codex');
binding_ := jsonb_build_array('codex-usage-binding', prior_.restore);
SELECT last INTO offset_ FROM counter WHERE id = source_;
IF (offset_ IS NULL AND EXISTS (SELECT 1 FROM counter WHERE id = binding_))
    OR (offset_ IS NOT NULL AND NOT EXISTS (
        SELECT 1 FROM counter WHERE id = binding_ || jsonb_build_array(v -> 'codex')))
THEN RAISE EXCEPTION '%', v ->> 'conflict'; END IF;
SELECT max((x ->> 'end')::bigint) INTO next_ FROM jsonb_array_elements(v -> 'calls') AS x;
IF next_ IS NULL OR next_ <= coalesce(offset_, 0) THEN
    board_answer := '0'; EXIT codex_usage_;
END IF;
IF offset_ IS NULL THEN
    -- A logical board copy can include usage without its counters. Fail closed rather than
    -- counting the same session again if it still owns the same task after the copy.
    IF EXISTS (SELECT 1 FROM usage WHERE slug = prior_.slug AND handle = prior_.handle AND role = prior_.role)
    THEN RAISE EXCEPTION '%', v ->> 'conflict'; END IF;
    INSERT INTO counter (id, last) VALUES (source_, next_), (binding_, 1),
        (binding_ || jsonb_build_array(v -> 'codex'), 1)
        ON CONFLICT (id) DO NOTHING;
    -- A concurrent source claim can win on another task. Do not accept this write unless
    -- our own insert took all three marks.
    GET DIAGNOSTICS added_ = ROW_COUNT;
    IF added_ <> 3 THEN RAISE EXCEPTION '%', v ->> 'conflict'; END IF;
ELSE
    UPDATE counter SET last = next_ WHERE id = source_;
END IF;
SELECT count(*) + 1 INTO round_ FROM message WHERE slug = prior_.slug AND kind = 'system'
    AND strpos(text, v ->> 'moved') > 0 AND right(text, length(v ->> 'into_review')) = v ->> 'into_review';
IF EXISTS (SELECT 1 FROM message WHERE slug = prior_.slug AND kind = 'system'
    AND strpos(text, v ->> 'moved') > 0 AND right(text, length(v ->> 'into_review')) = v ->> 'into_review'
    AND sid > (SELECT min(sid) FROM message WHERE slug = prior_.slug AND kind = 'system'
        AND starts_with(text, 'registered T3 delegate ' || prior_.handle || ' as ')))
THEN RAISE EXCEPTION '%', v ->> 'denied'; END IF;
INSERT INTO usage (id, handle, slug, role, model, speed, round, input, cache_write_5m, cache_write_1h, cache_read, output, calls, first, last)
SELECT jsonb_build_array(prior_.handle, prior_.slug, prior_.role, x ->> 'model', x ->> 'speed', round_),
    prior_.handle, prior_.slug, prior_.role, x ->> 'model', x ->> 'speed', round_,
    sum((x #>> '{{tokens,input}}')::bigint), 0, 0, sum((x #>> '{{tokens,cache_read}}')::bigint),
    sum((x #>> '{{tokens,output}}')::bigint), count(*),
    (v ->> 'now')::double precision, (v ->> 'now')::double precision
FROM jsonb_array_elements(v -> 'calls') AS x WHERE (x ->> 'end')::bigint > coalesce(offset_, 0)
GROUP BY x ->> 'model', x ->> 'speed'
ON CONFLICT (id) DO UPDATE SET input = usage.input + EXCLUDED.input,
    cache_read = usage.cache_read + EXCLUDED.cache_read, output = usage.output + EXCLUDED.output,
    calls = usage.calls + EXCLUDED.calls, last = EXCLUDED.last;
board_answer := to_jsonb((SELECT count(*) FROM jsonb_array_elements(v -> 'calls') AS x
                         WHERE (x ->> 'end')::bigint > coalesce(offset_, 0)));
END codex_usage_;",
        act(),
        terminal = terminal_literals(),
    ))
}
