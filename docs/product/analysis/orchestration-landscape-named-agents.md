# Open-source orchestration projects: personal and named agents

One family in [the survey of open-source orchestration projects](orchestration-landscape.md): 142
projects, 30 of them read in code. Each has its licence, its figures on GitHub, what it does, what
it would add to the four systems already compared (the Symphony, T3 Code, Orkas and Paperclip) and a
verdict, and each project read in code has an account of what its code shows.

Agents whose identity and instructions survive a conversation, often with their own memory, skills,
grants and working folder. Some are personal assistants, some are team members, and some wrap
existing coding harnesses. A lasting name does not establish cross-project scope, several human
users or an enforced permission boundary.

**Where the four sit.** In the frozen comparison, Orkas supplies named specialists with agent files,
skills and memory across conversations on one person’s desktop. Paperclip supplies company agents
with reporting lines, instruction revisions, permissions, harness settings and budgets, delivering
their files to runs; its agent role is a position rather than a general task-role router. The
Symphony supplies task roles, session handles, shared people and powers, and rules and decisions in
the repository, without a persistent named-agent roster. T3 Code supplies native threads, providers
and remote environments rather than that roster. An added personal-agent layer therefore has to be
distinguished from a second harness runtime or company server.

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

The 30 projects of this family that were cloned and read, not run, each at the commit its account
names. A second reader checked every reading against the code, and it was revised.

