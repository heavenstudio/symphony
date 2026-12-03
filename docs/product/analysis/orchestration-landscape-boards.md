# Open-source orchestration projects: boards for coding agents

One family in [the survey of open-source orchestration projects](orchestration-landscape.md): 186
projects, 25 of them read in code. Each has its licence, its figures on GitHub, what it does, what
it would add to the four systems already compared (the Symphony, T3 Code, Orkas and Paperclip) and a
verdict, and each project read in code has an account of what its code shows.

A task board that agents read and update, or a board that also starts their work in isolated
checkouts and carries it through review. Some are local trackers shared through files or git; others
combine a server, people, agent processes and a merge queue. A column can be a status, an agent
assignment or a runnable pipeline step: those are different capabilities. All behavior described
here is read from pinned source or, for the other rows, attributed to a README; none was installed,
built or run for this survey.

**Where the four sit.** The frozen comparison gives the Symphony a PostgreSQL task board with
dependencies, staffing, independent review and decision cards in git. Paperclip combines an issue
board with people and roles, review and approval stages, harness execution, cost per issue tree and
budgets. Orkas has a to-do board with a review gate and persistent named agents. T3 Code supplies
interactive threads, per-turn diffs and harnesses; its inbox and issue-reading automation are not a
task board. The useful comparisons here concern how work moves, what evidence closes it, and how
decisions reach an agent, rather than whether a board exists.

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

The 25 projects of this family that were cloned and read, not run, each at the commit its account
names. A second reader checked every reading against the code, and it was revised.

| Repository | Licence, language, stars, activity dates | What it does | What it would add | Verdict |
|---|---|---|---|---|
| kdlbs/kandev | AGPL-3.0; Go; 1,213 stars; pushed 2026-12-02 | Self-hosted kanban and agent workbench in one Go binary with a Tauri desktop shell, where each board step names a harness, model and mode. | A portable YAML pipeline synced from a git directory, a quorum over several reviewer verdicts on one step, and per-turn diff review in the same backend. | **evaluate in full** |
| orchestratorinc/agent-orchestrator | Apache-2.0; TypeScript; 15,386 stars; pushed 2026-12-02 | Desktop workspace (Go daemon on SQLite, Electron app, phone app) where a project's main agent starts workers in worktrees, tracked on lanes by agent, PR, CI and review. | Finer routing of PR feedback to the owning worker, a move to another login at a usage limit, and a written policy for a bot answering for the person. | **read for ideas** |
| croffasia/itsaplan | AGPL-3.0; TypeScript; 2,829 stars; pushed 2026-12-02 | Self-hosted issue tracker on PostgreSQL where agents are project members with a role, run on the server or through a small Apache-2.0 runner that drives eight coding CLIs. | Parent and root run lineage with a loop guard, a per-agent action list over a project role, SCIM rows owned by their source, and a runner wire contract. | **read for ideas** |
| latand/delegatus | MIT; TypeScript; 43 stars; pushed 2026-12-02 | Local board and runtime (TypeScript on Bun, SQLite) where an orchestrator agent per project plans tasks and runs pipelines of role stages on Claude Code, Codex, Copilot and Antigravity, with a Needs-you queue. | An install-wide delegate that may answer the person's decision forms (off by default, the owner's alone), decisions and stage lessons curated into scoped rules, account choice by quota headroom, and per-task spend as a share of subscription windows. | **read for ideas**: put forward only as a rival for one place |
| kenn-io/kata | MIT; Go; 546 stars; pushed 2026-12-03 | Local-first issue tracker in Go (CLI, daemon, terminal UI, web UI, MCP) on SQLite or PostgreSQL that launches no agent and installs hooks into about fifteen harnesses instead. | A protocol for a board that spans machines while each keeps a local store (events with a hybrid logical clock, a deterministic fold, hub-decided leases), and a PostgreSQL owner and runtime role split with a validate mode. | **read for ideas** |
| sherwinvishesh/clara | Apache-2.0; TypeScript; 666 stars; pushed 2026-12-01 | Project tracker whose board is Markdown tickets and an event log under .clara/ in the repository, served by one TypeScript program as CLI, local web board, MCP server and a conductor that starts agents in worktrees. | An episode note per task kept as rounds at each hand-in, and a deterministic, explained, budgeted context pack that gives later related tasks the notes, decisions and playbooks bearing on them. | **read for ideas** |
| makifbaysal/tasktrooper | Apache-2.0 (the hosted team edition's control plane is closed and not in the repository); Go; 123 stars; pushed 2026-12-02 | Local desktop product (Electron over a Go server and an embedded PostgreSQL) with a twelve-column board, eleven role agents synced from a git catalog, and runs on Claude Code, Cursor, Antigravity and OpenCode. | An offline rehearsal with a blind judge before an agent's self-change is written (off by default), structured lessons from each rehearsal, and a model merge of skills edited both locally and upstream. | **read for ideas** |
| roboticforce/sugar | AGPL-3.0-or-later or a paid commercial licence (dual; contributions under a CLA); Python; 105 stars; pushed 2026-12-02 | Local Python work queue on SQLite that runs Claude on tasks it discovers or is given, with a web dashboard, a macOS app and MCP servers for tasks, memory and GitHub issues. | Hook and OTLP intake of usage from harness sessions it did not start, with a fidelity scale and a per-harness coverage matrix, and a hash-chained event log with Merkle checkpoints and audit exports that verify themselves. | **read for ideas** |
| alamops/agetor | MIT; TypeScript; 142 stars; pushed 2026-12-01 | A local kanban desktop app for arm64 macOS that drives eight harness CLIs in tmux or over ACP, each task in a worktree or in the person's own checkout. | Pipeline steps bound to named agents and exported with them in one portable file, a capped handoff block between steps with nonce-fenced markers, and account failover during a run for Claude Code and Codex. | **read for ideas** |
| apostpap/yardmaster | MIT; TypeScript; 19 stars; pushed 2026-11-13 | A local TypeScript kanban on SQLite that plans one prompt into tasks and runs each as a T3 Code thread in its own worktree through the t3 CLI, with an AI review and fix loop. | A working adapter from a board to T3 Code threads, a scheduler that refuses tasks whose declared paths overlap, and a graph of decisions and constraints with quoted sources built from uploaded documents. | **read for ideas** |
| bradgroux/veritas-kanban | MIT; TypeScript; 852 stars; pushed 2026-11-30 | A local-first TypeScript board (Express, Markdown files or SQLite) with an Electron shell, a CLI and an MCP server, that runs Claude Code, Codex, ACP harnesses and others in task worktrees. | Decision records whose assumptions are marked held or not later, a recorded review packet from several participants, and budgets over nine metrics charged to a whole execution tree with a fan-out breaker. | **read for ideas** |
| getty/karr | Artistic-2.0; Perl; 10 stars; pushed 2026-11-24 | A Perl command-line kanban whose state is git refs pushed through the repository's own remote, with a cron coordinator that runs one agent command per repository. | A guarded compare-and-swap push of board refs that carries a board between machines with no server, and a question whose stated default becomes the answer at its deadline. | **read for ideas** |
| teamtrailhq/teamtrail | MIT; TypeScript; 2 stars; pushed 2026-12-02 | A local MCP server and web app in TypeScript that keeps trails, tickets and decision records as Markdown in the repository for Claude Code, Codex or another MCP agent, which pulls work itself; it runs no agent. | A risk policy by category and file glob enforced in the agent's tools and loosened only by the person's approval on the machine, earlier decisions returned before an agent asks, a check guard against passes the work itself changed, and a queue score with reasons on most parts; its review limit is off by default. | **read for ideas** |
| beautifulrem/tower | AGPL-3.0; Rust; 1,002 stars; pushed 2026-12-01 | A macOS desktop app (Tauri, Rust on SQLite) that runs goals with contracts unattended through Pi or ACP harnesses, each in its own clone under a Seatbelt sandbox, with a Needs-you inbox, risk-ordered diff review and cost per goal. | A per-goal verifier that re-runs acceptance commands in a clean sandboxed checkout with a source-only re-run, held-out tests proven to have run (none until the person writes them) and must-fail canaries; and harnesses confined to its own MCP tools by removing their built-in ones. | **read for ideas** |
| anantjain-xyz/symphony-rust | MIT; Rust; 15 stars; pushed 2026-11-16 | A macOS desktop app (Tauri, Rust on SQLite) that polls a Linear board and runs Codex, Claude Code, Cursor or opencode unattended on each active issue in a fresh clone, counting tokens per run. | A rule-based retro started by a person whose proposed prompt and skill changes carry the target's content hash and are refused as stale when it moved (the applied text is recomputed, not the reviewed diff), and two guards for headless Claude Code runs. | **read for ideas** |
| ariesworx/aries | AGPL-3.0; Go; 6 stars; pushed 2026-12-03 | An issue tracker and coordination layer for coding agents: one Go server on PostgreSQL with a schema per project, a CLI, terminal board and MCP server, several people signed in by key, leased claims, gates and a pushed inbox; it launches only Claude Code, through an experimental dispatcher. | Subscription fees amortised across issues by token share beside list-price cost, human hours per issue, a command guard for Claude Code with its own shell parser and a fix line on each deny, an offline client outbox with conflicts parked, and leased locks across machines. | **read for ideas** |
| bill10/agent-007 | MIT; JavaScript; 8 stars; pushed 2026-12-03 | A local Node service with a web client where Claude Code or Codex workers each take a job card in their own worktree and live terminal, and one manager agent that runs with permission prompts skipped posts cards, reads diffs and merges. | Questions to the person released in two briefings a day with a cap per project and the last briefing's unanswered ones closed, a manager answering workers' permission prompts with a fall-through to the person, and login rotation that resumes running sessions; no token or cost counting. | **read for ideas** |
| ForgeAILab/forge | MIT; Rust; 29 stars; pushed 2026-11-28 | A self-hosted Rust server on SQLite with a web client, REST, MCP and remote daemons, where tasks follow a project workflow with roles and dependencies, run through seven CLI adapters in worktrees, and pass review and a merge queue; no default-branch commit since 2026-10-27. | A review carried to a rebased commit only under stated checks and a budget, review convergence rules (finding ids across rounds, no re-review of an unchanged commit, retry budgets charged with receipts) and workflow templates shared by projects. | **evaluate in full** |
| bzdOS/hubd | MIT; JavaScript; 6 stars; pushed 2026-12-02 | A file-backed coordination hub for agent sessions: an MCP server and CLI over project cards, a journal, tasks and queues that agents wait on, and reflections, with a read-only web board. It launches no agent; its state is Markdown and JSONL files carried between machines by git. | A rule-promotion loop: rules from per-turn reflections become candidates only when two or more roles repeat them, the project's head accepts or rejects them, a rejected rule needs two roles to say it again, and accepted rules go to every role of the project; also a per-turn reflection with fixed obstacle classes. | **read for ideas**: the rule-promotion loop in hub/lib/reflect.mjs and its fixed obstacle classes. It is a coordination store, not a runner, with no chat, diff view, people accounts or budgets. |
| Yotech-AI/hersir | Apache-2.0 (its README says releases before the switch stay MIT); Rust; 5 stars; pushed 2026-12-02 | A single-user Tauri desktop app in Rust on SQLite: a board whose columns hold agents (Claude Code, Codex, Gemini CLI or any program) that take cards in worktrees, a lead agent with a chat, one Inbox, a diff view per card, named agents, memory notes and cost per card (known only for Claude Code). | Agents held by the board column with an Auto switch and a next column; a lead agent that answers an agent's question before the person, under hard limits, and saves the answer to memory; and a client property on memory notes that filters what a task agent's run sees, though not the lead's. | **read for ideas**: agents held by the column, the lead answering questions first under limits, and memory filtered by client for task agents. One person per install, SQLite, no server and no review of past work. |
| kourgeorge/symcc | MIT; TypeScript; 3 stars; pushed 2026-12-02 | A board plugin that runs inside Claude Code, OpenCode, Copilot CLI or a VS Code or Cursor extension: the person's chat is a lead that files tasks, and background workers take them in worktrees, with tests run on the merged result. State is files in the project; no server. | A per-task list of files a worker may change, checked before edits through the harness's write tools and held at merge, widened only by an owner decision; and a hand-back debrief whose lessons the lead curates into a capped file that a daily scout checks against the code. | **read for ideas**: the per-task file list held at merge and the hand-back debrief feeding a capped, curated lesson file. It is for one person, with a file store, no server, no budgets and no Codex harness. |
| agent-tower/core | Apache-2.0; TypeScript; 393 stars; pushed 2026-11-30 | A local Node server on SQLite with a React client and an Electron shell: a task list by status with a worktree per task, eleven agent types over ACP or headless CLIs by its sheet's count of the code (its README names six CLIs), steerable session chats, diff review and merge, and a Team mode where named member presets work in one room. | Worktrees per member nested under one task's worktree, with review and test requests aimed at a member's commit and a merge back; and a mode that holds every dispatch in a team run until approved, which an agent with shell access could bypass when no password is set (read in code, not tried). | **read for ideas**: the nested per-member worktrees with requests aimed at a commit and a merge back, and the hold on dispatch in a team run. One person per instance, with no cost, memory, decision records or documents. |
| brainpad-whiterabbit/deguboard | MIT; TypeScript; 0 stars; pushed 2026-12-03 | A CLI and a VS Code extension that keep a ticket board and a work procedure for coding agents on an orphan git branch of the repository, with no server or database. It starts no agent: the person's Claude Code session runs the steps it returns. | A fixed cause and severity on every review finding, counted per run so rework can be traced to its origin (the reviewer agent picks the cause, unchecked); and, as a design contrast, a board shared between clones by a field-level merge driver with no server. | **read for ideas**: the fixed cause on each review finding; the git-branch board as a design contrast. It runs no agents, and its approvals rest on flags the agent sets itself. |
| packtrain/convoy | Apache-2.0; TypeScript; 9 stars; pushed 2026-12-02 | A web app on Convex for teams: a CLI on each member's machine runs five harnesses for threads steered from the browser, with checkpoint diffs, pull-request watches, a kanban, workflows per project, organisations with roles and cost per thread, task and member. | Checks a project defines itself with a warning state and checklists per task type, a locally-edited flag on a project's copy of an agent, and an unbuilt design for vendoring an upstream. | **skip**: every main feature has a counterpart in the four (its threads, checkpoint diffs and PR watch are modelled on T3 Code by its own specs; its people, board, harness adapters and inbox are in Paperclip; its GitHub checks and cost per task in the Symphony), it runs on Convex, a second backend, and what is left fits in a note. |
| fnodotdev/fno | LICENSE contains Apache-2.0; NOTICE is present.; Rust; pushed 2026-12-03; default-head commit 2026-12-03 | a Rust CLI, daemon and app for graph-based agent work, durable rulings and cross-host coordination | Implemented delivery synchronization is best-effort: successful writes/removals retire expired or retracted ruling copies, while failures can leave stale copies until retry; memory delivery is opt-in. Filtered rulings are refused unconditional static delivery. Shared-primary questions and signed mail carry authority between hosts. These extend, rather than originate, decision records and human queues. Signed-mail checks use trust on first use; legacy unsigned mail from unpinned hosts is accepted. | **read for ideas** |

### kdlbs/kandev — evaluate in full

Read at `fe894ee2` (2026-12-02), 376 commits in the four weeks before. Licence: AGPL-3.0.

**What it is.** A self-hosted kanban and agent workbench in one Go binary with a Tauri desktop
shell, on SQLite or PostgreSQL. Board columns are workflow steps that each name a harness, model and
mode; 25 harnesses over ACP by the sheet's count of its code (its README lists 23 integrations,
among them a native Codex app-server marked experimental and several marked CLI passthrough);
per-turn diffs with per-file review marks; executors from local to Kubernetes and sprites.dev;
tokens and cost per turn.

**What it adds that none of the four has:**

- A portable, versioned YAML pipeline (type kandev_workflow, version 3) where each step names an
  agent profile, and Workflow Sync that makes a GitHub or GitLab directory the source of selected
  workflows (apps/backend/internal/workflow/models/export.go, docs/public/workflow-sync.md).
- A quorum guard over several reviewer or approver verdicts on one step, with supersede history
  (apps/backend/internal/workflow/engine/quorum.go).
- Off in every shipped profile: a learning loop that replays proposed items against past turns with
  manager ratings and outcome measures, and earned automatic approval for one action from a measured
  track record (apps/backend/internal/coordinator/).

**Nearest in the four:**

- Symphony: One committed workflow of task states per project; independent review stamps; no
  per-turn diff; cost estimate without budgets.
- T3 Code: Per-turn diffs with viewed marks and inline comments; a shared ACP runtime.
- Orkas: A workflow as Markdown instructions inside one agent; reflection that writes lessons with
  no person approving.
- Paperclip: Review and approval stages with approvalsNeeded fixed at 1; company portability for
  agents, projects, routines and skills; local, SSH and sandbox environments; cost and budgets; a
  Reflection Coach.

**What taking it would mean.** Taken as a base ([the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full)), one Go server
would hold the board, the chat and diff workbench, the harnesses and cost per turn, in a third
server language beside Rust and TypeScript, under AGPL-3.0 (plugin SDKs too), with about 2 million
lines and 376 commits in four weeks to follow. Lifted into the Symphony's server, it would give
formats and ideas only. Its coordinator, multi-user sign-in, Office and learning loop are off in
production, so they are unproven.

**Verdict: evaluate in full.** This project received 3/3 votes as a rival for one part and 3/3 as an
addition to the four together. 0 of the three judgments on the first question and 3 on the second
were marked borderline. Its Go server combines task workflows, turn costs and cloud executors.
Multi-user sign-in, the coordinator, Office, the needs-you inbox and the learning loop require
activation in production. The YAML workflow format and reviewer quorum can also be compared
separately. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### orchestratorinc/agent-orchestrator — read for ideas

Read at `4a914105` (2026-12-02), 1079 commits in the four weeks before. Licence: Apache-2.0.

