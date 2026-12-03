# Open-source orchestration projects: factories, specifications and pipelines

One family in [the survey of open-source orchestration projects](orchestration-landscape.md): 238
projects, 33 of them read in code. Each has its licence, its figures on GitHub, what it does, what
it would add to the four systems already compared (the Symphony, T3 Code, Orkas and Paperclip) and a
verdict, and each project read in code has an account of what its code shows.

Processes that take an issue or specification through agent steps, checks, questions and delivery,
together with the formats used to share those processes. The family also includes specification
tools that relate documents to code and tools that carry local changes across upstream releases. A
compiler that emits work for another engine, a prompt pack and a server that owns execution have
different scope. Every behavior here is a reading of pinned source or an attributed README claim; no
surveyed system was installed, built or run.

**Where the four sit.** In the frozen comparison, the Symphony has a committed workflow per project
with states, typed edges and guards, plus decision cards and independent landing stamps. T3 Code has
server-run TypeScript workflows, shared across a user's projects behind a Labs flag, with agent
steps, child runs, typed output and a Needs you queue. Paperclip supplies routines, experimental
case workflows, execution stages and plugins carrying agents, routines and skills, alongside people,
cost and budgets. Orkas has scheduled automations and processes expressed in agent instructions. A
different pipeline syntax alone does not establish a capability absent from that set; the useful
differences are where declarations are checked, decisions bind later work, or outcomes govern a
change.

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

The 33 projects of this family that were cloned and read, not run, each at the commit its account
names. A second reader checked every reading against the code, and it was revised.

