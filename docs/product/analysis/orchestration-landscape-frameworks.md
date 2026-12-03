# Open-source orchestration projects: general agent frameworks and workflow engines

One family in [the survey of open-source orchestration projects](orchestration-landscape.md): 102
projects, 11 of them read in code. Each has its licence, its figures on GitHub, what it does, what
it would add to the four systems already compared (the Symphony, T3 Code, Orkas and Paperclip) and a
verdict, and each project read in code has an account of what its code shows.

Libraries and engines for durable work, agent loops and harness adapters. Some preserve the results
of pipeline steps across a restart; others translate harness sessions, permissions or configuration
into a common contract. Those mechanisms can inform the merged product without supplying its board,
people model, decision authority or document review.

**Where the four sit.** The frozen comparison already contains durable execution. The Symphony has
leased attempts and a delivery outbox in PostgreSQL, repeatable landing and release steps, but no
general step-result runtime. T3 Code has checkpointed workflow steps, retries, child runs, buffered
signals, questions under Needs you and versioned TypeScript definitions retained for unfinished runs
([`pingdotgg/t3code/apps/server/src/workflows/WorkflowEngine.ts`](https://github.com/pingdotgg/t3code/blob/ec128fa4f92a51b7485e94b8590a009c87b4b2f3/apps/server/src/workflows/WorkflowEngine.ts)).
Orkas retries interrupted turns and schedules automations. Paperclip recovers runs, checkpoints
native turns and provides a fenced worker queue; an ask releases its lease transactionally and an
answer requeues the task in the same PostgreSQL transaction
(`server/src/services/headless-task-queue.ts`;
`server/src/services/headless-events-schedules-interactions.ts`). Thus a durable wait or several
harnesses alone is not an unfilled capability. pgtask makes versioned step results and a generic SQL
protocol available to an application; DBOS Rust adds patch markers and run fork/rewind; Petri
validates a pipeline graph. If the merged backend is Rust, Rust libraries or SQL calls can live
inside it, with their own integration costs; TypeScript packages require a Node host. If it is
TypeScript, those package boundaries change. Matching a language or database never establishes
schema compatibility, migrated live runs or a single shared permission policy.

## How to read a row

Stars, pushed_at and activity are dated saved observations from 2026-12-02 or 2026-12-03. pushed_at
concerns any branch; a measured default-branch commit, reported activity and later anonymous HEAD
check are labelled separately and must not be relabelled as pushes. Earlier gathering stages used a
2026-10-01 activity cutoff; the later discovery rule used a written 90-day window. Dated stage
eligibility is preserved instead of applying one cutoff retroactively. A declared-source catalogue
scope is not a legal classification. Mixed declarations, absent licence text, package-only
declarations and outside services retain their account-specific qualifications. No current
availability or rights determination follows.

Activity dates distinguish a repository’s last push on any branch from the commit date of the
default head examined. A date labelled recorded activity has no separately confirmed push or
default-head date in the saved evidence.

A sheet is the record one reader made of one project from its code, corrected after a second reader
checked it against the same code.

## Read in code

The 11 projects of this family that were cloned and read, not run, each at the commit its account
names. A second reader checked every reading against the code, and it was revised.

| Repository | Licence, language, stars, activity dates | What it does | What it would add | Verdict |
|---|---|---|---|---|
| agno-agi/agno | Apache-2.0; Python; 43,361 stars; pushed 2026-12-02 | A Python agent framework whose AgentOS server adds goals, projects, tasks with review, approvals, roles and routines, and runs Claude Code and Codex as adapters. | A routine's AutoAccept policy: which executors may take its proposed tasks, what they may touch, which checks must pass, and caps with expiry. | **read for ideas** |
| dbos-inc/dbos-transact-rust | MIT (a closed enterprise crate plugs in from outside the repository); Rust; 52 stars; pushed 2026-12-02 | A Rust library for durable workflows whose steps are checkpointed in PostgreSQL, run inside the application's own process; pre-production by its own README. | Patch markers that let workflow code change under running workflows, and fork or rewind of a run at a chosen step, in the Symphony's language and database. | **read for ideas** |
| dbos-inc/dbos-transact-ts | MIT; TypeScript; 1,460 stars; pushed 2026-12-02 | A TypeScript library for durable workflows whose steps are recorded in PostgreSQL, linked into the application's own process. | Step replay from a table in PostgreSQL with no second engine, queue limits by rate and partition, and a SQL-level contract other languages can call. | **read for ideas** |
| enderfga/claw-orchestrator | MIT; TypeScript; 638 stars; pushed 2026-12-02 | A TypeScript runtime, one Node process with JSON files and no database, that runs Claude Code, Codex, Cursor, Grok, OpenCode, Antigravity, any ACP agent and remote A2A agents as managed sessions behind a CLI, an MCP server, an HTTP dashboard and an SDK; one person per instance. | Acceptance contracts the runtime runs, which refute a run whose agent changed the tests, test or lint configuration or protected paths, a metric check against the base commit, and an automatic move to another engine or Claude account at a usage limit that keeps the conversation. | **read for ideas**: the acceptance contract with its tamper check (on only when a contract has command or metric checks or protected paths, and its own comments list what it misses) and the base-commit metric check are a format and a check for the Symphony's tests stamp; its optional dollar cap is checked before each turn and best-effort on estimated usage; it has no board, decision queue, people, memory or diff view |
| kludex/pgtask | MIT; Rust; 128 stars; pushed 2026-12-02 | A durable task queue, scheduler and workflow runtime kept in PostgreSQL 16 or newer as SQL functions, with Rust and Python workers and TypeScript and Go clients; no agent, harness or token counting. | Step checkpoints and claims keyed by handler version, so old runs finish on the old step code while new runs take the new, and enqueue and signal as SQL functions any program calls inside its own transaction. | **read for ideas**: the handler-version rule and the SQL protocol with grant-enforced service roles are a design for pipeline steps in the board's own schema; taking the crates would bring sqlx, a tokio runtime and a fixed schema beside the board's std-only client, and its load figures are laptop runs it calls no capacity claim |
| lithoscomputer/petri | MIT OR Apache-2.0 (LICENSE-MIT, LICENSE-APACHE; GitHub reports Apache-2.0); Rust; 2 stars; pushed 2026-11-23 | A Rust workflow-engine library and CLI, with no server or UI, that runs pipeline graphs from YAML, GitHub Actions or Graphviz DOT files; the engine under fabro-sh/fabro. | Validation of a pipeline graph before a run with stable error codes, and a written five-method store contract with a byte-identical replay check. | **read for ideas** |
| boriken-dev/coqui-acp | MPL-2.0; Rust; 0 stars; pushed 2026-12-03 | A set of Rust library crates, with Dart and browser bindings, that serve Claude Code, Codex and Pi as ACP agents, wrap Grok, Antigravity and OpenCode, and add a hub for several clients, an account pool and a session history format; it runs no process of its own and nothing in the repository wires the hub or the pool to a host. | When a usage limit ends a turn, a pool picks another account, model or harness on its own and cleans the limit's traces from the history it carries (the export and import are left to the host); a versioned, harness-neutral session history file with test vectors; Claude Code and Pi translated into ACP in Rust with recorded argument fixtures. | **read for ideas**: for several harnesses on one backend, the pool's automatic move at a usage limit with the carried history cleaned, the portable history format and the Rust translators of Claude Code and Pi are ideas to read (enderfga/claw-orchestrator also moves a session at a usage limit); it has no board, decisions, people or memory, nothing in the repository wires the hub or the pool to a host, its live session shared by several clients is already in Paperclip as a permission card closed for all on the first answer, and every crate but the hub pulls two unpublished repositories of its organisation by git revision; alpha, one month old, MPL-2.0 with a CLA that lets the maintainer relicense |
| localtaskrepo/harnessmux | MIT; Rust; 1 stars; pushed 2026-11-30 | A Rust library and CLI, published on crates.io, that runs coding-agent CLIs as named, resumable sessions behind one API over ACP, one owner process per session; Claude Code, Codex, Copilot and T3 Code threads have been run live, seven more CLIs are configured from their docs only. | A rule layer on each harness permission request (commands matched as a shell parses them, tools by name, writes confined to the session's roots) applied before the policy, with the decider logged; and the per-harness mapping of permission level, effort and model kept in a TOML table that a user file overrides key by key. | **read for ideas**: for agents with their own permissions over several harnesses, the shell-aware rule layer on harness permission requests (src/rules.rs, about 560 lines) and the user-overridable agents.toml table are the ideas; a Rust harness runner, typed failures, a versioned event format and replay tests are already in Paperclip's native runner, and Orkas and T3 Code map a permission mode per agent or thread; it is three weeks old, breaks its API each minor release, has run 4 of its 11 agents live, and its rules and ask policy are off by default |
| unka-malloc/adapters-for-all-agents | Apache-2.0; Rust; 0 stars; pushed 2026-11-11 | A Rust library with 17 per-harness descriptor crates and a sidecar binary that drives coding agents over ACP, Codex's app-server, a CLI or PTY, or an agent's own server, and plans each harness's configuration files from one declaration of an agent. | One declaration of a named agent's rules, commands, subagents and permissions (with skills and MCP servers) planned as each harness's own files with a native, adapted or unsupported verdict per item; in the code the host writes the files, permissions reach 3 of the 17 harnesses and MCP configuration 9, both copied rather than translated. | **read for ideas**: limited to src/mechanisms.rs and src/dialect.rs, one declaration written out per harness with a per-item support report, for named agents across harnesses; Paperclip and T3 Code already deliver instructions, skills and MCP servers per harness, T3 Code keeps capability flags per adapter and Paperclip captures tokens per harness; its Codex lane refuses approval requests, some fields drop while the item reads native, and it has had no commit since 2026-11-11 |
| vercel/ai | Apache-2.0 (LICENSE; GitHub reports NOASSERTION); TypeScript; 28,338 stars; pushed 2026-12-03 | The AI SDK, TypeScript packages on npm; its experimental harness layer (HarnessV1 and HarnessAgent) runs Claude Code, Codex, OpenCode, Deep Agents and any ACP agent (Cursor, GitHub Copilot and Grok Build on it) through a bridge inside a sandbox, and Pi, Cline and fx from the host; the shipped sandboxes are Vercel Sandbox and an in-process bash. | A placeholder credential in the sandbox that the sandbox's network edge swaps for the real key on requests to the provider, so the key never enters the sandbox; in the tree the swap is done by Vercel's closed hosted sandbox, and another sandbox gets the real key with a warning. Also the API shape of a host-called suspend of a turn at a cursor and its continue. | **read for ideas**: for running on cloud infrastructure and several people sharing sandboxes, placeholder credentials swapped at the sandbox's egress (the proxy would have to be built) and the shape of a suspend-and-continue call are the ideas; it keeps no tasks, decisions, people, cost totals or memory, its harness, ACP, sandbox and approval coverage overlaps Paperclip and T3 Code, approvals are off by default (allow-all) and Codex runs only at full access; experimental and TypeScript, read from a clone of its newest commit only |
| earendil-works/absurd | Apache-2.0; PL/pgSQL (GitHub reports Python); 2,588 stars; pushed 2026-11-08 | A durable-execution engine kept as stored functions in PostgreSQL, with thin TypeScript, Python and Go SDKs; not an agent orchestrator. | Durable steps inside PostgreSQL with no other service, callable from Rust by SQL; a checkpoint per model message inside one agent turn; write-once events. | **skip**: not an orchestrator, and it would duplicate the Symphony's own leases and recovery unless it replaced them; it is the reference to take out if T3 Code's SQLite workflow engine has to move onto the shared PostgreSQL |

### agno-agi/agno — read for ideas

Read at `011df57` (2026-12-02), 182 commits in the four weeks before. Licence: Apache-2.0.

**What it is.** A Python agent framework with AgentOS, a FastAPI server that adds goals, projects,
tasks with review, approvals, roles and routines, and runs Claude Code and Codex as adapters. Its UI
is the hosted os.agno.com, not in the repository.

**What it adds that none of the four has:**

- A routine's AutoAccept policy: which executors may take its proposed tasks, what they may touch,
  which checks must pass, and a cap by open tasks or a lifetime count with expiry
  (libs/agno/agno/company/declarations.py).

**Nearest in the four:**

- Symphony: Slots as a work-in-progress cap; no scheduled proposer.
- T3 Code: Scheduled tasks and workflow triggers.
- Orkas: Automations that end after a date or count; auto-advance with a daily cap.
- Paperclip: Routines with an overlap rule and an automatic-run brake; roles and audit; sandboxes.

**What taking it would mean.** About 100 lines of policy shape to transcribe.

**Verdict: read for ideas.**

### dbos-inc/dbos-transact-rust — read for ideas

Read at `a954d73` (2026-12-02); 32 commits in the four weeks before. Licence: MIT; a closed
enterprise crate, which connects to the hosted DBOS Conductor, plugs in from outside the repository.

**What it is.** The Rust SDK of DBOS: a library (crate `dbos`, 0.6.0 the last tag, 0.7.0-dev on
main) that an application links to run its own async functions as durable workflows made of numbered
steps. It runs no process of its own: its queue workers, cron loop and listener run inside the
application. It keeps everything in a `dbos` schema in PostgreSQL (CockroachDB also tested),
migrated at launch from 86 SQL files, the schema the other DBOS SDKs share. It knows no agent or
harness, has no interface and counts no tokens. Its README says 0.6 is pre-production and may break
between releases. About 41,000 lines of non-test Rust.

**What it adds that none of the four has:**

- patch and deprecate_patch: recorded markers that let workflow code change while runs started by
  older code replay their old path in place (crates/dbos/src/patch.rs). T3 Code instead keeps old
  workflow definitions running for unfinished runs.
- Fork of a run at a chosen step under a new id, and rewind of a run from a chosen step under the
  same id, both reusing the recorded results before that step (crates/dbos/src/management.rs).
- The engine as a Rust library on PostgreSQL: one row per step in operation_outputs, checked before
  a side effect is redone (crates/dbos/src/step.rs).

**Nearest in the four:**

- Symphony: A durable outbox with leases and retries; a land that a rerun finishes without merging
  again; release reruns that repeat only changed steps. No general step-checkpointed execution.
- T3 Code: Durable workflow runs with checkpointed steps, retries, child runs and pools; a durable
  wait for a person and for a pull request's checks.
- Orkas: Interrupted work cleared at boot.
- Paperclip: Run recovery across a restart; leased pull queues.

**What taking it would mean.** The whole crate as a dependency, not parts of it. It would add sqlx
and an async runtime to board code that links neither by default, a second schema of 86 migrations
in the board database, and determinism rules for every workflow body. A wait for a person is held in
memory, a task and a LISTEN subscription per waiting workflow, and returns after a restart only by
replay; this crate never suspends a workflow out of memory. At launch it recovers its own executor's
abandoned work; another executor's needs a recover_workflows call naming it, or the Conductor client
(crates/dbos/src/recovery.rs).

**Verdict: read for ideas.** The step-checkpoint table with patch markers, and fork or rewind at a
chosen step, are the ideas; its pre-production API argues against depending on it now.

### dbos-inc/dbos-transact-ts — read for ideas

Read at `6d56ab4` (2026-12-01), 18 commits in the four weeks before. Licence: MIT.

**What it is.** A TypeScript library for durable workflows kept in Postgres, linked into the
application's own process. The company also publishes a Rust SDK, dbos-inc/dbos-transact-rust
(pre-production).

**What it adds that none of the four has:**

- Replay of arbitrary workflow code from a step-output table in PostgreSQL, with no second engine
  (src/system_database.ts).
- Queue limits by rate, partition and worker, changed at run time (src/wfqueue.ts); fork a run from
  step N (src/workflow_management.ts).
- A SQL-level contract (enqueue_workflow, send_message) that programs in other languages can call
  (src/sysdb_migrations/migration_runner.ts).

**Nearest in the four:**

- Symphony: Durable, leased, idempotent execution attempts with capacity scopes in its own
  PostgreSQL.
- T3 Code: Checkpointed workflow steps replayed after restart; durable waits and a question queue.
- Orkas: Retry of interrupted turns only.
- Paperclip: Not compared.

**What taking it would mean.** The TypeScript code would need a Node worker beside the Rust server.
The Rust SDK, dbos-inc/dbos-transact-rust (its own entry below), removes that objection but is
pre-production by its own README, brings sqlx and an async runtime beside the board's own PostgreSQL
client, and lags the schema the TypeScript SDK writes. At launch it recovers only its own executor's
abandoned work; another executor's is recovered when the application names it to recover_workflows
or the Conductor client, reached through the closed enterprise crate, does so
(crates/dbos/src/recovery.rs in that repository).

**Verdict: read for ideas.**

### enderfga/claw-orchestrator — read for ideas

Read at `e6f0282` (2026-12-02); 216 commits in the four weeks before. Licence: MIT.

**What it is.** A TypeScript runtime, one Node process, that runs coding-agent CLIs as managed
sessions: 11 engine types, among them Claude Code, Codex, Cursor, Grok, OpenCode, Antigravity, any
ACP agent and remote A2A agents. It runs as a CLI, an MCP server, an ACP agent, an HTTP server with
a dashboard, or an SDK, with modes such as council, swarm and checkpointed workflows. State is JSON
files under the home folder, no database. One person per instance: one bearer token. About 89,700
lines of non-test source; 83 tools in the code, 86 by its README.

**What it adds that none of the four has:**

- Acceptance contracts the runtime runs, taken from the caller, never from agent output. At run
  start it hashes test files and test, lint, format and type-check configs; a change to them, or to
  a caller-named protected path, refutes the run (src/verify/protected-tests.ts). The snapshot is
  taken only when a contract has command or metric checks or protected paths, protectTests: false
  turns it off, and its comments list gaps (tests inside source files, gitignored files).
- Metric checks: a number from a command's output, compared with the same command run on the base
  commit (src/verify/metric.ts).
- A measured outcome per run (verified, unverified, refuted) on each turn's cost row, grouped by
  engine, model or workflow (src/run-ledger.ts). The Symphony already reads cost per landed task;
  the grouping by engine or model is what is new.
- At a usage limit mid-session, an automatic move to the next engine or Claude account that keeps
  the conversation (src/failover.ts, src/claude-accounts.ts). Orkas falls back only before output
  streams; T3 Code switches provider only when a person asks.

**Nearest in the four:**

- Symphony: harness choice per launch; cost per task; landing on recorded stamps; messages between
  agents.
- T3 Code: several providers including ACP; provider switch with a handoff; resume at a usage reset.
- Orkas: Claude Code, Codex and ACP sessions; a fallback order before output streams.
- Paperclip: an adapter contract and ACP engine; a cost ledger and budgets with a hard stop;
  approvals.

**What taking it would mean.** The contract and tamper check use only Node built-ins and could be
ported to Rust as a check before a tests stamp counts; the AcceptanceContract JSON could shape a
task's machine checks. The engine wrappers depend on an 8,400-line session manager. Its dollar cap
is optional, checked before each turn so one turn can pass it, and best-effort where usage is
estimated. No queue of decisions across runs, no board, people, memory, stored shared pipelines,
desktop app or diff view.

**Verdict: read for ideas.**

### kludex/pgtask — read for ideas

Read at `f3b567d` (2026-12-02); 7 commits in the four weeks before. Licence: MIT. Stars, creation
date and versions come from one GitHub API request and the crates.io and PyPI pages.

**What it is.** A durable task queue, scheduler and workflow runtime kept in PostgreSQL 16 or newer
as versioned SQL functions in a fixed schema, with no extension. Workers are a Rust library on tokio
and sqlx, or Python wrapping it; TypeScript and Go clients only enqueue, signal and observe. It has
a read-only web observer, a CLI, a Helm chart and TLA+ models. It runs no agent or harness and
counts no tokens. About 14,500 lines without tests; created 2026-08-15, versions 0.1.0 to 0.5.0
since.

**What it adds that none of the four has:**

- Checkpoints keyed by task, handler version, step and occurrence, and claims limited to the handler
  versions a worker advertises. A task whose version no live worker runs stays pending without using
  an attempt, so old runs finish on the old handler while new runs take the new one
  (crates/pgtask-postgres/migrations/0001_initial.sql; docs/durable-execution.md). T3 Code keeps old
  workflow definitions for unfinished runs, in SQLite on one machine.
- Enqueue, signal and result reads as SQL functions any application calls inside its own
  transaction, with five database roles enforced by grants (docs/sql-protocol.md,
  docs/storage-boundary.md). Paperclip already commits a person's answer with the requeue of the
  waiting task, but only in its own code. The roles separate services, not people.
- TLA+ models of the lease and wait protocols (specs/).

**Nearest in the four:**

- Symphony: a durable outbox under leases; decision cards that unblock a waiting task. No stored
  step results.
- T3 Code: checkpointed workflow steps, sleeps, signals kept when sent before their wait, child
  runs, a Needs you queue; SQLite.
- Orkas: scheduled automations.
- Paperclip: a fenced pull queue for workers on any host; an ask and an answer that release and
  requeue a task in PostgreSQL transactions; restart recovery. No stored step results found.

**What taking it would mean.** The crates would be a dependency, not code to copy. They bring sqlx,
a tokio runtime in any board process that runs workers (the board's client uses the standard library
only), a second pool, one session connection per process for LISTEN, a schema name that cannot
change, and a migration ledger forced to sqlx's default table. An agent run lasts far longer than
its handlers, so lease renewal or step splitting would need design. Its only load figures are laptop
runs it marks as no capacity claim. The SQL protocol and the version rule can be taken as a design,
read beside Paperclip's headless queue.

**Verdict: read for ideas.**

### lithoscomputer/petri — read for ideas

Read at `7123f72` (2026-11-23) from a shallow clone; 16 commits in the four weeks before, mostly
housekeeping. Licence: MIT OR Apache-2.0.

**What it is.** A workflow engine in Rust, a library and a `petri` CLI, with no server, database or
UI. It turns a YAML file, a subset of GitHub Actions or a Graphviz DOT graph into one graph, run
step by step in sandboxes (host, Docker or Daytona). Agents are steps: its own agent loop over model
APIs, or Claude Code and Gemini CLI over ACP; whether Codex works over ACP is not confirmed. It is
the engine under fabro-sh/fabro: Fabro's own Cargo.toml names seven Petri packages, and Petri's
crates/fabro/HANDOFF.md says Fabro owns the database, UI, API and Git checkpoints. About 95,000
lines of non-test Rust; pre-1.0 and not on crates.io.

**What it adds that none of the four has:**

- A pipeline graph checked before it runs: stable error codes for unbounded loops, joins that cannot
  be satisfied, bad expansion regions and unknown step kinds, lints, and admission passes that pin
  each model step to the host's catalogue (crates/core/ir/src/validate.rs). T3 Code's workflows are
  code with no such check.
- A written store contract of five methods (ordered append, idempotent retry at a taken sequence
  number, a writer lease ended by the owner's liveness, content-addressed blobs) that a PostgreSQL
  backend could implement, and a replay check that regenerates the run log from outside events and
  requires it byte for byte (crates/core/store/src/lib.rs, crates/core/engine/src/replay.rs). A Lean
  4 model covers part of the core, not all of it.

**Nearest in the four:**

- Symphony: A fixed transition table enforced by database triggers; no general graph of steps.
- T3 Code: Durable workflow runs replayed after restart, forks of a thread, questions under Needs
  you, per-step permission modes under a ceiling.
- Orkas: A run board with waits between rows.
- Paperclip: Admission checks before a wake; native runs checkpointed in PostgreSQL.

**What taking it would mean.** The core crates could be linked into a Rust server on tokio, with a
PostgreSQL store written to its contract. Its per-stage permission levels reach only its own agent
loop: a Claude Code stage runs at full permission, its permission prompts are answered allow_always
unless a hook decides, and each node starts a fresh Claude Code session. Tokens and cost are counted
per node; Claude Code over ACP reports none. Its persisted formats change version and refuse old
runs, and its build tracks branch main of two sibling repositories. The product layer a person would
use is Fabro's, not Petri's.

**Verdict: read for ideas.** The pipeline check and the store contract are worth taking as
specifications; the engine has no board, people, named agents or interface.

### boriken-dev/coqui-acp — read for ideas

Read at `4cd4578` (2026-12-03); 521 commits in the four weeks before. Licence: MPL-2.0;
contributions go under a CLA that lets the maintainer relicense.

**What it is.** Thirteen Rust library crates on the ACP SDK, with Dart and JavaScript bindings. It
runs no process of its own: every crate is unpublished (0.0.0-alpha.0) and has no binary, and the
commands its crate READMEs name are Cargo examples. It serves Claude Code (stream-json), Codex
(app-server) and Pi (RPC mode) as ACP agents and wraps Grok, Antigravity and OpenCode. Every
permission request is refused until the host gives a decider. It keeps no tasks, decisions, roles,
people or memory. About 100,700 lines of non-test Rust; created 2026-11-01.

**What it adds that none of the four has:**

- When a usage limit ends a turn, a pool picks another account, model or harness on its own and
  cleans the limit's words, failed endings and open tool calls from the carried history
  (crates/coqui-acp-pool/src/switchboard.rs, clean.rs). The export and import are the host's
  Starter, which no crate implements outside tests. enderfga/claw-orchestrator, in this family, also
  moves a session at a usage limit; the cleaning was not compared with it.
- A harness-neutral, versioned session history file (JSONL, SHA-256 digest, redaction count, test
  vectors), with import and export for Claude Code, Codex, Pi and OpenCode and a recorder for any
  ACP agent (docs/session-history.md, crates/coqui-acp-history/src/record.rs).
- Claude Code and Pi translated into ACP in Rust, with recorded fixtures that fail when a harness's
  arguments change (crates/coqui-acp-claude/tests/argv.rs).
- Narrow: a no-I/O hub serving one session to many clients, with replay and one prompt queue, used
  only by its own tests (crates/coqui-acp-hub/src/hub.rs); Paperclip already closes a harness's
  permission card for all on the first answer.

**Nearest in the four:**

- Symphony: Claude Code, Codex or Pi in a terminal; a conversation restored by id.
- T3 Code: ACP providers; a person's provider switch with a history handoff; resume at a usage
  reset; secret prompts kept out of the transcript.
- Orkas: ACP sessions; credentials rotated before output starts.
- Paperclip: a Rust runner that starts codex app-server and a Node sidecar for Claude and Pi; a
  24,000-byte history handoff; permission cards; a cost ledger.

**What taking it would mean.** Only the hub stands alone (serde_json). The pool, the history crate
and the translators pull guatiao and agentic-host, unpublished crates of the same organisation
pinned by git revision, so following upstream means three repositories. Off by default: warm
processes, the secret and history features, and the hub's host policy (it allows everything until
given one). The network bridge is in another repository, not read. Nothing was built or run.

**Verdict: read for ideas.**

### localtaskrepo/harnessmux — read for ideas

Read at `0ebfa3e` (2026-11-30), with its whole history: 55 commits, all in the four weeks before.
Licence: MIT.

**What it is.** A Rust library and CLI (version 0.5.0 on crates.io) on the agent-client-protocol
crate that drives coding-agent CLIs as named sessions behind one API. One owner process per session
holds the ACP connection, a prompt queue, a JSONL event log and a Unix socket; a session resumes
after a crash through ACP session/resume, then session/load. agents.toml lists 11 agents: Claude
Code, Codex, Copilot and T3 Code have been run live, the other seven are configured from their docs.
T3 Code threads go through T3's CLI and MCP server, not ACP; that backend is about a third of the
code. No database, server, UI or worktrees. About 7,400 lines of non-test Rust; created 2026-11-13.

**What it adds that none of the four has:**

- A rule layer on each harness permission request, applied before the policy: commands denied as a
  shell parses them (through &&, pipes, sh -c, env, sudo), tools allowed or denied by name or
  prefix, writes confined to the session's roots; each answer is logged with what decided it
  (src/rules.rs, src/backend/acp.rs). Its README calls command rules best-effort: only a harness's
  own sandbox enforces.
- The per-harness mapping of permission level, effort and model kept in a TOML table that a user
  file overrides key by key or extends with any ACP command, so a renamed option needs no build
  (agents.toml). Orkas and T3 Code map a permission mode in code.

**Nearest in the four:**

- Symphony: Claude Code, Codex or Pi started in terminals with fixed flags.
- T3 Code: provider sessions in TypeScript; a mode per thread capped by policy; recorded provider
  sessions replayed in tests.
- Orkas: a model, thinking level and permission policy per named CLI agent; a command deny-list for
  its own agents only.
- Paperclip: a Rust native runner, unpublished, with a pinned table of harness profiles, typed
  provider failures with a retry time, a versioned event protocol and replay fixtures.

**What taking it would mean.** The crate is self-contained and published, and localtaskrepo/lotar
links it; src/rules.rs (about 560 lines with tests, serde_json only) lifts on its own. Against it:
three weeks old, one maintainer, a breaking API change in each minor release; seven of eleven agents
never run live; sessions are owned by processes and sockets on one machine; its T3 backend signs in
with a full-access grant whose 30-day token sits in a local file. Off by default: every rule, write
confinement and the ask policy (the default answers prompts itself). Its README names codex-acp
2.7.0 where agents.toml pins 2.6.0.

**Verdict: read for ideas.**

### unka-malloc/adapters-for-all-agents — read for ideas

Read at `0a7ffb0` (2026-11-11); 14 commits in the four weeks before, none since. Licence:
Apache-2.0.

**What it is.** A Rust library (crate a4aa 0.5.1) with 17 per-agent descriptor crates and one
binary, `a4aa serve`, a JSON-RPC sidecar on stdio for hosts in other languages that exposes sessions
only. Four lanes drive agents: ACP, Codex's app-server JSON-RPC, a CLI or PTY (Claude Code's
stream-json print mode), and an agent's own server. Each agent crate holds constant data: where its
configuration goes, how to launch and resume it, where it writes token usage, and a dated capability
table. It keeps no tasks, decisions, people, cost or memory. About 21,100 lines of non-test Rust;
created 2026-10-31. Hook installation, conversation-store operators and usage normalisation are
three sibling crates of the organisation, not read.

**What it adds that none of the four has:**

- One declaration of a named agent's rules, commands, subagents and permissions (with skills and MCP
  servers) planned as each harness's own files, with a native, adapted or unsupported verdict per
  item, and a subagent whose sandbox a harness cannot enforce left out (src/mechanisms.rs,
  src/dialect.rs). The code does less than its README: the crate plans the files and the host writes
  them; permissions reach 3 of the 17 harnesses (Claude, Cursor, Devin) and MCP configuration 9,
  both copied as given rather than translated; some fields drop while the item still reads native;
  for Codex both are reported unsupported.

**Nearest in the four:**

- Symphony: init writes its own skills, Claude links and Claude and Codex allow rules, with no loss
  report.
- T3 Code: about 70 capability flags per adapter; an appended prompt, MCP servers and skills per
  project or thread.
- Orkas: Claude Code, Codex and ACP sessions; a person decides CLI permission requests.
- Paperclip: one named agent's instructions and skills delivered in each harness's own form for 12
  harnesses; tokens and cost captured from each adapter.

**What taking it would mean.** The two files, about 1,000 lines on serde and the hook types, could
be read as a starting format for a named agent's portable definition; translation of permissions and
MCP and a loss report per field would have to be written. The session lanes repeat what all four do,
and the Codex lane answers every app-server request, approvals included, with method-not-found, so a
Codex session cannot put a decision in front of a person. Its README calls the capability dates a
freshness gate enforced by release tooling; the code only checks that each date parses, and the
tables predate the last two releases. Off by default: the inherited host environment, permission
presets and unattended permission answers.

**Verdict: read for ideas,** limited to src/mechanisms.rs and src/dialect.rs.

### vercel/ai — read for ideas

Read at `52a423f` (2026-12-02) from a clone of its newest commit only (10,406 files); 428 commits in
the four weeks before, by the GitHub API. Licence: Apache-2.0 (LICENSE; one vendored folder is ISC;
GitHub reports NOASSERTION).

**What it is.** The AI SDK, TypeScript packages on npm for model calls, agents and web UIs. It runs
no process of its own. Its experimental harness layer is a versioned adapter interface, HarnessV1,
with HarnessAgent around it. Claude Code, Codex (app-server), OpenCode, Deep Agents and any ACP
agent (Cursor, GitHub Copilot and Grok Build are built on it) run through a Node bridge inside the
sandbox; Pi, Cline and fx run on the host and act on the sandbox. It ships Vercel Sandbox and an
in-process bash. It keeps no tasks, decisions, people, cost totals or memory, only per-turn usage
and a resume payload the host stores. About 70,000 of its 420,000 non-test lines are the harness
packages.

**What it adds that none of the four has:**

- Credential brokering: the adapter puts a random placeholder in the sandbox environment and
  registers a request transformation, so the sandbox swaps in the real Authorization header on
  requests to the provider host and the key never enters the sandbox
  (packages/harness/src/utils/sandbox-credential-brokering.ts). The swap is not open code: Vercel's
  hosted sandbox applies the header rules, and a sandbox without request transformations gets the
  real key with a warning. Paperclip's proxies cover only hosted-trial inference and opt-in Claude
  egress.
- An API shape: a host-called doSuspendTurn that stops reading a turn at a cursor while the bridge
  keeps it running, and doContinueTurn (packages/harness/src/v1/harness-v1-session.ts). Paperclip's
  runner already keeps turns alive and replays events from an outbox.

**Nearest in the four:**

- Symphony: Claude Code, Codex or Pi per launch in local terminals; no sandbox.
- T3 Code: a capability contract per provider; ACP and registry agents; secrets per instance.
- Orkas: Claude Code and Codex sessions; sandbox-exec for shell commands only.
- Paperclip: an adapter contract; sandbox providers with custom images; harness sign-in copied into
  sandboxes.

**What taking it would mean.** A TypeScript host could take the packages as npm dependencies, with
the AI SDK core under them; the Rust server only through a Node sidecar. Off by default: harness
approvals (the default mode is allow-all, which runs Claude Code with permissions bypassed); Codex
runs only with approvals off and full access. No adapter implements reading history. Its docs and
code differ on what some adapters support. Third-party sandbox packages on npm were not read. A
skill in the tree (skills/update-harness-dependencies) moves each harness's SDK pins to the newest
version behind a minimum release age, which bears on following upstream.

**Verdict: read for ideas.**

### earendil-works/absurd — skip

Read at `eb36273` (2026-11-08), six commits in the four weeks before. Licence: Apache-2.0.

**What it is.** A durable-execution engine kept in PostgreSQL as stored functions in one SQL file
(spawn, claim, complete, fail, checkpoint, await and emit events, cancel), with thin SDKs in
TypeScript, Python and Go, a Python CLI and a Go dashboard. It runs no process of its own and is not
an agent orchestrator. About 20,000 lines; the schema is pre-1.0.

**What it adds that none of the four has:**

- Durable steps inside PostgreSQL with no other service; a Rust server could call the functions by
  SQL; the reported external Centaur crate and version lack a preserved pinned receipt here
  (sql/absurd.sql).
- A checkpoint per model message inside one agent turn, so a retried run continues mid-turn
  (docs/patterns/pi-ai-agent.md).
- Write-once events: the first payload for a name wins, so a wake-up cannot be overwritten
  (sql/absurd.sql).

**Nearest in the four:**

- Symphony: Leased, retried delivery in its own PostgreSQL; a task blocked on a decision resumes
  when the owner decides.
- T3 Code: A durable workflow engine with checkpointed steps, retries, child runs and questions to
  the person, in process over SQLite.
- Orkas: JSONL sessions reloaded to continue.
- Paperclip: Pull queues with fenced leases; native runs checkpointed per turn in PostgreSQL.

**What taking it would mean.** sql/absurd.sql could be applied in its own schema and driven from
Rust, but it would duplicate the Symphony's own leases and recovery unless it replaced them.

**Verdict: skip.** Set against the four, most of what it does is already there. It is the reference
to take out if T3 Code's SQLite workflow engine has to move onto the shared PostgreSQL, which is a
question for the fusion, not one the owner asked.

## Known from the README

The 91 projects of this family known from repository facts and their README only. A verdict here is
a lead, never a finding, and what a row says a project does is what its README says.

### Worth a look or a watch

| Repository | Licence, language, stars, activity dates | What its README says it does | What it might add | Verdict |
|---|---|---|---|---|
| agent-field/agentfield | Apache-2.0; Go; 2,680 stars; pushed 2026-11-27 | Its README says it is a control plane that runs agents written in Python, Go or TypeScript as API endpoints, queuing, retrying and tracing them. | Its README says each agent gets its own key pair (a W3C DID with Ed25519 keys) and each execution a signed record that can be checked offline. | **README worth a look**: For named agents with their own permissions, its per-agent key pair and signed receipt of each run is an idea none of the four has (Paperclip ties a run to a JWT and an audit header, not a signed record a third party can verify); its harness dispatch and cost cap are already in Paperclip's adapters and budgets. |
| agentclientprotocol/registry | Apache-2.0; not reported; 484 stars; pushed 2026-12-02 | Its README says it is the registry of agents that implement the Agent Client Protocol, with their launch commands, kept by the protocol's organization. | A maintained list of ACP agents and how to launch them, which a server could read instead of hand-written launch profiles. | **README worth a look**: for direct support of several harnesses, a list the protocol's organization keeps would let the fused server offer new ACP harnesses without writing a launch profile for each; whether any of the four reads it is not confirmed |
| agentclientprotocol/rust-sdk | Apache-2.0; Rust; 254 stars; pushed 2026-12-01 | Its README says it is the official Rust SDK for ACP: client, agent and proxy crates, HTTP, SSE and WebSocket transport, an MCP integration, a conductor that chains proxies, and a trace viewer. | ACP in the Symphony's language, over stdio, HTTP or WebSocket, and proxies that change what passes between a client and an agent, by its README. | **README worth a look**: for several harnesses on one backend, these crates would let the Rust server speak ACP to harnesses itself, where T3 Code, Orkas and Paperclip run ACP from TypeScript; it is a protocol library, not an orchestrator, and localtaskrepo/harnessmux is built on it |
| amap-ml/longhorizon-harness | MIT; Python; 1,909 stars; pushed 2026-12-01 | Its README says it keeps Claude Code, Codex, OpenCode or DeepSeek Harness working on one goal for many hours through manager, executor and auditor roles, with a browser workbench that asks a person at gates. | Its README says an auditor inspects the real files, UI, logs and tests after each bounded step, only accepted steps become checkpointed progress, and each role has its own harness and model. | **README worth a look**: For agents used by role over several harnesses, its one idea is an audit after every bounded step, where the Symphony reviews and assesses once per task, Paperclip refuses a move to review without a review path and Orkas has a person approve a to-do in review; none of the four has an auditor role that checks each round before it counts as progress. The rest (desktop computer use, research benchmarks, macOS the only tested platform, version 0.1.8) does not reach the other needs. |
| awakenworks/awaken | Apache-2.0; Rust; 102 stars; pushed 2026-12-01 | Its README says it is a Rust runtime and local console that publishes agents and runs persistent sessions, served to applications over Managed Agents, AI SDK, AG-UI, A2A and MCP interfaces, with execution native, over ACP or remote A2A. | Its README says tools can be set to allow, deny or wait for a person, and committed session history survives reconnects and restarts. | **README worth a look**: for one backend serving several harnesses, its README describes one Rust process that serves agent sessions to several client protocols at once over ACP execution, which none of the four exposes; the approval setting per tool is what the four already have |
| bichengwang/multi-agents | MIT; Python; 202 stars; pushed 2026-12-02 | Its README says it runs teams of Claude Code and Codex workers (solo, coder and reviewer, best of several, planner with workers) in separate git worktrees and returns one patch, recording tokens, cost and seconds per call by role. | Its README says a benchmark runs each team shape against one agent on the same tasks and reports resolve rate, paired wins and losses and cost per resolved task. | **README worth a look**: For agents used by role and cost per task, the Symphony and Paperclip already count tokens and cost per task, and the Symphony's experiments compare a trial model for a role or trial brief lines against a control arm on cost, sent-back and lead time, but no arm there can drop a role; this benchmark compares team shapes (solo, coder and reviewer, best of several, planner and workers) against one agent on the same tasks, and its README's own pilot is the answer to read: the teams' gain was not significant and the reviewer approved 47 of 48 final patches. |
| conductor-oss/conductor | Apache-2.0; Java; 32,534 stars; pushed 2026-12-02 | Its README says it is a Java durable-execution server for microservices and AI agents, with workflows kept as versioned JSON graphs. | Its README says a generated workflow definition can be validated before it starts and running executions stay on the version they started on. | **README worth a look**: For shared pipelines, its idea of a machine-readable graph checked before it runs (plan, validate approved capabilities, bounded fan-out or human approval) differs from T3 Code's workflows, which are TypeScript files with no such check; the engine itself is a Java server and would be a second runtime. |
| ctrlaltship/acpee | MIT; Rust; 0 stars; pushed 2026-12-02 | Its README says it is a Rust binary that serves MCP to an orchestrating agent and drives Claude Code, Codex, Gemini CLI, Grok and Antigravity over ACP, with a supervisor on SQLite that survives client restarts. | Its README says each worker gets an MCP endpoint to ask its coordinator a question mid-turn and must return output that passes a schema, in builder and reviewer pipelines in git worktrees. | **README worth a look**: for agents used by role over several harnesses, a worker that asks its coordinator mid-turn and returns schema-checked output is a narrower channel than the Symphony's messages between agents and its questions to the owner; it is one Rust binary with its own SQLite store |
| demondamon/agenticx | Apache-2.0; Python; 1,328 stars; pushed 2026-12-02 | Its README says it is a Python agent SDK, CLI and studio server with an Electron desktop app, a meta-agent dispatcher, memory and a Claude Code bridge. | Its README says memory is split into core, episodic and semantic layers with decay, and skills distilled from past sessions carry usage stats and a deprecation step. | **README worth a look**: For the memory need, Orkas keeps flat tiers that never age and Orkas and Paperclip rewrite skills in background reviews, while its README describes episodic memory with decay and a skill lifecycle with a quality gate, usage stats and deprecation, which is one idea to read in its docs. |
| escapeboy/agent-fleet-o | AGPL-3.0; PHP; 84 stars; pushed 2026-12-03 | Its README says it is FleetQ, a self-hosted PHP and Laravel platform with agents, crews, visual DAG workflows, approvals, a credit ledger and an MCP server, which can use Claude Code and Codex as local backends. | Its README says workflow templates are executable DAGs with human-task form nodes, compensation nodes and sub-workflows, run by projects on a schedule. | **README worth a look**: For shared pipelines, Paperclip describes a case's phases only in prose and a Mermaid diagram, while its README describes reusable DAG templates with eight node types that projects run on a schedule. Its approvals, budgets, tenants and agent-evolution proposals repeat what Paperclip already has, and it is a separate PHP backend. |
| evermind-ai/raven | Apache-2.0; Python; 6,398 stars; pushed 2026-12-02 | Its README says it is a host agent that plans a task as a graph across its own agents and 17 third-party agent presets over ACP, a CLI or an OpenAI-compatible API, with a web UI, a task board and memory from the company's EverOS. | Its README says a curator rewrites one agent's memory, planning, tool and action modules round after round and installs a change only after a check passes. | **README worth a look**: For dreaming tasks and named agents, Orkas already has agents rewrite their notes and skills from their activity with no check and no approval, and the Symphony's dreams file changes to skills and rules as tasks that land by review; Raven's curator instead replaces one agent's own memory, planning, tool and action code and installs a change only after a check passes, which is the idea worth reading. Its one-run timeline of every agent's steps is near Paperclip's work timeline of lanes per agent, its task board with a Needs you column is near the Symphony's, its memory depends on EverOS, and its README calls the curator experimental. |
| kagent-dev/kagent | Apache-2.0; Go; 4,616 stars; pushed 2026-12-02 | Its README says it is a Kubernetes framework for agents as custom resources: an Agent joins a system prompt, tools, sub-agents and a model; an AgentTemplate shares that behaviour across agents; a Harness picks the runtime (its own ADK, Codex, Claude or a custom one). | Its README says shared templates above named agents, a harness chosen per agent, and sessions that can be suspended, resumed, checkpointed and forked. | **README worth a look**: for named agents whose instructions are shared and that run on several harnesses, an AgentTemplate above agents with the harness as a separate choice is the idea to read; it is aimed at cloud operations, with no task board or cost per task in its README |
| language-operator/language-operator | MIT; Go; 6 stars; pushed 2026-10-16 | Its README says it is a Kubernetes operator whose resources run an agent as an Argo Workflow or CronWorkflow on a chosen runtime: Claude Code, OpenClaw, OpenCode, Kilo, Qwen Code, Cursor CLI, Goose or DeepAgents. | Its README says one manifest format runs eight harness CLIs on a schedule or always on, with a persona resource kept apart from the runtime. | **README worth a look**: for several harnesses on cloud infrastructure, a persona declared apart from the harness that runs it, as cluster resources, is the idea to read; Paperclip's environment drivers place runs on Kubernetes through its own adapters; Codex is not among the runtimes its README names |
| masonlee39/orchvia | MIT; TypeScript; 18 stars; pushed 2026-10-03 | Its README says it is a local engine with TypeScript and Python SDKs that runs Claude Code and Codex as long-lived sessions, storing tasks, messages, approvals and token usage in SQLite before anything runs. | Its README says work whose outcome is unknown after a crash waits for a person instead of being retried, and a result counts as done only when a person or a registered check accepts it. | **README worth a look**: for the queue of decisions, sending work whose outcome is unknown after a crash to a person instead of retrying it is an idea the comparison did not find in the four (Paperclip and T3 Code recover runs after a restart); the engine is a second store in SQLite |
| Masterplanner25/aindy-runtime | MIT; Python; 2 stars; pushed 2026-12-02 | Its README says it is a self-hosted execution layer for agents and workflows on the user's own database: runs can suspend, survive a restart and resume; an approval mints a signed, scoped capability token for that run; and every run records the memory it used and produced. | Its README says memory is joined to execution: each run carries the memory it read and wrote, which is scored and fed into the next decision. It also describes approval as a capability token, undo of recorded effects, a Docker sandbox and an operator dashboard. | **README worth a look**: For the memory layer and the record of decisions, its README describes memory joined to each run (what a run read and wrote, scored for the next decision) and an approval that mints a scoped capability token for that run, so a decision would bound what the run it approves may do; whether any of the four scopes an approval this way was not checked. It is a general runtime that runs its own agents, not an orchestrator of coding harnesses, so the README is the place to judge the two ideas. |
| Parcha-ai/agentrun | Apache-2.0; JavaScript; 1,324 stars; pushed 2026-12-03 | Its README says it is an open-source platform that adds learning between runs, durable execution and a control plane on top of an agent harness (Claude Code, Codex, OpenCode or pi), running on a laptop, in one container or as a server with runners. A company publishes it, with a hosted cloud beside it. | Its README says that after each run an agent keeps a note, a skill or a workflow for next time, and that runs are durable across a restart, with approvals, spend caps and cost per run. | **README worth a look**: For dreaming tasks and lessons, its README says an agent keeps a note, a skill or a workflow after each run, as a layer over Claude Code and Codex; the Symphony's dreams instead file changes to skills and rules as tasks that land by review, and Orkas has agents rewrite their notes from activity. For cost per task, its README claims spend caps and cost per run, which Paperclip's cost ledger and budgets already have. It is a platform for agent jobs in general, not for teams of coding agents on a board. |
| statewright/statewright | Saved extracts identify FSL-1.1-ALv2 in plugins/LICENSE.md and crates/mcp-gateway/LICENSE.md. The self-hosted/ui/LICENSE file is headed Apache License, Version 2.0.; JavaScript; 512 stars; pushed 2026-11-25 | Its README says it defines agent work as a state machine whose states each allow their own tools, commands, edit limits and model, enforced through native hooks in Claude Code, Codex, OpenCode, Cursor, Pi and OMX. | Its README says permissions change with the phase of one session, with guarded transitions and approval gates that carry an evidence packet a reviewer reads in a browser. | **README worth a look**: For pipelines and agents with their own permissions, T3 Code sets a permission mode per thread, Paperclip keeps allowed tools per agent and ordered tool-call rules matched by agent, project, routine or issue, and the Symphony's workflow phases move tasks on the board without limiting tools, so a tool policy that changes with the phase inside one session is the idea to learn; the plugins and gateway that enforce it are FSL-1.1-ALv2, not an open-source licence until 2029, and the managed service has plan limits. |
| sublang-ai/cligent | Apache-2.0; TypeScript; 57 stars; pushed 2026-11-26 | Its README says it is a TypeScript SDK that wraps Claude Code, Codex, Gemini CLI, Kimi Code and OpenCode behind one adapter interface and one event stream. | Its README says it publishes which version of each harness it supports and refuses an unsupported one before a call, naming the repair. | **README worth a look**: for following upstream harnesses, a published version policy for each harness, checked before a call, is an idea none of the four has as far as the comparison went (Orkas reads each CLI's flags at run time but states no supported versions); the SDK itself is TypeScript |
| thinkflowlab/agentdescent | MIT; Python; 218 stars; pushed 2026-12-02 | Its README says it is a Python library, CLI and MCP server that evolves prompts, skill libraries, agent folders and plugins against a person's own examples, usable from inside Claude Code, Codex, OpenCode, DeepSeek Harness or Grok Bot. | Its README says parallel workers propose edits, one aggregator merges them into a git-backed ledger, a held-out gate decides what is kept, nothing is written back until apply, and a plan prices a run before it starts. | **README worth a look**: for dreaming tasks that review past work, a held-out gate over skill libraries and agent folders, priced before it runs and applied only on request, works on files the Symphony's dreams also change, from inside Claude Code or Codex; the Symphony tests changes on live tasks against a control arm, not on held-out examples |
| windmill-labs/windmill | Mixed: AGPL-3.0 for backend and frontend, Apache-2.0 for API clients and OpenAPI spec, proprietary enterprise code; its Community Edition images and binaries also hold non-public code (GitHub reports NOASSERTION); Rust; 18,821 stars; pushed 2026-12-02 | Its README says it is a self-hosted platform that turns scripts into flows, apps and agents, run by Rust workers pulling jobs from a PostgreSQL queue. | Its README says each step of a flow is a job with its own logs, taken by Rust workers from a PostgreSQL queue by tag, on the stack the Symphony uses. | **README worth a look**: For pipelines shared by projects on one backend, the durable workflows of T3 Code run on its own TypeScript server; its README describes stateless Rust API servers and workers on a PostgreSQL job queue, the stack the Symphony already has, so the idea to read is how steps become queued jobs, not its approval or review features. It runs scripts, not Claude Code or Codex sessions. |
| broskees/agent-runtime-interface | MIT; TypeScript; 1 stars; pushed 2026-11-30 | Its README says it is a TypeScript runtime contract with drivers for Claude (Agent SDK), Codex, Cursor, OpenCode, Pi, Grok and others, a generic ACP driver, a conformance kit and a JSON Schema for clients in other languages. | A conformance kit and a language-neutral schema for harness drivers, by its README. | **watch**: for several harnesses, its conformance kit and schema would let a Rust server test its own harness drivers against one contract, which none of the four publishes; its README says the package is not published yet and its name is a working name |
| deepseek-ai/deepseek-harness | MIT; TypeScript; 290,212 stars; pushed 2026-11-28 | Its README says it is DeepSeek's agent harness, where everything is a plugin, with a web UI and a desktop app; a developer preview with breaking changes announced. | One more harness with its own plugin model, on which several orchestration projects in the survey build. | **watch**: for direct support of several harnesses it is a harness none of the four lists, and whether it speaks ACP is not confirmed; its README calls it a developer preview with breaking changes |
| nanocodexyz/harnesslang | MIT OR Apache-2.0 (LICENSE-MIT, LICENSE-APACHE; GitHub reports Apache-2.0); Rust; 25 stars; pushed 2026-11-29 | Its README says it is a language and Rust compiler for agent harnesses that checks a program's tools, effects, state and turn loop against a target (a file, SQLite, PostgreSQL with lease fencing and others). | Its README says an external effect whose result is unknown after a crash is never sent again, lowered to a fenced PostgreSQL transaction. | **watch**: for durable agent runs on one backend, a result type for effects whose outcome is unknown after a crash bears on runs that must not repeat a push or a merge; it is a new language with its own harness, early by its README |
| openJiuwen-ai/jiuwenswarm | Apache-2.0; Python; 8,527 stars; pushed 2026-12-03 | Its README says it is a Python and TypeScript multi-agent system with a desktop app, a CLI and a skills hub, running its own agents. Hosted on GitHub and on AtomGit as openJiuwen/jiuwenswarm with the same HEAD; which copy is primary is not confirmed. | Its README says a leader splits a task and assembles teams across processes and machines, deterministic multi-stage workflows have human steps and a team token budget, and skills revise themselves on error signals. | **watch**: For pipelines and token counting, its README claims deterministic workflows with human steps and a token budget per team, and for dreaming, skills that revise themselves on error signals; but it runs its own agents, not Claude Code or Codex, so it adds to none of the harness, board or decision needs. |
| sympozium-ai/sympozium | MIT; Go; 676 stars; pushed 2026-11-27 | Its README says it is a coordination layer for multi-agent systems on Kubernetes where every policy is a custom resource and agents run in microVMs. | Its README says memory is shared between agents under trust groups, with per-persona access control and time decay. | **watch**: For running on cloud infrastructure and for memory shared between named agents, its policy-as-resource model and per-agent memory access with decay go further than Orkas's four memory tiers, but its README says the APIs will change and the harness adapter is experimental. |
| tinyhumansai/openhuman | GPL-3.0; Rust; 42,995 stars; pushed 2026-12-01 | Its README says it is an early-beta agent harness shipped as a desktop app and a Rust library, holding many agents in one process. | Its README says a Rust program can call its agents as a library, with per-call cost and token usage and replayable run journals. | **watch**: For harness support it is a harness a Rust server could call as a library instead of a subprocess, which none of the four does, but its README calls it an early beta and it carries GPL-3.0. |

### Skipped

| Repository | Licence, language, stars, activity dates | What its README says it does | Why it is skipped |
|---|---|---|---|
| aaif-goose/goose | Apache-2.0; Rust; 57,241 stars; pushed 2026-12-02 | Its README says it is a set of alpha Rust components for agents and goose, an agent built on them, used from a desktop app, a CLI or as an ACP backend. | For harness support goose is reached over ACP, which Orkas's ACP client already speaks for other CLIs, and oi-kit is an agent loop the product does not need to write because it drives existing harnesses. |
| ag2ai/ag2 | Apache-2.0; Python; 5,099 stars; pushed 2026-12-02 | Its README says it is a framework for building agents and their cooperation (formerly AutoGen). | For agents by role it builds conversations between prompted model calls in Python, with nothing for a board, decisions or harnesses such as Claude Code and Codex. |
| agentjido/jido | Apache-2.0; Elixir; 1,932 stars; pushed 2026-12-03 | Its README says it is an Elixir library for agents built from actions, signals and flows, in a V3 beta that merges four packages into one application. | It is a library for writing agents in Elixir, not a way to run Claude Code, Codex or other harnesses, so it adds nothing to named agents or shared pipelines for coding agents. |
| agentscope-ai/agentscope | Apache-2.0; Python; 37,045 stars; pushed 2026-12-02 | Its README says it is a Python agent framework with a leader-delegates team pipeline, experimental SOPs and realtime voice agents. | For agents by role and pipelines its team pipeline and SOPs run model calls inside a Python framework, which does not drive Claude Code or Codex or add a piece to the board or decision queue. |
| ainsel-project/ainsel | Apache-2.0; Go; 6 stars; pushed 2026-12-03 | Its README says it is a Kubernetes agent orchestrator in Go where forge webhooks, cron or chat wake persona agents that act back on the source, with per-invocation token spend and budgets. | for named agents woken by events and cost per invocation, Paperclip already wakes agents from events and keeps budgets, and its agents run its own runtime, not Claude Code or Codex, as far as its README says |
| allvegetable/acp-bridge | MIT; TypeScript; 37 stars; pushed 2026-10-20 | Its README says it is a daemon that puts OpenCode, Codex CLI, Claude CLI and Gemini CLI behind an HTTP API over ACP, with multi-agent task graphs and permission answers. | for several harnesses the four already drive these CLIs (Paperclip and Orkas over ACP), and its task graphs are a narrower form of the pipelines T3 Code's workflows run |
| apowerb/apowerb | Apache-2.0 (its README says some enterprise modules are sold separately); Python; 151 stars; pushed 2026-12-02 | Its README says it is a self-hosted FastAPI platform on Google ADK and LiteLLM where business agents are defined in a web UI and run on schedules or e-mail triggers. | Its per-user monthly token quota and per-call token table are a narrower form of the per-run cost ledger and budgets Paperclip has, and it runs its own model loop, not coding-agent harnesses. |
| autumn-foundation/autumn-harvest | MIT OR Apache-2.0 (LICENSE-MIT, LICENSE-APACHE; GitHub reports Apache-2.0); Rust; 3 stars; pushed 2026-12-03 | Its README says it is a Rust durable workflow engine on PostgreSQL alone: event-sourced workflows with activities, signals, timers, child workflows and DAG scheduling, a management API and a dashboard. | for pipelines on one backend it serves the need dbos-inc/dbos-transact-rust and kludex/pgtask, both read in code, already show can be met in Rust on PostgreSQL; its comparison and safety report are its own words, not checked |
| bytedance/deer-flow | MIT; Python; 86,058 stars; pushed 2026-12-02 | Its README says it is a super agent harness on LangGraph with sub-agents, long-term memory, sandboxes, skills, projects and chat channels. | For named agents with memory and projects it is one more personal agent app of the kind Orkas already is, built on its own Python harness rather than driving Claude Code or Codex. |
| camel-ai/camel | Apache-2.0; Python; 18,088 stars; pushed 2026-11-30 | Its README says it is a research framework for multi-agent systems that evolve by generating data and interacting with environments. | It is aimed at research on multi-agent systems (data generation, simulation, reinforcement learning), which none of the owner's needs asks for. |
| camel-ai/owl | Apache-2.0 (licenses/LICENSE; GitHub detects none); Python; 20,197 stars; pushed 2026-11-30 | Its README says it is a research multi-agent framework on CAMEL for general task automation, tuned for the GAIA benchmark. | Its role-playing agent workforce targets benchmark tasks with its own toolkits and gives no board, decision record, harness support or per-task cost toward the owner's needs; the newest dated entry in its README news is from September 2025. |
| china-qijizhifeng/agentic-harness-engineering | MIT; Python; 992 stars; pushed 2026-10-30 | Its README says it is a research loop that evolves the prompts, tools, skills, sub-agents and memory around a fixed model, on its own NexAU harness in E2B sandboxes, against a benchmark. | For dreaming tasks that review past work, the Symphony already files a dream task on a count of closed tasks that files each finding as a task and opens an experiment for a finding only a trial can settle, and its experiments put tasks on trial and control arms and keep or end a change by a sequential test on cost, sent-back or lead time, so a change to instructions checked by figures and dropped when it loses is already there; Orkas also rewrites agents' notes and skills from their activity. What AHE does beyond that, attributing each edit's predicted effect to tasks that flip on the next run, needs a fixed benchmark run again each round, and it runs on its own NexAU harness in E2B sandboxes, not on Claude Code or Codex; part of its Agent Debugger is not open source. |
| cognipeer/agent-sdk | MIT; TypeScript; 7 stars; pushed 2026-11-24 | Its README says it is a TypeScript agent loop library with planning to-dos, sub-agents, tool approval pauses, history summarisation and JSON tracing. | Its tool approval pause and ask-user question live inside one in-process agent loop, while the four already hold approvals and questions across harnesses (Paperclip's confirmation cards, Orkas's cards that wait for a click), so it adds nothing to the decision queue. |
| colliery-io/cloacina | Apache-2.0; Rust; 11 stars; pushed 2026-12-03 | Its README says it is a Rust and Python workflow engine on PostgreSQL or SQLite, embedded as a library or run as a multi-tenant server with an API and web UI, with a schema per tenant. | for one backend and several people, its tenants are schemas for separate users of the engine, not people sharing one board, and its durable DAGs serve the need already met by the Rust engines read in code in this family |
| crewaiinc/crewai | MIT; Python; 61,431 stars; pushed 2026-12-02 | Its README says it is a Python framework of role-based agent Crews and event-driven Flows; its control plane is a commercial product. | Its role agents are prompts over model APIs inside a Python library, not harnesses such as Claude Code or Codex, so for agents by role it adds less than Paperclip's named agents with roles, managers and harness settings. |
| dagucloud/dagu | GPL-3.0; Go; 4,738 stars; pushed 2026-12-02 | Its README says it is a single-binary workflow engine with no external database, where DAGs, retries and human steps are declared in YAML. | For shared pipelines it runs shell, container and SSH steps for operations work in its own single-binary server with file state; T3 Code's workflows already run agent steps with questions, and conductor-oss/conductor is the row kept for the declarative, validated pipeline idea. |
| deepset-ai/haystack | Apache-2.0; Python; 27,155 stars; pushed 2026-12-02 | Its README says it is a Python framework for retrieval and model pipelines and agents. | Its pipelines join retrieval and model components inside one Python program, not coding-agent runs across projects, so it adds nothing to shared pipelines for coding agents. |
| dkotsyuba/agent-run | MIT; Rust; 6 stars; pushed 2026-12-03 | Its README says it is a Rust supervisor that runs Codex, Claude Code and GLM agents as durable jobs, records verified outcomes in SQLite and tracks quota windows per account. | for usage across accounts, moving work to an account with capacity left is what enderfga/claw-orchestrator does in code (a Claude account rotation at a threshold, keeping the conversation); ranking accounts by quota window adds little to it, and a verified outcome per run is in that project too |
| drewstone/cli-bridge | MIT; TypeScript; 4 stars; pushed 2026-12-02 | Its README says it is a TypeScript server that exposes logged-in coding CLIs (Claude Code, Codex, OpenCode, Cursor Agent, Gemini CLI) as one OpenAI-compatible HTTP API with session resume. | for several harnesses the fused product drives harnesses itself and needs no OpenAI-shaped front for them; enderfga/claw-orchestrator, read in code, also serves such an endpoint |
| evalstate/fast-agent | Apache-2.0; Python; 3,983 stars; pushed 2026-12-03 | Its README says it is a Python CLI and framework that is itself a coding agent and an MCP and ACP client and server, with chain, parallel, router and orchestrator workflows. | It would be one more harness that speaks ACP, which the four can already drive (Paperclip runs ACP agents), and its workflows are patterns inside one program, so it adds nothing to harness support or shared pipelines. |
| everruns/everruns | MIT; Rust; 73 stars; pushed 2026-12-03 | Its README says it is a Rust framework and durable runtime for agents with typed tools, sessions and channel integrations; pre-1.0. | for running agents on one's own infrastructure it builds agents of its own over model APIs rather than driving Claude Code or Codex, so it adds nothing to harness support or the board |
| google/adk-python | Apache-2.0; Python; 22,496 stars; pushed 2026-12-03 | Its README says it is Google's Python framework (ADK 2.0) for building, evaluating and deploying agents, with a graph workflow runtime. | Its graph workflows and tool confirmation are building blocks for agents written in Python on its own loop, not a way to run Claude Code or Codex sessions, so it adds nothing to shared pipelines or the decision queue for coding agents. |
| growthxai/output | Apache-2.0; JavaScript; 445 stars; pushed 2026-12-02 | Its README says it is a TypeScript framework for AI workflows on Temporal, with prompts as files and every model call traced with tokens and cost. | For cost per task Paperclip already sums tokens and cents over a task and its subtasks, and its workflows need a Temporal server, a second backend. |
| hardbyte/awa | MIT OR Apache-2.0 (LICENSE-MIT, LICENSE-APACHE; GitHub reports Apache-2.0); Rust; 38 stars; pushed 2026-12-03 | Its README says it is a PostgreSQL job queue for Rust and Python workers with transactional enqueue, leases with heartbeat, leader-elected cron and callbacks that park a job for an outside completion. | for one backend its parked callbacks repeat kludex/pgtask's signals (read in code) and Paperclip's requeue on a person's answer; it is a job queue with no stored step results |
| hatchet-dev/hatchet | MIT; Go; 8,384 stars; pushed 2026-12-02 | Its README says it orchestrates background tasks, AI agents and durable workflows in Python, TypeScript, Go and Ruby. | Its durable tasks, rate limits and concurrency keys come as a separate engine and workers, where dbos-transact-ts (already read) gives durable steps with rate and partition limits inside PostgreSQL with no second service. |
| heretyc/subagent-mcp | Apache-2.0; JavaScript; 3 stars; pushed 2026-11-06 | Its README says it is an MCP server that makes Claude Code, Codex or Gemini CLI the manager of local Claude and Codex sub-agents, with one machine-wide concurrency cap and a permission ceiling for sub-agents. | for agents used by role it lets one harness start others as sub-agents, which the Symphony and Paperclip already do from their servers; its cap across all orchestrators on a machine is a narrow variant of the Symphony's slots |
| iflytek/astron-agent | Apache-2.0; Python; 8,936 stars; pushed 2026-12-02 | Its README says it is an enterprise agentic workflow platform with orchestration, model management, MCP tools, RPA and team collaboration. | Its workflows target enterprise RPA and its own model access, with nothing in the README about coding-agent harnesses, a board, decision records or cost per task, so it adds nothing to shared pipelines for coding agents. |
| jd-opensource/joysafeter | Apache-2.0; Python; 318 stars; pushed 2026-10-20 | Its README says it is a platform for security-testing agent teams with a workbench, skills, sandboxes and multi-tenant workspaces. | Its memory evolution and versioned skills are aimed at security operations and are a single line each in its README, with nothing beyond what Orkas's memory tiers and Paperclip's skill library already describe. |
| jetbrains/koog | Apache-2.0; Kotlin; 4,679 stars; pushed 2026-12-01 | Its README says it is a Kotlin and Java framework for building agents on the JVM, with graph workflows, persistence and ACP support. | It is a library for writing new agents in Kotlin, not a way to run or supervise existing harnesses, so it adds nothing to harness support or the other needs. |
| kanywst/a2acode | Apache-2.0; Python; 14 stars; pushed 2026-12-02 | Its README says it is a Python server that puts any ACP coding agent (Claude Code, Codex, opencode) behind the A2A protocol, keeping tool calls, diffs, cost and permission prompts as structured data. | for several harnesses it lets another orchestrator reach an ACP agent over A2A; the four already drive Claude Code and Codex themselves (Paperclip and Orkas over ACP), and the owner has not asked for A2A |
| kevinargueta96/open-agent-bridge | MIT; TypeScript; 10 stars; pushed 2026-11-19 | Its README says it is a local hub where Claude Code, Codex, OpenCode, pi and Antigravity sessions find each other and message both ways over MCP, scoped by a namespace such as a ticket, with a dashboard. | for several harnesses working together, the Symphony's agent-send and Orkas's group chat already pass messages between agents, and enderfga/claw-orchestrator (read in code) delivers them between sessions of different engines; scoping by ticket is the only difference |
| kostiantyn-matsebora/agent-ops-operator | Apache-2.0; Go; 0 stars; pushed 2026-12-02 | Its README says it is a Kubernetes operator with fourteen custom resources that start operations agents from alerts, events, schedules or chat, each conversation in its own pod; the harness named is pi. | for running on cloud infrastructure with agents' permissions declared, it targets operations work on pi and names neither Claude Code nor Codex; Paperclip's environment drivers already place runs on Kubernetes |
| kyegomez/swarms | Apache-2.0; Python; 7,414 stars; pushed 2026-12-02 | Its README says it is a Python multi-agent orchestration framework for sequential, concurrent and hierarchical architectures. | For pipelines of agents it offers in-process patterns over model APIs, with nothing for the board, the decision queue or harness support. |
| langchain-ai/langchain | MIT; Python; 150,317 stars; pushed 2026-12-03 | Its README says it is a Python library of model, tool and retriever components for building model applications and agents. | It is a library for writing your own agent loop; it does not drive Claude Code or Codex, and has no board, decision queue, cost per task or shared pipelines; its orchestration is in a separate repository (langchain-ai/langgraph). |
| langchain-ai/langgraph | MIT; Python; 45,704 stars; pushed 2026-12-02 | Its README says it is a low-level Python framework for long-running, stateful agents with durable execution and interrupts a person answers. | For pipelines and questions to a person it repeats T3 Code's durable workflow runs (checkpointed steps replayed after restart, questions under Needs you) in a Python runtime the product would have to run beside its one backend. |
| librechat-ai/librechat | MIT; TypeScript; 47,771 stars; pushed 2026-12-03 | Its README says it is a self-hosted AI chat platform with agents, MCP, skills and many model providers, used by several people. | for a chat interface used by several people it chats with model providers, not with harnesses such as Claude Code or Codex, and has no board, diff view or cost per task; T3 Code has the chat and thread interface for harnesses and Paperclip several people on one instance |
| mastra-ai/mastra | Apache-2.0 except directories named ee/ (source-available Mastra Enterprise License); TypeScript; 29,963 stars; pushed 2026-12-02 | Its README says it is a TypeScript framework for AI applications and agents with a graph workflow engine and suspend and resume for human input. | Its graph workflows with suspend-and-resume repeat T3 Code's durable workflow runs and questions, in a framework for building one's own agents over model APIs rather than driving harnesses. |
| mervinpraison/praisonai | MIT; Python; 9,841 stars; pushed 2026-12-02 | Its README says it is a Python agent framework with teams, workflows, memory, approvals, bots, a coding agent, a desktop app and fine-tuning. | For agents used by role and cost per task, the features its README lists (agent teams, human approval, cost tracking, memory, Claude Code and Codex CLI as tools) are ones T3 Code, Paperclip and Orkas already have, and the handover that would differ is offered to design partners and not confirmed as open code. |
| microsoft/agent-framework | MIT; Python; 119 stars; pushed 2026-12-02 | Its README says it is a Python and .NET framework for agents and graph-based multi-agent workflows with checkpointing, human-in-the-loop and declarative YAML agents. | For pipelines and questions to a person, T3 Code's durable workflow runs already checkpoint steps, run agent steps and put questions to a person, and this framework builds agents over model APIs rather than driving Claude Code or Codex sessions, so it adds no harness support either. |
| microsoft/duroxide-pg | MIT; Rust; 45 stars; pushed 2026-11-27 | Its README says it is the PostgreSQL provider for microsoft/duroxide, a Rust durable orchestration framework whose history lives in PostgreSQL, optionally in a schema per tenant. | for one backend it repeats what dbos-inc/dbos-transact-rust, read in code, does (durable steps replayed from PostgreSQL in a Rust library); a schema per tenant is the one difference, and tenants are not the several people the owner means |
| microsoft/pg_durable | PostgreSQL License (LICENSE; GitHub reports NOASSERTION); Rust; 2,870 stars; pushed 2026-12-02 | Its README says it is a PostgreSQL extension in Rust that runs durable workflows of SQL and HTTP steps inside the database, checkpointed between steps, built on microsoft/duroxide and microsoft/duroxide-pg. | for one backend it needs an extension and a background worker in the database, which a managed PostgreSQL may not allow, and its steps are SQL or HTTP; kludex/pgtask and dbos-inc/dbos-transact-rust, both read in code, keep durable steps in PostgreSQL without an extension |
| obeli-sk/obelisk | AGPL-3.0; Rust; 770 stars; pushed 2026-12-02 | Its README says it is a deterministic workflow runtime in Rust on the WASM Component Model that keeps an execution log in SQLite or PostgreSQL, with a web UI for traces and replay; pre-release. | for durable pipelines it would need each workflow compiled to a WASM component under an AGPL-3.0 runtime, where dbos-inc/dbos-transact-rust (read in code) replays plain Rust functions from PostgreSQL |
| open-multi-agent/open-multi-agent | MIT; TypeScript; 7,096 stars; pushed 2026-12-02 | Its README says it is a self-hosted TypeScript runtime that plans a task graph from a goal, with approval gates and run records checked offline. | For approvals and records its gates repeat Paperclip's approvals (revision, withdrawal, wake on decision) and its required-roles check repeats the Symphony's needed stamps before a land, all inside a TypeScript library calling model APIs. |
| openclaw/acpx | MIT; TypeScript; 3,490 stars; pushed 2026-11-30 | Its README says it is a headless command-line client for ACP with 30 agent launch profiles, named sessions per repository, queued prompts and NDJSON output; pre-1.0. | for several harnesses Paperclip already uses this same library to drive ACP agents, so it adds no harness and no way of driving one that the four lack |
| openhands/software-agent-sdk | MIT; Python; 1,441 stars; pushed 2026-12-02 | Its README says it provides Python, TypeScript and REST APIs for coding agents run locally or in Docker or Kubernetes workspaces through an Agent Server. | For running agents in remote sandboxes it is the engine of openhands/openhands, already read in code, and Paperclip's environment drivers already place runs on Kubernetes, Daytona, Modal, E2B and others; it runs OpenHands' own agent, not Claude Code or Codex. |
| openjiuwen-ai/co-rsi | Apache-2.0; Python; 17 stars; pushed 2026-12-03 | Its README says it is a Python framework that evolves prompts, tools and settings under evaluators and admission policies, compares improvement methods on the same tasks under cost limits and records model usage per run; needs Docker. | for dreaming tasks it is a research harness for comparing improvement methods on a task set, where the Symphony's experiments already admit a change by a test against a control arm |
| pgflow-dev/pgflow | Apache-2.0; PLpgSQL; 314 stars; pushed 2026-11-24 | Its README says it is a workflow engine whose state and queues live in PostgreSQL (SQL and PGMQ), with TypeScript flows run on Supabase Edge Functions. | for pipelines on one backend its workers are tied to Supabase Edge Functions, which the Symphony's Rust server would not run |
| pydantic/pydantic-ai | MIT; Python; 21,511 stars; pushed 2026-12-03 | Its README says it is a typed Python agent framework with many model providers, durable execution on several engines, a coding-agent harness and evals. | It is a framework for writing agents in Python, not a way to run Claude Code or Codex; for cost per task T3 Code already prices runs from a fetched LiteLLM table and the Symphony from list prices, and its cost monitoring and budgets are in a hosted gateway, not this repository. |
| rocketride-org/rocketride-server | MIT; Python; 19,946 stars; pushed 2026-12-02 | Its README says it is a meta-harness with a C++ engine for data and RAG pipelines composed on a canvas and saved as JSON .pipe files. | For shared pipelines its .pipe files chain document, model and vector-store nodes for AI features in an application, not stages of coding agents' work, and they run on a C++ engine that would be a second backend. |
| sayiir/sayiir | MIT; Rust; 82 stars; pushed 2026-12-02 | Its README says it is an embeddable durable workflow engine with a Rust core and Python, TypeScript and Cloudflare Workers bindings, resuming from checkpoints without replay, with a PostgreSQL backend. | for pipelines on one backend it serves the same need as dbos-inc/dbos-transact-rust and kludex/pgtask, both read in code, which keep step results in PostgreSQL from a Rust process; resuming without replay is a difference of method, not a need they leave open |
| sb-ai-lab/evolution | Apache-2.0 (LICENSE; GitHub reports NOASSERTION); Python; 19 stars; pushed 2026-11-29 | Its README says it runs a campaign of proposed edits to an agent's instruction and skill files, measures each against the user's cases with comparison gates and held-out cases, and keeps the current version when no change is better. | for dreaming tasks, the Symphony's dreams already file changes to skills and rules as tasks, and its experiments keep or end a change by a test against a control arm; a campaign against a fixed case set adds no need beyond that |
| selemis-com/steda | MIT (LICENSE-MIT; GitHub reports Apache-2.0; not settled); Rust; 8 stars; pushed 2026-11-30 | Its README says it is a durable task queue crate for Rust applications on PostgreSQL 18 or newer, with checkpointed steps, durable sleeps, retries and idempotency keys, its schema shipped as one SQL file. | for one backend it repeats the design of kludex/pgtask, read in code (checkpointed steps, sleeps that free the worker, idempotency, all in PostgreSQL), without pgtask's handler-version rule or SQL protocol for other languages |
| shashikanth-gs/a2a-wrapper | MIT; TypeScript; 48 stars; pushed 2026-12-02 | Its README says it puts Claude (Agent SDK), Codex (SDK), GitHub Copilot, OpenCode and Antigravity behind the A2A protocol from a JSON config. | for several harnesses it exposes five harnesses over A2A, a protocol none of the four uses and the owner has not asked for; the four already drive Claude Code and Codex directly |
| shopify/roast | MIT; Ruby; 1,261 stars; pushed 2026-12-02 | Its README says it is a Ruby DSL whose workflows chain model calls, shell commands, Ruby code and local coding agents (Pi by default, or Claude Code). | For pipelines shared by projects, T3 Code already has durable workflows written as TypeScript files with agent steps, checkpoints and questions to a person, while Roast's agent step supports only Pi and Claude Code and would be a Ruby runtime beside the one backend. |
| simstudioai/sim | Apache-2.0; TypeScript; 30,252 stars; pushed 2026-12-02 | Its README says it is a workspace to build, deploy and monitor agent workflows visually, in a browser or a Mac app, with 280 or more business integrations. | For pipelines, its workflows connect business services rather than stages of coding agents' work and run on a Next.js, PostgreSQL and Trigger.dev stack of their own, so they would be a second backend; its chat is a Sim-managed service even when self-hosted, and its SSO, SCIM, audit logs and permission groups are, by its README, part of the Enterprise plan on Sim Cloud. |
| strands-agents/harness-sdk | Apache-2.0 (LICENSE.APACHE); TypeScript; 9,372 stars; pushed 2026-12-03 | Its README says it is a set of agent SDKs and an assembled agent harness in Python, TypeScript and Rust (Rust in developer preview). | It builds one agent loop of its own with hooks and guardrails; it does not run Claude Code or Codex, and has no board, decision queue, multi-person use or cost per task. |
| tasker-systems/tasker-core | MIT; Rust; 6 stars; pushed 2026-12-02 | Its README says it is a Rust workflow orchestration server with state in PostgreSQL, messaging through PGMQ or RabbitMQ, DAG tasks and step handlers in Rust, Ruby, Python or TypeScript; early development. | for pipelines on one backend it is a server of its own beside the Symphony's, where dbos-inc/dbos-transact-rust and kludex/pgtask, read in code, link into it |
| temporalio/temporal | MIT; Go; 24,840 stars; pushed 2026-12-02 | Its README says it is the Temporal server, which runs workflows resiliently and retries failed operations; the SDKs are in other repositories. | Durable steps would come from a separate Temporal server, while dbos-transact-ts and absurd, already read, keep them in the PostgreSQL the Symphony already runs, which is what the one-backend need asks. |
| thousandbirdsinc/chidori | Apache-2.0; Rust; 1,373 stars; pushed 2026-11-16 | Its README says it is a Rust runtime that runs agents written in TypeScript and records every model, tool and HTTP call so a run can be replayed, resumed or paused. | For episodes and reviews of past work, a replayable call log is a test fixture, not a memory of decisions, rules or lessons. T3 Code already has a dev replay agent that plays recorded ACP transcripts without a paid model and drives 227 end-to-end scenarios with it. Chidori cannot record a Claude Code or Codex run, because only TypeScript agents written for its runtime are recorded, and durable resume after a restart is in T3 Code and Paperclip. |
| triggerdotdev/trigger.dev | Apache-2.0; TypeScript; 16,863 stars; pushed 2026-12-02 | Its README says it runs long TypeScript tasks with retries, queues, checkpoints and waitpoints, in its cloud or self-hosted. | Its waitpoints repeat T3 Code's workflow questions and its per-run token cost repeats Paperclip's cost per task tree, so for pipelines and cost it adds only a second platform to deploy tasks onto. |
| vcoderun/acpkit | Apache-2.0; Python; 24 stars; pushed 2026-12-01 | Its README says it is a Python monorepo that exposes Pydantic AI, LangChain, LangGraph and Deep Agents agents over ACP, and serves any ACP agent over WebSocket. | for several harnesses it turns agents written in Python frameworks into ACP agents; remote ACP over WebSocket is also in agentclientprotocol/rust-sdk's README, in the Symphony's own language |
| vercel/eve | Apache-2.0; TypeScript; 6,195 stars; pushed 2026-12-02 | Its README says it is a filesystem-first TypeScript framework for durable agents, each a folder of instructions, tools, skills, channels and schedules, on models chosen through Vercel's AI Gateway. | For named agents with their own instructions, Paperclip already keeps each agent's instruction files with revision diffs and allowed tools, and Orkas keeps each agent's skills as SKILL.md files and runs scheduled automations, so a folder per agent adds no new capability, and eve's agents run on its own loop over model APIs, not on Claude Code or Codex. |
| vrsen/agency-swarm | MIT; Python; 4,646 stars; pushed 2026-12-01 | Its README says it extends the OpenAI Agents SDK so role agents with their own instructions message each other only along declared flows. | For named role agents its fixed who-may-message-whom flows are what Paperclip's org chart of agents with managers already gives, inside one SDK's Python process. |
| xerrors/yuxi | MIT; Python; 7,777 stars; pushed 2026-12-02 | Its README (in Chinese) says it is a self-hosted enterprise agent platform for knowledge-base retrieval, knowledge graphs, sub-agents, skills, a sandbox and command approvals. | For named agents shared among several people, Paperclip already keeps each agent as a record with its own settings and Orkas has named agents with their own definition. Its knowledge graph and topic map are for retrieval over a company knowledge base (Milvus, Neo4j), not for decision documents, and Orkas already gives agents semantic search over a project library. Its token usage board is by model and tool, not by task. It runs no coding harness, board or diff view. |
| zhangzhengeric/sage | MIT; Python; 1,228 stars; pushed 2026-12-02 | Its README says it is an agent harness with a desktop app, a multi-user web server and a Python SDK whose improvement loop runs an agent, has an evaluator grade it, has a tuner propose a new version and leaves adoption to a person. | for dreaming tasks, the Symphony's dreams already land changes to skills and rules only through review, and Orkas reviews agents' activity in its desktop app; Sage's loop runs on its own harness, not Claude Code or Codex |

## How it was measured

Every row is from the survey whose method and limits are in [its own
account](orchestration-landscape.md#how-it-was-measured) and [its
limits](orchestration-landscape.md#not-established): the figures are GitHub's as read on the
survey's day, a project read in code was read at the commit its account names and not run, and a row
not read in code is a lead from its README or from the entry of a list, never a finding.