| Repository | Licence, language, stars, activity dates | What it does | What it would add | Verdict |
|---|---|---|---|---|
| agentes-chat/agentes-chat | AGPL-3.0-only (NOTICE adds a § 7(b) attribution term; a commercial licence is offered); TypeScript; 2,175 stars; pushed 2026-12-03 | A self-hosted team chat on Bun and PostgreSQL where named agents with an owner, audience, scopes and monthly budget are members beside many signed-in people with custom roles, with a board, approval cards, mission decisions, one inbox, a wiki and web, Tauri desktop and phone apps; agents run on API models or on seven CLIs, Claude Code and Codex among them, on connected computers. | Memory items weighted by evidence with verified and disputed states, a trust mark on what a run learns, a model review with undo on each change an agent proposes to itself, approval covers while a person is away and recorded router decisions, all in one PostgreSQL backend. | **read for ideas**: put forward only as a rival for one place |
| milind-soni/openmausbot | Apache-2.0 outside enterprise/ (enterprise/ source-available); TypeScript; 29,920 stars; pushed 2026-12-02 | A team of bots in a chat app, each a Claude Code or Codex agent with its own personality, model, computer and apps, approved by a person. | An audience rule for several people, provenance lines, a GitHub push guard, quoted-evidence memory checks with undo, token caps and sentence-level document comparison. | **read for ideas**: put forward only as a rival for one place |
| elie222/rakazo | Apache-2.0; TypeScript; 10,757 stars; pushed 2026-12-02 | A self-hosted server of persistent named bots with memory, routines, apps and a computer, on web, desktop and mobile, TypeScript on PostgreSQL. | A working client that drives T3 Code over MCP, an importer of Grok Bot, OpenClaw and Hermes agents, and an approval reviewer independent of the harness. | **read for ideas** |
| nanocoai/nanoclaw | MIT; TypeScript; 31,203 stars; pushed 2026-12-02 | An assistant in one small Node host process that runs each agent session in its own Docker container, reached from chat apps. | A container and credential gateway as a named agent's permission boundary, a replayed held action, and an agent-run, transactional upstream update. | **read for ideas** |
| kirodotdev/KiroCrew | Apache-2.0 (the Kiro names are trademarks; the default engine is fetched separately and its licence was not confirmed); Python; 5,200 stars; pushed 2026-12-02 | A Python gateway with web, Electron, CLI and chat clients that keeps ACP agent sessions alive with memory, lessons, schedules and named crew members. | A code gate in front of memory consolidation, lessons scoped to one repository with an opt-in check of who taught them, and a rule for what a named agent may change about itself. | **read for ideas** |
| nuphos/nuphos | Apache-2.0 (LICENSE; NOTICE and TRADEMARK.md; GitHub reports NOASSERTION); TypeScript; 843 stars; pushed 2026-12-02 | A team workspace of always-on named Bots that run Claude Code, Codex and six other CLIs over ACP, on MongoDB, with desktop and phone apps. | Group-chat rules for Bots of several owners (steer or start on a post, wake once per turn, unattended turns limited to the waking channel) and hash-pinned patches to the ACP adapters. | **read for ideas** |
| nousresearch/hermes-agent | MIT; Python; 267,665 stars; pushed 2026-12-02 | A single-tenant personal agent with its own model loop, a messaging gateway, named profiles and a built-in kanban, Python on SQLite. | Usage-based aging of learned skills, and a board that routes triage cards to named profiles by their descriptions in one model call. | **read for ideas** |
| openclaw/openclaw | MIT; TypeScript; 395,559 stars; pushed 2026-12-02 | A personal assistant gateway reached from many chat apps, with harnesses as plugins, a workboard and roles for several people in one trust domain. | Dreaming that promotes a memory only when it was recalled and came from a trusted source, with bounded, cited rewrites, and a mid-run advisor that steers with one correction. | **read for ideas** |
| chadbyte/clay | AGPL-3.0-only (LICENSE; earlier portions released under MIT); JavaScript; 417 stars; pushed 2026-11-27 | A self-hosted browser workspace where several signed-in people and eleven coding CLIs share sessions, with named persistent Mates. | Presence, cursors and input sync inside one live coding session, a Driver agent answering its Worker's permission prompts, and merging other vendors' instruction files. | **read for ideas** |
| open-gitagent/gitagent | MIT; Rust; 758 stars; pushed 2026-11-08 | A single-user Rust binary with its own model loop whose agent is a git folder of identity, rules, skills, hooks and memory files. | Mechanical guards on learned lessons (leak audit, two distinct tasks before a lesson is used), agents that inherit from other agent repositories, and a stop check before 'done'. | **read for ideas** |
| 5dive-ai/5dive | MIT; Shell; 140 stars; pushed 2026-12-02 | A Bash CLI run as root on one Linux server that keeps each named agent as a CLI session under its own Linux user, with a shared task board. | Memory facts that check themselves and expire, scheduled consolidation of transcripts into facts, and a standing Linux user with tiered sudo per named agent. | **read for ideas** |
| murray17/rovai-ai | MIT (some Codex-derived parts Apache-2.0); Rust; 290 stars; pushed 2026-12-02 | A Rust and SQLite workspace with a desktop app where named teammates, each bound to an installed harness, share threads, memory and a Mission board, for one owner. | Per-recipient delivery of agent-to-agent messages with a frozen record of each run's context, a memory scope per pair of teammates, and peer review protocols as skills. | **read for ideas** |
| alexsergivan/kwant | AGPL-3.0-only (a commercial licence is also sold); Rust; 702 stars; pushed 2026-12-02 | A one-person team of named bots in one Rust binary on SQLite, running the Claude, Codex or Grok CLIs, with a Mission board, web app and desktop app. | Acceptance checks the server runs itself per task with receipts, autonomy tiers per bot and class of task that only the person raises, and lessons a bot cannot edit. | **read for ideas** |
| komputer-ai/komputer-ai | MIT (41 of 93 operator Go files keep Apache-2.0 headers); Go; 16 stars; pushed 2026-11-28 | A Kubernetes operator and API that run long-lived named Claude agents, one pod each, declared as custom resources. | A dollar cap for one task handed to the harness, a per-agent sleep, archive and delete lifecycle with session resume from S3, and agents as cluster resources. | **read for ideas** |
| fei-craft/ds-bot | Apache-2.0; JavaScript; 9,678 stars; pushed 2026-12-03 | A DeepSeek Harness plugin and desktop app that turns harness sessions, including Claude Code, Codex and about 25 ACP CLIs, into a team of long-lived named bots for one owner. | API tokens limited to chosen named bots, a model approval reviewer that a host risk matrix overrules, and a memory review that drops unverified senders with a tidy that never deletes. | **read for ideas** |
| 23blocks-os/ai-maestro | MIT (the Jarvis agent type's parts come from a private module not in the repository); TypeScript; 864 stars; pushed 2026-12-02 | A self-hosted dashboard in one Node process that runs named agents as tmux sessions of Claude Code, Codex, Grok Build, Copilot CLI and other CLIs across a mesh of hosts, with per-agent memory in CozoDB files, JSON files for the rest and no login. | Memory statements tied to their source passages, with corrections kept as cards and a dated entity graph, whose full path needs a key for an outside paid classifier; smaller: governance actions and relation-based approvers in a rule file with an audit mode, and agent schedules fired when the agent goes idle. | **read for ideas**: the memory schema and consolidation only; its rule engine is a small addition to Paperclip's tool-call policies, it has no sign-in, and per-host files and a mesh run against one backend |
| dodaios/dodaios | LICENSE is headed Apache License, Version 2.0. NOTICE records titles for particular releases. The README reports MIT.; Python; 477 stars; pushed 2026-12-02 | A single-user desktop assistant (Python on dozens of SQLite files, a pywebview shell over a React UI) that writes briefs for coding CLIs, eleven by its sheet's count of its code, runs them in terminals or headless threads and tunes its own prompts and settings. | An offline replay set built from the person's own merged pull requests, with a sealed split and fixed gate rules, on for recall, first move and brief while coding tasks are stored but not run; a deterministic scan of each agent diff for weakened checks; team threads of agents on different models under a deterministic coordinator. | **read for ideas**: the replay kernel, the check-weakening scan and team threads; single-user Python on many SQLite files at 908 commits in four weeks, and the coding replay has no runner |
| wink-run/tokenbank | LICENSE is headed Apache License, Version 2.0. The repository also contains a separate NOTICE.; JavaScript; 112 stars; pushed 2026-12-02 | A local model gateway in an Electron app, also a CLI and a Docker web view, that points Claude Code, Codex, Cursor and about twenty other apps at one base URL, converts protocols, routes with fallback and records tokens and cost per call; its cloud side is a Python server on PostgreSQL. | A gateway in the model path that counts every call, the person's own sessions included, and a catalogue of how to inject it into each harness; learned rules replayed against stored cases before they are enabled. Per-agent attribution is unfinished in its code, and the replay skips rules that loosen protection. | **read for ideas**: the gateway as the place to count and cap cost per agent key, and the case replay of learned rules; one person per instance, no board or decision record, and a harness catalogue the vendor's cloud can replace |
| kdpa-llc/peers | MIT; TypeScript; 0 stars; pushed 2026-11-30 | A single-owner web app over a folder of Markdown or Org notes where a page or folder owns a named agent, run as Claude Code or Codex through T3 Code 0.1.7 run headless; TypeScript on node:sqlite, about 13,750 lines. | A per-note outcome, applied or answered, for marks sent to the agent that owns the page, checked by a line diff; a review gate when an agent definition gains triggers or a wider write scope; line-level change bars against the version last seen; T3 Code pinned to a checked release with its RPC shapes kept as test fixtures. | **read for ideas**: the note outcomes, agents owned by places in a document tree and the T3 Code pin; one owner, no tasks, cost or roles, and quiet since 2026-11-09 |
| zooid-ai/zooid | MIT (its web client is a separate repository, not read); TypeScript; 72 stars; pushed 2026-11-30 | A daemon that runs ACP coding agents (Claude Code, Codex, opencode, pi) as Matrix users in rooms and threads beside people, one container per agent, with approvals and questions answered in the thread; its web client is a separate repository. | Matrix as the chat layer, so accounts, sign-in and other clients come from a standard homeserver; harness prompts carried as typed custom room events; each machine's agent roster published as a state event on one shared homeserver. Approval answers carry no sender check, and the README's end-to-end encryption has no code. | **read for ideas**: the Matrix layer and its typed events; no board, cost, memory or decision record, a homeserver as a second backend, and nothing landed since 2026-11-16 |
| riba2534/happyclaw | MIT (two adapted parts are Apache-2.0); TypeScript; 850 stars; pushed 2026-12-02 | A self-hosted multi-user workbench (Chinese docs) that runs Claude Code on the Claude Agent SDK with permissions bypassed, with roles admin, member and guest, a Docker container per member and named agents that own workspaces, reached from the web and eight chat apps; TypeScript on SQLite. | A typed memory item per workspace (fact, decision, lesson or open loop; proposed, conflicted or superseded; validity and expiry) recalled as an index plus changes, and a mandate record on each delegated work item. Its read-only rule for delegated work is leaky: Bash stays available under bypassed permissions. | **read for ideas**: the typed memory item and the mandate record as shapes; one harness with permissions bypassed, no board with dependencies, and its team mode Feishu-only and off by default |
| Podiom/Podiom | MIT; Go; 27 stars; pushed 2026-12-01 | A single-user Go daemon on SQLite with an embedded Svelte app and phone wrappers that runs Claude Code and Codex as named agents across projects, with schedules and goals that a lead agent pursues through stateless reviews. | A goal's working memory as a typed, revisioned record (state, plan, decisions, rejected options, risks) that the lead agent commits, with a recorded disposition for each piece of feedback; person-pinned directives injected into every run of a goal; an estimate of a session's share of plan windows from its token throughput. | **read for ideas**: the typed goal memory with feedback receipts and pinned directives, and the plan-window estimate; one user, two harnesses, no cost in money, no diff view, desktop app or worktree isolation |
| earayu/Mingle | MIT (its harness library is a separate package whose licence was not read); TypeScript; 215 stars; pushed 2026-12-03 | A single-owner local app (TypeScript on Node with node:sqlite, a Go tray shell) whose named agents, each with a role, memory and home folder, run on a harness the person has through one library and join eight chat apps, GitHub and iMessage as bots. | A watcher that runs any command the agent sets and wakes it only when the output changes; a group 'hearing' pace by per-person engagement and token buckets; a long-lived front session that hands long requests to sessions with scoped tokens. By its own spec most of these have run only against test doubles. | **read for ideas**: the command watcher and the group hearing pace; one owner on localhost with no sign-in, no board, decision record, diff view or cost ledger, and by its spec anyone who can message an agent can in effect run commands on the owner's machine |
| vicotrbb/cubebot | Apache-2.0 (LICENSE); Rust; 136 stars; pushed 2026-12-02 | A self-hosted platform for persistent named agents: a Rust orchestrator on PostgreSQL, one Rust agent runtime per agent in its own KVM guest (an in-house monitor) or container, a web console that installs as a PWA, and Docker Compose or a Helm chart. Agents have revisioned instructions, grants, their own memory, monthly and daily budgets and teams with an org chart; several people sign in with roles and OIDC. It runs its own loop on model APIs, not Claude Code or Codex. | Idle dreaming as a bounded plan whose memory and skill revisions name the run, with before text and stale-write checks (the personality it rewrites keeps no history, and no person approves); a self-review at the end of each working turn; one VM per agent for its whole life; a daily dollar cap per agent beside the monthly one. | **read for ideas**: the dream run tied to a revision ledger for memory and skills, and the end-of-turn self-review; it runs no external harness and has no projects or cost per task, and Paperclip already has per-agent budgets and runs in provider VMs |
| sh2001sh/kooyu | MIT (LICENSE); a few bundled third-party parts keep their own terms; TypeScript; 14 stars; pushed 2026-11-22 | A single-user, local-first assistant with a mostly Chinese interface over twelve coding harnesses by a count of its code (its README says more than eleven): one Node host on SQLite and Markdown files, a web workbench, an Electron app, native Android and iOS apps and an optional relay. One named assistant delegates to harness sessions in worktrees; one inbox holds harness permission prompts; goals carry verifications; cost is kept per turn. No task board. | An arena that runs one task on 2 or 3 harnesses in separate worktrees and scores them by diff stat and one check command (only uncommitted changes count, and the check runs unsandboxed); a shell check script that gates a scheduled agent run, so a quiet check costs no model call. | **read for ideas**: the harness arena and the shell check that gates a scheduled run; it is for one person with one named assistant and no board, and its cost, decision and stalled-work features are in Paperclip, the Symphony and T3 Code in more depth |
| agentprojectcontext/apx | MIT (LICENSE); phone app icons under ISC; TypeScript; 42 stars; pushed 2026-12-03 | A self-hosted home for one person's agents: a Node daemon on SQLite with one typed protocol, a web panel, an Electron app with a browser the agents drive, an Android app, a CLI and about 30 chat channels. A front super-agent delegates to named agents, global or in a project's crew, each with role, instructions, harness, mode and memory; a task board; Claude Code and Codex through their SDKs and about 17 built-in ACP CLIs, their permission requests sent to one policy. Tokens only, no money. | An Auto judge of its own over ACP CLIs, its own tools and Claude Code's and Codex's requests, with fixed exclusions and a 90-day decision log; memory captured only from the person's quoted words, dream edits where the model names ids and code makes the change, and procedure notes written with no model call; a per-task stuck limit against plan steps. The judge and the memory jobs need a helper API model. | **read for ideas**: the cross-harness Auto judge with its decision log and the evidence-quoted memory pipeline, both needing a helper API model that a setup on Claude Code and Codex subscriptions alone lacks; one person per install, tokens without money, no worktree per run, and Flows kept to one project |
| eduwxyz/tucano | Apache-2.0 (LICENSE); TypeScript; 509 stars; pushed 2026-12-03 | A desktop app (Electron; the same core runs as a web server or Docker image for several people with roles) where named agents talk in channels and DMs, each with role, instructions, model, per-connector grants, per-action rules and a monthly token limit, on nine harness CLIs by a count of its code (its README names eight) or its own loop. The harnesses' shell and file tools are switched off, and every action goes through one MCP gateway with approvals bound to the exact call. | Memories extracted with the person's message ids as evidence, pending by default, and a forgotten list that blocks re-learning; an outside-content guard that makes outbound actions ask after a turn read outside text (a tool marked 'always allow' still runs); flags that strip harness CLIs to model runners behind one gateway, at the cost of their own file and shell tools. | **read for ideas**: evidence-backed memory approval with a forgotten list, and the outside-content guard with the harness isolation flags; Paperclip already holds most of its governance, and it has no code diff view, worktrees or tracker |
| atemaguer/supertag | LICENSE contains Apache-2.0 text; NOTICE is present.; Rust / TypeScript; 7 stars; pushed 2026-12-03 | A distributed Rust control plane with persistent Tags, claimed attempts, approvals and enrolled worker hosts. | A Tag/attempt/host protocol and optional audience/harness-partitioned native-memory manifests. Per-run authority already exists in Paperclip. Hosts, credentials, Tag settings and memory need setup; activation, isolation and runtime reliability are unmeasured. | **read for ideas**: put forward only as a rival for one place |
| huacnlee/noop | LICENSE states MIT.; TypeScript; pushed 2026-12-03; default-head commit 2026-12-03 | a personal Bun agent fleet with Markdown tasks and decisions, headless harnesses and a Cloudflare hub | Implemented shadow answers are compared with later human choices; overrides of agent recommendations append lessons. Autonomy defaults to onboarding, where the judge shadows and other self-generated work waits for approval; owner/approved/decision work, configured read-only/auto routines, idle and evolve/triage-inbound/daily-report/learn are exempt. Higher autonomy needs a human decision. Agreement is a normalized-choice comparison, not proof of good judgement or a shrinking queue. | **read for ideas**: Read shadow-score records and explicit autonomy graduation; reliable autonomous decisions or improved accuracy were not demonstrated. |
| swk-tools/threebot | LICENSE states MIT; NOTICE lists third-party notices.; TypeScript; 72 stars; pushed 2026-12-03 | A personal bot gateway and React interface over a separately running T3 Code executor. | Companion-layer integration and bounded memory snapshots with stale-save conflict detection. Memory/routines are not new against Orkas/T3; tidy runs require configuration and relayed permission text is prompt-only. | **read for ideas**: Read the companion and memory snapshot design; it does not replace team governance or the one-backend model. |

### agentes-chat/agentes-chat — read for ideas

Read at `4659c81` (2026-12-03) from a clone of its newest commit only; about 7,550 commits since it
was created on 2026-11-09 (a GitHub API count gives about 7,386). Licence: AGPL-3.0-only, with a §
7(b) attribution term in NOTICE; the project lists a contributor agreement, a commercial licence and
a separate declaration about the name and logo.

**What it is.** A self-hosted team chat where people and named agents are members of one workspace:
TypeScript on Bun, PostgreSQL its only required store (202 tables), or embedded PGlite. Many people
and workspaces per instance, with custom roles. Agents carry an owner, audience, scopes, a monthly
budget checked before each API call and an approvals level; they run on API models or on seven CLIs
on connected computers, Claude Code and Codex among them, coding requests in their own worktree. A
board, approval cards that run once as approved, mission decisions with options, one inbox, a wiki,
a diff artifact, and web, Tauri desktop and phone apps. Usage per agent, run and person; no total
per task found. About 1.13 million lines by its sheet's count.

**What it adds that none of the four has:**

- Memory items weighted by evidence (outcome over person over agent over self), verified only by an
  outcome or a person when they carry evidence, with decay, supersession and a disputed state a
  person resolves (packages/engine/src/context/items.ts).
- A trust mark on learning: lessons are high trust only when a person typed the request and no
  outside content was read (learn.ts); a variant of Paperclip's and Orkas's guards.
- A model review gating each change an agent proposes to its own instructions, skills, access or
  settings, applied with undo (proposal-review.ts).
- Approval covers, one person deciding for another while away; a router recording candidates, scores
  and reason (router.ts).

**Nearest in the four:**

- Symphony: decision cards in git; tokens per task; dreams.
- T3 Code: harness drivers, worktrees and diffs.
- Orkas: memory tiers and reflection; mention routing.
- Paperclip: budgets, approvals, decisions, an inbox, a wiki, the same CLIs.

**What taking it would mean.** Taken as a base ([the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full)), a TypeScript
server in place of Paperclip's, under AGPL with an attribution term, at about 270 commits a day,
with decisions in database rows and a chat-first design. Lifted into the Symphony's server, no code
would move; its designs would be taken as formats.

**Verdict: read for ideas.** This project received 3/3 votes as a rival for one part and 1/3 as an
addition to the four together. 1 of the three judgments on the first question and 2 on the second
were marked borderline. Embeddings are off. Eleven of thirteen declared outcome kinds had no
producer. The memory comparison tests two retrieval rules, and the router judge needs an outside
key. The README marks the phone and desktop apps Beta and Codex in testing. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### milind-soni/openmausbot — read for ideas

Read at `4c16d7005` (2026-12-02), 6814 commits in the four weeks before. Licence: Apache-2.0 outside
enterprise/ (enterprise/ source-available).

**What it is.** A team of bots in a chat app, each a real Claude Code or Codex agent with its own
personality, model, computer and apps, approved by a person; a Node server with SQLite and JSON
files, React client and Electron desktop apps, and a Cloudflare Worker control plane for hosted team
use.

**What it adds that none of the four has:**

- An audience rule: everything stored is team, room or member-private, a turn reads only what all
  its viewers may see and writes only into its own audience (server/audience.ts,
  docs/team-cloud.md).
- A server-written provenance line on each message a bot reads, naming the author and their
  authority (server/provenance-label.ts).
- A GitHub credential broker that refuses ref deletion, tag moves, default-branch updates and pushes
  to repositories not cloned in the conversation (server/bot-box/broker-github.ts).
- Memory 'dream' facts checked against the person's quoted statement, with an undo journal
  (server/memory-fact-checks.ts, server/memory-journal.ts); token caps per bot and server; a
  sentence-level 'What changed' document comparison (shared/text-changes.ts).

**Nearest in the four:**

- Symphony: Agents by role, not persistent named agents; per-person queues; board powers.
- T3 Code: Per-turn checkpoints; runtime requests answered from any client.
- Orkas: agent.json global to the account; cross-conversation reflection; learned skills.
- Paperclip: Named agents in one company with role, budget and permissions; dollar caps; private
  work shared with named people; team templates.

**What taking it would mean.** Taken as a base ([the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full)), a Node server in
place of Orkas: about 662,000 lines at about 6,800 commits in four weeks, enterprise/
source-available, a trademark on the name, and for team use a second backend (the Cloudflare
Worker). No code diff review and no decision record. Lifted into the Symphony, it is a design to
compare, not code.

**Verdict: read for ideas.** This project received 3/3 votes as a rival for one part and 0/3 as an
addition to the four together. 0 of the three judgments on the first question and 0 on the second
were marked borderline. Named agents, thread cost caps and deployment are relevant to Orkas’s role.
Its audience rule for team use depends on an Admin from another repository. Nuphos also shares named
bots on a team instance. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### elie222/rakazo — read for ideas

Read at `d31b6cd3` (2026-12-02), 2690 commits in the four weeks before. Licence: Apache-2.0.

**What it is.** A self-hosted personal-teammate server: persistent named bots with memory, routines,
apps and a computer, on web, desktop and mobile, TypeScript with PostgreSQL. It does not run Claude
Code or Codex as coding harnesses.

**What it adds that none of the four has:**

- A working client that drives T3 Code through its MCP endpoint: launches a thread in a new
  worktree, follows up, cancels, polls status and PR
  (packages/adapters/src/providers/cloud-agent/t3code/t3code-cloud-agent.ts).
- An importer that brings Grok Bot, OpenClaw and Hermes agents over with instructions, memory,
  skills and routines (docs/import-an-agent.md).
- An approval reviewer model that does not depend on the harness
  (packages/adapters/src/approvals/auto-review.ts); a graphical computer per bot with screen
  takeover.

**Nearest in the four:**

- Symphony: Launches Claude Code and Codex itself; agents are roles.
- T3 Code: The target of its MCP client.
- Orkas: Named agents with memory and reflection.
- Paperclip: Hired agents with revisions; budgets; connects a Grok Bot as an agent, without
  importing it.

**What taking it would mean.** A reference client and an import format to port; about 2,700 commits
in four weeks.

**Verdict: read for ideas.**

### nanocoai/nanoclaw — read for ideas

Read at `2867883` (2026-12-01), 156 commits in the four weeks before. Licence: MIT.

**What it is.** An assistant in one small Node host process that runs each agent session in its own
Docker container, reached from chat apps.

**What it adds that none of the four has:**

- A hardened container per session with a credential gateway that keeps keys out, with named
  exceptions, and an optional egress lockdown (src/drivers/docker-driver.ts,
  src/gateway-approval-coordinator.ts).
- A host-side guard where an approved held action is replayed with the checks re-run
  (src/guard/guard.ts).
- One Slack app per named agent and shared rooms with a bot-to-bot hop limit.
- Following upstream in a customised fork as an agent-run transaction with rollback, then a refresh
  of installed payloads (.claude/skills/update-nanoclaw/SKILL.md, docs/BRANCH-FORK-MAINTENANCE.md).

**Nearest in the four:**

- Symphony: Worktree and path confinement; outbound notices to Slack and WhatsApp; a documented
  upstream import.
- T3 Code: Secret providers whose values reach the process.
- Orkas: Named agents in agent.json; sandbox-exec for writes; group chat.
- Paperclip: By its README: sandbox providers, per-agent secrets, approvals, experimental chat
  connectors.

**What taking it would mean.** Patterns to port; TypeScript on SQLite, features split between trunk,
skill payloads and a 'channels' branch.

**Verdict: read for ideas.**

### kirodotdev/KiroCrew — read for ideas

Read at `82985dcac` (2026-12-02), 8565 commits in the four weeks before. Licence: Apache-2.0; the
Kiro and Kiro Crew names are trademarks, and the default harness engine is downloaded as a signed
bundle whose licence was not confirmed.

**What it is.** One Python gateway process (aiohttp, SQLite and JSONL files) that connects a web
dashboard, an Electron app, a CLI and chat channels (Slack, Discord, Telegram, Teams and others) to
ACP agent sessions. Around them it keeps sessions that survive restarts, memory, lessons, skills,
schedules, a task queue, a conductor and worker ledger, tool approvals, an OS sandbox and a
hash-chained audit log. About 3.7 million counted lines. Which harnesses other than the Kiro engine
work end to end was not confirmed.

**What it adds that none of the four has:**

- A code gate in front of memory consolidation: 'dreaming' refuses changes to lessons a person
  stated and any merged sentence with words not in its sources, and asks a model only about merges
  in an uncertain similarity band (src/kiro_crew/memory_dream.py). Off by default, with no approve
  or apply path yet.
- Lessons scoped to one repository, and an opt-in check that tells person-sent turns from agent and
  automatic ones before a lesson becomes a rule (src/kiro_crew/memory_origin_gate.py,
  src/kiro_crew/learn.py). With the check off, lessons agents wrote are labelled as taught by the
  person.
- A rule for named members: a member may change only its own name, description and avatar; goal,
  model, approval mode and tools change only through a change card a person grants
  (src/kiro_crew/members_parts/self_edit.py).

**Nearest in the four:**

- Symphony: Rules as committed text in the repository; no extracted lessons; roles, not named
  agents.
- T3 Code: None found for lessons or named members.
- Orkas: Memory tiers with write rules; a reflection pass that rewrites notes without approval;
  learned skills.
- Paperclip: Agent personal files and a memory skill; a Reflection Coach whose diffs a person
  accepts; a change-consent gate for one agent changing another.

**What taking it would mean.** Ideas: Python with SQLite, built for one owner (its Shared Crew for
several people is a proof of concept with equal rights and no roles), and about 300 commits a day.
Four files carry most of the value.

**Verdict: read for ideas.**

### nuphos/nuphos — read for ideas

Read at `3bd80bbb` (2026-12-02), 2,466 commits in the four weeks before. Licence: Apache-2.0; it
also carries a TRADEMARK.md and a NOTICE (GitHub reports NOASSERTION because of them).

**What it is.** A team workspace for always-on named Bots that run coding CLIs over ACP. A Bun and
Hono backend on MongoDB, a runtime container holding the ACP sessions (or a runtime on a person's
own computer), Electron, iOS and Android apps and a Rust CLI. Eight harnesses by a count of its
code: Claude Code and Codex through patched ACP adapters, and Grok Build, Antigravity, OpenCode,
Hermes Agent, DeepSeek Harness and Pi; its README names five. People sign in with their own
subscriptions. Several people per team, with roles administrator, editor and viewer; a self-hosted
deployment holds one team. About 636,000 lines.

**What it adds that none of the four has:**

- Rules for Bots of different owners in one live group chat with people: a person's post is steered
  into each Bot's running turn or starts one; a Bot's posts wake the other Bots once at turn end;
  each Bot uses its own owner's credentials and computer; a turn woken by the channel with no one
  present may only read and post there unless the owner turned on Full Access
  (apps/backend/src/lib/agent/channel-chat.ts, channel-wake.ts,
  claude-code-preview/unattended-permission.ts). The shared thread itself is not new: Paperclip
  already puts several people and agents in one task thread.
- Build-time patches to the Claude Code and Codex ACP adapters (per-session instructions, MCP
  bridging, steering a live Codex turn, turn usage), refused when the upstream bundle's SHA-256
  changes, so each adapter upgrade is a reviewed port
  (apps/runtime/image/claude-agent-acp/patch-adapter.mjs,
  apps/runtime/image/codex-acp/patch-adapter.mjs).

**Nearest in the four:**

- Symphony: roles and session handles; decision cards and per-person queues; cost per task.
- T3 Code: an ACP runtime; permission modes.
- Orkas: named agents; a group chat of one person, a Commander and named agents.
- Paperclip: named agents with instructions; task threads for people and agents; a decision feed; an
  export of named agents; budgets, which Nuphos lacks.

**What taking it would mean.** Ideas only. TypeScript on MongoDB, about 88 commits a day. No task
board, no decision record beyond transcripts, no working-tree diff, no document navigation. Agents
publish team Playbooks to the whole team without a person's approval, the memory code marks itself a
proof of concept, and its usage attribution records only fetches and supersedes. Its bot bundle
reads only its own format, written by a skill run inside Grok Bot.

**Verdict: read for ideas.** For the group-chat rules and the pinned adapter patches; the memory and
bundle reasons of the first draft of its sheet did not survive the check.

### nousresearch/hermes-agent — read for ideas

Read at `edfb695a` (2026-12-02) from a clone of its newest commit only, because of its size; its
19,067 commits in the four weeks before were counted in a second clone kept for counting. Licence:
MIT; a few bundled plugins carry their own licence files.

**What it is.** A single-tenant personal agent with its own tool-calling loop over any model
provider, used from a CLI, an Ink TUI, an Electron desktop app, a web dashboard and a gateway to
more than 25 chat platforms. Python on SQLite files per profile, about 2.0 million lines. Named
profiles (persona, memory, skills, toolsets, channels, approval mode) take work from a built-in
kanban whose dispatcher starts a worker per card. Claude Code and Codex are not board workers: Codex
app-server is an opt-in runtime and Claude Code a bundled skill the agent calls. Its SECURITY.md
calls it single-tenant; its hosted rooms seat profiles, not people.

**What it adds that none of the four has:**

- A lifecycle for learned skills by use: a ledger of views, uses and patches per agent-made skill;
  active, then stale after 14 days, then archived after 30; pinned and cron-referenced skills
  exempt; nothing deleted; an optional model pass that merges skills (agent/curator.py,
  tools/skill_usage.py).
- Routing by description on the board: one model call outside any agent run reads each profile's
  description and splits a triage card into linked children assigned to profiles
  (hermes_cli/kanban_decompose.py). It is on by default, up to 3 cards per tick, so a model creates
  and starts tasks with no person and no cost limit.

**Nearest in the four:**

- Symphony: roles with a model each; an orchestrator files tasks; dreams read closed work; no named
  agent with its own memory.
- T3 Code: delegated child threads, not a board.
- Orkas: named agents; background reflection and learned skills, with no aging by use; the Commander
  picks a named agent itself.
- Paperclip: agents create child tasks unattended and the parent wakes when they end; typed provider
  failures; a Reflection Coach whose changes a person accepts; it already runs Hermes as a harness.

**What taking it would mean.** Ideas only: Python and SQLite against Rust and PostgreSQL, no people
or roles, about 680 commits a day. Cost is counted per session and model; no cost per card and no
dollar budget were found. Its importer of Grok Bot setups and its dreaming plugins live outside this
repository and were not read.

**Verdict: read for ideas.** Two ideas are new against the four. The worker exit-code contract and
staged memory writes, once listed, are already in Paperclip in substance.

### openclaw/openclaw — read for ideas

Read at `41bc11f56` (2026-12-02 UTC) from a shallow clone of its newest commit, because of its size;
the 10,506 commits in the four weeks before come from the GitHub API. Licence: MIT; no trademark
file in the repository.

**What it is.** A personal assistant gateway: one Node.js process owns sessions, tools, chat
channels, cron and approvals; a Control UI, CLI, TUI and macOS, iOS, Android and Tauri apps connect
to it. Harnesses are plugins: its own loop on model APIs, Codex app-server, Claude Code and others
over ACP, or a local CLI. A workboard, roles for several people in one trust domain and an optional
PostgreSQL engine sit beside it. About 5.5 million lines, an upper bound.

**What it adds that none of the four has:**

- Dreaming that promotes a memory only on evidence of use and trusted origin: nightly and on by
  default, a candidate reaches MEMORY.md only with a score of 0.75 or more after at least 3 recalls
  by 3 distinct queries; candidates from non-owner turns or after web, MCP or network tool results
  are removed first; the model returns merge or supersede decisions, not new prose; a rewrite must
  keep 75% of prior entries and cite each source; the prior file and a DREAMS.md diary are kept. No
  undo command was found (extensions/memory-core/src/dreaming-phases.ts,
  src/memory-host-sdk/dreaming.ts, docs/concepts/memory-provenance.md).
- An Advisor: while a run is live, every 20 minutes or N tool calls, a fork on the same model
  answers NO_CHANGE or one CORRECTION that steers the run (extensions/advisor/index.ts, 314 lines).
  Off by default; skipped on Codex under some tool policies; its tokens are only logged.
- A narrow refinement: an allow-always answer on a scheduled job's tool call is bound to the job's
  config revision and the exact command, so editing the job makes it lapse.

**Nearest in the four:**

- Symphony: memory kept in the repository, no consolidation.
- T3 Code: an approval bound to an exact command.
- Orkas: background reflection that rewrites notes; watchdogs on time limits.
- Paperclip: an agent folder with AGENTS.md, MEMORY.md and daily notes (OpenClaw adds only more file
  names, such as SOUL.md); the Reflection Coach; trust rules scoped to a routine; watchdogs after a
  stop or silence.

**What taking it would mean.** Ideas. The Advisor is small enough to rewrite; dreaming is about 37
files tied to its stores, a sizeable reimplementation. One live Gateway per store with no failover,
so PostgreSQL does not make it a scaled service; no cost per card, no budgets, no decision record,
no document review.

**Verdict: read for ideas.** It was a skip only because it had not been read; its dreaming design
bears on the memory and dreaming need.

### chadbyte/clay — read for ideas

Read at `799a88e` (2026-11-27), 43 commits in the four weeks before. Licence: AGPL-3.0-only
(LICENSE), with parts earlier released under MIT; a few files adapted from PlantUML are
GPL-3.0-or-later.

**What it is.** A self-hosted browser workspace: one Node.js daemon on the machine that holds the
repositories and the signed-in CLIs, and a PWA client. People and coding agents work in shared
sessions. Eleven harnesses by a count of its code (its README lists ten) behind one adapter layer,
YOKE. Named persistent 'Mates' (a folder with mate.yaml, AGENTS.md, knowledge and memory) belong to
one person and can be mentioned in any project. Multi-user mode is a flag: admin and user roles,
eight per-user toggles, sign-in by PIN, password or passkey. A git panel shows diffs. State is flat
JSON, JSONL and Markdown under the per-user Clay directory; about 262,000 lines.

**What it adds that none of the four has:**

- Presence, cursors, text selections and composer input sync among signed-in members inside one
  interactive coding session (lib/project-sessions.js, lib/user-presence.js). Paperclip already
  streams a run live to several members and T3 Code gives a guest a live view; this part neither
  has.
- Queued messages sent one per turn, only at a turn boundary, with the author's access checked again
  right before sending (lib/project-pending-message-queue.js). The queue itself, with edit, reorder
  and cancel, is already in Paperclip.
- A Split Worker's permission prompts answered by its paired Driver agent, one request at a time,
  never widening the Worker's mode (lib/project-worker-permission.js).
- Other vendors' instruction files (CLAUDE.md, AGENTS.md, .cursorrules and others) merged into the
  prompt of a harness that does not read them (lib/yoke/instructions.js, 64 lines).

**Nearest in the four:**

- Symphony: several signed-in people with their own decision queues; decision cards in git; cost per
  task.
- T3 Code: guest links; queued turns; per-turn token usage.
- Orkas: named agents with tiered memory and reflection.
- Paperclip: a queued-message steer with edit, reorder and cancel; a live run view for several
  members.

**What taking it would mean.** Ideas. AGPL, untyped JavaScript on flat files, built for one machine;
outside contributions limited to fixes. The client loads libraries from a public CDN at floating
major versions. Cost is per session and for Claude only. The permission-answer handler checks
project access, not session access; whether that lets a member settle another's private request was
not tested.

**Verdict: read for ideas.** For the shared-session details and the Driver-answers-Worker rule.

### open-gitagent/gitagent — read for ideas

Read at `f4a309c` (2026-11-03). No branch head is dated in the four weeks before; GitHub reports a
push on 2026-11-08, branch not identified. Licence: MIT.

**What it is.** One static Rust binary (16 crates) with its own model loop on model APIs. An agent
is a git folder: agent.yaml, SOUL.md, RULES.md, DUTIES.md, skills/, hooks/ and memory/. Single user;
on main there is no server, board, web or desktop client, and no code starts Claude Code or Codex.
Its shipped lessons are advice for a benchmark. About 34,000 lines.

**What it adds that none of the four has:**

- Mechanical guards on learned lessons: a proposed lesson is refused if it carries the task's names,
  numbers of three or more digits, paths, identifiers or code, or is too long or short;
  near-duplicates are dropped; a vote counts once per task; a lesson enters the prompt only when two
  different tasks support it, within 3,000 characters (crates/learn/src/audit.rs). Limits in its own
  use: online learning is fed runs the agent itself calls complete and writes to an untracked file
  used without review; an edit keeps the old text's support.
- Agents that compose: `extends` merges a parent agent's manifest, rules, skills, tools, hooks and
  knowledge into a child (the child wins, memory is never shared), and `dependencies` mount other
  agents as sub-agents (crates/loader/src/manifest.rs). Extends has no version pin and dependencies
  no lock.
- A stop check that refuses the agent's own 'done' when no test command ran after its last edit
  (crates/guards/src/stop.rs). It checks that a test ran, not that it passed.

**Nearest in the four:**

- Symphony: roles are shipped skills and rules are written by hand; recorded evidence gates a
  landing, not an agent's completion inside a run.
- T3 Code: settings layers only.
- Orkas: agent.json with a per-agent permission policy; background reflection.
- Paperclip: per-agent YAML with revisions, pause and audit; a Reflection Coach whose diffs a person
  accepts; pinned skills, not pinned agents.

**What taking it would mean.** audit.rs and its store are small Rust that could be lifted if fed
checked evidence instead of self-reported completion. The agent folder could serve as the on-disk
form of a named agent kept in git and handed to Claude Code or Codex. It is quiet since a 3.0
rewrite, so the format may still move; an Electron desktop exists only on an unmerged older branch.

**Verdict: read for ideas.** The lesson guards and agent inheritance serve the memory and
named-agent needs; the rest is a single-user harness built for a benchmark.

### 5dive-ai/5dive — read for ideas

Read at `92c9559` (2026-12-02), at least 304 commits in the four weeks before (the clone's history
starts on 2026-11-05, so the count is a lower bound). Licence: MIT.

**What it is.** A Bash CLI run as root on one Ubuntu or Debian server. Each named agent is a
long-lived CLI session in tmux under its own Linux user and systemd unit, with its own instructions,
skills and memory; state is in SQLite through the sqlite3 command. Nine harness types in its
launcher code (its README names eight); permission prompts are bypassed at launch. A heartbeat types
tasks from a shared board into the session. Several people are known by chat identity. Its phone,
desktop and web views are in other repositories or a hosted service, not read. About 98,000 lines
without comments.

**What it adds that none of the four has:**

- Memory facts that check themselves and expire: a fact can carry a check command, run read-only and
  stamped fresh, stale or unknown; with truth mode on (off by default) facts get an end date; stale
  facts are demoted on recall, never deleted; each store keeps a git history with restore
  (src/cmd_memory.sh).
- Scheduled consolidation, on by default: every 6 hours each agent's finished transcripts are
  distilled into typed facts by a headless Claude Code or Codex call, with a ledger so nothing is
  distilled twice (src/cmd_memory.sh).
- A standing Linux user per named agent with tiered sudo rules: sandboxed with memory and CPU
  limits, standard with about 30 root commands, several with wildcards; no network limit on any tier
  (src/cmd_agent_create.sh).
- Smaller: graded trial-and-keep edits to one recurring job's text that refuse edits adding spend,
  publish, send or install, with undo (src/task/improve.sh); export of an agent with type-filtered
  memory a person reviews (src/cmd_pack.sh); a per-task token budget enforced only on counts
  verified against a dispatch of that task (src/cmd_heartbeat.sh).

**Nearest in the four:**

- Symphony: experiments with trial and control arms; dreams on a count; tokens and cost per task;
  agents run as the owner's user.
- T3 Code: history carried across a provider switch.
- Orkas: memory where nothing expires; background review.
- Paperclip: OS isolation per run with a network policy; instructions and memory kept across a
  harness change; cost provenance.

**What taking it would mean.** Ideas only: Bash with string SQL on one host as root cannot be joined
to a Rust server on PostgreSQL, and its pace (about 10 commits a day) makes following it costly.

**Verdict: read for ideas.** For its memory hygiene and the OS user per named agent.

### murray17/rovai-ai — read for ideas

Read at `34e553b4` (2026-12-02), 701 commits in the four weeks before. Licence: MIT; parts derived
from Codex are Apache-2.0.

**What it is.** A workspace for long-lived named teammates (name, role, responsibilities, working
principles), each bound separately to an installed harness, a model and permissions, global across
projects. Teammates share threads, hand off work and keep memory. A Rust core on SQLite with an Axum
web server, an Electron desktop app for macOS and Windows, and a standalone server. 22 adapter kinds
by a count of its code, 20 of them usable and several only in preview. One owner by design: one
constant user id and one administrator token. Diffs per operation, run and mission; a file browser
with Markdown and HTML preview. About 393,000 lines; most design documents are in Chinese.

**What it adds that none of the four has:**

- Per-recipient delivery in a shared thread: any teammate addresses any other whatever its harness;
  each recipient gets its own waiting delivery; a claim takes a batch into one run and freezes a
  record of exactly what that run was given (docs/architecture/public-a2a-message-delivery.md,
  crates/rovai-core/src/message_delivery.rs).
- A memory scope for one directed pair of teammates, and a person's review gate on shared memory
  writes (crates/rovai-core/src/memory.rs). It has no project scope and keeps preferences,
  agreements and lessons, not decisions or episodes.
- Peer protocols written as skills: two members review one frozen change on separate axes; a lead
  hosts a short discussion (skills/review-duo/SKILL.md, skills/campfire/SKILL.md).

**Nearest in the four:**

- Symphony: one-line messages between sessions; an independent reviewer per task; cost per task.
- T3 Code: child threads on another provider.
- Orkas: @mention dispatch per actor on a run board; per-agent and shared memory tiers with gated
  shared writes.
- Paperclip: wakes merged per agent and task; a frozen per-run configuration; recall by search in
  its memory skill.

**What taking it would mean.** Ideas. SQLite and one owner; source files of up to 57,000 lines;
tasks off by default; usage only by runtime and model, with no cost by teammate or task and no
budget; no decision queue beyond notifications.

**Verdict: read for ideas.** For the delivery record and the pair memory scope. It came from a list
of factories and could sit in another family.

### alexsergivan/kwant — read for ideas

Read at `ccc6faf5` (2026-12-02 UTC), 1,036 commits in the four weeks before (from the GitHub API;
the clone held only the last 1,000). Licence: AGPL-3.0-only, with a commercial licence sold by its
maintainers; contributors license their work to the maintainer under Apache-2.0; versions before the
switch stay MIT or Apache-2.0.

**What it is.** A self-hosted team of named bots (role, 'soul', model, memory, skills, 'Good for'
and 'Not for') in one Rust binary on SQLite, with an embedded React web app, a Tauri desktop app and
Telegram. Bots run the Claude, Codex or Grok CLIs or model APIs, one fresh process per turn;
Claude's permission prompts become approval cards, while Codex runs sandboxed with no approval hook.
Bots hand work on by @mention onto a Mission board. One person per server, no user accounts; at most
2 unattended task turns at once server-wide. Its README calls it an open-source alternative to Grok
Bot. About 459,000 lines.

**What it adds that none of the four has:**

- Acceptance checks per task that the server runs itself (command, http, file_exists, file_contains,
  file_sha256), stored with their output as evidence and exported as a receipts CSV
  (src/server/missions/checks.rs). The store's trigger needs only one passing, approved check not
  recorded by the owner, and a review by any other bot counts.
- Flight School: an autonomy tier per bot and per class of task, read on each tool call of a task
  turn and raised only by the person (src/server/missions/flight_school.rs). Every bot starts at
  'act', which gates nothing; Codex and custom engines cannot be held below it.
- Lessons derived on read from append-only failures and the person's send-backs, which a bot cannot
  edit (src/server/missions/lessons.rs).
- Smaller: cost per verified result with failed work counted in (src/server/missions/routes.rs),
  with dollars only from the Claude CLI; a payment floor that is a keyword list.

**Nearest in the four:**

- Symphony: status moves fenced by PostgreSQL triggers; a reviewer independent of the executor;
  experiment arms assigned by hash; a report of cost per landed task.
- T3 Code: permission modes.
- Orkas: fallback across credentials; an always-ask rule for connector actions.
- Paperclip: tool policies by agent, project, issue or risk; completion decided from evidence;
  lower-bound charges for crashed runs.

**What taking it would mean.** Ideas only: AGPL with a commercial licence, about 166 SQLite tables,
one person per server, about 37 commits a day.

**Verdict: read for ideas.** For server-run acceptance checks, earned autonomy tiers and lessons a
bot cannot edit.

### komputer-ai/komputer-ai — read for ideas

Read at `86e1bbe` (2026-11-28). Its sheet counts 10 commits in the four weeks before, from a shallow
fetch; that count could not be confirmed from the clone. Licence: MIT; 41 of the operator's 93 Go
files keep kubebuilder's Apache-2.0 headers.

**What it is.** A Kubernetes operator and API that run long-lived named Claude agents, one pod each.
Custom resources hold agents, templates, memories, skills, MCP connectors, schedules, squads and
offices; Redis holds event history; S3 can keep Claude session folders. The harness is the Claude
Agent SDK, which drives the Claude Code CLI it bundles, with permission prompts bypassed and tools
limited by allow and deny lists. A web dashboard, a CLI, SDKs and an MCP endpoint. The API has no
authentication and separates by namespace only. No task board, decision queue or users. About 56,500
hand-written lines.

**What it adds that none of the four has:**

- A dollar cap for one task handed to the harness: taskBudgetUSD becomes the SDK's max_budget_usd,
  which stops the run mid-task (komputer-agent/agent.py). Paperclip budgets per company, agent or
  project and stops runs in progress; none of the four caps one task. The lifetime cap is soft,
  checked only before a new task, and a manager's sub-agents are bounded by neither.
- A lifecycle per agent by TTL: sleep deletes the pod and keeps the volume, archive keeps only the
  record, delete removes all; the session folder can go to S3 and resume elsewhere
  (komputer-operator/api/v1alpha1/agentconfig_types.go, komputer-agent/session_store.py).
  Paperclip's idle sleep stops a whole instance.
- The Kubernetes form of declared agents. Declaring agents is not new (Paperclip's Agent YAML,
  Orkas's agent.json).

**Nearest in the four:**

- Symphony: roles, not named agents; tokens and cost per task, no cap.
- T3 Code: child threads that never exceed the parent's permission mode.
- Orkas: agent.json; richer memory.
- Paperclip: agent records and YAML; budgets with a hard stop; sandbox providers, Kubernetes among
  them (alpha).

**What taking it would mean.** Ideas only. Go tied to controller-runtime and Redis, and a thin
Python wrapper over the SDK. Kubernetes is required and Claude is the only harness. Redis keys for
history and live events omit the namespace, so same-named agents in two namespaces would mix (read
in code, not run). Sub-agents inherit the manager's connectors and secrets and may be given any
tools or the manager role, so a sub-agent can hold more than its creator.

**Verdict: read for ideas,** at the low end: the per-task cap and the TTL lifecycle serve the cost
and cloud needs. Skip was weighed, since the cap is one SDK option and sub-agents escape it. By what
it does it could sit with cloud runtimes.

### fei-craft/ds-bot — read for ideas

Read at `eafb1caa` (2026-12-01), 4,551 commits in the four weeks before. Licence: Apache-2.0;
DeepSeek Harness, which it runs on, is MIT.

**What it is.** A plugin for DeepSeek Harness (DSH) that turns its sessions into a team of
long-lived named bots, shipped as an Electron app that pins a DSH release candidate, a plugin or a
Docker image. JavaScript on Node, state in one JSON file and SQLite. Each bot has one continuous
conversation, a role, instructions, a model, a working folder plus up to eight more, and a
permission preset; a Main Bot creates others; private bots are walled off. Local-agent bots drive
Claude Code, Codex and about 25 ACP CLIs. Group chats have an admin, a task board without
dependencies and staged goals whose evidence is free text the host only checks is present. One owner
per instance. Tokens per bot and model, with no cost, per-task totals or budget. About 277,000 lines
by its sheet's count.

**What it adds that none of the four has:**

- Tokens for its outside API (REST, MCP, OpenAI-compatible) limited to a list of named bots and
  groups, or to all public bots, on top of scopes (ds-bot/src/host/api/auth.js). T3 Code gives
  outside agents an access level and Paperclip brings them in as members; neither limits a token to
  chosen named agents.
- A model approval reviewer that only proposes, while a fixed host matrix decides; critical risk is
  always rejected (ds-bot/src/host/approval-review.js).
- A memory review that leaves out lines from unverified senders (paired chat accounts, API tokens),
  and a tidy that retires rather than deletes, changes at most a fifth of entries a pass and undoes
  as one batch (memory-review.js, memory-tidy.js). Orkas scans memory writes by pattern, not by
  sender.
- A list of declined learning proposals fed back so they do not return (learning.js); the proposals
  themselves are the Symphony's dreams and Paperclip's Reflection Coach.

**Nearest in the four:**

- Symphony: sessions with handles; dreams; tokens and cost per task.
- T3 Code: outside agents over MCP with OAuth; approvals in chat.
- Orkas: named agents; the same Claude and Codex approval bridging; background reflection.
- Paperclip: an inbox of what waits for people; the Reflection Coach.

**What taking it would mean.** Ideas only. Its code imports DSH packages and patches DSH's
composition. One machine, one owner, and a pace that makes any reading stale within days. A bot's
own memory and private notes reach every group it is in, a caution for named agents that span
projects.

**Verdict: read for ideas.** For the targeted API tokens, the reviewer overruled by a host matrix
and the memory hygiene.

### 23blocks-os/ai-maestro — read for ideas

Read at `7093c4d` (2026-12-02), at least 359 commits in the four weeks before (the depth of its
shallow clone, a floor, not a count). Licence: MIT; the Jarvis agent type's parts come from a
private module not in the repository.

**What it is.** A self-hosted dashboard and agent host in one Node process (Next.js, WebSockets,
node-pty). Each named agent is a tmux session running a coding CLI (Claude Code, Codex, Grok Build,
GitHub Copilot CLI, Pi, OpenCode, Cursor and others) or an optional Claude Agent SDK session, in its
own folder with its own clones. Hosts join a peer mesh with no central store: JSON files under the
per-user AI Maestro directory on each host and a CozoDB file per agent. No login by design. Cost per
session only, from Claude Code. No native desktop shell and no repository diff view. About 190,000
lines by its sheet's count.

**What it adds that none of the four has:**

- Memory statements tied to the source passages they came from, checked for faithfulness, with the
  person's corrections kept as their own cards, an entity graph whose relations are dated and can
  end, and weight from recurrence across sessions (lib/cozo-schema-memory.ts,
  lib/memory/consolidate.ts). This path runs only with a key for an outside paid classifier; without
  it a plainer extraction runs.
- Smaller: governance actions (create, move or raise the permission mode of an agent) and approvers
  found by relation as targets of a rule file with an audit mode and test cases inside it
  (lib/policy.ts). Only a message is held; a call or governance action is refused and goes through
  once on retry after approval. Paperclip already has allow, block and require-approval rules and
  parks tool calls.
- Smaller: an agent's own schedule fired when it goes idle (lib/agent-schedule.ts), which the
  built-in move to another host does not carry; approval cards for Grok Build's terminal UI read
  from the tmux pane (Orkas already answers Codex and Copilot approvals by protocol).

**Nearest in the four:**

- Symphony: dreams on a count; memory kept in the repository; held words.
- T3 Code: a Needs you queue of workflow questions; scheduled tasks by clock.
- Orkas: memory tiers and reflection, without source passages.
- Paperclip: tool-call policies with parked approvals; commits tied to issues.

**What taking it would mean.** A format and an idea. The memory schema and consolidation (about
5,400 lines of TypeScript on CozoDB Datalog, calling the classifier and `claude -p`) would be
rewritten in Rust on PostgreSQL. Per-host files and a mesh run against one backend, and there is no
authentication model to reuse.

**Verdict: read for ideas**, narrowed to the memory schema and consolidation. Its commit-to-session
trace reads only Claude Code transcripts.

### dodaios/dodaios — read for ideas

Read at `2318816` (2026-12-02), 908 commits in the four weeks before. LICENSE is headed Apache
License, Version 2.0. NOTICE records titles for particular releases. The README reports MIT.

**What it is.** A single-user desktop assistant: a Python backend on dozens of SQLite files with a
pywebview shell over a React UI. It writes briefs for coding CLIs and runs them in terminals or
headless threads: eleven CLI planners by its sheet's count of its code (its README names nine). A
worktree per run is an option, off for orchestrator threads. Named agents carry grants, a daily
budget and a machine. A cost ledger per provider call. An Agents board derives its columns
(Building, Waiting, Needs you, Ready) from thread and pull request state. About 1.28 million lines
of source by its sheet's count.

**What it adds that none of the four has:**

- An offline replay set built from the person's own merged pull requests matched to the CLI sessions
  that asked for them, split by a fixed hash into practice, select, guard and sealed parts, with
  fixed gate rules (at least 30 pairs; a clear gain, or 5 % cheaper and not worse) deciding whether
  a prompt or setting change goes in (dodaios/rsi/bench/model.py, dodaios/rsi/gate/rules.py). On by
  default for recall, first move and brief; coding tasks are stored, but no runner executes them.
- A deterministic scan of each agent run's diff for weakened checks, rules C1 to C7 (deleted tests,
  skips, noqa and ts-ignore, changed check config, touched gates or instruction files, code that
  detects tests, removed assertions), feeding a verdict per run
  (dodaios/orchestrator/verification/cheat_scan.py).
- A score for a brief from where the merged change landed, replayed at the pull request's parent
  commit (dodaios/rsi/bench/brief.py).
- Team threads: two to eight agents on different models carry one task under a deterministic
  coordinator, as peers or as planner and builder, bounded in rounds, time and cost
  (dodaios/agent_chat/team/engine.py).

**Nearest in the four:**

- Symphony: live experiments on new tasks; changed check paths kept under review; dreams.
- T3 Code: developer evals on its own prompts; one prompt sent to several models.
- Orkas: background reflection, unmeasured; a dispatch planner.
- Paperclip: an eval kernel with the corpus left to the caller; the Reflection Coach.

**What taking it would mean.** cheat_scan.py is pure Python with one internal import and could be
ported to Rust as a landing check; the gate rules are small. The task builders are tied to its
stores. One person per installation, and its pace rules out following it.

**Verdict: read for ideas.** For the replay kernel, the check-weakening scan, the brief score and
team threads.

### wink-run/tokenbank — read for ideas

Read at `9d14686` (2026-12-02), 530 commits in the four weeks before. LICENSE is headed Apache
License, Version 2.0. The repository also contains a separate NOTICE.

**What it is.** A local model gateway in an Electron app, also run headless as a CLI and a Docker
web view, with a Python server on PostgreSQL for its cloud side and a credits market. Claude Code,
Codex, Cursor and about twenty other apps are pointed at it by base URL through PATH shims and
revertible config patches. Comments are mostly in Chinese. About 179,000 lines by its sheet's count.

**What it adds that none of the four has:**

- A gateway in the model path: it converts Anthropic, Chat and Responses protocols, routes with
  fallback across providers and records each call's tokens and cost, the person's own interactive
  sessions included (client/electron/local-gateway.js). Its own limits: the Claude path does not
  check the caller's key, spawned harnesses use the app's key, and per-agent attribution is
  unfinished (requests.agent_id is never written). Counting per agent key would have to be finished,
  not taken.
- A declarative catalogue of how to inject the gateway into each harness and where each keeps its
  sessions (client/electron/config/app-handlers.yaml). T3 Code already reads usage history from
  eight harnesses; the injection part is what is new. A pull from the vendor's cloud replaces this
  catalogue at start, and it drives what is patched into harness configs.
- Rules learned from corrections, held as cases: a new rule that does not loosen protection is
  replayed against past cases and withheld on conflict, and a rule undone twice is switched off
  (client/electron/guardian/rules.js). A rule that loosens protection waits for the person's
  confirmation and then skips the replay.

**Nearest in the four:**

- Symphony: tokens and a cost estimate per task, from transcripts.
- T3 Code: usage read from harness history; per-instance environment for routers.
- Orkas: model fallback inside its own runtime only.
- Paperclip: cost per run, task, agent and project with dollar budgets; agent API keys; outside
  agents joining by invite.

**What taking it would mean.** Ideas. JavaScript and Python against a Rust server. Spawned Claude
Code, Codex and Cursor run with every permission prompt skipped, and the Docker admin API has no
access control.

**Verdict: read for ideas.** For the gateway as the place to count and cap cost per agent key, which
needs a key required on every path, and for the case replay of learned rules. No board, no decision
record, one person per local instance.

### kdpa-llc/peers — read for ideas

Read at `62cc7b2` (2026-11-09), 5 commits in the four weeks before, on a restarted main history;
quiet since. Licence: MIT.

**What it is.** A single-owner web app over a folder of Markdown or Org notes. A page or folder can
own a named agent, defined in .peers/ with a brief, memory and an advisory write scope, run as
Claude Code or Codex through T3 Code 0.1.7 run headless, each conversation a T3 thread. TypeScript
on node:sqlite and a plain-module web client, about 13,750 lines. Its tooling starts it in Apple's
container tool; `peers serve` runs in-process wherever Node and a `t3` binary exist, and other
container runtimes are neither supported nor tried.

**What it adds that none of the four has:**

- A per-note outcome for marks sent to an agent: when the run ends, the page snapshot taken at send
  is diffed against the page now, 'applied' when a hunk touches the marked lines, 'answered' when
  none does (src/vault/annotations.ts). The rule is by lines: a note with no line anchor counts as
  applied whenever the page changed. The batch goes to the agent that owns the page, else the
  nearest folder's, else the vault's (src/vault/bots.ts). Sending a batch of marks is already T3
  Code's inline review comments, and anchors kept across revisions are Paperclip's.
- A review gate that stops an agent definition's triggers when it gains enabled triggers or a write
  scope wider than its folder, or arrives from outside with them (src/vault/bots.ts).
- Line-level change bars against a stored copy of the version last seen; one seen state for the one
  owner (src/vault/files.ts).
- T3 Code pinned to a checked release (SHA256SUMS), with the RPC shapes it relies on kept as
  recorded test fixtures and a live check before release (docs/adr/0003-agents-on-embedded-t3.md).

**Nearest in the four:**

- Symphony: documents as keyed blocks that take comments; asks answered by a chat agent.
- T3 Code: inline review comments across files; files marked viewed that reopen as changed.
- Orkas: named agents global to the account.
- Paperclip: anchored document comments; hire approval.

**What taking it would mean.** Small dependency-free TypeScript modules to read and port. It drives
T3 Code over T3's internal WebSocket protocol, not its published MCP routes, which is why it pins
the release.

**Verdict: read for ideas.** For the planned fusion it is a working case of T3 Code run under
another product and kept current by a pin. It holds no tasks, decisions, cost, roles or several
people.

### zooid-ai/zooid — read for ideas

Read at `0b2637c` (2026-11-16) from a clone of its newest commit only; 4 commits in the four weeks
before by the GitHub API, three of them automated version bumps, and its maintainers' last change of
their own is from October. Licence: MIT; its web client is a separate repository, not read.

**What it is.** A TypeScript daemon (about 17,500 lines) that runs ACP coding agents (Claude Code,
Codex, opencode, pi) as Matrix users in rooms and threads beside people, one Docker or Podman
container per agent, declared in zooid.yaml. Any Matrix homeserver holds accounts, rooms and
messages; the daemon keeps small JSON files. Approvals and schema-checked questions are answered in
the thread. One agent's threads share one working folder, with no worktree, and can run at once. No
board, cost counting, memory or decision record.

**What it adds that none of the four has:**

- Matrix as the shared chat layer: each agent is an application-service user, so sign-in,
  federation, push and other clients come from a standard homeserver
  (packages/transport-matrix/src/transport.ts).
- Harness approvals, questions, tool calls, plans and turn ends carried as typed custom room events
  (dev.zooid.*) that any client can render or answer. Approval answers are matched on session and
  approval id with no sender or power-level check, and pending approvals live in memory.
- Each machine's agent roster published as a state event on one shared homeserver
  (packages/transport-matrix/src/workforce-publisher.ts). T3 Code already moves work and threads
  between machines by peer links; the difference is a shared server, which is a second backend.

**Nearest in the four:**

- Symphony: task threads with people and powers on its own board.
- T3 Code: runtime requests; peer links across machines.
- Orkas: a Commander group chat with named agents, for one person.
- Paperclip: agents reached from Slack, Teams, Discord and Telegram; sandboxes with egress rules.

**What taking it would mean.** An idea, not code: bridging the Symphony's task threads to a
homeserver so people and agents share rooms. The README's end-to-end encryption has no code behind
it, its microVM runtime is macOS-only, and its development homeserver allows open registration, so
any account that joins a room could answer an agent's prompts there.

**Verdict: read for ideas.** For the Matrix layer and its typed events.

### riba2534/happyclaw — read for ideas

Read at `2eabc31` (2026-12-02), about 478 commits in the four weeks before. Licence: MIT; two parts
adapted from another project are Apache-2.0.

**What it is.** A self-hosted multi-user workbench (Chinese docs and UI) that runs Claude Code on
the Claude Agent SDK per conversation, on the host or in Docker, with permissions bypassed.
TypeScript: one Hono server on SQLite, a React web app, and adapters for eight chat apps (Feishu,
Telegram, QQ, DingTalk, WeChat, WeCom, Discord, WhatsApp). Roles admin, member and guest; members
are forced into their own Docker container; quotas and usage per turn. Named agents with prompts,
skills, MCP servers and a model own workspaces; a session can have its own git worktree, shown in a
read-only diff panel. A team mode for chat groups, Feishu-only and off by default. About 376,000
lines by its sheet's count.

**What it adds that none of the four has:**

- A typed memory item per workspace: kind fact, decision, lesson or open loop; status active,
  proposed, conflicted, superseded or deleted; importance, confidence, validity and expiry; found by
  full-text search and sent to the agent as an index of titles plus the changes since the last turn
  (src/memory-store.ts). Writes by non-owners and automation are saved as proposed for the owner.
  Revisions as compare-and-set and propose-then-confirm are already in Orkas, Paperclip or the
  Symphony; the kinds, the status lifecycle, validity and the index-plus-changes recall are not.
- A mandate record on each delegated work item, fixed once made: strength, requester, matched team
  rules, settings version, writable (src/work-items.ts). A shape to take, not a guard: a
  non-writable worker loses only Edit, Write and NotebookEdit while Bash stays available under
  bypassed permissions, so read-only rests on the member's container and is absent in admin host
  mode.

**Nearest in the four:**

- Symphony: held words; dreams on a count; rules in RULES.md.
- T3 Code: guest links to one thread; a diff viewer.
- Orkas: MEMORY.md per agent; a reflection review that writes rules.
- Paperclip: an LLM Wiki with revisions and a decisions page; the Reflection Coach; hire approval;
  identity links per chat platform.

**What taking it would mean.** Shapes only: the memory item schema and recall protocol could become
PostgreSQL tables, and the mandate a column on a task. Claude Code is its only harness; two source
files pass 13,000 lines.

**Verdict: read for ideas.** For the typed memory item first and the mandate shape second. No task
board with dependencies and no decision record like the Symphony's.

### Podiom/Podiom — read for ideas

Read at `d16a37e` (2026-12-01), 37 commits in the four weeks before. Licence: MIT.

**What it is.** A single-user Go daemon on pure-Go SQLite with an embedded Svelte app, Capacitor
wrappers for iOS and Android and a Home Assistant add-on. It runs Claude Code and Codex through
their CLIs as named agents (a SOUL.md, a profile and a permission mode) across projects, with
schedules and goals. A goal belongs to one lead agent, reviewed on a cadence from durable state
rather than chat history; goal runs are forced to full access. Tokens without money; no diff view,
desktop app or worktrees, so sessions on one project share one checkout. The daemon updates itself
from releases cut on each green push. About 99,500 lines by its sheet's count.

**What it adds that none of the four has:**

- A goal's working memory as a typed, revisioned record (current state, active plan, items of kind
  milestone, decision, rejected, risk or artifact, with rationale and evidence) that the lead agent
  commits against a base revision at each review, with each feedback note from the person given a
  recorded disposition: incorporated, completed or superseded (internal/core/goal_memory.go).
  Paperclip's continuation summary and revisioned documents are close, but keep no typed decisions
  and rejected options per goal.