| Repository | Licence, language, stars, activity dates | What it does | What it would add | Verdict |
|---|---|---|---|---|
| coleam00/archon | MIT; TypeScript; 24,049 stars; pushed 2026-12-02 | Runs YAML workflows of agent steps, scripts and human decisions; its factory pack (dynamous-community/archon-software-factory, read in code) takes an issue to a merged pull request, pausing as an attention item when a run needs a decision. | Pinned workflow packs shared by projects; option-routed asks with per-option costs and a recommendation-or-reason format that still accepts whole-null legacy recommendations without a reason; a budget that fails on unknown cost (per run only). | **read for ideas**: put forward only as a rival for one place |
| dynamous-community/archon-software-factory | MIT; TypeScript; 16 stars; pushed 2026-12-02 | The software-factory pack for coleam00/archon: 28 workflows chained by 78 bindings take an order or issue through plan, build, three parallel checks, a land gate and a post-merge check on Claude Code, Codex or Pi. | Shadow-first rollout of automated judgments (shadows off by default) and a hand-kept overrule log with small evals, measured only on its maintainers' projects; it does nothing without Archon. | **read for ideas**: judged with coleam00/archon: shadow-first rollout of each automated judgment with a would-have measure, and an overrule log; its shadows are off by default and its land gate is not measured |
| tencent/loopforge | MIT (except third-party components); Go; 6,103 stars; pushed 2026-12-02 | A self-hosted workspace where a team ships software with coding agents: a Main Bot opens a Docker sandbox, delegates to project roles and opens the PR; a proven way of working is saved as a LOOP, a reusable workflow of agents, scripts and human gates. | Instruction evolution is off by default for each pipeline. Replay accepts repository-free inputs and agent or approval workflows. It refuses Git or merge-request work and script, command or sub-pipeline nodes. The survey did not run replay or the canary. LOOP graphs support send-back, roles compile into CLI subagent files, and the runner connects outbound. | **read for ideas**: put forward only as a rival for one place |
| gastownhall/gascity | MIT; Go; 1,609 stars; pushed 2026-12-02 | A Go orchestrator that runs harness sessions (18 profiles by the count of its code) in tmux, Kubernetes pods or over SSH and moves work through TOML 'formulas' compiled to records in a bead store over Dolt. | A declarative step format with a fixed exit-code protocol for checks, run by a dispatcher with no model, and packs pinned by commit in a lock file and imported per project. | **read for ideas** |
| github/gh-aw | MIT; Go; 5,765 stars; pushed 2026-12-02 | A GitHub CLI extension that compiles Markdown workflows into GitHub Actions jobs running Claude Code, Codex, Copilot CLI, Gemini CLI, Antigravity or Pi on repository events. | A model scan of an agent's output and patch before a separate job applies its writes, and workflows installed into other repositories and updated by a 3-way merge that keeps local edits. | **read for ideas** |
| nrslib/takt | MIT; TypeScript; 1,493 stars; pushed 2026-12-02 | A TypeScript CLI that runs YAML plan, implement, review and fix workflows on queued tasks, each in its own git clone, over 11 provider adapters by the count of its code (its README names ten harnesses); one person per install. | A step format with persona, policy, output contract, permission mode and judged transitions, and prompt facets looked up package, project, user, then built-in. | **read for ideas** |
| owainlewis/machinist | MIT; Go; 562 stars; pushed 2026-12-01 | A Go job runner whose SQLite or PostgreSQL control plane hands pipelines of shell, agent and gate steps to dial-out runners on a machine, in Docker or as Kubernetes Jobs, ending in a merged pull request; Claude Code, Codex, Pi, Antigravity. | A tripwire in code that overrides the LLM merge judge, a gate checkpoint that resumes on another runner, and harnesses and models compared by merged outcomes. | **read for ideas** |
| the-open-engine/zeroshot | MIT; Rust; 2,267 stars; pushed 2026-12-02 | A Rust engine that runs a JSON graph of agent steps, each bound to one of seven harness adapters, with a question inbox across runs; it counts tokens, not money. | A static check of the graph before it runs (typed bindings, loops proven to end) and lessons scoped by file or graph node, recalled at tool calls with no model call. | **read for ideas** |
| jedarden/needle | MIT; Rust; 33 stars; pushed 2026-12-01 | A headless Rust worker loop that claims beads from a shared store and runs Claude Code, Codex, OpenCode or Aider, filing new work from idle-time 'strands'; one operator, no UI. | Generated work checked in code (cited evidence verified at HEAD, near-duplicates dropped) and held for a person; a per-change impact receipt as a design with tests only. | **read for ideas** |
| fabro-sh/fabro | MIT; Rust; 1,927 stars; pushed 2026-11-23 | "The open source dark software factory for expert engineers": you define the process as a graph in Graphviz DOT, with branches, loops, parallel steps and human gates, and agents carry it out in cloud sandboxes from an API server that queues runs. | A pipeline graph checked before it runs; a model stylesheet frozen at admission; a circuit breaker on repeated failures; an embeddable Rust engine (Petri). | **read for ideas** |
| runfusion/fusion | MIT; TypeScript; 1,354 stars; pushed 2026-11-22 | A 'software factory' run by a multi-agent orchestrator: a planning agent writes a plan per task, then agents execute and review in worktrees on a live board, with hierarchical Missions, a command center showing tokens and team, inter-agent mail and PostgreSQL storage by default. | Admission of parallel tasks by file-scope overlap leases held until landing. | **read for ideas** |
| doordash-oss/agentic-orchestrator | Apache-2.0 (contributions under the company's CLA); Go; 139 stars; pushed 2026-12-02 | A Go server and an Electron desktop app that take one feature through fixed phases (inquire, research, design, roadmap, plan, implement, review, publish a PR) with Claude Code, Codex or OpenCode per phase, stopping where a person decides. | A review-decisions file later review rounds must honour; agent questions answered automatically above a confidence threshold; an opt-in ALLOW or DEFER model screen of shell prompts; review rounds that rerun only open axes. | **read for ideas** |
| cocofhu/grasp | MIT; Go; 354 stars; pushed 2026-12-02 | A self-hosted web workspace that runs coding-agent CLIs in Docker, Kubernetes or E2B sandboxes, as finite-state workflows of agent, gate and branch nodes or as chat sessions. | A role that declares the typed artifacts it may read and must write, holding a step until they exist; a one-time link that lets a person without an account decide a gate. | **read for ideas** |
| livesport/homer | Apache-2.0; Kotlin; 2 stars; pushed 2026-12-02 | A headless job server that runs YAML step pipelines (shell, Claude Code, Codex, opencode, LangGraph) on local, SSH, Kubernetes or pull-mode runners, with a SQLite record and a web console. | Model escalation tiers in one step, tested on its outcome, and every harness attempt priced from an LLM proxy's session spend. | **read for ideas** |
| aryehlev/undrift | Apache-2.0; Go; 1 stars; pushed 2026-11-26 | A CLI that ports each upstream commit of a port or fork as behaviour, by an agent in a worktree, from a per-commit ledger kept in the repository. | Reconciliation of a rewritten upstream by patch-id, and path mappings, recorded deviations and earlier decisions put into each agent's brief. | **read for ideas** |
| vibeci/vibeci | MIT; Go; 0 stars; pushed 2026-11-25 | A Go daemon or GitHub Action that keeps a fork merged with its upstream unattended, reviewing each upstream commit and calling a sandboxed merge agent on conflicts. | A separate model audit of only the lines the agent wrote, excluded upstream commits kept out by commit trailers, and a branch mode for a person to merge. | **read for ideas** |
| brandonroberts/graft | MIT; TypeScript; 16 stars; pushed 2026-12-01 | A CLI and GitHub Action that keep local patches or a fork working across upstream releases, with a deterministic fit check before an agent is called. | A per-modification intent file (Why, Invariants, History) and the fit check run again after the agent as the only thing trusted. | **read for ideas** |
| shuxueshuxue/spexcode | MIT; TypeScript; 333 stars; pushed 2026-11-02 | A Node CLI, web dashboard and Electron window over a git-backed tree of spec.md files, each naming the files or functions it governs, with agent sessions in tmux worktrees through nine adapters over Claude Code, Codex, OpenCode, Pi and zcode. | A spec bound to a function (path#symbol, line ranges from Tree-sitter for eight languages) with drift computed from git per commit, and a hook that refuses a commit changing that function until the spec is updated or a Spec-OK trailer or ack commit records why it still holds. | **read for ideas**: binding a document to a function with drift computed from git is in none of the four and is small (anchors.ts); its commit gate and Spec-OK trailer are close to the Symphony's Consumer-Note lint; no board, cost counting, people or memory, and no commit since 2026-11-01 |
| changkun/wallfacer | MIT; Go; 115 stars; pushed 2026-10-31 | A local Go server with a Vue console, for one person, that moves work from a planning chat to a tree of Markdown specs to a board run in per-task worktrees over five harness CLIs. | Spec staleness computed from the code paths a spec lists and git history, with a one-hop fan-out (on by default); a cost and token budget per task that pauses it; a lifecycle state on each spec; a server-classified drift verdict written back into the spec (off by default). | **read for ideas**: two ideas none of the four has, staleness of a document from code paths and a per-task cost and token budget that pauses the task, each a few dozen lines of Go; its drift verdict is off by default and the default task-done hook bypasses its spec completion gate; one person, local, no commit since 2026-10-31 |
| loopyard/loopyard | AGPL-3.0-or-later; Elixir; 85 stars; pushed 2026-11-18 | A self-hosted Elixir server with no database where an agent writes and starts each repository's Docker Compose environment and Claude Code or Codex agents work in it, with chats and terminals shared by URL and over SSH. | An agent-written Compose environment per repository that the server refuses on host escapes and then hardens, with a stock harness container beside it, and opt-in failover of a running coding agent to another subscription account at a plan limit. | **read for ideas**: the agent-written environment and the account failover are in none of the four, while its shared terminals and harness handoff are already in T3 Code; no tasks, per-person accounts, budgets or memory, an SSH server with no password, AGPL, and no commit since 2026-11-17 |
| aymankhan9/cloudly | MIT; TypeScript; 2 stars; pushed 2026-11-07 | A self-hosted TypeScript service on one VM with PostgreSQL that runs Claude Code, Codex, Gemini CLI or added ACP agents on GitHub repositories, each turn in a Docker container behind an egress proxy, and returns a checked pull request. | Per-secret placeholders that a TLS-terminating egress proxy swaps for the real value only toward that secret's allowed hosts, and update trials that replay past merged sessions before an added ACP agent's new version is installed. | **read for ideas**: the host-bound secret placeholders and the replay of past tasks to gate an upgrade; its Auto choice by merge rate is an opt-in entry in the web form and a variant of the Symphony's experiments, and its update trials never cover Claude Code or Codex; no board, decision queue or named agents, one maintainer, no commit since 2026-11-07 |
| diraigent/diraigent | Apache-2.0; Rust; 22 stars; pushed 2026-10-12 | A self-hosted platform with a Rust API on PostgreSQL 18, an Angular client and an iOS client, where workers claim tasks and run OpenCode, Claude Code or Codex in worktrees, with project roles for people, ADR-shaped decision rows and a review queue. | A Loki monitor that files deduped log errors as findings in a person's review queue, MCP approval pinned to a configuration revision by a database constraint, and task content kept on a worker's SQLite while PostgreSQL holds access and routing. | **read for ideas**: the Loki error monitor, the revision-pinned MCP approval and the documented costs of split storage; its board, roles, decisions and cost per task are matched by the four, its decisions have no thread or git record and its verifications do not gate merges; no commit since 2026-10-12 |
| gfx-labs/jobshop | AGPL-3.0 (packs and examples Apache-2.0); Go; 4 stars; pushed 2026-11-26 | One Go binary on SQLite or PostgreSQL that runs ACP agent sessions in worktrees over a graph of tickets with blocking edges, in pools, with Starlark workflows across pools, triggers and packs loaded by several projects. | Lessons the engine records itself from failed steps, send-backs, escalations and human answers, and a gate that measures every memory edit after the fact and restores one that did not help, without randomized arms. | **read for ideas**: the after-the-fact memory gate with restore and the lessons the engine records; no Claude Code or Codex adapter in the repository (ACP only, tuned for one agent), no cost per task or desktop app, AGPL, a month old with nearly all commits from one author |
| kabiro-org/kabiro | Apache-2.0; TypeScript; 0 stars; pushed 2026-12-01 | A self-hosted factory on Kubernetes (TypeScript, PostgreSQL) with a board of tickets, an inbox of decisions, approvals pinned to digests and commit SHAs, roles for several people, budgets and OpenCode agents in gVisor or microVM sandboxes. | A learning loop with a calibrated judge whose typed edit proposals a person applies or rolls back, with opt-in adoption of planning-skill edits after replaying retained cases, and monitoring incidents prepared into tickets or fixed under a recorded delegation. | **read for ideas**: the calibrated, reversible learning loop with replay-gated adoption (opt-in) is in none of the four; its approval chain holds by PostgreSQL constraints a capability the Symphony and Paperclip already have; it runs only OpenCode, needs Kubernetes and a separate sandbox project, nothing was measured, and it was public for two days in seven bulk commits |
| kunci115/tasklane | Apache-2.0; Rust; 3 stars; pushed 2026-12-03 | A self-hosted Rust daemon on PostgreSQL with a web console and an MCP endpoint that turns GitHub issues into reviewed pull requests through triage, planning, developer and reviewer runs of Claude Code, with other CLIs through a generic engine. | A risk level from fixed rules on a branch's own diff and the ticket text, which a model may raise but not lower, with the approval bound to the sha256 of the plan or diff, and a repository rules file that can only tighten. | **read for ideas**: the fixed-rule risk gate on a branch's diff with a hash-bound approval, small and in the Symphony's own stack; its diff rules never reach the owner level and full mode asks nobody; fixed roles, no named agents, no dollar cost, pre-release and moving fast |
| the-cloud-clockwork/agentihooks | MIT; Python; 1 stars; pushed 2026-12-03 | A Python package that installs hooks, an MCP server and named profiles into the configuration homes of Claude Code, Codex and Copilot CLI, launches and supervises them, and has a swarm mode of role agents on a ledger under Docker Compose or Kubernetes. | One profile chain in git rendered into a separate Claude Code and Codex home per named agent with a freshness stamp, and launches placed across several subscription accounts by quota left. | **read for ideas**: the per-agent config homes rendered from one git profile and the placement by quota; settings and permissions are still written per harness and Codex agents lose their permission fields, quota reads use undocumented routes, and 739 commits in four weeks on about 12,800 files rule out lifting code |
| williamjaackson/forklift | MIT; TypeScript; 0 stars; pushed 2026-12-02 | A TypeScript CLI, container and GitHub Action that keep a fork merged with its upstream by a real git merge, settling conflicts by rules and then by Claude Code, Codex or any command, with a separate publish step. | A publisher that re-checks the agent's merge against git merge-tree from git objects alone and shows a person only the paths nothing explains, and a binary search of upstream that lands the clean prefix before a blocking commit. | **read for ideas**: it follows an upstream with Claude Code or Codex more completely than any of the four, and its maintainers use it on a fork of T3 Code; the judged-path re-check is the idea to take; its credential split is opt-in and its re-check trusts the builder's report of checks; no tasks, cost or memory, 11 commits |
| flieber-inc/devcake | GPL-3.0; Python; 30 stars; pushed 2026-11-20 | A self-hosted Python service in Docker Compose for one operator that turns labelled tickets on Linear, GitHub, GitLab or Gitea Issues into staged runs (onboard, plan, execute, review) of six harness CLIs, each run in fresh containers under Dagu, ending in a pull request a person merges by default. | A capped queue of unverified leads that each run returns and the app commits into Git notebooks, drained by a scheduled curator mission into notes as pull requests a person merges (curator off by default); dispatch refused for a harness without a recorded probe receipt for the app's build; a provision container before the agent container. | **read for ideas**: the run-written lead queue that a curator turns into notebook pull requests a person merges is a shape for a memory layer and dreaming tasks that none of the four has, but its curator is off by default and its own field report lists the payoff of memory as not demonstrated; the probe-receipt gate and the provision-then-agent split are narrower; one operator, no chat, diff view, decision records or budgets, GPL-3.0, no commit since 2026-11-19 |
| smithy-ai/smithy-ai | AGPL-3.0; Java; 22 stars; pushed 2026-11-03 | A Java (Spring Boot, SQLite) orchestrator that runs Claude Code in a Docker container per run on webhooks from Forgejo, GitHub, GitLab and Jira, through YAML state-machine workflows with human gates, from an assigned issue to a plan, a pull request and answers to review comments. | A takeover lease that holds a run's incoming forge events while a person talks to its Claude session and then hands back to the workflow (held events in memory only, finish used by no shipped workflow); a per-merge workflow that turns a pull request's review threads into a proposed pull request on a separate rules repository (needs an account the default configuration lacks); layered workflow loading with extends. | **read for ideas**: for a person's decisions and the chat with agents, the takeover that holds a run's events and hands back to the workflow, with its gaps; for rules and lessons, the per-merge trigger from review threads to a rules pull request, a variant of the Symphony's dreams and Paperclip's reflection coach; its workflow format is largely covered by the Symphony's committed [workflow], leaving webhook routing, debounce, cross-repository waves and layered overrides; Claude Code only, one admin, no cost counting, AGPL, no commit since 2026-11-03 |
| mechemsi/agentickode | AGPL-3.0 (a commercial licence also offered by the company; contributors sign a CLA); Python; 2 stars; pushed 2026-12-02 | A self-hosted Python service (FastAPI, PostgreSQL 16, Redis, React) that turns issues, webhooks, cron ticks or chat commands into one unattended agent run per task on remote workspace servers over SSH, ending in a pull request or a review. | Little that is live: harness CLIs installed on remote servers and run as a worker user it creates, which receives copies of root's Claude credentials and SSH keys; a loop of bounded Claude episodes that is not wired in. | **skip**: the step workflows with human gates and the multi-agent comparison its README describes were removed from the code, its approval path and PR check are unreachable and its budget is called by nothing, so it adds nothing to pipelines, a decision queue or cost limits; what is live, a trigger to one unattended run to a pull request with estimated cost, Paperclip and T3 Code already cover; agents get copies of the operator's Claude credentials and SSH keys |
| half-island-box/agt | MIT; Python; 1 stars; pushed 2026-11-14 | A Python server over SQLite with execution daemons on one or more machines, a CLI, a browser console and a VS Code extension, for one person, that runs Claude Code, Codex, OpenCode and Pi as headless subprocesses with prompts bypassed, as chats, YAML pipelines (SOP) or goals a root agent splits into child jobs. | A pipeline as a YAML file with a named identity or provider on each node and upstream artifacts as its inputs (T3 Code's workflows do more, as code); a typed context of decisions and constraints shared down an agent tree with compare-and-set heads and root-only authority, which ends with the goal. | **read for ideas**: for shared pipelines and named agents, the pipeline as a data file with a named identity per node, and for a record of decisions, the goal-scoped typed decision context, forms none of the four has, though T3 Code's workflows have more capability; one person, no board, decision queue, durable memory or budgets, no cost for Codex, runs in one directory not kept apart, no desktop code, no commit since 2026-11-14 |
| vinchenkov/culler | MIT; Go; 61 stars; pushed 2026-11-21 | A local software factory for one operator on a Mac (Go and Bun over SQLite, Docker Desktop) where fixed roles (strategist, arbiter, worker, verifier, packager) take each task through a state machine enforced by database triggers, each run of Claude Code, Codex or OpenCode in a fresh container, to review packets a person approves onto a branch. | A trigger that caps the person's open review packets and holds back dispatch; work proposed unasked from a VISION.md by a strategist and judged by an arbiter over a frozen pool; a per-run provider proxy for every harness so no container holds a key; a scheduled code wiki with claims tied to source lines. | **read for ideas**: for the queue of decisions, the review-queue cap that holds back dispatch fills a gap in the Symphony, whose slots exclude work in review and whose pipeline alarm only warns; the proposer and arbiter pair and the credential proxy carried to every harness (Paperclip's hosted trial has the design for one path) are worth reading; one operator, macOS on Apple silicon only, no cost counting or named agents, published as one large drop plus 11 small commits |
| qarium/goga | LICENSE and pyproject.toml state BSD-3-Clause.; Python; pushed 2026-12-03; default-head commit 2026-12-02 | a pipeline compiler and launcher that combines reusable processes with project overlays and sends generated flows to an external AFM engine | Implemented helper declarations attach required or advisory assistance at specified engagement points. Reusable process declarations combine with project-local overlays. Runtime gates and permissions belong to external AFM; memory participation is off globally and opted into per stage. This is a particular reusable process format alongside existing workflow systems. | **read for ideas**: Read pipeline/overlay separation and helper engagement declarations; runtime delegation prevents treating it as a verified one-backend factory. |

### coleam00/archon — read for ideas

Read at `5e3a61de` (2026-12-02), 601 commits in the four weeks before. Licence: MIT.

**What it is.** A TypeScript (Bun) engine that runs YAML workflows of agent steps, scripts and human
decisions, with a server, a web console, a CLI, and SQLite or PostgreSQL. Its harnesses are Claude
Code (through the Claude Agent SDK), Codex (through codex app-server) and Pi. Its recommended
software-factory pack is a separate repository, dynamous-community/archon-software-factory, read in
code and given its own section.

**What it adds that none of the four has:**

- Workflow packs as a unit shared by projects: a manifest, per-project settings, install from GitHub
  at a tag, a receipt with the commit and each file's sha256, frozen per run
  (packages/plugin-manifest/src/index.ts).
- Asks with a cost and a 'does' for each option, support for a recommendation or a stated reason for
  none (whole-null legacy recommendations remain accepted without a reason), artifact links and a
  reserved 'other' answer; the option chosen can route the item to a different next stage
  (packages/core/src/workflows/asks-settled.ts).
- A run budget in USD that fails when a cost is unknown instead of counting it as zero; per run
  only, and not allowed on workflows with loops, children or fan-out
  (packages/workflows/src/run-budget.ts).
- A discoveries drain that files what finished runs found outside their scope
  (.archon/workflows/sdlc/discoveries/archon-discoveries.yaml).

**Nearest in the four:**

- Symphony: One committed [workflow] per project, not shared; decision cards in documents with a
  ranked queue; cost per task at list prices, no enforced budget.
- T3 Code: Workflows as TypeScript files with questions and a 'Needs you' list; a token budget per
  goal.
- Orkas: A marketplace for agents and skills, not pipelines; staged action cards.
- Paperclip: Approvals, budgets and cost per task; its Pipelines experiment was removed.

**What taking it would mean.** Ideas and schemas, not code: the engine is TypeScript on Bun with a
45-table schema and 601 commits in four weeks. Used as it is, it would be a pipeline and
decision-queue service beside the Symphony's board, which is a second backend. Its
.archon/direction.md lists as undecided whether it stays MIT.

**Verdict: read for ideas.** This project received 3/3 votes as a rival for one part and 0/3 as an
addition to the four together. 3 of the three judgments on the first question and 0 on the second
were marked borderline. The engine has no interactive coding threads, diff view or desktop app. The
pack pins, cost-aware asks, budget rule and shadow-first rollout can also inform a design without
adopting the engine. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### dynamous-community/archon-software-factory — read for ideas

Read at `e45cafb` (2026-12-02), 341 commits between 2026-11-13 and 2026-12-02, 332 by one author.
Licence: MIT. About 6,200 lines of YAML, TypeScript and JSON and 1,700 lines of prompts.

**What it is.** The software-factory pack for coleam00/archon, not a program: 28 workflows chained
by 78 bindings take a work order or issue through triage, split, plan, build, three parallel checks
(review, tests, product), a CI and PR-review round, a land gate, land, a post-merge check and a
discoveries drain. Each stage is an Archon run. Agent nodes name a role alias that each install maps
to a provider and model (Claude Code, Codex or Pi); the maintainers put builder and checkers on
different providers. A stage never waits mid-run: it ends with asks whose chosen option routes the
next stage, and answers recorded with `--as <name>` reach every later stage.

**What it adds that none of the four has:**

- Shadow-first rollout of automated judgments: a new judgment (land gate, advice on each ask,
  complexity, simplify, drain) records what it would have done and acts only when a project switches
  it on (.pack/pack.yaml inputs land_gate, shadows, drain). The default `shadows: off` runs only the
  land-gate and link shadows. Its record shows shadows removing two judgments
  (evals/admit/backtest-2026-11-16.md).
- An overrule log: each overruled verdict with run, model, prompt hash, tokens, kind and a
  hypothesis, kept by hand (21 entries, 2026-11-15 to 2026-11-23), with small evals of real items
  (evals/overrules/log.md).
- Narrow: a land gate that reads forge facts at the head and proposes one landing order across
  changes touching the same files; the pack's model file says it is 'not measured yet'
  (landgate/commands/landgate.md).

**Nearest in the four:**

- Symphony: the assessor judges a change against the stamp catalogue and decides through the `owner`
  stamp whether the owner is asked; cards with lettered candidates; triage that records approval
  rates.
- T3 Code: durable workflows with triggers and questions under 'Needs you'.
- Orkas: a to-do review gate; auto-advance of existing to-dos.
- Paperclip: agent decisions and an attention feed; decision training examples exported from past
  approvals.

**What taking it would mean.** Formats and practice, not code: the ask option set (id, label, does,
cost) with option-routed next stages, the shared ask prompt's instruction to consult project rulings
and policy files (all-stage coverage is unconfirmed), the overrule-log entry, and shadow-first
rollout. Without Archon it does nothing; its tuning was measured on its maintainers' projects.

**Verdict: read for ideas.** The pack was judged with coleam00/archon and received no separate
ballot. The engine and pack received 3/3 votes as a rival for one part and 0/3 as an addition to the
four together. 3 of the three judgments on the first question and 0 on the second were marked
borderline. Its shadow-first rollout, overrule log and option-routed asks can be considered with the
engine. Its README lists a short path for simple work among the missing features. See [the case for
a full evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the
reasons and the trial that would test them.

### tencent/loopforge — read for ideas

Read at `38c46b1` (2026-12-02), 519 commits in the four weeks before. Licence: MIT (except
third-party components).

**What it is.** One Go server with MySQL where a team ships software with coding agents: a Main Bot
opens a Docker sandbox, delegates to project roles and opens the PR. A proven way of working is
saved as a LOOP, a versioned graph of agents, scripts and human gates reused across projects. Ten
harnesses, Claude Code and Codex among them.

**What the source implements:**

- With evolution enabled for a LOOP, the workbench proposes changes to role prompts or rules. Replay
  admits historical inputs without a bound repository and checks the current workflow. Agent nodes
  (including a blank type) and approval nodes pass its node-type check. It refuses Git or
  merge-request work, script, command and sub-LOOP nodes, node credential environments, role hooks
  and merge-request verification. A command verification gate on an agent node has a separate
  isolated-sandbox condition. Replay removes external MCP assets but keeps model access. Exclusion
  of workflow project credentials was not verified. The canary defaults to 50%. Release and rollback
  depend on the autonomy level (L0–L3). Evolution is off by default per LOOP. Neither replay nor
  canary was run in this survey (docs/rsi-workbench.md, internal/engine/evolution_replay.go,
  internal/evolution/trial.go).
- A pipeline as data: a graph of agent, script, approval, sub-LOOP and preview nodes with send-back
  to a chosen node and a rework limit, frozen into each run, edited by a designer chat
  (internal/domain/workflow.go).
- Roles written as each CLI's native subagent file, with hooks compiled per CLI
  (internal/httpapi/assistant_subagents.go).
- A runner that connects out from a person's machine and brokers its CLI logins
  (cmd/agentflow-runner/main.go).

**Nearest in the four:**

- Symphony: Committed workflows, a model per role, dreams that review earlier work, and measured
  experiments with changed agent instructions.
- T3 Code: TypeScript workflows with questions and a 'Needs you' list; an Auto mode that uses
  Codex's own reviewer.
- Orkas: Reflection that rewrites notes every 14 hours without testing them; one named agent on
  several CLIs.
- Paperclip: Experimental case workflows; a Rust runner reaching machines by SSH or sandboxes; cost
  and budgets.

**What taking it would mean.** As a rival for one application server ([the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full)), it uses Go, GORM
and MySQL, a Chinese-first chat UI and prompts, 519 commits in four weeks, and code kept in step
with an internal upstream (docs/upstream-sync.md). Lifted into the Symphony, it would give formats
and ideas. Gate decisions record no approver.

**Verdict: read for ideas.** This project received 3/3 votes as a rival for one part and 0/3 as an
addition to the four together. 3 of the three judgments on the first question and 1 on the second
were marked borderline. The instruction-change loop is optional per pipeline. Replay requires
repository-free historical inputs and limits the workflow to agent and approval nodes. Evolution,
its canary and release or rollback require activation. The Symphony already runs measured
instruction experiments. The replay and canary design can be studied from source. Their incremental
cost and effect on later task outcomes were unmeasured. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### gastownhall/gascity — read for ideas

Read at `4a26000` (2026-12-02) from a clone of its newest commit only, because of its size; its 441
commits in the four weeks before were counted in a separate clone of the history. Licence: MIT.
About 915,000 lines of non-test Go and a 65,000-line React dashboard.

**What it is.** One Go binary, `gc`, that installs a machine supervisor and runs 'cities': per city
a controller keeps agent sessions at their configured state, a dispatcher with no model runs control
steps, and a local API serves a dashboard. Work is 'beads' in a store, by default the `bd` CLI over
a Dolt SQL server. A process is a 'formula', a TOML step graph compiled into beads. Sessions are
harness TUIs, by default in tmux: 18 harness profiles by the sheet's count of its code (its README
names Claude Code, Codex, Gemini and 'other agents'); other runtimes include Kubernetes pods, SSH
and a T3 Code bridge that needs a T3 Code fork.

**What it adds that none of the four has:**

- A workflow as declarative data (formula v2): steps with needs, check scripts, retry, timeout,
  drain fan-out and scopes, compiled to store records; checks follow a fixed exit-code protocol (0
  passes, 75 re-runs without spending an attempt, 78 holds the step, another non-zero exit carrying
  a typed infrastructure error on standard error retries without spending a semantic attempt, and
  other failures spend an attempt) (docs/reference/specs/formula-spec-v2.md). Its spec lists parts
  accepted but inert (until-loops, gate types other than human, waits_for modes), and `extends`
  drops advice, pointcuts and some compose rules.
- Packs of agents, formulas, orders and skills fetched from a git URL, pinned by commit in
  packs.lock and imported into one project or a whole city (docs/reference/specs/pack-spec.md).
  Paperclip's plugins already ship versioned agents, routines and skills; the git source, commit pin
  and per-project scope are new.
- Harness profiles as one data table of commands, resume and permission flags
  (internal/worker/builtin/profiles.go).

**Nearest in the four:**

- Symphony: one committed [workflow] per project; Claude Code or Codex; token usage and a cost
  estimate per task.
- T3 Code: server-run TypeScript workflows behind a Labs flag, with retries, child runs and a 'Needs
  you' queue; ACP harnesses; thread control over /mcp with no fork.
- Orkas: scheduled automations; an agent marketplace.
- Paperclip: plugins that ship agents, routines and skills; SSH, sandboxes and a Kubernetes mode;
  budgets.

**What taking it would mean.** Formats, not code (Go over Dolt, fast-moving): the formula v2 spec,
the pack and lock format and the exec session-provider protocol could be mirrored in the Symphony's
Rust server and PostgreSQL. It has no spend budget, no memory layer and no decision record; its diff
view is tinted text; this repository serves one operator per machine, and whether its hosted service
lets several people share a city is not confirmed.

**Verdict: read for ideas**, for the formula format, commit-pinned packs and the harness table.

### github/gh-aw — read for ideas

Read at `a81a56c` (2026-12-02) from a clone of its newest commit only, because of its size; its
about 1,500 commits in the four weeks before were counted in a separate clone of the history.
Licence: MIT (copyright GitHub, Inc.); the firewall and MCP gateway it pulls in by version are other
repositories whose licences were not read.

**What it is.** A GitHub CLI extension and compiler. A workflow is Markdown with YAML frontmatter;
`gh aw compile` validates it and writes a GitHub Actions lock file whose jobs are activation (role
checks), agent (the harness, read-only), detection (a second model run), safe_outputs (applies the
writes with scoped permissions) and conclusion. Built-in engines are Claude Code, Codex, Copilot
CLI, Gemini CLI, Antigravity and Pi; others are added by a Markdown engine definition. It has no
server or database: state lives in GitHub (branches, issues, Actions). About 658,000 lines of Go and
JavaScript.

**What it adds that none of the four has:**

- A model scan of an agent's output and patch before its writes are applied. The agent job holds
  read-only credentials and asks for writes as typed safe outputs (counts, title prefixes, allowed
  labels); a detection job scans them, and safe_outputs runs only if detection succeeds
  (pkg/workflow/threat_detection_job.go; pkg/workflow/safe_outputs_config_types.go). Not every write
  waits: upload_assets and push_repo_memory hold contents: write and do not always depend on
  detection. Each scan is a second paid model run (default cap 400 AI credits).
- A workflow installed into another repository with a source field and updated by a 3-way merge that
  keeps local edits, optionally as a PR (pkg/cli/add_command.go; pkg/cli/update_merge.go). Its
  safe-update check of new secrets and actions is a compile-time warning that `--approve` clears all
  at once.

**Nearest in the four:**

- Symphony: delivery through a separate least-permission GitHub App that pushes and merges only
  after independent stamps; tokens and cost per task; upstream import by merge for the whole
  repository.
- T3 Code: TypeScript workflow files; harnesses through ACP.
- Orkas: scheduled automations; a quality gate re-run on each agent and skill update.
- Paperclip: typed, rechecked agent tools and a runner with no broad key; opt-in per-run egress
  allowlists; plugin upgrades held until an operator approves new capabilities; budgets with a hard
  stop.

**What taking it would mean.** Ideas and written specs (safe outputs, the safe-update manifest,
aw.yml packages), not code: it is bound to GitHub Actions, GitHub tokens and its firewall
containers, and moves at about 1,500 commits in four weeks. The scan would fit in front of the
Symphony's delivery dispatch.

**Verdict: read for ideas.** It has no board, chat, desktop app or server of its own, so a full
mapping would mostly record absences.

### nrslib/takt — read for ideas

Read at `238ee2b` (2026-12-02), 211 commits in the four weeks before, from a clone that reaches back
to 2026-11-05. Licence: MIT. Published on npm as takt 0.78.0; about 250,000 lines of TypeScript.

**What it is.** A CLI that runs YAML workflows (plan, implement, review, fix) on queued tasks, each
task in its own git clone, with an Ink terminal UI, a localhost Web UI, Slack, an MCP server and an
ACP endpoint. It has 11 provider adapters by the sheet's count of its code (Claude Agent SDK, Claude
Code headless and in tmux, Codex, OpenCode, Pi, the DeepSeek harness, Copilot, Cursor, Kiro, Devin);
its README names ten harnesses. Each step gets one provider-neutral permission mode (readonly, edit,
full) mapped to each harness's own flags. State is YAML and JSON files; one person per install, with
Slack as the only shared surface.

**What it adds that none of the four has:**

- A declarative step format: each step names persona, policy, knowledge, instruction, an output
  contract of named report files and a permission mode, and rules whose next step is picked by a
  judgment phase reading the reports, with aggregate conditions over parallel reviewers and command
  gates. Provider and model stay out of the file, in runtime.yaml, so one pipeline runs on any
  harness (src/core/models/workflow-schemas.ts; src/core/workflow/status-judgment-phase.ts).
- Layered prompt facets: a facet is looked up in the workflow's package, then the project, then the
  user folder, then built-ins, so a persona written once serves every project; packages install from
  GitHub as @owner/repo (src/infra/config/loaders/workflowPackageScope.ts).
- Narrow: a question type that says why a person is needed (routine, permission, irreversible,
  agreement, humanTask, humanFact, unsure), with options and a recommendation
  (src/infra/goals/schema.ts). The grant scope recorded with an answer is read by no code.

**Nearest in the four:**

- Symphony: fixed roles and statuses in skills, a committed [workflow], a harness and model per
  role; asks and decision cards.
- T3 Code: TypeScript workflows with typed step output and a 'Needs you' queue.
- Orkas: one agent's instructions per spec, global to the account; prompt assembly with a project
  policy layer.
- Paperclip: prose case workflows; named agents with harness and model; a weekly Reflection Coach,
  which its opt-in loop analysis (a post-run report proposing workflow changes) matches in shape.

**What taking it would mean.** The step schema, the facet folder layout and lookup order, and the
permission mapping table could be adopted as a format the Symphony reads and runs over its board.
The code could not be lifted. It is file-based for one person; one maintainer wrote most commits,
and much of its documentation is in Japanese.

**Verdict: read for ideas.** This project received 1/3 votes as a rival for one part and 0/3 as an
addition to the four together. 3 of the three judgments on the first question and 0 on the second
were marked borderline. Its one-person command-line tool stores work in files. The workflow format
can be studied on its own. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### owainlewis/machinist — read for ideas

Read at `dc1192e` (2026-12-02), 519 commits between 2026-11-14 and 2026-12-02. Licence: MIT. About
45,600 lines of non-test source.

**What it is.** One Go binary that is control plane, runner daemon and agent wrapper. The control
plane (SQLite or PostgreSQL, an embedded React UI, MCP, Linear and GitHub Issues intake, cron) hands
runs to runners that dial out and run them on a machine, in a hardened Docker container (optionally
gVisor) or as a Kubernetes Job. A pipeline is YAML steps (shell, agent, gate, trigger); an agent
file is Markdown with harness and model front matter. Harnesses are Claude Code, Codex, Pi and
Antigravity, all headless: three with their permission bypass flags, Pi with no permission flag.
Several people sign in as admin, member or viewer. Tokens and cost come from each harness's own
report; Codex and Antigravity are flagged cost unknown, and there is no budget.

**What it adds that none of the four has:**

- A tripwire in Go that overrides the LLM merge judge: whatever the model said, a diff touching
  workflows, the merge policy, SQL migrations or adding skipped tests goes to human review
  (internal/ship/tripwire.go). An observe mode posts the gate's verdict and an outcome label on
  every PR without merging. Its docs say the policy is read from the default branch so a branch
  cannot relax it; only the agent's prompt does this, and that agent runs with permissions bypassed
  in the PR branch's workspace.
- A gate that saves a git checkpoint (base SHA, commits, uncommitted diff) in the database, frees
  the runner slot and resumes on any runner, or restarts a failed run from a chosen step
  (internal/runner/checkpoint.go).
- Harnesses and models compared by outcome: success, PRs opened and merged, human touches per merged
  PR, tokens and cost (internal/tickets/stats.go).
- Narrow: `extends` inserting steps around a named step, and `on_merge` chaining
  (internal/factory/factory.go).

**Nearest in the four:**

- Symphony: a committed [workflow]; an LLM assessor whose stamps let low-risk work land unreviewed,
  with check paths handed to it as guidance; cost by task and role.
- T3 Code: user-global workflow files with agent steps, PR merge and questions; cost by provider and
  model, not by outcome.
- Orkas: scheduled automations; shared projects with members.
- Paperclip: a runner that dials the server; controller checkpoints in PostgreSQL and sandbox
  snapshots; cost per issue tree and agent with budgets.

**What taking it would mean.** Small pieces could be ported by reading: the tripwire (about 200
lines) and the harness usage parsers. Its jobs-and-runs model has no board, decision record, memory,
chat or diff view to map onto the Symphony, and its pace (a redesign merged 2026-11-14) would make a
port drift.

**Verdict: read for ideas.**

### the-open-engine/zeroshot — read for ideas

Read at `d9eed2c` (2026-12-02), 235 commits in the four weeks before. Licence: MIT. About 229,000
lines (Rust, a React graph editor, a Python SDK).

**What it is.** A pipeline engine for coding agents. A run is a graph (JSON GraphSpec), an input and
a plan binding each node to a harness, provider and model. A local UI serves a profile editor and
run history; a target server speaks JSON-RPC over WebSocket and ships as a Docker image and Helm
chart. Seven harness adapters (Claude Code, Codex, Copilot, Pi, Antigravity, OpenCode, Hermes), each
pinned to a CLI version range. A request node pauses its branch; a person answers questions across
runs from `zeroshot inbox`, validated against the node's declared output. It counts tokens only: no
money cost and no budget. A self-hosted target has no sign-in; multi-user features belong to a
hosted Platform not in the repository.

**What it adds that none of the four has:**

- A static check of a graph before any agent starts: typed data bindings between steps, a proof that
  loops end (visit and attempt bounds), reachable branches and closed diagnostic codes. It is a
  module of about 7,800 lines inside the server crate, not a crate of its own
  (crates/openengine-cluster-server/src/graph_verifier.rs).
- Active Memory, on by default: after a run, a postmortem must keep, adapt, retire or defer every
  supplied lesson, and defers a change when the lesson's source commit is not an ancestor of the
  current one. Lessons are scoped by file, folder, identifier, keyword group or graph node, picked
  by an index score with no model call and injected at matching tool calls: fully on Claude Code and
  Codex, differently or later on the other harnesses (zeroshot/src/active_memory/retrieval.rs).
- Narrow: permission prompts bypassed only when the user set no policy
  (zeroshot/src/harnesses/adapters/core/claude/permissions.rs).

**Nearest in the four:**

- Symphony: a committed [workflow] validated for reachability and retried cycles, without typed
  bindings or a termination proof; dream tasks; asks; fixed permission flags.
- T3 Code: per-user TypeScript workflows with no static check; questions under 'Needs you'.
- Orkas: per-agent notes and skills from background reflection, injected whole each turn.
- Paperclip: a weekly Reflection Coach; harness and model per named agent; prompts auto-approved by
  default; restrictive mode requires administrator decisions; budgets.

**What taking it would mean.** The verifier could be vendored, but a dependency takes the whole
unpublished server crate as a git pin. With SQLite and Restic stores and no task, board or people,
as a backend it would be a second store.

**Verdict: read for ideas.** This project received 1/3 votes as a rival for one part and 0/3 as an
addition to the four together. 2 of the three judgments on the first question and 0 on the second
were marked borderline. Its verifier and Active Memory can be compared with the Symphony’s workflows
and dreams. A harness per role, shared pipelines and resume already have counterparts among the
four. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### jedarden/needle — read for ideas

Read at `bb63528` (2026-12-01); at least 71 commits since 2026-11-08, as far back as the clone
reached. Licence: MIT. About 134,000 lines of non-test Rust. GitHub is a read-only mirror of a
self-hosted Forgejo.

**What it is.** A headless worker loop for coding-agent CLIs with no server and no UI. Each worker
is a `needle run` process in its own tmux session that selects, claims and dispatches 'beads' from a
shared bead store to Claude Code, Codex, OpenCode or Aider, as one-shot runs with permission prompts
switched off; all workers share one checkout. When no bead is claimable, a worker walks 'strands':
Reflect consolidates learnings, Weave and Pulse file new work from documentation gaps and code
health, Unravel proposes alternatives for beads blocked on a person. Each attempt records tokens and
estimated cost per bead, worker and model (no usage means not costed, never zero); daily spend
limits are off by default. One operator per machine.

**What it adds that none of the four has:**

- Mechanical checks on generated work before it is filed: a Weave candidate is dropped unless each
  cited evidence item verifies at HEAD, or as a near-duplicate of an open, recently closed or
  earlier item; filed work is held for a person by labels (src/strand/weave/candidate_filter.rs).
  The Symphony's dream does duplicate and evidence checks by instruction and review, not in code.
- A shipped-work gate for workers sharing one checkout: unpushed commits attributed by patch-id and
  by a commit scope naming the bead (src/validation/shipped_work.rs).
- As a design with tests only: a per-change impact receipt that recomputes a declared measure over
  the exposed cohort against a baseline and holds when another change touched the cohort
  (src/learning/improvement/receipts.rs). Nothing in the shipped code writes a receipt; the
  improvement loop defaults to shadow and admits only its L4 proposals.

**Nearest in the four:**

- Symphony: dream tasks filed after a count of closed tasks; experiments with trial and control arms
  read by a sequential test; independent review and a tests stamp.
- T3 Code: usage from several harnesses, by provider and model.
- Orkas: background reflection and learned skills, unapproved.
- Paperclip: a weekly Reflection Coach whose proposals need confirmation; instruction history with
  restore; cost per run and task, with unknown usage shown as incomplete.

**What taking it would mean.** Small pure pieces could be read and ported to the Symphony's Rust:
the candidate filter, the commit attribution, and usage parsers for Codex, OpenCode and Aider. The
receipt envelope could shape a rule-change card. It is written for one operator's fleet, and ADR-025
says the strand runner is to be replaced.

**Verdict: read for ideas**, for the candidate filter and, as a design only, the receipt.

### fabro-sh/fabro — read for ideas

Read at `526d61b` (2026-11-20), 35 commits in the four weeks before. Licence: MIT.

**What it is.** One Rust binary (CLI, API server and per-run worker, SQLite) with an embedded React
app. The process is a graph in Graphviz DOT with loops, parallel steps and human gates, run in
container or cloud sandboxes. Its engine, Petri, is a separate embeddable Rust library
(lithoscomputer/petri).

**What it adds that none of the four has:**

- The whole pipeline is compiled and checked before any agent starts; unknown models refuse the run
  and the admitted graph is what runs and resumes (lib/components/fabro-petri/src/check.rs).
- A CSS-like model stylesheet that picks model, provider and effort per step, frozen with its
  fallback chain at admission (docs/public/workflows/stylesheets.mdx).
- Checkpoint commits with trailers naming run and step, pushed to a run branch
  (lib/components/fabro-petri/src/checkpoint.rs); a circuit breaker on a repeated failure signature
  (docs/public/execution/failures.mdx).

**Nearest in the four:**

- Symphony: A committed workflow of task states, validated and hashed; a model per role, not per
  step.
- T3 Code: TypeScript workflows with a model per agent step; turn checkpoints in hidden refs with
  rewind and fork.
- Orkas: Ordered model fallback; a watchdog on silent CLI runs.
- Paperclip: Its Pipelines experiment was removed in v2026.1106.0; nine cloud sandbox providers; a
  cost ledger and budgets.

**What taking it would mean.** Petri is the one part that could be embedded in a Rust server (MIT OR
Apache-2.0, a git dependency on main). Fabro runs its own agent loop and dropped direct CLI
harnesses in May 2026, so Claude Code reaches it only through ACP and Codex CLI not at all.

**Verdict: read for ideas.**

### runfusion/fusion — read for ideas

Read at `eb7eef4` (2026-10-26), 0 commits in the four weeks before. Licence: MIT.

**What it is.** Calls itself a software factory: plan, execute and review stages on a live board
with Missions, token views and agent mail, on PostgreSQL shared by several projects. TypeScript,
about one million lines; no commits on main since 2026-10-26.

**What it adds that none of the four has:**

- Admission of parallel tasks by declared file scope: an overlap lease held until landing, so two
  agents are not put on the same files (packages/engine/src/scheduler.ts, docs/architecture.md).

**Nearest in the four:**

- Symphony: Board stages with independent review; agent-send; one board per project.
- T3 Code: Workflows; a token budget per goal.
- Orkas: Reflection and learned skills.
- Paperclip: Tool policies with approvals, budgets; rows scoped by company in code. None of the four
  has file-scope leases.

**What taking it would mean.** One idea. Its per-project row-level security has a bypass and is not
isolation between people.

**Verdict: read for ideas.**

### doordash-oss/agentic-orchestrator — read for ideas

Read at `6bb7514` (2026-11-30); four squash commits in the four weeks before, some of them large.
Licence: Apache-2.0, contributions under the company's CLA.

**What it is.** A local Go server and an Electron desktop app that take one feature (a prompt and
one or more repositories) through fixed phases: inquire, research, design, roadmap, plan and
implement per roadmap phase, final review, publish a pull request. Each phase runs Claude Code,
Codex or OpenCode as a child process, with a model per phase; a 'Supervisor' chat drives the
server's API for the person. State in YAML, JSON and Markdown files, no database. About 217,000
lines.

**What it adds that none of the four has:**

- A review-decisions file: a person's answers to disputed findings are appended as Q/A per
  iteration, and every later review round reads it and treats it as overriding the design's
  criteria, so a settled finding is not raised again (internal/agent/review_rounds.go).
- Agent questions from four planning roles answered automatically when the agent's own confidence
  passes a per-feature threshold, and recorded as auto-picked
  (internal/session/askuser_autopick.go).
- An opt-in model screen for shell permission prompts that may only answer ALLOW or DEFER, falling
  back to the person (internal/autoreview/autoreview.go); off by default.
- Review rounds that rerun only the axes with open findings, and validators chosen by a per-feature
  risk level (internal/agent/multi_axis_review.go).

**Nearest in the four:**

- Symphony: Project-defined workflow phases with a model per role; independent review; triage that
  auto-approves cards from the owner's past verdicts.
- T3 Code: TypeScript workflows with agent steps and a 'Needs you' list; PR comments that wake a
  thread; rewind.
- Orkas: A to-do review gate; shell commands classified by risk.
- Paperclip: Experimental cases with phases; an attention feed; a cost ledger; new PR comments
  steered into a run.

**What taking it would mean.** Small ideas to port. It is Go with a file store, serves one person
with one bearer token, and its pipeline is written in code rather than configured, so it offers no
pipeline format to share between projects.

**Verdict: read for ideas.**

### cocofhu/grasp — read for ideas

Read at `9c7dd4b4` (2026-12-03), 612 commits in the four weeks before. Licence: MIT (web bundle
parts under EPL-2.0 and BSD-3-Clause). About 313,000 lines of non-test source, 142,000 of them Go.
Renamed from Approving.

**What it is.** A self-hosted web workspace that runs coding-agent CLIs in sandboxes, as a workflow
(a state machine of agent, gate and branch nodes drawn on a canvas) or as a Solo chat. A Go server
(SQLite by default, MySQL or PostgreSQL optional) holds the engine and an MCP host for agents; a
separate Go gateway with its own database starts one Docker, Kubernetes or E2B sandbox per run. Its
registry has 18 providers by the sheet's count of its code, where its README names eight; all run
with permission prompts bypassed, and questions to a person go through its own MCP tools. There is
no task record: work is a run of a published workflow, with no dependencies between runs and no
schedule. An Inbox lists every pending gate and agent question. An administrator creates accounts;
every member sees and changes one shared workspace, and decisions name the actor. A token ledger is
priced from an editable table by workflow, run, node and model; no budgets, no memory layer, no
desktop app.

**What it adds that none of the four has:**

- A role declares which typed artifacts it may read and must write; the engine freezes this onto
  each node, and a node cannot finish until its required artifacts are submitted
  (server/internal/models/capabilities.go). Narrower than it looks: T3 Code validates structured
  output, Paperclip holds a task until its PR deliverables merge, the Symphony holds a land on
  stamps; here the role declares it and it holds one step.
- A one-time link with which a person without an account reads a gate's artifacts, talks to the
  agent in a lane of their own and decides; only the full preset may decide
  (server/internal/gateshare/permission.go).
- Rollback edges that restore a checkpoint's variables under one attempt counter per run
  (server/internal/engine/route.go), and a running agent node taken over as a manual conversation.

**Nearest in the four:**

- Symphony: committed workflow with typed edges and guards; task and document diffs; cost per task.
- T3 Code: workflow files with agent steps and a Needs-you queue; usage by provider; diff viewer.
- Orkas: staged action cards.
- Paperclip: execution-policy stages; Docker and Kubernetes sandboxes; question cards answered from
  chat channels.

**What taking it would mean.** Little lifts: Go and Vue, two databases, an engine bound to its own
models. The harness registry documents the headless flags of about twenty CLIs; the capabilities
block is a contract format between roles. Its pace and server errors hard-coded in Chinese weigh
against following it.

**Verdict: read for ideas**, for the artifact contract and the gate link.

### livesport/homer — read for ideas

Read at `b2835149` (2026-12-02), 1,309 commits in the four weeks before. Licence: Apache-2.0,
published by Livesport. About 73,000 lines of non-test source, two thirds Kotlin. The repository was
created on 2026-10-20.

**What it is.** A headless job server for step pipelines; its README calls it a platform for
software factories. One JVM process (Ktor, SQLite) loads named pipelines from agent.yaml files,
takes runs from HTTP (signed webhooks included), cron or MCP, queues and locks them, and runs each
run's steps on a local, SSH, Kubernetes or pull-mode runner. A step is a shell command, a script,
Claude Code, Codex, opencode, a nested pipeline, a LangGraph graph or a step on another runner,
always unattended, with permission flags set by the pipeline's author. A pipeline is global to the
instance and reused across repositories through its inputs; there are no tasks, projects, memory or
personas. A step can ask the operator a question: a console inbox lists them, and an
ask-and-dispatch question outlives its run and starts a named pipeline with the answer. Callers are
declared in the server config, as admin or with grants per pipeline. Cost is kept per step attempt
and per run, with soft caps checked before a run starts. A Next.js console shows runs, logs, the
Claude conversation, questions and costs; no chat, diff view or desktop app.

**What it adds that none of the four has:**

- Model escalation tiers inside one LLM step: a cheaper model first, a stronger one only when a test
  on the outcome fails, every tier costed
  (app/app/src/main/kotlin/homer/app/executors/llm/TierEscalation.kt). Orkas and T3 Code fall back
  on failure, not on a tested outcome.
- Every harness attempt priced from an LLM proxy's spend endpoint keyed by the CLI session, windowed
  so a resumed session is not charged twice
  (app/app/src/main/kotlin/homer/app/infra/LlmCostResolver.kt). Without it Codex counts zero.
- Narrow: a step's environment delivered as a file over exec that the step deletes; a lock key from
  a run's inputs, shared across pipelines, that can kill the older run.

**Nearest in the four:**

- Symphony: tokens and cost per task, role and round.
- T3 Code: workflow files with agent steps, triggers and a Needs-you queue.
- Orkas: model fallback with credential rotation.
- Paperclip: a per-run cost ledger and budgets; a Kubernetes provider that idles a pod and applies
  env per exec; a routine overlap rule.

**What taking it would mean.** Nothing lifts into a Rust server; the escalation and pricing logic
are small and would be rewritten. agent.yaml with its JSON Schema is a complete step format to read.
It is single-node by design (SQLite, in-memory locks).

**Verdict: read for ideas**, for outcome-tested escalation tiers and session-spend pricing.

### aryehlev/undrift — read for ideas

Read at `def8889` (2026-11-26), its whole public history: 5 commits on 2026-11-25 and 2026-11-26,
four of them under an AI coding agent's author identity, which add all of the code. Licence:
Apache-2.0. About 12,200 lines of non-test Go. Its README calls it an early MVP.

**What it is.** A CLI that keeps a port, fork or SDK in step with the project it came from by
porting each upstream commit as behaviour, not as a merge. State is plain files in the repository: a
JSON record per upstream change and per task, and version-controlled YAML for path mappings,
recorded deviations and notes; on CI the ledger rides on an orphan branch. Each task runs in its own
worktree with Claude Code, Codex, Gemini or OpenCode, unattended with permission prompts bypassed,
or an outside agent drives it through next, claim, context, verify and complete, or MCP. A person
decides by command (skip, approve, resolve, retry), each decision recorded with actor and reason;
uncertain results wait in a needs-attention list. A change is settled only when its pull request
merges. Cost is dollars as the agent reports them (only the Claude preset parses one), capped per
run before each claim. No server, interface, sign-in or reflective memory.

**What it adds that none of the four has:**

- A per-commit ledger of upstream changes keyed by SHA, and reconciliation of a rewritten upstream
  by `git patch-id --stable` (internal/engine/scan.go). Detecting the rewrite is not new: the
  Symphony's import already stops on it.
- A porting model for code that no longer shares history with its upstream: path or symbol mappings,
  recorded deviations put into every brief as what must be preserved, and the last ten decisions on
  the same files (internal/memory/memory.go; internal/engine/context.go). This fits following T3
  Code and Paperclip after they are fused into one backend.

**Nearest in the four:**

- Symphony: an upstream import by merge commit that stops on a rewrite; decision cards; tokens and
  cost per task.
- T3 Code: a base and head proof script for its own end-to-end scenarios, stricter than Undrift's
  regression check.
- Orkas: nothing on following an upstream found.
- Paperclip: pull queues with fenced leases; budgets with hard stops.

**What taking it would mean.** The pieces are small Go tied to its file store: a rewrite in Rust,
not a lift. deviations.yaml and the Upstream-Change trailer could be adopted as they are. Its
regression check counts any non-zero exit on the base as a failure there, on test files the agent
picks; an agent result with no confidence skips the review guard; and third-party commit text
reaches agents with permission prompts bypassed.

**Verdict: read for ideas**, for the patch-id ledger and the porting model.

### vibeci/vibeci — read for ideas

Read at `03941d8` (2026-10-07) from a clone of its newest commit only, so its history was not read;
it had no commit in the four weeks before. Licence: MIT. About 21,200 lines of non-test Go on the
standard library alone, with 29 test files and an end-to-end suite run in CI.

**What it is.** A fork-maintenance robot. One Go binary, run as a daemon or a scheduled GitHub
Action, keeps a fork merged with its upstream unattended: it fetches upstream, has models review
each new upstream commit for blatant malice, merges the rest (fast-forward, git merge-tree, or a
merge agent in a Docker sandbox on conflicts or failed checks), audits the lines the agent wrote,
verifies in a clean sandbox and pushes a merge commit, or a branch for a person to merge. A second
mode keeps patch-series forks. It calls model APIs (Anthropic, OpenAI or a compatible gateway)
through its own tool loop, not Claude Code or Codex. State is JSON files, optionally a commit under
a ref in the fork. A person allows or excludes a held commit by command; alerts go to ntfy, Discord,
Slack or a webhook. It counts tokens per sync and repository; no cost, interface or sign-in.

**What it adds that none of the four has:**

- An unattended upstream merge: `keep_ours` paths where the fork always wins, a sandboxed merge
  agent only on conflicts or failed checks, models tried in order, each submission checked for
  markers, novel-line count, excluded content and dropped fork lines, then verified in a clean
  sandbox (internal/resolve/job.go).
- A separate audit model that sees only the lines the agent wrote, fenced with a random nonce,
  judging malice only (internal/review/review.go).
- Review of every upstream commit before merge, failing closed: a blocked commit is reverted, its
  lines may not return, and the exclusion survives in commit trailers (internal/resolve/exclude.go).
- Patch-series upkeep in which the harness rebuilds an agent-ported patch and checks it reproduces
  the agent's files (internal/resolve/patchjob.go).

**Nearest in the four:**

- Symphony: a manual upstream import by merge, whose review reads only the resolution; decisions
  committed to git.
- T3 Code: nothing on following an upstream found.
- Orkas: model fallback on call errors.
- Paperclip: sandboxes; a model screen of tool results for prompt injection.

**What taking it would mean.** It could be run as it is, in branch mode, on the fusion's own forks
of T3 Code, Paperclip and Orkas, with model API keys and a sandbox image that has their toolchains
(only Go is provided); this was not tried. Or the Symphony could build an upstream task on its
pattern around its own harnesses. Its decision record in git is not an addition.

**Verdict: read for ideas**; a trial as it is, in branch mode, is open.

### brandonroberts/graft — read for ideas

Read at `c8b3ad6` (2026-12-01) from a shallow clone; 158 commits in the four weeks before, counted
from GitHub's commit list. Licence: MIT. About 18,700 lines of non-test TypeScript.

**What it is.** A CLI and library that keep local modifications to upstream software (a patch on an
npm, Cargo, Go or PyPI package, or a git fork) working across upstream releases. Each modification
is described in .grafts/<id>/graft.md. `graft sync` is a deterministic pass: it picks the variant
for the target version, checks anchors against the pristine upstream, applies in a scratch folder
and records it as verified; what it cannot carry forward becomes needs-agent with a report. It calls
no model: its GitHub Action runs any agent command (its README's example is `claude -p`; its evals
have presets for Claude Code, Codex and Gemini CLI) on the sync branch, then runs sync again and
trusts only that. A person reviews the pull request or issue and confirms 'upstreamed' or 'obsolete'
flags. No sign-in, cost or interface.

**What it adds that none of the four has:**

- A per-modification intent file with required Why, Invariants, Where to look and Anchors sections
  and a dated History the tool appends; variants are added per upstream range, never edited
  (docs/spec.md). Invariants are free text: the code checks only that the section exists.
- A fit check before any agent is spent, run again after the agent as the only thing trusted
  (packages/core/src/sync.ts).
- Repo mode for a checkout that is itself the fork: a snapshot of the worktree, a rebase onto the
  new upstream in a cache clone and, when it does not fit, a branch with git merge-tree's conflict
  markers for the agent (packages/adapters/fork/src/adapter.ts). Adopting the result as a merge with
  upstream as a parent is already the Symphony's import.
- A sync.json hand-off a board could file as tasks; only fork entries carry the starting branch and
  the conflicted files.

**Nearest in the four:**

- Symphony: an upstream import by merge commit, with each conflict's side and reason written on the
  task thread.
- T3 Code: forked native libraries kept as tarballs with their source commit.
- Orkas: nothing on following an upstream found.
- Paperclip: patched packages pinned and refreshed by a bot.

**What taking it would mean.** The CLI could run as an outside tool from a board task (Node or Bun);
graft.md and sync.json are specified in docs/spec.md, marked ready to freeze. Repo mode treats a
whole fork as one graft against one upstream, so a fusion that follows T3 Code, Paperclip and Orkas
in one repository is not shown to fit. Its maintainers report running it on a product fork of T3
Code (docs/handoff.md; not re-run).

**Verdict: read for ideas**, for the intent file and the fit check around the agent.

### shuxueshuxue/spexcode — read for ideas

Read at `0948ae5` (2026-11-01); no commits in the four weeks before. Licence: MIT; a vendored
package is MIT from another repository. About 83,000 lines of non-test TypeScript and JavaScript.

**What it is.** A Node CLI (`spex`), a per-project backend, a React dashboard and an optional
Electron window over a tree of spec.md files kept in git. Each spec names in its front matter the
files or functions it governs (`code: path#symbol`). Agent sessions run in tmux panes, each in its
own worktree, through nine adapters over Claude Code, Codex, OpenCode, Pi and zcode. Session state
is SQLite; spec state is plain files. It has no task board, no cost counting, no multi-person use
and no memory layer beyond a supervisor command that drains issues, among them 'taste concerns' that
finished sessions record.

**What it adds that none of the four has:**

- A document bound to a function: unit line ranges come from Tree-sitter grammars for eight
  languages, resolved in the file as it was at each commit (packages/spec-core/src/anchors.ts).
- Drift computed from git: every commit since the spec's last version whose hunks meet the anchored
  range is an error; merges are judged by combined-diff ranges. No verdict is stored as authority,
  but a derived cache of hunk ranges is kept outside the repository under a lock, and a port would
  need it too (packages/spec-core/src/git.ts).
- Narrower: a reference-transaction hook refuses the commit until the spec is updated or a `Spec-OK`
  trailer or an empty ack commit with a reason records why it still holds, per document and per
  function (spec-cli/templates/hooks/reference-transaction; spec-cli/src/cli.ts). The hook has an
  environment-variable bypass. The Symphony's lint already requires a Consumer-Note trailer, so only
  the trigger is new.

**Nearest in the four:**

- Symphony: documents linked to tasks, not to code; a Consumer-Note trailer required by lint; a
  worktree per task over Claude Code, Codex and Pi.
- T3 Code: a worktree per thread and line comments on code diffs; nothing ties a document to code.
- Orkas: reads ranges of documents, not code units.
- Paperclip: comments anchored across document revisions; a confirmation card refused as stale once
  the document it names changes (a decision checked against a document, not a document against
  code).

**What taking it would mean.** A port, not a lift: TypeScript and WASM grammars against the
Symphony's Rust, where the tree-sitter crates would do the same work. The `code: path#symbol`
convention and the `Spec-OK: <id>` trailer could be adopted as formats, with the check in the
Symphony's landing stamps rather than in client-side hooks. **Verdict: read for ideas**, for the
anchor format and the drift computation. The rest overlaps the four, and activity stopped on
2026-11-01.

### changkun/wallfacer — read for ideas

Read at `af19d1f` (2026-10-31); no commits in the four weeks before. Licence: MIT. About 33,000
lines of non-test Go and 26,000 of client code.

**What it is.** One Go process with an embedded Vue console on loopback, for one person. Work moves
from a planning chat, whose rounds are git commits that can be undone, to a tree of Markdown specs
in the repository, to a board whose tasks run in per-task worktrees. Five harness CLIs run headless:
Claude Code and OpenCode with permissions skipped, Codex and Cursor in their own sandboxes, Pi with
a tool list; no permission prompt reaches a person. It removed automatic pipelines, retries and
scheduled starts.

**What it adds that none of the four has:**

- Staleness of a document computed from the code: each spec lists the code paths it `affects`; a
  scan flags a complete spec when git has commits on those paths after its update, and editing a
  spec marks its direct dependents and overlapping specs stale, one hop only. On by default
  (internal/spec/staleness.go, internal/spec/propagation.go).
- A cost and token budget per task (MaxCostUSD, MaxInputTokens) that pauses the task to waiting when
  reached (internal/store/models.go, internal/runner/execute.go).
- A lifecycle on a document (vague, drafted, validated, testing, complete, stale, archived) checked
  by a state machine for a person's transitions. The default task-done hook writes complete
  directly, so the testing step is entered only when the drift tester is switched on
  (internal/spec/lifecycle.go, internal/handler/specs_drift.go).
- Off by default: a drift verdict between a spec and its task's diff, classified by the server from
  counts the agent reports and written back as an Outcome section (internal/spec/drift.go). The
  Symphony's independent review already judges a diff against a brief.

**Nearest in the four:**

- Symphony: tasks listed on a document with live status; no state on a document; usage and cost
  shown, no budget.
- T3 Code: a token budget on a provider thread's goal; nothing on documents.
- Orkas: files with no lifecycle.
- Paperclip: an accepted plan turned into up to 25 child tasks in one request, which covers
  Wallfacer's dispatch of specs to tasks; a card stale when its document changes; budgets on a
  company, an agent or a project, not a task.

**What taking it would mean.** A rewrite in Rust of about 2,500 lines of spec logic, with 23 test
files to port as cases. The front matter and the seven-state graph could become a document format
beside decision cards; spec state committed to git would need a home that does not split the record
from the board in PostgreSQL.

**Verdict: read for ideas**, for the staleness scan and the per-task budget. One maintainer, local
only, no commit since 2026-10-31.

### loopyard/loopyard — read for ideas

Read at `1122158` (2026-11-17) from a shallow clone of 65 commits, all from 2026-11-12 to
2026-11-17, so its four-week count is not confirmed; no commit landed between then and 2026-12-03.
Licence: AGPL-3.0-or-later, after a one-paragraph project notice (GitHub reports NOASSERTION). About
92,000 lines of non-test code, nearly all Elixir.

**What it is.** A self-hosted Elixir server (Phoenix LiveView) with no database: state is ETS
tables, append-only logs and JSON files. An agent reads a repository, writes its Dockerfile and
Compose file and starts its databases and dev server; Claude Code or Codex agents, through ACP, then
work in that container with permissions allowed. Chats and terminals are live and shared by URL and
over SSH; an operator agent dispatches work across workspaces; agent questions become durable cards
in one inbox with Web Push. Access is one optional Basic Auth password, with no per-person accounts.

**What it adds that none of the four has:**

- An environment the agent writes per repository, tracked in git and inherited by branches. A
  validator refuses host escapes (privileged mode, added capabilities, host namespaces, devices,
  host ports, external networks, host bind mounts) when the file is written and again before compose
  runs, then adds no-new-privileges and a cap_drop list to every service, on a network per
  workspace. A stock work container hosts the harness so agents start before the app is up
  (lib/loopyard/compose/host_escape.ex, lib/loopyard/compose.ex, priv/agents/coding/setup_guide.md).
- Opt-in failover of a running Claude Code or Codex agent to another subscription account at a plan
  limit, resuming the interrupted turn and moving back when the window resets; workspace agents only
  (lib/loopyard/chat_agent/plan_limit.ex).

**Nearest in the four:**

- Symphony: a worktree per task on the host; decision cards and asks; a harness per launch.
- T3 Code: setup scripts a person writes; server PTYs shared by attached viewers, with scrollback;
  history handed to a new session on a provider switch. Loopyard adds only that SSH clients join a
  session.
- Orkas: a per-chat folder and a macOS shell sandbox; credential rotation for its own model calls
  only.
- Paperclip: execution environments and sandbox images an admin builds by hand; a broader decision
  inbox; it waits for a quota reset rather than moving accounts.

**What taking it would mean.** Text and conventions, not code: Elixir with ETS state, under AGPL.
The setup guide, the per-stack guides and the host-escape rule list are worth reading and rewriting.
It relies on a local Docker daemon, and its SSH server takes no password, so exposing it beyond
loopback needs care.

**Verdict: read for ideas**, for the agent-written environment and the account failover. It has no
tasks, budgets or memory beyond the chat log.

### aymankhan9/cloudly — read for ideas

Read at `793c3ff` (2026-11-07); 22 commits in the four weeks before, all from 2026-11-04 to
2026-11-07 by GitHub's public commit list, and none after. Licence: MIT. About 46,000 lines of
non-test TypeScript.

**What it is.** A self-hosted service on one VM: a Hono API, a Bun worker, a Next.js web app, Prisma
on PostgreSQL as store and queue. It runs Claude Code (through the Agent SDK), Codex (through the
Codex SDK), Gemini CLI or added ACP agents on GitHub repositories, each turn in a Docker container
with permission prompts allowed. Checks run after every changing turn (on by default); a reviewer
from another harness is off by default; fix rounds, CI fixes and merge follow. It also has a monthly
spend limit, lessons proposed from failures and plans run in waves. No board, named agents, roles
for people or desktop app.

**What it adds that none of the four has:**

- Secrets the agent never holds: per-secret placeholders that an egress proxy with its own CA swaps
  for the real value only on TLS connections to that secret's allowed hosts, a credential gateway
  for model keys and MCP tokens, and a sandbox network whose only exit is the proxy
  (apps/worker/src/egress-proxy.ts). The swap is bound to hosts, not to the run's repository or
  user, and the project says to admit only people one would give a shell on the VM.
- A pattern for gating a version change: replay the first prompt of up to three past merged sessions
  on the current and the new version, run the checks and install only if not worse
  (apps/worker/src/trials.ts). It applies only to added ACP agents with two switches on, never to
  Claude Code, Codex or Gemini CLI.

**Nearest in the four:**

- Symphony: experiments that keep a role's model by a sequential test on live tasks, which already
  chooses by outcome (Cloudly's Auto, a merge rate per repository and harness, is an opt-in entry in
  the web form only); tokens and cost per task, no budget stop.
- T3 Code: nothing found on routing by outcome or on secret placeholders.
- Orkas: an encrypted secret store; approval before network-egress commands.
- Paperclip: sandbox providers with egress rules; cost per task tree and budgets that block runs; a
  weekly reflection coach, which covers the lessons pass.

**What taking it would mean.** The scorecard and the trial judgment are small pure functions to
rewrite against the Symphony's tables; the proxy and gateway (about 900 lines) depend on its Docker
network and CA. Its cost comparisons mix exact and estimated figures without a flag.

**Verdict: read for ideas**, for the host-bound placeholders and the replay pattern. One maintainer;
no commit since 2026-11-07.

### diraigent/diraigent — read for ideas

Read at `c942095` (2026-10-12) from a clone of its newest commit only; no commits in the four weeks
before. Licence: Apache-2.0, set by that newest commit; the terms before it are not confirmed. About
62,000 lines of non-test Rust, 21,000 of TypeScript and 9,600 of Swift.

**What it is.** A self-hosted platform: a Rust API (Axum, sqlx on PostgreSQL 18), an Angular client
and an iOS client. Workers claim ready tasks and run OpenCode (the default), Claude Code or Codex
unattended in worktrees, or call model APIs directly, and merge by each project's git strategy.
People hold viewer, editor or manager access per project; agents hold roles with six authorities.
Decisions are ADR-shaped rows (proposed, accepted, rejected, superseded) that can spawn tasks;
verifications carry evidence but do not gate the merge; tokens and cost are kept per task. Its
playbook pipelines had been removed (migration 047).

**What it adds that none of the four has:**

- A Loki monitor that polls each project's logs, dedupes errors by fingerprint with a cooldown and
  files new ones as findings, with severity and evidence, in a person's review queue
  (apps/orchestra/src/log_monitor.rs). Webhooks turned into queued work are already in Paperclip's
  routines and in T3 Code.
- Two details of MCP approval: approval pinned to a configuration revision by a database check
  constraint, and a broker that rediscovers a tool before each call and refuses it if its definition
  changed (apps/api/migrations/048_mcp_servers.sql; apps/orchestra/src/mcp/broker.rs). Paperclip's
  tool catalogue, risk levels and policies are broader; here only Claude Code uses MCP.
- Split storage, worth reading for its stated costs: PostgreSQL keeps access, states and routing
  while task bodies, decisions, diffs and logs live on an assigned worker's SQLite; the owner must
  be online, with no failover (docs/orchestra-project-storage.md).

**Nearest in the four:**

- Symphony: a board with review and the owner's word; decision cards in documents in git, with
  threads; stamps required before landing; a per-task diff; Rust and PostgreSQL.
- T3 Code: an OpenCode driver; webhook tasks and a PR watch.
- Orkas: a to-do review gate; shared projects in its commercial build only.
- Paperclip: an attention feed; agent decisions; human roles and grants; an MCP tool catalogue with
  risk levels and policies.

**What taking it would mean.** It shares the Symphony's stack, but its modules sit on its own
database trait and tenant model, so the small pieces (the monitor loop, the constraint, the broker
check) would be rewritten against the board store. Its merge path has no evidence gate, so its
review model is not one to adopt.

**Verdict: read for ideas**, for the error monitor, the revision-pinned MCP approval and the warning
in split storage. No commit since 2026-10-12.

### gfx-labs/jobshop — read for ideas

Read at `177e1b9` (2026-11-26); 789 commits in the four weeks before, in a repository created on
2026-11-01, nearly all by one author. Licence: AGPL-3.0; packs and examples Apache-2.0. About 91,000
lines of non-test Go and 11,700 of client code.

**What it is.** One Go binary on SQLite or PostgreSQL with an embedded React client. Work is a graph
of tickets with blocks and waits_for edges; pools of agent sessions claim ready tickets with a lease
and fence; Starlark workflows run steps across pools with retries and escalation; triggers include
scans for stuck work; packs of pools, prompts, triggers and workflows load into several projects
with variables, from local folders, not pinned. An agent is any ACP command, each session a detached
process in a worktree, with bubblewrap on Linux. There is no Claude Code or Codex adapter in the
repository: the code is tuned for one ACP agent, and Claude Code or Codex would need an outside ACP
bridge (not confirmed). No cost per task, no diff view, no desktop app.

**What it adds that none of the four has:**

- A gate that checks every memory edit after the fact: baseline metrics of the scoped pools over a
  window before it (7 days by default), then, after 20 runs or 72 hours, recurrence of the cited
  problem and the retries, escalations and review findings per step; an edit that did not help is
  restored and its learnings rejected (pkg/knowledge/gate.go). The windows are not randomized, where
  the Symphony's experiments measure chosen trials with randomized arms.
- Learnings the engine records itself, scoped global, repository or pool and expiring after 14 days
  by default, from failed steps, request-changes reviews, escalations, reverts and every human
  answer to a question (pkg/orchestration/control/learn.go). A curator agent marks duplicates.

**Nearest in the four:**

- Symphony: task dependencies and waits; asks; staffing and reaping; dreams after a count of tasks,
  and experiments.
- T3 Code: scheduled and webhook tasks; ACP through a bridge.
- Orkas: background reflection and per-skill correction rates, with no rollback; a behaviour signal
  log that is a partial precedent for the learnings.
- Paperclip: blockers; an attention feed and decision queues; a liveness sweep that covers the scan
  triggers; company packages; a reflection coach.

**What taking it would mean.** Logic to port, not code: pkg/knowledge is about 1,100 lines and its
decision functions are pure, and the repository carries AGPL-3.0. The learning and memory-edit
records could become board tables. At about 30 commits a day, with renames of core terms, following
it upstream would be costly.

**Verdict: read for ideas**, for the memory-edit gate and the learnings the engine records.

### kabiro-org/kabiro — read for ideas

Read at `65bd705` (2026-12-01); its public history is seven commits over two days, published in
bulk, in a repository created on 2026-11-30. Licence: Apache-2.0; seven starter skills are copied
from outside repositories whose terms were not all checked. About 236,000 lines of non-test
TypeScript and Go.

**What it is.** A self-hosted factory on Kubernetes: TypeScript on Bun and Node (Drizzle on
PostgreSQL, SSO and SCIM sign-in), Go services in each sandbox, and sandboxes from a separate
project, agent-substrate/substrate (gVisor or microVM). A board of epics and tickets runs from
requirements to an approved design revision, coding, verification at one commit, an independent
review agent with browser QA, and delivery to staging. One inbox lists what waits for a person.
Roles are administrator, project manager, developer and contributor; budgets cap coding per month.
OpenCode is the only harness it runs; an outside Claude Code or Codex can take over a ticket's
editing and submit a commit over its MCP endpoint, without approval rights.

**What it adds that none of the four has:**

- A learning loop that checks its judge on fixed calibration cases and writes typed, digest-guarded
  edit proposals (skill instructions, wiki pages, input instructions) that a person applies,
  dismisses, turns into a ticket or rolls back. With 'automatic Skills', off by default, it adopts
  edits to planning-skill instructions with no person deciding, after a trial that replays two
  problem cases and one control case with the edited and the baseline text, and can revert one by a
  'recover' trial (apps/kabiro/src/learning/;
  packages/conversation-domain/src/learning-comparison.ts).
- Monitoring webhooks per project whose incidents a model diagnoses into a prepared ticket or, under
  a standing delegation a person granted, a fix carried to delivery, with the delegation recorded on
  the approval (packages/db/src/schema/monitoring.ts;
  apps/kabiro/src/delivery/controller-approval.ts).

**Nearest in the four:**

- Symphony: the owner approves an exact commit and every stamp stands at one tip; dreams;
  experiments, the live A/B half of such a trial; tokens and cost, no budget.
- T3 Code: merges and reviews pinned to a head; webhook tasks.
- Orkas: reflection that rewrites notes without a person deciding.
- Paperclip: a card bound to a document revision; decision queues; member roles; budgets with a hard
  stop; instruction candidates.

**What taking it would mean.** Little code lifts: the loop is tied to its schema, database triggers
and model framework. Its PostgreSQL constraints show how to hold approval rules in the database, a
different mechanism for a capability the Symphony has in code. The proposal schema and the replay
plan are small zod schemas a dream could adopt.

**Verdict: read for ideas**, for the calibrated, reversible learning loop and the delegated incident
path. Nothing was run, so none of it is measured.

### kunci115/tasklane — read for ideas

Read at `d1b752e` (2026-12-03); 231 commits in the four weeks before, its whole history since
2026-11-09. Licence: Apache-2.0; its roadmap says some designed parts are in an edition not in the
repository. About 36,000 lines of non-test Rust and 6,600 of Python plug-ins.

**What it is.** One Rust daemon (axum, sqlx on PostgreSQL) serving an HTTP API, a server-rendered
web console and an MCP endpoint. It turns GitHub issues into reviewed pull requests through triage,
planning, developer and reviewer runs. Claude Code runs unattended with the checkout's settings not
loaded, a fixed tool list per role and slash commands disabled, and by default it is refused outside
a container with cap-drop ALL, a read-only root and an egress allowlist; other CLIs such as Codex
run through a generic engine that cannot limit their tools or report tokens. The queue uses SKIP
LOCKED, leases and fencing tokens. Each ticket has a token budget on a cost-weighted count, with no
dollar figures. Its README says several features (own accounts for several people, more than one
approver, Codex over MCP) were tested against stand-ins only.

**What it adds that none of the four has:**

- A risk level computed by fixed rules from the branch's real diff (built-in protected paths such as
  .github/, migrations, Dockerfile, .env, .claude/ and CLAUDE.md, plus changed-line and byte limits)
  and from keywords in the ticket; a model may raise it but never lower it; when a person must look,
  the approval is bound to the sha256 of that diff
  (crates/tasklane-orchestrator/src/steps/develop.rs; crates/tasklane-core/src/level.rs). The diff
  rules raise a change to level 2 at most, so they never require the owner, and full mode without
  ask_on_risk asks nobody, a stranger's issue included.