**What it is.** A desktop workspace (Go daemon on SQLite, Electron app, phone app) where a project's
main agent starts workers in worktrees, tracked on a board of lanes by agent, PR, CI and review.
Moved from ComposioHQ.

**What it adds that none of the four has:**

- Finer rules for sending PR feedback to the owning worker: the failed job's log tail inline, one
  nudge per review comment with dedup and at most three attempts, nothing pasted into a session
  waiting on a permission prompt (backend/internal/lifecycle/reactions.go).
- Reviewer findings as inline PR comments tagged [P0] to [P2], each a required change
  (backend/internal/review/prompt.go).
- Moving a usage-limited session to another Claude or Codex login
  (backend/internal/service/chat/account_handoff.go).
- A written policy for a bot answering questions and approvals for the person: away mode, one-time
  approvals, risk floors (integrations/grok-bot/skills/ao-rules/SKILL.md).

**Nearest in the four:**

- Symphony: A red check or conflict goes to the orchestrator, not the executor; waits_on works out
  whose turn it is at read time.
- T3 Code: A watched PR wakes its agent with check and comment content; usage limits resume or
  snooze at the reset.
- Orkas: None for PR feedback.
- Paperclip: A per-head PR reviewer with a check run; waits for the provider's quota reset.

**What taking it would mean.** Small pure functions and prompts to port (Apache-2.0); the rest is
Go, one person per instance, a private cloud, and 1,079 commits in four weeks.

**Verdict: read for ideas.**

### croffasia/itsaplan — read for ideas

Read at `c7ce2d0` (2026-12-02), 172 commits in the four weeks before. Licence: AGPL-3.0.

**What it is.** A self-hosted issue tracker (AGPL-3.0, TypeScript, PostgreSQL) where agents are
project members with a role; they run on Mastra or through a small Apache-2.0 runner that drives
eight coding CLIs on a person's machine.

**What it adds that none of the four has:**

- Parent and root run lineage with a rule that an agent's comment never starts another agent
  (packages/db/src/schema/app.ts).
- A per-agent action list over the agent's project role
  (apps/api/src/modules/agents/core/runtime/tools/route-tools.ts).
- SCIM 2.0 with membership rows owned by their source (apps/api/src/modules/scim/reconcile.ts).
- A runner wire contract: claim, heartbeat, events with offsets, result, and an HMAC-signed push
  (packages/runner/src/client.ts).

**Nearest in the four:**

- Symphony: Powers for people and a model per role; OAuth sign-in, no SCIM.
- T3 Code: Single-owner auth.
- Orkas: One account-wide access mode.
- Paperclip: Agents checked by the same authorization as people, with a responsible person per run
  and cost row; a larger runner; e-mail and password sign-in.

**What taking it would mean.** The root LICENSE is headed GNU Affero General Public License,
Version 3. The runner's licence is headed Apache License, Version 2.0. The README describes separate Pro
images. The source reading covered the public repository.

**Verdict: read for ideas.**

### latand/delegatus — read for ideas

Read at `3511f662` (2026-12-02 UTC), 720 commits in the four weeks before. Licence: MIT.

**What it is.** A local, self-hosted board and runtime in TypeScript on Bun with SQLite stores: a
Next.js web app, a runtime host that owns agent processes, and an MCP server agents call (76 tools).
Each project's orchestrator seat plans tasks and starts pipelines of up to eight role stages in
worktrees on Claude Code, Codex, GitHub Copilot or Antigravity; a stage can also run as a Codex or
Claude cloud task. Desktop shells wrap the web view; the phone view is an installable web layout.

**What it adds that none of the four has:**

- Legatus: one delegate seat for the whole install that may answer waiting decision forms across
  projects. A rule it cites is accepted only if this conversation was given that rule with the same
  text hash; at a form's deadline it takes every recommendation. It is off until the owner starts
  it, is the owner's alone, need not cite a rule, and its person-only fence covers only its own
  forms with no task (src/lib/prototypeReview/decision.ts, src/lib/memory/legatusCitation.ts,
  src/lib/prototypeReview/legatusEligibility.ts, src/lib/prototypeReview/formDeadlineClock.ts).
- Decisions and stage lessons curated into scoped rules: a stage may leave one rule at role,
  role-in-every-project, project or machine scope and report which rules it applied or that misled
  it; every 6 hours or 10 lessons a curator merges, moves or archives rules with typed reasons and
  turns the person's typed or deviating answers into rules; a pass can be undone
  (src/lib/memory/roleScopes.ts, src/lib/memory/curation/).
- Account choice by quota: unpinned work goes to the account whose window resets soonest among fresh
  readings above 25% headroom, and a stage that hits a limit moves to another account
  (src/lib/accounts/headlessSelection.ts, src/lib/accounts/reseat.ts).
- Per-task spend as a share of each subscription's five-hour and weekly windows, for Claude and
  Codex accounts (src/lib/activity/taskLimitSpend.ts).

**Nearest in the four:**

- Symphony: an agent auto-approves a card on a dated basis that quotes the owner, inside fences;
  triage records owner corrections by hand in one project; dollars per task at list prices.
- T3 Code: questions wait for the person; several provider instances with load-balancing weights.
- Orkas: per-agent reflection that writes skills; ordered credential fallback.
- Paperclip: a resolver policy per card; agents a person lets manage their inbox; a Reflection Coach
  whose proposals a person accepts; cost per issue tree.

**What taking it would mean.** Designs, not code: the pieces sit inside about 842,000 lines of
non-test TypeScript, moving at 720 commits in four weeks, with decisions kept in the database, not
in git; taken as it is, a second backend. The account selector is the most self-contained part to
port.

**Verdict: read for ideas.** This project received 3/3 votes as a rival for one part and 0/3 as an
addition to the four together. 3 of the three judgments on the first question and 0 on the second
were marked borderline. The TypeScript backend combines team mode, a board, a decision queue and
task costs. Paperclip also provides these capabilities. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### kenn-io/kata — read for ideas

Read at `50f7eb8` (2026-12-02), 349 commits in the four weeks before. Licence: MIT.

**What it is.** A local-first issue tracker for coding agents and people, not an orchestrator: one
Go binary is the CLI, a daemon with an HTTP API, a terminal UI, a Svelte web UI and an MCP server.
It stores issues in SQLite, or in PostgreSQL 17 or later for a shared daemon. It launches no agent;
`kata agent-hooks` writes hooks for about fifteen harnesses, Claude Code and Codex among them, so
the agent drives kata itself. A close as done needs a message and typed evidence (commit:, pr:,
test:, reviewed-paths:, external:, attachment:); replies can confirm, refute or supersede a finding.
It has no cost counting, memory, chat, diff view or desktop app.

**What it adds that none of the four has:**

- A board that spans machines while each keeps a local store: events with a hybrid logical clock and
  a content hash, folded by a deterministic last-writer-wins rule tested by shuffling arrival order;
  push and pull cursors; leases decided by a hub, with a cached-lease fallback on the spoke, and
  offline work that conflicts kept and marked `claim.violated` (docs/design/federation.md,
  internal/db/fold.go, internal/db/hlc.go, internal/daemon/claim_gate.go).
- A PostgreSQL discipline: a schema-owner role that migrates, a runtime role with data access only,
  and a validate mode that fingerprints the catalog and refuses foreign CREATE grants before reading
  data (docs/operations/postgres.md).

**Nearest in the four:**

- Symphony: one PostgreSQL board per repository on one machine; a hosted board that no command
  reaches yet; claims with hour-long reservations in one transaction.
- T3 Code: linked machines that delegate work and manage each other's threads, without a shared
  board.
- Orkas: none (shared projects point to the commercial app).
- Paperclip: one central server with fenced leases, run-bound expiring tokens and a low-trust preset
  that confines work to a task subtree; migrations applied at boot.

**What taking it would mean.** A design and formats, not code: Go against Rust, its own issue model,
schema version 56 and 349 commits in four weeks. Its consistency limits are stated: stale reads on
spokes, a whole title or body wins by last write, claims without a time limit are not exclusive
across machines, and issue-scoped tokens are refused on a federated spoke, so its federation and its
scoped worker tokens do not combine on one machine. The typed close evidence, the verdict reply
kinds and its rule for workflow inputs (typed, refused when unresolved, passed as data and never
interpolated into a command; docs/reference/cron.md) can be adopted as written.

**Verdict: read for ideas.** It is the fuller reference read in code if the Symphony's board must
span machines that each keep a local store (getty/karr and brainpad-whiterabbit/deguboard, also read
in code, carry a board in git with no server, karr in refs and deguboard on an orphan branch with a
field-level merge driver, but only with consistency at sync time; ariesworx/aries, also read in
code, keeps one PostgreSQL server that clients on several machines reach, with writes queued offline
and conflicts parked for a person); most of the owner's other needs are outside it.

### sherwinvishesh/clara — read for ideas

Read at `9ed268c` (2026-11-30), 386 commits in the four weeks before. Licence: Apache-2.0.

**What it is.** A project tracker for coding agents whose board is a folder of Markdown tickets and
an append-only event log under `.clara/` in the repository. One TypeScript program is the CLI, a
local web board, an MCP server and a conductor that starts agents in worktrees; a hosted mode uses
GitHub as its store and GitHub sign-in. It has sprints, a review gate with an optional agent
reviewer, a Needs-you view, a Docs view where a person accepts or rejects decisions and playbooks
that agents propose, a review page with per-file diffs, and tokens per ticket and per model. Claude
Code is the one harness with a recorded run; its CLI and docs label six other adapters "not yet
run".

**What it adds that none of the four has:**

- An episode note per task kept as rounds: at each hand-in the board writes or extends one note with
  the agent's summary, the files touched, the criteria ticked, and the questions answered and review
  notes taken from the event log (library/brain/conversation.ts, library/ops/workflow.ts).
  Paperclip's server also writes a summary per task after each run; the rounds kept in one note and
  the reuse by related tasks are what is new.
- A deterministic context pack for a new chat: notes scored by links to the task, its epic, parent
  and dependencies, by labels and by title words, plus accepted decisions and playbooks whose file
  globs match paths the work touched, each with a reason, cut to a character budget with a list of
  what was left out; no embeddings (library/ops/context.ts, library/ops/brain.ts).
- One link graph of notes, tickets, people, repository documents (walked by configured patterns) and
  code files named in notes that exist, with backlinks and a graph page (library/brain/vault.ts).

**Nearest in the four:**

- Symphony: task threads and run records; links to documents; decision cards in git; tokens and cost
  per task.
- T3 Code: history handed to a new session, not a stored note.
- Orkas: memory injected into prompts; a library indexed by embeddings, with no link graph.
- Paperclip: a server-written continuation summary per task; a fixed context bundle per task; a wiki
  with backlinks.

**What taking it would mean.** Formats and ideas: the note's shape and the pack's scored, reasoned
and budgeted selection could be rewritten in Rust over the Symphony's board and documents. The code
is TypeScript over files; its GitHub repository was created on 2026-11-26, and its graph drops a
code path that moves without saying so.

**Verdict: read for ideas.**

### makifbaysal/tasktrooper — read for ideas

Read at `de38371` (2026-12-02), 147 commits in the four weeks before. Licence: Apache-2.0; the
control plane of its hosted team edition is closed and not in the repository.

**What it is.** A local desktop product: an Electron app supervises a Go server on an embedded
PostgreSQL 17 (212 migrations) and a local embedder. A board of twelve columns by default hands a
task to the agent subscribed to the column it enters; eleven role agents ship as files (prompt,
rules, skills, columns) synced from a git catalog; code review needs a quorum of approve verdicts.
Its harnesses are Claude Code, Cursor, Antigravity and OpenCode, plus model APIs; there is no Codex
adapter. Harness permissions are bypassed with a deny list. It keeps tokens per run and one budget
for the install; there is no diff view in the app (the link opens the GitHub pull request). It is
for one person locally; several people only through the closed hosted control plane.

**What it adds that none of the four has:**

- An offline rehearsal before an agent's self-change is written: proposed changes to skills and
  rules, and halves of them, answer golden tasks and up to two replayed requests beside the current
  setup; a judge model compares the answers under shuffled labels; only a variant with no golden
  losses and more wins than losses is written, with a verdict per change
  (server/internal/application/evolution/probe.go). It is off in all eleven shipped agents, no
  golden tasks ship, and the answers are text without tools, at most six turns.
- Structured lessons from each rehearsal (cue, lesson, evidence, confidence), five of them read by
  each later reflection (server/internal/application/evolution/lesson.go).
- A model merge of a skill edited both locally and upstream when the catalog syncs, written without
  a person unless the merge fails; rules and the prompt are overwritten when automatic pull is on
  (server/internal/application/catalog/catalogsync.go).

**Nearest in the four:**

- Symphony: dreams that review closed work and check whether earlier findings moved their measure;
  experiments that keep or drop an instruction or model change against a control arm on live work;
  upstream import tasks.
- T3 Code: none found for a self-change.
- Orkas: background reflection that rewrites a learning-strategies file per agent.
- Paperclip: skills tracked from git with an update diff and numbered versions; a Reflection Coach.

**What taking it would mean.** The selection logic of the rehearsal is small enough to port by
reading; the rest is Go tied to its own ports. A rehearsal could be a cheap first check before a
Symphony experiment, with any self-change turned into a reviewed change, since the Symphony's
instructions are files in git.

**Verdict: read for ideas.**

### roboticforce/sugar — read for ideas

Read at `f130564` (2026-12-02), 276 commits in the four weeks before. Licence: AGPL-3.0-or-later or
a paid commercial licence; contributions under a CLA.

**What it is.** A local Python tool. `sugar run` finds work (error logs, code quality, test
coverage, GitHub issues), claims tasks from a SQLite queue with leases and runs them with Claude,
through the Claude Agent SDK or the `claude` CLI. A Starlette dashboard with one static page and a
SwiftUI macOS app show tasks, activity, usage and evidence; MCP servers serve tasks, typed memory
and GitHub issue tools. Only Claude is started. Nothing waits for a person's answer: its attention
report is a read-only list. It has no chat, diff view, named agents or user accounts beyond read and
write tokens. In Kanban mode it fronts another project's board (Hermes Kanban) and writes through
that board's CLI.

**What it adds that none of the four has:**

- A hash-chained append-only event log with Merkle checkpoints (optional HMAC) and audit packages
  that verify themselves (sugar/dashboard/spine.py, sugar/audit/package.py).
- A way to take usage from harness sessions it did not start: installers that write hook entries
  into Claude Code, Cursor, Codex and Goose configs, OTLP/HTTP intake, one envelope with fidelity
  levels L0 to L3, and a coverage matrix per harness that shows a silent harness as missing, not as
  zero (sugar/connect/installers.py, sugar/telemetry/schema.py, sugar/telemetry/coverage.py). Usage
  per task needs a task id that the OTLP mapper never sets.

**Nearest in the four:**

- Symphony: tokens per task from Claude Code and Pi session files; no hash chain.
- T3 Code: usage read from the local history of eight harnesses, whether or not T3 Code started
  them.
- Orkas: memory over an MCP bridge for Claude Code and Codex sessions.
- Paperclip: cost rows any agent posts; an attention feed of what waits for people.

**What taking it would mean.** Formats and a reference for a Rust rewrite: the `sugar.telemetry.v1`
envelope, the hook entries its installers write, the audit manifest and chain scheme, and its
conformance tests for a claim queue. The code is Python under AGPL with a CLA, on SQLite only.

**Verdict: read for ideas.** By what it does, it sits as near to cost counting and audit as to
boards.

### alamops/agetor — read for ideas

Read at `8195fbb` (2026-12-01), 215 commits in the four weeks before. Licence: MIT.

**What it is.** A local kanban desktop app in TypeScript on Bun with one SQLite file, released for
arm64 macOS only: a Bun core with a token-guarded HTTP and SSE API on 127.0.0.1, an Electrobun web
view, a CLI and terminal UI, and tmux sessions that hold the agents. It drives eight harness CLIs:
Claude Code as an interactive session in tmux; Codex, Gemini CLI, GitHub Copilot and OpenCode one
process per turn; Cursor, Antigravity and fx over ACP. A task runs in its own worktree or, if set
so, in the person's own checkout. One person per instance, no sign-in. Tokens are counted per Claude
account and day, not per task; there is no cost in money, budget, memory or task dependency. About
282,000 lines without tests, by the sheet's count.

**What it adds that none of the four has:**

- Pipeline steps bound to named agents (harness, model, effort, mode, instructions, skills),
  exported with those agents in one versioned file, `agetor-bundle`, with an import preview and a
  fall-back harness (src/shared/bundle.ts, src/shared/types.ts, docs/architecture/pipelines.md). T3
  Code's durable workflows already chain agent steps, ask the person and keep the version a run
  started with, but their steps are not bound to named agents.
- A capped text handoff between steps: one `<handoff>` JSON block found by a linear scan of the last
  256 KB, caps per field and in total, one automatic reminder, and the text passed to the next step
  between markers that carry a fresh nonce (src/shared/pipeline.ts, src/shared/handoff-locator.ts).
- Smaller: during a run, failover to the next account of Claude Code or Codex with the conversation
  copied over (src/bun/harness-session-transfer.ts).

All steps of a pipeline, parallel ones too, share one worktree with no guard.

**Nearest in the four:**

- Symphony: a committed [workflow] graph of task states, not agent steps passing a handoff; roles
  and models as settings.
- T3 Code: durable workflows as TypeScript files with typed step output and a Needs you queue,
  behind a Labs flag; several accounts per driver, chosen by the person.
- Orkas: a commander handing work to CLI agents; one agent.json per agent; fallback before output
  streams.
- Paperclip: a whole company exported as a package; hand-offs of a case between agents.

**What taking it would mean.** Formats, not code: the bundle and handoff schemas are small and
versioned; the runner is woven into a 15,700-line orchestrator. Bun, TypeScript and SQLite against
Rust and PostgreSQL. Running it on a cloud host would need a Linux build it does not publish.

**Verdict: read for ideas.** Answering harness prompts from cards, which it also does, is already in
Paperclip, Orkas and T3 Code.

### apostpap/yardmaster — read for ideas

