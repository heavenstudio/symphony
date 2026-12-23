//! The statement of `store/news.rs` on PostgreSQL.

use super::Pg;

/// The board's marker ([`super::schema::MARKER`]) without what moves for no news: the sessions'
/// revisions, which every heartbeat moves, and this connection's own row, as a waiter's look
/// writes only what it read.
const MARK: &str = "(SELECT coalesce(sum(last), 0) FROM counter WHERE id ->> 0 = 'board' \
    AND id <> jsonb_build_array('board', pg_backend_pid()))";

/// What a poll of the waiting session `v ->> 'handle'` reads: the mark, whether the session is
/// here, its channel's address, whether a line queued for it is due at `v`'s `now`, and, only
/// where the mark is not `v -> 'mark'`, what it could hear, each part through an index on the
/// session, its tasks or its posts:
///
/// - `watches`: it hears of more than its own tasks and posts, or of what time alone changes: an
///   orchestrator, a holder of an orchestrator role, a parent of a session still here, or one on a
///   task with a reservation, which lapses;
/// - `tasks`: each task it holds a role on, with its status and everyone's roles on it;
/// - `said`: the newest line to it, or of another's on one of those tasks. A line reaches a
///   session that orchestrates nothing in no other way (`Store::inbox_read`).
pub(in crate::store) fn news() -> Pg<'static> {
    let due = super::callbacks::pending_of("v");
    Pg::read(format!(
        "(WITH at AS MATERIALIZED (SELECT {MARK} AS mark),
    me AS (SELECT kind FROM session WHERE id = v -> 'handle' AND left_at IS NULL)
SELECT jsonb_build_object('mark', at.mark, 'here', EXISTS (SELECT 1 FROM me),
    'address', (SELECT doc -> 'address' FROM callback_state WHERE id = v -> 'handle'),
    'due', {due},
    'heard', CASE WHEN to_jsonb(at.mark) IS DISTINCT FROM v -> 'mark' THEN (
        WITH mine AS MATERIALIZED (SELECT DISTINCT slug FROM role WHERE handle = v ->> 'handle')
        SELECT jsonb_build_object(
            'watches', EXISTS (SELECT 1 FROM me WHERE kind = 'orchestrator')
                OR EXISTS (SELECT 1 FROM role WHERE handle = v ->> 'handle' AND role = 'orchestrator')
                OR EXISTS (SELECT 1 FROM session WHERE parent = v ->> 'handle' AND left_at IS NULL)
                OR EXISTS (SELECT 1 FROM mine JOIN role r ON r.slug = mine.slug WHERE r.expires IS NOT NULL),
            'tasks', coalesce((SELECT jsonb_agg(jsonb_build_array(t.slug, t.status,
                    (SELECT jsonb_agg(jsonb_build_array(r.handle, r.role) ORDER BY r.handle, r.role)
                        FROM role r WHERE r.slug = t.slug)) ORDER BY t.slug)
                FROM mine JOIN task t ON t.slug = mine.slug), '[]'),
            'said', greatest(
                (SELECT max(sid) FROM message WHERE recipient = v ->> 'handle'),
                (SELECT max(newest.sid) FROM mine CROSS JOIN LATERAL (
                    SELECT m.sid FROM message m WHERE m.slug = mine.slug AND m.sender <> v ->> 'handle'
                    ORDER BY m.sid DESC LIMIT 1) newest)))) END)
FROM at)"
    ))
}
