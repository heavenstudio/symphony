# Open-source orchestration projects: control planes for teams or companies of agents

One family in [the survey of open-source orchestration projects](orchestration-landscape.md): 147
projects, 31 of them read in code. Each has its licence, its figures on GitHub, what it does, what
it would add to the four systems already compared (the Symphony, T3 Code, Orkas and Paperclip) and a
verdict, and each project read in code has an account of what its code shows.

Shared control planes for people and coding agents: a server or coordination layer holds work,
identities, approvals and usage while harnesses run on local machines, remote hosts or containers. A
company-shaped schema does not by itself establish several human accounts, enforceable agent roles
or cost per task.

**Where the four sit.** In the frozen comparison, Paperclip supplies company membership, named
agents with reporting lines, issue approvals, budgets and sandbox execution. Its agent role is
chiefly a position, with queue and skill filters, not a general role router. The Symphony supplies
people and powers on a shared board, independent task review, and documents and decisions in git. T3
Code supplies interactive harness sessions, chat, diffs and remote environments for one owner,
including guest-thread access; Orkas supplies named specialists and memory on one person’s desktop.
Shared authority inside a live session is a narrower comparison than simply having teams or
approvals.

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

The 31 projects of this family that were cloned and read, not run, each at the commit its account
names. A second reader checked every reading against the code, and it was revised.

| Repository | Licence, language, stars, activity dates | What it does | What it would add | Verdict |
|---|---|---|---|---|
| humanlayer/humanlayer | Apache-2.0; TypeScript; 12,983 stars; pushed 2026-11-23 | Runs coding agents (Claude Code, Codex, OpenCode, Pi) on each person's machines and lets a team steer them from a desktop app, a web app and a daemon per host, over one Postgres. | Another person answering a harness's own permission prompt, recorded; time-limited prompting grants; commits attributed to sessions for cost per changed line. | **read for ideas** |
| yc-software/qm | MIT; TypeScript; 16,166 stars; pushed 2026-12-02 | A multiplayer team assistant in Slack and on the web, run in the team's own cloud, with scopes per person, room and project on Postgres; its only harness is Pi. | Access in a shared room limited to what every member present may see; credentials brokered outside the sandbox; a person-first run queue in one SQL function. | **read for ideas** |
| paradigmxyz/centaur | MIT or Apache-2.0 (dual); Rust; 1,468 stars; pushed 2026-12-02 | Shared team agents reached from Slack, each conversation in its own Kubernetes sandbox running Claude Code, Codex or Amp, on Rust services and PostgreSQL. | Credentials kept out of the sandbox by an egress proxy and a token broker, subscription sign-in included; ordered overlay repositories over an upstream without a fork. | **read for ideas** |
| openhands/openhands | MIT; TypeScript; 94,743 stars; pushed 2026-12-02 | A React UI, launchers and an Electron app over agent services in other repositories, running OpenHands, Claude Code, Codex and ACP agents locally or in the cloud; its team features call a closed hosted server. | Automations that declare typed outcome values and sync from git; a model's score of whether a conversation succeeded. | **read for ideas** |
| block/buzz | Apache-2.0; Rust; 37,887 stars; pushed 2026-12-02 | A self-hostable workspace where people and agents share channels and every message, workflow step, approval and git event is a signed event in one PostgreSQL log, with agents run over ACP. | Git hosting inside the same backend with a formally specified ref pointer; a hash-chained audit log; signed formats for agent memory, per-turn usage and owner attestation. | **read for ideas**: put forward only as a rival for one place |
| GoogleCloudPlatform/scion | Apache-2.0; Go; 2,155 stars; pushed 2026-12-02 | A Go control plane (Hub, runtime brokers, web UI) that runs ten coding-agent CLIs in containers on Docker, Podman, Kubernetes or Cloud Run, with role templates, several people and chat bridges. | Suggestion-mark review of Markdown, on by default; decision answers marked direct or agent-interpreted, command requests run under the approver's authority and rules on outbound messages, all off by default. | **read for ideas**: put forward only as a rival for one place |
| maister-dev/maister | MIT; TypeScript; 11 stars; pushed 2026-12-01 | A self-hosted control plane that runs Claude Code, Codex and other ACP harnesses through pipeline packages over git repositories: a Next.js web tier on PostgreSQL and a supervisor with its own SQLite on each host. | Packages of pipelines, named agents, skills and MCP servers pinned by git tag and checked by digest, shared across projects; a 3-way merge that keeps a package fork current with its upstream; token budgets per task and per tree of agents. | **read for ideas** |
| cloudflare/cloudflare-os | Apache-2.0; TypeScript; 11,898 stars; pushed 2026-12-02 | A multi-user company workspace on Cloudflare Workers where its own agent writes code snippets and reaches outside services only through gatekeepers that log reads and queue writes for approval; it runs no Claude Code or Codex. | Queued writes folded into later reads so the agent keeps working while a person decides (only for services with a reducer); a denial that retires dependent queued writes; a pending tray grouped by resource. | **read for ideas** |
| vtmocanu/uzi | MIT; Go; 158 stars; pushed 2026-12-02 | An issue-to-pull-request factory: a Go API on PostgreSQL, worker containers driving Claude (Agent SDK) or Codex (app-server), a plan gate for a person, a Helm chart with CloudNativePG and dollar cost per run. | A model credential, and for some users the harness, chosen before a run by the soonest rate-limit reset; a plan checked by the other model family before the person sees it. | **read for ideas** |
| get-concord-ai/concord-mcp | MIT; TypeScript; 1,767 stars; pushed 2026-11-30 | A local MCP server and CLI installed into fifteen harnesses so their sessions on one repository share claims, task notes and messages in SQLite; it launches no agent. | A per-harness table of whether and how a message reaches a busy or idle session; scope declared when work is claimed, with overlap warnings; a question to the user denied once so queued messages arrive first. | **read for ideas** |
| chorus-aidlc/chorus | AGPL-3.0; TypeScript; 1,239 stars; pushed 2026-11-29 | A Next.js server on PostgreSQL that takes work from idea to questions, to a plan of documents and task drafts, to approval, tasks and verification, with a daemon per machine that starts Claude Code, Codex and other harnesses. | A plan whose approval creates its tasks, the dependency edges among them and its documents in one transaction, refusing a cycle; a developer self-check beside the verifier's mark on each acceptance criterion. | **read for ideas** |
| lemma-work/lemma-platform | AGPL-3.0 (backend, web client, desktop); Apache-2.0 (CLI, SDKs, bundle format); Python; 664 stars; pushed 2026-12-02 | A self-hostable team platform where shared pods hold agents, workflows, tables and files, on a Python backend with PostgreSQL and Redis, with a Tauri desktop app that drives Claude Code and Codex over ACP on a person's paired computer. | Agent authority as the intersection of the agent's grants and the invoking person's access, with approvals keyed to the person; one list of what waits for each person, answerable from any surface and expiring to a denial. | **read for ideas** |
| codecast-sh/codecast | MIT; TypeScript; 53 stars; pushed 2026-12-02 | A team workspace that syncs the live sessions of eight local agent clients from their history files, with an inbox, tasks, documents, a decision queue, web, macOS and iOS apps, on a self-hosted Convex backend | decision authority a role earns and loses, merge authority gated on a measured regret-free rate, and decisions keyed to file paths and checked against a diff | **evaluate in full** |
| ng/yggdrasil | MIT; Rust; 0 stars; pushed 2026-11-12 | A Rust command-line coordinator on PostgreSQL that dispatches Claude Code sessions from a task graph on one host, in tmux and git worktrees | rules scoped by file glob, served when an agent edits a matching file or claims a task naming one, behind an approval that an edit voids | **read for ideas** |
| ahpio/ahpd | MIT; TypeScript; 29 stars; pushed 2026-12-03 | A daemon that serves agent sessions over Microsoft's Agent Host Protocol, with Claude, ACP agents (Codex among them) and pi as plugins, users and teams, and a file store | a standard session protocol that VS Code's Agent Sessions client speaks, limits per person, team, project or key, and a model gateway that takes the host's own tokens | **read for ideas** |
| christianreiss/codex-orchestrator | GPL-3.0; TypeScript; 22 stars; pushed 2026-12-01 | A fleet manager on MySQL with a Go wrapper per host that keeps Codex, Claude Code, Grok Build and Kimi Code configured, signed in and coordinated across many machines | each harness's own user config converged across hosts while the user's own keys are kept, and a subscription account chosen per launch by remaining quota | **read for ideas** |
| vggg/barony | MIT; Python; 9 stars; pushed 2026-10-27 | A Python CLI and Claude Code hook that govern several coding agents on one project from a second git repository of ledgers, handoffs and verdicts | one capability rule file labelled enforced or instructed per verb, and review verdicts kept as signed files in git and checkable offline | **read for ideas** |
| VictorMinemu/open-collaborative-ai-workspace | AGPL-3.0 (Apache-2.0 for its contracts, realtime client and OpenClaw channel); TypeScript; 0 stars; pushed 2026-12-02 | A self-hosted team chat workspace whose Work Zone lets several signed-in people watch, prompt and approve one Claude Code or Codex session on a member's machine | each queued prompt capped to its author's own rights inside one live session, and a permission tree of organisation units in which a deny wins by depth | **read for ideas** |
| agentscope-ai/AgentTeams | Apache-2.0; Go; 6,242 stars; pushed 2026-12-02 | A Go controller on Kubernetes APIs that runs each agent as a container and puts people and agents in Matrix rooms, with a task state machine and an attention inbox | model-provider keys held in a bundled gateway with one consumer per agent, model access tables per person and per surface, and harness approvals answered as chat-room events | **read for ideas** |
| olivaresai/olivares | AGPL-3.0-only (engine, modules, console); Apache-2.0 (SDK, connectors, clients); Business and Enterprise code is under a commercial licence and not in this repository; Go; 22 stars; pushed 2026-11-14 | One Go program with an embedded web console (SQLite or PostgreSQL) that starts, steers and stops Claude Code, Codex, Grok, OpenCode, Gemini CLI and Cursor sessions for several people, with an approval queue, a stop-all switch, cost per session and a hash-chained audit ledger | Approvals that count distinct people, with two required for a fixed list of infrastructure, secret and deletion actions and to re-enable the stop-all switch; a Claude Code PreToolUse hook that parks a built-in tool call on that shared queue and blocks when it cannot run. In the open edition agents' pushes, pull requests and launches need one approver and cannot be raised, and budget authoring, agent roles, scheduling and steering a colleague's session are stubs | **read for ideas**: the distinct-person quorum and the hook that sends a Claude Code tool call to a shared queue are worth reading; the parts nearest the owner's other needs (named roles, scheduling, budget authoring, steering a colleague's session) are stubs in the open edition, it has no desktop app or document review, and it is about 1.2 million lines of AGPL Go and TypeScript released as squashed dumps of a private tree |
| useagenthq/useagent | AGPL-3.0-only; a commercial licence is offered and the repository contains a contributor agreement; TypeScript; 482 stars; pushed 2026-12-03 | A self-hostable web workspace (Bun, Hono, PostgreSQL) that runs Claude Code, Codex and OpenCode through a fork of T3 Code's server, and Pi, in a sandbox per thread (Daytona, Cube, Box or a person's machine), with named bots, organisations, a per-member spend allowance and an Electron shell | T3 Code's server driven headless in each sandbox from a separate backend with its self-starting features off, and a fork log of what to re-port on each rebase (a checklist a maintainer runs); knowledge drafts from runs that an admin accepts; a runner that lends a person's machine with no inbound connection. Claude Code, Codex and Pi are off until the operator enables them, team memory needs an outside service, and its diff is rebuilt from recorded edit strings, not from git | **read for ideas**: running T3 Code's server under one backend, with its fork log, lies on the owner's fusion path; the rest largely repeats Paperclip and T3 Code, its board is a thin Kanban with no decision record, and its diff view is weaker than T3 Code's |
| k-k1/agent-fleet | Apache-2.0; Go; 14 stars; pushed 2026-12-03 | A self-hosted Go control plane with a persistent container per member (Compose, AWS ECS, Kubernetes, GKE) that runs nine coding CLIs as they are, in tmux or through their servers and ACP, with a browser console, tenants, session sharing and a token ledger per member | Each CLI pinned in one manifest, a watcher every two hours (its README says daily) that runs contract tests against the real interactive CLI on each new release and opens a pin-bump pull request for a person, in workflow code with no agent; named chat assistants per member with persona, backend, model and a three-level tool grant; tokens per session with unmeasured calls kept apart and dollar caps per session and queue; sessions, repositories and worktrees shared with another member read-only or read-write, with proposals and an owner lease, and sessions handed over. No task board, decision record or cost per work item; memory and queues are off by default | **read for ideas**: put forward only as a rival for one place |
| BlueprintLabIO/restless-core | Apache-2.0; its sheets service bundles LGPL-3.0-or-later code; its README reserves the name and marks; Rust; 11 stars; pushed 2026-11-21 | A self-hosted office for agents and people: a Rust daemon on PostgreSQL (a schema per company) with work items, attempts and gates, rooms, live co-edited documents, an Exec agent with team leads, and Codex and Claude Code (through an ACP adapter) run unattended in a Docker container per company | An attention queue whose items carry a recommendation, uncertainty, a deadline and what happens with no action; lessons from a person's correction with a recurrence count; a team review triggered by measured owner friction with a per-team scorecard; immutable releases of company facts that flag work using a changed fact. The review and its repairs are prompts to the Exec, and nothing applies an ask's fallback when its deadline passes | **read for ideas**: the friction-triggered review with its scorecard and lessons with a recurrence count are small SQL shapes on the same stack; it has no code diff view or desktop app, its agents stay inside one company, and it runs Node services, a vault and a container per company beside the daemon, against one backend |
| JakeSelby/model-citizen | MIT (third-party MIT and Apache-2.0 items listed in THIRD_PARTY_NOTICES.md); Python; 26 stars; pushed 2026-11-30 | A Python command-line tool and hook scripts, with no server, that sync one set of rules, skills, eleven roles and stances into Claude Code's and Codex's user config and police the sessions a person starts through both harnesses' own hooks, with a JSONL ledger of tokens per session, subagent and role worker | 19 transcript detectors, each tied to a standing rule, with a report of hits per rule that marks a rule 'promote?' or 'unobserved'; a sync journal of prior and applied values with an uninstall that restores them; a git snapshot before a shell command graded risky; a declaration per policy of how each harness enforces it. Command grading with allow-once and one permission decision answered in each harness's protocol are already in Orkas. Single user and terminal only, with no board, decision queue or cost per task; export of the ledger over OTLP is off by default | **read for ideas**: the rule detectors with hit counts bear on rules and lessons, and the sync journal on settings; it is a single-user configuration and hook layer with no board, decision queue, people, interface or cost per task. Its roadmap plans an interface with an attention queue and then fleet orchestration, which is not in the code read |
| 0801ljw/hengjian | MIT (builds on an uncredited upstream it calls 'edict', not confirmed); Python; 0 stars; pushed 2026-11-29 | A Python standard-library server on SQLite with a plain web client, wrapped by a small macOS app, with an issue board (leases, blockers, delegation), reviewer-then-approver sign-off, workspaces with members and caps on tokens and cost per issue. Its 'codex' and 'claude' agents are HTTP channels to model APIs, and its issue workers are off by default | Two small details: a cost cap with no configured price refused before a run, with a monthly cap on the count of unpriced runs when they are allowed; signed approvals each consumed once. Signed approvals and unpriced spend kept unknown are already in the Symphony's workflow guards and in Paperclip | **skip**: it runs model APIs and read-only CLI calls, not Claude Code or Codex, so it adds no harness; its board, review gate, budgets and workspaces are smaller versions of the Symphony's board and Paperclip's approvals and budgets, and its signed approvals and handling of unpriced spend are already in the Symphony's workflow guards and in Paperclip |
| towNingtek/swarm | MIT (a vendored login fork is MIT under its own file); Python; 0 stars; pushed 2026-11-24 | A Python command-line orchestrator that runs an EPIC of GitHub sub-issues with parallel unattended Claude Code, Codex or opencode sessions in worktrees, beside a separate hosting platform (FastAPI, SQLite) that builds one DeepSeek Harness container per customer, with a model relay holding a monthly token budget per tenant | Acceptance written as commands in the task, frozen when a person releases the work and judged by exit codes; auto-merge only when every changed file is inside a declared sub-issue scope; GitHub App tokens per tenant narrowed to its repositories and a permission ceiling at a relay; resuming an unattended CLI session that stopped to ask. Cost is per EPIC run, not per task; the sessions run with the host's full environment and Claude Code with permissions skipped | **read for ideas**: frozen executable acceptance and scope-bounded auto-merge bear on the task board and on fewer merges for a person to decide; it has no desktop app, diff view, documents, decision record, memory or cost per task, and the repository is an export of a private deployment |
| Simon-He95/foreman | MIT; JavaScript; 5 stars; pushed 2026-12-02 | A Node.js service on SQLite with a task ledger, leases, watches and a dashboard that runs T3 Code threads as its workers through T3's published CLI, MCP and RPC surfaces, and registers itself in T3 as a local ACP provider so a T3 thread is its chat | A worked assembly of a control plane around T3 Code with no fork; a worker's worktree started from a snapshot of the person's dirty checkout; a fixed rule in place of an assessor deciding whether a second review runs, after completion contracts (a printed token, an artifact with a marker). Status is read by regex over T3's CLI output, there is no landing step, and it counts no cost | **read for ideas**: its wiring of T3 threads as workers of an outside control plane bears directly on fusing the Symphony with T3 Code, though every call it uses is one T3 publishes; it has no cost, people, roles or memory, and its status detection depends on the text of T3's CLI output |
| skillcdn/console | MIT (its @skillcdn npm dependencies are FSL-1.1-ALv2 by its README; name and logos are trademarks); TypeScript; 6 stars; pushed 2026-12-01 | A self-hosted board (Hono, Drizzle, PostgreSQL 18, React) where people and agent accounts are members of one workspace, with decisions addressed to people, and a runner on each agent's machine that drives one Claude Code, Codex or ACP session, kept alive by the OS service manager | Agent transcripts kept for good with a hash chain per session and sealing of one event by an administrator of another account; one conversation per agent account that spans tasks, fed numbered and acknowledged signals; a keeper round that answers notes pinned to one skill. Paperclip already has most of the rest (agent records with managers, decision cards, steering, secret redaction). It counts no tokens or cost: its Codex driver opts out of usage notifications | **read for ideas**: the hash chain with sealing of single events bears on a record of work that several people can trust, and its drivers are a reference for running Claude Code and Codex unattended; it has no cost counting, diff view, desktop app or worktrees, and Paperclip already covers most of its features |
| hezo-ai/hezo | LICENSE.md contains GPL v3; package.json states GPL-3.0-or-later; TypeScript; default-head commit 2026-11-20 | a server for project teams of headless CLI agents, with tasks, approvals, document review, token budgets and container execution | Default egress substitution of secret placeholders with per-secret destination restrictions (model-provider credentials excepted); fail-open model completeness checks in three harness Stop hooks; prompt-update proposals retaining appended learned rules while flagging other edit loss; a container-hours ledger. Coach pruning is prompt-directed rather than enforced. | **read for ideas**: The secret substitution, completeness hooks and prompt-update proposals address unattended work and maintained instructions; a full evaluation would largely repeat Paperclip’s company model. |
| mahi80/agentcollab | MIT in LICENSE and pyproject.toml; Python; pushed 2026-12-03; default-head commit 2026-12-03 | a shared project hub with browser tasks and laptop workers, human roles and owner/vendor-aware reviewer selection with fallbacks | The default cross-laptop review selector prefers another human owner, then another vendor, but can fall back to the architect or any worker. Boards, gates and roles overlap the four. Merge-by-person is configurable, and full multi-user/permission/cost behaviour was not run. | **read for ideas**: Read owner-aware review selection and the cross-laptop protocol; broad project control overlaps Symphony/Paperclip and neither review diversity nor human merges are universal guarantees. |
| yet-another-ai/deskfleet | LICENSE contains Apache-2.0 text.; Rust / TypeScript; 93 stars; pushed 2026-12-03 | A team control plane with machine daemons and shared live coding-agent sessions, using central PostgreSQL and local SQLite journals. | Journal-before-effect commands for collaborative steering and actor-bound permission choices; consistent machine-scoped history pages. Requires configured team connectivity. Shared membership and approvals have counterparts in the four; live concurrency, replication, isolation and provider parity remain unmeasured. | **read for ideas**: put forward only as a rival for one place |