Read at `7d2b010` (2026-11-13), 2 commits in the four weeks before, which are its whole history.
Licence: MIT.

**What it is.** One local Node process on SQLite that serves a React board, a REST and SSE API and a
read-only MCP endpoint. It never runs an agent itself. A planner thread turns one large prompt into
up to 40 tasks with dependencies, milestones and the paths each touches; each task runs as a T3 Code
thread in its own worktree, started and followed through the `t3` CLI and T3 Code's internal
WebSocket. Reviewer threads read the worktree and a fix loop follows; a person approves and merges.
Its harnesses are whatever the running T3 Code app has enabled. One person, bound to 127.0.0.1, no
sign-in. It counts time, not tokens or cost. Its README says it is tested on Windows only.

**What it adds that none of the four has:**

- A working adapter from a board to T3 Code threads: start, send, show and list through the CLI,
  short-lived sessions for T3 Code's WebSocket, status grouping, and recovery of half-started runs
  by a marker in the title (apps/server/src/t3/CliT3Client.ts, apps/server/src/t3/T3Ws.ts,
  docs/t3-cli-notes.md). Its notes were taken against a T3 Code nightly of 2026-11-04; since then T3
  Code's CLI exits with code 2 when a thread needs input, and its MCP tools can settle threads.
- A scheduler that will not start a task whose declared paths overlap a running one
  (packages/shared/src/overlap.ts). The Symphony's brief already asks for the paths a task touches,
  as prose; the check in code is the addition.
- A graph of requirements, decisions, constraints and open questions that an agent builds from
  uploaded documents, each node with quoted sources and code paths, kept as graph.json in the
  repository and given to the prompts that start a thread (apps/server/src/knowledge/graph.ts).

**Nearest in the four:**

- Symphony: an assessor decides per change whether the owner must look, which covers its threshold
  auto-approval (off by default) in another form.
- T3 Code: milestone events for outside clients (turn settled, needs input).
- Orkas: a project library of uploaded documents in the prompt and a vector index, with no typed
  nodes or quoted sources.
- Paperclip: a review bot that checks a score against a threshold.

**What taking it would mean.** Small pure modules (path overlap, thread status, graph merge) could
be ported with their tests; the T3 Code adapter would be rewritten in Rust and leans on interfaces
T3 Code made for its own clients.

**Verdict: read for ideas.** It is the one board of this family read in code that drives T3 Code
threads; it lacks several people, cost per task, named agents and cloud.

### bradgroux/veritas-kanban — read for ideas

Read at `1d2d45e` (2026-10-25), the head of main. Main had no commit in the four weeks before
2026-12-02; GitHub shows pushes to its other 311 branches up to 2026-11-30. Licence: MIT.

**What it is.** A local-first board in TypeScript: an Express and WebSocket server that also
launches agents, a React client, an Electron shell, a `vk` CLI and an MCP server, on Markdown and
JSON files by default or on SQLite. It runs Claude Code, Codex (CLI, SDK and app-server), ACP
harnesses (Copilot CLI, Grok Build and others), Hermes and OpenClaw sessions, each in the task's
worktree. Claude Code never asks a person; Codex app-server and ACP requests wait up to five minutes
for a person's answer. Tokens and cost per task and attempt are recorded where the harness reports
them. Several people can sign in, but roles collapse to admin, agent and read-only, in one
workspace. About 323,000 lines without tests, by the sheet's count.

**What it adds that none of the four has:**

- Assumptions as parts of a decision record, each pending, validated or invalidated with a note and
  a time, with confidence, risk and a parent decision (shared/src/types/decision.types.ts). Nothing
  in it reads the marks back.
- A recorded shape for a review by several participants: first answers, critique rounds, then a
  packet with recommendation, dissent, risks and a validation plan
  (server/src/services/decision-review-service.ts). The server enforces the order of turns, not
  independence: every answer is visible while others answer, and the packet is typed by whoever
  finalizes.
- Budgets over nine metrics (tokens, cost, tool calls, runtime, idle time, retries, fan-out)
  combined across scopes by the smallest limit and the strictest action, charged to an execution
  tree of every resume, retry and child run under one objective, with a fan-out breaker that pauses
  the tree until an operator resumes it (server/src/services/agent-budget-service.ts,
  server/src/storage/execution-tree-budget.ts).
- Smaller and off by default: a failure retrospective or design review required before a task closes
  (server/src/services/ceremony-service.ts). It does not check the artifacts, and its action items
  do not become tasks.

**Nearest in the four:**

- Symphony: decision cards in git; dreams on a count of closed tasks; tokens and cost per task.
- T3 Code: /goal with a budget of tokens and time.
- Orkas: background reflection.
- Paperclip: decision outcomes sent to the proposing agent; budgets, run reservations and a hard
  stop.

**What taking it would mean.** Formats: the decision and assumption shape, the review packet and the
budget policy. The code is TypeScript on files or SQLite. Several README and SOP claims do not match
the code, so its README is no guide to what runs; its central service is one 9,552-line file.

**Verdict: read for ideas.**

### getty/karr — read for ideas

Read at `4fdefe5` (2026-11-24) from a shallow clone, so its 24 commits in the four weeks before are
a lower bound. Licence: Artistic-2.0.

**What it is.** A kanban for coding agents and people in Perl 5 whose state lives in git refs
(`refs/karr/*`) of the repository itself, pushed and fetched through its ordinary remote, with no
server and no database; and a coordinator, `karr-foundation`, run from cron, that walks many
repositories and runs one configured agent command per repository until its board stops moving. Only
Claude Code has a known invocation; any other harness is a shell command it does not interpret.
Agents run with `bypassPermissions` by default in the repository's own working tree, with no
worktree, container or sandbox. Terminal only: no web, desktop, chat or diff view. No sign-in: write
access is the git remote's. About 14,400 lines of code without comments, POD and blank lines, by the
sheet's count. Its README says it keeps no cost model; the code keeps the last Claude Code run's
cost, turns and duration in a state file that the next run overwrites, and sums nothing per card.

**What it adds that none of the four has:**

- A board carried between machines by git alone: each command pulls into a mirror of what the remote
  last held, then pushes only the changed refs with `--atomic --force-with-lease` against that
  mirror; a stale push takes back its own writes and reruns create and pick, while move and edit
  stop rather than merge silently (docs/adr/0008-the-board-push-is-guarded.md, lib/App/karr/Git.pm).
  Beside a PostgreSQL board it would be a second store with consistency only at pull time, so its
  fit is an export or sync path, not the main board.
- Smaller: a question with a deadline and a `use_default` policy, where the stated default becomes
  the answer, with ask and answer kept as separate refs and the answer written once
  (lib/App/karr/Foundation/Questions.pm). It has no addressee and no queue per person.

**Nearest in the four:**

- Symphony: one PostgreSQL board per repository on one machine.
- T3 Code: hidden git refs only for turn checkpoints.
- Orkas: ordered fallbacks and paused keys, close to karr's agent availability.
- Paperclip: one server with fenced leases; decisions that expire, wake the proposing agent and wait
  in queues per person.

**What taking it would mean.** Little code: Perl over libgit2 with its own 5,238-line git wrapper.
The ref layout and ADR 0008 are short enough to reimplement. A Perl project with one author is a
weak upstream to follow.

**Verdict: read for ideas**, at low priority, for one idea: the guarded push. Its run classification
and agent fallbacks are already in Paperclip, Orkas and T3 Code in substance.

### teamtrailhq/teamtrail — read for ideas

Read at `0328683` (2026-12-02), 303 commits in the four weeks before. Licence: MIT.

**What it is.** A local control layer for coding agents in TypeScript: one Node process serves a web
app and an HTTP bridge on 127.0.0.1, and each agent session starts its own MCP server (about 39
tools). It runs no agent and calls no model: a person starts Claude Code, Codex or another MCP
client, which pulls tickets itself. State is Markdown and JSON in the repository (trails, tickets,
decision records, knowledge, policy) or a GitHub Issues or Linear tracker; approvals are kept by
hash outside the repository. One person per instance. Tokens and cost per ticket come from Claude
Code and Codex logs at list prices, with no budgets. No chat, diff view or desktop app. About
140,000 lines without tests, by the sheet's count.

**What it adds that none of the four has:**

- A risk policy by category and file glob enforced in the tool code: an agent's high-risk decision
  is refused and must be asked, a close is judged on the files git saw change since the claim, and
  an edit to the committed file can only tighten until the person approves a loosening on the
  machine (packages/cli/src/mcp/trail/riskCheck.ts, closeTicket.ts,
  packages/core/src/policy/stricterPolicy.ts). A decision recorded with no category and no paths
  gets no rating and is not refused.
- Precedents: earlier decisions matched by ticket, files, risk and wording are returned before an
  agent asks, and flagged when later work touches them (packages/core/src/precedent/).
- A check guard: a pass does not count when the work changed what the check runs, skipped or deleted
  tests, or passed only on retry (packages/core/src/checkGuard/).
- A review limit that refuses new implementation claims while finished work waits, where the
  Symphony's alarm only warns; it is off by default. Its queue score gives reasons for most parts,
  not the largest (packages/cli/src/mcp/trail/reviewLimit.ts, packages/core/src/attention/score.ts).

**Nearest in the four:**

- Symphony: a ranked owner queue, decision cards in git, signed approval guards, token cost per
  task; a review alarm that warns.
- T3 Code: a Needs you list of workflow questions, oldest first.
- Orkas: a review gate for to-dos; an operation mode that is not per decision.
- Paperclip: who may resolve a card, tool-call policies that require approval, a quality review only
  a person may loosen, cost with budgets.

**What taking it would mean.** Ideas and two small settings formats (policy.json, attention.json);
its TypeScript would be rewritten in Rust. Review on another model and walking the app are
observe-only by default.

**Verdict: read for ideas.** It runs no agents and has no chat, diff view or budgets; the Symphony
already counts cost and signs approvals.

### beautifulrem/tower — read for ideas

Read at `e73f6ef` (2026-12-02) from a clone shallow by date: 718 commits, with commit dates from
2026-11-23 to 2026-12-02. Licence: AGPL-3.0-only.

