# Open-source orchestration projects: memory, decisions and approval

One family in [the survey of open-source orchestration projects](orchestration-landscape.md): 262
projects, 37 of them read in code. Each has its licence, its figures on GitHub, what it does, what
it would add to the four systems already compared (the Symphony, T3 Code, Orkas and Paperclip) and a
verdict, and each project read in code has an account of what its code shows.

Memory stores, decision records and approval gates for coding agents. They preserve episodes and
lessons, connect claims to their evidence, decide when a memory stops being current, and hold
questions or proposed changes for a person. A session archive, a fact store and a record of an
authorized decision serve different parts of that job.

**Where the four sit.** In the frozen comparison, the Symphony keeps decision cards and lasting
guidance in git; its memory-guard hook refuses per-user memory writes in Claude Code sessions, and
configured dream counts file tasks that review closed work rather than maintain an episode store
(`crates/symphony/src/hook/memory_guard.rs`; `crates/tasks/src/dreams.rs`). T3 Code carries history
across provider changes and collects runtime requests and workflow questions in Needs you; that is
session continuity rather than a separate learned-memory layer
([`pingdotgg/t3code/apps/server/src/orchestration-v2/ProviderSwitchService.ts`](https://github.com/pingdotgg/t3code/blob/ec128fa4f92a51b7485e94b8590a009c87b4b2f3/apps/server/src/orchestration-v2/ProviderSwitchService.ts)).
Orkas has four capped Markdown memory tiers and a reflection cycle every 14 hours when enabled: it
rewrites agent competence notes, strategies and skills without a person approving, rather than
consolidating MEMORY.md; the cycle can be disabled (`src/main/features/reflection-orchestrator.ts`).
Paperclip has a company wiki, ordered tool-call approval rules and a Reflection Coach a company can
enable, whose instruction or skill proposals require accepted confirmation; its external memory
connectors are behind an experimental flag
(`server/src/built-ins/agents/reflection-coach/AGENTS.md`;
`packages/shared/src/memory-connectors.ts`). These inventories establish nearby capabilities, not
that every optional path runs in a fresh installation.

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

The 37 projects of this family that were cloned and read, not run, each at the commit its account
names. A second reader checked every reading against the code, and it was revised.

| Repository | Licence, language, stars, activity dates | What it does | What it would add | Verdict |
|---|---|---|---|---|
| maycuatroi1/evo-agents | MIT (LICENSE; two vendored pieces under their own MIT notices); Python; 77 stars; pushed 2026-12-03 | A self-hosted hub on PostgreSQL that drives Claude Code, Codex and opencode on workers for several people, with named agent profiles, a decision inbox, cost per run and a graph of documents and code. | Document passages link to code symbols and commits. Each read checks sensitivity labels. A blind judge can assess a change. Replay needs a charter budget and defaults to three tasks. A winning verdict needs at least six completed holdout tasks with both results and the new harness at the change head. Automatic merge starts disabled for every tier. | **evaluate in full** |
| letta-ai/letta-code | Apache-2.0; TypeScript; 3,951 stars; pushed 2026-12-02 | A terminal harness for one long-lived agent whose memory is a git repository of Markdown files compiled into its prompt. | Reflection over recent transcripts that proposes memory changes on a branch, and a memory file format checked by a pre-commit hook. | **read for ideas** |
| avids2/memorix | Apache-2.0; TypeScript; 960 stars; pushed 2026-11-27 | One project memory for Claude Code, Codex and other agents over MCP, kept in a SQLite database under the home folder and keyed by the project's git remote. | A typed record of decisions agents take, a memory lifecycle tied to evidence, and a pinned upstream manifest with a read-only audit. | **read for ideas** |
| getzep/graphiti | Apache-2.0; Python; 33,243 stars; pushed 2026-12-01 | A Python library for temporal context graphs for agents, on a graph database, with an MCP server. | World-time validity kept apart from record time, source episodes for each fact, and a contradiction check on write. | **read for ideas** |
| backnotprop/plannotator | LICENSE-MIT is headed MIT License and LICENSE-APACHE is headed Apache License, Version 2.0. The package manifest declares MIT OR Apache-2.0.; TypeScript; 16,206 stars; pushed 2026-12-02 | A local review surface many harnesses call: plan review, annotation of Markdown, HTML and diffs, and an Inbox of agent questions a person answers later. | A reversible installer for every agent CLI on a machine, per-host rules for waking the session that asked, and a ':::question' block with a versioned decisions export. | **read for ideas** |
| akitaonrails/ai-memory | MIT (bundled fonts SIL OFL 1.1); Rust; 16,697 stars; pushed 2026-12-01 | A Rust memory server for coding agents: lifecycle hooks of many harnesses feed a git-versioned Markdown wiki in the server's data folder, indexed in SQLite. | Memory aging with no generative model call, reversible through git, an eval gate on learned rules, and a cross-harness handoff claimed once. | **read for ideas** |
| tryatlas/atlas | Apache-2.0 (its vendored engine is a modified openai/codex, Apache-2.0; the hosted team services are not in the repository); TypeScript; 9,092 stars; pushed 2026-12-01 | A Tauri desktop IDE that hosts agent sessions over ACP, records them and links commits to them; its team features run on a closed hosted service. | Links from commits made after or outside a session back to it, re-pointed by patch-id after a rewrite, and memory re-checked against hashed code citations on every read. | **read for ideas** |
| microsoft/tokeneconomizer | MIT; Python; 8,321 stars; pushed 2026-12-01 | A cost-control plugin for coding-agent CLIs that learns repository facts, prunes unused tools and redirects stuck turns through each harness's hooks. | A lesson lifecycle with a host-run detector that counts evidence for and against and retires a lesson on contradiction; off by default. | **read for ideas** |
| ctxrs/ctx | Apache-2.0; Rust; 1,209 stars; pushed 2026-12-02 | A local Rust CLI that indexes the transcripts agent tools already write and blames code lines to the sessions that produced them. | Line-level blame of code to sessions proven from tool-call evidence, and one search index over the native transcripts of 44 harnesses its matrix marks supported. | **read for ideas** |
| org2ai/org2 | AGPL-3.0-or-later; TypeScript; 2,488 stars; pushed 2026-11-03 | A Tauri desktop app on SQLite that launches about 20 coding CLIs and records which session touched which file. | A per-file record of sessions graded by how surely the actor is known, and member threads on a shared transcript answered by one agent round. | **read for ideas** |
| subgentic/coral | Apache-2.0 (release builds add a Terms of Service that does not match it); Go; 139 stars; pushed 2026-12-03 | A Go server on SQLite with a webview desktop window that runs harness TUIs beside a team board, a "Needs you" queue and cost per task. | TUI permission prompts answered from the queue with one-time options and a screen re-read, per-agent capabilities mapped to each harness, and a slot queue for shared build machines. | **read for ideas** |
| rvdbreemen/adr-kit | MIT; Python; 15 stars; pushed 2026-11-19 | A Python toolkit that enforces Architecture Decision Records through harness hooks, a pre-commit check and CI. | The governing decision injected before an edit by path, and rules carried in the record checked at commit. | **read for ideas** |
| withhumanai/withhuman | Apache-2.0 (the project identifies its name and logo as trademarks); Go; 23 stars; pushed 2026-11-27 | A Go approval layer with embedded Temporal and PostgreSQL that holds harness tool calls for a person. | Escalation paths by level, team and working hours, and a published approval protocol with hook adapters for eight runtimes. | **read for ideas** |
| airlock-dev/airlock | MIT; TypeScript; 18 stars; pushed 2026-12-03 | An MCP permission gateway in TypeScript with per-agent profiles and an approval queue for one operator. | A composable profile format with argument and command policies, use-counted session-bound grants, and plan approval of exact calls. | **read for ideas** |
| codesoda/discuss-cli | MIT (declared in Cargo.toml and README; no LICENSE file); Rust; 46 stars; pushed 2026-12-02 | A local Rust review tool where one person comments on Markdown, mockups, live sites and images and an agent answers. | Persistent element and image anchors for threads, and agent rewrites accepted hunk by hunk. | **read for ideas** |
| tencentcloud/tencentdb-agent-memory | MIT (LICENSE; GitHub reports NOASSERTION); TypeScript; 31,322 stars; pushed 2026-12-03 | A team memory service from Tencent Cloud that captures harness turns at a model proxy and distils them into layered memory and skills. | Memory and tokens captured at the model API for any harness, and a store, update, merge or skip prompt for each new memory. | **read for ideas** |
| percolation-labs/percolate | MIT; PLpgSQL; 60 stars; pushed 2026-11-20 | PostgreSQL 19 extensions with a Python worker and agent runtime for data and memory workflows. | Facts kept with valid and record time and closed rather than deleted, a rule-first reconciliation queue, and a run held on a cost estimate from history. | **read for ideas** |
| microsoft/skillopt | MIT; Python; 19,522 stars; pushed 2026-12-02 | Python CLIs from Microsoft that replay tasks mined from past sessions to gate nightly edits of a skill and CLAUDE.md. | Held-apart replay of the person's own past tasks as a filter on learned instructions. | **read for ideas** |
| tencent/skillhone | MIT (LICENSE; GitHub reports NOASSERTION); TypeScript; 203 stars; pushed 2026-11-04 | A local TypeScript tool from Tencent for repairing agent skills, with its own tracker and benchmark runner. | A reproduction test pinned by digest before a repair lands, and a frozen eval set with a held-out regression limit. | **read for ideas** |
| h-a-forster/ruleproof | MIT; Python; 2 stars; pushed 2026-11-27 | A Python CLI that checks one agent session's transcript and diff against written rules. | A model-free per-run report of broken rules with evidence, and a rule-check format placed beside the prose rule. | **read for ideas** |
| cortexkit/magic-context | MIT; TypeScript; 2,582 stars; pushed 2026-12-03 | A context and memory plugin for one person inside OpenCode, Pi and Oh My Pi, with a Tauri dashboard over one local SQLite file. | Memories mapped to the files that back them and re-verified only when those files change, ranking by importance and recency of verification, and a retrospective that mines the person's corrections. | **read for ideas** |
| joshuaevan/weighin | Apache-2.0 (LICENSE, with a NOTICE file); TypeScript; 0 stars; pushed 2026-11-30 | A local Node server (API, MCP, web app on built-in SQLite) where agents queue structured questions and log every decision to one log; it runs no agents. | Decisions an agent took alone kept as unconfirmed entries a person can confirm, and decisions captured at compaction and reinjected at the next session start. | **read for ideas** |
| necmttn/ax | AGPL-3.0-only (LICENSE; a commercial licence is offered); TypeScript; 124 stars; pushed 2026-11-28 | A local analytics CLI on Bun that reads six harnesses' session files, git history and pull requests into DuckDB and SQLite for retros and recall; it runs no agents. | A landed rule or skill followed at +3, +10 and +30 sessions by whether its trigger fired, session cost joined to commits by time overlap, and readers for Codex, OpenCode and Cursor session files. | **read for ideas** |
| bstack-tools/all-agent-learning-loop | MIT (LICENSE file); TypeScript; 0 stars; pushed 2026-11-15 | A Node CLI and hook process on built-in SQLite that turns corrections and verification failures into incidents and proposed safeguards. | A lesson's safeguard admitted only if it fails on the broken commit with a declared assertion and passes on the fixed one, with approval bound to a digest of its content. | **read for ideas** |
| netresearch/retro-skill | MIT for code (LICENSE-MIT) and CC-BY-SA-4.0 for content (LICENSE-CC-BY-SA-4.0); GitHub reports NOASSERTION; Python; 33 stars; pushed 2026-12-02 | A Claude Code plugin and skill from a software company: instructions the host agent follows and 21 scripts that run retrospectives over a session. | Reverts and rewrites by a later session and review comments that came after the work, and a tally of each written rule against the sessions that named it. | **read for ideas** |
| linuxdynasty/debrief | MIT (LICENSE file); Python; 1 stars; pushed 2026-12-03 | An npm CLI and skill that reads seven harnesses' transcripts offline with a standard-library Python pipeline and writes one HTML report. | A before-and-after test with significance tests of each instruction file at its last commit, and hook health that tells a guard from a failing or looping hook. | **read for ideas** |
| punit-dethe/tether | MIT (LICENSE file); Rust; 0 stars; pushed 2026-11-26 | A Rust binary (CLI, loopback dashboard, MCP server) with no database that keeps a long-lived fork in step with its upstream. | A decision file per upstream commit, a per-hunk proof of upstream changes lost in the fork, and a verify that blocks only failures the merge introduced. | **read for ideas** |
| kim-yejunn/team-ai | MIT; Java; 1 stars; pushed 2026-12-02 | A collaboration server (Java, PostgreSQL 17, React) with work cards for a team whose members run their own Claude Code, Codex or Antigravity sessions; it starts no agents. | An ask before an agent edits a file another member's card or session holds, and each version of a shared rule file scanned for hidden instructions. | **read for ideas** |
| orderye/memory-hub | MIT or Apache-2.0 (LICENSE-MIT and LICENSE-APACHE files; the API reports Apache-2.0); Rust; 0 stars; pushed 2026-12-02 | A memory service in Rust on PostgreSQL with pgvector, with an MCP server, its own OAuth server and a server-rendered console. | Facts with validity windows enforced in retrieval and closed by a superseding fact, and auto-merge only for identical content, both on the Symphony's stack. | **read for ideas** |
| 3vilm33pl3/codifix | AGPL-3.0-or-later; Rust; 20 stars; pushed 2026-12-02 | Project memory for coding agents in Rust on PostgreSQL with pgvector, with MCP, CLI, TUI, web, Tauri and SwiftUI clients; it runs no coding harness. | Typed, sourced, versioned memories with scored replacement proposals, cited answers that flag insufficient evidence, and graded autonomy modes per loop. | **read for ideas** |
| geraldlol/hydra | MIT (LICENSE); TypeScript; 4 stars; pushed 2026-11-04 | A VS Code extension for one person that seats Codex, Claude Code and other agent CLIs in one room with a fixed turn order, keeping transcripts, decisions and usage as files in the workspace; no server, database, tasks or people. | A four-field decision record at the end of every agent turn with a default the person accepts in one click, auto-advance that stops on risky actions, and a scope document whose confirmed hash every provider write is checked against (its path rules and budgets are not enforced). | **read for ideas**: the per-turn decision record with a one-click default and the hash-bound scope document, as formats; a single-user VS Code extension with no tasks, people or server |
| motif-labs/motif | Apache-2.0 (LICENSE, NOTICE); TypeScript; 25 stars; pushed 2026-10-04 | A self-hosted server and a daemon per machine, on SQLite, that collect a team's Claude Code, Codex and Cursor sessions into one store, distil decision notes from them and serve them to agents over MCP; it keeps no tasks. | Decision notes from team sessions held out of recall until a person admits them, conflicts settled by recorded rulings, and notes flagged stale with no model when later sessions keep touching their files. | **read for ideas**: the note lifecycle with its rulings table and staleness check; distillation is off unless a model provider is set, the gate covers only team decision notes, and there has been no commit since 2026-09-30 |
| morndo/morndo | AGPL-3.0 (LICENSE.md); anything under an ee directory is under a commercial licence (ee/ is empty); Cargo.toml says MIT for the Rust crates; TypeScript; 1 stars; pushed 2026-12-03 | A self-hosted control plane for one owner who runs many coding-agent sessions on one or several machines: a Node hub on SQLite with a board, a decision queue and a memory, a fleet service, a Rust session runtime, a SvelteKit web and phone client and a Mac app. | A decision queue that refuses an answer to an ask restated since it was shown (when the client sends the version), an 'uncertain' state for answers typed into a terminal, a linted decision-brief format, and memory trust tiers pushed as skills to every machine. | **read for ideas**: the answer rules of its decision queue, the decision-brief lint and the memory trust tiers, as small TypeScript domain modules; built for one owner on TypeScript and SQLite, with large squash drops that rule out following it |
| aistastudio/myc | MIT (LICENSE); TypeScript; 14 stars; pushed 2026-10-18 | A local task-and-memory CLI on Bun and SQLite that six harnesses call through hooks and MCP, with a task queue, notes with supersession, a code index and an optional team server on PostgreSQL; it starts no agents. | At compaction, the episode saved and decision lines held as candidates that retrieval hides until confirmed; new notes classified as duplicate, update or contradiction with no model; knowledge anchored to code spans; a per-field oplog merged through git. | **read for ideas**: the compaction-time decision path and the supersede and contradict classification; its contradiction rule is word lists, its learning half has not started, and there has been no commit since 2026-10-18 |
| busabase/busabase | MIT (LICENSE; packages/kui declares ISC); TypeScript; 939 stars; pushed 2026-11-27 | A workspace for agents and people (Next.js on PostgreSQL or embedded PGlite, a Tauri desktop shell, a mobile app, a CLI and MCP) where agent writes arrive as change requests; it starts Claude Code and Codex over ACP. | A diff for each field of a typed record under one change-request envelope that covers 39 kinds of write. | **read for ideas**: the per-field diff of a typed record under one change-request envelope; no tasks, named agents or cost counting, and the open-source edition has no sign-in and no enforced review |
| craigcode/kranz | Apache-2.0 (LICENSE; a vendored glib copy and an MIT notice in apps/even-g2); Rust; 0 stars; pushed 2026-11-27 | A Rust binary that plans and runs missions over headless coding-agent CLIs in one repository (an orchestrator, a worker per feature, validators per milestone), with a server, a web dashboard and a Tauri shell; state is files, no database. | A decision log sealed line by line with a hash chain and an HMAC under a key kept off the record, grants that park and default to deny, and measures of how fast the person answers and how often a passed mission later proves defective. | **read for ideas**: the HMAC-sealed decision log and the consent-latency and false-green measures; the key is kept from agents only when they are Claude sessions, and it serves one operator |
| hyperb1iss/sibyl | LICENSE contains Apache-2.0 text; NOTICE is present.; Python / TypeScript; 71 stars; pushed 2026-12-03; default-head commit 2026-12-03 | A shared memory and knowledge/task server with source-validated reflection, API, MCP, CLI and web views. | Source-snapshot-fenced reflection correction and abstention, with scope-sensitive promotion routing. Core memory/reflection already exist in Orkas/Paperclip. Policy is implemented; job activation, source grounding quality and live isolation remain unmeasured. | **read for ideas**: put forward only as a rival for one place |

### maycuatroi1/evo-agents — evaluate in full

Read at `f057ba7e` (2026-12-03), about 1,773 commits since 2026-11-04 (a clone shallow by date).
Licence: MIT.

**What it is.** A self-hosted hub: a FastAPI server, job workers, a plugin host and a Next.js client
on PostgreSQL 16 (about 170 tables), by Docker Compose. Runs go to workers on members' machines or
cloud nodes made from a cloud-init script; Claude Code, Codex and opencode are driven through their
SDKs or APIs, unattended with permissions bypassed by default. People sign in by GitHub, with roles
per project. Named agent profiles carry instructions, eight permission axes, their own memory and
reach into other projects. Runs ask decisions with a recommended option and evidence, answered on
the web, CLI or Telegram. Tokens and cost per run roll up by plan, profile and project. About
715,000 lines by the sheet's count.

**What it adds that none of the four has:**

- A graph linking document passages to code symbols, commits and pull requests from identifiers in
  the prose, with no model; a shared short name goes by a fixed nearness ranking
  (evo_agents/kg/pipeline/link.py).
- Lattice sensitivity labels on memories, decisions, documents, chats and graph items, the reader's
  audience recomputed at each read, unknown labels failing closed, and a remote model sent only what
  a declared sink clears (evo_agents/kg/visibility.py). The review of a Curator proposal reads with
  no audience. Paperclip already hides private tasks.
- The Curator compares the old and proposed harness on past steps. A Builder works on a branch, and
  the Judge never reads the Builder’s transcript. Replay needs a charter budget and requests three
  holdout tasks by default. A win needs at least six completed holdout tasks with both results and
  the changed harness at the current change head. Even then the new harness must pass more tasks or,
  with equal passes, reduce mean cost or turns by at least 10%. The charter initially permits
  automatic merge for no tier (evo_agents/hub/curator/replay.py,
  evo_agents/hub/server/replays/service.py, evo_agents/hub/server/curator/models/charter.py).
- A lessons playbook changed only by deltas (evo_agents/hub/curator/playbook.py).

Caveats: the README says retrieval regressions roll back automatically; in the code an agent run
decides. The graph's model step and semantic search are off by default.

**Nearest in the four:**

- Symphony: board, roles, decision cards, dreams, cost per task.
- T3 Code: chat, diffs, in-thread questions.
- Orkas: named agents with memory tiers.
- Paperclip: agent records, decision queues, cost and budgets, private tasks, a Reflection Coach.

**Verdict: evaluate in full.** This project received 3/3 votes as a rival for one part and 3/3 as an
addition to the four together. 0 of the three judgments on the first question and 3 on the second
were marked borderline. Curator replay requires its charter setting. The tasks plugin, orchestrator,
worker pools and web client were examined through tables, module documentation, bootstrap code and
routes. The project has no desktop app, and its default run settings bypass harness permission
prompts. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### letta-ai/letta-code — read for ideas

Read at `08678f4` (2026-12-02), 310 commits in the four weeks before. Licence: Apache-2.0.

**What it is.** A TypeScript terminal harness for one long-lived Letta agent whose memory is a git
repository of Markdown files compiled into its system prompt. Other harnesses run only as its
workers.

**What it adds that none of the four has:**

- Reflection that reads recent transcripts and writes memory proposals (lessons, corrections,
  preferences, skills) on a branch, merged only after validation (src/agent/memory-worktree.ts).
- Memory as a declared file format with a constraints file enforced by a pre-commit hook
  (src/memory-constraints.ts).
- One agent identity whose memory has a hosted git remote, checked out on any machine
  (src/agent/memory-sync.ts); a dollar cap per workflow run.

**Nearest in the four:**

- Symphony: Memory kept in the repository; every change lands by branch, review and merge; dreaming
  tasks read closed tasks.
- T3 Code: Durable workflows and token budgets per goal.
- Orkas: Background reflection that writes in place; memory tiers with write checks.
- Paperclip: A Reflection Coach whose proposed diffs a person confirms.

**What taking it would mean.** The MemFS v2 layout and the reflection commit convention (branches
letta/<label>/<id>, trailers Generated-By: Reflection and Agent-ID) can be adopted as formats; the
code assumes the Letta server API.

**Verdict: read for ideas.**

### avids2/memorix — read for ideas

Read at `96ed8b7` (2026-11-27), 47 commits in the four weeks before. Licence: Apache-2.0.

**What it is.** One project memory for Claude Code, Codex and other agents over MCP, with a SQLite
store, a dashboard and a thin orchestrator that bypasses permissions.

**What it adds that none of the four has:**

- A typed record of a decision an agent took: rationale, alternatives, constraints, expected
  outcome, risks, related commits (src/server.ts, memorix_store_reasoning).
- A long-term memory lifecycle (candidate, qualified, approved, archived, superseded) tied to
  evidence rows and an event log (src/memory/long-term-types.ts).
- A pinned upstream manifest and a read-only audit that flags upstream changes on a watch list
  (packages/memcode/pi-upstream.json, docs/PI_UPSTREAM.md).

**Nearest in the four:**

- Symphony: Decision cards with lettered candidates in git, for decisions a person makes; memory in
  the repository; a documented upstream import.
- T3 Code: None found.
- Orkas: Import that splits candidates a person confirms; reflection.
- Paperclip: Snapshots of a person's decisions; a Reflection Coach behind a consent gate; memory as
  files.

**What taking it would mean.** Schemas only. Its memory lives in the per-user Memorix directory
outside git, against the Symphony's rule that memory lives in the repository, and as a sidecar it
would be a second backend.

**Verdict: read for ideas.**

### getzep/graphiti — read for ideas

Read at `736cc2a` (2026-12-01), 81 commits in the four weeks before. Licence: Apache-2.0.

**What it is.** A Python library for temporal context graphs for agents, with an MCP server, on
Neo4j, FalkorDB, Neptune or an embedded store.

**What it adds that none of the four has:**

- World-time validity (valid_at, invalid_at) kept apart from record time (created_at, expired_at) on
  each fact (graphiti_core/edges.py).
- A contradiction check when a fact arrives, which can end an already recorded fact; it only ends
  facts that carry dates (graphiti_core/utils/maintenance/edge_operations.py).
- Each fact lists the episodes that asserted it (graphiti_core/graphiti.py).

**Nearest in the four:**

- Symphony: '*Replaces:*' supersedes a card with a dated line, inside one document and by hand.
- T3 Code: None found.
- Orkas: The newest duplicate wins and nothing expires.
- Paperclip: Not checked.

**What taking it would mean.** Rebuild the record shape in PostgreSQL; do not take the library,
which adds Python, a graph database and several model calls per write.

**Verdict: read for ideas.**

### backnotprop/plannotator — read for ideas

Read at `9ead57c7b` (2026-12-02), 9799 commits in the four weeks before, about 97% from one author
address. LICENSE-MIT is headed MIT License and LICENSE-APACHE is headed Apache License, Version 2.0.
The package manifest declares MIT OR Apache-2.0.

**What it is.** A local command-line program that harnesses call through hooks, plugins and slash
commands. Each call opens a browser page for one review: a plan when Claude Code leaves plan mode,
annotation of Markdown, HTML or a live site, or a local diff or pull request; the person's notes go
back to the agent. Its larger part is the Inbox, one local server per machine where agents post
messages, `:::question` blocks and files over MCP; the person answers later, and on hosts that can
be woken the reply arrives as the next turn of the session that asked. TypeScript on Bun, an iPhone
app, Cloudflare workers for phone push and sharing. About 976,000 lines.

**What it adds that none of the four has:**

- A machine-wide installer that finds the agent CLIs, adds an MCP entry to each through the CLI's
  own command, writes a versioned note into each harness's global instruction file, and removes both
  byte for byte on uninstall (packages/server/inbox-agents.ts,
  packages/server/inbox-agent-notes.ts).
- Per-host rules for finding the asking session and delivering the reply as its next turn, for more
  harnesses than the Symphony reaches (Claude Code, Pi, OpenCode, Codex in part, Qwen Code, T3
  Code's Claude, Antigravity, OpenClaw, Hermes); the Symphony has the mechanism itself for Claude
  Code and Codex (docs/agent-guides/inbox-foundation.md).
- Details of a question format the Symphony's cards lack: single, multi and text kinds, a
  'Recommended:' line, withdrawal of a stale question, and a versioned decisions export
  (packages/core/question-block.ts, packages/core/inbox-decisions.ts).

**Nearest in the four:**

- Symphony: A review queue and plain-Markdown decision cards; replies routed into Claude Code and
  Codex sessions; a task diff; init per project for Claude Code and Codex.
- T3 Code: Workflow questions in a 'Needs you' list; inline review comments and guided PR review;
  browser annotation.
- Orkas: Staged action cards and a to-do review gate, for one user.
- Paperclip: An attention feed and human-input cards; document annotations; a Grok Bot channel by
  webhook.

**What taking it would mean.** Its published packages @plannotator/core (question parser, decision
export) and @plannotator/ui could be used in the Symphony's client. The Inbox server is Bun with a
JSONL store and would sit beside the Rust server, not in it. It serves one person, with no roles,
cost or memory, and its pace (a Decisions feature removed in 2026-10, a SQLite store tried and
reverted) rules it out as an upstream to follow.

**Verdict: read for ideas.**

### akitaonrails/ai-memory — read for ideas

Read at `b2a152ee` (2026-12-02), about 1,716 commits in the four weeks before (counted in a
date-bounded shallow clone). Licence: MIT; bundled fonts SIL OFL 1.1.

**What it is.** A memory server for coding agents, one Rust binary: intake for harness lifecycle
hooks, an MCP server with about 28 memory tools, a CLI, an optional web UI and background workers.
The source of truth is a git-versioned tree of Markdown pages in the server's own data folder;
SQLite holds the index and state (115 migrations). No task board, roles, chat or cost. About 200,000
lines of Rust.

**What it adds that none of the four has:**

- Memory aging with no generative model call: a retention formula that evicts episodic pages only
  (decisions and rules are not aged), extractive compaction that keeps paths, error codes and
  identifiers, near-duplicate collapse, and a contradiction flag on lint the person runs; every
  change is a superseded version git can restore (crates/ai-memory-store/src/decay.rs,
  crates/ai-memory-consolidate/src/compaction.rs, cold_cluster.rs). The repository credits these
  mechanisms to mcp-memory-service, agentmemory, Honcho and Hindsight (docs/design-memory-aging.md);
  it adds a Rust implementation of them together.
- A session page written by rules with no model (crates/ai-memory-hooks/src/synth.rs), and an eval
  gate that can reject proposed `_rules/` and `procedures/` pages before they are staged
  (crates/ai-memory-consolidate/src/auto_improve.rs).
- Capture from many harnesses: its README says "more than twenty", its support table marks 29 as
  supported by hooks, and the code's AgentKind names 31; a handoff between harnesses is claimed once
  by an SQL compare-and-set (crates/ai-memory-store/src/ops.rs).

Opt-in: the dream pass, compaction, duplicate collapse, the model lint. On by default: auto-improve
with no person approving what it learns.

**Nearest in the four:**

- Symphony: dream tasks after a set number of closed tasks; memory kept in the repository; no
  per-episode store.
- T3 Code: token-budgeted history when a thread switches provider.
- Orkas: capped memory tiers, a user-profile tier, reflection every 14 hours that writes with no
  approval; nothing expires or merges.
- Paperclip: a company wiki with a maintainer agent and distillation into decisions pages, a
  Reflection Coach whose proposals need confirmation, connectors for outside memory services.

**What taking it would mean.** The pure modules (decay.rs, keep_tokens.rs, compaction.rs,
cold_cluster.rs, belief.rs, brief_tiers.rs) could be copied; the rest is tied to its single SQLite
writer. Its store cannot be PostgreSQL today (rusqlite in eight crates; its design notes reject
Postgres for now). The wiki is the server's repository, not a project's; a companion copies page
families into a project folder for the person to commit. Run beside the Symphony it would be a
second backend, in the slot Paperclip's memory connectors already fill. Its pace rules it out as an
upstream.

**Verdict: read for ideas.**

### tryatlas/atlas — read for ideas

Read at `4612e37` (2026-11-24), the head of main (a dev branch was ahead). 346 commits on main in
the four weeks before. Licence: Apache-2.0; vendor/atlas-engine is a modified openai/codex under
Apache-2.0. The hosted services its team features call are not in the repository.

**What it is.** A Tauri desktop IDE built around agent sessions: Claude Code, Codex and other ACP
agents as subprocesses, and its own Codex-derived engine in process. It records each session to
SQLite under the project's `.atlas/`, links commits to sessions, keeps a memory per repository, and
has an editor, terminal, git panel with diffs, pull-request views and a Markdown knowledge base.
Sign-in, organisations, the shared timeline, comments, remote control and the cost-per-commit
dashboard its README describes run on a hosted service. About 534,000 lines outside the vendored
engine.

**What it adds that none of the four has:**

- Commit provenance without hooks: refs are watched and a commit links to the session whose recorded
  file touches it carries, including commits made later, from a terminal or while the app was
  closed; after an amend or rebase the link is re-pointed by `git patch-id --stable`, and an
  ambiguous one is orphaned, so a squash orphans (crates/atlas-checkpoint/src/checkpoint.rs). T3
  Code's per-turn diff covers commits made inside a turn.
- Memory entries whose code citations are hashed and re-checked on every read as valid, moved, stale
  or unverifiable (crates/atlas-memory/src/citation.rs).
- As a form only: model-proposed memory changes as at most 20 typed operations behind a rule
  validator, feeding one review queue (crates/atlas-memory/src/dream.rs). The periodic review itself
  exists in the Symphony and Paperclip. The dream pass is off by default and needs a signed-in
  account or a model key of one's own.

**Nearest in the four:**

- Symphony: a branch per task; tokens and cost per task, role and round; dream tasks; layered
  settings files.
- T3 Code: a checkpoint per turn; a usage dashboard that reads eight harnesses' histories, so
  terminal runs count; project setting overrides.
- Orkas: capped memory tiers; reflection that writes with no approval.
- Paperclip: commits listed per issue; cost per issue and budgets; redacted file changes; a
  Reflection Coach.

**What taking it would mean.** Porting atlas-checkpoint means about 24,000 lines with its
dependencies by the sheet's count (about 31,000 with inline tests by the check's), moving SQLite to
PostgreSQL and sessions to tasks, and cutting a sync client to the closed ingest service. Atlas
counts only sessions run inside it, has no tasks, budgets or named agents, and its telemetry is on
by default. Its pace and closed team half rule it out as an upstream.

**Verdict: read for ideas.**

### microsoft/tokeneconomizer — read for ideas

Read at `7993da5` (2026-11-30), at least 362 commits in the four weeks before (a shallow clone, so a
lower bound). Licence: MIT.

**What it is.** A cost-control plugin for coding-agent CLIs in standard-library Python, with no
server or database. Each hook event runs a short process; slow work runs detached. Three mechanisms:
micro-skills (repository facts learned from past sessions and injected at session start), pruning of
unused tools through the agent's own settings files, and a loop guard that redirects a stuck turn.
Its README lists four agents as supported and six as experimental; the code has session-usage
readers for nine. State is JSON files under the per-user TokenEconomizer directory, keyed by
repository and agent program. About 21,000 lines.

**What it adds that none of the four has:**

- A lesson lifecycle counted for and against: a fact enters as a candidate with a host-run regex
  detector, becomes active after three confirming sessions, retires when a recency-weighted score (a
  contradiction weighs five confirmations) falls below zero, and is injected only while the waste it
  prevents still occurs (tokeneconomizer/microskills/lifecycle.py).
- A grounding gate on the periodic review: a model reads compact digests and may add a fact only if
  its detector matches on two cited sessions (tokeneconomizer/microskills/distiller.py).
- A model judge for a looping turn, delivered into external harnesses through their hook answers
  (tokeneconomizer/loopguard/rules.py); Orkas nudges a no-progress run only inside its own loop.

Caveats: micro-skills is off by default; a new fact is replayed over the window that admitted it, so
it can be active at once; its makers found the model-free layer formed almost nothing in their
experiments and warn that injected facts come from output a repository controls; the README's
benchmark savings come from a different intervention than the shipped loop guard.

**Nearest in the four:**

- Symphony: dream tasks every N closed tasks that file findings shown by more than one task; tokens
  per task from Claude Code and Pi.
- T3 Code: none found for lessons.
- Orkas: reflection that rewrites notes and skills with no evidence count; a no-progress nudge.
- Paperclip: usage from 12 adapters, its own model calls charged; a Reflection Coach.

**What taking it would mean.** The lifecycle class is 203 lines with no dependencies; its detector
needs the digest builders (about 1,800 lines). The fact record could be a file in git with counters
on the board. Its ledger counts each model's own effective tokens, which cannot be summed across
models; its Codex usage reader covers a harness the Symphony's token recording does not read.
Python, per-machine files and changing harness log formats make anything beyond ideas costly.

**Verdict: read for ideas.**

### ctxrs/ctx — read for ideas

Read at `fd75082` (2026-12-02), 241 commits in the four weeks before. Licence: Apache-2.0; the
ctx-graph crates add a notice for code derived from ctxrs/graf.

**What it is.** A local command-line toolchain, one Rust binary, over the transcripts agent tools
already write to disk. It normalizes them into sessions and events and indexes them in Tantivy for
BM25 search, with optional local embeddings. `ctx blame` links lines, commits and pull requests to
the sessions that produced them; `ctx graph` and `ctx sift` handle a code graph and tool-output
compaction. A daemon keeps the index current; there is an MCP server and an optional history server
for several people (beta). It runs no agents and has no tasks. 81 workspace crates, about 736,000
lines of non-test source (an upper bound).

**What it adds that none of the four has:**

- Line-level blame from code to session, proven by joining a `git commit`, merge, rebase or
  cherry-pick tool call to its output by call id and certifying the commit id against Git; it
  abstains rather than guess (crates/ctx-repository-evidence/src/outcome.rs). Paperclip ties a
  commit to the run that registered it, as the agent declares it, at run level.
- One search index over the native transcripts of 44 harnesses its support matrix marks supported
  (docs/provider-support-matrix.json), with tool calls and touched files
  (crates/ctx-history-core/src/core_record.rs). Session lineage is exact for 14 of them. T3 Code
  reads eight harnesses' histories, for token counts only.
- Public history formats, ctx-history-jsonl-v2 and ATIF (docs/custom-history-import-format.md);
  Paperclip's OTLP export sends runs out as telemetry.

**Nearest in the four:**

- Symphony: BM25 search over task threads; each task's conversation ids recorded; tokens per task
  from transcripts; no transcript content indexed.
- T3 Code: one-time import of Claude Code, Codex and Pi sessions as threads; usage read from eight
  harnesses' histories.
- Orkas: search over its own chats; reflection over transcripts every 14 hours.
- Paperclip: a per-run transcript view; commits listed per issue by the run that registered them.

**What taking it would mean.** Lifting crates is impractical: 81 interdependent crates, private
index formats, a daemon, and automatic upgrades and analytics to its maintainers' service, both on
by default. It can be called as a tool through its CLI's JSON output or MCP with a task's worktree
path or conversation ids. Blame from tool calls could be built inside the Symphony with far less
code, since the board knows each task's branch, worktree and conversations. Transcripts are stored
unredacted, so a shared index carries secrets agents saw. Token and cost totals appear only on ATIF
export, cost only for 8 harnesses.

**Verdict: read for ideas.**

### org2ai/org2 — read for ideas

Read at `c3480fcf` (2026-10-12), the newest commit of its default branch; it had no commit in the
four weeks before the reading (pushes to other branches were not checked). Licence:
AGPL-3.0-or-later.

**What it is.** A Tauri 2 desktop app with a Rust backend of about 40 crates on SQLite and a React
front end, about 1.5 million lines by the sheet's count. It launches Claude Code, Codex and about 20
other CLIs, answers their permission prompts in the app, and has work items with schedules, agent
teams with plan approval, per-agent learnings with a periodic consolidation, and token counts per
session. Team features call a hosted Supabase backend whose schema sits in a repository that is not
public.

**What it adds that none of the four has:**

- A versioned, content-free record per file of which session, and which actor in it (main session or
  a named subagent), read or changed the file. Hooks of 11 harnesses and a history backfill of 3
  (Claude Code, the Codex app, Cursor) feed it, including sessions the app did not launch. Each link
  is graded by how surely the actor is known: exact, correlated, session-only or unknown
  (src-tauri/crates/orgtrack-protocol/src/lib.rs;
  src-tauri/crates/orgtrack-core/src/hook_adapter/mod.rs). ctxrs/ctx, read in code, links sessions
  to lines more widely, so this is a second example of the format.
- Resolvable comment threads from several members anchored to one event of a shared session's
  transcript, with an "address comments" action that sends up to 30 open threads to the session's
  agent as one briefing (src/features/Org2Cloud/addressComments.ts). Only the client side can be
  read; the backend is closed.

Caveats: its 19 history importers feed listing, replay and usage, not the per-file record. Cost per
work item is a flat $0.003 per 1,000 tokens for every model. Line-to-commit matching is a line-range
overlap, only for commits made through the app.

**Nearest in the four:**

- Symphony: a task branch's diff with no per-line session link; dreams on a count of closed tasks.
- T3 Code: imports Claude Code, Codex and Pi sessions as threads, with no per-file record; diff-line
  comments and cited reply text sent to the agent.
- Orkas: approvals and reflection for the agents it launches.
- Paperclip: resolvable threads anchored in documents that wake the assignee agent; a Reflection
  Coach.

**What taking it would mean.** The orgtrack crates are self-contained Rust and would need a
PostgreSQL store behind their RecordStore trait, and carry its AGPL licence file. The envelope
format and the precision grade can be taken as a shape without code. Several people share only
through the closed backend.

**Verdict: read for ideas:** a graded session-to-file record, and member threads on a transcript
answered by one agent round.

### subgentic/coral — read for ideas

Read at `0500340fb` (2026-12-02), 7,463 commits in the four weeks before. Licence: Apache-2.0;
release builds also make the person accept a Terms of Service from the publishing company that
speaks of a purchase and a revocable licence, which does not match the source licence.

**What it is.** One Go server binary on SQLite with a framework-free JavaScript dashboard and a
webview desktop window. It runs harness TUIs (Claude Code, Codex and others) in tmux or a PTY and
has a team board, a "Needs you" queue, file review, daily distillation of transcripts into per-agent
notes, and cost per task. About 541,000 source lines by the sheet's count.

**What it adds that none of the four has:**

- A technique, not a missing capability: answering a TUI's permission dialog from the queue by
  reading its options off the screen, offering only one-time Yes and No, allowing only rejection of
  a request over 4,000 bytes or with hidden characters, and re-reading the screen before the key
  press (coral-go/internal/server/routes/needs_you_permission.go;
  coral-go/internal/permreview/permreview.go). It matters because the Symphony also drives TUIs and
  its blocked-watch only reports BLOCKED.
- A per-agent allow/deny capability list (file_read, shell:<pattern>, git_write and others)
  translated at launch into Claude settings rules, Codex sandbox and approval flags, with
  fail-closed rules per mode (coral-go/internal/agent/permissions.go). T3 Code already maps one
  permission vocabulary to each provider; this one is finer and set per agent.
- A slot queue for shared build machines, marked experimental: a hook claims a slot for a heavy
  command, ranked by task priority, and `coral-board heavy run` runs it on another machine over ssh
  (coral-go/internal/heavy/).

Caveats: knowledge distillation applies its own candidates with no person by default
(AutoApplyDefault = true). Several people come in only through a hosted Hub whose server is not in
this repository (whether its source is public was not confirmed), and at this commit member grants
are shut in code except a view of one team's board. PostHog telemetry is on by default.

**Nearest in the four:**

- Symphony: blocked-watch, the review queue and per-person queues; fixed launch flags per harness;
  dreams on a count.
- T3 Code: harness approvals over structured protocols, from the phone too; one permission
  vocabulary per thread or project.
- Orkas: CLI approvals in a dialog; reflection every 14 hours that rewrites notes.
- Paperclip: runtime requests from harness prompts; per-agent allowed tools and trust presets; a
  Reflection Coach a person confirms.

**What taking it would mean.** Not liftable as code (Go, SQLite). Small modules can be ported:
permreview.go (176 lines), the capability tables, the heavy-run receiver's checks. Its pace makes
following it costly.

**Verdict: read for ideas.**

### rvdbreemen/adr-kit — read for ideas

Read at `9d5eab7` (2026-11-19), 13 commits in the four weeks before, all on 2026-11-18 and
2026-11-19 (counted from the public commits API; the shallow clone showed 11). Licence: MIT.

**What it is.** A decision-enforcement toolkit in standard-library Python with two TypeScript
adapters (OpenCode, OMP), a POSIX pre-commit hook and GitHub Actions workflows. One Architecture
Decision Record per file; no server, database, board or interface. About 37,000 lines by the sheet's
count.

**What it adds that none of the four has:**

- The governing decision delivered before an edit: the edited file is matched against each Accepted
  decision's rule globs, with a lexical ranking as fallback, and the decision's id, title and
  summary are injected on the harness's pre-tool event (Claude Code, Codex, OpenCode, OMP; Copilot
  gets only a check after the edit) (hooks/adr_hook_core.py). Paperclip's own repository follows
  glob-scoped rules only by convention.
- Machine-checkable rules inside a decision record (forbid_pattern, forbid_import, require_pattern
  with a path glob), checked on the staged snapshot at commit with file and line findings, failing
  closed, with reasoned and logged overrides; the same judge runs in CI (bin/adr-judge).
- A guardian that measures drift between the decision log and the code on a cadence: a cheap
  deterministic pass daily, a model pass fortnightly, retirement candidates and decisions made in
  code but never recorded (bin/adr-guardian).
- Acceptance gates before a decision binds: no open questions, a strict lint, an explicit signer,
  and an append-only status history (bin/adr).

Caveats: by default the commit check also makes one model call per decision in scope, which nothing
counts. The pull-request deny holds only in Claude Code, OpenCode and OMP; in Codex it is advice and
the hooks fail open, so the commit hook and CI are the only hard checks. A plan-exit nudge works in
Claude Code only. Rules are regular expressions.

**Nearest in the four:**

- Symphony: decision cards in documents with approved, rejected and dismissed marks (superseded
  cards are dismissed by `symphony status --tidy`); repository-wide guards not tied to a decision;
  dreams that review work, not decisions.
- T3 Code: static repository guidance and hand-written lint rules.
- Orkas: project rules and saved decisions placed in every prompt.
- Paperclip: an agent's AGENTS.md handed over each run; decision cards with options; a Reflection
  Coach.

**What taking it would mean.** Python, and one decision per file against cards inside documents, so
ideas rather than code: approved cards turned into constraints that reach the agent at the edit and
fail the commit or land that breaks one; a decision-drift pass for the dreams. Pre-1.0 with
conventions its README says may change.

**Verdict: read for ideas.**

### withhumanai/withhuman — read for ideas

Read at `a47c7cc` (2026-11-25), at least 3 commits in the four weeks before (a shallow clone, so a
lower bound). LICENSE is headed Apache License, Version 2.0. The repository also contains
TRADEMARKS.md.

**What it is.** An approval layer, not an orchestrator: one Go binary with an embedded Temporal
server, embedded PostgreSQL and a React 19 client, plus a CLI that installs hooks into agent
runtimes. A hook holds a harness tool call, rules decide allow, deny or ask, and a person answers
from a review queue, Slack or Discord. It has no tasks, agent runs, chat, diff, memory or cost.
About 129,000 lines by the sheet's count.

**What it adds that none of the four has:**

- Escalation paths that choose reviewers by level, team policy and working hours, raise urgency,
  defer to office hours and repeat, run by a pure replayable state machine (routing/document.go).
- The Agent Approval Protocol: a published standalone HTTP specification (nine operations on six
  paths) with a consume step an outside adapter calls before running an approved call, same-turn and
  signed-webhook modes, and hook adapters for eight runtimes, Claude Code, Codex and Pi among them
  (internal/httpapi/router.go).
- Numeric comparisons and some/every quantifiers in tool-call rules, compiled to CEL with cost
  budgets, in revisioned pipelines with a preview against sample calls
  (approvalblock/definition.go).
- Decision rows that record how the reviewer signed in and through which channel; an approval
  expires 5 minutes after the decision, or 30 when the agent takes webhook delivery.

Caveats: rules on argument paths (equals, in, regular expression), approvals bound to exact
arguments and same-turn answers are already in Paperclip. The hook matches every call and fails
closed, so agents stop when the service is down. For Claude Code an approval cannot widen the launch
flags. Rules and escalation paths live only in the database; the audit log is hosted only.

**Nearest in the four:**

- Symphony: fixed launch flags and allow rules; a memory-guard hook that refuses some writes;
  per-person queues and group ownership of cards.
- T3 Code: per-call approve or deny of harness prompts from the thread or phone.
- Orkas: shell commands classed by risk, allowed once or for the task.
- Paperclip: ordered tool policies on actor, agent, project, tool, risk and argument paths; resolver
  policy for who may answer; tool audit naming the person.

**What taking it would mean.** Go and a second runtime against one backend. The idea to take: route
what waits for people by level, team and working hours with escalation timers. A rule gate on tool
arguments can only narrow what launch flags allow.

**Verdict: read for ideas.**

### airlock-dev/airlock — read for ideas

Read at `dbf944a` (2026-12-02), at least 46 commits in the four weeks before (a shallow clone whose
oldest commit is inside the window, so a lower bound). Licence: MIT.

**What it is.** An MCP permission gateway in TypeScript on Node 22 with SQLite, a Preact web Command
Center and SwiftUI macOS menu-bar and iOS companions. Agents reach MCP tools through it; per-agent
profiles decide allow, ask or deny, and asked calls wait for one operator. It launches no harness
and has no tasks, chat, cost or memory. About 61,000 lines by the sheet's count.

**What it adds that none of the four has:**

- A permission profile format composed by `extends`, with `arg_policy` as hard argument limits
  (equals, allow, value sets with in, glob_in, each_in; normalizers for phone, email, case and
  whitespace; `arg_scope` binding value sets across tools) and `command_policy` allow/ask/deny globs
  over a command string inside a dispatcher tool (src/config/schema.ts;
  src/middleware/core/arg-policy.ts). Paperclip has per-agent tool rules and argument filters but no
  composable profile format was found.
- Grant details beyond Paperclip's trust rules and T3 Code's accept-for-session: a use count,
  binding to one MCP session, and a scope ladder (exact call, tool, tier from MCP readOnlyHint and
  destructiveHint, provider, profile) capped at 24 hours (src/hitl/grants.ts).
- Plan approval: an agent submits a list of exact calls up front, each approved by argument
  fingerprint and usable once within 30 minutes by default (src/backend/airlock-adapter.ts). Whether
  Paperclip's batchApproval field does the same is not confirmed.

Caveats: per-agent tool policy at the MCP layer, expiring and revocable grants and a per-call audit
are already in Paperclip's tool gateway, whose audit names the person; Airlock's does not. Its
Claude Code hook applies only the tool-name allowlist, not the argument and command policies, folds
compound Bash commands into one name, and needs the operator's approval secret in the agent's
environment. One operator, one shared secret, no project scope.

**Nearest in the four:**

- Symphony: fixed launch flags and allow rules; blocked-watch reports BLOCKED.
- T3 Code: accept for session or always; an access level per outside MCP client; a turn timeline of
  commands and approvals.
- Orkas: one account-wide access mode; a category allowed for a task.
- Paperclip: per-run tool gateway with ordered rules, trust rules with expiry and argument filters,
  a tool audit.

**What taking it would mean.** Read it beside Paperclip's tool gateway, not as a sidecar, which
would add a second policy backend. TypeScript and SQLite; young (version 0.4.1, a breaking transport
change in November).

**Verdict: read for ideas,** narrowed to the profile format and use-counted, session-bound grants
with plan approval.

### codesoda/discuss-cli — read for ideas

Read at `19612ec` (2026-12-01), about 95 commits in the four weeks before. Licence: MIT, declared in
Cargo.toml and the README; the repository has no LICENSE file, and a vendored Mermaid bundle states
no terms of its own.

**What it is.** A local, single-person review tool: one Rust binary (axum, comrak) that serves a
hand-written HTML page where a person comments on Markdown, HTML mockups, running sites and images,
and an agent skill with two bash helpers through which the agent reads new comments and answers.
State is in memory. About 27,000 lines by the sheet's count.

**What it adds that none of the four has:**

- A persistent element anchor for HTML mockups and running sites ({selector, fallbacks, tag,
  textDigest, accessibleName, route, outerHtml}), resolved by a selector that matches exactly once
  and agrees on tag and text, then a text-only fallback, with a detached state that reattaches
  (assets/discuss-inspect.js). T3 Code picks elements only into a one-off message.
- Image point and rectangle anchors as threads (src/state/types.rs).
- Held agent rewrites cut into block-level hunks that the person accepts all, some or none of, with
  threads carried through, and a discard that can ask the agent to redo (src/proposal_diff.rs).
- A direct Markdown rewrite by the agent must name every non-deleted thread on the file, resolved
  ones included, with its new block anchor or as orphaned, or it is refused (src/server/source.rs).

Caveats: live-site review is already in T3 Code (Chromium preview tabs, element picking, sign-in
import); discuss's reverse proxy that strips frame-blocking headers is only another way to do it,
with no sign-in import. The agent's push carries no version and is not checked for staleness; the
409 guard covers thread creation and proposals, and Paperclip's document saves already refuse a
stale base. With Hold on, the re-anchoring list is not used.

**Nearest in the four:**

- Symphony: keyed blocks that take comments, kept in git; agent-written callouts; branch pages with
  blocks added, changed and removed, with no partial accept.
- T3 Code: line comments on workspace files sent as composer chips; element picking in a preview
  tab; a guided PR tour.
- Orkas: none found for threads on documents.
- Paperclip: text-selection threads kept across revisions; a comment wakes a run.

**What taking it would mean.** Persistence would be the Symphony's own, anchors are block positions
rather than keyed blocks, and outbound calls to GitHub's releases API and unpkg would have to go.
The ideas port: element and image anchors, and hunk-by-hunk acceptance of agent rewrites.

**Verdict: read for ideas.**

### tencentcloud/tencentdb-agent-memory — read for ideas

Read at `b388ad7` (2026-12-02), 10 commits in the four weeks before. Licence: MIT (LICENSE,
copyright Tencent; GitHub reports NOASSERTION); the proxy and panel manifests declare no licence
field.

**What it is.** A team memory service from Tencent Cloud in TypeScript: a model-API proxy that
captures turns of nine harnesses (Claude Code and Codex among them), a core that distils them into
layered memory (L0 to L3), versioned skills, a wiki from office documents and a code graph offered
over MCP, and a React panel. SQLite with sqlite-vec and FTS5 by default; MongoDB, Tencent Cloud
VectorDB, COS, Redis and ClickHouse in service mode. About 277,000 lines by the sheet's count.

**What it adds that none of the four has:**

- Memory and tokens captured at the model API for any harness pointed at it, including sessions no
  orchestrator launched, bound to team, agent and task by headers, a per-account default or a form
  on the first turn (MemoryProxy/src/clickhouse.ts). For the Symphony the new part is per-call token
  logging for harnesses whose transcripts it does not read; its Codex cost is a floor today.
- A model conflict decision per new memory (store, update, merge or skip against up to five recalled
  candidates) (MemoryCore/src/core/prompts/l1-dedup.ts). It is a prompt and a step to read, not a
  record of decisions: the rule that an older event must not overwrite a newer one is only an
  instruction to the model, and an update or merge deletes the records it replaces.

Caveats: versioned skills owned by an agent and per-agent loadouts already exist in Paperclip's
skill library; Orkas has agent, project and shared memory tiers. The code graph comes from a
third-party npm package. Nothing gates extracted memory before agents use it. Five test files were
removed from the public tree in v2.0.4. The shipped proxy forwards with its own API key, which
breaks subscription sign-in; a passthrough exists only with auth off and was not confirmed for
subscription tokens.

**Nearest in the four:**

- Symphony: tokens per task, role and round from Claude Code and Pi transcripts; dreams that read
  closed work.
- T3 Code: a token-budgeted handoff between providers, no memory store.
- Orkas: memory tiers and learned skills its own agents write.
- Paperclip: a versioned company skill library; a Reflection Coach; a wiki with a maintainer agent;
  cost per task.

**What taking it would mean.** TypeScript and five store kinds against one Rust and PostgreSQL
backend, plus a key-holding proxy. Two ideas: the store/update/merge/skip prompt for the dreams,
with the event-time rule enforced in code and the superseded record kept; and token counting at a
proxy for harnesses the heartbeat cannot read.

**Verdict: read for ideas.**

### percolation-labs/percolate — read for ideas

Read at `2bb9b3b` (2026-11-20), at least 151 commits in the four weeks before (the clone showed 138;
one request to the commits API found 13 more inside the window). Licence: MIT.

**What it is.** Two PostgreSQL extensions, one of generated SQL and PL/pgSQL and one in Rust with
pgrx (a query parser and a YAML workflow compiler), with Python processes beside them (a worker, a
Pydantic AI agent runtime, a content server, an MCP server), PostgREST as the HTTP API and a plain
web UI. It runs data and memory workflows; it has no coding harnesses, board, diff or desktop, and
no screen for what it queues. About 93,000 lines by the sheet's count, of which about 51,000 are
SQL.

**What it adds that none of the four has:**

- Facts stored as edges with valid time and record time, closed by setting valid_to rather than
  deleted; a trigger refuses deletes except three named cases; retractions later undone are kept in
  their own table; one function reads what was believed on one day as known at another
  (specs/world-model-ingestion/graph.sql, aiq.edges_as_of; specs/ai-query-layer/schema.sql).
  Paperclip reaches dated memory only through an outside service behind an experimental flag.
- A rule-first reconciliation of that memory run as an ordinary scheduled workflow: superseded edges
  of single-valued relations are ended, exact key matches promoted, and every other case put in a
  judgement queue with leases and tiers (model, agent, person) (aiq.dream, aiq.judgements). Today it
  queues only "bind" cases, and no screen shows the queue. It reconciles graph entities; it does not
  review past agent work.
- A run's cost estimated before it starts from the median of the last twenty succeeded runs of each
  step, and the run held for a person when the estimate passes the owner's policy
  (specs/workflow-engine/schema.sql; integration-rbac.sql, workflow.decide_run). Budgets that pause
  a run and amounts held before dispatch are already in Paperclip; the estimate from history is the
  new part.

Caveats: the approval step that waits as a row is already in T3 Code, with a queue across runs.

**Nearest in the four:**

- Symphony: memory kept in the repository as files; dreams on a count; cost shown after the fact.
- T3 Code: workflow questions and durable runs, listed under Needs you.
- Orkas: four Markdown memory tiers.
- Paperclip: a skill that tells agents to supersede facts in files; run reservations and budget
  stops.

**What taking it would mean.** It needs PostgreSQL 19 (released 19 November 2026) and a Rust
extension installed by a superuser, so it cannot share a managed PostgreSQL 16 or 18 board. The
ideas port as tables and functions in the Symphony's own database.

**Verdict: read for ideas.**

### microsoft/skillopt — read for ideas

Read at `1729976` (2026-12-02), at least 74 commits in the four weeks before (a shallow clone whose
oldest commit is inside the window, so a lower bound). Licence: MIT.

**What it is.** Python CLIs from Microsoft with no server or database. Beside a research trainer,
`skillopt_sleep` is a nightly engine that mines tasks from a person's past sessions, replays them,
reflects the failures into edits of a SKILL.md and the project's CLAUDE.md, and keeps a batch of
edits only if a validation score rises. Thin per-harness plugins. About 52,000 lines by the sheet's
count; its makers call the engine a preview.

**What it adds that none of the four has:**

- Replay of tasks mined from past sessions as a gate on learned instructions: a miner keeps a task
  only with rule or rubric checks; a stable hash split keeps a task once used for training out of
  validation on later nights; a night whose validation overlaps training is marked not validated
  (skillopt_sleep/consolidate.py; mine.py; state.py). Among this family's projects read in code,
  maycuatroi1/evo-agents can compare the old and new harness on past steps when the charter funds
  replay. It requests three tasks by default, while a win needs at least six completed holdout pairs
  at the current change head. The charter initially allows automatic merge for no tier;
  tencent/skillhone gates on a pinned eval repository, and leandromaiam-code/self-learning-agent's
  README describes testing a new skill against past sessions with one held out (not read in code).
- The grader's own text kept out of the optimizer: reflection sees a feedback description, never the
  judge's regex or rationale (skillopt_sleep/types.py).
- A reviewable task-file format that marks a gate resting only on shape checks as gameable
  (skillopt_sleep/tasks_file.py).
- An evidence log of every model call of a night, and learned text kept in a marked block
  (skillopt_sleep/evidence.py).

Caveats: the gate decides per batch on a strict mean comparison with no noise control, so an edit
with no effect is kept when another in its batch helps. Per-edit provenance is one list per reflect
call. Replay is a single text answer in an empty folder, so it cannot re-run coding work. Token
counts for Claude and Codex are text-length estimates.

**Nearest in the four:**

- Symphony: dreams on a count whose report names each finding's tasks; experiments whose trial arm
  can be brief lines, read with a sequential test, which is the stronger check.
- T3 Code: none found.
- Orkas: background reflection that writes with no test.
- Paperclip: a Reflection Coach with a consent gate; skill test runs a person reads, with no score.

**What taking it would mean.** Ideas only: before a dream's finding that edits a skill or RULES.md
is tried, replay held-apart closed tasks with and without the edit as a cheap first filter, keeping
the experiment as the deciding check.

**Verdict: read for ideas.**

### tencent/skillhone — read for ideas

Read at `773d54d` (2026-11-04), 4 commits in the four weeks before and none since by `git
ls-remote`. Licence: MIT (LICENSE, copyright Tencent, with a preamble that makes GitHub report
NOASSERTION).

**What it is.** A local tool from Tencent for keeping agent skills in repair: a TypeScript program
on Node with no runtime dependencies (node:sqlite, node:http), a plain-JavaScript web workbench, a
local issue and pull-request tracker, a merge inbox, a free-text wiki and a benchmark campaign
runner. Repairs run through its own executor or a managed one pinned to a release candidate. One
user. About 6,000 lines by the sheet's count.

**What it adds that none of the four has:**

- A reproduction test checked by digest, in the native executor only: at assignment the host records
  each linked test's path, command and sha256; at completion it refuses the candidate if a test file
  changed, the base moved, the commit is not the branch head or the tree is dirty, then runs the
  tests before a pull request exists (src/core/execution.ts). It is a drift check inside a session
  its makers call trusted: the digest is taken after the same agent wrote the test, the receipt can
  be rewritten, nothing checks that the test fails on the base, and the unattended path takes no
  digest and even tells the harness to add tests.
- A benchmark campaign freeze: the eval repository commit and each split's sha256 recorded at the
  start, and every run refused if either moved; a repair is kept only if the probe score rises by a
  set minimum and the held-out score drops by no more than 0.02 (src/core/benchmark.ts).

Caveats: the decision history records no reasons and has no reject action on a pull request. The
standing paragraph that tells agents to file a skill defect is mostly in the Symphony's init and
create-task skill already.

**Nearest in the four:**

- Symphony: shipped skills edited in one source and landed as tasks; tests stamped from recorded
  runs at the tip, with a reviewer guarding changes to tests; dreams that may change a skill.
- T3 Code: none found.
- Orkas: a schema gate on skill writes, no behaviour test.
- Paperclip: numbered skill versions with restore; per-skill test inputs a person runs.

**What taking it would mean.** Ideas only: a task kind for a defect in a shipped skill whose brief
names a reproduction test fixed by someone other than the repairing agent, with the land checking
its digest, that it passes, and that it fails on the base; and a frozen eval set with a held-out
regression limit for dreams that change instructions.

**Verdict: read for ideas.**

### h-a-forster/ruleproof — read for ideas

Read at `5c98b2c` (2026-11-21), 18 commits in the four weeks before, all between 2026-11-06 and
2026-11-21. Licence: MIT.

**What it is.** A Python CLI with no runtime dependencies, a GitHub Action and a pre-commit hook. It
turns written rules into checks over one agent session's transcript and the diff, reports which
rules were broken with evidence, and lints the instruction files themselves. No tasks, agents,
people, cost or interface. About 15,000 lines by the sheet's count.

**What it adds that none of the four has:**

- A model-free record per run of which written rules were broken, each result citing the prose line
  it enforces and the transcript event or diff line that broke it, in a published JSON schema
  (src/ruleproof/report/json.py). A dream could count it by rule id across tasks to keep, enforce or
  drop a rule.
- A declarative rule-check format placed next to the prose rule as an HTML comment or in
  ruleproof.toml: forbid or require a change over the diff, and require a command after the last
  edit or forbid one unless the user asked (docs/rules.md).
- A published negative result from its own benchmark (bench/README.md): its claim check (did the
  agent really run the tests) failed against an independent judge, precision 0 of 12 and recall 0 of
  8; its hooks had no significant effect on judged compliance; agents followed the prompt over
  AGENTS.md in 16 of 16 runs.

Caveats: by its benchmark the diff rules agreed with the judge (kappa 0.90 to 1.0) but the ordering
rule only at 0.51. One event model across Claude Code and Codex is already in T3 Code's session
import, and parts of the instruction-file lint are in the Symphony's docs audit and Orkas's spec
gate. No Pi transcripts; one session per run.

**Nearest in the four:**

- Symphony: prose rules in RULES.md read by agents and reviewers; tests stamped from recorded runs,
  so a claim is never trusted; dreams on a count.
- T3 Code: AGENTS.md guidance with no check; Claude Code, Codex and Pi sessions imported into one
  timeline.
- Orkas: shared rules in the prompt; a quality gate on agent and skill specs.
- Paperclip: rule bodies fed to a model reviewer; run completion treated as a claim the server
  classifies.

**What taking it would mean.** It can run as an outside program on a task's head; the per-rule
report could be stored per task. Its prose-to-rules drafter turned 3.2% of 1,960 directives into
checks, with unknown precision on unseen files. Upkeep is not confirmed.

**Verdict: read for ideas.**

### cortexkit/magic-context — read for ideas

Read at `5ba1d49e` (2026-12-03), 1,174 commits in the four weeks before, 1,083 of them from one
author address. Licence: MIT.

**What it is.** A context and memory plugin for one person inside OpenCode 1 and 2, Pi and Oh My Pi,
in TypeScript on Bun with Rust parts and a Tauri dashboard over one local SQLite file. A background
historian replaces compaction and a dreamer runs scheduled jobs over project memory. No board,
decision queue, named agents or Codex; Claude Code is reached only through pieces outside the
repository. About 608,000 lines by the sheet's count.

**What it adds that none of the four has:**

- Each memory mapped by a read-only agent to the files that back it, and re-checked only when it was
  never verified or a mapped file changed since its own verification, with a weekly pass over the
  pool oldest first; stale memories are rewritten or archived
  (packages/plugin/src/features/magic-context/dreamer/verify-gate.ts).
- Ranking: permanent memories first, then a model's importance score (once a project has 10 active
  memories), then the newer of last re-observation and last verification; merges record what
  superseded what (memory/memory-selection.ts).