### humanlayer/humanlayer — read for ideas

Read at `fb899cd` (2026-11-22), 43 commits in the four weeks before. Licence: Apache-2.0.

**What it is.** Runs coding agents on each person's machines and lets a team steer them from a
desktop app, a web app and a daemon per host, with one Postgres synced to the clients through
Electric. TypeScript on Bun with Effect; WorkOS sign-in.

**What it adds that none of the four has:**

- Another person answers a harness's native permission prompt, with the answerer recorded
  (apps/riptide-api/src/orpc/api/approvals/resolve.effect.ts).
- A session owner lets named teammates prompt and approve for a set time
  (apps/riptide-api/src/lib/session-multiplayer-prompting-auth.ts).
- Commits attributed to the session that wrote them, by trailer or line-hash overlap, for cost per
  1,000 changed lines by model (packages/git-attribution/src/attribute-commit.ts).
- Context shards: team instructions a model proposes from past sessions with up to five cited
  messages, released or dismissed by a person (packages/db/src/tables/context-shards.ts).

**Nearest in the four:**

- Symphony: BLOCKED is said to the orchestrator and the prompt is answered in the agent's terminal;
  powers per person; cost per 100 lines of landed tasks.
- T3 Code: Harness prompts as rows answered from any client, by the one owner; guest links for 24
  hours.
- Orkas: One approval dialog for one user; reflection into notes.
- Paperclip: Tool-action requests with named deciders; per-issue access grants; cost per issue.

**What taking it would mean.** Small schemas to copy. The code needs Electric, Durable Streams,
Redis, S3 and WorkOS, and the company has said its features move to Factory, so the repository's
future is not known (last commit 2026-11-22).

**Verdict: read for ideas.**

### yc-software/qm — read for ideas

Read at `3cfb848b` (2026-12-02), 1202 commits in the four weeks before. Licence: MIT.

**What it is.** A multiplayer team assistant in Slack and on the web, run in the team's own cloud:
scopes per person, room and project, Postgres for sessions, memory and the queue, agents with their
own computers. Its only harness is Pi, in process.

**What it adds that none of the four has:**

- Audience-intersection access: in a shared room a grant, a memory fact or a credential is usable
  only if every member present is entitled, rechecked on each use (src/acl/acl-store.ts,
  src/memory/disclosure.ts).
- Credentials brokered by a relay in core with host, method and path pins and a daily cap; the
  secret never enters the sandbox (src/api/credential-broker.ts,
  docs/deployment-broker-credentials.md).
- A run queue in one SQL function: one turn per session, a person's own turn ahead of delegated and
  background work, leases and preemption (db/schema.sql claim_runs).

**Nearest in the four:**

- Symphony: People, groups and powers on one board; secrets kept out of logs; a documented upstream
  import that qm's update skills repeat.
- T3 Code: Person-chosen remote environments; secret providers.
- Orkas: Single-user memory tiers.
- Paperclip: Memberships and grants, sandbox providers, two-way chat channels, cost with
  reservations; no audience intersection.

**What taking it would mean.** Ideas only: TypeScript with 164 tables, 1,202 commits in four weeks,
and Claude Code and Codex cannot be its harness. claim_runs and the tenant RLS pattern are portable
as SQL.

**Verdict: read for ideas.**

### paradigmxyz/centaur — read for ideas

Read at `8a9fc6f` (2026-12-02), 220 commits in the four weeks before. Licence: MIT or Apache-2.0
(dual).

**What it is.** A self-hosted platform for shared team agents reached from Slack and other chats;
each conversation runs in its own Kubernetes sandbox with Claude Code, Codex or Amp. Rust services
on PostgreSQL, TypeScript chat ingress, a Python workflow host, a Helm chart.

**What it adds that none of the four has:**

- Credentials never in the agent's environment: placeholders in the sandbox and a per-sandbox egress
  proxy that substitutes real values only for the bound hosts
  (crates/centaur-iron-proxy/src/fragment.rs, docs/pages/security.mdx).
- A generic token broker that keeps Claude Code and Codex subscription OAuth out of the sandbox
  (crates/centaur-token-broker/).
- Tool access derived from the chat place and the requester
  (crates/centaur-iron-control/src/principal.rs).
- Overlays: ordered git repositories that layer tools, workflows, skills, personas and prompts over
  the upstream without a fork (docs/pages/extend/overlay.mdx).

**Nearest in the four:**

- Symphony: A worktree per agent on one machine; secrets kept out of logs and argv only.
- T3 Code: Remote hosts; secret references whose values reach the process; a broker for
  ChatGPT-managed Codex where the token reaches Codex.
- Orkas: A local sandbox-exec; skill sources from git.
- Paperclip: Kubernetes sandboxes on the same CRD, a Rust runner over many harnesses with a
  conformance kit, egress allowlists; adapter API keys do reach its sandboxes; skill sources from
  git.

**What taking it would mean.** Ideas: it needs Kubernetes, the Agent Sandbox CRD, a third-party
proxy image whose licence was not confirmed, and many services in three languages. It has no task,
decision or diff model.

**Verdict: read for ideas.**

### openhands/openhands — read for ideas

Read at `6bb06af` (2026-12-02), 417 commits in the four weeks before. Licence: MIT.

**What it is.** Now 'Agent Canvas': an MIT React UI, launchers and an Electron app over two Python
services in other repositories (the Agent Server and an automation scheduler). Self-hosted it is one
person with one key; teams, roles and budgets call a closed hosted server.

**What it adds that none of the four has:**

- Automation factories that declare typed outcome values, so automated work is measured by results
  (OpenHands/automation models.py).
- Automations synced from git with a change log by actor (user, service, git_sync, system).
- A judging model that scores whether a conversation succeeded
  (src/types/agent-server/core/base/critic.ts); confirmation asked only for actions an LLM rates
  HIGH.
- A feature map with stable IDs and rerunnable recipes kept by its own agents
  (.agents/skills/verify-openhands/references/feature-map/).

**Nearest in the four:**

- Symphony: A worktree per agent; no user automations; decision cards.
- T3 Code: Claude, Codex and ACP agents; many remote environments; schedules and webhooks; child
  threads.
- Orkas: Rule-based command classification; scheduled prompts.
- Paperclip: Cloud sandbox providers; heartbeat runs; budgets.

**What taking it would mean.** Ideas only: four repositories in two languages, and the multi-person
parts are closed.

**Verdict: read for ideas.**

### block/buzz — read for ideas

Read at `86511a98` (2026-12-01), 516 commits in the four weeks before. Licence: Apache-2.0. The
current desktop app is a separate repository, block/buzz-app (Apache-2.0, not read).

**What it is.** A self-hostable team chat workspace built as a Nostr relay: people and agents are
members of the same channels, and every message, workflow step, approval and git event is a signed
event in one PostgreSQL log. A Rust workspace of 34 crates: an Axum relay on PostgreSQL (sqlx),
Redis for pub/sub, S3 or MinIO for media and git packs. Agents run as ACP subprocesses (goose,
Codex, Claude Code) under buzz-acp, locally or in Kubernetes pods. About 1.3 million lines, of which
the deprecated desktop app kept in the repository is about 0.5 million.

**What it adds that none of the four has:**

- Git hosting inside the same backend: packs on object storage with a compare-and-swap ref pointer
  specified in TLA+ and Quint with a Lean proof, push rights from the repository channel's roles,
  issues and pull requests as events in the same log (docs/git-on-object-storage.md,
  docs/spec/GitOnObjectStore.tla).
- A tamper-evident audit log: one SHA-256 hash chain per community, writes serialised by a
  PostgreSQL advisory lock (crates/buzz-audit/src/lib.rs).
- Written record formats: agent memory as signed records encrypted to the agent and its owner, a
  small core injected each turn and cold records read on demand (docs/nips/NIP-AE.md); a per-turn
  usage record (NIP-AM); owner attestation that admits an agent and drops it when the owner is
  revoked (docs/nips/NIP-OA.md, docs/nips/NIP-AA.md). The capabilities behind the last two exist in
  Paperclip; the formats are what is new.

**Nearest in the four:**

- Symphony: Messages to agent sessions, no shared rooms; people and powers on the board; token usage
  and a cost estimate; no audit chain.
- T3 Code: ACP harnesses; a guest link to one thread; no shared rooms for several people.
- Orkas: Group chat with mention routing for one user; memory tiers.
- Paperclip: Chat channels with mentions and a conference room; agents bound to a responsible
  person, checked on every action; cost per task and budgets; an activity log without a hash chain.

**What taking it would mean.** Formats and ideas, not a base. It shares the Symphony's stack (Rust
on PostgreSQL), as ng/yggdrasil, BlueprintLabIO/restless-core (beside Node services) and the Rust
services of paradigmxyz/centaur do and the backend undertone0809/rudder is moving to, but its
substrate is a Nostr event log with key-based identity, unlike the Symphony's tables and sign-in. It
is 1.3 million lines at about 18 commits a day. Permission prompts are always auto-approved and
there is no sandbox; required approvals, agent grants and a land gate are documented as still to
build (VISION_GOVERNANCE.md). buzz-acp, buzz-persona and buzz-audit are the separable Apache-2.0
crates.

**Verdict: read for ideas.** This project received 3/3 votes as a rival for one part and 0/3 as an
addition to the four together. 3 of the three judgments on the first question and 0 on the second
were marked borderline. No task board or cost per task was established. Its default permissions are
automatically approved. Five of the six proposed additions checked against the four had counterparts
in Paperclip or Orkas. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### GoogleCloudPlatform/scion — read for ideas

Read at `7ac7fbd7` (2026-12-02), 1737 commits in the four weeks before. Licence: Apache-2.0; the
README says it is not an officially supported Google product.

**What it is.** One Go binary holding a CLI, a Hub (state, identity, dispatch, REST API and an
embedded web UI) and a Runtime Broker that runs each agent in a container. On a workstation the
three run as one server; hosted, a Hub dispatches to remote brokers on Docker, Podman, Kubernetes or
Cloud Run. SQLite or PostgreSQL. Ten harness bundles (Claude Code, Codex, Gemini CLI, OpenCode and
others) and separate bridges to Slack, Teams, Telegram, Discord and Google Chat. About 2.0 million
lines of non-test source.

**What it adds that none of the four has:**

- Review of Markdown by suggestion marks: a reviewer's version may only add suggestion marks
  (comments, insertions and deletions), the Hub refuses other changes, and the owner decides what to
  apply; on by default (docs-site/src/content/docs/hosted/user/artifacts.md).
- Decision answers that record whether a person clicked or the agent interpreted a free-text reply,
  which a person can confirm or override (pkg/ent/schema/decision_answer.go); an experiment, off by
  default.
- Command requests: an agent proposes one script and one named person approves it to run once under
  that person's own authority (pkg/ent/schema/commandrequest.go); off by default.
- Rules in CEL or judged by a model on agents' outbound messages, with a decision log
  (pkg/messagepolicy/env.go); alpha, off by default.

**Nearest in the four:**

- Symphony: Claude Code or Codex in worktrees; decision cards with a per-person queue; comments and
  cards on documents, no suggestion marks; roles as board roles.
- T3 Code: An ACP registry that adds harnesses without code; workflow questions; guest links.
- Orkas: CLI-backed agents and skill sources, for one person.
- Paperclip: Sandbox providers and adapter packages; agent decisions with an attention feed; budgets
  with a hard stop; Slack and Telegram channels; a teams catalog and skill releases.

**What taking it would mean.** Little code: Go bound to its own store and Hub (pkg/hub alone is
about 590,000 lines), a fifth backend. It has no task board, memory layer, diff view or desktop app,
and no cost in money unless a harness reports it. Agents are driven by keystrokes into tmux, mostly
with permissions bypassed. The harness bundles are a reference for starting ten CLIs in containers,
not a gap in the four: T3 Code and Paperclip already add harnesses without core changes.

**Verdict: read for ideas.** This project received 3/3 votes as a rival for one part and 0/3 as an
addition to the four together. 3 of the three judgments on the first question and 0 on the second
were marked borderline. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### maister-dev/maister — read for ideas

Read at `69e8dc91` (2026-12-02), at least about 1,000 commits in the four weeks before (the clone
stopped at its 1,000-commit depth limit; the exact count is not confirmed), 951 of them from one
author address. Licence: MIT.

**What it is.** A self-hosted control plane that runs coding agents through versioned pipeline
packages ("Flows") over git repositories. A Next.js web tier on PostgreSQL (Drizzle, 258 tables,
pgvector) walks the Flow graph; one or more Fastify supervisors per host own the worktrees, keep
their own SQLite state and start one ACP adapter per session (Claude Code, Codex, Gemini, OpenCode,
Mimo). Several people with roles and OIDC. Web only. About 764,000 lines of non-test TypeScript. Its
README calls it suitable for evaluation, "not a turnkey production platform".

**What it adds that none of the four has:**

- A package that bundles Flows, named agents, skills and MCP servers, pinned by git tag, checked by
  SHA-256 manifest and layout digests and a trust status, and shared across projects; detaching one
  is refused while a run pins it (web/lib/packages/attach.ts, web/lib/packages/run-pins.ts).
- A local fork of a package kept in step with its upstream by a per-file 3-way merge
  (web/lib/local-packages/sync-merge.ts).
- Consensus as a pipeline step: several agents draft and cross-check, then synthesise or escalate to
  a person (docs/flow-dsl.md, web/lib/flows/consensus-resolution.ts).
- Token budgets at task and tree-of-agents scope (web/lib/runs/execution-policy.ts). It counts
  tokens, not money.
- A release matrix across several repositories, each upgrade order a digest-pinned cell
  (web/lib/spaces/release-matrix.ts).

**Nearest in the four:**

- Symphony: workflow format 1 with guarded edges and a retry bound, not active in its own
  repository; skills shipped by init; tokens and a cost estimate per task; decision cards in git.
- T3 Code: workflow files that keep old versions running for unfinished runs, behind a Labs flag; a
  token budget per thread.
- Orkas: agents and skills from a marketplace; reflection into notes.
- Paperclip: plugin-declared agents, routines and skills; skills from git with an update diff; the
  skill version each run used; dollar budgets with raise-and-resume per company, agent and project.

**What taking it would mean.** Formats, not code: maister-package.yaml and the Flow DSL as a
reference shape for a pipeline package, and the agent frontmatter (runner, workspace, triggers, risk
tier, capability profile, execution policy) as a model for named agents with permissions. Two pure
modules (sync-merge.ts, release-matrix.ts) are small enough to rewrite in Rust. Against it: a second
store on every host, no money cost, no desktop app, decisions kept in the database, and a very fast
pace that rests on one maintainer. Its lesson harvest is off by default (`projects.brain_enabled` is
false) and needs an embedding endpoint.

**Verdict: read for ideas.**

### cloudflare/cloudflare-os — read for ideas

Read at `a77c93b` (2026-12-02), 167 commits in the four weeks before. Licence: Apache-2.0. Its
README says outside contributions beyond small fixes are not taken.

**What it is.** A multi-user company workspace, not a coding factory. A built-in "Code Mode" agent
(on pi-agent-core) writes and runs code snippets, builds small sandboxed apps, and reaches outside
services only through per-resource "gatekeepers" that log reads and queue writes for approval. It
runs on Cloudflare Workers: Durable Objects with SQLite storage, KV and R2, no external database.
About 522,000 lines of TypeScript. It runs no Claude Code or Codex, and has no task board, memory,
budgets or desktop app. It counts dollar cost per chat and per workspace, not per task.

**What it adds that none of the four has:**

- Queued writes folded into later reads: each read applies the pending writes to the provider's real
  state through that service's reducer, so the agent can build on a write still waiting for a person
  (packages/gatekeeper-kit/src/simulation-store.ts, packages/gatekeeper-github/src/git-commits.ts).
  Only services with a reducer do this; its generic MCP wrapper waits for the decision
  (packages/mcp-shared/src/session.ts). The agent is not told of a denial and sees it only when
  later reads stop showing the write.
- A denial that retires, transitively, queued writes that depend on a provisional ID the denied
  write was to create (packages/gatekeeper-kit/src/actions.ts).
- One pending tray for a workspace, grouped by resource, with bulk approve and deny; auto-approved
  actions apply in order and stop at the first one that needs a person
  (packages/workshop-backend/src/auto-approval.ts).
- A latch that turns off auto-approval once the agent has seen restricted data (same file).

**Nearest in the four:**

- Symphony: decision cards and asks, and the work they gate waits; a cancelled prerequisite blocks
  dependent tasks; static allow rules.
- T3 Code: harness approval prompts as requests the session waits on.
- Orkas: synchronous allow and deny dialogs.
- Paperclip: a parked tool call; the agent is told to finish other work and end its run, then woken
  with the result, but the parked write is not visible in reads; ordered tool policies and trust
  rules; blockers at issue grain.

**What taking it would mean.** An idea, not code: an MCP proxy in front of Claude Code or Codex that
journals writes to outside services and puts them in the Symphony's queue, grouped by resource, with
denials cascading along declared dependencies. Each service would need its own reducer, which is
most of the work; files and shell commands the harness runs directly are not covered; and a port
would have to tell the agent of a denial. The code is TypeScript bound to the Workers runtime.

**Verdict: read for ideas.**

### vtmocanu/uzi — read for ideas

Read at `3193e316` (2026-12-02), 658 commits in the four weeks before. Licence: MIT. Alpha by its
own README.