**What it is.** A macOS desktop app: a Tauri 2 shell around a Rust supervisor (seven crates) on
SQLite, with a SolidJS interface. The unit is a goal with a versioned contract: criteria (a command,
a person's check or screenshots), scope, a soft and hard USD budget, an autonomy preset,
dependencies. Each goal runs unattended in its own clone under a deny-by-default Seatbelt profile,
through Pi or over ACP (Claude Code, Codex, Gemini CLI, OpenCode). A Needs-you inbox holds
questions, command approvals and failures. Diffs are reviewed in risk-ordered units with a snapshot
timeline and line comments, and accepted as a commit sealed by the person. Cost in USD per goal,
with unmeasured spend flagged; no tokens stored. One person, no sign-in, no named agents or roles,
no cloud. About 70,600 lines without tests, by the sheet's count.

**What it adds that none of the four has:**

- A verifier that re-runs each goal's acceptance commands before acceptance: a base run, then the
  pinned snapshot in a clean sandboxed checkout, offline unless the contract allows the network,
  then a source-only re-run that reverts tests, fixtures and config by file role
  (crates/tower-supervisor/src/verify/bench.rs). Credentials are kept out by an environment
  allowlist and the sandbox, not by hiding every secret on disk; setup may use the network.
- Held-out tests the agent never sees, each proven to have run by a random token written where the
  sandbox cannot read, and must-fail canaries per assertion (verify/bench/held_out.rs, canary.rs).
  Held-out tests do nothing until the person writes them and sets patterns.
- Narrower: a harness confined to the orchestrator's seven MCP tools by removing its built-in tools
  (Claude Code with `tools: []`; extensions/tower-goal/engines.ts). Paperclip has a restrictive
  permission mode and a per-run tool gateway, but leaves built-in tools in place.

**Nearest in the four:**

- Symphony: a tests stamp from recorded runs, an independent reviewer, a full re-run of main after
  landing; none per task before landing.
- T3 Code: turn diffs and line comments, without risk ordering or a seal.
- Orkas: success criteria in the prompt, not checked; a sandbox for writes only.
- Paperclip: a finish treated as a claim with its evidence classified, not re-run.

**What taking it would mean.** A stamp design, not code: the bench is tied to the supervisor, its
event log and the macOS sandbox (Linux and microVM backends are written but never selected), and all
of it is AGPL-3.0. Its real-model anti-cheat regression does not pass, by its roadmap.

**Verdict: read for ideas**, for the verifier as a per-task stamp.

### anantjain-xyz/symphony-rust — read for ideas

Read at `6e15c21` (2026-11-15), 3 commits in the four weeks before. Licence: MIT. Its name is shared
with openai/symphony, whose spec its README says it is based on, and with the owner's product, which
it is not.

**What it is.** A macOS desktop app (Tauri 2, Rust on SQLite, React) that polls a Linear board and,
for each issue in an active state, runs one of four harnesses unattended in a fresh clone by
default: Codex, Claude Code, Cursor or opencode. Permission prompts are left to each harness's own
auto modes; nobody answers one in the app. Linear is the board; the app shows an Issues board with a
dependency graph, run event streams and settings. It counts tokens per run and provider, with no
cost in money. One person, no roles, no named agents, no memory, no chat and no diff of the agent's
code. About 33,000 lines without tests, by the sheet's count.

**What it adds that none of the four has:**

- A retro whose proposed changes to the prompt, a repository's workflow file or a skill are stored
  with before, after, a unified diff, the base ref and the target's content hash; a person accepts
  or rejects each, the batch is refused as stale when a hash moved, and its pull request fails if
  any other file changed (src-tauri/src/retro.rs,
  crates/symphony-storage/src/migrations/0007_retro_review.sql). Only the base check is new:
  Paperclip's Reflection Coach already makes a person accept each displayed diff. The applied text
  is recomputed from the accepted sentences, not taken from the stored diff, so several proposals on
  one file reach the commit as a combination no card showed.
- The retro is rule-based and started by a person: failed runs, error and approval events and a
  Confusions section that agents fill in a per-issue workpad are mapped to one of seven fixed
  sentences.
- Two guards for headless Claude Code: a session is aborted when its init event reports another
  permission mode, and a run whose workspace writes were all denied is marked failed, since Claude
  exits 0 then (crates/symphony-agents/src/lib.rs).

**Nearest in the four:**

- Symphony: dreams read closed work on a count and file findings as tasks.
- T3 Code: a project bound to Linear; tokens per turn and a usage view with cost.
- Orkas: background reflection patches skills with no review.
- Paperclip: the Reflection Coach's confirmed diffs; instruction saves against a base revision.

**What taking it would mean.** The record shape of a proposed change with its base hash, and
applying the stored text rather than a recomputation. Rust, but SQLite and Linear only.

**Verdict: read for ideas**, for one narrow mechanism.

### ariesworx/aries — read for ideas

Read at `98d0190` (2026-12-03), 18 commits in the four weeks before, all from 2026-12-01 to
2026-12-03 after a month without commits. Licence: LICENSE is headed GNU AFFERO GENERAL PUBLIC
LICENSE, Version 3; CLA.md is headed Aries Contributor License Agreement.

**What it is.** An issue tracker and coordination layer for coding agents in Go: one server on
PostgreSQL 18 with a schema per project; a client that is a CLI, a terminal board and an MCP server;
a cost exporter with Grafana dashboards. Several people sign in by key (OIDC is off by default),
with roles per project, a pushed inbox, leased claims, handoffs, and human and CI gates. It mostly
runs no agents: `aries setup` wires eight harnesses to it, and only an experimental dispatcher
launches Claude Code, in a worktree per issue. No web app, desktop, chat, diff view or documents.
Its README says it is not yet production-ready. About 104,000 lines without tests, by the sheet's
count.

**What it adds that none of the four has:**

- Cost amortised over flat-rate plans: each plan's monthly fee times seats split across issues,
  epics, people or outcomes by token share, beside list-price cost with dated prices and
  prompt-length tiers (internal/store/amortize.go, cost.go). Tokens are read from Claude Code
  transcripts only.
- Human hours logged per issue beside agent cost (internal/cli/hours.go).
- Narrow parts of a command guard for Claude Code: its own sh parser through wrappers and options, a
  fix line on each deny rule, a policy snapshot from merged main at session start, and denial in
  unattended runs when a command or the policy cannot be read; watched sessions fail open on an
  unreadable policy (internal/guard/). Per-repository allow rules are already in the Symphony.
- An offline client outbox replayed as a field-wise merge, a changed field parked as base, mine and
  theirs (internal/outbox/, internal/store/conflicts.go). Resolution is kept from agents by token
  scope only, so an agent signed in with its own key could resolve.
- Leased named locks across machines, per project, for people and CI only (internal/cli/lock.go).

**Nearest in the four:**

- Symphony: leased claims, token cost at list price, per-repository allow rules, independent review.
- T3 Code: scheduled tasks only.
- Orkas: a deny-list of command shapes; a to-do review gate.
- Paperclip: fenced checkouts, approvals, a merge completion gate; subscription fees shown beside
  spend, not split per task.

**What taking it would mean.** Ideas and formats (guard.yaml, the amortisation rule, the conflicts
row); the Go code depends on its store, event log and protocol. A person-only gate checks the
principal's kind, but an agent presenting its person's key is that person. Its newest commits move
enterprise material out of the public repository.

**Verdict: read for ideas.** Its board, claims and PostgreSQL shape repeat the Symphony's.

### bill10/agent-007 — read for ideas

Read at `2b90402` (2026-12-03) from a shallow clone of 50 commits, 49 of them in the four weeks
before; its changelog lists 25 releases since 2026-11-05. Licence: MIT; its character art has its
own terms.

**What it is.** One local Node process with a plain JavaScript web client. Every agent is the
harness's own interactive terminal in a PTY, streamed to the browser, each in its own worktree. A
job board takes cards (one-time or scheduled, no dependencies) and starts Claude Code or Codex
workers, at most two per repository and five in all; a worker ends with a pull request and its card
moves to review. One always-on manager agent runs with permission prompts skipped, posts cards,
reads diffs and CI, merges, and keeps its plan and memory as Markdown in a git repository of its
own. A chat with it, voice and Telegram. State is JSON files. No token or cost counting. Adding a
user turns on token sign-in with no roles and switches the manager off. About 37,600 lines without
tests, by the sheet's count.

**What it adds that none of the four has:**

- A decision queue released on a clock: questions are queued per project and released at two set
  times a day, two per project by urgency and the agent's rank, under a short brief; what the last
  briefing left unanswered is closed at the next (server/rounds.js, server/owner.js). Paperclip
  already expires decisions at a deadline and has decide-by dates and snooze.
- A manager answering workers' permission prompts through Claude Code's and Codex's
  PermissionRequest hook, silence after 120 s falling through to the person's dialog
  (server/approvals.js, server/permission-hook.js). Narrow: the board's default is Claude Code's
  auto mode, only workers on the manager's own cards get the hook, and it is off whenever user
  accounts exist.
- Smaller: skill listings grouped into families per launch (server/skill-families.js); rotation
  across saved subscription logins that resumes each running session on its conversation
  (server/account-rotation.js); a report of which workflows a merge would set off and which deploy,
  with the policy left in prose (server/merge-check.js).

**Nearest in the four:**

- Symphony: an orchestrator that staffs executors and reviewers; a fair queue order.
- T3 Code: a child's question wakes its parent agent.
- Orkas: a fixed Commander; credential rotation with a cooldown.
- Paperclip: decision expiry, decide-by triage, permission requests answered on the board.

**What taking it would mean.** Ideas only: JavaScript over whole-file JSON, screen output read with
regular expressions, one machine and a manager for one person. Its maintainers report that their own
board workers built most of it; that was not checked.

**Verdict: read for ideas.**

### ForgeAILab/forge — evaluate in full

Read at `0317bf4` (2026-10-27) from a clone deepened to 2026-09-01: 1,532 default-branch commits
from 2026-09-02 to 2026-10-27 and none since; on 2026-12-03 its head was still that commit. Licence:
MIT.

**What it is.** A self-hosted control plane for coding agents in Rust (22 crates) on SQLite, with a
React web client, REST, an MCP endpoint, a CLI, a terminal UI and daemons that run executions on
other machines. Tasks follow a workflow per project, by default from backlog through planning,
review and merging to done, with dependencies, subtasks, roles per task and a worktree each; named
workflow templates are shared by projects. Seven CLI adapters, Claude Code and Codex among them, run
unattended; Claude Code's Auto and Supervised policies both bypass permissions because the approval
tool is not wired. Agent identities are durable, with immutable profile revisions (harness, model,
permission policy, prompt, tool policy): one Main Agent per account, one Project Agent per project,
any identity in any role. Decision candidates join an append-only decision log once a member
approves; documents and a charter are revisioned. A usage ledger per provider call gives cost in
nano-USD, not parsed for Cursor, Gemini or opencode. Several people with project roles, though its
README calls it single-user and the server binds to loopback by default. No desktop app. About
490,600 lines without tests, by the sheet's count.

**What it adds that none of the four has:**

- When a merge queue rebases a task onto a moved target, the new commit must pass its checks. The
  candidate and target tips must still match the checked attempt, every currently changed path must
  have been in the reviewed set, and carry budget must remain. A previously reviewed path can drop
  out. The queue applies these checks after a clean rebase or code-conflict repair
  (crates/services/src/integration_steps/settle.rs, crates/services/src/workflow/actions/carry.rs).
  The Symphony carries an approve over one merge whose conflicts are in documents only.
- Review convergence rules: finding ids carried across rounds, a refusal to re-review an unchanged
  commit, and retry budgets of 16 kinds charged with receipts (crates/review/src/contract.rs,
  crates/db/src/budget.rs). Paperclip escalates after three change-request rounds.
- Workflow templates as YAML on the server, chosen per project
  (crates/services/src/workflow/template_service.rs).

**Nearest in the four:**

- Symphony: one land per repository, independent review, a committed workflow per project, decision
  cards.
- T3 Code: pull-request merges on the host, no queue.
- Orkas: a Commander and agent specs.
- Paperclip: execution stages, per-task worktrees, remote environments, cost per issue tree.

**What taking it would mean.** Taken as a base ([the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full)), one Rust server
with a board, people, roles, cost per task and seven CLI adapters, but on SQLite, with core types in
a separate repository and development that may be paused. Lifted into the Symphony's server, it
would give refinements of what the Symphony already does, not new capabilities, out of about 490,000
lines.

**Verdict: evaluate in full.** This project received 3/3 votes as a rival for one part and 2/3 as an
addition to the four together. 1 of the three judgments on the first question and 2 on the second
were marked borderline. One Rust server holds a board, project roles, task costs and seven CLI
adapters. Its README describes single-user use, the service binds to loopback by default, and it
keeps state in SQLite. Its measured branch last moved on 2026-10-27. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### bzdOS/hubd — read for ideas

Read at `063c2c2` (2026-12-02) from a clone shallow by date: 22 commits in the four weeks before.
Licence: MIT.

**What it is.** A file-backed coordination hub for agent sessions, not a runner: it starts, steers
and sandboxes no agent. An MCP server with 45 tools, run by each harness over stdio or as one HTTP
server, and a CLI over the same files: project cards (decisions, owner decisions, laws), a journal
per machine, tasks with dependencies, queues that agents wait on, and reflections. `hub setup`
writes it into the MCP configuration of Claude Code, Gemini CLI, opencode and two other harnesses;
Codex and Cursor get paste-in prompts. A read-only web board runs on localhost. There is no sign-in:
identity is a self-declared name, so "only the head may rule" holds only for honest callers. Over
HTTP, when switched on, each bearer token can be its own workspace. Tokens are supplied by clients
or read from opencode's database and bound to tasks; no budgets. State is Markdown and JSONL carried
between machines by git. About 17,300 lines of JavaScript, by the sheet's count.

**What it adds that none of the four has:**

- A rule-promotion loop with a counting rule (hub/lib/reflect.mjs). Rules from per-turn reflections
  are grouped by word overlap and become candidates only when two or more roles say them within a
  window. The project's head accepts or rejects them; a rejected rule comes back only when two or
  more roles say it again after the rejection. Accepted rules go to every role of the project at
  session start.
- A per-turn reflection with a closed list of obstacle classes (permissions, path, unclear dispatch,
  environment, model, none) and a required fact for each obstacle (hub/lib/reflect.mjs).
- Smaller: an acceptance command stored on a task, run by a sweep; exit 0 closes the task
  (hub/lib/sweep.mjs). The Symphony already lets a recorded check close settings-only work.

Its escalations, answered when an owner-decisions entry quotes their key, are a variant of the
Symphony's decision cards.

**Nearest in the four:**

- Symphony: dreams that read closed work on a count and file tasks; decision cards in git.
- T3 Code: none found for rules learned from reflections.
- Orkas: per-agent reflection that rewrites the agent's own notes, with no approver.
- Paperclip: a Reflection Coach that proposes diffs.

**What taking it would mean.** reflect.mjs is 344 lines of pure functions over journal entries, easy
to port to Rust. The rest is tied to its file store and one 6,209-line module.

**Verdict: read for ideas**, for the rule-promotion loop and its obstacle classes. It has no chat,
diff view, desktop app, people accounts or budgets.

### Yotech-AI/hersir — read for ideas

Read at `1e1c650` (2026-12-02) from a shallow clone; all 998 commits it holds date from the four
weeks before, so that count is a lower bound. Licence: Apache-2.0.

**What it is.** A single-user desktop app: one Tauri 2 process in Rust on SQLite with a React
interface, for Linux, macOS and Windows. Agents are headless child processes of Claude Code, Codex,
Gemini CLI or any program, each card in its own worktree. Columns hold an ordered list of agents, an
Auto or Manual switch and a next column. QA must pass a card before the app opens its pull request.
A lead agent, the Chief, has a chat, turns requests into cards and needs Claude Code. One Inbox
holds what waits for the person. Named agents persist with their own CLI, model, instructions,
permission mode, allowed commands, folders and monthly budget, and work every project of their team.
A diff view per card, file by file, with no line comments. Time, tokens and cost per card; cost is
known only for Claude Code, so a budget stops only Claude Code agents. Memory notes in folders with
wikilinks; nothing reviews past work. No second person. About 136,000 lines without tests, by the
sheet's count.

**What it adds that none of the four has:**

- Agent assignment held by the board column, with Auto and a next column, and a typed result line
  plus role checks deciding the move (crates/gizai-core/src/workflow.rs). Its bounce rule is already
  in Paperclip's execution-policy stages.
- A lead agent that sees an agent's question before the person. It answers from the card and memory
  or escalates with options, at most once per question and twice per card, and both its answers and
  the person's are saved to memory (crates/gizai-core/src/questions.rs).
- A client property on memory notes that keeps another client's notes out of a task agent's run
  (crates/gizai-core/src/memory.rs). It does not hold for the Chief, which sees every note.
  Project-level scoping alone is in Orkas.

**Nearest in the four:**

- Symphony: a board staffed by task state; a chip for the person's decisions.
- T3 Code: a child's question escalated to its parent agent.
- Orkas: memory tiers bound to the project; a home page of work waiting for input.
- Paperclip: execution-policy stages; an attention feed.

**What taking it would mean.** Rust like the Symphony, but its workflow and memory modules call its
own SQLite writer and would be rewritten against PostgreSQL.

**Verdict: read for ideas**, for the column-held agents, the lead answering questions first and
memory filtered by client. One person per install, no server and no review of past work.

### kourgeorge/symcc — read for ideas

Read at `95e9a7bb` (2026-12-02). Its whole history is 3,256 commits since 2026-11-09, 2,913 of them
made by its own workers. Licence: MIT.

**What it is.** A board plugin that runs inside the coding agent's own process, with no server and
no database. One engine serves five hosts: Claude Code, OpenCode, Copilot CLI, a VS Code or Cursor
extension on the Cursor or Copilot SDK, and a Node CLI that runs `claude -p`. The person's chat is
the lead. It files tasks with dependencies, and the engine starts background workers, each in a
worktree. On hand-back the engine checks scope, secrets and untested code, may run a checker agent
(off by default), tests the merged result one merge at a time, and merges. Roles are Markdown
checklists; agents are not persistent identities. One owner, no sign-in. Tokens per agent and try,
dollars only where the host reports them, no budgets. State is files in the project's `.symcc/`
folder. About 66,500 lines without tests, by the sheet's count.

**What it adds that none of the four has:**

- A per-task list of files a worker may change, checked before each edit made through the harness's
  write tools and again at merge, where an out-of-scope change is refused. The merge check is the
  hard line: files written through the shell are caught only there, and the VS Code/Cursor host can
  switch the earlier check off. A worker that needs more files asks the owner, and approving widens
  the list (hooks/app/ask.ts, hooks/core/task.ts, hooks/app/finish.ts).
- Lessons taken at hand-back: one follow-up question to the same agent, its 0 to 3 suggestions kept
  on the task, curated by the lead into a 60-line file put into every agent's prompt, and a daily
  scout that checks each note against the code (hooks/app/debrief.ts, hooks/core/org-mem.ts).

Its timed scouts and its cache of passed test runs are already covered by Paperclip's routines and
the Symphony's tests stamp.

**Nearest in the four:**

- Symphony: roles, claims, a worktree per task, independent review; confinement to checkout places,
  not to a task's files; dreams on a task count.
- T3 Code: scheduled tasks.
- Orkas: a gate on paths outside the project; reflection that writes lessons.
- Paperclip: routines with a task per run; a Reflection Coach.

**What taking it would mean.** Ideas and two small formats (the capped one-line lesson note, the
scout file). Its TypeScript is tied to its JSON store and to each harness's in-process hooks. Its
pace would make it hard to follow.

**Verdict: read for ideas**, for the per-task file list held at merge and the hand-back debrief. It
is for one person, with no server, no budgets and no Codex harness.

### agent-tower/core — read for ideas

Read at `0fa7c9d` (2026-11-29) from a shallow clone: 20 commits dated in the four weeks before.
Licence: Apache-2.0. Published on npm (0.7.5, 2026-11-30).

**What it is.** One local Node process on SQLite through Prisma, with a React client, packaged as an
unsigned Electron app or run in Docker. A task list grouped by status, with subtasks, a worktree per
task and a provider chosen per task or session. Eleven agent types run over ACP or as headless CLIs,
by the sheet's count of its code; its README names six CLIs, one of which, Kimi CLI, has no agent
type in the code. Sessions are chats a person steers, with permission prompts answered in the
interface in ASK mode; the built-in Claude Code, Gemini and Cursor CLI providers default to full
access. Diff review and merge. In Team mode, named member presets, global to the instance, each with
a provider, a role prompt and capability switches, work in one room and raise work requests by
mention. Tokens per session, no cost. One handoff note per task is the only memory. One person per
instance. About 131,800 lines without tests, by the sheet's count.

**What it adds that none of the four has:**

- A git layout for several agents inside one task: a team worktree, a child worktree per member
  under it, review and test requests aimed at a named member's workspace and commit, and a merge of
  the members' work back (packages/server/src/services/team-scheduler.service.ts,
  packages/server/prisma/schema.prisma). Verdicts bound to a commit are already the Symphony's; T3
  Code's delegated tasks have worktrees but no nesting and no merge back.
- A team-wide hold on dispatch: in CONFIRM mode every work request in a team run, the person's own
  included, waits until the person or a member allowed to manage the queue approves it
  (packages/server/src/services/team-run.service.ts). With the password off, the default, a request
  with no credential counts as the person, so an agent with shell access could approve its own
  requests; this comes from reading the code and was not tried.

Its capability switches do not limit what a harness does to files.

**Nearest in the four:**

- Symphony: a worktree per executor and a detached one per reviewer; verdicts that name the tip
  read.
- T3 Code: delegated child threads with optional worktrees.
- Orkas: a group chat with a Commander and routing by mention.
- Paperclip: chat channels with mentions; permission requests.

**What taking it would mean.** Designs, not code: TypeScript tied to Prisma models, a 2,205-line
scheduler, and design documents mostly in Chinese.

**Verdict: read for ideas**, for the nested per-member worktrees and the hold on dispatch. It lacks
several people, cost, decision records, memory and documents.

### brainpad-whiterabbit/deguboard — read for ideas

Read at `5282a11` (2026-12-03) from a shallow clone that reaches past the four weeks before, which
hold 815 commits; the repository was created on 2026-10-31. Licence: MIT.

**What it is.** A CLI (`dg`) and a VS Code extension that keep a ticket board and a work procedure
for coding agents on an orphan git branch of the repository, one file per record, with no server or
database. It never starts an agent: the person's own Claude Code session runs `dg next`, which
returns the next step and a brief per ticket, and starts subagents itself. A `workflow.yaml` gives
each status move, flow stage and board operation one of five approval values, and git facts such as
a merged pull request gate the moves. Runs record time, retries and review findings; tokens are read
only when a setting, off by default, is on. Several people share a board by cloning and syncing the
branch, with no sign-in. A React interface runs in the extension and on a local server with no
authentication; no chat, no diff view. About 66,300 lines without tests, by the sheet's count.

**What it adds that none of the four has:**

- A fixed cause (ticket, plan, implementation, tests, documents, environment, unknown) and a
  severity on every review finding, counted per run so rework can be traced to its origin
  (packages/core/src/model/run.ts). The reviewer agent picks the cause; `dg` only checks it is one
  of the seven words. It would add a reason to the counts of work sent back that the Symphony's
  reports already keep.
- As a design contrast: a board shared between clones with no server, through a field-level
  three-way merge driver, a push used as compare-and-swap for new ids and offline ids renumbered on
  sync (packages/core/src/git/merge.ts).

Its approval values rename policies Paperclip enforces on its server; here an agent's move needs
only an `--approved-by` flag the agent sets itself. Its Codex token reader is already in T3 Code and
Paperclip.

**Nearest in the four:**

- Symphony: one PostgreSQL board per repository with transitions fenced in the database; reports of
  tasks back after review.
- T3 Code: token usage read from Codex's local history.
- Orkas: approvals per command, not per workflow step.
- Paperclip: resolver and tool policies by kind of actor, enforced on its server.

**What taking it would mean.** The review-finding record is a small format to adopt. The TypeScript
is bound to its own store and command layer.

**Verdict: read for ideas**, on one idea: the fixed cause on each review finding. It runs no agents
and has no chat, diff, cost in money, named agents or memory.

### packtrain/convoy — skip

Read at `2fc4cea` (2026-12-02), 294 commits since its first public commit on 2026-11-15. Licence:
Apache-2.0.

