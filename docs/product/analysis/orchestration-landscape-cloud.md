# Open-source orchestration projects: cloud runtimes, sandboxes and cost counting

One family in [the survey of open-source orchestration projects](orchestration-landscape.md): 208
projects, 18 of them read in code. Each has its licence, its figures on GitHub, what it does, what
it would add to the four systems already compared (the Symphony, T3 Code, Orkas and Paperclip) and a
verdict, and each project read in code has an account of what its code shows.

The infrastructure underneath agent work: a place to run each harness, the network and credentials
it can use, and a way to count its model calls. Sandbox platforms host processes; execution
controllers dispatch jobs; gateways meter routed requests; log readers total what harnesses leave
behind. None of those units automatically becomes a task on the owner's board.

**Where the four sit.** In the frozen inventories, Paperclip is nearest: host, SSH and nine
sandbox-provider targets, Kubernetes egress rules, an opt-in local allowlist proxy, and per-run
usage linked to tasks with budget reservations and hard stops. Its hosted-trial inference proxy
keeps one provider key out of the run; that is narrower than a general egress vault. T3 Code reaches
linked machines and reads eight harnesses' histories into a usage dashboard using a BerriAI/litellm
price table. The Symphony launches agents in local worktrees and estimates list-price cost per task,
role and round from Claude Code and Pi; Codex work remains outside that transcript count. Orkas runs
locally, confines shell commands on macOS and shows plan allowances. A remote machine, a sandbox, a
token report and a bill are distinct findings; each surveyed layer must be joined to the chosen
backend and its task identities.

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

The 18 projects of this family that were cloned and read, not run, each at the commit its account
names. A second reader checked every reading against the code, and it was revised.

| Repository | Licence, language, stars, activity dates | What it does | What it would add | Verdict |
|---|---|---|---|---|
| coder/coder | AGPL-3.0 outside enterprise/, which is under a source-available enterprise licence; Go; 17,529 stars; pushed 2026-12-02 | A self-hosted control plane for cloud development workspaces defined in Terraform (VMs, Kubernetes pods, Docker), with its own agent loop in the server and a model-API gateway. | Cost metered at a gateway every harness points at, with a budget check before forwarding (its harness-facing routes need the enterprise licence), and a written state machine for runs across server replicas. | **read for ideas** |
| google/ax | Apache-2.0; Go; 15,018 stars; pushed 2026-12-02 | A Go control plane over Agent Substrate that runs agent containers as tasks on Kubernetes from YAML Workspace and Task resources; its API is alpha. | A per-task rule that swaps a placeholder credential for a secret at the egress gateway, and a workspace snapshot built once that tasks start from; each a more general form of something Paperclip partly has. | **read for ideas** |
| opensandbox-group/OpenSandbox | Apache-2.0; Go; 18,114 stars; pushed 2026-12-02 | A sandbox platform with one lifecycle API over Docker and Kubernetes, a daemon in each sandbox and an egress sidecar; it runs no harness itself. | A general credential vault at the egress (any secret bound by host and path, fake values in the sandbox), off unless the server and each create turn it on. | **read for ideas** |
| kubernetes-sigs/agent-sandbox | Apache-2.0; Go; 4,803 stars; pushed 2026-12-02 | A Kubernetes API and controller for one stateful pod per agent, with templates, warm pools and claims at v1beta1. | A warm pool that a claim adopts, a vendor-neutral process and file API inside the sandbox, and the resource version Paperclip's Kubernetes plugin would have to move to. | **read for ideas** |
| langfuse/langfuse | MIT outside the ee folders, which are under the Langfuse Enterprise License (GitHub reports NOASSERTION); TypeScript; 38,126 stars; pushed 2026-12-02 | A self-hosted tracing, evaluation and cost platform with a Rust AI gateway, on PostgreSQL, ClickHouse, Redis and S3-compatible storage. | Harness session and turn ids read at a model relay for API-key traffic, and price tiers with conditions; as a cost backend it would add four stores. | **read for ideas** |
| ccusage/ccusage | MIT; Rust; 19,706 stars; pushed 2026-12-02 | A local Rust command-line tool that reads the usage logs of 20 harnesses and reports tokens and cost by day, session, model or harness. | Adapter READMEs that specify each log format's double-counting traps, a models.dev price fallback and readers for 14 harnesses none of the four reads. | **read for ideas** |
| runkora/kora | Apache-2.0; Go; 105 stars; pushed 2026-12-02 | A control plane that runs Claude Code, Codex and OpenCode as governed Kubernetes workloads, with named agents, triggers, policy and gateways. | An egress proxy that classifies GitHub requests into actions before injecting a credential, budgets per person and per role at a model gateway, and graders on finished runs. | **read for ideas** |
| davidondrej/cloudroom | Apache-2.0; TypeScript; 2,118 stars; pushed 2026-12-02 | A Rust service that runs about a dozen harness CLIs as child processes on a Linux host, with an Electron desktop app (chat threads, diff view, plugins) over it; team features use a closed hosted website. | A lesson record and prompts for an overseer trained by a person's corrections (off by default, stored only on the hosted site), and teleport of a live harness session between a laptop and the cloud. | **read for ideas** |
| kelos-dev/kelos | Apache-2.0; Go; 362 stars; pushed 2026-12-02 | A Go Kubernetes operator that runs Claude Code, Codex, Gemini, Cursor and OpenCode as Tasks (unattended Jobs) and three of them as steerable Sessions, with spawners, pipelines, agent configurations and budgets as resources. | Layering of several agent configurations by a fixed merge rule, budgets scoped by label selector with token caps (counting completed Tasks only), idle suspend per session and matrix pipeline stages. | **read for ideas** |
| unitaryai/osmia | Apache-2.0 (its LICENCE file; GitHub reports no licence id); Go; 17 stars; pushed 2026-11-30 | A Go controller that turns tickets into one Kubernetes Job per task running Claude Code, Codex, Aider, OpenCode or Cline unattended, ending in a pull request, with approval gates sent to Slack. | A cost forecast from the five most similar past tasks that refuses a task over its cap, and a failure diagnosis that rewrites the retry prompt; both off by default, and the forecast learns from Claude Code runs only. | **read for ideas** |
| BerriAI/litellm | MIT outside litellm/enterprise/, which is under the BerriAI Enterprise licence (GitHub reports NOASSERTION); Python; 64,366 stars; pushed 2026-12-03 | A model gateway and SDK (Python on PostgreSQL, a Rust workspace for forwarding and cost) with virtual keys, teams, tags, budgets and spend logs, and an agent SDK that runs Claude Code, Codex, OpenCode and Pi unattended. | Each model call attributed by the harness's own session header and refused once a key, tag, session or AI-tool budget is spent; it sees only traffic sent through it, and some spend features need its enterprise licence. | **read for ideas** |
| MiniMax-AI/OpenAgentCore | MIT; Go; 357 stars; pushed 2026-12-02 | A pre-release Go execution backend on its own PostgreSQL database that serves most of the OpenAI Agents API in front of Codex, Claude Code and MiniMax Code, running them in micro-VMs. | A vendor agent API in front of several harnesses with every difference written down, and micro-VM memory checkpoints restored on another node; one active server, API keys only, no person-facing approvals. | **read for ideas** |
| open-inspect/background-agents | MIT; TypeScript; 3,533 stars; pushed 2026-12-02 | A TypeScript control plane (Cloudflare Workers with a Durable Object per session, or one Node process with SQLite) that runs Claude Code, Codex and OpenCode unattended in cloud sandboxes from seven providers, with teams and roles. | The prompt's author as git author of each turn's commits, separate prompt and stop permissions in a shared session, agent memory written as typed proposals a person accepts, and a dollar limit per session. | **read for ideas** |
| tiny-systems/tiny | MIT (five files keep a kubebuilder Apache-2.0 header); Go; 20 stars; pushed 2026-12-03 | A Go CLI and Kubernetes runtime with no operator or database that runs Claude Code, Codex or Gemini CLI in tmux in one pod per session, with Session and Question resources. | Push rights kept out of the pod by a git-bundle outbox and a courier, a gate whose act the answering person's own client performs, and an opt-in Claude gateway that leaves only a placeholder in the pod. | **read for ideas** |
| ENTERPILOT/GoModel | MIT (a paid build is sold separately and is not in the repository); Go; 1,430 stars; pushed 2026-12-02 | A Go AI gateway in one binary over 41 provider packages counted in its code, with an embedded dashboard, on SQLite, PostgreSQL or MongoDB, with usage by label and session and budgets on by default. | A task slug as a label on each model call, read back by label, and a budget per label that refuses the call; its budget check fails closed and each person's own subscription login is not metered. | **read for ideas** |
| kittors/CliRelay | MIT (copyright shared with the upstream CLIProxyAPI it forks); Go; 1,072 stars; pushed 2026-12-03 | A Go model gateway forked from CLIProxyAPI, on PostgreSQL with Redis optional, that pools subscription logins and keys behind revocable client keys; it updates itself by default. | Refusal at each model call per revocable key on requests, tokens and dollars with in-flight reservations, subscription traffic included, and a mapping of OpenAI-family usage fields; pooling logins carries provider-terms risk. | **read for ideas** |
| tigerless-labs/cost-xray | MIT; Python; 5,441 stars; pushed 2026-11-12 | A Python tool for one person that captures model requests through mitmproxy and splits each request's tokens and dollars by source (system prompt, each tool schema, skills, messages, thinking). | Cost per source cut at the cache boundary, with exact tool-schema sizes from count_tokens when a Claude login is present; the system prompt's share is a scaled estimate. | **read for ideas** |
| smartcomputer-ai/lightspeed | Apache-2.0; Rust; 280 stars; pushed 2026-12-01 | A Rust server that runs agent sessions as Temporal workflows on PostgreSQL, with a second TypeScript server and database for sign-in and organizations and a React client; Codex, Claude (through claude-agent-acp) and OpenCode run over ACP on an attached machine, beside its own loop over model APIs. | Graded pause, stop and close of provider VMs by the machine daemon's idle reading with wake on the next connection; self-registration of a standing machine by a key, a separate mode it cannot power; retiring an idle ACP agent sooner when it can reload its conversation. Temporal is required, and ACP sessions record no tokens. | **read for ideas** |

### coder/coder — read for ideas

Read at `3759e2b9` (2026-12-02), 601 commits in the four weeks before. Licence: AGPL-3.0 outside
enterprise/, which is under a source-available enterprise licence. The routes harnesses call on its
AI gateway, the gateway's proxy daemon and the group budget endpoints are in enterprise/.

**What it is.** A self-hosted control plane for cloud development workspaces described in Terraform
(VMs, Kubernetes pods, Docker), reached over a WireGuard network; a Go server on PostgreSQL and a
React client. It now also runs its own coding agent inside the server ('Coder Agents'). Registry
modules that run Claude Code, Codex and OpenCode in workspaces live in a separate repository, and
its earlier Tasks feature was removed. About 706,000 lines.

**What it adds that none of the four has:**

- A model-API gateway between any harness and its provider: it identifies the client, records each
  request's tokens and priced cost against user, session and workspace, and checks budgets before
  forwarding, without parsing any harness's output (aibridge/recorder,
  coderd/database/queries/aibridge.sql). The harness-facing routes need the enterprise licence.
- A written state machine for agent runs owned by several server replicas, with heartbeats and queue
  and steer lanes (coderd/x/chatd/ARCHITECTURE.md).
- Memory delivered as an appended message rather than in the system prompt, so writes by other chats
  do not invalidate the prompt cache (coderd/x/chatd/memory.go).
- An MCP server that lets Claude Code or Codex start and steer the server's agent runs
  (codersdk/toolsdk/toolsdk.go).

**Nearest in the four:**

- Symphony: Worktrees on one machine; cost estimated from token counts at list prices; people and
  OAuth sign-in.
- T3 Code: Remote hosts reached through a relay; a diff view with inline comments.
- Orkas: A local desktop; memory tiers; queue and steer for one user.
- Paperclip: Sandbox providers including Kubernetes; budgets with a hard stop from harness output;
  queue and steer lanes; runs checkpointed in PostgreSQL.

**What taking it would mean.** Ideas: Go with a 121-table schema, features removed between minor
versions (Tasks, then its native cost tracking), and the AI governance parts behind a licence key.
It has no board, decisions, named agents or documents. It was read because it runs work for several
people on their own cloud. In this family langfuse/langfuse, runkora/kora, BerriAI/litellm,
ENTERPILOT/GoModel and kittors/CliRelay also meter cost at a model gateway (see their sections).

**Verdict: read for ideas.**

### google/ax — read for ideas

Read at `50bc1d4` (2026-12-01), about 132 commits in the four weeks before. Licence: Apache-2.0.

**What it is.** A Go control plane (a gRPC server on PostgreSQL, a kubectl-like CLI, and a runner
that is PID 1 in each task container) over Agent Substrate, which does the sandboxing, snapshots and
egress on Kubernetes. YAML Workspace and Task resources declare the image, the git setup, files such
as AGENTS.md, and the goal. About 19,000 lines; the README warns of breaking changes and the API is
v1alpha1.

**What it adds beyond the four (each a more general form of something Paperclip partly has):**

- A per-task rule that swaps a placeholder header for a cluster secret at the egress gateway, for
  allowed hosts only, so the agent never holds the key (pkg/apis/v1alpha1/gateway.proto,
  docs/manifests.md).
- A workspace snapshot built once from the declarative Workspace, under locks, that many tasks start
  from (internal/controller/workspace.go).
- A small launcher contract for agent images: goal, config and mcp.json files named by environment
  variables, a session id, an output file and a done marker (runner/launcher.go, docs/runner.md); it
  lives in code comments and is still changing.

**Nearest in the four:**

- Symphony: Worktrees on the local machine, no containers.
- T3 Code: Remote machines over SSH, no per-task sandbox; secret references whose values reach the
  process.
- Orkas: A local shell sandbox.
- Paperclip: Sandbox providers with leases and egress allow rules; a key-holding proxy for hosted
  trials; a sandbox template captured by hand.

**What taking it would mean.** Its runner and launcher contract could be adopted so one agent image
runs under both. The mechanisms themselves are in agent-substrate/substrate, which was not read in
code (it is a row of this family, from its README). In this family opensandbox-group/OpenSandbox (a
credential vault at the egress), runkora/kora (an egress proxy that classifies requests) and
tiny-systems/tiny (an opt-in model gateway that leaves a placeholder in the pod) were read for the
same idea. It needs Kubernetes, has no harness support and no completion signal (a task stays
Running), and has no board, people, cost or memory.

**Verdict: read for ideas.** Both ideas refine forms Paperclip partly has.

### opensandbox-group/OpenSandbox — read for ideas