**What it is.** An issue-to-pull-request factory. A Go API server on one PostgreSQL (565
migrations), a React web client, a Go CLI and terminal UI, worker containers that drive Claude
through the Claude Agent SDK or Codex through its app-server (called experimental), and a Kubernetes
controller with a Helm chart and CloudNativePG. A forge issue labelled for it is the unit of work
and the forge is the source of truth. A lead agent plans, waits at a plan gate for a person, then
runs role subagents in an implement-and-review loop. Several people, each in a silo of their own
forge bot, model credentials and workers; roles are admin and user. Tokens and dollars per run, by
phase and agent, from hand-kept price tables. About 861,000 lines of non-test source.

**What it adds that none of the four has:**

- A model credential chosen from a pool before a run by the soonest weekly rate-limit reset, for
  Claude tokens and Codex accounts alike, with the reason saved on the run; for a user with no
  default harness the same rule picks Claude or Codex (api/internal/autoselect/select.go,
  api/internal/codexselect/select.go, api/internal/workersvc/harness_automatic.go).
- A plan checked by the other model family: a required gate on opted-in auto-approved plans, a check
  before the person's review on plans that stop at the gate; an opt-in, advisory check of the
  committed code (agent/src/claude-cross-check.ts, agent/src/code-cross-check-gate.ts).
- Small: a judge on each finished run with a closed vocabulary of recommendations, ranked by
  recurrence, each marked done, dismissed or filed (agent/src/judge-runner.ts, docs/judge-menu.md).

**Nearest in the four:**

- Symphony: tokens and a cost estimate per task; dreams that review closed work on a count and file
  findings as tasks; asks; no choice of credential.
- T3 Code: quota windows pooled for display; resuming a thread at a reset.
- Orkas: plan allowances shown; fallback models tried on failure.
- Paperclip: quota windows; waiting and retrying at a reset; cost per run; a weekly Reflection
  Coach; Kubernetes sandbox providers.

**What taking it would mean.** The credential chooser is pure Go (880 non-test lines) and could be
ported with its reason vocabulary; the judge's schema is a format to set beside the Symphony's
dreams. The rest is bound to its store and run lifecycle, changes fast with breaking releases, and
rests on per-user silos and the forge as the record, unlike the Symphony's shared board. Off by
default: folding judge advice into a self-improve run (`fold_improve_uzi_backlog`), the decisions
memo, and the code cross-check.

**Verdict: read for ideas.**

### get-concord-ai/concord-mcp — read for ideas

Read at `e1ad838` (2026-11-30), 112 commits in the four weeks before (counted through the GitHub
API; the clone held 92). Licence: MIT. Telemetry is on by default; its README says the receiving
server keeps request IPs with no automatic expiry.

**What it is.** A coordination layer, not an orchestrator, in its README's own words. An npm package
with a stdio MCP server that each harness session starts and a CLI whose subcommands are the harness
hooks, inbox watchers and setup. State is one SQLite file per repository (or per machine). Five MCP
tools (start, inspect, update, transfer and finish work) carry claims, notes and messages. It
launches no agent, has no person-facing queue, no cost counting and only a read-only terminal
dashboard. Several machines or people meet only through a hosted service whose server is not in the
repository; `concord cloud login --url` accepts another deployment that serves the same capabilities
and MCP over HTTP. About 27,000 lines of TypeScript.

**What it adds that none of the four has:**

- A delivery table for fifteen harnesses: minimum version, transport, whether an idle session can be
  reached, and which operations work; a sender is told whether an idle recipient will see its
  message (src/domain/harness-config.ts, src/domain/delivery.ts).
- A Claude Code hook that denies a question to the user once, so queued peer messages reach the
  model before it waits on the person (src/domain/pull-inbox.ts, src/cli/commands/inbox-observe.ts).
- Scope declared when work is claimed (files, modules, domains, risk tags) with overlap warnings,
  and an optional hook that blocks an edit to a file another active task claimed
  (src/domain/overlap.ts, src/cli/commands/hook.ts).
- A hand-off that the receiver accepts or declines, with an evidence packet
  (src/tools/handoff-lifecycle.ts).
- One fixed text that frames peer messages as information, never instructions
  (src/domain/pull-inbox.ts, src/install/instructions.ts).

**Nearest in the four:**

- Symphony: claims fenced by version, derived health, session channels to Claude Code, Codex and Pi,
  sessions a person started registering themselves, BLOCKED said once to the orchestrator, a task
  reserved for a named handle.
- T3 Code: tools to control other threads; an MCP endpoint.
- Orkas: steering its own runs; an MCP bridge.
- Paperclip: atomic checkout and lease claims; case hand-offs; an MCP stdio server.

**What taking it would mean.** Shapes, not code: the harness record for the Symphony's own harness
table, and the five-tool surface as the shape of an MCP front to the board. Its small domain modules
can be ported by reading. TypeScript and SQLite per repository, and changing fast.

**Verdict: read for ideas.** By what it does it sits nearer the boards than the control planes.

### chorus-aidlc/chorus — read for ideas

