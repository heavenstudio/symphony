# The store

The selected storage design is **C: authoritative SQLite for a standalone factory and
authoritative PostgreSQL for a shared factory**. A phone can run its own factory offline or
connect to a shared factory through its API. The local store owns tasks, agents, approvals and
tool receipts; it is not a remote read cache. Selecting factories requires no database
replication or distributed sync. [The storage decision](#merge-store) and the
[local-factory requirement](../../engineering/analysis/local-and-remote-factories.md) define these
two modes on iOS, Android, macOS, Linux and Windows.

[Symphony's Rust backend](../../engineering/analysis/merge-one-backend.md#merge-backend-authority)
remains the application authority. Selected T3 thread views and interaction logic use its owned
session contract; this choice does not require T3's Node server or its SQLite file. Today's board
still uses PostgreSQL. The SQLite board port, both engines' migrations and the shared-factory API
remain implementation work. The original A recommendation, option comparison and staged-port
analysis below are historical evidence, not a requirement to run PostgreSQL on every device.

A trial rewrote for SQLite the 62 distinct statements behind a mix of 12 board commands and the
server's read of the board each second. None translated one to one, though their answers agreed on
both engines (run, one replay each). A move would rewrite 243 places in the store's code that build
a statement (counted at `b28ecf796`), 14 functions and 27 triggers (a judgement from counts, not a
sizing). On a board copy of 1,020 tasks, the store's own work cost a median of 13.91 ms of CPU a
command on SQLite and 22.02 ms on PostgreSQL (run, n=3 runs an engine). Both leave out the
board's own client; SQLite's, about 63% of PostgreSQL's, is a throwaway Python client's with logic
moved out of the database, and does not carry over. Under a stress load of 60 processes sending
commands with no pause, PostgreSQL failed 32, 104 and 174 commands in three 20 s runs at that size,
and SQLite none ([the store trial](#the-store-trial)). Almost all were connections refused at the board's limit of
64 connections, which the board's client does not retry: the client's fault, not the engine's.

The Symphony was read at commit `b28ecf796` and checked again at `b67d872b2`, and T3 Code at
`ec128fa4f9`; code was read, not run, unless said. Both trials ran on a loaded machine and never ran
the board's own program on SQLite ([how it was measured](#how-it-was-measured)).
[The card](#merge-store) under [the choice](#the-choice) retains the original options and the
reply selecting C. The trials measure the stated workloads, not the selected Rust implementation.

## What each system keeps

The Symphony is this repository's Rust server, and T3 Code a TypeScript server with web and desktop
clients for coding agents
([the two architectures](../../engineering/analysis/merge-architectures.md)). The Symphony's board
is its record of work, where coding agents take tasks (each one piece of work) and write on each
task's thread; PostgreSQL, which holds it, is a database server run on every machine with a board.
Neither system keeps all its state in one file. The Symphony:

| Store | What it holds | Engine | Where | Who writes it | How its schema changes |
|---|---|---|---|---|---|
| The board | tasks, threads, sessions (agents' presences on the board), roles, deliveries, settings, people: 37 tables (30 in `TABLES`, `crates/tasks/src/store/postgres/schema.rs:125`, and 7 from the added steps, the seventh `experiments`, `crates/tasks/src/schema.rs:201`), 14 functions and the triggers they drive | PostgreSQL 18 or later, the machine's own programs | one cluster (PostgreSQL's data folder and its server) per repository, in the git common dir (the git folder every worktree of the repository shares) | every `tasks` process, one connection each; the server, in process; `agent-send`; the detached dispatcher and land processes | a numbered contract (`crates/tasks/src/schema.rs:95`, version 28 and seven added steps), each step one transaction under an advisory lock (a lock PostgreSQL holds by name, so one step runs at a time; `crates/tasks/src/store/postgres/opening.rs:95`) |
| Cards and documents | decisions, comments, the project's documents | Markdown text | the project's own files, committed in git | the server's owner saves; agents on their branches | the format itself |
| The machine folder | the project registry, people, sign-in, notices, releases | JSON and TOML files | one folder per machine | the server and its commands | none |
| Asks and the chat outbox | the owner's short-lived questions about a document and agents' answers; owner messages saved while the board is out of reach | SQLite, driven by the `sqlite3` program (`crates/symphony/src/asks.rs`) | `artifacts/asks/asks.db` in the main checkout | the Symphony's programs, through `sqlite3` | none: a shape check (`crates/symphony/src/callbacks.rs`) |
| Run lines, reports, day files | recorded builds and tests, agent activity, board health | JSON lines | the git common dir | the recorder and the server; the day files also `tasks reread`, the command that counts a session's calls once by hand, under a `.lock` file in their folder that the server's hourly roll-up shares (`crates/tasks/src/reports.rs:571`) | a schema number in each line |

The Symphony already keeps one small SQLite file, the asks file, with no migration framework. On
the board, a command is one process and one connection (`crates/tasks/src/pg.rs:8-10`, read, not
run).

T3 Code's one database is `statev2.sqlite`, in the `userdata` folder of a T3 Code home, the data
folder a T3 Code server keeps its state in (its base directory, `--base-dir`; by default a folder
inside the account's home folder, not that home folder itself)
(`t3code/apps/server/src/config.ts:154`); its numbered migrations are steps that each change the
tables. It was 1.2 MB new and up to 35.0 MB
after the evaluation's trials; its size in long real use is not known. The server writes it
through one writer connection and reads through four, and T3 Code's command-line commands write it
from their own processes, waiting up to 5 s on a busy file
(`t3code/apps/server/src/persistence/Sqlite.ts:53`, lines 71-72): no one program does every write.
T3 Code, as [the two architectures](../../engineering/analysis/merge-architectures.md) reconcile
its stores:

| Store | What it holds | Engine | Who writes it | How its schema changes |
|---|---|---|---|---|
| `statev2.sqlite` | the event log `orchestration_events`, of which events older than one day that the read tables already hold are pruned every 6 h; the tables its pages read, which are the source of truth; an outbox of effects (work, such as starting an agent's turn, written with a change and run after it commits); a word-search table (FTS5, SQLite's full-text index); sign-in sessions; workflows (automations); scheduled tasks: 64 tables at the commit read | SQLite through Node's built-in `node:sqlite`, in WAL mode (commits go first to a write-ahead log, a file beside the database) with `synchronous = NORMAL` | the server's writer thread; T3 Code's command-line processes; the service launcher, which restores its snapshot when an update's trial start (a new version's first start) fails; `t3 doctor`, T3 Code's repair command, which compacts the file | 122 numbered migrations, recorded in a ledger, the table `effect_sql_migrations` that lists the steps run, one transaction each |
| `server-owner.sqlite` | nothing: a lock | SQLite used as a lock | held by the server for its life; a command-line process takes it to run pending migrations, for `t3 doctor`'s repairs, and for a local `t3 project` or `t3 auth` change when no server answers | none |
| `settings.json`, `keybindings.json` | the server's settings (92 top-level keys) and key bindings | JSON | the server; clients through its RPC | defaults on every key |
| `secrets/` | signing keys and credentials | files readable by the user alone | the server | none |
| `attachments/` | files added to threads | files | the server | none |
| Checkpoint refs | one snapshot commit when an agent's turn starts and when it ends | git refs in the project's repository | the server | none |
| Browser storage | client settings, drafts, cached projections | localStorage and IndexedDB | the web client | a version in each key's name |

All but the last two sit in the `userdata/` folder of a T3 Code home, one per user by default. The
one day of events kept is set at
`t3code/apps/server/src/orchestration-v2/ProjectionMaintenance.ts:55`. `synchronous = NORMAL`
flushes the write-ahead log to disk at checkpoints rather than at each commit, and its comment
accepts that an operating system crash or a power loss can roll back the commits made after the last
checkpoint (`t3code/apps/server/src/persistence/Sqlite.ts:80-82`); `FULL`, the other setting the
store trial ran, flushes at each commit. The server's writes pass one at a time through a semaphore
and open with `BEGIN IMMEDIATE` (`t3code/packages/shared/src/nodeSqliteClient.ts:929`, lines
1120-1121), and its four readers are a pool (line 355). All of this is read, not run. How the two
systems' storage features meet is in [the feature map](../../product/analysis/merge-feature-map.md).

### PostgreSQL installed with Paperclip

Paperclip at `7636441c46` can start a PostgreSQL process under its instance directory or connect
to an external database. Its macOS development launch used the embedded PostgreSQL 18 path.
After the first start the trial counted 354 tables including the migration journal, whose 512
rows account for 512 of the database’s 516 rows. The data directory occupied 106,712 KB on disk.
That measures a fresh Paperclip install. It establishes a way to package PostgreSQL with a local
product. The SQLite contention measurements below remain the direct evidence for the Symphony
board’s writers. [Paperclip startup trial](../../product/analysis/paperclip-evaluation.md#paperclip-run)
and [database selection](https://github.com/paperclipai/paperclip/blob/7636441c46/server/src/index.ts#L540).

## What the board asks of PostgreSQL

Each row is a use the board makes of PostgreSQL that SQLite lacks or does differently (PL/pgSQL is
PostgreSQL's language for code run inside the database). The second column counts lines and files
in `crates/tasks/src/` where a count applies (counted at `b28ecf796`); what each use does is read,
not run.

| Use | How much | Where | What it does for the board |
|---|---|---|---|
| REPEATABLE READ (each transaction reads one snapshot), a conflict retried for up to 30 s | set on every connection | `crates/tasks/src/pg.rs:13`, `crates/tasks/src/pg.rs:324`; `PATIENCE` at `crates/tasks/src/store/mod.rs:123` | two writers run side by side; the one that met the other's change fails at commit and is decided again |
| Row locks (`FOR UPDATE`, `FOR SHARE`) | 28 lines, 10 files | `crates/tasks/src/store/postgres/guard.rs:37` | hold a row read for the write that follows |
| Advisory locks | 5 lines, 2 of them production | `crates/tasks/src/store/postgres/opening.rs:95` | one schema step at a time; a hosted session's slot |
| Request variables (`set_config`, `current_setting`) | 14 lines, 5 files | `crates/tasks/src/store/postgres/mod.rs:254` | hand a command's arguments to every statement of its transaction |
| `DO` blocks | 5 production sites (and 5 test lines) | `crates/tasks/src/store/postgres/mod.rs:412`, the block every write runs in | a write decides inside the database, in one block |
| `RAISE EXCEPTION` | 132 lines, 25 files | `crates/tasks/src/store/postgres/guard.rs:40` | a refusal or a stale read ends the block |
| Functions and triggers | 14 functions (12 PL/pgSQL, 2 SQL) and 27 triggers in the dumped schema | `crates/tasks/src/store/postgres/schema.rs:443-871` | keep the change marker (below), each sender's newest message on a task, the search words, and the rule that a task's workflow position changes only with its recorded step (`crates/tasks/src/store/postgres/schema.rs:494-495`) |
| JSON | `jsonb_` functions on 542 lines in 47 files | every statement module | rows key by a JSON id; reads build their answers as JSON |
| Word search | one GIN index (PostgreSQL's index for word search); a tokenizer with `regexp_matches` and `normalize` | `crates/tasks/src/store/postgres/schema.rs:403` | search over the words of tasks and messages |
| `LATERAL`, `COLLATE` | 7 lines; 13 lines | reads and the tokenizer | joins per row; byte-order and Unicode sorting |
| Catalog lookups | 24 lines, 10 files | `to_regclass`, `pg_catalog`; `PRESENT` at `crates/tasks/src/store/statement.rs:36` | check what the schema holds; a statement declared to read a table of an added step behind `to_regclass`, and never to write it, runs on a board without that table (`crates/tasks/src/store/statement.rs:79-87`) |
| The change marker, a number that moves with every write | a counter row per connection, keyed by `pg_backend_pid()` | `crates/tasks/src/store/postgres/schema.rs:590`, with `pg_stat_activity` at `crates/tasks/src/store/postgres/writers.rs:53` | a waiting reader polls it each second to learn the board changed; no `LISTEN`/`NOTIFY` is sent |
| `statement_timeout` | set per transaction | `crates/tasks/src/store/postgres/mod.rs:260` | bound a statement's time |
| `initdb`, `pg_ctl`, `pg_dump` | in the board's server code | `crates/tasks/src/server/postgres.rs:289`, `crates/tasks/src/server/postgres.rs:614` (`initdb`, `pg_ctl`); `crates/tasks/src/server/export.rs:145` (`pg_dump`) | the board makes, starts, stops and exports its own cluster |

The store's code builds a statement in 243 places (uses of `Pg::`, counted at `b28ecf796`), and
all statement text sits in `crates/tasks/src/store/postgres/`. The scratch Symphony, a separate
copy on a private port kept apart from the live one and seeded through the board's own commands,
shows what the board sends: on its one 120-task board each command opens one connection
and sends a fixed count of statements, the same in each of n=3 runs: `list` 10, `say` 10, `next` 13,
`search` 13, `claim` 23, a move to review 23, `inbox` 24, `show` 25 on each of two threads (of about
7 and of 175 messages), `pull` 36 over 2 connections. Idle, the server's tick (its read of the
board each second) sends about 25 statements a second (75 in an idle window of about 3 s). In the
capture, arguments are bound as parameters, never written into the statement text: of the 75
distinct statement texts, one sets them with `set_config` (it ran 362 times), 46 read them with
`current_setting`, and 28 bind `$N::jsonb` directly. These counts come from one board and two
thread sizes; that they hold on other data was not shown
([the scratch Symphony](#the-scratch-symphony)).

## The same statements on both engines

The store trial asked what the board's own statements cost on each engine and whether they give
the same answers. It captured 66 distinct statements while the load example
(`crates/tasks/examples/board_load.rs`, whose sessions draw board commands at fixed shares from a
mix of 12) ran on a scratch copy, and replayed the 62 that the mix's commands and the server's tick
send. It translated each for SQLite: request variables became bound parameters; each `DO` block
became client code inside one `BEGIN IMMEDIATE` transaction; row-to-JSON became `json_object` per
column; the GIN index became a side table kept by triggers; regular expressions and natural sort
became functions in the client. None translated one to one. PostgreSQL 18.7 ran with the board's
settings line for line
(`crates/tasks/src/server/postgres.rs:888-917`, `max_connections = 64` at line 902); SQLite 3.54.1
ran in WAL mode at `synchronous = FULL` and, as a second variant, `NORMAL`, the setting T3 Code
runs. Neither engine used the macOS full flush (`F_FULLFSYNC`), which T3 Code turns on for its
checkpoints (`t3code/apps/server/src/persistence/Sqlite.ts:84`): the trial's SQLite is a translation
of the board's store through Python's module, not T3 Code's store or settings. Two sizes: base, 180
tasks and 1,938 messages; live, 1,020 tasks and 14,370 messages.

Two shapes ran: each session a process and each command a new connection, as the board works
today; and one owner process through which every write goes, made up for the trial to see what a
single owner changes. The board has no such design (`crates/tasks/src/pg.rs:8-10`) and would have
to build it; in the trial's PostgreSQL variant that owner serialised every write, and T3 Code has
no single owner either, as its command line writes its file beside its server. The replay was by a
throwaway client written in Python, an interpreted language, not the board's Rust program: SQLite's
CPU and memory are that client's, logic moved out of PL/pgSQL included, while PostgreSQL's server
CPU is the real server running the board's statements, as it does for the board today.

**Answers.** For the 12 commands of the mix (beat, a session's heartbeat command, counted twice,
before and after the others; 10 distinct command names, of the command line's 63,
`crates/tasks/src/cli/usage.rs:63`) and the server's tick, replayed once each from the same data
and clock, the answers and the rows of every written table were the same on both engines at both
sizes, after two fixes to the SQLite triggers ([the answers in full](#the-store-trial)). The one
difference was the marker's value (live 5216 against 5224): the trial's translation moves it once
per row where PostgreSQL moves it once per transaction, so its count differs by that design. Two
trigger branches the mix never reaches were not translated (`board_workflow_position`'s positioned
branch, `board_said`'s update and delete branches), and `board_fields`' bookkeeping of blocked
fields was not reproduced. The other 53 commands and the server's own writes over HTTP were not
compared.

**The cost: CPU a command at fixed work.** One session ran 50 commands of 6 kinds (beat, claim,
inbox, next, say, show), a new connection each, n=3 runs an engine and size; each command's own
client and server CPU are summed. Here and below, three figures joined by slashes are min / median
/ max of the runs, unless a column says per run.

| Size | PostgreSQL 18.7 | SQLite, `FULL` | SQLite's median as a share of PostgreSQL's, `FULL` | SQLite, `NORMAL` |
|---|---|---|---|---|
| base | 15.73 / 15.86 / 16.82 ms | 6.74 / 7.94 / 9.10 ms | about half | 6.49 / 8.12 / 8.12 ms |
| live | 21.61 / 22.02 / 23.22 ms | 10.59 / 13.91 / 15.50 ms | about 63% | 10.31 / 11.22 / 13.17 ms |

PostgreSQL's share is almost all its server's (20.86 / 21.18 / 22.30 ms at live size), of which
about 0.4 to 5.9 ms a command is background CPU that accrued while the slow machine ran, which
favours SQLite in the ratio; SQLite's is all in the Python client. The ratio is of the store's work
alone. The board's own Rust client costs about 19 ms a command on PostgreSQL (56.8 s for 3,000
commands at thirty sessions, one observation a cell, on an export of 931 tasks;
[the store comparison](board-store-baseline.md#paired-board-work-measured-2026-11-18); its table
is under [the store trial](#the-store-trial)), and a switch would not remove it. The trial's server
figure at live size, 20.86 to 22.30 ms, is close to that page's 20.0 ms; the base-size figure is
not the comparable one. With that client's 19 ms added to each engine's store work at the same size
(base 6.7 to 9.1 against 15.7 to 16.8 ms, live 10.6 to 15.5 against 21.6 to 23.2 ms), a whole
command would cost about 0.7 to 0.85 of PostgreSQL's. That is an inference: SQLite's store work
through a Rust client was not measured, and the two runs used different mixes on different loads.

**Failures under many sessions.** At 60 sessions with no pause between commands, in the board's
own shape, PostgreSQL failed commands in every run, almost all refused with "too many clients" at
the board's `max_connections = 64` (n=3 runs a size):

| Size | Failed, per run (runs 1 / 2 / 3) | Of them refused at connection | Gave up after 30 s of conflicts |
|---|---|---|---|
| base | 9 / 62 / 43 | 9 / 56 / 43 | 0 / 6 / 0 |
| live | 32 / 104 / 174 | 29 / 104 / 174 | 3 / 0 / 0 |

SQLite failed none; its busy refusals after the 5 s wait, each retried, were 3 / 4 / 48 a run at
live size (`FULL`). In the one-owner shape neither engine failed or retried a command in any of 72
runs. The board's local client does not retry a refused connection, so a real command refused at 64
connections fails too: `error_of` makes any error but a conflict or a raise a failure
(`crates/tasks/src/pg.rs:575-593`), which stops the command
(`crates/tasks/src/store/mod.rs:1049-1059`); only the hosted code maps the refusal (read, not run).
The refusals are the client's fault, not the engine's, and sixty sessions with no pause is a stress
load, not the board's usual concurrency.

**Commands completed in 20 s.** SQLite completed more than PostgreSQL in all 16 configurations of
shape, size and session count. These counts are wall clock at a one-minute load average (processes
running or waiting for one of the machine's 16 cores) of 111 to 428, with the trial below 818 other
processes in priority, and PostgreSQL's spread within one configuration reached 17.5 times. The
controls suggest, as an inference, that PostgreSQL's processes got less of the machine: the server's
tick alone ran 7, 9 and 16 times of 20 in 20 s on PostgreSQL against 20, 20 and 19 on SQLite. The
counts are an ordering only, with no throughput ratio ([the full table](#the-store-trial)).

**A long read under writes.** One read held 20 s at live size while 8 sessions wrote (n=3). On
PostgreSQL it left 117 / 118 / 222 rows that the cleanup (`VACUUM`, which removes rows no reader can
still see) could not remove, against 11 / 14 / 25 without it; on SQLite it grew the WAL to 47.2 /
66.0 / 71.3 MB, against 10.1 / 14.7 / 16.4 MB: rows kept or a larger log file until the read ends.
No writer failed on either. SQLite's writers did 8 to 22 times as much work in the window (medians
21 times), so the two are not comparable as magnitudes.

**A writer killed mid-transaction.** At base size, a writer killed inside a write of 1 or 5,000
rows left 0 visible rows in all 12 runs; SQLite's `integrity_check` passed 6 of 6. The next write
took 375 to 890 ms on PostgreSQL and 4.4 to 12.2 ms on SQLite (wall clock, loaded machine, one
timer around connect and write).

**A backup while running.** At live size (n=3), `pg_dump` cost 0.278 to 0.285 s of client CPU and
0.240 to 0.296 s of server CPU for an 890,001-byte dump; SQLite's backup function cost 0.19 to 0.21
s for a 43,511,808-byte copy. The outputs differ, a compressed logical dump against a page copy, so
they are not like for like. No writer failed during either.

**Telling a waiting reader of a change.** This bears on how soon a page shows a write, and on what
replaces the change marker under SQLite, which has no connection id to key it by. At base size (n=3
runs of 12 writes, each run's median delay from the writer's return, wall clock, loaded machine),
the board's way, the marker polled each second, took 397 / 587 / 692 ms; SQLite's `data_version`
(a number that changes when another connection commits) polled each second took 281 / 289 / 451
ms, and a watch on SQLite's WAL file 1.1 / 1.2 / 1.5 ms. PostgreSQL's own signal,
`LISTEN`/`NOTIFY`, which the board does not send and the trial added, took 5.3 / 11.5 / 13.5 ms. No
write was missed ([the full table](#the-store-trial)).

What carries over to the board's real client: PostgreSQL's server CPU a command, which the board's
own measurement matches at live size; the equal answers for the commands compared; the refusals at
64 connections; each engine's kill, long-read and backup behaviour; and the list of PostgreSQL uses.
Not: SQLite's CPU and memory (a Python process's), counts in 20 s, latencies, the one-owner shape.

## What a switch would take

The trial lists 18 areas of the board's code that a move to SQLite changes: a judgement from the
counts above and the translation, not a sizing in lines or days.

| Area | What changes for SQLite | One owner process removes the need |
|---|---|---|
| Connection model | every command opens the file; writers queue on its one write lock | yes |
| Optimistic writers and their retry | a busy refusal after the wait replaces the conflict at commit; the version check stays | yes |
| Request variables | each statement binds its arguments as a parameter | no |
| `DO` blocks and `RAISE EXCEPTION` | each block's control flow moves into the client; a refusal becomes the client's error | no |
| PL/pgSQL functions and triggers | SQLite row triggers with no procedural body, plus functions registered on every connection | no |
| The change marker | no connection id and no activity view: one marker row, or an id the client supplies | yes |
| Word search | a side table kept by triggers, or FTS5; the tokenizer as a client function | no |
| JSON | `json_object` per column, `json_group_array`, `json_each`; every statement rewritten | no |
| Row locks | none: the write lock covers them | yes |
| Advisory locks | the migration under an exclusive transaction or a file lock; hosted slots have no equal | partly |
| Statement timeout | a progress handler or an interrupt from another thread | partly |
| Regular expressions and collations | a client function; byte order for `COLLATE "C"` | no |
| Catalog lookups | `sqlite_schema` and `pragma_table_info` | no |
| The board's own server | no cluster: a file in the git common dir; export by the backup function | not applicable |
| A board for several machines | a process in front of the file, reached over the network | partly |
| Upsert and `RETURNING` | both exist; `RETURNING … INTO` moves to the client with its block | no |
| Durability setting | `FULL` matches a sync a commit; T3 Code runs `NORMAL` | no |
| Schema changes | a narrower `ALTER TABLE`: a change of type rebuilds the table | no |

The table leaves out the tests, the move and copy programs (`crates/tasks/src/bin/tasks-move.rs`,
`crates/tasks/src/bin/tasks-copy.rs`) and the hosted feature. The catalogue tests
(`crates/tasks/tests/store/catalogue/`, a dump of the schema per version), the 41 plan tests
(`crates/tasks/tests/perf/`, the board's cost on a generated board) and the 40 hosted tests
(`crates/tasks/tests/hosted/`) would be rebuilt or dropped, as the sizing of
[one backend](../../engineering/analysis/merge-one-backend.md) counts them at `b28ecf796`. The
owner process that would remove four areas is work the board does not have. Both live boards would
move again ([what a merge must carry over](merge-migration.md)). FTS5's tokenizer splits words
differently from the board's, so search results can change (read from SQLite's documentation, not
run).

The hosted board, as it is today ([A hosted board](../POSTGRESQL.md#a-hosted-board)): a project's
own database on a managed PostgreSQL 16 or 18, made beforehand and owned by that project's login,
reached over TCP with verified TLS and a budget of connections per class of process
([the settings](../PROJECT_FILE.md#boardexternal_postgresql)). It sits behind a build feature that
no default build and no installed release has, and no command reaches it yet. On SQLite the same
board would need a process in front of the file, reached over the network, with its own sign-in,
TLS and capacity limits: none of it built or sized.

## What B or C leaves to a later card

If [the card](#merge-store) is answered B or C and T3 Code's server becomes the one backend
([one backend](../../engineering/analysis/merge-one-backend.md#the-choice)), the board's tables
could sit inside T3 Code's own `statev2.sqlite`. That is not on the card: it is a second decision
that exists only under two answers at once. It would give one store, one backup, one transaction
for a task and a thread, and no PostgreSQL. What is known against it:

- **T3 Code's ledger refuses a fork's steps.** If the product carries T3 Code's code with changes of
  its own (a fork) and records its own migration in T3 Code's ledger, T3 Code's own project
  (upstream) took the fork's migration number every week, and each week's build of the fork, after
  merging upstream, refused the previous week's fork database, 4 of 4 weeks, until the fork's
  ledger row was deleted by hand; a database holding that row at id 1000 was refused too (database
  copies through T3 Code's migration runner, not a running server, n=1 a week; not a fork built at
  1000; [keeping up with upstream](../../engineering/analysis/merge-upstream-tracking.md#how-it-was-measured)).
  The code behind it: a step at or below the highest recorded id is skipped, and a missing or
  renamed one refuses the start (`t3code/apps/server/src/persistence/Migrations.ts:294-317`,
  `t3code/apps/server/src/persistence/Migrations.ts:367-372`, read).
- **Upstream moves fast there.** Upstream added 44 numbered migrations, ids 079 to 122, in the four
  weeks to `ec128fa4f9` (counted in the sizing behind
  [one backend](../../engineering/analysis/merge-one-backend.md)).
- **A ledger of the board's own** in the same file would avoid upstream's checks: the migration
  runner of Effect, the TypeScript library T3 Code's server is built on, takes its ledger's table
  name (`MigratorOptions.table`), so a second runner called where the database is set up
  (`makeLayerSetup`, `t3code/apps/server/src/persistence/Sqlite.ts:67`) could keep one. That was
  read from code, not run.
- **Updates roll the whole file back.** T3 Code's update path snapshots the whole SQLite file
  before a trial start and restores it if the start fails, so board rows would roll back with its
  own (`t3code/docs/internals/07_server-updates.md:17-28`, read, not run).
- **Other writers.** T3 Code's command line writes the file from its own processes.
- **One file per T3 Code home**, where today a board is kept per repository.

One store in PostgreSQL, with T3 Code's threads moved into it, is not offered: every one of
upstream's SQLite migrations would be rewritten, at its pace of 44 in four weeks. Nor is a central
board on SQLite owned by one machine's merged server and reached by the other machines through its
API: it is named here, not built and not sized.

## What PostgreSQL costs to run beside T3 Code's file

Under A the product keeps PostgreSQL. Its cost on one machine, each figure with its setup (CPU-s is
seconds of CPU). The server-cost trial, of each server's cost to start and idle, and the bridge
trial, of ways T3 Code's server could read the board, belong to
[one backend](../../engineering/analysis/merge-one-backend.md#how-it-was-measured).

| What | Figure | Setup |
|---|---|---|
| Install | PostgreSQL 18 is 79,362,615 bytes in the Homebrew cellar, plus its dependencies | read 3 times; the machine's own PostgreSQL, installed by a person ([the binary's source](postgresql-binary-source.md)) |
| Shared memory | each running PostgreSQL server holds one of the 32 System V shared-memory segments macOS allows a machine, a limit the projects' boards share with the boards tests make, which may take up to half | read, not run (`crates/tasks/src/server/postgres/slots.rs:1-6`, line 15) |
| Making a board | `initdb` cost 7.145 / 7.352 / 7.536 CPU-s and wrote about 49 MiB in 1,458 files | n=3, the first board command |
| Start | `tasks list` took 1.08 / 1.46 / 2.33 s when it started and stopped PostgreSQL itself, against 0.27 / 0.42 / 0.56 s while a server held it | n=3 each, an empty scratch board, wall clock, loaded machine; the start's CPU is outside the meter ([the scratch Symphony](#the-scratch-symphony)) |
| At ready | the Symphony was 14 processes, 13 of them PostgreSQL, 55.9 / 63.3 / 66.8 MiB of footprint (the memory macOS charges to a process) | n=4, a private one-project server |
| Idle, server-cost trial | about 1.8 CPU-s of the Symphony's 4.645 / 4.894 / 5.743 CPU-s over 300 s was the PostgreSQL backend serving the server's tick | n=4, a private one-project server, load about 203, one reading; the 5 minutes after start, on a tiny fixture with no agent running |
| Idle, bridge trial | an idle board's PostgreSQL used 4.78 / 5.01 / 5.86 ms of CPU a second | n=3 windows of 20 s, a scratch board copy, load 109 to 369 |
| A call from a long-lived caller | a `tasks api --lines` get cost 3.06 / 3.12 / 3.39 ms of PostgreSQL CPU | n=3 batches of 200 |
| A spawned call | a spawned `tasks api` get cost 17.5 / 17.8 / 18.0 ms of PostgreSQL CPU | n=3 batches of 70, a new connection each call (read in code, not logged), spawned through the trial's guard wrapper and the Xcode git shim, which add to the spawned program's own CPU (not given here), not to PostgreSQL's |
| At fixed work | PostgreSQL's server did 20.86 to 22.30 ms a command at live size | the store trial, above |
| Memory under thirty writers | 377 to 419 MiB at today's size; 1.7 to 1.8 GiB on a board ten times the size, against the 512 MiB target the move to PostgreSQL was approved with | [the store comparison](board-store-baseline.md#postgresqls-memory-peak-measured-2026-11-18) and its card [board-pg-memory-at-ten-times](board-store-baseline.md#board-pg-memory-at-ten-times); no such figure exists for SQLite |

Server-cost ran at a load of about 203 (one reading) with both systems' runs overlapping, the
bridge trial at 109 to 369: no wall-clock figure is a property of either system, and the two idle
rows are two setups.

While the board is a Rust program, it starts its own PostgreSQL on its data when a command needs
it (`crates/tasks/src/server.rs:4-10`, read, not run), so a server that calls it need neither speak
PostgreSQL nor start it. Only a board rewritten in TypeScript needs T3 Code's server to do both.
For that end, read in the code of both, neither run nor sized: T3 Code pins a PostgreSQL client,
`@effect/sql-pg` 4.1.6 (`t3code/pnpm-workspace.yaml:53`), for its hosted relay, the service
upstream runs to link a person's T3 Code servers to an account and connect clients to them
(`t3code/infra/relay/package.json:21`,
`t3code/infra/relay/README.md`), not for its server (`t3code/apps/server/package.json`). Whether it
makes the login bound to the TLS channel that a [hosted board](../POSTGRESQL.md#a-hosted-board)
asks for was not rechecked: the package is not installed in the copy read, and an earlier reading of
its source reported it lacking. Nothing in T3 Code runs `initdb` or `pg_ctl` (searched outside its
copied third-party sources); the board's Rust for that is 3,076 code lines in
`crates/tasks/src/server/` and 2,136 in `crates/tasks/src/pg.rs` and `crates/tasks/src/pg/`
(counted at `b28ecf796` in the sizing behind
[one backend](../../engineering/analysis/merge-one-backend.md)). The
trial's Python client sent the board's PostgreSQL statements unchanged: they can be carried as text
to another client.

## What each answer means at each stage of a port

The stages are those of the recommended answer to [one
backend](../../engineering/analysis/merge-one-backend.md#the-choice), and under that card's other
answers the board stays a Rust program and A changes nothing. At the first stage a fork of T3 Code
forwards to the Symphony's programs, the board among them, unchanged; in the middle stages the
Symphony's capabilities move into T3 Code's server one at a time; at the end the board is either
still a Rust program that T3 Code's server calls or rewritten in TypeScript, a choice that document
leaves to a later card.

| Answer | First stage | Middle stages | End, board still a Rust program | End, board rewritten in TypeScript |
|---|---|---|---|---|
| A | the board starts its own PostgreSQL; T3 Code's server neither speaks nor starts it | the same | the same: T3 Code's server calls the board | the store's code moves onto a PostgreSQL client in T3 Code's server, the board's SQL carried as text |
| B | nothing yet: a switch made now is ported again if the board ends in TypeScript | nothing yet, as at the first stage | the store rewritten for SQLite in Rust; PostgreSQL removed | the store rewritten for SQLite in TypeScript (`node:sqlite` in T3 Code's server); the database's start and stop dropped |
| C | nothing yet, as for B | nothing yet, as for B | a SQLite store in Rust beside the PostgreSQL one | T3 Code's server holds both a PostgreSQL client and a SQLite store |

A switch made before the board's own stage ports the Rust statement layer, 49 files and 8,185
lines plus 29 test files with SQL of their own, and then, if the board ends in TypeScript, the
store again, 142 files and 43,981 lines: counts of the code at `b28ecf796`, in the sizing behind
[what a merge must carry over](merge-migration.md), not estimates of effort.

## What the other stores add to this choice

T3o's board has a separate SQLite migration lineage; Pult keeps asks and agent homes in files
beside T3 Code's SQLite. These are different records and writers from the board workload replayed
here. Paperclip's locally embedded PostgreSQL example shows that an application can manage a local
SQL server; its production deployment has separate restrictions. None is another SQLite
concurrency trial of Symphony's board or an implementation of its remote writer boundary. The
recommendation remains PostgreSQL. The shared-ancestor date or success of another project's schema
cannot substitute for porting and exercising the board's own statements.

## The choice

**C is selected:** a standalone factory owns its data in SQLite; a shared factory owns its data
in PostgreSQL. A phone can use either mode through the appropriate local core or shared API.
The [Rust authority](../../engineering/analysis/merge-one-backend.md#merge-backend-authority)
owns application writes in both modes. The port and migration work remain unimplemented.

**Original comparison and recommendation.**

The table, recommendation and card text below preserve the original staged-port assumptions.
The reply on the card records the current C direction.

| | A: PostgreSQL, as today | B: SQLite in place of PostgreSQL | C: SQLite on one machine, PostgreSQL for a shared board |
|---|---|---|---|
| Engines in the product | PostgreSQL for the board, T3 Code's SQLite file, the asks file | SQLite only: the board's tables, T3 Code's file, the asks file | both, for the board alone, besides T3 Code's file |
| The board on one machine | a PostgreSQL cluster in the git common dir | SQLite tables, in a file of their own or T3 Code's (a later card) | SQLite tables, placed as under B |
| A board for several machines | the approved hosted design on PostgreSQL | only if a networked owner of the file is built | the hosted design on PostgreSQL |
| PostgreSQL installed | on every machine with a board | nowhere | only where a shared board runs |
| A desktop app with a board | needs PostgreSQL installed on its machine, as the board takes the PostgreSQL the machine has and installs none ([the binary's source](postgresql-binary-source.md)), so its bundle cannot hold the board's store | no PostgreSQL to install | no PostgreSQL to install for a board on one machine |
| What is ported | nothing until the board's own stage; if the board ends rewritten in TypeScript, the store's code onto a PostgreSQL client, its SQL carried as text | at the board's own stage, the whole store: 243 constructors (at `b28ecf796`), 14 functions, 27 triggers; the plan and hosted tests | B's port, with the PostgreSQL side kept: every statement in two dialects, and every schema step and its catalogue dump (`crates/tasks/tests/store/catalogue/`) for both engines |
| What it reverses | nothing | the move to PostgreSQL, for every board | that move for a board on one machine, and the end of two engines |

The card decides which database engine holds the board in the merged product: PostgreSQL as today,
SQLite in its place, or SQLite on one machine with PostgreSQL for a shared board. The engine was
chosen before: the consuming project (the first project built on the Symphony) moved its board from
SQLite to SurrealDB, another database, on 2026-10-21; this repository's board never ran on SQLite
(`docs/engineering/analysis/own-names.md:89-92`). PostgreSQL was approved for the board on
2026-11-09, as two cards (decisions put to the owner in a document) record it in agents' words
rather than the owner's own; the hosted design, a board in a PostgreSQL a platform runs, reached
over the network, was approved on 2026-11-17 and is not in use; the live boards moved from
SurrealDB to PostgreSQL after [board-pg-cutover](board-pg-cutover.md#board-pg-cutover) of
2026-11-18. The owner's question whether the board could switch to SQLite reopens the engine. A is
recommended because the hosted board and the central board (one board for a project that several
machines connect to, the aim set on the [desktop app's
card](../../product/analysis/desktop-client.md)) would need, on SQLite, a networked owner of the
file. Against A: two engines stay, PostgreSQL is installed on every machine with a board, and
SQLite's store work cost less CPU, through a client whose figure does not carry over. Neither side's
main cost is sized: not B's networked owner, and not A's PostgreSQL client in T3 Code's server,
which is needed only if the board ends rewritten in TypeScript. This repository records no measured
shortfall of SQLite: its one reason for the board's earlier move off SQLite is
a code comment (`crates/tasks/src/server.rs:1-2`) that the server should start the database, and
the comparison of five engines behind that move is the consuming project's, not read. Answer the
card on which backend the product has first
([one backend](../../engineering/analysis/merge-one-backend.md#the-choice)), as the card's
`*After:*` says: under that card's recommended answer, this one sets the engine for the board's own
stage and changes nothing before it, and no answer there settles the engine.

- [r] **merge-store** — This decides whether every machine with a board keeps PostgreSQL installed and running, as today, with a board shared by several machines still possible, or whether the board becomes a file on one machine. Which database engine holds the board in the merged product? A: PostgreSQL, as today; T3 Code's threads stay in its own SQLite file. B: SQLite in place of PostgreSQL; the board's store is rewritten for SQLite and PostgreSQL is removed. C: SQLite on one machine, PostgreSQL for a shared board; the board's store has both. Recommended: A, because a SQLite file serves the processes of one machine. The hosted board approved on 2026-11-17, and the central board for several machines you aim at, would need on SQLite a networked owner of the file: a process in front of it, reached over the network. Nobody built or sized one; under merge-backend A it could possibly be the merged server, reached by other machines through its API. Approve and say A, B or C in the note, or comment. *After:* merge-backend. [[analysis/merge-store#The choice]]
  [2026-12-03 16:34] agent — Posted for the board task `docs/t3code-merge-evaluation`.

    **What was measured.** A trial replayed the board's own statements on both engines through a throwaway client written in Python, not the board's program. The store's own work cost 13.91 ms of CPU a command on SQLite against 22.02 ms on PostgreSQL at the median at live size, about 63% (n=3 runs an engine); SQLite's figure includes logic moved out of the database into that client, and PostgreSQL's holds background CPU from a loaded machine, both of which favour SQLite. The board's own client adds about 19 ms either way, so a whole command would cost about 0.7 to 0.85 of today's: an inference, not a measurement. At 60 sessions with no pause, a stress load, PostgreSQL failed 32, 104 and 174 commands in its three runs and SQLite none; the cause is the board's client, which does not retry a connection refused at 64; that fault is to be filed as a task for a fix whatever the answer. A switch is a rewrite, not a change of driver: none of the 62 captured statements translated one to one, out of the store's 243 statement constructors (counted at `b28ecf796`), 14 functions and 27 triggers, and equal answers were shown for 12 commands and the server's tick only.

    **A, PostgreSQL as today.** Under one backend in T3 Code's server (**merge-backend** A) the engine never changes. Through the first and middle stages, and at an end where the board stays a Rust program, the board starts its own PostgreSQL when a command needs it, so T3 Code's server neither speaks nor starts it and nothing of the store is ported. Only if the board ends rewritten in TypeScript does the store's code move onto a PostgreSQL client in T3 Code's server, with the board's SQL carried as text. T3 Code's repository already pins such a client for its hosted relay (its server does not use it, and whether it supports the hosted board's login was not rechecked), and nothing in T3 Code starts a database: read, not run or sized. It costs an install of PostgreSQL on every machine with a board (79 MB in the Homebrew cellar plus its dependencies), 7.1 to 7.5 CPU seconds and about 49 MiB to make each board, and about 1.8 CPU seconds of every 300 s idle for the server's tick. On macOS each board's running PostgreSQL also holds one of the 32 System V shared-memory segments the machine allows, a limit shared with the boards tests make, which may take up to half (`crates/tasks/src/server/postgres/slots.rs:1-6`, line 15; read, not run). It is not one store: two engines and two migration systems (the board's numbered schema steps and T3 Code's ledger) remain, no transaction spans a task and a thread, and a desktop app with a board needs PostgreSQL installed beside it, so its bundle cannot hold the board's store. To your question whether the board could switch to SQLite, it answers no, for now. The hosted design stays, and so does the way to a central board; the hosted board is approved and planned, not in use: no command reaches a hosted board yet.

    **B, SQLite in place of PostgreSQL.** The board's store is rewritten for SQLite and PostgreSQL is removed: the rewrite above, search results that may change, the plan and hosted tests rebuilt or dropped, and both live boards moved again. Under merge-backend A it is made at the board's own stage, in Rust or in TypeScript as that stage goes; made sooner, it ports the Rust statement layer (49 files, 8,185 lines) and then, at a TypeScript end, the store again (142 files, 43,981 lines): counts of the code at `b28ecf796`, not of effort. Where its tables sit, a file of their own or T3 Code's, is a later card. It gains the store's lower CPU, no install, no cluster to make for each board and no idle PostgreSQL, and a desktop app with nothing to install. It loses the hosted design and the central board unless a networked owner of the file is built, which nobody sized, and the way back is another port. It works under every answer on the backend.

    **C, SQLite on one machine, PostgreSQL for a shared board.** The board's store gets a SQLite implementation beside its PostgreSQL one. It is all of B's port with the PostgreSQL side kept: every statement in two dialects, two catalogue suites, every schema step written twice. Under merge-backend A, as for B, it is built at the board's own stage; with the board in TypeScript, T3 Code's server holds both a PostgreSQL client and a SQLite store. B's gains reach boards on one machine only, and a shared board still needs PostgreSQL where it runs. The board's `Database` type is open to a second engine: it is marked `#[non_exhaustive]` and has one variant, `PostgreSql` (`crates/tasks/src/store/database.rs:18-20`).

    **Why A.** A SQLite file serves the processes of one machine; the hosted board and the central board would need, on SQLite, a networked owner of the file, which nobody built or sized, while A keeps both. Under merge-backend A, this card's A changes nothing until the board's own stage and costs nothing more at an end where the board stays a Rust program; B and C are targets for that stage, and a switch made sooner ports the store twice. Neither side's main cost is sized (B's networked owner; A's PostgreSQL client in T3 Code's server, needed only at a TypeScript end), and the hosted board and the central board are approved and aimed at, not in use. The evidence narrows the choice and does not decide it: what A gives up (one engine, a desktop app with nothing to install, lower store CPU) against what B gives up (a board for several machines) is a question of direction. What would change it: if by "only one backend" you include one database engine, then B, with the hosted and central board asked again; if you set aside the hosted design and the central board, or accept a central board that is one merged server other machines reach through its API, B leads, still taken at the board's own stage; if you name a database program to install as a blocker for handing the desktop app to other people; or if a run of the board's store on SQLite through its own client, over all its commands and with your measure met (thirty writers, 512 MiB peak), shows a gap you value.

    **Earlier verdicts checked.** **board-pg-cutover**: "[2026-11-18 18:01] owner · approved — B sounds great" (B: the live boards move once the missing pieces are built, a rehearsal is clean, and the memory peak is brought under the target or shown impossible). It timed the move to PostgreSQL; SQLite was not among its options. B and C reverse that move for a board on one machine. It does not decide this card. **surrealdb-leaves-the-code**: "[2026-11-22 19:55] owner · approved — A" (A: now, and the code goes once both boards have moved). It ended a period of two engines; C brings that state back. It does not decide this card. **board-pg-memory-at-ten-times**: "[2026-11-19 02:40] owner · approved — B" (the move may go ahead at today's size, with the ten-times peak left open as known). It sets the measure you hold a store to, the peak under thirty writers against 512 MiB; no SQLite figure meets that measure yet. It limits B and C and decides nothing. **hosted-postgresql-versions**: "[2026-11-17 20:37] owner · approved — A" (external PostgreSQL 16 and 18; local stays 18 or later); **hosted-postgresql-database-boundary**: "[2026-11-17 20:43] owner · approved — A" (a pre-created database for each project, owned by its restricted login). They are a PostgreSQL design: B drops it unless a networked owner of the file is built, C keeps it; they do not say where a board on one machine lives. **desktop-client**: your answer of 2026-11-11 15:26, "For now I think the model should be indeed two separate boards. Albeit we will soon move to a "central board" with "multiple machines connected"", then "[2026-11-11 16:24] owner · approved — A". That is the aim of a central board for several machines, which a SQLite file alone cannot serve; it limits B and decides nothing. **boards-per-project**: "[2026-11-26 08:13] owner · approved — B, but they may even reference the same base folder. They should have different settings including people, tasks, board, decision queue tho and they could use different folders." One board for each project, which several machines on that project reach as its one board; it strengthens the need for several machines. **postgresql-binary-source**: "[2026-11-15 12:32] owner · approved — C. This project should only depend on it being available, not manage it's installation for now." (the rest of that note names another project and is not quoted) and "[2026-11-15 12:33] owner · approved — Ah, and do use the latest version locally in homebrew, update it if needed." Under A the product keeps depending on an installed PostgreSQL; under B, and for boards on one machine under C, it stops mattering. The approval of PostgreSQL on 2026-11-09 is recorded on a board task not read here; no words of yours for it are in this checkout, and two cards record it in agents' words, differently, so neither is quoted as yours. **dream-experiments**, rejected: "[2026-12-01 10:02] owner · rejected — a human deciding goes against the principles of self improvement. The ideal scenario is that those changes can be ideally measured or compared, and if reasonable confidence arrives a given version should be kept. If no answer can be derived, the experiment can be kept for a bit longer for more data to be conclusive." (`docs/workflow/analysis/dreaming.md:536`): the board decides its experiments by their figures, with no person deciding, and keeps them in a board table of their own, `experiments`, made by an additive step written for PostgreSQL alone (`crates/tasks/src/schema.rs:198-209`, `crates/tasks/src/store/postgres/experiments.rs`), which B and C must carry to SQLite; it decides nothing here. In plain words: B and C reverse, for a board on one machine, the move **board-pg-cutover** timed; C brings back two engines, the state **surrealdb-leaves-the-code** ended; A overturns nothing. Your question of SQLite reopens the engine, so these are linked, not treated as deciding.

    **Where the detail is.** [[analysis/merge-store#The same statements on both engines]], [[analysis/merge-store#What a switch would take]], [[analysis/merge-store#What each answer means at each stage of a port]], [[analysis/merge-store#What B or C leaves to a later card]], [[analysis/merge-store#How it was measured]], [one backend](../../engineering/analysis/merge-one-backend.md).
  [2026-12-05 09:21] owner · question — How does T3 code handles multiple machines? There's a feature that allows you to connect and run things in other machines where the machines connect to a host
  [2026-12-05 10:20] agent — Yes. Each machine you want to run work on starts its own T3 server and, when you enable T3 Connect, opens an outbound tunnel. From your phone, pick your Linux machine and open its project. The agent, terminal and Git run on Linux. The files stay in its checkout and the thread is saved in its local SQLite database. Open that same environment from your laptop and you see the same thread. Web and desktop can also choose an eligible machine for a new thread automatically. The beta linked-environments feature also lets an agent on your Mac delegate a task to the Linux server over a link you authorize. [Remote access and delegation](https://github.com/pingdotgg/t3code/blob/ec128fa4f92a51b7485e94b8590a009c87b4b2f3/docs/user/remote-access.md) · [How Connect routes traffic](https://github.com/pingdotgg/t3code/blob/ec128fa4f92a51b7485e94b8590a009c87b4b2f3/docs/internals/06_t3-connect.md). For Symphony, remote execution alone leaves SQLite viable. To share one board, one host could own the database and accept task claims, reviews and updates from every machine through its API. T3 provides the connection and delegation pieces. That shared board API still needs to be built and tested. I verified the T3 behavior in the evaluated source. The trial did not run two machines.
  [2026-12-06 06:52] agent — You chose C in chat: “agree with support for both sqlite and postgres then.” A standalone factory keeps its authoritative data in SQLite on the device. A shared factory keeps its authoritative data in PostgreSQL. A phone can use its own factory offline or connect to a shared factory through its API. This chooses the storage design; the SQLite board port and shared migrations still need implementation.
  [2026-12-06 06:56] owner · approved — C. Recorded from the owner in chat: “yeah, agree with support for both sqlite and postgres then.” SQLite for a standalone factory, PostgreSQL for a shared factory.
  [2026-12-06 07:18] agent — Your C selection is recorded. The report update in docs/factory-store-thread-decisions uses SQLite for a standalone factory and PostgreSQL for a shared factory. A phone can reach the shared factory through its API.
  [2026-12-06 07:19] agent · resolved
  [2026-12-06 07:43] agent — Option C is the target. On a phone, the local factory owns its data in SQLite and works offline. When you open a shared factory, the app uses that factory’s API and PostgreSQL remains on its host. The SQLite board port and migration tests are implementation work.

The client's missing retry at `max_connections = 64` is to be filed as a task whatever the answer.
Which desktop app ships is [the desktop app](../../product/analysis/merge-desktop.md); moving the
live boards, under any answer but A, is [what a merge must carry over](merge-migration.md).

## How it was measured

Both trials owned here ran on 2026-12-01 on scratch copies, with T3 Code read at `ec128fa4f9`. The
Symphony's code and documents were read at `b28ecf796` and checked again at `b67d872b2`, 100 commits
later: every line citation of the repository is numbered at `b67d872b2`, and each statement about
the Symphony holds there. The trials ran against `b28ecf796` or the installed release, as each says,
and their figures were not taken again. The figures cited from other trials are owned by [one
backend](../../engineering/analysis/merge-one-backend.md#how-it-was-measured), [keeping up with
upstream](../../engineering/analysis/merge-upstream-tracking.md#how-it-was-measured) and [the store
comparison](board-store-baseline.md).

### The scratch Symphony

A scratch Symphony made from the installed release `release-2026-11-27`, serving a made-up project
on a private port, gave the later trials a board they could write to. It ran on the evaluation's
shared, loaded machine; its own records name no hardware. The load averages, saved at the end of
the three seeding runs, were 80.6 to 149.7; no other load reading was saved, and every time below is
wall clock on that loaded machine.

**The seal**, the checks that kept the trial apart from the live Symphony. At three checks (before
anything ran, after the first board command, and near the end) the live machine's three registry
files kept the same sha256, the live server kept its pid (recorded at the second and third checks;
at the first only the registry file's hash was), and the live board's PostgreSQL kept its pid. The
seal also covered the file times in the machine folder and a search of the live server's log, which
counted no line naming the trial. The live board's contents were not checked, and the last check
came before the trial's last commands. The scratch board's PostgreSQL socket and slot sit in a
temporary folder outside the trial's folder, by the board's design, and its PostgreSQL listens on no
TCP port.

**The seed.** One run (n=1) of 470 board commands, 9 of them refused by board rules, made a board
of 120 tasks and 1,709 thread messages, at 93.05 s of client CPU in all (the command processes
alone). The PostgreSQL tree used 25.67 s of CPU over the seed and the scratch server's own process
tree 10.98 s over the main seeding run; the PostgreSQL figure includes the server's tick, both rest
on one script's readings, and neither is the cost of the seed's writes. This seed, with
the load example's set-up, is the base size of the store trial (180 tasks).

**The statements.** Statement logging was switched on for the scratch cluster alone, each command
was run 3 times, and the statements were counted.

| Command (n=3 each) | Statements | Connections | Distinct statement texts | Client CPU s | PostgreSQL CPU s over the window |
|---|---|---|---|---|---|
| control: `tasks --version`, which reaches no board | 0 / 0 / 0 | 0 | 0 | 0.016 / 0.017 / 0.017 | 0.0003 / 0.0005 / 0.0088 |
| `next` | 13 / 13 / 13 | 1 | 10 | 0.126 / 0.127 / 0.133 | 0.030 / 0.031 / 0.032 |
| `list` | 10 / 10 / 10 | 1 | 9 | 0.125 / 0.137 / 0.142 | 0.028 / 0.028 / 0.028 |
| `list --all` | 10 / 10 / 10 | 1 | 9 | 0.121 / 0.124 / 0.132 | 0.020 / 0.027 / 0.027 |
| `show`, a thread of about 7 messages | 25 / 25 / 25 | 1 | 19 | 0.129 / 0.131 / 0.132 | 0.028 / 0.034 / 0.038 |
| `show`, a 175-message thread | 25 / 25 / 25 | 1 | 19 | 0.124 / 0.124 / 0.128 | 0.028 / 0.033 / 0.035 |
| `inbox` | 24 / 24 / 24 | 1 | 14 | 0.128 / 0.129 / 0.131 | 0.034 / 0.049 / 0.056 |
| `pull` | 36 / 36 / 36 | 2 | 27 | 1.822 / 1.830 / 1.887 | 0.105 / 0.120 / 0.121 |
| `say` | 10 / 10 / 10 | 1 | 8 | 0.121 / 0.124 / 0.128 | 0.021 / 0.032 / 0.054 |
| `say --to @orchestrator` | 10 / 10 / 10 | 1 | 8 | 0.119 / 0.130 / 0.132 | 0.030 / 0.033 / 0.058 |
| `claim` | 23 / 23 / 23 | 1 | 14 | 0.123 / 0.124 / 0.125 | 0.061 / 0.062 / 0.065 |
| `move … review` | 23 / 23 / 23 | 1 | 14 | 0.176 / 0.188 / 0.193 | 0.038 / 0.039 / 0.061 |
| `search` | 13 / 13 / 13 | 1 | 12 | 0.120 / 0.125 / 0.129 | 0.038 / 0.039 / 0.039 |

| Page window (n=3 each) | Statements in the window | API routes the page read | Requests |
|---|---|---|---|
| the board page, a cold browser profile | 261 / 263 / 279 | 8 | 46 / 47 / 47 |
| a task page, cold | 114 / 139 / 147 | 10 | 30 / 30 / 30 |
| idle control, as long as the board page's window | 75 / 75 / 100 | none | 0 |

The PostgreSQL CPU over a command's window includes what the server's tick did in it; the page
windows hold the ticks too, so a page's own count is roughly the window less the idle
control. Over the whole capture, 75 distinct statement texts (shapes) and 2,119 statements, one
shape (362 statements) sets the arguments with `set_config`, 46 shapes (1,159) read them back with
`current_setting` (11 of them, 223 statements, are `DO` blocks), and 28 shapes (598) bind
`$N::jsonb` directly. `pull` costs about 13 times a `list` in client CPU at the medians; why was not
looked into.

**Cold and warm commands**, on an empty test instance with no tasks (n=3 each):

| `tasks list` | Client CPU s | Wall clock, loaded machine, s | PostgreSQL started by the command |
|---|---|---|---|
| while a scratch server holds PostgreSQL | 0.106 / 0.113 / 0.114 | 0.27 / 0.42 / 0.56 | no, 3 of 3 |
| no server: the command starts and stops it | 0.121 / 0.129 / 0.135 | 1.08 / 1.46 / 2.33 | yes, 3 of 3 |

The cold command's PostgreSQL start and stop runs in a detached supervisor outside the client
meter, so wall clock is the only measure of it here.

**Its limits.** The seed's totals are one run and count the command processes' CPU only. The
PostgreSQL tree's 25.67 s and the scratch server's 10.98 s rest on one script's readings, not
saved. Statement counts are on one 120-task board and two thread sizes, identical across 3 runs,
not shown to hold on other data. Page windows hold the server's ticks. The page windows are
cold visits only; warm visits were not captured. The live board's contents were not checked, and
the last seal check came before the last commands. Every timestamp on the board falls inside the 25
minutes of seeding, so there is no history of days. No agent was launched, no callback registered,
no heartbeat sent. The instance's script was tried in copy and empty modes, not in seed mode. The
instance left for later trials logged slow-database errors after its restart, after the figures
above were taken.

### The store trial

**The machine.** An Apple M3 Max with 16 cores and 64 GB, shared with other agents' work: the
one-minute load at run start was 111 to 428 (135 of 144 runs record it). Every trial process ran at
nice 10 or 15, while 818 other processes ran at nice 0. PostgreSQL 18.7 from Homebrew ran as a
cluster of the trial's own with the board's settings; SQLite 3.54.1 ran through Python's own
module, in WAL mode with a 5 s busy wait. The client was a throwaway Python client written for the
trial, which replayed the captured statements with one connection a command and retried conflicts
for up to 30 s, as the board's store does.

**The meter.** CPU seconds of a process and the children it reaped. PostgreSQL's server CPU is its
whole process tree, live processes and reaped backends; at fixed work each command's backend was
reaped before reading. Memory is the footprint (the memory macOS charges to a process) summed over
processes every 0.25 s. Controls show the meter moves (n=3): PostgreSQL's server tree used 0.0062 /
0.0067 / 0.0074 s of CPU over 10 s idle, against 0.1189 / 0.1729 / 0.1808 s with one session
writing; the server's tick alone ran 7, 9 and 16 of 20 times in 20 s on PostgreSQL against 20, 20
and 19 on SQLite; a one-byte round trip between two processes took a median of 8.5 to 16 ms and a
95th percentile of 183 to 267 ms (n=3 times 300).

**The loads.** 1, 8, 30 and 60 sessions, each with no pause between commands, a 20 s window, n=3,
for each shape, size and engine: 144 runs, ordered so the engines alternate. Fixed work: one
session, the first 50 commands of session 0, a new connection each, no reader, n=3 per engine and
size.

**Fixed work, in full** (ms a command, min / median / max, n=3):

| Size | Engine | Total | Of it: server | Of it: client |
|---|---|---|---|---|
| base | PostgreSQL 18.7 | 15.73 / 15.86 / 16.82 | 15.09 / 15.20 / 16.15 | 0.64 / 0.65 / 0.67 |
| base | SQLite `FULL` | 6.74 / 7.94 / 9.10 | none | 6.74 / 7.94 / 9.10 |
| base | SQLite `NORMAL` | 6.49 / 8.12 / 8.12 | none | 6.49 / 8.12 / 8.12 |
| live | PostgreSQL 18.7 | 21.61 / 22.02 / 23.22 | 20.86 / 21.18 / 22.30 | 0.75 / 0.84 / 0.92 |
| live | SQLite `FULL` | 10.59 / 13.91 / 15.50 | none | 10.59 / 13.91 / 15.50 |
| live | SQLite `NORMAL` | 10.31 / 11.22 / 13.17 | none | 10.31 / 11.22 / 13.17 |

PostgreSQL's server figure holds background CPU accrued over runs of 22.8 to 45.6 s (base) and 89.5
to 164.2 s (live) of wall clock; the idle rate times the wall time is 0.59 / 0.84 / 1.07 ms a
command at base size and 0.37 / 1.70 / 5.90 at live size. The run totals the client also saved for
PostgreSQL are not cited: they include the client's own polling of the server. The board's own
measurement beside it (one observation a cell, an export of 931 tasks and 13,067 messages, load 75
to 168):

| Board's own run, PostgreSQL | Commands | Server CPU a command | Client CPU a command |
|---|---|---|---|
| one session | 300 | 19.0 ms | 15.7 ms |
| ten sessions | 1,000 | 20.3 ms | 18.7 ms |
| thirty sessions | 3,000 | 20.0 ms | 18.9 ms |

**Answers compared** (one replay each, at both sizes):

| Entry | Statements compared | Differences |
|---|---|---|
| beat, before | 1 | none |
| inbox | 15 | none |
| say, to the orchestrator | 5 | none |
| show | 15 | none |
| claim | 13 | none |
| move to review | 13 | none |
| move to in progress | 8 | none |
| release | 14 | none |
| list | 7 | none |
| next | 7 | none |
| pull | 25 | none |
| beat, after | 1 | none |
| the server's tick | 13 | the marker's value: base 3915 against 3923, live 5216 against 5224 |

Every written table held the same rows after the replay at both sizes.

**Commands completed in 20 s** (medians of n=3; an ordering only, wall clock, loaded machine):

| Shape | Size | Sessions | PostgreSQL | SQLite `FULL` | SQLite `NORMAL` |
|---|---|---|---|---|---|
| one process a session | base | 1 | 16 | 1227 | 1063 |
| one process a session | base | 8 | 83 | 1907 | 2147 |
| one process a session | base | 30 | 397 | 2993 | 3485 |
| one process a session | base | 60 | 773 | 3214 | 4348 |
| one process a session | live | 1 | 14 | 366 | 431 |
| one process a session | live | 8 | 95 | 2385 | 2195 |
| one process a session | live | 30 | 422 | 2632 | 2992 |
| one process a session | live | 60 | 666 | 3111 | 3293 |
| one owner | base | 1 | 70 | 2542 | 2766 |
| one owner | base | 8 | 108 | 3219 | 3548 |
| one owner | base | 30 | 88 | 4589 | 4116 |
| one owner | base | 60 | 74 | 3378 | 3473 |
| one owner | live | 1 | 16 | 703 | 895 |
| one owner | live | 8 | 110 | 1411 | 1406 |
| one owner | live | 30 | 120 | 1407 | 1093 |
| one owner | live | 60 | 68 | 1250 | 1510 |

PostgreSQL's spread within one configuration reached 17.5 times with a process a session and 73
times with one owner; the 24 one-owner PostgreSQL runs completed 1 to 286 commands. CPU per
completed command in these runs is not fixed work, because fixed-rate background is divided by a
count the wall clock bounds: with a process a session, live size, 30 sessions, it was PostgreSQL
24.09 / 26.47 / 42.64 ms against SQLite 8.00 / 8.11 / 8.52 ms, and the ratio across shape runs (2.4
to 7.0 times) is wider than at fixed work (1.6 to 2.0 times) and is not the engines' cost ratio. The
median latency in that configuration was 401 / 712 / 8703 ms against 27 / 43 / 59 ms (wall clock,
loaded machine). That scheduling between low-priority processes explains much of PostgreSQL's slow
wall clock is an inference from the controls, not a measurement.

**Refusals in full** (a process a session, 60 sessions, PostgreSQL):

| Size | Run | Failed | Refused, too many clients | Gave up after 30 s of conflicts | Conflict retries | Peak backends |
|---|---|---|---|---|---|---|
| base | 1 | 9 | 9 | 0 | 630 | 79 |
| base | 2 | 62 | 56 | 6 | 505 | 84 |
| base | 3 | 43 | 43 | 0 | 556 | 84 |
| live | 1 | 32 | 29 | 3 | 262 | 80 |
| live | 2 | 104 | 104 | 0 | 285 | 84 |
| live | 3 | 174 | 174 | 0 | 282 | 82 |

Peak backends counts every process under PostgreSQL's main process at a sample, its own background
processes among them (the trial's sampler counts them all), so it can pass the 64 connections. One
more command gave up after 30 s in a 30-session run; no other PostgreSQL configuration failed a
command. SQLite failed none: its retried busy refusals were 0 / 2 / 10 a run (base, `FULL`, 60
sessions), 3 / 4 / 48 (live, `FULL`) and at most 56 in one run (live, `NORMAL`).

**Memory** (peak summed footprint, live size, 60 sessions, n=3, MiB). Summed footprint counts
PostgreSQL's shared memory once per process, which inflates its figures.

| Shape | What | Min / median / max |
|---|---|---|
| a process a session | PostgreSQL server tree, 80 / 82 / 84 backends | 1237 / 1349 / 1378 |
| one owner | PostgreSQL server tree and the Python owner | 550 / 641 / 654 |
| one owner | SQLite owner, a Python process | 105 / 112 / 118 |

Each session was a Python process of about 32 MB when idle.

**Disk and WAL.** After a run at live size with one session, PostgreSQL's public tables were 29.92
/ 30.03 / 30.11 MB and SQLite's whole file 43.61 / 43.62 / 43.65 MB (`FULL`). These are not like for
like: the PostgreSQL figure leaves out its WAL folder (83.9 MB) and its catalogs. SQLite's WAL
peaked at 4.14 to 51.12 MB across the 48 live-size SQLite runs; PostgreSQL generated 0.34 to 2.84 MB
of WAL a live-size run.

**The long read, per run:**

| Engine | Run | Writer commands in the window | With the long read | Without it |
|---|---|---|---|---|
| PostgreSQL | 1 | 119 | 118 rows not removable | 25 |
| PostgreSQL | 2 | 122 | 117 | 14 |
| PostgreSQL | 3 | 212 | 222 | 11 |
| SQLite `FULL` | 1 | 1659 | WAL 47.2 MB; a checkpoint moved 1179 of 11456 frames | 10.1 MB |
| SQLite `FULL` | 2 | 2594 | WAL 71.3 MB; 1774 of 17782 frames | 16.4 MB |
| SQLite `FULL` | 3 | 2660 | WAL 66.0 MB; 329 of 16327 frames | 14.7 MB |

**The kill.** SIGKILL inside a write of 1 or 5,000 rows, base size, n=3 each. PostgreSQL's backend
was gone 6 of 6 times and the next write took 374.8 to 889.6 ms; SQLite's integrity check passed 6
of 6 and the next write took 4.4 to 12.2 ms. The 5,000-row write had already put 2,945,832 bytes
into SQLite's WAL, which the next opener ignored.

**The backup, in full** (live size, n=3):

| Method | Client CPU s, idle | Server CPU s, idle | Bytes | Wall s, idle, loaded machine | Worst writer wait with 8 writers |
|---|---|---|---|---|---|
| `pg_dump`, compressed, public schema | 0.278 / 0.283 / 0.285 | 0.240 / 0.249 / 0.296 | 890,001 | 24.9 / 25.4 / 36.2 | 15.1 / 16.3 / 17.7 s |
| SQLite backup function | 0.19 / 0.20 / 0.21 | none | 43,511,808 | 1.1 / 1.2 / 1.4 | 0.97 / 1.16 / 1.22 s |
| SQLite `VACUUM INTO` | 0.34 / 0.36 / 0.39 | none | 39,518,208 | 1.8 / 2.3 / 3.3 | 1.07 / 1.34 / 1.85 s |

Without a backup the same 8 writers on PostgreSQL waited up to 12.2 to 17.3 s. One
`pg_basebackup` run failed after 607.85 s, when a checkpoint removed a WAL segment it still needed;
it was not measured further.

**The waiting reader, in full** (base size, n=3):

| Method | Delay, ms | Waiter's CPU over 15 s idle, ms |
|---|---|---|
| PostgreSQL `LISTEN`/`NOTIFY`, `NOTIFY` added by the trial | 5.3 / 11.5 / 13.5 (conventional medians 10.0 / 12.1 / 14.0) | 0.9 / 1.1 / 1.2 |
| PostgreSQL marker polled each second | 397 / 587 / 692 | 4.8 / 5.6 / 6.3, the backend not counted |
| SQLite `data_version` polled each second | 281 / 289 / 451 | 0.9 / 1.2 / 1.2 |
| SQLite `data_version` polled every 100 ms | 24 / 54 / 63 | 10.9 / 11.0 / 11.6 |
| a file watch on SQLite's WAL file | 1.1 / 1.2 / 1.5 | 0.6 / 0.7 / 0.7 |

**The uses of PostgreSQL** were counted with `git grep` at `b28ecf796` over `crates/tasks/src/`:
advisory locks 5 lines in 3 files (2 production); row locks 28 in 10 (none in tests); request
variables 14 in 5; `DO` blocks 10 lines in 5 files (5 production sites, 5 in tests);
`RAISE EXCEPTION` 132 in 25; `jsonb_` functions 542 in 47 (the word `jsonb` alone on 252 lines in 42
files); `LATERAL` 7 in 5; `COLLATE` 13 in 5; catalog lookups 24 in 10; the 3 lines naming `LISTEN`
are `lsof`'s option, not a PostgreSQL use. The 14 functions and 27 triggers come from the schema
dumped from the trial's cluster; the 243 statement constructors from `git grep` for `Pg::` under
`crates/tasks/src/store/postgres/`.

**T3 Code's database sizes** in the scratch data folders the evaluation gave its T3 Code servers
(T3 Code's `--base-dir`, not the account's home folder), the only sizes known:

| State | Size |
|---|---|
| right after its migrations | 1.2 MB (1,204,224 bytes) |
| after short trials | 2.3 to 7.4 MB |
| after three other trials (pi under T3 Code, the agent protocol seam, the Ultracode toggle) | 10.2 to 18.0 MB |
| the seeded data folders of the server-cost trial | 26.7 to 27.0 MB |
| after a trial of the client's cost | 32.8 MB |
| the development stack's data folder | 35.0 MB, with a 3.9 MB WAL |

T3 Code's 64 tables at the commit read are the architecture note's reconciled count of the tables
its migrations make, less those dropped.

**Conditions that differed.** The 8 one-owner PostgreSQL runs of the first repetition were redone
as a separate batch after all the others, at one-minute loads of 111 to 214, after a fix to the
owner; the PostgreSQL reset changed from a full restore to a differential restore part-way through
the runs, while SQLite was reset from a file copy every time. Fixed work covered 6 command kinds;
`list`, `pull`, `move` and `release` ran only in the shape runs.

**Its limits, in one place.** The client was the trial's Python client, not the board's Rust
program: SQLite's CPU and memory are a Python process's and include the PL/pgSQL logic moved into
it, while PostgreSQL's server CPU is the real server. Neither engine used `F_FULLFSYNC`, and the
trial's SQLite is a translation through Python's module, not T3 Code's store or settings. Only CPU a
command at fixed work is a cost figure, and its ratio is of the store's work alone; a whole
command's ratio, about 0.7 to 0.85, is an inference. Counts in 20 s and every latency are wall clock
on a loaded machine and give an ordering only. The refusals at 60 sessions come from the board's own
`max_connections = 64` under a stress load, and the board's local client does not retry them. The
one-owner shape is not how the board works and would have to be built. Equal answers were shown for
the 12 commands of the mix and the tick, once each (10 of the command line's 63 commands), with two
trigger branches untranslated and the blocked-field bookkeeping not reproduced. Disk compares
PostgreSQL's public tables with SQLite's whole file, and PostgreSQL's memory is summed footprint.
The long-read figures come from 8 to 22 times more writing on SQLite. The board's earlier move off
SQLite rests on no measured shortfall in this repository, and the comparison of five engines is in
the consuming project and was not read. A SQLite file gives no hosted board for several machines. T3
Code's database size is known from the evaluation's scratch data folders only (T3 Code's
`--base-dir`), not from long real use. Conditions differed between the sides as said
above. Not citable: the discarded one-owner runs, the PostgreSQL run totals of fixed work, and the
trial's raw capture files.

## Not established

- The board's store on SQLite through its own client: never run. Every SQLite figure here is the
  trial client's, and the whole-command effect is inferred.
- The 512 MiB measure under thirty writers, on SQLite.
- A sizing of the networked owner a shared SQLite board needs (sign-in, TLS, capacity), the merged
  server in that role included; of A at an end where the board is rewritten in TypeScript (a
  PostgreSQL client and the database's start, stop and export in T3 Code's server); and of B and C
  in lines or days. The 18-area table is a judgement, and the counts of code a switch would port are
  counts, not effort.
- Whether the PostgreSQL client T3 Code's repository pins can make the hosted board's login bound
  to the TLS channel: its package is not installed in the copy read.
- How long the middle stages of a staged port keep the board a Rust program, and no run of Rust
  and TypeScript writers on one board.
- Equal answers for the other 53 commands of the board's command line, for the server's own writes
  over HTTP, for the two untranslated trigger branches and for the blocked-field bookkeeping.
- T3 Code's own store performance (not run) and its database's size in long real use.
- A ledger of the board's own inside T3 Code's file, T3 Code's update rollback with board rows in
  the file, and `t3 doctor` with board rows in it: read from code, not run.
- Any figure on a quiet machine; every run here was on a machine at a load of about 80 to 430.
- `pg_basebackup` beyond its one failed run.
- Memory with shared memory counted once rather than once per process.
- The owner's own words for the approval of PostgreSQL on 2026-11-09, which are on a board task not
  read, and the consuming project's comparison of five engines, not read.
- From the scratch Symphony: its script's seed mode, warm page loads, history over days, agents,
  callbacks and heartbeats.
