//! Token usage recorded atomically with the beat of its bound session.
use super::{Pg, listed, rows};

/// `s_` is the beat's session. Choose one working role, add each usage sample, and answer where
/// they were counted: the handle, the task (`''`: none) and the role.
pub(in crate::store) const SPEND: &str = "DECLARE on_ record; slug_ text; role_ text; round_ bigint; x_ jsonb;
BEGIN
    SELECT r.slug, r.role INTO on_ FROM role r JOIN task t ON t.slug = r.slug
    WHERE r.handle = s_.handle AND r.role <> 'orchestrator' AND t.status NOT IN (SELECT jsonb_array_elements_text(v -> 'finished'))
    ORDER BY CASE r.role WHEN 'executor' THEN 0 WHEN 'reviewer' THEN 1 ELSE 2 END, t.priority, r.slug LIMIT 1;
    slug_ := coalesce(on_.slug, ''); role_ := coalesce(on_.role, s_.kind);
    round_ := CASE WHEN on_.slug IS NULL THEN 0 ELSE (SELECT count(*) + 1 FROM message WHERE slug = on_.slug AND kind = 'system' AND strpos(text, v ->> 'moved') > 0 AND right(text, length(v ->> 'into_review')) = v ->> 'into_review') END;
    FOR x_ IN SELECT jsonb_array_elements(v -> 'spent') LOOP
        INSERT INTO usage (id, handle, slug, role, model, speed, round, input, cache_write_5m, cache_write_1h, cache_read, output, calls, first, last)
        VALUES (jsonb_build_array(s_.handle, slug_, role_, x_ -> 'model', x_ -> 'speed', round_), s_.handle, slug_, role_, x_ ->> 'model', x_ ->> 'speed', round_,
            (x_ #>> '{tokens,input}')::bigint, (x_ #>> '{tokens,cache_write_5m}')::bigint, (x_ #>> '{tokens,cache_write_1h}')::bigint, (x_ #>> '{tokens,cache_read}')::bigint, (x_ #>> '{tokens,output}')::bigint, (x_ #>> '{tokens,calls}')::bigint, (v ->> 'now')::double precision, (v ->> 'now')::double precision)
        ON CONFLICT (id) DO UPDATE SET input = usage.input + EXCLUDED.input, cache_write_5m = usage.cache_write_5m + EXCLUDED.cache_write_5m, cache_write_1h = usage.cache_write_1h + EXCLUDED.cache_write_1h, cache_read = usage.cache_read + EXCLUDED.cache_read, output = usage.output + EXCLUDED.output, calls = usage.calls + EXCLUDED.calls, last = EXCLUDED.last;
    END LOOP;
    board_answer := jsonb_build_object('handle', s_.handle, 'slug', slug_, 'role', role_);
END;";

pub(in crate::store) fn spent_on() -> Pg<'static> {
    listed(
        "u",
        "usage u WHERE slug IN (SELECT jsonb_array_elements_text(v -> 'slugs'))",
        "u.handle, u.slug, u.role, u.model, u.speed, u.round",
    )
}
/// The rows spent on `slugs` and on their subtasks, and each such subtask's parent.
pub(in crate::store) fn spent_under() -> Pg<'static> {
    let slugs = "(SELECT jsonb_array_elements_text(v -> 'slugs'))";
    Pg::read(format!(
        "(WITH under AS (SELECT slug, parent FROM task WHERE parent IN {slugs}) \
         SELECT jsonb_build_object('rows', {}, 'under', coalesce((SELECT jsonb_agg(\
         jsonb_build_object('slug', slug, 'parent', parent) ORDER BY slug) FROM under), '[]')))",
        rows(
            "u",
            &format!("usage u WHERE u.slug IN {slugs} OR u.slug IN (SELECT slug FROM under)"),
            "u.id"
        )
    ))
}

pub(in crate::store) fn spent_by() -> Pg<'static> {
    listed(
        "u",
        "usage u WHERE handle IN (SELECT jsonb_array_elements_text(v -> 'handles'))",
        "u.id",
    )
}

/// The handle a key was bound to, one still on the board first, else the last that left.
pub(in crate::store) fn handle_of_key() -> Pg<'static> {
    Pg::read(
        "(SELECT to_jsonb(handle) FROM session WHERE agent = v ->> 'agent' ORDER BY left_at IS NULL DESC, left_at DESC LIMIT 1)",
    )
}

/// Whether a session launched on any of `slugs` is one whose calls no beat reads: its agent
/// conversation begins `v ->> 'unread'`, or its T3 rollout can only give a partial reading.
pub(in crate::store) fn unread_on() -> Pg<'static> {
    Pg::read(
        "to_jsonb(EXISTS (SELECT 1 FROM task_session l WHERE l.slug IN (SELECT jsonb_array_elements_text(v -> 'slugs')) AND (starts_with(l.claude_session, v ->> 'unread') OR (l.claude_session = '' AND l.pane = '' AND starts_with(l.restore, 't3:')))))",
    )
}