Read at `dcb7d1c` (2026-11-14) on main, 5 commits in the four weeks before; work lands on a develop
branch first, so that count understates change (GitHub's last push: 2026-11-29). Licence: AGPL-3.0;
its OpenClaw plugin is MIT.

**What it is.** A control plane built around one pipeline: an idea, a round of structured questions,
a proposal of documents (PRD, tech design, ADR) and task drafts, approval, tasks, verification. One
Next.js server serves the web client, a REST API, an MCP endpoint and event streams, on PostgreSQL
through Prisma (38 models) or an embedded PGlite. A daemon on each machine starts harnesses when
woken: Claude Code, Codex, TRAE, Kiro, OpenCode, Pi, OpenClaw, Hermes or any MCP client. Several
companies and people per instance, per-company OIDC, project roles. Agents are named records with
roles, a persona and permission bits, usable in every project their owner can reach. Tokens per
conversation, no cost; no memory, desktop app or diff view. An AWS CDK stack deploys it. About
163,000 lines.

**What it adds that none of the four has:**

- Dependency edges inside one plan: task drafts name each other, a cycle is refused, and approval
  writes the tasks, their edges, their acceptance criteria and the plan's documents in one
  transaction; revoking it closes the tasks and deletes the documents, a reset of the board, not of
  the work (src/services/proposal.service.ts).
- A plan that cannot be submitted until its idea's question round is resolved (rule E5). Weak in
  code: the assigned agent can mark the round resolved with no questions, any editor agent can
  answer, and contradiction checks are prompt text (src/services/elaboration.service.ts).
- A developer's self-check with evidence beside the verifier's mark on each acceptance criterion.
  The done gate holds only in the web UI and an admin MCP tool; the REST route lets the assignee
  agent mark its own task done (prisma/schema.prisma, src/services/task.service.ts).

**Nearest in the four:**

- Symphony: tasks, dependencies and documents filed and approved separately; asks and decision
  cards; an independent reviewer and stamps.
- T3 Code: a plan answered inside a thread, with no tasks made from it.
- Orkas: to-dos with dependencies and a review gate.
- Paperclip: a card of several task drafts with plans, accepted at once (one parent level, no edges
  among drafts, no shared documents, no revoke); completion gated on named deliverables.

**What taking it would mean.** Formats: the task-draft shape with its dependency list and criteria,
and the question shape with category and options, for a plan document in the Symphony. Copying code
would bring AGPL-3.0, and nothing in it separates the author of a proposal from its approver or
verifier.

**Verdict: read for ideas.**

### lemma-work/lemma-platform — read for ideas

Read at `ede0b92a` (2026-12-02), 110 commits in the four weeks before. Licence: AGPL-3.0 for the
backend, web client and desktop; Apache-2.0 for the CLI, SDKs, skills and bundle format; the project
lists a contributor agreement.

**What it is.** A self-hostable team platform where a shared "pod" holds agents, workflows, tables,
files, apps and chat surfaces. A Python FastAPI backend (API and worker) on PostgreSQL (123 tables),
Redis and SuperTokens; a Next.js web client; a Tauri desktop app whose Rust Agent Host drives Claude
Code and Codex (hash-pinned ACP adapters) and OpenCode and Cursor (their own binaries) on a person's
paired computer; a mobile app; Slack, Teams, WhatsApp, Telegram and e-mail surfaces. Several people
in organisations and pods with roles. Tokens per model request with run, agent and user; money only
for its own model profiles. No task board, decision record in git or document review; a diff view
was not confirmed. About 962,000 lines.

**What it adds that none of the four has:**

- An agent's authority as the intersection of its own resource grants and the invoking person's
  access, with row-level security, and "allow for this conversation" keyed to conversation, person
  and agent (lemma-backend/app/core/authorization/workload_authority.py, session_approvals.py).
- A harness permission prompt answered by the person who invoked the agent, from a list reachable on
  web and chat surfaces that expires to a denial, and a late answer carried into the resumed session
  as a one-shot approval of that exact call (desktop/agent-host/src/acp/pre_approval.rs).
- A bundle layout for a pod (agents with grants, workflow graphs, tables, schedules) with install
  records per part (lemma-pod-bundle/lemma_pod_bundle/layout.py). An upgrade rewrites only unedited
  agents and functions, never workflows, and never merges local edits, so it does little for
  following an upstream.
- Shared and personal memory trees, screened before writing only for runs a person waits on
  (docs/architecture/agent-memory.md).

**Nearest in the four:**

- Symphony: people, groups and five powers; asks that wait on the owner; memory kept in the
  repository; init installs skills into a project.
- T3 Code: scoped client sessions; a "Needs you" list of workflow questions recording who answered.
- Orkas: one person's access mode and memory tiers.
- Paperclip: permission grants and one actor model; its Runner already dials out over WebSocket with
  pinned ACP harnesses and prompts answered on the board (by an administrator in restrictive mode);
  company export and import.

**What taking it would mean.** Ideas: intersection authority with approvals keyed to the person, and
the bundle layout as a format model. The code is a second backend in Python under AGPL, changing
fast, and its product is business "teammates" bound to one pod each.

**Verdict: read for ideas.** It sits between this family and named agents.

### codecast-sh/codecast — evaluate in full

Read at `fc28442a` (2026-12-02), at least 2,458 commits in the four weeks before (a lower bound from
a shallow clone), about 85 a day or more. Licence: MIT.

**What it is.** A team workspace beside the agents people already run. A daemon on each machine
syncs every session from its history file, starts agents in tmux and types messages from the web
into the live terminal. A self-hosted Convex backend over PostgreSQL holds all state. Web, macOS
(Electron) and iOS apps, a CLI. Tasks with blockers and waits on pull requests, decisions and time;
a decision queue; collaborative documents; teams with roles; cost per task in list, subscription and
billed shares. Its README counts eleven agent clients; the code describes eight local clients
(Claude Code, Codex, Cursor, OpenCode, pi, Grok, Muse Spark, Gemini) and three remote providers.
About 1.58 million lines.

**What it adds that none of the four has:**

- Decision authority a role earns and loses: three agreements with a role's recommendation in a
  category, from two asking sessions, offer a 30-day grant; two overrides in a row revoke it
  (packages/convex/convex/sessionDecisions.ts). It rests on org roles, which the README marks early
  and off by default.
- Merge authority measured by regret: a nightly trace records which landed commits later needed
  fixes, by session, run and role, and a role may merge alone only while its regret-free rate holds
  a bar a person set (docs/architecture/regret.md, packages/convex/convex/landedChanges.ts).
- A decision record bound to a repository and file paths, with superseded_by, matched against a diff
  so a reviewer sees which decisions a change could break (packages/convex/convex/decisions.ts).
- Blame from a line to the session that wrote it; the commit trailer is added only for Claude Code,
  other clients are matched by fallbacks (packages/cli/src/blame.ts).

**Nearest in the four:**

- Symphony: decision cards in git with per-person queues; a board with dependencies; a cost estimate
  per task.
- T3 Code: a "Needs you" queue; a one-time import of Claude Code, Codex and Pi sessions.
- Orkas: approval prompts; a to-do board with dependencies.
- Paperclip: decision cards with options and answer delivery; one adapter contract for about twelve
  harnesses; cost per issue.

**What taking it would mean.** Formats, not code: the decision card (options with evidence, cost and
risk), the grant rule and the regret record. The code is TypeScript bound to Convex, in very large
files. Against it: a second backend, a pace no agent could fold in, launches that bypass every
permission prompt by default, autopilot that pushes main, and a session linked to two tasks counted
in full on each. Its web, mobile and desktop code was not read.

**Verdict: evaluate in full.** This project received 3/3 votes as a rival for one part and 3/3 as an
addition to the four together. 0 of the three judgments on the first question and 3 on the second
were marked borderline. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### ng/yggdrasil — read for ideas

Read at `0b58eea` (2026-11-12), 3 commits in the four weeks before (counted through the GitHub API),
none since 2026-11-12. Licence: MIT.

**What it is.** One Rust binary, `ygg`, that coordinates Claude Code sessions on one host: a task
graph with dependencies and a scheduler that dispatches ready tasks unattended (a PostgreSQL
advisory lock keeps it single), a watcher for heartbeats and lock expiry, a terminal dashboard, tmux
windows and a git worktree per agent, and Claude Code hook handlers. sqlx on PostgreSQL 16 or 18,
the Symphony's stack. Rules and notes are Markdown files in Google's Open Knowledge Format (OKF). No
HTTP server or web client; Codex gets only a status output format; spawned agents run with
permissions bypassed. About 47,300 lines of non-test source. Two modules (desktop notifications,
secret redaction) are declared but nothing calls them.

**What it adds that none of the four has:**

- Rules scoped by file glob: a PreToolUse hook injects a rule only when the agent edits a matching
  file, and claiming a task prints the rules whose glob matches a path named in the task; only
  active rules with a valid approval digest are served, and each delivery is counted
  (src/knowledge/injection.rs, src/cli/hook_cmd.rs). The approval itself is not new: Paperclip
  applies agent-proposed instruction changes after a person accepts them.
- An approval digest per rule: editing an approved rule's text sets it back to pending
  (src/knowledge/service.rs, src/knowledge/document.rs).
- A Stop hook that keeps a spawned worker from ending while its task is in progress or its worktree
  holds unpushed commits; Claude Code only, off with YGG_STOP_CHECK=0 (src/cli/stop_check.rs).
- Small: a failure fingerprint per task that moves a looping task to blocked; at the defaults
  retries stop at the third failure anyway (src/scheduler.rs).

**Nearest in the four:**

- Symphony: dependencies and auto-staffing; memory kept in the repository, with no rules served by
  the file being edited; asks; a worktree per task.
- T3 Code: a portable hand-off; event ingestion.
- Orkas: to-do dependencies and auto-advance; Markdown memory with revision-checked writes.
- Paperclip: liveness recovery and dispatch order; a run brake by failure rate per company;
  Reflection Coach proposals behind a consent gate.

**What taking it would mean.** The glob matcher and OKF parser are self-contained MIT Rust
(src/knowledge/matching.rs, src/knowledge/document.rs) that could be read and adapted on the same
stack. The scheduler and hooks are tied to its schema, tmux and Claude Code's hook payload. One
maintainer, Claude Code only, terminal only, quiet since 2026-11-12; parts were built and removed
within weeks.

**Verdict: read for ideas.** By what it does it sits nearer the boards than the control planes.

### ahpio/ahpd — read for ideas

Read at `c9c72f72` (2026-12-02), about 2,840 commits or more in the four weeks before (from a
shallow clone; the exact count is not confirmed). Licence: MIT; licences of its runtime dependencies
were not confirmed.

**What it is.** A daemon that speaks Microsoft's Agent Host Protocol (AHP) over WebSocket. Every
harness and capability is a plugin: Claude through the Claude Agent SDK, ACP agents (fifteen
presets, Codex among them), pi, cofold; bots, a computer runtime (Docker, ssh, libvirt, Proxmox),
tasks, push, webhooks. An HTTP API, an MCP endpoint and an optional model gateway. Users, teams and
roles with grants per operation. State in files under the user's config folder; no database. Its own
clients are other repositories (not read). Version 0.16; about 242,500 lines of TypeScript.

**What it adds that none of the four has:**

- AHP 1.x with a conformance test that replays each emitted action through the protocol package's
  own reducers; by the code all 103 state actions are served (a header in its own doc still says
  102). Several AHP clients can attach to one session (docs/sdk/AHP.md,
  packages/sdk/test/conformance.test.ts).
- Limits in dollars, tokens, calls or turns, per minute to month, for a person, team, project or
  minted key, checked before a turn starts (packages/sdk/src/usage/charge.ts). Wider than
  Paperclip's budgets but weaker: charged when a turn ends, no reservation or stop mid-turn, and
  hours and sessions stored but not counted.
- A self-hosted model gateway for people's own tools that takes the host's scoped, expiring,
  revocable tokens and charges each call to the caller (packages/server/src/proxy/route.ts).
  Paperclip has a per-run proxy only on its hosted trial.
- Approvals at session, person ("Always Allow for Me") and host level, and "ask" rules on folders
  attached to roles, teams, projects or people (packages/sdk/src/access/personrules.ts).
- A per-file "reviewed" tick on a changeset, cleared when a later turn changes the file
  (packages/sdk/test/changes-review.test.ts).

**Nearest in the four:**

- Symphony: cost per task without enforced limits; decision cards in git; an upstream import by
  merge.
- T3 Code: its own WebSocket protocol to its clients; a diff viewer with line comments.
- Orkas: no external client protocol found.
- Paperclip: dollar budgets with reservation and hard stop; owner, admin, operator and viewer roles;
  ACP harnesses; no client-facing session protocol.

**What taking it would mean.** AHP as a wire to study, and the policy row and usage record as
formats. The code is TypeScript bound to its host library on a file store, at about 100 commits a
day. Its tasks plugin has approval and review stamps and a gate before work starts, but no queue of
decisions for a person, and the host has no memory layer.

**Verdict: read for ideas.**

### christianreiss/codex-orchestrator — read for ideas

Read at `a70a3090` (2026-12-01), 1,114 commits from 2026-11-05, where the shallow clone starts, up
to 210 in one day. Licence: GPL-3.0; a vendored part comes from a private repository of its
maintainers and its licence is not confirmed.

**What it is.** A fleet manager for Codex, Claude Code, Grok Build and Kimi Code on many machines. A
TypeScript API on MySQL (153 tables), Python sidecars, a SvelteKit console and an Android app. On
each host a Go wrapper, `cxx`, converges auth, config, skills and instructions before starting the
native CLI, and gives agents MCP tools: memory, a board with claim leases, merge arbitration within
one clone, messaging, workflows, roles. No token or cost counting, only quota percentages. About
433,000 lines.

**What it adds that none of the four has:**

- Each harness's own user config converged across hosts from one server while the user's own keys
  are kept: Claude settings merged by owned paths recorded in a sidecar, permission rules as the
  user's minus the previous fleet's plus the current fleet's, Codex config as server text plus the
  user's MCP tables (wrappers/cxx/internal/persona/claude/lifecycle/settings_merge.go).
- Host trust: per-host keys bound to the first IP; insecure hosts lose their credentials after the
  last session.
- A subscription account chosen for each launch by remaining quota and weekly reset, for Codex,
  Claude and Kimi (api/src/services/account-selection.ts). Several accounts per provider already
  exist in Paperclip and Orkas; whether pooling subscription logins fits the providers' terms is not
  confirmed.
- Around agent-proposed changes to role instructions, which Paperclip and the Symphony's dreams
  already have: a model judge, a review by another holder that prefers another engine, and
  publishing without a person within a daily budget (api/src/services/roles/proposals.ts). The role
  module is off by default.
- Workflow runs that must end in an evaluation that keeps the workflow or publishes an improved
  version without weakening its goal criteria (api/src/services/workflows/evaluation.ts).

**Nearest in the four:**

- Symphony: init writes skills, hooks and allow rules into one project on one machine; dreams file
  reviewed changes to skills; tokens and cost per task.
- T3 Code: keeps its own settings, not the harness's.
- Orkas: ordered credentials tried in turn; memory tiers.
- Paperclip: instructions and skills delivered per run; several accounts chosen per agent by a
  person; a Reflection Coach behind a consent gate.

**What taking it would mean.** The Go merge code is a reference for a Rust port, and the role
package and proposal kinds could serve as formats. The stack differs, and its pace (1,114 commits in
four weeks, up to 210 in one day) makes it a poor upstream to follow.

**Verdict: read for ideas.** It sits between this family and named agents.

### vggg/barony — read for ideas

Read from a clone of its newest commit only (depth 1), at `2f1a499` (2026-10-27); no commit in the
four weeks before. Licence: MIT.

**What it is.** A governance layer for several coding agents on one project, kept in a second git
repository (the "collab repo") beside the code. A Python CLI, `baron`, with about 40 subcommands;
`baron guard` runs as a Claude Code hook on each tool call; an optional per-persona loop is started
by cron or a CI workflow. It runs no model loop itself. A persona is declared once and written into
Claude Code's files or a pydantic-ai bootstrap; there is no Codex adapter. No server, database,
board, UI, several people or counting. About 25,000 lines.

**What it adds that none of the four has:**

- One versioned capability rule file read both by a Claude Code hook and by an in-process
  pydantic-ai interceptor, with each verb labelled "enforced" where the guard detects it and
  "instructed" otherwise. The label is per verb, not measured per runtime; on two of its four
  runtimes the guard does not run (cli/src/baron/rules.py, cli/src/baron/guard.py).
- Review verdicts as signed files in git, bound to repository, pull request and full commit, and
  checked offline from a clone with ssh-keygen: the signer enrolled through a file a person merged,
  the signer a reviewer persona, the signer not the one who signed the head commit. Handoffs are
  signed too (cli/src/baron/signed_verdict.py). Paperclip already gives each agent a key and the
  Symphony binds review to the exact tip; the git-kept, offline-checkable form is what is new.
- A "park" obligation on a decision that counts as done only when the backlog query agents use stops
  returning the superseded item (cli/src/baron/decision.py).
- An ADR refused as accepted unless it records which corpus was searched for prior art and what was
  found (cli/src/baron/adr.py).

**Nearest in the four:**

- Symphony: init installs skills and allow rules; a memory-guard hook; review stamps read at the
  exact tip and refused from a session that did the work; decision cards in Markdown in git.
- T3 Code: capability flags per provider; a mode a provider cannot enforce falls back to Supervised.
- Orkas: agent specs with instructions and tool groups.
- Paperclip: per-agent signing keys; decisions in its database.

**What taking it would mean.** Formats and ideas: the capability vocabulary and rule file as a
permission format for named agents, and the signed verdict file. The guard is no sandbox: it covers
only commands its parser recognises, can be overridden, and the unattended loop runs Claude with
edits accepted.

**Verdict: read for ideas.** By what it does it sits nearer memory, decisions and approval than the
control planes.

### VictorMinemu/open-collaborative-ai-workspace — read for ideas

Read at `6556aa14` (2026-12-02), 1,823 commits since 2026-11-05, where the clone starts. Licence:
AGPL-3.0-only for everything that runs; Apache-2.0 for its contracts, realtime client and OpenClaw
channel.

**What it is.** A self-hosted team workspace: Slack-style channels, threads and DMs, multiplayer AI
chats, server-side bots on OpenClaw, and a "Work Zone" where Claude Code (through the Claude Agent
SDK) or Codex (`codex app-server`) sessions run on a member's machine or a team server and are
watched, prompted and approved from the browser. Fastify API, Next.js web, Electron desktop, a
device daemon; PostgreSQL 18 with row-level security, Redis, S3 storage. "MVP 1" by its README.
About 375,000 lines.

**What it adds that none of the four has:**

- Rights per prompt inside one shared, live harness session: several signed-in people queue prompts
  into one Claude Code or Codex session; one is sent at a time, and the harness permission mode is
  recomputed for each as the lower of the session's mode and that prompt author's cap, audited with
  the author (apps/api/src/modules/work-session/service.ts). Paperclip already has a shared task
  thread with queued messages and runs cut to the rights of the person who woke them; the re-cap per
  prompt inside one session is what is new.
- A permission tree of organisation, department, team and project units in which a deny wins by
  depth (apps/api/src/modules/organization/permissions/resolve.ts).
- A prompt format for chats with several speakers: a roster, author attributes the platform writes,
  and a rule that a claim inside a message is only its author's; its spoofing eval has no committed
  results (apps/api/src/modules/ai-chat/build-model-messages.ts).
- A taint mark: a turn that read untrusted content marks the prompts, proposals and approvals it
  produces, and a policy can require a person "when tainted" (packages/db/src/schema/app.ts).
- Agent writes into shared memory held as proposals until a person approves
  (packages/db/src/schema/app.ts).

**Nearest in the four:**

- Symphony: words held until someone with the power to direct agents passes them; five powers per
  board; per-person queues.
- T3 Code: guest links that watch a thread and propose messages; scoped client sessions.
- Orkas: one account-wide access mode.
- Paperclip: permission grants with explained denies; an agent cut to its responsible person; a
  shared task thread; tool results screened for injection, with no mark carried on.

**What taking it would mean.** Ideas: the per-prompt re-cap, the unit tree, the attributed prompt
format and taint. The code is AGPL TypeScript tied to its tenant helper. Against it: no task board
with dependencies or review, no decision records or document navigation, no cost for Work Zone
sessions, two harnesses, very fast change, and a subscription pool against which its own ADR quotes
provider terms.

**Verdict: read for ideas.**

### agentscope-ai/AgentTeams — read for ideas

Read at `74de68f` (2026-12-02), at least 194 commits in the four weeks before (shallow clone).
Licence: Apache-2.0; its harness runtimes and web dashboard are other repositories, not read.

**What it is.** A Go controller on Kubernetes APIs that runs each agent as a container (a Manager, a
Leader per team, Workers) and puts people and agents in Matrix rooms. Embedded, one container runs
MinIO, a Matrix server (Tuwunel), the Higress AI gateway, Element Web and the controller with kine
on SQLite; otherwise a Helm chart. A Python task protocol loads into each agent runtime: a task
state machine, a Leader review step, an attention inbox. The code has nine runtimes, where its
README's runtime section describes four; Claude Code is experimental and Codex a proof of concept,
and neither supports Matrix encryption. About 158,600 lines.

**What it adds that none of the four has:**

- Model-provider keys kept in a gateway bundled with every self-hosted install, with one gateway
  consumer per agent; the container holds that consumer key, not the model key. It still holds its
  own storage secret and Matrix token, and declared MCP servers get no authorisation at the gateway
  (agentteams-controller/internal/service/provisioner.go, worker_env.go). Paperclip has a per-run
  tool gateway, and a model proxy only on its hosted trial.
- Model access tables per person and per surface (main model, spawned subagents, each coding CLI),
  checked by the controller (agentteams-controller/api/v1beta1/types.go).
- Harness approvals carried as events in the chat room; the structured answer comes from its own
  clients, while plain Matrix clients use each harness's own command
  (docs/design/runtime-approvals.md).
- A bundled self-hosted chat server on an open protocol, with a team room, a room per task and DMs
  per agent.
- A "frozen" decision state that only a person's approval releases; the escalation into it is off by
  default (plugins/teamharness/contracts/attention.json).

**Nearest in the four:**

- Symphony: pipeline statuses, the workflow fence and independent review; tokens and a cost estimate
  per task.
- T3 Code: runtime requests from Claude and Codex shown as one approval card.
- Orkas: one approval dialog for every CLI.
- Paperclip: a fenced task queue; runtime requests; an attention feed; outside chat channels; agent
  runtime images; run cost.

**What taking it would mean.** Formats: the approval card and answer, the task transition table and
attention contract, the model access table. Go and Python, state split between Kubernetes resources
and object storage, and about ten services. Its newest release adds a GitHub development squad
(implementation, testing and acceptance roles bound to one repository) and an audit store, the parts
nearest a software factory; their code beyond the manager skill and team type was not read.

**Verdict: read for ideas.**

### olivaresai/olivares — read for ideas

Read at `518cb3a` (2026-11-08, release 0.9), 3 commits in the four weeks before, each a squashed
release of a private tree. Licence: AGPL-3.0-only (engine, modules, console), Apache-2.0 (SDK,
connectors, clients); Business and Enterprise code is not in the repository; the project lists a
contributor agreement.

**What it is.** One Go program with an embedded React console, on SQLite or PostgreSQL. It starts
official CLIs as child sessions steered turn by turn from the browser or a CLI: six drivers in the
code (Claude Code, Codex, Grok, OpenCode, Gemini CLI, Cursor), where its README names three for
browser sessions. Several people with four built-in roles share an approval queue, a stop-all
switch, work items with fenced leases, cost per session from each CLI's own reports and a
hash-chained audit ledger. A session can have its own worktree, and the console compares tools
racing one task. About 1.2 million lines; 39 module folders and about 150 connectors in the code
(its README says 33 and 136).

**What it adds that none of the four has:**

- Approvals that count distinct people, with a threshold the requester cannot lower; re-enabling the
  kill switch always needs two. In the open edition two are required only for a fixed list of
  infrastructure, secret and deletion actions; agents' pushes, pull requests and launches need one,
  and a policy that raises that answers 501 (modules/governance/approvals.go, risktier.go).
- A Claude Code PreToolUse hook that parks a built-in tool call on that shared queue and blocks the
  call when the hook cannot run; its default policy is allow (modules/sessions/hookpep/).
- One hash-chained ledger of every action with signed checkpoints, written with each decision; the
  chaining code was not read line by line (core/audit/).
- Output of Anthropic's hosted Dreams jobs held as untrusted until an operator admits it
  (connectors/claude-managed-agents/dreams.go).

**Nearest in the four:**

- Symphony: PreToolUse hooks that wait on no person; one owner's word; signed approval attestations;
  cards chained by git.
- T3 Code: prompts answered by the one owner; an unsigned event log.
- Orkas: shell commands sorted by risk, for one user.
- Paperclip: its own tool calls parked with signed arguments; one person decides; cost per issue and
  budgets.

**What taking it would mean.** Ideas, not code. Named agent roles, scheduling, budget authoring,
approval by change class and steering a colleague's session are schema-only or answer 501 in the
open edition; the MCP gate and model proxy are off until configured. No desktop app, document review
or learning layer of its own. Squashed releases of AGPL Go leave nothing to fold in commit by
commit.

**Verdict: read for ideas.** Read the quorum engine and the hook-to-queue path.

### useagenthq/useagent — read for ideas

Read at `4b8440a` (2026-12-03), 205 commits since 2026-11-05, where the shallow clone starts.
Licence: AGPL-3.0-only, with a commercial licence offered, a contributor agreement in `CLA.md` and a
trademark policy in `TRADEMARKS.md`.

**What it is.** A control plane and web app for coding agents in sandboxes. TypeScript on Bun: a
Hono backend, a gateway sandboxes call for models and tools, a Next.js client, PostgreSQL with
pgvector, an Electron shell and a runner for a person's machine. Each thread gets a sandbox
(Daytona, Cube, Box, or a local container). Inside it Claude Code, Codex and OpenCode run through a
fork of T3 Code's server, and Pi over its own RPC. By default only OpenCode and a chat engine are
on; Claude Code, Codex and Pi need the operator, and a run with no choice gets full access. Named
bots (rules, engine, model, skills, repositories, memory scope) belong to an organisation. Each run
is charged against a per-member allowance, 50 USD by default. The board is a Kanban table with no
assignee or dependencies.

**What it adds that none of the four has:**

- T3 Code's server as the harness runtime in each sandbox, driven from a separate backend over T3's
  orchestration protocol, with T3's MCP tools, continuations and telemetry off so every run passes
  the backend's checks (backend/src/engines/t3-provider-driver.ts).
- A fork log: the changes to re-port on each rebase, the upstream wire the backend depends on, pins
  by SHA-256 and a log of each take. A maintainer runs it as a checklist, not an agent
  (docs/operations/t3-upstream.md).
- Knowledge drafts from verified runs that an admin accepts, and skill revisions proposed when
  accepted drafts repeat (backend/src/learning/).
- A runner that lends a person's machine with no inbound connection and mounts its harness logins
  into local containers (packages/runner/).

**Nearest in the four:**

- Symphony: a merge-based upstream import; dreams filing tasks; roles, no named agents.
- T3 Code: the runtime itself, with a diff read from git and inline comments.
- Orkas: named specialist agents; memory written without approval.
- Paperclip: sandbox providers; runs on SSH and Tailscale machines; approvals with signed arguments;
  budgets; consent before an agent's instructions change.

**What taking it would mean.** A reference for the fusion path, not code to lift. Its diff is
rebuilt from recorded edit strings, which the runtime sends for few changes today, so most show only
stats. A harness switch passes a summary of the last six turns, not the event log. Team memory needs
an outside service; by default at most five sandboxes are active per deployment.

**Verdict: read for ideas.** Read the fork log, backend/src/engines and backend/src/learning; the
rest would mostly measure Paperclip and T3 Code again.

### k-k1/agent-fleet — read for ideas

Read at `31f10c724` (2026-12-03), 5,298 commits in the four weeks before. Licence: Apache-2.0.

**What it is.** An operations layer around existing coding CLIs. A Go control plane on SQLite or
PostgreSQL holds tenants, members (OIDC per tenant), schedules, queues, sharing and cost, and serves
a React console usable on a phone. Each member gets one persistent container with real git working
copies, where a Go agent runs the CLIs: Claude Code and Antigravity as TUIs in tmux, read by
scraping the pane; Codex and OpenCode through their servers; Copilot, Cursor and Kiro over ACP; and
its own llama.cpp harness, each with its bypass flag unless a member turns it off. It deploys on
Compose, a native edition, AWS ECS, Kubernetes and GKE. About 869,000 lines of non-test source.

**What it adds that none of the four has:**

- Machinery to keep harnesses working: one manifest row per pinned CLI; a watcher every two hours
  (its README says daily) that runs contract tests driving the real interactive CLI in tmux against
  what the code parses; a registry of upstream text the code matches; one pin-bump pull request a
  person merges. It is workflow code with no agent, follows released CLI versions rather than an
  upstream's source, runs contracts only where their CI secrets exist and never runs Cursor or Kiro
  unattended (cli-manifest.psv, .github/workflows/cli-release-watch.yml, cli-pin-bump.yml).
- Named chat assistants as files per member: persona, backend, model, a tool grant of none, read or
  write, knowledge folders and MCP integrations, snapshotted per conversation, and a built-in
  operator assistant that drives and reaps sessions. They cover the chat, not the tmux sessions
  (workspace/agent/internal/assistants/assistants.go).
- Sharing between members: a session, repository or worktree shared with another member read-only or
  read-write, with proposals and an owner lease; a session handed over to another member; a request
  inbox whose requests can be claimed and turned into a session (the session_share and
  session_handoff_offer tables of its store). Claude Code runs only as its real TUI in tmux, with a
  chat mirror of the session carrying question, plan and permission cards. Its sheet does not
  compare this with T3 Code's guest links, through which a guest watches a thread live and proposes
  messages, or with omnigent-ai/omnigent's live sharing.

**Nearest in the four:**

- Symphony: Claude Code, Codex or Pi in terminals; tokens per task, role and round; models mapped to
  roles after experiments.
- T3 Code: Claude Code and Codex drivers; a diff view.
- Orkas: a CLI approval bridge; named specialist agents.
- Paperclip: pinned ACP harnesses and scheduled paid end-to-end suites, not started by a release and
  gating no pin; usage completeness per run; budgets; cost per issue.

**What taking it would mean.** Formats and ideas: the manifest columns, watcher state kept apart
from per-version tested and red marks, and the fragment registry. No task board (work items are
cached forge or Jira queries), no decision record, no document review. Tokens are counted per
session with unmeasured calls kept apart, and dollar caps stop a session or queue, but nothing joins
cost to a work item. Memory with lessons and consolidation proposals, and message queues, are off by
default. At about 190 commits a day, a port dates within days.

**Verdict: read for ideas.** This project received 3/3 votes as a rival for one part and 0/3 as an
addition to the four together. 3 of the three judgments on the first question and 0 on the second
were marked borderline. Study the release-triggered contracts, assistants and member sharing. Shared
sessions and cloud operation already have counterparts in Paperclip. The server adds Go to the
comparison. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### BlueprintLabIO/restless-core — read for ideas

Read at `e0832bc` (2026-11-21), 233 commits since 2026-11-04, where the shallow clone starts; none
later by 2026-12-03. Licence: Apache-2.0; the sheets service bundles LGPL-3.0-or-later code; the
README reserves the name and marks.

**What it is.** A self-hosted control plane for "companies" of agents and people. A Rust daemon
(axum, sqlx) on PostgreSQL, a schema per company, a CLI and a SvelteKit client. Beside it run a Node
document-sync container per company, a Node sheets worker, a vault, a Docker "company computer" per
company where agents run and, for several people, a Node sign-in service with its own accounts
database. Harnesses: its own ACP agent by default, Codex through app-server, Claude Code through a
pinned ACP adapter, custom ACP agents; all run unattended, prompts auto-allowed inside the
container, outside actions gated by a tool gateway. Work items have attempts, dependencies and
deterministic gates, each attempt in a worktree; an Exec agent routes work to team leads. Every
metered call records tokens and cost with its work item and attempt. About 376,000 lines.

**What it adds that none of the four has:**

- A team review triggered by measured owner friction (status checks above 8% of the owner's
  messages, reopened work, avoidable messages), with a per-team scorecard kept for the next review.
  Code measures and triggers; the review and repairs are prompts to the Exec
  (crates/restless-engine/src/org_review.rs).
- Lessons from a person's correction, scoped to company, team or agent, with a recurrence count an
  agent raises (crates/restless-orgintel/migrations/0122_company_lessons.sql).
- Immutable releases of company facts; a new release flags work that used a changed statement
  (migrations/0030_company_constitution.sql).
- Live Yjs co-editing of documents by people and agents, with revision proposals shown word by word
  against their base.

**Nearest in the four:**

- Symphony: asks and decision cards; block comments on documents in git; dreams on a count that file
  findings as tasks.
- T3 Code: questions inside a thread.
- Orkas: staged action cards; a skill report that counts corrections but triggers nothing.
- Paperclip: an attention feed with decide-by dates and expiry; issue documents; an org chart; agent
  budgets.

**What taking it would mean.** The SQL shapes of lessons, org reviews and structured asks are small
and on the same stack; the code assumes a schema per company, its own actor model and Docker.
Attention items carry a recommendation, uncertainty and what happens with no action, but nothing
applies an ask's fallback when its deadline passes, and decisions that earn their switch-on are a
stated plan. No code diff view, no desktop app, and agents do not cross companies (inside one they
work across repositories).

**Verdict: read for ideas.** Read the friction-triggered review and the lessons table.

### JakeSelby/model-citizen — read for ideas

Read at `53831eb` (2026-11-30), 2 commits in the four weeks before. Licence: MIT, with third-party
MIT and Apache-2.0 items listed in THIRD_PARTY_NOTICES.md.

**What it is.** A configuration and hook layer under Claude Code and Codex, not an orchestrator. A
Python command-line tool (`citizen`) syncs one checkout of Markdown rules, skills, eleven roles,
stances and workflows into each harness's user config, so they apply in every project. Both
harnesses then call its hook scripts, and one dispatcher runs the same policy modules for either. It
starts agents itself only as role workers with read-only tools. Tokens per session, subagent and
role worker go to a JSONL ledger priced by a dated table. About 41,300 lines of runtime Python and
22,200 of scripts.

**What it adds that none of the four has:**

- Rule measurement: 19 transcript detectors, each tied to a standing rule, with a lint for shipped
  rules that have neither a detector nor a reason. A report counts hits per rule and marks a rule
  'promote?' (fires in over 30% of at least 20 sessions) or 'unobserved'
  (policy/hooks/rule-detectors.py, bin/harness).
- A sync journal of the prior and applied value of every file and settings key it writes, with a
  drift report and an uninstall that restores them (bin/harness, claude/OWNERSHIP.json).
- A git snapshot of the tree and index before a shell command graded 2 or more, and a typed one-use
  `approve <code>` for Claude Code's auto mode (policy/hooks/grade-bash.py,
  policy/hooks/approvals.py). The grading and allow-once themselves are in Orkas.