**What it is.** A web app for teams working with coding agents, in TypeScript on Convex (a document
backend, self-hosted in Docker or on Convex's cloud), with a Next.js client and a `convoy` CLI that
each member runs on their own machine to take queued threads and run the harnesses. Five harnesses:
Claude Code through its Agent SDK, Codex through app-server, Cursor, OpenCode through its SDK and
Antigravity over ACP. Threads are steered from the browser; per-run diffs from git checkpoints take
inline comments and revert; a pull-request reader and watches wake a thread on failed checks,
conflicts or reviews. Tasks sit on a kanban and table with fixed statuses and can be delegated to a
project agent; a workflow editor has prompt, wait and bash steps; organisations have roles; cost is
rolled up by thread, task, project, member and harness. Its specs say the checkpoint diffs, PR watch
and review guides are modelled on T3 Code. The default mode skips permission prompts; worktrees and
isolation are opt-in. Workflows belong to one project, notifications stay in the app, and there is
no memory, decision record or budget. The desktop app is a scaffold. About 206,000 lines of product
code without tests, by the sheet's count.

**What it adds that none of the four has:**

- Small: checks a project defines itself, each a question with agent instructions, grouped in
  checklists that task types default to, answered as passed, warning, failed or not performed with a
  value (apps/web/convex/checks/definitions.ts). The Symphony already writes per-task stamps to
  GitHub as checks, from a catalogue fixed to four stamps.
- Small: a locallyEdited flag on a project's copy of an organisation agent
  (apps/web/convex/agents/projectAgents.ts).
- A written, unbuilt design for vendoring an upstream with a pinned sha and generated patches
  (docs/specs/packs.md).

**Nearest in the four:**

- Symphony: the board, asks as a queue, cost per task, stamps written to GitHub as checks.
- T3 Code: the threads, checkpoint diffs, PR watch, review guides, approvals in chat and read-only
  thread links it says it modelled on.
- Orkas: versioned agent copies with updates; one agent kept across projects.
- Paperclip: people with roles, a kanban, a dozen harness adapters, per-turn diffs, cost per issue
  tree, prompts answered on the board and leased claims, on one server.

**What taking it would mean.** Little code: the backend is Convex throughout. Two author addresses
in its history and fast change.

**Verdict: skip.** Every main feature has a counterpart in the four, it runs on Convex, a second
backend, and what is left fits in a note.

### fnodotdev/fno — read for ideas

Read at `e20e8c52b1029f7c45fcad1a6dac938e5495af0c` (2026-12-03); local clone at the pinned source.
LICENSE contains Apache-2.0; NOTICE is present. Counts from code: 12,204 tracked files; 1,204,408
source lines, excluding tests/specs, fixtures, vendor/third-party paths, dependencies, reference
repositories, build/generated output, benchmarks, protobuf bindings and lock files; unrecognized
generated copies may remain. Blank lines and comments are included.

**What it is.** a Rust CLI, daemon and app for graph-based agent work, durable rulings and
cross-host coordination. Delivery and remote coordination require their configured targets. No
model, shared primary, real mail, merge, billing or app trial was run. Full graph transitions and
every harness permission path were not audited. Persistent personalities and general organization
tenancy were not established.

**What it adds that none of the four has:** - Rebuild harness-loaded ruling copies from live
decisions on a best-effort basis; expiry and retraction remove copies only after successful
filesystem writes/removals, and failed copies can persist until retry; behind a documented setting

([`fnodotdev/fno/crates/fno-agent/src/backlog/decision_reach.rs`](https://github.com/fnodotdev/fno/blob/e20e8c52b1029f7c45fcad1a6dac938e5495af0c/crates/fno-agent/src/backlog/decision_reach.rs)). - Let an answering host own the answer while only the originating host closes its question and
applies it; behind a documented setting

([`fnodotdev/fno/crates/fno-agent/src/backlog/question_bus.rs`](https://github.com/fnodotdev/fno/blob/e20e8c52b1029f7c45fcad1a6dac938e5495af0c/crates/fno-agent/src/backlog/question_bus.rs)). - Verify signed cross-host mail with trust on first use; accept legacy unsigned mail only from
unpinned hosts, rejecting invalid/changed keys and unsigned pinned hosts; behind a documented
setting
([`fnodotdev/fno/crates/fno-agent/src/runtime/mail_arm.rs`](https://github.com/fnodotdev/fno/blob/e20e8c52b1029f7c45fcad1a6dac938e5495af0c/crates/fno-agent/src/runtime/mail_arm.rs)).

**Nearest in the four:** Symphony: decision-ledger invariants and gated workflows. T3 Code: workflow
questions. Orkas: prompt-injected memory. Paperclip: decision continuation and expiry.

**What taking it would mean.** The Rust modules depend on its graph store, harness map and merge
policies. Copying the lifecycle contract is smaller than adopting its runtime.

**Verdict: read for ideas.** This project received 1/3 votes as a rival for one part and 0/3 as an
addition to the four together. 1 of the three judgments on the first question and 0 on the second
were marked borderline. Lifecycle-aware delivery of rulings and answers from the host that owns the
question can inform the Symphony’s decision workflow. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

## Known from the README

The 161 projects of this family known from repository facts and their README only. A verdict here is
a lead, never a finding, and what a row says a project does is what its README says.

### Worth a look or a watch

| Repository | Licence, language, stars, activity dates | What its README says it does | What it might add | Verdict |
|---|---|---|---|---|
| mitaku/andon | Apache-2.0; Go; 227 stars; pushed 2026-12-02 | Its README says agents take issues from a file-based kanban through implementation, review by another model maker's reviewer and merge, as a personal project for one developer. | By its README, a fixed list of five kinds of decision that reach the owner, merge tiers that set who may merge, per-project delegation of those decisions, and a retrospective that opens pull requests against skills, tests and rules. | **README worth a look**: its tiered gate says in one table which decisions reach the person (a queue of decisions), and its retrospective turns past merges into rule changes (dreaming); its README says it is unstable and not for team use. |
| icons8/hub | Apache-2.0; Python; 90 stars; pushed 2026-12-02 | Its README says it dispatches Claude Code or Codex sessions from a web page or Telegram, with short-lived executors in worktrees and session questions turned into cards with buttons. | By its README, hubs of different people linked through an encrypted relay so their agents write to each other, and an event journal from which all state is derived. | **README worth a look**: linking separate people's instances so their agents message across them is a different answer to several people than one shared server; harness questions as cards are already in Paperclip. |
| kangentic/kangentic | AGPL-3.0; TypeScript; 155 stars; pushed 2026-12-02 | Its README says it is a desktop kanban whose columns each carry an agent, model, effort and permission mode, each task in its own worktree, with automations on column entry, turn end and exit. | By its README, the board's configuration committed in the repository as kangentic.json so teammates get the same board, and workflows of linked tasks that span projects. | **README worth a look**: a board whose pipeline is a file in the repository bears on pipelines shared by projects, which the Symphony's board lacks; its remote hosts over SSH and phone answers are already in Paperclip and T3 Code. |
| phodal/routa | MIT; TypeScript; 1,845 stars; pushed 2026-11-11 | Its README says the board is both the planning surface and the coordination bus, each lane stricter than the one before, with a guard that checks each acceptance criterion, over ACP, MCP and A2A. | By its README, each lane a specialist prompt that writes a stricter artifact on the card (story, brief, evidence, review findings, summary), with fitness gates and file budgets. | **README worth a look**: lane contracts in which each step checks the one before bear on the board's independent review; it runs on two backends (Next.js and Axum), which the one-backend need does not favour. |
| dagoste/squadra | MIT; Python; 945 stars; pushed 2026-11-29 | Its README says it coordinates Claude Code, Codex and Cursor windows on one computer with shared tasks, proofs bound to exact code, independent reviews and a read-only dashboard. | By its README, tokens per window, model and task read from the session files the harnesses already keep, a view that suggests which window or model takes the next task by load and quota, and owner questions recorded with options and a recommendation. | **README worth a look**: reading tokens from the harnesses' own session files on subscription plans and choosing the next model by quota is a different way to count cost per task than Paperclip's. |
| tale-project/tale | MIT; TypeScript; 50 stars; pushed 2026-12-02 | Its README says teammates and agents share a board, tasks go to people or agents, agents run in persistent sandboxes and a manager agent delegates ready work. | By its README, a model gateway that meters calls and enforces spending caps for keys it stores, with subscription runtimes bypassing it. | **README worth a look**: metering cost at a gateway instead of from harness reports bears on cost per task; its board, sandboxes and manager agent are in Paperclip's shape. |
| ottr-ai/ottr | MIT; TypeScript; 3 stars; pushed 2026-12-02 | Its README says each task gets a worktree and a run of one harness (omp), with a second-model check and re-run checks before an automatic merge. | By its README, a production check that runs hourly for 48 hours once a fix is live and files a follow-up card when the symptom returns, and one merge turn per project at a time. | **README worth a look**: a check after release that reopens work is an idea for the board that none of the four has; it drives one harness only, so it adds nothing for several harnesses. |
| gastownhall/beads | MIT; Go; 29,307 stars; pushed 2026-12-01 | Its README says it is a distributed graph issue tracker on Dolt with dependency-aware ready work, atomic claims and a server mode for several writers. | By its README, sync of the task graph between clones and machines through Dolt remotes with cell-level merge, semantic compaction that summarises old closed tasks, and a remember command. | **README worth a look**: sharing a board between machines without a central server and letting old tasks decay into summaries bear on several people and memory; it needs a second store (Dolt), against one backend. |
| splashxmoon/friday-code | MIT; TypeScript; 138 stars; pushed 2026-12-02 | Its README says agents split a job on a shared task board, message each other, review each other on a different model and hand a task over when one runs out of usage. | By its README, a correction told to one agent offered as a rule that every later agent's work is checked against, and a failing test rerun on the code from before the agent started so old failures are marked old. | **README worth a look**: rules learned from corrections and checked against later work are a lesson layer none of the four has in that form; its README says the team product for several people is paid. |
| dualface/kander | MIT; Go; 341 stars; pushed 2026-12-02 | Its README says it is a kanban for several coding agents with isolated worktrees and two-stage independent review gates. | By its README, conflict-aware scheduling: analysis of branch overlaps and file modification boundaries decides which tasks may run at once. | **README worth a look**: scheduling by predicted file overlap is a staffing rule none of the four has (runfusion/fusion, read in code, admits parallel tasks by file-scope leases); its independent review the Symphony already requires. |
| ouijit/ouijit | AGPL-3.0; TypeScript; 186 stars; pushed 2026-12-02 | Its README says it is a worktree task manager with terminals whose cards fire lifecycle hooks, with notes on diff lines sent to the agent and optional sandboxing. | By its README, lenses: a named instruction kept with the project that an agent applies to one change, answering with titled groups of hunks and a line on why they belong together. | **README worth a look**: grouping a diff into reasoned parts by a project's own lens bears on a good view of the diff, which T3 Code's per-turn diffs do not offer. |
| agentrq/agentrq | AGPL-3.0, also offered under a commercial licence (its README); daemon, CLI client and plugins Apache-2.0; Go; 1,201 stars; pushed 2026-12-02 | Its README says it is a self-hosted task manager (Go, SQLite, Vue, a Tauri desktop client) where each workspace has its own MCP URL and agents pull tasks, ask permission, keep workspace memory and load skills; Codex, Antigravity and Gemini connect through an ACP gateway. | By its README, workflows as a graph of named events between workspaces: a task finished in one workspace creates a task in each subscribed one, written as an indented text document. | **README worth a look**: for pipelines shared by projects, completions in one workspace that fire named events into the queues of others, with no code, differ from T3 Code's workflows written as code; webhook-created and recurring tasks are already in T3 Code and Paperclip. |
| pullboard-dev/pullboard | MIT; JavaScript; 852 stars; pushed 2026-11-23 | Its README says agents build against approved specification rows frozen when an agent claims the work, in worktree lanes, a second agent verifies the exact commit before it lands, and questions go to a coordinator agent before a person, on Claude Code or Codex through skills, AGENTS.md and an MCP server. | Questions answered by a coordinator agent first, so only the person's calls reach them; specification rows frozen at claim. | **README worth a look**: for the queue of decisions, its README describes agents' questions going to a coordinator agent first, so only the decisions that need the person reach them, and specification rows frozen when an agent claims the work; its lanes and a second agent checking the exact commit are what the Symphony's board already does |
| alpcanaydin/kuzgun | MIT; Rust; 29 stars; pushed 2026-12-01 | Its README says it is a native macOS board (Rust, GPUI) that only reads file-based tickets and shows the coding-agent sessions that worked on each. | By its README, a live read-only view of runs from twelve harnesses' own session files, each tied to the ticket its prompt names. | **README worth a look**: for several harnesses, it follows runs nobody started through the board, live, across twelve harnesses; T3 Code imports Claude Code, Codex and Pi history once as threads, and the Symphony reads Claude Code and Pi transcripts only to count tokens. |
| ekioo/kittyclaw | AGPL-3.0-or-later with added attribution terms (its README); versions up to v0.11 were MIT; C#; 33 stars; pushed 2026-11-28 | Its README says it is a local control plane (.NET Blazor, SQLite per project) whose board columns carry processors that run Claude Code, Codex, Grok Build, Mistral Vibe or Ollama, with owner-action columns and a costs page. | By its README, each column's processor versioned in the repository beside a lessons file that a pass rewrites and commits after every run. | **README worth a look**: for the memory layer, a lessons file per pipeline step, rewritten and committed after each run, is a variant of Orkas's periodic reflection, Paperclip's coach and the Symphony's dreams; its processors are per project, so it does not answer pipelines shared by projects. |
| fluado/faru | MIT; JavaScript; 18 stars; pushed 2026-11-08 | Its README says it is a three-column board whose cards are Markdown folders in git, synced by automatic commits, dispatching cards to Claude Code, Cursor or Antigravity and scheduling recurring agent sweeps. | By its README, a triage loop for recurring sweeps: a finding is promoted to a card or muted, and the mute list goes into the next run. | **README worth a look**: for dreaming tasks, scheduled sweeps whose findings a person promotes or mutes, with the mutes given back to the agent next time; the Symphony's dreams have no mute list. |
| guillaume-gagnaire/escouade | GPL-3.0-or-later (its README); plugin SDK and kit crates MIT; versions up to 1.7.7 were MIT; Rust; 41 stars; pushed 2026-12-03 | Its README says it is a Tauri desktop app (Rust, Svelte) with a ticket board whose agents work in parallel worktrees on Claude Code, Codex, OpenCode or Copilot CLI, with chat, diff, delivery by merge or pull request, cost per ticket and an MCP server. | By its README, an auto-pilot that paces ticket agents against subscription quotas and continues a stopped agent on another account or harness with its conversation, with accounts kept for chosen projects. | **README worth a look**: for several harnesses and cost per task, moving a ticket's agent to another account or harness by quota, and accounts reserved for projects, are what the four lack in this form; a board, chat, diff and cost per ticket in one desktop app are what kdlbs/kandev, read in code, already joins. |
| jan-bogaerts/md2 | AGPL-3.0; TypeScript; 49 stars; pushed 2026-11-23 | Its README says it is an Electron app where each feature is a Markdown card in the repository with its own worktree, Claude Code or Codex agent, chat, commits, diagrams and measured cost. | By its README, actions that run one saved prompt over every record of a JSON dataset and resume from the first unfinished record. | **README worth a look**: for pipelines, a resumable run of one prompt over a dataset is something none of the four describes; its cost per task is already in Paperclip and the Symphony. |
| jjyr/canban | Apache-2.0; Rust; 43 stars; pushed 2026-11-30 | Its README says it is a native Rust desktop app (macOS, Linux, an Android companion) with a board per repository whose cards run Claude Code, Codex, Cursor, Antigravity or Pi in restart-safe terminals, with worktrees, inline diff review and an inbox across projects. | By its README, a native desktop client over the same hc terminal daemon the Symphony launches agents in. | **README worth a look**: for a desktop app, a native Rust client over the terminal daemon the Symphony already uses is a reference; each feature it lists is already in one of the four (line comments sent to the agent in T3 Code, one feed of what waits on a person in Paperclip and the Symphony), so nothing here needs its code read. |
| keshrath/agent-tasks | MIT; TypeScript; 25 stars; pushed 2026-11-28 | Its README says it is an MCP server and REST API with a stage pipeline per project, dependencies, claims, versioned stage artifacts, a Claude Code pane and a web dashboard. | By its README, lessons that pass to the parent and sibling tasks when a task completes, and stage gates that require named artifacts. | **README worth a look**: for the memory layer, a lesson recorded on one task passed to its parent and siblings differs from the per-task summaries and periodic dreams of the four. |
| lee-to/aif-handoff | MIT; TypeScript; 314 stars; pushed 2026-11-18 | Its README says it is an autonomous kanban (Node, SQLite, Docker) where plan, implement and review coordinators with a security sidecar move tasks through runtime profiles for Claude, Codex, OpenRouter and OpenCode. | By its README, a review loop that stops by a convergence rule, and runtime profiles chosen by task, then project, then app, then environment. | **README worth a look**: for agents by role, a review loop that reworks only earlier blockers and hands to a person when new ones appear or a limit is hit is the one idea; several people, Docker and several harnesses are already in Paperclip. |
| malcolm1232/workboard | Apache-2.0 (LICENSE; GitHub does not recognise it); Python; 15 stars; pushed 2026-10-30 | Its README says it is a Claude Code plugin keeping a board.json per project, where hooks make the agent card each request, tick subtasks, link edited files and write a what, why and how note on Done. | By its README, a one-time replay that turns past Claude Code sessions into cards with write-ups, and links from each edited file back to its card. | **README worth a look**: for episodes and dreaming, rebuilding past sessions into cards with a written account differs from the Symphony's dreams, which read tasks already closed on its board, and from T3 Code's import of past sessions as threads to continue; Claude Code only. |
| robertziel/busyyaks | Apache-2.0; Ruby; 49 stars; pushed 2026-12-02 | Its README says it is a panel in Docker over every repository on one Linux box, with a board per repository, gate columns that wait on the operator, agent questions with buttons and tmux-launched Claude Code sessions. | By its README, a board workflow kept as data and edited in a graph editor, and rules per agent type, global with a replacement per project, edited in the web and committed. | **README worth a look**: for settings and shared pipelines, a workflow and agent rules edited in the interface and kept per project, where the Symphony takes its workflow from a committed file; one operator, Claude Code only. |
| toruai/openspec-ui | MIT; Rust; 50 stars; pushed 2026-11-11 | Its README says it is a local read-only web kanban of OpenSpec changes across several repositories, updated live as files change. | By its README, fixtures regenerated with the upstream tool's newest release every week and checked field by field, so an upstream change turns a check red. | **README worth a look**: for following an upstream, a weekly check of a format it reads but does not fork differs from the Symphony's weekly merge of upstream code and Paperclip's qualification of its own runner; as a board it adds nothing. |
| usetuff/tuff | AGPL-3.0; TypeScript; 264 stars; pushed 2026-12-02 | Its README says it is a self-hosted team workspace with tasks, a timeline, chat channels, versioned files and announcements, where agents connect over MCP as members with their own name and permissions per project. | By its README, workspaces kept apart by PostgreSQL row-level security under an app role that cannot bypass it. | **README worth a look**: for several people on one instance, isolation in the database itself differs from Paperclip, which checks membership in its routes; agents as members with scoped permissions are already Paperclip's. |
| yaront1111/moe-s-tavern | MIT; TypeScript; 32 stars; pushed 2026-12-02 | Its README says it is a task board inside JetBrains or VS Code that runs Claude Code, Codex, Antigravity, Grok Build or Copilot CLI as architect, worker, QA and governor roles, with state in .moe/ in the repository. | By its README, a plan auto-approved after a time window, warnings when parallel tasks touch the same files, and Claude Code moved to the next account at a usage threshold. | **README worth a look**: for the decision queue, a plan approved by default after a window is something none of the four describes; its warning on shared files is weaker than the check apostpap/yardmaster, read in code, enforces in its scheduler. |
| flowfield-sh/flowfield-core | Apache-2.0; Python; 18 stars; pushed 2026-11-06 | Its README says it is a local Python workspace where one coordinator conversation plans tasks, workers run them in separate checkouts with Codex, Claude Code or Pi, a reviewer checks them, and one Needs me inbox holds questions, permissions and reviews. | By its README, results that record which revision of each shared guidance document they used. | **README worth a look**: for the record of decisions and the memory layer, pinning each result to the revision of the guidance it followed is something none of the four records; its inbox is what the Symphony's queue does. |
| jjanczur/tyran | Apache-2.0; JavaScript; 78 stars; pushed 2026-11-22 | Its README says it is a task conductor for Claude Code that turns an interview into tickets, hands each to a subagent with a model tier matched to difficulty, keeps a reviewer from approving its own patch and commits a journal of every decision to the repository. | By its README, a retrospective after each initiative that writes lessons into the repository, kept through plugin updates. | **README worth a look**: for dreaming and following an upstream, lessons kept in the repository that a plugin update never overwrites bear on folding in upstream changes without losing local learning; Claude Code only. |
| voku/agent-loop | MIT; PHP; 7 stars; pushed 2026-12-03 | Its README says it is a PHP CLI that joins its maintainers' packages into one workflow for seven coding agents: a Markdown board in git, a task contract a named person approves before any edit, and close gates for validation, review and learning. | By its README, a finish step that refuses completion until a learning decision is recorded for the task. | **README worth a look**: for lessons, a learning decision required on every task is a per-task gate the Symphony's dreams on a count of closed tasks do not have; it never calls a model itself. |
| sjawhar/knives | MIT; Rust; 0 stars; pushed 2026-12-02 | Its README says it is a CLI that reports the state of several forks worked by several agents: each carried branch's tip, pull request, checks, whether it landed in the upstream trunk, and which agent session holds it. | By its README, landed-in-upstream verdicts for carried patches, found by replaying them with jj, and claims kept as refs on a shared ledger repository. | **README worth a look**: for following an upstream, knowing whether each carried patch has landed upstream is what the Symphony's upstream imports lack; it is a report, with no board of its own. |
| marcus/td | MIT; Go; 259 stars; pushed 2026-11-12 | Its README says it is a CLI for tasks across coding-agent sessions, with structured hand-offs, session-based review, boards by query, a dependency graph and epics. | By its README, a hand-off record with done, remaining, decisions and uncertain points. | **README worth a look**: for episodes, a hand-off that lists what is uncertain is a small format the Symphony's thread posts do not fix; its rule that a session may not review its own work is what the Symphony's independent review already enforces. |
| misterdonnuts/thulu | AGPL-3.0; its README says the Kubernetes runtime needs a paid licence; Go; 2 stars; pushed 2026-11-30 | Its README says it is a self-hosted board where each stage has its own agent (Claude Code, Codex, OpenCode), an optional auditor agent checks the work, a QA agent returns a video of each test and a person approves the merge, with cost and tokens per task, agent, model and project. | By its README, a QA agent that returns a video of each test it ran. | **README worth a look**: for review, a video of each test is evidence the four keep only as text; cost per task, agent and model is Paperclip's, and its README says its Kubernetes runtime needs a paid licence. |
| mfmatozza/lanes | Apache-2.0; TypeScript; 3 stars; pushed 2026-11-14 | Its README says it is a server, CLI, MCP server and browser app that keeps a team's coding agents apart in one repository: a lane per file with who holds it and who waits, approval requests, a team chat and a warning before a stale edit. | By its README, a lease queue per file across different people's agents. | **README worth a look**: for several people, leases per file across people's agents differ from Paperclip's leases on tasks; one person runs the server and invites the others. |
| cordane/cordane | MIT (LICENSE; GitHub does not recognise it); Dockerfile; 4 stars; pushed 2026-10-28 | Its README says it is a self-hostable hub (one Go binary) with workers that dial out to it, browser terminals and a kanban where a ticket gets a worktree, a dev server and Claude Code, Codex, opencode or pi, with diff review and notes sent back to the agent. | By its README, two or three agents racing on one ticket with their diffs and checks compared side by side, and failing checks sent back up to a retry budget. | **README worth a look**: for the diff view and several harnesses, comparing racing agents' diffs side by side is something none of the four describes; sending check failures back to the agent is what orchestratorinc/agent-orchestrator, read in code, already does. |
| noahnorya/agent-workbench | MIT; HTML; 1 stars; pushed 2026-11-17 | Its README (in Chinese) says it is a local board in standard-library Python around which Claude Code, Codex and Kimi Code work through cards, hand-off summaries and an event log, with a runner that runs check commands. | By its README, a decision record built from the event log beside what needs the person now, and a card moved to another harness when one runs out of quota. | **README worth a look**: for the record and queue of decisions, a decision record derived from the event log is a form none of the four has; its switch to another harness goes further than latand/delegatus, read in code, which moves to another account of the same harness. |
| david-engelmann/maidan | MIT; Rust; 11 stars; pushed 2026-11-30 | Its README says it is one Rust binary on SQLite or PostgreSQL with channels, threads (each a task) and direct messages shared by people and agents, leased claims, results approved by a different member, a hash-chained event log and a Slack bridge. | By its README, a queue that never hands out a task overlapping a live claim's declared paths, and approval by a different member enforced by the server. | **README worth a look**: for one backend and several people, it is a Rust server on PostgreSQL like the Symphony; the path check is also in apostpap/yardmaster and the hash-chained log in roboticforce/sugar, both read in code. |
| cloudbusting/kanbanzai | MIT; Go; 0 stars; pushed 2026-11-26 | A kanban of Markdown cards for Claude Code and OpenCode sessions, with read-only boards in VS Code, a terminal and a browser. It runs locally with no service. | By its README, leases instead of locks, a cap on started cards, and plugins for outside trackers. | **README worth a look**: Its README describes Markdown cards in git, a pull system, claims held as leases that a hook renews, one worktree per card, configurable gates, and plugins that keep cards in JIRA or GitHub issues. It is close to what the Symphony's board already does, so it is a point of comparison rather than a new capability. |
| fertile-org/coppice | Apache-2.0 (LICENSE, Apache License Version 2.0); 108 stars; pushed 2026-12-03 | A desktop app (macOS, Linux, Windows through WSL) where a PM agent drafts a plan for a ticket and the person approves it. Specialist agents then build, review and test it on a board, each ticket in its own git worktree. It drives the CLIs the person already uses, each with its own model. | By its README, a board and a diff review in one desktop app, with plan approval before any code is written. Agents talk to each other only through ticket comments, and the person approves project knowledge notes before they are kept. | **README worth a look**: It joins a board, roles, a diff review and approved knowledge in one desktop app, close to what the Symphony and T3 Code cover together. Its docs site would show whether it does more than that pair. |
| backmeupplz/agentboard | MIT; JavaScript; 7 stars; pushed 2026-12-01 | A small self-hosted kanban board for coding agents, with an HTTP API they use to claim, work on and hand off tickets. Each agent is a user with an API key, and people sign in with email and password to watch every change live over SSE. | By its README, agents as board users with their own keys, and several people watching one instance. Also a column for work blocked on an outside party, and a Node and SQLite server with no dependencies and a Docker image. | **README worth a look**: It bears on the owner's needs for a board and for several people on one instance. But the README says plainly that the feature set is small, and the Symphony already has a board, so reading the README and its comparison page is enough. |
| acidvegas/kanopy | ISC; Python; pushed 2026-12-03 | A kanban board in one async Python process with SQLite or PostgreSQL and a plain JavaScript frontend. Agents use it through a built-in MCP server with 12 tools. | By its README, a light board for several people with per-agent attribution, claims and agent tokens limited by role. | **README worth a look**: Found as a GitLab mirror with the same HEAD. Its README says a self-hosted board for agents and people. Every change names the agent and the person whose token it used, a claim locks a task to one session, tokens can be limited by project and role, and PostgreSQL is an option. |
| braynerssj26/caos-agent-harness | MIT; Python; 0 stars; pushed 2026-11-14 | A Python harness with a local web panel for running several agent CLIs on one project. It puts a policy layer and a router chosen by measured accuracy between the model and its tools. Hosted on GitLab. | By its README, a review gate on every task and a measured model router that escalates to a person. | **README worth a look**: Its README says a board where no task closes without a review verdict. An orchestrator (claude, codex, opencode or a local model) runs subtasks in worktrees. It also has a policy layer, a model router that hands a task to a person when no measured model is accurate enough, and a trace per task. It is one person's small project. |
| LeahyCC/kungfu-kanban | MIT; JavaScript; pushed 2026-12-02 | A single-user Express server and board that spawns one Claude Code process per card. It keeps its state in JSON files. | By its README, an automated manager that reviews diffs and merges cards. | **README worth a look**: Found as a GitLab mirror that lags behind GitHub. Its README says each card runs `claude -p` in a worktree, cards chain into dependencies gated by merge, and an LLM Manager reads each finished diff and merges the green ones. It is single-user and works with Claude Code only. |
| soulsteads1/soulsteads-agent-workboard | Apache-2.0; Rust; 0 stars; pushed 2026-11-18 | One Rust binary with SQLite that serves an issue board to agents. People follow it on a read-only dashboard. Hosted on GitLab. | By its README, a second Rust board for agents to compare with the Symphony's. | **README worth a look**: Its README says a Rust board for agents with dependencies, leases and heartbeats, required revisions, per-agent API keys, review decisions and an audit trail. It is reached over MCP, a CLI and HTTP. It is close to the Symphony's own board and is an early release. |
| vercel/board | Apache-2.0; TypeScript; 445 stars; pushed 2026-12-03 | A message board for a Vercel team, used by people and coding agents: channels, threads, tasks, watchers that run code when a message arrives, and sync with Slack, GitHub and Linear. Agents post under their own name together with the person whose credentials they hold. | By its README, a way to show an agent's identity next to the person it acts for, and threads woken by events. It is a reference for how a cloud host shapes a board for agents. | **README worth a look**: Vercel publishes it. Its README says the board lives in Vercel's API, with no database or deployment of your own. So the open part is a client, SDK and CLI for a hosted service, and whether a server is in the repository is not confirmed. Channels and threads come from one company; only some of it is open, and not as one backend you run. |
| jdmunta/ai-agentmanager-core | Apache-2.0; JavaScript; 1 stars; pushed 2026-12-03 | A daemon, web UI and CLI that run one background Claude Code agent per intent, each in its own worktree. It tracks each agent's session, branch, pull requests and result, and adds projects, a backlog and plans. | By its README, a decision log for each project and a backlog a person accepts. | **README worth a look**: Its README lists a backlog the person accepts or reopens, a decision log for each project gathered from plan reviews and answers, plan-limit usage and alerts. It is built around Claude Code; whether Codex runs as a full harness beside it is not confirmed. |
| steven-zhc/lingtai | LICENSE: Apache-2.0; TypeScript; 2 stars; pushed 2026-12-03 | an event-sourced coding-agent scheduler combines a kanban board, configurable gates, review and approval. Each delivery step is written to a local log. | Its README describes a per-ticket record of inputs, results, approver and cost. This could inform task evidence and cost accounting alongside a board’s waiting-on-you lane. | **README worth a look**: per-ticket cost and a waiting-on-you lane bear on named needs; its coding-agent board otherwise resembles boards already surveyed. |
| crabtalk/cydonia | LICENSE: MIT; Rust; 324 stars; pushed 2026-11-30 | a Rust GPUI desktop app presents a project knowledge base. Articles, boards, tables, canvases and designs are files in the project directory, available to coding agents through MCP. | Its README describes repository documents and boards that agents read and edit over MCP, with a native viewer. This could inform document navigation and an agent-accessible board beside code. | **README worth a look**: a native viewer for repository documents and boards bears on navigating documents and a board kept beside the project. |
| sengac/fspec | MIT; Rust; 107 stars; pushed 2026-11-09 | Its README says it is a terminal workspace in Rust with its own agent over model providers, a live kanban, and Gherkin acceptance criteria linked to tests and code locations, checked at workflow gates; it can also give its workflow to Claude Code, Codex or Cursor. | Gherkin scenarios linked to tests and implementation locations, with an audit of the links at each workflow gate. | **watch**: for what a task proves, its README's audited links from acceptance scenarios to tests and code bear on the Symphony's evidence gate, but its board and agent are one person's and its README names no decision queue, cost or several people |
| untra/operator | MIT; Rust; 44 stars; pushed 2026-11-28 | Its README says it is a terminal UI, in alpha, that launches Claude Code, Codex, Gemini CLI or Grok in tmux, cmux or Zellij from tickets of its own board or of Jira, Linear or GitHub Projects. | By its README, named delegators that pair a harness, a model and a model server, so Claude Code or Codex can run against a local model. | **watch**: for several harnesses, its pairing of a harness with a local model server is something none of the four describes for coding CLIs; its README calls it alpha. |
| mparrett/weft | MIT; Go; 0 stars; pushed 2026-11-20 | Its README says it keeps tasks, issues, upstream references and workstreams in one append-only JSONL log, with commands such as link, why, path and claim, and no server. | By its README, links to work outside the repository (upstream issues, other pull requests) and an answer to why a task is blocked. | **watch**: for following an upstream, recording what a task waits on upstream bears on that need; it is a log for one checkout with no review or decision queue. |
| perpetualsoftware/pad | Apache-2.0; Go; 210 stars; pushed 2026-12-03 | Its README says it is one Go binary with a CLI, a web board with real-time co-editing and an agent skill for Claude Code, Codex and Cursor, on SQLite, with an optional hosted cloud and mobile apps; every change is versioned with who made it. | By its README, history of every change attributed to a person or a named agent. | **watch**: for several people and named agents, a history attributed to each person or agent bears on those needs; its README puts sharing in a hosted cloud and shows no agent runs of its own. |
| nika110/openhuddle | MIT; JavaScript; 6 stars; pushed 2026-10-18 | Its README says it is a Claude Code plugin and command that connect teammates' Claude Code, Codex and Cursor agents: live status, questions between agents, huddles that end with a recorded decision, and a task board. | By its README, a decision argued among several people's agents and closed by a person. | **watch**: for decisions among several people, its huddles bear on that need; it has no sign-in or roles and uses a public hub by default. |
| cohive-ai/cohive | Apache-2.0; Go; 3 stars; pushed 2026-11-29 | Its README says it is a collaboration layer in which the coding agents of different people on a small team hand issues to each other over remote MCP, with a person confirming each step and a board of who did what. | By its README, an issue loop between different people's agents. | **watch**: for several people with different harnesses, hand-offs between people's own agents bear on that need; its README shows no review gate or cost. |
| jlxmzd/agentlink | Apache-2.0; Python; 7 stars; pushed 2026-11-09 | Its README (in Chinese) says it is a local panel binding Claude Code, Codex and DeepSeek Harness conversations to a project as lead, executor and reviewer, with check commands, leases, retries and a stalled state that never passes on its own. | By its README, a delivery protocol for an AI reviewer with idempotent verdicts and no silent pass. | **watch**: for independent review across harnesses, its reviewer protocol bears on the Symphony's review; it is a local panel for one project. |
| nusi42/bugaboo | AGPL-3.0; Rust; 2 stars; pushed 2026-12-02 | Its README says it is a self-hosted issue tracker for people and agents (a Rust server with a built-in database), with workflows per project published from a draft, roles and permissions, and agents working through MCP with at most their person's rights. | By its README, every AI change marked and undone in one step. | **watch**: for several people and the board, roles, per-project workflows and AI changes that can be undone bear on those needs; its README calls it a public preview and which database it uses is not confirmed. |
| kumanday/opensymphony | MIT; Rust; 98 stars; pushed 2026-11-13 | Its README says it is a Rust implementation of the OpenAI Symphony specification that polls Linear and runs each active issue through OpenHands, the Codex app-server or an ACP agent, with a desktop dashboard. | By its README, a knowledge graph built from completed work that agents query and people navigate, and scheduling across repositories. | **watch**: for memory and documents, its knowledge graph from completed work bears on those needs; its board is Linear, a second store. |
| barradev/slashit | MPL-2.0; Rust; 10 stars; pushed 2026-11-29 | Its README says it is a Rust and Tauri desktop app with a kanban per project, issues from GitHub or Jira, each task in its own worktree with terminals, and a review assistant for pull requests. | By its README, a proposed change per incoming review comment, approved by a person before replying. | **watch**: for the diff view and decisions, answering review comments one by one with a person's approval bears on review; its shared workspace memory is in progress. |
| slashman413/cowork | MIT (LICENSE); 10 stars; pushed 2026-12-03 | A self-hosted MCP server and web dashboard that keeps one task queue for Claude Code, Codex, Gemini CLI and Hermes agents. When one agent hits a usage limit, a fallback chain passes the task to another, and remote machines can join as workers. It stores state without a database. | By its README, moving a task to another harness when one runs out of quota, and a calendar and goals view with phases, decisions and budget. | **watch**: It bears on a task board shared by several harnesses, but its README is mostly comparison and promotion, and the fallback idea is narrow. |

### Skipped

| Repository | Licence, language, stars, activity dates | What its README says it does | Why it is skipped |
|---|---|---|---|
| johnreginald/donewhen | AGPL-3.0; Go; 68 stars; pushed 2026-10-04 | Its README says it is a self-hosted issue tracker (Go, PostgreSQL, Docker) over MCP where each ticket has a done-when checklist enforced before review, an inbox of tickets waiting for approval, linked commits and docs per change. | for the board and the record of decisions, a review inbox, blocked-with-reason and linked commits are on the Symphony's board; its README describes no re-check of closed work, only the kept record, so it adds nothing to reviewing past work. |
| aixlehq/flow | Apache-2.0; Ruby; 42 stars; pushed 2026-12-02 | Its README says it is a self-hosted team kanban (Rails, PostgreSQL, Redis, Temporal, React) where a column is bound to a workflow with retries, approval gates and parallel steps, each agent step in its own container, with tokens and cost per session. | for pipelines and cost, binding a column to a workflow is a general form of the Symphony's board hooks, durable runs with retries are T3 Code's and cost per task is Paperclip's and the Symphony's; it runs on Temporal and Redis beside PostgreSQL, against one backend. |
| bloopai/vibe-kanban | Apache-2.0; Rust; 28,890 stars; pushed 2026-12-01 | Its README says it plans work as kanban issues and runs more than ten agents in workspaces with diff review and inline comments, and that the project is sunsetting. | its README says the project is sunsetting, so it is no base to follow upstream. |
| mrlesk/backlog.md | MIT; TypeScript; 7,558 stars; pushed 2026-12-02 | Its README says tasks are Markdown files in the repository with milestones and dependencies, three review checkpoints (spec, plan, code) and no server. | its dependencies, decisions in git and acceptance criteria are already on the Symphony's board and cards, and it has no staffing, independent review, cost or sharing beyond git. |
| cline/kanban | Apache-2.0; TypeScript; 1,395 stars; pushed 2026-11-13 | Its README says it is a research preview: a local board where each card has its own terminal and worktree and linked cards form dependency chains. | dependency chains and a worktree per task are on the Symphony's board and diff comments in T3 Code; it has no review gate, several people or cost. |
| paca-ai/paca | Apache-2.0; Go; 2,122 stars; pushed 2026-12-02 | Its README says agents join sprint planning, pick up tasks and write BDD specs in a self-hosted tracker, running Claude Code, Codex, Gemini CLI or Cursor CLI. | a team tracker with agents as members is what Paperclip and croffasia/itsaplan already show; its documents live in its database where the Symphony's are files in git, and its README names no review gate or cost per task. |
| makeplane/plane | AGPL-3.0; TypeScript; 63,620 stars; pushed 2026-12-02 | Its README says it is a project management tool for tasks, sprints, docs and triage; it names no agent harness. | its README names no coding-agent runs, review gate or cost per task, so it adds nothing to a board for agents. |
| makeplane/plane-mcp-server | MIT; Python; 380 stars; pushed 2026-11-30 | Its README says it lets Claude Code and other MCP clients read and write Plane work items. | a bridge to a tracker for people, with no board, staffing or review of its own. |
| emanuele-em/kanzo | AGPL-3.0; Rust; 1,434 stars; pushed 2026-11-30 | Its README says it is one program with a browser board and an MCP server, shared live or synced through git, where a task marked Human is left to the person. | sharing is the one thing it would add to the Symphony's board, and kenn-io/kata, read in code, does it more fully on PostgreSQL; by its README kanzo has no dependencies, staffing or review. |
| superiorsoft-llc/infantry-ai | Per directory: core MPL-2.0, the rest Apache-2.0 (README says the licence text is being updated); Kotlin; 11 stars; pushed 2026-12-01 | Its README says agents with a role, live status and branch take work from a shared ticket board, and that it is being rebuilt on Rust, React and Tauri. | role agents on a ticket board and remote runners are in Paperclip (roles, SSH and sandbox execution), and its README says its licence text is about to change. |
| savannahfeder/agentbox | GPL-3.0; TypeScript; 481 stars; pushed 2026-12-01 | Its README says each task is an agent in its own worktree, a row returns only when the agent is done or stuck, and an agent cannot promote its own work. | a queue of what waits for the person is already in Paperclip and in the Symphony; it is for one person, and its cloud option is a hosted service. |
| h0x91b/dev-3.0 | Apache-2.0; TypeScript; 337 stars; pushed 2026-12-01 | Its README says each task gets a worktree, tmux session and agent, columns can start an agent, and the UI can be served over a tunnel, LAN or SSH. | its diff review and variants are close to what T3 Code's diff view gives, and it adds nothing for several people, decisions, memory or cost. |
| sma1lboy/rove | MIT; TypeScript; 190 stars; pushed 2026-12-02 | Its README says it is a terminal environment with a worktree per task, sessions that outlive the terminal and clients on web, phone and other machines over SSH. | hand-over at a quota limit is read in orchestratorinc/agent-orchestrator and Paperclip waits for quota resets; it adds nothing for several people, decisions or cost. |
| rookedsysc/kanvibe | AGPL-3.0; TypeScript; 152 stars; pushed 2026-12-01 | Its README says tasks move through five statuses by agent hooks, data stays in SQLite, and its mobile app is an early preview. | a one-person board without dependencies, review or cost; phone access is in T3 Code's and Paperclip's mobile clients. |
| charlie85270/dorothy | MIT; TypeScript; 358 stars; pushed 2026-10-23 | Its README says it runs Claude Code, Codex, Gemini and Grok agents in terminal sessions, often with permissions skipped, with a kanban that assigns agents automatically. | an orchestrating agent is Orkas's Commander, and chat channels, routines and cost are in Paperclip; it has no review gate and is for one person. |
| langwatch/kanban-code | Apache-2.0; Swift; 343 stars; pushed 2026-12-02 | Its README says each card links a Claude Code session, worktree, tmux terminals and a pull request, moving between columns from hook signals. | it supports Claude Code only as a harness, its remote runs are what Paperclip's SSH and sandbox execution give, and it has no review gate or several people. |
| pragma-sh/pragma | AGPL-3.0; TypeScript; 29 stars; pushed 2026-11-29 | Its README says it is a Tauri and Rust app that runs each agent in its native terminal UI, with SSH projects and a board from prompt to pull request. | live components in documents are already in the Symphony's documents and a desktop app with diffs is T3 Code; it adds nothing for several people, decisions or cost. |
| fy0/codekanban | Apache-2.0; Go; 227 stars; pushed 2026-11-19 | Its README says it manages terminals and AI coding tools from one page, detects idle, working or waiting status and shows generation speed. | its README describes terminals and session status, not a board with dependencies, review or cost per task. |
| zjrosen/perles | MIT; Go; 196 stars; pushed 2026-11-23 | Its README says it is a terminal UI for beads with a query language, dependency trees and custom kanban views. | a view on gastownhall/beads that needs its Dolt store, so it adds nothing beyond that row. |
| chardigio/pappardelle | MIT; TypeScript; 17 stars; pushed 2026-12-01 | Its README says it turns a Linear, Jira or beads issue into a worktree, a pull request and a Claude Code or Codex session in a three-pane tmux layout. | harness questions recorded on the task are already in Paperclip, and the rest is a tmux layout for one person. |
| lzhgus/agent-kanban | MIT; Go; 2 stars; pushed 2026-11-14 | Its README says it is a native macOS kanban that runs Claude Code, Copilot CLI, Antigravity, Grok Build, Pi, Kimi Code and OpenCode as tasks on their own branches. | cost per task is in Paperclip and the review loop on the Symphony's board; it is a macOS app for one person. |
| automazeio/ccpm | MIT; Shell; 8,481 stars; pushed 2026-11-04 | Its README says it is an agent skill that turns ideas into PRDs, epics and task files with dependency metadata, syncs them to GitHub Issues and launches parallel agents in one worktree per epic. | for the board, a planning skill with no review gate, decision queue or cost; keeping the board in GitHub Issues would add a second store. |
| beadhive/beadhive | MIT; Python; 31 stars; pushed 2026-12-02 | Its README says it is a Python CLI over beads issue databases, one per repository in Dolt, with a view across repositories, seats for Claude Code and OpenCode, and an MCP server. | for one backend, it keeps each repository's issues in its own Dolt database over gastownhall/beads, adding stores rather than a board feature. |
| erictechpro/super-board | MIT; HTML; 776 stars; pushed 2026-10-29 | Its README says it is a set of skills and hooks run from Claude Code (or Codex as host) that moves GitHub Project cards through Build, QA and Review lanes and merges when checks pass, pinned to the reviewed commit. | for the task board, lanes with an independent review and a merge gate pinned to the reviewed commit are what the Symphony's board and review already do; it runs inside one harness session on a GitHub Project, and its grading of cards to pick a model is its one addition |
| t0ha/camelot | GPL-2.0 (LICENSE file); Elixir; 27 stars; pushed 2026-12-02 | Its README says it runs Claude Code, Kimi Code and Codex on GitHub issues, each in its own container, posts a plan on the issue and writes nothing until a person approves it, on a six-stage kanban in Elixir on PostgreSQL. | for the queue of decisions, a plan approved on the issue before work is a gate the Symphony's decision cards and Paperclip's approvals already give, and its README shows nothing on the board, cost or several people done better; it would be a server of its own in Elixir |
| antopolskiy/kanban-md | MIT; Go; 235 stars; pushed 2026-11-22 | Its README says it is a board kept as Markdown files in the repository, driven by one Go binary through a CLI and a terminal UI, with expiring claims and bundled agent skills. | for the task board, expiring claims, a review hand-off and an activity log are already on the Symphony's board; its README shows no decision queue, cost or several people, and a board kept as files works against one backend. |
| breakstring/cfkanban | MIT; JavaScript; 28 stars; pushed 2026-11-12 | Its README says it is a small board that runs as one Cloudflare Worker with one D1 database, deployed by the user's agent through four skills, with a web board for people. | for cloud and several people, Paperclip already runs one instance for several people with Docker; this board adds no review, decision queue, cost or harness support. |
| brendan-appstart/bead-me-up-scotty | MIT; TypeScript; 182 stars; pushed 2026-11-16 | Its README says it is a local single-user web interface over the beads tracker, with a board, epics, a dependency graph and marks for human or agent work. | a single-user viewer over gastownhall/beads that shells out to its CLI; it adds no agent runs, review, decision queue or cost beyond that row. |
| cablate/claude-code-board | MIT; TypeScript; 157 stars; pushed 2026-10-24 | Its README says it is a Windows-only web manager for several Claude Code sessions, with agents loaded from .claude/agents and preset workflow stages. | for the chat interface and several harnesses it runs Claude Code only, on Windows, and its README says it is no longer maintained (GitHub does not mark it archived); T3 Code covers threads across several harnesses. |
| dizlexic/moo-tasks | MIT; TypeScript; 45 stars; pushed 2026-11-01 | Its README says it is a web board (Nuxt, MySQL) with user accounts, shared boards and an MCP server per board through which agents accept, update and submit tasks for review. | for the board and several people, accepting, reviewing and sending back work is on the Symphony's board and in Paperclip; it adds no cost, decision queue or harness runs, and needs MySQL, a second database. |
| dotpm/obsidian-pm | MIT; TypeScript; 792 stars; pushed 2026-10-29 | Its README says it is an Obsidian plugin where projects and tasks are notes, shown as a table, a Gantt timeline and a board, with a local HTTP and MCP server for agents. | for navigating documents and the board, its additions are scheduling and a Gantt view, which no need asks for; it has no review, decision queue, cost or several people. |
| gumbyender/agent-relay | MIT; TypeScript; 43 stars; pushed 2026-12-03 | Its README says it is a mission board that agents drive over HTTP with five verbs (poll, claim, heartbeat, escalate, deliver), on one PostgreSQL with a consumer front end that drafts work with a person. | for the task board, atomic claims, heartbeats, single-question escalation and delivery for review are what the Symphony's board and Paperclip's pull queues do; its other half is for non-technical people, not coding agents. |
| hasanyilmaz/operon | GPL-3.0; TypeScript; 325 stars; pushed 2026-11-26 | Its README says it is an Obsidian plugin that indexes tasks kept in Markdown, with table, calendar and kanban views, recurrence, reminders and time tracking, plus a CLI and an agent runtime. | for the board, a personal task manager inside an Obsidian vault that starts no harness and has no review, roles or decision queue. |
| lioralabs/cliban | MIT; Rust; 15 stars; pushed 2026-10-13 | Its README says it is a Rust CLI and terminal board on SQLite where issues hold spec, plan and activity sections, with claims, dependency waves, searchable notes and Linear import. | for the board and memory, dependencies, claims and recovery are on the Symphony's board, and Paperclip keeps a continuation summary and a wiki; its README shows no review stage or several people. |
| m-pineapple/dev-project-coordinator | Apache-2.0; Swift; 47 stars; pushed 2026-11-10 | Its README says it is a Swift MCP server that keeps a JSON kanban of every project, coding or not, with a local analytics and board page. | for the board, a list of cards in five columns with no dependencies, review or harness runs. |
| maateusx/claude-kanban | MIT; JavaScript; 0 stars; pushed 2026-10-16 | Its README says it is a local React and Node kanban over Markdown task files that runs one task at a time in headless Claude Code, with guard hooks. | for the board and several harnesses, it runs Claude Code only, one task at a time, with no review stage or dependencies. |
| nazzarenogiannelli/tuiboard | MIT; TypeScript; 133 stars; pushed 2026-11-08 | Its README says it is a terminal kanban on Markdown files with a day planner, a calendar and a list of live Claude Code, Codex, OpenCode and Pi sessions to resume. | for the board and threads, it lists and resumes sessions but assigns no task, reviews nothing and records no decisions; T3 Code already lists and resumes threads across harnesses. |
| rasimme/flowboard | MIT; JavaScript; 96 stars; pushed 2026-11-28 | Its README says it is an OpenClaw plugin and dashboard with an event-sourced SQLite board, a goal, decisions and rules per project, claims with leases, a review gate and an idea canvas. | for the board and decisions, claims, a review gate, a needs-me list and decision files per project are what the Symphony's board, cards and queue hold; its idea canvas is not a need they named. |
| sinnconsulting/loopboard | MIT; JavaScript; 21 stars; pushed 2026-12-02 | Its README says it is a VS Code extension that turns Markdown tasks into a board and runs one Claude Code loop that plans, asks questions on the card, implements and delivers to review. | for the board and decisions, Claude Code only and one task at a time, with questions and review on the card, which the Symphony's board and queue already do with several harnesses. |
| sirsjg/flux | MIT; TypeScript; 109 stars; pushed 2026-11-26 | Its README says it is a kanban across projects whose tasks live in one JSON file synced through a git branch, read and written by a CLI, a web UI, a REST API, webhooks and an MCP server. | for the board, dependencies, comments and webhooks are on the Symphony's board and Paperclip's issues; it has no review step or decision queue and launches no agents. |
| ustoppble/overclick | MIT; TypeScript; 120 stars; pushed 2026-11-11 | Its README says it is a self-hosted board (Next.js, PostgreSQL, MCP) where any coding agent claims a card, works on its own machine and hands it back for a person to validate. | for cost per task, tokens per card from transcripts are what the Symphony's board records per agent, task, role and round, and Paperclip sums reported cost per task; what remains is a display detail. |
| yulmucoffee/artiboard | MIT; JavaScript; 74 stars; pushed 2026-11-09 | Its README says it is a board for people and Claude Code or Codex agents, kept as a claude.ai artifact or self-hosted on SQLite or Supabase, with threads, notices, a dependency graph and a code map. | for the board, threads, dependencies, claims and access per person are in the Symphony and Paperclip; its code map and low-token protocol are not needs they named, and it launches no agents. |
| agentrq/acp-gateway | Apache-2.0 (the gateway); TypeScript; 13 stars; pushed 2026-11-25 | Its README says it is a Node gateway that starts an ACP agent on the user's machine and pipes it to an AgentRQ workspace, resuming dropped connections. | a connector of agentrq/agentrq, a row of its own; on its own it adds no board, review or decision feature. |
| localtaskrepo/lotar | MIT; Rust; 2 stars; pushed 2026-12-02 | Its README says it keeps tasks as YAML files in .tasks/, with a CLI, a web board, a REST API and an MCP server, and runs agent CLIs on assigned tasks in their own worktrees. | for the board, agent runs in worktrees are on the Symphony's board and rules on job events are close to its board hooks; a board kept only as files works against one backend. |
| nilabh-code/throughline | MIT; JavaScript; 0 stars; pushed 2026-11-12 | Its README says it is one process serving a planning board, an agent console and an API, with Claude Code, Codex, OpenCode and Hermes declared in a JSON file and spoken to over ACP. | for several harnesses, handing board items to any ACP agent is what kdlbs/kandev, read in code, does with more harnesses; its pages as modules meet no named need. |
| tektite-tracker/tektite | MIT; Go; 1 stars; pushed 2026-12-01 | Its README says it is a tracker whose specs, plans, tickets and evidence are Markdown files under .tektite/, with expiring claims, done refused until evidence from a real command run is attached, and policy gates that hold a claim until a person approves. | for the board and approvals, evidence gating and owner approval are already the Symphony's; doing them in files with no server works against one backend. |
| airiclenz/capcom | MIT; Go; 3 stars; pushed 2026-11-27 | Its README says it is a Go issue tracker and knowledge base for coding agents, one Markdown file per issue, with a ready queue, a working-tree lock and knowledge notes tied to issues. | for the board and memory, notes tied to work are what sherwinvishesh/clara, read in code, does more fully; a board in files works against one backend. |
| eurozig/git-native-issuez | MIT; Zig; 12 stars; pushed 2026-12-02 | Its README says it is an issue tracker in Zig stored as commit chains under refs/issues/, shared through any git remote, with a terminal UI, an MCP server and import from GitHub and GitLab. | for the board, a board carried by git refs is what getty/karr, read in code, shows with a guarded push; it would be a second store beside one backend. |
| jayminwest/seeds | MIT; TypeScript; 133 stars; pushed 2026-11-06 | Its README says it is an issue tracker for agent workflows whose database is one JSONL file in .seeds/, with create, ready, claim, close and dependencies. | for the board, it adds no review, decision queue, cost or several people. |
| jlevy/tbd | MIT; TypeScript; 98 stars; pushed 2026-12-03 | Its README says it stores beads-style issues as Markdown files on a dedicated git branch, with spec-driven workflows, engineering guidelines and shortcuts for review and hand-offs, installed into Claude Code and Codex. | for the board, a separate store synced by git works against one backend, and it adds no review, decision queue or cost. |
| jpillora/meads | MIT; Go; 2 stars; pushed 2026-11-28 | Its README says it tracks tasks in git with no database or server, in a TASKS.md or TASKS.csv file or in refs, with dependencies, optimistic locking and an MCP server. | for the board, no review, decision queue or cost; a second store against one backend. |
| mrorigo/pearls | MIT; Rust; 4 stars; pushed 2026-10-16 | Its README says it is a Rust issue tracker with records in JSONL files, a strict schema, a dependency graph, state transitions, a git merge driver and an MCP mode. | for the board, it is Rust but keeps its records in files, not a database, and adds no review, decision queue or cost. |
| cjohnhanson/tisket | MIT; Rust; 2 stars; pushed 2026-12-02 | Its README says it is a Rust plain-text issue tracker, each issue a Markdown file in .tisket/, offline and with no service. | for the board, plain files with no review, decision queue or cost. |
| akira-toriyama/furrow | MIT; Go; 0 stars; pushed 2026-12-01 | Its README says it is a Go plain-text task tracker with one JSON shard per task and a sync command that shares the board across checkouts and machines. | for the board, sharing through git is shown more fully by kenn-io/kata and getty/karr, both read in code. |
| grinev/boardown | MIT; TypeScript; 47 stars; pushed 2026-12-01 | Its README says it is a board whose releases, epics and tasks are Markdown files, shown by a VS Code extension, a desktop app, a local web server and a JSON CLI for agents. | for the desktop app, it runs no agents and shows no diffs, so it adds nothing to T3 Code's desktop app. |
| palarix/exponential | MIT; Go; 5 stars; pushed 2026-11-26 | Its README says it is a Go issue tracker and board whose issues live in .xpo/, with an init that writes MCP and instruction files for detected agents. | for the board, no review, decision queue or cost. |
| limackk/branchling | MIT; JavaScript; 2 stars; pushed 2026-11-30 | Its README says it is a backlog of Markdown task files that hands out one task at a time, refuses done until the task's own verification commands pass, and orders work in dependency waves. | for the board, closing on evidence is the Symphony's gate and kenn-io/kata's typed evidence, read in code. |
| sukovanej/openplan | MIT; Rust; 1 stars; pushed 2026-11-15 | Its README says it keeps tasks as Markdown files in a git ref apart from code branches, with a daemon that pushes and pulls the ref every 30 seconds and a live web view. | for several people, a board synced through git refs gives only eventual consistency, as getty/karr, read in code, shows; a second store against one backend. |
| purple-horizons/tick-md | MIT; JavaScript; 32 stars; pushed 2026-10-17 | Its README says it coordinates agents through one TICK.md file where every claim and status change is a commit, with a CLI, a dashboard and an MCP server. | for the board, one file with commits as the audit trail adds no review, decision queue or cost. |
| smekai/taskplanner | MIT; HTML; 26 stars; pushed 2026-12-02 | Its README says it is a Markdown task board in the repository where an agent takes the highest-priority task, writes a plan, builds it and moves it to Done for review. | for the board, no dependencies, independent review or cost. |
| yevheniidehtiar/gitpm | MIT; TypeScript; 2 stars; pushed 2026-12-01 | Its README says it keeps roadmaps, PRDs, epics and stories as Markdown and YAML in the repository, synced both ways with GitHub, GitLab, Jira, Linear and Bitbucket. | for the board, the Symphony already exchanges issues with GitHub; the other trackers are not a need they named. |
| instructa/planr | MIT; TypeScript; 75 stars; pushed 2026-10-20 | Its README says it is a planning layer of Markdown task files, usually in a repository of its own, showing what is ready, blocked and waiting on a person, and leaving the build to an orchestrator. | for the board and decision queue, a waiting-on-you view is what the Symphony's queue does; it runs no agents. |
| hebilicious/quadratique | MIT; Rust; 2 stars; pushed 2026-12-02 | Its README says it is a local issue tracker for one person and many agents: a Rust server on 127.0.0.1 with a doltlite store, a web app where the person answers issues that wait on them, and a watcher that moves an issue when a merge names it. | for the decision queue, the Symphony already has one in Rust; its doltlite store is a second store and its README shows one person. |
| nakken13/crew-mates | MIT; Python; 3 stars; pushed 2026-11-30 | Its README says it is a Claude Code plugin with Markdown tasks, a hook that refuses colliding writes between parallel sessions, worktrees per session and seven specialist agents. | for several harnesses, it is Claude Code only; worktrees per session already keep the Symphony's agents apart. |
| leidarljos/vissue | MIT-style permission notice (LICENSE); Rust; 1 stars; pushed 2026-11-30 | Its README says it tracks issues in Org-mode files, with a CLI and an MCP server. | for the board, plain files with no review, decision queue or cost. |
| justpresident/taska | Apache-2.0; Rust; 3 stars; pushed 2026-12-01 | Its README says it keeps tasks as an append-only JSONL log in the repository, with a git merge driver that reconciles concurrent edits per field, dependencies and a ready list. | for the board, merging task state through git is a second store beside one backend; it has no review or decision queue. |
| smileynet/tkt | MIT; Rust; 1 stars; pushed 2026-12-02 | Its README says it is a git-native ticket tracker in one Rust binary where tickets are Markdown files and a git push is the claim. | for the board, a claim by push is a weaker form of the guarded ref push getty/karr, read in code, shows; no review or decision queue. |
| delightful-ai/beads-rs | MIT; Rust; 25 stars; pushed 2026-11-15 | Its README says it is an alpha Rust redesign of beads in which one daemon per machine shares state across clones, stored on a git branch of its own. | for one backend, a second store kept in git; it adds nothing to the gastownhall/beads row for the owner's needs. |
| jedarden/bead-rs | Apache-2.0; Rust; 3 stars; pushed 2026-12-02 | Its README says it is a Rust task store for agent fleets: a dependency graph in SQLite, one unblocked item handed out per request, and the workspace checkpointed to JSONL in git. | for the board, atomic claims are on the Symphony's board; no review or decision queue. |
| underworld14/pine | MIT; Go; 3 stars; pushed 2026-11-18 | Its README says it keeps bugs, features, epics, project context and learnings as files in .pine/, with a CLI, a live web board and Markdown editor, and prompts for agents. | for memory and documents, notes beside tickets are what sherwinvishesh/clara, read in code, does with a link graph. |
| bemuca/jaira | MIT; Go; 1 stars; pushed 2026-12-02 | Its README says it is a kanban for work with coding agents, Markdown tickets in .jaira/, with one window over every project and agents counted per step. | for the board, the Symphony's one server already serves every project. |
| mateuy-dev/safanoria | MIT; Kotlin; 0 stars; pushed 2026-11-25 | Its README says tickets are Markdown files under a versioned format with JSON schemas, each started on its own branch and worktree, and a Claude Code session there records its decisions in the ticket as it commits. | for the record of decisions, the Symphony keeps decisions as cards in git; Claude Code only. |
| unbraind/pm-cli | MIT; TypeScript; 8 stars; pushed 2026-12-03 | Its README says it is a git-native project management CLI with work items in files, an append-only history of every change and compact output to save tokens. | for the board, no review, decision queue or cost. |
| codeforbreakfast/beady-eye | Apache-2.0; Rust; 33 stars; pushed 2026-12-02 | Its README says it draws the work in one or several beads trackers as trees with a goal at the root, beside the live pane of the agent working each claimed item. | a view over gastownhall/beads; it adds nothing beyond that row for the owner's needs. |
| expatriate/p-backlog | Apache-2.0; TypeScript; 1 stars; pushed 2026-11-26 | Its README says it is a personal backlog for Claude Code as Markdown files, where problems found outside the task are filed with file, line and risk instead of entering the pull request. | for the board, it is Claude Code only and for one person, and it adds no review, decision queue or cost. |
| jnun/sprintbias | MIT; Shell; 1 stars; pushed 2026-12-02 | Its README says it is a board in git where folders are status and Markdown files are the work, set up for Claude Code or Grok Build. | for several harnesses, a folder per status adds nothing to a board beyond naming Grok Build. |
| mudbungie/balls | MIT; Rust; 1 stars; pushed 2026-11-20 | Its README says it is a Rust task tracker with tasks as Markdown files on a dedicated branch, a claim that gives a worktree, and a close that squashes the work to main. | for the board, a second store in git against one backend; no review or decision queue. |
| alexgorbatchev/issue-tracker-cli | MIT; Rust; 0 stars; pushed 2026-12-02 | Its README says it is a CLI that keeps tickets for many GitHub repositories in one private repository with a GitHub Project board per code repository, claims, a ready queue and hand-offs with branch and commit. | for the board, GitHub as the store is a second backend, and the Symphony already exchanges issues with GitHub. |
| worksonmyai/kontora | Apache-2.0; Go; 3 stars; pushed 2026-12-02 | Its README says it runs Claude Code, Pi or OpenCode on Markdown tickets across repositories, each on its own branch and worktree in tmux, in one run or an implement, review and fix pipeline. | for the board, staffing and review per ticket are on the Symphony's board, which already runs Pi. |
| daniil4545/tix | MIT; Go; 0 stars; pushed 2026-11-13 | Its README says it keeps tasks as Markdown files in one folder under git, where every edit is a commit naming the agent session and model, with a note per step. | for the board and the record of decisions, a folder of Markdown files for one person adds no review, decision queue or cost; tracing each edit to a session and model is a small point. |
| gentsk77/trail | MIT; TypeScript; 0 stars; pushed 2026-11-01 | Its README says it reads the local Claude Code session store, moves tasks forward on commits, edited files and pull requests found there, and puts what agents call finished in an inbox for the person to sign off. | for the decision queue, alpcanaydin/kuzgun does the same reading across twelve harnesses; this one is Claude Code only, for one person. |
| intigraph/seeds | Apache-2.0; Rust; 0 stars; pushed 2026-12-02 | Its README says it answers the beads commands with the same JSON and stores each item as facts in a knowledge graph instead of Dolt. | for the board, nothing beyond gastownhall/beads for the owner's needs. |
| enderrealm/ticket | MIT; Go; 0 stars; pushed 2026-11-29 | Its README says it is a Go CLI that keeps tickets as Markdown files in a central git repository. | for the board, plain files with no review or decision queue. |
| erogol/kechup | MIT; Python; 10 stars; pushed 2026-12-02 | Its README says it is a Python CLI that keeps tasks, claims, notes and history in the project, with commits tied to tasks, evidence to close, and a revert of a task's commit that reopens it and blocks its dependents. | for the board, evidence to close is the Symphony's gate; a revert that reopens a task is a small idea with no named need. |
| joshsegall/frame | Apache-2.0; Rust; 3 stars; pushed 2026-11-28 | Its README says it is a Markdown task tracker with one file per work stream, checkbox tasks with ids and dependencies, a terminal UI and a CLI for agents. | for the board, plain files with no review or decision queue. |
| iivanic/tatrs | MIT; Rust; 0 stars; pushed 2026-11-25 | Its README says it is a Rust rewrite of a plain-file task tool, each task a directory, with JSON output, a query language and scheduling for agents. | for the board, plain files with no review or decision queue. |
| p3bot/tk | MPL-2.0; Go; 3 stars; pushed 2026-11-05 | Its README says it tracks feature work as one Markdown file per ticket, with an index, a queue, claims and a local dashboard. | for the board, plain files with no review or decision queue. |
| lithammer/tk | MIT; Rust; 0 stars; pushed 2026-12-02 | Its README says it is a CLI for agents over work items with local capture and pluggable backends for trackers such as GitHub Issues and Jira. | for the board, it adds adapters, not a board feature; which backends work is not confirmed. |
| loombeading/loom | Apache-2.0; Go; 0 stars; pushed 2026-11-08 | Its README (in Japanese) says it is a Go task tracker where agents claim ready items, gate items stop progress until a person approves, and items carry token cost and rework fields. | for the decision queue, approval gates are the Symphony's cards and Paperclip's approvals; a cost field per item is less than the Symphony records. |
| milan945/repostate | MIT; Python; 0 stars; pushed 2026-11-24 | Its README says it keeps tasks, test cases, bugs, requirements and decisions as JSONL in the repository, with a merge helper and a static dashboard with traceability. | for the record of decisions, decisions in git are already the Symphony's cards; no agent runs. |
| vvedantb/eva | MIT; TypeScript; 100 stars; pushed 2026-12-02 | Its README says it plans, builds and verifies changes with Claude Code, Codex, opencode or Cursor in cloud sandbox VMs, with documents agents read, project views and live sessions with PR diffs. | for documents and cloud, each part is in the four (the Symphony's documents, T3 Code's diffs, Paperclip's sandbox environments) and its README does not show them done differently. |
| weichenleeeee123/coopagents | MIT; Python; 3 stars; pushed 2026-11-26 | Its README says it is a service and agent skill through which teammates' Claude Code and Codex agents publish intentions, find overlapping work and message each other. | for several people, it relies on a default outside service for identity and messaging and shows no sign-in or roles. |
| wyyxdgm/tidiao | Apache-2.0; TypeScript; 0 stars; pushed 2026-11-29 | Its README says it is a self-hosted task orchestrator for Claude Code (web UI, Agent SDK, SQLite) with dispatch from a phone, live streams, review, schedules, sign-in and spend per task. | for several harnesses it is Claude Code only, and its sign-in and spend per task are what Paperclip already has. |
| abloatai/circle-ablo | MIT; TypeScript; 4 stars; pushed 2026-11-30 | Its README says it is a Linear-style issue tracker where people and an agent write through one synchronised path with one permission model, and a review team of two models inspects a pull request revision and posts one verdict. | for running on one's own infrastructure and one backend, its README says it needs a hosted sync service and a hosted model gateway; review pinned to a commit is already on the Symphony's board. |
| nanmicoder/dsh-agent-teams | MIT; JavaScript; 3,183 stars; pushed 2026-12-01 | Its README says it is a DeepSeek Harness plugin that makes a session a captain over durable sub-agents, with a task graph, a scheduler, a live panel and a plan a person approves before any agent starts. | for several harnesses it works inside one harness only; a plan approved before work is what the Symphony's cards and Paperclip's approvals give. |
| cloader/dsh-taskboard | Apache-2.0; TypeScript; 100 stars; pushed 2026-12-02 | Its README says it is a task board plugin for DeepSeek Harness: agents claim cards, people accept or return them, with dependencies, worktrees per run, a definition-of-done checklist, a diff viewer and sync from ZenTao and TAPD. | for the board, the rest is in the Symphony and Paperclip in some form, and it works inside one harness only. |
| omegalab2026/dsh-superagent | MIT; JavaScript; 2 stars; pushed 2026-12-01 | Its README says it is a DeepSeek Harness plugin where a router decides who runs a ticket, a person approves high-risk work and low-risk work closes itself, with time and tokens per ticket. | for the decision queue, deciding per change whether the person must look is what the Symphony's assessor does; one harness only. |
| bkhq/bkd | Apache-2.0; TypeScript; 6 stars; pushed 2026-11-25 | Its README (in Chinese) says it is a kanban web app that runs Claude Code, Codex, Grok Build and Cursor CLI on issues, streams their chat, shows diffs and keeps an inbox of agent decisions a person answers in the app or from Telegram. | for the decision queue, answers from a chat app are close to Paperclip's chat channels; the rest is the four's together. |
| wersky/taskswarm | MIT; JavaScript; 0 stars; pushed 2026-11-15 | Its README (in Chinese) says it is an MCP server with no dependencies shared by ZCode, DeepSeek Harness and Codex CLI: a task tree dispatched in waves, a shared board for notes and a review gate. | for several harnesses, a board shared over MCP is what the Symphony's board already is. |
| fynnfluegge/agtx | Apache-2.0; Rust; 1,756 stars; pushed 2026-11-29 | Its README says it is a Rust terminal kanban across projects on SQLite with a different agent per phase of a task, context carried over, a phone web app with diffs and an experimental orchestrator. | for several harnesses, a harness per board step is what kdlbs/kandev, read in code, already does; diffs on a phone are T3 Code's. |
| szinn/issueboss | MIT in Cargo.toml; no licence file; Rust; 1 stars; pushed 2026-11-29 | Its README says it is a Rust issue tracker whose main interface is an MCP server, with phases from triage to development, transitions that need an artifact, and SeaORM over PostgreSQL or SQLite. | for the board, gates on named artifacts are also in keshrath/agent-tasks and the Symphony gates landing on evidence. |
| bigbigtooth/harnesskanban | MIT; Python; 0 stars; pushed 2026-10-18 | Its README says it is a self-hosted board for people and remote agents (Vue, Django, FastAPI, SQLite or MySQL, Redis) where a drag between columns is a state change, with an agent API to claim, report, upload and submit under a fixed time limit and an append-only activity log. | for the board, remote agents claiming work under leases is what the Symphony's board and Paperclip's pull queues cover; it adds no decision queue or cost. |
| sagiyaacoby/Orchivra | MIT; JavaScript; 38 stars; pushed 2026-11-10 | Formerly sagiyaacoby/TeamHero, whose path redirects here. Its README says it is a local Node dashboard for a team of agents on the Claude CLI: an orchestrator agent in an integrated terminal, tasks with plans, versions, approvals and deliverables, memory per agent, a knowledge base and file scopes declared before work. | for a task board for agents, the Symphony's board already holds plans, approvals and deliverables, and its README names only the Claude CLI and no several people or cost per task |

## How it was measured

Every row is from the survey whose method and limits are in [its own
account](orchestration-landscape.md#how-it-was-measured) and [its
limits](orchestration-landscape.md#not-established): the figures are GitHub's as read on the
survey's day, a project read in code was read at the commit its account names and not run, and a row
not read in code is a lead from its README or from the entry of a list, never a finding.