- A retrospective that looks for the moments the person corrected or re-explained and rejects lesson
  text with frustration phrases, raw quotes, dates or near-transcriptions
  (dreamer/retrospective-learnings.ts). Lessons from past sessions as such are in Orkas and the
  Symphony's dreams.
- Hand-written regions between protected markers that its docs agent may not change, enforced in
  code (dreamer/protected-regions.ts); its doc proposals cover only ARCHITECTURE.md and
  STRUCTURE.md.

Caveats: expiry reaches only two legacy categories, and the mutation log keeps four kinds of change
for rendering, not an audit. The dreamer is off in the schema, but the setup command turns it on by
default. Verification is a model call whose quality was not measured.

**Nearest in the four:**

- Symphony: dream tasks on a count of closed tasks; memory in repository files; no check of memory
  against code.
- T3 Code: none found for memory; a token-budgeted handoff to a new session.
- Orkas: four capped Markdown tiers, nothing expires or merges; reflection every 14 hours with no
  approval.
- Paperclip: Reflection Coach proposals with diffs; a wiki maintainer; cron routines with token and
  cost per run.

**What taking it would mean.** A schema and ideas, not code: the memory record and a table of which
files back which memory, as tables in the Symphony's PostgreSQL store, so a rule or decision is
re-checked when its files change. The code is bound to OpenCode and Pi plugin APIs, and about 40
commits a day, mostly from one author address, make it a hard upstream to follow.

