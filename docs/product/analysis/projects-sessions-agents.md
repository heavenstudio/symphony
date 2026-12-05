# Projects, chat sessions and named agents

For one product made of the Symphony and T3 Code, option B is recommended, as product direction
the evidence narrows and the owner decides: projects and named agents as two kinds of thing. A
named agent has its own name, instructions and permissions, and is given work in several projects.
Under A, where everything is a project, and C, where the chat thread comes first, a named agent is
only a setting, so nothing follows one assistant from project to project. Under B, a one-off
request is a named agent's session with no task, and such a session is no task on any board.

Neither the Symphony nor T3 Code has a named agent today (read, not run). A Symphony agent session
takes a role on a task, such as executor or reviewer, under a name drawn afresh at each start.
T3 Code's record of an agent program and its account has no field for instructions. Orkas keeps
named agents and loose chats under a local account. Paperclip keeps a named agent
across projects in one company and offers direct chat with that agent outside a project. The
Symphony keeps nothing outside a project: an agent session registers on one project's
board (its store of tasks). A chat message becomes an ask, a record on that board, or a quick task
filed under its writer's name by anyone the board lets speak. A quick task from someone who may not
direct agents is held for people, no task yet, until someone who may speak and direct agents
passes it on. T3 Code puts a one-off thread, a conversation with an agent, in a real project titled
"No project", rooted in a scratch folder with no git.