- A repository rules file, .tasklane.yml, that can only tighten what the operator set and is itself
  a protected path (crates/tasklane-orchestrator/src/ctx.rs).

**Nearest in the four:**

- Symphony: the owner approves an exact commit SHA; paths reported to an assessor that chooses
  stamps; a settings check that is a fixed rule, but only to waive review.
- T3 Code: Claude Code in dontAsk mode for some policies.
- Orkas: approval per command, not bound to a hash.
- Paperclip: destructive tool approval bound to an argument hash; a fenced task queue; strict MCP
  config and an opt-in egress sandbox for Claude Code.

**What taking it would mean.** The same language and store as the Symphony: tasklane-core's path,
floor and level modules are small pure Rust and check_diff is about 50 lines, adaptable as a gate
that decides whether the owner stamp is needed. Its keyword table is tuned to one team's words.

**Verdict: read for ideas**, for the fixed-rule risk gate and the hash-bound approval.

### the-cloud-clockwork/agentihooks — read for ideas

Read at `ad84f004` (2026-12-03); 739 commits to main in the four weeks before, each a promotion of
its development branch. Licence: MIT. About 281,000 lines of non-test Python, in about 12,800
tracked files.

**What it is.** A Python package that installs itself into the configuration homes of Claude Code,
Codex and Copilot CLI, then launches and supervises them. An MCP server registers 31 tools; a ledger
web server lists work and a derived queue of what waits for the operator. In swarm mode a controller
holding a Redis lease staffs role agents every minute against a task ledger, under Docker Compose or
a Helm chart. Tokens per task exist only as optional Langfuse traces; there is no money figure per
task, no diff view, no desktop app, and one operator.