/// What a re-read of `handle`'s session reads of the board: the handle's kind, and each task the
/// threads name it on (and `on`), with its priority and its system and verdict lines.
pub(in crate::store) fn reread_history() -> Pg<'static> {
    Pg::read(
        "jsonb_build_object('kind', (SELECT kind FROM session WHERE handle = v ->> 'handle'), 'tasks', coalesce((SELECT jsonb_agg(jsonb_build_object('slug', t.slug, 'priority', t.priority, 'lines', coalesce((SELECT jsonb_agg(jsonb_build_object('sid', m.sid, 'kind', m.kind, 'text', m.text, 'ts', m.ts, 'sender', m.sender) ORDER BY m.sid) FROM message m WHERE m.slug = t.slug AND m.kind IN ('system', 'verdict')), '[]')) ORDER BY t.slug) FROM task t WHERE t.slug = v ->> 'on' OR EXISTS (SELECT 1 FROM message m WHERE m.slug = t.slug AND m.kind = 'system' AND strpos(m.text, v ->> 'handle') > 0)), '[]'))",
    )
}

/// A re-read's one write: each row's gain added; each moved row taken from the handle's tokens on
/// no task in the role it names (`from`), refused where those hold less of a kind than it takes; a
/// line by the actor on each task it names. Given by hand (`on`), only by the task's orchestrator.
pub(in crate::store) fn reread() -> Pg<'static> {
    Pg::script(format!(
        "{}
IF v ->> 'on' IS NOT NULL AND NOT EXISTS (SELECT 1 FROM role WHERE slug = v ->> 'on' AND handle = v ->> 'actor' AND role = 'orchestrator') THEN RAISE EXCEPTION '%', v ->> 'not_orchestrating'; END IF;
DECLARE x_ jsonb; id_ jsonb; from_ jsonb; line_ jsonb;
BEGIN
    FOR x_ IN SELECT jsonb_array_elements(v -> 'moved') LOOP
        from_ := jsonb_build_array(v -> 'handle', '', x_ -> 'from', x_ -> 'model', x_ -> 'speed', 0);
        UPDATE usage SET input = input - (x_ ->> 'input')::bigint, cache_write_5m = cache_write_5m - (x_ ->> 'cache_write_5m')::bigint, cache_write_1h = cache_write_1h - (x_ ->> 'cache_write_1h')::bigint, cache_read = cache_read - (x_ ->> 'cache_read')::bigint, output = output - (x_ ->> 'output')::bigint, calls = calls - (x_ ->> 'calls')::bigint
            WHERE id = from_ AND input >= (x_ ->> 'input')::bigint AND cache_write_5m >= (x_ ->> 'cache_write_5m')::bigint AND cache_write_1h >= (x_ ->> 'cache_write_1h')::bigint AND cache_read >= (x_ ->> 'cache_read')::bigint AND output >= (x_ ->> 'output')::bigint AND calls >= (x_ ->> 'calls')::bigint;
        IF NOT FOUND THEN RAISE EXCEPTION '%', v ->> 'short'; END IF;
    END LOOP;
    FOR x_ IN SELECT jsonb_array_elements((v -> 'add') || (v -> 'moved')) LOOP
        id_ := jsonb_build_array(v -> 'handle', x_ -> 'slug', x_ -> 'role', x_ -> 'model', x_ -> 'speed', x_ -> 'round');
        INSERT INTO usage (id, handle, slug, role, model, speed, round, input, cache_write_5m, cache_write_1h, cache_read, output, calls, first, last)
        VALUES (id_, v ->> 'handle', x_ ->> 'slug', x_ ->> 'role', x_ ->> 'model', x_ ->> 'speed', (x_ ->> 'round')::bigint,
            (x_ ->> 'input')::bigint, (x_ ->> 'cache_write_5m')::bigint, (x_ ->> 'cache_write_1h')::bigint, (x_ ->> 'cache_read')::bigint, (x_ ->> 'output')::bigint, (x_ ->> 'calls')::bigint, (x_ ->> 'first')::double precision, (x_ ->> 'last')::double precision)
        ON CONFLICT (id) DO UPDATE SET input = usage.input + EXCLUDED.input, cache_write_5m = usage.cache_write_5m + EXCLUDED.cache_write_5m, cache_write_1h = usage.cache_write_1h + EXCLUDED.cache_write_1h, cache_read = usage.cache_read + EXCLUDED.cache_read, output = usage.output + EXCLUDED.output, calls = usage.calls + EXCLUDED.calls, first = least(usage.first, EXCLUDED.first), last = greatest(usage.last, EXCLUDED.last);
    END LOOP;
    FOR line_ IN SELECT jsonb_array_elements(v -> 'lines') LOOP
        {}
    END LOOP;
END;",
        super::act(),
        super::logged("line_ ->> 'slug'", "v ->> 'actor'", "'system'", "line_ ->> 'text'", "NULL")
    ))
}
