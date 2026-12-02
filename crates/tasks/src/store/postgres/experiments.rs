//! The statements of `store/experiments.rs` on PostgreSQL: the experiments' reads, their opening,
//! a reading or an end written fenced on what it read, and the count of an experiment's landed
//! tasks. The row keyed `["open"]`, which no name is, names the open experiment: every open and
//! every end writes it, so two opens never pass each other (`lib.rs`, a write decides on what it
//! read).

use super::Pg;
use std::borrow::Cow;

/// Every experiment, newest first, or none where the board lacks the step that defines the table.
pub(in crate::store) const ALL: Pg<'static> = Pg::Script(
    Cow::Borrowed(
        "board_answer := '[]'::jsonb;
IF to_regclass('experiments') IS NOT NULL THEN
    board_answer := coalesce((SELECT jsonb_agg(doc ORDER BY (doc ->> 'opened')::double precision DESC,
        doc ->> 'name') FROM experiments WHERE id <> '[\"open\"]'::jsonb), '[]'::jsonb);
END IF;",
    ),
    None,
);

/// The open experiment, or null: none open, or a board without the step.
pub(in crate::store) const OPEN: Pg<'static> = Pg::Script(
    Cow::Borrowed(
        "board_answer := 'null'::jsonb;
IF to_regclass('experiments') IS NOT NULL THEN
    board_answer := coalesce((SELECT e.doc FROM experiments o JOIN experiments e ON e.id = o.doc -> 'name'
        WHERE o.id = '[\"open\"]'::jsonb), 'null'::jsonb);
END IF;",
    ),
    None,
);

/// The experiment `doc` opened under `name`, from the task `from`: `{"opened": true}`, or what
/// refused it, `{"refused": "open", "name": …}` while another is open, `"taken"` for a name used
/// before, `"from"` for a task the board does not hold.
pub(in crate::store) fn open() -> Pg<'static> {
    Pg::script(
        "
IF EXISTS (SELECT 1 FROM experiments WHERE id = '[\"open\"]'::jsonb AND doc ? 'name') THEN
    board_answer := jsonb_build_object('refused', 'open',
        'name', (SELECT doc -> 'name' FROM experiments WHERE id = '[\"open\"]'::jsonb));
ELSIF EXISTS (SELECT 1 FROM experiments WHERE id = v -> 'name') THEN
    board_answer := '{\"refused\": \"taken\"}'::jsonb;
ELSIF NOT EXISTS (SELECT 1 FROM task WHERE slug = v ->> 'from') THEN
    board_answer := '{\"refused\": \"from\"}'::jsonb;
ELSE
    INSERT INTO experiments (id, doc) VALUES ('[\"open\"]'::jsonb, jsonb_build_object('name', v -> 'name'))
        ON CONFLICT (id) DO UPDATE SET doc = jsonb_build_object('name', v -> 'name');
    INSERT INTO experiments (id, doc) VALUES (v -> 'name', v -> 'doc');
    board_answer := '{\"opened\": true}'::jsonb;
END IF;
",
    )
}

/// The experiment `name` written as `doc`, only while it is open and its readings are still
/// `readings` many: whether it was. A `doc` that ends it leaves none open.
pub(in crate::store) fn write() -> Pg<'static> {
    Pg::script(
        "
WITH updated AS (
    UPDATE experiments SET doc = v -> 'doc'
    WHERE id = v -> 'name' AND NOT (doc ? 'ended')
        AND jsonb_array_length(coalesce(doc -> 'readings', '[]'::jsonb)) = (v ->> 'readings')::int
    RETURNING 1
) SELECT to_jsonb(EXISTS(SELECT 1 FROM updated)) INTO board_answer;
IF board_answer = 'true'::jsonb AND (v -> 'doc') ? 'ended' THEN
    UPDATE experiments SET doc = '{}'::jsonb WHERE id = '[\"open\"]'::jsonb AND doc -> 'name' = v -> 'name';
END IF;
",
    )
}

/// How many top-level tasks of the experiment `name` are done.
pub(in crate::store) const LANDED: Pg<'static> = Pg::Read(Cow::Borrowed(
    "(SELECT to_jsonb(count(*)) FROM task WHERE parent IS NULL AND status = 'done' \
        AND fields #>> '{_board,experiment}' = v ->> 'name')",
));