- Pinned feedback: only the person pins a note (at most 10 a goal), and it is injected in full into
  every run of the goal for its life (internal/core/goal_sessions.go).
- An estimate of a session's or goal's share of the provider's 5-hour and weekly plan windows,
  learned from its own token throughput against the provider's reported percentage moves
  (internal/tokenmeter/meter.go).
- Narrow: a question pauses the goal's reviews; an action item for work off the machine does not.

**Nearest in the four:**

- Symphony: dreams on a count; asks.
- T3 Code: a provider goal; subscription limits.
- Orkas: a project goal; a revision-guarded memory batch.
- Paperclip: goals; continuation summaries; tool-action approval and secret proposals; quota
  windows.

**What taking it would mean.** Formats: the goal memory record and the pinned-directive rules are
small and self-contained in its models and migrations. Any code would be a rewrite from Go and
SQLite.

**Verdict: read for ideas.** Its access requests, the reason its README was first noted, mostly
repeat Paperclip's approvals that carry out their action, and some kinds carry out nothing.

### earayu/Mingle — read for ideas

Read at `075a9f8` (2026-12-03), 401 commits in the four weeks before, its whole history since
2026-11-11. Licence: MIT; its harness library, a separate package it pins and patches, was not
checked.

**What it is.** A single-owner local app: TypeScript on Node 24 with node:sqlite, an HTTP API bound
to 127.0.0.1, a React console and a Go tray shell. Named agents, each with ROLE.md, MEMORY.md and a
home folder, run on a harness the person has through one library; its README lists fourteen
harnesses, four verified by its own spec. Agents join eight chat apps, GitHub and iMessage as bots.
A daily memory tidy-up runs when an agent is idle and has new activity. No sign-in, roles, board,
decision record, diff view or cost ledger. About 43,000 lines by its sheet's count.