**What it adds that none of the four has:**

- A config home per named agent: one profile chain in git (persona, rules, skills, agents, commands,
  MCP servers) rendered into a separate Claude Code home and Codex home, with a digest stamp that
  marks a stale home and launches pinned to bundle commits (scripts/profiles/render.py). For the
  master role the Codex persona is a rewritten copy, not a link; Codex agents keep only name,
  description and instructions; settings and permissions stay one native layer per harness.
- Launch placement across several Claude and Codex subscription accounts: quota left sets a session
  cap by bands, then the free slot with the fewest sessions and earliest reset wins
  (scripts/routing/place.py, scripts/session_bands.py). Quota is read from undocumented endpoints.
- Narrower: an operator-confirmed correction withholds a rule passage in every rendered persona
  across repositories until it is fixed; outside a swarm it counts as confirmed with no operator
  step (hooks/context/quarantine.py).

**Nearest in the four:**

- Symphony: init installs one set of skills and allow rules per project; no named profiles; a
  harness per launch, no account choice.
- T3 Code: several provider instances, each with its own home and accounts; no profiles kept in git.
- Orkas: named agents in agent.json, global to the account; credential rotation on failure.
- Paperclip: an agent's instructions and skills delivered per run to each harness, a managed
  CODEX_HOME per agent, and a person choosing the account per agent; it waits for a quota reset.

**What taking it would mean.** Formats, not code: the profile folder layout and the projection in
render.py and codex_target.py (not the stale docstring in scripts/targets/__init__.py) could shape
named agents kept in git and selected at launch by CLAUDE_CONFIG_DIR or CODEX_HOME. Its pace makes
following it costly.

**Verdict: read for ideas**, for the per-agent config homes and the placement by quota. Whether the
swarm works end to end is not confirmed.

### williamjaackson/forklift — read for ideas

Read at `0b04dbb` (2026-12-02); its whole history is 11 commits since 2026-11-22, rebuilt once on
2026-11-25. Licence: MIT. About 4,200 lines of non-test TypeScript.

**What it is.** A CLI, a Docker image and a composite GitHub Action that keep a fork merged with its
upstream. It drives git (2.38 or later) and gh, with no server or database. Rules in forklift.yaml
(drop, ours, regenerate, forbid, verify) settle conflicts; what remains goes to Claude Code, Codex
or any command, run unattended with an allowed tool list. Merge commits carry Forklift-Upstream and
Forklift-Status trailers. Its maintainers keep a rebranded fork of T3 Code with it, whose history
shows one landed Forklift merge. No tasks, roles, people, cost or memory.

**What it adds that none of the four has:**

- A re-check of the agent's merge from git objects alone: the publisher compares the tree with git
  merge-tree's own result, redoes the drop, ours and forbid rules, rejects breaches and sends to
  review only the paths nothing explains, shown as a remerge-diff (packages/core/src/inspect.ts). It
  trusts the builder's report of the checks, and a regenerated file always counts as judged.
- A binary search of upstream's first-parent history for a commit no rule can merge; the clean
  prefix before it lands and an issue names the commit (packages/core/src/plan.ts). It assumes a
  commit stays blocked once one is, so it can skip an earlier blocked commit; the landed prefix is
  still tested.
- Rules held after every agent or command step: a check cannot change the merge, a regenerate
  command changes only its own files, and nothing restores a dropped path or edits forklift.yaml
  (packages/core/src/merge.ts).
- Opt-in: a build and publish split joined by a git bundle, the publish side running no fork code;
  short-lived read access needs a GitHub App (packages/core/src/handoff.ts). Paperclip already keeps
  GitHub credentials from untrusted runs, so only the bundle handoff with a re-check is new.

**Nearest in the four:**

- Symphony: a weekly upstream import by hand, delivered as a merge commit; its land already runs git
  merge-tree to check that conflicted paths are documents only.
- T3 Code: updates a PR branch by merge or rebase; turn diffs leave out files a merge brought in.
- Orkas: nothing on following an upstream found.
- Paperclip: nothing on following an upstream found; GitHub credentials withheld from low-trust
  runs.

**What taking it would mean.** It can run as it is, as an outside tool, against the fusion's fork of
T3 Code; that is the cheap test. The judged-path test, rewritten in Rust, would sit beside the
Symphony's merge-tree code in crates/tasks/src/land/.

**Verdict: read for ideas**, for the judged-path re-check and the clean-prefix landing.

### flieber-inc/devcake — read for ideas

Read at `d8ba171` (2026-11-19) from a clone shallow by date; one commit since 2026-11-04 and none
after it to 2026-12-03. Licence: GPL-3.0. About 76,600 lines of non-test source, mostly Python, by
the sheet's count.

**What it is.** A self-hosted service in Docker Compose for one operator. It polls Linear, GitHub,
GitLab or Gitea Issues and turns labelled tickets into staged runs in containers: onboard, plan,
execute, review, then a merge a person does by default. Mission state lives on the tracker as
labels; the app keeps files, no database. Six harnesses run unattended with prompts bypassed: Claude
Code, Codex, Grok Build, Pi, OpenCode and Qwen Code. Dev Types staff each stage with a harness,
model, prompts and skills, globally or per board. Cost is kept per run from an operator rate card,
native, estimated and effective apart; no budgets. One admin login; no chat, diff view, desktop app
or decision record.

**What it adds that none of the four has:**

- A claims conveyor for memory: a run returns at most three discoveries, and the app, not the agent,
  commits each as an unverified `.claims/<id>.json` into the Git notebooks bound to the board or Dev
  Type. A scheduled curator mission promotes or discards them as pull requests a person merges by
  default (app/devcake/domain/claims.py, app/devcake/adapters/claims_writer.py). The curator is off
  by default, its comparative pilot is marked not yet satisfied, and its maintainers' own field
  report lists the payoff of memory as not demonstrated.
- Narrower: dispatch refuses a harness image without an ok receipt from a probe matrix (healthy run,
  auth failure, empty output, plan mode, resume) keyed to the CLI version and the app's build
  (app/devcake/staffing.py, scripts/harness_probe/matrix.py). Paperclip already pins and verifies
  harness versions; the matrix is the difference.
- Narrower: a trusted provision container clones from read-only mirrors before the agent container,
  which sees only its workspace (dagu/dags/dev-run.yaml).

**Nearest in the four:**

- Symphony: dreams after a count of closed tasks; a model per role; cost per task and role.
- T3 Code: cost by provider and model from a price table.
- Orkas: agents rewrite their own notes, unreviewed.
- Paperclip: a reflection coach whose diffs a person confirms; pinned, verified harness runtimes; an
  OpenAPI catalogue open to agents, which covers devcake's MCP tools.

**What taking it would mean.** A format and an idea, not code: the `devcake-claims/v1` record and
`.claims/` folder could serve as a lead queue beside curated notes. Its one record of use at scale
is a self-published report on its own repository (257 runs, 42 pull requests, each merged by a
person).

**Verdict: read for ideas**, for memory split into a run-written lead queue and a curated lane a
person merges.

### smithy-ai/smithy-ai — read for ideas

Read at `a50477f` (2026-11-03); no commits in the four weeks before, 111 since 2026-03-06. Licence:
AGPL-3.0; the licence of a vendored forgejo-client jar is not confirmed. About 20,000 lines of main
Java and TypeScript, by the sheet's count. Its README calls it a work in progress.

**What it is.** One Spring Boot process on SQLite that takes webhooks from Forgejo, GitHub, GitLab
and Jira and runs YAML state-machine workflows. Agent steps run Claude Code headless in a Docker
container per run; no other harness exists in code. An issue assigned to the bot is planned,
approved by a label, built and opened as a pull request, and review comments are answered. Work
lives in the forge. One admin account, no cost counting, no board.

**What it adds that none of the four has:**

- Takeover of an unattended run: a person takes a heartbeat lease and sends messages to the same
  Claude session while the run's incoming forge events are held; on release they replay, and on
  finish the workflow gets a signal first
  (orchestrator/backend/src/main/java/dev/smithyai/orchestrator/runtime/engine/RunTakeover.java).
  Held events are in memory only (lost on restart, 50 per run); each message is a separate headless
  turn that cannot steer a turn in flight; no shipped workflow handles the finish signal, so out of
  the box a person can only release.
- Narrower: on each merged pull request, architect-learn reads its review threads with commit and
  line and opens a pull request on a separate rules repository
  (orchestrator/backend/src/main/resources/workflows/architect-learn.yml). It needs an account the
  default configuration lacks, and its prompt expects two fields the workflow does not pass. The
  Symphony's dreams and Paperclip's reflection coach already turn past work into reviewed rule
  changes.