Read at `6d492ae3` (2026-12-02); 1,375 commits in the four weeks before, merged branches included
(263 on main's first-parent line). Licence: Apache-2.0; its charter places the trademarks with LF
Projects under the Agentic AI Foundation.

**What it is.** A sandbox platform, not an orchestrator. A Python lifecycle server creates, pauses,
resumes, snapshots and deletes sandboxes on Docker, on Kubernetes (its own controller with
BatchSandbox, Pool and SandboxSnapshot resources) or on an outside Firecracker platform kept in
another repository. A Go daemon in each sandbox serves commands, shell sessions, files and metrics;
an egress sidecar enforces outbound policy. Four OpenAPI specifications, SDKs in five languages
(none in Rust), a CLI and an MCP server. About 291,000 source lines. It runs no harness itself: its
examples install Claude Code, Codex and others and run them headless.

**What it adds that none of the four has:**

- A general credential vault at the egress: real secrets live in the sidecar, the sandbox holds fake
  values, and outbound HTTPS gets the credential by a binding on host, port, method and path, or by
  a placeholder replaced in the request; vault lookup failures fail closed
  (components/egress/pkg/credentialvault/, components/egress/mitmscripts/system.py,
  docs/guides/credential-vault.md).
- Off by default: the server must run egress mode `dns+nft` (the default is `dns`), each create must
  carry a network policy and turn the proxy on, and the sidecar needs Linux nftables. A sandbox
  created without a policy has no outbound limit. In the sidecar profile the vault is held in memory
  and lost on a Kubernetes pause or a sidecar restart. Credentials are redacted from response
  headers, not bodies. Resolvers reached over https have no caller authentication yet.

**Nearest in the four:**

- Symphony: local worktrees, no remote target; launched agents get the person's environment.
- T3 Code: remote computers joined through T3 Connect; no sandbox.
- Orkas: macOS sandbox-exec for shell commands and a command risk check.
- Paperclip: execution targets on the host, over SSH or through nine sandbox provider plugins
  (OpenSandbox is not among them); a Cilium egress policy on Kubernetes and an opt-in allowlist
  proxy for local Claude and Codex runs; secrets bound per agent; the hosted-trial key proxy.

**What taking it would mean.** A service to call over HTTP, not code to lift: Python and Go,
Linux-only egress, sandbox state in Docker labels, JSON files and Kubernetes resources rather than
one database, and a fast pace. No guide covers a Claude or Codex subscription login inside a
sandbox. The vault design can be taken as an idea for any remote runner.

**Verdict: read for ideas.** One idea, the general credential vault. Remote targets and outbound
policy per run are already in Paperclip, and the vault is opt-in.

### kubernetes-sigs/agent-sandbox — read for ideas

Read at `6e91e34` (2026-12-02), 148 commits in the four weeks before. Licence: Apache-2.0. A
Kubernetes SIG Apps project.

**What it is.** A Kubernetes API and controller for one long-lived, stateful pod with a stable
identity, aimed at agent runtimes. Four resources at v1beta1: Sandbox, and as an opt-in extension
SandboxTemplate, SandboxWarmPool and SandboxClaim. An optional router reaches a sandbox pod by
header; an optional daemon in the pod, sandboxd, serves process, file and directory-watch calls.
SDKs in Go, Python and TypeScript. About 61,000 lines of non-test, non-generated source. It runs no
harness: an example runs Claude Code headless with `claude -p` and resumes it by session id, with
its home folder and the workspace on volumes; Codex appears only through an OpenAI managed-agents
bridge.

**What it adds that none of the four has:**

- A warm pool that a claim adopts: a SandboxWarmPool keeps sandboxes ready from a template, and a
  SandboxClaim takes one instead of starting a pod
  (extensions/controllers/sandboxwarmpool_controller.go). A claim that brings its own environment
  variables or volumes starts cold. No published latency figure was found, so the speed is
  unmeasured.
- A vendor-neutral contract inside the sandbox: process start, execute, stdin, signal and TTY over
  gRPC, a directory watch over gRPC, file calls over REST
  (packages/sandboxd/spec/process/v1/process.proto).
- The v1beta1 resources as the target for Paperclip's own Kubernetes plugin, which still creates
  v1alpha1 objects that this project removed at v1.0.0 (commit dated 2026-08-28) and leaves pause,
  resume and warm pools as TODOs. Moving that plugin forward is part of following Paperclip
  upstream.
- Suspend and resume that keep the name, Service and volumes (operatingMode) are new only in this
  self-run Kubernetes form: Paperclip's hosted sandbox plugins already pause and resume whole
  environments. Suspend on idleness is on the roadmap, not in the controller.

**Nearest in the four:**

- Symphony: a git worktree per launched agent on one machine; resumes a recorded conversation.
- T3 Code: worktrees, and remote machines over LAN or Tailscale.
- Orkas: a deny-list and macOS sandbox-exec; resumes a harness session per conversation.
- Paperclip: host, SSH or nine sandbox plugins; pause and resume on several hosted providers; its
  own runner protocol at the level of harness sessions and turns.

**What taking it would mean.** It is used, not lifted: install it on a cluster and create its
objects from a server (kube-rs from Rust, or Paperclip's plugin). The Symphony runs no cluster
today. Harness sign-in, permission prompts, logs and cost stay the caller's.

**Verdict: read for ideas.** The warm pool, the sandboxd contract, and the v1beta1 resources as the
target for Paperclip's plugin. A full mapping against a board, decisions and chat would map almost
nothing.

### langfuse/langfuse — read for ideas

Read at `6da2adc` (2026-12-02) from a clone of its newest commit only; its about 1,100 commits in
the four weeks before were counted in a separate clone of the history. Licence: MIT outside the ee
folders, which are under the Langfuse Enterprise License; both licence files name ClickHouse, Inc.
as the copyright holder.

**What it is.** An observability and cost platform for model calls. It takes traces by OpenTelemetry
and its own API, prices them, and adds prompt and skill versions, evaluations, annotation queues,
dashboards and an AI gateway written in Rust. A Next.js web app, a Node worker and the gateway, on
PostgreSQL, ClickHouse, Redis and S3-compatible storage; about 935,000 lines. It runs no coding
harness: harnesses reach it through the gateway by base URL (setup pages for Claude Code, Codex,
OpenCode, Claude Desktop, Copilot CLI and Copilot desktop).

**What it adds that none of the four has:**

- Usage captured at the wire: one relay for any harness that takes a base URL, instead of a reader
  per harness. The gateway sends the organization's provider key, never the caller's, so it sees
  API-key traffic only, not subscription logins (ai-gateway/README.md).
- Harness session ids read from requests (Claude Code, Codex, OpenCode, Pi), and turn ids for Codex
  and OpenCode only (ai-gateway/src/telemetry/context.rs).
- Price tiers with conditions, such as a higher price above a context size, in a catalogue of 254
  models, with a 392-line Rust cost calculator kept in step with the TypeScript by fixtures
  (ai-gateway/src/spend/cost.rs). The Symphony's price table says it cannot see a long prompt's
  price.
- Off by default or unconfirmed: the gateway is beta and stays off until a service key is set; its
  spend limits are soft by its README; whether a harness can send a header naming a task, which
  would give cost per task, is not confirmed.

**Nearest in the four:**

- Symphony: tokens per task, role and round from Claude Code transcripts and Pi sessions, priced at
  the list prices of a named day.
- T3 Code: usage read from eight harnesses' local histories, a LiteLLM price table and a cost
  dashboard.
- Orkas: plan allowance windows only.
- Paperclip: usage parsed per adapter, a ledger per run linked to issue, project and agent, budgets
  with hard stops, and OTLP export of runs, which this platform could receive by configuration (not
  tested).

In this family BerriAI/litellm and ENTERPILOT/GoModel, read in code, also read harness session
headers at the wire.

**What taking it would mean.** As a cost backend it adds four stores beside the owner's one and
needs API-key billing. cost.rs is MIT Rust with few dependencies and could be lifted, with a
model-name matcher written to go with it. Its README carries an instruction to coding agents; it was
not followed.

**Verdict: read for ideas.** Session and turn ids read at the wire, and conditional price tiers.

### ccusage/ccusage — read for ideas

Read at `94c2fc6` (2026-12-02), at least 514 commits in the four weeks before. Licence: MIT.

**What it is.** A local command-line report tool in Rust, with a thin npm launcher. It reads the
usage logs that 20 harnesses leave on disk (its README lists the same 20 as the code), among them
Claude Code, Codex, OpenCode, Amp, Droid, Gemini CLI, Copilot CLI, Goose, Hermes Agent, OpenClaw and
Pi, prices the tokens and prints tables or JSON by day, week, month, session, model, harness or
Claude project folder. It runs no agent and holds no service. It has no task unit: a task can be
keyed only by a session id or, for Claude Code, by the worktree folder. About 49,000 lines of
non-test Rust.

**What it adds that none of the four has.** The core is already in the four: T3 Code reads Codex and
Claude Code usage with per-turn deltas, compaction, fork suppression, request-id dedupe and a
refreshed LiteLLM table, and the Symphony reads Claude Code and Pi per task. What is left is finer:

- Codex fork-replay rules by thread-id markers and by matching the parent's usage stream, with no
  timing window (T3 Code uses one second), and a tier read from config.toml
  (rust/adapters/codex/src/README.md).
- Claude Code rules: dropping replayed sidechain copies, and joining one response's per-block lines
  through parentUuid when the request id is missing (rust/adapters/claude/src/README.md).
- Price data: a models.dev fallback beside LiteLLM, a snapshot refreshed nightly, dated price
  schedules, and exact-then-fuzzy model name matching
  (rust/crates/ccusage-pricing-snapshots/README.md). A model with no price counts as zero and is
  listed as unpriced.
- Log readers for 14 harnesses none of the four reads, each documented in an adapter README
  (rust/adapters/README.md).

**Nearest in the four:**

- Symphony: Claude Code transcripts and Pi sessions per task, role and round; a hand-kept price
  table; no Codex reader found.
- T3 Code: eight harnesses' histories, LiteLLM prices, a dashboard by provider and model.
- Orkas: Claude and Codex plan windows.
- Paperclip: usage parsed per adapter run, a ledger per run and issue tree, budgets.

**What taking it would mean.** Read its adapter READMEs as a specification of each log format's
double-counting traps and check the fused product's reader against them. The Rust crates are MIT but
tied to its core, unpublished and built for whole-folder scans; calling `ccusage session --json`
from outside is the loose option. Harness log formats change without notice.

**Verdict: read for ideas**, narrowly: the adapter READMEs, not the code. The check of its sheet
proposed only a note to compare against T3 Code's reader; the verdict stays because those rules
decide whether cost per task is right, and they cost little to read.

### runkora/kora — read for ideas

Read at `4033dcf` (2026-12-02), at least 218 commits in the four weeks before. Licence: Apache-2.0.
It runs agents rather than only hosting them, so it may belong with the control planes.

**What it is.** A control plane that runs Claude Code, Codex and OpenCode as governed Kubernetes
workloads, driven over the Agent Client Protocol with every permission request allowed and shell
commands sent into a per-run sandbox pod. About 20 Go services on one PostgreSQL database with
Redis, OPA policy, SPIFFE/SPIRE identity and Istio, and a Next.js console; about 239,000 lines. A
named agent has a system prompt, harness, model, grants, egress posture, budget and concurrency;
triggers (webhook, cron, platform event, form) start runs. It has no board, decision queue, memory
or diff view: a factory is a set of agents and triggers in YAML, and its human gates are GitHub
labels and merges.

**What it adds that none of the four has:**

- An egress proxy that classifies each outbound request (GitHub REST routes, GraphQL fields, git
  push; Kubernetes API by resource) into a policy action before injecting the credential, so the
  agent holds a placeholder (backend/internal/egressgw/proxy.go,
  backend/internal/credentials/adapters/githubapp/routes.go). Only the GitHub adapter mints a
  short-lived token; an Integration's MCP server receives a whole-connection token.
- Budgets per person, per role, per run and per delegator, on spend metered at a model gateway it
  owns, one row per call (backend/internal/policyservice/bundle/budget.rego). The policy fails open
  when configuration or spend input is missing.
- Graders: declared model questions with thresholds applied to every finished run, giving a pass
  rate. They score; they do not change instructions (backend/internal/agents/grading_worker.go).
- Not an addition: delegation checked at the mesh edge and in each service, since Paperclip already
  limits an agent to its responsible person's authority on run-bound tokens. Its revocation
  blocklist fails open, and its scope ceiling skips agents declared by GitOps. Landlock confinement
  depends on a chart value and the node kernel. Nothing was run.

**Nearest in the four:**

- Symphony: worktrees on one machine; tokens per task from transcripts; a decision queue.
- T3 Code: webhook-started tasks; model pricing.
- Orkas: OAuth brokering, a shell sandbox, a Commander that routes a turn to one agent.
- Paperclip: grants intersected with the responsible person's; a run-scoped tool gateway; Kubernetes
  sandboxes; cost per run, person and task tree; budgets with hard stops; a Reflection Coach that
  changes instructions.

**What taking it would mean.** Its Go services need Kubernetes 1.34, Istio, SPIRE and
Landlock-capable nodes, against a Rust single-server product. The GitHub classification tables and
the headless flags for three harnesses can be translated; the Agent, Trigger and Grader resource
shapes can model named agents and pipelines in settings.

**Verdict: read for ideas.**

### davidondrej/cloudroom — read for ideas

Read at `3d10cf7a` (2026-12-02), 61 commits in the four weeks before, mostly publish commits from a
private monorepo. Licence: Apache-2.0; the app is based on BB (MIT). It is as much a desktop app as
a cloud runtime.

**What it is.** Two programs. A Rust HTTP service (about 56,600 lines) starts harness CLIs as child
processes in cgroups on a Linux host: Codex, Claude Code, Pi, Cursor, and over ACP OpenCode, Droid,
Kimi, Antigravity and others, each session journalled. An Electron app for macOS, Windows and Linux
(about 705,000 lines of TypeScript) shows chat threads with steer, forks and a diff view, and has a
tasks plugin with list and Kanban views. Organization, team board, cloud loops and lesson storage
poll a closed hosted website; the self-hosted service is for one trusted user.

**What it adds beyond the four:**

- An overseer trained by correction: a dry run for its first 30 turns, each correction saved as a
  lesson with scope, the person's exact words and the agent's reading, matching lessons injected as
  "precedents, not permission", and a scan of past threads that proposes rules a person keeps or
  drops (gui/plugins/director/src/learn.ts). Paperclip stores feedback votes and instruction diffs a
  person accepts, but none of the four has the dry-run meter or verbatim scoped lessons.
- Teleport of a live native session with its queued prompts, in both directions between a laptop and
  a cloud sandbox (core/src/session/teleport.rs). T3 Code moves an idle thread; Paperclip restores a
  harness home between runs. Coverage varies by harness.
- A standing multi-session service with a durable prompt queue, steer and rewind (core/docs/api.md);
  Paperclip's Rust runner daemon starts per run. Its records are not yet harness-neutral, by its own
  document.

**Off by default or unmeasured.** The Director, workflows and organization plugins are off by
default. Lessons and the meter are stored only on the hosted website: without a signed-in account
nothing is saved. Cost is tokens per session, with no cost per task and no budget. Telemetry is on
by default. Cloud harnesses run with no approval prompts.

**Nearest in the four:**

- Symphony: three harnesses per launch; dreams that read closed work.
- T3 Code: the same harnesses, a desktop app with diffs, idle thread handoff.
- Orkas: reflection on transcripts with no person in the loop.
- Paperclip: runner daemon, sandbox providers, a Reflection Coach.

**What taking it would mean.** The Rust service could run as a remote executor over HTTP, but
assumes a Linux host with delegated cgroups, and the team parts need the closed site. The Director's
prompts and lesson record are short enough to rewrite.

**Verdict: read for ideas.** The lesson record and prompts for memory and dreaming, and teleport. A
full evaluation would mostly measure a hosted product.

### kelos-dev/kelos — read for ideas

Read at `92f3f5c` (2026-12-02), 128 commits in the four weeks before. Licence: Apache-2.0.

**What it is.** A Go Kubernetes operator with eleven binaries; about 63,100 lines of Go and 8,600 of
console TypeScript. A Task is an unattended Job for Claude Code, Codex, Gemini, Cursor or OpenCode;
a Session, steered turn by turn, exists for Claude Code, Codex and OpenCode only. TaskSpawners start
work from GitHub, Jira, Linear, cron and webhooks; TaskPipelines chain stages; AgentConfigs carry
instructions, skills and MCP servers; TaskBudgets cap spend. A console with sign-in, user and admin
roles, and a diff view. State lives in the cluster's API server. Every entrypoint skips the
harness's permission prompts.

**What it adds beyond the four:**

- Several AgentConfigs on one Task, merged by a fixed rule: instructions joined, skills and plugins
  appended, MCP servers by name with the later one winning
  (internal/controller/agentconfig_merge.go). Paperclip and Orkas already render one definition per
  harness; the layering is new.
- A TaskBudget scoped by any label selector, with caps on input and output tokens as well as dollars
  over a daily period in a named timezone, holding new Tasks in Waiting
  (api/v1alpha2/taskbudget_types.go). Paperclip parks work on budget with reservations, by company,
  agent or project.
- Idle suspend and delete per session, woken by selecting it (api/v1alpha2/session_types.go).
- Pipeline stages that fan out over a matrix and template later prompts from earlier results
  (api/v1alpha2/taskpipeline_types.go).
- Its maintainers run a daily agent that bumps pinned harness versions by pull request, and one that
  proposes instruction changes from review comments.

**Off by default or unmeasured.** The budget sums only completed Tasks, with no reservation, so
several Tasks admitted at once can all overrun it; Sessions are not budgeted. A session's volume is
optional; the default loses history with the pod. Telemetry is on by default. Its own role spawners
are copied per repository, not shared. Nothing was run.

**Nearest in the four:**

- Symphony: Claude Code, Codex or Pi launched in worktrees; tokens and cost per task and role;
  dreams on a count.
- T3 Code: workflow definitions with triggers and agent steps; a diff viewer.
- Orkas: a named agent's definition compiled into each CLI's context; background reflection.
- Paperclip: per-harness instruction delivery and runtime images for Kubernetes sandboxes, budget
  reservations and hard stops, harness state carried across sandboxes.

**What taking it would mean.** Little code: Go reconcilers on a fast-changing v1alpha2 API, with no
PostgreSQL. The AgentConfig merge order, the TaskBudget shape and the short image contract
(docs/agent-image-interface.md) can be copied as formats; a budget copied from it needs Paperclip's
reservation.

**Verdict: read for ideas.** Narrower than its README suggests: configuration layering, label-scoped
token budgets, matrix stages, and the agents that bump harness versions.

### unitaryai/osmia — read for ideas

Read at `5c3915e` (2026-11-26), at least 16 commits in the four weeks before. Licence: Apache-2.0,
in a file spelled LICENCE.

**What it is.** A single Go controller (about 34,400 lines of Go) that takes tickets from GitHub,
GitLab, Linear and others and runs Claude Code, Codex, Aider, OpenCode or Cline unattended as one
Kubernetes Job per task, ending in a pull request; follow-up jobs start on review comments or a
failed pipeline. Three approval gates (before start, before merge, at a turn limit) go out through
Slack or another backend; the answer is kept only as the run's new state, and there is no queue
view.

**What it adds beyond the four:**

- A cost and duration forecast before launch from the five most similar past tasks, refusing a task
  whose 75th percentile is over a set amount (internal/estimator/predictor.go). Paperclip reserves a
  fixed amount per policy and predicts nothing.
- A failed run classified into named failure modes, with the retry prompt rewritten for that mode
  (internal/diagnosis/). The classifier is coarse: one mode fires on most non-trivial runs and
  another can never fire.
- As an idea only: loop and cost-velocity checks on a harness's live stream
  (internal/watchdog/watchdog.go). It compares tool names, not calls, never measures file progress,
  and watches Claude Code alone.

Two of its features are not additions: Orkas already detects repeated calls with unchanged results
and stops the run, and Paperclip already runs tasks as Kubernetes Jobs with non-root, read-only,
runtime-class and network-policy isolation.

**Off by default or unmeasured.** Every learning part is off by default: watchdog, estimator,
diagnosis, routing, memory and process scoring. The estimator's outcomes live in memory and return
to a cold start on restart, and it learns only from runs that report cost, which are Claude Code
runs. Several features its README describes are present as code but not wired: model-based
extraction and scoring, a cost tracker, persistent learning stores, multi-tenancy, leader election.
The episodic memory's decay is not persisted.

**Nearest in the four:**

- Symphony: tokens per task; a watch for blocked agents.
- T3 Code: a price table applied after the fact; a person's review comments sent back to the agent.
- Orkas: repeat detection in its own agent loop; a plain retry.
- Paperclip: fixed budget reservations, a Kubernetes Job backend, approvals.

**What taking it would mean.** Go on SQLite with most behaviour in one 4,262-line controller; the
estimator's aggregation is small enough to port by reading. Its README is not a reliable map of what
runs.

**Verdict: read for ideas**, narrowed to the cost forecast from similar past tasks and the diagnosis
that changes the next attempt.

### BerriAI/litellm — read for ideas

Read at `583fcec4` (2026-12-02) from a clone of its newest commit only, because of its size; 2,536
commits on the default branch in the four weeks before, counted through the GitHub API. Licence: MIT
outside litellm/enterprise/, which is under the BerriAI Enterprise licence.

**What it is.** A model gateway and SDK. Python (FastAPI, Prisma, 125 PostgreSQL models) with a Rust
workspace of 98 crates for forwarding and pricing, and a Next.js admin; about 2,020,000 lines
counted from the code. Virtual keys, users, teams, tags, projects, budgets and per-request spend
rows. An agent SDK runs Claude Code, Codex, OpenCode and Pi unattended, with no live approval for
those four.

**What it adds beyond the four:**

- Each model call attributed as it happens by the harness's own session header (Claude Code's
  session and agent ids, Codex's session or thread id, OpenCode's session id), or by an explicit
  session header or tags (litellm/proxy/litellm_pre_call_utils.py). The four count from harness
  output after the call.
- A refusal at each call once a key, tag, team, project or AI-tool budget is spent
  (litellm/proxy/auth/auth_checks.py). Paperclip refuses a run before it starts against a reserved
  estimate and stops running runs, but has no per-call refusal and no per-task scope.
- Dollar and call caps per session id, shared across pods through Redis, and a setting that refuses
  requests carrying no session id (litellm/proxy/hooks/max_budget_per_session_limiter.py).
- Budgets per AI tool detected from the User-Agent (litellm/proxy/spend_tracking/ai_tool_budget.py).

Counting subscription use is not new: Paperclip and T3 Code do it from harness output, and T3 Code
already prices from LiteLLM's price table. LiteLLM's pass-through keeps a person's plan login only
for interactive launches, not for its SDK's unattended runs.

**Off by default or unmeasured.** Throttling instead of refusal is opt-in. Tags on keys, spend
reports, projects and sign-on beyond five users need the enterprise licence. Not confirmed: whether
the harness's own session header feeds the per-session caps, and whether spend flagged as
subscription counts against budgets. A gateway sees only traffic sent through it.

**Nearest in the four:**

- Symphony: tokens per task from transcripts; Codex shown as a floor.
- T3 Code: eight harnesses' histories priced from LiteLLM's table.
- Orkas: plan windows.
- Paperclip: a ledger per run, reservations, hard stops.

**What taking it would mean.** Run as is, it is a second backend with its own PostgreSQL schema and
a very fast pace. The Rust cost crate is MIT and could be vendored. Following its price table is
already a need of the fused product through T3 Code.

**Verdict: read for ideas.** Attribution at the call by the harness's own session id, and refusal
scoped to a session, key or tag.

### MiniMax-AI/OpenAgentCore — read for ideas

Read at `e6788d1` (2026-11-19), 40 commits in the four weeks before. Licence: MIT; the micro-VM
runtime comes from a fork of another repository built at release time.

**What it is.** An execution backend, not an orchestrator: a Go server (Core) on its own PostgreSQL
database, an operator console, sandbox nodes with micro-VMs and an NFS workspace, and a daemon in
each sandbox; about 157,300 lines. It drives Codex through its app-server, Claude Code through the
Claude Agent SDK, and MiniMax Code. Token usage without cost; Projects as tenants with no users.

**What it adds beyond the four:**

- A server that speaks most of the OpenAI Agents API, pinned to an official SDK commit, in front of
  three harnesses, with every difference written down (contracts/agents-api/index.md). A program
  written for that API can drive a harness with few changes, not none: Items and session events are
  partial, traces are unsupported, an events request takes at most 64 events, and official fields
  with no native home are rejected. None of the four serves a vendor API.
- A sandbox provider protocol in which idle micro-VMs are snapshotted with memory and disk and
  restored on the same or another compatible node (docs/sandbox-provider.md). Restoring the same
  files and native session on new compute is not new: Paperclip restores workspace and harness-home
  snapshots into a new sandbox.

**Off by default or unmeasured.** Its own documents state one active Core, no node drain, no
failover from an unreachable writer, no autoscaling and no snapshot replication. Models are reached
only by an API-key bundle per session; no plan login is documented, and the Claude adapter removes
the Claude OAuth token from the environment. Every harness prompt is approved or denied
automatically: the API does not let one reach a person. The installer pins PostgreSQL 16; whether
Core runs on the 18 the Symphony needs was not checked. Pre-release, with reinstall as the upgrade.
Nothing was run, so streaming and checkpoint transfer were not observed.

**Nearest in the four:**

- Symphony: nothing that serves a vendor API.
- T3 Code: capability flags per adapter; a Codex app-server driver.
- Orkas: scheduled automations.
- Paperclip: consumes hosted agent APIs; restores snapshots into new sandboxes; its own runner
  protocol.

**What taking it would mean.** Run as a separate service the board calls over HTTP, which is the use
it was designed for; it would be a second Go backend. The compatibility document is worth reading as
a candidate contract between a board and whatever runs its agents.

**Verdict: read for ideas.** The Agents API as a contract with its differences listed, and the
cross-node checkpoint rules.

### open-inspect/background-agents — read for ideas

Read at `e13447c` (2026-12-02), 68 commits in the four weeks before. It was found as
colemurray/background-agents, which now redirects here. Licence: MIT.

**What it is.** A TypeScript control plane that runs either on Cloudflare Workers, with one Durable
Object (holding SQLite) per session and D1 for global state, or as one Node process with SQLite
files and Litestream; a Next.js web app; Slack, GitHub and Linear bots; and a Python runtime in each
sandbox that drives the Claude Agent SDK, Codex's app-server and OpenCode, all unattended. Seven
sandbox providers (Modal, Modal VM, Daytona, Vercel, E2B, Boat, EC2). Workspace roles, teams that
own sessions, private sessions. About 279,000 lines, 106 D1 migration files.

**What it adds beyond the four:**

- In a shared session, each prompt's author becomes the git author of that turn's commits, presence
  is broadcast, and the rights to prompt and to stop are separate checked actions
  (packages/sandbox-runtime/src/sandbox_runtime/bridge.py,
  packages/shared/src/types/session-access.ts).
- Agent-written memory records typed as fact or directive, in personal, repository or environment
  partitions, created as proposals a person accepts or rejects, with revisions and a manifest of
  what each session was shown (packages/control-plane/src/memory/lifecycle.ts, docs/MEMORY.md).
- A dollar limit on one session that pauses dispatch and stops the executing turn, raised only by
  the session's owner (packages/control-plane/src/session/budget-service.ts).

Two larger features are not additions: several people talking to one agent and cloud sandboxes from
many providers are already in Paperclip, whose task thread is a chat any member's comment wakes and
which ships nine sandbox provider plugins; its exactly-once cost settlement and raise-and-resume
budget are Paperclip's too, scoped to company, agent or project rather than one task.

**Off by default or unmeasured.** Suspending a person closes their live connections only within five
minutes and does not stop a running sandbox. The providers need paid accounts to try. Nothing was
run.

**Nearest in the four:**

- Symphony: a board and people with sign-in.
- T3 Code: one person's queue and steer; guest links that propose messages to one thread; remote
  hosts over SSH.
- Orkas: a single-person desktop app; memory written directly, with no proposals.
- Paperclip: task chat with queued comments, nine sandbox plugins, cost settlement, instruction
  changes behind a consent gate with a diff.

**What taking it would mean.** TypeScript on two runtime hosts and SQLite, against a Rust server on
PostgreSQL; little can be lifted. The access rule table and the memory record shape are small enough
to copy.

**Verdict: read for ideas**, at low priority: author identity per prompt, the memory proposal
record, and a cost limit per task.

### tiny-systems/tiny — read for ideas

Read at `ec32fbd` (2026-12-03), at least 94 commits in the four weeks before. Licence: MIT; five
files keep a kubebuilder Apache-2.0 header.

**What it is.** A Go CLI and Kubernetes runtime with no operator and no database, about 21,000
lines. Each session is a one-replica Deployment whose pod runs the real Claude Code, Codex or Gemini
CLI in tmux, with an MCP sidecar. State is two custom resources, Session and Question, plus each
session's volume. A terminal screen lists sessions and open questions. Permission prompts are off;
the agent is told to call an ask_human tool before irreversible acts. No users of its own: access is
Kubernetes RBAC. No cost: it reads plan windows and context size only.

**What it adds beyond the four (mechanisms, not capabilities):**

- Push rights never enter the pod: the agent writes a git bundle to an outbox, and a courier pushes
  it with a CI job's short-lived token (internal/cli/export.go). The courier's runner can exec into
  every pod and write secrets in the namespace.
- A gated question's act is performed by the answering person's own client with their cluster
  credentials, so no server holds the rights (internal/actions/actions.go). Paperclip already runs a
  decision's typed effects under the person's rights; what differs is the absence of a privileged
  server.
- For Claude sessions only, an opt-in gateway holds the model credential while the pod gets a
  placeholder, switching to the next stored account on a usage limit; or federation sign-in stores
  no Claude key (internal/egressproxy/gateway.go).
- An admission policy lets a pod scale only its own Deployment, and only to zero
  (config/install/install.yaml).

Moving a laptop's conversation and dirty tree into a pod is close to T3 Code's thread handoff.

**Off by default or unmeasured.** The gateway and the courier need add-ons that are off by default;
in the default setup model credentials are in the pod, though its README says agents hold no
credentials. "Runs once" is a record, not a lock: two answers at once both run the act. Approving
the store hands the agent its root credentials. Whether pooling subscription accounts fits the
providers' terms is not confirmed.

**Nearest in the four:**

- Symphony: asks and a watch for blocked agents; token counting.
- T3 Code: thread handoff; pull request actions routed through another machine.
- Orkas: credential rotation with cool-down.
- Paperclip: decision effects under the person's rights; a Kubernetes sandbox plugin; several
  accounts per provider.

**What taking it would mean.** Go, Kubernetes-only, state in the cluster API. The Question shape and
the outbox convention can be copied, with a conditional write so the act truly runs once and a
narrower courier.

**Verdict: read for ideas.**

### ENTERPILOT/GoModel — read for ideas

Read at `3834c65` (2026-12-02), 203 commits in the four weeks before. Licence: MIT; a paid build is
sold separately and is not in the repository.

**What it is.** An AI gateway in one Go binary over 41 provider packages (counted in its code), with
a Svelte dashboard embedded, storing to SQLite by default, PostgreSQL or MongoDB, with optional
Redis or a vector store for caches; about 203,500 lines of Go. Budgets are on by default.

**What it adds beyond the four:**

- Counting at the provider hop by a label: each call is tagged with a task slug through a header,
  LiteLLM-style tags in a header or body, or a per-task key, and usage is read back by label
  (internal/tagging/tagging.go). Tokens come from the provider's response, so no reader per harness
  is needed. Paperclip already counts per task across 12 adapters, Codex included; the new part is
  counting that needs no adapter.
- A budget scoped to one label, checked before every request and enforced by refusing the call with
  a 429 and a retry time at the period's end (internal/server/budget_support.go). Paperclip stops
  runs in progress on live spend, scoped to company, agent or project.
- A table of the session signals coding tools send (Claude Code's session id header, Codex's session
  id, OpenCode's session header and others), used to group calls into sessions
  (internal/session/session.go).

**Off by default or unmeasured.** The budget check fails closed: when it errors, every request gets
a 503, so the gateway becomes a single point of failure for all agents. Spend is flushed every 5
seconds or 100 entries, so budgets overshoot by the write lag and requests in flight. Client
credentials are stripped, so each person's own plan login is not metered; subscription traffic is
priced at API rates and only through a token the gateway holds. Cost comes from its own catalogue
except for four providers. Nothing was run, so overshoot under concurrency and how Claude Code and
Codex react to its 429 are not confirmed.

**Nearest in the four:**

- Symphony: tokens per task from transcripts.
- T3 Code: usage from local histories, nothing at the provider hop.
- Orkas: plan windows.
- Paperclip: a per-task ledger across adapters; hard stops on live spend.

**What taking it would mean.** Run beside the board as an optional meter read over its admin API, a
second service and schema. The label header convention and the session-signal table can be copied as
formats.

**Verdict: read for ideas.** Per-task labels and a per-label budget at the wire.

### kittors/CliRelay — read for ideas

Read at `1c3d76f` (2026-11-19, the newest commit on main), 232 commits on main in the four weeks
before; a development branch is 30 commits ahead. Licence: MIT, with copyright shared with the
upstream CLIProxyAPI it forks.

**What it is.** A model gateway in Go (about 258,500 lines without generated code) on PostgreSQL 15
or later, with Redis optional, that pools subscription logins and API keys behind client keys. Its
web panel lives in another repository and is downloaded at run time. It updates itself by default
through a compose sidecar.

**What it adds beyond the four:**

- A refusal at each model call per revocable client key, on request, token and dollar limits (daily,
  period, lifetime), rate and concurrency, with reservations for calls in flight and a 429 that
  carries the limit and the current use (internal/api/middleware/quota_admission.go). It covers
  subscription traffic, which Paperclip books at no cost and so never stops.
- A key per agent or task minted and revoked through an API, with usage read back by key from the
  gateway's own request log (internal/api/routes/management_keys_routes.go). For the Symphony this
  would count Codex sessions, which it now shows only as a floor.
- A mapping of OpenAI-family usage fields across upstreams: cached tokens inside prompt tokens,
  OpenRouter cache writes, DeepSeek and Kimi fields (internal/runtime/executor/usage_parsers.go).

Not new: the Symphony already prices five-minute and one-hour cache writes for Claude Code, and
Paperclip stops runs in progress.

**Off by default or unmeasured.** It does not cut off a call already streaming. How Claude Code and
Codex react to its 429, stopping or retrying, is not confirmed. Its core purpose, pooling
subscription logins across people, and its cloaking and TLS imitation carry provider-terms risk; the
auto-update and the panel download should be turned off. Nothing was run.

**Nearest in the four:**

- Symphony: Anthropic cache reads and writes priced per task.
- T3 Code: reads CLIProxyAPI hubs, the family this gateway belongs to.
- Orkas: plan windows.
- Paperclip: hard stops in cents by company, agent and project.

**What taking it would mean.** Nothing to lift as is: Go on gin middleware with its own schema. The
idea is a small metering proxy in the Symphony's server: one key per task at launch, the harness's
base URL pointed at it, a budget checked per call with reservations, usage written to the board's
tables.

**Verdict: read for ideas.**

### tigerless-labs/cost-xray — read for ideas

Read at `6b9f6d7` (2026-11-12), 8 commits in the four weeks before and none since 2026-11-12.
Licence: MIT; it bundles a snapshot of LiteLLM's price map and adapts parsing code from another MIT
project.

**What it is.** A Python package for one person's machine, about 4,500 lines: mitmproxy captures the
person's model requests, tiktoken sizes their parts, and a terminal UI shows the result. No server
and no database; a file store per user.

**What it adds beyond the four:**

- Each request's tokens and dollars split by source: system prompt, each tool schema, each MCP
  server, skills, messages, tool results and thinking. Sizes are scaled to the usage total on the
  wire, thinking is taken out first, tool schemas are pinned when a Claude login is present, and the
  input is cut at the cache boundary so each source gets its cache-read, cache-write and fresh
  dollars (cost_xray/classify.py). The Symphony splits a task's cost by kind of token and role; this
  adds the split by source.
- The exact marginal size of each tool schema, by calling Anthropic's count_tokens with the tools
  added one at a time and differencing, cached for a day (cost_xray/count_tokens.py). Only with a
  Claude credential.

Two features are not in the product: exact sizing of the system prompt exists only in its
experiments and tests (its README calls the full exact mode coming soon), and the report of unused
MCP servers is reached by no product code.

**Off by default or unmeasured.** The system prompt's share is a scaled estimate, and the error of
the split by source is not published. Captured bodies keep prompts, file contents and tool results
in plain text, with redaction by key name only. By default, each Claude turn with thinking sends the
full history to count_tokens twice, on the person's own login. The capture is started with no listen
host, though its documents promise loopback only. Its README says the system prompt and tool schemas
are never written to the transcript; that was not checked against a Claude Code transcript. Nothing
was run.

**Nearest in the four:**

- Symphony: cost per task by kind of token and role.
- T3 Code: tokens per turn and context fill, unpriced.
- Orkas: a prompt ordered for caching, with nothing measured.
- Paperclip: usage per run from harness output.

**What taking it would mean.** classify.py and the event code are small pure functions that could be
ported to Rust; the capture side should not be taken, and the Symphony does not capture request
bodies today.

**Verdict: read for ideas.** Cost split by source at the cache boundary, to show what a role's
instructions, skills and MCP servers cost.

### smartcomputer-ai/lightspeed — read for ideas

Read at `507b285` (2026-12-01), 262 commits in the four weeks before. Licence: Apache-2.0. It runs
agent sessions and bots rather than only hosting them, so it may also fit the control planes.

**What it is.** A Rust runtime that runs each agent session as a Temporal workflow, on PostgreSQL.
Sign-in, organizations and API keys are a second server, in TypeScript with its own PostgreSQL,
which serves the React web app; its README's "one backend binary" is the Rust runtime only. Its own
loop calls model APIs; Codex, Claude (through claude-agent-acp) and OpenCode run over ACP on an
attached machine. Bots are named agents with triggers and a runs-per-day budget. About 356,000
source lines.

**What it adds beyond the four:**

- Graded idle power: the Incus provider reads the machine daemon's idle time and pauses, then stops,
  then closes the VM; the next connection wakes it (crates/environment-provider-incus/src/idle.rs).
  Paperclip's sandbox plugins clean up idle sandboxes, without these steps.
- A standing machine joins by dialing out with a registration key, from behind NAT
  (crates/environment-daemon/src/registration.rs). Paperclip's runner daemon also dials back, but
  the server starts it per run. Lightspeed cannot power such a machine: the two are separate modes.
- An idle ACP agent is stopped after 60 seconds when it can reload its conversation, after 15
  minutes otherwise, and the conversation is then lost
  (crates/temporal-workflow/src/workflows/external/mod.rs). Paperclip keeps ACP runners warm a flat
  5 minutes.

Permission prompts in the transcript are not new: T3 Code, Orkas and Paperclip each have a form of
it.

**Off by default or unmeasured.** External sessions and bots are switches that start off; the
external switch only hides the option in the web app and does not refuse its calls. Tokens are
counted per run for the native loop only: ACP sessions record none, and no money is shown. No task
board, no decision queue (pending interactions per session), no memory, no diff view, no desktop
app. Whether a bot can answer an ACP prompt was not confirmed. Nothing was run.

**Nearest in the four:**

- Symphony: worktrees on one machine; tokens and cost per task.
- T3 Code: remote hosts through T3 Connect; ACP prompts in the thread.
- Orkas: ACP sessions with an approval bridge; scheduled automations.
- Paperclip: sandbox plugins with idle clean-up; a runner daemon that dials back; warm ACP sessions;
  daily run and cost caps.

**What taking it would mean.** The environment protocol and daemon crates are free of Temporal but
large; the protocol is documented, so a Symphony server could implement it. The session core is
bound to Temporal.

**Verdict: read for ideas.** Three narrow parts in Rust: graded idle power, self-registration by
key, and ACP retirement by reload support.

## Known from the README

The 190 projects of this family known from repository facts and their README only. A verdict here is
a lead, never a finding, and what a row says a project does is what its README says.

### Worth a look or a watch

| Repository | Licence, language, stars, activity dates | What its README says it does | What it might add | Verdict |
|---|---|---|---|---|
| ai-openshell/openshell | Apache-2.0; Rust; 22,152 stars; pushed 2026-12-02 | A sandbox runtime for agents with kernel-level policy on files, system calls and network, a gateway, and Kubernetes deployment by Helm; now a CNCF project by its README. | Credentials that work only at approved endpoints, and policy changes checked by formal verification before approval, by its README. | **README worth a look**: per-agent permissions and credentials bound to endpoints on cloud infrastructure, with a check before a person approves a policy change |
| Nasiko-Labs/nasiko | Apache-2.0 (LICENSE file; GitHub reports NOASSERTION); Rust; 11,917 stars; pushed 2026-11-28 | Its README says it finds the coding agents a team runs, imports their sessions and reports tokens and cost per agent and model, and routes their model traffic. | Cost across a team's harnesses with short-lived tokens in place of provider keys, by its README; it needs PostgreSQL, Redis, S3 and an OpenTelemetry stack. | **README worth a look**: cost per person and agent across harnesses for a team (cost, several people); it would be a second backend and its unit is the agent, not the task |
| agent-substrate/substrate | Apache-2.0; Go; 8,729 stars; pushed 2026-12-03 | Its README says it is a runtime and control plane on Kubernetes for sandboxed agents: idle agents suspended and resumed onto a small pool of warm worker pods, gVisor or microVM isolation, and per-agent identity, network and storage with credentials kept out of reach. | The mechanisms google/ax is built on (suspend and resume onto warm pods, credentials out of reach), by its README; its resume speed is its README's claim. | **README worth a look**: for cloud running at low cost, it is the layer under google/ax (read in code) and KubeRocketCI/krci-agent-dispatcher, where suspend, resume and egress credentials actually live; it runs no harness itself |
| harbor-framework/harbor | Apache-2.0; Python; 7,671 stars; pushed 2026-12-03 | Found as laude-institute/harbor, which now answers as this path. Its README says it is a Python framework from the makers of Terminal-Bench for evaluating Claude Code, Codex, OpenHands and others on datasets, locally in Docker or in parallel on Daytona and Modal. | A run layer for testing an instruction or skill change on a task suite in cloud sandboxes. | **README worth a look**: for dreaming tasks that test a change against past work, it runs several harnesses on a task suite in cloud sandboxes before a change is kept |
| rivet-dev/agents | Apache-2.0; TypeScript; 1,667 stars; pushed 2026-11-30 | Its README says a Rust server inside any sandbox (E2B, Daytona, Modal, Cloudflare, Docker) controls Claude Code, Codex, OpenCode, Cursor, Amp and Pi over one HTTP API. | One API and one session event schema across six harnesses, with an OpenAPI specification, by its README. | **README worth a look**: one API and one stored session schema over six harnesses run remotely (several harnesses, cloud) |
| Continuum-AI-Corp/OrcaReplay | Apache-2.0; TypeScript; 1,269 stars; pushed 2026-10-01 | Records a coding agent's run below the harness and replays it offline byte for byte, or forks it from a step onto another model. | Replay and fork of a recorded run, by its README; it points at its maintainers' model router by default. | **README worth a look**: replaying past runs onto other models is a way for dreaming tasks to test a change against past work |
| PrismorSec/prismor | Apache-2.0; Python; 884 stars; pushed 2026-12-02 | Its README says it is a local policy engine that hooks Claude Code, Codex, Cursor and others (or proxies their model traffic) to observe, ask approval for or block each tool call, hide secrets and keep a signed audit trail. | One policy file per workspace applied the same way across harnesses, with a named identity and permission profile per agent, by its README. | **README worth a look**: for named agents with their own permissions, one rule set applied to each harness's own tool calls through hooks or a model-traffic proxy; Paperclip has ordered tool rules per agent, project and tool, but its unattended runs skip the harness's own prompts |
| eunomia-bpf/agentsight | MIT; C; 813 stars; pushed 2026-12-01 | Its README says it is a local observability tool that reads agents' session files and, on Linux, records with eBPF and TLS tracing to link model calls to the processes, file changes and network requests they cause, flags retry loops, and suggests instructions from failures. | Tokens tied to what a run changed on disk and on the network, counted from outside the agent. | **README worth a look**: for cost per task and dreaming, counting from outside the harness (eBPF, Linux only) links tokens to a run's effects, and failed runs turned into suggested instructions; one machine |
| mikehasa/agentacct | MIT; Python; 752 stars; pushed 2026-10-03 | Its README says it is a local recorder that reads Claude Code, Codex and other session files and shows a Work Receipt per task with sessions, outcome, estimated cost and check results, keeping reported apart from verified and labelling each join of usage to work with a confidence. | Cost per task across harnesses with a confidence on every join of usage to work. | **README worth a look**: for cost per task, a confidence label on each join of usage to a task answers the Symphony's floor marking for sessions it cannot read; one machine |
| eliasbiondo/antirion | Apache-2.0; Rust; 431 stars; pushed 2026-11-21 | Its README says it is a self-hosted AI gateway in one Rust binary with budgets in dollars or tokens on organisation, team, project and key, a cost ledger, SSO and SCIM, an audit log with change requests, on PostgreSQL and Valkey. | Budgets per project and key with change requests on the gateway's own configuration, on PostgreSQL. | **README worth a look**: for cost and several people, a gateway on the Symphony's stack (Rust, PostgreSQL) with change requests a person approves on its configuration; it would still run beside the board as a second service |
| jackulau/coding.sh | MIT; TypeScript; 404 stars; pushed 2026-12-03 | Its README says it is local observability and evals for coding agents: hooks, transcripts, OpenTelemetry or a proxy feed an index of sessions with tokens and cost; failed sessions become replayable evals and A/B experiments; a server mode stores to SQLite, PostgreSQL or ClickHouse. | Evals made from failed sessions with paired A/B statistics. | **README worth a look**: for dreaming tasks that test a change against past work, failed sessions turned into replayable evals; for cost it adds capture from more harnesses than the Symphony reads |
| cosscom/shipyard | MIT; TypeScript; 335 stars; pushed 2026-11-02 | Connects a laptop to many development machines and runs Claude Code, Codex and others there with worktrees, terminals and an app. | Its README lists a kanban of agents waiting on the person and a review inbox for finished work. | **README worth a look**: a queue of agents waiting on a person, with the agents kept running on remote machines (queue for a person, cloud) |
| Keesan12/martin-loop | Apache-2.0; TypeScript; 263 stars; pushed 2026-11-27 | Wraps a coding-agent job with an objective, a verifier, a hard spend ceiling, an iteration cap and receipts. | A hard dollar ceiling and attempt ceiling per job with stored receipts, by its README. | **README worth a look**: a budget per job that stops it (cost per task) |
| saaranshM/unsnooze | MIT; JavaScript; 241 stars; pushed 2026-11-01 | Its README says it is a daemon that records each Claude Code, Codex or other CLI session stopped by a 5-hour or weekly limit and resumes it when the limit resets, typing into the live pane or reopening it by session id. | Limit-reset resume of interactive terminal sessions, by its README. | **README worth a look**: resuming interactive terminal sessions stopped at a usage limit, which is how the Symphony launches agents; Paperclip waits for a quota reset only for its headless runs; it counts no cost per task |
| aws-samples/sample-autonomous-cloud-coding-agents | MIT-0; TypeScript; 219 stars; pushed 2026-12-02 | An AWS sample of background coding agents: tasks from Slack, Linear, Jira, CLI or webhooks run as declarative workflows in isolated MicroVMs and end in pull requests. | Its README lists per-task budgets, Cedar policy, and memory of task outcomes and per-repository learnings fed into later runs. | **README worth a look**: cost per task, a memory of lessons per repository and cloud runs in one reference design; its README says this version is in maintenance mode with a version 2 announced |
| KIvanow/sessionly | Apache-2.0; TypeScript; 189 stars; pushed 2026-12-02 | Its README says it is a local ledger of Claude Code, Codex, Cursor, Grok and OpenCode sessions that counts how many of an agent's lines survive in the file and in the pull request after review, with cost per session. | Cost set against lines that survive review, per agent. | **README worth a look**: for reviewing past work, line survival per agent against cost is a measure the Symphony's cost per 100 landed lines does not take |
| langgenius/mosoo | Apache-2.0; TypeScript; 167 stars; pushed 2026-12-01 | Its README says it is a runtime that runs Codex, the Claude Agent SDK, OpenCode and Pi behind one API, each session in its own sandbox keeping its working directory and native conversation, with saved Agents as presets of harness, model, instructions, skills and MCP servers; alpha. | A thread API with durable sessions over four harnesses and saved agent presets, by its README. | **README worth a look**: for several harnesses, cloud running and named agents as presets, close to MiniMax-AI/OpenAgentCore (read in code) but with saved agents; alpha by its README |
| Cygnux-Labs/Tracekit-box | MIT; Go; 99 stars; pushed 2026-11-05 | A Firecracker sandbox with no network card in which network, secrets, model calls, commands and code changes pass through doors on the host. | Its README says a connection off the allowlist waits for a person's approval, secrets appear as placeholders, edits come back as a patch, and each job ends in a signed record anyone can verify. | **README worth a look**: a queue of approvals for a person and a signed record of what an agent did |
| jamesmurdza/background-agents | Apache-2.0; TypeScript; 94 stars; pushed 2026-12-01 | Packages and a Next.js app for running coding agents in Daytona sandboxes connected to GitHub repositories. | Its README lists a package that translates between coding agents' configuration formats. | **README worth a look**: one translation of settings across harnesses (settings, several harnesses); the rest is tied to Daytona |
| buildkite/cleanroom | MIT; Go; 71 stars; pushed 2026-12-01 | Compiles a repository's declared policy file into a microVM snapshot with dependencies installed, over SporeVM. | Its README says each snapshot carries checkable provenance (commit, policy hash, image digest) and a host gateway brokers credentials so secrets never enter the sandbox. | **README worth a look**: a repository's own settings file decides the agent's environment and network, with provenance (settings, cloud) |
| afurmanov/harness-profiler | MIT; HTML; 42 stars; pushed 2026-11-22 | Records the skills, subagents and tool calls of a Claude Code or Codex session through hooks and shows them as a call tree with timings and token costs. | Token cost per skill and subagent inside one session, by its README. | **README worth a look**: cost broken down below the task, to the skill and subagent (cost per task) |
| dooly6276/claude-bulkhead | MIT; JavaScript; 35 stars; pushed 2026-11-30 | Its README says it is a set of pre-command hooks for Claude Code, Codex, OpenCode, Pi, Gemini CLI and others that stop one parallel session from killing another's processes, taking its port, committing its edits or exhausting memory. | Guards between live sessions on one machine (kill, port, checkout and same-file edit guards, an orphan reaper, a memory queue), by its README. | **README worth a look**: guards between parallel live sessions across Claude Code, Codex, OpenCode, Pi and others; none of the four lists the kill, checkout, commit and same-file edit guards, though Paperclip allocates ports, caps memory per harness and reaps its own orphans; guards between sessions are not a need the owner named |
| ronitgupta138/BurnRate | MIT; Rust; 32 stars; pushed 2026-11-20 | Its README says it is a local reverse proxy and HUD for Claude Code, Cursor, Codex, OpenCode and Aider with burn rate, a hard cap per session and a linter that warns when the prompt prefix changes and breaks the cache. | A turn-by-turn check that the prompt cache was broken. | **README worth a look**: for cost per task, a warning when a change to the prompt prefix breaks the cache, which raises a task's cost; the rest is a per-session cap on one machine |
| core-aix/agitrack | Apache-2.0; Python; 26 stars; pushed 2026-12-01 | Runs Claude Code, Codex, Antigravity or OpenCode and turns each agent turn into a git commit carrying the prompt, model and token cost. | Cost per turn kept in git history, by its README. | **README worth a look**: cost per turn recorded in git beside the work (cost per task, a record kept in git) |
| assembledhq/143 | MIT; Go; 20 stars; pushed 2026-12-01 | Its README says it is a team coding-agent platform from Assembled: Codex, Claude Code, OpenCode, Amp or Pi in Docker or gVisor sandboxes, started from a browser, Slack or Linear, ending in a pull request with diff, transcript, checks and a live preview, on Go and PostgreSQL with a PostgreSQL job queue. | Team-owned automations from support and product tools to a pull request with a live preview, on one PostgreSQL database. | **README worth a look**: for cloud running of five harnesses and several people on one PostgreSQL database, the shape open-inspect/background-agents was read for, with a job queue in the same database; a managed service is offered beside self-hosting |
| wsp-labs/wsp | AGPL-3.0; TypeScript; 16 stars; pushed 2026-11-26 | A desktop app, CLI and host that run Claude Code, Codex, OpenCode and Cursor in threads on this computer, other computers or the cloud. | Its README says it tracks tokens and cost by agent, account, project and model and sets spending limits for cloud children. | **README worth a look**: a desktop over several harnesses on local and cloud machines with usage per project (desktop, cloud, cost); its README says cloud execution needs a cloud-enabled build, so whether that part is open is not confirmed |
| hrishikeshdkakkad/fluidbox | MIT; Rust; 12 stars; pushed 2026-11-29 | Its README says it is a Rust control plane that turns an event into a governed run of a versioned agent: spec frozen at creation (revision, policy, budgets), a fresh sandbox on Docker or Kubernetes, a policy gate on tool actions, budget ceilings before model spend, Claude Agent SDK and Codex behind one runner contract, and PostgreSQL row-level security in a hosted mode. | A run spec frozen at creation with its budget and policy, so a later edit cannot change a running task. | **README worth a look**: for cost limits per run, named agents and cloud running, in Rust with PostgreSQL, the run spec frozen at creation is an idea the Symphony's tasks could take; two harnesses by its README |
| ma-pony/remote-agent-server | MIT; TypeScript; 11 stars; pushed 2026-12-01 | Its README says it puts Claude Code, Codex, Hermes and DeepSeek Harness behind an asynchronous HTTP Task API over ACP, with agents carrying instructions, skills and MCP tools, skills installed from Git with a preview of changes and rollback, a copy-on-write workspace per session and token usage per run; for trusted users on one machine. | Skills installed per agent from Git with a diff preview and rollback, and an analysis of the context each tool, skill and prompt takes. | **README worth a look**: for named agents with their own instructions and tools and for following an upstream, skills taken from Git with a preview and rollback; its README says it is for trusted users on one machine and the workspace is not a sandbox |
| zajca/pohunek | MIT; Rust; 10 stars; pushed 2026-12-03 | Its README says it is a Rust daemon per machine that keeps one durable terminal per Codex, Claude Code or Hermes session in its own worktree, reports working, blocked or idle, and joins hosts over a NetBird or Tailscale overlay. | Per-harness state detection kept as TOML data and one versioned JSON contract across hosts with no central server, by its README. | **README worth a look**: for several harnesses on several machines, detection rules per harness kept as data and one versioned contract across hosts; the Symphony already detects a blocked terminal and T3 Code and Paperclip reach hosts over SSH; pre-1.0 by its README |
| intutic/intutic | MIT; TypeScript; 10 stars; pushed 2026-12-03 | Its README says it is a Rust proxy and gate installer: policies written as Markdown in git compiled into a gate for each of 43 harnesses, with rules that refuse commands and paths, masked secrets, and spend ceilings and loop caps per session. | One set of rules kept in git compiled into each harness's own hook. | **README worth a look**: for rules kept in git applied to several harnesses, and named agents' permissions, the same rules reach each harness's own tool calls; Paperclip's tool rules work inside its own runners; prismorsec/prismor is the other row with this idea |
| RoninForge/budgetclaw | MIT; Go; 8 stars; pushed 2026-12-02 | Its README says it reads Claude Code's session logs, attributes each response's cost to a project and git branch, and on a cap breach stops the Claude Code process and sends a phone alert; it never touches API traffic. | A budget per git branch that stops the agent mid-run, without a proxy. | **README worth a look**: for cost per task where a task is a branch, as in the Symphony, a stop read from logs that works for subscription runs a gateway never sees; one harness (Claude Code) |
| paulpham157/sdf | Apache-2.0; Go; 5 stars; pushed 2026-12-02 | Its README says it is a local OpenTelemetry collector and decision ledger: it links agents' traces to commits and pull requests to give cost per accepted outcome, and records who decided, why and which alternatives were considered, linked to the sessions that carried a decision out. | A ledger of decisions priced by the sessions under each decision. | **README worth a look**: for a record of decisions and cost per task, decisions linked to the agent sessions and commits that carried them out, with their cost; one machine, SQLite |
| Shipcove/shipcove | AGPL-3.0; TypeScript; 5 stars; pushed 2026-11-26 | Its README says it is a team coding-agent platform on NestJS and PostgreSQL: a hardened sandbox per conversation, pushes to the default branch and merges held for a person's approval of the exact operation, a forge token swapped in at a gateway, rewind of any message, per-user quotas with credit costs per model through LiteLLM, and OIDC, SAML and LDAP. | Approval of an exact git operation and per-user quotas with credit costs per model. | **README worth a look**: for several people, approvals and cost, a person approves the exact git operation an agent asks for; which harnesses it runs is not confirmed from this entry |
| nijave/otel-agent-trace-connector | Apache-2.0; Go; 4 stars; pushed 2026-12-02 | Its README says it is an OpenTelemetry Collector connector that normalizes Codex logs, Cursor telemetry, OpenCode spans, Copilot traces and Claude Code spans into one trace vocabulary for token use and cost, with prompt text dropped. | One trace vocabulary over five harnesses' own telemetry. | **README worth a look**: for cost across several harnesses on cloud infrastructure, the harnesses' own telemetry normalised at a standard collector, with no reader per machine and no gateway |
| pasekahq/quota-balancer | AGPL-3.0; Rust; 2 stars; pushed 2026-12-02 | Its README says it is a scheduler that tells an orchestrator before launch which vendor, model and login has quota left, spends windows that reset soonest first, keeps reserves per role and holds a lease; alpha. | Quota reserved per role and chosen before launch across subscription logins. | **README worth a look**: for agents used by role on subscriptions, a reserve of quota per role and a lease before launch; Orkas rotates credentials with cool-down and Paperclip chooses an account per agent, so the reserve per role is the difference; alpha by its README |
| KubeRocketCI/claude-code-telemetry | Apache-2.0; Go Template; 1 stars; pushed 2026-10-15 | Its README says it is an OTel Collector, Prometheus, Loki and Grafana stack for Claude Code's own OpenTelemetry, with tokens and cost by model, agent, skill and tool and attribution to project, epic and story added at the collector. | Cost attributed to a work item (an issue key) from the harness's own telemetry, by its README. | **README worth a look**: for cost per task, an issue key added to Claude Code's own telemetry gives cost per work item with no gateway, for subscription runs too; one harness |
| alaborderie/backstage-plugin-cloud-agents | Apache-2.0 stated in package.json; no LICENSE file found; TypeScript; 0 stars; pushed 2026-11-12 | Its README says it is a set of Backstage plugins that run Claude Code, Codex or OpenCode as Kubernetes Jobs, stream each runner event, keep per-user harness and GitHub credentials, and accept runs from an external client such as T3 Code. | A cluster job runner that names T3 Code as a client that starts runs, by its README. | **README worth a look**: for cloud running of three harnesses with T3 Code, one of the four, named as a client that starts runs; its licence is stated in package.json only, with no LICENSE file found |
| PhilippeVienne/atelier | AGPL-3.0; Rust; 0 stars; pushed 2026-10-29 | Its README says (in French) it is a platform in Rust, Python and Next.js that runs Claude Code, Gemini CLI, Cursor and Antigravity in Firecracker microVMs under Kubernetes: a kube-rs operator, an Axum API with OIDC, PostgreSQL with row-level security, an egress allowlist, an identity proxy and inference quotas. | A kube-rs operator and Axum API server on PostgreSQL running harnesses in microVMs. | **README worth a look**: for cloud running in the Symphony's own stack (Rust, Axum, PostgreSQL), with quotas and credentials kept out of the VM; Codex is not named among its harnesses |
| spiritledsoftware/t3flare | LICENSE: MIT; TypeScript; 13 stars; pushed 2026-12-02 | a Cloudflare deployment hosts a T3 Code Environment for unmodified T3 Code clients, exposing projects, threads, diffs, approvals and worktrees. T3 Code is pinned as a submodule. | Its README describes durable agent turns and container-hosted CLI harnesses, including Claude Code, Codex, OpenCode and pi. This could inform cloud hosting while following a pinned T3 Code upstream; it calls the deployment experimental. | **README worth a look**: cloud hosting for T3 Code bears on a named need; its upstream is a pinned submodule and its README calls the deployment experimental. |
| felinics/Memoh | LICENSE: AGPL-3.0; Go; 2,836 stars; pushed 2026-12-03 | each agent has a dedicated cloud computer with filesystem, desktop, browser, network and long-term memory. It can host Claude Code and Codex, offers a hosted service, and has a self-hosted stack. | Its README describes a cloud computer per agent with long-term memory and Docker Compose self-hosting. This could inform named agents that persist beyond a session and cloud deployment. | **README worth a look**: persistent agent computers bear on cloud hosting and named agents with memory; those claims remain README-level here. |
| deeplethe/sandstorm | Apache-2.0; Rust; 5,633 stars; pushed 2026-12-02 | A sandbox platform whose master keeps desired state in SQLite and places sandboxes on nodes, freezing or snapshotting idle ones. | Many idle agent sandboxes held on one machine, by its README. | **watch**: it bears only on the cost of running agents on cloud machines |
| ghuntley/overalls | MIT; Elixir; 1,674 stars; pushed 2026-11-26 | A self-hosted platform of persistent Firecracker machines with a built-in agent, and Claude Code and Codex pre-installed. | Its README says no API keys sit on the machines, every token is counted, and machines are shared with coworkers. | **watch**: cloud machines shared by several people with token counting would bear on three needs, but its README calls it a research preview not for use |
| cloudflare/sandbox-sdk | Apache-2.0 (packages/sandbox/LICENSE; GitHub reports NOASSERTION); TypeScript; 1,176 stars; pushed 2026-12-01 | A Cloudflare SDK that runs a Linux container per user, task or session as a Durable Object. | Its package README says the Worker decides which hosts a sandbox reaches and which credentials stay out of it, and backs directories up to R2. | **watch**: a sandbox per task on cloud infrastructure, but only on Cloudflare's platform |
| Katakate/k7 | Apache-2.0; Python; 822 stars; pushed 2026-11-29 | Self-hosted VM sandboxes on Kubernetes (K3s, Kata, Firecracker) with warm fork and pause and resume. | VM-isolated sandboxes on a cluster the owner runs, by its README. | **watch**: cloud infrastructure only, and the warm pool read in kubernetes-sigs/agent-sandbox covers the idea |
| madarco/agentbox | MIT; TypeScript; 590 stars; pushed 2026-12-02 | Moves a project with its Claude Code, Codex or OpenCode settings into a VM, local or at a cloud provider, with checkpoints. | Harness settings carried into cloud VMs from several providers, with git push kept on the local machine, by its README. | **watch**: cloud running for one person; it serves no shared need yet |
| orka-agents/orka | MIT; Go; 52 stars; pushed 2026-12-02 | Its README says it runs a YAML Task as a pod on Kubernetes (a model call, Codex, Claude Code, Copilot CLI or OpenCode on a repository ending in a pull request), with model keys kept in the cluster; experimental and governed by Microsoft policy until donated. | Model keys held by the platform for four harnesses run as cluster Tasks. | **watch**: for cloud running of four harnesses with keys held by the platform, but experimental by its README and its cost counting not confirmed; runs as cluster resources are read in code in kelos-dev/kelos |
| agenttier/agenttier | Apache-2.0; Go; 46 stars; pushed 2026-10-18 | Its README says it is a Kubernetes operator that gives each agent or developer a sandbox pod with its own volume, network isolation and a browser terminal, on AWS EKS or a local kind cluster. | A stop that keeps the volume and deletes the pod, and a clone by volume snapshot, by its README. | **watch**: for running on cloud infrastructure; Paperclip already restores remote workspace snapshots into the next sandbox and captures sandbox images, so only the kept volume on stop and the clone by volume snapshot are new, and its Claude Code template targets AWS Bedrock only |
| shaharia-lab/agento | MIT; Rust; 34 stars; pushed 2026-12-01 | Its README says it is a desktop app for macOS, Windows and Linux that reads the session files Claude Code writes and turns them into cost analytics and a searchable, replayable history of every run, and that lets the user build agents, chat with them, schedule them and connect them to tools, all run through the Claude Code CLI. | Its README says it counts cost per session from Claude Code's own files, with no API key or account. | **watch**: it bears on the need for cost per task, but by its README it reads only Claude Code sessions and counts per session, not per task; the agent builder is secondary |
| RuslanGabbasov/temporality | Apache-2.0; Go; 15 stars; pushed 2026-12-02 | Its README (in Russian) says it is a Go runtime on Temporal with a chat and trace interface, permissions, confirmations, approval of documents by people, and a journal projected into knowledge and hints for later runs. | A journal of agent actions projected into knowledge, skills and hints for the next runs, by its README. | **watch**: for a memory of episodes and lessons, its README describes experience fed back into later runs and approval of documents by people, but gives no detail of how a lesson is drawn or reviewed |
| gratefulagents/gratefulagents | AGPL-3.0; Go; 4 stars; pushed 2026-12-02 | Its README says it is a control plane with a Kubernetes controller, dashboard, desktop client and resources (AgentRun, Project, GitHubRepository, LinearProject, SlackAgent, Cron) running agents in kubernetes-sigs/agent-sandbox; early development. | Projects, repositories and triggers as cluster resources reconciled by a controller. | **watch**: for cloud running with a desktop client, but its README says early development and which harnesses it runs is not confirmed; runs as cluster resources with triggers are read in code in kelos-dev/kelos |
| HazyForge/anvil-agents | Apache-2.0; Go; 2 stars; pushed 2026-11-30 | Its README says it is a Kubernetes controller that turns declarative runs into Jobs for Codex, OpenCode, Hermes, OpenClaw, Grok Build, Pi or custom harnesses, with reusable run profiles carrying role and policy and memory on data volumes. | Agents by role as composable profiles across harnesses, as cluster resources. | **watch**: for agents used by role across harnesses, but Claude Code is not among its harnesses, and layered agent configuration is read in code in kelos-dev/kelos |
| mgalgs/fork-sandbox | MIT; Shell; 2 stars; pushed 2026-12-02 | Its README says it is skills and tools that run one agent per handoff in a sandbox (bubblewrap, containers or Kubernetes) returning a branch and an outbox, for Claude, Codex and Pi, with agents that keep standing instructions and mailboxes. | Named agents with standing instructions that work asynchronously by mail, with a cost quoted per review round. | **watch**: named agents with standing instructions across three harnesses bear on the owner's named agents, but its README describes skills and scripts, not a service several people use |
| checkfu/checkfu | Apache-2.0; TypeScript; 1 stars; pushed 2026-12-03 | Its README says it is a managed-agent service deployed into the user's own Cloudflare account (Workers, Durable Objects, D1, R2) with an API, SDK, CLI, MCP server and dashboard. | A choice of harness per turn and memory stores mounted as files, by its README; agents as versioned files are close to Paperclip's company package and configuration history. | **watch**: for cloud running and named agents, but its harness list names Pi, OpenCode and others, not Claude Code or Codex, and Paperclip already has a Cloudflare sandbox provider |

### Skipped

| Repository | Licence, language, stars, activity dates | What its README says it does | Why it is skipped |
|---|---|---|---|
| QuantumNous/new-api | AGPL-3.0; Go; 52,925 stars; pushed 2026-12-02 | Its README says it is a self-hosted AI gateway for applications, agents and teams with upstream channels, users with quotas or subscriptions, usage logs, cache accounting and expression-based pricing. | for cost per task its unit is the user and key; quotas at a gateway are read in code in three gateways of this family |
| comet-ml/opik | Apache-2.0; Java; 23,553 stars; pushed 2026-12-03 | Its README says it is an LLM observability and evaluation platform from Comet with tracing, datasets, evaluations and an optimizer that tunes prompts and tools from logged traces; Claude Code and Codex can read traces through MCP. | for dreaming tasks its optimizer works on LLM application traces, not coding-agent sessions; Paperclip's Reflection Coach proposes instruction changes from past runs that a person accepts |
| NVIDIA/NemoClaw | Apache-2.0; TypeScript; 23,138 stars; pushed 2026-12-03 | Its README says it is a reference stack that runs OpenClaw, Hermes or Deep Agents Code inside NVIDIA OpenShell sandboxes with managed inference and network policy. | for sandboxed cloud runs it supports OpenClaw, Hermes and Deep Agents Code, not Claude Code or Codex, and egress-ruled sandboxes are Paperclip's sandbox provider plugins |
| e2b-dev/E2B | Apache-2.0; Python; 15,105 stars; pushed 2026-12-02 | Cloud sandboxes for agent code with SDKs; its README starts from an API key for the hosted service. | it serves cloud running only as a provider, and the factory can already reach it through Paperclip's sandbox plugins |
| Wei-Shaw/claude-relay-service | MIT; JavaScript; 12,852 stars; pushed 2026-12-03 | Its README says it is a relay that manages several Claude, Codex, Gemini and Antigravity accounts behind custom keys with usage per key; it presents sharing a Claude Max subscription among friends as a use. | its core is sharing subscriptions among people, which raises provider-terms risk, and its unit is the key |
| getagentseal/codeburn | MIT; TypeScript; 11,982 stars; pushed 2026-12-02 | Its README says it is a local tool that reads the session files of Claude Code, Codex, Cursor and about 37 tools and prices every token by tool, model, project and kind of activity inferred from the session. | for cost per task its unit is a kind of activity, not a task; reading many harnesses' logs is read in code in ccusage/ccusage |
| maximhq/bifrost | Apache-2.0; Go; 10,167 stars; pushed 2026-12-02 | An AI gateway over 23 or more model providers behind one OpenAI-compatible API, with virtual keys, budgets, caching and an MCP gateway. | for cost per task, budgets per key, tag or label at a model gateway are read in code in BerriAI/litellm, ENTERPILOT/GoModel and kittors/CliRelay, and its README shows nothing beyond them; its README places some governance features in enterprise deployments |
| superradcompany/microsandbox | Apache-2.0; Rust; 9,294 stars; pushed 2026-12-02 | Local microVM sandboxes with fork, snapshot and secrets kept out of the VM. | infrastructure only; no need served |
| withastro/flue | Apache-2.0; TypeScript; 8,716 stars; pushed 2026-11-18 | Its README says it is a TypeScript framework for writing agents as functions with a model, sandbox, skills and tools, deployable to Node, Cloudflare Workers, CI or Daytona. | for cloud running it is a harness for building new agents, not a way to run Claude Code, Codex or other existing harnesses |
| mnfst/llm-gateway | MIT; a paid hosted version exists; TypeScript; 7,670 stars; pushed 2026-12-02 | Its README says it is one OpenAI-compatible endpoint over API keys, subscriptions and local models with routing, full body logs, spend tracking and limits; Docker with PostgreSQL; a hosted version exists. | for cost per task its unit is the key; spend limits at a gateway are read in code in three gateways of this family |
| anthropics/sandbox-runtime | Apache-2.0; TypeScript; 7,377 stars; pushed 2026-12-02 | Restricts the files and network of any process at the operating-system level, without a container; a research preview. | isolation on one machine only |
| smol-machines/smolvm | Apache-2.0; Rust; 7,278 stars; pushed 2026-12-02 | Embeddable, branchable microVMs for local sandboxes. | infrastructure only; no need served |
| rivet-dev/rivet | Apache-2.0; Rust; 7,010 stars; pushed 2026-12-03 | Its README says it is an orchestrator of long-lived actors in Rust, each with in-memory state, a SQLite database on S3, scheduling and hibernation when idle. | for cloud running it runs no harness, and it is not on PostgreSQL, so it fails the one-backend need; rivet-dev/agents is the row that runs harnesses |
| agentgateway/agentgateway | Apache-2.0; Rust; 6,605 stars; pushed 2026-12-03 | Its README says it is a proxy for MCP, A2A and model traffic with budgets and spend controls, failover, JWT, API-key and OAuth auth, CEL-based access rules and OpenTelemetry, standalone or with a Kubernetes controller. | for cost per task, budgets at the model hop are read in code in BerriAI/litellm, ENTERPILOT/GoModel and kittors/CliRelay, and its tool and agent-to-agent rules are per network identity, not per task or named agent of a factory |
| kenn-io/agentsview | MIT; Go; 6,596 stars; pushed 2026-12-03 | Its README says it is a local server, CLI and desktop app that syncs the session files of several dozen coding agents into SQLite or PostgreSQL for search, browsing and cost reports. | for cost per task it counts per session and day; T3 Code already reads token usage from eight harnesses' histories and Paperclip counts per task, so it adds only more harnesses read |
| Helicone/helicone | Apache-2.0; TypeScript; 6,302 stars; pushed 2026-11-26 | Its README says it is an LLM observability platform and gateway: request logs with cost, sessions for agents, a price database of 300+ models and a query API. | for cost per task its unit is the request and session; cost at the hop is read in code in langfuse/langfuse and BerriAI/litellm, and T3 Code already prices from LiteLLM's table |
| junhoyeo/tokscale | MIT; Rust; 5,940 stars; pushed 2026-12-02 | Its README says it is a CLI and dashboard for token usage and cost across OpenCode, Claude Code, Codex, Copilot, Cursor, Gemini, Amp, Pi and others by session, project and agent. | for cost per task its unit is the session or project; reading many harnesses' logs is read in code in ccusage/ccusage |
| looplj/axonhub | Apache-2.0 and LGPL-3.0 (licence section of its README); Go; 5,511 stars; pushed 2026-12-02 | Its README says it is a self-hosted AI gateway converting between SDKs and providers, with client keys, thread-level request tracing and usage tracking with budgets; mostly Chinese. | for cost per task, grouping calls by the harness's own session or thread is read in code in ENTERPILOT/GoModel and BerriAI/litellm; its budget scope is not confirmed |
| arcboxlabs/arcbox | Apache-2.0 (GitHub); its README says MIT or Apache-2.0; Rust; 4,242 stars; pushed 2026-11-30 | A container and VM runtime for macOS in Rust, with agent sandboxes as one kind of workload. | local runtime; no need served |
| dagger/container-use | Apache-2.0; Go; 4,112 stars; pushed 2026-11-14 | An MCP server and CLI that gives each agent a container on its own git branch. | isolation on one machine only; early development by its README |
| ding113/claude-code-hub | MIT; TypeScript; 3,397 stars; pushed 2026-11-18 | Its README says it is an API relay for teams in front of Claude- and OpenAI-compatible providers with weighted routing, per-key rate limits, money quotas over 5 hours, a week and a month, a request log by user and a spend leaderboard; it is being rewritten under AGPL. | for cost per task its unit is the key or user; per-key quotas over periods are read in code in kittors/CliRelay, and its README announces a rewrite as another product |
| openlit/openlit | Apache-2.0; TypeScript; 3,127 stars; pushed 2026-12-02 | Its README says it is an OpenTelemetry-based observability server for LLM applications and coding agents: traces, evaluations, guardrails, a prompt hub and cost monitoring. | for cost per task it traces calls and sessions, not tasks, and Paperclip already exports runs to any OTLP endpoint |
| boxlite-ai/boxlite | Apache-2.0; TypeScript; 2,731 stars; pushed 2026-12-02 | An embeddable micro-VM that runs any OCI image and keeps its state across turns. | an execution primitive; its secret injection adds nothing to the vault read in opensandbox-group/OpenSandbox |
| CoderLuii/HolyClaude | MIT; JavaScript; 2,687 stars; pushed 2026-12-02 | Its README says it is one Docker image with Claude Code, a third-party web UI, a headless browser and other agent CLIs for one person on a server. | for cloud running it is one container for one user with no tasks, roles, people or cost, and Paperclip's own image already installs Claude Code, Codex, OpenCode, Gemini CLI and Kimi Code |
| earendil-works/gondolin | Apache-2.0; Rust; 2,500 stars; pushed 2026-11-27 | Local Linux micro-VMs whose network and file access a host-side JavaScript policy controls. | local; its host-bound secrets add nothing to the vault read in opensandbox-group/OpenSandbox |
| openmeterio/openmeter | Apache-2.0; Go; 2,484 stars; pushed 2026-12-03 | Its README says it is metering and usage-based billing infrastructure: CloudEvents ingested, usage attributed to customers and aggregated, entitlement balances, rating and invoicing; beta. | for cost per task it knows nothing of agents, and the Symphony already stores tokens per task in its own database |
| theagentrouter/agent-router | Apache-2.0; Go; 2,483 stars; pushed 2026-12-02 | Its README says it is the Envoy AI Gateway project renamed: an OpenAI-compatible router for models and MCP servers on Envoy Gateway with credentials, quotas and failover held by platform teams. | for cost per task its quotas are per route and client, and budgets at the model hop are read in code in three gateways of this family |
| CelestoAI/celesto | Apache-2.0; Python; 2,242 stars; pushed 2026-12-02 | Lightweight VMs for agents, run locally or in its hosted cloud. | an execution primitive; cloud use goes through its own hosted service |
| kunchenguid/treehouse | MIT; Go; 1,979 stars; pushed 2026-11-30 | Keeps a pool of reusable worktrees with dependencies and build caches for agents on one machine. | speed on one machine; no need served |
| diggerhq/opencomputer | Apache-2.0; TypeScript; 1,977 stars; pushed 2026-12-03 | Its README says a team mentions one agent in a Slack thread; each session runs Claude Code, Codex or OpenCode in rootless Podman on one VM and ends as a pull request. | for several people and cloud running, one agent mentioned in a Slack thread that a team watches and steers is what Paperclip's Slack chat already does (mentions, streamed replies, people linked to members), and keeping session state off the machine is Paperclip's harness home backups |
| sun168567/cc-desk-tunnel | Apache-2.0; TypeScript; 1,473 stars; pushed 2026-12-02 | Its README says it runs Claude Code on one Linux server and makes each of a person's computers an executor over an outbound tunnel; approval cards name the machine an action runs on. | one harness (Claude Code), so it fails several harnesses |
| hoangsonww/Claude-Code-Agent-Monitor | MIT; TypeScript; 1,229 stars; pushed 2026-11-29 | Its README says it is a local dashboard and desktop app that reads Claude Code, Cursor and Codex sessions through hooks and transcripts and shows conversations, agent trees, tokens and estimated cost. | for cost per task it counts per session, and reading Claude Code, Cursor and Codex sessions for tokens is what T3 Code's usage scan does across eight harnesses |
| vndee/llm-sandbox | MIT; Python; 1,152 stars; pushed 2026-11-17 | A library that runs model-generated code in containers or local sandboxes, with an MCP server. | it runs generated code, not coding agents |
| beizhu-1209/AIHelms | GPL-3.0; Python; 1,045 stars; pushed 2026-11-27 | Its README says it is an enterprise AI gateway: one key per employee, budgets by person, department, project and model, cost per call, internal versus external pricing, and MCP and skill registries. | for cost per task its units are person, department and project; per-key and per-team budgets at a gateway are read in code in BerriAI/litellm |
| fencesandbox/fence | Apache-2.0; Go; 1,028 stars; pushed 2026-11-17 | Wraps commands in a sandbox that blocks network by default and limits files by rules. | isolation on one machine only |
| mozilla-ai/otari | Apache-2.0; Python; 1,009 stars; pushed 2026-12-03 | Its README says it is a self-hosted AI gateway from Mozilla.ai over 40+ providers with revocable keys scoped to user, workspace and model, budget checks before dispatch, members and a spend dashboard. | for cost per task its units are user, workspace and key; budgets before the call are read in code in three gateways of this family |
| ThinkWatchProject/ThinkWatch-Lite | MIT; the full ThinkWatch is BSL 1.1; TypeScript; 965 stars; pushed 2026-12-02 | Its README says it is a local gateway that rewrites each client's configuration (Claude Code, Codex, Pi, opencode and others) to point at it, records every request with cost and route, and swaps secrets for placeholders. | for settings across harnesses it covers only the model endpoint, and cost per request on one machine adds nothing to the gateways read in code; the full product is under BSL |
| superhq-ai/shuru | Apache-2.0; Rust; 909 stars; pushed 2026-11-15 | A local microVM sandbox for agents on macOS, with experimental Linux support. | isolation on one machine only |
| microsoft/nvx | MIT; Rust; 885 stars; pushed 2026-12-02 | A micro-VM sandbox on OpenVMM for untrusted workloads. | infrastructure only; no need served |
| coipond/coi | MIT; Go; 804 stars; pushed 2026-12-02 | Runs a coding tool in its own full-OS Incus container with root, systemd and Docker. | isolation on one machine only |
| seanbabalala/SiftGate | MIT; TypeScript; 679 stars; pushed 2026-11-23 | Its README says it is a self-hosted AI gateway for apps and coding agents with scoped keys and policy, budgets at global, namespace, team and key scope, price books with chargeback, and an audit trail without prompts. | for cost per task its units are team and key; budgets per key at a gateway are read in code in BerriAI/litellm |
| finbarr/yolobox | MIT; Go; 655 stars; pushed 2026-11-28 | Runs a coding agent with full permissions inside a container that does not mount the home folder. | isolation on one machine only |
| apache/casbin-gateway | Apache-2.0; Go; 654 stars; pushed 2026-11-25 | Its README says it is a desktop app and local server that lists the coding agents on a machine with their accounts and spend from their transcripts, relays them to many model vendors, and enforces a Casbin policy on every relayed request. | for named agents' permissions and cost it works for one machine; its spend is read from transcripts as T3 Code's usage scan does, and its rules govern models and providers, not a factory's agents |
| sandbaseai/sandbase-harness | Apache-2.0; TypeScript; 642 stars; pushed 2026-11-29 | Its README says it is a local-first agent runtime with a Managed Agents style API and console (agents, sessions, environments, vaults, memory stores), running its own model loop, not the vendor coding CLIs. | it runs its own model loop, not Claude Code or Codex, so it fails several harnesses |
| askalf/dario | MIT; JavaScript; 600 stars; pushed 2026-12-03 | Its README says it is one local endpoint that puts Claude and ChatGPT plan logins, an API key and other backends behind one URL for Claude Code and Codex, routes to the seat with headroom, prices every request and gives per-developer keys with limits. | its core is pooling plan seats among developers, which its README leaves to the user and provider's terms; per-key limits at a gateway are read in code in kittors/CliRelay |
| labring/aiproxy | MIT; Go; 573 stars; pushed 2026-12-02 | Its README says it is an AI gateway with OpenAI-, Anthropic- and Gemini-compatible protocols, groups with rate limits and usage quotas, per-group pricing and billing. | for cost per task its unit is the group; quotas at a gateway are read in code in three gateways of this family |
| HotRiceNoodles/CrossLink | Apache-2.0; budget console Enterprise; Go; 534 stars; pushed 2026-12-02 | Its README says it is a gateway translating between OpenAI, Anthropic and Responses APIs, with an MCP gateway, per-key and per-team budget limits and a cost dashboard; the budget console is an enterprise feature. | for cost per task its units are key and team; budgets at a gateway are read in code in BerriAI/litellm, and its budget console is enterprise |
| caidaoli/ccLoad | MIT; Go; 449 stars; pushed 2026-12-03 | Its README says it is a self-hosted gateway for Claude Code, Codex and Gemini with channels for API keys, relays and subscription logins, failover between them, a token per teammate with budget and concurrency limits, and an admin console. | for cost per task its unit is the teammate's token; per-key limits at a gateway, subscription traffic included, are read in code in kittors/CliRelay |
| imbue-ai/mngr | The saved root LICENSE is headed MIT License on line 3.; Python; 433 stars; pushed 2026-12-03 | Its README says it is a CLI on SSH, git and tmux that creates, messages, clones and destroys Claude Code, Codex or OpenCode agents locally, in Docker, on Modal or other hosts. | for cloud running, Paperclip already keeps remote workspaces as snapshots restored into the next sandbox, archives the harness home so a run continues elsewhere and runs on Modal and other providers; only forking a second agent from a snapshot is left, which the owner did not ask for |
| BerriAI/moyai | MIT; Python; 359 stars; pushed 2026-12-02 | Its README says it is a shared AI workspace from the company behind LiteLLM: chat with its own agent, durable execution on Temporal, microVM computers on Modal or AWS Lambda, users and accounting. | its agent is its own, not Claude Code or Codex, so it fails several harnesses, and Temporal would be a second backend |
| newsnowlabs/dockside | Apache-2.0; Python; 324 stars; pushed 2026-11-01 | Its README says it gives a team a devcontainer per branch with a browser IDE; Claude Code and Codex run inside, each AI session in its own container; outbound firewall controls are announced as coming. | for cloud running it hosts IDEs for people, not runs for a factory, and its agent firewall is not yet there |
| rossoctl/rossoctl | Apache-2.0; Python; 307 stars; pushed 2026-11-30 | Its README says it is the installer, console and documentation of a Kubernetes platform to run, connect and benchmark coding agents, whose runtime, proxy and event parts live in sibling repositories. | this repository is the installer; the parts that would serve cloud running and token counting are in sibling repositories not confirmed here |
| tobilg/ai-observer | MIT; Go; 301 stars; pushed 2026-11-21 | Its README says it is a single-binary OpenTelemetry backend for Claude Code, Gemini CLI, Codex, Copilot and OpenCode with token usage, cost and a dashboard builder. | for cost per task its unit is the session; Paperclip exports runs over OTLP and nijave/otel-agent-trace-connector normalises more harnesses |
| brig-sh/brig | Apache-2.0; Go; 288 stars; pushed 2026-12-02 | Runs one coding agent, such as Claude Code, in a microVM on the person's own machine. | isolation on one machine only |
| speakeasy-api/gram | AGPL-3.0 (GNU Affero General Public License text in LICENSE); Go; 282 stars; pushed 2026-12-03 | Its README says it is an MCP gateway (Speakeasy Control Plane, formerly Gram) that distributes MCP servers, skills and assistants to teams by identity-provider role, enforces policy on each action and reports token use and cost. | for permissions and cost it governs which people and teams reach which MCP tools and counts spend by team and session, not per task or named agent; Paperclip already counts cost per task and agent and relays assigned MCP tools with approvals |
| alibaba/loongsuite-pilot | Apache-2.0; TypeScript; 274 stars; pushed 2026-12-03 | Its README says it is a local telemetry collector that finds coding agents on a machine, reads their logs and sessions, normalises them into a GenAI event schema with token usage, and exports to JSONL, HTTP, OTLP or Alibaba Cloud SLS. | for cost per task it counts per session on one machine; one vocabulary for several harnesses' telemetry is nijave/otel-agent-trace-connector's idea, and Paperclip already exports runs over OTLP |
| talgent-work/workbench | Apache-2.0; Go; 265 stars; pushed 2026-12-01 | Its README says it is a managed-agent platform on Kubernetes that gives every person and program an agent running Claude Code in a VM-isolated sandbox, with token usage by person, Work and model. | one harness (Claude Code), so it fails several harnesses |
| aws-samples/remote-swe-agents | MIT-0; TypeScript; 243 stars; pushed 2026-10-06 | An AWS sample with one EC2 worker per agent session, started from Slack, GitHub issues or an API, with a cost view. | cloud running on AWS only, which sample-autonomous-cloud-coding-agents covers with budgets and memory as well |
| GetBusbar/busbar | Apache-2.0; Rust; 241 stars; pushed 2026-12-03 | Its README says it is a self-hosted Rust binary between agents and models, MCP tools and A2A agents with six wire protocols, virtual keys, group budgets, credentials kept at the boundary and per-request audit hooks. | for cost per task its budgets are per key and group; budgets at the model hop are read in code in three gateways of this family |
| vercel/sandbox | Apache-2.0; TypeScript; 237 stars; pushed 2026-12-02 | The SDK and CLI for Vercel's hosted Firecracker sandboxes. | a client for one vendor's hosted sandboxes |
| Piebald-AI/splitrail | MIT; Rust; 232 stars; pushed 2026-11-26 | Its README says it is a token usage and cost tracker for Gemini CLI, Qwen Code, Claude Code, Codex, Cline, Roo Code, Kilo Code, Copilot and others. | for cost per task its unit is the session; reading many harnesses' logs is read in code in ccusage/ccusage |
| matank001/clodfarm | MIT; Python; 224 stars; pushed 2026-10-23 | A container of Claude Code agents that builds, deploys and sells apps, pacing itself on each account's weekly limit. | one harness, and its purpose (running a small business) is outside the needs |
| mattolson/agent-sandbox | MIT; Python; 215 stars; pushed 2026-11-21 | A local Docker sandbox for coding agents with egress rules and secret injection at a sidecar proxy; early stage. | local; the proxy idea is read in code in opensandbox-group/OpenSandbox |
| pi-pod/pipod | AGPL-3.0; TypeScript; 169 stars; pushed 2026-12-02 | A self-hosted control plane that runs Pi sessions in remote containers, with OIDC sign-in and phone apps. | one harness (Pi), so it fails the need for several harnesses |
| luoyuctl/agenttrace | MIT; Rust; 159 stars; pushed 2026-11-30 | A local terminal tool that reads many harnesses' session logs and reports cost, tokens, time and slow tool calls. | cost from local logs adds nothing to the rules read in ccusage/ccusage, and its unit is the session, not the task |
| splunk/token-meter | MIT; Python; 159 stars; pushed 2026-12-02 | Its README says it is a local usage and cost dashboard from Splunk for Claude, Codex, Cursor, OpenCode, Kiro, Pi, Antigravity and Grok, per session, with estimates labelled. | for cost per task its unit is the session; reading many harnesses' logs is read in code in ccusage/ccusage |
| using-system/otelyssey | MIT; Python; 155 stars; pushed 2026-12-03 | Its README says it is a marketplace of OpenTelemetry plugins in the Agent Plugins format for Claude Code, Copilot, Codex and others, checked and followed nightly. | whether its plugins export token and cost data for each harness is not confirmed, and it counts nothing per task |
| juliantanx/aiusage | MIT; TypeScript; 148 stars; pushed 2026-11-30 | Its README says it is a local usage tracker for 20+ coding tools with tokens, cost, sessions and quota pressure, optional sync through GitHub or object storage, and an optional public leaderboard. | for cost per task its unit is the session and day; reading many harnesses' logs is read in code in ccusage/ccusage |
| pullrun/pullrun | Apache-2.0; Rust; 138 stars; pushed 2026-12-02 | A sandbox runtime that boots any OCI image as a microVM or container, with snapshots and an MCP server. | infrastructure only; no need served |
| ambient-code/platform | MIT; Go; 133 stars; pushed 2026-11-20 | Its README says it is a Kubernetes platform where each agentic session becomes a Job running the Claude Code CLI, with a web front end, an operator, GitHub and GitLab integration and roles. | one harness (Claude Code), so it fails several harnesses; sessions as Kubernetes resources are read in code in kelos-dev/kelos |
| nickelsec/bough | MIT; Go; 133 stars; pushed 2026-11-18 | Its README says it reads Claude Code, Codex and Pi history with the git history, splits the work into tasks, marks tasks that ended in a commit and prices each one; no network. | for cost per task it infers tasks that nobody declared; the factory declares its tasks, and the Symphony already prices landed work |
| tma1-ai/tma1 | Apache-2.0; Go; 125 stars; pushed 2026-11-26 | Its README says it is local observability for agents over GreptimeDB with adapters for Claude Code and Codex; before each turn it gives the agent a block of what it did this session, files changed and whether the build is broken. | its record feeds the same session on one machine; it adds nothing to a memory across tasks or to cost per task |
| jklthinking/retinue | AGPL-3.0 (GNU Affero General Public License text in LICENSE); Python; 115 stars; pushed 2026-10-22 | Its README says it is a self-hosted task board for people and agents with one holder per card, an append-only receipt chain and usage shown per task by device and model source. | for cost per task its coverage marking is the Symphony's floor on a task's cost, Claude and Codex quota windows are in Paperclip, T3 Code and Orkas, and its single holder and append-only history are in the Symphony's board; only extra quota providers are left |
| AIAgentAndy/DeepAA | MIT; TypeScript; 110 stars; pushed 2026-11-24 | Its README says it is a local gateway and analytics tool for Codex, Claude Code, DeepSeek Harness and others that traces calls by task, sub-thread, turn and step and prices each request with the formula shown. | for cost per task, a local gateway on one machine adds nothing to the gateways read in code (BerriAI/litellm, ENTERPILOT/GoModel, kittors/CliRelay), and the Symphony and Paperclip already count per task |
| AndrewDryga/coop | MIT; Go; 100 stars; pushed 2026-12-02 | Runs Claude Code, Codex, Gemini CLI or Grok in a local container without the person's secrets, with a task queue worked through overnight. | one person's machine; it serves no cloud, people or cost need |
| mistlehq/mistle | MIT; TypeScript; 95 stars; pushed 2026-10-02 | Its README says it is a platform for background coding agents in Docker or E2B sandboxes with GitHub, Slack and OpenAI integrations, sessions with a diff view, credential brokering and attribution of work to people's external accounts. | for several people and cloud running, brokered credentials are read in code in three projects of this family, and work attributed to its author in open-inspect/background-agents |
| langgenius/mosoo-agent-driver | Apache-2.0; TypeScript; 82 stars; pushed 2026-11-10 | Its README says it is the in-sandbox driver of langgenius/mosoo: it dials out to the control plane over a WebSocket and drives one session through one protocol over Codex app-server, the Claude Agent SDK, ACP and Pi RPC. | it is a part of langgenius/mosoo (a row of this family) and adds no need of its own; Paperclip's runner daemon also dials back to its server |
| tokentopapp/tokentop | MIT; TypeScript; 77 stars; pushed 2026-11-30 | Its README says it is a terminal monitor of token usage and spend across eleven providers and eight coding agents, with budget warnings and plugins. | for cost per task its unit is the session; reading many harnesses' logs is read in code in ccusage/ccusage |
| newrelic-experimental/preflight | Apache-2.0; team features need the hosted New Relic service; TypeScript; 69 stars; pushed 2026-12-02 | Its README says it captures each file read, edit and command of Claude Code, Codex, opencode, Pi and others through hooks and an MCP server and shows spend per session, an efficiency score per task and anti-patterns; team views need a New Relic account. | the open part is one person's local dashboard; detection of repeated calls is in Orkas's agent loop and the team views are in a hosted service |
| thrashr888/agentkernel | MIT; Rust; 63 stars; pushed 2026-12-01 | Its README says it runs commands and coding-agent sessions (Claude Code, Codex, Gemini, OpenCode) in microVMs or containers, with backends for local runtimes, Kubernetes pods and Nomad with warm pools. | a sandbox layer with no task, cost or people; warm pools are read in code in kubernetes-sigs/agent-sandbox |
| numtide/claudebox | MIT (stated in the README; no LICENSE file); JavaScript; 62 stars; pushed 2026-10-13 | Opens a Claude Code project in a lightweight sandbox that hides the home folder. | one harness, and its README says it is not a security boundary |
| logicplanes/kaeso | MIT; Rust; 62 stars; pushed 2026-12-03 | Its README says it is a self-hosted Rust AI gateway on PostgreSQL, ClickHouse and Valkey with spend, token and rate limits per project, member, service account or key checked before the call, SSO, SCIM and roles. | for cost per task its units are project, member and key; it is eliasbiondo/antirion's shape with ClickHouse as a further store |
| agentserver/agentserver | Apache-2.0; Go; 50 stars; pushed 2026-10-14 | Its README says it is a control plane that enrolls laptops, servers and cloud sandboxes and drives Codex sessions on them from a web UI, the Codex client, a notebook or chat apps, with an LLM proxy, quotas per workspace and an audit log. | it is built around Codex, so it fails the need for several harnesses, and its sandbox, proxy and quota parts are in Paperclip's environments and agent credentials |
| yaojingang/boss-ai | Apache-2.0; TypeScript; 49 stars; pushed 2026-12-01 | Its README says (Chinese docs) it is a team ledger of AI work: Codex and Claude Code logs summed by session and model, tasks linked to commits and pull requests, daily reports confirmed by a person, OKRs and budget alerts. | for cost per task it counts per person and goal from local logs; tasks, goals and cost per task are in the Symphony and Paperclip |
| Azure/kars | MIT; Rust; 47 stars; pushed 2026-12-02 | Its README says it is a reference stack for agents on Kubernetes: a hardened sandbox pod per agent with no network of its own and a Rust inference router that holds credentials and enforces identity, token budget, tool policy and an audit chain; not an officially supported Microsoft product. | for several harnesses it shows OpenClaw and Hermes, not Claude Code or Codex; routers that hold credentials and budgets are read in code in runkora/kora and BerriAI/litellm |
| eliransu/enterplace | MIT outside enterprise/, which is under other terms (GitHub reports NOASSERTION); Rust; 47 stars; pushed 2026-11-29 | Its README says it is a Rust AI gateway that coding agents call with a personal key; a policy file decides which person or team may use which model within what budget, each decision goes to a hash-chained audit log, and PostgreSQL is optional. | for cost per task its units are person and team; per-person and per-team refusal at the model call is read in code in BerriAI/litellm, and an enterprise folder is under other terms |
| vakovalskii/paddock | MIT; TypeScript; 34 stars; pushed 2026-10-30 | Its README says it is a web cockpit giving each user an isolated harness container (Codex app-server today) with egress through a proxy chain, four chats side by side, approval cards, a diff panel and TOTP sign-in. | it runs Codex only today, so it fails several harnesses |
| adziendziolD/cocoon | MIT; TypeScript; 31 stars; pushed 2026-12-01 | Its README says it is a Node.js control plane that runs Claude Code, Codex or any CLI in one Docker sandbox per workspace, with a web UI, an MCP server, an egress proxy, a credential proxy, users and roles, and a diff viewer. | for cloud running and several people, placeholder credentials at the egress are read in code in opensandbox-group/OpenSandbox, google/ax and runkora/kora, and sandboxed runs with members are in Paperclip; it runs on one Docker host |
| robbin/agent-relay | MIT; Shell; 29 stars; pushed 2026-10-23 | Its README says it hands tasks between local and cloud agents as one Markdown file per task in a private git repository, with a webhook and a local runner. | one person's handoff; the Symphony's board already keeps tasks and Paperclip reaches remote runners |
| antgroup/ai-vision | Apache-2.0; Python; 27 stars; pushed 2026-12-03 | Its README says it is a self-hosted agent observability platform: a plugin for Codex, Claude Code or OpenClaw records traces with tokens and cost, compares runs of the same task, and scheduled rule checks flag problems. | for cost per task its unit is the trace; trace-based cost is read in code in langfuse/langfuse, and Paperclip records runs with token usage and exports them over OpenTelemetry |
| NexusFox88/Hexagon | Apache-2.0; TypeScript; 23 stars; pushed 2026-11-30 | Its README says it is a headless control plane with Sessions, Runs and persisted events over REST and SDKs, each Session binding a cloud sandbox, a versioned harness (Pi and OpenCode built in, others as OCI templates) and a model endpoint, on PostgreSQL. | for cloud running, a session API in front of sandboxes is the shape read in code in MiniMax-AI/OpenAgentCore; Claude Code and Codex come only as templates |
| yourbuddyconner/valet | MIT; TypeScript; 21 stars; pushed 2026-10-19 | Its README says it is an AI coworker with a hosted workstation per session in a Modal sandbox running OpenCode, with GitHub sign-in, team roles and shared sessions on Cloudflare. | one harness (OpenCode), so it fails several harnesses |
| Xustalis/OpenPanda | AGPL-3.0; Go; 18 stars; pushed 2026-12-02 | Its README says it is a peer-to-peer dispatch layer across one person's machines that splits an instruction into stages and routes each to the node and agent CLI best suited, with adapters for ten harnesses. | one person's machines; it adds nothing to a board, people or cost per task |
| lonetis/agentor | MIT; TypeScript; 17 stars; pushed 2026-11-09 | Its README says it starts Claude Code, Codex and Antigravity workers in Docker containers with a terminal, browser VS Code and a desktop; people sign in with roles and keep their own agent logins; it shows subscription windows. | for several people it adds per-person containers on one Docker host, and nothing to a board or cost per task |
| managoat/managoat | Apache-2.0; Elixir; 16 stars; pushed 2026-11-24 | Its README says it is an Elixir service that runs Claude Code, Codex and Gemini CLI behind one HTTP API, each conversation on a machine parked between messages, with an egress broker so bound secrets never enter the sandbox, and a multiplayer workbench. | for cloud running, secrets held at the egress are read in code in opensandbox-group/OpenSandbox, google/ax and runkora/kora, and idle suspend per session in kelos-dev/kelos |
| ConfabulousDev/confab-web | MIT; Go; 15 stars; pushed 2026-12-03 | Its README says it is self-hosted session management for Claude Code and Codex sessions with cost tracking, AI recaps, sharing and team sign-in by password, OAuth or OIDC, on PostgreSQL and MinIO. | for cost per task it counts per session and person; it runs no agent, and people with sign-in are already in the Symphony and Paperclip |
| KONFeature/atelier | MIT; TypeScript; 15 stars; pushed 2026-12-01 | Its README says it is self-hosted sandboxes for coding agents, each a Kata VM on Kubernetes with a repository and OpenCode or pi over ACP, paused when idle, booted from prebuilt snapshots, with a review inbox and org toolboxes. | for several harnesses it names OpenCode and pi, not Claude Code or Codex; idle suspend per session is read in code in kelos-dev/kelos |
| traceroost/core | MIT; the team view is hosted; TypeScript; 15 stars; pushed 2026-11-30 | Its README says it monitors Claude Code, Codex, Copilot, OpenCode, Cursor and Antigravity from their traces and logs, flags stuck agents by sixteen signals and suggests additions to CLAUDE.md or AGENTS.md; the team view is a hosted service. | for dreaming, lessons drawn into instructions are Paperclip's Reflection Coach and Orkas's reflection, and the team cost view is hosted |
| edgestorage/task-handoff | Apache-2.0; TypeScript; 13 stars; pushed 2026-12-02 | Its README says it is a self-hosted control plane over many machines that runs Codex and OpenCode sessions in Docker instances, with approvals in chat platforms, a mobile client and remote desktop. | for several harnesses it runs Codex and OpenCode only (its README says Claude is not a first-class kernel), and its multi-machine runs and chat approvals are Paperclip's SSH and sandbox targets and Slack or Telegram question cards |
| kingsoftcloud/agentkit-studio | Apache-2.0; JavaScript; 13 stars; pushed 2026-12-03 | Its README says it is a DeepSeek Harness plugin and desktop app from Kingsoft Cloud for agent authoring with revisions, conversations on several runtimes, and deployment to the vendor's cloud control plane. | for cloud running its deployment needs Kingsoft Cloud credentials, and agent configuration history is in Paperclip |
| SECBLOK/belay | AGPL-3.0; Rust; 12 stars; pushed 2026-12-01 | Its README says it detects the coding agents installed on a machine, blocks destructive commands and secret leaks by pattern rules and escalates ambiguous calls to a one-tap allow or deny on a terminal, desktop or phone. | a security tool for one machine; one rule set across harnesses is the idea of prismorsec/prismor and intutic/intutic, rows of this family |
| happy520ai/unified-ai-system | Apache-2.0; JavaScript; 10 stars; pushed 2026-11-28 | Its README says it is a self-hosted model gateway and MCP server with virtual keys, token budgets per key, a response cache and a hash-chained audit trail. | for cost per task it budgets per virtual key at a model gateway, which harnesses signed in with a subscription bypass; budgets per key at a gateway are read in code in BerriAI/litellm and kittors/CliRelay |
| different-ai/differently | Apache-2.0; Go; 10 stars; pushed 2026-12-03 | Its README says it is a Go control plane with one sandbox API (create, exec, files, snapshots, fork) placing each sandbox on OpenSandbox, Daytona, Freestyle or experimental adapters, with tenancy, quotas and policy. | for cloud running it is a layer over opensandbox-group/OpenSandbox (read in code) and other providers, with nothing per task or harness; Paperclip already reaches nine sandbox providers |
| alcove-ai/alcove | Apache-2.0; Go; 9 stars; pushed 2026-11-23 | Its README says it runs Claude Code in an ephemeral, network-isolated container per task (Kubernetes Job or podman), with an auth proxy that injects credentials, task definitions in git, and PostgreSQL for transcripts, proxy logs and audit. | one harness (Claude Code), so it fails several harnesses; containers per task with credentials injected outside are read in code in runkora/kora and google/ax |
| hyperstructure/fctl | MIT; Rust; 9 stars; pushed 2026-12-02 | Its README says it runs Claude Code agents in sandboxes on runners a team connects, with sessions followed and steered from a web app, terminal or phone and shared with a team; control plane hosted or self-hosted. | one harness (Claude Code), so it fails several harnesses; runs on the owner's machines are Paperclip's SSH and sandbox targets |
| cookie-zl/colony-agents | Apache-2.0; JavaScript; 8 stars; pushed 2026-11-25 | Its README says (Chinese docs) it deploys DeepSeek Harness to the cloud as one tenant-isolated instance per team, with accounts, roles, idle sleep and a versioned skills and MCP market per team. | one harness (DeepSeek Harness), so it fails several harnesses; tenant stacks are in Paperclip's hosted profile |
| padurets/Quotum | MIT; TypeScript; 8 stars; pushed 2026-12-02 | Its README says it is a hub and per-machine agent that show how much of Claude Code, Codex and Antigravity subscription windows is left on every machine, for a person or a team, plus provider balances. | it counts quota windows, not cost per task; Paperclip, T3 Code and Orkas read the windows for their own logins |
| softcane/managed-agents-operator | Apache-2.0; Go; 7 stars; pushed 2026-11-01 | Found as softcane/codex-session-operator, which answers with the same head. Its README says it is a Kubernetes operator and gateway for OpenAI coding agents where OpenAI runs the loop and codex exec-server runs commands in a cluster workspace; alpha. | it needs OpenAI's Agents API and runs Codex only, so it fails several harnesses |
| AhmadMasry/claude-self-hosted-environment-operator | Apache-2.0; Go; 6 stars; pushed 2026-12-02 | Its README says it is a Kubernetes operator for Claude Code self-hosted environments registered in claude.ai, running a fixed fleet of runners or one hardened pod per session; pre-release. | one harness (Claude Code) under Anthropic's own control plane, so it adds a runner, not orchestration, and fails the need for several harnesses |
| raven-clown/transponder | Apache-2.0; Go; 6 stars; pushed 2026-12-03 | Its README says it is an LLM gateway in one Go binary with budgets per user from their OIDC token, roles, an audit log and replicas sharing budgets through PostgreSQL. | for cost per task its unit is the person; per-user budgets at a gateway are read in code in BerriAI/litellm |
| TheophileDiot/ai-cli-observability | Apache-2.0; Python; 6 stars; pushed 2026-11-18 | Its README says it is a Docker Compose stack that takes the built-in OpenTelemetry of Codex, Claude Code and Gemini CLI into VictoriaMetrics, VictoriaLogs and VictoriaTraces with Grafana and a pricing exporter. | for cost per task its unit is the session; the normalised vocabulary of nijave/otel-agent-trace-connector covers more harnesses |
| vise-sh/vise | MIT OR Apache-2.0; Rust; 6 stars; pushed 2026-11-16 | Its README says it is a Rust server on PostgreSQL with an OpenAPI API that schedules coding tasks onto enrolled hosts, each running a harness over ACP and returning a pull request, branch or event stream. | for cloud running, placing runs on hosts is what Paperclip's runner daemon does (server, SSH host or sandbox); vise does it over ACP in Rust, with no cost or board |
| KNambiarDJsc/Ration | MIT; Python; 5 stars; pushed 2026-10-13 | Its README says it is a CLI for Claude Code that replays the user's sessions under different auto-compact windows to pick the cheapest safe one, with a status line and stuck detection. | one harness (Claude Code) and one person; it tunes a setting, it counts no cost per task |
| sleuth-io/hetchy | Apache-2.0; Go; 5 stars; pushed 2026-11-14 | Its README says it starts or resumes a Daytona sandbox per request, runs Claude Code or Codex with an agent profile and opens a validated pull request with evidence attached. | for cloud running Paperclip already has a Daytona plugin; only the validation step is left |
| JaimeJunr/polyagent-mcp | MIT; TypeScript; 4 stars; pushed 2026-11-30 | Its README says it is an MCP server through which a main agent delegates to other coding-agent CLIs at three named levels placed on a cost and quality line, returning only the answer; Linux only. | for agents used by role, the Symphony already sets a model per role and Paperclip a harness per agent; this routes subtasks inside one session, not tasks on a board |
| jkugsiya/DeviceGate | MIT; TypeScript; 3 stars; pushed 2026-11-16 | Its README says it is a self-hosted gateway that gives each of one owner's machines a revocable token, limits and usage history on one Claude subscription; its README says not to share a plan with other people. | for cost per task its unit is the machine of one person, for one harness (Claude Code) |
| openagentix/openagentix | Apache-2.0; Go; 2 stars; pushed 2026-12-02 | Its README says it is a Kubernetes control plane where each agent gets its own gateway key with a token budget, MCP tool profiles, egress control, an A2A gate and policy-checked agent definitions. | it names no coding harness, so it fails several harnesses; per-agent budgets at a gateway are read in code in runkora/kora |
| sif-king/costgate | AGPL-3.0, with a separate commercial licence offered; JavaScript; 2 stars; pushed 2026-12-02 | Its README says (Chinese docs) it is a local gateway that Claude Code, Codex, Cursor and others point at, keeping plain-text ledgers of requests with cost per agent and of which agent changed which files. | for cost per task it counts per agent on one machine; cost at a gateway is read in code in three gateways of this family |
| aantenore/pi-budget | MIT; TypeScript; 1 stars; pushed 2026-10-23 | Its README says it is a Pi package that enforces spend, token, turn, tool-call and time limits per session or run, with a status line and a /budget command. | for cost per task it limits one Pi session, not a task, and serves one harness only |
| coherera/quelor | Apache-2.0; Go; 1 stars; pushed 2026-12-02 | Its README says it is a Go binary and GitHub Action that checks a live budget (GitHub API rate limit, model quotas) before work starts and answers admit, defer or degraded; long sessions hold a renewable lease and checkpoint when renewal is refused; a classifier separates quota exhaustion, outages and flakes from real defects. | for cost per task, admission against a reserved budget before a run is Paperclip's run reservation, and Paperclip already classifies provider limits and failures; it counts no cost |
| e2bgateway/agent-operator | Apache-2.0; Go; 1 stars; pushed 2026-12-03 | Its README says it is a Kubernetes operator with eight resources (ManagedAgent, AgentTask with usage metering, AgentSession, AgentPolicy, AgentQuota with token budgets per day and others) and per-task agent-sandbox isolation. | it names no coding harness, so it fails several harnesses; budgets over a label scope with token caps are read in code in kelos-dev/kelos |
| harkirat-data/LoopBudget | MIT; Python; 1 stars; pushed 2026-11-15 | Its README says it is a local circuit breaker for Claude Code, Aider, OpenCode and scripts that sits between the agent and the provider, meters spend and stops runs over budget. | for cost per task it stops a session on one machine; a refusal at the provider hop is read in code in ENTERPILOT/GoModel and kittors/CliRelay, and Paperclip stops running runs on live spend |
| KubeRocketCI/krci-agent-dispatcher | Apache-2.0; Go; 1 stars; pushed 2026-12-01 | Its README says it starts a Claude Code agent from a labelled GitLab issue in its own Agent Substrate sandbox, resumes it for one turn per comment and suspends it, adds credentials at an egress proxy and opens a merge request. | one harness (Claude Code); suspend and resume are agent-substrate/substrate's, and egress-injected credentials are read in code in google/ax |
| leo91000/cairn | MIT; Rust; 1 stars; pushed 2026-12-03 | Its README says it runs Codex and Claude Code in Firecracker microVMs on a KVM host with agent profiles, schedules, pooled ChatGPT accounts and per-agent access to GitHub, 1Password and MCP; accounts and remote access go through its maintainers' hosted service. | sign-in depends on a hosted service its maintainers run, and pooling subscription accounts raises provider-terms risk; per-agent grants are in runkora/kora (read in code) |
| re-cinq/ai-agent-subsystem | Apache-2.0; D; 1 stars; pushed 2026-12-02 | Its README says it is a controller where creating an Agent resource runs Claude Code, Codex or Gemini CLI against a repository and writes the result to its status, with batch-API runs and typed clients in six languages; no database and no UI. | for cloud running, runs as cluster resources are read in code in kelos-dev/kelos with budgets and pipelines; batch-API runs bypass the harnesses |
| TAIPANBOX/tokenfuse | Apache-2.0; Rust; 1 stars; pushed 2026-11-29 | Its README says it is a proxy that prices each call, returns HTTP 402 mid-run when an agent's budget is spent or it loops, and routes to the cheapest model for a task tier; no production hardening or audit yet. | for cost per task a refusal at the provider hop is read in code in ENTERPILOT/GoModel and kittors/CliRelay, and its README says it has had no security audit |
| vlkyrylenko/openkube | MIT; Go; 1 stars; pushed 2026-11-30 | Its README says it creates remote OpenCode workspaces in Kubernetes with session state backed up to S3 and restored on start, and idle workspaces deleted after a TTL; alpha and single-tenant. | one harness (OpenCode), so it fails several harnesses |
| Zack-Will/UsageAccumulator | MIT; TypeScript; 1 stars; pushed 2026-11-10 | Its README says (Chinese docs) a probe per machine reads Claude Code transcripts and sends usage to a server on PostgreSQL, which polls the 5-hour and 7-day windows and forecasts when each runs out. | one harness (Claude Code), and it counts windows and usage per machine, not per task |
| HatriGt/agent-sandbox | Apache-2.0; TypeScript; 0 stars; pushed 2026-12-02 | Its README says it is a controller that runs each coding task in a throwaway microVM and returns a pull request; a hook blocks the agent until a person answers its question, and a read-only second agent can be asked about a running one. | for a queue of questions for a person, a question that blocks the agent until answered is read in code in tiny-systems/tiny and is the Symphony's asks; only the read-only observer agent is left |
| hestonhamilton/claude-code-usage-stats | GPL-3.0; Python; 0 stars; pushed 2026-12-02 | Its README says it is a self-hosted dashboard that pulls Claude Code transcripts from several machines into one SQLite database and shows usage and cost by session, project, branch and machine; a personal tool shared as-is. | for cost per task its unit is the session or branch of one harness (Claude Code); factory runs report to the factory's own server |
| lemenkov/agentbridge | Apache-2.0; Python; 0 stars; pushed 2026-11-15 | Its README says it is an alpha multi-tenant service for containerized coding agents with an MCP front end, a RabbitMQ bus, workers in podman, per-tenant credentials and a cost cap per tenant over a rolling window; no web interface shown. | for cost per task its unit is the tenant; it is alpha, with no interface, and admission against a budget before a run is Paperclip's run reservation |
| M0Rf30/omp-kube | MIT; Shell; 0 stars; pushed 2026-12-02 | Its README says it is an image and Helm chart that run the oh-my-pi agent as one long-lived pod, with a workflow that checks the agent's stable channel every three hours and rolls out a bump. | one agent and one harness; an agent bumping pinned harness versions by pull request is read in code in kelos-dev/kelos |
| mohanraj00/koodam | Apache-2.0; Go; 0 stars; pushed 2026-12-02 | Its README says it is a Kubernetes controller where an Agent runs as a Job with its own model key, budget and TTL from a bundled gateway and its spend written to its status; Workspaces, SpendBudget, TenantQuota, Hold and traced egress. | for cost per task, a key per task minted and revoked through an API is read in code in kittors/CliRelay and a per-task label budget in ENTERPILOT/GoModel; it adds only the binding to a Job's life |
| poqudrof/Plati | Apache-2.0; Go; 0 stars; pushed 2026-11-18 | Its README says it gives each person an Incus micro-VM with an agent harness next to the project's repositories, reachable over Tailscale, with a shared terminal and browser IDE. | for cloud running it hosts personal machines, not runs for a factory, and adds nothing to cost or a board |
| shakedaskayo/llmpool | MIT; Rust; 0 stars; pushed 2026-10-16 | Its README says it pools subscription logins and API keys for coding agents, starts each session on the account its rules pick and moves to another when one fills; for a team one server holds the pool. | its core is pooling subscription logins, which raises provider-terms risk, and it counts per session, not per task |
| SuooL/OmniToken | MIT; Go; 0 stars; pushed 2026-11-28 | Its README says it is self-hosted token accounting for Claude Code and Codex across a person's machines in one Go binary and SQLite file, deduplicated by event id, with the 5-hour window remaining. | for cost per task its units are repository, model and machine of one person |
| sutharson-k/agentmesh | MIT; Python; 0 stars; pushed 2026-11-29 | Its README says it is a FastAPI control plane with a durable priority queue and leases that schedules coding tasks across worker machines in containers or microVMs, with weighted-fair scheduling between tenants. | which harnesses it runs is not confirmed from its README, and fair scheduling between tenants is not a need the owner named |

## How it was measured

Every row is from the survey whose method and limits are in [its own
account](orchestration-landscape.md#how-it-was-measured) and [its
limits](orchestration-landscape.md#not-established): the figures are GitHub's as read on the
survey's day, a project read in code was read at the commit its account names and not run, and a row
not read in code is a lead from its README or from the entry of a list, never a finding.