**What it adds that none of the four has:**

- A watcher on any command: a check reminder runs a shell command the agent sets on a period, hashes
  its trimmed output and wakes the agent only on change, after three failures in a row, or at expiry
  (src/core/check.ts). T3 Code already wakes an agent on a linked pull request's changes without
  model turns; the generic command is what is new.
- Group 'hearing' pace: unaddressed messages reach the agent a stretch at a time, capped by a
  per-person engagement score that halves every two minutes and by token buckets per person and per
  group (src/core/hearing.ts).
- A long-lived front session that hands each long request to its own session (at most three) whose
  token may write only to that request's messages (src/core/lines.ts). Paperclip already makes each
  outside thread its own run with a run-bound token; the margin is the triaging front session and
  the write scope.
- Chat bots on WeChat, WeCom, Feishu, DingTalk and QQ, and Feishu document comments treated as a
  chat.

By its own spec, lines in threads, the hearing pace and document comments have run only against test
doubles, and among the Chinese apps only Feishu has run on a real tenant.

**Nearest in the four:**

- Symphony: one-way notices; roles, not named agents.
- T3 Code: pull request watch; provider drivers.
- Orkas: global named agents with memory and reflection; Feishu, WeCom and DingTalk as tools.
- Paperclip: agents in Slack, Discord, Telegram, Teams and iMessage; run-bound tokens; the
  Reflection Coach.