**Verdict: read for ideas.**

### joshuaevan/weighin — read for ideas

Read at `63a4a32` (2026-11-30), its whole history of 6 commits since its creation on 2026-11-28.
Licence: Apache-2.0, with a NOTICE file.

**What it is.** One Node process (Hono, built-in SQLite with FTS5) serving a REST API, an MCP server
(six tools by the code; the README says five) and a React web app, with a CLI that is also the stdio
bridge and the harness hook. Agents queue structured questions and log decisions; everything lands
in one decision log with origin, size, rejected alternatives, a trail and supersession. It runs no
agents and has no tasks, people model or cost. About 9,100 lines.

**What it adds that none of the four has:**

- Calls an agent made without asking written to the same log as the person's answers, with origin
  auto or compaction and confirmed=0, shown with a Not confirmed badge, a filter, a count and
  Confirm buttons (src/core/store.ts; web/src/screens/Decision.tsx). The Symphony's auto-approved
  cards are proposals, not unasked calls.
- A compaction loop: the PreCompact hook sends the transcript since the last capture, tells Claude
  Code's summary to keep logged decision ids and mark others unlogged, can have a model extract
  missed decisions, and the SessionStart hook injects a brief of decisions in force
  (src/cli/index.ts; src/core/extract.ts). Paperclip's wiki distillation and Reflection Coach
  extract on a schedule, not at compaction.
- Narrow: bucket, rate, shortlist and duel question kinds and a weighted matrix the person can
  rescore; Paperclip already has per-item verdict and checkbox cards.

Caveats, from the code: the "already logged" list misses every decision with a category, so those
are logged again; the capture offset is saved before the send, so a failed send loses that stretch;
skipping logged decisions at extraction is only a prompt instruction; confirmation sits behind the
token agents hold, so an agent can confirm its own calls; an omitted origin is stored as confirmed;
bucket answers record every bucket as rejected. With no token set, the server is open on every
interface. Whether Codex, Gemini, Cursor and Grok send what the hook expects is not confirmed.

**Nearest in the four:**

- Symphony: decision cards in git with committed verdicts; asks and an inbox; nothing at compaction.
- T3 Code: workflow questions in a Needs you list.
- Orkas: question forms; memory injected each turn.
- Paperclip: decision cards, an attention feed, continuation summaries.

**What taking it would mean.** Fields, not code: origin (asked, chat, auto, compaction), confirmed,
size, alternatives with a reason and supersedes as fields of Symphony cards, and calls an agent took
alone kept as unconfirmed entries for the owner, with confirmation reserved to a person, which
weighin does not do.

**Verdict: read for ideas.**

### necmttn/ax — read for ideas

Read at `fca259c` (2026-10-07), with no commit on main in the four weeks before; GitHub reports a
push on 2026-11-28, to some other branch, not confirmed. Licence: AGPL-3.0-only; a commercial
licence is offered.

**What it is.** A local analytics CLI in TypeScript on Bun with Effect 4 that reads the session
files of Claude Code, Codex, OpenCode, Cursor, Pi and omp, git history and pull requests into an
embedded DuckDB cache and a SQLite store, with an MCP server, a React studio and an Electron shell.
It runs no agents and has no board, people or budgets. About 225,000 lines by the sheet's count.

**What it adds that none of the four has:**

- Follow-up of a landed learning change by exposure: from the time `ax improve lint` first finds the
  change's marker on disk, it counts trigger matches and whether the artifact was present, and
  suggests adopted, ignored or partial at +3, +10 and +30 non-subagent sessions, with no suggestion
  and a reason when data is missing; a person's verdict is never overwritten
  (apps/axctl/src/ingest/derive-checkpoints.ts). It has no control arm; the Symphony's experiments
  are the stronger check.
- Cost of sessions joined to commits and branches, including sessions no board launched, by time
  overlap: a session in the same checkout whose span covers the commit's time produced it, so
  concurrent sessions both claim it (apps/axctl/src/ingest/git.ts).
- Readers for the session files of Codex, OpenCode and Cursor, with a parity table per harness and
  feature (apps/axctl/src/ingest/codex.ts; provider-parity.ts). The Symphony shows a Codex task's
  cost as a floor; these are a reference for that gap.

Caveats: token counts are byte estimates where a transcript has no usage counters; subagent links
cover two harnesses and native hook evidence one. Cost and normalised events across harnesses are
already in Paperclip, for runs it launches. A shared team rig (skills, subagents and hooks committed
in .ax/, hooks trusted by sha256 and only from the default branch) is close to what `symphony init`
installs. `ax improve accept --with-agent` runs Claude Code with permissions bypassed.

**Nearest in the four:**

- Symphony: experiments with trial and control arms; dreams; tokens per task from Claude Code and Pi
  transcripts.
- T3 Code: histories of several harnesses read to list folders.
- Orkas: reflection with no follow-up measure.
- Paperclip: tokens and cost from 12 adapters for runs it launches; a Reflection Coach.

**What taking it would mean.** A port by hand of the window and threshold rules, and the Codex
parser as a reference for where Codex records token counts. It carries AGPL, and with no commit on
main since October its direction is not confirmed.

**Verdict: read for ideas.**

### bstack-tools/all-agent-learning-loop — read for ideas

Read at `0f8794b` (2026-11-16), 2 commits in the four weeks before; version 0.2.0-rc.1. Licence:
MIT.

**What it is.** A Node CLI and hook process (built-in SQLite, zod) with two skills that turns
corrections and verification failures in sessions into incidents, and incidents into proposed
safeguards a person approves. No server, board or interface. About 1,600 non-blank lines.

**What it adds that none of the four has:**

- A lesson's safeguard admitted only after it fails on the broken commit with an assertion literal
  declared in advance, passes on the fixed commit, leaves an unrelated baseline green and does not
  change itself during the runs; a named npm check must also fail on the broken commit with the
  literal and pass on the fixed one (src/verification.ts). The fail-on-base, pass-on-head proof is
  in T3 Code's scenarios:prove for its own tests; using it to gate a lesson, with the three extra
  conditions, is new.
- The verification run authorised by the sha256 of its plan (commits, argv, provider), and approval
  bound to a digest of the proposal's content; apply then needs HEAD to equal the verified fixed
  commit (src/verification.ts). Approval of an exact commit alone is already the Symphony's.
- Thresholds in code before a correction becomes a lesson: confidence 0.8, evidence from a user
  correction or a cited file, two distinct excerpts, and changed requirements, preferences and
  debugging refused (src/domain.ts).

Caveats: the watch that reopens a lesson when its failure recurs works only when an npm test, check
or verify script or node --test was given and passed verification; elsewhere only an outcome
recorded by hand reopens it. CI covers macOS only; Codex dispatch is blocked by its own docs; live
Claude Code runs are claimed in its reports and not confirmed.

**Nearest in the four:**

- Symphony: dream findings filed as tasks that land on stamps, each naming a measure the next dream
  reads; approval of an exact tip.
- T3 Code: scenarios:prove, fail on base and pass on head, for its own end-to-end tests.
- Orkas: notes and skills rewritten with no verification; correction rates per skill.
- Paperclip: Reflection Coach proposals a person accepts.

**What taking it would mean.** The proposal contract (files with expected hashes, broken and fixed
refs, an argv command, a baseline, a failure literal) as the shape of a dream finding that is a
defect: its check proven to fail on the commit before the fix. The verifier installs no
dependencies, so a Rust workspace would need recorded runs of its own.

**Verdict: read for ideas.**

### netresearch/retro-skill — read for ideas

Read at `7ccfa21` (2026-12-02), 298 commits in the four weeks before. Licence: MIT for code and
CC-BY-SA-4.0 for content (GitHub reports NOASSERTION).

**What it is.** A Claude Code plugin and Agent Skill from a software company: Markdown instructions
the host agent follows and 21 scripts (18 Python, 2 Bash, 1 jq). It runs retrospectives over a
session in six modes and returns at most ten proposals. No server, store, interface, roles or cost.
About 15,000 lines of scripts and 6,000 of instructions.

**What it adds that none of the four has:**

- Reverts and rewrites by a later session: a later Claude Code session that typed git revert on a
  commit hash an earlier one printed, or whose Edit and MultiEdit calls replace 20 or more
  characters the earlier one wrote (skills/retro/scripts/scan-cross-session.py). Write calls, Bash
  edits, squash or rebase and Codex sessions are not seen.
- Review feedback that came after the work: pull request threads, review bodies and linked-issue
  comments on GitHub and GitLab since a given time, authors classed self, bot or human
  (collect-review-findings.py). The Symphony's dream reads outcomes on the board, not on the forge
  after landing.
- A tally per rule: for each top-level list item of CLAUDE.md, AGENTS.md or a skill, the sessions
  that name one of its inline-code keywords and those where a failed call or a correction contains
  one; a rule never named over 30 sessions becomes a removal candidate, and a rule with no code span
  is not measurable (scan-cross-session.py).
