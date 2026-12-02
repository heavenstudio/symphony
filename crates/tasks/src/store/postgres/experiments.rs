//! The statements of `store/experiments.rs` on PostgreSQL: the experiments' reads, their opening,
//! a reading or an end written fenced on what it read, the count of an experiment's landed tasks,
//! the top-level task a task runs its arm on, in one read of its line ([`TOP_LEVEL`]), and the arm
//! a filing takes in its own write ([`ARMED`]). The row keyed `["open"]`, which no name
//! is, names the open experiment: every open and every end writes it, so two opens never pass each
//! other (`lib.rs`, a write decides on what it read).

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

/// The top-level task of the line of `v ->> 'slug'` (`crate::experiment::top_level`), by its
/// slug and its own fields: the task itself where it has no parent, else the last of its parents
/// up to `v ->> 'line'` of them, each by its key; null where the board holds no such task. One
/// read of the line's rows alone, never their roles or the sessions on them, whatever its depth.
pub(in crate::store) const TOP_LEVEL: Pg<'static> = Pg::Read(Cow::Borrowed(
    "coalesce((WITH RECURSIVE line AS (\
        SELECT t.slug, t.parent, t.fields, 0 AS up FROM task t WHERE t.slug = v ->> 'slug' \
        UNION ALL SELECT p.slug, p.parent, p.fields, line.up + 1 FROM line \
            JOIN task p ON p.slug = line.parent WHERE line.up < (v ->> 'line')::int) \
    SELECT jsonb_build_object('slug', line.slug, 'fields', coalesce(line.fields, '{}'::jsonb)) \
        FROM line ORDER BY line.up DESC LIMIT 1), 'null'::jsonb)",
));

/// The open experiment's arm for a filing, in the filing's own write before its task is written
/// (`super::work::create`): the open row joined to its record, read only where the board has the
/// table (`Statement::reading_where_present`), so a board without the step files as one with none
/// open. With one open, an arm given by hand (`arm`) is refused in `armed`'s words, the
/// experiment's name for its `%s`; else, where the filing takes an arm (`takes`,
/// `crate::experiment::takes`), `v` gains `arm`, `trial` where the first bit of the SHA-256 of the
/// slug is 1 (`crate::experiment::arm_of`), else `control`, and `experiment`, its name, which the
/// filing writes as the task's board fields. A trial task's `body` gains the trial's lines, as its
/// record keeps them, under `trial_head` (`crate::experiment::briefed`): the body as filed up to
/// `kept`, its characters before its trailing whitespace, so the body is sent once.
pub(in crate::store) const ARMED: &str = "DECLARE
    open_ jsonb;
    lines_ text;
BEGIN
    IF to_regclass('experiments') IS NOT NULL THEN
        SELECT e.doc INTO open_ FROM experiments o JOIN experiments e ON e.id = o.doc -> 'name'
            WHERE o.id = '[\"open\"]'::jsonb;
    END IF;
    IF open_ IS NOT NULL AND v ? 'arm' THEN
        RAISE EXCEPTION '%', format(v ->> 'armed', open_ ->> 'name');
    END IF;
    IF open_ IS NOT NULL AND (v ->> 'takes')::boolean THEN
        v := v || jsonb_build_object('experiment', open_ -> 'name', 'arm',
            CASE WHEN get_byte(sha256(convert_to(v ->> 'slug', 'UTF8')), 0) >= 128
                THEN 'trial' ELSE 'control' END);
        lines_ := coalesce(open_ #>> '{trial,lines}', '');
        IF v ->> 'arm' = 'trial' AND lines_ <> '' THEN
            v := jsonb_set(v, '{body}', to_jsonb(
                CASE WHEN (v ->> 'kept')::int = 0 THEN ''
                    ELSE left(v ->> 'body', (v ->> 'kept')::int) || E'\\n\\n' END
                || format(v ->> 'trial_head', open_ ->> 'name') || E'\\n' || lines_));
        END IF;
    END IF;
END;";