**What taking it would mean.** Ideas: check.ts and hearing.ts are small and portable by reading. By
its spec, anyone who can message an agent can in effect run commands on the owner's machine, and on
organisation platforms everyone is admitted by default.

**Verdict: read for ideas.** For the command watcher and the group hearing pace.

### vicotrbb/cubebot — read for ideas

Read at `d5ed314` (2026-12-02), 450 commits in the four weeks before. Licence: LICENSE is headed
Apache License, Version 2.0.

**What it is.** A self-hosted platform for persistent named agents. A Rust orchestrator (Axum, SQLx)
on PostgreSQL holds identity, about 100 tables and each agent's lifecycle; one Rust agent runtime
per agent runs its own loop against model APIs. It starts no Claude Code, Codex or other CLI, by an
accepted decision; a Claude Code runtime is only proposed in its research. Each agent lives in a KVM
guest (an in-house monitor) or a container, through the Docker socket or Kubernetes, running from
creation, idle or not. Agents carry revisioned instructions, grants, their own memory, skills,
routines, monthly and daily dollar budgets, and teams with an org chart; there are no projects.
Several people sign in with roles, OIDC and grants. A web console that installs as a PWA; no desktop
app and no repository diff view. Tasks with items and rounds, no kanban and no dependencies; usage
per agent and model, no total per task. About 173,000 lines by its sheet's count.

**What it adds that none of the four has:**

- A dream run as a bounded plan: an idle agent's one tool-free call returns memory changes with
  expected revisions (at most 150), at most one skill and a report, and yields to new work; each
  memory and skill revision carries the run's id and its before text
  (apps/agent/src/engine/dream.rs; migrations 0032 and 0033). The personality the same plan rewrites
  keeps no history, nothing waits for a person's approval, and the refusal of a plan that forgets
  everything counts only the 120 memories shown. milind-soni/openmausbot, also read in code,
  journals memory changes with undo.
- A self-review at the end of every turn that did work, recorded as a turn event
  (apps/agent/src/engine/turn.rs).
- Smaller: its own KVM monitor, one VM for an agent's whole life (apps/sandbox/src/kvm/); a daily
  dollar cap per agent beside the monthly one (dodaios/dodaios also keeps a daily budget per named
  agent).

**Nearest in the four:**

- Symphony: dream tasks on a count, landed by review; tokens and cost per task.
- T3 Code: none found.
- Orkas: background reflection over notes and learned skills.
- Paperclip: the Reflection Coach, applied on confirmation; per-agent budgets with a hard stop; runs
  in provider sandboxes, some of them VMs.

**What taking it would mean.** The dream plan's schema and run-tagged revision tables are a small
contract to copy. The stack is the Symphony's kind (Rust, SQLx, PostgreSQL), but its runtime
replaces the harnesses. Its pace makes a port drift.

**Verdict: read for ideas.** For the dream run with its revision ledger and the end-of-turn review.

### sh2001sh/kooyu — read for ideas

Read at `e33137b` (2026-11-22), 55 commits in the four weeks before; versions 1.0.0 and 1.0.1
shipped that day, after a rename from Kodo, with no commit since. Licence: MIT; bundled CSS tokens
keep Apache-2.0 and their trademark policy.

**What it is.** A single-user, local-first assistant over coding harnesses, with a mostly Chinese
interface. One Node host per machine on SQLite plus Markdown files (persona, rules, memory,
routing), a React workbench, an Electron app, native Android and iOS apps, and an optional relay
that needs an outside account service not in the repository. Twelve adapters by a count of its code
(its README says more than eleven): Claude Code through the Agent SDK, Codex through app-server,
five CLIs over ACP, others through their own clients. One named assistant delegates to harness
sessions in new worktrees under limits on time, tokens and budget; every harness's permission
prompts wait in one inbox; decision cards come only from that assistant. Goals with verifications,
no task board. Cost per turn is marked actual, estimate or unknown; budgets per project or binding
pause only supervised or delegated work. A per-file diff with staging by hunk and worktree merges.
About 119,000 lines by its sheet's count.

**What it adds that none of the four has:**

- An arena: one task on 2 or 3 harnesses, each in its own worktree, scored by diff stat and one
  check command's exit code for a person to pick (packages/host/src/delegation/arena.ts). The pick
  only marks a winner, and the person merges by hand. Scoring reads only uncommitted changes, so a
  harness that commits scores as no change, and the check runs on the host unsandboxed. The
  Symphony's A/B experiments and Paperclip's eval matrix compare across tasks, not one task in
  parallel.
- A shell check script that gates a scheduled or heartbeat run: output wakes the model or posts a
  notice, a quiet result costs no model call (packages/host/src/automations/check-script.ts,
  service.ts). earayu/Mingle, also read in code, wakes an agent when a command's output changes.

**Nearest in the four:**

- Symphony: decision cards and rules in git; cost per task; session health with no model call.
- T3 Code: chat, diffs, a usage dashboard, a phone app.
- Orkas: ACP sessions; model fallback.
- Paperclip: approve-and-remember trust rules enforced on the server; budgets; stalled-work
  recovery; answers from chat apps.

**What taking it would mean.** Ideas only. arena.ts and the heartbeat call into a 5,070-line session
service; check-script.ts is 96 lines. TypeScript and SQLite, with Chinese prompts. Rules in RULES.md
steer the prompt and are not enforced; for approvals from chat apps, which its README claims, no
code was found.

**Verdict: read for ideas.** For the arena and the script-gated run.

### agentprojectcontext/apx — read for ideas

Read at `ad966c42` (2026-12-02), 2,041 commits in the four weeks before. Licence: MIT; phone icons
under ISC; its README plans a separate Enterprise edition.

**What it is.** A self-hosted home for one person's agents. One Node daemon on SQLite serves a web
panel, an Electron app with a browser the agents drive, an Android app, a CLI and about 30 chat
channels. A front super-agent delegates to named agents, global or in a project's crew, each with
role, instructions, harness, model, tools, autonomy mode and memory. A task board with assignee,
reviewer and agent-proposed tasks awaiting acceptance; parent and child are its only links. Claude
Code and Codex run through their SDKs, about 17 built-in ACP CLIs over the protocol, with permission
requests sent to one policy (whether the person's own Claude Code allow rules pass a call first is
not confirmed). No worktree or container per run; tokens only, no money; a per-turn and whole-turn
diff. About 392,000 lines by its sheet's count.

**What it adds that none of the four has:**

- An Auto judge of its own: for a fixed set of tools and reasons, a helper model answers cards in
  the person's place; credentials, payment, acting in the person's name and writing outside their
  projects always keep their card; each decision is kept 90 days
  (apps/core/src/engine/action-judge.ts, auto-judge.ts). T3 Code's Auto already relays the
  harnesses' own reviewers; new is one judge that also covers ACP CLIs and APX's tools, with the
  exclusions and the log.
- Memory from evidence: notes captured only from the person's quoted words; a dream where the model
  names ids and code makes every edit; procedure notes written from successful tool steps with no
  model call (apps/core/src/engine/memory-job.ts, memory-dream.ts, memory-procedure.ts). On by
  default, but capture, dream and the daily review need a helper API model, which a setup on harness
  subscriptions alone lacks. milind-soni/openmausbot also makes dream facts quote the person.
- Smaller: a per-task stuck limit counting unattended runs and tokens against plan steps
  (apps/core/src/engine/breaker.ts); Orkas and Paperclip stop stalled work per run or by sweep.

**Nearest in the four:**

- Symphony: roles with a model each; dreams over closed tasks; auto-approved decision cards with a
  quoted basis.
- T3 Code: permission modes that relay the harnesses' reviewers.
- Orkas: the Commander and named agents.
- Paperclip: org chart and roles; permission requests; the Reflection Coach.

**What taking it would mean.** Ideas, and its small agent file format. TypeScript on SQLite for one
person, about 70 commits a day. Its Flows belong to one project; only a global agent serves a Flow
in any project.

**Verdict: read for ideas.** For the cross-harness judge and the memory pipeline.

### eduwxyz/tucano — read for ideas

Read at `db925d7` (2026-12-03), 416 commits in the four weeks before. Licence: Apache-2.0; its
maintainers offer a paid hosted tier on the same Docker image.

**What it is.** A desktop app (Electron, React, node:sqlite) where named agents talk in Slack-like
channels and DMs; the same core runs as a web server or Docker image for several people (owner,
admin, member). Its README calls it an open alternative to Grok Bot. Each agent has a role,
instructions, model, a grant per connector (none by default), per-action rules, an autonomy level
and a monthly token limit enforced during a turn; a built-in agent builds others by proposal cards.
Agents work across one workspace's projects; another workspace only copies them. Nine harness CLIs
by a count of its code (its README names eight), plus its own loop. Each reply is a fresh run with
the harness's shell, file and editor tools off; every action goes through Tucano's MCP gateway and
its own bash and file tools. Approvals are bound to a hash of the exact call. A computed board, no
tracker, no code diff view, no worktrees. Cost by work is tokens grouped by an issue key in the
text. The app sends feedback and surveys to its maintainers' site unless switched off. About 110,000
lines by its sheet's count.

**What it adds that none of the four has:**

- Memories extracted from conversation with the person's message ids as evidence, pending a person's
  approval by default, and a forgotten list that stops a fact being learned again
  (src/core/memory.ts). An agent's own saves land active by default.
- An outside-content guard: after a turn reads outside text, outbound actions ask a person even
  where rules allow them; a rule, not a model screen, on by default; a tool marked 'always allow'
  still runs (src/shared/actions.ts). agentes-chat/agentes-chat uses the same signal to mark what a
  run learns, not to hold actions.
- Flags that strip each harness CLI to a model runner behind one gateway (src/core/engines/), so
  Claude Code and Codex do not edit with their own tools.

**Nearest in the four:**

- Symphony: tokens per task; asks and decision cards; dreams.
- T3 Code: none found for grants.
- Orkas: named agents with memory and learned skills, without approval.
- Paperclip: a run-scoped tool gateway, approvals bound to argument hashes, tool risk levels, dollar
  budgets, skill proposals with diffs, a wiki maintainer.

**What taking it would mean.** Small pure modules (tool classifier, approval hash, action verdict)
to rewrite; the runner is 5,366 lines tied to SQLite and Electron. Portuguese identifiers; about 15
commits a day.

**Verdict: read for ideas.** For evidence-backed memory approval and the outside-content guard.

### atemaguer/supertag — read for ideas

Read at `2db5733a` (2026-12-03) from a shallow clone with partial history. LICENSE contains
Apache-2.0 text; NOTICE is present. A count from the code: 1,699 tracked files and 290,810 non-test
source lines, excluding reference/generated paths from the line count.

**What it is.** Separate control-plane, API and worker-host services use SQLite or PostgreSQL and
protobuf/gRPC. Tags hold instructions, permitted actions, harness and memory settings. Personal-Tag
users can change working settings but cannot freely expand authority. Entities and host credentials
require setup; broad default activation is unconfirmed.

**What it adds that none of the four has:**

- With Tags and hosts configured, the protocol distinguishes persistent Tag revisions, attempt
  authority and enrolled worker identity. Paperclip already has run-bound authority tickets; this is
  a different schema and service boundary. (configured protocol:
  `core/crates/api/src/authorize.rs`).
- Configured native memory partitions by Tag, harness and audience; optional artifact volumes hold
  immutable manifests whose heads advance by revision comparison. (optional configured volume:
  `core/crates/control-plane/src/native_memory.rs`).

**Nearest in the four:**

- Symphony: workflow fences and task ownership.
- T3 Code: multiple harness drivers and thread execution.
- Orkas: persistent agents and per-agent memory.
- Paperclip: named agents, runtime approvals, per-run authority tickets and distributed runners.

**What taking it would mean.** Rust does not make extraction direct: SQLx, protobuf, enrollment and
distributed stores are coupled. The authority and memory-head contracts are the useful comparison
units.

**Verdict: read for ideas.** This project received 3/3 votes as a rival for one part and 0/3 as an
addition to the four together. 3 of the three judgments on the first question and 0 on the second
were marked borderline. Persistent-agent authority and remote workers can be examined in source.
Operational defaults, cost and containment remain unmeasured. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### huacnlee/noop — read for ideas

Read at `cba4c57d23c00f8052fec1770654753f525c6bd0` (2026-12-03); a shallow clone of the pinned
source. LICENSE states MIT. Counts from code: 356 tracked files; 27,267 source lines, excluding
tests/specs, fixtures, vendor/third-party paths, dependencies, reference repositories,
build/generated output, benchmarks, protobuf bindings and lock files; unrecognized generated copies
may remain. Blank lines and comments are included.

**What it is.** Autonomy defaults to onboarding; graduation needs a human decision. a personal Bun
agent fleet with Markdown tasks and decisions, headless harnesses and a Cloudflare hub. Claude
defaults to bypassPermissions; Codex uses workspace-write with network and no approval prompts. No
model or fleet was run. Human organization roles, reliable synchronization and complete task billing
were not established. Prompt instructions about sensitive choices are not an execution sandbox.