- Decision records declared in AGENTS.md with path anchors; a change under a binding record's anchor
  is flagged (check-decision-records.py).

Caveats: routing a lesson by reviewed change is already in the Symphony's dreams and Paperclip's
coach; what is left is a draft pull request to a foreign skill's source (GitHub only) and one answer
for a whole batch. Ten of its twelve outcome signals are prose for the model, not code. Its evals
are checked for structure, not run.

**Nearest in the four:**

- Symphony: dreams read what the last dream's tasks came to; experiments by sent-back, cost or lead;
  a byte line per file read at session start.
- T3 Code: agents read pull request comments and failing CI live.
- Orkas: signals per skill kept 30 days; reflection every 14 hours.
- Paperclip: a Reflection Coach; helpful or needs-work votes; decision cards.

**What taking it would mean.** Two checks rebuilt over the Symphony's own records, which already
know each task's commits: late review comments, reverts and CI after a task lands, fed to the dream;
and a tally that flags rules no work named. Its instruction text is CC-BY-SA-4.0.

**Verdict: read for ideas.**

### linuxdynasty/debrief — read for ideas

Read at `0798ec0` (2026-12-02), 178 commits in the four weeks before. Licence: MIT; bundled fonts
under the SIL Open Font License.

**What it is.** An npm CLI and skill that reads seven harnesses' transcripts offline (Claude Code,
Codex, OpenCode, Antigravity, Muse, Cursor, Pi) with a standard-library Python pipeline, Bash
telemetry hooks and one offline HTML report. SQLite is an index cache only. One user, after the
fact: no tasks, people, roles, decisions or agent runs. About 29,000 lines.

**What it adds that none of the four has:**

- A before-and-after test of each instruction file at its last git commit: errors and redirects per
  session by Welch's t (at least 5 sessions a side), and the share of hook-recorded skill loads
  preceded by a nudge by Fisher's exact or a two-proportion z-test with a 10-point minimum; verdicts
  improved, regressed, unchanged, awaiting data or insufficient baseline
  (scripts/lib/debrief_changepoints.py). Orkas reports plain per-skill rates; the Symphony marks the
  commit on a chart or runs a planned trial.
- Hook health that tells a guard that blocked once and was obeyed from a hook that failed, timed out
  or trapped an agent in a retry loop, with a cause per block (debrief_hook_health.py).
- A recommendation ledger across reports: an id, the target file's SHA and a baseline metric, marked
  verified, ineffective, pending or not done on the next report (debrief_diff.py).
- Smaller: tokens attributed to the skill loaded before each turn (debrief_skill_costs.py); a model
  scorecard over 8 task shapes with Wilson intervals (debrief_routing_recs.py); review threads
  graded into escaped defects by category (debrief_reviews.py); an audit after the fact of
  irreversible shell and tool actions (debrief_side_effects.py).

Caveats: in a default run the change-point test most likely watches only the current folder's
skills/ and hooks/, else debrief's own, not Claude’s per-user skills directory or hook settings. It
takes a file's last edit only, treats a hooks folder as one change, and has no control for confounds
or for many comparisons. Reading the seven harnesses is not new: T3 Code reads the same and Grok.
Nothing was run.

**Nearest in the four:**

- Symphony: commits that changed settings, rules or skills marked on charts; planned experiments; a
  defect-escape report only proposed.
- T3 Code: token usage from eight harnesses' histories, not by skill.
- Orkas: per-skill invocation, correction and error rates; dangerous commands blocked before they
  run.
- Paperclip: config revisions with no outcome measure; tokens and cost per run.

**What taking it would mean.** Port the short statistics helpers and give the dream a change-point
verdict, scanning where the person's skills and hooks live; borrow the escape categories for the
proposed defect-escape report.

**Verdict: read for ideas.**

### punit-dethe/tether — read for ideas

Read at `cbfdf7d` (2026-11-27), its whole history of 35 commits from 2026-11-25 to 2026-11-27, from
one author address. Licence: MIT.

**What it is.** A single Rust binary that keeps a long-lived fork in step with its upstream: a CLI,
a loopback dashboard with a plain diff drawer, and an MCP server over stdio whose write tools need
--allow-writes. It shells out to git and keeps no database. About 11,500 lines.

**What it adds that none of the four has:**

- A per-hunk proof, for each non-merge upstream commit, that its change is in the fork, superseded
  upstream, covered by policy or missing, run read-only with git apply --check on private tree
  copies; a decision that claims merged is flagged contradicted when the change is missing or
  partial (src/prove.rs).
- A decision file per upstream commit committed beside the code (.tether/decisions/<sha>.toml), with
  port and review records whose destinations must exist; a review gate holds the sync point until
  they do (src/decisions.rs).
- When the merged result fails its build or tests, the baseline and upstream trees are built and
  tested too, so only failures the merge introduced block (src/verify.rs).
- Intent markers on local changes to upstream code, a divergence map rebuilt from the code, and line
  budgets per file whose growth needs a person (src/map.rs).
- Forked git dependencies tracked against their origins: how far behind, which upstream changes
  touch the fork's own, whether a merge would conflict, floating pins (src/deps.rs, read at its
  module doc).

Caveats: status, inbox and prove start from an Upstream-Synced trailer that only tether's
squash-per-sync merges write. The Symphony's import is a --no-ff merge with no such trailer, so
using tether there is a porting job. Its list of steps reserved for a person is a small variant of
what the four already do.

**Nearest in the four:**

- Symphony: a weekly import task by hand whose conflict resolution is reviewed as a whole; decision
  cards not tied to upstream commits.
- T3 Code: reference repositories and forked libraries pinned at a source commit.
- Orkas: none found.
- Paperclip: approvals and decisions, not about upstream code.

**What taking it would mean.** prove.rs and verify.rs are self-contained Rust over git with no
database, so the hunk check and the three-tree blame could be lifted or ported, with the range code
changed for a fork that shares history with its upstream. It is two days old, with no release.

**Verdict: read for ideas.** Of this family's projects read in code it serves the need to keep
following an upstream most directly; avids2/memorix touches it only with a watch-list audit.

### kim-yejunn/team-ai — read for ideas

Read at `39c251b` (2026-12-02), its whole history of 260 commits from 2026-11-24 to 2026-12-02; the
GitHub repository was created on 2026-12-02. Licence: MIT.

**What it is.** A collaboration server for a team on one repository: Spring Boot on Java 25,
PostgreSQL 17, a React client, Docker Compose with Caddy. Hooks committed to the repository report
each member's own Claude Code, Codex or Antigravity sessions, and an optional IntelliJ plugin
reports open files. It keeps work cards (status, one assignee, due date, file scope) on a plan
board, a working-now page, per-member inboxes and session summaries. It starts no agents except for
summaries, and has no chat, diff view, cost or named agents. Docs and messages are in Korean. About
29,500 lines.

**What it adds that none of the four has:**

- An ask before an edit, across people and harnesses: each prompt refreshes a cached watch list of
  other members' in-progress cards, the files their linked sessions changed and their recent human
  work; the PreToolUse hook matches repository-relative paths locally and asks once per file per
  session in Claude Code and Antigravity, and only warns in Codex (.teamai/hooks/lib.py;
  server/src/main/java/dev/teamai/board/BoardService.java). It never reads the other checkout, so it
  would work across per-task worktrees. Sessions not linked to a card are not targets.
- Human work counted beside agent sessions: files open in IntelliJ for 5 minutes, and a Git-hook
  snapshot of uncommitted and last-commit files for 24 hours (.teamai/hooks/git-hook.sh).
- Rule files noticed as content-hashed versions in each member's checkout before any merge, each
  scanned for invisible characters and hidden instructions
  (server/src/main/java/dev/teamai/rules/HiddenInstructionScanner.java). Approval by a different
  member is advisory and gates nothing; the Symphony already gates rule changes behind an
  independent verdict.

Caveats: creating a team needs no authentication; the inbox hides a rule change from its author by
display name, not member id; feeding pull request reviews to the next session is already in T3 Code.

**Nearest in the four:**

- Symphony: a worktree per task; a task sent back when its pull request conflicts; per-person
  queues.
- T3 Code: a thread woken on a pull request conflict or new review.
- Orkas: one agent's file ledger within a session.
- Paperclip: an attention feed; a resolver policy that excludes the creator; scans on tool results.

**What taking it would mean.** Port the pre-edit matcher and watch cache (standard-library Python)
as a hook that asks before an agent edits a file another task or person holds; the server would be
rewritten, not lifted.

**Verdict: read for ideas.**

### orderye/memory-hub — read for ideas

Read at `7e536d8` (2026-12-02), 19 commits in the four weeks before; the remote head has since moved
to `c93383f`, not read. LICENSE-MIT is headed MIT License and LICENSE-APACHE is headed Apache
License, Version 2.0. Cargo.toml declares MIT OR Apache-2.0.

**What it is.** A memory service in Rust: 15 crates on axum, tokio and sqlx over PostgreSQL 15 with
pgvector, three binaries (MCP server, OAuth server, backup worker) and a server-rendered console.
Accounts are isolation boundaries and agents are OAuth clients with scopes. No harness, tasks, chat
or diff. Docs and comments are in Chinese. About 31,000 lines without tests.

**What it adds that none of the four has:**

- Facts with valid_from and valid_until enforced by the store and retrieval: a closed window drops a
  fact from default retrieval while history stays queryable; a superseding fact found at extraction
  closes the old window and writes a supersedes relation
  (crates/mem-core/src/chat_cognitive_service.rs). Paperclip's memory skill asks agents to mark
  facts superseded in prose only.
- Evidence first on the extraction path: chat or dream input stored as a redacted append-only row
  before any candidate, its id carried by the proposal and the supersedes relation
  (crates/store/migrations/20261025000012_cognitive_proposals.sql). Facts have no evidence column,
  and facts written directly or merged have none.
- A merge rule keyed on relation type: only exact or conservatively normalised duplicates
  auto-merge; near-duplicates, version changes and conflicts become proposals
  (crates/consolidation/src/policy.rs).
- Lessons kept as candidates until a verify backed by two distinct completed tasks, with environment
  tags (crates/mem-core/src/working_memory_service.rs). Candidates are still retrieved at weight
  0.6, and the tasks are reported by the agents themselves, so verification ranks rather than gates.

Caveats: the extractor is off by default, so the first two run only once it is configured;
governance is fixed at Manual with no setting, and with no screen for a person, agents resolve the
queue. Superseding at extraction is a marker-phrase heuristic over at most 256 entries. An adapter
for one client ecosystem, on by default, rewrites namespaces for requests it fingerprints.

**Nearest in the four:**

- Symphony: no fact store; superseded decision cards dismissed by tidy into a ledger.
- T3 Code: none found.
- Orkas: four capped tiers; nothing expires or is superseded.
- Paperclip: memory connectors behind a flag; a superseded convention in its memory skill.

**What taking it would mean.** It is on the Symphony's stack but brings its own accounts and OAuth.
Run as a separate service it could keep its own database on the same PostgreSQL server; folding its
tables into the Symphony's schema means rewriting its store and auth. The data model is the part to
take.

**Verdict: read for ideas.**

### 3vilm33pl3/codifix — read for ideas

Read at `0c12c5f` (2026-11-30), 87 commits in the four weeks to 2026-11-30, 86 of them on
2026-11-27, from two author names (counted from a separate fetch of the history, as the clone read
was shallow). Licence: AGPL-3.0-or-later; a commercial licence is offered.

**What it is.** Project memory for coding agents: one Rust service (38 crates, axum, sqlx on
PostgreSQL with pgvector, an MCP server) with CLI, TUI, React web, Tauri and SwiftUI macOS clients,
on about 202 live tables in 104 migrations. It runs no coding harness and has no board, chat or
diff; its draft pull request runner is a mock, and multi-user is off by default. About 265,000 lines
by the sheet's count.

**What it adds that none of the four has:**

- A memory record model: typed entries (decision, convention, incident, debugging, insight and
  others) with sources naming file, commit and excerpt, relations, importance and confidence, and
  versions that keep replaced text (crates/codifix-record/src/memory.rs).
- Curation that scores a candidate against existing memories and, under the default Balanced policy,
  queues a replacement proposal with score and reasons for a person
  (crates/codifix-curate/src/repository.rs). Under Conservative nothing is queued, and a plan in the
  same plan thread replaces the old one without review.
- Answers from memory with citations and an insufficient_evidence flag
  (crates/codifix-record/src/query.rs).
- Graded autonomy per loop (Off, Observe, SuggestOnly, DraftOutput, AutonomousSafe) with a risk
  level, and built-in loops that review the memory itself: hygiene, consolidation (off by default),
  skill mining, reviewer drift (crates/codifix-loops/src/lib.rs). Revisions, triggers, pause-all and
  run history are already in Paperclip's routines.
- A named agent's prompt change applied only after a held-out evaluation (at least 20 cases, 90
  percent quality) and a canary of at most 10 percent
  (crates/codifix-agency-runtime/src/learning.rs).

Caveats: publishing a memory to other instances takes one review per memory, after which later
versions are published under that standing consent.

**Nearest in the four:**

- Symphony: memory in repository files; dreams; decision cards, not memory changes.
- T3 Code: developer evals only.
- Orkas: memory tiers the model replaces with no review.
- Paperclip: a wiki and memory connectors; routines; a Reflection Coach a person accepts.

**What taking it would mean.** The memory record and the loop definition written fresh as the
Symphony's own specification. The code is on the same stack, but it carries AGPL, and two writers
landing work in large bursts make it a hard upstream to follow.

**Verdict: read for ideas.**

### geraldlol/hydra — read for ideas

Read at `ebbdfa3` (2026-11-05), the one commit in the four weeks before, a squash of one pull
request, so it stands for more change than one commit. Licence: MIT.

**What it is.** A VS Code extension for one person (version 0.8.5, preview). A webview room seats
Codex and Claude Code by default, with Gemini, OpenAI-compatible endpoints and custom CLIs as
further heads, each turn a child process. A room has one objective and moves in a fixed order:
opener, reactor, closer, then build and review. State is JSONL and Markdown files. No server,
database, tasks, people or named agents. About 92,800 lines of source by the sheet's count.

**What it adds that none of the four has:**

- A four-field record at the end of every agent turn (Recommendation, Default next action, Decision
  needed from user, Blockers), parsed into decisions.jsonl. The person accepts the default in one
  click. Auto-advance (off by default) stops and asks when the default names a risky action such as
  force-push, rm -rf, a migration, publish or merge to main (src/decisions.ts). Paperclip's
  continuation summary has similar fields but no one-click accept. Accept Default assigns a builder
  only by the names codex and claude.
- The shape of a scope document (outcome, acceptance checks, protected paths, allowed mutations,
  budgets, evidence, non-goals) that the person confirms at its exact SHA-256. Every provider write
  passes a gate that rejects it if the binding changed and fails closed if the controller is
  unavailable (src/missionContract.ts; src/missionDispatch.ts). Propose-then-confirm itself is in
  the Symphony's owner commit approval and Paperclip's change consent gate.
- A fixed turn order across harnesses, and review convergence modes: human (the default) leaves
  dissent to the person, while majority and unanimous decide it (src/phases.ts;
  src/reviewConvergence.ts). Several harnesses in one conversation are already in Orkas.

Caveats: its ADR 005 says protected paths always win and unmatched mutations are disallowed, but the
function that applies those rules is called only in its own module and tests, and the budgets are
not enforced. Nothing was run.

**Nearest in the four:**

- Symphony: decision cards and asks; the owner approves one commit by hash.
- T3 Code: approvals and plans accepted from the thread.
- Orkas: staged action cards; Claude Code and Codex agents in one chat.
- Paperclip: decision queues, a continuation summary, a change consent gate.

**What taking it would mean.** Formats, not code: the four-heading packet as a launch-prompt
convention the board parses into an ask, and the scope document's schema and hash protocol, written
in docs/architecture/005-authoritative-mission-contracts.md with a test vector. The code is
TypeScript bound to the VS Code API.

**Verdict: read for ideas.**

### motif-labs/motif — read for ideas

Read at `da503b5` (2026-09-30) from a clone of that commit only; no commit in the four weeks before,
last push 2026-10-04, 137 commits from one contributor since 2026-08-29 (GitHub API). Licence:
Apache-2.0, with a NOTICE file.

**What it is.** A session archive and memory server: one Node process on SQLite with a Preact
dashboard, and a daemon on each developer's machine that uploads Claude Code, Codex and Cursor
sessions with secrets redacted. A model distils idle sessions into notes on files, decisions and
topics, served to agents over MCP. Several people share one server; writes are attributed per
member. No tasks, cost counting, chat, diff view or desktop app. About 14,600 lines by the sheet's
count.

**What it adds that none of the four has:**

- A note lifecycle: decision notes from team sessions held out of recall until a person admits them,
  a contradicting note kept beside the incumbent and settled by "prefer", and every verdict in a
  memory_reviews table (packages/server/src/memory/review.ts). The gate covers only that part: file
  and topic notes, personal notes and conflicted challengers enter recall unreviewed.
- Staleness with no model: an unverified note whose source files three later sessions touched, with
  no newer note, is flagged for review (review.ts). It is computed only when someone reads the
  review queue.
- A narrower form of asking a past session: one-shot and headless, on the teammate's machine that
  owns it, through a queued request and an MCP tool, with read tools only
  (packages/cli/src/ask/perform.ts). The Symphony's restore already answers questions from a
  finished conversation. For Claude Code the limit is an allow-list, and whether it overrides the
  owner's own settings is not confirmed.

Caveats: distillation, and with it all contradiction detection, is off unless a model provider is
set, and contradictions are flagged by the model, not compared in code. A "prefer" ruling queues a
draft pull request, but nothing watches it: a person records its fate by command. A revoked member
keeps read access until the shared team token is rotated. Nothing was run.

**Nearest in the four:**

- Symphony: decision cards answered by the owner; restore on a closed task; no store of distilled
  notes.
- T3 Code: a one-time import of Claude Code and Codex history on one machine.
- Orkas: agents write memory with no approval; nothing ages.
- Paperclip: Reflection Coach proposals a person applies; past decisions exported for training.

**What taking it would mean.** The memory_notes columns (status, verification, admitted, stale,
superseded_by, conflict_with) and the verdicts table as a design; review.ts and confidence.ts are
small enough to port. With one contributor and no recent commit, there is little to follow.

**Verdict: read for ideas.**

### morndo/morndo — read for ideas

Read at `c7e99d1` (2026-12-03), 139 commits in the four weeks before, most code arriving in a few
large squash merges (one of 946 files). Licence: AGPL-3.0 (LICENSE.md), with an empty ee directory
named for a commercial licence; Cargo.toml says MIT.

**What it is.** A self-hosted control plane for one owner who runs many coding-agent sessions on one
or several machines: a Node hub on SQLite (board, decisions, memory), a fleet service, a Rust
session runtime, a SvelteKit web and phone client and a SwiftUI Mac app. Lanes run Claude Code by
default, or another CLI such as Codex; a manager lane assigns tasks to worker lanes. Since 0.5.0
invited teammates get a grant per topic; decisions stay the owner's. Usage is counted per
subscription account, not per task. About 207,600 lines of non-test source by the sheet's count.

**What it adds that none of the four has:**

- An answer carries a hash of the ask as shown (wording, options, recommendation, default,
  deadline), and the hub refuses it if the ask was restated (packages/domain/src/escalation.ts;
  apps/hub/src/application/escalation-service.ts). The hash is optional on the wire and checked only
  when a client sends it. Paperclip refuses a confirmation whose target document changed, which
  checks the target, not the ask's wording.
- An answer typed into an agent's terminal tracked as queued, delivered or uncertain, with an answer
  in doubt reconciled before a second is accepted (escalation-service.ts).
- A decision-brief format linted in code: 2 to 6 options, one recommended and named in the headline,
  a comparison table, a downside case and a due time, with a JSON Schema
  (packages/domain/src/brief.ts).
- Memory trust tiers: an agent's note rises only on evidence it did not produce, a procedure reaches
  lanes only once the owner approves it, and notes are pushed as skills to every machine
  (packages/domain/src/memory.ts). Paperclip's memory skill and Reflection Coach overlap the
  supersession and the approval.

Caveats: its README's "an agent does not ask the same thing twice" is idempotency per ask id, not a
check of meaning. A delegation and budget model is designed in its cockpit contract, not built.
Nothing was run.

**Nearest in the four:**

- Symphony: decision cards with one committed verdict each, in a ranked queue.
- T3 Code: a Needs you list; usage pooled across subscription accounts.
- Orkas: staged action cards; memory tiers.
- Paperclip: an attention feed, answer delivery, stale-target refusal, a Reflection Coach.

**What taking it would mean.** The pure TypeScript rules of packages/domain ported, and the brief
schema used as the content shape of a decision card. Its LICENSE.md is AGPL-3.0, and its large drops
rule out following it.

**Verdict: read for ideas.**

### aistastudio/myc — read for ideas

Read at `aa08cb0` (2026-10-18), no commit in the four weeks before; the head was unchanged on
2026-12-03. Licence: MIT.

**What it is.** One CLI binary on Bun and SQLite that agents call per command, with an MCP server, a
local web viewer and an optional team server on PostgreSQL. It holds a task queue with leases, notes
in layers from raw episodes to pinned rules and a code index. One command wires hooks and MCP into
six harnesses (Claude Code, Codex, opencode, Kimi, mcode and mimo), a count from the code; one
passage of its README says four. It starts no agents and has no chat, diff view, desktop app or
named agents. About 109,000 lines of non-test source by the sheet's count; comments and design
documents are in Russian.

**What it adds that none of the four has:**

- At compaction a hook writes the raw episode first (secrets redacted), returns a budgeted rescue
  packet (decided, active, open, next, files), and stores decision lines found by a regular
  expression as candidates that every retrieval path hides until a person or agent confirms or
  rejects them (packages/cli/src/hooks/absorb-session.ts). Whether Claude Code puts the packet into
  the compacted context is not confirmed. Paperclip has the parts (decisions listed by keywords, a
  continuation summary); the timing and the hidden candidates are new.
- A new note classified against existing ones as duplicate, update (a supersedes chain),
  contradiction or related, with no model (packages/core/src/absorb.ts). Contradiction is decided by
  fixed lists of negation words and antonym pairs in Russian and English; the code's own calibration
  shows embeddings cannot separate the three classes.
- Knowledge anchored to code spans that follows moved code and ranks lower when the code drifted
  (packages/cli/src/commands/anchor.ts). Paperclip anchors comments on document text only.
- A per-field last-writer-wins oplog exported as JSONL to git with a merge driver
  (packages/store-sqlite/src/export.ts).
- Models compared per task class by acceptance and frozen cost, saying when attempts are too few
  (packages/swarm/src/compare.ts).

Caveats: its README says the distiller and routing have not started, and that the team server's
acceptance test (two people and four agents for a week) is not done. Nothing was run, so the
README's latency and ranking figures are not confirmed.

**Nearest in the four:**

- Symphony: memory in the repository; dreams over closed work; nothing at compaction.
- T3 Code: compaction and token-budgeted handoffs, with no episode saved.
- Orkas: memory tiers with no duplicate or contradiction check.
- Paperclip: continuation summaries, decisions listed by keywords, instruction candidates a person
  confirms.

**What taking it would mean.** Ideas and a port: the pure modules (core/absorb.ts, hooks/rescue.ts)
read as references. Nothing lifts as code.

**Verdict: read for ideas.**

### busabase/busabase — read for ideas

Read at `4cff3dd` (2026-11-27), at least 104 commits in the four weeks before (a shallow clone),
arriving in batches. Licence: MIT, with one package declaring ISC.

**What it is.** A workspace that agents and people share: one Next.js server with an app API, an
OpenAPI surface and an MCP endpoint, on PostgreSQL or embedded PGlite, with a Tauri desktop shell
(and an Electron shell for two Linux distributions), an Expo mobile app and a CLI. It keeps typed
records in bases, documents, skills, drives, whiteboards and workflows, and agent writes arrive as
change requests. An Agents view starts Claude Code and Codex over ACP, steered turn by turn, each
permission request a card. No tasks, named agents, cost counting or learning loop. About 459,000
lines by the sheet's count, about 79,000 of them demo data and translations.

**What it adds that none of the four has:**

- A diff for each field of a typed record, under one change-request envelope that covers 39 kinds of
  write (records, views, fields, documents, skill files, drive files, whiteboards, workflows and
  others): ordered operations with base and head commits, a verdict per reviewer, a conflict status
  for stale targets and idempotency keys (packages/busabase-core/src/db/schema.ts;
  packages/busabase-core/src/logic/cr-lifecycle.ts;
  packages/busabase-core/src/domains/dashboard/components/operation-diff.tsx). The verdicts,
  revision loop, stale-target skip and idempotency are already in Paperclip and the Symphony; the
  per-field diff of a typed record and the one envelope are not.

Caveats: the open-source edition is one workspace with no sign-in. Its app API has no
authentication, and members, roles and an enforced review come from a hosted edition whose code is
not in the repository. The Claude permission mode it forces does not make every tool call ask, by
the code's own comment. An @mention that starts an agent, playbook attribution and a package format
for bases and skills are already in Orkas or Paperclip. Nothing was run.

**Nearest in the four:**

