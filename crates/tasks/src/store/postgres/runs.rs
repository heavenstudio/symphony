//! The statements of `store/runs.rs` on PostgreSQL, over the table of [`crate::schema::RUNS`]. Each
//! time is the database's own clock, so no machine's decides which run is still going.

/// The table the step defines, which a write of a run names.
pub(in crate::store) const TABLES: [&str; 1] = ["run"];

/// The operation `v -> 'id'`'s `record`, as it is now: over what the board held of it, unless that
/// says it finished and this does not say how its command ended. One that finished drops up to a
/// hundred rows not written for `v ->> 'keep'` seconds.
pub(in crate::store) const WRITE: &str = "INSERT INTO run (id, doc) VALUES (v -> 'id', jsonb_build_object( \
        'at', extract(epoch FROM clock_timestamp()), 'record', v -> 'record')) \
    ON CONFLICT (id) DO UPDATE SET doc = EXCLUDED.doc \
        WHERE run.doc #>> '{record,state}' <> 'finished' \
            OR coalesce(run.doc #>> '{record,exit_code}', run.doc #>> '{record,signal}') IS NULL \
                AND coalesce(EXCLUDED.doc #>> '{record,exit_code}', \
                    EXCLUDED.doc #>> '{record,signal}') IS NOT NULL; \
IF v #>> '{record,state}' = 'finished' THEN \
    DELETE FROM run WHERE id IN (SELECT id FROM run WHERE (doc ->> 'at')::double precision \
            < extract(epoch FROM clock_timestamp()) - (v ->> 'keep')::double precision \
        LIMIT 100 FOR UPDATE SKIP LOCKED); \
END IF; \
board_answer := 'true'::jsonb;";

/// The records of the runs for the tasks `v -> 'tasks'`, at the commits `v -> 'commits'` and at the
/// commit of main a run of those tasks was set aside by, by id: each that finished, and each other
/// written in the last `v ->> 'going'` seconds. Read only where the board has the table.
macro_rules! records {
    () => {
        "coalesce((SELECT jsonb_agg(doc -> 'record' ORDER BY id) FROM run
        WHERE (doc #>> '{record,task}' = ANY (ARRAY(SELECT jsonb_array_elements_text(v -> 'tasks')))
            OR doc #>> '{record,commit}' = ANY (ARRAY(
                SELECT jsonb_array_elements_text(v -> 'commits')
                UNION SELECT aside ->> 'main' FROM task,
                    jsonb_array_elements(coalesce(fields #> '{_board,run_asides}', '[]')) aside
                WHERE slug = ANY (ARRAY(SELECT jsonb_array_elements_text(v -> 'tasks'))))))
        AND (doc #>> '{record,state}' = 'finished' OR (doc ->> 'at')::double precision
            > extract(epoch FROM clock_timestamp()) - (v ->> 'going')::double precision)), '[]')"
    };
}

/// [`records`], none on a board without the step.
pub(in crate::store) const READ: &str = concat!(
    "board_answer := '[]'::jsonb;
IF to_regclass('run') IS NOT NULL THEN
    board_answer := ",
    records!(),
    ";
END IF;"
);

/// [`records`] beside an answer that is an object, as its `runs`, where `v` names tasks and the
/// board has the step.
pub(in crate::store) const BESIDE: &str = concat!(
    "
IF v ? 'tasks' AND to_regclass('run') IS NOT NULL THEN
    board_answer := board_answer || jsonb_build_object('runs', ",
    records!(),
    ");
END IF;"
);