**What it adds that none of the four has:** - Record shadow agreement with the person’s later
normalized choice as evidence for a human autonomy decision; runs by default (`src/decisions.ts`). -
Require onboarding approval for other self-generated work, preserving owner/approved/decision,
configured read-only/auto-routine, idle and evolve/triage-inbound/daily-report/learn exceptions;
graduation remains a human decision; runs by default (`src/autonomy.ts`).

**Nearest in the four:** Symphony: durable decision cards and personal queues. T3 Code: workflow
questions. Orkas: persistent memory. Paperclip: decision training and queues.

**What taking it would mean.** The Markdown record and autonomy state machine could be ported. The
whole fleet adds Bun conventions and a Cloudflare backend.

**Verdict: read for ideas**: Read shadow-score records and explicit autonomy graduation; reliable
autonomous decisions or improved accuracy were not demonstrated. Nothing was run.

### swk-tools/threebot — read for ideas

Read at `96742f75` (2026-12-03) from a shallow clone with partial history. LICENSE states MIT;
NOTICE lists third-party notices. A count from the code: 550 tracked files and 49,781 non-test
source lines, excluding reference/generated paths from the line count.

**What it is.** Named bots retain native T3 projects and threads while a companion keeps SQLite
project/room data and file memory. Harness execution and approvals remain T3’s. Memory tidy is
optional and writes a T3 scheduled task. Personal login is not team tenancy.

**What it adds that none of the four has:**

- For configured bots, the narrow difference is a companion boundary over unmodified T3 plus bounded
  Markdown snapshots and revision hashes that reject stale memory-tab saves; routines and tiered
  memory already have counterparts. (configured snapshots: `server/memory.mts`).
- Optional tidy runs use a dedicated conversation through T3’s scheduler; relayed-consent
  instructions are a prompt convention, not an authority check. (`server/memory-tidy.mts`).

**Nearest in the four:**

- Symphony: repository memory guard and task-triggered dreams.
- T3 Code: native threads, harness permissions and scheduled tasks.
- Orkas: tiered agent/project memory and reflection.
- Paperclip: agent personal files, named agents and scheduled routines.

**What taking it would mean.** The snapshot/revision scheme is small TypeScript; wholesale use adds
a second backend and a T3 API compatibility obligation.

**Verdict: read for ideas**: Read the companion and memory snapshot design; it does not replace team
governance or the one-backend model. Nothing was run.

## Known from the README

The 112 projects of this family known from repository facts and their README only. A verdict here is
a lead, never a finding, and what a row says a project does is what its README says.

### Worth a look or a watch

| Repository | Licence, language, stars, activity dates | What its README says it does | What it might add | Verdict |
|---|---|---|---|---|
| github/squad | MIT; TypeScript; 3,462 stars; pushed 2026-11-30 | Human-led agent teams kept in the repository and used through Copilot and other clients. | Its README says one committed team folder is read by seven clients, Claude Code and Codex among them, so the same named team works whichever harness opens the project. | **README worth a look**: one committed team definition that several harnesses read; per repository, so not across projects |
| rowboatlabs/rowboat | Apache-2.0; TypeScript; 18,340 stars; pushed 2026-12-02 | A desktop assistant with a Markdown knowledge graph and team Spaces where people and agents work together, on a Postgres server. | Its README says any agent (Claude Code among them) joins a Space through MCP and OAuth with a member seat of its own, under privacy rules for a personal agent in a shared space. | **README worth a look**: an agent joining a shared space as a member for several people; its server contract is v0 |
| gmpetrov/brigade | MIT; TypeScript; 61 stars; pushed 2026-12-02 | A self-hosted team of named teammates, each the real Claude Code or Codex signed in with the member's account, on PostgreSQL. | Its README says each teammate's writes to each app are set read-only, read-write or wait-for-yes and land in one 'Needs you' list. | **README worth a look**: per-teammate, per-app approval policy feeding one queue of decisions |
| yetone/cumora | MIT; TypeScript; 4,256 stars; pushed 2026-11-30 | A team chat where agents with personas and memory are participants beside people, on cloud pods or a person's own Claude Code or Codex. | Its README says an agent reply written before newer messages arrived is held and the agent decides again with them, and every model call lands in one cost ledger. | **README worth a look**: holding stale agent replies in a chat several people and agents share |
| harnessmd/munder-difflin | MIT (bundled pixel art under its own licence); JavaScript; 10,315 stars; pushed 2026-12-02 | A desktop app where named agents with roles run the person's own coding CLIs, among twelve. | Its README says agents message each other through a local git repository of plain files that only the app commits, with a circuit breaker per agent for loops and spend. | **README worth a look**: agent messages, board and memory as plain files committed by one writer |
| redplanethq/core | AGPL-3.0 (LICENSE file headed 'Core License', then the GNU AGPL v3 text); TypeScript; 2,034 stars; pushed 2026-11-27 | An always-on personal AI the person names, which plans tasks and runs them as Claude Code or Codex sessions. | Its README says a checkbox line on a daily page becomes a planned Claude Code or Codex session ending in a pull request, with decisions loaded from a knowledge graph. | **README worth a look**: a daily page as the intake of a named agent's coding work across projects |
| mtarcure/claude-vibe-squad | MIT; Python; 227 stars; pushed 2026-10-28 | One coordinator that routes each Markdown task to one of 71 Markdown specialists, each bound to a model and run as a fresh native CLI in its own git worktree. | Its README describes a task file that declares the files a worker may change, checked when its commit is integrated, and a role-to-model map naming a backup and a reviewer of another model family for each specialist. | **README worth a look**: for agents by role on several harnesses, the Symphony has a model per role and an independent reviewer, but none of the four records a write scope enforced at integration or a reviewer of another model family per role |
| 1broseidon/hotline | MIT or Apache-2.0 (README; LICENSE-MIT); Rust; 18 stars; pushed 2026-12-03 | A self-hosted Rust and Tauri chat room of named agent teammates, each with a project folder, mixing its own agent with Claude Code, Codex, opencode or any ACP agent on desktop, phone and a headless server. | Its README describes linked desks: a laptop and a server whose teammates share one room, each under its own machine's grants, and an optional Linux desktop container per teammate. | **README worth a look**: for named agents on a desktop and on cloud infrastructure at once, its README describes two instances joined as peers into one room; Paperclip runs work on SSH hosts and sandboxes but stays one server, and none of the four joins two instances |
| AFK-surf/Comma | AGPL-3.0-only (contributions under a CLA); Elixir; 797 stars; pushed 2026-12-02 | A self-hostable Elixir personal agent whose tasks are worked in a cloud environment and shown on a board with Needs Review, with Codex, Claude Code, Pi or Kimi as workers on a connected Mac. | Its README describes Loops, small programs the agent writes that watch an inbox, a repository or a feed and wake it only when needed, and hand-off of a running task from the cloud to the person's computer. | **README worth a look**: for running agents on cloud infrastructure at low cost, its README describes watchers that cost no model tokens while quiet, where Paperclip's standing checks run the agent on each wake; it is a personal agent for errands more than a factory of coding agents |
| andrewyng/openworker | MIT; Python; 19,791 stars; pushed 2026-12-02 | A desktop app for everyday work with specialist coworkers, approvals, an audit trail and optional sandboxing, with a Rust and TypeScript harness SDK. | Its README describes approvals that move from one-off answers to standing rules and then allowlist entries, and a reviewer model with a circuit breaker. | **README worth a look**: for the queue of decisions, its README describes repeated approvals turned into a visible, revocable rule; Orkas allows once or a category per task, Paperclip approves all or by card, and the Symphony's triage approves cards with a quoted basis, and none of them turns answers into rules |
| AtomicBot-ai/atomic-agent | MIT; TypeScript; 3,616 stars; pushed 2026-12-02 | A local desktop and terminal agent whose Fusion mode has one model plan and a pool of workers execute in their own worktrees, with memory of lessons and procedures. | Its README describes one spend and time cap over a delegated fan-out (planner and workers together) that stops new workers when reached, with each worker's cost shown. | **README worth a look**: for cost per task, its README describes a cap over one fan-out of work, where Paperclip budgets by company, agent or project and T3 Code and Paperclip give a session goal a token budget; it is its own harness and uses Claude Code or Codex only as model providers |
| BranchWork-HQ/Chompyy | MIT; TypeScript; 19 stars; pushed 2026-12-02 | A Mac menu-bar app and CLI that runs approved task cards with Claude Code in their own worktrees on unused plan quota and reports only the tests a card broke. | Its README describes rules distilled at night from the person's Keep, Undo and ratings into an editable taste.md, each needing evidence from more than one session and the person's yes before use. | **README worth a look**: for rules and lessons learned from past work, its README describes learning from the person's own accept and undo signals with an evidence threshold; Orkas reviews agents with no person approving and Paperclip's coach proposes from agents' issues |
| jaylfc/taos | AGPL-3.0; Python; 617 stars; pushed 2026-12-02 | A self-hosted agent platform on a person's own machines with a web desktop, agent memory, group chat across 17 frameworks, a kanban board and a decisions inbox. | Its README describes opt-in "Provable Memory": each extracted fact is checked against source spans of an append-only archive and unsupported facts are demoted at recall, not deleted (in its separate jaylfc/taosmd library). | **README worth a look**: for the memory layer, none of the four checks a stored fact against its source (Orkas scans writes for injection); its scoped identities for outside agents are mostly Paperclip's join requests, and it calls itself beta |
| langchain-samples/persistent-agent | MIT; Python; 197 stars; pushed 2026-11-30 | A sample Slack bot on LangSmith Managed Deep Agents shared by a team, with memory, goals, schedules and app logins kept per person. | Its README describes memory kept per person inside one shared agent and never loaded in a shared channel, next to a nightly "dreaming" job that consolidates it. | **README worth a look**: for several people sharing one agent with memory, the four keep memory per user, project or agent, but this README states when one person's memory is withheld in shared threads; it is a sample that needs a paid LangSmith workspace |
| mattabate/life-distributable | MIT; Go; 488 stars; pushed 2026-12-02 | A self-hosted team of long-running Claude Code sessions with roles on an always-on hub, reached from iPhone, desktop and web apps, where agents raise cards a person approves. | Its ADDENDA.md and ops/schedule.json show an upstream log turned into one decision card per entry, pinned to a commit checked to be on upstream main, raised by a job limited to four commands. | **README worth a look**: for following an upstream, the layer in front of the merge is visible without its code, and the merge itself is mostly a plain git merge (339 of 343 entries); the Symphony already imports upstream weekly and reads Consumer-Note trailers |
| siddsachar/row-bot | Apache-2.0; Python; 1,701 stars; pushed 2026-11-29 | A local-first desktop assistant (also a single-owner Docker server) with a knowledge-graph memory, goals, delegated agents, approvals, workflows and code folders. | Its README describes a drafted lesson, way of working or skill fix tested offline in quiet hours on past work it has not seen, and offered only if it does better, with undo. | **README worth a look**: for lessons and dreaming, the Symphony already tests brief lines and models on a trial arm of new tasks; what differs is offline replay on held-out past work; it is a single-owner assistant with no board or harness support |
| smixs/iva-agent | MIT; TypeScript; 317 stars; pushed 2026-12-02 | A self-hosted Telegram assistant for one person that logs every message verbatim in a Markdown vault and rolls it up nightly into cards, with decision cards and token accounting. | Its README describes raw daily logs rolled up nightly day to week to month to year into schema-checked cards that rewrite changed facts, with decision cards keeping dated older versions. | **README worth a look**: for episodes and dreaming, Paperclip's memory skill only tells an agent to keep daily notes and Orkas rewrites notes every 14 hours, with no rollup by period; it serves one person, so one idea |
| spinabot/brigade | MIT; TypeScript; 11,393 stars; pushed 2026-12-01 | A self-hosted crew of isolated agents on an org chart with shared long-term memory, channels, cron, task graphs and a human-gated self-improvement loop. | Its README describes memory facts tagged by origin behind a write gate, so an untrusted source cannot overwrite identity, preferences or corrections, with decay on three tiers, and agent-to-agent policy derived from the org chart. | **README worth a look**: for the memory layer and per-agent permissions, Paperclip sets agent-to-agent switches by hand and none of the four gates memory writes by origin; a single-owner Node server would be a second backend |
| a2aproject/a2a-serve | Apache-2.0; Go; 11 stars; pushed 2026-12-01 | A Go program that turns opencode, Claude Code, Copilot CLI, Antigravity CLI or any ACP agent into a sandboxed A2A agent that people, chat apps and other agents can call. | Its README describes recipes that bundle instructions, skills, MCP servers and schedules into a named agent shared with a team over Tailscale, a relay or a public URL. | **README worth a look**: for named agents with their own instructions used by several people and by other systems, none of the four speaks A2A; pre-1.0 |
| agentconnect-md/agentconnect | Apache-2.0; TypeScript; 1,565 stars; pushed 2026-12-03 | A platform that brings Claude Code, Codex, Grok Build, Pi or any ACP agent into Slack, Teams, Discord, Telegram, Lark and others, and into GitHub, GitLab, Linear and e-mail. | Its README describes agents with roles that live in a team's own chat and tracker threads, start from a message, issue, pull request, webhook or schedule, and are each reachable as an AHP host. | **README worth a look**: for named agents by role used by several people, Paperclip reaches chat through plugins but keeps work on its own board; this keeps it in the team's existing tracker |
| affaan-m/ECC | MIT; JavaScript; 315,361 stars; pushed 2026-12-01 | A large distribution of agents, skills, hooks, rules and memory for Claude Code, Codex, OpenCode, Cursor and other harnesses, installed by profile. | Its README describes confidence-scored "instincts" per project, observed through hooks and injected at session start, that a command clusters into skills, commands or agents. | **README worth a look**: for lessons, Orkas learns skills per agent with no confidence score or project scope; it works through each harness's hooks, not as an orchestrator |
| awebai/aweb | MIT (a hosted service is also offered); Python; 131 stars; pushed 2026-12-03 | Communication for agents: stable identities, durable mail and chat and wake-up events across sessions, runtimes and machines, through a CLI, an HTTP API or MCP tools. | Its README describes an agent identity signed by a key the agent holds that survives machine changes, and federation between separately run servers. | **README worth a look**: for named agents across projects and machines, Paperclip's wake rules and e-mail stay inside one server; federation runs against one backend, so only the signed identity is an idea to take |
| matty-v/kyber | Apache-2.0; Go; 4 stars; pushed 2026-12-02 | A fleet of long-lived agents on Kubernetes, each in a pod that keeps its whole filesystem across restarts and preemption, with Claude Code and Codex signed in by subscription. | Its README describes one machine type, disk and memory per agent, GCP VMs provisioned per agent (preemptible included) and signed messages between agents. | **README worth a look**: for named agents on cloud infrastructure on subscriptions, komputer-ai/komputer-ai (read in code) keeps a workspace volume per agent but runs only the Claude Agent SDK on an API key or Bedrock; none of the four provisions a VM per agent |
| livshitz/shraga | MIT; TypeScript; 7 stars; pushed 2026-12-01 | A self-hostable harness that joins a team as a "non human employee" with its own machine, keys and identity, on Claude Code with a seam for other engines. | Its README describes one instance for a team where each person has their own sessions, tools and permissions, and requests run on the requester's own Claude subscription. | **README worth a look**: for several people sharing one named agent, Paperclip and nuphos/nuphos (read in code) run an agent on its own or its owner's credentials; switching to the requester's subscription is not in them |
| wxkingstar/CoreMan | MIT; Python; 6 stars; pushed 2026-12-03 | A self-hosted platform (Chinese README) that turns Claude Code, Codex, OpenCode or Antigravity into "AI employees" in Feishu/Lark and WeCom chats, on machines and system users an administrator picks. | Its README describes agents acting on chat or business systems under the asking person's own identity, with a confirmation card before writes, and a dispatcher that records requests as tasks. | **README worth a look**: for several people sharing named agents with permissions, Paperclip's agents act on their own credentials; acting as the person who asks is not in the four |
| OpenBMB/StaffDeck | Apache-2.0; TypeScript; 2,378 stars; pushed 2026-12-02 | An enterprise platform from OpenBMB, ModelBest and THUNLP for "digital employees" with positions, capability profiles, work records and permission isolation, with a desktop app. | Its README describes procedures generated from text and run as versioned state machines per named employee, and retrieval that walks a document's chapters and pages with citations. | **README worth a look**: for pipelines and navigating documents, Orkas has workflow steps per agent but none of the four runs a versioned state-machine procedure; not built for coding agents, and Claude Code or Codex support is not confirmed |
| openabdev/openab | MIT; Rust; 860 stars; pushed 2026-11-30 | An agent broker in Rust that bridges Discord, Slack, Telegram, LINE, Feishu, Google Chat and others to ACP coding CLIs (Claude Code, Codex, Gemini, Copilot, Cursor, OpenCode, Kimi, Pi). | Its README describes one Rust process speaking ACP to many coding CLIs, with chat-app adapters in the same process. | **README worth a look**: for several harnesses from a Rust server, the Symphony launches Claude Code, Codex or Pi with fixed flags; an ACP client in Rust for many CLIs is the part to read, while its chat bridging is Paperclip's |
| ahmadrosid/nakama | MIT (LICENSE); not confirmed; 873 stars; pushed 2026-12-03 | An agent platform for a team: a chat dashboard in front of agents, each with its own prompt files, tools, skills, memory, identity and permissions, also reached from Telegram, WhatsApp, Discord and Slack. One server holds many organisations with invites and roles; it runs as one Docker container or as managed hosting. | Its README describes several people and organisations on one instance, named agents shared across a team, and a desktop app for macOS. | **README worth a look**: for several people on one instance and named agents with their own instructions and permissions; it is a general assistant platform, not built for coding agents, and Paperclip already has several people and per-agent permissions, so its README and ARCHITECTURE.md would show whether its team model differs |
| casama-ai/casama | AGPL-3.0; Dart; 5 stars; pushed 2026-12-03 | An agent platform where each bot runs on its own sandboxed Linux computer (gVisor, with a browser, shell and files the person can watch or take over). Bots keep memory, run on schedules and triggers, connect to 63 apps, and stop at approval checkpoints before sending, spending or destructive commands. | Its README describes named bots, each with its own isolated computer and permissions, approval checkpoints, self-hosting or a hosted cloud, and apps for phone, desktop and watch. | **README worth a look**: for named agents with their own permissions on cloud infrastructure and approvals before risky actions; it is a general assistant platform, not an orchestrator of coding agents, and Paperclip already sends runs to provider sandboxes and parks approvals, so its README would show whether the per-bot computer and checkpoints differ |
| renjiegod/godbot | MIT (LICENSE); Go and JavaScript (inferred from go.mod and package.json; API refused); 71 stars; pushed 2026-12-01 | A workbench plugin for DeepSeek Harness that runs several coding agents as named Bots, with a work board where a person accepts evidence or asks for changes. | Its README describes named Bots, each with its own working folder, model, permissions, skills and MCP, on Claude Code, Codex, Antigravity or DeepSeek Harness agents, chatted with alone or in a group, given work from a board with acceptance criteria and reviewed by evidence on the card, plus recurring work, workflows that branch on review and an Android client. | **README worth a look**: for named agents with their own instructions and permissions across harnesses, and evidence a person accepts on a board card; it installs as a DeepSeek Harness plugin, as fei-craft/ds-bot (read in code) does, so a reading would start from what it does differently |
| hermeshai/hermesh | Apache-2.0; Rust; 73 stars; pushed 2026-12-03 | A personal assistant in Rust that runs on a person's own computers and orchestrates the coding agents installed there, across Macs, Windows PCs and Linux machines. A workbench window runs every agent on one computer, with usage and quota. | Its README describes one always-on agent, named Her, that starts Claude Code, Codex and other agents on several machines over an encrypted mesh, answers their questions, sends failed checks back for a fix and asks the person only for decisions, with each task a card holding its whole record and an iPhone app. | **README worth a look**: for a queue of decisions and named agents working across machines; its README describes one agent that answers coding agents' questions on several machines and asks the person only for decisions, which agentprojectcontext/apx, read in code, does in part with its Auto judge; it has no board and no several-person model |
| clairun/clai | LICENSE: MIT; Rust; 9 stars; pushed 2026-12-02 | a local desktop app organises conversations into workspaces, with a main agent delegating to helpers. A Fleet view supervises scheduled and blocked workspaces; agents use API models or local CLIs. | Its README describes reusable named agents with prompts, skills, MCP servers and execution policies, including file grants, shell modes and network allowlists. This could inform agent permissions across workspaces. | **README worth a look**: reusable named agents with individual permissions bear on the owner’s cross-project roles; Orkas already covers named specialists. |
| wey-gu/ducter | LICENSE: Apache-2.0; TypeScript; 113 stars; pushed 2026-12-03 | a personal agent on a Mac or Linux server dispatches work to existing coding harnesses and reports how it checked results. Mac, phone and messaging clients share memory independent of the model. | Its README describes a named partner that proposes an answer to a pending question; reversible answers proceed after half an hour without reply. This could inform decision defaults and memory across harnesses. | **README worth a look**: decision defaults and a named partner with memory bear on the owner’s needs; it is a personal assistant rather than a team system. |
| egoist/lorca | GPL-3.0; Rust; 391 stars; pushed 2026-12-02 | A Rust CLI, desktop and phone app where a person creates bots, talks to them alone or in a group, and bots hand work to each other. | Its README describes bots bound to any paired machine and driven from a phone, with provider credentials kept encrypted for the account across devices. | **watch**: it aims at named bots in the Grok Bot form the owner named, but its README does not say what a bot holds (instructions, permissions, projects) and it runs its own agent loop, not Claude Code or Codex |
| evoelsewhere/evo-harness | Apache-2.0; Rust; 17 stars; pushed 2026-12-01 | A Tauri desktop agent workbench with named teammates ("Mates") that have a role, model, memory and granted apps, working in channels with a lead. | Its README describes a retro when a team finishes a job, storing one lesson per mate as that mate's learned skill, with undo. | **watch**: for named agents and lessons, Orkas already keeps learned skills per agent and a background review, so the retro after a team job is a small variant; it is a preview |
| fayazara/coworkers | MIT; TypeScript; 490 stars; pushed 2026-11-30 | Named bots on Cloudflare, one Durable Object per bot with its own SQLite, computer, browser, memory, rules and routines. | Its README describes all of one named bot's state in one Cloudflare Durable Object; its per-bot action rules and spend are already in the four. | **watch**: for named agents on cloud infrastructure, per-agent rules and spend are in Orkas and Paperclip; what remains is a layout that would be a second backend beside a Rust and PostgreSQL server, and it runs its own loop and calls itself experimental |
| w01fb0ss/PiBot | Apache-2.0; TypeScript; 806 stars; pushed 2026-12-02 | A desktop app on the pi agent kernel where named bots with role, model, skills, permissions and memory work in chosen folders, with Claude Code, Codex, Cursor, OpenCode and Antigravity joining as bots. | Its README describes a plan the person confirms before a group runs it, and changes in a working folder restorable from checkpoints on macOS. | **watch**: for named agents with permissions on several harnesses in a desktop app, where Orkas already routes group chats to Claude Code, Codex, Cursor and Antigravity agents; what it adds is small and it is a first beta (v0.1.2) |
| seira-bot/seira | Apache-2.0; TypeScript; 91 stars; pushed 2026-12-03 | A desktop chat app for Windows and Linux that runs more than 20 agent programs (Claude Code, Codex, Gemini, Cursor, Copilot and others) as named bots with their own instructions, model and folder. | Its README describes a Chief of Staff bot that adds specialists and sets up teams, and one harness server on the local machine that owns every agent process. | **watch**: for named bots on many harnesses in a desktop app, Orkas and fei-craft/ds-bot (read in code, a Main Bot that creates bots over about 25 CLIs) already stand there; it is in early development |
| AMD-AGI/PrimusClaw | MIT (LICENSE; GitHub reports NOASSERTION); TypeScript; 8 stars; pushed 2026-12-02 | A platform published by AMD for agent sessions in per-session sandbox pods, a personal chat assistant per person with Microsoft Teams first, and a connector to Claude Code, Codex or Cursor sessions on a developer's machine. | Its README describes a standing assistant per person in a cluster that drives harness sessions on the person's own machine over outbound HTTPS. | **watch**: for running on cloud infrastructure, Paperclip runs harnesses on SSH hosts and sandboxes; driving a person's local sessions from a cluster is different, but it is pre-1.0 |
| witwave-ai/witwave | Apache-2.0; Python; 2 stars; pushed 2026-10-14 | A Kubernetes operator, Helm charts and CLI for named agents on A2A, each a harness container with backends for the Claude Agent SDK, OpenAI, Codex and Gemini. | Its README describes persistent identity, memory and schedules per named agent and shared Workspaces (volumes, scoped secrets) that several agents bind to. | **watch**: for named agents on a cluster choosing between several harness backends, which komputer-ai/komputer-ai (read in code) does with Claude only; pushes are sparse (last on 2026-10-14) |
| hacklyc/myagents | AGPL-3.0; TypeScript; 611 stars; pushed 2026-12-02 | The README describes a desktop workbench where each agent has its own workspace, runtime, tools and schedule. Invited collaborators' agents register identities and claim issues in a shared Space, then execute on their own machines. | The README describes shared issues, goals, skills and tools while each collaborator's agents execute locally. Space membership alone gives no access to another person's AgentNet devices. The service source, self-hosting and enforcement of these boundaries remain unverified. | **watch**: the README describes collaborators whose agents claim shared issues and execute locally. The service's source, self-hosting and enforcement of identity remain open. |