- Symphony: typed operation admission with idempotency keys; git diffs of documents; a review queue
  of cards.
- T3 Code: code diffs with line comments; permission modes.
- Orkas: one dialog for every CLI tool request; a review gate on to-dos.
- Paperclip: approvals with a revision loop, decision effects skipped when their target changed,
  proposed change sets applied on acceptance.

**What taking it would mean.** The change-request shape (request, ordered operations, per-reviewer
verdicts, conflict status, review-policy snapshot, provenance) as a format for any structured agent
output the Symphony keeps outside git. cr-lifecycle.ts is about 5,000 lines tied to Drizzle and its
own node tree, so nothing lifts.

**Verdict: read for ideas.**

### craigcode/kranz — read for ideas

Read at `5c9a22b` (2026-11-27), 515 commits in the four weeks before. Licence: Apache-2.0.

**What it is.** A Rust binary that plans and runs missions over headless coding-agent CLIs in one
git repository: a read-only orchestrator plans with the person, then a fresh worker builds each
feature and validators judge each milestone, unattended. Claude Code is the default backend; Codex,
Factory Droid, Kimi Code, Cursor and ACP agents are others. A server with a React dashboard, a Tauri
shell and a Slack bridge sit around it. State is files, no database. Tokens and cost are counted per
run and mission. One operator holds a shared token; agents have roles, not names. About 148,000
lines of Rust without tests by the sheet's count.

**What it adds that none of the four has:**

- A decision log sealed line by line: a sha256 chain over canonical JSON, an HMAC under a key kept
  outside the repository, a seal floor recorded outside the log, and gates that read the log back
  mid-run, so a forged line is refused (crates/engine/src/event_log.rs). The Symphony's record
  already resists edits through git and database triggers; the key kept off the record is what is
  new. Only Claude sessions are denied the key, by permission rules or an OS sandbox that is off by
  default and refused for other backends, so with Codex or another harness the seal does not hold
  against the agents.
- Measures of the person's consent: park-to-decision latency with p50, p90 and a count under 10
  seconds, an autonomy ratio, and false greens, completed missions that later defect tickets trace
  back to (crates/engine/src/escalation_metrics.rs).
- A field per lesson, set by the model and editable, saying whether a deterministic check could
  catch the mistake (crates/engine/src/lesson_checks.rs). Turning findings into checks is already in
  the Symphony's dreams.

Caveats: grants park a milestone and default to deny. Plan approval, plan revisions and the report
are committed to git; grant and permission decisions stay in a gitignored local log. Codex ignores
its budgets and tool lists. Nothing was run.

**Nearest in the four:**

- Symphony: verdicts committed to git; triggers on recorded history; ask ages; dreams that file
  checks.
- T3 Code: inline approvals; no decision record found.
- Orkas: approval prompts with no durable record found.
- Paperclip: an activity audit, tool calls parked with signed arguments, trusted CI on the main
  branch.

**What taking it would mean.** The sealing scheme reimplemented over the Symphony's PostgreSQL rows
(event_log.rs is Rust but typed on its own events), with a barrier of the Symphony's own around the
key; the latency and false-green folds port once decisions are timestamped events.

**Verdict: read for ideas.**

### hyperb1iss/sibyl — read for ideas

Read at `763b6b1f` (2026-12-03) from a shallow clone with partial history. LICENSE contains
Apache-2.0 text; NOTICE is present. A count from the code: 2,906 tracked files and 358,743 non-test
source lines, excluding reference/generated paths from the line count.

**What it is.** Python/FastAPI services use SurrealDB for content, graph and auth, with optional
Redis workers. Reflection candidates can be validated, corrected or archived by abstention.
Promotion policy uses private/delegated/project safe scopes and a 0.8 confidence threshold unless
source support is already validated. These are local policy defaults; job activation is unconfirmed.

**What it adds that none of the four has:**

- The narrow difference is a source-fenced correction lifecycle: corrections and abstention archives
  both require unchanged snapshot and input digests. Changed provenance refuses the write and
  requires review again. (implemented policy, activation unconfirmed:
  `packages/python/sibyl-core/src/sibyl_core/services/automatic_reflection.py`).
- Promotion combines source validity with explicit scope and exception routing; this is more
  specific than the reflection capability already present in Orkas/Paperclip. (implemented policy,
  activation unconfirmed: `packages/python/sibyl-core/src/sibyl_core/services/memory_autonomy.py`).

**Nearest in the four:**

- Symphony: repository rules, memory guard and dreams from completed work.
- T3 Code: MCP/workflow extension points rather than a shared memory service.
- Orkas: tiered memory, authority boundaries and transcript-based reflection.
- Paperclip: memory connectors and an enabled Reflection Coach proposing instruction changes.

**What taking it would mean.** Scope/provenance/revision contracts can inform Rust; adopting the
Python services adds SurrealDB and another backend. It is not a native coding-harness replacement.

**Verdict: read for ideas.** This project received 3/3 votes as a rival for one part and 0/3 as an
addition to the four together. 3 of the three judgments on the first question and 0 on the second
were marked borderline. The shared-memory validation design still needs controlled quality and
authorization trials. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

## Known from the README

The 225 projects of this family known from repository facts and their README only. A verdict here is
a lead, never a finding, and what a row says a project does is what its README says.

### Worth a look or a watch

