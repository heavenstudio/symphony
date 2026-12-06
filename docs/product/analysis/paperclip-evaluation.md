# Paperclip as a fourth system

Paperclip, an open-source TypeScript server with a web client on PostgreSQL, runs a "company" of
AI coding agents (an org chart, tasks it calls issues, approvals, budgets and a cost ledger) from
one command; at the commit read it holds 17,024 files and 353 tables and takes about 380 commits a
week. For the one product the owner is weighing, made by merging the Symphony (this repository: a
board of tasks on which coding agents are staffed, reviewed and merged, with decisions put to the
owner as cards in its documents) with T3 Code (an open-source desktop and web app in which a person
chats with coding agents in threads), this page recommends taking none of Paperclip's code and
building its ideas anew in the product's own code (B on [the decision card](#paperclip-fusion) at
the end of this page; a card is one decision put to the owner, answered by approving a letter),
because no Paperclip part drops into the backend the merge recommends, T3 Code's TypeScript server.
The other letters are A, port chosen parts and follow Paperclip's releases, and C, take nothing
now. What counts most against B is that it gives up tested code, run reservations among it (a
run's cost held against a budget before the run starts), and that nothing of B was built or sized.
Paperclip is weighed as Orkas (an open-source desktop app of named agents) is: installed, run where
it could be, placed on the feature map and read, to answer four questions in the words they were
asked in: "multiplayer usage", "the per task count (that may be better than the current code in
symphony)", "the role based agent usage" and whether it could "run in some cloud infrastructure out
of the box?".

The four answers, each from trials in which Paperclip ran with a stub program in place of a real
model, and from its code:

- **Several people.** Yes, in its `authenticated` mode (sign-in with e-mail and password), run on
  one machine with two browsers: four roles for people, invite links, a status change on one
  person's page showing on the other's without a reload (3 of 3), and read marks kept per person.
  The walls between companies held over HTTP (28 of 28 requests refused), but the trial found
  three gaps, among them that an instance admin (an administrator of the whole installation) who
  is not a member of a company opened that company's live socket and received its events (2 of 2
  runs). A first start gives `local_trusted` instead: no sign-in, every request taken as that
  admin.