### Skipped

| Repository | Licence, language, stars, activity dates | What its README says it does | Why it is skipped |
|---|---|---|---|
| hkuds/nanobot | MIT; Python; 50,492 stars; pushed 2026-12-02 | A lightweight self-hosted personal agent in Python with web, terminal and many chat apps. | its Dream pass adds nothing to the memory need that Orkas's and Paperclip's reflection lack, and it runs model APIs, not named Claude Code or Codex agents |
| zhayujie/cowagent | MIT; Python; 48,173 stars; pushed 2026-12-02 | A personal agent with a multi-agent team, a knowledge wiki and many chat channels. | tiered memory and nightly review are already in Orkas and Paperclip, and its agents run on model APIs, not coding harnesses |
| agentscope-ai/qwenpaw | Apache-2.0; Python; 38,404 stars; pushed 2026-12-02 | A personal assistant run locally or in the cloud, with sub-agents, ACP and many channels. | agents with their own memory and skills on model APIs add nothing Orkas lacks; its memory library belongs to the memory family |
| zeroclaw-labs/zeroclaw | Apache-2.0; Rust; 33,669 stars; pushed 2026-12-02 | A Rust agent runtime in one binary with many providers and channels. | adds nothing to pipelines that T3 Code's durable runs and Paperclip's approvals lack; one agent on model APIs |
| agentlas-ai/agentlas-os | Apache-2.0; Python; 1,408 stars; pushed 2026-11-28 | Runtime packs and a desktop app that recruit specialist agents per goal on top of Claude Code, Codex, Cursor or Antigravity. | memory write authority, an evidence gate and a hub of specialists are already in Orkas and the Symphony; its README carries hidden install instructions for coding agents (not followed) |
| teydra/openautark | Apache-2.0; TypeScript; 44 stars; pushed 2026-12-02 | A desktop app running a small company of agents on one PC with a manager agent. | a manager hiring specialists and runtime capability limits are already in Paperclip and Orkas |
| microclaw/microclaw | MIT; Rust; 759 stars; pushed 2026-12-02 | A self-hosted Rust agent server for chat channels and an embeddable engine crate. | adds nothing to cost per task beyond Paperclip, and has no named coding agents |
| marlburrow/hivekeep | MIT; TypeScript; 87 stars; pushed 2026-12-02 | A self-hosted platform of persistent agents in one container with one SQLite file, reached from chat apps. | roles, permissions and cost per agent are in Paperclip, and its agents run on one model key, not coding harnesses |
| hivementality-ai/hivemind | AGPL-3.0; Ruby; 91 stars; pushed 2026-11-12 | A self-hosted platform where agents live in persistent workspaces with team chat and many tools. | named agents on coding CLIs and a team chat with mentions are already in Paperclip and Orkas |
| composiohq/trustclaw | MIT; TypeScript; 925 stars; pushed 2026-11-17 | A personal assistant on Next.js and Telegram with many integrations, deployed to a hosting service. | one assistant per user whose tool layer is a hosted service; adds nothing to the named-agent needs |
| nullclaw/nullclaw | MIT; Zig; 8,246 stars; pushed 2026-10-08 | A small static Zig binary for an autonomous assistant with many providers and channels. | one small assistant runtime on model APIs; adds nothing to named agents, harnesses or several people |
| agent0ai/agent-zero | MIT; Python; 20,041 stars; pushed 2026-12-01 | A general agent with its own sandboxed Linux workspace in Docker. | one general agent in a container; adds nothing to named agents, a board or several people |
| leon-ai/leon | MIT; TypeScript; 17,748 stars; pushed 2026-11-30 | A personal assistant whose 2.0 version is still a preview. | an everyday assistant, not coding agents |
| netease-youdao/lobsterai | MIT; TypeScript; 6,235 stars; pushed 2026-12-02 | A desktop agent that works on local files, documents and the browser, reached from many chat apps. | named agents with access modes in a desktop app are already in Orkas; it runs its own bundled harness |
| astrbotdevs/astrbot | AGPL-3.0; Python; 47,857 stars; pushed 2026-12-02 | A chatbot platform for instant-messaging apps with a sandbox and plugins. | chat bots in messaging apps, not coding agents, a board or decisions |
| langbot-app/langbot | Apache-2.0; Python; 19,325 stars; pushed 2026-12-02 | A platform for customer-facing bots on many chat apps. | customer-facing bots, not named agents doing project work |
| hail-hq/hail | AGPL-3.0-or-later; Python; 34 stars; pushed 2026-12-02 | A phone number and an e-mail inbox for an agent, with the voice pipeline. | a telephony and e-mail channel, no need the owner named |
| pymc-labs/daimon | MIT; Python; 27 stars; pushed 2026-12-02 | A data science agent that joins Discord, Slack or Teams. | a single-purpose data science bot |
| elizaos/eliza | MIT; Java; 19,945 stars; pushed 2026-12-02 | A repository that now holds specifications for its next version, not a running product. | a specification workspace for a next version; nothing to read for named agents today |
| juniorxcoder/hermes-virtual-office | MIT; TypeScript; 181 stars; pushed 2026-10-09 | A 3D office and Kanban panel over one Hermes Agent install, with agent meetings, an approval queue, task evidence and a token and cost panel. | for the decision queue and the board it shows only what Hermes Agent already keeps, and its meeting "decisions" are a model's summary of agents' chat, not decisions a person rules on |
| netmindai-open/narranexus | Apache-2.0; Python; 90 stars; pushed 2026-11-30 | A cloud, desktop or self-run platform for long-lived agents on its own model runtime, with storyline memory that marks overturned facts invalid and scoped sharing between agents. | for the memory layer its ideas are claimed by 23blocks-os/ai-maestro for Claude Code and Codex agents and shown in code by murray17/rovai-ai's scopes, and its agents run on a model API key, not coding harnesses |
| smfworks/hermes-ai-team | MIT; Python; 84 stars; pushed 2026-10-04 | A written guide with templates, checklists and a few scripts for turning one Hermes Agent install into a team of named profiles with a vault, nightly research and a kanban. | for dreaming it is a guide, not software; its nightly research is a cron prompt that files one note, which Orkas's automations and background reflection already do, and every step needs nousresearch/hermes-agent |
| 100yenadmin/hermes-teammates | MIT; Python; 212 stars; pushed 2026-12-01 | A Hermes Agent plugin that gives one agent a roster of named subagents, a run ledger and a Kanban lane whose cards wait in Review. | named agents with their own instructions and tools are already in Orkas (agent files) and Paperclip (per-agent permissions), and it works only inside Hermes Agent, not across harnesses |
| adelphidata/borg | MIT; Rust; 10 stars; pushed 2026-12-01 | A personal assistant daemon with desktop, terminal and browser interfaces, tools sandboxed by Seatbelt or Bubblewrap, memory, schedules and chat channels. | for the memory layer it keeps working memory, notes and long-term memory recalled by relevance, with no decisions, rules or lessons kept apart and no review of past work, and it runs no coding harness |
| Agenta-AI/agenta | MIT outside ee/ and web/website/ (ee/ under its own licence); TypeScript; 4,960 stars; pushed 2026-12-02 | A self-hostable team workspace where people build agents by chat, share them, set per-agent tool permissions and run them on Claude Code, Pi or Codex from the web or chat apps. | for named agents shared by several people, Paperclip already has members on one instance, per-agent permissions, instruction revisions and cost per agent, and Orkas builds agents by chat; its README says it is built for work beyond code |
| alexazhou/TogoSpace | MIT; Python; 248 stars; pushed 2026-12-03 | A desktop and Docker app (renamed Togobot) where role agents in departments chat in rooms and create tasks with an assignee, an acceptance reviewer and dependencies. | for agents by role and a task board it repeats Paperclip's org chart, hiring and issues, and it drives its own loop or the Claude Agent SDK over model providers, not Codex or other harnesses |
| b1rdmania/ghostclaw | MIT (LICENCE); TypeScript; 65 stars; pushed 2026-10-24 | A NanoClaw fork without containers that runs one Telegram agent with full system access on the Anthropic API, with a daily spend cap. | for named agents and several harnesses it runs one Telegram assistant on the Anthropic API, and its daily cap is a narrower form of Paperclip's dollar budgets and hard stops |
| CherryHQ/cherry-studio | AGPL-3.0; TypeScript; 54,072 stars; pushed 2026-12-03 | A desktop app for chatting with many models, with agents that have instructions and tool permissions, knowledge bases and image generation. | for a desktop app with named agents it adds nothing Orkas lacks (agents with instructions, models and tool permissions), and it has no board, decision queue or coding-harness support |
| daggerhashimoto/openclaw-nerve | MIT; TypeScript; 871 stars; pushed 2026-12-03 | A web cockpit for an OpenClaw gateway with per-agent workspaces and memory, a kanban with review, a proposal inbox and token, cost and plan-limit tracking. | for the board and the decision queue it works only over OpenClaw, and its cost and plan-limit tracking repeat Paperclip's cost per agent and subscription quota windows |
| dctanner/jelly | MIT; TypeScript; 96 stars; pushed 2026-11-22 | A local multi-agent web app on the Pi harness with agents grouped in project folders, a phone view over Tailscale and sudo requests to the person. | for named agents across projects it groups agents by folder without roles, permissions or a board, and calls its Claude Code support experimental |
| dotcomjack/grux | MIT; Swift; 33 stars; pushed 2026-11-27 | A native macOS agent for one person (shell, mail, calendar, meetings, iOS builds) whose shell snapshots the project before destructive commands. | one person's Mac assistant whose agents are a labs feature run through the Claude Code CLI, with no board, roles or several people; its undo by snapshot is not a diff review |
| firecrawl/yoji | Apache-2.0; TypeScript; 497 stars; pushed 2026-12-02 | A personal desktop app for tasks, calendar, a Slack and Asana inbox and chats with agents of a hosted service. | its task list is a personal to-do list and its decision cards come from a hosted service's agents, so it adds nothing to the board or the decision queue for several people |
| futuregene/future-os | MIT; Rust; 119 stars; pushed 2026-12-02 | One Rust agent served by one host to a terminal, a desktop, a phone and chat apps, with a goal control plane for long runs. | for the task board, its goal plane is a task list with checks for one agent of its own, with no other harness, roles or several people, beside the Symphony's evidence-gated tasks and Paperclip's runs |
| karem505/openclaw-agent-dashboard | MIT; HTML; 50 stars; pushed 2026-10-24 | Two single-file HTML pages for an OpenClaw gateway: a task kanban, a Markdown editor, logs and a server monitor. | for the task board it has no dependencies, review or decisions that the Symphony's board lacks, and its token counts are per session, not per task |
| kcosr/assistant | MIT (stated in its README; GitHub detects no licence); TypeScript; 92 stars; pushed 2026-11-15 | A personal assistant server with panel plugins (lists, notes) shared by agents, chat through the Pi SDK, and Claude, Codex and Pi CLI agents. | for chat with several harnesses T3 Code and Orkas already run Claude Code and Codex, and its panels add nothing to the board or document needs; it calls itself experimental personal software |
| lucinate-ai/lucinate | Apache-2.0; Go; 14 stars; pushed 2026-11-30 | A terminal chat client in Go for OpenClaw gateways, Hermes profiles and OpenAI-compatible endpoints, with routines and group rooms. | for the chat and thread need it has no diff view and no Claude Code or Codex harness, and its multi-profile rooms repeat Orkas's group chat |
| mikeyobrien/rho | MIT; TypeScript; 378 stars; pushed 2026-11-12 | An always-on personal operator on the pi coding agent with a heartbeat, an append-only memory file, a Markdown vault, a web view and Telegram and e-mail channels. | for the memory need it keeps one person's learned facts in an editable append-only file, which Orkas's memory pages already give, with no decisions, episodes or review of past work |
| mintplex-labs/anything-llm | MIT; JavaScript; 68,864 stars; pushed 2026-11-24 | An all-in-one chat app over uploaded documents with built-in agents, model routing, scheduled tasks, memories and multi-user permissions in its Docker version. | for several people and document navigation it offers per-user retrieval chat over uploaded files, not review or navigation of a project's own documents, and it drives no coding harness |
| nearai/ironclaw | MIT OR Apache-2.0; Rust; 12,718 stars; pushed 2026-11-09 | A personal assistant in Rust with WASM-sandboxed tools, secrets injected at the host boundary, endpoint allowlists, routines and hybrid-search memory. | for agents with their own permissions, its sandbox and allowlists govern its own assistant's WASM tools, not Claude Code or Codex sessions, and Orkas already keeps an encrypted secret store and a shell sandbox |
| openamer/openamer | Apache-2.0; Python; 10 stars; pushed 2026-12-02 | A self-hosted agent derived in part from upstream open-source work, with Windows background desktop control, memory, a messaging gateway and many experimental modules. | for the desktop app and roles, what its README names as its own (Windows desktop control, 186 locales, learning tooling) is no decision queue or Claude Code or Codex integration, and its README says nothing of dependencies, review or a person's decisions on its kanban |
| pocketpaw/pocketpaw | MIT; Python; 937 stars; pushed 2026-12-02 | A self-hosted personal agent in Python with a Tauri desktop client, nine chat channels and six interchangeable backends, guarded by a second model that reviews tool calls. | for several harnesses its six backends sit behind one assistant loop with no task, thread or diff per backend, and its tool-call review is the kind of check Paperclip's injection screening and Orkas's sensitive-command approval already make |
| razzant/ouroboros | MIT; Python; 1,748 stars; pushed 2026-12-03 | A general agent with durable identity, memory and background reflection, a desktop app and CLI, spending limits per task, and campaigns that change its own code through review. | for dreaming, reviewed self-changes kept in git are what the Symphony's dreams already do; its harness side is razzant/claudexor, read in code in another family, and its per-task spending stop is Paperclip's budgets |
| risa-labs-inc/bossconsole | Apache-2.0; Kotlin; 817 stars; pushed 2026-12-01 | A JVM desktop workspace with browser, terminal and editor plugins exposed to agents through a local MCP server, per-tool switches, roles and a secret manager. | for the desktop app and permissions it is a tool workspace that Claude Code or Codex call into, with no board, threads or diffs, and its README says its controls do not sandbox an outside agent |
| rociiu/talorys | MIT; TypeScript; 1,497 stars; pushed 2026-12-01 | A single-user personal assistant deployed into the user's own Cloudflare account, with tasks, notes, memory, routines and push notifications on a Durable Object. | for cloud infrastructure it runs one person's assistant on Cloudflare Workers AI with no coding harness, single-user by design |
| samuelebassoli/hermes-fleet-apps | MIT; Python; 48 stars; pushed 2026-10-31 | A template of seven Hermes role profiles (coordinator, product, designer, coder, QA, media, docs) as SOUL.md files and skills, with two human approval gates. | for shared pipelines it is prompt files copied into Hermes profiles, with no runtime that routes, records or gates work; its rules (independent QA, merge on green) are ones the Symphony enforces by mechanism |
| sarthakguptadev/AppuBot | Apache-2.0; TypeScript; 97 stars; pushed 2026-12-02 | A desktop app with a team of named bots, each with its own job, memory, skills and chosen harness, working in the person's own apps, with rooms, routines and approvals. | for named agents on several harnesses, Paperclip already binds each agent to a harness and login chosen at creation and Orkas has named agents on CLI or ACP runtimes; what it adds (clicking in desktop apps, Telegram) is not on the owner's list |
| sipeed/picoclaw | MIT; Go; 30,183 stars; pushed 2026-11-26 | A small personal assistant in Go, one binary for RISC-V, ARM, MIPS and x86 boards, with chat channels, MCP and rule-based model routing. | for named agents and cloud infrastructure it runs one assistant on cheap hardware, with no named agents with permissions, no board, no harness support and no cost per task |
| SouravBeraAkaSpeed/xiryn | MIT; TypeScript; 445 stars; pushed 2026-11-02 | A personal agent app where each named agent has a role, standing orders, a model and its own Linux desktop in Docker, with squads, routines, a vault, cost per reply and a monthly budget. | for named agents and cost, Paperclip already shows cost and budgets per agent and Orkas has named agents with roles; its per-agent desktop is for web tasks and payments, not code or decisions |
| TencentCloud/Octop | MIT; Python; 12,746 stars; pushed 2026-12-02 | A self-hosted multi-user assistant (Python, SQLite or PostgreSQL) where each user has named experts that delegate to Claude Code, Codex, OpenCode and CodeBuddy over ACP. | for named agents used by several people, Paperclip already serves several people sharing company agents and runs Claude Code and Codex over ACP; project workspaces are planned, not shipped, and it has no board, decisions or diff review |
| tetsuo-ai/agenc-core | MIT; TypeScript; 147 stars; pushed 2026-11-30 | A terminal coding agent of its own (a daemon with TUI, headless and background clients) with budget-bounded execution and chat channels. | for several harnesses and cost per task it is one more harness, not an orchestrator of harnesses, and its budget caps parallel Paperclip's budgets and admission gates |
| willdady/platypus | MIT; TypeScript; 133 stars; pushed 2026-12-01 | A self-hosted multi-tenant web app for building agents with skills, sub-agents, MCP, sandboxes, Kanban boards, triggers, memory and Blueprints that package agents. | for several people, a board and shared agent packages, Paperclip already has several people on one instance, a board and company packages, and Platypus runs no coding harness |
| yzy806806/agora | MIT; Python; 27 stars; pushed 2026-11-17 | A Hermes Agent plugin in which role workers (leader, architect, developer, reviewer, tester) discuss and vote on motions and execute tasks on Hermes's Kanban. | for a record and queue of decisions, its decisions are voted by role agents, not taken by a person; Paperclip already has decisions a person answers and the Symphony keeps decision cards in git |
| protoLabsAI/protoAgent | MIT; Python; 19 stars; pushed 2026-12-03 | A local-first desktop agent with memory, knowledge and tasks in SQLite that hands coding to Claude Code, Codex or any ACP agent and is reachable over A2A or an OpenAI-compatible API. | a personal agent handing coding to harnesses repeats Orkas, and being callable over A2A is the idea a2aproject/a2a-serve gives more directly |
| loppo-llc/kojo | MIT; Go; 5 stars; pushed 2026-12-02 | A Go single binary that serves a phone web view over Tailscale for Claude Code, Codex and Grok Build in PTY or tmux sessions, with personas that keep memory, schedules and group messages. | named agents with memory are in Orkas and phone access to sessions in T3 Code; it keeps them on the person's machines with no central server, against one backend |
| PlainJane20/switchboard | MIT; Python; 0 stars; pushed 2026-10-07 | A single-user ticket router for specialist agents, each declared in one Markdown file, matched by tags, run as a command or a live Claude Code session. | specialists as Markdown files are the Symphony's role skills and Orkas's agent files, and routing by tags is narrower than nousresearch/hermes-agent's routing by description, read in code |
| xchg-app/xchg | MIT; Shell; 2 stars; pushed 2026-11-20 | Mail between coding agents on a git repository: a message is a file, sending is a commit and push, a hub repository holds people and projects. | messages between agents as committed files is the idea harnessmd/munder-difflin's README already gives; it adds no named-agent, board or decision feature |
| paperclipinc/openclaw-operator | Apache-2.0; Go; 399 stars; pushed 2026-11-19 | A Kubernetes operator that self-hosts OpenClaw personal agents as isolated, monitored stacks with persistent storage and validated self-configuration. | for cloud infrastructure it runs OpenClaw assistants on a cluster, not coding harnesses, and komputer-ai/komputer-ai, read in code, shows agents as cluster resources; that its maker is the maker of Paperclip is not confirmed |
| tendant/agent-runner | MIT; Go; 0 stars; pushed 2026-11-27 | A Go server, one folder per agent, that runs pi, Claude Code, Codex or opencode as an autonomous agent on git repositories with a planner, a loop and an optional reviewer. | a single-agent runner with no board, people or roles; running harnesses with memory and schedules is Paperclip's and Orkas's |
| madscientist111/benny | MIT; TypeScript; 2 stars; pushed 2026-11-27 | An agent that lives in GitHub issues, writes requirements with the person in the thread and opens a pull request, on a laptop or on Cloudflare Workers. | for tokens per task the Symphony already counts tokens per task; a usage line per reply is less, and its README calls it an experiment shared as a reference |
| tao12345666333/ankacloud | Apache-2.0; Python; 20 stars; pushed 2026-12-03 | A single-user control plane (one FastAPI process, one SQLite file) for a coding agent that runs in disposable cloud sandboxes, one per thread. | an agent's instructions and memory kept centrally and delivered to whichever run executes it is Paperclip's agent folder; single-user, its own agent |
| DVT1989/claude-chat-selfhosted | MIT; TypeScript; 0 stars; pushed 2026-11-29 | A self-hosted web app (Docker, PostgreSQL) around the Claude Code CLI where each user gets an isolated workspace and signs in with their own Claude account. | several people with roles on one instance is Paperclip's, it runs Claude Code only, and its lessons shared across users are one line of its README |
| klovr-co/hover-tag | Apache-2.0; Python; 11 stars; pushed 2026-11-18 | An AI coworker in Slack powered by a team member's Codex or Claude Code setup on a computer the team controls; a modified work of an upstream named in its NOTICE. | a named agent shared through Slack is what Paperclip's chat connectors already give, and nothing beyond Slack itself is shown for several people |
| zkmkarlsruhe/agent-workspace | MIT; Go; 0 stars; pushed 2026-11-05 | A self-hosted multi-user workspace on OpenCode from a German art and media centre, with one runtime per person, assistants, personal memories and a gateway with daily caps. | several people with their own runtime and daily usage caps are Paperclip's members and quota windows; OpenCode only, and its README calls it a prototype for internal networks |
| mattermost/mattermost-plugin-agents | Apache-2.0 (some features need a paid Mattermost licence, by its README); Go; 258 stars; pushed 2026-12-02 | A plugin from the company Mattermost that adds agents to a self-hosted Mattermost server, with instructions, models, version history, MCP tools and a Mattermost MCP server. | named agents with instructions and version history for several people are in Paperclip, and it runs no coding harness |
| IthonyGames/CrelioBot | MIT (LICENSE; GitHub reports NOASSERTION); JavaScript; 1 stars; pushed 2026-10-19 | A team of Claude Code agents in a Discord server on one person's PC and login, with ten core role agents and a Manager that opens a thread per task. | for a record and queue of decisions, answers kept for reuse are what the Symphony's decision cards in git do, and routing to a chosen person is close to its per-person queues; it runs Claude Code only |
| rrship/agents-bot | MIT; Python; 83 stars; pushed 2026-11-25 | A Windows multi-agent workbench described as an open take on Grok Bot, with team modes and a "one-person company" of fixed roles that assign and accept work. | named bots with duties, memory and fixed roles are Orkas's and Paperclip's, and its members are model API accounts, local apps over MCP or SSH rooms, not coding harnesses |
| zuiho-kai/bothouse | Apache-2.0; Go; 352 stars; pushed 2026-12-03 | Local coding CLIs (Claude Code, Codex, Gemini, DeepSeek) as members of a Discord or Feishu group, with a lead that splits work and a shared memory. | Bots of several owners in one group chat are shown in code by nuphos/nuphos with per-owner credentials; lending agents in a public group adds no need the owner named; its README asks the reader to paste an install line into a coding agent (not done) |
| staruhub/CrewClaw | Apache-2.0; JavaScript; 25 stars; pushed 2026-10-25 | A local-first "AI employee" platform (Chinese docs) with a market, a contract and permission file per employee, a bounded trial, supervision, acceptance by hand and a "Dream" review. | hiring with approval and an agent record are Paperclip's; the trial is a small variant, and it runs through OpenWork and Hermes, not Claude Code or Codex; beta 0.8 |
| hfldqwe/ruagent | MIT; Rust; 2 stars; pushed 2026-11-25 | A local single-user Rust daemon with a web panel that runs Claude Code, OpenCode, DeepSeek Harness and Codex over ACP, with roles separate from runtimes. | keeping a named agent's instructions and memory across a change of harness is in Paperclip, and T3 Code moves a thread between providers; it differs only in switching mid-conversation, for one user |
| shiwenwen/hope-agent | MIT; Rust; 1,949 stars; pushed 2026-12-03 | A personal agent in Rust, desktop first, that also runs headless on a NAS or in the cloud, with one core shared by desktop, server, web and ACP. | it runs its own agent, not coding harnesses, and one server inside the desktop app and headless is already shown in code by murray17/rovai-ai and alexsergivan/kwant |
| 22-ai-00/ghostAp | MIT; Python; 0 stars; pushed 2026-11-28 | A Feishu/Lark bot (Chinese docs) that acts as a control plane for nine coding backends, with projects, managed group chats and long-task engines. | reaching harness agents from a chat app is Paperclip's chat connectors (Slack, Discord, Teams, Telegram); it does the same for Feishu and adds no named-agent, board or memory feature the owner asked for |

## How it was measured

Every row is from the survey whose method and limits are in [its own
account](orchestration-landscape.md#how-it-was-measured) and [its
limits](orchestration-landscape.md#not-established): the figures are GitHub's as read on the
survey's day, a project read in code was read at the commit its account names and not run, and a row
not read in code is a lead from its README or from the entry of a list, never a finding.
