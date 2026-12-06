# Personal factory

`Factory::open(path)` opens authoritative SQLite in the application's private container.
`execute(&mut self, request: &str) -> Result<String, String>` takes JSON and returns JSON.
The C interface in `factory.h` wraps that result as `{ "ok": true, "value": ... }` or
`{ "ok": false, "error": "..." }`. Free every returned string with `symphony_factory_free`.
No database handle crosses the interface. SQLite is linked from the platform; this crate has
no HTTP listener, provider, subprocess or dependency on the hosted board.

Every command has `version: 1` and `op`. `list` returns `{version, factory, tasks}`; its
persisted random `factory` identity must be supplied in every other command. A task has
`id`, `title`, `body`, `revision`. IDs are opaque and belong to that factory.

| Operation | Additional input | Output under `result` |
| --- | --- | --- |
| `create` | `request_id`, `title`, `body` | `task` |
| `thread` | `task` | `task`, `messages: [{id, kind, text}]` |
| `message` | `request_id`, `task`, `expected_revision`, `text` | updated `task` |
| `preview` | `task` | `task`, `after` |
| `apply` | `request_id`, `task`, `expected_revision`, `after` | updated `task` |

Non-list successes return `{version: 1, factory, result}`. Request IDs identify writes;
repeating the same canonical JSON returns its original receipt without another mutation,
including after restart. Reusing the ID with different input fails. Native clients generate
a fresh UUID for each new write and retain it when retrying that write. Message and apply
increment the task revision. A stale revision, wrong authority, unknown task, invalid input
or modified approval fails without a partial write. A write transaction includes its receipt.
Concurrent stale writes are rejected or return SQLite busy, never silently overwrite.
Revisions are positive integers up to 9007199254740991, exact in JavaScript JSON consumers.
A write at that limit fails without changing the task or recording a receipt.

The local worker trims whitespace, uppercases the first Unicode character and adds terminal
punctuation to the task document. Preview is read-only. Apply recomputes the worker result
and checks the displayed content and revision before saving the document and thread receipt.
This deterministic tool is not model inference or arbitrary file editing. No UI implementation
was imported from T3; the selected thread interactions are reimplemented for this small slice.

Schema 1 is this crate's own personal-factory schema, not the PostgreSQL board schema or a
cache/synchronization format. Database identity persists with the database. The device's
container access is its local authorization boundary; remote credentials confer no local
privileges. A host's authenticated public API retains its own records, grants and revisions.