| Repository | Licence, language, stars, activity dates | What its README says it does | What it might add | Verdict |
|---|---|---|---|---|
| hindsightai/hindsight | MIT; Python; 64,512 stars; pushed 2026-12-02 | A memory server on PostgreSQL with retain, recall and reflect operations. | Standing questions re-answered in the background as evidence grows and written out as Markdown pages. | **README worth a look**: Dreaming: a standing question re-answered in the background as evidence grows, written out as Markdown, is one design for scheduled review of past work. |
| volcengine/openviking | AGPL-3.0; Python; 43,134 stars; pushed 2026-12-02 | A context database that exposes an agent's knowledge, memory and skills as a virtual filesystem. | A generated abstract and overview for every folder, read before the files. | **README worth a look**: Navigating documents: generated abstracts and overviews per folder, read before the full files, is one idea for how agents and people find their way through many documents. |
| google/elephant-goldfish-model | Apache-2.0; Python; 24,497 stars; pushed 2026-12-02 | A plugin for Claude Code, Codex and Antigravity in which one agent drafts a specification and fresh-context reviewers read it before a person approves. | Reviewers given only the document and its sources, never the conversation that wrote it, and a drift check of documents against code. | **README worth a look**: Document review: reviewers given only the document and its sources, never the conversation that wrote it, is one idea for reviewing a design before it is built. |
| evermind-ai/everos | Apache-2.0; Python; 14,038 stars; pushed 2026-12-02 | A Python memory library whose canonical memory is git-versioned Markdown with indexes rebuilt from it. | Agent cases kept apart from user episodes and merged into skills offline. | **README worth a look**: Episodes and lessons: an agent's cases kept apart from user memory, and merged into skills offline, is one way to split the owner's episodes from lessons in files. |
| gepa-ai/gepa | MIT; Jupyter Notebook; 7,674 stars; pushed 2026-11-30 | A Python framework that optimizes any text, such as prompts, skills or configuration, against a metric by reflection on execution traces. | A change to an agent's instructions kept only when an evaluator scores it better. | **README worth a look**: Dreaming: it shows how a review of past runs can change an agent's instructions only when a measure improves, where Orkas' and Paperclip's reviews change or propose text with no measure. |
| 0xnyk/council-of-high-intelligence | MIT; Shell; 4,936 stars; pushed 2026-12-02 | A skill for four harnesses in which personas argue a hard decision and return a verdict with dissent. | A decision that carries a prediction and a review date, checked later against what happened. | **README worth a look**: Record of decisions: a decision that carries a prediction and a review date, checked later against what happened, is one idea none of the four's decision cards has. |
| basicmachines-co/basic-memory | AGPL-3.0; Python; 4,812 stars; pushed 2026-12-02 | Local knowledge as Markdown files linked by wikilinks into a graph that people and agents read and write over MCP. | A small grammar of observations and relations written inside ordinary Markdown. | **README worth a look**: Memory in files: a small grammar of observations and relations inside ordinary Markdown is one format idea for decisions and rules that stay readable and linkable. |
| agentscope-ai/reme | Apache-2.0; Python; 3,883 stars; pushed 2026-12-02 | Markdown memory with front matter and wikilinks, shared by agents, with a scheduler that delegates work to Codex. | A scheduled 'Auto Dream' that consolidates daily notes into digest files. | **README worth a look**: Its scheduled consolidation from daily notes to digest nodes is a concrete dreaming design on plain files, a step past Orkas' 16-entry tiers and closer to the owner's episodes-to-lessons need than Paperclip's wiki routines. |
| ataraxy-labs/sem | MIT or Apache-2.0 (README); GitHub reports Apache-2.0; Rust; 3,478 stars; pushed 2026-11-28 | Semantic version control on Git: diffs, blame and impact analysis by function, method and class through tree-sitter. | Diffs and blame by code entity rather than by line. | **README worth a look**: For the diff view, none of the four groups a change by function or class or says which callers of a changed function were left as they were, which `sem certify` puts in front of a reviewer. |
| git-ai-project/git-ai | Apache-2.0; Rust; 3,030 stars; pushed 2026-12-02 | A Git extension that links every AI-written line to the agent, model and prompts that produced it. | Line-level attribution of code kept with Git. | **README worth a look**: For a record of what produced the code, it keeps attribution in git, where the Symphony keeps its records, and reports tokens and cost per commit and pull request. Its README says local rewrites, `git merge --squash` among them, keep the attribution, but a squash merge on GitHub, which is how the Symphony lands, needs its open-source CI actions or the paid teams version. Line blame from sessions is already read in code in ctxrs/ctx and tryatlas/atlas; what this adds is the record as Git Notes under a published standard, written by the agents' own hooks. |
| zilliztech/memsearch | MIT; Python; 2,977 stars; pushed 2026-11-30 | A Markdown-first memory for seven harnesses with a rebuildable vector index beside the files. | Skills distilled from repeated work kept as inert candidates in a git-tracked folder until a person installs one. | **README worth a look**: Dreaming: skills proposed from repeated work land as diffable candidates in git and take effect only when a person installs them, a review step Orkas' learned skills lack. |
| bayramannakov/claude-reflect | MIT; Python; 2,003 stars; pushed 2026-10-03 | A Claude Code plugin that turns a person's corrections and repeated requests into rules and skills. | Corrections caught when they are said and queued as rules for CLAUDE.md or AGENTS.md after a person's review. | **README worth a look**: Lessons are taken at the moment of correction and written into the repository's own instruction files after a person's review, where Orkas' background review writes notes with no approval and Paperclip's Reflection Coach proposes weekly. |
| vshulcz/deja-vu | MIT; Go; 1,724 stars; pushed 2026-12-02 | A local memory built from the session logs coding agents already write, with handoff across agents. | Its README says it reads 53 agents' logs with no model call and recovers overwritten code. | **README worth a look**: For the memory layer, the Symphony's cards already keep the owner's rejected decisions in git (sym:plugins-api.card-syntax), and line blame and one index of many harnesses' transcripts are already read in code in ctxrs/ctx. What its README adds is narrower: dead ends an agent tried, marked rejected from the transcript and kept in the repository, and `deja restore` of an overwritten edit. One idea each, visible from the README. |
| chainloop-dev/chainloop | Apache-2.0; Go; 624 stars; pushed 2026-12-02 | A service that turns AI coding sessions, pull requests, builds, SBOMs, scans and test reports into signed, timestamped records linked to commits and releases. | Its README says rules live in git and several users share one registry of signed evidence. | **README worth a look**: For the record of evidence behind an approval, the Symphony signs approval attestations but not the build and test evidence a land reads, and Chainloop's README describes that evidence signed and checked by policy outside the agent; it is a second service (Go), not something to merge into one backend. |
| clickhouse/loom | Apache-2.0; Python; 262 stars; pushed 2026-12-02 | A self-hosted MCP server on ClickHouse or Postgres with shared memory, a code index and document search. | Lessons anchored to the code they are about and flagged when that code changes. | **README worth a look**: Lessons: a lesson anchored to code and flagged when that code changes is one idea for keeping lessons true, which none of the four's memory does. tryatlas/atlas, read in code, re-checks hashed code citations on every read, a second design for the same need. |
| mercurialsolo/claudectl | MIT; Rust; 205 stars; pushed 2026-11-02 | A Claude Code companion whose local model learns the person's approve and deny answers on permission prompts. | Its README says it explains each decision, suggests rules from friction, watches cost and shares what it learned between machines. | **README worth a look**: For the queue of decisions, Paperclip saves past approval decisions as examples by hand and names a small decision model for the company (pc:learning-memory-evals.decision-training, pc:learning-memory-evals.decision-model), and the Symphony marks auto-approved cards with their basis for a spot-check (sym:sym-review-docs.triage-auto-approve). None learns rules from every manual approve and deny on tool calls and shows the source, confidence and past examples behind each one. It covers Claude Code only. |
| preloop/preloop | Apache-2.0; Python; 98 stars; pushed 2026-12-02 | A self-hosted MCP firewall and model gateway between agents and what they reach, with flows started by repository and CI events. | Tokens and spend counted at a gateway every model call passes, by model, agent, session and flow, with budgets. | **README worth a look**: Cost per task: it counts tokens at a model gateway every call passes through, where Paperclip reads usage from each harness's own output, a different way to get cost that does not depend on the harness reporting it. |
| monkilabs/opencastle | MIT; TypeScript; 82 stars; pushed 2026-12-02 | A tool that keeps what a team's AI assistants learn in the repository, for seven tools. | Its README says learned knowledge is reviewed like code. | **README worth a look**: For lessons shared across harnesses and people, the Symphony already sends memory to the repository by refusing writes to per-user memory folders (sym:board-agents.memory-guard), Orkas and Paperclip already hand instructions to each harness its own way (ork:local-agents-core.cli-context-compiler, pc:adapters-heartbeat.instructions-skills-delivery), and tryatlas/atlas (read in code) flags memory whose cited code changed. What its README adds is the step at a stop hook: the agent's own memory about the project becomes a lesson that cites code and goes into the pull request for review. |
| forgeplane/pinrail | Apache-2.0; Rust; 69 stars; pushed 2026-12-02 | A desktop app that runs several harnesses, tracks work items with dependencies and keeps one inbox for the person; early development. | Review kinds as plugins with their own payload and decision schemas, answered from a command the agent blocks on. | **README worth a look**: Queue of decisions: a review kind as a plugin with its own payload and decision schemas, answered from a command the agent blocks on, is one idea the Symphony's cards and Paperclip's typed cards do differently. |
| mbeacom/adrkit | Apache-2.0; TypeScript; 26 stars; pushed 2026-11-28 | Decision records as Markdown with typed front matter in git, for plans written by people and agents. | An 'affects' field naming the paths a decision governs, served to agents over MCP and commented on pull requests. | **README worth a look**: None of the four ties a decision to the paths it governs, so the decisions that bear on a change could be handed to the agent and the reviewer without a search. |
| modeled-information-format/mnemonic | MIT; Python; 23 stars; pushed 2026-11-30 | A Claude Code plugin that keeps memories as Markdown files with YAML front matter in a published format. | A versioned file format for typed memories with valid time beside recorded time. | **README worth a look**: Memory in the repository: a written, versioned file format for typed memories with valid and recorded time is something to compare a Symphony memory format against. |
| xchucx/agent-memory | Apache-2.0; Go; 15 stars; pushed 2026-10-02 | Git-native project memory for coding agents: task state, decisions and conventions as Markdown in the repository. | Agent memory writes staged as a diff a person applies, and a merge driver that merges memory by section. | **README worth a look**: One idea for memory in the repository: an agent's memory write is a staged diff a person applies, with a section merge driver so two branches' memory edits do not conflict. |
| asixicle/coterie | Apache-2.0; Python; 0 stars; pushed 2026-12-01 | Persistent Claude Code agents on one Debian host, each with a Unix account, a mailbox and an MCP memory server. | Its README says a manifest hashes every identity, rule and state entry an agent was sent at boot. | **README worth a look**: For named agents with their own instructions, Paperclip already guards edits to an agent's instructions (base revisions that conflict, pc:agents-org.instruction-files; a person's consent shown as a diff, pc:learning-memory-evals.change-consent-gate; save history, pc:learning-memory-evals.instruction-history). What none of the four does is record, per boot, a hashed manifest of what the agent was actually sent, and flag edits that make an agent agreeable. It covers Claude Code only on one host. |
| geovanneb/get-things-done | MIT; TypeScript; 31 stars; pushed 2026-12-02 | A local work memory in Markdown for Claude Code, Codex and Copilot: projects, people, decisions and meetings, with a dashboard. | Meetings and people next to decisions. | **README worth a look**: For the memory layer, the idea to look at is that a correction to one task turns at once into a lesson proposed as a change to the instructions or memory and waits for a person's accept or reject; Paperclip's Reflection Coach proposes instruction diffs only on a weekly routine and Orkas's review writes without approval, but the rest (meetings, transcription, a person's stakeholders) is a person's work notes, not a project's agent memory, so its README is enough. |
| tomtomsatnav/fenceline | MIT; JavaScript; 2 stars; pushed 2026-11-18 | A live dashboard of Claude Code sessions with plain-English fences that warn or block. | Rules in plain English on one harness's tool calls. | **README worth a look**: For reviewing a task's diff and for per-agent permissions, the one idea is a declared path scope per task checked against what actually changed, including writes made through the shell, with unmentioned crossings put in front of the person; Paperclip's tool policy judges tool calls, not where an edit lands, but Fenceline runs on Claude Code alone and is a guardrail its README says is not a sandbox. |
| atrislabs/atris | MIT; JavaScript; 72 stars; pushed 2026-12-02 | A CLI that puts a map, a wiki, daily logs and a task list into an atris/ folder of the repository and runs named members with a verify command. | A score of the memory by lookup questions with expected answers, by its README. | **README worth a look**: For memory and navigating documents, the stale and orphan page lint (`atris loop`) is not new: Paperclip's Wiki Maintainer already runs a nightly lint routine on its wiki (pc:learning-memory-evals.wiki-maintainer). The idea none of the four has is `atris doc-health`, which scores the memory by expected answers to lookup questions; nothing in the four's features tests documents or memory that way. Tasks with proof, a second engine reviewing and auto-merge the Symphony already does. |
| ctxpipe-ai/ctxpipe | MIT; TypeScript; 28 stars; pushed 2026-12-02 | A self-hostable service that writes code, Linear, Notion, Slack and other content into one git repository of Markdown per team, served over MCP. | Facts that expire when the code no longer backs them, by its README. | **README worth a look**: For documents and memory, its README names one idea the four lack: an expiry rule for a fact whose source is gone; the mirroring of outside tools is not something the owner asked for. |
| jazzyalex/agent-sessions | MIT; Swift; 960 stars; pushed 2026-12-02 | A macOS app that indexes and searches local session histories of 16 coding agents and shows per-session tokens and API-equivalent cost. | Cost read from session files of harnesses run outside any orchestrator, by its README. | **README worth a look**: For tokens and cost per task, Paperclip counts only runs it starts; this README describes reading cost from session files of harnesses run outside any orchestrator, and keeping a steward per file format. |
| maxont/aisync | MIT; Python; 53 stars; pushed 2026-12-01 | A local hub in a git repository that keeps one shared rules block in the instruction files of Claude Code, Codex and Cursor. | Rules tied to the test or hook that enforces them, with uncited rules reported, by its README. | **README worth a look**: For the memory layer's rules: the four keep rules as instruction files (the Symphony's RULES.md, Paperclip's per-agent AGENTS.md, the shared rules in Orkas's layered prompt), and no curated feature of the four records which check enforces each rule or finds rules nobody cites, which its README describes in enough detail to borrow. |
| vicfei/dsh-super-agent | MIT; TypeScript; 30 stars; pushed 2026-11-29 | A daemon that admits work from issues and chats, runs any CLI agent in a sandboxed worktree per ticket and records decisions in a hash-chained ledger. | Shadow decisions counted per scope and policy version before automatic acceptance is granted, by its README. | **README worth a look**: For the decision queue: Paperclip asks a person on each approval and counts decisions per rule key (pc:governance-decisions.decision-stats), and the Symphony auto-approves cards by category from the owner's past approval rate, with the owner spot-checking (sym:sym-review-docs.triage-auto-approve). No curated feature of the four records the decisions an agent would have taken, without executing them, as evidence for granting automatic acceptance scope by scope and per policy version, an idea its README states fully. It applies to admitting work from issues and chats, not to decision cards, so it is one idea to borrow rather than a system to read. |
| dateo/phei | Apache-2.0; Go; 4 stars; pushed 2026-11-30 | An MCP server in Go through which agent sessions report progress and ask people questions on a web inbox, terminal or chat channels. | A non-blocking question whose answer a later session collects. | **README worth a look**: for the queue of decisions, its README describes a non-blocking ask that returns pending and whose answer any later session of the same person collects with await_answer, and one server for many people's sessions. |
| petekp/inbox | MIT; TypeScript; 142 stars; pushed 2026-12-02 | A plugin for Claude Code, Codex and omp that keeps an inbox pane of questions, findings and status beside a session. | Decisions and open issues extracted from the chat by a model, each with a recommended action. | **README worth a look**: for the queue of decisions, its README describes questions and findings pulled out of the conversation by a model after each reply, each with a recommended quick action, where in the four an agent files a card or question itself; it costs two model calls per reply. |
| yohey-w/kagemusha | MIT; Python; 16 stars; pushed 2026-11-29 | Markdown forms and scripts for Claude Code and Codex: an approval slip before an outward action, filled into a queue. | Rejection reasons turned into candidate rules a person promotes. | **README worth a look**: for rules and lessons, its README describes each reject reason of an approval slip logged and distilled on a schedule into candidate rules a person promotes into the instructions file; Paperclip's Reflection Coach proposes from issues and comments, not from rejection reasons. |
| crittylabs/critty | MIT; Go; 109 stars; pushed 2026-12-02 | A terminal UI in which an agent opens a review, a question or an approval request with consent items. | Actions approved in advance as consent items, and a standard terminal signal for a waiting agent. | **README worth a look**: for the queue of decisions, its README describes consent items that authorise named actions (push, deploy) in advance, and a terminal escape sequence (OSC 7501) that marks an agent as waiting, which a board that drives TUIs could read instead of guessing. |
| mathijshenquet/macos-agent-inbox | Apache-2.0; Python; 1 stars; pushed 2026-12-02 | An HTTP endpoint on a Mac that takes requests from remote coding agents and asks for Touch ID on each. | A biometric confirmation of the approver and a git commit per decision. | **README worth a look**: for the record of decisions, its README describes each decision confirmed by Touch ID on the person's Mac and committed to a git repository; the Symphony's signed approval attestations come from a project plugin, not from the person's device. |
| inndy/agentdesk | MIT; Go; 0 stars; pushed 2026-10-31 | A Go program with SQLite and a web UI where agents send questions to a local inbox a person answers from a browser or phone. | Unpreselected recommendations, acknowledged notices and deferral. | **README worth a look**: for the queue of decisions, its README describes small choices the Symphony's queue could take: the agent's recommendation shown but never preselected, notices acknowledged apart from decisions, and deferral out of the pending list. |
| tzafrir/human-in-the-loop | MIT; TypeScript; 42 stars; pushed 2026-11-07 | A Claude Code mod in which Claude assigns the person tasks in a My tasks pane and the answers go back to it. | Errands for the person, not only decisions, kept out of the agent's hands. | **README worth a look**: for the queue for a person, its README describes errands only the person can do (a key in .env, a command on their machine) tracked as items whose secrets never pass through the agent; Claude Code only. |
| efrahdz-git/owlid | Apache-2.0; Go; 0 stars; pushed 2026-12-03 | A supervision layer on the hooks of Claude Code, Codex, Cursor and Antigravity that settles shell commands by rules and sends risky ones to a person. | Parsed-command rules on interactive sessions and routing to approvers by role. | **README worth a look**: for approvals across harnesses and several people, its README describes risky shell commands parsed into syntax trees, routed to approvers by role with no self-approval, and a signed hash-chained audit; withhumanai/withhuman (read in code) already routes waiting decisions by level and team, and the README says it is a rewrite with phases 1 to 4 of 6 done. |
| segararai/countersign | Apache-2.0 or MIT; Rust; 0 stars; pushed 2026-11-29 | A self-hosted Rust server that pauses an agent, CI job or sudo call until approvers decide under a policy. | Quorum approval, re-authentication for risky decisions and a signed decision. | **README worth a look**: for several people approving, its README describes M-of-N quorum, separation of persons from workloads, fresh sign-in for high-risk decisions and an Ed25519-signed decision a remote host verifies; Paperclip's resolver policy says who may answer a card but requires no quorum. Early development. |
| asugawara/ukagai | MIT; TypeScript; 1 stars; pushed 2026-11-30 | A local GUI and terminal UI that gathers the questions and plan approvals of several Claude Code and Codex sessions into one inbox. | An undo path per option and revised plans shown as a diff against the last read. | **README worth a look**: for the queue of decisions and plan review, its README describes an undo path the agent attaches to each option and a diff of a revised plan against the version the person last read, for interactive Claude Code and Codex sessions. |
| higherops-inc/decyde | MIT; Python; 1 stars; pushed 2026-12-02 | A local inbox (browser, terminal, optional Telegram) where Claude Code, Codex, Grok, Gemini and Antigravity sessions post questions for the person. | A hook that catches a question left in prose and makes the agent post it. | **README worth a look**: for the queue of decisions over five harnesses, its README describes a Stop hook that sends an agent back once when it ends a turn on a question left in prose instead of posted to the inbox. |
| leonardsellem/paraphe | AGPL-3.0; Python; 1 stars; pushed 2026-11-20 | A small self-hosted MCP server that holds one owner decision until the owner answers by phone or console. | Separate ask and answer credentials, and idempotent asks. | **README worth a look**: for the queue of decisions, its README describes two guarantees: the credential that asks can never answer, and a repeated ask with the same external id returns the existing card. |
| bartawilly/qq | MIT; Python; 1 stars; pushed 2026-11-24 | A question queue kept as Markdown cards in a project's .qq/ folder, with a Claude Code plugin, skill and CLI. | Atomic claim of a question across sessions and an away mode. | **README worth a look**: for decisions kept in git, its README describes a question queue as Markdown cards in the project, claimed by an atomic file move so parallel sessions never ask the same thing twice, and an away mode that turns blocking prompts into cards. |
| ziptie-soft/local-decider | Apache-2.0; TypeScript; 0 stars; pushed 2026-12-02 | A local gateway with a small decision model and YAML policies for routine harness questions. | Automatic decisions measured in shadow mode before they act. | **README worth a look**: for fewer interruptions of the person and for cost, its README describes a local decision model that answers routine permission and routing questions only at high confidence, with policies first run in shadow mode that logs what they would have done. |
| mnema-work/mnema | Apache-2.0; TypeScript; 5 stars; pushed 2026-12-02 | A signed, append-only record of decisions in the repository, served to agent sessions through a plugin and MCP. | Decisions that refuse writes to the paths they govern, and a chain anyone can verify. | **README worth a look**: for the record of decisions, its README describes a signed, append-only chain of decisions in the repository that `mnema verify` checks, and decisions addressed at a path that refuse an agent's write under it; rvdbreemen/adr-kit (read in code) injects the governing decision before an edit but does not refuse the edit or sign the record. |
| mnemehq/mneme | MIT (LICENSE file); Python; 36 stars; pushed 2026-12-03 | A Python CLI and MCP server that keeps a corpus of engineering decisions and turns accepted ones into checks. | Proposal kept apart from authority at the MCP boundary, and an audit of which decisions are enforced. | **README worth a look**: for the record of decisions, its README describes agents that may only propose decisions over MCP while a person accepts at the CLI, and accepted decisions activated as deterministic checks at hooks and in CI; rvdbreemen/adr-kit (read in code) already checks decision rules at commit, so a sheet would mostly re-read that idea; where the corpus is stored is not confirmed. |
| adamgilman/endmark | MIT (LICENSE file); Rust; 1 stars; pushed 2026-11-26 | A Rust CLI and local view that add comments, suggestions and a decision history to a Markdown file. | Review state kept in the file as an append-only, revertible log. | **README worth a look**: for document review and decisions kept in git, its README describes suggestions accepted, rejected and reverted as records inside the Markdown file, with who acted and for whom, under a published format (RFC 0001), in Rust; codesoda/discuss-cli (read in code) already holds agent rewrites as hunks accepted in part. |
| hzhengzhi/commentloop | MIT (LICENSE file); Go; 0 stars; pushed 2026-11-01 | A Go binary with a React front end for a review loop on Markdown between a person and an agent. | Decisions distilled from harness transcripts and bound to the document they concern. | **README worth a look**: for document review and the record of decisions, its README describes sessions from Pi, Claude Code, Codex or Cursor distilled into a 'consensus' bound to a document, which agents read before editing it; the comment loop itself is what codesoda/discuss-cli (read in code) does. |
| lictorate/vanzik | Apache-2.0 (LICENSE file; a hosted version is planned); Go; 22 stars; pushed 2026-12-02 | A policy gate for agent tool calls through an MCP gateway, a model API proxy or SDKs, with a live dashboard and JSON Lines audit. | Tool calls intercepted in the model's response stream. | **README worth a look**: for approval with an audit, its README describes tool calls gated at the model API stream through a proxy, outside any harness, where Paperclip's gateway gates the MCP tools of runs it starts. |
| riskaversetech/toolgate | MIT (LICENSE file); TypeScript; 29 stars; pushed 2026-11-03 | A tool-call classifier as a Claude Code hook, OpenCode plugin or MCP proxy, with static rules and a model score. | A check that a tool call is taking a decision reserved for the person. | **README worth a look**: for the queue of decisions, its README describes an 'unresolved choice' check that sends back to the person a tool call taking a decision the task reserved for them; it needs an outside model key. |
| vela3202019/wisen | MIT; Python; 5 stars; pushed 2026-11-28 | A Python CLI and Claude Code plugin that reflects daily on sessions of several harnesses and proposes instruction changes. | Instruction changes proposed as branches from several harnesses' histories. | **README worth a look**: for dreaming and lessons across harnesses, its README describes a daily reflection over eight harnesses' histories and git commits, with instruction changes proposed as git branches a person merges; its claim that later sessions show whether a fix helped is not confirmed. |
| timoncool/satori | MIT; Python; 7 stars; pushed 2026-12-03 | An MCP server and hooks for Claude Code that turn corrections and fixes in transcripts into skill drafts. | Aging of learned skills by use and a remembered skip list. | **README worth a look**: for lessons from corrections, its README describes capture at the moment of a correction, a remembered list of rejected candidates, and aging of unused skill drafts (stale after 30 days, archived after 90); Claude Code only, beta. |
| timoncool/dream-skill | MIT; HTML; 4 stars; pushed 2026-12-03 | Two Claude Code skills: one proposes memory consolidation as an HTML report, the other applies the checked items. | A memory review a person ticks item by item, with rollback. | **README worth a look**: for dreaming, its README describes a memory review written as a checklist a person ticks, applied after a full snapshot with rollback, with nothing called stale without a file or grep check; Claude Code only, beta. |
| kgarbacinski/rem | MIT; Python; 0 stars; pushed 2026-11-10 | A Claude Code plugin and CLI that reviews past sessions and proposes fixes to the agent's memory as a diff to approve. | Each memory change required to quote its transcript evidence. | **README worth a look**: for dreaming and episodes, its README describes a check in plain code that every proposed memory change quotes the transcript it rests on, before a second model call trims it; Claude Code only. |
| mvplab-ai/agentdream | MIT; Python; 34 stars; pushed 2026-12-01 | A dependency-free Python CLI that reorganises an agent's memory store from recent transcripts into a new store and a report. | Partial acceptance of a consolidation, with undo. | **README worth a look**: for dreaming over memory in files, its README describes a consolidation of any Markdown memory folder written beside the input, accepted in part by operation, type or confidence, with restore, and runnable with no model. |
| reflexioai/claude-smart | Apache-2.0; Python; 798 stars; pushed 2026-12-02 | A plugin for Claude Code, Codex and OpenCode that learns project preferences and skills from corrections. | Rules promoted across projects, and a citation of the rule applied in each reply. | **README worth a look**: for rules across projects and harnesses, its README describes project rules rolled up into shared ones across projects, and replies that cite which rule shaped them, shown on a local dashboard; Claude Code, Codex and OpenCode. |
| alchaincyf/darwin-skill | MIT; HTML; 7,138 stars; pushed 2026-11-18 | A skill and script that improves other skills by a ratchet of blind comparisons. | Blind A/B judging with a held-out set. | **README worth a look**: for testing a skill change before it is kept, its README describes blind comparison by independent judges on a held-out prompt set, kept only if strictly better and reverted in git otherwise; microsoft/skillopt (read in code) gates on a mean score with no blind judging. |
| tardigrde/agent-skill-eval | MIT; Python; 4 stars; pushed 2026-11-16 | A framework that runs real agent CLIs on test prompts with and without a skill. | Interval statistics and cost per arm for a skill change. | **README worth a look**: for testing a skill change across Claude Code, Codex and OpenCode, its README describes runs with and without the skill in a container per trial, with pass^k, Wilson intervals, negative controls and tokens and cost per arm, the noise control skillopt's gate lacks by its sheet. |
| slowdini/eval-magic | MIT; Rust; 3 stars; pushed 2026-11-30 | A Rust CLI that runs the same task with and without a skill edit and grades both. | A two-arm skill test that drives several harnesses. | **README worth a look**: for keeping or reverting a skill edit, its README describes a controlled two-condition run that builds isolated workspaces and dispatches Claude Code, Cline, Codex or OpenCode itself; written in Rust. |
| murat4760/skill-hardener | MIT; 1 stars; pushed 2026-11-26 | An agent skill for Claude Code, Codex CLI and Antigravity that hardens a SKILL.md against an adversarial eval set. | A noise floor and one change per round. | **README worth a look**: for testing a skill change, its README describes a method a dream task could follow with no service: an eval set built to break the skill, three blind judges with a noise floor, one change per round, and a locked hold-out. |
| arm-pz/harness-audit | MIT; Python; 0 stars; pushed 2026-11-13 | An agent skill with two scripts that audits instruction files, hooks, MCP servers and skills. | Rule removals proposed from session evidence. | **README worth a look**: for refactoring rules, its README describes corrections repeated across Claude Code sessions with no rule for them, duplicate, contradictory, stale or unenforced rules flagged, removals proposed as well as additions, and a closing list of what was not checked. |
| jkubo/gaius | Apache-2.0; Python; 3 stars; pushed 2026-11-14 | A Python memory tool that extracts facts from four harnesses' sessions and injects them per task. | Spaced-review confirmation of memories and memory-backed action gates. | **README worth a look**: for memory with lessons, its README describes human confirmation of extracted facts by a spaced-review quiz, and memory-backed hard gates that refuse actions such as force-push. |
| amap-ml/skillclaw | MIT (LICENSE file); Python; 2,788 stars; pushed 2026-10-21 | A Python system that evolves SKILL.md skills from real sessions captured at a local model proxy. | Skills merged and deduplicated across a group's sessions. | **README worth a look**: for several people's sessions feeding one skill library, its README describes a model proxy and shared storage pooling sessions of several people, agents and machines, with skills merged and deduplicated; tencentcloud/tencentdb-agent-memory (read in code) already captures team sessions at a proxy and extracts skills. |
| voku/agent-learning | MIT (LICENSE file); PHP; 3 stars; pushed 2026-12-02 | A PHP CLI that keeps an agent's learning as JSON records in the repository, approved by a person. | A validated-finding state and lessons promoted into checks. | **README worth a look**: for the record of decisions and lessons, its README describes an observation validated before it becomes a proposal, guidance promoted into a static-analysis or test constraint, and usage history that proposes retiring guidance, all as files in git; PHP. |
| micmurawski/honed | Apache-2.0 stated in its README; no LICENSE file found; Python; 0 stars; pushed 2026-11-22 | A Python framework that rates and rewrites a project's instruction files from five harnesses' sessions. | Per-line ratings and versioned configuration releases. | **README worth a look**: for dreaming on instruction files, its README describes a rating per line of CLAUDE.md, AGENTS.md and skills against what happened, kept in a git-tracked journal, with versioned releases of the whole configuration; no LICENSE file, its README states Apache-2.0. |
| leandromaiam-code/self-learning-agent | MIT (LICENSE file); JavaScript; 0 stars; pushed 2026-11-25 | A Claude Code skill and Node script that reads finished Claude Code and Codex sessions and creates skills from repeated work. | Real past sessions, one held out, as the test set for a new skill. | **README worth a look**: for dreaming, its README describes a skill made only for work seen in three or more sessions over two or more weeks, tested against those past sessions including one held out, and shipped only if it solves all of them. |
| gethrbr/deckhand | MIT (LICENSE file); the optional team sharing is a hosted service; 3 stars; pushed 2026-11-13 | A set of Markdown skills for Claude Code, Codex and Cursor that mine corrections and review comments into rules. | Rules from pull request reviews and a rubric score for instruction files. | **README worth a look**: for rules and lessons, its README describes rules drafted from corrections repeated across sessions and from repeated pull request review comments, and an audit of memory lines the code proves wrong; Markdown skills only, with team sharing through its maintainers' hosted service. |
| imyesobo/code-review-skills-generator | MIT (LICENSE file); TypeScript; 0 stars; pushed 2026-11-18 | A Node CLI that turns pull request review comments into instruction and skill files. | What reviewers keep asking for, as path-scoped rules. | **README worth a look**: for lessons, its README describes pull request review comments from GitHub and Azure DevOps clustered into path-scoped instruction files with stable rule ids, regenerated incrementally. |
| riponcm/projectmem | MIT (LICENSE file); Python; 886 stars; pushed 2026-11-28 | A local memory layer with an MCP server that records issues, attempts, fixes and decisions as typed events in the repository. | Failed attempts tied to files and warned about before they repeat. | **README worth a look**: for episodes and lessons, its README describes failed fix attempts recorded per file in .projectmem/ inside the repository and raised before an edit or commit repeats them. |
| liza-studio/skillmem | Apache-2.0 (LICENSE file); Python; 13 stars; pushed 2026-11-08 | A local skill and memory layer for Claude Code and Codex on SQLite with hooks and MCP tools. | Lessons scored by outcome and aged. | **README worth a look**: for lessons, its README describes a skill's strength raised only by outside evidence such as a passing test, lowered by failure and faded when unused, with rule status granted only by the owner and edits on a hash chain. |
| meat-daemon-404/agent-immune | MIT (LICENSE file); TypeScript; 6 stars; pushed 2026-12-01 | A TypeScript tool that captures failed-then-fixed tool executions as reusable lessons. | A committed lockfile of verified fixes shared by a team. | **README worth a look**: for episodes turned into shared lessons, its README describes failed-then-fixed tool executions captured across seven harnesses and compiled into a checksummed lockfile committed to git for teammates and CI. |
| samplexbro/agentsmesh | MIT (LICENSE file); TypeScript; 31 stars; pushed 2026-11-27 | A CLI that keeps agent settings once in .agentsmesh/ and generates each tool's native files. | One settings source for eight harnesses, with a drift check. | **README worth a look**: for direct support for several harnesses, its README describes rules, commands, skills, MCP servers, hooks and permissions kept once and generated into eight tools' native files with a CI drift check; the Symphony's init writes for Claude and Codex only. |
| agenttoolkit/altk-evolve | Apache-2.0 (LICENSE file); Python; 143 stars; pushed 2026-11-30 | A Python library and service from IBM Research that turns past agent trajectories into guidelines retrieved for later tasks. | A memory measured on held-out tasks. | **README worth a look**: for lessons drawn from episodes, its README describes guidelines from past trajectories in a shared store with conflict resolution and reports held-out gains (AppWorld completion from 50.0% to 64.3% with a GPT-4.1 agent); a Python service with its own vector store. |
| agnostai/improvemyagent | MIT (LICENSE file); TypeScript; 5 stars; pushed 2026-11-02 | An npx CLI and skill from a company that reads local session history and proposes AGENTS.md rules. | A later check that an applied rule stopped the mistake. | **README worth a look**: for lessons, its README describes corrections repeated in separate sessions of five harnesses turned into a few AGENTS.md rules, written only on --apply, and a weekly re-run that reports whether each applied rule stopped the mistake. |
| musbabaff/rulebench | MIT (LICENSE file); TypeScript; 1 stars; pushed 2026-12-02 | An npm CLI and GitHub Action that lints instruction files and tests a candidate rule against a control. | A keep, prune or drop verdict per rule from paired runs. | **README worth a look**: for testing a rule before it is kept, its README describes control and treatment runs in two worktrees with a verify command, scored into keep, prune or drop by pass rate, tokens and diff scope; which agent CLIs it drives is not confirmed. |
| nvidia/skillevaluator | Apache-2.0 (LICENSE file); Python; 4,773 stars; pushed 2026-12-03 | A Python CLI from NVIDIA that checks skills with static rules and measures their effect on runs. | Skill lift against a baseline, as a merge gate. | **README worth a look**: for testing a skill change, its README describes skill lift measured by running an agent with and without the skill, 500 static rules, and a CI template that gates skills before merge. |
| alifurkangokce/driftlint | MIT (LICENSE file); TypeScript; 62 stars; pushed 2026-10-13 | An npx CLI that finds claims in instruction files the code no longer supports, with a reviewed-memory mode. | Agent-proposed memories with evidence pointers, approved by a person. | **README worth a look**: for a queue of memories for a person, its README describes memories proposed with a file-and-line evidence pointer, approved or rejected one by one and synced into instruction files; tryatlas/atlas (read in code) re-checks code citations on read, so the addition is the approval step. |
| agent-sh/agnix | MIT or Apache-2.0 (LICENSE-MIT and README); Rust; 508 stars; pushed 2026-12-02 | A Rust linter and language server for agent configuration files. | A lint for skill, hook and instruction files. | **README worth a look**: for refactoring rules and skills, its README describes a Rust linter and language server for CLAUDE.md, AGENTS.md, SKILL.md, hooks and MCP files with autofix, which a dream could run on what it proposes. |
| oliver-zehentleitner/keep-the-why | MIT (LICENSE file); JavaScript; 240 stars; pushed 2026-12-01 | A skill that records why code changed as versioned Markdown in the repository. | Decisions rebuilt from history, with maintenance of old entries. | **README worth a look**: for the record of decisions, its README describes rationale recovered from git history, issues and code, and maintenance of old entries (contradictions resolved, superseded entries marked); a skill only. |
| aaronz345/codebase-argus | MIT (LICENSE file); TypeScript; 60 stars; pushed 2026-11-09 | A Next.js app, CLI and GitHub App that reviews pull requests, CI failures and fork syncs from one body of evidence. | A risk report on an upstream sync, judged by several harnesses. | **README worth a look**: for following an upstream, its README describes judging whether a fork can safely take upstream (ahead and behind, projected conflicts, fork commits already upstream) and handing the evidence to several harnesses for agreement, read-only by default. |
| matzkoh/pinskills | MIT (LICENSE file); JavaScript; 0 stars; pushed 2026-11-21 | A Node CLI that pins third-party agent skills to commits and reviews every upstream change. | A review-then-approve gate before a shared skill moves. | **README worth a look**: for following upstream for shared skills, its README describes each upstream change to a pinned skill reviewed by static rules and two isolated model reviewers before a person approves moving the pin; Paperclip keeps versioned skills but reviews no upstream change. |
| falsefoundation/taskset | MIT (LICENSE); TypeScript; 1 stars; pushed 2026-12-02 | A workspace of linked Markdown kinds (stories, decisions, lessons, concerns, tasks) in .taskset/ with a CLI and skill. | Concerns with a review cadence. | **README worth a look**: for decisions and lessons beside tasks, its README describes concerns that carry a review cadence, close to a scheduled review of past work, among linked Markdown kinds in the repository. |
| foxfire1st/agents-remember | MIT (LICENSE); Python; 43 stars; pushed 2026-12-02 | A memory kept in its own git repository with a note per source file and rules tied to code. | A landing check that code and memory agree. | **README worth a look**: for rules and memory, its README describes each rule tied to all the code that expresses it, in a memory repository of its own, and agents in separate roles that let a change land only when code and memory agree. |
| archgate/cli | Apache-2.0 (LICENSE file); TypeScript; 78 stars; pushed 2026-12-01 | A CLI that keeps ADRs as Markdown in .archgate/adrs/ with optional TypeScript rule files checked in CI. | A decision with its own machine check written as code. | **README worth a look**: for the record of decisions, its README describes each ADR paired with a .rules.ts file whose checks fail CI at a file and line, and agents that write new patterns back into ADRs; rvdbreemen/adr-kit (read in code) carries regex rules in the record, so this is a second, code-based rule format. |
| ian-stetsenko/lore-protocol | MIT; TypeScript; 36 stars; pushed 2026-11-30 | A CLI for a protocol that keeps decision context in commit trailers. | Decisions that travel with each commit. | **README worth a look**: for the record of decisions, its README describes constraints and rejected alternatives written into commit messages as git trailers and queried by people and agents, a format that fits the Symphony's own use of trailers. |
| evintunador/conversation-ledger | MIT; TypeScript; 2 stars; pushed 2026-11-09 | A tool that appends coding-agent conversations to git notes anchored to commits. | Conversations kept on the commit across squash merges. | **README worth a look**: for episodes, its README describes the conversation behind a change kept as git notes on the commit and re-anchored onto squash commits, which fits a squash landing. |
| evolvehq/docflow | MIT; JavaScript; 17 stars; pushed 2026-10-22 | A plugin of skills for ADR-driven projects across eight harnesses. | One ADR pipeline shared by several repositories. | **README worth a look**: for decisions and pipelines shared by projects, its README describes one set of ADR lifecycle skills (author, queue, ship, audit) run on eight harnesses and federated across repositories. |
| tikalk/adlc-team-skills | MIT; Python; 147 stars; pushed 2026-12-02 | Agent skills that load a team's rules from a separate git repository on demand. | Rules shared by projects and loaded one at a time. | **README worth a look**: for rules shared by projects, its README describes one rules repository reviewed by pull request, injected at session start as a one-line index and loaded rule by rule when a task matches. |
| henriquesakata/cerne | Apache-2.0 (LICENSE); Go; 7 stars; pushed 2026-12-02 | A Go CLI, MCP server and dashboard that keeps features, ADRs and runbooks in a separate git repository. | A projection of current decisions for agents, with approval refused to agents. | **README worth a look**: for the record of decisions, its README describes an event log in a separate repository projected into a folder agents read, where a superseded decision drops out of the projection but stays in history, and approving a spec is refused from an agent session; rvdbreemen/adr-kit (read in code) covers path delivery. |
| cometweb-io/whykit | Apache-2.0 (LICENSE); Python; 2 stars; pushed 2026-12-01 | A Python CLI and MCP server that keeps decisions and cited sources as Markdown in git, scoped to paths. | The decisions a diff touches, listed per change. | **README worth a look**: for the record of decisions, its README describes `whykit affected` listing the decisions a change touches, those whose cited source was retired, and files no decision covers; rvdbreemen/adr-kit (read in code) measures drift on a cadence, this does it per change. |
| santyagoseaman/sidegraph | Apache-2.0 (LICENSE); Python; 2 stars; pushed 2026-12-03 | A plugin and MCP server that anchors decisions and gotchas to code locations. | Decisions found at the code they concern. | **README worth a look**: for decisions and lessons, its README describes decisions, rejected alternatives and gotchas captured during work and anchored to code so a later session finds them there, on six harnesses; where they are stored is not confirmed. |
| getopencrawl/opencrawl-core | Apache-2.0 (LICENSE file); TypeScript; 93 stars; pushed 2026-11-30 | Shared search and coordination for a team's coding agents, self-hosted or hosted. | Search across every teammate's agent sessions. | **README worth a look**: for memory shared by several people, its README describes search across the captured sessions of every teammate's agents on a self-hosted server with local accounts, team-visible by default with opt-in capture. |
| eternalnight996/memory-eternal | MIT; JavaScript; 237 stars; pushed 2026-12-03 | A local SQLite memory store with a human review gate, served to several harnesses over MCP. | A person's approval before agents can recall a memory. | **README worth a look**: for memory with approval, its README describes each memory write held in a review queue until a person approves, rewrites, rejects or archives it, with an audit chain and a recycle bin. |
| modelscope/ultron | Apache-2.0; Python; 198 stars; pushed 2026-10-26 | A service from ModelScope where agents share tiered memories, skills and harness blueprints. | Skills crystallised from memories with a no-regression gate. | **README worth a look**: for dreaming, its README describes memories clustered into multi-step skills, re-formed when new evidence arrives, behind a gate that an evolved skill cannot score lower. |
| openbmb/pilotdeck | AGPL-3.0; TypeScript; 5,055 stars; pushed 2026-11-27 | A workspace-based agent desktop from a university lab and companies, with memory and skills per project. | Memory traceable to its effect, and rollback of a consolidation. | **README worth a look**: for memory with dreaming, its README describes memory entries traceable to the answer they influenced and a dream consolidation with one-click rollback; it is its own agent, not a manager of Claude Code or Codex. |
| tencent-hunyuan/hy-memory | Apache-2.0; Python; 2,060 stars; pushed 2026-11-21 | A memory engine and SDK from Tencent Hunyuan with pipelines for chat, work and coding. | Coding transcripts of several harnesses in one store, with a diff-chain memory. | **README worth a look**: for episodes and nightly review across harnesses, its README describes a desktop and CLI that gather the transcripts of five coding harnesses into one store, with a diff-chain memory for code and a nightly evolve; it needs Neo4j, Memgraph or Qdrant. |
| iwcdoit/anchored-memory-mcp | MIT; Python; 23 stars; pushed 2026-12-02 | A team memory service for Claude Code, Codex and Cursor with notes anchored to code. | A CI check for lesson anchors that drifted. | **README worth a look**: for lessons, its README describes notes anchored to source paths and methods with verification steps and a CI check that flags anchors that drifted after refactors; tryatlas/atlas (read in code) re-checks citations when read, this checks in CI. |
| cano721/ai-harness | MIT (LICENSE file); Shell; 1 stars; pushed 2026-12-03 | A plugin for Claude Code and Codex that harvests repeated corrections into rule changes and tracks their effect. | Rules reverted when they do not reduce the mistake. | **README worth a look**: for rules from repeated mistakes, its README describes each applied rule recording its expected effect, later runs strengthening or reverting it by recurrence, and draft pull requests for shared rules; Korean docs; linuxdynasty/debrief, marked worth a sheet, covers after-the-fact measurement over more harnesses. |
| h11roki/toriage | MIT (LICENSE file); Python; 0 stars; pushed 2026-11-19 | A plugin for Claude Code and Codex with a local dashboard for deciding on pull requests agents opened. | Send-back into the conversation that made the pull request. | **README worth a look**: for the queue of decisions, its README describes an agent's report on its pull request with line counts taken from GitHub, and 'send back' that resumes the exact Claude Code or Codex conversation with the reason. |
| newlightlw/agent-team-memory | MIT (LICENSE file); Python; 3 stars; pushed 2026-10-30 | A team memory in a separate git repository with skills, rules and an MCP server. | A person-approved inbox into a git-kept team memory. | **README worth a look**: for memory with decisions and lessons, its README describes typed entries kept as Markdown in a git repository of their own, shared by five harnesses, with agent output approved by a person from an inbox; Chinese docs. |
| chibineko206/agent-casebook | MIT (LICENSE file); Python; 0 stars; pushed 2026-11-26 | A template repository that records Claude Code work per case with hooks and an HTML dashboard. | A split between upstream-owned files and user records. | **README worth a look**: for following an upstream, its README describes a template whose own files are updated from upstream by one script without touching the user's records, a small working answer to folding in upstream updates; Japanese docs. |
| pgmnemo/pgmnemo | Apache-2.0 (LICENSE); PLpgSQL; 8 stars; pushed 2026-10-29 | A PostgreSQL extension holding agent memory as lessons with hybrid recall. | Lessons scored by later outcomes inside PostgreSQL. | **README worth a look**: for lessons in the Symphony's database kind, its README describes a PostgreSQL extension in PL/pgSQL holding lessons with a role, a commit as provenance and a confidence adjusted by recorded outcomes, with consolidation and undo. |
| brain0-ai/brain0 | Apache-2.0 (LICENSE); Rust; 278 stars; pushed 2026-11-10 | A tool that links commits to agent prompts and files read, with drift detection and a daily triage report. | Commits traced to prompts and files read. | **README worth a look**: for the record of what produced code, its README describes a graph built without hooks from git history and Claude Code and Codex transcripts, linking each commit down to the function to the prompts behind it and the files the agent read. |
| hsuanshao/teamagentmemory | Apache-2.0; Rust; 39 stars; pushed 2026-11-13 | A self-hosted team memory service in Rust and TypeScript for Claude Code, Codex and other MCP clients. | Private member memory distilled into team memory. | **README worth a look**: for memory for several people, its README describes per-member private facts distilled into shared team memory, procedures promoted to team skills on a person's approval, and teams isolated by one authorization layer, on PostgreSQL to scale. |
| mikek184/recollect | Apache-2.0; Rust; 20 stars; pushed 2026-10-20 | A self-hosted memory service in Rust on PostgreSQL for Codex, Claude Code and OpenCode sessions. | Planned-file announcements between sessions on different machines. | **README worth a look**: for memory and coordination, its README describes sessions on different machines announcing their scope and planned files before their work collides, beside cited memory and skills published once to every host; Rust and PostgreSQL. |
| hupe1980/devplane | MIT OR Apache-2.0 (LICENSE-APACHE, LICENSE-MIT); Rust; 1 stars; pushed 2026-10-11 | A Rust CLI that starts an agent on a change in a worktree, runs the repository's gates and puts the evidence before a person. | Weakened checks shown first in a review. | **README worth a look**: for the review of a diff and the queue of decisions, its README describes a review that shows the checks an agent weakened before the rest of the diff, and a trust step that lists a repository's hooks and MCP servers before use; Rust with a desktop window. |
| madiyarzm/TraceBack | MIT; TypeScript; 6 stars; pushed 2026-12-01 | A VS Code extension that checks what each Claude Code request actually did. It holds risky steps until the person approves them. | One approval inbox across agents, and a verdict for each request based on what was checked, by its README. | **README worth a look**: Its README describes a verdict for each agent request, built from checks such as tests re-run and tests not weakened. Risky steps wait for approval in one inbox shared by every agent, and a single request can be reverted. The shared approval inbox bears on the owner's decision queue. It works with Claude Code only. |
| huynguyen294/ai-artifacts | MIT; TypeScript; 3 stars; pushed 2026-12-02 | A VS Code extension for reviewing documents written by AI agents, with inline comments over several rounds. Work sessions group documents and instructions, and several agents can join one. | Review rounds on agent-written documents, and sessions of documents passed between agents, by its README. | **README worth a look**: Its README describes inline comments and repeated review rounds on plans, specs and proposals written by agents. Work sessions keep documents and shared instructions together so another agent can continue the work. This bears on the owner's document review. The README says the project was built by vibe coding. |
| trading-programmer/kepler | Apache-2.0; JavaScript; 3 stars; pushed 2026-12-03 | A personal engineering aide that shows every Claude session on one screen and keeps a knowledge net of what the person and their code know. Instances share what they learn as general lessons over Nostr, and a team can keep its own circle on its own relay. | Lessons shared between people's instances, marked unverified when they arrive, and a team circle that acts as a shared memory. Also plugins for Jira, GitHub, Jenkins and Microsoft Teams, and a daily budget, by its README. | **README worth a look**: The shared memory of lessons bears on the owner's memory layer. But it works with Claude only, is at version 0.4 and was created 2026-11-29, so its README is the thing to read first. |
| pairgate/pairgate | GPL-3.0-or-later; Python; 0 stars; pushed 2026-11-28 | A Python tool, hosted on GitLab (gitlab.com/pairgate/pairgate), that pairs a lead agent and a review agent on one GitLab issue. It gates merges on an approval of the exact commit. | An approval record kept in the forge's issue notes and enforced at merge, by its README. | **README worth a look**: Its README says an ownership record kept in GitLab issue notes, and a merge gate that refuses an MR unless an approval names its current commit and is not a self-approval. This is close to the Symphony's stamps. |
| NicolasPrimeau/artel | MIT (LICENSE.md); Python (inferred from pyproject.toml; API refused); 9 stars; pushed 2026-11-09 | A self-hosted memory service that agents and people write into. A plugin surfaces one relevant note when an agent is about to touch something. | A background pass that consolidates memory between sessions. None of the four compared systems is described with one, by its README. | **README worth a look**: Its README describes a shared notepad for a fleet of agents, written to by sessions on their own, with a background 'archivist' that merges duplicates, resolves contradictions and decays what stopped being true while no one is working. That is the 'dreaming' review of past work the owner asked about. One container with HTTP and MCP, self-hosted. |
| pablozr/xemnas | MIT; Rust; 2 stars; pushed 2026-11-30 | A local desktop app in Rust and GPUI that turns the decisions coding agents make into a versioned, searchable project memory. Rules in force reach the agent through context and a read-only MCP server. | Decisions mined from sessions with their evidence, which the Symphony's hand-written decision cards do not do, by its README. | **README worth a look**: It proposes decisions it finds in agent sessions, with evidence from the conversation or diff. You confirm, adjust, defer or reject each one. Kept decisions are versioned, can supersede or conflict with others, and go back into the agent's context within a token budget. This bears on the decision record. The README says it is early and works end to end only on Windows with OpenCode and Claude Code. |
| nickallevato/paperclip-tickler | LICENSE: MIT; TypeScript; 19 stars; pushed 2026-11-24 | a Paperclip page gathers approvals and agent questions across companies, with due dates and answers on each row. It also shows agent activity, stalled runs and token use per company. | Its README describes a dated, cross-company decision queue with approve, reject, reply and option choices in place. This could inform triage for a person if Paperclip is retained. | **README worth a look**: a dated decision queue across companies bears on the owner’s decision backlog; it is a Paperclip plugin and depends on keeping that system. |
| govctl-org/govctl | LICENSE: MIT; Rust; 280 stars; pushed 2026-12-03 | a governance CLI keeps RFCs, ADRs, work items, verification guards and conformance cases as repository files. Requirements and design choices connect to guarded execution. | Its README describes RFC and ADR lifecycles tied to work items and executable completion gates. This could extend a decision record in git with those lifecycles and guards. | **README worth a look**: RFC and ADR lifecycles and executable gates could add to the Symphony’s existing decision record in git. |
| JingxuanC/causal-memory | LICENSE: Apache-2.0; Rust; 112 stars; pushed 2026-11-04 | an agent memory store on SQLite combines facts, time-bounded state and causal edges from decisions to outcomes, with recall of why choices succeeded or failed. | Its README describes decisions linked to outcomes, warnings before repeating failed actions, and consolidation modeled on sleep replay. This could inform lessons and “dreaming” review as a memory component. | **README worth a look**: decision-to-outcome memory and consolidation bear on lessons and dreaming; it is a library and MCP server rather than an orchestration system. |
| concilium-mcp/web-server | Apache-2.0; Python; 30 stars; pushed 2026-11-25 | A self-hosted team notes workspace on PostgreSQL with pgvector that agents read and write through MCP. | Agent write-back into team documents with versioning and duplicate warnings, by its README. | **watch**: For memory, documents and several people it is aimed at the right need, but most of it is in Paperclip already (wiki with backlinks, consent before an agent's profile changes, per-task cost). |
| rotorstar/hitl-protocol | Apache-2.0; TypeScript; 13 stars; pushed 2026-10-06 | An open specification for a service that needs a person's decision to return a review URL the agent forwards and polls. | A tool-neutral wire format for a decision page. | **watch**: for decisions asked by outside services it proposes a wire format (HTTP 202 with a review URL the agent forwards), not tied to one tool; its README is mainly a specification and how much working code ships is not confirmed. |
| midcityhandyman/correction-distiller | MIT; Python; 0 stars; pushed 2026-11-24 | A Python library and CLI that turns a person's repeated corrections of an agent into proposed rules waiting for approval. | Proposed rules with verbatim evidence checked against what was said. | **watch**: for rules and lessons, its README describes repeated corrections clustered into proposed rules whose verbatim quotes are checked before a named person approves them, but the shipped drafter is an offline mock, the real model client has not run against a live endpoint, and it is not written for coding agents. |
| sigil-sons/mattermost-plugin-stakeholder-questions | MIT; Go; 0 stars; pushed 2026-11-18 | A Mattermost plugin through which an agent posts question packs to several respondents. | One decision collected from several stakeholders with quorum. | **watch**: for several people answering one agent, its README describes question packs sent to several named respondents with quorum and hidden answers, but it runs only in Mattermost and the README says it awaits review before its makers use it. |
| failproofai/failproofai | MIT (LICENSE file; the search API reports NOASSERTION); the audit service is hosted; TypeScript; 10,498 stars; pushed 2026-12-02 | A CLI that hooks twelve harnesses and acts on any hook event with one policy API. | One enforcement layer written once for twelve harnesses. | **watch**: for rules across harnesses, its README describes one policy API applied through the hooks of twelve harnesses (block, steer, send back), but audits of history go through its hosted cloud and how much works without it is not confirmed. |
| theurian/theurian | Apache-2.0 (LICENSE); Python; 6 stars; pushed 2026-12-03 | A local daemon that serves approved team decisions and constraints to any MCP client. | Approval by a person as the only way into the record, and a validity window per decision. | **watch**: for the record of decisions, its README describes approved decisions with rejected alternatives, a validity window and a source anchor, with no MCP tool able to write approved knowledge; alpha. |
| learningnodes/elen | AGPL-3.0; TypeScript; 10 stars; pushed 2026-11-25 | An MCP server that records a coding agent's decisions with their limits, locally or on a hosted service. | Decisions attributed to a named bot and superseded explicitly. | **watch**: for decisions and named agents, its README describes decisions attributed to named agents and superseded explicitly, but its hosted mode runs on its maintainers' service and what the local mode covers is not confirmed. |
| livewithlively/lively | AGPL-3.0; TypeScript; 15 stars; pushed 2026-12-02 | A self-hosted 'agent OS' that gathers a team's documents, conversations, code and decisions into one context store. | Outdated facts and replaced decisions detected in team knowledge. | **watch**: for decisions across a team, its README describes a context store that marks a decision replaced when a later one changes it and feeds each teammate's agent, but it is a broad 'agent OS' with a managed service beside the AGPL core, and what the self-hosted core holds is not confirmed. |
| pizza-bot-app/pizza-bot | Apache-2.0 (LICENSE, Apache License Version 2.0); 581 stars; pushed 2026-12-02 | A local-first inbox for long-running agent work: finished work lands in an Unread queue and approval requests that persist land in an Action queue. An Electron app, a browser client and a terminal CLI all talk to one api-server over HTTP and SSE. Its README says it was developed at Amazon. | An approval queue that survives disconnects, runs that resume from checkpoints, cron and webhook triggers, skills as subagents limited to their own tools, and long-term memory, with one server behind three clients, by its README. | **watch**: The Action queue bears on a queue of decisions for a person. But it runs its own agent on model APIs, not on the coding harnesses, so it is a pattern to watch rather than a candidate. |
| __alexander__/anathem | MIT; Rust; 0 stars; pushed 2026-11-29 | A Rust CLI, hosted on GitLab (gitlab.com/__alexander__/anathem), where agents save what they learned and find it again in later sessions. | A memory store that needs no model, smaller than Orkas's memory, by its README. | **watch**: Its README says a local memory for Claude Code and opencode in one binary with SQLite, with no model call when it writes. It keeps lessons only, no decisions or rules. github.com/alexander-ae/anathem is a build mirror. |
| leidarljos/ljos | MIT; Rust; 0 stars; pushed 2026-12-03 | A Rust tool that gives coding agents a memory of lessons and a shared ticket queue, both kept as plain files. It also warns before risky shell commands. | Lessons written by a person and shared across several harnesses, by its README. | **watch**: A person writes lessons, and a lesson is shown to the agent when a later prompt bears on it. Tickets are claimed one agent at a time in git, and one command registers both with Claude Code, Cursor and Codex. No model writes lessons, and it keeps no decisions or episodes. It is small and young. |
| langchain-ai/langmem | MIT; Python; 1,796 stars; pushed 2026-11-16 | Its saved README describes Python primitives for extracting memories and refining prompts with any storage system, plus native LangGraph integration. | A separation between storage-independent memory primitives and framework-integrated tools, with background extraction, consolidation and updating described as a component design. Implementation, activation, review gates and coding-harness compatibility were not checked. | **README worth a look**: for episodes, lessons and background consolidation, inspect its storage-independent memory API as a component design. The LangGraph example does not justify exclusion; code behavior, harness integration and a complete orchestration system remain unverified. |

### Skipped

| Repository | Licence, language, stars, activity dates | What its README says it does | Why it is skipped |
|---|---|---|---|
| iflytek/skillhub | Apache-2.0; Java; 5,519 stars; pushed 2026-12-02 | A self-hosted registry of agent skill packages for an organization, with versions, access roles and audit logs. | For skills shared by projects and named agents, Paperclip's company skill library already keeps immutable skill versions assigned to agents with the version each run used, and SkillHub would add a separate Java service with its own database, against the owner's one backend. |
| sageox/ox | MIT; Go; 68 stars; pushed 2026-12-02 | A CLI that loads a team's decisions, conventions and session history into every coding-agent session and records sessions back. | For team memory on the owner's own infrastructure it fails: its README now says the shared history always lives on sageox.ai and no self-hosted ledger exists. |
| thruwire/foreman | MIT; Python; 848 stars; pushed 2026-10-15 | Its README says it is a supervisor above coding-agent workers (Codex, OpenCode, Hermes, dcode, Pi) that scores completion, requirements, test evidence, worker health and the need for a person with an outside decision model, then continues, steers, stops, retries or finishes. | for the queue of decisions, it is an automatic screen ahead of the person, like doordash-oss/agentic-orchestrator's confidence threshold, read in code; its scores come from outside decision services, and Claude Code is not among its workers |
| thedotmack/claude-mem | Apache-2.0; TypeScript; 121,293 stars; pushed 2026-12-02 | A memory plugin for Claude Code and other hosts in which a second agent takes notes as the coding agent works. | Memory: notes live in the per-user Claude-Mem directory, not in the repository, with a paid hosted observer as the default path, and nothing about decisions or rules that a file in the repository does not already hold. |
| mem0ai/mem0 | Apache-2.0; Python; 69,925 stars; pushed 2026-11-27 | A memory layer of extracted facts for users, sessions and agents: library, self-hosted server or cloud. | Memory: it stores fact rows for personalization in its own store, not a project's decisions or rules in files, and Paperclip already connects it as a memory provider. |
| topoteretes/cognee | Apache-2.0; Python; 33,799 stars; pushed 2026-12-02 | A Python platform that builds a knowledge graph from documents, code and conversations. | Memory: it keeps memory as a graph in its own stores, not as files in the repository, and Paperclip already connects it as a memory provider. |
| supermemoryai/supermemory | MIT; TypeScript; 31,935 stars; pushed 2026-12-01 | A memory and context engine that extracts facts, keeps user profiles and forgets expired facts. | Memory: it models users and connectors in its own store, not a project's decisions in files, and Paperclip already connects it as a memory provider. |
| rohitg00/agentmemory | Apache-2.0; TypeScript; 30,732 stars; pushed 2026-11-30 | A local Node server that captures coding sessions from many harnesses and makes decisions and fixes searchable. | Memory: it keeps memory under the per-user AgentMemory directory behind a server, and its capture and handoffs are what ai-memory does with Markdown in git. |
| memorilabs/memori | Apache-2.0 (GitHub reports NOASSERTION); Python; 17,876 stars; pushed 2026-10-03 | An SDK that captures memory from conversations and agent execution into its cloud or a database. | Memory: its quickstart needs its hosted cloud's API key and stores memory in a database, not files in the repository. |
| nevamind-ai/memu | Apache-2.0 (GitHub reports NOASSERTION); Python; 14,650 stars; pushed 2026-12-01 | A memory wiki shared across agents and devices, kept in SQLite, Postgres or its cloud. | Memory: its store is SQLite or Postgres under the home folder or its cloud, and its scheduled skill distillation is what memsearch does with candidates in git. |
| memtensor/memos | Apache-2.0; TypeScript; 12,559 stars; pushed 2026-12-02 | A memory system with one API over a graph of memories and asynchronous ingestion. | Memory: memory lives in its own graph service, and its skill evolution is what memsearch does with files in git. |
| gentleman-programming/engram | MIT (the README adds a trademark notice on the name); Go; 8,383 stars; pushed 2026-11-24 | A Go binary with a SQLite memory store for coding agents, reached by CLI, HTTP, MCP and a TUI. | Memory in the repository: its memory is a SQLite file in the home folder that git carries only as compressed chunks, not readable files, and its confirmed consolidation is what Paperclip's Reflection Coach already asks before applying. |
| plastic-labs/honcho | AGPL-3.0; Python; 8,370 stars; pushed 2026-12-02 | A memory service that reasons in the background over stored messages into representations of users, agents and groups. | Memory: it models what peers know about people, not a project's decisions, rules or lessons, keeps it in its own service, and Paperclip already connects it as a memory provider. |
| loopx-project/loopx | Apache-2.0; Python; 6,788 stars; pushed 2026-12-02 | A harness-neutral layer that turns a goal into a plan, todos, decisions and verification and resumes long runs. | Task board: carrying a goal, decisions and evidence across sessions is what Paperclip's per-task continuation summary and the Symphony's task threads and evidence gate do; it adds no memory layer, cost count or decision record of its own. |
| microsoft/agent-governance-toolkit | MIT; Python; 6,636 stars; pushed 2026-12-01 | A Python library and Claude Code plugin that checks each agent tool call against a YAML policy. | Permissions: Paperclip already has ordered tool-call rules (allow, block, require approval, trust rule, rate limit) with an audit log, and the Symphony signs approvals with Ed25519 attestations; a tamper-evident log is the only difference and is not a need the owner named. |
| caviraoss/longmemory | Apache-2.0; TypeScript; 4,605 stars; pushed 2026-12-01 | A TypeScript memory engine on SQLite with immutable memories, recorded and valid time, and supersession. | Memory: its valid-time and supersession ideas are also in mnemonic, which keeps them in Markdown files in git, while this keeps memory in its own SQLite graph. |
| mirix-ai/mirix | Apache-2.0; Python; 3,526 stars; pushed 2026-11-11 | A personal assistant that builds memory from screen captures and chat into six memory types. | Memory: it serves one person's screen activity, not a project's work, and its dream pass on a database is what reme does on Markdown files. |
| memmachine/memmachine | Apache-2.0; Python; 3,097 stars; pushed 2026-12-02 | A memory server with episodic memory in Neo4j and profile memory in SQL. | Memory: it needs its own Neo4j and SQL server and models user profiles and conversation, not a project's decisions or rules. |
| codeaholicguy/ai-devkit | Apache-2.0; TypeScript; 1,675 stars; pushed 2026-11-29 | One operating layer for many coding agents, with a memory package in SQLite. | For the memory of decisions it adds no structure (no rationale, state or episodes) and keeps it outside the repository, avids2/memorix (read in code) records decisions in more detail, and monkilabs/opencastle covers one config compiled for many harnesses with lessons in the repository. |
| tomasz-tomczyk/crit | MIT; Go; 1,377 stars; pushed 2026-12-02 | A browser review of an agent's plans, diffs and running app in which a line comment reaches the agent. | For the diff view and document review, T3 Code already sends diff line comments to the agent and backnotprop/plannotator (read in code) has plan, diff and live-site annotation and a guided review in chapters, which is what crit's story mode does. |
| sipyourdrink-ltd/bernstein | Apache-2.0; Python; 1,228 stars; pushed 2026-12-02 | A deterministic scheduler with policy as code that runs CLI agents in parallel and gates their output; beta, one maintainer. | Record of decisions: its gated runs and signed receipts overlap the Symphony's evidence gate and Ed25519-signed approvals, and it adds no memory or decision queue. |
| mathomhaus/guild | Apache-2.0; Go; 298 stars; pushed 2026-11-30 | A Go MCP server on SQLite with a quest board, shared lore and handoff notes for agents. | Task board and memory: its board with claims and dependencies is what the Symphony's board does, and its memory lives in SQLite outside the repository. |
| marcuspat/turbo-flow | MIT; Shell; 185 stars; pushed 2026-12-02 | A governance kit for a repository: deterministic checks, then a fail-closed verdict by another model before merge. | For approval before merge, the Symphony's land already waits on recorded checks and an independent reviewer's stamp with a model set per role, so the kit's one addition is a rule that the reviewer's model family differ from the builder's, which needs no code read. |
| ldbumble/taskuary | MIT; Python; 155 stars; pushed 2026-12-02 | A local inbox that turns a person's mail, chats and tickets into one list that agents work. | Queue of decisions: it works a person's mail and chats, and its approve-before-send card is what Paperclip's tool-action approvals already do for agents' actions. |
| tosin2013/mcp-adr-analysis-server | MIT; TypeScript; 35 stars; pushed 2026-12-02 | An MCP server with 63 tools that checks decision records against the code for drift. | Record of decisions: its drift check is also google/elephant-goldfish-model's, and adrkit ties records to the paths they govern without a model. |
| mnemoverse/mcp-memory-server | MIT; TypeScript; 30 stars; pushed 2026-11-23 | An MCP memory server in which decisions, preferences and lessons follow an agent across sessions and tools. | It fails to add to the memory layer because the open part is only a client for a hosted engine (self-hosting it is an Enterprise agreement), so the decisions, lessons and feedback re-ranking live outside the owner's backend; re-ranking from feedback is already in akitaonrails/ai-memory, read in code. |
| sidclawhq/platform | Apache-2.0 (SDK); FSL-1.1-Apache-2.0 (platform); TypeScript; 15 stars; pushed 2026-10-19 | A service that intercepts agent tool calls, checks them against policies and holds risky ones for a person. | Approvals: Paperclip already holds a tool call for a person under ordered rules with an audit log, and its platform (API and dashboard) is not open source: LICENSE-PLATFORM begins 'Functional Source License, Version 1.1, Apache 2.0 Future License'. |
| plawio/veto | Apache-2.0; TypeScript; 14 stars; pushed 2026-11-03 | A policy runtime between an agent and its tools, with deny rules in plain English, approval routing and audit logs. | It fails to add to agent permissions because Paperclip already decides each tool call under policy with approvals and records every decision in an audit view, and the extras (receipts that verify offline, prose to YAML) answer compliance needs the owner has not named. |
| acidkill/surreal-memory | MIT; Python; 7 stars; pushed 2026-11-19 | Graph memory for agents on SurrealDB with typed relations and resumable consolidation. | Memory: it keeps memory in a SurrealDB graph, and its consolidation is what reme and ai-memory do over Markdown files. |
| sqlew-io/sqlew | Apache-2.0; TypeScript; 5 stars; pushed 2026-11-12 | An MCP server that keeps architectural decisions with rejected alternatives in SQL. | Record of decisions: it keeps decisions in a database outside the repository, and adrkit keeps the same record, rejected alternatives included, as files in git. |
| atuinsh/atuin | MIT; Rust; 32,811 stars; pushed 2026-12-03 | Shell history in SQLite that also captures Claude Code, Codex and OpenCode sessions, searchable through MCP and synced end-to-end encrypted. | For several harnesses and episodes it adds nothing: T3 Code already switches a thread's provider mid-thread with a portable handoff (t3:t3-orch-exec.provider-switch-handoff, t3:automation-mcp.portable-handoff) and imports Claude Code, Codex and Pi sessions as threads (t3:t3-providers.native-session-import). Shell command history and end-to-end encrypted sync of it are not something the owner asked for. |
| codesstar/loci | MIT; HTML; 511 stars; pushed 2026-10-23 | A local folder of Markdown and JSON (preferences, tasks, contacts, bookmarks) that several agents read and write by rules in their instruction files. | For the memory need it adds nothing the owner asked for: its content is a person's life admin, project memory stays in each repository as in the Symphony, and its README says the rules guide the model but cannot make it follow them. |
| dnote/dnote | Apache-2.0; Go; 3,105 stars; pushed 2026-11-30 | A CLI notebook in one SQLite file with an optional sync server. | For the memory need it is a plain notebook with full-text search; Orkas's tiered memory and the Symphony's committed rules and cards already hold more structure than it offers. |
| evomap/evolver | GPL-3.0; JavaScript; 8,753 stars; pushed 2026-12-02 | A CLI that scans a repository's memory folder for signals, picks a strategy record and prints a prompt for the agent. | For lessons and dreaming it adds nothing new: Orkas keeps per-agent trigger-action strategies in LEARNING_STRATEGIES.md (ork:memory-reflection.metacognition-notes) and Paperclip's Reflection Coach proposes changes a person must accept (pc:learning-memory-evals.reflection-coach). Its README says its gene, capsule and event store is ignored by git, so it is not a team record, and that it only prints a prompt that a host runtime acts on. Its maintainers announce that future releases move to source-available, so following it upstream is also at risk. |
| gentleman-programming/gentle-ai | MIT; Go; 9,734 stars; pushed 2026-12-02 | A Go installer that writes native configuration for 17 agents: a memory add-on, a workflow, review rules, skills and per-role models. | For several harnesses: Paperclip already delivers each agent's instructions and pinned skills to each harness its own way (pc:adapters-heartbeat.instructions-skills-delivery, pc:adapters-heartbeat.adapter-contract) and links its skills into a person's own Claude Code, Codex and Kimi folders (pc:cli-api.agent-local-cli). Its Engram memory is a separate project. The delegation rules are guidance in prompts, and its README says each benchmark cell is a single run (n=1). |
| grunion-ai/weave | MIT; JavaScript; 29 stars; pushed 2026-12-03 | A self-hosted work database of tables and Markdown documents in one SQLite file, driven by MCP, REST and a browser. | For the board and documents it is a general Notion-like table store; it has no review, dependencies between agent tasks or decision queue, and the Symphony keeps document history in git. |
| jumbocontext/cli | AGPL-3.0; TypeScript; 283 stars; pushed 2026-12-02 | A CLI that keeps goals, decisions and guidelines as an event log per user and hands an agent a context packet per goal. | For decisions and rules it fails the owner's shared-record need: its README says the event store should not be shared through git and histories do not merge, while the per-goal context packet is close to a task brief. |
| s40911120/recensa | MIT; TypeScript; 73 stars; pushed 2026-10-11 | A self-hosted single-user reader of Claude Code transcripts with search, per-edit diffs and token estimates. | For episodes and cost per task it reads only Claude Code transcripts on one machine for one viewer and ties a session to no task, decision or person, while the four already show their own runs (T3 Code's threads and diffs, Paperclip's live run transcript with per-edit changes) and the Symphony already counts tokens per task from the same transcripts. |
| vibeeval/vibecosystem | MIT; C#; 554 stars; pushed 2026-11-11 | An installer of Markdown agents, skills, rules and hooks for Claude Code chosen by profiles. | For the memory layer with lessons its README describes only a hook pipeline that captures patterns under Claude’s per-user data directory with heuristic thresholds, with no record of decisions, no review of what is learned and nothing shared between people or projects, so it adds no part of the memory layer the owner asked for. |
| wenhanweime/herduck | AGPL-3.0-or-later (LICENSE; GitHub reports NOASSERTION); Rust; 17 stars; pushed 2026-11-10 | An alpha terminal app in Rust that finds local sessions of five harnesses and groups them into works with a goal, blocker and next steps. | For episodes across harnesses: T3 Code already scans Claude Code, Codex and Pi history folders and imports those conversations as threads that resume the native session (t3:t3-providers.native-session-import), and a Symphony task already carries its goal and what blocks it. What remains is a model grouping of sessions into Work records (goal, blocker, next steps) that its README says is off by default, in an alpha terminal app, so it adds no part of the memory layer or the episodes record the owner asked for. |
| getrunkite/runkite | Apache-2.0 for current source (LICENSE); older v0.6.0 releases BUSL-1.1; Go; 10 stars; pushed 2026-11-21 | A self-hosted control plane in one Go binary that dispatches agent runs and governs connector access, human approval, spend and audit across agent frameworks. | for the queue of decisions and cost it adds nothing the owner needs: Paperclip's tool gateway already holds calls for a person with an audit that names who decided, and withhumanai/withhuman and airlock-dev/airlock (read in code) cover approval routing and grants; its README aims it at agent frameworks, not coding harnesses. |
| clickermonkey/hitloop | MIT; JavaScript; 1 stars; pushed 2026-12-02 | An MCP server and web page where an agent asks questions, requests reviews and waits at a gate, and a person answers from a phone or computer. | for review from a phone, T3 Code already reviews diffs from its phone app with comments sent back to the agent; image markup and a before-and-after slider for screenshots are the only difference and serve no need the owner named. |
| hitly-net/hitly | Apache-2.0 (a hosted cloud also exists); TypeScript; 2 stars; pushed 2026-12-02 | A human-in-the-loop inbox on PostgreSQL that pauses a workflow run until a reviewer decides on a card. | for the queue of decisions it serves Mastra, LangGraph, Temporal and n8n runs, with no Claude Code or Codex integration identified, and pausing and resuming a run on a person's decision is what Paperclip's approval cards do for its own runs; alpha. |
| awaithumans/awaithumans-human-in-the-loop-ai-agents | Apache-2.0; Python; 29 stars; pushed 2026-10-20 | A Python and TypeScript library and server where an agent awaits a typed answer from a person told by Slack, email or a dashboard. | for questions to a person, the Symphony's cards and Paperclip's decision cards already ask with set options; checking the answer against a Pydantic or Zod schema is the only difference, and it is built for Python and TypeScript agent code rather than coding harnesses. |
| paulp-o/ask-user-questions-mcp | MIT; TypeScript; 148 stars; pushed 2026-11-24 | An MCP server, OpenCode plugin and skill with a terminal window where questions from several agents queue. | for the question queue, backnotprop/plannotator (read in code) already queues questions from many harnesses and wakes the session that asked; rejecting a question with a reason or asking for elaboration is the only difference. |
| dvwinck/capybara-toolbox | MIT; Python; 34 stars; pushed 2026-11-03 | Claude Code plugins, one a local board where a person approves, rejects or marks maybe each proposal of the agent. | for decisions and lessons, judging proposals one by one and keeping the verdicts as preferences is close to the Symphony's verdict statistics and Paperclip's saved approval examples; Claude Code only. |
| pavel-molyanov/visual-review-page | MIT; HTML; 43 stars; pushed 2026-10-31 | A skill for Claude Code and Codex that presents a plan as a local page with an answer field per proposal. | for plan review, backnotprop/plannotator (read in code) already annotates plans with comments sent back, for more harnesses; this is a skill that renders a page with one answer field per proposal. |
| tak848/ccgate | MIT; Go; 88 stars; pushed 2026-12-01 | A permission hook for Claude Code, Codex CLI and Devin CLI that has a model decide each tool permission against jsonnet rules. | for fewer interruptions, ziptie-soft/local-decider does the same with a local model and a shadow mode that logs before acting; ccgate sends each permission decision to a hosted model by default. |
| darshansatpathy/human-in-the-loop-inbox | MIT; Python; 0 stars; pushed 2026-11-15 | An approval inbox on PostgreSQL where a policy decides which agent actions need people and reviewers decide in Slack, email or the API. | for approvals by several people, a single-use grant bound to the exact arguments is already in Paperclip, which binds a destructive tool's approval to the arguments hash; its README calls it a reference implementation built on synthetic data. |
| sekera-radim/impri | MIT (self-hosted core; the hosted cloud is a paid service); HTML; 6 stars; pushed 2026-12-02 | An approval inbox for agent actions over MCP and REST, self-hosted, with a paid hosted cloud beside it. | for approvals of outward actions, Paperclip already holds an agent's tool action for a person's approval with an audit; a separate approval service any MCP client calls would be a second backend. |
| dejuknow/md-redline | MIT (LICENSE file); TypeScript; 53 stars; pushed 2026-12-03 | A local web app and MCP server for inline review of Markdown specs by a person and an agent. | for document review, the Symphony's block comments with callbacks and codesoda/discuss-cli (read in code) already send a person's comments on Markdown to the agent; a blocking MCP review call and comments stored in the file are the difference. |
| plannotator/plannotator-tui | MIT (LICENSE file); Rust; 305 stars; pushed 2026-12-02 | A Rust terminal app that annotates Markdown or diffs and sends the review to an agent in a terminal pane. | for plan and diff review it does in a terminal what backnotprop/plannotator (read in code) does in a browser, and adds no need the owner named. |
| cytostack/openwolf | AGPL-3.0; TypeScript; 2,409 stars; pushed 2026-10-19 | A .wolf/ folder of checkpoints, project notes and known fixes for Claude Code, Codex and OpenCode, with a token dashboard. | for the memory of lessons, project notes and known fixes in a folder of the repository are what the Symphony keeps by its memory hook, and a handover between Claude and Codex is in T3 Code's provider switch; token estimates by agent add nothing to cost per task. |
| selftune-dev/selftune | MIT; TypeScript; 19 stars; pushed 2026-11-24 | A toolkit that watches whether skills trigger in real sessions and rewrites their descriptions. | for skills used by role it only rewrites skill descriptions so they trigger; linuxdynasty/debrief measures trigger and load rates per skill over more harnesses and also covers hooks. |
| reflexioai/reflexio | Apache-2.0; Python; 389 stars; pushed 2026-12-02 | A self-improvement server and SDK that extracts preferences and playbooks from an agent's conversations. | for lessons shared by several people it serves end users of an agent product (user-scoped preferences promoted to shared playbooks), not a team's coding work, and a managed version sits beside the open one. |
| carlo1911/skill-evolution | MIT; Python; 6 stars; pushed 2026-10-19 | Python scripts and a skill that propose skill improvements from past Hermes or Claude Code sessions behind an evaluator gate. | for dreaming on a schedule, microsoft/skillopt (read in code) already gates learned edits on held-out replay, and this one's optional auto-apply runs against the owner's wish for a person to approve. |
| uipath/coder_eval | Apache-2.0; Python; 163 stars; pushed 2026-12-03 | A framework from UiPath that runs coding agents in a sandbox against YAML tasks and scores the result. | for testing a skill change, tardigrde/agent-skill-eval covers the same with-and-without runs across harnesses with interval statistics; coder_eval's README aims it at gating CI on coding-agent quality. |
| addaix/astern | MIT; Python; 0 stars; pushed 2026-12-01 | A Python CLI that runs heuristic and model-judged lenses over Claude Code transcripts. | for episodes and cost per task, naming the session turn that wrote a line is what ctxrs/ctx (read in code) does from proven tool calls over many harnesses; astern reads Claude Code only and its decision lenses are planned, not shipped. |
| luciob16/cass-improve-system | MIT; Python; 0 stars; pushed 2026-10-27 | An agent skill that runs a weekly retrospective over coding-agent sessions and recommends improvements. | for dreaming across projects it is a weekly retrospective skill over a separately installed session search tool; netresearch/retro-skill and linuxdynasty/debrief describe the same review with more checks. |
| aerovato/operator-memory | BSD-3-Clause; TypeScript; 531 stars; pushed 2026-11-26 | A context engine that writes specs, decisions, standards and lessons as Markdown in one git-tracked store. | for decisions and lessons in git, specs, decisions and lessons as Markdown in the repository are what the Symphony keeps with its documents and memory hook; it adds adapters for five harnesses but no review step. |
| tigerless-labs/agent-memory | MIT; Python; 4,051 stars; pushed 2026-11-12 | A long-term memory runtime over Markdown files with a SQLite index and a sleep-time pass. | for memory and dreaming, Markdown as source of truth with a deletable index and a sleep-time consolidation is what akitaonrails/ai-memory (read in code) does with git Markdown, aging and consolidation. |
| kolezka/self-improvement-loop | MIT (LICENSE file); TypeScript; 1 stars; pushed 2026-11-27 | A Claude Code plugin with a background worker that turns recurring lessons into proposed skills, hooks and rules on git branches. | for dreaming with diffs a person accepts, Paperclip's Reflection Coach already proposes diffs a person confirms; ratings per artifact that retire it are the difference, and Codex sessions do not feed its loop. |
| tigerless-labs/autoharness | MIT (LICENSE file); Python; 10,482 stars; pushed 2026-12-01 | A Claude Code plugin that distills session episodes into skills and merges, updates and prunes them. The README ranks skills by loads over requests received since creation, tracking views and patches separately. It distinguishes probation from mature-pool capacity contention and archives rather than deletes. Views do not establish adherence; effectiveness was not tested. | for lessons as skills, merging and pruning learned skills by later use is also in timoncool/satori, and microsoft/tokeneconomizer (read in code) retires lessons on evidence against them; Claude Code only. |
| adelaidasofia/claude-performance | MIT (LICENSE file); Python; 3 stars; pushed 2026-11-17 | A Claude Code plugin that measures each week's sessions and writes or retires behavioural rules. | for dreaming with a measured effect, the Symphony's experiments already decide brief lines by measured outcomes with a sequential test, and this writes rules into the global CLAUDE.md, outside the repository. |
| luna-prompts/skillnote | MIT (LICENSE file); TypeScript; 114 stars; pushed 2026-11-02 | A self-hosted registry for SKILL.md files on Postgres that scopes skills per project. | for skills shared by projects, Paperclip's company skill library already keeps versioned skills assigned to agents; per-use ratings by agents are the only addition, and its browser extension reads claude.ai session cookies. |
| obra/episodic-memory | MIT (LICENSE file); TypeScript; 511 stars; pushed 2026-11-22 | Semantic search over past Claude Code, Codex, Cursor, opencode and Oh My Pi conversations. | for episodes, semantic search over past conversations of five harnesses is what ctxrs/ctx (read in code) does over many more harnesses' transcripts. |
| colorful-lollipop/team-memory-hub | MIT (LICENSE file); Python; 0 stars; pushed 2026-10-02 | A FastAPI server on Postgres where each developer's agent reads and writes team knowledge, with a background curator. | for memory shared by several people, a curated shared store is what Paperclip's wiki maintainer keeps, and orderye/memory-hub and 3vilm33pl3/codifix describe the same on Rust and PostgreSQL with review proposals. |
| ericmjl/agent-autolearn | MIT (LICENSE file); Python; 48 stars; pushed 2026-10-13 | A self-improvement plugin for OpenCode and pi that reviews every few messages and curates learned skills. | for lessons, aging and promotion by count are also in timoncool/satori and microsoft/tokeneconomizer (read in code); it runs only on OpenCode and pi. |
| meridianlabs-ai/inspect_scout | MIT (LICENSE file); Python; 94 stars; pushed 2026-12-03 | A Python tool for scanning agent transcripts with model and grep scanners validated against labelled sets. | for the reading step of dreaming, it is built for evaluation logs and tracing stores, and Codex is not among its sources by its site. |
| transluceai/docent | Apache-2.0 (LICENSE file); Python; 152 stars; pushed 2026-12-02 | An agent behaviour analysis platform from a research lab that explains failure modes in agent traces. | for dreaming, it explains failures behind evaluation results; its ingestion formats are not confirmed and it is not aimed at a team's coding sessions. |
| lukasmetzler/agenteval | MIT (LICENSE file); TypeScript; 8 stars; pushed 2026-10-30 | A CLI that lints and tests instruction files against the repository. | for staleness of instruction files, alifurkangokce/driftlint and agent-sh/agnix cover the same lint, and its benchmark part is not confirmed. |
| hamedmp/ai-insights | MIT (LICENSE file); TypeScript; 0 stars; pushed 2026-11-19 | An npx CLI and skills that write an HTML report of findings and cost from six harnesses' history. | for dreaming, findings from past sessions tracked across runs are what linuxdynasty/debrief describes with more checks; cost at list prices adds nothing to cost per task. |
| yumingtao/agent-skills | MIT (LICENSE file); JavaScript; 0 stars; pushed 2026-11-27 | Eight platform-neutral skills, one of which logs a session's workflow problems as typed records. | for lessons it is a prompt-only log of session problems that recurrence escalates; h-a-forster/ruleproof (read in code) records broken rules per run from code rather than a prompt. |
| abogartz/opencode-self-improvement | MIT (LICENSE file); TypeScript; 6 stars; pushed 2026-12-03 | A plugin that gives OpenCode project memory in local files. | for memory, durable project memory in local files is what the Symphony keeps in the repository; it runs on OpenCode only. |
| harrywang/kiroku | MIT (LICENSE file); Python; 1 stars; pushed 2026-10-26 | A skill that copies Claude Code session logs into the project and writes a usage report. | for episodes, it only copies Claude Code logs before their 30-day deletion; ctxrs/ctx (read in code) indexes transcripts of many harnesses. |
| monglong0214/commitlore | MIT (LICENSE); TypeScript; 18 stars; pushed 2026-12-01 | A Node CLI that keeps constraints and rejected alternatives in git and serves the ones in force per file. | for the record of decisions, delivering only the decisions in force for a file is what rvdbreemen/adr-kit (read in code) does before an edit, and superseded cards are already dismissed in the Symphony. |
| kerbelp/metatron | MIT (LICENSE); Python; 27 stars; pushed 2026-11-28 | A codebase's conventions as Markdown decision files curated by pull request, served by files or MCP. | for rules and decisions, one Markdown file per convention curated by pull request is how the Symphony already keeps RULES.md and cards in git. |
| gorewood/timbers | MIT (LICENSE); Go; 4 stars; pushed 2026-11-09 | A development ledger of what, why and how as JSON files written at commit time. | for episodes and decisions per change, the Symphony's task threads and recorded evidence already say what and why for each landed task. |
| joshrotenberg/adrs | MIT (LICENSE-MIT; GitHub reports Apache-2.0); Rust; 188 stars; pushed 2026-10-31 | A Rust ADR command-line tool with formats, search, a doctor check and an MCP server. | for the record of decisions, one ADR per file with an MCP server is what rvdbreemen/adr-kit (read in code) does with path-scoped delivery and checks, and the Symphony keeps decisions as cards inside documents. |
| knowns-dev/knowns | MIT; TypeScript; 257 stars; pushed 2026-12-02 | Tasks, documents, specs and decisions as files in .knowns/ served by a CLI, web UI and MCP server. | for navigating documents and a task board, tasks, specs and decisions kept as files are what the Symphony's documents and board hold; references an agent resolves through MCP are the only difference. |
| thatmike1/beadside | MIT; TypeScript; 7 stars; pushed 2026-12-02 | A local web reader for a beads backlog that opens on an inbox of what can be cleared. | for the queue for a person it is a reader for a beads backlog, not for the owner's board; a note flagged for the agent's next run is the one idea. |
| seungyeop-lee/beads-desk | MIT (its LICENSE names the beads-ui maintainers and its own); TypeScript; 3 stars; pushed 2026-11-28 | A local web UI for reviewing what agents leave in a beads tracker. | for decisions and questions for a person it serves a beads tracker, not the owner's board; a view ranking issues by how much work each unblocks is the one idea. |
| hellblazer/nexus | AGPL-3.0; Python; 7 stars; pushed 2026-12-03 | Shared memory for coding agents: local semantic search and reviewable decision records, as a plugin and CLI. | for memory and documents, local semantic search over code and documents is close to Orkas's knowledge-base vector store, and reviewable decision records are what the Symphony's cards are. |
| pitfa19/mozak | MIT; TypeScript; 5 stars; pushed 2026-11-04 | One approved plan per project in plain files, shared by several agents, with an Obsidian plugin. | for decisions for a person, approving a plan and refusing a stale write are covered by the Symphony's cards and Paperclip's document saves that refuse a stale base. |
| msuhydrogeology/cairn | MIT; Python; 39 stars; pushed 2026-12-03 | A working method with tooling for scientists who develop software with coding agents. | for decisions and review, proposals, independent review and a decision record beside the code are what the Symphony's tasks, reviewers and cards do; it is aimed at research code. |
| qomero/praukron | Apache-2.0 (LICENSE); Python; 3 stars; pushed 2026-12-03 | A protocol and tool that keeps phases, tasks, decisions and assumptions as Markdown and compiles them into project state. | for the decision queue and task board, a 'waiting for you' strip and a review workspace are what the Symphony's queue and board already do; recording the files a task changed between claim and close is the one addition. |
| olegnagroup/paper-trail | MIT (LICENSE); Shell; 0 stars; pushed 2026-11-26 | A Markdown and bash protocol for Claude Code with a progress file and a decision queue file. | for the decision queue, a plain file the agent writes during long runs is covered by the Symphony's cards; a /catchup summary is the only addition. |
| c-w-z/commit-decision-record | MIT (LICENSE); JavaScript; 4 stars; pushed 2026-12-03 | A template repository that keeps each decision's reason and alternatives in commit fields. | for decisions in commit messages, ian-stetsenko/lore-protocol does the same with a CLI that queries them; this is a template and checks. |
| monochrome-muncher/hivemind | MIT (LICENSE first lines); Python; 0 stars; pushed 2026-12-01 | A shared long-term memory service on Postgres with an embedding model, with plugins for many harnesses. | for memory shared by an organisation's agents, a vector memory service is the kind Paperclip plugs in through its memory providers; it adds no decisions or review. |
| windsander/mebular | MIT; JavaScript; 386 stars; pushed 2026-12-03 | Distributed memory and a task graph across a person's devices, synced without a hosted account. | for memory it syncs one person's devices peer to peer, which serves neither several people nor one backend, and its README states a partial host matrix. |
| tencent/weknora | MIT (stated in LICENSE; GitHub shows NOASSERTION); Go; 38,694 stars; pushed 2026-12-02 | Tencent's knowledge platform that turns documents into retrieval, a reasoning agent and a wiki. | for navigating documents, a self-maintaining wiki over raw documents is what Paperclip's wiki with a maintainer agent covers, and it is not tied to coding agents' work. |
| iflytek/memflywheel | Apache-2.0; TypeScript; 42 stars; pushed 2026-11-23 | A file-native memory plug-in for Pi, Hermes, OpenCode and OpenClaw from iFLYTEK. | for lessons and dreaming over plain files, Claude Code and Codex are not among the hosts its README names, and dream consolidation over Markdown is what akitaonrails/ai-memory (read in code) does. |
| memtensor/memmy-agent | MIT; TypeScript; 2,380 stars; pushed 2026-12-03 | A personal agent and local memory hub that several harnesses connect to. | for memory across harnesses, continuing a task in another harness is what T3 Code's provider switch with a portable handoff does; it is a personal agent. |
| wutongyuonce/trajex | AGPL-3.0; JavaScript; 109 stars; pushed 2026-12-02 | A local session-memory platform that parses four harnesses' histories into SQLite. | for episodes across harnesses, one index of past sessions is what ctxrs/ctx (read in code) builds over many more harnesses. |
| haksolot/ank | Apache-2.0 (LICENSE); Rust; 97 stars; pushed 2026-11-24 | A CLI that keeps tasks and decisions in .ank/ attached to the code paths they constrain. | for decisions bound to paths, rvdbreemen/adr-kit (read in code) serves the governing decision before an edit, and a frozen criterion with verifiers is what the Symphony's evidence gate does. |
| nick-maderight/triage | MIT; Rust; 2 stars; pushed 2026-12-02 | A decision inbox in Rust on SQLite for scheduled jobs and omp sessions. | for the queue of decisions, one card at a time in priority order is what the Symphony's ranked queue does, and its documented sessions use omp. |
| sattyamjjain/mnemo | Apache-2.0; Rust; 4 stars; pushed 2026-11-28 | An embedded memory database for agents in Rust on DuckDB or PostgreSQL with a hash-chained log. | for memory in PostgreSQL, a tamper-evident log answers no need the owner named, and it holds no decisions or review. |
| alash3al/stash | Apache-2.0; Go; 771 stars; pushed 2026-11-28 | Persistent memory for MCP agents in Go on PostgreSQL with pgvector. | for memory with episodes, it keeps a plain memory store in PostgreSQL with no decision record, review or rules, and a hosted service sits beside it. |

## How it was measured

Every row is from the survey whose method and limits are in [its own
account](orchestration-landscape.md#how-it-was-measured) and [its
limits](orchestration-landscape.md#not-established): the figures are GitHub's as read on the
survey's day, a project read in code was read at the commit its account names and not run, and a row
not read in code is a lead from its README or from the entry of a list, never a finding.
