//! A rule's write on PostgreSQL: the actor, the gone witnesses and the incoming role holders fenced
//! before their task changes.

use super::logged;

/// `handles` (rows of one text) fenced in their order, each session's revision written once, so a
/// write that decided on them meets every other that did ([`super::fence`]).
pub(in crate::store) fn fenced(handles: &str) -> String {
    format!(
        "INSERT INTO session_revision (id, last, writes) \
    SELECT to_jsonb(w.handle), 0, 1 FROM ({handles}) AS w (handle) ORDER BY w.handle \
    ON CONFLICT (id) DO UPDATE SET writes = coalesce(session_revision.writes, 0) + 1;"
    )
}

/// Stale unless every session `v -> 'seen'` names is at the `last_seen` it was read at.
pub(in crate::store) const SEEN: &str = "IF EXISTS (SELECT 1 FROM jsonb_array_elements(v -> 'seen') AS g \
        WHERE (SELECT last_seen FROM session WHERE handle = g ->> 'handle') \
            IS DISTINCT FROM (g ->> 'last_seen')::double precision) THEN \
    RAISE EXCEPTION 'stale'; \
END IF;";

/// Whether a session `v -> 'add'` gives a role has left: the sessions read by `session_handle`, all
/// of them by one condition (`= ANY`), whatever number the server guesses a list holds.
pub(in crate::store) const ADDED_GONE: &str = "EXISTS (SELECT 1 FROM session s \
        WHERE s.handle = ANY (ARRAY(SELECT a ->> 'handle' FROM jsonb_array_elements(v -> 'add') AS a)) \
        AND s.left_at IS NOT NULL)";

/// The rule's write: stale unless the actor is there and has not left, the task is at the version
/// read and every session it took to be gone is as it was read; then the actor, the witnesses
/// and the incoming holders fenced, the actor seen, the roles dropped and added, the task moved
/// on, and its line (`say`) on the thread.
pub(in crate::store) fn write() -> String {
    writing(true)
}

/// The same write for a session (`acts`) or a person authenticated by the store's host. A
/// person's write keeps the task and witness fences, and neither needs nor creates a session.
pub(in crate::store) fn writing(acts: bool) -> String {
    let actor = if acts {
        "IF NOT EXISTS (SELECT 1 FROM session WHERE handle = v ->> 'actor' AND left_at IS NULL) THEN \
    RAISE EXCEPTION 'stale'; \
END IF; "
    } else {
        ""
    };
    let touch = if acts {
        "UPDATE session SET last_seen = greatest(last_seen, (v ->> 'now')::double precision) \
    WHERE handle = v ->> 'actor'; "
    } else {
        ""
    };
    let acting = if acts {
        "SELECT v ->> 'actor' UNION "
    } else {
        ""
    };
    format!(
        "{actor}IF (SELECT version FROM task WHERE slug = v ->> 'slug') IS DISTINCT FROM (v ->> 'version')::bigint THEN \
    RAISE EXCEPTION 'stale'; \
END IF; \
{SEEN} \
{} \
{touch}DELETE FROM role WHERE id IN (SELECT jsonb_build_array(v ->> 'slug', d ->> 'handle', d ->> 'role') \
    FROM jsonb_array_elements(v -> 'drop') AS d); \
IF {ADDED_GONE} THEN \
    RAISE EXCEPTION 'stale'; \
END IF; \
INSERT INTO role (id, slug, handle, role, since, expires) \
    SELECT jsonb_build_array(v ->> 'slug', a ->> 'handle', a ->> 'role'), a ->> 'slug', \
        a ->> 'handle', a ->> 'role', (a ->> 'since')::double precision, \
        (a ->> 'expires')::double precision \
    FROM jsonb_array_elements(v -> 'add') AS a \
    ON CONFLICT (id) DO UPDATE SET (slug, handle, role, since, expires) \
        = (EXCLUDED.slug, EXCLUDED.handle, EXCLUDED.role, EXCLUDED.since, EXCLUDED.expires); \
UPDATE task SET version = version + 1, status = coalesce(v ->> 'status', status), \
    updated = coalesce((v ->> 'updated')::double precision, updated) WHERE slug = v ->> 'slug'; \
IF v ? 'say' THEN \
    {} \
END IF;",
        fenced(&format!(
            "{acting}SELECT g ->> 'handle' FROM jsonb_array_elements(v -> 'seen') AS g \
        UNION SELECT a ->> 'handle' FROM jsonb_array_elements(v -> 'add') AS a"
        )),
        logged(
            "v ->> 'slug'",
            "v ->> 'actor'",
            "v -> 'say' ->> 'kind'",
            "v -> 'say' ->> 'text'",
            "v -> 'say' ->> 'recipient'"
        )
    )
}