- **The count per task.** The same hand-written scenarios, each a fixed set of token counts played
  through a stub, were fed to both systems. On the 11 scenarios both played the same way,
  Paperclip put a run's whole token total on the right task in 10 and the Symphony in 7; both
  missed the one in which a single agent session works two tasks. On the 7 of those where both
  totals were whole, the Symphony kept the four kinds of token (input, cache reads, cache writes,
  output) apart in 7 and Paperclip in 2, because Paperclip folds cache writes into input.
  Paperclip's 10 is of one path: the harness's command-line program on the older of its two agent
  drivers, a setting a person must choose; [the count's section](#tokens-and-cost-per-task) says
  what each path does.
- **Agents by role.** Five agents on the older runner's command-line engine, using a stub and
  the locally trusted board, each received 29 probes. One answer depended on role. Only the `ceo` could
  change another agent's permissions. In code, role also filters who may claim from a task queue
  and whom a skill rule covers. Work goes to a named agent or a person. None of the five captured
  prompts included the agent's role, title or manager.
- **A server or a cloud.** The repository ships a container file that a workflow publishes to
  `ghcr.io`, compose files, Podman quadlets and an Amazon ECS task; all were read and none was
  built or run. The `authenticated` mode with private exposure ran against an outside PostgreSQL
  the trial made, started from TypeScript source through tsx; the eight things a person sets up
  are counted in [its section](#running-it-on-a-server-or-in-a-cloud).

Started from TypeScript source through tsx in a sandbox that refused outbound network, with no
model, no model API key and no provider account, Paperclip came up and ran an agent end to end on
a stub in place of a harness (the coding-agent program, such as Claude Code or Codex, that the
server drives); no agent did real work ([what running it showed](#what-running-it-showed)). On
[the feature map](merge-feature-map.md), a graph of every feature of the four systems in which a
link joins two features that do related jobs, 52 of Paperclip's 548 features link to no feature of
the other three, run reservations among them. It lacks a desktop app (`README.md:530` marks it not
started), an interactive terminal for agent sessions, a conversation a person steers turn by turn
on its older driver, documents kept in git, and independent review of each change before merge. `LICENSE`
states the MIT licence, "Copyright (c) 2025 Paperclip AI" (`LICENSE:1-3`), and its telemetry is on
by default (agent ids unhashed, roles, model names and token counts per run).

Paperclip was read at `7636441c46`, the Symphony at `b67d872b2`, T3 Code at `ec128fa4f9` and Orkas
at `ac61f61801`; everything not marked as run was read from code.

## How Paperclip is built

The Symphony's and T3 Code's build is in
[the two architectures](../../engineering/analysis/merge-architectures.md); this section is
Paperclip's, read from its code. In the first diagram, look at the one server on one port and at
the dashed box of processes that exist only while a run lasts.

![One Node server and one PostgreSQL database. During a run the older driver’s harness calls REST with a run token. On the Runner the harness calls typed actions and the server performs them. The diagram also shows the client, company sockets, local files and external hosts.](paperclip-evaluation/paperclip-topology.svg)

One listener on port 3100 carries the REST API under `/api` (129 route files, 1,213 handlers),
the built client, each company’s live event socket, the Runner's
socket (`/api/runner/v1/connect/:runId`) and MCP endpoints (the Model Context Protocol, by which a
harness calls tools), `/mcp/paperclip` among them. Live events go through an in-process
`EventEmitter` (`server/src/services/live-events.ts:7`), so the design is one server for one
database: a second server's clients get none of the first one's events (read). At `7636441c46` it
is 17,024 tracked files; 704,941 TypeScript code lines in `server/src` and 385,962 in `ui/src`,
tests left out; its Runner (a separate agent driver, below) 146,588 TypeScript and 113,730 Rust
lines; 353 tables and 512 migrations.

| Store | Where | What it holds |
|---|---|---|
| Product database | the embedded PostgreSQL 18, or the one `DATABASE_URL` names | companies, agents, issues, runs, costs, approvals: 353 tables |
| Instance config | `config.json` and `.env` in the instance folder | mode, port, switches |
| File storage | a local folder or S3 | attachments and uploaded files |
| Secrets | `local_encrypted`, with a master key from `PAPERCLIP_SECRETS_MASTER_KEY` or `secrets/master.key`; or AWS Secrets Manager | agents' secrets and keys |
| Agent files | `companies/<company>/agents/<agent>/instructions/` | each agent's `AGENTS.md` and other instructions; the last save wins |
| Workspaces | the instance folder | the folder an agent works in |
| Usage spool | `accounting-receipts/` | usage receipts before they settle in the ledger |
| Backups | the instance folder, every 60 min, keeping 7 daily, 4 weekly and 1 monthly | the database only |
| Runner outbox | the Runner's own side | events kept until the server acknowledges them |
| Browser storage | localStorage and IndexedDB | the client's own state |

The model: a **company** is the tenant and holds everything below. It holds **agents** (each with a
harness, a role label and a manager), **issues** (its tasks; a chat is an issue too), projects,
goals and routines, and the **approvals** and **decisions** that wait on a person. **People** are
board members of a company, each with one of four roles: owner, admin, operator, viewer. A **wake**
is a signal that an agent should work; one admitted wake becomes one **run**, which Paperclip
calls a heartbeat run.

Paperclip has two agent drivers. The **older runner**, the older of the two, sits inside the
server (the diagram's legacy adapter); on it a Claude agent talks through ACP, the Agent Client
Protocol, by default, or through the harness's own command-line program when a person sets
`engine=cli` (the **command-line engine**). The **Paperclip Runner** is a separate Rust program,
`paperclip-runnerd`, that dials back to the server; a new Claude agent defaults to it on supported macOS
and Linux hosts, except when using Claude over SSH to a Mac. [Platform details](#tokens-and-cost-per-task).
In the second diagram, a wake (2) is admitted (3), runs on one of the two drivers (4, 5),
answers through the older runner's REST path or the Runner's actions (6), and reaches the cost
ledger when accounting closes (11). Its note that the
ledger booked a stub run "as included in a subscription, at $0" is of a run on the command-line
engine of the older runner.

![A wake leads to admission and one of two drivers. On the older runner the harness calls the server over REST. On the Runner it calls typed actions. A run can write a cost row when accounting closes. A cancelled run on the older command-line engine can stay pending.](paperclip-evaluation/paperclip-agent-path.svg)

- **A wake** comes from a timer, an assignment, a request on demand or an automation: an
  assignment, a person's comment, a resolved blocker, finished child issues, an approval decision,
  monitors, routines or a task queue's managed pool (which hands ready tasks to its agent) produce
  one. An @-mention wakes no one.
- **Admission** checks the budget, the agent's status, pauses and daily caps.
- **The driver** is one of 17 built-in harness adapter types, one of which is the Runner.
- **The answer**: an agent on the older runner talks back over REST with a token minted for the
  run; a Runner agent through 65 typed actions the server performs.
- **The cost** settles into `cost_events` when the run's accounting can close. A run cancelled on
  the older runner's command-line engine can remain pending without a ledger row.
- **Permission prompts** of the harness are approved automatically by default on both drivers.
- **A person** answers what an agent asks on the approval's page (7, 8), and live events reach the
  open pages (9).

Skills (instruction packs a harness loads) ship 10 in `skills/` and 16 in the catalogue, copied
into each harness's folder at run time. The third diagram shows the packages and what imports
what; its heavy red arrow is inside the server package, where the services folder imports the
routes, and its 132k for the Runner counts the TypeScript of the Runner's `src/` folder, where the
146,588 above counts the whole package.

![Paperclip in layers: the web client and command line above one server package, whose services folder is 81 % of the server, adapter packages and shared packages below it, and the Runner beside it as a separate program](paperclip-evaluation/paperclip-layers.svg)

## Paperclip on the feature map

[The feature map](merge-feature-map.md) owns the method and its limits; these are Paperclip's
counts on it. Each link joins two features of different systems and carries one of four
relations, defined for the readers who make the map: *same*, both do the same job in comparable
ways; *conflict*, both do the job, on models that cannot both stand; *partial*, one covers part of
what the other does; *complements*, different jobs, the output of one being the input of the
other. The map holds 2,266 links between systems (118 conflict, 1,915 partial, 105 same, 128
complements). Of them 1,401 have a Paperclip end (64 conflict, 1,212 partial, 72 same, 53
complements): 528 to the Symphony (36, 450, 13 and 29, in the same order), 527 to T3 Code (11, 465,
38, 13) and 346 to Orkas (17, 297, 21, 11). Paperclip has 548 features, besides 3 internal ones
(plumbing no person uses directly); 52 link to nothing and 9 more only by complements.

In the table, a link is filed under the area of its other end's feature (the map files each link
under the end whose system comes first in the order the Symphony, T3 Code, Orkas, Paperclip). Each
cell gives one pair's links as conflict/partial/same/complements; a feature can carry several
links, so a cell can exceed the feature count.

| Area | Paperclip features | Linked to none | The Symphony | T3 Code | Orkas |
|---|---:|---:|---|---|---|
| agent-sessions | 68 | 4 | 8/70/1/6 | 0/78/16/3 | 3/42/10/3 |
| work-tracking | 63 | 7 | 2/50/2/1 | 0/28/0/1 | 4/28/1/0 |
| observability | 60 | 8 | 1/38/0/3 | 0/29/2/3 | 0/16/1/3 |
| extensibility | 50 | 3 | 2/28/0/11 | 2/46/1/2 | 2/35/2/1 |
| identity-access | 49 | 7 | 2/34/3/2 | 3/33/1/0 | 0/9/1/0 |
| agent-roles | 38 | 4 | 0/12/0/1 | 0/0/0/0 | 2/35/1/0 |
| review-decisions | 33 | 5 | 1/39/0/0 | 0/9/0/0 | 0/5/0/0 |
| platform-shell | 31 | 3 | 0/27/1/0 | 0/32/2/0 | 0/14/1/1 |
| dev-infrastructure | 31 | 0 | 1/29/1/1 | 0/32/7/0 | 0/14/0/0 |
| conversation | 23 | 6 | 3/19/0/0 | 0/62/3/1 | 3/28/4/0 |
| projects-workspaces | 22 | 0 | 0/10/0/0 | 1/18/1/1 | 0/18/0/0 |
| persistence-sync | 17 | 1 | 7/19/1/0 | 4/11/1/0 | 2/9/0/0 |
| settings | 14 | 0 | 0/13/0/0 | 0/26/0/0 | 0/6/0/0 |
| code-changes | 12 | 0 | 1/22/3/2 | 0/27/2/1 | 0/0/0/2 |
| knowledge-memory | 12 | 0 | 4/4/0/2 | 0/0/0/0 | 1/15/0/0 |
| notifications | 8 | 2 | 3/13/0/0 | 0/12/2/1 | 0/7/0/0 |
| documents | 8 | 1 | 0/12/0/0 | 0/8/0/0 | 0/8/0/1 |
| terminals-processes | 5 | 0 | 0/1/1/0 | 0/11/0/0 | 0/3/0/0 |
| verification | 3 | 1 | 1/10/0/0 | 0/0/0/0 | 0/1/0/0 |
| content-production | 1 | 0 | 0/0/0/0 | 0/0/0/0 | 0/3/0/0 |
| other | 0 | 0 | 0/0/0/0 | 1/3/0/0 | 0/1/0/0 |

Where it meets the other three, as the graph gives the relation (each feature's id on the map in
brackets):

- **Live updates.** Paperclip's socket per company (`pc:cli-api.live-events-ws`) is a conflict
  with the Symphony's live feed, since Paperclip sends an unstored signal to refresh where the
  Symphony sends a versioned stream read from a cursor, and with T3 Code's client subscriptions.
- **Invites** (`pc:pc-access-multiuser.human-invites`) are partial with the Symphony's People page
  and with T3 Code's guest links (one thread, 24 h, proposed messages) and pairing links, and link
  to nothing in Orkas.
- **Roles** (`pc:agents-org.fixed-roles`) are partial with the Symphony's session kinds (the kind
  its board gives each agent session, saying what it is for: orchestrator, worker, reviewer, chat,
  app, filer) and link to nothing in T3 Code or Orkas.
- **Routines and goals.** Its webhook triggers are the same as T3 Code's scheduled webhooks; its
  goal hierarchy is partial with Orkas's project goal; its feedback votes on agent output join
  Orkas's skill signals by a complements link alone.

What it alone has, each checked on the graph as linked to no feature of the other three: run
reservations (`pc:pc-costs-budgets.run-reservations`), decision training examples
(`pc:learning-memory-evals.decision-training`), a person's standing responsibilities
(`pc:responsibilities.areas`; four other features of that group, behind a switch off by default,
have partial links to Orkas's project goals, to-do owners and recap), and in its cost area finance
records, invoice reconciliation, cost by person, a budget warning and a policy for unpriced usage.
Linked to nothing says only that no reader linked a counterpart, not that none exists. Where the
analyses of roles and of several people, which rest on trials, differ from the map, the text below
follows them. A relation is a reading at the code, not a measurement, so no statement here rests
on a count of conflicts alone; how the map was read is in
[How it was measured](#the-feature-map-for-paperclip).

## Several people on one instance

`local_trusted`, what a first start gives, has no sign-in: it treats every request as the implicit
instance admin `local-board`, and refuses to start on a host that is not loopback.
`authenticated` has sign-in and an exposure of `private` or `public` (the second for a server on
the internet); sign-up is open unless switched off, by e-mail and password only, with no e-mail
check (`server/src/auth/better-auth.ts:292-296`), and there is no single sign-on or SCIM.

What a second person can and cannot do, as run in `authenticated`/`private` mode on loopback with
two browsers on one machine and a stub harness ([the trial](#paperclip-people)):

- **Roles.** Of 20 actions, an owner could do 20, an admin 18, an operator 17, a viewer 4 and a
  non-member 0. The four roles also carry 13, 12, 14 and 1 of the 23 permission keys (grants,
  which can be added one at a time through the API), so the key counts do not rank the roles: an
  operator holds the most keys yet could do fewer actions than an owner or an admin.
- **Gaps.** The trial names three. An operator deleted a whole company (the route checks only that
  the person reaches the company). Any member above viewer could write activity rows in another
  person's name (3 of 3 accepted, answered 201). And the instance admin's socket, below.
- **Walls.** A non-member was refused 28 of 28 (403 16 times, 404 12), and so was another company's
  agent key; the member control passed 21 of 21. An instance admin who is no member was refused
  over HTTP yet received company events in both live-update checks. The events included issue titles
  and part of a comment. Private issues and projects answer 404 until granted, and an owner's read
  of a private issue they were not granted (a break-glass read) writes an audit row.
- **Live.** A comment arrives as one frame; a status change showed on both pages, 3 of 3; a
  comment a person posted from another device did not appear on their own open page, 0 of 3
  within about 5 s, and a reload showed it (1 of 1). No presence or typing appeared in the observed
  frames or built-in event types. Plugins were outside the trial. The two pages sent API requests
  in a fixed order. The later title request won 3 of 3 races. A conflicting document request returned
  409 in 3 of 3. The trial did not observe the losing editor or its notices. Title notices were read
  in code. The server keeps read marks per person.
- **Invites.** An invite is a link bound to no address, sent by no mail code; a signed-in person who
  accepts is approved at once. "Invite not found" appeared on 2 of 2 signed-in openings before
  Accept worked.
- **Agreement and audit.** Pages and API disagreed on 8 of 30 comparisons (a page offering an
  action the API refuses, or the other way), judged from the page's markup. An audit export
  answered 200 to an operator and 403 to an admin and a viewer.

![Two people's browsers on the same Paperclip task side by side: after the second person set the status to In Review, both pages show the new status and the first person did not reload; the second person's unsent draft shows only in their own composer](paperclip-evaluation/paperclip-two-people.webp)

The company in the pictures, Orchard Works, and its people are made up for the trials, and every
agent answer on them is a stub's; the first-start trial named its agent Cy and the cost trial its
agents Ana, Bo and Cy, where this trial gave those names to people. Below, the invite before
sign-in. Its "same email" means the e-mail of an account the person already has, since the invite
itself names no address; the signed-out one-step join was not completed in the trial.

![A Paperclip invite before sign-in, in the dark scheme: the organisation, who invited the person, the access asked for (Operator), the day the invite expires, and a form to create an account](paperclip-evaluation/paperclip-invite.webp)

The other three, from the graph's notes and
[remote access and identity](merge-access-and-identity.md), which owns the subject:

| System | How a second person gets in | What they reach |
|---|---|---|
| Paperclip | an invite link to a company, then e-mail and password | one company, by one of four roles |
| The Symphony | an admin adds the person with powers and a group on the People page; sign-in through the sign-in service | one board, by powers; only the person at the machine attaches a sign-in |
| T3 Code | a guest link to one thread for 24 h, with proposed messages; one-time pairing links | the thread, or the owner's own environment |
| Orkas | none: one person's app | sharing only in the packaged app |

J5code enrolls people into sessions on a T3 server. Yarden's configured provider maps external
grants onto that same server and can revoke them. Delegra limits private expert work inside a
Paperclip company. These source readings extend the choices for B. Remote concurrent use,
isolation and the losing editor's experience still need a trial.
[The access controls and their prerequisites](permissions-and-pipelines.md#added-access-controls-in-forks)
and [shared-instance comparison](orchestration-landscape-forks.md#10-several-people-using-one-instance)

In Open Collaborative AI Workspace, people queue prompts into one live session and the
server applies the prompt author's access limit when dispatching each turn.
[VictorMinemu/open-collaborative-ai-workspace's code reading](orchestration-landscape-companies.md#victorminemuopen-collaborative-ai-workspace-read-for-ideas)

## Tokens and cost per task

These figures come from fixed inputs. The Symphony's ordinary transcript scenarios use three
messages weighted 1:2:4, so the last supplies four sevenths of the tokens. Its workflow agents share
four messages weighted 1:2:4:8. Paperclip's default-path scenarios use model calls and include calls
the harness adds. The resulting shares belong to those inputs. [Trial details](#paperclip-cost).

**Paperclip** reads the harness's figures (input, cached input, output, a stated cost, biller,
billing type) into `accounting-receipts/` and `run_usage_receipts`. It attributes the run's booked usage to the
one issue it was woken for (a run that worked A and B booked both to A, 0 to B), as one
`cost_events` row per run or per model, whose columns are input, cached input and output only
(`packages/db/src/schema/cost_events.ts:36-39`): cache writes are folded into input on every path
measured (fed 1,201 input and 2,003 cache writes, it recorded 3,204 input, n=2). On the older
runner it books the cost the harness states; the Runner prices from its own price table for two
models (`server/src/services/anthropic-pricing.ts`, 36 lines). Budgets sit at company, agent and
project scope, in cents, monthly or for the lifetime, with a warning, a hard stop and run
reservations.

The cost trial ran the Claude adapter with the command-line engine on the older runner, which is
not the path a new agent takes. A second trial ran the default path against a model stub: L1 is
the ACP engine on the older runner (forced on a Mac by a setting) and L2 the Paperclip Runner. On a
Mac a new Claude agent was saved as a Runner agent. For new Claude and Codex agents the default
is the Runner on macOS arm64 or x64, or Linux arm64 or x64 with glibc 2.39 or later, except for
Claude over SSH to a Mac. OpenCode and Pi also exclude Linux arm64. Grok qualifies on macOS arm64
and Linux x64. The production Docker image's glibc 2.41 and the managed cloud image meet the glibc
requirement. The diagrams abbreviate these platform rules (`packages/shared/src/agent-runner.ts:46-51`,
`server/src/services/agent-runner-selection.ts:58-86`, read).

- **The cost booked.** L1 books the stated cost. L2 prices from its table: 3.02666 c against
  2.42576 c stated (n=4); the whole 0.6009 c gap is the difference between the table's one-hour
  cache-write rate and the harness's five-minute rate (3 US$ per million) on 2,003 tokens, since
  the stub sent no split by lifetime. A model the table lacks (Haiku) is booked at 0 as unpriced
  on L2 (n=2), at the stated 0.674105 c on L1.
- **A stop** during a later call books the finished calls, at least 1.2 and 1.7 s after it on L1
  and 2.95 and 2.97 s on L2 (n=2 each). On the command-line engine a cancelled run wrote no row,
  still none about 9 h later (n=2).
- **A sub-agent.** L2 books neither its tokens nor its cost (a stub property), L1 its cost but not
  its tokens; on the command-line engine its tokens are in the total (not confirmed).
- **The page.** The issue page's "This task" line sums every run that wrote on the issue, not the
  ledger: 4 of 35 issues differed in tokens.
- **Agent and project budgets** on the older runner's command-line engine warned on run 2 and
  stopped on run 3 at 1.23 c a run, with a 3 c limit. The overshoot was 0.69 c without a reservation
  (n=1 for each scope). A reservation
  of 1.23 c refused run 3 before it started (n=3), shown only as a failed run. A hard-stop budget
  under the default block policy also stops on unpriced receipts (rows settled with no receipt are
  exempt); a run classed `subscription_included` (paid by a subscription) books 0, so no budget in
  cents stops it. On the Runner a sign-in with neither key nor token is classed `unknown`, booked
  0 unpriced, and would stop a hard-stop budget under the default block policy (read, not run).

![Paperclip's Budgets page after an agent passed its limit in the cost trial, on the command-line engine of the older runner: one active incident, one pending approval, one paused agent, and the incident saying spending reached $0.04 against a limit of $0.03, with new heartbeats held until it is resolved](paperclip-evaluation/paperclip-budget-stop.webp)

**The Symphony at `b67d872b2`** counts at each beat, the moment its hook runs on an agent's tool
call: the hook runs before each shell command and after each tool call, and not when a session
stops (`crates/symphony/src/init.rs:137`). A beat waits at most 2 s for the board
(`crates/tasks/src/cli/beat.rs:27`), reads the harness's transcript and counts each message once
(`crates/tasks/src/usage/transcript.rs:55`, `:260-270`). It books to the task the session holds,
with the agent's role and review round (`crates/tasks/src/store/postgres/spending.rs:8-11`);
tokens not yet booked wait in a file no page shows. It prices from its own table and ignores a
stated cost; a model not in the table is unpriced (`crates/tasks/src/usage/price.rs:287`), and a
task worked only through Codex shows no Tokens or Cost line, a mixed one "at least"
(`crates/tasks/src/usage.rs:155`, `:269`). It has no budget, only limits on how many tasks are in
progress (`crates/tasks/src/limits.rs:1`), and the repository's standing rule
`workflow/no-slowing-for-usage-limits` says no agent slows down for a usage limit
(`RULES.md:112-116`). A reread by hand (`tasks reread`, which reads a session's
transcript again) adds what no beat read, which makes the sub-agent scenarios exact; tokens spent
on no task, such as those of the message that claims the task, need a reread aimed at the task
from a given time (`--on SLUG --since T`), which only the task's orchestrator may run.

The same scenarios were played on both sides; the full table, scenario by scenario and with each
side's path, is in [How it was measured](#cost-compare).

![The Activity tab of a Paperclip task after one run of scenario S1: the cost line reads This task $0.0123, Tokens 3.5k (in 3.2k, out 307, cached 15.0k), Runtime 23s, with the run ledger below](paperclip-evaluation/paperclip-task-cost.webp)

The "This task" line adds the 2,003 cache writes into "in" (3.2k), as the ledger does; its 3.5k
is input and output (3.2k and 307), while the "Including sub-tasks" line's 18.5k for the same one
run also adds the 15.0k cache reads.

- **Paperclip has** budgets with a warning, a hard stop and a reservation; completeness marks on
  every row and run (`cost_status` reported, estimated or unpriced, its pricing provenance, a
  pending flag, and data-quality, accounting-health and retry routes); sums by agent, model,
  provider, biller, project and person, an issue with its sub-issues, and 5 h, 24 h and 7 d
  windows; provider invoices and finance records (read, not run); a subscription told apart on the
  command-line engine; the stated cost kept with its provenance on the older runner; a reader of
  Codex's usage.
- **The Symphony has** the four kinds of token with cache writes apart, split by five-minute and
  one-hour lifetimes; the session split by role at each beat, with a row for work on no task; each
  task's cost by role and review round; sums by agent session, per day and per merged task; the
  reread by hand.

The answer depends on the decision the count supports. Paperclip booked whole totals on the
right issue in 10 of the 11 shared scenarios on the opt-in command-line engine. It adds cost
status and budgets. Both default paths omitted side-call tokens, and the older runner's default
ACP engine also omitted a main call in D4. Only the command-line stub included sub-agent tokens
by construction. That result remains unconfirmed against a real harness. The Symphony separated
token kinds and roles within a session. The Codex equality rests on a convention both stubs were
written to.
Cost decides no scenario: each trial priced what was fed by its own rule, so neither side's
reference cost is an independent check. In real work the Symphony's live count can fall short by
an amount nobody has measured: in one run of two real sessions its board counted 2M tokens in 30
calls against about 2.25M in 35 in the transcripts (n=1; the board's 2M rounded; why it was lower
was not shown; [the complement trial](merge-agent-sessions.md#the-complement-trial)), and of 3,001
sessions started 2026-11-13 to 2026-12-01, 252 ran on Codex and 1,753 name no model, so at least
252 ran on Codex ([the sessions trial](merge-agent-sessions.md#the-sessions-trial)), whose
transcripts the Symphony has no reader for (`crates/tasks/src/store/spending.rs:110`).

### Task accounting in the checked forks

T3o attributes a finished turn to its thread's linked card and step or to the nearest delegated
ancestor with a link. An explicit unlink stops the search. It deduplicates turns, retains
cache-creation tokens and records missing, partial or unpriced usage. This gives B a concrete
way to represent the completeness of each task record. [Attribution and deduplication](https://github.com/brentkelly/t3o/blob/624701c1ebeceace9fec81913d198e6b2dd1b3a7/apps/server/src/board/usage/boardUsageStore.ts#L51-L105)

The pricing adapter passes an empty provider-cost value to the rate calculation. Card dollars
on this path come from rates and pricing overrides. Integrating it would involve the board
store, usage events and transaction cursor. The source reading leaves invoice reconciliation,
reservations and port effort open. [Pricing input](https://github.com/brentkelly/t3o/blob/624701c1ebeceace9fec81913d198e6b2dd1b3a7/apps/server/src/board/usage/usageTurnPricing.ts#L124-L140) and [per-task accounting comparison](orchestration-landscape-forks.md#11-counting-tokens-and-cost-for-each-task)
[brentkelly/t3o's code reading](orchestration-landscape-forks.md#brentkellyt3o-read-for-ideas)

## Agents by role

In the code a role is a field with 12 labels (ceo, cto, cmo, cfo, security, engineer, designer, pm,
qa, devops, researcher, general), of which only `ceo` is compared by name in the server's code (19
lines in 10 files by the pattern `role === "ceo"` or `!== "ceo"`; 21 lines counting other forms). An
agent also has a manager (`reports_to`), an optional title, grants (15 by default for a new agent,
configuring agents and managing tool connections among them; closed lists of switches per agent) and
instruction files (`AGENTS.md` under the instance folder). Work goes to a named agent or a person.
Code uses role labels in choosing channel agents and drawing the organisation chart. They also
filter who may claim from a task queue and whom a skill rule covers (read).

As run, on a stub harness on the command-line engine of the older runner in `local_trusted` mode
([the trial](#paperclip-roles)):

- 1 of 29 probes differed by role: only the ceo could change another agent's permissions (others:
  403 "Only CEO can manage permissions"). Every role could create, assign and hire, edit
  instructions and configuration, and read costs; budget, pause, secrets and approve answered 403
  "Board access required" to all.
- Role, title and manager are absent from the prompt (7,580 to 7,584 bytes as received). The role
  shows only in the first line of `AGENTS.md` (133 bytes against 40) and in the ceo's 4 extra
  skills (13 files, 50,956 bytes).
- Switching hiring off answered 403 to a hire, while assigning still worked through the rule that
  an agent may act on the issues it sees.
- Delegation ran 15 wakes (6 completed, 3 merged into another, 4 cancelled, 2 skipped) and took the
  goal to done in 33 min 29 s (wall clock, loaded machine), with an untraced stall of 16 min 47 s;
  it stops at two levels. A hire waited for approval and the agent resumed with 5,728 bytes and no
  note of the decision. While hire approval was switched off, the 22 agents the probes hired became
  active at once, with no manager. The standard hire dialog a person uses has no role field; an
  agent's hire request names one, as in the approval pictured further down.
- An agent belongs to one company (404 or 403 from another; export and import copy it). One agent,
  woken in the projects Orchard, Quarry and Orchard, got the same system file, no session across
  issues and a fresh workspace each time, yet a memory file written in an Orchard run was present
  in the Quarry run: each run's home folder is a copy of the agent's own instruction folder, which
  belongs to the agent, not to a project.

![An agent's page in Paperclip: its name and title, Engineering Lead, its harness, Claude Code, the agent it reports to and its two direct reports, its three enabled skills, counts of activity, runs, cost and budget, and its recent tasks; the role itself is not printed](paperclip-evaluation/paperclip-agent.webp)

The page prints the title, not the role (cto); the outlined crown beside the name is a button,
"Set as my primary", that makes the agent the viewer's primary agent, not a mark of a role
(`ui/src/components/primary-agent/PrimaryAgentPresentation.tsx:56`, `:114-124`). Beside it, the
Symphony has session kinds (orchestrator, worker, reviewer, chat, app, filer, as the graph's note
gives them) and roles on its board; Orkas has named agents, account-wide, that join
projects by binding. T3 Code supplies six prompt roles for delegated child tasks and has no lasting
named-agent role. In the map's agent-roles area Paperclip has 38 features, Orkas 24, the Symphony 3
and T3 Code 0. A named agent that serves several projects, a personal assistant
among them, is the subject of [projects, sessions and named agents](projects-sessions-agents.md);
who may do what is [permissions and pipelines](permissions-and-pipelines.md).

Two T3 Code forks retain a bot's instructions and project or app assignments. Other forks assign
a role to one workflow step. B can borrow either design. A Paperclip employee also has a
company-owned lifecycle, grants, a budget and issue assignments. The source readings leave
permission coverage outside the app tools and parity with those company roles open.
[How the bots select projects](projects-sessions-agents.md#named-bots-in-t3-code-forks)
[Agents used by role](orchestration-landscape-forks.md#9-agents-used-by-role-and-named-agents-with-their-own-instructions-and-permissions-across-projects)
[daniloskyrim/swarmcode's code reading](orchestration-landscape-forks.md#daniloskyrimswarmcode-evaluate-in-full)

## Running it on a server or in a cloud

What ships, read and not run: a 557-line multi-stage `Dockerfile`, whose production stage sets
`authenticated` and `private`, port 3100, and installs five vendors' agent command lines unpinned,
four of them at `@latest` (`Dockerfile:384`), published by a workflow to `ghcr.io`
(`.github/workflows/docker.yml:177`, `:403`); compose files that build from source; Podman
quadlets; an Amazon ECS Fargate task (2 vCPU, 4 GB, one container, desired count 1); nine
sandbox-provider plugins and a Kubernetes execution mode. Its volume-free mode
(`PAPERCLIP_EPHEMERAL_SERVER=true`) requires shared S3 storage, durable agent files, shared UI
assets, an outside database with a direct listen connection, a stable master key and a decision
signing secret. The Runner's remote workspace storage is experimental. These requirements were read
in `server/src/services/ephemeral-server-contract.ts:21-49`.

What ran ([the trial](#paperclip-deploy)): the server, started from TypeScript source through tsx
with `NODE_ENV=production` and the compose files' variables, `authenticated`/`private`, against an
outside PostgreSQL 18.7 the trial made. Its migrations made the schema; health answered 503 while
liveness and readiness stayed 200 (n=2); the server was back 0.28 s after PostgreSQL restarted
(n=1). A fresh volume lost attachments, instructions, run logs and skills, and the 8 runs it tried
failed: 1 "Secrets master key file is missing", 7 "Secret decryption failed". Two servers on one
database ran no wake twice in 3 sequential wakes, which is no race test; the hourly backup ran on
both (10 in 5 h). The figures are in [the trial's method](#paperclip-deploy).

Read only: `authenticated`/`public` refuses to start without `DATABASE_URL` and an explicit auth
base URL, and refuses local stdio MCP and a subscription sign-in unless
`PAPERCLIP_TRUSTED_MCP_RUNTIME_HOST` is set; the first admin is made by
`paperclipai auth bootstrap-ceo`; `PAPERCLIP_SECRETS_MASTER_KEY` is read before the key file.

What a person sets up, eight things:

1. A PostgreSQL the server reaches (run, an outside one).
2. The mode, the exposure and the auth base URL (run for `private`; `public` read).
3. A volume kept across replacements, or the volume-free mode's shared storage, keys and database (a fresh
   volume's losses run; the volume-free mode read).
4. The master key, kept across replacements (its loss run, 8 of 8 runs failed; the variable read).
5. The first admin (read).
6. Model and harness credentials (not run: no model was used).
7. A public HTTPS origin, where chat webhooks are wanted (read).
8. The telemetry, announcement and update-check switches, if wanted (telemetry run off and at its
   default; the other two read).

The image was not built, pulled or run, and whether it is public was not shown, so what a start
from it gives is read, not seen. How the merged product is kept and moved is
[the store](../../operations/analysis/merge-store.md) and
[the migration](../../operations/analysis/merge-migration.md).

Delegra includes Kubernetes deployment material for a Paperclip application. Among T3 forks,
other projects provision a remote machine, prepare a worker or host a harness session. Choosing
among these changes which parts B must supply, including images, credentials, the execution
environment and a way to return work to the project. This comparison read source. The trial
above started Paperclip from source on one machine. Application deployment, tenant isolation
and remote workspace return still need their own tests.
[Cloud comparison](orchestration-landscape-forks.md#12-running-on-cloud-infrastructure)

Kelos creates a Kubernetes Job for an admitted Task, giving B an example of scheduling agent
work for a cluster deployment.
[kelos-dev/kelos's code reading](orchestration-landscape-cloud.md#kelos-devkelos-read-for-ideas)

## Work, decisions and memory beside the other three

| | Paperclip | The Symphony | T3 Code | Orkas |
|---|---|---|---|---|
| The task and its states | an issue, 7 states, sub-issues two levels deep for agents | a task on the board, 9 states, subtasks to any depth | a thread, settled or not | a to-do, 4 states |
| What waits for a person, and how it is answered | approvals (a hire, an action), a decision feed, thread interactions, tool calls marked `require_approval`; a member answers on its page | a card in a committed document, answered by the owner in the app | a request in the thread, answered at a paired client | a form in the conversation, answered by the one user |
| What is remembered between runs | files in the instance folder (`AGENTS.md`, a memory file), last save wins, outside any repository; an issue summary rewritten after each run | rules, guides and decisions in the repository, changed by reviewed tasks | the repository's files the harness reads; the thread's timeline | instructions and reflection notes a model rewrites |

![An approval waiting for a person in Paperclip: an agent asks to hire another agent, with its name, role engineer, title, capabilities and adapter, the task it is linked to, and the buttons Approve, Reject and Request revision](paperclip-evaluation/paperclip-hire-approval.webp)

With `requireBoardApprovalForNewAgents` on, the agent's hire request waited for a board member
to answer. With that setting off, the 22 probe hires became active immediately. Where a lesson should live is
[the memory layer](../../workflow/analysis/memory-layer.md); the concepts are
[projects, sessions and named agents](projects-sessions-agents.md) and
[permissions and pipelines](permissions-and-pipelines.md).

## How its agents are driven

Beside T3 Code's sessions and the Symphony's terminals, which [agent
sessions](merge-agent-sessions.md) compares, Paperclip drives an agent one run a wake. The harness's
session is kept between wakes (`agent_task_sessions`), so the next run on an issue resumes it. A
person's message is a comment that queues a wake: on the older runner it never reaches a running
turn; on the Runner it can steer the live turn (`turn.steer`) after 5 s or when the person presses
Steer, or interrupt it. A chat is a standing issue the task page draws as a conversation. The task
page shows each turn's diff. A plugin provides the whole-branch diff. For Claude the Runner defaults
to a session per turn locally. A remote sandbox defaults to a warm session only with reusable leases
and a compatible credential mode. A saved lifecycle choice can override the default
(`server/src/services/heartbeat/native-lifecycle.ts`, read). A session handoff can carry up to
24,000 bytes of history (`server/src/services/native-runtime/native-session-handoff.ts:10`).

![A Paperclip task drawn as a conversation: the task's description as the person's message, a line More run output, the agent's comment written by the stub saying no model was called, and a composer addressed to the agent](paperclip-evaluation/paperclip-task.webp)

## What running it showed

From a clean clone, in a sandbox that allowed loopback only ([the trial](#paperclip-run), where
the install, start, memory and process figures are):

| Step | What it showed | Run or read |
|---|---|---|
| Install and starts | pnpm, 1,380 packages. The first start writes the agent token secret and `master.key` and runs 512 migrations to 354 tables. Agent, monitor and routine workers follow deadlines with a default 30 s retry or spacing setting. Backups are scheduled every 60 min. The first start costs about 64 CPU s and a later one about 23. | run, install n=1 and starts n=3 each |
| An agent run | end to end on the stub in 96.9 s (wall clock, loaded machine); a 7,528-character prompt on the second task; usage 1,200/800/340 stated at $0.0123, booked `subscription_included` at 0 | run, n=1 |
| The pages | 35 routes walked, 18 ending on another URL and 9 on another page; navigation of 4 entries and More with 10; Settings in 12 sections; 11 bundled skills | run |
| Outside hosts, telemetry off | `registry.npmjs.org`, the update check, cached 24 h; `pages.paperclip.ing`, the announcement feed; their switches, `PAPERCLIP_UPDATE_CHECK=0` and `PAPERCLIP_ANNOUNCEMENTS_ENABLED=false` (`server/src/config.ts:446`), read, not set | run, refused |
| Outside hosts, telemetry at default | also `telemetry.paperclip.ing` and an AWS endpoint, 5 attempts each, 3 to 17 s after readiness | run, refused |
| What it did not reach for | no model provider, no GitHub; the browser asked a logo host for 30 icons | run |

![Paperclip's dashboard after a first start in the sandbox: two finished runs of one agent, the counters of agents, tasks in progress, month spend and pending approvals, three charts of the last 14 days, recent activity and recent tasks](paperclip-evaluation/paperclip-home.webp)

The dashboard's month spend of $0.00 is the `subscription_included` booking at 0. No idle figure
of a trial is Paperclip's idle cost, since none is of a built server or a container
([the trial's method](#paperclip-run)).

## How it is developed

The four- and twelve-week windows cover the 28 and 84 days before the newest commit (2026-12-02,
`7636441c46`) by committer time. Weeks begin Monday UTC. Line churn retains large JSON manifests and
catalogues. It excludes lock files, binary entries, generated paths, test timings, `dist/` and
snapshots.

- **Pace.** 8,799 commits; 4,551 in 12 weeks, about 380 a week (peaks 966 and 1,057); 4.37 million
  lines changed in those weeks. From mid-April to early October 96 % of commits are squashed pull
  requests (2,451 of 2,548). 31 stable releases, a median 8 days apart; 2 to 8 breaking changes
  listed per minor `.0` release since v2026.817.0 (12 in the beta); 264 migrations in 84 days.
- **People.** 292 author names over all its history, 90 in 12 weeks, 47 in 4 weeks; one author
  wrote 65.8 % of all commits (74.9 % of the last 4 weeks); the top five 89.6 %, two of them bots.
- **Agents.** An automated or agent account appears in the author or co-author fields of 93.3 % of
  the 12 weeks' commits, mostly through the project's required co-author line. The line names no
  model and a person can add it by hand. A model or model vendor appears in a co-author line in
  42.3 %.
- **Not public**: the Cloud control plane, its sign-in and connector broker (clients only), the
  evals, the telemetry backend and the website; and there is no desktop app.
- **Quiet files in busy code.** Commits in the 12 weeks: `costs.ts` 12, the membership and role
  files 9, against 738 in the heartbeat services, 261 in the permission services and routes and 56
  in the cost and usage services.
  These stability groups use file names and can miss code under another name. The breaking-change
  counts come from release notes, with spot checks of the code. Release tags were outside the
  checkout and shipment of v2026.1123.0 was not established.

T3 Code took 11,835 commits in the same 12 weeks. A part taken from Paperclip would sit in code
that changes by hundreds of commits a week; these count change, not the effort of following it,
which was not measured. Following T3 Code is weighed in
[keeping up with upstream](../../engineering/analysis/merge-upstream-tracking.md).

## Licence, marks and what leaves the machine

`LICENSE:1` reads "MIT License"; `LICENSE:3` "Copyright (c) 2025 Paperclip AI"; `LICENSE:12-13`
"The above copyright notice and this permission notice shall be included in all copies or
substantial portions of the Software." `README.md:582` reads "MIT © 2026 Paperclip Labs, Inc",
linked to `paperclip.ing`: another holder and another year. What these ask is not judged here.

Which file states which licence: 41 of its 51 `package.json` files declare MIT, the 10 private ones
none. Other holders' files: an adapter for another agent program (MIT, the company that makes it); a
test tool (two individual holders); two skills (MIT, Denver Technologies, Inc.); developer skills
(MIT, one named individual); a test-audit skill (MIT, the foundation of another agent project); OTLP
files (Apache-2.0, The OpenTelemetry Authors); an accessibility fixture (MIT, one named holder); a
team's skill (MIT, Paperclip AI). In the darwin-arm64 tree installed with `--ignore-scripts`,
1,089 of 1,380 entries declare MIT. The install did not select the binary packages used on other
platforms. Of the packages examined,
sharp-libvips declares LGPL-3.0-or-later, elkjs EPL-2.0, and the Claude Agent SDK, the Cursor SDK
and the Copilot binaries "SEE LICENSE IN".

Marks: no trademark or brand file; the name on 80,772 code lines in 10,185 files; 721
`PAPERCLIP_*` names (689 to 756 by other rules) and 46 `x-paperclip-*` headers; the `@paperclipai`
scope; the `~/.paperclip` home folder. Its agent skill tells agents to add a Paperclip co-author
line to every commit (`skills/paperclip/SKILL.md:687`).

| Host or service | When | What | Off by |
|---|---|---|---|
| `telemetry.paperclip.ing`, then an AWS endpoint (`packages/shared/src/telemetry/client.ts:14-17`) | on by default | a random install id; per run the agent id unhashed, its role, the model and token counts (`packages/shared/src/telemetry/events.ts:138-166`) | `PAPERCLIP_TELEMETRY_DISABLED=1`, `DO_NOT_TRACK=1`, a CI variable, or the config |
| Feedback traces | when a person votes and agrees to share | issue and run context, run logs and captured harness session files, which can include prompts and code. This path does not check the telemetry opt-out switches. | decline sharing |
| `pages.paperclip.ing` (`server/src/config.ts:446-447`) | while the client is open, telemetry or not | a request for the announcement feed | `PAPERCLIP_ANNOUNCEMENTS_ENABLED=false` |
| `registry.npmjs.org` | the update check, cached 24 h | a version lookup | `PAPERCLIP_UPDATE_CHECK=0` |
| `registry.npmjs.org`, from the browser | when the adapter reinstall dialog opens | an adapter's version lookup | none found |
| `openrouter.ai` | when a page asks for OpenRouter models | a model list request, no credentials | none found |
| `api.openai.com` | when Codex models are listed with an OpenAI key | a model list request with the user's key | not using it |
| `api.github.com` | when the board shows a GitHub link | a link preview, with the user's GitHub access where linked | none found |
| Sentry, OpenTelemetry | only when configured | errors, traces | not configuring them |
| PostHog, the Cloud connector | never without Cloud configuration or enrolment | | not enrolling |

What a fork of either upstream carries is
[licence, marks and what a fork owes](../../operations/analysis/merge-licence-and-marks.md).

## The ways to take something

Each way below is weighed for the backend that
[the backend card](../../engineering/analysis/merge-one-backend.md#merge-backend) recommends, T3
Code's TypeScript server, which the merge would follow as a fork through git.

### A: parts ported, releases followed

Chosen parts (the cost ledger with its reservations, the access model, the agent record with
grants, the deployment files) are ported into the product's server and kept in step with
Paperclip's releases. No part drops in: Paperclip's server is Express 5 with Drizzle on PostgreSQL
(`server/package.json:104-106`) and T3 Code's is Effect, so each part is rewritten, by an amount
not measured, and a rewritten part shares no git history with Paperclip, so each release is
re-read by hand. `server/src/services/run-cost-accounting.ts` is 574 lines with 23 imports and
`server/src/services/budgets.ts` 1,405 with 21; following them means 264 migrations in 84 days, 2
to 8 breaking changes per minor stable release, and quiet files in busy code. T3 Code changes
faster still (11,835 commits in the same 12 weeks), but it is the base the fork merges from; A adds
a second project to follow, with nothing to merge from. The ledger books only runs Paperclip
starts, while [the approved agent-hosting direction](merge-agent-sessions.md#merge-agent-hosting)
starts with the existing terminal launcher and targets board agents in T3 Code threads.
That migration has not run and does not adopt Paperclip's runner or prove its restart recovery;
`cost_events` has no cache-write column; sign-in keeps e-mail and password in the
server core; people are kept per company. Two pieces near these parts meet the repository's
standing rules: Paperclip's agent skill tells agents "Above 80%, focus on critical tasks only."
(`skills/paperclip/SKILL.md:683`), against `workflow/no-slowing-for-usage-limits`, and its agent
record keeps instruction and memory files outside any repository, against
`memory-lives-in-the-repo`; A goes against each rule where it takes that piece. Importing
Paperclip's whole access model would reopen earlier verdicts on sign-in and board
membership. Replacing the Symphony's usage ledger wholesale would lose its cache-write split
and role and round rows. A selective port of reservations could keep all three contracts. It
would have to be adapted to the existing ledger, identity and permission checks. The cost of
that port remains open. [Earlier decisions](#paperclip-fusion)

In the five shared opt-in scenarios that supplied cache writes, the Symphony retained the separate category
and Paperclip folded the writes into input each time. The other two supplied no cache writes.

### B: its ideas, built anew

Paperclip's answers to the four things are built in the product's own code. Several people:
invite links, read marks per person kept on the server, an actor on every record (where Paperclip
accepted activity rows written in another person's name), and one access check shared by HTTP and
the socket (where Paperclip's socket let an instance admin through). The count per task: the
Symphony's split kept, with a launch record, one settlement per run, a cost status and its
provenance, and the stated cost beside the estimate. Roles: an agent record with grants per agent,
closed by default, as the shape for a later card on grants; org titles not taken. A server or a
cloud: a container, refusals to start by mode, a master key from the environment, a readiness
route apart from health.

Nothing of B was built or sized. T3 Code already holds three cost pieces: usage per turn per
thread, a reader of Codex's usage (`t3code/apps/server/src/provider/Drivers/codexUsage.ts`), and a
stated cost taken before a list price. The people and roles examples ran only with a stub on the
command-line engine of the older runner. B gives up tested code: run reservations (which serve
only budgets that stop work, a later card), finance events, invoice reconciliation and provider
imports (read, not run). Unsized and unscheduled, it can be put off until it amounts to C.

Two fixes to the Symphony's own count are needed under any letter: a beat when a session stops (a
hook on the harness's Stop event), and a reader of Codex's transcripts.

### C: nothing now

Nothing of Paperclip, and none of the four things, enters the plan now. Paperclip's repository
stays public, and the reading stays in the documents, so B can be chosen later. The Symphony's
count gaps are fixable without Paperclip, and a fix can be judged by its cost: the board runs
experiments whose measure can be "the log of a landed task's cost at the board's prices"
(`crates/tasks/src/experiment.rs:62`; a landed task is one merged into the main line), and
experiments are on for this repository (`symphony.toml:76-77`).

Three more ways were weighed and are not on the card:

- **Paperclip as the base** would be a fifth answer to
  [the backend card](../../engineering/analysis/merge-one-backend.md#merge-backend) and would also
  answer [the concept card](projects-sessions-agents.md#product-concept-model) (agents owned by a
  company): two decisions. Paperclip has no desktop app and no conversation a person steers turn
  by turn on its older runner, and T3 Code would become the code ported in, against keeping up
  with T3 Code's updates. A wish for it is a comment on the backend card.
- **Budgets that stop work** are in no option: they meet the rule
  `workflow/no-slowing-for-usage-limits`, so they are a later card, and none is posted here.
- **Copy once and own** is no option of its own: no part was shown to come away alone (the cost
  modules import 12 to 23 modules each; the smallest candidate is the 36-line
  `anthropic-pricing.ts`), so it is an exception the owner can name in the note written when
  approving B.

## The choice

The card decides what the merged product takes from Paperclip: parts of its code kept in step with
its releases, its answers to the four things built in the product's own code, or nothing for now.
It waits on [the backend card](../../engineering/analysis/merge-one-backend.md#merge-backend),
whose recommended answer is A, T3 Code's server. A here evaluates porting selected Paperclip
modules into that TypeScript server. Choosing backend B, C or D removes that particular intake.
A Rust port or a separately called TypeScript helper would need its own estimate and trial.
Building the ideas anew and taking nothing remain distinct choices.

- [ ] **paperclip-fusion** — Whether parts of a second outside project's code are ported into the product and followed beside T3 Code, or Paperclip's answers to the four things you named are built anew in the product's own code, or none of it enters the plan now. What should the merged product take from Paperclip: parts of its code kept in step with its releases, its ideas built in the product's own code, or nothing for now? A: parts ported, releases followed. B: its ideas, built anew. C: nothing now. Recommended: B, because no Paperclip part drops into the recommended backend, T3 Code's server: Paperclip's server is Express 5 with Drizzle on PostgreSQL and T3 Code's is Effect, so each part would be ported, not imported (how much was not measured), and a ported part has no merge base, so keeping it in step means re-reading by hand code that took 4,551 commits in the 12 weeks to `7636441c46` (churn, not the effort of following). Approve and say A, B or C in the note, or comment. *After:* merge-backend. [[analysis/paperclip-evaluation#The choice]]
  [2026-12-03 16:34] agent — Posted for the board task `docs/t3code-merge-evaluation`.

    **What was measured.** Paperclip's server is Express 5 with Drizzle on PostgreSQL (`server/package.json:104-106`); T3 Code's is Effect. Its cost modules are 574 lines with 23 imports (`run-cost-accounting.ts`) and 1,405 with 21 (`budgets.ts`), and it took 4,551 commits and 264 migrations in the 12 weeks read (a count of change, not of the effort of following it, which was not measured). On the 11 hand-written scenarios both systems played alike, Paperclip kept a run's whole token total on the right task in 10 (on its command-line engine, which a person must choose) against the Symphony's 7, and in the five shared scenarios that supplied cache writes, the Symphony kept them separate while Paperclip folded them into input. The other two scenarios supplied none. No real model ran in any Paperclip trial, no container way was run, and no port of any part was tried or sized.

    **A, parts ported, releases followed.** Port selected parts, such as run reservations, an access check, agent grants or deployment files, and follow the selected source through releases of a project averaging about 380 commits a week. T3 Code changes faster, but it is the base the fork merges from; a ported part has nothing to merge from. A keeps tested designs, run reservations among them. Taking the complete access and accounting subsystems as shipped would put sign-in in the core, keep people per company and drop the Symphony's cache-write split and role and round rows. A narrower port can retain external sign-in, board-specific permissions and the usage breakdown. Its adaptation cost remains unmeasured. Either form adds a second upstream to follow. Choosing **merge-backend** B, C or D drops the evaluated port into T3 Code's TypeScript server. Selective reuse through a Rust port or an external TypeScript helper remains possible. Neither path was tried or sized.

    **B, its ideas, built anew.** For each of the four, a shape built in the product's own server: invite links, read marks per person, an actor on every record and one access check for HTTP and the socket for people; the Symphony's split plus a launch record, a cost status and the stated cost beside the estimate for the count; an agent record with grants, closed by default, for roles; a container, refusals to start by mode and a readiness route for a server. No second upstream, and nothing approved is overturned. It gives up tested code: run reservations (which serve only budgets that stop work, a later card), finance events and invoice reconciliation. Nothing of it was built or sized, and, unsized, it can be put off until it amounts to C.

    **C, nothing now.** None of the four enters the plan; Paperclip's repository stays public and the reading stays in the documents, so B can be chosen later. The Symphony's own count gaps can be fixed under any letter, so C does not hold them back; what C puts off is the four things.

    **What the forks add.** T3-family bots, same-server person scopes, task accounting and application-deployment examples give B implementation references for all four benefits. App access depends on grants, sharing can require enrollment and T3o prices its card turns from rates. Hosting an agent alone leaves application deployment open. A remains worth weighing if a small port can be measured, especially for reservations or reconciliation. The upstream comparison counts revisions and leaves maintenance labour open. [Fork histories and update procedures](orchestration-landscape-forks.md#17-keeping-up-with-an-upstream-by-having-an-agent-fold-in-its-updates)

    **Why B.** It answers each thing you named without a second outside project to follow and without going against an earlier verdict. A would follow selected code from a project that changes by hundreds of commits a week. Taking the shipped access model would reopen the verdicts on external sign-in and board-specific membership. Replacing the entire usage ledger would lose the role and round rows of **task-cost-after-time**. A port limited to reservations could preserve those decisions. Where A took Paperclip's shipped agent skill (it tells agents to focus on critical tasks only above 80 % of a budget) or the agent record with its instruction folder kept outside any repository, it would also go against the rules `workflow/no-slowing-for-usage-limits` and `memory-lives-in-the-repo`. B treats Paperclip as Orkas's card treats Orkas under its C. This is a choice of product direction: the evidence narrows it and you decide. Another option is better if you want Paperclip's product shape (a comment on **merge-backend**); if **merge-backend** is B, C or D (the evaluated TypeScript intake falls away, and a Rust port or external helper needs its own assessment); if a port is sized small with few conflicts (A for that module); if a cost of record, invoices or dollar budgets are wanted for a hosted product (a narrow A); if a container way is run and works (its deployment files copied once, an exception under B); if password sign-in is wanted (Better Auth in a signer outside the core, under B); if **product-concept-model** is A or C (B's roles item narrows); or if real losses prove small and no invites, budgets or container are wanted soon (B shrinks toward C).

    **Earlier verdicts checked.** No verdict names Paperclip, and none decides a letter; several limit A. **people-kept-where**, approved 2026-11-21 09:48: "B. This is a board specific setting. There could even be multiple boards for the same project where people have different permissions. There should however be some "non db id" in use to identify people in their comments and interactions (who decided things for example). So there will be some information that isn't the the DB only." Adopting Paperclip's company membership unchanged would reopen that decision. **boards-per-project**, approved 2026-11-26 08:13: "B, but they may even reference the same base folder. They should have different settings including people, tasks, board, decision queue tho and they could use different folders." The same conflict would apply to an unchanged company membership model. **identity-provider-how-added**, approved 2026-11-21 17:27: "B"; **group-card-who-decides**, rejected 2026-11-21 17:25: "Feels this is mixing authentication with authorization. Something should authenticate it, and give symphony the user’s auth data. This could probably leverage OAuth 2 here. And this should be some plugin that happens outside of the core of symphony’s … Which could be signed header data."; **sign-in-service-shipped**, approved 2026-11-21 17:31: "B". Importing Paperclip's core sign-in unchanged would reopen all three. A selective port could keep authentication external. **task-cost-after-time**, approved 2026-11-21 17:30: Paperclip's shipped ledger lacks the role and round rows that feed it. An adapted port can retain the board ledger. **hosted-postgresql-database-boundary**, approved 2026-11-17 20:43: "A"; **postgresql-binary-source**, approved 2026-11-15 12:32: "C. This project should only depend on it being available, not manage it's installation for now." Paperclip's embedded PostgreSQL is an answer of its own here, which no letter takes. **dream-experiments**, rejected 2026-12-01 10:02: "a human deciding goes against the principles of self improvement." A fix to the count can be judged by the board's figures under any letter. **blueprint-shape**, rejected 2026-11-23 11:14: "This should work like the create-react-app used to work like." It is the pattern for following an upstream, and A would add a second one. **desktop-client**, approved 2026-11-11 16:24: "A", with the question's "We should also have different users in the future"; B's people item serves it, and Paperclip has no desktop app. **machine-agents-whose**, approved 2026-11-26 08:06: "A"; **server-framework**, approved 2026-11-14 11:19: "A"; **pi-board-agent**, approved 2026-12-01 16:36: "A"; **pi-claude-subscription**, approved 2026-12-01 16:38: "B". These bear on who reaches an agent, the server's language and the harnesses, and decide nothing here.

    **Where the detail is.** [Several people](#several-people-on-one-instance), [tokens and cost](#tokens-and-cost-per-task), [agents by role](#agents-by-role), [a server or a cloud](#running-it-on-a-server-or-in-a-cloud), [how it is developed](#how-it-is-developed), [one backend](../../engineering/analysis/merge-one-backend.md#merge-backend), [remote access and identity](merge-access-and-identity.md), [keeping up with upstream](../../engineering/analysis/merge-upstream-tracking.md).

## How it was measured

Each unit below was checked by a skeptic (a reader told to refute it, who reopened its evidence),
audited (by two auditors, readers who check what a document may state from it, except the
Symphony's release trial, which one auditor read) and repaired, and the repair was checked.
Every Paperclip trial ran a scratch instance with a made-up company and people, with no model, no
model API key and no provider account (the instances made their own keys and signed their own
people up), started from TypeScript source through tsx, and no Docker container was built, pulled
or run. Each Paperclip process ran under a macOS sandbox profile that allowed loopback only
and refused outbound connections and writes under the real home, with a clean environment and a
scratch home. CPU is user plus system seconds of the whole process tree from the system's timer at
exit; resident memory of the tree is summed over its processes, and a maximum resident size is the
largest single process's. Wall clock is of a machine with a load average between 40 and 250, and
no wall-clock figure is a property of Paperclip. The Symphony's code and documents were read at
`b67d872b2`. The trials ran on one Mac (macOS, arm64).

### paperclip-run

`paperclipai run` from a clean clone, started from TypeScript source through tsx with Vite's
middleware (its banner reads "Mode embedded-postgres | vite-dev-middleware"), in `local_trusted`
mode with the embedded PostgreSQL. Every agent run used a stub in place of the harness, on the
older runner with the command-line engine. Two workarounds let it start in the sandbox: a stand-in
for `netstat`, and an answer to a hello probe.

| Figure | n | Min | Median | Max |
|---|---:|---:|---:|---:|
| Install CPU, user / system (s) | 1 | 53.07 / 143.25 | | |
| Package store growth (KB) | 1 | 2,625,100 | | |
| First start CPU, launch to first 200 to stop (s) | 3 | 64.22 | 64.42 | 64.53 |
| Later start CPU (s) | 3 | 22.75 | 23.33 | 23.72 |
| Tree resident memory at the first 200 (KB) | 3 | 1,078,576 | 1,082,752 | 1,101,744 |
| Processes at a first start | | 22 | | |
| Processes at a later start | | 21 (once 22) | | |
| Start to readiness, wall clock, loaded machine (s) | 5 | 109.2 | | 1,331.5 |
| Idle CPU per 60 s (s) | 3 | 0.03 | 0.98 | 0.99 |

The wall clock varied twelvefold and measures the machine, not Paperclip; the idle figure's cause
is unknown and is not Paperclip's idle cost, nor is the deploy trial's (below), whose server ran
without Vite's middleware. The agent run on the first task recorded a prompt of 0 characters,
because the stub's read of its input missed it; the second received 7,528. Goals, the board view,
the org chart, the agent's tabs, documents and diffs were not pictured.

| Host | Attempts | When | Switch |
|---|---|---|---|
| `registry.npmjs.org` | 2 a start (n=8 starts) | at start, telemetry off | `PAPERCLIP_UPDATE_CHECK=0` (read, not set) |
| `pages.paperclip.ing` | 1 | with the client open, telemetry off | `PAPERCLIP_ANNOUNCEMENTS_ENABLED=false` (read, not set) |
| `telemetry.paperclip.ing` | 5 | 3 to 17 s after readiness, telemetry at default | `PAPERCLIP_TELEMETRY_DISABLED=1` (run) |
| An AWS `execute-api` endpoint | 5 | the same | the same |
| A logo host | 30 | from the browser, icons | |
| Model providers, GitHub | 0 | | |

Every count is of attempts the sandbox refused, and the browser's own background traffic was not
recorded. The switch column marks what was run: only the telemetry switch was run, off and at its
default.

### paperclip-people

Two instances: `authenticated`/`private` on loopback only, and `local_trusted`, where everyone is
the one implicit `local-board`. Two browsers on one machine, not a network. Each figure of the
section above is from this trial: the matrix of 20 actions per role, the 23 permission keys, the 28
wall probes with and without another company's agent key, the 21 member controls, the socket of an
instance admin (2 of 2 runs, with the company named Quarry), the live frames (53 frames per page
during one run, n=1), the races (3 of 3 each), the read marks (badges 7, 4 and 3), the invite (2 of
2 signed-in openings answered "Invite not found" before Accept worked; the signed-out one-step join
was not completed), the 8 of 30 disagreements between pages and API, and the audit export. A
sign-in rate limit is on: one request was answered 429.

| Instance | Whole-tree CPU (s) | Largest process, maximum resident | Wall clock |
|---|---:|---:|---|
| `authenticated` | 662.4 | 1.70 GB | 9.7 h over three sessions, idle stretches included |
| `local_trusted` | 77.8 | 1.06 GB | |

CPU and maximum resident size are one observation per instance. The authenticated total includes
three sessions and idle periods. The sandbox refused every outside attempt. The authenticated
instance tried `registry.npmjs.org` 4 times and `pages.paperclip.ing` 5 times. The locally trusted
instance tried them 2 and 1 times respectively.

### paperclip-roles

A stub harness on the command-line engine of the older runner, in `local_trusted` mode with the
implicit board only. Five agents in four roles (ceo, cto, two engineers, qa), 29 probes each, the
prompts captured as received (7,580 to 7,584 bytes; the captures on disk, with a folder path
shortened, are 7,348 to 7,352). The default grants are 15 (75 rows over five agents). Delegation ran
15 wakes; the 16 min 47 s stall in it is untraced and is not taken as product behaviour. The memory
file that crossed projects was seen in three runs of one agent (projects Orchard, Quarry, Orchard).
What a real model does with a role was never seen. Of 412 connection attempts by the instance's Node
processes, 404 went to loopback and 8 were refused; none left the machine. The browser used for the
pictures ran outside the guard, and its traffic was not recorded.

### paperclip-deploy

The server started from TypeScript source through tsx with `NODE_ENV=production` and the compose
files' variables, `authenticated`/`private` only, against an outside PostgreSQL 18.7 made for the
trial; `authenticated`/`public` and the volume-free mode (which needs the Runner with experimental
remote storage) were read only, and the browser's traffic was not recorded.

| Figure | n | Result |
|---|---:|---|
| Migrator CPU (s) | 3 | 5.66 / 5.91 / 7.11 |
| Schema | 1 | 512 migrations, 354 tables, 94 triggers, 14 GIN indexes, `pg_trgm`, `fuzzystrmatch`; no row-level security, no full-text search |
| Health against liveness and readiness | 2 | 503 against 200 and 200 |
| Back after a PostgreSQL restart | 1 | 0.28 s |
| Fresh volume | 1 | attachments, instructions, run logs and skills lost; 8 runs failed: 1 "Secrets master key file is missing", 7 "Secret decryption failed" |
| Two servers, one database | 3 | no wake ran twice in 3 sequential wakes, no race test; the backup ran on both, 10 in 5 h |
| Idle CPU per 60 s, server process (s) | 3 | 0.02 / 0.03 / 0.04 |
| Idle CPU per 60 s, with the esbuild child (s) | 3 | 0.05 / 0.05 / 0.07 |
| Database size | 1 | 37,664,447 bytes after the first part; 38,434,495 at the end of the third |

Outside attempts: 323 to loopback and 1 refused lookup of `pages.paperclip.ing`.

### paperclip-cost

The Claude adapter with the command-line engine on the older runner, which is not the path a new
agent takes; a stub harness printing Paperclip's own fixture format, fed the fixed 1:2:4
constructions; 68 invocations of the stub over 49 runs (with 10 probes and 9 version calls). The
scenarios are the rows of the table under [cost-compare](#cost-compare); the budget runs used 3 c
limits and 1.23 c runs, for agent and project scopes (n=1 each), and a $1,000 company budget
stopped at once on 4 unpriced complete receipts and 3 pending ones. Start CPU of its two instances:
493.12 s and 108.89 s. Outside attempts, refused: `registry.npmjs.org` 4, `pages.paperclip.ing` 5.
Every share is a construction, never a rate.

### paperclip-cost-default

The harness Paperclip installs (acpx 0.22.0, claude-agent-acp 0.73.0, the Claude Agent SDK 0.3.328
with its bundled Claude Code 2.1.328), against a model stub on loopback, with a placeholder key. L1
is the ACP engine on the older runner, forced on the Mac by a setting; L2 is the Paperclip Runner,
whose daemon was built for the trial with rustc 1.99.0 against the pinned 1.97.1. macOS only: the
Linux Runner path was not run, nor Codex on the default path. The budget part ran on the
command-line engine on the older runner at 1.23 c a run.

| Scenario | L1, the ACP engine on the older runner | L2, the Paperclip Runner |
|---|---|---|
| D1, one main call | 3204/15013/—/307 at 2.39616 c stated (n=2); cache writes kept apart only in the run's result | 3223/15013/—/318 at 3.02666 c from its price table against 2.42576 c stated (n=4) |
| D7, Haiku | 0.674105 c as stated (n=2) | 0, unpriced (n=2) |
| D4, a sub-agent | the sub-agent's cost in the row, not its tokens | the ledger booked 1.72722 c for the three main calls. The harness stated 2.74564 c. Applying Paperclip's rate card to all calls gives 3.04964 c, including the sub-agent and side call |
| D5, a stop during a later call | the finished call at 0.85392 c, at least 1.2 and 1.7 s after (n=2), unchanged at 10 min | 1.00482 c, at least 2.95 and 2.97 s after (n=2), unchanged at 11 min |
| A cancel before the only call returned | | 0, unpriced (n=1) |
| D1 doubled | exactly twice D1, 4.79232 c (n=3) | the closing call not doubled, 6.02372 c |
| A model that keeps failing | rerun 7 times in about 34 min; a bound of 6 fresh continuations an hour (read) | a recovery run about 30 s after each failure, 4 runs in 14 min; one recovery run had no row at 90 min (n=1) |
| The issue a row is booked to | the woken issue, 48 of 48 rows | the woken issue, 40 of 40 rows |

D5's interrupted call returned no usage. The trial shows settlement for calls already finished
before the stop. It did not determine how either path accounts for tokens spent inside an
interrupted call. The saved files do not establish whether the bundled Claude Code consulted
the macOS keychain.

On both levels an agent never assigned has no rows. L1 records Opus 5.5 under the alias `opus`
and Haiku under its full model id. On L1 the cost of the harness's side calls (most of them
0.0304 c at the harness's rates) is booked in the next run. Their tokens and the last side call's
cost never reach the ledger. A Runner run must end through the completion tool, or it is run again.

| Reservation | n | What happened at the third run |
|---|---:|---|
| 0 or 0.5 c | 3 each | a hard stop at 3.69 c spent, 0.69 c over |
| 1.0 c | 1 | refused before it started |
| 1.23 c | 3 | refused before it started: "Available budget is reserved by unfinished runs"; no incident, no pause, the agent in error with no cause shown, and the held amount on no figure |

The L2 gap of 0.6009 c, the sub-agent's missing share, the side call's 0.0304 c and the 0.69 c
overshoot are properties of the stub's fixed numbers, never rates.

### symphony-cost-tip and symphony-cost

The Symphony's side ran debug programs built at `b67d872b2`, fed hand-written transcripts in the
ordinary 1:2:4 construction and the workflow's 1:2:4:8 construction, with no network sandbox
(only logs and the list of open files were read). The beat-race trials forced a lock. The
1-minute load around the scenario batches was 66.8 to 86.4. Prices come from its embedded table
(Haiku 5.5 at the list price read 2026-11-16; the stated $0.0123 ignored; Haiku 4.5 and dated
ids unpriced; a subscription labelled "estimated at API list prices"). Of the 350 play beats,
206 counted, 142 found no call and 2 left tokens pending. None ran out. The same scenarios on
the installed release, `383eb30b4`, differ in the six places the table's last column names (rows
4, 5, 13, 15, 17 and C1). The causes of the differences in rows 4, 5 and C1 are not confirmed;
those in rows 13 and 15 follow from the later counting of sub-agents and workflow agents on the
session's task, and the floor mark of row 17 (the mark that a figure is a lower bound) came
after the release, which has no reread.

The trial assumed the fork-session layout and scripted order of work. It did not compare them with
real sessions. Reports, day files and stats were read in code, and the task page was not pictured.
The Codex launch record was written through the store API without running the launcher or callback.
A reread cannot undo double counts, move calls already counted on the wrong task, or recover a
session no beat read. The forced locks and short waits show the mechanism on this machine. Its
frequency in real work at the normal 2 s wait remains unknown.

### cost-compare

The comparison sets the two trials' scenarios side by side, one row each. Each side's reference
cost is circular (each priced what was fed by its own rule), so cost decides no row; the sub-agent
lead holds on the command-line engine only and is not confirmed, and the Codex row rests on a
convention the stubs were written to. A row is judged only where both sides were fed the same
events by the same act. The 11 rows judged are 1, 3, 6, 9, 12, 13, 16, 17, 19 (in the form both
played on Haiku 4.5), C1 and C2: a run's whole total on the right task, Paperclip 10 and the
Symphony 7, both missing row 6. The 7 of them where both totals are whole are 1, 3, 12, 16, 19, C1
and C2: the four kinds kept apart, the Symphony 7 and Paperclip 2 (rows 16 and C2, which feed no
cache writes). Rows 2, 4, 5, 7, 8, 10, 11, 14, 15, 18, 20, X and row 19's other models are not
comparable: one side did not play them, the acts differ, or, for rows 18 and 20, the two sides'
reference costs answer different questions. For the separate 13-row set (1, 3, 6, 9, 11, 12, 13,
16, 17, 18, 20, C1, C2), exact equality in four token kinds and each trial's own reference cost
gives Paperclip 2, the Symphony 7 and its release 6. Tokens alone give 3, 8 and 7. That calculation
answers a different question from the 11 shared scenarios.

The table gives tokens as input/cache read/cache write/output ("—": no such column). In the
Symphony's column, "unattended" is what its board holds from beats alone, "plain reread" what a
reread by hand adds, and "with `--on`" a reread aimed at the task from a given time. On the
default path a row names its own scenario (D1, D4, D5) where the feed differs from the opt-in
path's (the command-line engine on the older runner); the default path is the ACP engine on the
older runner (L1) and the Paperclip Runner (L2). The feeds differ so: D1 runs on
claude-opus-5-5 and the harness adds small calls of its own, D4 adds a closing call and a side
call, and D5 stops during a held second call. The Symphony's release, `383eb30b4`, is shown only
where it differs.

| Scenario | What was fed | Paperclip, opt-in path | Paperclip, default path | The Symphony at `b67d872b2` | The release, where it differs |
|---|---|---|---|---|---|
| 1, S1: one run | 1201/15013/2003/307 | 3204/15013/—/307, the stated $0.0123 (n=2) | D1, on claude-opus-5-5 with the harness's own calls: L1 3204/15013/—/307 at 2.39616 c stated; L2 3223/15013/—/318 at 3.02666 c from its price table (n=4) | exact, $0.000674105 (n=2) | |
| 2, S1 in the Symphony's scripted form | 1201/15013/2003/307 | not played: a run is bound to its issue before its first message | not played | 343/4289/572/87 unattended; plain reread 1030/12869/1717/264; with `--on` exact | |
| 3, S2: a resumed session | 2012/37320/2412/518 | 4424/37320/—/518 in two rows (n=2) | L1 4424/37320/—/518 at 3.8236 c; L2 4462/37320/—/540 at 4.576 c | exact (n=2) | |
| 4, S2 in the scripted form | 2012/37320/2412/518 | not played: row 3 is its one form | not played | 1376/22428/1891/354 (n=2) | 171/2144/286/43, tokens left pending |
| 5, S2 in a forked session file | 2012/37320/2412/518 | not played: it resumes into the same session only | not played | 3213/52333/4415/825, the first part counted again (n=2) | 3556/56622/4987/912 |
| 6, S3: one session works A, then B | A 503/9001/601/101; B 709/11003/307/203 | A 2120/20004/—/304, B 0; B's page shows the whole run (n=2) | not played: no run worked two issues | A 1212/20004/908/304, B 0 (n=2) | |
| 7, S3 with A released first | as row 6 | not played; separate runs per issue gave A 1104/9001/—/101, B 1016/11003/—/203 (n=1) | not played | A and B exact (n=2) | |
| 8, S3 in the scripted form | as row 6 | not played: row 6 is its one form | not played | A 533/9287/559/116, B 202/3143/87/58, 71/1285/85/14 on no task | |
| 9, S4: the run dies with no closing result | 401/7001/503/151 | 904/7001/—/151, unpriced at $0, then an automatic retry (n=2) | not played: the harness closes with an error there | 171/3000/214/64, $0.00010585; reread makes it exact | |
| 10, S4 dying inside a Bash call | 401/7001/503/151 | not played in this variant | not played | exact (n=2) | |
| 11, S5: the run is stopped partway | 401/7001/503/151 | no ledger row about 9 h later; 904/7001/151 kept as pending on the run (n=2) | D5, a stop during a held second call after one finished call: L1 904/7001/—/151 at 0.85392 c; L2 the same at 1.00482 c (n=2 each) | 57/1000/71/21 on the task; the rest pending or unread | |
| 12, S6: a failure, then a retry | 1202/10006/802/254 | 2004/10006/—/254, both runs (n=2) | not played: every retry failed there | exact (n=2) | |
| 13, S7: a sub-agent in its own file | 2010/16002/912/568 | 2922/16002/—/568, the sub-agent in the total (n=2) | D4, S7's calls plus a closing call and a side call: L1 1608/13001/—/257 at 2.74564 c; L2 1627/13001/—/268 at 1.72722 c: the sub-agent's tokens in neither | 1379/14286/791/389 (n=2); reread makes it exact | 907/13001/701/257, main thread only |
| 14, S7 with the sub-agent inline | 2010/16002/912/568 | not played in this form | not played | exact (n=2) | |
| 15, S7 with workflow agents | 2010/16002/912/568 | not played | not played | 1421/14401/799/400; reread makes it exact | not playable |
| 16, S8: one message id on three lines | 353/4001/0/89 | 353/4001/—/89 once (n=2) | not played | exact (n=2) | |
| 17, S9: Codex | 1409/12011/0/353 | 1409/12011/—/353, estimated 0.87502 c; 97 reasoning tokens stored nowhere (n=2) | not played: Codex not run | 0, with a floor mark (n=2) | 0, with no floor mark |
| 18, S10: the harness states $0.0123 | as S1 | $0.0123 as stated (n=2) | D1 and D7, the harness stating a cost of its own: L1 books it; L2 its price table, Haiku 0 unpriced | $0.000674105 from its table, the stated cost ignored | |
| 19, S10 with no cost stated | as S1 | unpriced at $0, for Haiku 4.5 and for Opus (n=2 each) | not played: a cost was stated on every run | Haiku 5.5 estimated; Haiku 4.5 or a dated id unpriced (n=2) | |
| 20, S11: a subscription, no API key | as S1 | 3204/15013/—/307, `subscription_included` at $0 (n=2) | not played: a placeholder key made every run metered | $0.000674105, not marked as a subscription | |
| C1, S1 doubled | 2402/30026/4006/614 | 6408/30026/—/614 (n=2) | D1 doubled: L1 exactly twice D1 at 4.79232 c (n=3); L2 6427/30026/—/625 at 6.02372 c, the closing call not doubled | exact | exact only in its end state |
| C2, no work | 0 | 0 | 0 on both levels (n=1 each) | 0 (n=2) | |
| X, a beat's write after its wait | 1201 input in 3 calls | not tested; one row a run, by key, read | not tested | doubled in 6 of 6 with a forced lock, 4 of 10 at a 0.3 s wait; 0 of 350 ran out at 2 s | |

### The feature map, for Paperclip

The map is made by readers, agents each given one task: a matcher proposes links between two
systems' features from the code of both, a searcher looks for a counterpart no matcher found, a
skeptic tries to refute each link, and two readers who are not told what the map holds read nearly
every conflict and same link again. Paperclip's features with no link to the Symphony number 179,
to T3 Code 169 and to Orkas 266; with no same, partial or conflict link, 202, 178 and 275. The
readers mark 343 of its features working, 105 mature and 100 experimental.

Of Paperclip's 136 conflict and same links, 135 are read at the code by two readers, each alone
and not told what the map holds, and settled against the map by a third under a fixed rule (63
conflict and 72 same read so); one, `t3:t3-persistence-runtime.sqlite-store ~
pc:deploy-cloud.external-postgres` (conflict), is decided together with the other links that turn
on the same fact. Each change of relation and each removal a settlement makes is weighed again by
two auditors unless such a group decides it. Read by two is not confirmed by two: on the whole map
both readers gave the relation the map holds on 95 of 117 conflicts and 96 of 104 same links read
so, and six links whose relation the readers' yardstick quoted as an example are read again by
readers whose yardstick leaves it out. Of Paperclip's 1,265 partial and complements links, 265
(250 of 1,212 partial, 15 of 53 complements) are read by two readers the same way. Of the other
1,000, 568 (558 partial, 10 complements) rest on a matcher or a searcher and one skeptic, and 432
(404, 28) are reopened under the definitions alone, 277 of them by a second reader and 155 only by
one skeptic after the searcher who made them. Of a sample of 96 drawn by a hash, 11 ended
changed (5 removed, 3 to same, 2 to conflict, 1 to complements); the sample is no rate for the
whole. No link was tested by running.

## Not established

- **No real model ran anywhere.** What a model does with a role, a prompt or a budget was never
  seen; every token figure is of a scenario with fixed numbers, never a rate of real work.
- **No container** was built, pulled or run, so the container and cloud paths are read; no built or
  packaged start was run; `authenticated`/`public` and the volume-free mode were not run.
- **Several people over a network** were not run, and the network was seen only while refused.
- **Read, not run**: whether `PAPERCLIP_SECRETS_MASTER_KEY` keeps secrets across a replacement; the
  bound of 6 fresh continuations an hour for a failing model; the Linux Runner path; Codex on the
  default path; roles and people on the default path; what the announcement and update-check
  switches stop (neither was set in the run that saw those hosts).
- **Effort**: the size of a port and the effort of following Paperclip (only the churn is counted);
  the size of the real-session losses on either side.
- **Not shown**: whether the `ghcr.io` image is public; the Cloud control plane; the cause of the 16
  min 47 s stall.
- **Pages**: the Symphony's and T3 Code's pages were not checked against their servers in the same
  way.
- **The licence** is quoted, not judged: what it asks is not established here.
- **Other projects**: no project outside the four is weighed here.
- **One commit**: every count is of `7636441c46`, and the project changes by hundreds of commits a
  week.
