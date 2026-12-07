//! Task-scoped registration and runtime observations for T3 delegates.

use super::{Pg, act, logged};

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
        AND closed_why NOT IN ('completed', 'failed', 'cancelled', 'interrupted'))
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
IF prior_.closed_why IN ('completed', 'failed', 'cancelled', 'interrupted')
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
    ))
}
