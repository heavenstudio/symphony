# Orkas as a third system

None of Orkas's code should enter the product the owner is weighing, one made by merging the
Symphony with T3 Code. Orkas, an open-source desktop app where one person works with named agents
that keep their own instructions and memory across projects, should serve only as a worked example
for what other decisions build.

Three facts carry this, read from Orkas's code and git history, not run. Orkas's named-agent,
automation and reflection modules import its model runner or its conversation bus, the 12,630-line
file that routes every message and runs every turn. So the named agent cannot be taken apart from
them. The one module that comes away alone, the memory store `memory.ts`, keeps memory in per-user
files outside any repository. That goes against the Symphony's rule that what must outlast an
agent's session is committed where every agent sees it, never kept in an agent's own memory folder.
Following Orkas's releases would add a second project to track beside T3 Code, and its public
history holds 1,137 commits in 31 weeks, partly large commits whose origin git does not show.
Taking no code gives up Orkas's tested code, and no estimate exists of building named agents,
memory and automations new.

Paperclip offers a second working example of a named agent. Its company can assign the same agent
issues in several projects. That option makes the ownership decision clearer and leaves the cost
of extracting Orkas's modules in place. [Concepts across the four systems](#concepts-across-the-four-systems)

The sources are Orkas `ac61f61801`, T3 Code `ec128fa4f9` and Paperclip `7636441c46`.
The Symphony was read at commit `b28ecf796` and checked again at `b67d872b2`. Behaviour is read from
code unless marked as run. Orkas [ran from source](#how-it-was-measured) on a loaded machine with no model, so nothing
its agents do was observed. The decision card under
[the choice](#the-choice) puts this to the owner as three options: A takes Orkas's modules and
follows its releases, B copies its memory store once, and C, recommended, takes none.

## How Orkas is built

Orkas is an open-source desktop app in which one person, on one machine, works with a default
agent, the Commander, and with named agents that each keep their own instructions, skills
(packaged instructions for a kind of work) and memory across projects. It is one Electron 42
program in TypeScript run through tsx (a runner that compiles each file as it loads), with its
state in JSON and Markdown files. Its Electron main process is the backend and serves nobody
else: it has no server and no port another machine can reach, and the window reaches it only
through Electron's IPC (the message channel between a window and the main process): 403 invoke
channels, 9 streams and pushed events (`orkas/src/main/ipc/index.ts`). The picture shows the
processes; look at the centre box, which holds every conversation, every agent loop and the writer
of every store. Its
"8 s after start" for remote config is the delay the code sets from the main process's start-up
step (`orkas/src/main/index.ts:1751`); the trial first saw that call about 31 s after launch, on a
loaded machine running the source ([outside attempts](#how-it-was-measured)).

![Orkas's processes: one Electron main process holding the conversation bus and the agent loop, one window, agent CLIs and helper programs as its children, a tree of files as its store, and orkas.ai and model providers over HTTPS](orkas-evaluation/orkas-topology.svg)

- **The window** is 95 classic-script files in `orkas/src/renderer/modules/`, 82,443 lines, loaded
  by 80 `<script>` tags (the picture's "80 scripts") in a fixed order with no framework, no
  imports and no bundler (`orkas/src/renderer/index.html`).
- **The conversation bus**, `orkas/src/main/features/group_chat/bus.ts`, is 12,630 lines: it
  admits every message, routes it, runs every turn and records every run.
- **Worker threads** inside the main process rebuild the search index, build conversation history
  and run each app's SQLite (one `data.sqlite` per app, shipped or made in chat,
  `orkas/src/main/features/web_apps/runtime.ts:188`).
- **Children**: the agent CLIs; a per-run bridge, `orkas/bin/orkas-bridge.cjs`, that gives a CLI
  Orkas's tools over MCP (the Model Context Protocol, a standard way to hand tools to an agent) on a
  socket of mode 0600 with a per-run token; 11 connector MCP servers in `bin/`; ffmpeg and
  whisper.cpp.

Every record is a file, every path a function in `orkas/src/main/paths.ts`, and a file is written
whole to a temporary name and renamed (`orkas/src/main/storage.ts`). `cloud/` is named for a sync
the public source does not run.

| Folder | What it holds | Written how |
|---|---|---|
| `<uid>/cloud/chats/` | each conversation as JSONL, one message a line as a JSON record, with members, state and run board | lines appended; other files whole, temporary plus rename |
| `<uid>/cloud/projects/<pid>/` | `project.json`, `bindings.json`, rules (`ORKAS.md`), `MEMORY.md`, goal, to-dos, automations | whole, temporary plus rename |
| `<uid>/cloud/agents/<aid>/` | `agent.json`, two reflection notes, learned and private skills | whole, temporary plus rename |
| `<uid>/cloud/memory/` | `USER.md`, the shared `MEMORY.md`, one `MEMORY.md` per agent | whole, temporary plus rename |
| `<uid>/local/` | this machine only: CLI run records, sealed keys, daily signals, the shipped marketplace copy | files |
| `chats.db`, the Library's `vector.db` | conversation search and file vectors | SQLite |

### How an agent runs

The second picture follows one message. Look at where the Commander's three choices lead: it
answers itself, runs a named agent in the same process, or starts a CLI as a child process. The
numbers below are the picture's.

![A message's path in Orkas: the person sends, the bus admits it, the Commander answers or hands it to a named agent in process or to a command-line agent started as a child, which reaches Orkas's tools through the bridge](orkas-evaluation/orkas-agent-path.svg)

- **1, send.** A message reaches the bus (`bus.ts` `enqueue`), which makes it a task on the
  conversation's run board: the conversation's own list of its tasks, `tasks.json`, each queued,
  running, waiting for input, blocked, done, stopped, failed or cancelled
  (`orkas/src/main/features/group_chat/task_board.ts:53-61`). A run-board task is neither a
  Symphony task nor an Orkas to-do.
- **2, the floor.** With no @-mention it goes to the floor (the agent that answers a message
  addressed to no one), the Commander by default.
- **3, dispatch.** The Commander answers itself, or calls `dispatch_to` (run a named agent on a
  task, which adds a run-board task) or `hand_off_to` (give it the floor).
- **4, a turn.** The bus runs each turn (`runActorTurn` in `bus.ts`): a named agent in process
  runs the same agent loop as the Commander, up to 500 rounds of model call and tools
  (`orkas/src/core-agent/src/config/schema.ts:37`); a CLI agent's turn goes to the CLI runner
  (`_runCliAgentTurn`).
- **5 and 6, a CLI as a child.** The CLI runs as a child in the conversation's coding folder and
  reaches Orkas's to-dos, memory and connectors through the bridge's socket. Its own session id is
  kept and resumed at its next turn, except for the Hermes CLI, one of the twelve kinds, which
  declares no resume (`orkas/src/main/features/local_agents/context.ts:196-199`).
- **7 and 8.** A permission request goes to the person's approval dialog (lower left in the
  picture), and the turn's events stream back to the window.

Four facts about that path bear on any reuse:

- A permission grant ends with its run (`orkas/src/main/features/local_agents/runner.ts:2420`;
  `orkas/src/main/features/group_chat/bus.ts:1508-1514`); an unanswered CLI prompt denies after
  10 minutes (`orkas/src/main/features/local_agents/cli_permissions.ts:36`); an in-process run
  grant is memory-only (`orkas/src/main/model/core-agent/bash-permissions.ts:1-20`).
- After a restart, every queued, running or blocked task of the run board is cancelled
  (`orkas/src/main/features/group_chat/task_board.ts:335-343`); a task waiting for input survives.
- A named agent's tool list is a starting set; more groups can be added in a turn
  (`orkas/src/main/model/core-agent/runner.ts:1227-1237`;
  `orkas/src/main/model/core-agent/tool-catalog.ts:143-148`). A tool group is a named set of tools,
  such as workspace read or office files.
- The account-wide permission mode binds in-process agents only
  (`orkas/src/main/features/permissions.ts`); CLI agents follow their own `permission_policy`
  (`orkas/src/main/features/local_agents/registry.ts:54-57`).

### Memory and reflection

Memory is four tiers of bounded Markdown, entries separated by a line holding only `§`, each with
no id, date or author (`orkas/src/main/features/memory.ts:25-33`, `:140-153`). All tiers in reach go
into the prompt every turn. A project's memory is written by the default agent, by named agents and
by command-line agents working in that project. Only the user and shared tiers are the default
agent's alone.

| Tier | File | Cap | Who writes it | When it is injected |
|---|---|---|---|---|
| user | `memory/USER.md` | 1,500 characters, 16 entries | the Commander | every turn, every conversation |
| shared | `memory/MEMORY.md` | 2,500 characters, 16 entries | the Commander | every turn, every conversation |
| project | `projects/<pid>/MEMORY.md` | 2,500 characters, 16 entries | the Commander, named agents, CLI agents working in the project; an anonymous worker (an unnamed helper the Commander starts for one sub-task with `run_worker`) carries no agent id and is given no memory, to read or to write | every turn of a conversation in that project |
| agent | `memory/agents/<aid>/MEMORY.md` | 2,000 characters, 16 entries | that agent | every turn the agent takes; the file is account-wide, so it follows the agent into every project |

Who may write which tier is set in code (`orkas/src/main/model/core-agent/runner.ts:687-690,753-757`
in process; `orkas/src/main/features/local_agents/bridge.ts:242-245,617-628` for CLI agents), and
which sessions get memory at all in `orkas/src/main/model/core-agent/session-store.ts:95-104`.

Reflection is a separate background review, not a memory write. Once after start-up and then every
14 hours it takes at most 5 agents with new activity and 4 hours since their last review
(`orkas/src/main/features/reflection-orchestrator.ts:7-9`, `:81-89`), and a model rewrites each
one's `COMPETENCE.md` and `LEARNING_STRATEGIES.md` and creates, patches or deletes its learned
skills, which the next turn's prompt carries. Neither a person nor another agent reviews a change
before it takes effect, and nothing measures whether it helps; the person can only switch the whole
review off.

### Layers

The third picture shows what imports what. Look at the red arrows: they point up, against the
layers, where the model layer imports the features and both call into the bridge to the window. Its
"k" figures are thousands of code lines counted by scc, a counter that leaves out blank and comment
lines, over a whole folder: the window's 93k counts its scripts, styles and pages together (71,342,
19,906 and 2,070 code lines by scc at the commit read), where the 82,443 above are the whole lines
of its 95 script files alone. The agent core reaches model providers through the pi-ai library
(`orkas/package.json:94`), and `#core-agent` is the name the model layer imports it by.

![Orkas's layers: the agent core and the utilities import nothing above them, while the model layer, the features and the bridge to the window import one another](orkas-evaluation/orkas-layers.svg)

The agent core and the utilities import nothing from above. Inside `src/main`, 31 of the model
layer's 68 files import the features, and 30 files of the features (359 files in all, by the
picture) import the model layer, so the modules A would take do not stand apart from the bus and
the runner.

Orkas is not a server: its only listeners are the per-run bridge socket and a loopback proxy for its
own children. It is not multi-user: one local account, no people on a project; sign-in, cloud sync,
shared projects and publishing are only in the packaged app (`orkas/README.md:90-91`, `:265`). It
is not a code-change pipeline: no commits, no worktrees (a separate checkout for one task); diffs
exist only as the in-process agent's own ledger (`workspace_diff`), shown to no person, and CLI
agents leave only write paths. [The architectures](../../engineering/analysis/merge-architectures.md)
compares the process boundaries.

## Orkas on the feature map

[The feature map](merge-feature-map.md) inventories 220 Orkas features and one internal mechanism
at `ac61f61801`. Across the four systems it inventories 1,619 features and 43 internal mechanisms.
The table counts Orkas features once in their own product area. A feature can meet several features
in another system, and the descriptions are split at different levels of detail in each system.
The last column gives the exact name to search for in the map.

| Area | Orkas features | Without a Paperclip link | Without any cross-system link | Example without a cross-system link |
|---|---:|---:|---:|---|
| Agent sessions | 26 | 2 | 2 | Programmatic tool calls in QuickJS |
| Agents as roles | 24 | 3 | 1 | Per-agent output format |
| Knowledge and memory | 21 | 6 | 6 | Local embedding in an isolated process |
| Conversation | 18 | 4 | 1 | Attach Library files or ask Commander |
| Work tracking | 15 | 1 | 1 | Bulk clean-up of old to-dos |
| Review and decisions | 2 | 0 | 0 | — |
| Documents | 6 | 1 | 0 | — |
| Code changes | 1 | 0 | 0 | — |
| Verification | 2 | 1 | 0 | — |
| Observability | 6 | 0 | 0 | — |
| Settings | 6 | 2 | 0 | — |
| Identity and access | 7 | 0 | 0 | — |
| Notifications | 3 | 0 | 0 | — |
| Terminals and processes | 4 | 1 | 0 | — |
| Projects and workspaces | 12 | 2 | 1 | Workspace file tools |
| Extensibility | 19 | 1 | 1 | Direct commerce store connectors with user-owned keys |
| Platform shell | 11 | 4 | 2 | Follows the OS proxy |
| Persistence and sync | 11 | 3 | 1 | Clean up old conversations |
| Development infrastructure | 3 | 1 | 1 | Native modules under Electron's ABI |
| Content production | 20 | 17 | 15 | DeepResearcher agent with citation checking |
| Other | 3 | 2 | 2 | My Apps: keep apps built in chat |
| **Total** | 220 | 51 | 34 | |

Fifty-one Orkas features have no recorded Paperclip link. Of these, 17 do have a link to the
Symphony or T3 Code. The remaining 34 have no recorded link to any other system. Among the latter
are 15 features in content production and six in knowledge and memory. The readers searched
from Orkas outwards for matches to the Symphony and T3 Code, without a further search of its lone
features in that comparison. For Paperclip they searched in both directions. Of the 51 Orkas
features without a Paperclip link, 11 received a further search after the initial matching. These
are counts of what the search linked. [How the map was measured](merge-feature-map.md#how-it-was-measured)

| Orkas compared with | All links | Conflict | Partial | Same | Complements |
|---|---:|---:|---:|---:|---:|
| The Symphony | 114 | 16 | 91 | 2 | 5 |
| T3 Code | 163 | 8 | 125 | 22 | 8 |
| Paperclip | 346 | 17 | 297 | 21 | 11 |

A partial link covers part of the other feature's job. A conflict concerns the same job with
incompatible models. The same relation denotes one job at comparable detail. Complements are
different jobs where the output of one could feed the other. These distinctions matter in three
places.

- **Named agents.** The map marks the Orkas agent definition and Paperclip's company agent as a
  conflict. Both can keep a name and instructions across projects. Orkas gives the account
  ownership of its `agent.json`. Paperclip requires a company for every agent row and can name a
  manager in that company. At the level of creating an agent by hand, the graph instead records a
  partial overlap. See `orkas/src/main/features/agents.ts:217`,
  `paperclip/packages/db/src/schema/agents.ts:20-43` and [the comparison below](#concepts-across-the-four-systems).
- **Memory and review.** Orkas's four memory tiers conflict with the Symphony rule that durable
  agent learning belongs in the repository. They partially overlap Paperclip's personal files for
  an agent. The map links Orkas's reflection and the rules for what it may write as partial
  overlaps with the Symphony's count-triggered review. Orkas's reflection conflicts with
  Paperclip's optional Reflection Coach. Orkas lets an agent rewrite its own notes and learned
  skills. The coach's instructions require it to examine another agent's work, propose a change
  and request acceptance before applying it. The Symphony's independent reviewer and Orkas's
  to-do review overlap only in part. See `orkas/src/main/features/reflection-orchestrator.ts`,
  `paperclip/server/src/built-ins/agents/reflection-coach/AGENTS.md` and
  [memory and reflection](#memory-and-reflection).
- **Scheduling.** The map marks T3 Code's scheduled tasks and Orkas's scheduled automations as the
  same job. Orkas's handling of a missed run overlaps both T3 Code and Paperclip in part. Orkas
  binds the schedule to one installation and catches up the latest occurrence up to 12 hours old.
  T3 Code runs overdue interval or one-time tasks and skips a fixed-time run more than 10 minutes
  late. Paperclip lets each routine select a missed-run policy. See
  `orkas/src/main/features/auto_tasks.ts`, `t3code/apps/server/src/scheduledTasks/Schedule.ts:78-86`
  and `paperclip/server/src/services/routines.ts`.

## Concepts across the four systems

The Symphony assigns agents roles on a shared project task. T3 Code puts a conversation with an
agent in a thread. Orkas and Paperclip both have a named agent that outlives the work on one
project. They answer differently when two projects want the same agent.

| Question | Orkas | Paperclip |
|---|---|---|
| Who owns the agent? | One local account owns the agent definition. A project's bindings name agents by ID, so binding the same agent leaves its definition in one place. | An agent row belongs to one company. Its fields include name, role, optional title and manager, adapter configuration and monthly budget. |
| What identifies its work? | A person or the Commander can address the agent in a conversation. A to-do can name its owner. | An issue can name an agent as its assignee. A role is separate from the agent ID. In one trial, the same agent took issues in two projects of its company. A second company could not assign it. |
| What carries across projects? | The account-wide agent definition, its instructions, its skills and its own memory tier. | In that trial the agent received the same system file each time. A memory file written in the first project reached it in the second through a per-run copy of its instruction folder. Its issue workspace and harness session did not travel with it. |
| Where are permissions enforced? | A tool list supplies a starting set that can widen for a turn. In-process agents share the account mode, while command-line agents have a separate policy. | Agent grants and other permission fields are distinct from the role label. With five agents answering 29 probes each, only one probe differed by role. The CEO agent could change another agent's permissions. |

Orkas's agent record and its project bindings are defined in `orkas/src/main/features/agents.ts`
and `orkas/src/main/features/projects.ts`. Paperclip's agent and assignment fields are in
`paperclip/packages/db/src/schema/agents.ts:20-43` and `paperclip/packages/db/src/schema/issues.ts:57`.
The Paperclip role and cross-project trials used a stub in place of the harness's command-line
program, the CLI engine on the legacy runner, and no model or provider account. They establish
what Paperclip did on that path. The Orkas account and memory behaviour in the table is read from
code. [Agents by role](paperclip-evaluation.md#agents-by-role) ·
[Projects, sessions and named agents](projects-sessions-agents.md#side-by-side) ·
[Permissions and pipelines](permissions-and-pipelines.md)

Orkas's record supplies an example of a personal agent that joins projects. Paperclip's supplies
an example of a company agent to which several projects can assign tasks. Orkas also has a
conversation run board and project to-dos. In the public source, a person can approve a to-do.
Orkas has no pull-request delivery gate or company membership record.
[How Orkas is built](#how-orkas-is-built) · [Several people on one instance](paperclip-evaluation.md#several-people-on-one-instance)

Orkas's own concepts, read from code:

- **A named agent:** `agent.json` with instructions, skills, tool groups and memory, held by the
  account.
- **A project:** an optional folder of conversations, rules, memory, goal and to-dos; no
  repository.
- **A one-off request:** the default, a loose chat with the Commander, movable into a project and
  back.
- **Memory:** four Markdown tiers injected every turn, plus reflection notes and learned skills.
- **A permission grant:** one account-wide mode for in-process agents, a per-agent policy for CLI
  agents; a grant ends with its run.
- **A scheduled job:** automations once to monthly, global or per project, fired by one device,
  with one catch-up.
- **A verdict:** the user approves a to-do in review; no verdict text is kept.
- **A landing:** none: Orkas makes no commits.

The shipped named agents are on Orkas's AI Team page, pictured here.

![Orkas's AI Team page: the Commander above the marketplace count of 15 shipped agents, nine of them in view, each with a version, a category and a count of skills](orkas-evaluation/orkas-agents.webp)

Orkas's named agent belongs to the account and joins a project by being bound to it
(`orkas/src/main/features/projects.ts:138-142`), carrying the same memory into every project. In a
project's conversation it can replace the project's instructions whole (`project_instructions`,
`orkas/src/main/model/core-agent/runner.ts:804-811`). The order of authority in its prompt is text
the model is asked to follow, not a check in code
(`orkas/src/main/prompts/chat_project_context_policy.md:3-11`). How one product could hold all
three concepts is [projects, sessions and named agents](projects-sessions-agents.md); who may do
what is [permissions and pipelines](permissions-and-pipelines.md); where lessons would live is
[the memory layer](../../workflow/analysis/memory-layer.md).

## What running it showed

Orkas was started from source under macOS `sandbox-exec`, in its own test mode, hidden, with no
account or key, and every outside call was refused by a guard script the trial loaded into the
app, not by the sandbox ([How it was measured](#how-it-was-measured)). The whole English interface
came up with no sign-in wall. Projects, rules, memory, to-dos, custom agents and search worked
with no model, and a daily automation could be created. With no model, nothing of its agents,
memory recall, reflection or automations was seen at work. Two terms of the table: an
undriven fresh start is a first start on empty data with nothing clicked, and the work control is
a minute of cycling pages and running a search, to set against idle. No figure here is compared
with T3 Code or the Symphony: the rows that bear on [the choice](#the-choice) are the network
attempts, the programs it started and what it wrote; the cost rows describe the app.

| Step | Run or read | What was seen |
|---|---|---|
| Install | run, n=1 | `npm ci --ignore-scripts` took 29.77 CPU s; the run copy is 1.49 GB |
| First start | run, n=3 | a median 10.41 CPU s to ready (9.60 to 14.26); no sign-in wall, the whole English interface |
| Second start, same data | run, n=3 | a median 4.61 CPU s to ready (4.37 to 4.65) |
| Idle, nothing driven | run, n=9 windows of 60 s | a median 0.73 CPU s per 60 s (0.64 to 0.82) with 389.6 MiB resident (376.5 to 401.0); the GPU process took 0.38 to 0.41 CPU s of each window |
| Work control, pages cycled and a search | run, n=3 | 10.53 / 11.38 / 11.55 CPU s per 60 s (min / median / max), about 15 times idle |
| Home | run | a composer addressed to the Commander and nine one-click example tasks |
| Sending a message | run | the dialog "No model has been added, so this feature is currently unavailable."; the message was stored nowhere |
| A project | run | created with a rule, two to-dos (one unassigned, one given to a shipped agent) and one memory entry |
| To-do | run | four columns, grouped by project or by status, with an Auto switch |
| Auto | run | one daily automation at 09:00 created and enabled; saved as global although the form offered the project; it never fired during the trial |
| AI Team | run | the Commander and 15 shipped agents, an agent's own page, and Create agent |
| An agent created | run | the no-model dialog showed, and the agent was saved with an empty workflow |
| Skills, Apps, Connectors | run | 24 shipped skills; 2 apps; the Connectors page shows "Available 190" |
| Marketplace | run | agents and skills "Nothing here yet" offline; an Open Source list of 6, bundled in `orkas/src/main/data/oss-projects.json` |
| Network attempts, first start | run, n=5 | 60 calls to orkas.ai per undriven fresh start, the last 93 to 145 s after launch, every one refused and retried; no other outside host |
| Network attempts, second start closed right after ready | run, n=3 | 8 / 10 / 11 refused calls in the 18 to 23 s before the trial closed the app, so cut off by the close |
| Network attempts, second start left open | run, n=1 | 48 refused calls, all in its first 74 s |
| The telemetry switch | read | `ORKAS_TELEMETRY_DISABLED=1` stops only the star report; the test mode switches off the lifecycle analytics (`orkas/src/main/index.ts:1793`) and the office sweep (`orkas/src/main/index.ts:785`) |
| Programs it started | run, first start only | the machine's installed `claude --version` and `opencode --version`, once each; `opencode` wrote a 6,896,176-byte runtime library into the trial's temporary folder |
| What it wrote | run, n=3 (data root); n=1 (the automation, in the walk) | a data root of about 5.16 MB in 505 files; the only SQLite file is `chats.db`; each automation's `config.json` holds `device_name`, the machine's real name |
| A dark theme | read | the window's own styles hold no `prefers-color-scheme` rule; the two bundled apps' styles do have a dark block (`orkas/resources/builtin/apps/*/style.css`) |

The screens, in the order of the rows above (the AI Team page is pictured under
[concepts across the four systems](#concepts-across-the-four-systems)).

![Orkas's home page on a first start, with nothing created: a greeting, a composer addressed to the Commander, and nine example tasks](orkas-evaluation/orkas-home.webp)

![After sending a message with no model: the app has moved to Settings, Models, and a dialog says no model has been added, so the feature is unavailable](orkas-evaluation/orkas-no-model.webp)

![A project named Orchard with two to-dos in the pending column, one unassigned and one given to a shipped agent, and one saved memory entry in the context panel](orkas-evaluation/orkas-project-memory.webp)

![The Auto page with one automation, Orchard morning check, daily at 09:00, sent to the Commander on this device, enabled, filed under Global](orkas-evaluation/orkas-automation.webp)

![A custom agent named OrchardKeeper as saved with no model: a one-line description, output format Auto, and the workflow shown as unset](orkas-evaluation/orkas-agent-detail.webp)

## How it is developed

This bears on A alone: it is what following Orkas's releases would mean. From git alone, at
`ac61f61801`. **Pace:** 1,137 commits in 31 weeks, 252 of them merges (205 pull-request merges);
commits on 80 of the last 84 days; 24 release tags, one every 9.1 days on average (median 10).
**Sync commits:** before 2026-09-23, 16 of 458 ordinary commits begin "Sync" and hold 45.5% of the
lines changed (501,980 of 1,103,921); their subjects name release numbers outside this
repository's scheme, so that they bring in releases of a separately developed line of the product,
which git cannot show, is an inference. **Large commits:** 37 single commits of over 5,000 lines
(not Sync, not generated) have an origin git does not show; 27 are dated on a tag day and 34 came
through a merged branch. One commit, `c48e9120`, holds about 1.015 million of the 2.68 million
lines changed, all generated connector contracts, kept apart in every total. **People:** 27 author
e-mail addresses make 18 identities once aliases that share a name or an address are merged; git
cannot show whether two merged aliases are one person, so there are between 18 and 27 people. The
top five identities wrote 95.7% of the commits. 90 of the 205 pull-request merges come from
`codex/…` branches, which suggests agent-written work and does not prove it.

| File | Lines now | Commits, last 4 weeks | Commits, last 12 weeks |
|---|---:|---:|---:|
| `orkas/src/main/features/agents.ts` | 3,456 | 6 | 12 |
| `orkas/src/main/features/auto_tasks.ts` | 2,575 | 5 | 10 |
| `orkas/src/main/features/memory.ts` | 647 | 2 | 5 |
| `orkas/src/main/features/reflection-orchestrator.ts` | 850 | 0 | 4 |
| `orkas/src/main/features/projects.ts` | 843 | 2 | 10 |
| `orkas/src/main/features/project_tasks.ts` | 901 | 3 | 11 |
| `orkas/src/main/storage.ts` | 825 | 4 | 10 |
| `orkas/src/main/ipc/index.ts` | 4,646 | 5 | 20 |
| `orkas/src/renderer/modules/conversation.js` | 18,228 | 16 | 35 |
| `orkas/src/renderer/style.css` | 20,655 | 10 | 43 |
| `orkas/src/core-agent/src/` (88 files) | 29,710 | 12 | 30 |

Ordinary commits, merges left out. Memory and reflection change a few times in twelve weeks; the
window and the agent runtime in most weeks; 41 of the 123 commits that touch one of these places
touch another. T3 Code is the upstream the merged product is to follow, so Orkas would be a
second beside it. In the same 12 weeks T3 Code made about 18 times more commits than Orkas (11,854
against 660), which compares commits, not change; by lines T3 Code changed about 2.7 times as much
as Orkas, or 5.9 times with Orkas's generated connector contracts left out.
[Keeping up with upstream](../../engineering/analysis/merge-upstream-tracking.md) measures
following T3 Code with replay trials (a patched copy merging each week's upstream changes, its
conflicts counted); no such trial was run on Orkas.

## Licence, marks and what leaves the machine

This section quotes texts and reads code; it is not legal advice. What a fork of T3 Code owes is
[licence, marks and what a fork owes](../../operations/analysis/merge-licence-and-marks.md). It
bears on A and B only: C takes no file. B's `memory.ts` and the three files it imports are Orkas's
own code under its MIT notice, and none of them is among the other-terms files in the table below.

**The licence.** `orkas/LICENSE:3` reads "Copyright (c) 2026 Orkas contributors"; its condition,
`orkas/LICENSE:12-13`, reads "The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software." The README says "MIT licensed.
Read exactly what Orkas and every agent and skill do." (`orkas/README.md:111`) and "The source
build in this repository has no account layer at all — it boots straight into the app."
(`orkas/README.md:265`).

**What ships under other terms, or none**, as the repository names them; the GPL, LGPL, CDDL,
GreenSock and Microsoft texts are not in it.

| What ships | Terms the repository names | Where |
|---|---|---|
| FFmpeg and ffprobe binaries | GPL builds, by Orkas's own comment; `ffmpeg-static` "GPL-3.0-or-later", ffprobe "LGPL-2.1" in the lock file | `orkas/scripts/fetch-ffmpeg.cjs:35-38` |
| `sharp`'s libvips binaries, 10 packages | LGPL-3.0-or-later | `orkas/package-lock.json` |
| LibRaw `dcraw_emu` | "LGPL 2.1 or CDDL 1.0" | `orkas/scripts/fetch-libraw.cjs:16` |
| OfficeCLI | Apache-2.0 | `orkas/scripts/fetch-officecli.cjs:5` |
| Design presets adapted from HyperFrames | Apache-2.0, text included | `orkas/resources/builtin/marketplace/agents/…/design-presets/LICENSE-hyperframes.txt` |
| GSAP in the video skill | "Subject to the terms at https://gsap.com/standard-license" | `orkas/resources/builtin/marketplace/agents/…/video-studio/assets/vendor/gsap.min.js:5-6` |
| Windows VC runtime | "Microsoft redistributable terms apply" | `orkas/scripts/fetch-win-vc-runtime.cjs:33-34` |
| MathJax and its 23 fonts | none stated | `orkas/src/renderer/vendor/mathjax/` |
| A pinyin first-letter table | none stated | `orkas/src/renderer/vendor/pinyin-firstletter/data.js` |
| 54 design-style files describing other companies' brands | none stated | `orkas/resources/builtin/marketplace/skills/…/references/design-styles/` |
| 33 generated connector contracts, copied from vendors' documentation | none stated | `orkas/bin/` (`*-api-contracts.cjs`) |

**Marks.** No trademark, brand, contributing, security or notice file. The name is on 16,939 lines
in 1,511 files outside Markdown, in 208 `ORKAS_*` variables, `window.orkas`, HTTP headers,
`~/.orkas` and the `orkas://` link scheme.

**What leaves the machine**, from code, and what the trial saw. The README says "The open-source
desktop app reports each view, GitHub button click, and dismissal of its Star invitation."
(`orkas/README.md:115`).

| Host and what | When, from code | In the trial |
|---|---|---|
| orkas.ai remote config | fetched after start and again on window focus, app activation and resume, each skipped unless four hours have passed (`orkas/src/main/features/client_config.ts:334-337`, `:481`, `:557-566`); there is no timer | 4 attempts per undriven fresh start, refused |
| orkas.ai lifecycle events, enter and leave, with a stable local id | at start, on focus and blur, at quit; no off switch for a person (`orkas/src/main/features/open_lifecycle.ts`) | not seen: the test mode switches them off (`orkas/src/main/index.ts:1793`) |
| orkas.ai marketplace | catalogue reads at every start while built-in installs are unresolved; default installs gated by 12 hours (`orkas/src/main/index.ts:79-80`, `:1894`) | 56 attempts per undriven fresh start, refused |
| orkas.ai star report | when its invitation is shown, clicked or dismissed; `ORKAS_TELEMETRY_DISABLED=1` is the only switch (`orkas/src/main/features/open_source_support.ts:11`) | not seen |
| orkas.ai built-in model and voice | only with a pasted Orkas key | not used |
| orkas.ai connector sign-in | when a connector is connected: orkas.ai runs the token exchange and returns the access and refresh tokens (for GitHub it keeps the refresh grant itself); GitHub and Bing are refreshed by orkas.ai, and for other providers each refresh posts the refresh token to it (`orkas/src/main/features/connectors/oauth.ts:5-23`, `:551-572`) | not used |
| model providers | with the person's own keys | not used |

Voice input needs the pasted Orkas key, and its audio stream is opened by the window itself
(`orkas/src/main/features/voice_input.ts:12-14`;
`orkas/src/renderer/modules/voice-input.js:155,179`; `orkas/README.md:93`). There is no single
network switch: removing these calls in a copy means editing `orkas/src/main/index.ts` and those
modules.

## A: take and follow Orkas

**What it is.** Orkas's named-agent, memory and automation modules are taken into the product's
server and kept in step with Orkas's releases by agent tasks, the way T3 Code is to be followed.

**What it takes.** This option directly imports TypeScript modules into T3 Code's server, A on
the card **merge-backend** of [one backend](../../engineering/analysis/merge-one-backend.md#the-choice)
(T3 Code's server, by a staged port). Under its other answers, B (the Symphony's server,
re-implementing T3 Code's: the Rust server of `apps/symphony-server` takes over T3 Code's work), C
(two backends behind one door, T3 Code unmodified) or D (no merge, the two linked), the named
TypeScript integration point is absent. Importing Orkas logic into Rust or running a
separate TypeScript helper would be another design. Neither was tried or sized, so the card's
existing dismissal applies to the direct-import options. None of the window can be taken: it is
classic scripts with no
framework, and the Symphony's client is React by an approved card (**client-framework**). The
modules are not separable: `agents.ts` imports about 30 in-repository modules and `auto_tasks.ts`
and `reflection-orchestrator.ts` about 20 each (a grep, not a build), bringing the bus and the
runner. It is a second upstream beside T3 Code, arriving partly in large
drops on release days, and its outside calls, its name and `orkas/LICENSE:12-13` come with it.

**What it gives up.** Orkas's memory and reflection write outside any repository, with no review
and no measure. That goes against the Symphony's rule `memory-lives-in-the-repo`
(`RULES.md:320-324`), under which what must outlast an agent's session is a rule, a guide, a
skill, a document or a board task, committed where every agent sees it, and never kept in an
agent's own memory folder. It also goes against the Symphony's
[dreams](../../workflow/analysis/dreaming.md). A dream is a task that, after every so many closed
tasks, reads them and files what their record shows should change
(`crates/symphony/shipped/skills/task-orchestrator/dream.md:27-36`).
In this repository the land files one once 50 counted tasks have closed since the last
(`symphony.toml:82`, `crates/tasks/src/dreams.rs:456`, called at `crates/tasks/src/land.rs:2572`);
a project that sets no count gets none (`crates/tasks/src/dreams.rs:6-7`). Its changes are filed
as tasks and pass the ordinary agent review and landing, and an experiment's change is kept or
dropped by its figures, with no person deciding (`docs/workflow/TASKS.md:3737-3739`). What
would be taken was never seen working.

## B: copy the memory store once

**What it is.** Only `memory.ts` (647 lines, four tiers of bounded Markdown) is copied once with
the MIT notice, adapted and owned; it is never synced with Orkas again. Named agents and
automations, if other cards approve them, are written in the product's own code.

**What it takes.** `memory.ts` imports only Node's built-ins, `paths.ts` (923 lines), `storage.ts`
(825) and `logger.ts` (293): 2,041 lines to take or replace. Its test,
`orkas/test/main/features/memory.test.ts` (1,128 lines, 990 of them not empty), needs the same
work. No trial built it outside Electron; like A, it is possible only on T3 Code's TypeScript
server.

**What it gives up.** Its store is per-user files outside any repository, so it must move to
wherever [the memory layer](../../workflow/analysis/memory-layer.md#the-choice-where-a-lesson-lives)
card **memory-lesson-home** puts lessons. If that card keeps lessons as reviewed changes to
committed files, the copied tiers have no place, and B comes to the same as C. Orkas's later fixes
to memory arrive only if someone reads them. It saves writing one module; named agents and
automations are still built.

## C: Orkas as a reference only

**What it is.** No Orkas file enters the product and no Orkas release is followed. Whatever
**product-concept-model** and **memory-lesson-home** approve is built in the product's own code,
with Orkas's files named as the worked example: the agent record
(`orkas/src/main/features/agents.ts:217`), the memory tiers (`orkas/src/main/features/memory.ts`),
the to-do driver (`orkas/src/main/features/project_driver.ts`) and the automation catch-up
(`orkas/src/main/features/auto_tasks.ts`). Automations come from T3 Code's scheduled tasks.

**What it takes.** Reading Orkas's files. Nothing to follow weekly, no licence notice, no name to
remove, no outside calls brought in. The one TypeScript the Symphony installs in a project is
the extension of Pi, the board's third kind of agent beside Claude Code and Codex
(`crates/tasks/src/launch/defaults.rs:47`): `crates/symphony/shipped/pi/symphony.ts`, 234 lines
by `wc -l` at `b67d872b2`, installed only where a project turns Pi on
(`crates/symphony/src/project.rs:203-205`) and run inside a Pi agent's session, not in a server:
a memory store there would be one agent's own, against `memory-lives-in-the-repo`.

**What it gives up.** Orkas's tested code: `memory.test.ts` alone is 1,128 lines and
`reflection-orchestrator.test.ts` 1,059. Every concept the other cards approve is written new, and
no estimate of that work exists: the concept analysis behind
[projects, sessions and named agents](projects-sessions-agents.md#three-ways-to-hold-all-three)
ranks its ways A and C only where one server takes over the other's work (A the smallest and C
natural on T3 Code's server, C the dearest on the Symphony's), leaves its recommended way, B,
unranked, judges from counts of code references, and sizes none. Fusing Orkas in is then met as
ideas, not code.

T3 Code forks also implement persistent bots, typed memory with different rules for changing
it, and reusable workflow definitions. These give the product other sources for the ideas.
The cost of extracting Orkas's runner-bound modules and the effect of its memory on later work
remain open. [Named bots](projects-sessions-agents.md#named-bots-in-t3-code-forks),
[memory](../../workflow/analysis/memory-layer.md#memory-and-retrospective-review-in-forks)
and [reusable pipelines](permissions-and-pipelines.md#reusable-pipelines-in-forks)

## The choice

A card is a decision put to the owner, on the page that says what it decides. Whether a named
agent is a kind of its own, set up once and given work in several projects, is asked on
**product-concept-model**
([projects, sessions and named agents](projects-sessions-agents.md#the-choice)). Where a lesson a
dream finds is kept, the nearest question to agent memory, is asked on **memory-lesson-home**
([the memory layer](../../workflow/analysis/memory-layer.md#the-choice-where-a-lesson-lives)).

This card decides where the code for named agents, agent memory and automations comes from, if
other cards approve them: taken from Orkas, or written new with Orkas only as the example. The
fact the recommendation rests on separates A from B: of the modules A would take, only the
memory store comes away from Orkas; the others bring the conversation bus or the model runner. B
would copy that store and C would not. What separates B from C is where the store keeps memory: in
per-user files outside any repository, against the Symphony's rule that what must outlast an
agent's session is committed. B as written copies the TypeScript module into T3 Code's server
and depends on the memory card **memory-lesson-home** being answered with its own B,
a lesson kept as a record on the board.

The current [factory/task-root direction](projects-sessions-agents.md#factory-task-threads)
uses persistent named-agent profiles and scoped context as product ideas. It does not select
Orkas code intake, licensing or durable memory storage. The original card below keeps its
options, conditions and dependency names as written; its product-concept-model dependency now
has that replacement direction, while hosting and memory remain separate decisions.

- [ ] **orkas-fusion** — This decides whether Orkas's code enters the product, either followed release by release beside T3 Code or as its memory store copied once, or whether Orkas serves only as the worked example for what other cards build. Does the merged product take in any of Orkas's source code, or does it use Orkas only as a worked example for the named agents, agent memory and automations that other cards decide? A: take Orkas's named-agent, memory and automation modules and follow its releases. B: copy its memory store once (`memory.ts`, 647 lines) and own it. C: Orkas as a reference only; no file of it enters the product. Recommended: C, because, of the modules a fusion would take, only `memory.ts` depends on no more than Orkas's logger, path registry and file store, while the named-agent, automation and reflection modules import, directly or lazily, the 12,630-line conversation bus or the model runner. Approve and say A, B or C in the note, or comment. Not needed if **merge-backend** is B, C or D. *After:* product-concept-model, merge-backend, memory-lesson-home. [[analysis/orkas-evaluation#The choice]]
  [2026-12-03 16:34] agent — Posted for the board task `docs/t3code-merge-evaluation`.

    **What was measured.** `memory.ts` is 647 lines, and the three Orkas files it imports are 2,041 more (one checkout, counted with `wc`). `agents.ts` is 3,456 lines, `auto_tasks.ts` 2,575 and `reflection-orchestrator.ts` 850, with about 30, 20 and 20 in-repository imports (a grep, not a build); inside the main process the model layer and the features import each other in 31 and 30 files. The public history holds 37 single commits of over 5,000 lines of an origin git does not show, 27 of them on a tag day (n=1,137 commits). An undriven fresh start called orkas.ai 60 times (n=5 runs, attempts under refusal).

    **A, take and follow Orkas.** Orkas's named-agent, memory and automation modules go into the product's server and are followed release by release through agent tasks. This direct module import belongs to **merge-backend** A, which uses T3 Code's TypeScript server, and none of Orkas's window can come, since it is classic scripts with no framework. The modules bring the bus and the runner with them. It adds a second upstream beside T3 Code, whose history arrives partly in large drops, and brings Orkas's outside calls, its name and its licence condition.

    **B, copy the memory store once.** Only `memory.ts` is copied, adapted and owned, with no upstream to follow afterwards. It brings 2,041 lines of logger, path registry and file store to take or replace, and a 1,128-line test to adapt; no trial built it outside Electron. Its store is per-user files outside any repository, so it must move to wherever **memory-lesson-home** puts lessons; if that card keeps lessons as reviewed changes to committed files, the copied tiers have no place and B comes to the same as C. Named agents and automations are still built.

    **C, Orkas as a reference.** No Orkas file enters the product; what other cards approve is built in the product's own code, with Orkas's agent record, memory tiers, to-do driver and automation catch-up named as the worked example. Automations come from T3 Code's scheduled tasks, which the feature map holds as the same feature. It gives up Orkas's tested code (`memory.test.ts` 1,128 lines, `reflection-orchestrator.test.ts` 1,059), and no estimate exists of building named agents, memory and automations new.

    **What Paperclip changes.** The same Paperclip agent took issues in two projects of one company in one stubbed trial. The company owns its database record, while Orkas's local account owns its agent file. Paperclip supplies a second way to model a lasting agent and adds no evidence that Orkas's agent module can be separated from its runner or that its memory store can work in the merged server. C remains recommended. [The comparison and its limits](#concepts-across-the-four-systems)

    **What the forks add.** T3 Code forks provide other implementations of the bot, memory and pipeline designs. C still fits the available evidence. A measured port of a useful Orkas module or a demonstrated improvement from recalling its memory could change that choice. [The alternatives in the forks](#concepts-across-the-four-systems)

    **Why C.** The fact above separates A from B: only the memory store comes away from Orkas. What separates B from C is where that store keeps memory: in per-user files outside any repository, against the Symphony's rule `memory-lives-in-the-repo`, under which what must outlast an agent's session is committed where every agent sees it. You named Orkas as "the best github open source project to consider fusing it in too", and the recommendation is to take none of its code. The part you pointed at, a named agent that serves several projects, is the part least separable from Orkas's app, and a design that proves wrong leaves no copied Orkas file to remove or follow. Orkas was never run with a model here, so what its agents, memory and reflection do is read from code only. Its named agent across projects is carried as a design into **product-concept-model**, not as code. Against C: "fusing" is met as ideas, not code. The evidence narrows the choice and does not decide it. B would be better if **merge-backend** picks T3 Code's TypeScript server (its A), **memory-lesson-home** is B (a lesson kept as a record on the board), and a trial builds `memory.ts` with its tests outside Electron with a small counted set of edits. A run with a model showing memory or reflection improves your measure (the times review sends a task back, cost per task) would reopen taking that part. The task board computes that measure, as `sent-back` and `cost` (`crates/tasks/src/experiment.rs:61-66`), for its experiments: each tries one change on half the tasks filed and is kept or dropped by its figures, and they are on in this repository (`symphony.toml:76-77`). A trial arm changes only a role's model or lines added to its briefs (`crates/tasks/src/experiment.rs:124-133`), so Orkas's memory store cannot be tried as an arm without new board code. A replay trial on Orkas (a patched copy merging each week's upstream changes, its conflicts counted, as was done on T3 Code) with few conflicts, or Orkas publishing its account, sync and sharing code, would weaken the case against A. Changing `memory-lives-in-the-repo` would remove the largest conflict of A and B. If **product-concept-model** is A (everything is a project, a named agent set up again in each project), the reference in C shrinks to project rules and a project memory tier. Under B, C or D on **merge-backend** (the Symphony's Rust server takes over T3 Code's work, both servers sit behind one address with T3 Code unmodified, or both stay apart) the card's proposed direct TypeScript imports fall away. Porting logic to Rust or running a TypeScript helper remains technically possible and would require a separate, unmeasured proposal. The one TypeScript the Symphony installs in a project, its Pi extension (`crates/symphony/shipped/pi/symphony.ts`, 234 lines by `wc -l` at `b67d872b2`, installed only where a project turns Pi on, `crates/symphony/src/project.rs:203-205`), runs inside a Pi agent's session, where a memory store would be one agent's own, against `memory-lives-in-the-repo`.

    **Earlier verdicts checked.** None decides this card and no option overturns one. **client-framework**, approved 2026-11-14 08:32: "Should be moved ro React. Typescript. Will need linting and type checking tooling, as well as vite." It keeps Orkas's window out of A and B. **dream-first-step**, approved 2026-12-01 09:52: "A"; **dream-trigger**, approved 09:59: "A. same type of count should apply to the release candidates too."; **dream-applied-kinds**, rejected 10:00: "anything really. Not need to limit what it can change or not."; **dream-experiments**, rejected 10:02: "a human deciding goes against the principles of self improvement. The ideal scenario is that those changes can be ideally measured or compared, and if reasonable confidence arrives a given version should be kept. If no answer can be derived, the experiment can be kept for a bit longer for more data to be conclusive." Together they make self-change go either through filed tasks, landed by the ordinary agent review and landing, or through an experiment the board keeps or drops by a measure, a kept trial model written straight to the board's store (`docs/workflow/TASKS.md:3810-3816`), with no person deciding; Orkas's reflection has none of these: no task, no agent review, no measure. **dream-filed-by-the-land**, approved 2026-12-02 05:49: "A"; **refactor-review-added**, approved 05:50: "A". They make that path built: the land that reaches `[dreams] every` (50 here, `symphony.toml:82`) files a dream as an ordinary task from a shipped template (`crates/tasks/src/dreams.rs:456`, called at `crates/tasks/src/land.rs:2572`), and the same count at `refactor_every` (25, `symphony.toml:83`) files a refactor review, landed by the same review; neither changes an option here. **people-kept-where**, approved 2026-11-21 09:48: "B. This is a board specific setting. There could even be multiple boards for the same project where people have different permissions. There should however be some "non db id" in use to identify people in their comments and interactions (who decided things for example). So there will be some information that isn't the the DB only." Orkas has one local account and no people, so its code brings no part of that. **review-not-own-agent**, approved 2026-11-23 11:10: "This should follow the member/owner aspect. If the person can interact with agents on a task, so should their own agents too. This sounds like A"; **machine-agents-whose**, approved 2026-11-26 08:06: "A". Orkas's agents run under one account-wide mode with no person behind them. **boards-per-project**, approved 08:13: "B, but they may even reference the same base folder. They should have different settings including people, tasks, board, decision queue tho and they could use different folders." A named agent across projects needs a record that spans boards, which no option here supplies as is. **blueprint-first**, approved 2026-11-23 11:18: "A" and "Agree with A -> B -> C rollout": the personal assistant is a blueprint (a ready-made setup a project starts from), third in that order, so an assistant is a kind of project. **blueprint-shape**, rejected 11:14, says an upstream changed locally "would require an agent task for updates given there's no guarantee of non breaking changes there": under A, Orkas would be followed that way, against a history with release-day drops. **board-search-by-meaning**, approved 2026-11-15 06:48: "A for now." Only taking Orkas code that grew to its Library and its local embedding model would reopen it. **pi-board-agent**, approved 2026-12-01 16:36: "A". Pi is a third kind of board agent behind its own switch, and its extension is the TypeScript the end of **Why C** names: a place in an agent's session, not in a server, so it opens no option here. In plain words: A, as Orkas runs memory and reflection, would go against the rule `memory-lives-in-the-repo` (a rule, not a card) and add a second, unreviewed self-change path beside the dreams and refactor reviews the land files and the experiments the board decides by their figures; B keeps a per-user store only if that rule changes.

    **Where the detail is.** [How Orkas is built](#how-orkas-is-built), [How it is developed](#how-it-is-developed), [Licence, marks and what leaves the machine](#licence-marks-and-what-leaves-the-machine), [How it was measured](#how-it-was-measured); [projects, sessions and named agents](projects-sessions-agents.md), [the memory layer](../../workflow/analysis/memory-layer.md), [one backend](../../engineering/analysis/merge-one-backend.md).

What would change the recommendation is listed at the end of the card's **Why C**; each item is a
fact none of the evidence holds yet, and the first, a trial that builds `memory.ts` outside
Electron on T3 Code's TypeScript server, with **memory-lesson-home** answered B (a lesson as a
record on the board), would make it B.

## How it was measured

This document owns the trial `orkas-run`. It ran on 2026-12-01 on a Mac (arm64) whose load average
was 40 to 250, against a copy of Orkas at `ac61f61801` (package version 2026.11.26, Electron
42.11.18 with its own Node 24.19.0). The clone itself was only read. Every start used Orkas's own
end-to-end test mode, driven by Playwright (a library that drives a browser or an Electron app
from a script), with the window created hidden and checked not visible after every launch and
before every picture.

The Symphony's code and documents were read at `b28ecf796` and checked again at `b67d872b2`, 100
commits later: every line citation of the repository is numbered at `b67d872b2`, and each statement
about the Symphony holds there. The trial `orkas-run` ran Orkas alone and none of the Symphony, and
its figures were not taken again.

**Isolation.** Each start ran under macOS `sandbox-exec` with an app profile that denies outbound
network except loopback, denies the system resolver socket and two network daemons, and denies file
writes under the home folders. Profile v1 left reads open; after the first start ran two of the
machine's programs, profile v2 also denied reads and execution in the system-wide tool folders, and
every later run used it. Inside the app, a script loaded into the main process before Orkas (the
"guard") refused and recorded every non-loopback connection attempt; a resolver rule made every
outside name in the window unresolvable. The app's own traffic was refused by the guard, never by
the sandbox profile: only a child `curl` and a child `touch` started in the control run exercised
the profile. Chromium's own sandbox cannot start inside `sandbox-exec`, so every start passed
`--no-sandbox` under the outer profile. Environment: a scratch home, a short `PATH`, `TZ=UTC`,
`ORKAS_TELEMETRY_DISABLED=1`, `ORKAS_NO_AUTO_PROXY=1`, and the test mode's data and user-data
folders.

**The runs.**

| Run | What it did |
|---|---|
| c1 | first start that reached ready, under profile v1 |
| d-walk | the walk of every page (about 30 minutes), 69 of the trial's 71 pictures (the other 2 from c1) |
| d-walk-goal | a second start on the walk's data, with the project Goal tab's flag on |
| e1, e2, e3 | each: a fresh start, a settle to 150 s, three idle windows of 60 s, one 60 s work control (pages cycled and a search), a close, a second start on the same data, a close |
| k1 | controls: an outside fetch, a loopback fetch, a hidden window loading an outside page, a child `curl` and a child `touch` |

**Sampling.** CPU is user plus system time of the whole process tree under the Electron main
process, read with `ps` at each sample; children that exited between samples are not counted.
Resident memory is the sum over the same tree. Per-60-second figures are the window's delta scaled
to 60 s. Ready is the moment the sidebar's search button shows.

**Figures** (e1 to e3 unless named).

| Figure | n | min | median | max |
|---|---:|---:|---:|---:|
| First start, CPU s at ready | 3 | 9.60 | 10.41 | 14.26 |
| First start, processes at ready | 3 | 6 | 6 | 8 |
| First start, resident memory at ready, MiB | 3 | 555.7 | 629.0 | 672.8 |
| First start, largest process (main) at ready, MiB | 3 | 280.5 | 323.3 | 367.5 |
| Cumulative CPU s 150 s after launch | 3 | 15.74 | 15.98 | 16.10 |
| After the settle, resident memory, MiB | 3 | 378.0 | 441.8 | 476.5 |
| Idle, CPU s per 60 s | 9 | 0.64 | 0.73 | 0.82 |
| Idle, CPU s per window of 60.4 to 62.4 s, unscaled | 9 | 0.65 | 0.75 | 0.83 |
| Idle, resident memory at the window's end, MiB | 9 | 376.5 | 389.6 | 401.0 |
| Idle, the GPU process's CPU s per window | 9 | 0.38 | n/a | 0.41 |
| Work control, CPU s per 60 s | 3 | 10.53 | 11.38 | 11.55 |
| Second start, CPU s at ready | 3 | 4.37 | 4.61 | 4.65 |
| Second start, processes at ready | 3 | 4 | 4 | 4 |
| Second start, resident memory, MiB | 3 | 552.7 | 562.8 | 635.4 |
| Time to ready, first start, s (wall clock, loaded machine) | 3 | 33.2 | 38.5 | 61.5 |
| Time to ready, second start, s (wall clock, loaded machine) | 3 | 12.1 | 12.8 | 13.1 |
| Data root after the first close, bytes | 3 | 5,157,298 | 5,157,829 | 5,158,485 |
| Data root after the first close, files | 3 | 505 | 505 | 505 |
| Electron user data after the first close, bytes | 3 | 9,595,119 | 9,603,146 | 9,644,319 |

The work control's unscaled deltas were 11.43, 12.26 and 13.04 CPU s over windows of 65.1, 63.7
and 68.8 s. At ready the main process held 280 to 368 MiB; the other processes at a first start
include esbuild children from running the source under tsx, which a packaged build would not have.

**Install** (n=1, under an install profile that allowed the network and denied writes to the home
folders): `npm ci --ignore-scripts` 29.77 CPU s (14.36 user, 15.41 system; 187 s, wall clock,
loaded machine), 492 packages; Electron's `install.js` 3.71 CPU s; fetching the SQLite module
prebuilt for Electron's ABI (`ensure-sqlite-electron-abi.mjs`, nothing compiled) 0.74 CPU s. After
install `node_modules` is 1,028,740 KiB, of which the Electron distribution is 301,796 KiB, and the
run copy is 1,459,868 KiB (1.49 GB). The embedding model's download, the ffmpeg fetch and the git
hooks were not run.

**The pages walked** (d-walk; pictures by their trial names).

| Page | What it shows | Trial pictures |
|---|---|---|
| Home | composer to the Commander, nine example tasks | 01 to 07 |
| A project (Orchard) | tasks, automation and to-do tabs; rules and memory; agents and Library | 10 to 22, 25 to 27 |
| To-do | four columns, by project or by status, an Auto switch | 17 to 24 |
| Auto | schedule, time, end, project, title, enabled | 30 to 33 |
| AI Team | the Commander and 15 shipped agents; an agent's page; Create agent | 50 to 60 |
| Connect an agent | the 12 CLI kinds; with profile v2 none detected, by the app's own log in every later run | 58, 61, 62 |
| Skills | 24 shipped skills, each with its `SKILL.md` | 63, 64 |
| Marketplace | agents and skills empty offline; an Open Source list of 6 | 66 to 68 |
| Connectors | "Available 190", with Add MCP server | 70 |
| Library, Apps, Search, Memory | empty Library; 2 apps; search finding the automation, agent and to-do; the user and shared memory files | 71 to 75 |
| Settings | Models (14 providers, an Orkas key field), General (19 languages, the local permission mode, automatic agent review) | 40, 41 |

Picture 62 shows five of the CLI kinds as not detected, with the sixth cut off; that all twelve
were not detected rests on the app's log, which says it checked 12 and found none.

**Outside attempts** (every record refused by the guard and retried; counts include retries).

| Endpoint on orkas.ai | Records, all runs | Runs | First seen, ms after launch |
|---|---:|---:|---:|
| `/api/marketplace/agents/list` | 144 | 10 | 10,576 |
| `/api/marketplace/skills/list` | 143 | 10 | 14,109 |
| `/api/marketplace/defaults` | 101 | 8 | 17,643 |
| `/api/config/client` | 24 | 6 | 30,852 |
| `/api/marketplace/categories` | 32 | 4 | when a marketplace page opened |
| `/api/marketplace/projects/list` | 4 | 1 | when the Open Source tab opened |

| Start | n | Attempts | Of which | Last attempt |
|---|---:|---|---|---|
| Undriven fresh start (c1, d-walk before the walk, e1 to e3 without the work control) | 5 | 60 each | 20 agents list, 20 skills list, 16 defaults, 4 config | 93 to 145 s after launch; none after while idle |
| e1 to e3 first runs with the work control | 3 | 68 each | the 60 above plus 8 categories set off by the trial's own clicks | |
| Second start, closed right after ready | 3 | 8 / 10 / 11 | 3 to 4 of each during the close | 18 to 23 s after launch, cut off by the close |
| Second start left open (d-walk-goal) | 1 | 48 | 16 agents list, 16 skills list, 16 defaults | 73.8 s |
| The 30-minute walk | 1 | 96 | 60 at start, 20 during the walk, 16 on marketplace pages | |

No other outside host appeared, and the renderer recorded 0 failed requests in the 4 runs that
recorded them (c1, d-walk, d-walk-goal, k1).

**Programs it started.** In c1 only, the app's warm-up of its 12 CLI kinds found the machine's
installed `claude` and `opencode` in the system-wide tool folder, which its registry searches beyond
`PATH` (`orkas/src/main/features/local_agents/registry.ts:307`), and ran each once with `--version`
(`orkas/src/main/features/local_agents/version.ts:184`), 31.1 and 31.8 s after launch. Both
answered and exited. `opencode` wrote a 155-byte log and empty folders into the scratch home and a
6,896,176-byte runtime library into c1's temporary folder; `claude` left no trace found. Under
profile v1 their reads, their writes outside the home folders, loopback and most system services
were not restricted or logged. On every quit the app runs `pkill -f` on its own office tool's path.

**What it wrote** (after the walk). The data root holds a random device id, a local user (not an
account), window state, logs, and the account tree: `local/` (the shipped marketplace copy, 424
files, 3.6 MB; built-in apps; search) and `cloud/` (about 48 KiB: the project, its to-dos, goal,
rules and memory, the custom agent, the automation). The message sent to the Commander was stored
nowhere. The only SQLite file is `local/search/chats.db`, empty apart from 2 rows of `chat_meta`;
everything else is JSON or Markdown. The automation's `config.json` holds the device id and the
machine's real name as `device_name` (`orkas/src/main/features/auto_tasks.ts:508`). Electron's own
user data was 1.9 MB after c1 and about 9.6 MB after a run with the work control.

**Limits of this trial.**

- It was a source run under tsx in Orkas's test mode, with Playwright attached, a hidden window and
  Chromium's `--no-sandbox`, not a packaged install. Start CPU includes the esbuild and transpile
  work, and a packaged build would differ. The test mode also turns off the lifecycle analytics
  and the office sweep at start, so what a default start sends or sweeps was not seen.
- No model, key or account was used, so no agent, reflection or automation behaviour was seen
  beyond the "No model has been added" dialog.
- Every orkas.ai call was refused at the JavaScript layer and then retried: the counts are attempts
  under refusal. Second-start counts are cut off by the close. Where the app would go after a
  successful answer is unknown, and loopback attempts were not recorded; loopback was open on every
  port, so whether the app reached a local service cannot be told.
- Idle was measured over three windows of 60 s per run. The 14 h reflection cycle and the 09:00
  automation were never observed; remote config and the marketplace refresh are gated at start and
  on focus, activation and resume, not timed, and no 4 h or 12 h gate came due in a run.
- The cost of the 12-CLI warm-up on a machine that has those CLIs was measured only in c1, not in
  e1 to e3, where profile v2 hid them.
- Wall-clock times were taken on a loaded machine, and the CPU figures exclude children that exited
  between samples. Install figures are n=1. Any comparison of these costs with T3 Code or the
  Symphony must say that this was a source run in test mode on a loaded machine with the network
  refused and retried.
- Isolation was not perfect. On its first start the app ran the machine's `claude` and `opencode`
  with `--version`. One Electron preferences file was written into the real home's
  `Library/Preferences` through the system's preferences daemon, outside the sandbox profile,
  attributed to run k1 by timing; it is still there. A state file outside the evidence still holds
  the machine's name.

## Not established

- No model ran: named agents, memory recall, reflection and automations were not observed at work,
  and neither were the 14 h reflection cycle and the 09:00 automation. The trial's other limits
  are [above](#how-it-was-measured), at its end.
- No trial extracted `memory.ts` and built it with its tests outside Electron; the import counts
  are greps, not a build.
- No replay trial on Orkas: the weekly cost of following it is read from git history, not measured.
- No estimate exists of building named agents, memory and automations new. The concept analysis
  judges costs from counts of code references and sizes none: it ranks its ways A and C only where
  one server takes over the other's work (A the smallest and C natural on T3 Code's server, C the
  dearest on the Symphony's), leaves its recommended way, B, unranked, names without a rank what
  each way needs on the first stage of **merge-backend**'s A (T3 Code's server starting the
  Symphony's programs), and says in words alone that under **merge-backend**'s C and D, which keep
  T3 Code unmodified, no way becomes one product's model.
- No system measures whether recalled memory or Orkas's reflection changes outcomes: the
  Symphony's experiments judge only a change of a role's model or of lines added to briefs
  (`crates/tasks/src/experiment.rs:124-133`), and that Orkas's reflection improves anything is
  measured nowhere.
- No code enforces the prompt rule to "change project instructions, tasks, or memory only with
  user authorization" (`orkas/src/main/prompts/chat_project_context_policy.md:9`) for project
  instructions: their writer refuses only a text over 4,000 characters or a file changed since it
  was read (`orkas/src/main/features/projects.ts:564-586`); for tasks and memory it was not
  checked.
- Whether reflection's skill writes pass the prompt-injection scan that note and memory writes pass
  was not read.
- Orkas's whole assembled prompt was not measured.
- How many separate skill roots exist at run time is not settled.
- The packaged app (sign-in, sync, sharing, publishing, the remote-control relay, auto-update) was
  not examined; the public source does not hold them (`orkas/README.md:90-91`, `:265`;
  `orkas/src/main/index.ts:247-249`), so their architecture is unknown.
- The hosts reached after a successful orkas.ai answer, loopback connections, and the lifecycle
  events a default start sends were not seen. The star report, the first-run downloads (the
  embedding model, ffmpeg) and the connector icon hosts rest on code alone: the trial's test mode
  and `ORKAS_TELEMETRY_DISABLED=1` kept the star report off, and it skipped the download scripts.
  The host list is a static search; hosts built at run time or supplied by the server are unknown.
- Orkas's concepts and its permission rules are read from code at the commit named at the top;
  nothing of them was built or run, and no grant was observed. The Symphony's dream path
  (self-change filed as tasks, `crates/tasks/src/dreams.rs:456`) was read, not run.
- Whether the owner wants a second upstream followed at all is not settled: A assumes Orkas would be
  followed release by release, as T3 Code is to be, and the owner has not said.
- That the public repository mirrors one folder of a private monorepo is an inference from comments,
  untracked paths and commit titles. That the Sync commits come from a separate line of the
  product is an inference from their subjects; whether the 37 large commits were written in the
  repository or squashed from elsewhere git does not show; that `codex/` branches are agent work
  is suggested by the prefix only.
- The number of people behind the 18 identities is between 18 and 27. Weekly commit counts include
  merges and line counts exclude them; the T3 Code comparison of 18 times is in commits, not volume.
- Several licence texts were not read: GSAP's standard licence, Microsoft's redistributable terms,
  CPython, uv, Node, the bge-small-zh embedding model, orkas.ai's security page and the origin of
  `screen-demo.js`.
- A second pair of blind readers both reproduced the graph's relation on 16 of 24 links drawn for
  a repeat reading. That check supplies no error rate for all Orkas links. The 34 Orkas features
  with no recorded cross-system link are candidates for further comparison. Tests and maturity
  labels are reader judgements. The inventory classifies the packaged-only parts from the public
  source (22 features partly present, two absent).
  [Feature-map method and limits](merge-feature-map.md#how-it-was-measured)
- The Paperclip cross-project result covers one company agent on a stubbed CLI engine. No trial
  ported Orkas's named agent or its memory store into Paperclip or T3 Code, or ran the two
  products' agent models on the same work. [Paperclip's measurement](paperclip-evaluation.md#agents-by-role)