B costs new records: an agent, its permissions in each project and its roles on tasks. It also
needs a store spanning every board, which neither proposed backend has. On T3 Code's
server these records are tables added to its database. In the one trial (a recorded run) of such a
table, a small slice of the board, adding one of its tables to T3 Code, was merged weekly onto T3
Code's newer code. Each week's build refused the previous week's database until one row of its
migration table (the list of changes already applied) was deleted, 4 of 4 weeks, on database copies
with no server started. The table was the board's, so this comes with T3 Code's server under every
option, and B's tables add to it. Everything not credited to a trial is read from code, not run.
The Symphony was read at commit `b28ecf796` and checked again at `b67d872b2`, T3 Code at
`ec128fa4f9`, Orkas at `ac61f61801` and Paperclip at `7636441c46`. No option was built or tried.
The owner is asked to choose
A, B or C in [the choice](#the-choice).

## What each system has today

The four systems are compared by person, project, unit of work, session, agent, rules, memory
and who may do what. The diagrams of the first three draw what exists solid and what is missing
dashed. External source paths start with `t3code/`, `orkas/` or `paperclip/`.

### The Symphony

![The Symphony today: a project is a git repository with its board; a person holds five powers on each board; a task has many roles, each held by one agent session registered on one board; a role's skill and model last between sessions; rules, decisions and memory live in the repository; there is no named agent and no session outside a project](projects-sessions-agents/model-symphony.svg)

A project is a git repository holding `symphony.toml`, registered in the machine's list of
projects (`crates/symphony/src/machine/registry.rs`). Its board, the PostgreSQL store of its
tasks, lives in the repository's git common dir (`crates/tasks/src/folders.rs:1`). People hold
five powers on each board: read, speak, decide, direct agents (have their words reach the
board's agents) and administer (`crates/tasks/src/people.rs:56-75`); a person's profile is kept
once per machine (the module doc of `crates/tasks/src/people.rs`).

A task has a brief (what is to be done), a status among nine (backlog, concept, design, ready, in
progress, review, done, blocked, cancelled; `crates/tasks/src/store/postgres/schema.rs:158-188`)
and a thread of messages and verdicts (the `message` table,
`crates/tasks/src/store/postgres/schema.rs:235-246`). A session registers on one board with a kind
(`KINDS` at `crates/tasks/src/store/sessions.rs:24-31`: orchestrator, worker, reviewer, chat, app,
filer) and a handle, its name on the board, drawn at random from 32 adjectives and 30 nouns
(`crates/tasks/src/store/sessions.rs:33-43`; `register` at `crates/tasks/src/store/sessions.rs:169`,
`new_handle` at `crates/tasks/src/store/sessions.rs:218`). The board launches a session in one of
three agent programs: Claude Code, Codex, or Pi, a third-party coding agent, where a project
switches it on (`crates/tasks/src/launch/defaults.rs:46-51`). The handle lasts for that session and
its restores: a restore (a stopped agent conversation started again) or a reviewer's resume (the
same reviewer taken back for a later round) brings the conversation back under its own handle
(`crates/tasks/src/launch/restore.rs:159-162`, `crates/tasks/src/launch/restore.rs:197`). A live
session may hold roles on several tasks, and an orchestrator's handle is on every task it
orchestrates (`crates/tasks/src/cli/agents.rs:14-16`). Nothing carries a handle to another project
or to a later registration (`crates/tasks/src/store/postgres/sessions.rs:13-15`).

What outlasts every session is the role: nine shipped skills (the written procedure an agent
loads for its role, `crates/symphony/shipped/skills/`), a page of the project's own beside a
role's skill where it has one (three roles here, under `.agents/skills/`), and a model per role
(`[agents.models]`, in `symphony.toml`, in the board's store, which the Settings page writes, or in
the machine's own `symphony.local.toml`). Rules are the 44 of `RULES.md` and the `AGENTS.md`
guides. Memory is the
repository, by the rule `memory-lives-in-the-repo`, which a hook enforces for Claude Code
(`crates/symphony/src/hook/memory_guard.rs`). The independence rule
is the board's refusal of a verdict to a session that executed, filed or orchestrated the task
(`Held::unfresh`, `crates/tasks/src/store/work.rs:1228-1238`; read, not run): it binds the
session. A personal assistant (an agent that helps one person across their work) exists only as a
designed project blueprint (a ready-made setup a project starts from;
`docs/product/analysis/blueprints.md:1-8`), third in the approved order
([its card](blueprints.md#blueprint-first), a card being a decision put to the owner, the person
who decides, inside a document); designed, not built.

### T3 Code

![T3 Code today: a client session is a paired device with scopes; a project, required on every thread, has a workspace root; the thread is the unit of work and runs on a provider instance, a harness and its account; "No project" is a real project in a scratch folder; instructions are the repository's and the user's files the harness reads and T3 Code's appended text; there is no task, no role, no named agent and no agent memory](projects-sessions-agents/model-t3code.svg)

T3 Code has no person on work: a paired client, a device, holds a session with a subset of its
scopes, 17 that can be granted and an 18th kept only to read old credentials, which the diagram
counts (`t3code/packages/contracts/src/auth.ts:44-45`, 51-77). A project has a required workspace
root (`t3code/packages/contracts/src/orchestrationProject.ts:8-27`). The thread is the unit of work,
and its `projectId` is required (`t3code/packages/contracts/src/orchestrationV2.ts:548`). For a
request with no project, T3 Code makes a real project titled "No project", rooted in a `scratch`
folder of T3 Code's own data folder (its base directory, `--base-dir`, which T3 Code calls its
home), with one folder per thread and no git
(`t3code/apps/server/src/project/ManagedProjectFolders.ts:71-72`, 312-395). A "No project"
thread's folder can be promoted into a new project in place, taking every thread that works in
it; it never joins an existing project
(`t3code/apps/server/src/project/ScratchThreadPromotion.ts:36-44`).

A provider instance is a harness (the agent program, such as Claude Code or Codex) and its account,
with seven fields: driver, display name, accent colour, environment, enabled, usage access and the
driver's own config (`t3code/packages/contracts/src/providerInstance.ts:79-87`). Each is usable from
any project, and a project can only switch one off
(`t3code/packages/contracts/src/settings.ts:1262-1264`). What an agent may do is set per thread,
not per agent: a thread runs in one of four modes, approval required, auto-accept edits, auto and
full access, the default, under a ceiling where one is set
(`t3code/packages/contracts/src/providerPolicy.ts:25-32`, 42). The instructions an agent follows
are the files its harness reads, the repository's and the Claude Code or Codex set-up of the
account it runs under, plus T3 Code's own: in one run, T3 Code appended about 6.4k characters to
each agent, 6,415 for Claude and 6,428 for Codex, and with the server given a data folder of its
own (T3 Code's `--base-dir`) under the real home folder of the account, the running person's own
Claude Code and Codex set-up loaded as well (n=1 each, seen once on a 3-file fixture on a loaded
machine; [the sessions trial](merge-agent-sessions.md#the-sessions-trial)), so none of what an
agent is told comes from a record of the agent. The instruction settings T3 Code
stores serve its own text generation only: thread titles, branch names, commit and pull-request
text, and review guides (`t3code/packages/contracts/src/settings.ts:1241-1289`, 1615-1641). T3 Code
keeps no agent memory, no task and no role, and an issue from an outside tracker or a scheduled
task always names a project (`t3code/packages/contracts/src/issue.ts:88-94`;
`t3code/apps/server/src/persistence/Migrations/OrchestrationV2/ScheduledTasks.ts:14`).

### Orkas

![Orkas today: one local account holds projects, conversations, to-dos and named agents; a project is an optional folder that admits agents and holds one goal; a conversation may sit in a project or not and moves in and out; the Commander routes every chat to named agents; a named agent's tool list is a starting set it can widen; account memory has user, shared, per-agent and project tiers; project rules are prompt text that the Commander and agents may replace](projects-sessions-agents/model-orkas.svg)

Orkas has one local account; a shared project with members is refused in the public build
(`orkas/src/renderer/modules/projects.js:1047`). A project is an optional folder: a
`bindings.json` that admits agents (`orkas/src/main/features/projects.ts:124-142`), an `ORKAS.md`
of rules up to 4,000 characters, and one goal. A loose chat is written under the account's chat
folder (`orkas/src/main/util/project-layout.ts:242-246`), and a move takes its messages and files
into a project and back out (`orkas/src/main/util/conversation-relocate.ts`;
`orkas/src/main/features/chats.ts:2476`). The Commander is a fixed router in every chat, which
answers light requests and hands the rest to an agent (`orkas/src/main/data/commander.json`).

A named agent is an `agent.json` held by the account (`orkas/src/main/features/agents.ts:217`): a
name, Markdown instructions, skills, a starting set of tool groups, and a runtime, in-process or
an outside command-line agent program. The same agent works in every project it is bound to, and
the 15 bundled agents (`orkas/resources/builtin/marketplace/agents/`) are visible in every project
(the header of `orkas/src/main/features/projects.ts`). Memory has four tiers: the user's, a
shared tier for the account, one per project and one per agent (`orkas/src/main/features/memory.ts`).
A project's tier is written by the Commander, by named agents and by command-line agents working
in that project, and a throwaway worker the Commander starts, with no agent record, is given no
memory (`orkas/src/main/model/core-agent/session-store.ts:95-104`); the user and shared tiers are
the Commander's alone (`orkas/src/main/model/core-agent/runner.ts:687-690`, 753-757;
`orkas/src/main/features/local_agents/bridge.ts:242-245`, 617-628). A to-do has an owner agent, a
due day and four statuses, one of them a review a person may give; a model may also move a to-do's
status, so the review is no gate (`orkas/src/main/features/project_tasks.ts:60`, 67-97).

What binds an Orkas agent is looser than its record suggests. The account-wide permission mode,
three levels (`orkas/src/main/features/permissions.ts:8-34`), binds in-process agents only; a
command-line agent follows its own policy, inherit, ask or full access
(`orkas/src/main/features/local_agents/registry.ts:54-57`). A named agent's tool list is a starting
set: in a group chat it may load, for one turn, any of 18 tool groups, named in its list or not
(`orkas/src/main/model/core-agent/runner.ts:1225-1237`). All of this is read, not run.

### Paperclip

A company owns the agent. Its row has a name, role, title, manager, harness settings and budget.
An issue names an individual agent or person as assignee. A role can filter agents eligible to
claim work from a queue. The issue may have a project. A direct chat between a person and an agent
is an issue scoped to chat, with no project or task number (read).
(`paperclip/packages/db/src/schema/agents.ts:20-43`, `paperclip/packages/db/src/schema/issues.ts`.)

The same agent worked in two projects of one company in one local trial, moving from Orchard to
Quarry and back. In each project it received the same instructions and a fresh workspace for the
issue. A memory file from Orchard was present in Quarry through the copy of its instruction
folder each run receives. Its harness session was separate per agent and issue. Assignment of the
same agent to another company's issue was refused. Export and import gave the copy a new identity.
The trial used a stub in place of Claude Code on the older runner with the command-line engine
selected. A new Claude agent on the supported Mac defaults to ACP on Paperclip Runner. The trial
used no model and did not repeat this sequence on the default path.
[Agent records and trial](paperclip-evaluation.md#agents-by-role).

The person can select a primary agent in each company. A manager is a reporting relationship.
Hiring and assignment depend on separate grants. A low-trust project list narrowed access in a
probe, and only the agent bound to a secret could read it. The role label alone is a poor guide
to authority. Five agents in four roles each received 29 probes, and only the CEO differed on
changing another agent's permissions. For B this leaves a real ownership choice. A shared
company can grant one agent work across its projects, while a person who works for different
companies would need a separate agent in each. Paperclip also shows the storage part of C.
Its direct chat has a row in the issue table and appears on the Chats page.
[Company agents](paperclip-evaluation.md#agents-by-role).

![A Paperclip company agent showing its reporting line, recent tasks, runs and budget](paperclip-evaluation/paperclip-agent.webp)

### Side by side

The cells summarize the code and the trials identified above.

| Concept | The Symphony | T3 Code | Orkas | Paperclip |
|---|---|---|---| --- |
| Person and what they may do | Five powers per board (`crates/tasks/src/people.rs:56-75`) | No person: a paired device with 17 grantable scopes (`t3code/packages/contracts/src/auth.ts:51-77`) | One local account; members refused in the public build (`orkas/src/renderer/modules/projects.js:1047`) | People hold owner, admin, operator or viewer membership in each company |
| Project | A git repository with `symphony.toml` and its board (`crates/tasks/src/folders.rs:1`) | A workspace root, required on every thread (`t3code/packages/contracts/src/orchestrationProject.ts:8-27`) | An optional folder admitting agents (`orkas/src/main/features/projects.ts:124-142`) | A company record with a workspace and optional target date |
| One-off request | An ask on a project's board, or a quick task filed by anyone who may speak, held for people where they may not direct agents (`crates/symphony/src/save/quick.rs:53-70`, `crates/symphony/src/save/quick.rs:116-134`) | A thread in "No project" (`t3code/apps/server/src/project/ManagedProjectFolders.ts:71-72`) | A loose chat in the account (`orkas/src/main/util/project-layout.ts:242-246`) | Direct chat with a named agent, kept as an unnumbered issue scoped to chat (read) |
| Unit of work | The task, with a brief, nine statuses and a thread (`crates/tasks/src/store/postgres/schema.rs:158-188`) | The thread (`t3code/packages/contracts/src/orchestrationV2.ts:548`) | The conversation; a to-do optional (`orkas/src/main/features/project_tasks.ts:67-97`) | An issue with seven statuses, optionally in a project |
| Session | A board session with a handle drawn at registration (`crates/tasks/src/store/sessions.rs:218`) | The thread itself (`t3code/packages/contracts/src/orchestrationV2.ts:545-548`) | A conversation with members (`orkas/src/main/features/chats.ts:172`) | A run on each wake, resuming a harness session per agent and issue (`paperclip/packages/db/src/schema/agent_task_sessions.ts:19-28`) |
| Agent's role on work | Orchestrator, executor, reviewer, held by a session (`crates/tasks/src/store/postgres/schema.rs:222-234`) | None; a child thread records its parent (`delegatedFrom`, `t3code/packages/contracts/src/orchestrationV2.ts:564`) | The Commander routes; a named agent owns a to-do (`orkas/src/main/data/commander.json`) | A person or named agent is assigned. A role can filter eligibility to claim queued work |
| Named agent | None: handles do not persist across registrations | None: a provider instance has no instructions | `agent.json`, held by the account (`orkas/src/main/features/agents.ts:217`) | A company-owned row with a name, instructions, grants, manager and budget |
| Instructions an agent follows | Launch prompt, role skill, `AGENTS.md`, `RULES.md`, the brief | Repository and user-level files the harness reads, plus T3 Code's appended text (`t3code/packages/contracts/src/providerInstance.ts:79-87` has no field for them) | The agent's own, then `ORKAS.md`, memory and the repository's `AGENTS.md` | Managed instruction files for each agent, including `AGENTS.md` |
| Memory | The repository, by rule; agent memory refused (`crates/symphony/src/hook/memory_guard.rs`) | None of its own; harnesses keep theirs | Four tiers: user, shared, project, agent (`orkas/src/main/features/memory.ts`) | Per-agent files across its company's projects, plus a continuation summary per issue |
| Roadmap, milestones, delivery dates | None: `milestone` and `roadmap` have 0 hits in its code at `b28ecf796` | None: its "milestones" are event types (`t3code/apps/server/src/milestones/MilestoneEvents.ts`) | A due day per to-do, one goal per project (`orkas/src/main/features/project_goal.ts`) | A goal tree and optional project target date. The issue has no milestone field |
| Pipeline efficiency | Stage times, bounces, cost per landed task (one whose branch was merged) (`crates/tasks/src/stages.rs`, `apps/symphony-web/src/reports.tsx`) | Token usage by provider and model, not by work (`t3code/apps/web/src/components/usage/UsagePage.tsx`) | Counters per agent, no stage times or cost (`orkas/src/main/features/agents.ts:269`) | Run cost events can be grouped by agent or project, with limits on cost attributed to a task ([the cost trial](paperclip-evaluation.md#tokens-and-cost-per-task)) |

> [!comment] Okas has a better setup for memory and named agents and should be used. Symphony tasks and T3 Code threads should become one thing as a unit of work, possibly leveraging t3 code threads system. However what t3 misses is a proper view of tasks for a project, the quality gates and etc. So a tasks in symphony could be one thread in t3 code, and the different agents working in a task could be sub threads. What does not map cleanly, is that you could have an orchestrator doing many tasks, but in this thread to subthread layer it doesn't maps perfectly as each task would not have an exact view of the orchestrator itself. The orchestrator concept probably maps a bit better to a named agent. Pipeline efficiency is better done by Symphony and Paperclip. Being able to interact directly with a named agent or start a fresh baseline chat outside of a project is needed.
> Also, the concept of company is interesting and missing from Symphony. Maybe factory could be a better concept here, which is mostly what a Symphony project today kind of is. You may have your own factories running locally but you may want to connect to a factory somewhere else, but bring in your own named agents there or operate the given ones as well as interact with tasks and threads.

The four-system map files 65 features under “Agents as roles”. Paperclip has 38, Orkas 24, the
Symphony 3 and T3 Code 0. Across all six pairs, 152 links touch this area. The graph marks the
Orkas agent file and the Paperclip agent row as a conflict over who owns the identity. It marks
manual creation in the two products as a partial match. A feature count reflects how the
inventory was divided. [Feature map and method](merge-feature-map.md#how-it-was-measured).

### Named bots in T3 Code forks

Two forks give a T3 Code bot a persistent identity, instructions, a home thread and project
assignments. Swarmcode checks an explicitly chosen project when the bot has a nonempty assignment
list. Rohit's main-thread launcher picks the first assigned project or creates a scratch project.
Both recheck app grants when listing and calling app tools. Those checks rely on the remote app's
read-only annotation and cover only those tools. [Swarmcode project selection](https://github.com/daniloskyrim/swarmcode/blob/1d838111d7d842f1af87be05f189c9d36a3de66b/apps/server/src/bots/BotThreadLauncher.ts#L63-L86)
and [Rohit project selection](https://github.com/rohit3a/t3code/blob/fe97f0990a46f0abb36f781bb3ad3b4eb7c04028/apps/server/src/bots/BotThreadLauncher.ts#L124-L132). [Swarmcode app grants](https://github.com/daniloskyrim/swarmcode/blob/1d838111d7d842f1af87be05f189c9d36a3de66b/apps/server/src/mcp/toolkits/bots/apps.ts#L21-L85)

On 3 December, Swarmcode had 207 fork-only non-merge commits and lacked 176 upstream commits.
Rohit's fork had 170 and lacked 461. The common ancestors were dated 2 and 1 December respectively.
These whole-fork counts leave the cost of adopting the bot design open.
[Named-agent comparison](orchestration-landscape-forks.md#9-agents-used-by-role-and-named-agents-with-their-own-instructions-and-permissions-across-projects)

## The gap

The gap is what a person cannot do today with a request that belongs to no project, or with one
assistant across projects. The table distinguishes what the Paperclip trial exercised from what its source defines.

| What a person wants | The Symphony | T3 Code | Orkas | Paperclip |
|---|---|---|---| --- |
| Ask for something outside a project and keep it | No: there is no place outside a registered repository | Yes, in "No project"; it can become a new project, never join an existing one | Yes, in the account; it moves into an existing or new project and back out | Direct chat within the company, without a project or issue number (read) |
| Give one assistant standing instructions and let it work in three projects | No: a handle lives on one board; instructions are per role and per project | No: a provider instance carries no instructions | Yes, by binding the agent to each project | One agent across a company's projects (two projects exercised, n=1). Another company needs its own agent |
| See what such an assistant did across projects | No: usage and stats are per board, keyed by a handle that lasts one session | No: usage is by provider and model, not by work | Counters per agent only, with no stage times or cost | One company agent's activity, recent tasks and costs, including work in different projects |

**Outside a project.** In the Symphony a chat message becomes an ask, a record on the project's
board of what the owner waits on and never a task, or a quick task. An ask is anchored at a
document of the project, or at the `README.md` of its first entrypoint (a folder of documents the
project serves) when the page has none (`crates/symphony/src/save/quick.rs:53-70`); writing one
takes the powers to speak and to direct agents (`apps/symphony-server/src/powers.rs:48-53`). Its
text sits in a local file, is deleted after a day idle and is never committed
(`crates/symphony/src/asks.rs:1-12`). Anyone the board lets speak files a quick task from the app's
**+** sheet, under their own name: a task named `inbox/…` in concept, the stage where it waits for
an orchestrator to brief it (`apps/symphony-server/src/powers.rs:54-58`;
`crates/symphony/src/save/quick.rs:156-209`; `docs/workflow/TASKS.md:532-535`). Where its filer may
not direct agents, it is held for people: no task, read by no agent and drawn first for people in
the board's `concept` column, until someone who may speak and direct agents passes it on as the
filer's task (`crates/symphony/src/save/quick.rs:116-134`; `docs/workflow/TASKS.md:2738-2752`;
`apps/symphony-server/src/powers.rs:48-53`). Of the 20 routes that save a change, none turns an
ask into a task; one of them passes a held quick task on (`crates/symphony/src/save.rs:44-65`).
The chat agent may file a task by its skill, carrying none of the ask's text. T3 Code keeps the
one-off thread in its database and its scratch folder; Orkas moves a loose chat's whole transcript
and files into a project when asked.

**One assistant across projects.** The Symphony's nearest thing is the same role skill installed in
each project, with usage kept per board and by handle (`crates/tasks/src/usage.rs`). Paperclip's
agent page shows recent tasks, runs, cost and budget for that company identity. It supplies no
personal identity across companies. [The agent page](paperclip-evaluation.md#agents-by-role).

## Three ways to hold all three

The three are projects, one-off requests and named agents. Each way says where a one-off request
lives, what a named agent is and where it is kept, and what a task and its board become. What each
costs depends on how the two backends become one, which
[one backend](../../engineering/analysis/merge-one-backend.md#the-choice) decides; the table gives
the cost under that card's four options, with A's first stage (T3 Code's server starting the
Symphony's programs) as a row of its own, as judgements from counts of code references, not effort
figures; no option was built or tried. "Smallest" and "dearest" rank A and C within a row;
"natural" means the option follows the shape that server already has. B was not ranked: its cells
name what B adds, records neither A nor C needs. On the last two rows T3 Code stays unmodified and
the two servers exchange no data, so nothing is counted there.

| Way of merging the backends | A: everything is a project | B: projects and named agents | C: sessions first |
|---|---|---|---|
| [merge-backend's A, T3 Code's server, by a staged port (at its end)](../../engineering/analysis/merge-one-backend.md#the-choice) | Smallest: T3 Code already requires a project and has "No project" | New tables for agents, grants and role assignments, added to T3 Code's database | Natural: task fields built from thread events, as T3 Code builds its other tables |
| [merge-backend's B, the Symphony's server, re-implementing T3 Code's](../../engineering/analysis/merge-one-backend.md#the-choice) | A board outside git, and a way for its tasks to end with no land outside a checkout | An agent key on the session, and a store that spans every board | Dearest: the board keyed by thread, with empty threads for tasks no session holds |
| [A's first stage: T3 Code's server starting the Symphony's programs](../../engineering/analysis/merge-one-backend.md#the-choice) | As the row above for the board, plus "No project"; two project keys | The agent record on one side, read across the process boundary | Two stores with no shared key; the board a join across processes |
| [merge-backend's C, two backends behind one door](../../engineering/analysis/merge-one-backend.md#the-choice) | No option becomes one product's model; each side keeps its own | Needs the two servers to exchange records, which they do not | Needs the two servers to exchange records, which they do not |
| [merge-backend's D, no merge, the two linked](../../engineering/analysis/merge-one-backend.md#the-choice) | As the row above: everything kept twice | As the row above | As the row above |

### A: everything is a project

![Option A, everything is a project: a personal project for each person holds every one-off chat; a project keeps its repository, rules, board and tasks; a named agent is a role setting copied in every project; the personal project needs a board outside git and tasks that are not code](projects-sessions-agents/model-all-projects.svg)

There is one kind of thing. All work belongs to a project. A one-off chat lives in a personal
project each person has, which is the shape of T3 Code's "No project" today. A named agent is a
role set up in each project it works on: a skill, a model and, if wanted, a name. The board and
its tasks stay as they are.

What must be built depends on the backend. On T3 Code's server, A is the smallest: every thread
already has a project, and its "No project" home, the shape a personal project would take, is
already handled in 42 non-test files. On the Symphony's server, a personal project has no repository
while a board lives in one (`crates/tasks/src/folders.rs:1`). A hosted board (one kept in a
PostgreSQL server outside any repository) is opened by the library but reached by no command yet
(`docs/operations/POSTGRESQL.md:189-200`). The board's defaults assume work with a branch, diff,
tests and land (the merge that delivers a task's branch): "a `[stamps]` naming none is refused, and
the default workflow ends in a land", stamps being the checks a land needs
(`docs/product/analysis/blueprints.md:338-346`). A top-level task with no diff of its own may close
done with no land, naming the post on its thread that holds its result, but that close refuses from
outside a checkout of the repository (`docs/workflow/TASKS.md:434-469`,
`docs/workflow/TASKS.md:454`). A project's own workflow may declare task kinds (types of task with
steps of their own) that end with no land, and none is switched on anywhere.

On a normal day the owner has one more project, their own, holding every one-off chat, and sets
an assistant up again in each project. The board, its stats and the queue (the page of what waits
on the owner) cover one-off work too. What A leaves open is the assistant across projects: one
working in three projects is three setups with three memories, or none under
`memory-lives-in-the-repo`, and the independence rule cannot see that the same assistant executed
in one project and reviews in another. A one-off request still sits in a project with a board, so
the gap narrows without closing. Each personal project is one more board, its own PostgreSQL
database, and what an unused one costs to keep was not measured.

### B: projects and named agents

![Option B, projects and named agents: a person owns named agents, one record each across projects with its own name and instructions; where its memory lives and how its grants are kept are later cards; a session of one named agent works on a task or on none, in a project or in none, and holds a role on a task; a one-off chat is a session with no project and no task, on no board, where it is kept a later card; agents kept across every board need a store spanning Symphony boards](projects-sessions-agents/model-two-kinds.svg)

There are two kinds, both first-class. A project keeps its codebase, board, decisions, people and
roles as today. A named agent has its own name and instructions and can be given work in several
projects. A session is what they share: each session belongs to one named agent, and to a task of
a project or to no task, and a session with no task is no task on any board. The nearest shape
today is the Symphony's ask, "never a task: no stage, no claim, no review, in no task count",
though an ask is a record on a project's board (`crates/tasks/src/store/asks.rs:1-9`). A quick task
held for people is no task either until someone passes it on, though it waits in the board's
`concept` column (`docs/workflow/TASKS.md:2738-2749`). Tasks are
taken by agents' sessions. B keeps every project, board and role A keeps and adds the agent, so A
can be a step on the way to B; what that step would cost was not sized.

The diagram leaves three parts of B to later decisions, each drawn as a box of its own: where a
one-off chat is kept, where a named agent's memory lives and how its grants are kept
([later cards](#what-b-leaves-to-later-cards)). B need not move the independence rule from the
session to the agent: an agent acting for a person stands where that person stands, and a fresh
session reviews whoever's agent it is ([its card](users-and-identity.md#review-not-own-agent)).

On either proposed backend B needs an agent record, permissions for that agent in each project
and role assignments on each task. Paperclip already checks company-agent grants, some scoped to
projects. It has one issue assignee and optional review participants. Applying those ideas to
Symphony would still require a board-specific grant and task roles. On T3 Code's server they are
tables added to T3 Code's database, which
T3 Code's own code does not have. In the one trial of such a table, a board slice of 31 files and
862 lines (20 of the files T3 Code's own, edited) merged weekly onto T3 Code's newer code, each
week's build refused the previous week's database, 4 of 4 weeks, until the slice's one row in the
migration record was deleted. The table was the board's, so this comes with T3 Code's server under
every option, and B's tables add to it. One small slice: its figures cannot be scaled to a larger
patch, and both the refusals and the repair were seen on database copies, with no server started
([the replay](../../engineering/analysis/merge-upstream-tracking.md#the-in-place-replay)). B can
keep "No project" as its value for no project; making a thread's `projectId` optional instead would
reach a field named in 142 non-test server files (1,205 lines) and 201 web and client-runtime
files. On the Symphony's server B needs an agent key on the session and a store that spans boards;
today only the machine's project list and people's profiles span boards
(`crates/symphony/src/machine/registry.rs`; `crates/tasks/src/people.rs`). Moving the independence
rule to the agent, which B does not require, would reach `handle`, named in 180 non-test files of
the board crate at `b28ecf796` (what such a move would reach, not what it would change).

In one scripted run, Claude sessions started from T3 Code, an executor and a reviewer, worked one
task on a Symphony board and it landed, the board counting 30 of their 35 model calls (n=1, one
fixture, a low-effort model, a T3 Code server with a data folder of its own under the real home
folder of the account, whose Claude Code settings, plugins and hooks loaded too;
[the complement trial](merge-agent-sessions.md#the-complement-trial)):
the shape B gives a session, with no named agent in it.

On a normal day the owner has two lists, projects and agents; an assistant keeps one name and
instructions everywhere, takes roles on tasks and is spoken to with no project. What B leaves open:

- **Two sources of rules and of permissions** for every piece of work, the agent's and the
  project's. Paperclip checks scoped access in code. The order between two sets of written
  instructions remains a separate question.
- **Orkas relies on instructions here.** In Orkas a named agent can rewrite the
  project rules that would bind it, which only prompt text asks it to do with the user's consent,
  and widen its own tools for a turn (read, not run; [the worked example](#orkas-as-a-worked-example)).
- **No check on agents' board commands, today and under every option.** Any session may direct
  agents, as an agent's words are no person's (`crates/tasks/src/store/held.rs:72-80`), and nothing
  proves an agent's identity: a command names its session by `--as HANDLE` or `TASKS_SESSION`
  (`crates/tasks/src/cli/commands.rs:74-83`), and the board checks only that such a session is
  registered and has not left (`crates/tasks/src/store/mod.rs:1174-1181`; read, not run). A named
  agent would carry that gap to every board it works on.
- **Reach on a shared board.** Anyone the board lets direct agents reaches any agent on the
  machine ([its card](users-and-identity.md#machine-agents-whose)), so a named assistant given
  work on a shared board is reachable by them.
- **Memory.** An agent memory kept outside any repository goes against
  `memory-lives-in-the-repo`, and a fact recalled across projects cannot be taken back.

A variant keeps B's grants by making a named agent a member of boards, like a person, with
powers on each. A person's profile is already kept once per machine, so such a row need not lose
its name across boards; what it lacks is instructions and memory that span boards, and powers
fitted to an agent, since direct agents and decide are broad (`crates/tasks/src/people.rs:56-75`).
For people, powers per board take effect without a restart: on a board made for the trial, taking
one person out of the group that gave them decide turned their test decision from admitted (400:
past the gate, refused for its empty body) to refused (403), and taking another person off the
board turned their reads from 200 to 403 (HTTP status codes), 3 of 3 each; only new requests were
tried, on a release older than the code read, and no agent had powers of its own
([the access trial](merge-access-and-identity.md#how-it-was-measured)). The variant has no
diagram, and it belongs to [how grants are kept](#what-b-leaves-to-later-cards).

### C: sessions first

![Option C, sessions first: the thread is the unit of everything; a project is a group of threads, with "No project" for one-off threads; a thread may carry task fields, and the board view lists the threads that do; a named agent is a preset a thread starts from, with no identity; one task spans many threads, so it needs a record](projects-sessions-agents/model-sessions-first.svg)

The session, a thread, is the unit of everything. A project is a group of threads, possibly
"none". A task is a set of fields on a thread, the board is a view over the threads that carry
them, and a named agent is a preset (provider, model, mode, instructions) a new thread starts
from. This is T3 Code's shape with the board laid on top.

On T3 Code's server C is natural: T3 Code records each thread as a log of events and builds its
tables from that log (`t3code/apps/server/src/orchestration-v2/EventStore.ts`, `ProjectionStore.ts`
beside it; read, not run), and task fields would be one more table built that way. It changes T3
Code's thread contract, the type definitions its server and clients share in
`t3code/packages/contracts/`, where a median week changed 43.5 of the package's 86 source files
(n=12 weeks, min 15, max 63;
[the seam trial](../../engineering/analysis/merge-upstream-tracking.md#seam-stability)), a
count of how often T3 Code changes the package C would edit, not of what carrying the edit costs.
On the Symphony's server C is the dearest: the board would be keyed by thread, with empty threads
for tasks no session holds, and undoing it means migrating every board back.

On a normal day the main screen is a list of threads; a one-off chat is a thread, and giving it
task fields puts it on the board. What C costs or leaves open: a named agent is a preset, not an
identity, so the assistant across projects is lost as under A. A Symphony task is not one thread:
it exists before any session and spans an orchestrator, executors, reviewers, restores and review
rounds (`crates/tasks/src/store/postgres/schema.rs:272-288`), so a task record comes back. Chats
and tasks would share one list, where today an ask is kept off the tasks page.

## Orkas as a worked example

Orkas illustrates an account-owned agent. Paperclip's [company-owned agent](#paperclip) provides a
second comparison. In an Orkas project
the agent's instructions come first in the prompt and the project's rules after them; a written
conflict order ranks the current request, then project instructions, then project memory
(`orkas/src/main/prompts/chat_project_context_policy.md:3-7`), does not rank the agent's own
instructions against `ORKAS.md`, and is enforced by no code. The same prompt asks the model to
change project instructions or memory only with the user's authorization (line 9); no code enforces
that either. The Commander and a named agent in a group chat may replace `ORKAS.md` whole; the
writer refuses only a text over 4,000 characters or a file changed since it was read
(`orkas/src/main/model/core-agent/runner.ts:804-811`;
`orkas/src/main/features/projects.ts:564-586`). The agent's own memory tier follows it into every
project. All of it is read from code. In its run, with no model, an agent could be created and saved
but none ran a turn, so nothing an Orkas agent does was observed
([its run](orkas-evaluation.md#how-it-was-measured)). Its architecture, its run and the choice of
what to take from it are [Orkas as a third system](orkas-evaluation.md).

## What earlier decisions fixed

Several approved cards bear on this choice; none decides it, and no option overturns one.

- **The personal assistant is a blueprint, third in order** after Rust web and Godot
  ([its card](blueprints.md#blueprint-first)): an order, not what an assistant is. Under B the
  third blueprint holds an assistant that may work in a personal project and in others.
- **People and powers are kept per board**, with the server and in no repository, under an
  identifier that is not the database's ([its card](users-and-identity.md#people-kept-where)). B's
  grants per project can follow that shape, as the variant of an agent as a board member does.
- **A chat with an agent is an ask, never a task, and not on the tasks page**
  ([the ask](owner-asks.md#L44)); open asks show on their card's row in the queue's
  "Waiting on the agent" group (`apps/symphony-web/src/queue.tsx:721-722`, `:899-905`), with no
  page of their own; the count of them on the home page that
  [its place](owner-asks.md#owner-asks-place) designs is not built
  (`apps/symphony-web/src/home.tsx:282-329`). B's session with no task has that shape; C's one
  list of chats and tasks runs against the first, and a thread list as main screen would revisit
  the second.

The others leave this choice open: a person's own agents act where that person may
([whose agent may review](users-and-identity.md#review-not-own-agent)); every agent session on the
machine is both personal and the board's ([whose agents](users-and-identity.md#machine-agents-whose));
each project has one board ([boards per project](boards-and-projects.md#boards-per-project)) and a
repository may hold several ([projects per repository](boards-and-projects.md#projects-per-repository));
blueprints live in repositories of their own ([their home](blueprints.md#blueprint-home)); task
kinds with no land are allowed and switched on nowhere
([the workflow's shape](../../workflow/analysis/project-workflow.md#project-workflow-shape)); a
dream, a review of the work after so many tasks, and a refactor review, a reading of the code they
landed that refactors it, are filed by the land on
each project's board at the counts its committed `symphony.toml` sets in `[dreams]`, none where it
sets none ([its trigger](../../workflow/analysis/dreaming.md#dream-trigger),
[its filing](../../workflow/analysis/dreaming.md#dream-filed-by-the-land);
`crates/tasks/src/dreams.rs:6-18`, `crates/tasks/src/land.rs:2567-2574`); a quick task from someone
who may not direct agents is read by no agent until someone who may speak and direct agents
passes it on
([its card](users-and-identity.md#held-task-agent-sees)); and Pi is a third kind of board agent,
off unless a project switches it on
([its card](../../engineering/analysis/pi-as-a-board-agent.md#pi-board-agent)).

## The choice

The choice is whether one product holds one kind of thing, two kinds, or puts the thread first: a
choice of product direction, where the code shows what each option costs and loses.

- [-] **product-concept-model** — This decides whether a personal assistant is one agent you set up once and give work in several projects, or a setup you repeat in each project, and whether a one-off request needs a project and a board or can stay outside every board. Should the merged product hold one kind of thing (projects), two kinds (projects and named agents), or put the chat thread first? A: everything is a project, a one-off chat living in a personal project and a named agent set up again in each project. B: projects and named agents, two kinds, with a session shared by both that belongs to a task or to none. C: sessions first, a task being fields on a thread and a named agent a preset a thread starts from. Recommended: B, because under A and C a named agent is configuration, a role per project or a preset per thread, so nothing follows one assistant across projects. Approve and say A, B or C in the note, or comment. [[analysis/projects-sessions-agents#The choice]]
  [2026-12-03 16:34] agent — Posted for the board task `docs/t3code-merge-evaluation`. Each option drawn from the code as read, nothing built: ![The concepts under A](projects-sessions-agents/model-all-projects.svg) ![The concepts under B](projects-sessions-agents/model-two-kinds.svg) ![The concepts under C](projects-sessions-agents/model-sessions-first.svg)

    **What was measured.** Orkas keeps its agent across the local account's projects. In Paperclip one named company agent carried its instructions and a memory file across two projects in the older-runner stub trial (n=1). Assignment across companies was refused. In the two proposed backends, the Symphony draws a fresh handle at each registration; T3 Code's provider instance has seven fields, none for instructions (all read). T3 Code's thread project field is in 142 server and 201 client files, and "No project" is handled in 42; the Symphony's `handle` is in 180 non-test files of the board's crate at `b28ecf796` (one count each, reference counts, not effort). In one trial that added the board's own table to T3 Code (a slice of 31 files, 20 of them T3 Code's, edited) and merged T3 Code's newer code into it weekly, each week's build refused the previous week's database until one row of its table of applied migrations was deleted, 4 of 4 weeks, on database copies with no server started; one small slice, whose figures cannot be scaled up. No proposed option was built, no one-off flow ran to a result, and no Orkas named agent ran a turn. Paperclip's cross-project sequence used the older runner, with no model.

    **A, everything is a project.** No new kind of record. It is the smallest on T3 Code's server, which already requires a project and has "No project"; on the Symphony's server a personal project needs a board outside a repository. A task there must also end with no land (no merge of a branch at the end): a task that concludes closes done naming the post that holds its result, but it refuses from outside a checkout of the repository (`docs/workflow/TASKS.md:434-469`, `docs/workflow/TASKS.md:454`). It loses the assistant across projects: three projects are three setups with three memories, or none under `memory-lives-in-the-repo`, and the independence rule (no verdict from the session that did the work) cannot see the same assistant in two projects. A one-off request still sits in a project with a board.

    **B, projects and named agents.** Two lists. An assistant keeps one name and one set of instructions across projects and takes roles on tasks; a session with no task is never a task on any board, as an ask is today. It costs new records on either proposed backend (an agent, a grant of permissions per agent and project, a role assignment), a store spanning boards that neither proposed backend has, more tables added to T3 Code's database if the backend is T3 Code's server, and later decisions on where a session with no task is kept, where an agent's memory lives and how its grants are kept; the order between an agent's rules and a project's also stays open. An Orkas agent can rewrite its project's rules (read). Paperclip checks per-agent grants and a person's company membership. Its company ownership and reporting lines offer a narrower form of B for shared projects. B keeps all of A's project side, so A can be a step towards it.

    **Fork evidence for B.** Two T3 Code forks already store a bot's identity across projects. Adopting that representation would still require a board authority model for app calls and other tools. Swarmcode's project check depends on a nonempty assignment list. The source comparison leaves its port and the reach of its permissions unmeasured. [Named bots in T3 Code forks](#named-bots-in-t3-code-forks)

    **C, sessions first.** The thread list is the main screen; a one-off chat is a thread, task fields put it on the board, and a named agent is a preset. It fits T3 Code's server, which builds its tables from thread events, and is the dearest on the Symphony's. It changes T3 Code's thread contract, whose files change by a higher share than those of T3 Code's server, web client or client runtime: a median 43.5 of 86 files a week (n=12 weeks, files touched, not a merge cost). It loses the assistant across projects as A does, and a task is not one thread, so a task record comes back; chats and tasks share one list.

    **Why B.** This is a choice of product direction: the evidence narrows it and you decide. Your request describes two kinds, and a "named agent" with its own rules and instructions that "may end up working on multiple projects"; only B gives that. Paperclip strengthens B within one company. One agent keeps its instructions and memory across issues, so A's repeated project setup and C's thread preset do not describe its behaviour. Company ownership is a viable choice for shared projects. Whether one person should own an assistant across companies stays open. B also keeps a one-off request out of the board's tasks, the shape already chosen for chats, and leaves the board, decisions, people and roles whole. What weakens it: new records on either proposed backend, more added tables on T3 Code's server, and three later decisions; on T3 Code's server A costs least and C fits best, and no option was sized. A is better if one setup per project is enough and the assistant need not be one identity. C on T3 Code's server, or A, is better if keeping up with T3 Code's updates weighs more than named agents and a preset will do. If an agent's memory is to live outside any repository and be recalled in every project, the memory decision should be answered before B is built. A task that concludes closes done with no land, naming the post that holds its result, but only from a checkout of the repository, and it stays a task on the board (`docs/workflow/TASKS.md:434-469`); a run showing a board with no repository behind it carrying one-off requests well that way would close the gap under A, still with no named agent across projects. If **merge-backend** is answered with either of its two options that keep T3 Code unmodified (its C, the Symphony's server putting T3 Code behind one address, or its D, no merge), the answer here holds on the Symphony's side alone.

    **Earlier verdicts checked.** This card does not ask again what **blueprint-first** decided, and your second request, given after it, opens this question in your own words. A and B preserve the earlier placement of asks. C as drawn reopens the 11 November 22:19 rejection of asks on the tasks page and the 22:22 approval of their place in the queue and on the home page. The letters quoted below are each card's own, not this card's A, B and C. **blueprint-first**, approved 2026-11-23: "[2026-11-23 11:18] owner · approved — A" and "[2026-11-23 11:18] owner · approved — Agree with A -> B -> C rollout". There A was the Rust web blueprint and A -> B -> C the order Rust web, then Godot, then the personal assistant. Its card asked "Which blueprint is built first"; it did not ask what an assistant is. None of this card's options changes the order; B reshapes what the third blueprint holds (an assistant that may work in a personal project and in others) and leaves the order as approved. [owner-asks](owner-asks.md#L44): "[2026-11-11 19:33] owner · approved" then "[2026-11-11 22:19] owner · rejected — it should not be in the same page as tasks. That page is already bloated with too many things." It set chats as asks, never tasks, and off the tasks page. B's session with no task is that shape; C, where chats and tasks share one list, runs against the note. **owner-asks-place**: "[2026-11-11 22:22] owner · approved". A and B leave it standing; C's thread list as the main screen would revisit it. **people-kept-where**: "[2026-11-21 09:48] owner · approved — B. This is a board specific setting. There could even be multiple boards for the same project where people have different permissions. There should however be some "non db id" in use to identify people in their comments and interactions (who decided things for example). So there will be some information that isn't the the DB only." Its B keeps people and their powers with the server, in no repository, and the note makes them a setting of each board; this card's B can keep its grants per project the same way. The variant of a named agent as a board member is a way of keeping those grants, for a later decision. Also checked, none deciding this card, each with the option approved on its own card: **review-not-own-agent** (its A: an agent acting for a person stands where the person stands, so B need not move independence to the agent); **machine-agents-whose** (its A: a named assistant on a shared board is reachable by anyone the board lets direct agents); **boards-per-project** and **projects-per-repository** (their B each: one board per project holds under A and B, and a store spanning projects sits beside the boards); **blueprint-home** (its B: a precedent for keeping something that spans projects in a repository of its own); **project-workflow-shape** (its C: task kinds with no land are allowed, switched on nowhere); **dream-trigger** and **dream-filed-by-the-land** (their A each, the second approved 2026-12-02: "[2026-12-02 05:49] owner · approved — A", `docs/workflow/analysis/dreaming.md:642`: each project sets its counts in `[dreams]` of its committed `symphony.toml`, none filed where it writes none, and the land that reaches a count files a dream or a refactor review on that project's board, counting the top-level tasks agents worked and closed done, a close as covered or as concluded among them, the regenerator's, your saves and the loop's own left out; `crates/tasks/src/dreams.rs:6-18`, `crates/tasks/src/land.rs:2567-2574`: a setting of each project, which every option keeps); **held-task-agent-sees** (its A, approved 2026-12-01: "[2026-12-01 16:37] owner · approved — A", `docs/product/analysis/users-and-identity.md:830`: a quick task from someone who may not direct agents is no task and read by no agent until someone passes it on, drawn for people first in the board's `concept` column; `docs/workflow/TASKS.md:2738-2760`: a request not yet a task, inside a project and on its board, which decides nothing between the options); **pi-board-agent** (its A, approved 2026-12-01: "[2026-12-01 16:36] owner · approved — A", `docs/engineering/analysis/pi-as-a-board-agent.md:60`: Pi a third kind of board agent beside Claude Code and Codex, off unless switched on; `crates/tasks/src/launch/defaults.rs:47`: a program a session runs in, not an agent that follows you across projects).

    **Where the detail is.** [[analysis/projects-sessions-agents#The gap]], [[analysis/projects-sessions-agents#Three ways to hold all three]], [[analysis/projects-sessions-agents#What B leaves to later cards]], [permissions and pipelines](permissions-and-pipelines.md#what-the-two-kinds-could-share), [one backend](../../engineering/analysis/merge-one-backend.md#the-choice).
  [2026-12-05 10:20] owner · rejected — Check my comment here earlier. I think the right approach is a mix between B and C. A named agent may work on a session that is not connected to a task for a given board. I think Board concept could also be renamed to "factory". And this diagram is missing a "company level" where you may have multiple factories for different companies (or no company at all, "personal company". Named agents could be your own our company managed.

## What B leaves to later cards

Three decisions follow from B. None is put to the owner now: each waits on the answer above.

- **Where a session with no task is kept.** In a personal project of its owner, in the named
  agent's own space, or outside a project as in Orkas. Paperclip uses an unnumbered issue
  for a company member's chat with a named agent.
- **Where a named agent's memory lives.** In a repository of its own, which keeps
  `memory-lives-in-the-repo`; in the agent's files under an Orkas account or a Paperclip company; or nowhere.
  What memory and lessons each system keeps is [the memory layer](../../workflow/analysis/memory-layer.md).
- **How a named agent's grants are kept.** As powers on each board, like a person's; as grants of
  its own narrowed by the project's; or by the project alone, as the Symphony judges agents today.
  The variant of a named agent as a member of boards is the first of these. What a shared
  permission model would need, and what else the two kinds would share, is
  [permissions and pipelines](permissions-and-pipelines.md#what-the-two-kinds-could-share).

## How it was measured

This document owns no trial. It rests on a reading of four checkouts: the Symphony at
`b28ecf796`, checked again at `b67d872b2`, 100 commits later; T3 Code at `ec128fa4f9`; Orkas at
`ac61f61801`, its public source, from which sign-in, sync, the relay and auto-update are absent, so
the packaged application was not examined. Paperclip was read at `7636441c46`. Every line citation
of the repository is numbered at
`b67d872b2`, and each statement about the Symphony holds there. The cited Symphony trials ran against `b28ecf796`
or the installed release, as each says, and their figures were not taken again. The original three were read concept
by concept: person, project, unit of work, session, agent, rules, memory and who may do what, then
the one-off request and the named agent in each.

The reading was checked four times by readers set to find its errors. A skeptic (a reader whose
task was to refute claims) checked 96 claims and refuted 12, found 2 unsupported, 8 omissions and 4
objections, all corrected. A first audit (a recheck of claims against the code and the request)
rechecked 30 claims, of which 29 reproduced and one cited the wrong lines. A second audit rechecked
19 further claims, of which 13 reproduced: it refuted two Orkas permission claims (that a named
agent's tool list is what it may do, and that the account-wide mode covers every agent), found one
omission (a named agent's rewrite of `ORKAS.md`) and one overstated Symphony claim (that a handle
never comes back), and two citation slips. A repair corrected these, and a check of the repair
found and corrected four further statements, among them a handle wrongly tied to one task where an
orchestrator's spans the tasks it orchestrates. The reading was then reconciled with the final
forms of the trials it quotes.

The counts, each one count at one commit (T3 Code's at `ec128fa4f9`, Orkas's at `ac61f61801`, the
Symphony's at `b28ecf796`, the rules counted again at `b67d872b2`), a reference count and not an
effort figure:

| Count | Figure | How it was taken |
|---|---|---|
| `projectId` in T3 Code's server, non-test files | 142 files, 1,205 lines | `rg -l` and `rg -c` over `t3code/apps/server/src`, tests excluded |
| `projectId` in T3 Code's web and client runtime, non-test files | 201 files | `rg -l` over `t3code/apps/web/src` and `t3code/packages/client-runtime/src` |
| "No project" special-cased in T3 Code, non-test files | 42 files | `rg -l` for the scratch project's names over `t3code/apps` and `t3code/packages` |
| `handle` in the Symphony's board crate, non-test Rust files | 180 files, at `b28ecf796` | `rg -l` over `crates/tasks/src` |
| Rules in `RULES.md` | 44, at `b28ecf796` and at `b67d872b2` | one count of rule headings (`### `) |
| `milestone` and `roadmap` in the Symphony's code | 0 and 0, at `b28ecf796` | `rg -i -c` over the board, the library, the client and the wire types |
| Orkas tool groups a named agent may load for a turn | 18 leaf groups of 23 | the groups marked as agent dependencies in `orkas/src/main/model/core-agent/tool-catalog.ts:143-148`, less 5 parents of others; `orkas/src/main/model/core-agent/tool-surface.ts:96-100`, 138-140 |
| Orkas bundled agents | 15 | one listing of `orkas/resources/builtin/marketplace/agents/` |

The option costs are ordinal judgements from those counts for the ways of merging that change
code: merge-backend's A at its end, A's first stage, and its B. For its C and D, which keep T3
Code unmodified and exchange no data, they are plain statements taken from the analysis of those
two options, with no count behind them.

Figures taken from other documents' trials:

| Trial | Figure used here | n and limits | Where its method is |
|---|---|---|---|
| Orkas run | With no model, projects, rules, memory, to-dos, a daily automation, custom agents and search work; every model action ends in "No model has been added"; creating an agent saves it with an empty workflow; 15 marketplace agents ship | One source run in its test mode, no model, key or account; no agent, reflection or automation behaviour was seen | [Orkas as a third system](orkas-evaluation.md#how-it-was-measured) |
| Paperclip roles | One company agent kept instructions and a memory file across two projects. Its harness sessions remained separate by issue. A different company could not assign that identity | One three-run sequence, older runner with the command-line engine and a stub, in local trusted mode. Direct chat was read in source | [Paperclip agents](paperclip-evaluation.md#paperclip-roles) |
| Access trial | On a Symphony board made for the trial, taking a person out of the group that gave them decide turned their test decision from admitted (400, past the gate and refused for its empty body) to refused (403), and taking another person off the board turned their reads from 200 to 403, with no restart; a person without the direct-agents power had a task message held for people | 3 of 3 each; HTTP status codes; the installed release (`fcf4515d4`) was run while the code was read at `b28ecf796`, and the people code changed between them; only new requests were tried, never an open feed; people only, no agent with powers of its own | [Remote access and identity](merge-access-and-identity.md#how-it-was-measured) |
| Sessions trial | T3 Code appended 6,415 characters to Claude and 6,428 to Codex | n=1 each; T3 Code's behaviours each seen once, on a 3-file fixture, on a loaded machine; the server had a data folder of its own (T3 Code's `--base-dir`) under the real home folder of the account, so that person's Claude Code and Codex set-up loaded as well | [Agent sessions and harnesses](merge-agent-sessions.md#the-sessions-trial) |
| Complement trial | Claude sessions started from T3 Code worked one task on a Symphony board and it landed; the board's land report counted 30 calls where the transcripts hold 35 | One run, one fixture, a low-effort model; the T3 Code server had a data folder of its own (T3 Code's `--base-dir`) under the real home folder of the account, so every Claude turn read that person's user-level settings, allow rules, plugins and hooks beside the project's | [Agent sessions and harnesses](merge-agent-sessions.md#the-complement-trial) |
| Fork replay | Each week's build of T3 Code's newer code (upstream) refused the previous week's database of the edited copy (the fork), because upstream added migrations at the slice's number each week; deleting the slice's one migration-ledger row let it open | 4 of 4 weeks; one slice of 862 lines in 31 files (20 of them T3 Code's own, edited) adding one table, whose figures cannot be scaled to a larger patch; the refusals and the repair were seen on database copies, no server started | [Keeping up with upstream](../../engineering/analysis/merge-upstream-tracking.md#the-in-place-replay) |
| Seam stability | A median week changed 43.5 of the 86 source files of T3 Code's contracts package (51%), a higher share than T3 Code's server, web client or client runtime | n=12 weeks, min 15, max 63; a count of files touched, never a merge or conflict cost; the changed paths include files since deleted or renamed; the pace rose in the later weeks, and over the last 8 the median is 44.5 | [Keeping up with upstream](../../engineering/analysis/merge-upstream-tracking.md#seam-stability) |

The three diagrams of the original systems were drawn from a checked specification of 16 nodes each.
The three option diagrams were drawn from the same specification and simplified, to 12, 13 and 10
boxes for A, B and C, with B's one-off home, memory and grants shown as later decisions. All six
were checked against their rendered pictures. The variant of a named agent as a member of boards
has no diagram.

## Not established

- No option was built or tried, and no one-off flow was run to a result in any app: T3 Code's
  "No project" thread and its promotion, an Orkas loose chat moved into a project, a Symphony
  board with a workflow that has no land, and a Symphony task holding a one-off request closed
  done with no land on the post that holds its result, are all read from code. The T3 Code workspace trial did
  not open a "No project" thread, and Orkas's home composer, with no model, stored the message
  nowhere.
- No Orkas named agent ran a turn: its instructions, its widening of tools, its rewrite of
  `ORKAS.md`, its memory writes and its reflection (a scheduled run in which an agent rewrites its
  own notes, with no person approving) are read from code only.
- One Paperclip agent worked on issues in two projects of one company on the older runner with a
  stub harness. No trial gave one identity work on two Symphony boards or across companies, or
  tested cross-project continuity on Paperclip's default Claude engine.
- No option was sized in days or lines, nor the step from A to B, and the idle cost of one more
  board per personal project was not measured.
- How a model settles a conflict between an Orkas agent's instructions and `ORKAS.md`, and how
  each of T3 Code's harnesses reads a repository's own instruction files.
- To whom a connector or a secret is granted (the account, the machine, or one agent in one
  project) is one of the open questions in
  [permissions and pipelines](permissions-and-pipelines.md#what-the-two-kinds-could-share); which
  connectors a personal assistant would need, such as a calendar, mail or messaging, was not
  examined.
- Orkas's packaged and commercial application (sign-in, sync, shared projects with members) was
  not examined: only the public source.
- Whether a board works well with no repository behind its tasks: a question in
  [blueprints](blueprints.md), shown nowhere.
- How a named agent working for several projects at once would count against the machine's cap
  on running agents and an orchestrator's slots (the most tasks it may have being built at once).
- Whether Orkas's reflection improves results: nothing in the code read measures it.