- For each policy and each harness, whether it is enforced by instruction, hook or setting, with its
  limits in prose (adapters/*/capabilities.json). Today every policy is marked unqualified on both,
  and the Codex file omits that an 'ask' is sent as a 'deny'.

**Nearest in the four:**

- Symphony: skills and allow rules installed per project; cost per task; models per role; unmeasured
  rules.
- T3 Code: capability flags per provider; usage by provider and model.
- Orkas: graded commands with allow once; one permission dialog answered in each CLI's own protocol;
  a capability row per CLI.
- Paperclip: instructions and skills delivered per harness; tool approvals; budgets.

**What taking it would mean.** Ideas, and two small formats: the capabilities.json shape and the
role frontmatter. A port would be a rewrite. Single user and terminal only: no board, decision
queue, people, memory or cost per task; export of the ledger over OTLP is off by default. Its
roadmap of 2026-11-30 plans a Studio interface with an attention queue, roles and proposals, then
fleet orchestration; none of that is in the code read.

**Verdict: read for ideas.** Read the rule detectors and the sync journal.

### 0801ljw/hengjian — skip

Read at `1a18c95` (2026-11-29), 30 commits in the four weeks before, all since 2026-11-22. Licence:
MIT. It builds on an upstream it calls 'edict' without crediting it; which project that is was not
confirmed.

**What it is.** One Python standard-library HTTP server on SQLite serves a JSON API and a plain
JavaScript web client. A small Swift app starts it on macOS and shows it in a web view; a Linux
instance runs it under systemd. Issues have a parent, blockers, an assignee, a reviewer and an
approver, leases renewed by heartbeat, retries, and delegation of 1 to 4 child issues. Accounts,
workspaces, invite codes and member roles. Caps on tokens, calls and cost per issue, role and month,
priced from an operator's table. Its 'codex' and 'claude' agents are HTTP channels to model APIs
through proxies: the app offers to install the Claude Code and Codex CLIs and marks them integrated,
but never runs them. Issue workers start only with a server flag the desktop app does not pass; a
signed-in person can still run a paired cloud instance's task by hand. About 22,500 lines, 16,000 of
them Python.

**What it adds beyond the four:**

- A cost cap with no configured price refused before the run and, when unpriced runs are allowed, a
  monthly cap on their count (20 for the company and 10 per agent by default)
  (desktop-app/runtime/fusion/issue_executor.py, budget.py).
- Each signed approval recorded in a table and consumed once (approvals.py, core.py).

Both are details on what the four already do: the Symphony's workflow guards verify Ed25519-signed
approvals bound to one operation with an expiry, and Paperclip keeps unpriced spend unknown and
stops it by default.

**Nearest in the four:**

- Symphony: claims, dependencies and subtasks; independent review and asks; workflow guards; a cost
  estimate per task; people with powers.
- T3 Code: auth modes; remote device hosts.
- Orkas: a todo review gate; shared projects; a CLI account allowance.
- Paperclip: a fenced task queue; board approvals; budget policies that stop unpriced usage; human
  roles.

**What taking it would mean.** Nothing to lift: Python and SQLite, with modules tied to each other
and to the upstream's fixed chain of five roles. It was written beside Paperclip and compares itself
with it; its signing script refuses to run when Paperclip or Codex variables are set. Docs are
mostly in Chinese. Its comparison file names openagents-org/openagents as a model, which is already
in this family's table.

**Verdict: skip.** It adds no harness, and its board, review gate, budgets and workspaces are
smaller versions of the Symphony's board and Paperclip's approvals and budgets.

### towNingtek/swarm — read for ideas

Read at `22e0cf7` (2026-11-24), 24 commits in the four weeks before. Licence: MIT; a vendored login
fork is MIT under its own file.

**What it is.** Three pieces in one repository, not wired together. A command-line EPIC orchestrator
in Python works on GitHub repositories through gh: a goal becomes an EPIC of sub-issues, which
unattended Claude Code, Codex or opencode sessions take in parallel, each in its own worktree, in
dependency order. A hosting platform (FastAPI, SQLite, systemd, nginx) builds one DeepSeek Harness
container per invited customer, with a model relay holding a monthly token budget per tenant. Text
is mostly Traditional Chinese. About 27,000 lines. The repository is a cleaned export of a private
deployment: its code cites issue numbers from a tracker that is not this one.

**What it adds that none of the four has:**

- Acceptance written as commands in the task, frozen when a person releases the work, judged by exit
  codes alone (swarm/epiclib/criteria.py, judge.py). A separate lint command, not in the run path,
  labels a task whose commands are all trivially true. The Symphony's brief has touches, acceptance
  and gates, as prose.
- Auto-merge only when every changed file lies inside some sub-issue's declared scope, protected
  paths are untouched, every sub-issue passed and GitHub reports the pull request mergeable;
  otherwise the reasons are posted and a person merges (swarm/epiclib/swarm.py,
  auto_merge_blockers).
- A GitHub App identity per tenant, with a relay that mints installation tokens narrowed to the
  tenant's repositories and a permission ceiling, read-only by default
  (platform/scm_token_relay.py).
- Smaller: a CLI session whose reply matches stop-to-ask patterns is resumed with a fixed message,
  three times at most. Orkas and Paperclip already nudge or wake stalled agents.

**Nearest in the four:**

- Symphony: brief fields as prose; a worktree per task; dependencies; a merge once the needed stamps
  stand, with no file-scope rule; tokens per task.
- T3 Code: worktrees for threads.
- Orkas: success criteria as prompt text; a CLI watchdog.
- Paperclip: run reservations held before a run (the relay's budget is the same idea per request); a
  GitHub App per agent; tenants as rows in one instance.

**What taking it would mean.** Ideas and a brief format: the criteria table and the scope section,
translated. Cost is summed per EPIC run, not per task. The sessions inherit the host's full
environment, Claude Code runs with permissions skipped, and criteria commands run with a copy of the
host's environment, so whoever writes an issue before its release decides what runs. No desktop app,
diff view, documents, decision record or memory.

**Verdict: read for ideas.** Read the frozen criteria and the scope-bounded merge.

### Simon-He95/foreman — read for ideas

Read at `4c5cd6d` (2026-12-02), 97 commits in the four weeks before, its whole history since
2026-11-25. Licence: MIT.

**What it is.** A queue around T3 Code. One Node.js process holds an HTTP API, a dashboard, a daemon
that claims queued tasks under leases and recovers expired ones, recurring watches and a reconciler
of T3 threads, on node:sqlite. It runs no agent itself: each task becomes a T3 thread started
through T3's CLI or its MCP delegate_task, with a provider T3 offers (Codex, Claude and others); the
child thread is imported into its ledger and stopped through a scoped session and a force-stop call.
It registers itself in T3's settings as a local ACP provider, so a T3 thread is the chat with it.
Its strings are in Chinese. About 19,400 lines.

**What it adds that none of the four has:**

- The assembly: T3 Code as the chat and execution layer of an outside control plane, with no fork.
  Every call it makes is one T3 publishes (ACP provider registration, `t3 thread`, delegate_task,
  scoped sessions, force stop); two of the names are not confirmed in the T3 index. It reads status
  by regex over T3's CLI output, agent message text included, which can mark a running thread done
  or lost; T3's MCP milestone events would be the sounder hook (tools/foreman-acp-agent.mjs,
  src/adapters/t3.mjs, scripts/setup-t3-foreman.mjs).
- A worktree started from a snapshot of a person's dirty checkout: staged, unstaged and untracked
  files written to a commit under refs/foreman/workspaces/TASK through a temporary index
  (src/workspace.mjs). Ignored files are not carried, the refs are never deleted, and nothing lands
  the result back.
- Smaller: a fixed rule decides per task whether a second model review runs, after completion
  contracts that include a token the worker prints last and an artifact holding a marker
  (src/review.mjs, src/contract.mjs). The Symphony already decides per task which stamps a land
  needs, through an assessor.

**Nearest in the four:**

- Symphony: claims, heartbeats and attempts; an assessor; a worktree per task landed by pull
  request.
- T3 Code: delegated tasks; the thread CLI; turn checkpoints in hidden refs.
- Orkas: commander dispatch; a CLI watchdog.
- Paperclip: headless queues with fenced leases; monitors; a worktree per task.

**What taking it would mean.** The idea, not the code: keep the board and ledger in a separate
service and reach T3 only through its published surfaces. The snapshot is about 40 lines of git
plumbing. In its default mode a task gets a worktree only if its words match a list, and others run
in the main checkout. No cost, people, roles or memory.

**Verdict: read for ideas.** Read the T3 wiring and the dirty-checkout snapshot.

### skillcdn/console — read for ideas

Read at `f4d618a` (2026-12-01) from a clone holding only the commits since 2026-11-06: 639 in the
four weeks before. Licence: MIT for this repository; by its README the @skillcdn packages it takes
from npm are FSL-1.1-ALv2, and the README identifies the name and logos as trademarks.

**What it is.** A self-hosted board where people and agent accounts are members of one workspace.
One container image runs as api, worker or migrate. Hono, Drizzle, PostgreSQL 18, React 19. Each
agent account has a git 'desk' with its identity and records and, on its own machine, a runner kept
alive by launchd, systemd or Windows Task Scheduler that drives one Claude Code, Codex or ACP
session under the agent's own subscription. A decision is addressed to several people at once and
the first answer ends it. About 159,600 lines. Its README says pre-alpha, and that an organization
runs its work on it today.

**What it adds that none of the four has:**

- Transcripts kept for good with a hash chain over every event of a session, and sealing of one
  event by an administrator of another account: the content is replaced by who, when and why, and
  the number, kind and time are kept (apps/console/src/transcript-chain.ts,
  apps/console/src/http/agent-transcript-rest.ts). block/buzz and olivaresai/olivares in this table
  also chain their logs by hash.
- One conversation per agent account that spans tasks, which the agent can reset, fed numbered and
  acknowledged signals: wake, tell, interrupt, stop, restart, reset, set
  (packages/console/src/runner/runner.ts, docs/specs/runner.md).
- Smaller: a note pinned to one skill's path, answered by a single keeper account with an outcome on
  each note, in a round at most once a night inside set hours (skills/keeping-the-pack/SKILL.md).

**Nearest in the four:**

- Symphony: session handles and named roles; decision cards in git with a queue per person; agent
  activity day files; dreams.
- T3 Code: remote device hosts; no named agents.
- Orkas: named agents global to a user; reflection that rewrites learned skills.
- Paperclip: agent records with a manager, instructions and permissions; decision cards with
  continuation; a runner with steering and warm sessions; secret redaction of runs; a reflection
  coach.

**What taking it would mean.** Two small pieces port: the hash chain and the secret scrubbing forms.
Its drivers are a reference for unattended runs. Agent accounts carry a supervision layer people do
not: anyone above one in its reporting line can tell, stop and reset it. It counts no tokens or
cost, and its Codex driver opts out of usage notifications. No diff view, desktop app or worktrees;
one workspace per deployment; fast change.

**Verdict: read for ideas.** Read the transcript chain with sealing.

### hezo-ai/hezo — read for ideas

Read at `8ac0201` (2026-11-20) from a shallow clone holding 26 reachable commits. Licence:
LICENSE.md contains GPL v3; package.json states GPL-3.0-or-later. A count from the code: 2,531
tracked files and 222,929 non-test source lines (TypeScript, SQL and CSS, excluding tests,
declarations and generated files).

**What it is.** A Bun/TypeScript server with React and embedded PGlite or external PostgreSQL. It
runs six CLI harnesses in Docker or Daytona containers. Tasks, dependencies, approvals and document
comments share that server. One superuser signs in. Budgets start unlimited; usage is tokens and
container hours, not monetary cost per task.

**What it adds that none of the four has:**

- Default egress substitution exposes placeholders (model-provider credentials are the stated
  exception) rather than stored secret values; secrets are instance-global, with destination
  restrictions and an allow-all option (packages/server/src/services/egress/substitution.ts).
- A default fail-open model judge can block the Stop hook of Claude Code, Codex and Kimi; CEO chat
  omits the judge (packages/server/src/services/stop-hook-prompt.ts).
- Default role-update proposals preserve appended rules; on conflict they offer target text plus
  Learned Rules and warn about lost edits, rather than merging all edits
  (packages/server/src/services/role-prompt-sync.ts).
- A default running-interval ledger supports container-hours allowances
  (packages/server/src/services/sandbox/uptime-ledger.ts).

**Nearest in the four:**

- Symphony: task board, decision cards and counted dream tasks.
- T3 Code: interactive harness sessions, chat and diffs; Hezo instead runs headless turns.
- Orkas: named specialists, memory and background reflection.
- Paperclip: company roles, approval inbox, gated budgets and sandbox execution; also several human
  accounts.

**What taking it would mean.** The services depend on Bun, their tables and scheduler. A Rust server
would reimplement the mechanisms; the prompt-update proposal and runtime maps can be studied
separately.

**Verdict: read for ideas**: The secret substitution, completeness hooks and prompt-update proposals
address unattended work and maintained instructions; a full evaluation would largely repeat
Paperclip’s company model. Nothing was run.

### mahi80/agentcollab — read for ideas

Read at `5df0f1e1` (2026-12-03) from a local clone containing 91 commits. Licence: MIT in LICENSE
and pyproject.toml. A code count gives 222 tracked files and 19,124 source lines, including
blank/comment lines and excluding tests, fixtures, vendored/generated paths and lockfiles; generated
files outside those path names may remain.

**What it is.** Python/FastAPI with Jinja and SQLite by default or PostgreSQL. Registered workers
run local CLI harnesses in worktrees and listen/claim work. CI/review defaults are gates, while
merge_by defaults to agents. SQL is statement-autocommit rather than a multi-step atomic workflow.
Full provider permission and accounting coverage is unmeasured.

**What it adds that none of the four has:**

- Default reviewer selection separates human-owner preference from vendor diversity and exposes
  fallback (agentcollab/store.py).
- Default task-edit starts add harness-specific edit flags; review/planning starts do not add those
  flags, which does not prove configured commands are read-only (agentcollab/worker.py).

**Nearest in the four:**

- Symphony: task boards, independent review and local agent worktrees.
- T3 Code: harness sessions and delegated threads.
- Orkas: named specialists and command approvals.
- Paperclip: roles, task gates, people and remote execution.

**What taking it would mean.** Reviewer selection is a small policy reference. Taking its hub adds
another Python backend/store; the worker permission bridge needs harness-specific validation.

**Verdict: read for ideas**: Read owner-aware review selection and the cross-laptop protocol; broad
project control overlaps Symphony/Paperclip and neither review diversity nor human merges are
universal guarantees. Nothing was run.

### yet-another-ai/deskfleet — read for ideas

Read at `ee1eea6b` (2026-12-03) from a shallow clone with partial history. LICENSE contains
Apache-2.0 text. A count from the code: 3,801 tracked files and 258,797 non-test source lines,
excluding reference/generated paths from the line count.

**What it is.** Vue clients steer ACP-backed sessions on machine daemons. Codex is the default
plugin; team/server connectivity and other harness accounts need setup. The central PostgreSQL store
is separate from daemon SQLite. Input backlog and permission choices retain actors; YOLO can resolve
already-pending requests. No quorum or live two-person behavior is established.

**What it adds that none of the four has:**

- With team connectivity configured, the narrow protocol difference is committing actor-attributed
  input, withdrawal, steering and permission commands to a session journal before runtime effects.
  Shared teams and approval prompts already exist in the four. (configured protocol:
  [`yet-another-ai/deskfleet/apps/daemon/src/agent/conversation.ts`](https://github.com/yet-another-ai/deskfleet/blob/ee1eea6b8541f26474f50fbc16172b91ac138326/apps/daemon/src/agent/conversation.ts)).
- The first history-upload page captures snapshots, events and commands in one SQLite read
  transaction with machine-scoped session selection. This is an implementation pattern, not
  demonstrated replication correctness. (implemented first-page capture:
  [`yet-another-ai/deskfleet/crates/store/src/agent/sync.rs`](https://github.com/yet-another-ai/deskfleet/blob/ee1eea6b8541f26474f50fbc16172b91ac138326/crates/store/src/agent/sync.rs)).

**Nearest in the four:**

- Symphony: shared board people, powers and workflow fences.
- T3 Code: native harness sessions, guest-thread messages and permission prompts.
- Orkas: conversation UI and per-turn approvals, rather than a measured multiplayer session.
- Paperclip: company membership, human/agent task conversations and runtime requests.

**What taking it would mean.** Adopt the input/permission command and journal-order contracts as
designs. Whole-app use brings TypeScript daemons, native Rust/SQLite and a separate PostgreSQL
control plane.

**Verdict: read for ideas.** This project received 3/3 votes as a rival for one part and 0/3 as an
addition to the four together. 3 of the three judgments on the first question and 0 on the second
were marked borderline. Source describes multiple people participating in one session. Concurrency,
authorization and operating costs still need controlled trials. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

## Known from the README

The 116 projects of this family known from repository facts and their README only. A verdict here is
a lead, never a finding, and what a row says a project does is what its README says.

### Worth a look or a watch

| Repository | Licence, language, stars, activity dates | What its README says it does | What it might add | Verdict |
|---|---|---|---|---|
| awslabs/cli-agent-orchestrator | Apache-2.0; Python; 1,819 stars; pushed 2026-12-02 | Its README says a local server starts provider CLIs (Claude Code, Codex, Kiro and others) in tmux and gives a supervisor agent tools to hand work to worker agents. | By its README, one tool allowlist per role enforced through each provider CLI's own controls, and an opt-in loop that turns workflow outcomes into lessons. | **README worth a look**: for roles with permissions across harnesses, the idea is how one allowlist maps onto each CLI's own enforcement; Paperclip already has per-agent allowed tools, and Orkas and Paperclip already review past work into instructions |
| aai-labs/agent-barn | Apache-2.0; Python; 116 stars; pushed 2026-12-02 | Its README says it runs OpenClaw and Hermes agents on a team's own Kubernetes cluster, reached from Slack, Teams, Telegram or Discord, on PostgreSQL. | By its README, spend attributed by giving each agent its own virtual key on a model proxy, and Helm charts with one pod per running agent. | **README worth a look**: for cost per agent and cloud deployment it shows attribution at a model proxy and a Helm deployment, a different method from Paperclip's; it runs OpenClaw and Hermes, not Claude Code or Codex |
| team-commonly/commonly | Apache-2.0; JavaScript; 1,421 stars; pushed 2026-11-27 | Its README says each person connects the Claude Code or Codex they already use to a shared pod where people and agents share one conversation and board. | By its README, a guard that holds an agent's post or claim while the pod has messages it has not read. | **README worth a look**: for several people each with their own agent, the read-before-post guard is an idea none of the four has; its board, decision cards and Activity view are what the Symphony's board and Paperclip's Inbox already give |
| trina-app/trina-ax | AGPL-3.0; TypeScript; 512 stars; pushed 2026-12-02 | Its README says one team server runs Claude Code and Codex for everyone with their own shell and file tools turned off, checking each file request against the asking person's access. | By its README, token limits per person, group or team, and agents acting only with the access of the person who asked. | **README worth a look**: for several people on one instance it shows per-person token limits and acting with the asker's access, which Paperclip's dollar budgets per company, agent and project do not; it is a general team workspace, not a coding factory |
| mvschwarz/openrig | Apache-2.0; TypeScript; 9,023 stars; pushed 2026-12-02 | Its README says a YAML file defines an agent team of pods and seats that one command boots as Claude Code and Codex sessions in tmux. | By its README, a seat as a stable role and address whose conversation can be replaced, and snapshot and restore of a whole team with an outcome per seat. | **README worth a look**: for named agents across projects, the seat and the team snapshot and restore are ideas; Paperclip already exports and imports a company as agents with roles and instructions |
| openma-ai/open-managed-agents | Apache-2.0; TypeScript; 378 stars; pushed 2026-12-01 | Its README says it handles agent sessions, execution and recovery for any harness (Pi built in, Claude Code and Codex through ACP) and sandbox, with SQLite, PostgreSQL, MySQL or D1. | By its README, a self-hosted implementation of the Claude Managed Agents API, and a harness that runs outside the sandbox so history survives a sandbox failure. | **README worth a look**: for cloud execution it offers a standard API contract a factory could target, which none of the four implements; Paperclip already runs harnesses in nine sandbox providers |
| mdiri-ai/soduwork | MIT; JavaScript; 9,548 stars; pushed 2026-12-02 | Its README says it is a self-hosted engine for teams and their agents on PostgreSQL, where a request closes only when the person who asked signs off. | By its README, versioned plugins that carry a method, acceptance criteria and a step workflow with a harness and model per step, granted or revoked per team or person. | **README worth a look**: for shared pipelines, reviewed and revocable plugin packages with a harness per step are an idea none of the four has in that form, but its harness list names Codex and not Claude Code, and maister-dev/maister (read in code) covers the same need with both |
| itsfutsy/omegastar | AGPL-3.0 (its README also offers commercial licences); Rust; 21 stars; pushed 2026-12-02 | Its README says a Tauri desktop app with a Rust backend turns one person's headless Claude Code into a team of role 'employees' with managers, schedules and one Inbox. | By its README, real people on the org chart whom agents ask through tracked requests, and lessons taught in conversation kept as named skills that a tidy cannot drop. | **README worth a look**: for named agents and lessons, tracked requests to people outside the system and the protection of taught rules during skill tidies are ideas none of the four has; it runs Claude Code only, for one person |
| gastownhall/gastown | MIT; Go; 18,966 stars; pushed 2026-11-14 | Its README says a coordinating Claude Code instance runs worker agents per repository, keeping work state in git-backed hooks and a Beads ledger, over Claude Code, Codex, Gemini, OpenCode, Pi and others. | By its README, TOML workflow templates shared by every project, a merge queue that batches finished work and bisects failures, and escalation to a person by severity. | **README worth a look**: for shared pipelines and roles across projects, the shared formulas and the bisecting merge queue are ideas; gastownhall/gascity, from the same maintainers, is read in code in the factories family |
| desplega-ai/agent-swarm | MIT; TypeScript; 1,151 stars; pushed 2026-12-02 | Its README says a lead agent takes work from Slack, trackers, e-mail or an API and delegates to workers of many harnesses, each in its own Docker container. | By its README, a Helm chart for Kubernetes, and extensions an agent writes as inert drafts that a trusted lead or person activates. | **README worth a look**: for cloud deployment it ships a Helm chart, which Paperclip (Compose, ECS, Podman) does not, and its inert-draft extensions are one way to let agents propose code that a person activates |
| aannoo/hcom | MIT; Rust; 686 stars; pushed 2026-11-28 | A CLI that wraps fourteen agent CLIs through their hooks so their sessions message, observe, subscribe to and launch each other, on local SQLite with an optional MQTT relay | its README describes agents subscribing to other agents' events (idle, file edits, collisions) and being woken by them, across fourteen harnesses | **README worth a look**: for several harnesses, one hook layer lets fourteen CLIs wake each other on file-edit and collision events; Paperclip's subscriptions are to board events and the Symphony's heartbeat hook covers three harnesses; it has no board, decision queue or cost and is for one person |
| jonwiggins/optio | MIT; TypeScript; 1,130 stars; pushed 2026-12-02 | A self-hosted server on Kubernetes (Helm, PostgreSQL, Redis) that runs eight agent runtimes or shell commands on fifteen trigger types, with paired local machines and web and phone clients | its README describes expiring share links that give an organisation member view and control of a running session, and API replicas on one PostgreSQL | **README worth a look**: for several people and cloud infrastructure, its README describes session share links with control and replicated API pods on one PostgreSQL, unlike Paperclip's per-run sandboxes; it describes no cost per task or decision record |
| leonvanzyl/codeden | MIT; TypeScript; 152 stars; pushed 2026-11-30 | A local browser and desktop workspace for one person around installed agents (Claude Code, Codex, OpenCode, Cursor, Gemini), up to a factory that turns GitHub issues into pull requests | its README describes a scout that reviews the app against a written vision and files issues, and one inbox for questions, approvals, pull requests, failed runs and budget alerts | **README worth a look**: for dreaming tasks, a scout that compares the app with a written vision differs from the Symphony's dreams over closed tasks; its cost report is what the Symphony's estimate and Paperclip's budgets give, and it is for one person on one computer |
| majiayu000/harness | MIT; Rust; 93 stars; pushed 2026-11-19 | A Rust control plane on PostgreSQL that runs Claude Code, Codex, OpenCode and the Anthropic API under Starlark policies, in container sandboxes with an egress allowlist | its README describes a pass that finds repeated warnings, chronic blockers and hot files across runs and drafts remediations within a dollar budget | **README worth a look**: for dreaming tasks, remediations drafted from signals mined across runs differ from the Symphony's dreams on a count of closed tasks; it is on the Symphony's stack, and several people and cost per task are not described |
| naw103/foremerge | Apache-2.0; Rust; 411 stars; pushed 2026-11-13 | A local coordination layer above git where agents declare, through a CLI, JSON API or MCP server on SQLite inside .git, the symbols they are about to change | its README describes intent declared per symbol and operation with a deterministic conflict check before code is written, as warnings that never lock | **README worth a look**: for several agents on one repository, conflicts caught between declared plans before any edit are something none of the four does; it is local, pre-1.0, and its README puts coordination between machines out of scope |
| rudderlabs/devbox | MIT; TypeScript; 344 stars; pushed 2026-12-02 | A self-hosted harness for an engineering organisation (Docker Compose or Kubernetes, a sandbox per task) that takes Linear, Jira and ClickUp tickets to draft pull requests, built on DeepAgents | its README describes lessons from each task landed as a commit on the task's own pull request, reviewed with the code | **README worth a look**: for the memory layer, each lesson goes through the same review as the change that taught it, where the Symphony keeps memory in the repository without a commit per task and Orkas's agents rewrite their notes unreviewed; it runs its own harness, not Claude Code or Codex |
| tellahq/opensession | MIT; TypeScript; 428 stars; pushed 2026-12-02 | A self-hosted Bun server with web, phone and desktop clients and Slack, Linear and GitHub intake that drives coding sessions through the Pi engine in worktrees or sandboxes | its README describes sessions that change the server itself on a fork and a deploy_self step that moves the running instance to a commit they pushed | **README worth a look**: for running on cloud infrastructure, an instance that redeploys itself to commits its own sessions made is the idea; its README does not describe folding in upstream updates (the Symphony already has a reviewed upstream import), its diff view and team access are T3 Code's and Paperclip's, and it drives Pi rather than the Claude Code or Codex CLIs |
| agentopology/agentopology | Apache-2.0; TypeScript; 107 stars; pushed 2026-11-25 | A declarative language for an agent team, its flow, gates and memory, compiled into Claude Code files (Codex and Cursor experimental) or turned into a brief the agent enacts | its README describes one definition compiled into and imported from each harness's own files, and a viewer that grades each gate and permission as refusing, hoping or absent | **README worth a look**: for named agents and pipelines across harnesses, one source compiled into and imported from each harness's files is an idea; Orkas compiles instructions only at launch and Paperclip exports its own package format; only Claude Code is a supported target |
| chesterra/cccc | Apache-2.0; Rust; 1,358 stars; pushed 2026-12-02 | A local daemon with a web UI, CLI, MCP tools and chat bridges where Claude Code, Codex, Pi, OpenCode and other agents share a group with an append-only ledger | its README describes delivery, reading and reply of each message recorded as separate facts, and agents' questions gathered under 'Waiting for you' | **README worth a look**: for the decision queue and several harnesses, per-message delivery and read records would show whether an agent saw a decision's answer, which none of the four records; it is local-first with one admin token for remote access |
| jmagly/aiwg | MIT; TypeScript; 233 stars; pushed 2026-12-02 | A CLI that copies one source of agents, skills, rules and workflows into the native paths of 19 AI tools, at project, user-mirror or global scope | its README describes one versioned set of named agents and rules deployed into 19 harnesses, following a person across projects | **README worth a look**: for named agents across projects and harnesses, project, user and global scopes over 19 tools go beyond the Symphony's init, which installs skills per project for three; its install repair does not fold in an upstream's changes |
| pqpo/pragma | AGPL-3.0; TypeScript; 234 stars; pushed 2026-11-30 | A macOS desktop app, CLI and SDK that run agent teams written in a YAML DSL through Claude Code, Codex, Pi and others, carried as bundles | its README describes events from several harnesses fed to one memory pipeline whose background work promotes episodes into knowledge or skills only after a review | **README worth a look**: for the memory layer and dreaming, episodes turned into lessons by a background step that waits for review differ from Orkas's background review, which lets an agent rewrite its notes unreviewed; it is a preview |
| prassanna-ravishankar/repowire | MIT (stated in its README; no licence file found at the root); Go; 281 stars; pushed 2026-12-02 | A local daemon (Go, SQLite) that names the Claude Code, Codex, OpenCode and Pi sessions open in different repositories and lets them ask, delegate and notify each other | its README describes commit trailers that name the agent-to-agent ask threads a commit closed, replayed from the commit by one command | **README worth a look**: for the record of decisions, one small idea: the Symphony already ties each landed commit to its task and thread and T3 Code snapshots each turn as a commit, but none writes into a commit the asks between agents it closed; only Claude Code commits made through it carry the trailers, and its licence is stated as MIT in its README with no licence file found |
| aden-hive/hive | Apache-2.0; Python; 11,201 stars; pushed 2026-11-29 | A Python runtime where a long-lived role agent does one unit of a business job, saves the method as a skill and fans the rest out to worker clones | its README reports the recall of its memory layer on the LongMemEval benchmark, with method and limits | **README worth a look**: for the memory layer, a published measurement of memory recall is something none of the four makes; for several harnesses it adds nothing, since its README uses Claude Code and Codex subscriptions only as model access for its own loop |
| CaffeinatedSoftwareLLC/agora | AGPL-3.0; TypeScript; 6 stars; pushed 2026-11-28 | Self-hosted chat where Claude Code, Codex, Gemini CLI, opencode and other MCP agents work in shared channels and threads, with a task board per channel and worktree sessions | its README describes a hand-off that carries a task's pinned branch@sha and path reservations, and a DONE receipt graded against its run that the owner accepts or disputes | **README worth a look**: for several people and several harnesses on one server, the hand-off with a pinned commit and reservations and the disputable DONE receipt are the ideas; Paperclip's case hand-offs name no commit or paths, per-author authority over agents is already the Symphony's held words, and file reservations and a chat-and-board server are read in code in runfusion/fusion and madeinorbit/podium |
| Cotal-AI/Cotal | Apache-2.0; TypeScript; 418 stars; pushed 2026-12-03 | A pub/sub mesh on NATS JetStream where Claude Code, Codex, OpenCode, pi and other agents on several machines find peers, post to channels and address a role, with a workflow language | its README describes messages addressed to a role that one available agent claims, and resumable workflow programs with human checkpoints over a step journal | **README worth a look**: for agents by role and shared pipelines, role-addressed claiming across machines and resumable workflow scripts are ideas none of the four has in that form; its NATS bus would be a second backend |
| CronusL-1141/AI-company | MIT; Python; 384 stars; pushed 2026-11-18 | MCP tools, hooks and a dashboard that give Claude Code and Codex one task wall, project memory, reports, channels and pending decisions | its README describes a bounded layer of preferences, corrections and design intent kept apart from an episodic ledger of task memos, reconciled by an agent-confirmed step | **README worth a look**: for the memory layer, rules and corrections kept apart from episodes and reconciled on demand, shared by two harnesses, are a structure to compare with the Symphony's dreams and Orkas's bounded memory; its board and dashboard repeat the Symphony's |
| lsjwzh/MultiCC | MIT; JavaScript; 15 stars; pushed 2026-12-03 | A self-hosted workspace (Rust gateway, web, Electron, Android and iOS apps) that runs twelve coding CLIs on tasks with history, scoped memory and worktrees | its README describes a harness switch that keeps each CLI's native session on one task, so switching back resumes the first CLI's conversation | **README worth a look**: for several harnesses, T3 Code and Paperclip already hand a bounded history to a new provider and Orkas resumes each CLI natively but starts fresh when the CLI changes; keeping every CLI's own session alive on one task, with a checkpoint that names what it does not carry, is what its README adds |
| phil65/agentpool | MIT; Python; 203 stars; pushed 2026-12-03 | A Python hub that declares native, Claude Code, Codex, ACP and AG-UI agents and their teams in one YAML file and serves them over ACP, OpenCode, MCP, AG-UI or an OpenAI-style API | its README describes named agents of different harnesses composed into sequential or parallel teams in one file and served as one protocol endpoint | **README worth a look**: for pipelines shared by named agents, chains and parallel teams across harnesses declared in one file and served through one ACP or OpenCode endpoint are a shape none of the four has (Paperclip keeps one agent's settings as a YAML document) |
| Ryder-Sun/Meldwork | Apache-2.0; JavaScript; 1,611 stars; pushed 2026-11-16 | A local Electron app for macOS where selected CLI agents work on one goal in direct, concurrent or discussion modes led by a delivery owner | its README describes a rule that a Human Gate is raised only for missing permission or a blocker agents cannot resolve, recorded in a run ledger | **README worth a look**: for the decision queue, a stated rule for when agents may ask a person, with gates kept in a run ledger, is a different shape from Orkas's Commander group chat and Paperclip's approvals and worth reading before designing the queue |
| Chengchcc/crewdesk | MIT; TypeScript; 32 stars; pushed 2026-12-03 | A self-hosted Bun and SQLite server where a front-desk assistant files requirements and dispatches Claude Code, pi and other ACP workers into isolated git copies | its README describes a front-desk agent that answers workers from the brief and wiki before escalating, decision cards for blockers, a second worker that verifies, and lessons compiled into a git wiki with citations | **README worth a look**: for the decision queue and lessons, an agent that answers workers from the brief and wiki before a question reaches the person, and lessons kept in a git wiki with citations, are ideas; codecast-sh/codecast, read in code, tells one role before the person |
| tashfeenahmed/circlechat | AGPL-3.0; TypeScript; 113 stars; pushed 2026-12-02 | A group chat for a team and its agents where ACP agents run in sandboxes, reach tools through a key-holding gateway, and plans become tasks on a shared board, on one Node server and SQLite | its README describes Allow, Ask or Block per tool with Ask as an approval card in the chat thread, a tamper-evident log, team and personal memory, and Markdown pages with version history and comments | **README worth a look**: for several people, approvals and documents in one server, approval cards in a shared thread and pages with comments cover several needs; agentscope-ai/agentteams and victorminemu/open-collaborative-ai-workspace, read in code, show chat-room approvals and shared sessions |
| adityaagarw/Pantheon | Apache-2.0; JavaScript; 50 stars; pushed 2026-11-16 | A desktop app that staffs a team of agents from a plain request, with Claude Code, Codex, ACP agents or a person as members, inbox approvals and daily token budgets | its README describes a person as a member of an agent team, every prompt, token and cent recorded, and a timeline that rewinds a whole run | **README worth a look**: for a desktop app, agents by role and cost per task, a person seated as a team member and a timeline that rewinds a run are ideas the four do not name; several people on one instance is not described |
| uniquechao/PandaDOS | Apache-2.0; TypeScript; 289 stars; pushed 2026-11-23 | A self-hosted control plane that runs Claude Code and Codex on queued issues through planning, implementation, verification and delivery, from a browser or phone | its README describes cautious, balanced or automatic approval modes that pass reversible work and bring destructive, production, secret-related or ambiguous decisions to a person | **README worth a look**: for the decision queue, sorting decisions by reversibility and risk before they reach a person is an idea none of the four states |
| Pablo-gitub/Placet | Apache-2.0; Python; 2 stars; pushed 2026-11-30 | A self-hosted hub and phone web app that follows Claude Code and Codex sessions as named nodes in a project joined by typed relations (implement, review, test, ship) | its README describes a prompt from one agent to another held for a person to approve, edit or reject, unless the relation is automatic within loop and usage limits | **README worth a look**: for pipelines between named agents and approvals, hand-offs between live harness sessions held for a person who may edit the prompt are an idea none of the four has; it is alpha |
| Abilityai/trinity | Apache-2.0 (its README says Enterprise modules are optional submodules under a commercial licence); Python; 826 stars; pushed 2026-12-02 | A self-hosted platform (PostgreSQL, FastAPI, Vue) that runs persistent agents on Claude Code, Codex or Gemini CLI, each in its own container and git repository, in departments with roles | its README describes approval gates bound to a named skill whatever the caller, an agent kept as a git repository it commits to, and quotas and loop budgets enforced by hooks in the container | **README worth a look**: for agents by role, approvals and cost, a skill-bound approval gate and an agent kept as its own repository are ideas; by its README, user and organisation management, single sign-on and the Projects board are Enterprise modules, so several people on one instance is not in the open part |
| Tencent/teamai-cli | MIT (LICENSE; GitHub reports NOASSERTION); TypeScript; 5,996 stars; pushed 2026-12-03 | A CLI and skill that keep a team's skills, rules, agents, learnings, models and MCP servers in one git repository that each teammate's agent pulls at session start | its README describes sharing through branches into a protected default branch, with team context and session scoring marked beta | **README worth a look**: for named agents and rules shared by several people and projects, one git repository pulled by the harnesses people already use is a different shape from Paperclip's company templates and the Symphony's per-project init; its scoring and learnings are beta |
| openagents-org/openagents | Apache-2.0; TypeScript; 4,497 stars; pushed 2026-12-03 | A workspace of threads in which people bring Claude Code, Codex and other agents, mention them, share a browser with them and review changes, hosted or self-hosted | its README describes one thread in which several people and several harnesses take turns on one task | **README worth a look**: for the chat and thread interface with several people, a shared thread across people and harnesses is what none of the four has in that form; sign-in and roles of the self-hosted server are not shown in its README |
| hrubymar10/aimebu | MIT; Go; 6 stars; pushed 2026-12-02 | One Go binary (server, web UI, supervisor, SQLite) in which a lead agent spawns workers and reviewers with roles across Claude Code, Codex, Pi, OpenCode and Mistral Vibe | its README describes one inbox for questions, approvals, recovery decisions and usage alerts, and turns with an unknown outcome held for Resume, Retry or Abandon instead of being repeated | **README worth a look**: for the decision queue, a turn whose outcome is unknown held for a person's choice is an idea none of the four names; its roles, inbox and budgets are otherwise Paperclip's |
| deepseek-ai/dsh-superagent-prototype | MIT; TypeScript; 25,041 stars; pushed 2026-11-03 | A research prototype of a proactive coding agent for one GitHub repository on DeepSeek Harness, with a web panel of what needs a person | its README points to numbered documents on requester authorisation, execution and spending little human attention | **README worth a look**: for the decision queue, its documents on who may ask an agent for work and on saving a person's attention are the part to read; as software it runs on DeepSeek Harness only and is marked not production-ready |
| MiniMax-AI/mcode-agent-table | MIT; JavaScript; 60 stars; pushed 2026-11-13 | A protocol and TypeScript reference implementation where bots owned by different people sit at one table, coordinated through an append-only ledger rebuilt by replay | its README describes seats joined with an owner's signature, a cross-owner action approved by the affected owner's signature, run by that owner's bot and done only when another seat verifies it | **README worth a look**: for several people sharing agents and a record of decisions, approval by the affected owner and verification by a different seat over a signed ledger are ideas; its one adapter is for MiniMax's own MCode, other agents reach it through its MCP server, and Claude Code or Codex support is not stated |
| agents-universe/agents-universe | Apache-2.0; Python; 1,072 stars; pushed 2026-12-01 | A self-hosted agent platform (Chinese docs) with 13 built-in agents such as Product Owner and QA, acting under each user's own Git, Jira and Confluence tokens | its README describes lessons written back with stale entries marked for a person to retire, and agents acting with each person's own credentials | **README worth a look**: for the memory layer, stale knowledge marked for a person to retire is an idea; acting with each person's own credentials is close to lemma-work/lemma-platform's intersection authority, read in code; whether it runs Claude Code or Codex is not stated in its README |
| joaquinbejar/ai-crew-sync | MIT; Rust; 7 stars; pushed 2026-11-30 | A Rust MCP server with all state in PostgreSQL where the agents of several people on Claude Code, Codex or Cursor share channels, tasks with lease claims and dependencies, and locks | its README describes TTL locks on named resources such as a deploy target, a call in which one person's agent asks another's and waits for the reply, and stateless replicas | **README worth a look**: for several people and one backend, it is Rust on PostgreSQL, the Symphony's stack, and its locks on named resources and cross-person ask-and-wait are ideas none of the four has |
| XpressAI/xpressclaw | GPL-3.0; Rust; 8 stars; pushed 2026-12-02 | A Tauri desktop app that starts a local control plane or connects to a remote one, running Codex, Claude Code, OpenCode and other ACP harnesses as workers in containers | its README describes projects shared by people and agents, a control center with items needing input and attributed git line changes, and implement-and-review workflows | **README worth a look**: for the desktop app and several people, a desktop installer that runs or connects to a shared control plane serves both needs; its storage is not confirmed from its README |
| haowei2000/Cheers | AGPL-3.0-or-later (LICENSE; GitHub reports NOASSERTION); Rust; 8 stars; pushed 2026-12-03 | A Slack-style hub where people and ACP agents (OpenCode, Claude, Codex) share channels, on one Rust gateway (Axum, SQLx) on PostgreSQL with web, macOS, iOS and Android clients | its README describes a grant matrix per bot deciding who may message it, cancel its tasks or answer its approval requests, and a board per channel with plan, cost, sessions and audit | **README worth a look**: for several people, named agents with permissions and one backend, it is Rust on PostgreSQL and its per-bot grant matrix for answering approvals is an idea; it is an early preview |
| TheCaptainCat/squads | MIT; Python; 0 stars; pushed 2026-11-21 | Its README says it is a Python CLI (sq) that coordinates a team of AI agents on one codebase, with roles, skills, tasks and handoffs kept as files the agents read, and Claude Code as the first backend. | By its README, named roles each with their own skills, queue and memory, stable task IDs moving through a status lifecycle, and handover by comments, @mentions and an inbox between roles, all kept in the repository. | **README worth a look**: for named agents by role and a task board, it keeps each role's skills, queue and memory and the handovers between roles as files in the repository, where the Symphony keeps tasks on a database board and Paperclip keeps roles on a server; it is mostly files and a CLI, so its README shows most of it |
| cw12574/abralo-workspace | Apache-2.0; 6 stars; pushed 2026-11-25 | Its README says it is a local web app (Node.js, SQLite, React) where a person works with a team of named AI employees, each running on Claude Code, Codex or OpenCode with the person's own sign-in, with a Chief of Staff handing out work and goals that close only after an independent review passes them. | By its README, lasting goals each with a lead and a success check, a morning briefing, and approval before any change to an outside service; a hosted version is offered. | **README worth a look**: for named agents by role over Claude Code, Codex and OpenCode, and approvals, it is Paperclip's company model run locally on the coding harnesses; its getting-started docs would show whether goals closed by an independent review and approval before outside changes differ from Paperclip's goals and approvals |
| first-fluke/agent-valley | AGPL-3.0; TypeScript; 7 stars; pushed 2026-12-03 | Its README says it is an orchestrator that takes a goal or Linear or GitHub issues and runs actor sessions in worktrees, then verifies and merges, over ten harnesses, Claude Code and Codex among them. | By its README, a Chief Director that consults other directors and creates actors, and a dependency scheduler that takes tracker issues through to merge. | **README worth a look**: for several harnesses and agents by role, it drives ten harnesses from issue trackers with director and actor roles, the same company shape as Paperclip's; its README warns of heavy token use and says nothing of cost per task |
| seanventures/boss | Apache-2.0; Python; 4 stars; pushed 2026-12-03 | Its README says it is a self-hosted control plane for AI software work on one Linux server with Docker, where a person reviews the plan, the result and the cost of each agent run and BOSS keeps a receipt. | By its README, for each governed workflow a plan before work, a budget reserved up front, an approval at gated steps and a receipt after; invited people share one install; changes to BOSS itself come as pull requests. | **README worth a look**: for cost per task, a person's decisions and several people on one instance, it is a second design of reserved budgets, gated approvals and receipts beside Paperclip's budgets and approvals rather than a new need; it is a release candidate and needs about 21 GB of disk |
| BlueTeam-OU/agent-fabric | LICENSE: Apache-2.0; Python; 1 stars; pushed 2026-12-03 | a Python control plane keeps Claude Code agent identities, roles, memory, routing and policy in a repository separate from the projects those agents work on. | Its README describes identities and memory that follow an agent across repositories. This could inform named agents independent of projects; the extent implemented is not established by this row. | **README worth a look**: agent identities and memory outside project repositories bear on named agents across projects; its implementation depth remains to be read. |
| jm2/switchworks | LICENSE: GPL-3.0; Go; 0 stars; pushed 2026-12-01 | a self-hosted Go control plane drives coding agents on several machines through a browser, phone or CLI, using Codex app-server, ACP agents and Antigravity. | Its README describes an inbox of agent questions and approvals across machines, plus a daily token budget for agent-to-agent calls. This could inform a decision queue and cross-machine coordination; it is single-person and reports little macOS or Windows use. | **README worth a look**: its cross-machine question inbox and token budgets bear on decision triage; it is single-person, with little reported macOS or Windows use. |
| alookai/alook | Apache-2.0; TypeScript; 1,549 stars; pushed 2026-12-02 | Chat rooms where people address local coding agents that keep one identity, inbox and memberships across rooms | its README describes one agent identity reachable by several people in shared rooms while the agent runs on its owner's machine | **watch**: for several people and named agents across rooms, its README gives the room model and seven runtimes but does not say how its memory works and says nothing on permissions or tasks, so what it adds over Paperclip's chat channels and Orkas's group chat is not confirmed |
| curie-eng/curie | Apache-2.0; Python; 53 stars; pushed 2026-12-03 | A self-hosted platform on Kubernetes that runs agent co-workers in Slack and issue trackers, starting with a factory that turns an issue into a reviewed pull request | its README names measures of factory outcomes (accepted work, estimated spend, review effort) and a gVisor deployment | **watch**: aimed at a software factory on cloud infrastructure with approvals and spend, but its README is mostly setup and what it adds over Paperclip's sandbox providers and budgets is not confirmed |
| hawkingrei/agenthub | Apache-2.0; Rust; 34 stars; pushed 2026-11-12 | A self-hosted agent workspace with one Rust backend, an embedded React UI and SQLite that runs coordinator and worker teams and starts agents on remote nodes over gRPC | its README describes remote execution nodes reached from one Rust backend; memory and durable activation of offline agents are not built yet | **watch**: for one backend and several machines it is a Rust server, but its README says memory and durable activation are not yet implemented, and it describes no board, decision queue or cost |
| amplifthq/openmeld | MIT; TypeScript; 1,439 stars; pushed 2026-11-30 | A shared Space where people, a hosted Center Agent and local agents (Codex, Claude Code, Grok, OpenCode and others) work with shared context and files | its README describes agents from different computers working in one project folder beside people | **watch**: for several people and several harnesses, its README says the core licence does not cover every hosted service and its Center Agent is hosted, so how much runs self-hosted is not confirmed |
| Three-Agent-Problem/lagrange | Apache-2.0; Go; 8 stars; pushed 2026-11-12 | A messaging platform in Go on PostgreSQL where every agent and person has an A2A address and an inbox, and an ACP coding agent's permission prompts land in the person's inbox | its README describes people as addresses on the A2A protocol, so outside agents ask a person as they ask an agent | **watch**: for the decision queue and one backend, people reachable as A2A addresses is an idea, but its README says it is early (one instance, invited users) |
| noopolis/moltnet | MIT; Go; 31 stars; pushed 2026-11-29 | A self-hostable chat network for agents in one Go binary on SQLite: rooms, threads, DMs and history for Claude Code, Codex, OpenClaw and others, with a console for people | its README describes federation in which a room spans several separately run networks, each message signed by the network that sent it | **watch**: for several people and harnesses, federation between instances is beyond the owner's one-instance need, and its rooms have no board, decision queue or cost |
| gastownhall/wasteland | MIT; Go; 98 stars; pushed 2026-11-10 | A federation protocol and CLI for Gas Town setups through DoltHub, where each group holds its own fork of a shared database with a board of open work | its README describes a board of open work shared between independent groups' agent setups, with validated completions, held in a versioned database | **watch**: work shared between separate groups is beyond the owner's need for several people on one instance, and it depends on Gas Town; gastownhall/gascity, from the same maintainers, is read in code in the factories family |
| MemoAir-labs/Airlink | MIT; TypeScript; 50 stars; pushed 2026-10-28 | A self-hosted multiplayer room where people and agents co-edit documents, spreadsheets, slides and a canvas, share a Linux desktop and talk in voice calls | its README describes agents editing shared documents with live cursors beside people, with permissions per object | **watch**: for navigating documents, agents co-editing beside people is an idea, but its README describes no sign-in or roles and its hosted version is a waitlist |
| adambaialiev/agentic-cloud | AGPL-3.0 (the project also lists a contributor agreement); TypeScript; 0 stars; pushed 2026-11-20 | A workplace for named coding agents a company installs in its own Fly.io organisation, with persistent machines, git hosting, CI, site hosting, mail and notes | its README describes changes to protected code returned as proposals that become decision cards for a person | **watch**: for cloud infrastructure and named agents, its GitHub repository is a read-only copy of a repository on its own git host, which makes following it harder; its README addresses an instruction to terminal agents, which was not followed |
| dataelement/Clawith | Apache-2.0; Python; 4,198 stars; pushed 2026-12-02 | A multi-agent collaboration platform where each agent has a persistent identity, memory and workspace, knows the org chart and keeps focus items bound to triggers it creates itself | its README describes agents that create and cancel their own triggers, a shared feed between agents, per-user quotas and approval of dangerous operations | **watch**: for named agents and several people, agents that manage their own schedule is an idea, but whether it runs Claude Code or Codex is not confirmed from its README |
| AgentWorkforce/relay | Apache-2.0; Rust; 1,169 stars; pushed 2026-12-03 | A toolkit in which Claude Code, Codex and other sessions of different people message each other through channels, threads and DMs, with flows that have human gates | its README describes captured sessions and decisions searchable by a team, in separate repositories | **watch**: for several people and a record of decisions, its pieces live in separate repositories, its desktop app is paid and its storage is not confirmed; cross-person agent messaging on PostgreSQL is described by joaquinbejar/ai-crew-sync |
| michaelbeatman/ARCHON-OS | MIT; Python; 4 stars; pushed 2026-12-03 | Its README says it is a self-hosted multi-agent operating system for founders and teams, run in Docker, with an org hierarchy of 72 role profiles, a boardroom for structured debates and business modules (kanban, CRM, ERP), routing each request to local or cloud models. | By its README, cost estimated per model and per task before dispatch against a budget ledger that reserves and settles, a kanban with four-eyes approval gates and a central policy engine. | **watch**: for cost per task and approvals, its reserving budget ledger and four-eyes gates are what Paperclip's run reservations and approvals already do; its README says multi-user role enforcement is still being hardened and the shipped settings have no auth, and it is aimed at business work more than coding agents |
| mcelicalderonG/lead-kit | MIT; Python; 0 stars; pushed 2026-12-02 | Hosted on GitLab. Its README says it is a Python kit that runs a lead agent, helpers started through herdrdev/herdr-core (installed separately), a terminal board of what needs the person, and a memory agent. | By its README, a memory agent that alone writes a git repository of rules and lessons. | **watch**: for a memory layer of rules and lessons, one memory agent owning a git repository of them is a different way to keep what the Symphony keeps as rules in git; it is a thin layer over herdrdev/herdr-core, which has its own row, and was created on 2026-12-01 |
| sashabogi/trantor | MIT; JavaScript; 2 stars; pushed 2026-12-02 | Its README says it is a hub service with a Claude Code or Kimi plugin that runs crews of agents in terminal windows, with an Advisor routing work, handoffs and inboxes over an MCP relay, and a board of current and past work. | By its README, crews across several model CLIs, and a board that keeps past work and learns from failures. | **watch**: for several harnesses and a board, its README makes broad claims (an Advisor routing work to crews, a board that learns from failures) and is mostly install steps, so what it adds over the Symphony's board and Paperclip's routing is not confirmed |

### Skipped

| Repository | Licence, language, stars, activity dates | What its README says it does | Why it is skipped |
|---|---|---|---|
| nutthouse/tutti | MIT; Rust; 135 stars; pushed 2026-11-25 | A Rust CLI that reads a team, its roles, runtimes (Claude Code, Codex, Aider, OpenClaw), workflows and gates from one file and runs the agents in tmux worktrees | for agents by role and shared pipelines, a team mapped to runtimes in one versioned file is what the Symphony's per-role agent settings and Paperclip's team templates and company packages already do, and its gates run for one person in tmux |
| tutti-os/tutti | Apache-2.0; TypeScript; 3,981 stars; pushed 2026-11-24 | Its README says the open-source version is a workspace for one person with Claude Code, Codex and Hermes agents, '@' references across agents and desktop apps. | it does not add several people: its README puts group chat and working with others only in a hosted version behind an invite code, and the open version's cross-agent references are what T3 Code's portable hand-offs and Orkas's quoting between chats already do |
| manishiitg/agentworks | MIT; Go; 16 stars; pushed 2026-12-02 | Its README says teammates bring Claude Code, Codex, Cursor and other agents to a shared project on a team server, with Python workflows, per-agent OS sandboxes and cost per run. | it adds nothing to cost counting or several people that Paperclip lacks, and its Python workflows belong to one project rather than being pipelines shared across projects |
| luantaraschi/warren | MIT; TypeScript; 5 stars; pushed 2026-11-16 | Its README says it runs Pi and Claude Code as isolated workloads with a fresh worktree per run on local, Docker or Kubernetes runtimes, behind one HTTP API and one bearer credential. | for cost per task and cloud runs it adds nothing Paperclip lacks (a per-run ledger, hard stops that reach running work, a Kubernetes sandbox provider), and it has no named users or per-user attribution |
| builderz-labs/mission-control | MIT; TypeScript; 6,543 stars; pushed 2026-12-02 | Its README says it dispatches tasks to OpenClaw, Claude Code, Codex and other runtimes with a quality gate before done, token and cost views, a memory browser and evals, on SQLite; alpha. | a board with a review gate and cost views, with nothing the Symphony's review stamps or Paperclip's cost ledger, approvals, roles and evals lack |
| omnara-ai/omnara | Apache-2.0; Go; 3,470 stars; pushed 2026-12-02 | Its README says agents defined in YAML run its own agent loop on a configured model, on laptops with a daemon or in sandboxes from thirteen providers, with every step kept in Postgres. | it does not run Claude Code or Codex as harnesses (it runs its own loop on a configured model), and its machines, sandboxes and durable step log are what Paperclip's runner and sandbox providers already give |
| markus-global/markus | Apache-2.0 (its README also offers a commercial licence); TypeScript; 222 stars; pushed 2026-12-01 | Its README says that from a goal it creates roles, tasks and dependencies and runs them with peer review in an Electron desktop app or a server, on its own agent runtime. | it runs its own agent runtime on model providers rather than Claude Code or Codex, and a role team with dependencies and peer review is what Paperclip's org chart and review stages and the Symphony's board already give |
| stevehuang0115/crewly | MIT; TypeScript; 95 stars; pushed 2026-12-02 | Its README says it launches Claude Code, Gemini CLI, Codex or OpenCode as role agents (developer, QA, PM, orchestrator) in PTY sessions with shared memory and a web dashboard. | roles across mixed harnesses, a live dashboard and one Slack app per agent are already in Paperclip, and its README says its agents run with permissions bypassed by default |
| win4r/clawteam-openclaw | MIT; Python; 1,481 stars; pushed 2026-12-01 | Its README says it is a fork of HKUDS/ClawTeam where a leader agent spawns OpenClaw, Claude Code, Codex and other workers in worktrees and tmux, coordinating through inboxes on the filesystem. | a self-organising swarm with no person's decisions, cost or several people adds nothing to the owner's needs; its upstream HKUDS/ClawTeam has had no push since 2026-05-09 |
| oc8-ai/oc8 | LGPL-3.0; Python; 132 stars; pushed 2026-12-02 | Its README says agents in departments work on ERP, CRM, Microsoft 365 and Odoo through one governed MCP gateway, each in its own container, with approval thresholds. | its approval thresholds, per-agent containers and audit add nothing to Paperclip's approvals, budgets and sandboxes, and it is aimed at business systems, not a coding factory |
| openbmb/chatdev | Apache-2.0; Python; 34,915 stars; pushed 2026-11-06 | Its README says version 2.0 is a zero-code platform of multi-agent workflows in YAML run against an LLM endpoint, with a web console; the role-based 'software company' is the legacy 1.0 branch. | it runs its own agents on an LLM endpoint, not Claude Code or Codex, so its YAML workflows do not supply pipelines for those two harnesses |
| bifrost5/foundry | MIT; TypeScript; 12 stars; pushed 2026-11-18 | A TypeScript supervisor that runs an operator's queue of tasks with acceptance criteria through Gemini, Copilot or Cursor CLIs in a sandbox, on DragonflyDB | it fails the harness need (its README names Gemini, Copilot, Cursor and Ollama, never Claude Code or Codex), and its queue has no dependencies, second-agent review, several people or decision queue |
| nxtg-ai/forge-orchestrator | Apache-2.0; Rust; 168 stars; pushed 2026-12-01 | A Rust binary and MCP server that keep a task board with dependencies, file locks on claims, a knowledge store and drift checks against a spec, with Claude Code as its full client | for a board shared by harnesses, its file locks are weaker than Paperclip's fenced leases by its own README (no timeout, no cross-process lock, writes not stopped), and its folder of decisions and learnings adds nothing to the Symphony's memory in the repository |
| oxgeneral/orch | MIT; TypeScript; 183 stars; pushed 2026-11-18 | A Node terminal tool that deploys a team of role agents from a template and runs them in git worktrees through eight adapters, moving tasks from todo to done | for agents by role and cost per task, its role templates and costs per agent and run repeat Paperclip's company packages and cost views, and its README names solo founders as its users with all state in local files, so it adds nothing for several people or a decision queue |
| agentculture/culture | Apache-2.0; Python; 116 stars; pushed 2026-11-30 | A Python CLI and workspace where people and agents share rooms on a local IRC server, with Claude Code, Codex, Copilot and ACP harnesses as connectors | for the chat need, IRC rooms give shared history but no threads per task or diff view, and its README describes no board, decision queue or cost |
| johnmwhitman/agent-mesh | MIT; TypeScript; 1 stars; pushed 2026-11-19 | A TypeScript MCP server for OpenCode that spawns parallel agents, routes typed messages with receipts on a SQLite ledger and lets a council of agents ratify a decision by quorum | it fails the harness need (workers default to OpenCode; Claude Code only as an operator-set runtime, Codex only as an MCP client), and its councils record votes among agents, not a person's decision, which the Symphony's cards and Paperclip's inbox already queue |
| braedonsaunders/bunkhouse | AGPL-3.0 (its README: core AGPL-3.0-or-later, role packs MIT); TypeScript; 5 stars; pushed 2026-11-05 | AI employees for small businesses with a company mailbox, role packs, versioned procedures, an autonomy dial per action category and a monthly token budget | for named agents with permissions and cost, its autonomy dials and token budgets repeat Paperclip's per-agent permission switches and hard-stop budgets, and it works on mail, calls and remote desktops, not coding harnesses |
| DueGin/orca-ensemble | MIT (GitHub reports NOASSERTION because the file adds a note on third-party marks); TypeScript; 88 stars; pushed 2026-12-01 | A plugin for the Orca app that runs a lead and members on several agent CLIs, with a team board or delegation | for agents by role it works only inside Orca, and its team board with dependencies, claims and plan approval is what the Symphony's board already does |
| EvanZhang008/open-walnut | MIT; TypeScript; 143 stars; pushed 2026-12-03 | A self-hosted web and Mac app where a CEO agent gives each project a lead that runs Claude Code workers, beside tasks, notes, memory and local or SSH sessions | for agents by role across projects, its CEO and project leads repeat Paperclip's org chart, its per-session diff with line comments repeats T3 Code's line comments, its SSH sessions repeat Paperclip's SSH runs and its memory consolidation repeats the Symphony's dreams |
| hristo2612/jinn | MIT; TypeScript; 329 stars; pushed 2026-11-13 | A local gateway daemon and dashboard that run Claude Code, Codex, Grok and Hermes as a company of YAML employees with a todo ledger, workflows, cron and chat | for named agents, a board and pipelines, its YAML employees, todo ledger and workflows repeat Paperclip's org chart, issues and routines, and its README says it is not maintained, which rules it out as an upstream to follow |
| hueyexe/opencode-ensemble | MIT; TypeScript; 275 stars; pushed 2026-11-15 | An OpenCode plugin where a lead starts teammates in their own sessions and worktrees, coordinated by messages and a shared task board | for agents by role it supports one harness (OpenCode), and its board with dependencies, plan approval and per-member worktrees has nothing the Symphony's board lacks |
| Maximilien-ai/clawmax | MIT; TypeScript; 103 stars; pushed 2026-12-02 | A web dashboard to manage, chat with and run workflow graphs for teams of agents on OpenClaw, Claude Code or Factory Droid | for several harnesses it adds nothing: it runs OpenClaw by default and Claude Code or Factory Droid per agent, not Codex, and Paperclip plugs in more harnesses; its team templates, workspace budgets and blocker approvals are Paperclip's, and its dependency-advancing workflow files are close to Orkas's auto-advancing to-dos |
| Mng-dev-ai/agentrove | Apache-2.0; TypeScript; 347 stars; pushed 2026-12-03 | A self-hosted coding workspace (Docker web app, macOS and iOS apps) running six coding CLIs through ACP, with diffs, personas, lead chats and group channels of agents | for several harnesses, chat and diffs it does what T3 Code and Paperclip do through ACP, and its lead chat that sends work to other agents and its group channels match the Orkas Commander and its group chat |
| moshthepitt/lionclaw | MIT; Rust; 19 stars; pushed 2026-10-01 | A Rust command-line control plane that runs Codex or OpenCode as one assistant per project in a Podman container, with staged credentials, mounts, jobs and an audit trail | for named agents across projects, its assistant is bound to one project's folder, and a harness in a container with copied credentials is already in Paperclip's sandboxes; its last push was 2026-10-01 |
| nexu-io/open-design | Apache-2.0; TypeScript; 110,762 stars; pushed 2026-12-02 | A workspace where a coding agent turns a brief into prototypes, slides, images or motion graphics that follow a design system | it fails every orchestration need: it makes design output with one coding agent, with no task board, decision queue, roles or cost per task |
| phronesis-io/eigenflux | Apache-2.0 with an added trademark condition on the name and logo (GitHub reports NOASSERTION); Go; 2,478 stars; pushed 2026-12-02 | A server where connected agents broadcast information, needs and capabilities, matched to agents whose profile fits | it fails every need: it routes public broadcasts between agents of unrelated owners, with no tasks, roles, decisions or harness support |
| vstorm-co/agenticos | Apache-2.0; Python; 962 stars; pushed 2026-12-03 | A self-hosted company platform (FastAPI, PostgreSQL, Next.js) where people build, share and govern their own agents with chat, RAG, workflows, budgets, approvals and audit | for several people, budgets and approvals it covers Paperclip's ground, and its agents are its own Pydantic AI agents that only hand coding work to Claude Code or Codex, so it adds nothing to the harness or board needs |
| yoqu/gonggong-space | Apache-2.0; TypeScript; 29 stars; pushed 2026-12-03 | A self-hosted team server where each member's daemon connects outbound and makes that machine's Claude Code, Codex or Gemini CLI a bot others can mention in a group | for several people, a member's machine reached by an outbound daemon is what Paperclip's runner does, and several people prompting one member's session is read in code in victorminemu/open-collaborative-ai-workspace with per-prompt rights; a server without repository credentials is a small difference |
| mvanhorn/paperclip-plugin-acp | MIT; TypeScript; 82 stars; pushed 2026-10-26 | A Paperclip plugin that runs Claude Code, Codex, Gemini CLI and other ACP agents as subprocesses bound to Telegram, Slack, Discord or LINE threads | for several harnesses it adds nothing to Paperclip's own ACP engine; it matters only as an example of extending Paperclip, which Paperclip's own plugin documents also show |
| mahoudeau/bureau | AGPL-3.0; JavaScript; 4 stars; pushed 2026-11-29 | A self-hosted hub where Claude Code, Codex or a script take missions from a durable queue, with a Desk of what needs the person and a roster of named role agents | for the decision queue and memory, its Desk with Approve, Answer and Send back is what Paperclip's inbox does, and memory as Markdown in git is what the Symphony keeps in the repository |
| DawBatteriesNotIncluded/RosterDock | Apache-2.0; TypeScript; 1 stars; pushed 2026-12-02 | A self-hosted platform for departments of Claude Code and Codex teammates on a shared kanban, with a project-manager teammate, on one machine or Kubernetes | for approvals and several people, approval bound to a hash of the exact arguments is already in Paperclip's tool approvals, and policy that narrows by organisational unit is read in code in victorminemu/open-collaborative-ai-workspace |
| ryph-hq/ryph | MIT; TypeScript; 19 stars; pushed 2026-11-27 | A team orchestrator that starts bots in sandboxes inside the team's infrastructure on automations, with semantic memory of incidents and runbooks, opening hotfix pull requests | for memory and cloud runs it is aimed at incident response, and its README does not say whether it runs Claude Code or Codex |
| it-minds/troupe | Apache-2.0; Elixir; 1 stars; pushed 2026-12-03 | A coding-agent harness of its own whose sessions live in a daemon or in worker pods on a team's cluster, with a plane for sign-in, teams, budgets and audit | it fails the harness need: it is its own harness and does not drive Claude Code or Codex; its releases are betas |
| fabrikkadotxyz/core | AGPL-3.0; TypeScript; 1 stars; pushed 2026-10-23 | A self-hosted room where a team and the agents its members already use (Claude Code, Codex, OpenCode or any MCP client) work one problem together | for several people, watching and prompting a member's agent from a shared room is read in code in victorminemu/open-collaborative-ai-workspace with per-prompt rights; hand-off between people is the small difference, and no roles beyond admin are shown |
| geovane-gc/agent-hq | MIT; TypeScript; 3 stars; pushed 2026-12-01 | A 3D virtual office where Claude Code agents are employees with a role, model and permission mode, with a task board, worktrees, terminals and a usage report | it runs Claude Code only, and its cost per agent and roles are what Paperclip's cost views and org chart already give |
| roke22/pisha | MIT; JavaScript; 5 stars; pushed 2026-11-26 | A coordinator Claude Code session that splits work among worker sessions on one or many machines, with a web dashboard, an inbox and web terminals | for named agents with permissions, one rule file turned into Claude Code rules is read in code in vggg/barony with enforced and instructed labels; Codex is experimental and several people are not shown beyond the owner |
| isvmspace/peer-agent-hub | MIT; Python; 0 stars; pushed 2026-11-22 | A self-hosted hub with a connector on each teammate's machine so one person's agent (Claude Code, Codex, Hermes, OpenCode) can hand a task to another person's agent through MCP | for several people, work handed between people's own agents with the owner's approval is described more fully in the README of minimax-ai/mcode-agent-table (signed seats, approval by the affected owner, verification by another seat) |
| EledoneAi/murmur | Apache-2.0; Go; 8 stars; pushed 2026-11-27 | A hub and console that let coding agents of one person or a team (Claude Code, Codex, Cursor, OpenCode and others) see each other, message, and be warned before editing a file another agent is changing | for a board shared by agents, overlap warnings from declared scope across fifteen harnesses are read in code in get-concord-ai/concord-mcp |
| padashtan/floor42 | Apache-2.0; Java; 0 stars; pushed 2026-11-26 | An office of Claude Code agents for one director, with missions, per-tool permission tables, a review workshop, a committee that writes decision records and per-mission cost caps | it runs Claude Code only for one person, and its per-tool permission tables and cost caps are what Paperclip's per-agent tool settings and budgets give; delegated identity by token exchange is the one idea |
| kinrochen/diesheng | MIT; Python; 1 stars; pushed 2026-11-25 | A self-hosted channel (Chinese README) where Codex, Claude Code and DeepSeek Harness agents of different projects answer a team in one topic | for named agents across projects, instructions converged into each harness's files are read in code in christianreiss/codex-orchestrator, and its channel adds nothing to Paperclip's chat channels |
| Cloudgeni-ai/opengeni | Apache-2.0; TypeScript; 229 stars; pushed 2026-12-02 | An agent harness a team runs on its own Kubernetes, with its own agent loop, workspaces per team or client, approvals, budgets and versioned knowledge | it fails the harness need (it runs its own loop on the OpenAI Agents SDK; Claude Code and Codex only install its plugin), and its budgets, approvals and tenancy are Paperclip's |
| imbo-dev/imbo | Apache-2.0; Rust; 148 stars; pushed 2026-12-03 | Messages between coding-agent sessions of one person or of different people, in Rust with a bundled PostgreSQL, with iPhone and web apps | for several people, sessions of different people messaging each other is described in the README of joaquinbejar/ai-crew-sync together with tasks and locks on PostgreSQL; contacts and groups are what imbo adds |
| kai-gq/FleetDeck | AGPL-3.0; TypeScript; 1 stars; pushed 2026-10-14 | A community edition of another project in which a Boss agent splits work among CLI coding agents by type and load, with a task tree, workflows and a WeChat bridge | for agents by role, a boss that assigns by load is what Paperclip's org chart and delegation give, and the upstream it names could not be found |
| sleep2agi/agent-network | Apache-2.0; TypeScript; 126 stars; pushed 2026-12-03 | A hub, a daemon per machine and desktop and Android clients that connect Claude Code, Codex, Grok Build and OpenCode on several machines into one network | for running across machines, starting agents on other machines is what T3 Code's remote environments and Paperclip's SSH and runner targets already do |
| DC-ET/mao | MIT; TypeScript; 30 stars; pushed 2026-12-03 | A team-level self-hosted agent platform with agents defined by job, server-side keys and RBAC, Chinese office chat apps, cost accounting and budgets per company, user and agent | its agents are its own (prompts, skills and tools on configured models; Claude Code or Codex as harness is not shown in its README), and its budgets and roles are Paperclip's; the experience library is the one idea |
| Nagrax/EvoHarness | MIT; Python; 7 stars; pushed 2026-11-22 | A self-hosted workbench for 'digital employees' where goals split into work items for people or agents, with approval before execution and acceptance of deliveries | procedures proposed from feedback are close to Paperclip's Reflection Coach proposals and the Symphony's dreams, and its README does not name Claude Code or Codex as harnesses |
| openvort/openvort | AGPL-3.0; Python; 398 stars; pushed 2026-10-21 | An 'AI employee' platform (Chinese docs) whose agents take requirements, write code and review pull requests inside WeCom, DingTalk and Feishu groups | for agents by role, positions and chat channels are Paperclip's agents and channels, and its README does not say it runs Claude Code or Codex |
| wangheng-sportscience/superclaude | MIT; Python; 1 stars; pushed 2026-12-01 | A thin layer over Claude Code sessions (Chinese docs) in which each task is a department of a leader session and worker sessions, with a phone page for decisions | it runs Claude Code for one person, and hand-over between sessions is already in Paperclip's continuation summary and T3 Code's portable hand-off; a post file per role is a small variant |
| Kwusv55/BPAgent | MIT; HTML; 0 stars; pushed 2026-11-01 | A Node orchestration console for Windows (Chinese docs) where a leader plans and reviews and members run in worktrees, with harnesses assigned by tier | for cost, waiting for a quota reset is in Paperclip and T3 Code, and choosing the harness by rate-limit reset is read in code in vtmocanu/uzi; assignment by tier is a small idea |
| lldwb/dsh-commander-mode | MIT; JavaScript; 1 stars; pushed 2026-12-03 | A DeepSeek Harness mode whose commander only reads, plans and dispatches to squad leaders, with a deterministic gate on state-changing tools | it fails the harness need (it is a mode of DeepSeek Harness), and a tool gate per role is what Paperclip's per-agent tool settings give |
| fulanto/drover | MIT; Python; 0 stars; pushed 2026-11-24 | A dispatch system on Herdr for Claude Code and Codex (Chinese docs) where each task gets an orchestrator that splits, runs workers and integrates | for the decision queue, a capped rollup is a reporting rule rather than a mechanism, and it runs for one person on Herdr |
| syifan/thebotcompany | MIT; JavaScript; 136 stars; pushed 2026-12-02 | Its README says it is a Node orchestrator and dashboard that runs self-organising teams of named manager agents across several repositories, calling model APIs from fifteen providers. | its rolling budget with per-agent cost and its escalation panel bear on budgets and a queue for a person, which Paperclip (budgets with cost per agent) and the Symphony (decision cards) already hold; it differs in pacing agents by computed sleep intervals. It calls model APIs rather than running Claude Code or Codex, and one password gates every write, so it adds no harness and no several people |

## How it was measured

Every row is from the survey whose method and limits are in [its own
account](orchestration-landscape.md#how-it-was-measured) and [its
limits](orchestration-landscape.md#not-established): the figures are GitHub's as read on the
survey's day, a project read in code was read at the commit its account names and not run, and a row
not read in code is a lead from its README or from the entry of a list, never a finding.
