# What a merge must carry over

A merge with T3 Code must carry over what projects built on the Symphony depend on: calls into its
Rust code, plugins, settings, the task board each repository keeps, and their agents' commands.
Every way that keeps the Symphony's Rust server keeps all of it or nearly all; only moving
everything into T3 Code's TypeScript server, way A, writes much of it again.

Way A, T3 Code's server taking over everything, writes the 3,815-line plugin host and the settings
reader again (read, not run). It cannot carry plugins compiled into a project's own server build,
nor a project's own runners of task work. Whether the consuming project, the first built on the
Symphony, uses either is not known. Way C puts the Symphony's server in front of an unmodified T3
Code and keeps it all but two things (read, not run). T3 Code's top-level addresses, among them
`/ws`, `/mcp`, `/pair` and `/oauth`, become names no Symphony project may take, and the project
list moves off `/`. Under any way, wherever T3 Code's interface replaces the Symphony's pages,
which [the client choice](../../engineering/analysis/merge-client.md#the-choice) decides, what each
browser stores, links into the Symphony and its Mac app change too. When the two run side by side
on one checkout, they work: in one run, one task was done and merged. They also collide in eight
ways, some seen in a run and some read in code, listed under [side by side](#side-by-side). T3
Code's memory adds to the Symphony's: at idle with no agent running, a median of 260 MiB over 3
runs against 69 MiB over 4.

The Symphony was read at commit `b28ecf796` and checked again at `b67d872b2`, and T3 Code read at
`ec128fa4f9`. Beyond that it rests on other documents' trials run on a loaded machine; which Rust
items the consuming project calls is not established. This page decides nothing itself: its facts
bear on [the one-backend choice](../../engineering/analysis/merge-one-backend.md#the-choice),
where each way's cost and gain are sized, and touch [the store](merge-store.md#the-choice),
[who hosts the agents](../../product/analysis/merge-agent-sessions.md#the-choice) and
[keeping up with upstream](../../engineering/analysis/merge-upstream-tracking.md#the-choice).

## The consuming project

T3 Code is "the open-source control plane for coding agents" (`t3code/README.md:9`), an app whose
server is written in TypeScript.
[The one-backend choice](../../engineering/analysis/merge-one-backend.md#the-choice) weighs four
ways of a merge with the Symphony: **A**, T3 Code's server, by a staged port, the Symphony's work
moved in stages into a fork of T3 Code's server, with two backends until a last stage, asked on a
card of its own, retires the Symphony's Rust server (the stages can stop with the board still a
Rust program); **B**, the Symphony's server, re-implementing T3 Code's, so that it answers T3 Code's
client itself; **C**, two backends behind one door, the Symphony's server in front of an unmodified
T3 Code at one address; **D**, no merge, the two linked. Only A, at its last stage, and B end with
one backend. Orkas, the third system weighed, is none of the four ways
([Orkas as a third system](../../product/analysis/orkas-evaluation.md)).

A project that builds on the Symphony pins its crates (Rust packages) to a release tag, runs
plugins, keeps a `symphony.toml` (its settings file) and the files `symphony init` installs, and
keeps its board in its git common dir (the folder git shares among a repository's checkouts,
`crates/tasks/src/folders.rs:10`). What its code calls is held by five compile guards: test files
in this repository that name each public Rust item the consuming project calls, in the shape it
calls it, and stop compiling when one of them changes (`crates/tasks/tests/consumer_api.rs:1-12`).
They hold 472 shapes; 318 of them pin a function's whole signature. Such an item changes only by
the two-release rule (RULES.md `code/consumer-api-two-releases`, as the
[consumer-api-break-release card](../../workflow/analysis/release-candidate.md#consumer-api-break-release)
settled): the replacement ships beside the old item, the consumer moves in its own landing (a change
merged into its main branch), and the old item goes in a later release
([CHECKS](../../workflow/CHECKS.md#consumer-api-changes), read). A `Consumer-Note` is the line a
landing writes into the release notes for what a project must do to take the release, under
`manifest`, `board`, `api`, `settings`, `init`, `tools` or `once`
([CHECKS](../../workflow/CHECKS.md#what-a-landing-tells-a-consumer)). Packages are versioned on
crates.io under MIT (the
[consumer-contract-versioning card](../../engineering/analysis/consumer-contract.md#consumer-contract-versioning)),
and a plugin is a program of its own speaking JSON lines (the
[plugin-delivery-choice card](../../engineering/analysis/plugin-delivery.md#plugin-delivery-choice)),
so a host in another language can start the same plugin programs.

A plugin answers at seams, the points where the Symphony asks it for something (a page component,
a card kind, a route). Protocol 0.6 names 32 calls; 26 are sent to a plugin's process, one
(`commands.run`) runs only inside the Symphony (`crates/symphony-plugin/src/protocol.rs:28-30`),
and five belong to three of the four seams (board fields, prose rules, generators, transports;
generators has no call) that only a linked plugin answers: one compiled into the project's own
build of the server (`docs/engineering/PLUGIN_PROTOCOL.md:110-127`). An execution provider is a
project's own runner of task work, installed through the server package. "A, first stage" is the
start of A's port as
[one backend](../../engineering/analysis/merge-one-backend.md#the-first-stage-as-sized) sizes it:
T3 Code's server in front, which makes sure the machine's installed Symphony release runs its
server and forwards to that server's HTTP API the routes four Symphony pages call. In the table,
each way's column says what that way does to the item, and "Kept" means as today.

| What it depends on | Count and source | A | A, first stage | B | C | D |
|---|---|---|---|---|---|---|
| Public Rust items under the guards | 472 shapes, 318 pinned signatures, in 5 guards | The server package's 14 shapes go if its crate is retired; board items stay if the board stays Rust, else go by the two-release rule | Kept | Kept | Kept | Kept |
| Packages on crates.io | 13 with `publish = true` ([RELEASES](../../workflow/RELEASES.md#packages-on-cratesio)) | Those that stay keep their semver check; a TypeScript server publishes through npm | Kept | Kept | Kept | Kept |
| Process plugins | Protocol 0.6, 32 calls, 26 sent to a process | Programs run unchanged; the host is written again | Kept while a Rust host runs them | Kept | Kept | Kept |
| Linked plugins | The 4 seams only they answer | Lost | Kept only if the Rust server T3 Code starts is the project's own build | Kept | Kept | Kept |
| What `symphony init` installs | 9 skills, 9 recipes, 2 hooks, 6 + 6 allow rules (`crates/symphony/src/init.rs:155`, `:174`), and the extension of Pi, a third agent the board can launch, where a project turns Pi on (`:638-644`) | Text kept; each program the recipes start must answer the same arguments with the same lines | Kept | Kept | Kept | Kept |
| `symphony.toml` keys | 137 under 26 headings ([PROJECT_FILE](../PROJECT_FILE.md)) | Reader written again | Kept | Kept | Kept | Kept |
| The board schema | 37 tables at schema version 28 (`crates/tasks/src/schema.rs:95`): 30 in its contract (`crates/tasks/src/store/postgres/schema.rs:125`) and 7 from additive steps, which add and change nothing already there, the seventh `experiments` (`crates/tasks/src/schema.rs:201`) | Kept on PostgreSQL; another engine is a move, not a schema step | Kept | Kept | Kept | Kept |
| Project ids and document routes | Refused on the 19 reserved routes (`crates/symphony-api/src/project.rs:238`) | Not counted | Not counted | Kept | T3 Code's top-level names reserved too | Kept |
| The name | `symphony.toml`, `symphony.just`, `SYMPHONY_` variables | Changes if renamed | Changes if renamed | Changes if renamed | Changes if renamed | Changes if renamed |

The A column counts what exists, read from the code, not the effort to port it; the TypeScript
sizes of a port are [one backend](../../engineering/analysis/merge-one-backend.md)'s. If A retires
the `symphony_server` crate, all 14 of its guarded shapes go
(`apps/symphony-server/tests/consumer_api.rs:22-59`), and seven of them can have no TypeScript
counterpart at all: `binary::run` (a consumer's own server with linked
plugins), the four execution-provider items (`binary::run_with_providers`, `Provider::new`,
`Provider::with_capacity`, `execution::install`), `hosted::router` and `hosted::Config::new`. The
board either keeps its Rust code and moves its SQL layer (49 files, 8,185 lines) to a new engine,
or is rewritten in TypeScript: a store of 142 files and 43,981 lines, held by 2,801 tests in
`crates/tasks/tests` and 1,810 in `crates/tasks/src`, all written against Rust items (counted at
`b28ecf796`). The plugin host (3,815 lines, 3,813 lines of tests) must be written again with the
rules of `crates/symphony/src/plugins/process.rs` (a limit on restarts in a time window, a queue
and a size cap for each line, at most three gates questions at once), and the 26 call shapes a
process is sent declared anew, since TypeScript types are generated from Rust (by ts-rs) only in
`symphony-api` and `symphony-blocks`. A program replacing `tasks` or `symphony` must sit where the
recipes look for one (`crates/symphony/shipped/symphony.just:21`). A settings reader must refuse an
unknown key in the settings check and ignore it with one log line in the running server
(`crates/symphony/src/project/file.rs`), and the board reads its own keys, `[experiments]` and
`[dreams]` among them, from the main checkout's copy (`docs/operations/PROJECT_FILE.md:11-13`).
How the 137 keys meet T3 Code's own 92 per T3 home, its state folder `~/.t3`
(`t3code/packages/contracts/src/settings.ts:1433`), is
[settings](../../product/analysis/merge-settings.md)'s question.

In release notes, A owes `Consumer-Note: api` for each board or server item it replaces or removes,
`settings` for any key read anew or dropped, `init` if the recipes or hooks change beyond a new
`symphony init`, and `board` and `once` for a board moved to another engine. B and D owe none for
anything that exists today; a new page is an addition. C with T3 Code at the root moves the
Symphony's project list off `/` and `/api/projects` (`crates/symphony-api/src/listing.rs:15`) and
adds T3 Code's top-level names to the reserved routes, on which a document is never served and a
project's id is refused (`crates/symphony/src/machine/registry.rs:232`, read); whether that owes a
`Consumer-Note` is not established. A rename reaches the consumer under every way, through
`symphony.toml`, `symphony.just` and the `SYMPHONY_` variables its recipes set or read
([the product's name](../../design/analysis/product-name.md)). Whether A, or its first stage on
release programs, can serve the consuming project at all turns on two facts
[not established](#not-established): which public items it calls today, and whether it uses a
linked plugin or installs execution providers.

## The agents

The Symphony's agent-activity files record 3,001 sessions started (930 on Claude models, 252 on
Codex, 66 release filers, 1,753 with no model recorded) over 364.1 hours of recorded activity,
0 / 2 / 49 started an hour (min / median / max), and running agents peaking at 25 in an hour
([the sessions trial](../../product/analysis/merge-agent-sessions.md#the-sessions-trial)).
They also record 49,539 changes to stale and 1,286 to lost: these are the board's heartbeat states
(below), not failures. Each session reaches the board through the interface below; "Unchanged"
means as today, and "As C" that D does what C does. The A column's rows on hooks, callbacks, allow
rules and agent launch, and the `callback` step of its skills row, hold only where the board's
agents become T3 Code threads, answer A of
[the agent-hosting choice](../../product/analysis/merge-agent-sessions.md#the-choice); at A's first
stage, and at every stage under that card's alternative B, the launcher starts them in terminals
that outlive the server, those four rows read as they do under B and the `callback` step does not
change.

| What agents use | Count and source | A | B | C | D |
|---|---|---|---|---|---|
| `tasks` commands and their output lines | 63 (`crates/tasks/src/cli/usage.rs` `GROUPS`) | Kept in Rust over a new store, or written again behind the same recipe | Unchanged, to the byte | Unchanged, to the byte | Unchanged, to the byte |
| `tasks api`, the JSON contract programs call | 72 methods, version 2.8 (`crates/tasks/src/cli/api.rs:29`, `:37`) | Written again if the board moves to TypeScript | Unchanged | Unchanged | Unchanged |
| The delivery request the land (the step that merges a finished task) sends to `symphony-github` | 1 request shape (`crates/symphony-github/src/deliver.rs:1-5`) | Whatever replaces the land must send it, or the program is written again | Unchanged | Unchanged | Unchanged |
| Recipe names in the skills | 9 names: 8 installed, 1 the consumer's `merge-feature` recipe; 132 mentions at `b28ecf796` | Kept while each recipe starts a program of the same name | Unchanged | Unchanged | Unchanged |
| Skills (instruction files an agent loads by name) | 9 skills in 17 files, two of them the brief templates the land fills when it files a dream or a refactor review (`crates/symphony/src/init.rs:278-280`); at `b28ecf796`, 15 files of 855 lines naming 32 `tasks` subcommands | Text kept while commands keep names and output, and the templates while what replaces the land fills them; the `callback` step changes | Unchanged | Unchanged; T3-started agents: below | As C |
| Hooks (commands Claude Code runs around a tool call) | `tasks-beat` and `memory-guard`, on 3 event bindings (`crates/symphony/src/init.rs:155`); Pi's extension runs `tasks-beat` on each tool call (`crates/symphony/shipped/pi/symphony.ts:10-17`) | Fire inside T3 Code's Claude (below); Codex runs none, as today | Unchanged | Unchanged | Unchanged |
| Callbacks (the board pushing a message into a running agent) | Claude's inbox socket, a socket of Pi's extension that takes the same envelope (`crates/symphony/shipped/pi/symphony.ts:18-24`), `codex queue` (Codex's command that queues a message into a thread), an inbox fallback (`crates/tasks/src/store/callbacks.rs`) | Changes for every agent: T3 Code holds the process and closes it when idle | Unchanged | Board-launched: unchanged; T3-started: below | As C |
| Allow rules (commands that pass without asking) | 6 Claude, 6 Codex (`crates/symphony/src/init.rs:174`) | Full access: nothing asks, the rules gate nothing; Supervised: loaded rules would pass first (read) | Unchanged | Board-launched: unchanged; T3-started: below | As C |
| Agent launch | `tasks launch` of Claude Code, Codex and, where a project turns it on, Pi (`crates/tasks/src/launch/defaults.rs:47`), worktrees, `restore`, `reap` (`crates/tasks/src/launch/mod.rs`) | Replaced by a T3 Code thread; `restore`, `reap` and the pane watch have no counterpart | Unchanged | Unchanged; a T3 Code thread is a second way in | As C |
| `symphony` CLI and `symphony serve` | 18 commands, 33 functions (`crates/symphony/src/cli/commands.rs`, `crates/symphony/src/cli.rs`) | Written again, or kept as Rust beside the TypeScript server | Unchanged | Unchanged | Unchanged |

A T3 Code thread is one conversation with an agent in T3 Code; its Full access mode runs the
agent's commands unasked, and its Supervised mode passes Claude's approval questions to the person
(read, below). A worktree is a second checkout on a branch of its own; `restore` reopens an agent's
recorded conversation there, `reap` closes idle agents, and the pane watch tells the board an
agent's terminal waits on an approval (`crates/tasks/src/launch/mod.rs:18-24`,
`crates/tasks/src/cli/attach/panes.rs:1-3`).

Under A the skills read the output lines as much as the commands, and the tests that hold them
cannot hold a TypeScript `tasks`: the 760 CLI tests (counted at `b28ecf796`) and the 32 held calls
of the api's contract test run the Rust command line inside the test process
(`crates/tasks/tests/cli/main.rs:117-127`), so a test harness that starts a real process comes
first. The command line also stops standing on its own: today the first board command starts the
board's PostgreSQL (`crates/tasks/src/server/postgres.rs`), and detached `tasks` processes
deliver callbacks (`crates/tasks/src/store/dispatcher.rs`), dispatch lands
(`crates/tasks/src/land/dispatch.rs`) and run `on_land` (`crates/tasks/src/on_land.rs`). With the
board in T3 Code's server, the command line either opens T3 Code's database file itself, as T3
Code's own commands do (`t3code/apps/server/src/persistence/Sqlite.ts:156-158`, cost not
measured), or reaches no board while that server is down, and that background work stops with the
server (read). Under C and D, agents the board launches see no change; those started from a T3 Code
thread follow.

**An agent started from a T3 Code thread**, in the
[complement trial](../../product/analysis/merge-agent-sessions.md#the-complement-trial), which
worked one made-up project with both systems together (one run of each step, Claude's Haiku model
at low effort, T3 Code's Supervised mode set by the trial, the owner's real home folder loaded, the
folder never marked trusted for Claude, and the release `release-2026-11-27` running while the
code was read at `b28ecf796`), loads the project's skills and runs its hooks on all 32 of its tool
calls; T3 Code calls `query()` of the Agent SDK (Anthropic's library for driving Claude Code from a
program) with no `settingSources`, so the owner's user-level settings, plugins and hooks load too
(read). The board's callback lasts only while T3 Code keeps the idle process, about 120 s (n=4 in
the sessions trial, 120.02 / 120.08 / 121.03 s on T3 Code's log clock, wall clock, loaded machine).
A waiting thread that holds a task reads stale after 90 s and lost after 600 s, while T3 Code can
still resume it (read from `crates/tasks/src/health.rs:7-10`, `:55-79`, and the idle close, not
observed). All 20 board calls asked for approval, a count that follows from the trial's mode and
the model's command shapes: 11 of them single commands an allow rule matches and 9 compound, at
least 3 of which chain commands no `Bash(just tasks:*)` rule covers; a plain terminal `claude -p`
in the same folder printed that it ignored the 6 allow entries because the folder was not trusted
(n=1), a warning T3 Code did not show; that the untrusted folder caused the prompts of the 11
single commands is inferred for T3 Code from that terminal run and not separated from its mode.
Trusting the folder and T3 Code's `auto` mode, the one the Symphony launches Claude with, were not
tried. The detail is
[agent sessions](../../product/analysis/merge-agent-sessions.md#the-board-worked-from-a-t3-code-thread);
what collides is under [side by side](#side-by-side).

The approved [agent-hosting direction](../../product/analysis/merge-agent-sessions.md#the-choice)
is A: open the agent's T3 thread from its task, watch tools, answer questions, approve actions and
steer it. The terminal launcher carries the initial stage. Recovery, idle-message delivery and
permission behavior remain migration requirements, with no board-launched thread trial.

## The live state

What a project keeps, where, what exports it, and what each way does to it. The one size on record
is an export of this repository's board, 18,156,893 bytes for 931 tasks, 13,067 messages and 1,412
sessions, dated in [the store baseline](board-store-baseline.md). A decision card is a checkbox
line in a Markdown document that puts one decision to the owner; its mark records the verdict.
"In place" means unchanged.

| What | Where it is kept | What exports it today | A | B, C, D |
|---|---|---|---|---|
| The board | PostgreSQL, 37 tables, in the project's git common dir (`crates/tasks/src/folders.rs:10`) | `tasks-copy --board --out` for 16 tables; `tasks snapshot`; `tasks export` | Stays in PostgreSQL, or moves (below) | In place |
| The board's files | Heartbeat keys, the land's records, those of the sweep (the board's cleanup of finished worktrees) and the dispatcher's, beside PostgreSQL (`crates/tasks/src/folders.rs:8-10`) | Files; none is a table | Readers and writers move with what replaces the board, land and sweep | In place |
| Decision cards | Markdown in git: 146 cards at `b28ecf796` (151 card lines in 59 tracked files, less 5 worked examples) | Git; `symphony status --json` | Stay in git; the card parser, the register lock (the one lock every card save takes, `crates/symphony/src/save.rs:1-2`), the verdict journals (the server's files of saved verdicts), `crates/symphony/src/decided.rs` (which ends a task's wait on a card) and `crates/symphony/src/closed_words.rs` (the lint that refuses a closed card whose words changed) written again or reached through `symphony serve` | In place |
| Asks (the owner's questions about a place in a document) and the chat outbox | A SQLite file of 4 tables driven by the `sqlite3` program (`crates/symphony/src/asks.rs:353`) | `symphony ask`; a file copy | The server drains the outbox each board tick (`apps/symphony-server/src/live/machine_work.rs:327-330`, `crates/symphony/src/callbacks.rs`): a TypeScript server must, or the tables move | In place |
| Artifacts | Per checkout, through `Project::artifact`; uploads by content (`crates/symphony/src/uploads.rs`) | Plain files | Stay per checkout; T3 Code keeps its own attachments in its home (`t3code/apps/server/src/config.ts:155`) | In place |
| Recorded runs | JSONL day files the stamps (a task's recorded evidence) read before a land (`crates/tasks/src/runs.rs`, `crates/tasks/src/stamps/read.rs`) | The files are their own export | Recorder and stamp readers written again or kept in Rust; T3 Code has no recorder | In place |
| Reports day files | One file a day under `symphony/reports` in the git common dir (`crates/tasks/src/reports.rs:37`), with a `.lock` the server's hourly roll-up and `tasks reread` share (`:567-571`) | The files are their own export | Whatever replaces the roll-up and `tasks reread` takes the same lock; a re-read writes a closed day's file again to place its calls (`crates/tasks/src/reports/reread.rs:15`) | In place |
| GitHub exchange, release run | Folders beside the board (`crates/tasks/src/folders.rs`) | Files | Whatever replaces `symphony-github` and the release run must read them | In place |
| The machine folder (the Symphony's state for one machine) | Registry of projects, people, sign-in, notices, `releases/NAME/bin` and the `current` link to the release the machine runs (`crates/symphony/src/machine/registry.rs`, `crates/symphony/src/machine/release.rs`; code read, folder not read) | No command: copy the files | T3 Code keeps projects in its database and settings in its home: registry, people and sign-in need a mapping, and the recipes' `current/bin` a new target | In place |
| The Mac app's servers | `servers.json` in the app's own folder (`apps/symphony-desktop/src/servers.rs:15`) | A file | Replaced if T3 Code's desktop app ships | In place; under C, see below |
| Per-browser state | `localStorage` and `sessionStorage` keyed by project id (`apps/symphony-web/src/storage.ts:11-38`); IndexedDB `symphony-cache` (`apps/symphony-web/shell/cache.ts:174`) | None | Lost unless the new client reads the same keys on the same origin | In place, unless T3 Code's interface replaces the pages: then as A |
| Links | 19 reserved routes (`crates/symphony-api/src/project.rs:238`) plus every document route; at `b28ecf796`, 38 lines in 19 tracked files with a literal `127.0.0.1:8765/` | None | A redirect each, or they break | In place, unless T3 Code's routes replace these: then as A |

**The board's export and its gap.** A test places every board table once and fails on a table in
none or two (`crates/tasks/src/store/copy.rs:551-568`). 16 tables are copied by `tasks-copy --board
--out` into JSON no engine owns (`crates/tasks/src/rows.rs` `Dump`); 6 are left out of that copy
and rebuilt from the rest (`copy.rs:500-519`); 15 are carried, read beside the copy when a snapshot
is restored (`copy.rs:174-190`): `callback_state`, `callback_lease`, `callback_event`,
`chat_event`, `writer`, `artifact_ledger`, `unanswered_restore`, `counter`, `setting`, `people`,
`people_group`, `people_log`, `ownership`, `held_message` and `experiments`. `Store::carried()`
already reads those into JSON (`copy.rs:258-285`), but no command prints it and nothing loads a
whole set; `tasks snapshot` copies the PostgreSQL files with the server stopped
(`crates/tasks/src/cli/snapshot.rs`), and `tasks export` writes one-way Markdown. No finished
trial moved the carried tables with data. The store trial ran at `b28ecf796`, when 14 tables were
carried: in its two source boards, and so in its copies, 11 of those 14 were empty, and only
`callback_state` (60 rows), `writer` (1) and `counter` (634 in one board, 635 in the other) held
rows, read from the trial's raw row counts alone, which neither its account nor its check covers.
Its copies were made by its own Python harness replaying captured statements, not by the board's
code, and it ended with status "partial" ([the store trial](merge-store.md#the-store-trial)).

**Schema moves, releases and the way back.** A project takes a release by reading its notes,
taking the commands, running `symphony init` again, moving its board with `just tasks migrate` once
no session runs the older commands, and restarting; an older command refuses a newer board before
it writes ([RELEASES](../../workflow/RELEASES.md#taking-a-release), read). Going back is the release
before; a moved board stays at the newer schema, its earlier state in the snapshot the refresh took
([the way back](../../workflow/RELEASES.md#the-way-back)). Under B, C and D this stays as it is.
Under A every writer of the board (each program that writes it, named in [an order](#an-order))
must be on one schema before it moves, the rule the
[board-schema-at-update card](../../engineering/analysis/plugin-delivery.md#board-schema-at-update)
approved; the way back across a change of engine is not established.

**Moving the board** to another engine is [the store](merge-store.md#the-choice)'s question;
moving it into T3 Code's database file is a later one, not on that card
([what B or C leaves to a later card](merge-store.md#what-b-or-c-leaves-to-a-later-card)).
Two facts bear on both here. T3 Code keeps one
SQLite file per T3 home (`t3code/apps/server/src/config.ts:154`), written by its server and its own
command-line commands from separate processes that wait on each other up to 5,000 ms
(`t3code/apps/server/src/persistence/Sqlite.ts:53`, `:71-72`), its ownership lock
(`t3code/apps/server/src/serverOwnership.ts:192`) guarding migrations, not every write; the board
lives per repository. Nor is that file the hosted board, the board's approved home off the machine
(a PostgreSQL database for one project that a platform runs, the
[hosted-postgresql-database-boundary card](hosted-postgresql.md#hosted-postgresql-database-boundary)),
built behind a feature no default build and no installed release has, so no command reaches it
yet ([POSTGRESQL](../POSTGRESQL.md#a-hosted-board)).

**Per-browser state, links and the Mac app under C.** The one-roof trial put both systems behind
one address through a stand-in Node front written for the trial, not the Symphony's server, the
Symphony side a private scratch server whose base the stand-in wrote into its page, T3 Code at the
root only, and reads only
([the trial](../../engineering/analysis/merge-one-backend.md#the-one-roof-trial)). The Symphony's
page names its scripts under an unprefixed `/assets/`, which T3 Code at the root answers: on a pure
path split 0 of 12 Symphony page loads drew; with the base in the page and requests routed by page
and script Referer, a routing the machine server does not have, 12 of 12 did, and a Symphony task
address loaded cold landed 3 of 3 (0 of 3 through the plain front). So C needs that routing built
or the client bundle moved. On one origin T3 Code's `Path=/` session cookie rode on 10 of 10 watched
Symphony requests, a script on a Symphony page read T3 Code's project list as a signed-in session,
and a T3 Code page opened the Symphony's IndexedDB (reads only, n=3): the two clients are not kept
apart, and whether that is acceptable is
[remote access and identity](../../product/analysis/merge-access-and-identity.md)'s question. The
Mac app shows a server as lost unless `/api/projects` answers with a Symphony project list, and a
404 there as an older Symphony whose pages still open (`apps/symphony-desktop/src/read.rs`, read),
so an installed app older than a move of that path shows a C server as lost unless T3 Code answers
404 there, which was not tried. Which desktop app ships is
[the desktop app](../../product/analysis/merge-desktop.md#the-choice)'s question; A with T3 Code's
app would replace the thin Mac shell the
[desktop-client card](../../product/analysis/desktop-client.md#desktop-client) chose.

## Side by side

Running both on one machine and one project is what D is day to day, and what C is for any agent
started from a T3 Code thread. It works: in the complement trial a T3 Code server and a scratch
Symphony served one checkout and the task landed as `e8cd4b5` (one run). Beside the scratch
Symphony, a server of the installed release that gave the later trials a board, the live machine's
three registry files kept their sha256 at three checks and the live server kept the same process at
the two checks that recorded it; the live board's contents were not checked, and the last trial
commands came after the last check ([the scratch Symphony](merge-store.md#the-scratch-symphony)).

What does not collide (read): the ports, 8765 (`apps/symphony-server/src/home.rs:34`) and 3773
(`t3code/apps/server/src/config.ts:30`); the state folders, the Symphony's machine folder and
`symphony/` in the git common dir against `~/.t3`; the refs, `refs/t3/orchestration-v2/checkpoints/…`
(`t3code/apps/server/src/orchestration-v2/CheckpointService.ts:37`, 9 of them in the trial's
project) against `refs/symphony/…`; and the project files, `t3.json` and `symphony.toml`.

Where they collide:

| Conflict | What happens | Evidence | Run or read | n |
|---|---|---|---|---|
| The main checkout left off `main` | A thread started in the main checkout, T3 Code's worktree option unused; the model (Haiku, low effort) ran `git checkout -b` there, and the land refused until `git checkout main`. What happens in that setup, not a fixed behaviour of T3 Code or the skill | Complement trial | Run | 1 |
| The board's callback dies with T3 Code's idle close | T3 Code closes an idle Claude at about 120 s and the board then retires the callback; `t3 thread send` reached the resumed session after the close, so what is lost is the board's own channel; a turn after an idle server restart also resumed the same session | Complement trial (close, retire, send); sessions trial (close, restart) | Run | Close 4; retire 1; send 1; restart 1 |
| A pushed message is hidden | A socket message showed in T3 Code as "Background activity updated", not as text | Complement trial | Run | 1 |
| Allow rules and T3 Code's modes | Full access, T3 Code's code default, is passed to Claude as `bypassPermissions` and asks nothing, so the rules gate nothing; Supervised, passed as Claude's `default` mode, asked for all 20 board commands, cause not separated from the untrusted folder; 3 non-board calls ran unasked, cause not established | `t3code/packages/contracts/src/providerPolicy.ts:32`; `t3code/apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts:3928-3935`; complement trial | Read; run | 20 calls in 1 run |
| The beat hook under load | Hooks fire on 32 of 32 tool calls; `tasks-beat` passed its 10 s timeout in 3 of 5 tool-running turns, under heavy load and the trial's logging wrapper, losing one heartbeat each time | Complement trial | Run | 3 of 5 turns |
| A card ticked in T3 Code's Markdown view | A tick on a plain task box wrote `- [x]` to disk, and `x` reads as approved on a card line (`crates/symphony-docs/src/syntax/card.rs:100`): a tick on a card would set its mark with no dated owner line and without the register lock. `decided.rs` ends no block on the mark alone (`crates/symphony/src/decided.rs:65-148`, read); whether the owner's queue of cards acts on it is not established | [t3-workspace trial](../../product/analysis/merge-threads-and-chat.md#the-workspace-trial); code | Run; read | 1 |
| The sweep and T3 Code's worktrees | The sweep, the board's cleanup of finished worktrees, treats every worktree git lists as its own (`crates/tasks/src/sweep.rs:7-8`), removes one that is old, bound to no live or stale board session, idle, clean and merged (`:10-35`) and deletes its branch (`:70-80`); T3 Code's are in its home (`t3code/apps/server/src/config.ts:166`) on `t3/` branches (`t3code/packages/shared/src/git.ts:111-119`), and no board session is bound to them | Code | Read | Not run |
| One T3 Code per T3 home | T3 Code's ownership lock keeps one T3 Code server per T3 home, so under C a T3 Code the Symphony starts and T3 Code's own desktop app or background service on the same `~/.t3` cannot both run: the second refuses to start, unless one is given a T3 home of its own | `t3code/apps/server/src/serverOwnership.ts:43-51` | Read | Not run |

**Memory adds up.** After 300 s idle with no page open, T3 Code's footprint (the memory charged to
all its processes) was 257.5 / 260.1 / 260.3 MiB (min / median / max, n=3) against the Symphony's
68.1 / 69.1 / 74.4 MiB, a private one-project server with its own PostgreSQL (n=4); with one page
open, at the end of the second 300 s window, 277.8 / 284.5 / 287.5 MiB (n=3) against 79.1 / 82.7 /
84.1 MiB (n=4), read from the trial's summary. All on one machine at a load average of about 203
(one reading) with 7.8 GB of swap in use, each system's figure from its own runs (overlapping in
time, never one measure of the two together), idle windows beginning 14 to 31 s after ready, tiny
fixtures, no git remote and no agent running: never a cost of T3 Code with agents at work
([the server cost trial](../../engineering/analysis/merge-one-backend.md#the-server-cost-trial)).

## An order

Which parts can be carried over one at a time and which only all at once, as the code's
dependencies force them under A. This is not a plan: the plan is written from the owner's answers.

1. **Freeze the contracts other programs and texts call** first: `tasks api` 2.8, protocol 0.6,
   the 63 commands and their output lines, the recipe names, the 137 keys, the delivery request.
2. **Complete the board's export before any engine change**: a command that prints
   `Store::carried()` and a loader on the new engine, as the engine-neutral copy holds 16 tables of
   37 (`crates/tasks/src/store/copy.rs:174-190`, `:258-285`); the board's files move with it.
3. **The store before the server**, which reads and writes the board in its own process
   (`crates/symphony/src/taskview.rs`, `crates/symphony/src/save.rs`). A refresh moves a board only
   when every writer seen in the last week is on its schema
   (`docs/operations/BOARD_OPERATIONS.md:190-197`), so the writers move together: the `tasks` CLI,
   the server, the detached dispatcher, the land processes, `symphony-build`, and any program of a
   project that opens the board through its crate (`:123-127`).
4. **The board before callback delivery**: a command line's write leaves delivery to a detached
   dispatcher (`crates/tasks/src/store/callbacks.rs:1-7`); four carried tables are delivery state.
5. **The document side with or after the board**: the card parser, the register lock, the verdict
   journals and `decided.rs` need both.
6. **The asks outbox after the server**, which drains it
   (`apps/symphony-server/src/live/machine_work.rs:327-330`).
7. **`symphony-github` last**: it reaches the board only through `tasks api`, and the land calls it
   through the `deliver` request (`crates/symphony-github/src/deliver.rs:1-5`).
8. **The consumer last**, never before a release that carries both the old item and its
   replacement ([CHECKS](../../workflow/CHECKS.md#consumer-api-changes)); a linked plugin becomes a process
   plugin first, giving up the four linked-only seams, and execution providers are lost the same way.

Under B, C and D, steps 2 to 6 do not arise: the board, the documents and the agent path stay where
they are. What remains is step 1 for new pages, the side-by-side conflicts for agents started from
a T3 Code thread, and, wherever T3 Code's interface replaces the Symphony's pages, which
[the client choice](../../engineering/analysis/merge-client.md#the-choice) decides, the per-browser
state, the links and the Mac app.

## Paperclip state

The Paperclip decision distinguishes following ported code, building its ideas in the selected
backend and taking nothing for now. Using its company or issue model as a reference creates no
Paperclip database to migrate. Porting any subsystem would add a mapping for the particular
agents, issues, grants or receipts it actually consumes. No such importer or live migration was
tested. The existing Symphony board and document migrations remain the scope of the inventory
above. [Paperclip options](../../product/analysis/paperclip-evaluation.md#the-ways-to-take-something).

## How it was measured

"Run" marks what a trial observed, "read" what was read in the code and not run; each figure from a
run links the method section of the document that owns the trial. This document owns no trial, and
nothing was built or run for it. The Symphony's code and documents were read at `b28ecf796` and
checked again at `b67d872b2`, 100 commits later: every line citation of the repository is numbered
at `b67d872b2`, and each statement about the Symphony holds there. The trials ran against
`b28ecf796` or the installed release, as each says, and their figures were not taken again.

Every count below is a read-only counting command over this repository or the T3 Code checkout,
first taken on 2026-12-01. A count read off one constant or taken by one command over one file
was taken again at `b67d872b2` on 2026-12-02 and is that commit's. A count over many files (lines,
tests, mentions, card lines, links) stays as taken at `b28ecf796`, as its comment below says.

Counting commands (reads) over this repository:

```sh
# Consumer guards: 205, 223, 14, 23, 7 = 472 shapes; 138, 149, 10, 15, 6 = 318 pinned signatures
rg -c 'let _' {crates/tasks,crates/symphony,apps/symphony-server,crates/process-cwd,crates/repository-read}/tests/consumer_api.rs
rg -c 'let _: fn' {crates/tasks,crates/symphony,apps/symphony-server,crates/process-cwd,crates/repository-read}/tests/consumer_api.rs
grep -n 'let _' apps/symphony-server/tests/consumer_api.rs          # the 14 server shapes, lines 22-59
# Protocol: 32 call tags (plus one file name); commands.run loopback only; 5 calls never asked of a process
rg -o '"[a-z_]+\.[a-z_]+"' crates/symphony-plugin/src/protocol.rs | sort -u
sed -n 28,30p crates/symphony-plugin/src/protocol.rs; sed -n 110,115p docs/engineering/PLUGIN_PROTOCOL.md
# board_fields.validate, prose_rules.check, transports.alive/deliver/register: 32 - 1 - 5 = 26
# Plugin host: 708 + 1,888 + 160 + 412 + 647 = 3,815; tests 3,177 + 360 + 276 = 3,813
wc -l crates/symphony/src/plugins.rs crates/symphony/src/plugins/{process,process_content,process_seams,measure}.rs
wc -l crates/symphony/src/plugins/{process_tests,measure_tests,process_content_tests}.rs
grep -n 'QUEUED\|LINE_MAX\|WINDOW\|GATES_AT_ONCE' crates/symphony/src/plugins/process.rs   # the host's rules
grep -l ts-rs crates/*/Cargo.toml apps/*/Cargo.toml                 # symphony-api, symphony-blocks
# What init installs: ALLOW [&str; 6] line 174, HOOKS [Hook; 2] line 155; 6 Codex rules; Pi's extension, line 644
rg -n 'const (ALLOW|HOOKS)|fn install_pi' crates/symphony/src/init.rs; rg -c '^prefix_rule' crates/symphony/shipped/codex.rules
rg -n '^_symphony|^[a-z-]+ .*:$' crates/symphony/shipped/symphony.just   # 3 variables (21, 26, 35), 9 recipes
rg -o --no-filename 'just [a-z][a-z0-9-]*' crates/symphony/shipped/skills | sort | uniq -c   # 9 names; 132 mentions at b28ecf796
rg -o --no-filename 'just tasks [a-z][a-z-]*' crates/symphony/shipped/skills | awk '{print $3}' | sort -u | wc -l   # 32 at b28ecf796
git ls-files crates/symphony/shipped/skills | xargs wc -l          # 17 files; 855 lines in 15 files at b28ecf796
sed -n 278,280p crates/symphony/src/init.rs                      # task-orchestrator's two templates
# Pi: the third agent, its extension's beat and socket
sed -n 47p crates/tasks/src/launch/defaults.rs; sed -n 10,24p crates/symphony/shipped/pi/symphony.ts
# The command line and the api: 63 commands; 72 methods; MAJOR 2, MINOR 8; 32 held calls over 26 methods
awk '/const GROUPS/,/^];/' crates/tasks/src/cli/usage.rs | rg -o '"[a-z][a-z-]*"' | sort -u | wc -l
grep -oE '^\s+"[a-z_]+"( \| "[a-z_]+")* =>' crates/tasks/src/cli/api.rs | grep -oE '"[a-z_]+"' | sort -u | wc -l
rg -n 'pub const (MAJOR|MINOR)' crates/tasks/src/cli/api.rs
tr '\n' ' ' < crates/tasks/tests/cli/api/contract.rs | grep -o -E 'held\([[:space:]]*"[a-z_]+"' | wc -l
tr '\n' ' ' < crates/tasks/tests/cli/api/contract.rs | grep -o -E 'held\([[:space:]]*"[a-z_]+"' | grep -o '"[a-z_]*"' | sort -u | wc -l
rg -n 'const OWN' crates/symphony/src/cli/commands.rs              # [(&str, &str); 18]
# symphony serve: 33 names, 24 in the arms of dispatch and 9 asks_ in asks_call (lines 677-866)
sed -n 677,866p crates/symphony/src/cli.rs | rg -o '^\s+"[a-z_]+"( \| "[a-z_]+")* =>' | rg -o '"[a-z_]+"' | sort -u | wc -l
# Settings: 26 headings, 137 key rows; the keys the board reads itself
rg -n '^## `' docs/operations/PROJECT_FILE.md | wc -l; rg -c '^\| `[a-z_]+`' docs/operations/PROJECT_FILE.md
sed -n 11,13p docs/operations/PROJECT_FILE.md
# The board: TABLES [Table; 30]; 7 more from the additive steps (setting, people, people_group,
# people_log, ownership, held_message, experiments) = 37; VERSION 28; Dump 16; CARRIED 15; LEFT 6;
# the placement test
rg -n 'TABLES: \[Table; [0-9]+\]' crates/tasks/src/store/postgres/schema.rs; rg -n 'pub const VERSION' crates/tasks/src/schema.rs
rg -o --no-line-number 'tables: &\[[^]]*\]' crates/tasks/src/schema.rs
awk '/pub struct Dump/,/^}/' crates/tasks/src/rows.rs | rg -c 'pub [a-z_]+:'
sed -n 165,190p crates/tasks/src/store/copy.rs; sed -n 257,285p crates/tasks/src/store/copy.rs
sed -n 497,519p crates/tasks/src/store/copy.rs; sed -n 549,570p crates/tasks/src/store/copy.rs
sed -n 262,310p crates/tasks/src/server/postgres/lifecycle.rs     # the restore writes carried rows back
git ls-files crates/tasks/tests/store/catalogue/                   # 11 postgresql-*.txt, 1 surrealdb-28.2.txt
# Statement layer, at b28ecf796: 49 files, 8,185 lines, 670 jsonb_ uses; 29 test files sending SQL of their own
git ls-files crates/tasks/src/store/postgres | wc -l; git ls-files crates/tasks/src/store/postgres | xargs cat | wc -l
rg -o --no-filename 'jsonb_[a-z_]+' crates/tasks/src/store/postgres | wc -l; rg -n 'STILL_SENDS' crates/tasks/tests/raw_fence.rs
# Store module, at b28ecf796: 142 files, 43,981 lines; 34,276 outside test files; crates/tasks/src 136,299 outside test files
git ls-files crates/tasks/src/store | wc -l; git ls-files crates/tasks/src/store | xargs cat | wc -l
git ls-files 'crates/tasks/src/store/*.rs' | rg -v '(^|/|_)tests?\.rs$|/tests/' | xargs cat | wc -l
git ls-files 'crates/tasks/src/*.rs' | rg -v '(^|/|_)tests?\.rs$|/tests/' | xargs cat | wc -l
# Tests, at b28ecf796: 4,629 in the crate, 2,801 in tests/ (132,213 lines), 1,810 in src/; 760 CLI tests
git ls-files 'crates/tasks/*.rs' | xargs grep -h -E '^\s*#\[(test|tokio::test)' | wc -l
git ls-files 'crates/tasks/tests/*.rs' | xargs grep -h -E '^\s*#\[(test|tokio::test)' | wc -l
git ls-files 'crates/tasks/tests/*.rs' | xargs cat | wc -l
git ls-files 'crates/tasks/src/*.rs' | xargs grep -h -E '^\s*#\[(test|tokio::test)' | wc -l
git ls-files 'crates/tasks/tests/cli/*.rs' | xargs grep -h -E '^\s*#\[(test|tokio::test)' | wc -l
# CLI test files, at b28ecf796: 80; 66 use symphony_board::; 12 start the built binary; the in-process helper
git ls-files 'crates/tasks/tests/cli/*.rs' | wc -l
git ls-files 'crates/tasks/tests/cli/*.rs' | xargs rg -l 'symphony_board::' | wc -l
git ls-files 'crates/tasks/tests/cli/*.rs' | xargs rg -l 'CARGO_BIN_EXE' | wc -l
sed -n 117,127p crates/tasks/tests/cli/main.rs
# Health: LIVE_SECONDS 90.0, STALE_SECONDS 510.0 (600 s in all); lost only holding claimable work, else left
sed -n 7,10p crates/tasks/src/health.rs; sed -n 55,79p crates/tasks/src/health.rs
# Launch, restore, reap and the pane watch
sed -n 18,24p crates/tasks/src/launch/mod.rs; sed -n 1,3p crates/tasks/src/cli/attach/panes.rs
# Asks: 3 + 1 = 4 tables; the outbox drained each board tick
rg -n 'CREATE TABLE' crates/symphony/src/asks.rs crates/symphony/src/callbacks.rs
sed -n 327,330p apps/symphony-server/src/live/machine_work.rs
# Reports day files: their folder and the lock the roll-up and a re-read share
sed -n 37p crates/tasks/src/reports.rs; sed -n 567,571p crates/tasks/src/reports.rs; sed -n 15p crates/tasks/src/reports/reread.rs
# Under C: the project list's path; an id on a reserved route refused
sed -n 15p crates/symphony-api/src/listing.rs; sed -n 229,236p crates/symphony/src/machine/registry.rs
# Cards, at b28ecf796: 151 card lines in 59 tracked files; 5 worked examples (2 in GETTING_STARTED.md, its only
# card lines, and 3 in code blocks of REVIEW.md) leave 146 cards in 58 files; 173 tracked .md files
git grep -n -E '^- \[[ xr?a~-]\] \*\*' -- docs/ | wc -l; git grep -l -E '^- \[[ xr?a~-]\] \*\*' -- docs/ | wc -l
git grep -n -E '^- \[[ xr?a~-]\] \*\*' -- docs/operations/GETTING_STARTED.md docs/workflow/REVIEW.md
git ls-files '*.md' | wc -l
# Links and routes: 19 files, 38 lines at b28ecf796; 19 reserved routes
git grep -c '127.0.0.1:8765/' -- '*.md' '*.rs' '*.ts' | awk -F: '{s+=$2; n++} END {print n, s}'
sed -n 238,258p crates/symphony-api/src/project.rs
# Mac app: 25 files, 3,622 lines, 3,408 of them in .rs files; Lost and Older in read.rs
git ls-files apps/symphony-desktop | wc -l; git ls-files apps/symphony-desktop | xargs cat | wc -l
git ls-files 'apps/symphony-desktop/*.rs' | xargs cat | wc -l
sed -n 69,88p apps/symphony-desktop/src/read.rs
# Packages made to be published: 13
rg -l '^publish = true' crates/*/Cargo.toml apps/*/Cargo.toml | wc -l
```

Counting commands (reads) over the T3 Code checkout:

```sh
sed -n 9p README.md                                          # "The open-source control plane for coding agents."
/bin/ls apps/server/src/persistence/Migrations | grep -E '^[0-9]{3}_' | grep -v test | wc -l   # 122 migrations
sed -n 25,32p packages/contracts/src/providerPolicy.ts       # DEFAULT_RUNTIME_MODE = "full-access"
sed -n 1506,1507p packages/contracts/src/settings.ts         # the default the settings decode to
sed -n 550,567p apps/server/src/serverSettings.ts            # approval-required only when the file cannot be decoded
sed -n 3925,3936p apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts   # mode to permission mode
sed -n 28,31p apps/server/src/config.ts; sed -n 152,166p apps/server/src/config.ts   # port, database, worktrees
sed -n 50,73p apps/server/src/persistence/Sqlite.ts          # separate processes, busy_timeout 5000
sed -n 154,158p apps/server/src/persistence/Sqlite.ts        # layerCliConfig: the CLI opens the file itself
sed -n 43,51p apps/server/src/serverOwnership.ts             # a second server on one T3 home refuses to start
sed -n 188,194p apps/server/src/serverOwnership.ts           # BEGIN EXCLUSIVE
sed -n 111,119p packages/shared/src/git.ts                   # t3/ and 8 hex digits
sed -n 305,315p apps/server/src/cli/config.ts                # the desktop bootstrap is optional
grep -n DEFAULT_IDLE_TIMEOUT_MS apps/server/src/orchestration-v2/ProviderSessionManager.ts   # 2 minutes
```

The line on allow rules in Claude's `default` mode, that rules the session loaded pass before T3
Code is asked, is read from the Agent SDK 0.3.321 types that T3 Code's server depends on: allow
rules and the permission mode decide before a prompt (`sdk.d.ts:7336`); the always-ask policy of
`sdk.d.ts:1266`, which asks "even where an allow rule or allowedTools covers the tool", is a policy a
host declares for the tools of its own MCP server, which T3 Code's Claude adapter does not set, and
not Claude's `default` mode. The session counts are the sessions trial's reading of the
Symphony's agent-activity day files for 2026-11-13 to 2026-12-01: 433 hourly records, 364.1 hours
in all. The store trial's row counts of the 14 tables carried at `b28ecf796`
were read from its raw row-count files of the two source boards and from its two SQLite copies,
which its account and its check do not cover; this page gives no other figure of that trial. The
live board's untouched state is the scratch Symphony's narrow reading, never a check of the
board's contents.

| Figure | Trial | Owner of its method | n |
|---|---|---|---|
| Hooks on 32 of 32 tool calls | complement-trial | [Agent sessions](../../product/analysis/merge-agent-sessions.md#how-it-was-measured) | 32 tool calls |
| 20 of 20 board calls asked; 11 single, 9 compound | complement-trial | Agent sessions | 20 calls |
| Beat hook past its timeout | complement-trial | Agent sessions | 3 of 5 turns |
| Callback retired after the idle close; `t3 thread send` resumed | complement-trial | Agent sessions | 1 run each |
| Land refused, then landed | complement-trial | Agent sessions | 1 |
| 9 checkpoint refs | complement-trial | Agent sessions | 1 |
| Idle close about 120 s | sessions-trial | Agent sessions | 4 |
| Resume after an idle server restart | sessions-trial | Agent sessions | 1 |
| 3,001 sessions over 364.1 recorded hours | sessions-trial | Agent sessions | 433 hourly records |
| Footprint after 300 s idle, no page and one page | server-cost | [One backend](../../engineering/analysis/merge-one-backend.md#how-it-was-measured) | 3 (T3 Code), 4 (the Symphony) |
| `/assets` collision, routing, cookie and shared reads | one-roof-trial | One backend | 12 loads, 3 addresses, 10 requests, 3 reads |
| 11 of 14 carried tables empty, at `b28ecf796` | store-trial (raw files only) | [The store](merge-store.md#how-it-was-measured) | 2 boards |
| Live registry files unchanged beside the scratch Symphony | sym-scratch | The store | 3 checks |
| A tick writes `- [x]` to disk | t3-workspace | [Threads and chat](../../product/analysis/merge-threads-and-chat.md#the-workspace-trial) | 1 |

## Not established

- Which public items the consuming project calls today (the guards hold the names read from its
  code on three days, which their module docs give), and whether it uses a linked plugin or
  installs execution providers. Together they decide whether A, and A's first stage on release
  programs, can serve it.
- Whether C, by moving the project list off `/` and `/api/projects` and reserving T3 Code's
  top-level names, owes the consuming project a `Consumer-Note`.
- Which names A, or its first stage, reserves for project ids and document routes.
- Moving the 15 carried tables with rows in them (11 of the 14 then carried were empty in the only
  trial that copied a board, at `b28ecf796`), and the way back after a board changes engine.
- The cost of a command line that opens T3 Code's file directly under A.
- The live board's size in rows: only an export in an older document is on record.
- Whether trusting the folder removes the board-command prompts under T3 Code's Supervised mode,
  and whether its `auto` mode keeps the allow rules' effect.
- Codex under T3 Code with the board's `codex queue` callback; Full access for board work; a
  board-launched session imported into T3 Code; messages sent while a T3 Code turn or approval is
  pending; a T3 Code thread started in a task worktree.
- Whether the sweep removes a T3 Code worktree in practice, and how T3 Code treats a thread whose
  worktree the sweep removed.
- Whether a tick on a card line itself behaves as on a plain task box, and whether a ticked card
  mark with no owner line is acted on by the owner's queue of cards. `decided.rs` ends a block only
  on a dated verdict line of a person under the card, so a mark alone ends none there (read, not
  run: `crates/symphony/src/decided.rs:3-8`, `:65-148`).
- How many links to `127.0.0.1:8765/` board messages and the consuming project's documents hold.
- What T3 Code's desktop bootstrap adds over a plain `serve` for C, and what T3 Code answers an
  older Mac app at `/api/projects`.
- Whether the Mac app can show T3 Code's interface under B or C.
- The cost of the beat hook for a bound session inside a T3 Code turn: the trial's 0.08 CPU s was a
  synthetic replay for an unbound session and is not that cost.
- The cost of the two side by side with agents at work, or at real scale (one machine server,
  several projects): the server-cost trial ran no agent, on tiny fixtures.
- The machine folder's contents and sizes: not read, by rule.