- Narrower: what the Symphony's committed [workflow] lacks: routing from forge webhooks, debounce,
  child runs across repositories in dependency waves, layered loading (built in, an operator folder,
  the repository's .smithy/workflows) and extends.

**Nearest in the four:**

- Symphony: a committed [workflow] with typed edges, guards and a database fence; asks; dreams.
- T3 Code: the agent's browser tab taken and handed back; a turn queue held and resumed.
- Orkas: steering a running turn; a lease and handback for its task browser.
- Paperclip: talk during a run; decision queues; the reflection coach.

**What taking it would mean.** Ideas, not code: Java under AGPL. Adopting takeover would need held
events stored, a finish handler and steering of a turn in flight.

**Verdict: read for ideas**, mainly for takeover with held events, secondly for the per-merge rules
trigger. Claude Code only, one admin and no cost counting keep it from more.

### mechemsi/agentickode — skip

Read at `b3a18e6` (2026-12-02) from a shallow clone; 46 commits in the four weeks before, all
dependency updates and audit fixes, 23 of them marked '(agent)'. Licence: AGPL-3.0, with a
commercial licence offered by the company and a CLA. About 50,000 lines of non-test source, by the
sheet's count.

**What it is.** One FastAPI process on PostgreSQL 16 and Redis, with a React client, that turns
issues, webhooks, cron ticks, chat commands or a button into task runs. Each run is one flow prompt:
setup, fixed data, one agent call, then a comment, a label or a status sync. Agents run as CLI
commands over SSH on registered workspace servers, from a table of command templates for Claude
Code, Codex, Aider, OpenCode, Gemini, Kimi and Copilot, plus OpenHands and Ollama; all skip
permission prompts, and whether the Codex line runs unattended is not confirmed. Tokens and cost are
estimates, from characters where the harness reports none. No sign-in, board, named agents or diff
view.

**What its README describes that the code does not do.** Step workflows of bash and agent steps with
human approval, and one run of several agents to compare, were removed (migration 044). The approval
endpoints, their timeout and the hourly PR check are unreachable, because nothing sets a run to
awaiting approval. The per-project budget and policy enforcer are called by nothing. A loop of
bounded Claude episodes (turn limits, stall and context checks, a checkpoint commit) is not wired in
(backend/services/episode_runner.py). Runs read the ChromaDB memory and never write to it.

**Nearest in the four:**

- Symphony: GitHub issues imported as proposals; token counts per task read from transcripts.
- T3 Code: workflow triggers on issues, PRs, webhooks and schedules; its runtime installed on SSH
  hosts; a checkpoint commit per turn.
- Orkas: coding CLIs found and upgraded on the local machine; a silence watchdog.
- Paperclip: webhook and schedule routines; SSH and sandbox targets with a provider pack per host;
  real cost per run; admission gates, turn limits and fresh sessions after limits.

**What taking it would mean.** Nothing to lift: Python under AGPL. The one shape left, installing
third-party harness CLIs on many remote servers as a worker user it creates, is a counter-example as
written: the worker user gets copies of root's Claude credentials and SSH private keys, which every
agent run can read.

**Verdict: skip.** What is live is covered by Paperclip and T3 Code, and the features that set it
apart are gone or unwired. Its own repository takes '(agent)' dependency pull requests that answer
scheduled audit issues, an issue-to-agent loop in use; whether agentickode makes them is not
confirmed.

### half-island-box/agt — read for ideas

Read at `52451c0` (2026-11-14) from a shallow clone; the full history has 195 commits since
2026-08-09, 8 in the four weeks to 2026-12-02. Licence: MIT. About 62,000 lines of non-test Python
and TypeScript, by the sheet's count.

**What it is.** A Python server (FastAPI, SQLite) with daemons that claim work on one or more
machines, a CLI, a browser console and a VS Code extension, for one person with no sign-in. Claude
Code, Codex, OpenCode and Pi run as headless subprocesses with prompts bypassed; custom CLIs are
added by an environment variable. Work is a chat (each turn resumes the provider's session), a YAML
pipeline (SOP), or a goal a root agent splits into child jobs. Each step keeps tokens, and cost
where the harness reports it (not Codex). An agent's AGT-ASK line parks the job until a person
answers. No board, budgets or memory beyond a goal; its README plans a desktop client, with no code
yet.

**What it adds that none of the four has:**

- A pipeline as a YAML data file: each node names an identity or provider, an input prompt, a
  declared output and its dependencies; `${node.output}` resolves to the upstream's artifacts; loops
  repeat up to a cap; the file is checked statically and edited on a canvas in VS Code
  (agt/sop/dsl.py). This is a form, not more capability: T3 Code's workflows, code behind a Labs
  flag, have triggers, retries, durable replay, typed output and a question queue.
- A typed context shared down a tree of agents: decision, constraint, fact and note entries, one
  head per key changed only by compare-and-set, shared decisions and constraints written by the root
  alone, and a bounded brief in each child's prompt whose snapshot the step records
  (agt/server/services/context_service.py). It ends with the goal.

**Nearest in the four:**

- Symphony: Claude Code and Codex launched per role; decision cards made by the owner.
- T3 Code: one session model over several harnesses; workflows with a key/value store per run.
- Orkas: named agents with specs; a CLI agent's question above the composer.
- Paperclip: one adapter contract; instructions delivered to named agents; task documents with
  numbered revisions.

**What taking it would mean.** A format and an idea: the SOP YAML and its validation (one 391-line
file) could be a pipeline file, and the goal context a design. A named agent's instructions are
written into the run's CLAUDE.md or AGENTS.md and removed after; children share their parent's
directory with no lock, so this is safe only at one run per daemon, the default.

**Verdict: read for ideas**, for the pipeline file with a named identity per node and the
goal-scoped decision context.

### vinchenkov/culler — read for ideas

Read at `9e29e98` (2026-11-21), the whole public history of 12 commits since 2026-11-14. Licence:
MIT. About 163,000 lines of non-test source, mostly Go, by the sheet's count. The first public
commit (0.1.0) adds 2,142 files and 577,842 lines at once, so the history does not show how the code
was developed.

**What it is.** A local software factory for one operator on a Mac with Apple silicon. A Go CLI,
`mc`, is the only program that writes its SQLite database, whose triggers refuse illegal task moves;
a Bun daemon starts runs by fixed rules; a loopback dashboard shows a board, a pipeline map and a
review queue with a diff view. Fixed roles take a task through: a strategist proposes, an arbiter
promotes, a worker builds, a verifier checks, a packager writes a report with evidence media. Claude
Code, Codex and OpenCode run unattended in a fresh container per run, one run per project at a time.
A person approves a packet onto a `culler` branch. No cost counting, named agents or accounts.

**What it adds that none of the four has:**

- A trigger that caps open review packets per project (default 3), so dispatch holds back upstream
  work (mc/substrate/delivery.sql). The Symphony's slots exclude work in review and its pipeline
  alarm only warns.
- Work proposed unasked from a VISION.md: a strategist proposes up to two tasks and a separate
  arbiter promotes one over the frozen pool, reading recent arbiter rejections and the person's
  cancellations (mc/verbs/directives/strategist.md).
- A provider proxy on the host for every harness, subscription sign-ins included: each run gets a
  short-lived token checked against its allowed hosts and models, the real credential comes from the
  Keychain, and no container holds a key (resident/src/provider-proxy.ts). Paperclip's hosted trial
  has the same design for one path; the reach to every harness is what is new.
- A scheduled agent that keeps a code wiki in the repository with claims tied to source lines
  (through the external OpenWiki package), merged with no decision by a person.

**Nearest in the four:**

- Symphony: a trigger-enforced workflow fence; approval of one exact commit; named blocks; a task
  diff; token counting, which Culler lacks.
- T3 Code: the diff viewer; head-pinned writes.
- Orkas: a tick that advances a backlog.
- Paperclip: fixed roles; an onboarding chat that proposes first tasks; watchdog agents that file
  issues; the trial proxy.

**What taking it would mean.** Ideas, not code: Go and Bun on SQLite-only triggers, macOS only. An
agent following it would fold in large release drops rather than readable commits.

**Verdict: read for ideas**, first for the review-queue cap, the idea nearest a gap in the Symphony.

### qarium/goga — read for ideas

Read at `84272fae7628e79024408c485495d58da747e25e` (2026-12-02); a shallow clone of the pinned
source. LICENSE and pyproject.toml state BSD-3-Clause. Counts from code: 1,734 tracked files; 47,046
source lines, excluding tests/specs, fixtures, vendor/third-party paths, dependencies, reference
repositories, build/generated output, benchmarks, protobuf bindings and lock files; unrecognized
generated copies may remain. Blank lines and comments are included.

**What it is.** Memory participation is opt-in per stage. a pipeline compiler and launcher that
combines reusable processes with project overlays and sends generated flows to an external AFM
engine. No Goga, AFM, wrapper, model or container was run. Helper names are pipeline profiles, not
persistent cross-project employees. External-engine checkpoint enforcement, runtime persistence,
cost accounting and multi-person authority were not established. Memory quality and all DSL paths
were not audited.

**What it adds that none of the four has:** - Separate a reusable pipeline from the project-specific
overlay that chooses agents, prompts and settings; behind a documented setting
(`goga/pipeline/resolve_workflow.py`). - Declare required or advisory helpers and their start,
checkpoint, completion or message engagement points; behind a documented setting
(`goga/pipeline/workflow/workflow_assistant.py`).

**Nearest in the four:** Symphony: workflow definitions and guards. T3 Code: durable workflow
definitions. Orkas: scheduled automations and named agents. Paperclip: staged execution and reusable
case workflows.

**What taking it would mean.** Declaration semantics could inform a shared pipeline format. The
Python compiler emits AFM commands and depends on its wrappers and container layout.

**Verdict: read for ideas**: Read pipeline/overlay separation and helper engagement declarations;
runtime delegation prevents treating it as a verified one-backend factory. Nothing was run.

## Known from the README

The 205 projects of this family known from repository facts and their README only. A verdict here is
a lead, never a finding, and what a row says a project does is what its README says.

### Worth a look or a watch

| Repository | Licence, language, stars, activity dates | What its README says it does | What it might add | Verdict |
|---|---|---|---|---|
| github/spec-kit | MIT; Python; 153,426 stars; pushed 2026-12-02 | Its README says it gives coding agents processes for spec-driven development, bug fixing and idea assessment through integrations with many agents. | Processes installed from catalogs as extensions, presets and bundles, with overlays that change an installed workflow without forking it and an inventory of which layer supplies each part. | **README worth a look**: for pipelines shared by projects and following an upstream, its README describes overlays and layered resolution that change a shared process locally and still take its updates, which none of the four has |
| fission-ai/openspec | MIT; TypeScript; 76,253 stars; pushed 2026-12-02 | Its README says it is a spec framework used through skills in more than 30 assistants, where a change is proposed, applied and archived into the current specs. | Current specs kept apart from change folders (proposal, spec delta, design, tasks), and a planning repository shared by several code repositories (beta). | **README worth a look**: for the record of decisions, its README describes standing specs kept apart from change folders and a spec store shared by several repositories, a document shape to compare with the Symphony's decision cards, which live inside one project |
| mattpocock/sandcastle | MIT; TypeScript; 9,371 stars; pushed 2026-12-02 | Its README says it is a TypeScript library whose run() starts an agent on a branch in an OS, Docker or Podman, or cloud sandbox and merges its commits back. | One run() call over native OS sandboxes, container images and cloud providers, with a branch strategy. | **README worth a look**: for running on cloud infrastructure, its one idea is a provider-neutral sandbox call with a branch strategy, a smaller unit than Paperclip's runner and hosted runtimes; its README is a short index of docs |
| agent-field/swe-af | Apache-2.0; Go; 1,146 stars; pushed 2026-11-23 | Its README says one API call starts planners, coders, reviewers and testers on AgentField over AForge, Claude Code, OpenCode, Codex or Command Code. | Compromise tracking: scope a run gives up is recorded as typed debt rated by severity and passed downstream, with cost by role for each build. | **README worth a look**: for the record of decisions, a run that records each scope it gave up as typed debt is one idea none of the four has; the rest is a fixed role team behind one API call |
| aeonfun/aeon | MIT; JavaScript; 801 stars; pushed 2026-12-02 | A fork-and-configure agent that runs scheduled skills headless on GitHub Actions through one adapter over ten harnesses, with its notes and logs kept in the repository. | A health skill that grades the output of each past run and files issues, and repair skills that close them by pull request, all run on CI with no server. | **README worth a look**: for dreaming tasks, its manual describes a per-run score and repair loop over the skills themselves, where the Symphony's dreams read closed tasks on a count and Paperclip's Reflection Coach proposes instruction edits weekly; none grades each run's output and files a repair. |
| plasma-ai/fractal | Apache-2.0; Python; 800 stars; pushed 2026-11-30 | A tree of agent loops, each node in its own git worktree spawning child nodes, over Claude Code, Codex, Grok Build, OpenCode and Oh My Pi, with run state and cost in one SQLite file and a terminal dashboard. | Cost ceilings per run, per iteration and per step, with a share of the budget reserved for cleanup, and caps on depth, children and descendants of a delegation tree. | **README worth a look**: for cost per task, its README describes caps at the level of one step of a delegated subtask, a share of the budget held back for cleanup, and caps on depth and children of a delegation tree. Paperclip sets dollar budgets per company, agent and project and stops runs already in progress at the limit, and a session spend ceiling for hosted runtimes, but none per step or per subtree. |
| microsoft/conductor | MIT; Python; 510 stars; pushed 2026-12-01 | Its README says it is a CLI for multi-agent workflows in YAML with deterministic routing (no model in the loop) and human gates in a browser dashboard. | A registry of shared workflows in a GitHub repository run by name or tag, tokens and cost per node and run, and a fleet view of runs waiting at a gate. | **README worth a look**: for pipelines shared by projects and cost per step, its workflow registry and per-node cost are one idea to compare; its providers are the Copilot SDK, the Claude API and an experimental Claude Agent SDK, not Codex or Claude Code sessions |
| dsifry/metaswarm | MIT; Shell; 442 stars; pushed 2026-12-01 | Its README says it is a plugin of 31 agent definitions and 15 skills for Claude Code, Gemini CLI and Codex CLI with a 10-phase workflow from research to PR. | A reflection after each round that writes patterns, gotchas and decisions to a JSONL knowledge base and proposes instruction changes for a person to approve in the same PR. | **README worth a look**: for lessons and dreaming, its README describes a reflection that lands proposed instruction changes in the repository for a person's approval, where Orkas's background review rewrites an agent's own notes; the rest is prompts |
| no-human-ai/no_human | MIT; Python; 320 stars; pushed 2026-10-09 | Its README says it takes a Jira, Linear or monday.com ticket to a reviewed PR on your machine, a second model in a fresh session reviewing each diff. | A reproduction gate (the evidence tests must fail at the merge base and pass on the new tree) and a tamper guard counting deleted tests, new skips and tautological assertions. | **README worth a look**: for what a task proves on the board, its README describes a mechanical check that the evidence test failed before the change, which the Symphony's evidence gate and independent review do not state |
| nwiizo/ccswarm | MIT; Rust; 156 stars; pushed 2026-11-07 | A Rust workflow engine for Claude Code and Codex that runs flows in YAML (plan, a quorum of assessments, implement, review, fix) in Herdr tabs, with run records, per-stage cost and replay. | Flows installed from a git URL as shared workflow packages, built from reusable personas, policies and knowledge. | **README worth a look**: for pipelines shared by projects, its README describes flow packages installed from git and composed from shared personas, policies and knowledge; its quorum only counts approvals, by its own README, so it adds little to the record of decisions. |
| mrinalwadhwa/fluent | Apache-2.0; Rust; 140 stars; pushed 2026-11-29 | A factory driven through a skill in Codex, Claude Code or Pi: observations become work items run by a Writer, Tester, Reviewers and a Learner, with a queue for people and a queue for agent capacity. | Lessons written by a Learner as project Expertise that lands in the same merge as the change it came from, and an optional post-merge review of the cumulative change that starts a corrective work item. | **README worth a look**: for the memory layer and dreaming, its README describes lessons committed with the change that taught them and a review of landed work that files its own fix, where Paperclip's Reflection Coach and Orkas's background review rewrite instructions or notes outside the change. |
| nicolasmelo1/software-factory | MIT; Rust; 48 stars; pushed 2026-11-17 | A single Rust binary that runs a catalogue of rules against a repository, each rule written as prose and as a failing check with a mutation fixture. | A rule paired with an enforced check and a fixture that proves the check fires, old violations frozen with a date the build fails on, and a guard that stops an agent from switching a rule off to get a green build. | **README worth a look**: for rules in the memory layer, its README describes rules that cannot be weakened silently and carry a proof they fire; the Symphony's RULES.md has ids and some lints but no fixture per rule, and none of the four freezes old violations with a deadline. |
| watt-mind/factory | Apache-2.0; JavaScript; 25 stars; pushed 2026-11-29 | A runtime that claims tickets from Linear or GitHub Issues, runs one agent per ticket in its own worktree over eight harnesses, re-runs the ticket's verification command and holds the merge for CI and a review. | Concurrency decided by disjoint Owned Paths globs per ticket, and friction captured in sessions turned into harness changes by a retro command. | **README worth a look**: for a task board for agents, its README says two tickets run at once only when their Owned Paths globs are disjoint; none of the four decides concurrency by the paths a task owns. Its one shared source emitted into each harness's packaging is near what Paperclip already does when it hands instructions and skills to each harness its own way and what symphony init installs for Claude and Codex. Its recap of decisions waiting on the operator overlaps the Symphony's cards and queue. |
| fubak/ultraswarm | MIT; JavaScript; 83 stars; pushed 2026-11-01 | Its README says it is a durable multi-worker coding orchestrator in Node for Codex, Claude Code, Cursor Agent, Grok and shell, with decomposition, routing, worktrees, review, transactional integration, approvals and reports. | Estimated against used tokens per CLI, model and effort, with unknown usage never filled in from the estimate; a cost cap that also bounds outside workers; routing by each worker's measured pass rate. | **README worth a look**: for cost per task across harnesses, its README describes a report of estimated against used tokens per CLI, model and effort that leaves unknown usage blank, prices from a table when a CLI reports no cost so a cap can bound it, and routing by each worker's measured pass rate. jedarden/needle, read in code, also never counts unknown usage as zero. It is a standalone Node runner with a SQLite state file, and its README names no board, decision queue or several people |
| coleam00/ai-software-factory | MIT; Python; 571 stars; pushed 2026-11-13 | A setup around coleam00/archon's shared SDLC workflow pack that turns a PRD into linked issues, builds each with an agent, lets two other reviewers decide the merge, and has a person test the release in staging. | One idea: holdout scenarios committed in the repository but fenced from every builder agent, grown with each defect that got past review, with leaks counted. | **README worth a look**: for shared pipelines and review it adds one idea none of the four has: acceptance scenarios the builders cannot read, run only through a verifier that returns a verdict, so passing review is checked against cases the builder never saw (the fence is a Claude Code hook; for Codex or Pi the folder is kept outside the repository). |
| automagik-si/genie | Apache-2.0; TypeScript; 352 stars; pushed 2026-11-30 | Skills and a CLI for Claude Code and Codex that run brainstorm, design review, plan, plan review, work and implementation review, each gate by an agent that did not do the work, with designs, plans and verdicts kept in git and task state in SQLite | A design and a plan each reviewed by a separate agent before any code, and a council that tests one decision through fixed lenses (architecture, delivery, product, security, dissent) without changing anything | **README worth a look**: for the record of decisions, its README describes reviewing a design and a plan before code and testing a decision through several lenses, which the Symphony's review of a diff and its owner cards do not do before a decision reaches the person; the rest (independent review of the commit, a kanban, tokens per lifecycle step, a review of traced sessions that proposes rule changes) the Symphony and Paperclip already have. |
| sahil87/fab-kit | MIT; Go; 35 stars; pushed 2026-12-02 | Skills and a Go CLI for Claude Code and Codex with a six-stage pipeline (intake, apply, review, hydrate, ship, review-PR) whose hydrate stage merges each change's learnings into domain folders of docs/memory/ in git | A memory step after every change that folds the plan's design decisions into a domain-organized memory in git, with commands to distill and reorganize it and to report where memory and specs disagree | **README worth a look**: for the memory layer, its README describes a pipeline stage after every change that folds the plan's design decisions into a domain-organized docs/memory/ committed to git, with commands to distill a domain into a present-truth style, reorganize it and to report gaps between memory and specs. The closest feature of the four is Paperclip's wiki distillation, which writes decisions and history pages from a project's issues on a routine into a wiki folder on the server, not per change and not in git; the Symphony's dreams read closed work on a count. Its fixed six stages add nothing to shared pipelines. |
| lukas-grigis/ralphctl | MIT; TypeScript; 24 stars; pushed 2026-12-02 | A TUI harness with sprints, tickets and dependency-ordered tasks, each driven through a generator and an independent evaluator over Claude Code, Copilot CLI, Codex, OpenCode or Grok Build, across one or more repositories. | A provider, model and effort per flow and per role (generator, evaluator), presets such as a cheap generator with a flagship evaluator, a model escalation ladder that climbs only when a task plateaus, and run statistics on first-pass rate and escalation efficacy. | **README worth a look**: for agents used by role it shows one idea none of the four has as such: starting a role one model tier below the top and escalating only on a plateau, then measuring whether the escalation paid off. |
| beeverforge/beeverforge-oss | Apache-2.0; Python; 6 stars; pushed 2026-12-02 | A self-hosted factory (Python, a Temporal engine, a Docker compose stack) that takes board tickets to reviewed and merged pull requests over Claude Code, Codex, Kimi or OpenCode, with tracker, board, forge, agent and sandbox as separate adapters and opt-in post-merge, tech-lead and product-owner roles. | A proof that the sandbox runs the project's own setup and validate before any agent is paid, a costed rehearsal on a synthetic ticket, and a hold on any project with no declared test command. | **README worth a look**: for cloud runtimes and cost, its one idea is to prove the box and rehearse a costed synthetic ticket before real work, which none of the four describes; its roles, approvals and Docker deployment otherwise overlap Paperclip. |
| wippa-studios/wippaagent | MIT; TypeScript; 1 stars; pushed 2026-11-02 | An OpenCode configuration installed once for every project: one orchestrator denied edit and shell, twelve specialist subagents with their own permissions, exit codes of an acceptance command deciding done, and a cap of two review rounds before escalating to the person. | Tool permissions set per named agent and enforced by the harness: the orchestrator is denied edit and shell, the two reviewers are denied edit so a reviewer cannot fix its own finding, and the roster is installed once for every project. A review loop capped at two rounds that then escalates to the person with what is still broken and what a fix would cost. | **README worth a look**: for named agents with their own permissions, it shows the one idea: permissions that differ by role inside one roster (reviewers denied edit, orchestrator denied edit and shell). Orkas gives a named agent only a permission policy of ask or full_access; Paperclip starts harnesses with permission prompts skipped; the Symphony's allow rules are one set for the project. It runs in OpenCode alone, so it adds nothing to several-harness support, and there is no code to read beyond configuration, so not a sheet. |
| alexpeclub/software-factory | MIT; TypeScript; 83 stars; pushed 2026-11-25 | A runner on a Linux server that takes GitHub issues labelled factory and runs Claude Code in one Docker container per issue: triage, build, acceptance, pull request. | An acceptance agent that checks the build against test scenarios written before the build and never shown to the developing agent. | **README worth a look**: for agents used by role it adds one idea: hidden acceptance scenarios, written by a reviewing agent at triage and withheld from the builder; the rest is Claude Code only and covered by the task flow of the Symphony and the issues of Paperclip. |
| catlog22/maestro-flow | MIT (README and package.json; no licence file); TypeScript; 582 stars; pushed 2026-10-26 | A CLI, MCP server and dashboard that classify an intent into one of 40+ command chains and run them on Claude Code or Grok Build, delegating to Codex, Gemini, Qwen and OpenCode. | Patterns, pitfalls and decisions found during runs are written as Spec and Knowhow entries in a SQLite knowledge graph and injected by hooks into later agents' prompts, with knowledge linkable across projects. | **README worth a look**: for the memory layer it adds lessons written during a run, as typed Spec and Knowhow entries, injected by hooks only where relevant, and linkable across projects. Orkas already rewrites an agent's notes from its activity every 14 hours and puts the whole memory in every prompt without ranking; the capture during the run and the selective injection are what differ. The licence rests on the README badge and footer and package.json only: no licence file at the root (LICENSE, LICENSE.md, LICENCE and COPYING return 404). |
| codeably-ai/codeably | MIT; C#; 47 stars; pushed 2026-12-02 | A.NET server and CLI that turns a tracker ticket (Azure DevOps, Jira, GitHub, GitLab) into specs, builds them in per-repository sandboxes and opens cross-linked pull requests. | Agents write every choice they make with the alternative it beat to.codeably/decisions in the repository, and a separate reader settles each done criterion with cited evidence. | **README worth a look**: for a record of decisions it adds the agents' own choices with the rejected alternative, kept in git beside the specs, which differs from the decision cards of the Symphony that hold decisions for a person; its per-criterion verdict is a finer grain of the evidence check the Symphony already makes per task. |
| cortexapps/engrams | AGPL-3.0 (harness SDK crates Apache-2.0, per its README); Rust; 77 stars; pushed 2026-12-02 | A self-hosted Rust control plane on Kubernetes (GKE or EKS) that runs Claude Code, Codex or a custom harness in Firecracker microVMs, with a dashboard, CLI, Slack and automations. | Idle agent VMs are snapshotted to content-addressed chunks and destroyed, then restored on the next prompt, so idle sessions cost no compute. | **README worth a look**: for running on cloud infrastructure it adds hardware-isolated sessions that are snapshotted when idle and restored in under a second, with egress through a filtering proxy; Paperclip runs agents in Docker and Daytona, with no idle snapshot of a session found. |
| cromford-ai/cromford | Apache-2.0; Shell; 29 stars; pushed 2026-12-03 | Shell-script lanes on a fleet of machines that take tickets off a product board through triage, plan, build, adversarial review, preview QA, merge, deploy check and production QA. | Repeated review findings are mined and turned into guardrails that fail in CI next time, a lane that only tightens. | **README worth a look**: for lessons and reviews of past work it adds a different output: a repeated finding becomes an enforced CI rule rather than a memory note or a dream task as in the Symphony and Orkas; it also prices every call and checks production after a merge. |
| danilqa/kombinat | MIT; TypeScript; 21 stars; pushed 2026-12-02 | A local daemon and dashboard that run Claude Code, Codex or any CLI from Markdown routine files in a repository, on cron, once or by webhook, with chains between routines. | Routines kept as files in git that go live after merge, chained by success, failure or findings, with an inbox that lists each blocked permission and the allow rule that would pass it. | **README worth a look**: for pipelines it adds routine files kept in the project's repository and live after a merge, chained by success, failure or findings. T3 Code keeps workflow files under T3 Code’s per-user workflows directory and scheduled tasks in its settings, and Paperclip keeps routines in its own store with revisions, so the review by merge is the difference. A second small idea for permissions: a run whose actions were denied is listed with the allow rule that would pass each one, and can continue with those rules once. |
| gojko/lights-on-software-factory | MIT; JavaScript; 121 stars; pushed 2026-11-27 | A boilerplate repository for Claude Code in a container, with a bash command regulator, a lint hook and a generator that turns a plan into deterministic Claude workflow scripts. | A regulator that parses each bash command, approves or denies it by project rule and tells the agent what to do instead. | **README worth a look**: for permissions it adds one idea: a project-rule regulator that decides each bash command without asking a person and answers a denial with what to do instead. Orkas classifies a shell command and asks a person to allow or deny and the Symphony's allow rules match command shapes; neither returns an alternative. The rules are per project, not per named agent, and it is a Claude Code template, so the rest adds nothing to the four. |
| hthoene/plainboard | MIT; Python; 167 stars; pushed 2026-12-02 | A self-hosted Python server with PostgreSQL and a runner container where people talk to one manager agent that writes tickets and assigns them to a per-project team of Claude and Codex agents. | A merge train that merges finished branches together, checks them once and has one agent repair a failing train, plus subscriptions one person shares with a project without exposing the token. | **README worth a look**: for several people and the decision queue it overlaps Paperclip's members and the Symphony's queue, but it adds one idea none of the four has as a product feature: landing finished branches as a train checked once. |
| huanchong-99/solodawn | Apache-2.0, with MIT and LGPL-3.0 parts; Rust; 314 stars; pushed 2026-12-03 | A Rust and React web app, partly derived from Vibe Kanban, where an orchestrator agent drives eight installed CLIs (Claude Code, Codex and others) through quality gates and a rubric-scored acceptance review. | A requirement ledger: each acceptance criterion gets a stable code, a delivered one stores a short context capsule, and later rounds check earlier points as regressions. | **README worth a look**: for the memory layer it adds requirement points that outlive a delivery and are re-checked in later rounds, a memory of what was promised rather than of what was learned; its gates and harness list overlap the Symphony's checks and Paperclip's adapters. |
| kaithoughtarchitect/toppingout | MIT; Python; 50 stars; pushed 2026-12-03 | A spec-driven factory of skills and scripts for Claude Code, Codex and agy: each job runs in a fresh session from files (board, handover, Logbook), its plan and code are inspected by other model families, it ends with an acceptance ledger and a USD spend against a cap. | Lesson cards of three kinds (INSIGHT, METHOD, BUILD) written at the close of every job and searched for the job's area at the start of the next; a plan check read by every model family except the author's | **README worth a look**: for lessons and dreaming, turning reviewed work into rules or checks is already the Symphony's dream, which files each finding as a task that may change RULES.md, checks or skills, and Paperclip's Reflection Coach proposes instruction diffs a person accepts; a spend cap that stops work is Paperclip's, and the cap in its README covers only paid OpenRouter calls ('at most 1.34 USD in paid calls, against a 3 USD cap'), not the job. What is left is one idea from its README: short typed lesson cards per job, searched by area when a job starts, and plan checks given to every model family but the author's. How the search works is not confirmed. It is a kit of skills and scripts with no server, so a code reading would add little. |
| kris-hansen/comanda | MIT; Go; 334 stars; pushed 2026-12-02 | A Go CLI that generates a YAML program of agent steps from English, runs it on Claude Code, Codex, Gemini CLI, Kimi or API models, and loops until the project's own quality gates pass, resumable from a checkpoint. | A pipeline as a committed YAML file that mixes harnesses per step, whose exit is decided by quality gates (tests, linters) rather than the agent, and which is edited by an "improve" command in plain English | **README worth a look**: for pipelines shared by projects none of the four has a versioned pipeline file whose steps run on different harnesses (Orkas has automations, the Symphony has task stages); the idea is visible from its README, and the survey already holds sheets of YAML workflow engines (archon, fabro). |
| kunchenguid/grok-ship | MIT; Python; 212 stars; pushed 2026-10-25 | Instructions that turn a Grok Bot into a small factory: one agent the person talks to, a persistent crewmate per project that drives Cursor cloud agents, a sqlite backlog, adversarial review before any pull request. | Two kinds of task, scout (a report, never a pull request) and ship (an authorized change), where promoting a scout flips the same row; and one persistent named crewmate per project | **README worth a look**: for named agents like a Grok Bot, which the owner named, it shows how the Grok Bot pattern is set up (per-project crewmates under one front agent, scout versus ship), but its README says it is superseded by a Grok Bot template hosted at x.ai, so only the idea is worth taking. |
| nearform/lastlight | MIT; TypeScript; 51 stars; pushed 2026-12-02 | A self-hosted server (published by NearForm) that maintains GitHub repositories by webhook and cron: triage, PR review, weekly health reports and an Architect, Executor, Reviewer build cycle in a per-phase sandbox, with approvals and spend and token counts. | A deployment overlay: one private instance/ folder whose config deep-merges over the public defaults and whose workflows, prompts, skills and persona replace the built-ins by name, so a deployment never edits the packaged files | **README worth a look**: for following an upstream project it keeps every deployment change in one private instance/ folder whose config deep-merges over the packaged defaults and whose workflows, prompts, skills and persona replace the packaged ones by name, with a fork command that copies a packaged asset into that folder, so an update never touches edited files. The Symphony already shows each setting with where it comes from and its init leaves a project's own unstamped files alone; the part that differs is overriding whole workflows and skills from one folder, against the Symphony's merge of upstream commits. The idea is visible from its README; the rest (webhook triage, sandboxed build cycle, approvals, spend counts) Paperclip has. |
| nwave-ai/nwave | MIT; Python; 638 stars; pushed 2026-11-19 | A Python tool and role set installed into seven coding hosts that keeps one JSON handoff per feature, written only through typed verbs by each role, and renders briefs, prompts and review packets from it. | One typed record per feature that roles can only change through verbs that refuse incomplete or foreign drafts, each refusal naming what, why and how to fix it, and an examiner that judges the result without seeing the source | **README worth a look**: for roles and a record of decisions the idea of a per-feature fact record written only through refusing verbs, plus a source-blind examiner, is visible from its README; it has no board, no server and no person queue to compare further. Its README also says a remote judgment service (Jev) is authorized by default and is refused per project or per call; what it sends is described only by its README. |
| openfabriq/openfabriq | Apache-2.0; TypeScript; 40 stars; pushed 2026-11-30 | A Node engine that runs Claude Code agents on a GitHub repository from an `openfabriq/` folder of agent job descriptions and event-started automations, with a local studio board showing cost per card. | A plan-then-apply step for changes to agents and automations, listing first the changes that widen rights, and a per-automation `can` list of the only outputs the engine will write to GitHub for an agent that holds no credentials | **README worth a look**: for named agents with their own instructions and permissions, its README describes one idea the four lack in that form: a change to the agents' folder is shown as a plan, security changes first, and only the applied copy runs; agents are per repository, Claude Code only (Codex 'coming'). |
| orwa-mahmoud/nightshift | MIT; Shell; 634 stars; pushed 2026-12-02 | A plugin for Claude Code, Codex, Cursor and Antigravity that agrees a punch list with chosen evidence per item, runs it unattended as a 'shift' and leaves a receipt per item with checks, time and tokens. | Decisions that do not stop work: the agent takes a default, records it with its reason in a 'parking lot' for later review; also per-item time and token estimates drawn from past receipts | **README worth a look**: for the decision queue, its README describes a different policy from the Symphony's blocking decision cards and Paperclip's approvals: the agent answers with a default and parks the decision for review, which none of the four does; the rest is a one-person plugin. |
| shipfoxhq/shipfox | MIT; TypeScript; 89 stars; pushed 2026-12-03 | A self-hosted team platform that runs YAML workflows of agent and shell steps on isolated runners when an event arrives (ticket, pull request, alert, failed check, schedule), streaming tokens and cost per run. | Gates that send a run back to an earlier step until a check passes, and listening jobs that stay alive across a run and act on each new batch of events (review comments, new issues) until a resolution condition holds; harness chosen per step (pi or claude) | **README worth a look**: for pipelines, its README describes event-started YAML workflows of agent and shell steps with cost per run, which T3 Code's workflows and Paperclip's cost per task and cloud deployment already give. The self-improving loop its README leads with is not confirmed in the open code: libs/api/agent/src/core/shippy.ts holds only the agent's key and name, the Shippy prompt says it does not change workflows and keeps no memory between conversations, and apps/docs/src/lib/improvement-loop.ts draws a diagram on the docs page; reviews of past work that propose changes are already Paperclip's Reflection Coach and the Symphony's dreams. What is left is one idea from its README: gates that loop back and listening jobs as pipeline steps. |
| volekerb/hivemill | MIT; Go; 43 stars; pushed 2026-12-03 | A Go runner for Claude Code with a planner, one session per task, a Stop-hook gate that re-runs each criterion's proof, a fresh read-only judge and a mechanical merge, with budgets and a cost-per-merged-PR report. | A task format in which every acceptance criterion names its proof (`test:`, `cmd:`, `flow:`, `manual:`) and is refused without one, and a judge that must map every behaviour change in the diff to a criterion; model chosen by the paths a task touches | **README worth a look**: for tasks with evidence and agents by role, its README states one idea fully: criteria that carry their own machine-checked proof, re-run by the runner, and a judge that rejects behaviour changes no criterion asked for; it is one machine on SQLite, Claude Code only, so the rest repeats what Paperclip and the Symphony do. |
| withastro/factory | MIT; TypeScript; 45 stars; pushed 2026-12-02 | A Cloudflare Worker for the Astro repository's own triage and review: a pure router from GitHub events to one Durable Object coordinator per issue or pull request, durable workflows and Flue agents in credential-free sandbox containers. | An 'adversary' capability (a second agent implements the same change from the base commit without seeing the pull request, a third compares both trees, and the maintainer picks), and personas addressed by GitHub assignment that keep one durable conversation per pull request | **README worth a look**: for running on cloud infrastructure and agents by role, its README describes a serverless layout (one coordinator per entity, one active and one pending run, checkpointed steps) and an independent alternative implementation none of the four has, but it says it is not a general-purpose tool and is meant to be forked. |
| yahor-punko/mavericks-os | MIT; JavaScript; 169 stars; pushed 2026-11-28 | Claude Code framework that keeps backlog and task status in versioned files in one control repository, routes work to specialist sub-agent roles and validates the state before commit. | Task dependencies across repositories (`Blocked by: <repo>/T-NNN`) checked by a validator at commit, and a rule that each root cause of a failure becomes one tracked fix in the agents' written instructions after a person approves it. | **README worth a look**: for the task board and the lessons in memory, its README describes two ideas to read (cross-repository blockers enforced at commit; root-cause analysis turned into approved instruction changes), but it is Claude Code only and files only, so the rest of the board adds nothing to the Symphony's. |
| yangheng95/opencorvus | MIT; TypeScript; 309 stars; pushed 2026-12-03 | Desktop app and runtime (a fork of OpenCode, Tauri) that runs long tasks with expert squads, installed packages of named agents, composed per goal with acceptance criteria. | Two rules on a revision of a named agent team, which its site states: a revision is refused when it grants a tool, skill, base role or reference the team did not hold, or when it only appends text to the files it says it rewrote; and a measured path whose cases, scorers, budget and arm order are frozen before a candidate is written. | **README worth a look**: for named agents that learn from past work, a confirmed, versioned and undoable revision of an agent's setup is already in Paperclip: configuration history with rollback, skill versions with restore, and a Reflection Coach whose proposed diffs need an accepted confirmation; the Symphony measures a change by experiments on live tasks. What is left are the two rules in its adds, which its site states in full, so they are an idea to read rather than a reason to read its code. It runs on its own runtime derived from OpenCode, not on Claude Code or Codex as harnesses (not confirmed beyond its README naming the ACP SDK). |
| agent-labs-dev/mergeloop | Apache-2.0; Rust; 11 stars; pushed 2026-12-02 | A Rust merge queue for GitHub that brings labelled pull requests up to date and has an agent (Claude by default) resolve conflicts, fix failing checks and review against the repository's instructions. | A review finding sent back only with a command the queue ran and saw fail, and a security finding only when two of three fresh agents agree. | **README worth a look**: for review inside the pipeline, its README describes findings that must carry a failing command the queue itself ran, and conflicts resolved by the agent; the Symphony sends a pull request with conflicts back and its independent review does not require a reproducing command per finding |
| ajac-zero/jj-fork | MIT; Rust; 0 stars; pushed 2026-10-06 | A Rust Jujutsu extension that keeps a fork as independent patch series on upstream, with glue commits holding only conflict resolutions and a generated fork branch. | Each conflict handed to an agent as a task directory with a difficulty tier for choosing its model, and every series kept proposable upstream. | **README worth a look**: for following an upstream, carried changes kept as separate series and conflict work handed to an agent as a scoped task with a model tier; the upstream tools read in code (brandonroberts/graft, aryehlev/undrift, vibeci/vibeci) keep one fork or one ledger, not series. It needs Jujutsu |
| all-the-vibes/ecorp | Apache-2.0; Rust; 6 stars; pushed 2026-12-01 | An alpha Rust factory that runs missions over Copilot, Codex, Claude Code and OpenCode in worktrees, with proofs that block completion and a separate publisher that opens one pull request. | A verifier policy per mission naming the proofs that must pass, and several people sharing one control server with role-gated decisions. | **README worth a look**: for several people on one instance, its README describes shared mission rooms with role-gated decisions, control handoffs and a budget per mission; how much is built is not confirmed, and proof gates per unit of work are what the Symphony's stamps do per task |
| ataraxy-labs/weave | MIT or Apache-2.0; Rust; 1,373 stars; pushed 2026-11-28 | A Rust merge driver for Git and Jujutsu that merges functions, classes and keys parsed with tree-sitter instead of lines. | Fewer false conflicts when an upstream or parallel agents touch the same file, and a gate that marks each merged file proven, verified or refused. | **README worth a look**: for following an upstream and landing parallel agents' work, a merge driver at the level of code entities would cut conflicts before any agent is spent; none of the four and none of the upstream tools read in code merges below the line level |
| avgvstvs96/autofork | MIT; TypeScript; 5 stars; pushed 2026-11-14 | A Node CLI, GitHub Action and agent skill that rebuild a personal fork on each upstream release: patches that apply go in by git, failed ones are rebuilt by an agent from a PATCH.md. | A spend cap per rebuild and per month, and a patch retired with an issue when upstream ships its own version. | **README worth a look**: for following an upstream, its README says it runs on a fork of pingdotgg/t3code; an intent file per patch with git first and an agent only on failure is what brandonroberts/graft (read in code) does, and what differs is rebuilding from the written intent and capping agent spend per rebuild and per month |
| code2rich/rigdepot | Apache-2.0; Go; 7 stars; pushed 2026-11-30 | A tool that keeps a team's skills, MCP servers, workflows and agents in one git repository and installs them into Claude Code, Codex and OpenCode on each person's machine. | A preview and undo of every install, and an optional team server with drafts, versions, publishing and rollback. | **README worth a look**: for named agents and pipelines shared by projects and people, one git repository of agents and skills installed into three harnesses; Paperclip imports company packages and the Symphony's init installs skills for Claude and Codex, so what differs is install per person with undo and a versioned team catalog |
| cosmix/loom | MIT; Rust; 66 stars; pushed 2026-12-01 | A Rust orchestrator for Claude Code that runs a plan's stages as a dependency graph in parallel worktrees and checks each stage's acceptance criteria itself. | A gate that looks for stubs and code nothing calls, and a knowledge file distilled at the end of every plan from what sessions got wrong. | **README worth a look**: for lessons, a knowledge file written in the repository at the end of every plan, and a gate for stubs and unwired code; the Symphony's dreams review closed work on a count rather than per plan. It runs Claude Code only |
| docroms/kronn | AGPL-3.0; Rust; 21 stars; pushed 2026-12-03 | A self-hosted Rust dashboard that runs seven CLI agents, Ollama and HTTP models with shared MCP servers, rooms where several agents discuss, and workflows that mix engines per step. | Workflow steps that run without tokens beside agent steps, and a Decide step answered by a local model. | **README worth a look**: for pipelines shared by projects and several harnesses, steps that mix CLI agents, HTTP models and a local model that answers typed decisions; its README says it is before 1.0 |
| dotsen/digipaddock | AGPL-3.0; Python; 2 stars; pushed 2026-12-03 | A factory of long-running Claude Code agents of predefined types on one Linux host, each with its own Linux user, chat, memory bank and capability grants, around a SQLite board. | Risky steps and approvals signed with the owner's passkey and recorded by a service the agents cannot write to, and permissions enforced by separate users and executors that check each call. | **README worth a look**: for named agents with their own permissions and the record of decisions, permissions enforced outside the prompt and decisions signed by passkey where agents cannot write; it serves one owner on one host with Claude Code only |
| everyinc/compound-engineering-plugin | MIT; TypeScript; 26,310 stars; pushed 2026-12-01 | A plugin of skills, published by the company Every, for 14 agent hosts, whose plan, work and review loop ends by writing what was learned into docs/solutions/. | A refresh that keeps, merges or deletes stale learnings, and packs of rules shared across an organisation's repositories. | **README worth a look**: for lessons and dreaming, a capture of learnings after each task and a refresh that prunes old ones, with packs shared across repositories; the Symphony's dreams file findings as tasks on a count, while this keeps learnings as files the agent reads |
| gabrielkoerich/orch | MIT; Rust; 26 stars; pushed 2026-12-03 | A Rust service on SQLite that takes tasks from GitHub Issues with two-way sync and routes each to Claude, Codex, OpenCode or Grok by assessed complexity. | A harness and model chosen by a task's assessed complexity, and dependencies that wait on merged pull requests. | **README worth a look**: for agents by role and several harnesses, choosing the harness by a task's assessed complexity, where the Symphony and Paperclip choose by role; the rest is a board driven from GitHub Issues |
| git-carrier/git-carrier | MIT; Shell; 22 stars; pushed 2026-11-11 | Three git extensions in one bash script that park a merge stopped at conflicts on a branch, reopen one path, and land it as a real two-parent merge. | A half-resolved upstream merge that can be pushed, split between people or agents, and resumed. | **README worth a look**: for following an upstream, one large upstream merge split across several agents or people and landed as one merge, where the Symphony's import task is done by one executor; no model is involved |
| gitseed-dev/gitseed | Apache-2.0; Python; 33 stars; pushed 2026-11-30 | A self-hosted control plane that runs five harnesses in containers without git credentials through Ideate, Plan, Execute, Review and Merge stage agents. | An Ed25519-signed receipt per pull request of spec, models, spend, scans and approvals, and a USD cap per run through LiteLLM keys. | **README worth a look**: for the record of decisions and cost per run, signed receipts of what produced each pull request and who approved it, where the four record approvals unsigned; agents that hold no push credential are also in github/gh-aw (read in code) |
| kenn-io/roborev | MIT; Go; 1,834 stars; pushed 2026-12-03 | Continuous code review for coding agents: a post-commit hook reviews each commit in the background and an agent hook brings open findings into the running Claude Code or Codex session. | Review of each commit while the agent works, fed back into its session. | **README worth a look**: for review in the pipeline, findings returned into the agent's running session by a hook, where the Symphony reviews at a review stage after the work; it is a review tool, not a pipeline |
| leegyeongpil/conflict-ledger | MIT; Python; 0 stars; pushed 2026-11-24 | An agent skill with one Python script that classifies every conflict hunk against the merge base and audits the agent's resolution line by line. | A mechanical check that a resolution kept both sides' changes, failing when an addition is dropped or a deletion reverted. | **README worth a look**: for following an upstream with an agent, a check of an agent's conflict resolution against the merge base that could gate any of the upstream tools; vibeci/vibeci (read in code) audits agent-written lines for malice, not for lost changes |
| medalink/xtend | MIT; JavaScript; 0 stars; pushed 2026-11-28 | A Node CLI, daily Action and agent skill for changing someone else's open-source project and keeping upstream merged in. | Conflicts settled by rules and git rerere before any agent call, and chosen changes re-ported onto upstream as one branch with a commit per change. | **README worth a look**: for following an upstream, it adds the other direction, an agent re-porting chosen changes onto upstream, which the Symphony's export does by hand and none of the tools read in code does; rule-settled conflicts before the agent are also in vibeci/vibeci's keep_ours |
| microsoft/rnx-kit | MIT; TypeScript; 1,740 stars; pushed 2026-12-02 | An experimental package in Microsoft's rnx-kit monorepo that syncs a vendored dependency or a fork with upstream, with a mergetool that sends each conflict hunk to Claude Code or the Copilot CLI. | A second call that validates each resolution, applied only above a confidence threshold, and per-folder files telling the model about intended divergence. | **README worth a look**: for following an upstream, upstream code vendored in folders of one repository with notes of intended divergence per folder, the shape of a fusion that keeps several upstreams in one repository, which brandonroberts/graft's repo mode (read in code) is not shown to fit |
| os-factory/factory-commits | Apache-2.0; TypeScript; 3 stars; pushed 2026-12-03 | A draft convention with a TypeScript reference that records in git how each change was produced and verified, using trailers, git notes and in-toto attestations. | Proofs of checks on an exact tree stored in git as signed attestations a third party can verify with git and jq. | **README worth a look**: for the evidence each task carries, a format for signed attestations kept in git, where the Symphony keeps recorded runs and stamps on its board; a format to compare, not a tool |
| prateek/forks | MIT; Go; 0 stars; pushed 2026-12-02 | One person's monorepo of daily-driver forks, each assembled from upstream plus carried branches and patches by a Go engine, with Claude Code resolving conflicts in CI. | A rerere cache harvested per fork, carried items dropped when they land upstream, and a learnings.md per fork read at the next sync. | **README worth a look**: for following several upstreams with lessons kept per fork, carried changes retired once upstream takes them and what the last sync learned kept for the next; it is one person's setup, not a packaged tool |
| raskell-io/aqueduct | Apache-2.0 (GitHub) and MIT (LICENSE-MIT); Rust; 3 stars; pushed 2026-11-08 | A Rust durable execution engine for procedures that agents write and people approve, with bounded agent steps and a journal of its own. | A procedure replayed against past cases before a named person approves it, then versioned and retired when it drifts. | **README worth a look**: for pipelines and approval by a person, a proposed procedure replayed on past cases before a person approves it; tencent/loopforge (read in code) can replay instruction changes on repository-free workflows with agent and approval nodes. Its README says its APIs will change |
| robertlestak/devbot | MIT; Go; 1 stars; pushed 2026-11-30 | A Kubernetes server that works from the issue tracker, with implementer and reviewer pods under different identities, labels as task state and a deterministic merge gate. | Implementer and reviewer as separate cluster identities, with no forge or model credential held by the model. | **README worth a look**: for running on cloud infrastructure and agents by role, pods that scale from zero with a separate identity per role and no credential in the model's reach; the forge is its board, so it adds nothing to the Symphony's board |
| sashalevin/llminus | GPL-2.0; Rust; 0 stars; pushed 2026-10-11 | A Rust CLI written for the Linux kernel that learns past merge resolutions and gives the most similar ones to Claude Code, Codex or any command resolving a new merge. | A searchable memory of past conflict resolutions used as examples for the next one. | **README worth a look**: for following an upstream and episodes in memory, past merge resolutions embedded and retrieved as examples for the agent; none of the upstream tools read in code keeps such a history (aryehlev/undrift passes earlier decisions on the same paths, vibeci/vibeci keeps exclusions) |
| scottzx/agent-workflow | MIT; TypeScript; 2 stars; pushed 2026-12-02 | An ACP and A2A runtime, CLI and service that drives Codex, Claude Code, Cursor, Pi and others through tasks disclosed node by node behind gates. | After each task, skills, checklists and rubrics revised, tried and promoted only with a person's approval, with roles kept in git. | **README worth a look**: for dreaming and lessons, a learning step after each task whose changes to skills, checklists and rubrics wait for a person's approval; Paperclip's Reflection Coach proposes instruction changes a person accepts weekly, and this does it per task and for checks too. Its README is mostly in Chinese |
| sheng-tse/argonauts-code | Apache-2.0; Rust; 6 stars; pushed 2026-11-01 | A Rust terminal app that runs Claude Code, Codex, agy and OpenCode as one crew that plans, builds in parallel and reviews each other's work. | A reviewer from another provider than the builder by default, and a task moved to another CLI when one is at its plan limit. | **README worth a look**: for several harnesses, a task that falls back to another CLI at a plan limit where Paperclip waits for the reset, and review from another provider by default; a terminal app for one person |
| tesseracode/tesserapatch | MIT; Go; 0 stars; pushed 2026-11-30 | A Go CLI that keeps plain-English customisations of an open-source project in .tpatch/ and reconciles them with each upstream release in four phases. | A local change retired when a model judges that upstream meets its acceptance criteria, not only when the patch reverse-applies. | **README worth a look**: for following an upstream, retiring a carried change by checking upstream against the change's acceptance criteria with a model; brandonroberts/graft (read in code) flags a change as likely upstreamed only by its anchors |
| tobocop2/beehest | MIT; Go; 3 stars; pushed 2026-12-03 | A durable workflow engine in one Go binary where a workflow is a Starlark program of agent steps, test gates, reviews and pushes, resumed after a crash on DBOS with SQLite. | Gates judged by the engine from exit codes, the reviewer pinned to the commit that passed, and steps sent to SSH, Slurm or SkyPilot hosts. | **README worth a look**: for pipelines and running on remote hosts, a workflow written as a program whose gates the engine judges and whose pushes no agent makes; the step graphs read in code (fabro-sh/fabro, the-open-engine/zeroshot, nrslib/takt, owainlewis/machinist) are declarative. It drives Claude Code and OpenCode only |
| with-fh/forkhub | MIT; TypeScript; 2 stars; pushed 2026-11-26 | A Bun CLI that keeps a fork's patches across upstream releases as intents (spec, criteria, area, verify script) that an agent re-derives on each new tag. | A daemon that skips releases not touching a patch's area and tracks each patch's upstream pull request until merged; intent repositories can be published and imported. | **README worth a look**: for following an upstream, its README shows a patch to pingdotgg/t3code re-derived from its intent on each release and tracked until upstream merges it; brandonroberts/graft (read in code) keeps intent but applies the patch first |
| wrtnlabs/evidence | MIT; TypeScript; 38 stars; pushed 2026-11-23 | A checker, published by Wrtn Technologies, that turns every rule, requirement and API in Markdown, Swagger or CSV into an obligation the code must acknowledge with an annotation. | A check that fails on any written rule no code answers, in more than 20 languages. | **README worth a look**: for rules in the memory layer and navigating documents, each written rule traced to the code that answers it, where the Symphony's RULES.md has ids and some lints; compare with nicolasmelo1/software-factory's rule-with-check format |
| yurii-bondar/claudestrator | MIT; TypeScript; 0 stars; pushed 2026-12-02 | Its README says it is a VS Code extension, a JetBrains plugin and a desktop app that run a pipeline of Claude Code agents over several repositories, stopping for the person at the plan and before the push. | By its README: named scenarios (deliver, audit, investigate, add tests, review a PR) and pipelines the user builds with parallel, branch, loop and approval steps. | **README worth a look**: its README describes a fixed pipeline from a ticket to draft PRs across several repos. The steps are planner, plan approval, developer, tester, a fresh-context reviewer, fix rounds and a confirmation before the push. A user can also build a pipeline with parallel, branch, loop and approval steps. This bears on shared pipelines. It runs Claude Code only. |
| xiperinc/singular-lite | GPL-3.0 (LICENSE, GNU General Public License Version 3); 40 stars; pushed 2026-10-30 | Its README says it is a bash and Python engine that drives coding agents (codex, claude, gemini and other runners) in parallel against a repository, in three tiers: a scheduler loop, drivers that plan a task and take it through worker, gate and audit, and workers in their own git worktrees. The engine is installed once per machine and each repository pins a version of it. The repository moved here from alex-reysa/singular-lite. | By its README: one engine shared by many repositories through a version pin, so each project gets improvements when its pin moves; durable leases, state packets and gate and audit steps for each task. | **README worth a look**: the pin-per-repository model bears on pipelines shared by projects and on following an upstream. The README is long and specific about how the engine works, so reading it first is enough to decide whether the code is worth a sheet. |
| rafallis/ai-factory | MIT; Shell and Markdown; 0 stars; pushed 2026-11-18 | Hosted on GitLab. Its README says it is a Claude Code plugin of agents, playbooks, hooks and a dashboard that takes a feature from spec to a local package, pushing and deploying nothing. | By its README: a role pipeline (spec, build, parallel reviewers, approver, a human test, a local merge) with a Postgres job store shared across projects and machines, and decisions kept as markdown in each project. | **README worth a look**: its README describes a Claude Code plugin that runs spec, build, parallel reviewers, an approver, a human test and a local merge, with job state in a shared Postgres and decisions kept as markdown in each project. This bears on shared pipelines and a record of decisions. The repository is mostly agent and playbook files, and it runs Claude Code only. |
| rusharlabs/house-party-protocol | MIT (LICENSE); Python (inferred from pyproject.toml; API refused); 9 stars; pushed 2026-11-30 | Its README says it is a Python harness for multi-agent coding with Claude Code and Codex CLI that runs specs as graphs of waves with approvals and evidence. | By its README: a spec compiled into a WorkGraph run in topological waves, parallel sessions in isolated lanes, cross-model maker-checker review, human approvals bound to specific artifacts, and a task counted done only when recorded evidence proves it. | **README worth a look**: its README describes a local harness around Claude Code and Codex CLI with cross-model review and human approvals bound to artifacts, which bears on a queue of decisions and pipelines over two harnesses. This is close to the Symphony's own evidence gate, so it is a comparison point more than a new capability. |
| intense-visions/harness-engineering | MIT; TypeScript; 24 stars; pushed 2026-11-30 | Its README says it is a toolkit of skills, gates and an orchestrator daemon that sends coding agents to issues and enforces architecture rules, with a searchable archive of sessions and their summaries. | By its README: spec and outcome gates, persona reviews and an audit log; a search index of past sessions, a summary written when a session is archived, and an opt-in loop in which agents propose skills. | **README worth a look**: for the memory layer and dreaming tasks, its README describes summaries written when a session is archived, a search index of past sessions and an opt-in loop in which agents propose skills. Most of the rest is lint and CI enforcement. |
| liza-mas/liza | LICENSE: Apache-2.0; Go; 427 stars; pushed 2026-11-30 | a pairing and multi-agent delivery system takes a goal through specification, code, review and merge with a graph instantiated per goal. People retain governance and authority over irreversible effects. | Its README describes a delivery graph with agent-to-agent adversarial review and code-enforced merge gates. This could inform shared delivery pipelines and their verification. | **README worth a look**: its delivery graph, adversarial agent review and merge gates bear on pipelines and per-task delivery cost; implementation remains unread here. |
| miniforge-ai/miniforge | Apache-2.0; Clojure; 60 stars; pushed 2026-12-01 | Its README says it is an autonomous factory in Clojure that takes a spec through explore, plan, implement, verify, review and release phases on OpenCode, Claude Code or Codex, with meta-agents that can halt the run. | Policy packs (rule bundles) that gate each phase, and budgets by tokens, cost and time, by its README. | **watch**: its README's policy packs gating every phase and its budgets by tokens, cost and time bear on rules in the memory layer and on cost per task, but it is a runtime of its own in Clojure and its README names no board, queue of decisions or several people |
| breadstick-crumbs/fanout | MIT; JavaScript; 5 stars; pushed 2026-11-26 | Its README describes a plugin under parallel Claude Code or Codex sessions in one repository that tests their branches merged together before main, tells a session when another changes code it read, and stops a session about to build work another already has. | A merged test of all parallel branches before main with the break sent to the session that caused it, and duplicate work refused at a session's first edit. | **watch**: for a task board for agents, it works below the board on sessions that share a repository; landing is not one of the owner's listed needs, and its duplicate check and change notices rest on its own benchmark claims, not yet proven elsewhere. |
| vegardjorg/ravenseat | MIT; JavaScript; 70 stars; pushed 2026-11-25 | A Claude Code plugin that keeps a plan and dependent task queue in repository files, runs each task in its own worktree, records its own check run against the delivered commit before a local merge, and collects decisions with a recommendation. | Decisions ranked by how much work an answer would unblock, each with a recommendation, while unaffected tasks continue | **watch**: for the board, the queue of decisions and cost per task together, its README describes decisions ranked by how much work an answer would unblock, each with a recommendation, while other tasks continue; it runs on Claude Code alone and its README says it is untested on macOS, so the ranking is the one idea to watch. |
| catlog22/self-evolving-workflow | MIT (README badge; the licence file names another product); JavaScript; 12 stars; pushed 2026-12-03 | An npm CLI and skills for Codex, Claude Code and Antigravity with resumable runs, a code graph, a project wiki and episodic memory. | Skills improved by replaying the evidence of past runs. | **watch**: for dreaming tasks, its README describes improving skills by replaying past runs but not how a change is decided or checked; tencent/loopforge (read in code) can replay repository-free samples with agent and approval nodes before a canary, so this adds only if its replay works differently |
| dainsiahtill-dev/polaris | MIT; Python; 102 stars; pushed 2026-12-02 | An alpha 'software factory kernel' in Python with an Electron workbench, roles with separated powers and a SQLite record per project. | A kernel that holds execution, audit, budget and rollback, with the model as a limited decision component. | **watch**: for a desktop app and agents by role, its README describes a kernel that keeps budget and rollback out of the model's hands but says convergence is still in progress; nothing shown yet goes past Paperclip's budgets and the Symphony's evidence gate |
| david-rzepa/zzzops | Apache-2.0; Python; 5 stars; pushed 2026-11-24 | A plugin for Codex and Claude Code in which each long-running goal lives on its own git branch and decisions return to the person in batches. | Decisions batched per goal branch. | **watch**: for the queue of decisions, batching a person's decisions per goal branch is an idea, but its README says the engine is under development and not released |
| nuanu-ai/tectd | MIT; Rust; 3 stars; pushed 2026-10-13 | A Rust daemon with PostgreSQL as the store for planning workspaces that Codex sessions reach through MCP. | Planning state and bounded knowledge in PostgreSQL under a role that cannot bypass row-level security, with tenants and enrolled hosts. | **watch**: for one backend, a Rust and PostgreSQL planning store for Codex with row-level security and tenants; its README is hard to follow and names Codex only |
| ruvnet/metaharness | MIT; TypeScript; 767 stars; pushed 2026-12-02 | A TypeScript monorepo and CLI that generates an agent harness for a repository for Claude Code, Codex, pi and others. | A mode that mutates a harness's policy and evaluates the change against a frozen baseline. | **watch**: for dreaming, evaluated changes to a harness before they are promoted; its README marks many packages experimental or private, so what runs is not confirmed |
| msayedshokry/agileagentcanvasext | MIT; TypeScript; 3 stars; pushed 2026-12-02 | Its README says it is a VS Code extension that turns a repository or an idea into epics and stories on a BMAD-method canvas, with ready stories handed from a kanban to the person's own agent CLI to build on a branch. | By its README: a planning canvas from vision to story, saved in the repository and fed to Claude Code, Codex, Gemini CLI or Copilot CLI. | **watch**: its README describes a board of stories handed to several harnesses, which touches the task board and pipelines, but it is a tool for one person in one editor, so it fails the need for several people on one instance. |
| seattle78/agentquest | Apache-2.0; JavaScript; 1 stars; pushed 2026-11-26 | Its README says it is a set of Claude Code plugins (Conductor kit 1.2.0): the person talks to one conductor window, which hands each change to a work session in its own git worktree, and a release manager merges and pushes only after the person approves the exact commit; a status board pane and an approval gate hook on every tool call. | By its README: a pipeline of conductor and release manager with approval of the exact commit, and a fixed allow, ask or deny gate on tool calls. | **watch**: approval of the exact commit before a push is close to the gated pipeline the owner wants, but the Symphony already approves one exact commit, and it works with Claude Code only, so it fails the need for several harnesses. |
| mikeysax/smithy-agent | MIT; TypeScript; 0 stars; pushed 2026-12-02 | Hosted on GitLab. Its README says it is a set of TypeScript packages that turn the pi coding agent into a plan, build and judge pipeline. | By its README: named role agents with their own tool sets, and a persistent ledger of decisions. | **watch**: its README describes a pipeline of named agents, each with its own tools, and a persistent ledger of decisions, which bear on named agents and a record of decisions, but it works with the pi harness only, so it fails the need for Claude Code and Codex. |
| kunchenguid/gnhf | MIT (root LICENSE at 98d6a5f3); TypeScript; 4,337 stars; pushed 2026-11-17; default-head commit 2026-11-17 · [README](https://github.com/kunchenguid/gnhf/blob/98d6a5f3d588ee6e241558f06dfc0d495e6354d6/README.md) · [licence](https://github.com/kunchenguid/gnhf/blob/98d6a5f3d588ee6e241558f06dfc0d495e6354d6/LICENSE) | Its README describes a local iterative runner over seven coding CLIs and ACP targets, with optional worktrees, commit-on-success and rollback after failed iterations. | Its README records run summaries and token totals, sometimes estimated. Permission defaults can auto-approve tools; it requires separately installed and authenticated harnesses. | **README worth a look**: a small multi-harness iteration and recovery policy for shared execution procedures; no shared team backend, task ledger or measured reliability established. |

### Skipped

| Repository | Licence, language, stars, activity dates | What its README says it does | Why it is skipped |
|---|---|---|---|
| mitkox/esf | MIT; Go; 247 stars; pushed 2026-12-01 | A self-hosted factory that runs Claude Code, Codex, OpenCode or Pi through Temporal workflows inside CubeSandbox microVMs, re-runs verification gates and keeps the patch and execution evidence, with a read-only console. | for running on cloud infrastructure, Paperclip already runs agent runs in sandbox provider plugins (E2B, Daytona, Modal, Kubernetes and others) with egress rules and flags silent runs. What this README adds is CubeSandbox and Temporal, two services beside its own store, against the wish for one backend. Its behaviour monitor that quarantines a run is one line of the README with no description. Its parent owainlewis/machinist was already read in code. |
| yylo-dev/yylo | MIT; Python; 69 stars; pushed 2026-11-27 | A CLI that runs coding agents, starts typed tasks in their own worktree and lands them with git's expected-old ref update, delegating records to a separate Ledger package. | for the record of decisions, the ledger is a separate package (yylo-dev/yylo-ledger) this README does not describe, and its own part is a task and merge flow that leaves tests and semantic review to the project, so nothing here goes past the Symphony's board with review and cards in git. |
| glassflow/tares | MIT (stated; the GitHub API reports NOASSERTION); Python; 49 stars; pushed 2026-12-02 | A crew of Claude Code or Codex sessions that takes a spec to merged pull requests, keeping plans, tickets, reviews, findings and the person's answers in a daemon on SQLite or PostgreSQL, with a console of what waits. | for the queue of decisions with several people, the four already send an agent question to a named person: Paperclip to the run's responsible person and the Symphony lists the questions agents asked each person. Its README says a self-hosted instance without an enterprise key runs for one person, so its team part is not in the open core. A spec split into milestones and tickets is close to Paperclip's plan decomposition. |
| griffinwork40/agent-afk | Apache-2.0; TypeScript; 67 stars; pushed 2026-12-02 | An agent loop of its own, used from a terminal, a daemon or Telegram, that signs in with Claude Code or Codex accounts or any model provider and writes a trace of each run. | for the record of decisions and several harnesses, its receipt is a trace of its own loop's tool calls, gate decisions and cost, the kind Paperclip's run inspector and per-run cost ledger keep, and its README says it keeps its state apart from Claude Code's, so it is a harness itself and does not drive Claude Code or Codex sessions. |
| garrytan/gstack | MIT; TypeScript; 143,235 stars; pushed 2026-12-02 | Its README says it is a Claude Code setup, with Codex support, of slash-command roles such as reviewer, QA lead and release engineer. | for agents by role, its roles are skills inside one session with no board or queue between them, and its asks to a person stay in that session |
| ruvnet/ruflo | MIT; TypeScript; 82,773 stars; pushed 2026-12-02 | Its README says it adds agents, hooks, memory, an MCP server and a daemon to Claude Code and Codex projects and runs swarms of them. | for agents by role, it is a setup inside the harness's own session, and its console of tokens and cost is what Paperclip's per-agent costs give |
| bmad-code-org/bmad-method | MIT (stated in its README; the GitHub API reports NOASSERTION); Python; 56,045 stars; pushed 2026-12-02 | Its README says it installs role agents and workflows as skills into Claude Code, Codex, Copilot CLI, Qwen Code, Cursor and Antigravity. | for agents by role, it is a set of skills inside the agent's own session, and its overrides kept across updates are the idea github/spec-kit's overlays show |
| yeachan-heo/oh-my-claudecode | MIT; TypeScript; 41,160 stars; pushed 2026-12-02 | Its README says it is multi-agent orchestration for Claude Code installed as a plugin or an npm CLI. | for harness support, it is a plugin for Claude Code alone, with a sibling for Codex, and adds no board, queue or shared pipeline |
| yeachan-heo/oh-my-codex | MIT; TypeScript; 33,886 stars; pushed 2026-12-02 | Its README says it adds plan, team, code-review and QA workflows to the Codex CLI. | for harness support, it is a workflow layer for the Codex CLI alone, with no board, queue or pipeline shared between projects |
| langchain-ai/open-swe | MIT; Python; 11,278 stars; pushed 2026-12-02 | Its README says the project is now named Robin, an asynchronous coding agent started from Slack, Linear, GitHub or a dashboard, each task in a cloud sandbox. | for harness support, it runs its own agent on Deep Agents and LangGraph rather than Claude Code or Codex, and its README says deploying it as is requires a managed service |
| superplanehq/superplane | Apache-2.0 outside /ee; /ee under its enterprise licence; Go; 10,253 stars; pushed 2026-12-02 | Its README says it takes backlog issues it rates high-confidence to review-ready PRs, coordinating coding agents, source control, CI, review and approvals. | for the queue of decisions, its approvals and agent review of merge confidence are what coleam00/archon (read in code) and Paperclip's inbox already show, and part of its code is not open source |
| anthropics/claude-code-action | MIT; TypeScript; 10,166 stars; pushed 2026-12-01 | Its README says it runs Claude Code in a GitHub Action that answers and implements when mentioned in PRs and issues, on your own runner. | for running agents on CI, it runs one harness, and github/gh-aw (read in code) runs six with writes held for a separate job |
| frankbria/ralph-claude-code | MIT; Shell; 9,741 stars; pushed 2026-12-02 | A bash loop that runs Claude Code until a dual exit condition holds, with rate limits, a circuit breaker and GitHub issue import; its next version is a Claude Code plugin that rotates context at safe points. | for several harnesses it adds nothing today: it runs Claude Code alone, its next version is a plugin for Claude Code's own /goal, and a multi-provider abstraction (Codex, Gemini, OpenCode and others) is listed only as in progress; loops over several CLIs are already in the survey (subsy/ralph-tui, mikeyobrien/ralph-orchestrator). |
| buildermethods/agent-os | MIT; Shell; 5,660 stars; pushed 2026-10-07 | Its README says it discovers standards in a codebase, indexes them and injects them into agents alongside Claude Code, Cursor and Antigravity. | for rules in memory, its standards are prompt files kept beside the code, which the Symphony's RULES and guides already are |
| mikeyobrien/ralph-orchestrator | MIT; Rust; 3,218 stars; pushed 2026-11-13 | A Rust loop with 'hat' personas that coordinate through events, back-pressure gates (tests, lint, typecheck), an alpha web dashboard, an MCP server and Telegram questions, over eleven coding CLIs. | for agents used by role, its hats are personas swapped inside one loop, which nrslib/takt (read in code) shows in a fuller format, and its 'Memories & Tasks' is one line with no description. |
| microsoft/amplifier | MIT; Python; 3,125 stars; pushed 2026-11-13 | Its README says it is a desktop AI workspace for Mac, Windows and Ubuntu, with a legacy CLI guide; it is not accepting external contributions. | for the desktop app, its README describes an AI workspace and names no orchestration of Claude Code or Codex, no board and no pipeline |
| subsy/ralph-tui | MIT; TypeScript; 2,475 stars; pushed 2026-11-04 | A terminal UI that connects eight coding CLIs to a prd.json or Beads tracker and runs tasks one at a time, with remote control of instances on other machines. | for a task board it adds nothing, since it takes tasks from prd.json or Beads one by one, with no review or decision step, and its remote-instance view is a terminal over separate loops, not one backend. |
| a5c-ai/babysitter | MIT; JavaScript; 1,948 stars; pushed 2026-11-01 | Its README says it is a process engine: a workflow written in code that the agent follows step by step, with approval breakpoints and a journal of every step, run as a plugin inside each harness or from a host-side CLI over 12 harnesses. | for pipelines shared by projects, its process runs inside one harness session at a time as a plugin, and its README shows nothing on sharing a process across projects or named agents that the formats read in code lack (coleam00/archon's packs pinned by commit, github/gh-aw's updates by 3-way merge); of its 12 harnesses its README calls two fully worked |
| spec-kitty/spec-kitty | MIT; Python; 1,753 stars; pushed 2026-12-01 | A Python CLI that keeps specs, plans, work packages in lanes (planned to done), review, accept and merge state in the repository, with git worktrees per agent and a retrospective per mission. | for decisions kept in git and a review of past work it adds nothing: its lanes and review/accept/merge gates are a board with review, and its per-mission retrospective with staged proposals is what the Symphony's dream tasks do on a count of closed tasks. |
| umputun/ralphex | MIT; Go; 1,526 stars; pushed 2026-11-29 | A Go CLI that executes a Markdown plan task by task in a fresh Claude Code session (or, with --codex, through the Codex CLI for every phase), runs validation commands, commits, then runs five parallel review agents, an external Codex or custom review and a second review, with a web dashboard and notifications. | for agents used by role it adds little: an independent reviewer with send-back and a model per role are the Symphony's, and its five review lenses are configurable prompts run as subagents of the one harness in use (Claude Code's, or Codex's multi_agent with --codex), not named agents across projects. |
| open-gsd/gsd-pi | MIT; TypeScript; 1,399 stars; pushed 2026-12-02 | Its README says it is a local-first terminal coding agent that plans, implements, verifies and advances through milestones, slices and tasks. | for the memory of decisions, its .gsd/ folder holds what the Symphony's decision cards in git already hold, and it is a coding agent of its own that uses Claude Code or Cursor only as model providers |
| anandchowdhary/continuous-claude | MIT; Shell; 1,387 stars; pushed 2026-10-29 | A bash and PowerShell script that runs Claude Code or Codex in a loop, opens a pull request per iteration, waits for checks and reviews, merges or discards, and stops on a run count, duration or dollar limit. | for cost per task it adds nothing, since a spend limit that stops work is what Paperclip's budgets do and the Symphony already prices each task; its README names Claude Code and Codex. |
| modu-ai/moai-adk | Apache-2.0; Go; 1,264 stars; pushed 2026-12-02 | A Go harness around Claude Code (with Codex-only and GLM options) with a SPEC plan-run-sync lifecycle, a leader session handing cards to numbered lane sessions, evidence-bound completion reports, decision memory and a web console. | for navigating documents and the record of decisions it adds no idea the survey lacks: tying a decision or a spec to the code it governs is in mbeacom/adrkit and shuxueshuxue/spexcode by their READMEs and in sherwinvishesh/clara's graph, read in code, and none of the four has it; proposed rule changes approved first are the Symphony's dreams, and its leader handing cards to lanes is the Symphony's orchestrator and executors. |
| vercel-labs/eve-software-factory-template | MIT; TypeScript; 1,201 stars; pushed 2026-11-25 | A Vercel-deployed template on the eve framework where a triage step and stations (classifier, researcher, analyst, implementer, reviewer) each run as an agent with its own sandbox and tools and deliver a draft pull request. | for harness support and one backend it adds nothing usable, since its stations run on the eve framework and not on Claude Code or Codex, and its per-command scoped credentials are close to Paperclip's run-bound token mint and tool call policies. |
| cyrusagents/cyrus | Apache-2.0; TypeScript; 924 stars; pushed 2026-12-02 | Its README says it is a background agent assigned issues in Linear, GitHub, GitLab, Slack, Zulip or Plane that opens a worktree per issue and runs Claude Code, Codex, Cursor, Gemini or OpenCode. | for harness support and intake, it is one path from an assigned issue to a session, and T3 Code's tracker connections and Paperclip's harness adapters already cover both |
| bastani-inc/atomic | MIT (stated; the GitHub API reports NOASSERTION); TypeScript; 888 stars; pushed 2026-12-02 | A coding-agent CLI of its own (crediting Pi) with subagents in worktrees, an 'intercom' between sessions, escalation to a human supervisor and workflows written as skills, with optional PostgreSQL storage. | for several harnesses it adds nothing, since its README says it connects to model providers directly rather than running Claude Code or Codex, and its graphs of checks and gates are what fabro-sh/fabro, the-open-engine/zeroshot and nrslib/takt (read in code) show. |
| agent-field/codeaf | Apache-2.0; Go; 885 stars; pushed 2026-12-02 | A single Go binary coding harness for open models (and Codex through a ChatGPT plan) with one terminal window over all projects, tasks split from a chat into branches, a 'needs you' queue, six model seats chosen per call with a per-task spend limit, built-in specialists for building, review and security, and an 'organization' server a company hosts that people join from a desktop app. | for harness support it adds nothing, since it is a harness of its own that calls model providers. Its other parts are already in the four: the 'needs you' queue across projects is Paperclip's inbox and the Symphony's queue of decisions, the per-task spend limit is Paperclip's budgets, and its organization mode, several people on one hosted server with each chat in its own sandbox, is what Paperclip's people in a company and sandboxed execution targets do, here for its own harness only. |
| intrect-io/openswarm | MIT; TypeScript; 871 stars; pushed 2026-11-21 | A review gate that reviews a diff, fixes confirmed findings in sandboxes, re-reviews and runs repository checks, locally or as a GitHub Action, with an optional Linear daemon and a typed memory store. | for the memory layer it adds little: lessons from review rejections recalled into the next task are what alexsergivan/kwant (read in code) derives from send-backs, and the decay and contradiction detection its README describes are what the memory projects read in code (akitaonrails/ai-memory, getzep/graphiti) do. |
| ethanplusai/codex-on-crack | MIT; JavaScript; 825 stars; pushed 2026-10-03 | A Codex plugin with skills for planning, delegation to other models (including Claude Code with one Opus model) and review, plus an optional panel for phases, usage counters and feedback. | for several harnesses it adds nothing, since Codex is the one host and its Claude route supports one model only, by its README's own words. |
| warpdotdev/oz-for-oss | MIT; Python; 320 stars; pushed 2026-11-16 | Its README says a Warp-hosted Oz agent triages issues, drafts product and tech specs, opens and reviews PRs through a webhook control plane. | for harness support, every role runs Warp's hosted Oz agent |
| orbi-build/orbi | AGPL-3.0; Python; 263 stars; pushed 2026-12-01 | Its README says a labelled GitHub issue becomes an independently reviewed, merged PR and a tagged release, with development run in Pi. | for the task board, it uses GitHub Issues as its only board along one fixed path run by Pi, with an independent review the Symphony's board already enforces |
| sortie-ai/sortie | Apache-2.0; Go; 234 stars; pushed 2026-12-02 | Its README says it polls GitHub, GitLab, Gitea, Linear or Jira and turns tickets into sessions of Claude Code, Copilot, OpenCode, Codex, Kiro or Gemini configured by one WORKFLOW.md. | for the task board, it is a dispatcher from an outside tracker to one agent per ticket with no pipeline of steps and no person's gate, which adds nothing the Symphony's board with review and Paperclip's cost record lack |
| henrylach/taskplane | MIT; TypeScript; 222 stars; pushed 2026-10-26 | A Pi package that plans a batch of tasks into dependency waves, runs each in a worktree with supervisor, worker, reviewer and merger agents, and shows a local dashboard | for several harnesses it runs only on Pi, and its board with dependencies, worktrees and an independent reviewer adds nothing the Symphony's board lacks. |
| looptroop-ai/looptroop | MIT; TypeScript; 183 stars; pushed 2026-12-02 | A local web app that turns a ticket into an interview, a PRD and small beads planned by a council of models, runs each bead in an OpenCode worktree with fresh-context retries, and ends in a pull request | for several harnesses it runs code only through OpenCode, and its main addition, a vote of models on a plan, is not one of the needs the owner named. |
| mksglu/hatice | MIT; TypeScript; 169 stars; pushed 2026-10-12 | A TypeScript reimplementation of OpenAI's openai/symphony that polls Linear, GitHub Issues or GitLab and runs Claude Code Agent SDK sessions in isolated workspaces with retries and a dashboard | for several harnesses it runs only the Claude Code Agent SDK, and its cost per session does not go past Paperclip's cost per task. |
| dmae97/omk | MIT; TypeScript; 155 stars; pushed 2026-12-02 | A terminal coding agent forked from pi that switches models in one session, loads subagents as an option and ends a goal only when a named check exits 0 | for several harnesses it is a harness of its own (it reuses Claude Code or Codex logins as model providers), not something that orchestrates Claude Code and Codex. |
| os-factory/har | Apache-2.0; TypeScript; 138 stars; pushed 2026-12-02 | A CLI and MCP server that gives each agent a slot (worktree, branch, ports, database), runs the project's own checks through one pipeline and keeps a proof tied to the checked tree | for evidence per task, its proof bound to the checked code is what the Symphony's recorded runs and approval of the exact branch tip already do; the per-slot ports and database are not among the owner's needs. |
| tim-smart/lalph | MIT; TypeScript; 137 stars; pushed 2026-10-11 | Its README says it pulls work from GitHub Issues, Linear or another source into a loop that runs agent presets in worktrees, with issue dependencies, an optional review agent and an optional pull-request flow with auto-merge. | for the task board, issues run in worktrees with dependencies and an optional review agent are what the Symphony's board does with staffing and independent review, and its README describes no queue of decisions, cost or several people, nor anything on the board done better |
| rubenmarcus/ralph-starter | MIT; TypeScript; 109 stars; pushed 2026-10-21 | A CLI that pulls a spec from GitHub, Linear, Notion, Figma, a URL or a file and runs a coding agent CLI in a loop with validation, a circuit breaker and git automation | for cost per task, it estimates tokens and cost per iteration, which Paperclip's counted cost per task already covers, and as a loop runner it has no board or review to add. |
| mastra-ai/softwarefactory-template | Apache-2.0 (stated in its README; no LICENSE file at the repository root); TypeScript; 73 stars; pushed 2026-11-18 | Its README says it is a factory server from a template that turns GitHub, Linear or Jira issues into plans, implementations and reviewed PRs. | for harness support and one backend, its agents run on the Mastra framework with model providers rather than Claude Code or Codex, and its default auth, storage and sandboxes are Mastra platform services |
| clipboardhealth/groundcrew | MIT; TypeScript; 70 stars; pushed 2026-12-02 | Its README says it dispatches tasks from Linear, Jira or local files to the real claude, codex, cursor-agent or pi CLI in a terminal pane, one sandboxed worktree per task, skipping tasks whose blockers are open. | for the task board, dispatch from a tracker to a sandboxed worktree per task is what the Symphony's board does, and it keeps no board of its own; its routing by quota room is also in latand/delegatus, read in code, which picks accounts by quota headroom |
| gethuman-sh/human | MIT; Go; 68 stars; pushed 2026-10-15 | A Go CLI, daemon and desktop board that connect trackers, docs, designs and analytics to Claude Code in a devcontainer with a firewall, a secret-redacting filesystem, declarative policy rules and a cost ledger per ticket | for several harnesses it runs only Claude Code, and for permissions and cost per task its README describes what Orkas, Paperclip and the credential designs read in code elsewhere in the survey already cover. |
| renseiai/donmai-libraries | MIT; TypeScript; 66 stars; pushed 2026-11-30 | Its README says it runs a Linear backlog through development, QA and acceptance stages with Claude, Codex, Spring AI or A2A agents. | for one backend, it puts work on a Redis queue beside its store and ties intake to Linear, and its fixed stage path adds no pipeline format to share |
| autoresearch-factory/agon | MIT; Python; 58 stars; pushed 2026-10-06 | A Claude Code plugin that moves a research topic through idea, proposal and experiment stages with scientist, coder, auditor and reviewer roles and file handoffs | for pipelines shared by projects it offers fixed research stages run inside Claude Code only, not a pipeline for software tasks over several harnesses. |
| crewplaneai/crewplane | Apache-2.0; Python; 56 stars; pushed 2026-12-01 | A Python CLI that runs a workflow kept in a versioned Markdown file, gives each stage to Claude Code, Codex, Copilot CLI, Gemini CLI, OpenCode or Ollama, and writes each stage's inputs, outputs, logs and tokens under.crewplane | for pipelines shared by projects its workflow lives in one repository's.crewplane folder with no stated way to share it across projects, and the Markdown workflow over several harnesses is already read in code elsewhere in the survey. |
| cskwork/oh-my-symphony | Apache-2.0; Python; 46 stars; pushed 2026-11-30 | Its README says it is a multi-agent fork of openai/symphony's reference implementation: a kanban of Markdown tickets, each in its own worktree with one of eight CLIs or an ACP agent. | also a board, with nothing the Symphony's board lacks: its verify command on a lane is what the Symphony's evidence gate does, and it has no independent review |
| lucagazzola/forgeo | MIT; Python; 35 stars; pushed 2026-11-01 | A Python daemon that takes the oldest open task whose dependencies are done from a JSON, GitHub, GitLab, Jira or HTTP backlog, runs any agent CLI on it, commits, and marks it BLOCKED with a BLOCKER.md when it needs a person | for the board and the queue of decisions it is a smaller board (one task at a time, a blocker file for a person) with nothing the Symphony's board, cards and refactor reviews on a count lack. |
| geocodio/yak | MIT; PHP; 35 stars; pushed 2026-12-02 | A Laravel server that takes small tasks from Slack, Linear, Sentry, GitHub, email and a dashboard, runs Claude in a sandbox on an Incus and ZFS fleet, opens a pull request, reviews pull requests and serves a preview for each branch | for cloud and several people on one instance: its README says a Claude Code session moves to the server sandbox and back, which T3 Code already does by moving an idle thread with its uncommitted edits to a linked machine; a URL behind sign-in for each open pull request is close to Paperclip's preview addresses for workspace services and its work products listing preview URLs; and each person's own Claude account is Paperclip's personal or shared provider accounts chosen per agent. For several harnesses it runs only Claude. |
| rxdt/loopgate_harness | MIT; Python; 28 stars; pushed 2026-11-12 | A Python loop runner that pipes one fixed prompt to any agent CLI each iteration and lets a commit land only through pre-commit and pre-push quality gates. | for pipelines and the task board it adds no stage format, no queue and no review: one prompt in a loop, with gates that are git hooks running lint, types, tests and mutation checks. |
| rochecompaan/patchmill | Apache-2.0; TypeScript; 23 stars; pushed 2026-12-01 | Takes tracker issues (GitHub, Forgejo, Gitea) through triage, spec, plan and code to a pull request with the Pi agent, with optional spec and plan approval gates, a web board with shared web sessions, and a retro after each issue run. | It runs only the Pi agent, so it adds nothing to several-harness support, and its retro reviews one issue's session files where the Symphony's dream already reads a window of closed work and files findings as tasks. |
| thomasmeadows/hivedispatch | Apache-2.0; Go; 19 stars; pushed 2026-10-03 | A Go worker that polls Jira or GitHub Issues by board column, has per-repository planning, coding and review agents each on its own executor (Claude Code, Codex, Grok Build, Antigravity, OpenClaw), and opens pull requests it never merges. | for agents by role it adds per-repository role agents that Paperclip's roles and harness choice already give, and its one distinct choice, the tracker as the only coordination store, runs against the owner's wish for one backend of their own. |
| mindflock/mindflock | Apache-2.0; Python; 16 stars; pushed 2026-12-01 | Its README says it is a desktop app that turns each ticket assigned to you into a seeded agent session in its own worktree along a route of checks and approval stops. | for the desktop app, the diff and the queue, its views are what T3 Code's desktop app, diff view and Needs-you list already give, for one person on one machine |
| itsomidkarami/kraft | Apache-2.0; Python; 16 stars; pushed 2026-12-02 | Its README says it takes a coding agent from spec to PR in its own worktree as YAML chains of agent, command and gate nodes, stopping only for a person's decision. | for shared pipelines and decisions, its chains shared by add-ons repeat nrslib/takt's packages and microsoft/conductor's registry, its gates are what the Symphony's gates do and its caps are Paperclip's budgets; it is one person's local server |
| stratonext/software-factory | MIT; Python; 12 stars; pushed 2026-10-09 | A local CLI and daemon that runs requests through YAML pipelines of Claude Code, shell and typed-judgment steps, each request in its own worktree, with pipelines kept per repository or in a global folder for every repository. | for pipelines shared by projects, T3 Code's global workflow files already share pipelines across projects and nrslib/takt and owainlewis/machinist were read in code for the YAML step format, so its only addition is a two-tier name lookup. |
| namerekt/even-keel | MIT; TypeScript; 10 stars; pushed 2026-12-02 | A local service with one web page that works a project's tasks one at a time in blocker order, one session and worktree per task, over Claude Code, Codex, OpenCode or Copilot, from its own tracker or seven external ones. | for the task board it is a serial queue with no review stage, and for cost per task its before-and-after view of rule changes is close to the Symphony's experiments measured on cost, while the wait on usage limits is already in T3 Code and Paperclip. |
| microsoft/amplifier-bundle-attractor | MIT; Python; 8 stars; pushed 2026-10-09 | Its README says it implements the strongdm/attractor pipeline spec as DOT graphs (plan, implement, test, review) in a bundle for microsoft/amplifier. | for pipelines, its nodes run Amplifier's own agent loop over model APIs, not Claude Code or Codex sessions, and fabro-sh/fabro, read in code, already carries the Attractor spec |
| vitalik1921/cage | MIT; TypeScript; 6 stars; pushed 2026-11-04 | A TypeScript-only checker, run at the agent's Stop hook in Claude Code or Codex, that keeps a Markdown spec of contracts and Gherkin rules, the code and the tests in agreement, and stores an agent's review verdict with a hash of its material so it goes stale when that material changes. | for a record of decisions it adds only staleness of a review verdict at the level of one contract, in one language, where the Symphony's verdicts already name the head they read; it has no board, pipeline or queue. |
| shipmill/shipmill | MIT; Python; 5 stars; pushed 2026-12-02 | Claude Code skills plus GitHub Actions and a CLI that take GitHub issues through triage, fix, review, release lanes, deploy and watch, with GitHub as the only state and one policy file saying how far automation goes. | for the queue of decisions its take/tell/ask/leave policy is close to the Symphony's auto-approval of cards by the project's own command, and it runs only in Claude Code, so it adds nothing to several-harness support. |
| shinpr/ovenspring | MIT; Rust; 3 stars; pushed 2026-12-02 | One local executable where a lead agent proposes a sprint with key results in Slack, coding agents (Claude Code, Codex, OpenCode or Antigravity) take each issue through design, review and merge, and decisions on held kinds of change are asked in Slack. | for decisions and dreaming its Slack approvals are what Paperclip's Slack cards and machinist's tripwire do, and its sprint review proposing changes to the agents' agreements is what the Symphony's dream and Orkas's background review do; the key results judged by evidence are a small addition the owner has not asked for. |
| netbka/aiworks | MIT; JavaScript; 1 stars; pushed 2026-12-02 | A Windows-only local workplace where Claude Code (with Codex as checker or backup) runs approved plans step by step, a separate checker agent verifies each step, and a 'Needs you' list holds only sign-ins, access, payment and chosen acceptances. | for the queue of decisions its 'Needs you' list is what T3 Code's and Paperclip's already give, and it runs on one Windows PC, so it adds nothing to running on cloud infrastructure or several people on one instance. |
| bborbe/github-dark-factory-agent | BSD-2-Clause; Go; 0 stars; pushed 2026-11-29 | Its README says a controller sends approved specs over Kafka to a Kubernetes Job that runs claude --print through planning, execution and an AI review. | for running on cloud infrastructure, it is one Claude-only job wired to its maintainers' Kafka pipeline and task vault, with nothing reusable as a pipeline |
| crunaldo/codex-autopilot-kit | MIT; JavaScript; 5 stars; pushed 2026-11-01 | An npm CLI that writes Codex subagent role files (explorer, worker, reviewer) and Goal templates into a repository. | for agents used by role it adds nothing: four fixed Codex roles with a read-only reviewer are a subset of the roles and independent reviewer of the Symphony, it supports Codex only, and its run receipts are typed in by hand with no token count. |
| elasticclaw/elasticclaw | Apache-2.0; Go; 41 stars; pushed 2026-12-02 | A self-hosted Go server that turns Linear, GitHub Issues, Shortcut or webhook events into agent runs in Daytona, Replicated CMX or exe.dev sandboxes, with scoped GitHub App tokens and PR and CI watch. | for pipelines it adds no capability: the Symphony already commits a declared workflow with typed edges, guards and effects, T3 Code runs durable workflows started by issues, PRs and webhooks with agent steps and PR waits, and the Symphony mints scoped GitHub App tokens. The agent inside is OpenClaw only, so it adds nothing to harness support; Paperclip already has Daytona and exe.dev sandboxes. What remains is YAML in place of TOML or code. |
| emi-group/genesis | AGPL-3.0; Elixir; 707 stars; pushed 2026-12-02 | An Elixir runtime with a Tauri desktop app and headless server where manager agents recursively break an objective into tasks for executor agents in git worktrees. | for harness support it adds nothing, since it calls models through its own runtime and provider profiles rather than driving Claude Code or Codex; for agents by role its recursive manager tree is the shape of Paperclip's org chart, and its desktop app and diff view add nothing over T3 Code. |
| iusztinpaul/squid | Apache-2.0; Python; 229 stars; pushed 2026-11-17 | A Claude Code plugin that runs a fixed five-agent pipeline (architect, engineer, tester, PR reviewer, on-call) from a feature spec to a pull request, with a model pinned per agent. | for agents by role it is one fixed pipeline for Claude Code alone, with a model per role and two human gates (plan approval, merge), which the Symphony's model per role and review stamps already give; it adds no harness, no board and no cost record. |
| jnmetacode/agency-orchestrator | Apache-2.0; TypeScript; 2,517 stars; pushed 2026-12-02 | A CLI, web studio and Electron app that turns one sentence into a DAG of steps run by roles picked from 276 prompt personas, aimed at plans, reports and media rather than code. | for agents by role its roles are prompt personas for one-off business deliverables, with no per-agent permissions, memory or work across projects, so it adds nothing to the named agents of Orkas or the roles of Paperclip. |
| josstei/maestro-orchestrate | Apache-2.0; JavaScript; 493 stars; pushed 2026-11-02 | A plugin of 39 specialist agents and an Express or four-phase workflow, built from one source tree into plugins for Antigravity, Claude Code, Codex and Qwen Code, with session state archived under docs/maestro/. | for agents by role and several harnesses it is a set of prompts and phase gates installed into each host, with no board, no record of decisions beyond archived session files and no cost count; nwave-ai/nwave does the same packaging for more hosts. |
| lazyagi/lazymind | Apache-2.0; Go; 968 stars; pushed 2026-12-02 | A desktop app and team service for knowledge work (reports, slides, images) that runs skills as state-machine workflows with approval checkpoints over a retrieval knowledge base, and exposes them to Codex and DeepSeek Harness. | for pipelines and memory it is built for non-programmers producing documents and slides over a document knowledge base; its coding-agent side is a plugin for Codex and DeepSeek Harness only, and it has no board, no diff view and no record of decisions on code. |
| oculairmedia/vibesync | MIT; TypeScript; 3 stars; pushed 2026-11-18 | A Bun service that runs Gas Town formula packs as Beads molecules per registered project, dispatching steps to that project's role agents through a Letta wrapper over Iroh. | for pipelines shared by projects, its README says the formulas are the Gas Town pack (mayor plans, coder, reviewer, tester) bound per project to role agents, a model the survey already read in gastownhall/gascity, here tied to Beads, Dolt and Letta agents over Iroh rather than to Claude Code or Codex. |
| openzot/openzot | MIT; Go; 31 stars; pushed 2026-11-20 | A single-binary harness of its own that works through YAML work orders (objective, acceptance criteria, constraints) against any OpenAI-compatible provider. | for harness support it is a harness of its own over model APIs, not a driver of Claude Code or Codex, and its README shows no board, decision queue, review or cost per order, so a queue of order files is all it would bring. |
| sethgammon/citadel | MIT; JavaScript; 943 stars; pushed 2026-11-26 | A plugin layer for Claude Code and Codex with one `/do` entry point, repository-local state and handoffs, evidence states and a 'Needs You' stop. | for the memory layer, its README offers repository-local decisions, discoveries and handoffs for one agent session to resume from, with no store shared across projects and no review of past work; its evidence states (passed, failed, blocked, unknown) and resume point repeat what a task board already records. |
| stealth-factory/opscope | AGPL-3.0; Rust; 40 stars; pushed 2026-11-28 | A set of terminal widgets for panes beside coding agents: agent activity, token use and rate limit left per agent, pull requests, CI, deployments and machine state. | for counting tokens, its `agent-usage` widget counts per agent login on one machine, not per task, and the widgets only display; they keep no record that a board, a decision queue or a cost report could use. |
| tobihagemann/turbo | MIT; Shell; 428 stars; pushed 2026-12-01 | A set of Markdown skills for Claude Code and Codex that takes one change through plan, build, try, polish (with the other model as peer reviewer), learn and ship. | for the memory layer, its `/self-improve` step writes corrections into the repository's instructions, memory and skills at the end of one session, with no store of decisions, episodes or lessons and no scheduled review of past work; its cross-model review is one session calling the other harness, not a board of agents. |
| yegor256/jinka | MIT; JavaScript; 21 stars; pushed 2026-12-02 | Command-line tool that runs agents on a written wish file, for example to keep a GitHub repository in good shape. | for pipelines, its README describes only a wish file and one command: no roles, no board, no review, no record of decisions and no harness named, so there is nothing in it to compare or learn from. |
| yuanyii/multi-agent-flow | MIT; Python; 33 stars; pushed 2026-10-22 | Skill package (Chinese README) with eight fixed specialist roles, a task state machine with gates, a local-network kanban server and a human-only acceptance step, installed into Claude Code, Codex, Cursor, OpenCode and others. | for the task board and the decision queue, it is also a board with roles, gates and a person's final acceptance, but its sharing is one master token with read-only viewers and no user accounts, its decision record is an ADR written at stage close, and the Symphony's board already has dependencies, independent review, stamps and decision cards in git. |
| aarcange/synthmerge | GPL-3.0-or-later or AGPL-3.0-or-later (README only; no licence file); Rust; 0 stars; pushed 2026-11-20 | A CLI that resolves git conflict markers by asking several model endpoints in parallel and leaves the proposals for review in the editor. | for following an upstream, it resolves conflicts through model APIs rather than Claude Code or Codex, and a reviewed model resolution is what vibeci/vibeci (read in code) does with an audit of what the model wrote; the consensus of several models is the one difference |
| agentprism/agentprism-workflows | Apache-2.0; TypeScript; 8 stars; pushed 2026-11-24 | A TypeScript SDK and MCP server that run workflow scripts of agent, parallel, gate and checkpoint calls over Claude Code, Codex, OpenCode and pi through ACP. | for pipelines shared by projects, workflows written as TypeScript with durable runs and questions to a person are what T3 Code's workflows already do; what differs, a harness chosen per call, the-open-engine/zeroshot (read in code) shows by binding each node to a harness |
| amalgamator-ai/amalgamator | Apache-2.0; Python; 12 stars; pushed 2026-12-02 | A Python toolkit for GPU inference analysis and for backporting fixes between branches with a model. | for following an upstream, it ports fixes between release lines of one project rather than folding an upstream into a fork, calls model APIs rather than Claude Code or Codex, and its record per change is what aryehlev/undrift (read in code) keeps per upstream change |
| basilisk-labs/agentplane | MIT; TypeScript; 87 stars; pushed 2026-11-30 | A CLI that keeps task state, lifecycle, pull-request routing, evidence and closure for coding agents in git. | for the task board and the record of decisions, approvals kept in git and evidence before closure are what the Symphony's decision cards in git and evidence gate already do, and its README shows no pipeline format, harness list or cost to compare |
| bierdav/fork-kit | Apache-2.0; TypeScript; 0 stars; pushed 2026-11-27 | A GitHub Action and App flow that keeps a fork merged with its upstream through one sync pull request built with git merge-tree. | for following an upstream, a sync pull request held for a person with a JSON result for a repair agent is what vibeci/vibeci's branch mode and brandonroberts/graft's sync.json (both read in code) give; per-patch file ownership is the one difference, and it calls no model |
| codesweep-ai/campaign | Apache-2.0; HTML; 3 stars; pushed 2026-11-20 | A CLI that gives a team of Claude Code, Codex or OpenCode agents one mission, each member in its own Firecracker microVM, with one member as orchestrator. | for agents by role, an orchestrator agent that splits and reviews work for role members is what the Symphony's orchestrator and executors do through the board; its dispatch files add no board, queue for a person or cost record |
| constellation-works/orbit | MIT; Rust; 24 stars; pushed 2026-12-02 | A local Rust runtime where agents propose tasks a person approves, then plan, execute and review each in a sandboxed worktree and open a pull request. | for the task board, proposed tasks approved by a person, file locks and stage records are what the Symphony's board already has; a task id on every commit is the one difference |
| dangtrivan15/choruskube | AGPL-3.0; Java; 11 stars; pushed 2026-12-02 | Runs a graph of Claude Code tasks, scripts and approval gates, each node in its own container on Docker or Kubernetes, under Temporal with a Spring Boot API and a React UI. | for one backend and harness support, it puts Temporal beside a Spring Boot store and names Claude Code only; gated graphs with a container per run are shown in code by tencent/loopforge and owainlewis/machinist |
| defilantech/meitheal | Apache-2.0; Go; 1 stars; pushed 2026-11-30 | A Kubernetes-native harness that dispatches coder, verifier and reviewer agents across cluster nodes and Macs, each through its own Go loop on self-hosted models. | for harness support, it runs its own function-calling loop on self-hosted models, not Claude Code or Codex; for running on remote hosts, Paperclip's SSH and Kubernetes targets already reach them |
| earlye/nqaf | MIT; Shell; 0 stars; pushed 2026-11-27 | Shell scripts that keep fixes to third-party projects as numbered prompts with the patch each last produced, and re-apply them when upstream moves. | for following an upstream, intent kept per change and an agent called only where the patch fails are what brandonroberts/graft (read in code) does with graft.md and its fit check; its runs are manual scripts |
| eduwass/fork-stack | MIT; Shell; 0 stars; pushed 2026-10-07 | An agent skill and a bash script that keep a fork as a short stack of its own commits replayed on upstream. | for following an upstream, a rebase with an undo point and verification is what brandonroberts/graft's repo mode (read in code) does; the before-and-after range-diff is a review aid only |
| elliotdrel/patch-md | MIT; JavaScript; 0 stars; pushed 2026-11-26 | A draft convention and three agent skills: a root PATCH.md records why a fork changes upstream behaviour, and an update skill rebases using it. | for following an upstream, a recorded intent per fork change used when rebasing is what brandonroberts/graft's graft.md (read in code) does with required Invariants and History; the CI check that the record keeps up with the code is the one difference |
| epicsagas/epic-harness | Apache-2.0; Rust; 22 stars; pushed 2026-12-02 | A Claude Code plugin whose /orbit runs spec, test-first build, check, ship and an evolve step that writes skills from what broke. | for dreaming tasks, a step after each run that writes skills is close to the Symphony's dream tasks on a count of closed work, and for several harnesses it is Claude Code only; its README says anonymous telemetry is on by default |
| fastjvm/coga | Apache-2.0; Python; 6 stars; pushed 2026-12-03 | A local CLI over coding agents with per-task context, knowledge and workflows kept as Markdown in git. | for pipelines shared by projects, its README gives one line on workflows as Markdown files, which github/gh-aw and nrslib/takt (read in code) show in full |
| gannonh/kata-symphony | MIT; Rust; 68 stars; pushed 2026-11-23 | A Rust orchestrator that polls GitHub or Linear and runs parallel agent sessions from a project's WORKFLOW.md, with SSH worker pools; no relation to the owner's product is stated. | for running on several machines, Paperclip already runs agents over SSH, and slots per ticket state add little to the Symphony's board; it is operated through a Pi extension |
| jieyuexing/fork-guard | MIT; JavaScript; 0 stars; pushed 2026-11-25 | A Node CLI, Action and agent skill that rank a fork's changes to upstream files by past conflicts and churn and flag growth in hot files. | for following an upstream, it calls no agent and folds in nothing; it only warns when a fork's changes grow into upstream's busiest files |
| joshuaswarren/release-agent-sentinel | MIT; TypeScript; 0 stars; pushed 2026-10-10 | A TypeScript CLI and scheduled Action that open one issue per new upstream release or npm dist-tag, seeded with a prompt for a coding agent. | for following an upstream, filing one issue per release is a scheduled poll whose output the Symphony's GitHub issue exchange could take in; the agent work is left to whatever reads the issue |
| ldangelo/foreman | Apache-2.0; Elixir; 3 stars; pushed 2026-12-02 | An Elixir runtime with a workflow catalogue, a Go CLI and a terminal sidebar listing runs per project with a queue of waiting work. | for pipelines and the queue of decisions, its README shows a workflow catalogue and a waiting list without a format or decision record to compare; coleam00/archon (read in code) has both |
| madmatt112/spec-workflow-mcp | GPL-3.0; TypeScript; 3 stars; pushed 2026-12-02 | An MCP server and dashboard that move specs through requirements, design and tasks with an approval gate at each step. | for the queue of decisions, an approvals page for spec steps is what the Symphony's decision cards do; review of a spec by a fresh agent before approval is the one addition |
| marsken88/dsh-studio | Apache-2.0; JavaScript; 37 stars; pushed 2026-12-02 | A DeepSeek Harness plugin with a kanban, role agents and an internal market for a company's requirements and tasks. | for harness support it runs in DeepSeek Harness alone, and for the record of decisions its design gate is what the Symphony's cards do before work starts; requirement traceability is the one addition |
| mathaix/fife | MIT; HTML; 4 stars; pushed 2026-10-29 | A reference factory that runs headless Claude Code in a Modal sandbox for each labelled GitHub issue. | for running on cloud infrastructure, a sandbox per issue on Modal is what Paperclip's Modal provider already does, and it runs Claude Code only |
| melcutz/software-factory | MIT; Python; 7 stars; pushed 2026-11-22 | An issue-to-merge pipeline on GitHub with planner, spec writer, builders in worktrees, parallel reviewers, approver and optional staging QA. | for pipelines shared by projects, a fixed role pipeline over GitHub issues with no format to share; its stages are what coleam00/archon's factory pack (read in code) runs |
| mertcandrks/codex-upstream-watch | MIT; JavaScript; 0 stars; pushed 2026-10-07 | A Codex plugin that fetches a chosen upstream branch during a session and tells Codex which changed paths touch the user's work. | for following an upstream, it only notices changes and folds none in, and it runs in Codex only |
| mickeyyaya/evolve-loop | Apache-2.0; Go; 8 stars; pushed 2026-11-30 | A Go pipeline that plans, builds and audits AI-written changes, with a reviewer from another model family and a shipping rule compiled into the binary. | for lessons, failures turned into rules and backlog items are what the Symphony's dreams file as tasks, and its cross-family review and compiled ship rule are what the Symphony's independent review and land gate do |
| miyu4u/git-many-manager | MIT; Rust; 0 stars; pushed 2026-12-01 | A Rust CLI and daemon that keeps several working trees in step with their upstreams on their own schedules, with conflicts resolved by agent CLIs. | for following an upstream, a resolution held for a person is what vibeci/vibeci's branch mode (read in code) gives, and its resolver CLIs are hermes and omp, not Claude Code or Codex |
| nico97118/git-ez | GPL-3.0; Python; 0 stars; pushed 2026-11-24 | A Python git extension that calls a model only for unresolved conflicts and keeps a journal of each resolution and its rationale. | for following an upstream and the record of decisions, it calls model APIs rather than a harness, and a reason per conflict is what the Symphony's import task already requires on its thread |
| nikoder/fold | MIT; Python; 1 stars; pushed 2026-11-26 | A pre-alpha control plane that dispatches tasks into incus instances running OpenCode, with a kanban, a Forgejo account per agent and a merge gate. | for the task board and the queue of decisions, two verdicts on the same head before a merge is what the Symphony's stamps at the tip require, and it runs OpenCode only |
| nillebco/varda | MIT; Rust; 12 stars; pushed 2026-11-18 | A Rust CLI that pulls work items from Azure DevOps, GitHub Issues, Jira or Markdown files and routes each to an agent by project path. | for the task board, routing tracker items to agents adds nothing the Symphony's board lacks, and its README names no review, queue for a person or cost |
| omegamc1331/agentic-software-factory | MIT; Rust; 30 stars; pushed 2026-12-02 | A local Rust runtime on SQLite that turns an objective or an issue into an editable task graph run in worktrees by five coding CLIs. | for pipelines and several harnesses, a plan split into tasks a person can change before work starts is what Paperclip's plan decomposition into child tasks gives; nothing else in its README goes past the projects read in code |
| panz-r/capybase-repo | Apache-2.0; Python; 0 stars; pushed 2026-11-27 | A Python tool that rebases a branch in an isolated candidate repository, with a local model for the hard conflicts, then compiles the result. | for following an upstream with Claude Code or Codex, it uses local model endpoints only, and its candidate promoted or discarded is what vibeci/vibeci's sandboxed merge and branch mode (read in code) do |
| rightcommit/rightcommit | Apache-2.0; Rust; 3 stars; pushed 2026-11-27 | A self-hosted Rust workflow engine for Claude Code, Codex and Pi where a job described in words becomes an editable workflow on a visual canvas. | for pipelines shared by projects, a canvas of agent, review and approval steps is what cocofhu/grasp (read in code) draws and edits, and its store is not confirmed |
| sabbour/agentweaver | MIT; C#; 8 stars; pushed 2026-12-03 | Generates agent roles, skills and a workflow from a description and runs the team in worktrees with review gates, with a web interface and MCP. | for pipelines and memory, its README says neither which harnesses it runs nor how its team memory and decisions are stored, so nothing can be compared |
| shilaoban666/dsh-imperial-court | MIT; JavaScript; 2 stars; pushed 2026-11-14 | A DeepSeek Harness plugin, documented in Chinese, that drives local Claude Code, Codex and others: one drafts, another reviews and can veto, and a person approves the merge. | for cost per task and review, a budget ledger and a reviewer from another harness are what Paperclip's budgets and the Symphony's independent review already give, and it runs inside DeepSeek Harness |
| sperano/gordon | GPL-3.0; Go; 0 stars; pushed 2026-12-02 | A dispatcher that turns GitHub and Vikunja webhooks into Kelos tasks on Kubernetes and writes each task's state and estimated cost back to the board. | for cost per task and the board, it is one person's glue between Vikunja and Kelos; cost per task and waits on usage limits are already in the Symphony and Paperclip |
| suisya-systems/claude-org-ja | MIT; Python; 16 stars; pushed 2026-11-22 | A Japanese-first multi-worker setup for Claude Code with a secretary session, a dispatcher and a curator that proposes skill changes. | for lessons, a curator proposing skill changes is what the Symphony's dreams do, and it runs Claude Code only, on tmux or WezTerm |
| the-aie/the-gibson | Apache-2.0; Shell; 46 stars; pushed 2026-12-02 | A portable SDLC harness for agent fleets from plan to deploy, with a retrospective that writes lessons, decisions and incidents to memory. | for dreaming and following an upstream, a retrospective that changes the harness is what the Symphony's dreams do, and keeping local changes in one folder is what nearform/lastlight's instance folder shows in more detail by its README |
| tongxuanrui/ai-iteration-cockpit | MIT; Python; 10 stars; pushed 2026-12-02 | A scaffold, documented in Chinese, that takes one iteration requirement through a plan, scheduled coding assistants and acceptance to a pull request a person merges. | for pipelines and the queue for a person, evidence tied to a commit and a person's merge are what the Symphony's evidence gate and landing by pull request do, and which assistants it drives is not confirmed |
| tosin2013/chalkeus | Apache-2.0; Go; 0 stars; pushed 2026-12-02 | Takes a Spec Kit roadmap item to a draft pull request, each worker in its own pod behind an allowlisting proxy, with an independent grader and a separate publisher. | for running on cloud infrastructure and approval, keeping the credential that writes away from the agent is what github/gh-aw (read in code) does with read-only agents and a separate job that applies writes |
| utakata-code/utakata | GPL-3.0; Dart; 6 stars; pushed 2026-10-31 | A spec-driven orchestrator CLI for Flutter apps with team roles, an intent-level plan and client records that agents may read but not write. | for the record of decisions, it is limited to Flutter projects, and decisions kept in files apart from agents are what the Symphony's cards in git are; the read-only rule is the one difference |
| victor-software-house/forkctl | MIT; Rust; 0 stars; pushed 2026-11-30 | A Rust CLI over git and StGit for forks carried as audited patch stacks, each patch with its intent, upstream status and drop condition. | for following an upstream, intent per patch with a record of when it can go is what brandonroberts/graft's graft.md (read in code) keeps, and it calls no model itself |
| voly-codes/voly | Apache-2.0; Python; 19 stars; pushed 2026-11-20 | A self-hosted control plane over Claude Code, Cursor, DeepSeek and OpenCode with roles by model tier, a billing fallback chain and a cost event per run. | for cost per task, cost per run and role is in the Symphony and Paperclip, and its spend control rests on Cloudflare AI Gateway, a hosted service, against one backend of the owner's own |
| vstlmkh/forge | MIT; Python; 8 stars; pushed 2026-11-22 | An agent harness installed into a repository with a six-gate spec-first cycle per ticket, a Markdown tracker and a typed knowledge base. | for lessons, rules a project teaches its agents are what the Symphony's RULES.md and dreams keep, and its tracker is a Markdown file |
| wingsofsky/longkeep | Apache-2.0; TypeScript; 5 stars; pushed 2026-10-30 | Documents and modules for long projects with coding agents, whose delegate module hands a subtask to another agent CLI. | for several harnesses and review, a recorded verdict before work is accepted is what the Symphony's independent review does |

## How it was measured

Every row is from the survey whose method and limits are in [its own
account](orchestration-landscape.md#how-it-was-measured) and [its
limits](orchestration-landscape.md#not-established): the figures are GitHub's as read on the
survey's day, a project read in code was read at the commit its account names and not run, and a row
not read in code is a lead from its README or from the entry of a list, never a finding.
