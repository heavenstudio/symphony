# The two architectures

The Symphony is several Rust programs on one machine: no single process owns its state, and its
agents run in outside terminals that outlive the server. T3 Code is one TypeScript server per user
that keeps its state in one SQLite file and runs each coding agent as a child that ends when the
server stops.

In the Symphony the server and every board command open the board, a PostgreSQL store of 37
tables, each over its own connection (read). T3 Code's SQLite file of 64 tables belongs to its
server, which holds a lock for its life, though a few `t3` commands also write it (read). A T3 Code
server stopped mid-turn ended its Claude agent and that agent's shell (run, n=1,
[the trial](../../product/analysis/merge-agent-sessions.md#the-sessions-trial)).

These differences leave [eight places](#where-the-two-structures-cannot-both-stand) where one
structure must give way if the two are to share one backend. They are who owns the state, the
store, how long an agent lives, how it is heard, where its prompts go, the wire, how each is
extended and what a unit of work is. The Symphony was read at commit `b28ecf796` and checked again
at `b67d872b2`, and T3 Code at `ec128fa4f9`. This rests on that reading and on one trial of T3
Code's agents on a loaded machine; the Symphony's agents were read, not run. It decides nothing
itself: its facts bear on
[whether and how the two would share one backend](merge-one-backend.md#the-choice), which the
one-backend document puts to the owner.

## The Symphony

Paths without a prefix belong to the Symphony. The other paths name their repository. The
[Orkas](#orkas) and [Paperclip](#paperclip) sections link to their process and agent diagrams.

### As it runs

![The Symphony's processes on one machine: people's clients reach the one server over HTTP and a WebSocket feed, and the Mac app reads the project list every 2 s; the server and the tasks commands each reach the PostgreSQL board over their own socket; agent sessions run in Herdr terminals; the delivery program, the board commands, the agents and the board keep running when the server stops](merge-architectures/symphony-topology.svg)

One server, `symphony-server`, runs per machine and serves every registered project under `/<id>/`
(port 8765 by default, `apps/symphony-server/src/home.rs:34`); the Mac app reads its project list
every 2 s (`apps/symphony-desktop/src/follow.rs:24`). The server shows each project's documents,
decision cards (decisions put to the owner, written inside the documents) and task board. The board
is the PostgreSQL store of tasks, the units of work agents claim and report on, with agent sessions
and their messages; the server and every `tasks` command open it themselves, with no daemon between
them. Every other box is a separate process. Agents run in terminals of Herdr, a terminal program
made outside this repository, driven through its tool `hc` (`crates/tasks/src/launch/hc.rs:1`). An
orchestrator is an agent session that staffs tasks with other agents and follows them; a land
merges a task's branch into the default branch.

| Process | What it is | Started by | Lifetime |
|---|---|---|---|
| Shared server | `symphony-server` (`apps/symphony-server/src/bin/symphony-server.rs`) | `just symphony`, which starts it detached (`apps/symphony-server/src/home.rs:209`) | long-lived; on a new build it replaces itself by `exec` and hands its socket over: the old one serves until the new one says it is ready, and gives up on it after 120 s (`apps/symphony-server/src/reload.rs:32`) |
| Private server | the same program with `--port 0` | `just symphony --port 0` in a linked worktree (a second checkout of the repository on its own branch) or a test | ends with its starter; never registers with or replaces the shared one |
| Board PostgreSQL | the machine's own PostgreSQL 18 or later, one cluster for each repository that uses the board, this one and each consuming project's (a project that builds on the Symphony's libraries) | the first program that needs the board (`crates/tasks/src/server/postgres.rs`) | stays up once started |
| Board commands | `tasks` (`crates/tasks/src/bin/tasks.rs`), one process and one connection per command (`crates/tasks/src/pg.rs`) | an agent or a person, as `just tasks … --as HANDLE` | one command |
| Callback dispatcher | a detached `tasks` process that delivers board events to agent sessions (a callback is one such delivery, `crates/tasks/src/store/dispatcher.rs`) | any board write that queued an event, and the server's 1 s tick | one per machine at a time, held by a lease row of 60 s; another takes over when that lease lapses (`crates/tasks/src/store/dispatcher.rs:24`) |
| Heartbeat hooks | `symphony hook tasks-beat` and `memory-guard`, programs Claude Code runs at each tool call (`crates/symphony/src/hook/`); Pi's extension runs `tasks-beat` the same way (`crates/symphony/shipped/pi/symphony.ts:10`) | Claude Code's PreToolUse and PostToolUse hooks that `symphony init` installs, and the Pi extension it installs where a project turns Pi on | one per tool call |
| Agent sessions | a `claude`, `codex` or `pi` interactive terminal program, Pi only where a project turns it on (`crates/tasks/src/launch/defaults.rs:47`) | `tasks launch` in an `hc` terminal (`crates/tasks/src/launch/mod.rs`), or a person who registers a session | until closed, closed by the idle sweep, or the task ends |
| Terminal host | Herdr and its CLI `hc`, behind the trait `Hc` (`crates/tasks/src/launch/hc.rs:50`) | the owner | outside the Symphony |
| Land dispatch and watcher | `tasks land --dispatch` and `--watch` (`crates/tasks/src/land/dispatch.rs`); the land that closes a task also files, under its lock, a dream (a task that reads the tasks closed since the last one) or a refactor review (a task that reads the code they landed and refactors it) once as many tasks have closed as `[dreams]` in `symphony.toml` sets, 50 and 25 in this repository (`crates/tasks/src/land.rs:2567`, `crates/tasks/src/dreams.rs:1`, `symphony.toml:82`) | a move to review, and each later write that can change a task's evidence (an assessment, a verdict, a gate decision) | one-shot; the watcher runs while any task has a merge set to happen at the host |
| Delivery program | `symphony-github` (`crates/symphony-github/src/main.rs`) | the land, as `[land] delivery` in `symphony.toml` names it | one-shot per verb |
| Release run | `symphony-build release` (`crates/symphony-build/src/release.rs`) | `[board] on_land`, once every 20 lands of tasks agents worked (`symphony.toml:71`, `crates/symphony-build/src/release.rs:148`) | long; installs the release into the machine folder |
| Plugin processes | a project's program answering the plugin protocol (`crates/symphony/src/plugins/process.rs`) | the server | restarted at most 5 times in 180 s |
| Notice programs | `symphony-notice-slack`, `-email`, `-whatsapp` | the server's notice runner (`apps/symphony-server/src/notices/runner.rs`) | one-shot per notice, 60 s bound |
| Sign-in service | `symphony-sign-in`, an optional reverse proxy (`crates/symphony-sign-in/src/main.rs`) | the operator | long-lived |
| Mac app | `symphony-desktop`, one web view per server (`apps/symphony-desktop/src/bin/symphony-desktop/app.rs`) | the owner | long-lived |
| Outside programs | `sqlite3`, `git`, `tailscale`, `gh`, `curl`, `openssl` and others | the board, the server and the programs, every child through one factory (`crates/tasks/src/sys.rs`) | per call |

**What keeps running when the server stops** (read, not run). The board, its commands, the
dispatcher (any board write starts it), the land dispatch and watcher, the delivery program and the
agent sessions do not run under the server, so an agent can claim, post, record a test and move its
task to review with no server up. What stops is what the server's clock and pages do:

- the live feed, the owner's saves, and the passing of the owner's chat into the board;
- the clock's board events (`apps/symphony-server/src/live/machine_work.rs:475`): an orchestrator
  given to a task that has none, the `PULL` digest that tells a session what waits for it, and the
  `STALE` and `LOST` notices that a session has gone quiet (`docs/workflow/TASKS.md`);
- the pane watch that posts `BLOCKED` when an agent's terminal waits on a prompt
  (`crates/tasks/src/store/callbacks.rs:972`), and retries of failed deliveries
  (`crates/tasks/src/store/callbacks.rs:6`);
- the idle sweep, every 300 s (`apps/symphony-server/src/front.rs:1511`), which closes idle
  terminals and resumes an agent whose terminal is gone while a message to it has waited 30
  minutes unanswered, unless someone runs `just tasks reap`;
- the ending of tasks blocked on a decided card (`crates/symphony/src/decided.rs`), notices and
  plugin processes.

### Its stores

| Store | Engine and shape | Where it lives | Who writes it |
|---|---|---|---|
| The board | PostgreSQL 18 or later; 37 tables (30 base, `crates/tasks/src/store/postgres/schema.rs:125`, and 7 from additive steps, later steps that only add, described under the table), 14 SQL functions; schema version 28 (`crates/tasks/src/schema.rs:95`) | `<git common dir>/symphony/tasks/postgresql/`, reached over a Unix socket only (`crates/tasks/src/server/postgres.rs:900`) | every `tasks` and `agent-send` process, the server in-process, the dispatcher, the land; `symphony-github` only through `tasks api` |
| Documents and cards | Markdown committed to git; a card is a column-0 checklist line with dated lines under it (`crates/symphony-docs/src/syntax/card.rs`) | the project's own files under its `[[entrypoints]]` | the server's owner saves (`crates/symphony/src/save.rs`), agents by `symphony reply` and by editing files on their branches |
| Asks and chat outbox | SQLite, driven by spawning the `sqlite3` program (`crates/symphony/src/asks.rs:353`); an ask is a question the owner puts about a place in a document, answered by the agent registered for chat and deleted after a day without activity (`crates/symphony/src/asks.rs:1`); the outbox holds the owner's chat, card notes and comments until the server passes them to the board | `artifacts/asks/asks.db` in the main checkout, shared by every worktree (`crates/symphony/src/asks.rs:660`) | the server's saves; the server drains the outbox into the board (`crates/symphony/src/callbacks.rs`) |
| Machine folder | JSON and TOML files and folders: `projects.json` (`crates/symphony/src/machine.rs:36`), `people.json`, `sign-in.toml`, `notices/programs.toml`, `updates.json`, installed releases and the `current` link to one | one folder per machine (`crates/tasks/src/project.rs:501`) | the server, `symphony project`, the release run |
| Run and day files | JSONL: recorded builds and tests, and one file per day of agent activity, board health and reports | `<git common dir>/symphony/runs/`, `agents/`, `health/`, `reports/` | the `tasks run` recorder; the server; `tasks reread`, which shares the lock of the reports' day files with the server's hourly roll-up (`crates/tasks/src/reports.rs:571`) |
| Project settings | TOML: `symphony.toml` (committed), `symphony.local.toml` (one machine's preferences), and the board's own settings store | the checkout, and the board | the project by review; the person; the Settings page |
| Device cache | IndexedDB in the browser | each browser | the client |

A board write is one REPEATABLE READ transaction (an isolation level in which a write that races
another fails rather than overwrites it) that checks the task's version, or a counter row, is the
one it read; a write that lost such a race is run again from the start for up to 30 s, then fails
(`crates/tasks/src/store/mod.rs:123`). SQL lives only under `crates/tasks/src/store/postgres/`,
held there by a test (`crates/tasks/tests/raw_fence.rs`). The
PostgreSQL client is hand-written, with no TLS, password or async runtime (`crates/tasks/src/pg.rs`).
There is no LISTEN/NOTIFY (PostgreSQL's push of a change to listening clients): the server reads a
change counter each second (`apps/symphony-server/src/live.rs:21`).

The schema is a contract at version 28 plus seven additive steps, steps that only add a table, a
column or an index and that a build without them reads and writes around
(`crates/tasks/src/schema.rs:113`).
A step runs under an advisory lock (`crates/tasks/src/store/postgres/opening.rs`); only a build
whose schema matches the default branch may migrate a board in use (`crates/tasks/src/live.rs`);
the highest schema seen is kept outside the database, so a board moved back is refused
(`crates/tasks/src/live/seen.rs`). Whether SQLite could carry the board is
[the store](../../operations/analysis/merge-store.md).

### Its wire

| Protocol | Between | Size | Contract |
|---|---|---|---|
| App HTTP API | browser, Mac app → server | 49 GET reads in `READS` (`apps/symphony-server/src/api.rs:37`), plus `/api/front` and `/api/projects`; 26 POST writes (20 in `crates/symphony/src/save.rs:44`, 6 in `apps/symphony-server/src/write.rs:54`); plugin routes under `/x/<route>/` | `crates/symphony-api` 0.2.0, types generated by ts-rs into `apps/symphony-web/src/wire.ts` (303 exports) |
| Live feed | server → page | `/api/feed` as Server-Sent Events or WebSocket (`apps/symphony-server/src/api/feed_socket.rs`); each change is a delta naming the regions (named parts of the page's data) that moved, with their new data; 27 region names emitted by the server's non-test code at `b28ecf796` (`apps/symphony-server/src/live.rs` and `live/`), 6 of them typed in `Change` (`crates/symphony-api/src/lib.rs:358-370`) and 21 untyped, and at `b67d872b2` a further untyped one, `held-tasks` (`apps/symphony-server/src/live/held.rs:168`); 8 of the 27 are lists of keyed items, which also send a `NAME-order` region when an item joins, leaves or moves (`apps/symphony-server/src/live.rs:2454`); the server keeps the last 128 deltas (`apps/symphony-server/src/live.rs:20`) | unknown regions are ignored on both sides; a page whose last version seen is older than those kept gets 409 and reads afresh |
| Board SQL | server, commands → PostgreSQL | protocol 3.0 over a Unix socket | schema 28 and its additive steps |
| Board CLI | agents, people → board | 63 commands in 6 groups (`crates/tasks/src/cli/usage.rs:63`); `tasks field` alone posts to the server, to `/api/task-field` (`crates/tasks/src/cli/field.rs`) | help text; `--as HANDLE` names the actor |
| `tasks api` | programs → board | 72 methods, JSON on stdin (`crates/tasks/src/cli/api.rs`) | version 2.8 (`crates/tasks/src/cli/api.rs:29`) |
| Board events to agents | dispatcher → agent | text lines (`MSG`, `MOVE`, `VERDICT`, `BLOCKED` and others) in Claude Code's inbox envelope (`crates/tasks/src/store/callbacks.rs:2111`), which Pi's extension also takes on a socket of its own (`crates/symphony/shipped/pi/symphony.ts:18`), or `codex queue` (`crates/tasks/src/codex_queue.rs:38`) | the Claude envelope is the one Claude Code 2.1.308's socket accepts, per the code's comment |
| Plugin protocol | server ↔ plugin process | JSON lines on stdin and stdout; 32 calls, counting the opening `declare` in which a plugin says what it provides, one of them (`commands.run`) in-process only (`crates/symphony-plugin/src/protocol.rs:637`) | version 0.6 (`crates/symphony-plugin/src/protocol.rs:128`) |
| `symphony serve` | programs → the app library's register and asks | one JSON request per line on stdin, one answer per line out (`crates/symphony/src/cli.rs:480`) | a request names `fn`; an answer is `ok` or `error` with a kind |
| Notice program | server → program | one JSON line on stdin; the exit code says sent, retry or never | `notice: 1` |
| Delivery transport | land → delivery program | 7 verbs, a JSON request file in, a JSON answer out (`crates/tasks/src/land/delivery.rs`) | the request's fields |
| `hc` | board, server → Herdr | arguments to `hc` (`run`, `send`, `read`, `get`) | Herdr's |
| Claude Code hooks | Claude Code → `symphony hook` | hook JSON on stdin | Claude Code's |

The server has no tokens or cookies of its own. Its gate (`apps/symphony-server/src/gate.rs`)
admits loopback and tailnet peers (machines on the owner's private Tailscale network), refuses a
foreign Host, and refuses a write or a WebSocket upgrade whose Origin names another site; one that
sends no Origin passes (`apps/symphony-server/src/write.rs:335-369`,
`apps/symphony-server/src/api/feed_socket.rs:85-103`). A sign-in service in front can add a signed
header naming who signed the person in, which the server verifies and matches to the machine's
profiles (`crates/symphony/src/signed_in.rs:1`). Who can reach each system is
[remote access and identity](../../product/analysis/merge-access-and-identity.md).

### How an agent is started, heard, messaged and restored

![The Symphony's agent path for Claude Code, Codex or, where a project turns it on, Pi: the orchestrator runs tasks launch; the board starts the agent in an hc terminal with its work-skill prompt; the agent claims, posts and moves through the board CLI and, for Claude Code and Pi, beats on every tool call; the dispatcher reaches it by an inbox socket (Claude Code's, or the one Pi's extension opens) or the codex queue; a permission prompt of Claude Code or Codex is answered only in the terminal; a move to review starts a land by pull request](merge-architectures/symphony-agent-path.svg)

This is the agent path: how the system starts an agent, hears it, messages it and brings it back.
Every step is read from the code and the board's documents, not run. The numbers are the diagram's.

1. **Launch.** `just tasks launch SLUG` registers a session under a handle (its board name, such as
   `quiet-wren`) as a worker, or as a reviewer for a reviewer's launch
   (`crates/tasks/src/launch/mod.rs:422-433`), two of the six kinds a session may have:
   orchestrator, worker, reviewer, chat, app, filer (`crates/tasks/src/store/sessions.rs:24`). It
   makes a worktree under `<repo>-wt/` (the task's branch for an executor, detached main for a
   reviewer) and picks the harness (the agent program: Claude Code, Codex, or Pi where a project
   turns it on) and model from `symphony.toml`, the board's settings store over it and
   `symphony.local.toml` over both (`crates/tasks/src/launch/defaults.rs:47`, `:414-430`).
2. **A terminal of its own.** The launcher runs `hc run` with flags that keep the terminal after the
   launcher ends (`crates/tasks/src/launch/mod.rs:779`), with `claude --session-id UUID -n HANDLE
   --permission-mode auto` (`crates/tasks/src/launch/mod.rs:96`), `codex --no-daemon -s
   workspace-write` (`crates/tasks/src/launch/mod.rs:852`) or `pi --approve --session-id UUID`
   (`crates/tasks/src/launch/mod.rs:881`). Once `hc` reports Claude Code or Codex ready it types the
   first prompt, `/work SLUG HANDLE` for Claude Code and `$work SLUG HANDLE` for Codex (a
   reviewer's `/review-task` or `$review-task`; `crates/tasks/src/launch/mod.rs:584-601`); Pi is
   given `/skill:work SLUG HANDLE` (a reviewer's `/skill:review-task`) on its command line. The
   launch counts only on `hc`'s receipt (`crates/tasks/src/launch/startup.rs:23`); a failure closes
   the terminal and removes the worktree (`crates/tasks/src/launch/rollback.rs`).
3. **The agent works the board, and beats.** The agent claims, posts and moves its task with
   `just tasks … --as HANDLE`; each tool call runs the `tasks-beat` hook (a hook is a program
   Claude Code runs at each tool call), which records when the session was last seen and its new
   tokens (`crates/tasks/src/cli/beat.rs`). Health, on read, is live within 90 s, stale for 510 s
   more, then lost if it holds work another session could take, or left if it holds none; unknown
   while the presence sweep is overdue (`crates/tasks/src/health.rs:8-77`). A workflow's agents,
   which bind no handle of their own, beat and count their tokens for the session that started
   them (`crates/tasks/src/store/sessions.rs:376`), and `tasks reread` counts by hand what no beat
   counted (`crates/tasks/src/cli/commands/reread.rs:1`). Pi's extension runs the same hook
   (`crates/symphony/shipped/pi/symphony.ts:10`); Codex runs no hooks: it is seen only through its
   commands.
4. **Messages reach it.** A board write (a post, a move, a verdict) queues one event per recipient
   in the same transaction and starts the dispatcher, which delivers it as one JSON line on Claude
   Code's inbox socket, which starts a turn (Pi's extension listens on such a socket too,
   `crates/symphony/shipped/pi/symphony.ts:18`), or by `codex queue`, with up to three attempts,
   then the board inbox as fallback (`crates/tasks/src/store/callbacks.rs:1877`). The owner's
   words take the same queue, through the server or the chat outbox
   (`crates/symphony/src/callbacks.rs`).
5. **Prompts are not routed.** Claude runs in Claude Code's automatic permission mode and Codex in
   its workspace-write sandbox; Pi asks for no approval before a tool call
   (`docs/operations/PI.md:94`). How often a prompt still comes was not counted. One that comes is
   answered only in its terminal; the pane watch on the server's clock posts `BLOCKED` once to the
   overseeing orchestrator (`crates/tasks/src/store/pane_watch.rs`). The task page can show a
   pane's screen or raise it in Herdr, but types into none
   (`apps/symphony-server/src/session_go.rs`).
6. **Work lands by pull request.** The agent commits on its branch with git. A move to review
   starts the land dispatch, whose delivery program pushes the branch, opens the pull request,
   writes the board's evidence as checks and turns on squash auto-merge; the watcher confirms at
   the host that the merge happened and closes the task (`crates/tasks/src/land/dispatch.rs`).
   More is in [diffs, git and pull requests](../../product/analysis/merge-code-changes.md).

**How it is heard.** An agent's words reach people only as posts on its task's thread (the task's
running conversation on the board, `just tasks say`) and card replies (`just symphony-reply`).
The server's 1 s tick reads new message rows and publishes them on the feed, and the task page
draws them. The agent's own transcript does not cross the wire.

**How it is restored.** `tasks restore SLUG` resumes the recorded conversation (`claude --resume`,
`codex … resume`, `pi --session`) in a new terminal in the same worktree
(`crates/tasks/src/launch/restore.rs:303`); the idle sweep (`crates/tasks/src/launch/reap.rs`)
does so once for an agent whose message has waited 30 minutes. A server restart leaves the
sessions running under Herdr, unswept meanwhile.

### Its crates in layers

![The Symphony's crates in layers: the apps (desktop, web, build, server) over the app library crates/symphony, the board crates/tasks and the Chrome driver, over the kit a plugin builds on and the wire types, over leaf utilities; the delivery program, the notice programs and the sign-in service link no server crate and speak across a process boundary](merge-architectures/symphony-layers.svg)

The workspace has 23 members (`Cargo.toml`). In the dependencies their `Cargo.toml` files declare,
each layer depends only on layers below it; the rules checks hold are those after the table. The
code lines are of `b28ecf796`.

| Layer | Crates | Code lines (tests included) |
|---|---|---:|
| Apps | `symphony-server` (`apps/symphony-server`), `symphony-build`, `symphony-desktop`, the web client `apps/symphony-web` (TypeScript) | server 83,451; build 48,252; desktop 2,929; web 89,679 |
| App library | `symphony-app` (`crates/symphony`): documents, registers, saves, commits, the plugin host, `symphony init`, the hooks | 117,569 |
| Board | `symphony-board` (`crates/tasks`): store, CLI, launcher, land, recorder, sweeps; and `symphony-chrome` (`crates/chrome-devtools`) | 277,556; 7,210 |
| Kit and wire | `symphony-plugin`, `symphony-docs`, `symphony-blocks` (the kit a plugin builds on); `symphony-api` (the wire types, which re-exports `symphony-blocks`) | 7,453; 3,682; 1,182; 11,689 |
| Leaves | `process-cwd`, `symphony-env`, `symphony-args`, `symphony-schema`, `test-time`, `repository-read` | under 4,000 each |
| Separate programs | `symphony-github` (no workspace dependency; it reads the board through `tasks api`), `symphony-sign-in` (whose only workspace dependency is `symphony-notice`, to find the machine folder), the three notice programs over `symphony-notice` | 20,550; 5,158; 6,284 |

Checks hold these rules: the kit crates link nothing else of the workspace; process spawning is
refused outside `crates/tasks/src/sys.rs` (`crates/tasks/clippy.toml`); a file lock is taken
through one guard, each exception saying why (`crates/tasks/src/sys/file_lock.rs:1`,
`clippy.toml:59`); SQL stays under `crates/tasks/src/store/postgres/`; and a public item a
consumer calls is replaced across at least two releases, the old kept beside the new (the
two-release rule, `docs/workflow/CHECKS.md`). On macOS the lint also runs clippy for Linux
(`tools/clippy-linux.sh:25`). A consumer builds on these libraries through a pinned Git
dependency (13 crates are also on crates.io) and, to link its own plugin, builds its own server
from `apps/symphony-server/src/binary.rs`. The board crate sits below the app library, yet its `tasks`
program holds the launcher, the land and the recorder, which makes it the largest crate.

### Where it can be extended

The Symphony is made for a consuming project (one that builds on its libraries) to extend with
plugins and with programs it names in its settings. A seam here is a place where a project's own
code or program is called.

| Seam | What a project can do through it | Where it is said |
|---|---|---|
| Linked plugin | implement the `Plugin` trait's 18 seams (components, card kinds, renderers, routes, navigation, board actions and fields, gates, document checks, generators, commands, transports, a theme and more) and link it into a server it builds | `crates/symphony-plugin/src/lib.rs`, `docs/engineering/PLUGIN_WRITING.md` |
| Plugin process | answer the plugin protocol from any program; four seams (board fields, prose rules, generators, transports) are not offered to a process, only to a linked plugin | `docs/engineering/PLUGIN_PROTOCOL.md` |
| Documents served | declare `[[entrypoints]]` with renderer types | `docs/operations/PROJECT_FILE.md` |
| Notices | name a program that takes the notice line | `docs/engineering/NOTICES.md` |
| Identity | put a signing proxy in front | `docs/operations/SIGN_IN_SERVICE.md` |
| Landing host | name a delivery program that answers the 7 verbs | `docs/operations/GITHUB.md`, `crates/tasks/src/land/delivery.rs` |
| Board events | run commands on review and on land | `docs/workflow/TASKS.md` |
| Programs on the board | call `tasks api`, or `symphony serve` for the register and asks | `docs/engineering/BOARD_API.md` |
| Execution provider | implement the execution adapter (only the local `hc` provider exists) | `docs/engineering/EXECUTION_ADAPTER.md` |
| Skills and recipes | replace an installed skill or recipe with the project's own | `crates/symphony/src/init.rs` |
| Theme and viewers | set a `[theme]`; name a custom element as a media viewer | `crates/symphony/src/theme.rs`, `crates/symphony-blocks/src/media.rs` |

Other changes edit the Symphony's own files. A new harness touches the launcher's defaults,
start-up, restore and reap, and needs a delivery channel in `crates/tasks/src/store/callbacks.rs`
or, as Pi has, an extension inside the agent that takes Claude Code's envelope on a socket
(`crates/symphony/shipped/pi/symphony.ts:18`). A new terminal host is a new `Hc`, but the
launcher's argument shapes are `hc`'s. A new page kind touches the client's build entries,
`apps/symphony-web/shell/shell.ts` and the server's routes; a new database engine, the engine enum
(`crates/tasks/src/store/database.rs`) and every statement module under
`crates/tasks/src/store/postgres/`.

## T3 Code

### As it runs

![T3 Code's processes: clients (mobile, web, desktop, outside MCP agents, the t3 CLI) reach the one t3 server over WebSocket RPC, MCP or HTTP; the server keeps its state under its data folder, the T3 home, and spawns the agent processes (among them the ACP agents Kiro, fx and Antigravity), terminals, helpers and the cloudflared tunnel client, all of which stop when it stops; a t3 command on the same machine may open the state file directly; an optional relay on Cloudflare finds servers and pushes to phones](merge-architectures/t3code-topology.svg)

An *environment* is one running `t3` server, under one operating-system user, on the machine that
holds the code and the agent programs. The server is one Node process built on Effect, a TypeScript
library in which each feature is a typed service (`t3code/docs/internals/02_effect-services.md`).
It listens on port 3773 by default (`t3code/apps/server/src/config.ts:30`) for the WebSocket RPC
(remote procedure call) at `/ws` (`t3code/apps/server/src/ws.ts:3991`), the HTTP API, MCP (the
Model Context Protocol, by which an agent calls tools) at `/mcp` and the web client. One client can
drive several environments (`t3code/packages/client-runtime/src/connection/registry.ts`).

| Process | What it is | Started by | Lifetime |
|---|---|---|---|
| `t3` server | the npm package `t3` (`t3code/apps/server/src/bin.ts`); the program is the server and the CLI | `t3 serve` by hand, the desktop app, or the service launcher | long-lived; holds `BEGIN EXCLUSIVE` on a lock file, `server-owner.sqlite`, for its life, so a second server on the same data folder exits (`t3code/apps/server/src/serverOwnership.ts:192`); that folder is T3 Code's base directory (`--base-dir`, which T3 Code calls its home, written `<T3 home>` below), not the account's home folder |
| SQLite worker threads | reader, writer and checkpoint threads over Node's built-in SQLite (`t3code/packages/shared/src/nodeSqliteClient.ts`) | the server | inside it |
| Spawn workers | up to 4 worker threads that own child processes (`t3code/apps/server/src/process/SpawnWorker.ts`) | the server | inside it |
| Service launcher | `t3 __service-launcher` under launchd, systemd or Task Scheduler (`t3code/apps/server/src/serviceLauncher.ts`) | `t3 up`, `t3 service install` | long-lived; starts the server as a child with an IPC channel and runs updates |
| Electron main | the desktop app (`t3code/apps/desktop/src/main.ts`) | the user | starts the server as a child with `ELECTRON_RUN_AS_NODE=1` and a bootstrap on file descriptor 3 (`t3code/apps/desktop/src/backend/DesktopBackendConfiguration.ts:573-587`) |
| Agent processes | `claude` through the Claude Agent SDK, `codex app-server`, agents speaking ACP (the Agent Client Protocol, JSON-RPC between an editor and a coding agent: Antigravity, Kiro, fx and agents from the ACP registry), `opencode serve`, `pi --mode rpc` | the server (`t3code/apps/server/src/orchestration-v2/ProviderSessionManager.ts`) | a session closed 2 minutes after the last turn when the agent can resume its own (Claude, Codex), 30 minutes otherwise, as for pi and ACP agents (`t3code/apps/server/src/orchestration-v2/ProviderSessionManager.ts:94-96`, read; seen for Claude, n=4; Codex app-servers, one per instance, ended 113 / 116 / 184 s after the last turn of their thread (a T3 Code conversation with one agent), n=3, cause not established); end with the server |
| Terminals | pseudo-terminals over node-pty (`t3code/apps/server/src/terminal/Manager.ts`) | the server | end with the server |
| Helpers | a Rust resource monitor, a speech worker, headless Chrome for previews, git and forge CLIs | the server | end with the server |
| `cloudflared` | the tunnel client for T3 Connect (`t3code/apps/server/src/cloud/ManagedEndpointRuntime.ts`) | the server, when linked | ends with the server |
| Other `t3` commands | 22 listed commands (`t3code/apps/server/src/binCli.ts` registers 30 besides help, 8 of them unlisted internals or aliases); some open the state file `statev2.sqlite` and write it from their own process even while a server holds the lock file; a write that finds the file busy waits up to 5 s for the other writer and then fails with `SQLITE_BUSY` (`t3code/apps/server/src/persistence/Sqlite.ts:71-72`, `:156`); others call a server over plain HTTP or `/mcp` | the user or an agent | per call |
| Relay | T3 Connect (`t3code/infra/relay/`), a Cloudflare Worker run by T3 Tools that finds environments, mints credentials through the tunnel and pushes to phones; not in the data path | its deployment | hosted |
| Hosted web, mobile | the same web build on Vercel (`t3code/apps/web/vercel.ts`); an Expo app (`t3code/apps/mobile/`) | the user | per device |

**What stops with the server.** Its agents, terminals, helpers and tunnel are its children. The
sessions trial ran T3 Code's server on one made-up project with real Claude and Codex turns
([the trial](../../product/analysis/merge-agent-sessions.md#the-sessions-trial)). A server sent
SIGTERM mid-turn (n=1) ended `claude` and its shell and cut the running build at step 40 of 90
(exit 137, as the continuation run read its own transcript); that no build process survived is not
shown, since the build ran outside the process group T3 Code kills and the trial's meter did not
follow it. After the restart a continuation run with no user message ran the build again and asked
again for an approval already given. What survives is on disk: state, settings, worktrees and the
agents' own transcripts. After an idle restart a Claude thread resumed its session with
`claude --resume` and recalled a codeword (n=1); a Codex thread did so through `thread/resume`
after two restarts (n=1).

### Its stores

| Store | Engine and shape | Where it lives | Who writes it |
|---|---|---|---|
| `statev2.sqlite` | SQLite in WAL mode, which lets readers go on while a write is under way (`t3code/apps/server/src/persistence/Sqlite.ts`); 64 tables at head (71 table names created across the migrations, 7 dropped or renamed away): an event log, 25 projection tables (tables kept up to date from the event log), an effect outbox (rows naming side effects still to run), full-text search, auth, automation and source-control tables; 122 numbered migration files, tests aside (`t3code/apps/server/src/persistence/Migrations/`) | `<T3 home>/userdata/` | the server's writer thread; some `t3` commands from their own processes; the service launcher reads a snapshot |
| `server-owner.sqlite` | SQLite used as a lock | `<T3 home>/userdata/` | a server holds it for its life; `t3 doctor` holds it while it repairs (`t3code/apps/server/src/cli/doctor.ts:41-45`); `t3 project` and `t3 auth` take it when they change state locally because no server answers (`t3code/apps/server/src/cli/runningServer.ts:91-111`); a command takes it to run pending migrations (`t3code/apps/server/src/persistence/Sqlite.ts:53-65`); the desktop app, the CLI and the service launcher probe it |
| Settings | JSON written atomically and watched: `settings.json` with 92 top-level server keys (`t3code/packages/contracts/src/settings.ts:1433`), keybindings, themes | `<T3 home>/userdata/` | the server; clients through RPC |
| Secrets | one 0600 file per secret (`t3code/apps/server/src/auth/ServerSecretStore.ts`) | `<T3 home>/userdata/secrets/` | the server |
| `t3.json` | checked-in project file: scripts and worktree layout (`t3code/packages/contracts/src/t3ProjectFile.ts`) | the project's root | the project |
| Managed policy | admin JSON, an MDM profile or the registry (`t3code/packages/shared/src/managedPolicyFile.ts`) | system folders | an administrator |
| Git | a worktree for each thread that asks for one (a thread may instead run in the project's checkout or an existing worktree, `t3code/packages/contracts/src/orchestrationV2.ts:839-862`), and hidden checkpoint refs `refs/t3/orchestration-v2/checkpoints/…` (`t3code/apps/server/src/orchestration-v2/CheckpointService.ts`) | the T3 home's worktrees folder and the project's repository | the server and the agents |
| Client storage | localStorage (89 client settings keys) and IndexedDB caches of projections (`t3code/apps/web/src/connection/storage.ts`); Electron files and safe storage on desktop; expo-sqlite on mobile | each client | each client |
| Relay database | PostgreSQL on PlanetScale and R2 | Cloudflare | the relay |

State is event-sourced. A command becomes events in the shared log `orchestration_events`, the
projections, the command's receipt and any side effect's outbox row, all in one SQLite transaction
(`t3code/apps/server/src/orchestration-v2/EventSink.ts`). The projections are what is read, and
the lasting record: events older than one day that they already hold are pruned every 6 hours
(`t3code/apps/server/src/orchestration-v2/ProjectionMaintenance.ts:55`,
`t3code/apps/server/src/persistence/DatabaseStorage.ts:24`). Migrations run under Effect's migrator
in one global numbered sequence, one transaction each
(`t3code/apps/server/src/persistence/Migrations.ts`).

### Its wire

| Protocol | Between | Size | Contract |
|---|---|---|---|
| WebSocket RPC `/ws` | web, desktop and phone clients ↔ server (not the `t3` CLI) | 267 methods, 34 of them streams (`t3code/packages/contracts/src/rpc.ts`); every write to a thread goes through `orchestration.dispatchCommand`; streams send a snapshot and then live items | Effect Schema (Effect's typed descriptions of each message) in `t3code/packages/contracts/`; protocol version 2, checked before the upgrade (`t3code/packages/contracts/src/environment.ts:14`) |
| Typed HTTP API | clients, relay, peers ↔ server | 59 endpoints in 10 groups (`t3code/packages/contracts/src/environmentHttp.ts`) | the same contracts |
| Raw HTTP routes | clients ↔ server | 23 route registrations outside tests (`HttpRouter.add` under `t3code/apps/server/src/`): assets, uploads, guest pages, previews, the web client | signed URLs or guest tokens |
| MCP at `/mcp` | the agents it started, outside MCP clients, other environments ↔ server | 99 tools in 17 toolkit folders (`t3code/apps/server/src/mcp/toolkits/`, served by `t3code/apps/server/src/mcp/McpHttpServer.ts`) | MCP; outside clients sign in by OAuth with PKCE or a pairing code |
| Agent protocols | server ↔ agent processes | Claude Agent SDK stream-json on stdio; Codex app-server JSON-RPC on stdio; ACP JSON-RPC; OpenCode HTTP; Pi RPC | each SDK's pin; each adapter declares about 70 capability flags, by which it says what its agent supports (`OrchestrationV2ProviderCapabilities`, `t3code/packages/contracts/src/orchestrationV2.ts:476`) |
| Desktop IPC | Electron main ↔ its window | 147 distinct `desktop:*` channel names (`t3code/apps/desktop/src/ipc/channels.ts`) | `t3code/packages/contracts/src/ipc.ts` |
| Relay API and push | clients, environments ↔ relay; relay → phones | HTTPS JSON; Apple's and Google's push services (APNs, FCM) | sessions of Clerk (a hosted sign-in service), signed JWTs and DPoP proofs (a token bound to a key the client holds) |
| Analytics | server → T3 Tools' ingest | HTTP batches (`t3code/apps/server/src/telemetry/AnalyticsService.ts`) | on by default; off by an environment variable or policy |

Every RPC method needs an auth scope, and the table of scopes is typed so that a method without one
does not compile (`t3code/apps/server/src/auth/RpcAuthorization.ts:261`); there are 18 scope
names, of which 17 can be granted, the eighteenth (`review:write`) being kept only to read old
credentials (`t3code/packages/contracts/src/auth.ts:44-45`, `:51-70`, `:75-77`). The socket is
opened with a single-use ticket or a bearer token or cookie, and closes when its session is
revoked. Who can reach each system is
[remote access and identity](../../product/analysis/merge-access-and-identity.md).

### How an agent is started, heard, messaged and restored

![T3 Code's agent path: a composer or MCP command reaches dispatchCommand over the WebSocket; the orchestrator decides under a per-thread lock and EventSink stores events, projections and an outbox row in one SQLite transaction; EffectWorker claims the row and the provider runtime starts the agent as the server's child over stdio; its output comes back as turn items that are stored, published and streamed to every subscribed client; approvals become runtime requests answered by a command](merge-architectures/t3code-agent-path.svg)

The numbers are the diagram's. The process model and the timings were run in the sessions trial;
the rest is read.

1. **A command.** The composer, the message box under a thread, sends
   `orchestration.dispatchCommand` with a dispatch mode (start, queue after the active run, steer
   it, restart it, or defer) (`t3code/apps/server/src/ws.ts:2106`);
   another agent sends the same through MCP tools such as `t3_thread_send`.
2. **Dispatch.** The orchestrator takes the thread's lock, checks the command's receipt so a repeat
   does nothing, applies the mode limit and policy, and plans events
   (`t3code/apps/server/src/orchestration-v2/Orchestrator.ts`, 18,421 lines in the file).
3. **One transaction.** The events, projections, receipt and a `provider-turn.start` row in the
   effect outbox are committed together (`t3code/apps/server/src/orchestration-v2/EventSink.ts`).
4. **The row is claimed.** Four workers, run as Effect fibers (lightweight tasks inside the one
   process), claim outbox rows (`t3code/apps/server/src/orchestration-v2/EffectWorker.ts:1093`),
   one row at a time for each thread (`t3code/apps/server/src/orchestration-v2/EffectOutbox.ts:350`).
5. **The agent is started.** After a baseline checkpoint the adapter's `startTurn` runs. Claude's
   runs the user's own `claude` through the SDK's `query()`, one process per thread, on a session
   id T3 Code chooses (`t3code/apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts`);
   Codex's starts one `codex app-server` per configured instance and speaks `turn/start` and
   `turn/steer` (`t3code/apps/server/src/provider/codexLaunchArgs.ts:27`).
6. **The agent runs as a child.** Each agent gets an appended system prompt
   (`t3code/packages/provider-core/src/server/runtimeInstructions.ts`), a per-thread MCP server
   named `t3-code` it calls back on, the user's own MCP servers and `T3CODE_THREAD_ID`. In the
   sessions trial (n=1 each) T3 Code appended 6,415 characters to Claude's system prompt and sent
   Codex 6,428 characters of developer instructions, and Claude was given 80 `mcp__t3-code__*`
   tools of the 99 the MCP folder defines. Other trials counted 82 (a Claude session,
   [the native-workflow trial](../../product/analysis/merge-claude-code-parity.md#the-native-workflow-trial))
   and 81 (a pi thread and an agent over ACP,
   [harnesses as the seam](merge-harness-seam.md#t3-code-and-pi-today)); the lists differ by how
   each count was taken and by the provider (the cause read in code, not run,
   [agent sessions](../../product/analysis/merge-agent-sessions.md#the-same-tasks-in-both-systems)).
7. **Output and approvals.** The events the agent emits become turn items of 27 typed kinds
   (`OrchestrationV2TurnItem`, `t3code/packages/contracts/src/orchestrationV2.ts:1994`), made in
   `t3code/apps/server/src/orchestration-v2/ProviderEventIngestor.ts`; a permission ask becomes
   a runtime request.
8. **Turn items are stored.** They are committed in batches of up to 64 events, 1 MiB or 100 ms
   (`t3code/apps/server/src/orchestration-v2/ProviderCommitBatch.ts:13-16`).
9. **Published.** The stored events go to an in-process publish-subscribe channel
   (`t3code/apps/server/src/orchestration-v2/EventSink.ts:298`).
10. **Streamed.** `orchestration.subscribeThread` sends them to every client subscribed to the
    thread, which draws them (`t3code/apps/web/src/components/chat/MessagesTimeline.tsx`).

**How a prompt is answered.** A thread's runtime mode (Supervised, Auto-accept edits, Auto or Full
access, `t3code/packages/contracts/src/providerPolicy.ts:25`; Full access by default, line 32),
capped by a managed policy, decides what is asked at all. Claude's prompts come through the SDK's
`canUseTool` callback (`t3code/apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts:1650`),
Codex's as JSON-RPC approval requests
(`t3code/apps/server/src/orchestration-v2/Adapters/CodexAdapterV2.ts:6524`). Each becomes a
runtime request the composer shows, answered by the command `runtime-request.respond`
(`t3code/apps/server/src/orchestration-v2/RuntimeRequestService.ts:118`).

**How work becomes a commit.** At the end of each run the server snapshots the worktree into a
hidden checkpoint ref, not a branch commit. A real commit and pull request come from the user's Git
action (`t3code/apps/server/src/git/GitManager.ts`), the agent running git, or its MCP tools. T3
Code has no merge gate of its own: the forge's branch protection decides, and a watcher wakes the
agent on failed checks, remarks or conflicts
(`t3code/apps/server/src/orchestration-v2/PullRequestWatchReactor.ts`).

**How it is restored.** The server closes an idle agent process two minutes after its last turn
when the agent can resume its own session, and after 30 minutes when it cannot
(`t3code/apps/server/src/orchestration-v2/ProviderSessionManager.ts:94-96`, 666-673); the
sessions trial saw an idle Claude process closed after 120.02 / 120.08 / 121.03 s (min / median /
max, n=4, T3 Code's log clock: wall clock, loaded machine). The next message starts the agent again
on the stored session id.

### Its packages in layers

![T3 Code's packages in layers: contracts and shared at the bottom; driver kits and the drivers over them; the one server, which bundles the web build, and the client runtime that the web, desktop and mobile apps and the relay share](merge-architectures/t3code-layers.svg)

The workspace is pnpm (`t3code/pnpm-workspace.yaml`). Each layer imports only layers below it,
except that the server bundles the web client's build:

| Layer | Packages | Code lines (tests included) |
|---|---|---:|
| Protocol | `contracts` (Effect Schema for every wire shape), `effect-acp`, `effect-codex-app-server` | 32,158; 27,722; 60,289 |
| Shared runtime | `shared`: the SQLite client, relay tokens, markdown, git helpers | 61,161 |
| Driver kits | `provider-core`, `source-control-core`, `secret-provider-core`, `ssh`, `tailscale` | 15,743 for `provider-core` |
| Drivers | 8 `provider-*` packages (the ACP base, the ACP registry, Cursor, fx, Kiro, Muse, OpenCode, pi) with their test kit; 11 `source-control-*` packages (8 forges with core, definitions and testing); two issue trackers; 1Password | 113,726 provider; 87,858 source control; 4,296 issue trackers (the diagram's 92k is these two together); 714 secret provider |
| Server | `apps/server` (package `t3`): transport, then services, then persistence; it bundles the web build | 800,496 with tests (299,338 without), of which `orchestration-v2/` 323,560 with tests |
| Client runtime | `client-runtime`: the RPC client, the connection supervisor and registry, Effect atom state | 133,312 |
| Clients | `apps/web` (React 19, TanStack Router, Base UI), `apps/desktop` (Electron), `apps/mobile` (Expo, React Native, its own component kit) | 511,333; 87,707; 262,600 |
| Hosted | `infra/relay` (Cloudflare Worker) | 30,377 |

T3 Code's providers guide sets the rule that clients and the orchestrator read the capability
flags, never provider names (`t3code/docs/internals/03_providers.md:3-5`). The code breaks that
rule in at least four places, which compare driver names
(`t3code/apps/server/src/orchestration-v2/Orchestrator.ts:1779-1783`,
`t3code/apps/server/src/orchestration-v2/ProviderTurnStartService.ts:1362-1363`,
`t3code/apps/web/src/components/chat/ProviderModelPicker.logic.ts:16`,
`t3code/apps/web/src/components/chat/ThreadRelationshipsControl.tsx:884`). The mobile app imports
nothing from the web app, so the clients share logic, schemas and RPC, not interface components.
The server registers ten drivers, its adapters for agent programs
(`t3code/apps/server/src/provider/builtInDrivers.ts:31`): Claude,
Codex and Antigravity, whose drivers live inside the server, and seven from the packages (the ACP
registry, Cursor, fx, Kiro, Muse, OpenCode, pi). What the web client is made of is
[the client](merge-client.md).

### Where it can be extended

T3 Code's registries (its lists of drivers, forges, trackers and the like) are lists in its source.
Some additions need no edit to that source:

| Addition | How | Where |
|---|---|---|
| ACP agents | an instance of the ACP registry driver, or a local ACP command, in settings | `t3code/packages/provider-acp-registry/src/server/driver.ts` |
| Provider instances | a second account on an existing driver, in settings | `providerInstances` in `settings.json` |
| Workflows | a workflow file: a TypeScript file in `~/.t3/workflows`, loaded and hot-reloaded at run time, behind `workflowsEnabled`, a switch on the Settings page's Labs panel of experimental features (`t3code/apps/web/src/components/settings/LabsSettingsPanel.tsx:221`) | `t3code/apps/server/src/workflows/WorkflowRuntime.ts:976-1009` |
| Scheduled tasks and webhooks | made through settings, RPC or MCP | `t3code/apps/server/src/scheduledTasks/` |
| Outside agents | drive T3 Code over `/mcp` or `t3 thread` | `t3code/apps/server/src/mcp/McpHttpServer.ts` |
| MCP servers, skills, MCP Apps | settings; MCP Apps drawn in a frame | `t3code/apps/web/src/components/chat/McpAppFrame.tsx` |
| Themes, project scripts, policy | JSON themes; a checked-in `t3.json`; a managed policy file | `t3code/packages/contracts/src/t3ProjectFile.ts` |

Beyond workflow files, T3 Code loads no code at run time. A new harness is a
`packages/provider-<name>` package plus edits to four server and client files, among them
`t3code/apps/server/src/provider/builtInDrivers.ts`, and two `package.json` files
(`t3code/docs/internals/adding-a-provider.md`). A new forge, version control driver, issue tracker
or secret provider edits its registry (`t3code/packages/source-control-definitions/src/registry.ts`,
`t3code/apps/server/src/vcs/VcsDriverRegistry.ts`). A new RPC method edits the contract, the
handler in `t3code/apps/server/src/ws.ts` (4,151 lines in the file) and the scope table; a new
orchestration command, the command union, the orchestrator, a projection and the client; a new
table is a migration appended to the sequence; a new page, a route file, the route tree and the
sidebar.

Upstream's contribution policy lists "Architecture overhauls (extensions, plugins, new connection
methods)" among the pull requests it closes (`t3code/CONTRIBUTING.md:28`), so an extension point
that is not there is a fork's own edit. How steady the places such edits touch are, and how a fork
is held, is [keeping up with upstream](merge-upstream-tracking.md).

## Side by side

| Aspect | The Symphony | T3 Code |
|---|---|---|
| Language and size | 734,142 code lines in all languages at `b28ecf796`, Rust 637,925 and TypeScript 82,067 (`scc`, [how](#how-it-was-measured)) | 2,358,192 code lines in all languages, about three times the Symphony's, about 97 per cent TypeScript, `.repos/` and vendored and generated folders left out ([how](#how-it-was-measured)) |
| Platform | Unix only: no Rust file has a Windows branch, and system calls have a macOS and a Linux form (a kqueue or a pidfd, `crates/tasks/src/sys/gone.rs`); the Mac app is macOS only | desktop builds for macOS, Linux and Windows (`t3code/scripts/build-desktop-artifact.ts:164-174`); iOS and Android apps (`t3code/apps/mobile/app.config.ts`) |
| Processes | one server per machine (`apps/symphony-server/src/home.rs:209`); one process per board command; detached dispatcher, land and release programs (`crates/tasks/src/store/dispatcher.rs`); agents in Herdr terminals | one server per user and home, with worker threads (`t3code/apps/server/src/process/SpawnWorker.ts`); agents, terminals and helpers as its children; optional launcher, Electron shell and hosted relay |
| Who owns the state | no single process: the server and every command open the board themselves (`crates/tasks/src/pg.rs`) | a running server, by an exclusive lock on a lock file (`t3code/apps/server/src/serverOwnership.ts:192`); some `t3` commands also write the state file from their own processes (`t3code/apps/server/src/persistence/Sqlite.ts:156`), and `t3 doctor`, `t3 project` and `t3 auth` hold or take the lock themselves (`t3code/apps/server/src/cli/doctor.ts:41-45`, `t3code/apps/server/src/cli/runningServer.ts:91-111`) |
| Stores | PostgreSQL board of 37 tables (`crates/tasks/src/store/postgres/schema.rs:125`); Markdown in git; an SQLite asks file (`crates/symphony/src/asks.rs`); JSON, TOML and JSONL files | one SQLite file of 64 tables, event log and projections (`t3code/apps/server/src/persistence/Sqlite.ts`); JSON settings; secret files; checkpoint refs |
| How the schema changes | one contract (version 28, `crates/tasks/src/schema.rs:95`) and seven additive steps on it, under an advisory lock; only a build matching the default branch migrates a board in use (`crates/tasks/src/live.rs`) | 122 numbered migration files in one sequence, each run once in order (`t3code/apps/server/src/persistence/Migrations.ts`) |
| Wire and its size | JSON over HTTP: 49 reads (`apps/symphony-server/src/api.rs:37`) and 26 writes (`crates/symphony/src/save.rs:44`, `apps/symphony-server/src/write.rs:54`), and a feed of 27 regions at `b28ecf796`, with `held-tasks` a further one at `b67d872b2` (`apps/symphony-server/src/live/held.rs:168`); a CLI of 63 commands (`crates/tasks/src/cli/usage.rs:63`); `tasks api` of 72 methods; `symphony serve` | one WebSocket RPC of 267 methods, 34 streams (`t3code/packages/contracts/src/rpc.ts`); 59 HTTP endpoints (`t3code/packages/contracts/src/environmentHttp.ts`); 99 MCP tools |
| Clients | the web client, 10 pages plus the chat panel and the menus that every page mounts (`apps/symphony-web/vite.config.ts:20`); the Mac app (`apps/symphony-desktop`); agents through the CLI | web, Electron desktop, Expo mobile (`t3code/apps/web`, `t3code/apps/desktop`, `t3code/apps/mobile`); hosted web; the `t3` CLI; outside MCP agents |
| How an agent is started | `hc run` of the interactive `claude`, `codex` or `pi` program, then a typed first prompt, or for Pi one given on its command line (`crates/tasks/src/launch/mod.rs:779`) | a child process through the agent's SDK or app-server (`t3code/apps/server/src/orchestration-v2/ProviderSessionManager.ts`) |
| How its output is heard | only its thread posts and card replies, plus hook heartbeats and tokens (`crates/tasks/src/cli/beat.rs`) | every event the agent emits, stored as turn items and streamed (`t3code/apps/server/src/orchestration-v2/EventSink.ts:298`) |
| How a person answers its prompt | not routed; in the terminal; the server's pane watch posts `BLOCKED` to the orchestrator (`crates/tasks/src/store/pane_watch.rs`) | what the runtime mode asks becomes a runtime request in the composer, answered by a command (`t3code/apps/server/src/orchestration-v2/RuntimeRequestService.ts:118`) |
| What survives a server stop | the board, the commands, delivery, the agents; no pane watch, no idle sweep (and so no resuming of an agent whose terminal is gone) and no delivery retries until it is back (read, not run, [above](#as-it-runs)) | the files on disk; the agents end and a running build is cut (run, n=1, [the trial](../../product/analysis/merge-agent-sessions.md#the-sessions-trial)) |
| How it is extended | a plugin trait of 18 seams (`crates/symphony-plugin/src/lib.rs`), a process protocol, named programs, 13 published crates | settings-level additions and workflow files behind a Labs switch (`t3code/apps/server/src/workflows/WorkflowRuntime.ts`); registries edited in source (`t3code/apps/server/src/provider/builtInDrivers.ts`) |
| Packaging and release | Cargo builds; a release run (`crates/symphony-build/src/release.rs`) installs into the machine folder every 20 lands of tasks agents worked (`symphony.toml:71`); crates.io; the Mac app is not packaged | npm `t3`, a single executable, Electron installers (signed for macOS and Windows, unsigned for Linux), Expo builds, a hosted relay; 29 CI workflow files for GitHub Actions (`t3code/.github/workflows/`) |

## Where the two structures cannot both stand

Here one structure has to give way if the two systems are to share a single backend. This page
takes no side: which one gives way, and at what cost, is the linked document's.

- The board is opened by every command and by the server, each over its own connection, while T3
  Code's state has one owning server that its clients reach, beside a few `t3` commands that
  write the same file ([one backend](merge-one-backend.md)).
- The board's integrity rests on PostgreSQL itself (37 tables with `jsonb` rows, 14 SQL functions,
  triggers, REPEATABLE READ checks), while T3 Code's rests on one SQLite file, written by the
  owning server and by some `t3` commands from their own processes, where a write that meets a busy
  file waits up to 5 s and then fails ([the store](../../operations/analysis/merge-store.md)).
- A Symphony agent runs in a Herdr terminal that outlives every server, while a T3 Code agent is
  the server's child, released two idle minutes after its last turn when it can resume its own
  session (read in code; seen for Claude, n=4, while Codex app-servers ended 113 / 116 / 184 s
  after their thread's last turn, n=3, what ends them not established) and ended by a server stop;
  and the board ties its channel to a Claude session to the one process listening on its inbox
  socket (`crates/tasks/src/store/callbacks.rs:424`), so a process that ends takes that channel
  with it ([agent sessions](../../product/analysis/merge-agent-sessions.md)).
- The Symphony hears an agent only through what it posts and its hooks report, while T3 Code
  records every event the agent emits
  ([agent sessions](../../product/analysis/merge-agent-sessions.md)).
- Both start agents in modes meant to ask little (`--permission-mode auto`; T3 Code's default,
  Full access), but a prompt that does come stays in the Symphony's terminal, while T3 Code routes
  it to a person ([agent sessions](../../product/analysis/merge-agent-sessions.md)).
- The Symphony's wire is JSON over HTTP with types generated from Rust and a feed whose regions are
  mostly untyped (21 of 27 at `b28ecf796`), while T3 Code's is one RPC whose every shape is an
  Effect Schema ([the client](merge-client.md)).
- The Symphony is built for a consuming project to extend, with published crates and a rule for
  changing what consumers call, while T3 Code loads no code but workflow files and upstream closes
  plugin work, so every other addition is a fork's edit
  ([keeping up with upstream](merge-upstream-tracking.md)).
- The Symphony's unit of work is a task with roles, required evidence and a land it gates, while
  T3 Code's is a thread whose merge the forge decides
  ([diffs, git and pull requests](../../product/analysis/merge-code-changes.md)).

## Orkas

Orkas, read at commit `ac61f61801` and examined as a third system to fuse in, is one Electron
desktop app whose main process holds its own agent, the starters for local coding agents and every
store, files under its data folder (JSON, JSONL and Markdown, with SQLite for search). It listens on
no port another machine can reach: its only listeners are a local socket for each run of a coding
agent (`orkas/src/main/features/local_agents/bridge.ts:779-863`) and a proxy on the loopback address
for its own child processes (`orkas/src/main/util/proxy-dispatcher.ts:774`). Its architecture is in
[Orkas as a third system](../../product/analysis/orkas-evaluation.md).

## Paperclip

Paperclip at `7636441c46` runs a Node server backed by PostgreSQL. Its company is a tenant that
owns people, agents, projects and issues. A browser reads the REST API and subscribes to company
events on a WebSocket. A developer can run PostgreSQL locally with the install or supply a database
URL. The same application schema serves either deployment. The HTTP listener and WebSocket
upgrades are in `paperclip/server/src/index.ts:1130` and
`paperclip/server/src/realtime/live-events-ws.ts`.

An assignment or scheduled wake can start a run for a named agent. The older adapter runs inside
the server. The separate Rust Runner connects back on a run-specific WebSocket. That makes the
Runner an execution process within one product, with the Node server still responsible for work,
identity and accounting. A plugin runs in a child process managed by the server
(`paperclip/server/src/realtime/runner-prp-ws.ts:17`,
`paperclip/server/src/services/plugin-worker-manager.ts`). The
[process, agent and package diagrams](../../product/analysis/paperclip-evaluation.md#how-paperclip-is-built)
show the boundaries. The [deployment trial](../../product/analysis/paperclip-evaluation.md#paperclip-deploy)
identifies which installation paths were exercised on the Mac.

## How it was measured

Both systems were read on 2026-12-01, T3 Code at `ec128fa4f9` without its vendored `.repos/`, area
by area (19 areas of the Symphony, 20 of T3 Code), and every join between areas (who starts whom,
who writes which store, which protocol crosses which boundary) was checked in the code; where two
readers' notes on a join disagreed, the code decided. The Symphony's code and documents were read
at `b28ecf796`, and each statement about the Symphony was checked again at `b67d872b2`, 100
commits later, where every line citation of the repository is numbered. The trials this page
draws on ran T3 Code, and their figures were not taken again.

Counts are from `scc --no-cocomo` (Code column, tests included), `git ls-files`, `rg` and `grep`,
`wc -l` for one file's lines, and constants read from the files cited. The code lines are of
`b28ecf796`; the constants, the board's commands and the exports of
`apps/symphony-web/src/wire.ts` (`grep -c '^export '`) are read at `b67d872b2`. The feed's 27
regions are the names passed to the server's region emitters in its non-test code, counted again
at `b28ecf796`.

Both totals leave out JSON, Markdown, YAML, XML, SVG, plain text, `.target` and `node_modules`. T3
Code's also leaves out `.repos/` and folders named `Vendor`, `generated` and `schema`; the
Symphony's keeps such folders, which hold 1,404 of its Rust lines, too few to move the ratio of
about three to one. T3 Code's TypeScript share is from a second count with the same exclusions
(2,283,893 of 2,360,522 lines), whose total differs from the first by 0.1 per cent, cause not
traced. The six diagrams were drawn from specifications of nodes and edges verified against the
same code, each criticised from its rendered picture; the text uses their names and numbering.

What was run rather than read is the sessions trial, owned by
[agent sessions](../../product/analysis/merge-agent-sessions.md#the-sessions-trial): T3 Code's
server started four times on one made-up project with real Claude and Codex turns, a sampler
metering the server's descendant processes every 2 s. A second reader then checked its claims
against its raw data and said which may be stated; the figures here (the idle close, n=4; the
mid-turn stop, n=1; the resumes and the injected instructions and tools, n=1 each) are among
those. It launched nothing of the Symphony. The other counts of T3 Code's tools in step 6 (82 and
81) are the figures of the documents that own those trials, linked there.
The trial's behaviours were each seen once unless an n says otherwise, on a three-file made-up
project with Claude Haiku 5.5 and Codex gpt-6-luna at low effort, on a machine whose 1-minute load
mean was 84 and 153 in the trial hours. Its server ran with a data folder of its own (T3 Code's
`--base-dir`), under the real home folder of the account, so the Claude Code and Codex programs it
started were the ones installed there, signed in, and read that person's set-up (user-level
settings, allow rules, plugins, hooks, skills); some behaviour came from that set-up. The
complement trial, which ran both systems together, is
owned by the same document, and nothing here is taken from it.

Neither architecture note had a skeptic's pass of its own. A later audit re-checked 35 of the
Symphony note's claims and 33 of T3 Code's against the code; the figures that did not hold (among
them the feed's region count, the turn-item kinds and the `t3` commands) were corrected, and this
page gives the corrected ones.

### Not established

- The Symphony's agent path as it runs: launch, restore, messaging and restart are read, never run.
- Runtime figures of the Symphony's processes beside T3 Code's: the trial that measures server cost
  belongs to [one backend](merge-one-backend.md#the-server-cost-trial).
- How often a launched Symphony agent still meets a permission prompt: not counted.
- Whether Claude Code releases after 2.1.308 accept the board's inbox envelope: only the code's
  comment names a version.
- That two T3 Code threads on Codex share one `codex app-server` is read in the code
  (`t3code/apps/server/src/orchestration-v2/Adapters/CodexAdapterV2.ts:1774`), not seen: no trial
  had two at once.
- T3 Code's 30-minute idle close: read, not run.
- Which of T3 Code's 99 MCP tools an agent is not given: not listed. Why the trials counted 80,
  81 and 82 of them in three settings: the cause is read in code, not run.
- How either system behaves across a machine reboot: none was tried.
- T3 Code's relay tables, its mobile database's migrations and the journal tables its workflow
  runner creates inside `statev2.sqlite`: not read.
- How many of the Symphony's 72 `tasks api` methods and 63 commands are in use.
- Whether `tasks field` finds a shared server off port 8765 with `SYMPHONY_PORT` unset: it reads
  that variable, else an older record, else 8765 (`crates/tasks/src/cli/field.rs:57`).
