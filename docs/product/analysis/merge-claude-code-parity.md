# Claude Code inside T3 Code

T3 Code runs Ultracode, Claude Code's own setting for handing substantive work to parallel agents
in the background, natively on Claude Code, with no workflow engine of its own for Ultracode.
Inside T3 Code a person [loses](#what-is-missing-most-consequential-first), first, control of a
running workflow; then lasting permission rules, plan approval in the web client, any view of hooks
(commands run on events) and terminal-only commands. Both stop controls tried end a running
workflow as a whole (run, n=1 for one and n=2 for the other). A restart of T3 Code's server kills
it (run, n=1). T3 Code's own Workflows, TypeScript files its server runs, are unrelated: a beta
feature, off by default (read, not run;
[three things called workflows](#three-things-called-workflows)).

T3 Code's switch, a button in its model picker, changes only `--settings {"ultracode":true,…}` and
the session id in the `claude` command line it starts (run: n=1 in one trial, 9 of 9 launches in
another). That switch by itself has an effect: with a review prompt naming no workflow, 3 of 3
runs in T3 Code started one with it on, 0 of 3 with it off. These are counts on one six-file
fixture, not a rate. In T3 Code, switch-on runs cost a median 16.4 times as much as switch-off
ones, in dollars as Claude Code reported them (range 9.9 to 16.5, n=3 each). Every run named all
six bugs planted in the fixture, as judged by the trial's agent
([what the switch does](#what-the-switch-does-by-itself)).

The Symphony was read at commit `b28ecf796` and checked again at `b67d872b2`, and T3 Code at
`ec128fa4f9`; the whole rests on that code and on [trials](#how-it-was-measured) on one loaded
machine. Every Claude run used Claude Haiku 5.5, the main agent at effort low, so other models and
efforts are not established. This document decides nothing itself; its facts bear on
[which program hosts the Symphony's agents](merge-agent-sessions.md#the-choice), and
[beside the Symphony](#beside-the-symphony) names the four that weigh most.

## A workflow run in T3 Code, step by step

T3 Code is an app that drives coding agents from desktop, web and phone clients, and Claude Code
is Anthropic's coding agent program. Claude Code's Workflow tool runs a script of phases and
parallel agents in the background, and Claude Code's own Ultracode setting has the agent hand
substantive work to that tool. T3 Code's switch is an "Ultracode" button in the footer of its
model picker. With it on, Claude Code runs the workflow itself, natively, and T3 Code follows it
and shows it in the thread, T3 Code's conversation with one agent, as an item, a side panel of
phases and agents, and a child thread per agent (run, n=1). "Run" marks a behaviour seen happen,
with its count; "read" one taken from code or documentation. "The terminal" is Claude Code as a
person runs it; a trial's control was `claude -p`, Claude Code's non-interactive print mode, not
the interactive program the Symphony starts. The Agent SDK is the library through which a program
drives Claude Code.

Each row is one step of a run in a T3 Code thread in Full access, T3 Code's default permission
mode, which runs commands and edits with no approval prompt. A path that begins `t3code/` is in T3
Code's repository and any other path is in the Symphony's; `ClaudeAdapterV2.ts` is
`t3code/apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts` throughout.

| Step | What T3 Code sends or does | What Claude Code does | What the thread shows | Basis |
|---|---|---|---|---|
| The switch: the person turns on Ultracode | Offers the switch on 8 of the 14 Claude models in this build's list, which T3 Code fetches from its own manifest every hour and can change without a release (`t3code/apps/server/src/provider/ModelManifest.ts:28-31`); keeps the choice in the thread's model selection, not in a settings file | Nothing yet | An "Ultracode" button in the model picker's footer and a workflow icon on the model chip | Run, n=1; read |
| The launch | Starts `claude` with `--settings {"ultracode":true,"showThinkingSummaries":true}`; appends its own instructions, among them "Workflow only when asked.", whenever its own MCP server (a program that offers an agent extra tools) is attached, whatever the switch says (`ClaudeAdapterV2.ts:2781-2799`) | Starts with 119 tools, the Workflow tool among them, with the switch on and off alike | Nothing | Run, n=1; switch trial 9 of 9; read |
| The prompt asks for work | Passes the message as typed, with no origin stamp, the field that says who sent a message (`ClaudeAdapterV2.ts:3389-3422`) | Calls the Workflow tool once; the call returns at once and the script runs in the background as a `local_workflow` task that reports `workflow_progress` | The launch reply, then a workflow item "Running" | Run, n=1; read |
| While it runs | Follows Claude Code's task messages and reads each agent's transcript file from Claude Code's own folder on the same machine | Runs the agents phase by phase | After the turn ends, "Waiting · … · Details · Stop", and "Lineage · 1 running" in the lineage panel, T3 Code's list of the agents a thread started; no token figure in the three views opened | Run, n=1; read |
| The end | Records Claude Code's wake turn as a new run 0.12 to 1.22 s after the notification (wall clock, loaded machine) | Sends a completed `task_notification`, then starts a wake turn, a turn of its own with no new prompt that reports the finished job, as `claude -p` also does | The item reads "Finished", then the answer | Run, n=1 per step, four steps |
| Past the idle limit | Defers its idle release, which ends a `claude` process idle for 2 minutes and resumes the session with the next message, while background work is pending (logged twice), for up to 4 hours of silence (`t3code/apps/server/src/orchestration-v2/ProviderSessionManager.ts:94-97`) | The same process runs on through a 328 s run | "Waiting" | Run, n=1; read |
| The row's Stop | Sends only `query.close`, its order to end the session's process: the row's Stop is T3 Code's thread-wide stop of background work (`t3code/apps/web/src/components/chat/useThreadLifecycle.tsx:438-470`) | The `claude` process, its watchdog and the loop shells were gone at the next process list, 17 s after the click | "Stopping…", then "Stopped 1m 07s"; the workflow and its agents marked cancelled | Run, n=1; read |
| The lineage icon "Stop entire workflow" | Sends `query.stop_task`, its order to stop one background task, for the workflow only, with no `query.close` (`t3code/apps/web/src/components/chat/ThreadLineageWorkflowRow.tsx:165-188`) | Reports the workflow and its two Bash tasks stopped; the process stays alive and answers the next prompt "ready" | The item reads "Stopped", then an empty "Working… Thinking" run with a stop button, closed 121.5 s and 122.1 s later at T3 Code's fixed 2-minute deadline (`ClaudeAdapterV2.ts:401`); the next prompt went in after it closed, so whether the thread takes one meanwhile was not tried | Run, n=2, pressed 16.9 s and 20.5 s after the start, before any agent had finished and after the main turn had ended |
| A parent turn ends interrupted or failed | Stops each running workflow of that run and marks it cancelled or failed (`ClaudeAdapterV2.ts:10467-10490`) | Receives the stop | Not seen | Read |
| A server restart | On restart, resumes the session on its own and tells the agent its background work was cancelled, suggesting SendMessage, Claude Code's tool for messaging a background task | `claude` and the loop shells were gone within 9 s of the server's SIGTERM; reports the workflow stopped; the agent relaunched it with `resumeFromRunId`, the Workflow tool's argument for re-running an earlier run's script, a hint from Claude Code's own Workflow launch result; no agent had finished, so the agents ran again from zero | "T3 Code restarted and stopped background work", then a new workflow item | Run, n=1 |

![T3 Code's model picker open on Claude Haiku 5.5 with the Ultracode button in its footer and Full access beside it; its effort column shows Medium, set to Low before the first prompt.](merge-claude-code-parity/t3-ultracode-switch.webp)

Effort was then set to Low, and the composer's chip read "Haiku 5.5 Low" with the Ultracode mark
(native workflow trial, step 1). Opening a workflow item gives a side panel with the phases and
their counts (Greet 2/2 and Join 1/1), each agent's result and duration, and the script; no
picture of that panel is given here.

![A T3 Code thread whose workflow item reads Running, with a row reading Waiting with Details and Stop, and a lineage panel reading 1 running.](merge-claude-code-parity/t3-workflow-waiting.webp)

![A workflow agent opened beside its parent thread, headed Subagent of Workflow greet-join, showing its prompt and its one-word answer ALPHA, and marked Settled, T3 Code's sidebar group for threads that are done for now.](merge-claude-code-parity/t3-workflow-agent-thread.webp)

![The lineage panel of a running workflow with the pointer on a red stop icon whose tooltip reads Stop entire workflow; a T3 Code prompt asking for a star on GitHub covers the top of the panel.](merge-claude-code-parity/t3-workflow-stop-icon.webp)

![A T3 Code thread after a server restart, with a line reading T3 Code restarted and stopped background work, then Starting Claude.](merge-claude-code-parity/t3-workflow-after-restart.webp)

What a person cannot do from T3 Code: stop or restart one agent (the agents' records carry no run
id, `ClaudeAdapterV2.ts:8507`, read), pause a run, save its script as a named workflow, or resume
one, since `resumeFromRunId` appears nowhere in T3 Code's code (read); the one resume seen was the
agent's own relaunch after a restart (n=1). Whether a workflow agent's approval or question
reaches a person in Supervised mode, which asks before commands and file changes, is not
established: no run tried it. T3 Code's user docs say a sub-agent's approval appears in the
parent thread (`t3code/docs/user/permission-modes.md`), while its Claude adapter says approvals
cannot come from sub-agents and refuses any request that arrives with no turn active, as once a
workflow's launching turn has ended (`ClaudeAdapterV2.ts:727,
13632-13639`; all read).

## What the switch does by itself

The switch trial asked whether the switch alone, with a prompt that never names a workflow, makes
Claude Code orchestrate. Each arm ran three times, interleaved, on one fixture of six JavaScript
files with one planted bug each; "Review" is the same review prompt in every arm
([how it was measured](#the-switch-trial)).

| Arm | Where | Switch or setting | Prompt | Workflows started, of 3 | Median cost per run, as Claude Code reported it |
|---|---|---|---|---|---|
| A | T3 Code | Switch on | Review | 3 (20, 39 and 21 agents) | $0.1174 |
| B | T3 Code | Switch off | Review | 0 | $0.0072 |
| C | `claude -p` | `--settings {"ultracode":true}` | Review | 2 (17 and 6 agents) | $0.0263 |
| D | `claude -p` | None | Review | 0 | $0.0066 |
| E | T3 Code | Switch off | "ultracode: " and Review | 0 | $0.0075 |
| F | `claude -p` | None | "ultracode: " and Review | 0 | $0.0068 |

The switch and the setting each have an effect, by the same mechanism: Claude Code's own
`ultracode` setting, which T3 Code passes through: of the 18 flags on the `claude` command line
(one given twice), only `--settings` and the session id differ with the switch on and off, an off
thread sending `ultracode:false`. In the one setting-on `claude -p` run that started none (C-2),
the agent wrote that it worked "directly rather than through a workflow, since the scope is six
short files". These are counts, n=3 per arm on one fixture, not a rate; the workflow agents'
effort was not recorded. T3 Code and `claude -p` are not shown to behave alike: the arms differ in
permission mode (Bash was refused in all 9 `claude -p` runs, 14 denials, and in no T3 Code run),
tool set, thinking flags, appended prompt and how the program is driven.

The word "ultracode" at the start of a prompt started no workflow: 0 of 3 through T3 Code, where
the switch was off and `ultracode:false` was also sent, and 0 of 3 with `claude -p`; an
interactive terminal was not tried. The installed program's Workflow tool says "ONLY call this
tool when the user has explicitly opted into multi-agent orchestration" and lists the keyword as
one form of opt-in (read). T3 Code sends a person's messages with no origin stamp, and Claude
Code's documentation says the keyword does not count for unstamped SDK messages (read); why it
started none in these runs is [not established](#not-established). T3 Code's appended words
"Workflow only when asked." are sent whenever its own MCP server is attached, which is the
default, whatever the switch says (read:
`t3code/packages/provider-core/src/server/orchestrationInstructions.ts:14-15`); the agent still ran
a workflow in 3 of 3 switch-on runs, and whether those words lower how often one starts cannot be
told, as no T3 Code run had the switch on without them.

The 16.4 is the ratio of the two arms' median costs ($0.11740 against $0.00715, n=3 each); the
nine pairings of one switch-on with one switch-off run give 9.9 to 16.5. Taken the same way, input
tokens of all agents rose 11.2 times (9.1 to 16.0) and output tokens 11.4 times (7.6 to 16.4).
All 18 runs named all six planted bugs, as judged by the trial's agent, so the cost is not shown
to buy a better answer on this fixture, nor shown to be waste in general; further findings, as in
the picture, were counted and not judged.

![A T3 Code thread with an ordinary review prompt, a workflow item reading Finished, and the review that followed.](merge-claude-code-parity/t3-workflow-plain-prompt.webp)

## Three things called workflows

T3 Code also has Workflows of its own, unrelated to Claude Code's Workflow tool: durable
TypeScript files its server runs, for automations written ahead of time, in Labs (its settings
group of beta features) and off by default (read, not run). A third mechanism, `delegate_task`,
lets an agent start one child thread on any provider, T3 Code's word for an agent program it
drives, such as Claude Code or Codex (run, n=1).

| | Claude Code's Workflow tool as T3 Code runs it | T3 Code's own Workflows | The child thread an agent delegates to |
|---|---|---|---|
| Who writes it | The agent, during its turn (run, n=1) | A person or an agent, as a TypeScript file in the `workflows` folder of T3 Code's home (read) | The agent calls `delegate_task` with the task's text (run, n=1, in 1 of 2 tries) |
| When | When a prompt asks (run, n=1), or when the agent chooses: with Ultracode on it did in 3 of 3 runs (switch trial) | On a schedule, a webhook, a new issue or pull request, or from the command line, an agent or the app (read) | When the parent agent decides (run, n=1) |
| Where it runs | Inside the thread's `claude` process (run, n=1) | In T3 Code's server, in its own Node process, with no sandbox and an SQLite journal (read) | In a T3 Code thread of its own, optionally in another worktree (a git checkout of its own) or on a linked machine (read) |
| What it can start | Claude agents in phases, in parallel (run: 2 to 39 agents a run) | Code steps and agent steps; each agent step is a T3 Code thread of its own, each optionally in its own worktree (read) | One child agent per call (run, n=1) |
| Whether it stops for a person | Not established in Supervised mode (no run) | Yes: `ask()` waits for an answer under "Needs you" (read) | Its approvals show in the child thread and are surfaced via the parent, and it never exceeds the parent's permission mode (read); run: the child was made in the parent's approval mode (n=1) |
| Whether it survives a server restart | No: the run is killed and the agent may relaunch it (run, n=1) | By design: completed steps are checkpointed, a live agent step is meant to continue, and a run advances only while its server is online (read; no workflow step was run across a restart) | As any T3 Code thread; not tried for a child |
| Which providers | Claude Code only (read) | Any provider for an agent step (read) | Any: a Codex child of a Claude parent (run, n=1) |
| How it is shown | A thread item, a side panel of phases and agents, a child thread per agent (run, n=1) | The Workflows page with Needs you, Running and All, and each agent step's thread (read) | A lineage on both threads; the child's end wakes the parent (run, n=1) |
| What must be switched on | Nothing for the tool, which is offered with the switch off too (run, n=1); with a prompt that names no workflow, one started in 3 of 3 runs with the switch on and 0 of 3 with it off (run, one fixture; counts, not a rate) | The Labs setting `workflowsEnabled`, off by default (`t3code/packages/contracts/src/settings.ts:1557-1558`, read) | Nothing: T3 Code's own MCP server, attached by default, offers it (read) |

No T3 Code Workflow was run here: they are a Labs feature nine days old at the commit read, whose
behaviour may change quickly, and how well a model writes a workflow file is unknown. Whether
Ultracode on a Claude agent step inside a T3 Code Workflow starts Claude Code's Workflow tool is
untested. Each T3 Code Workflow agent step and each delegated child is a T3 Code thread of its own.
T3 Code ran 1, 3 and 6 Claude Code threads at once, each in a `claude` process of its own; over its
life each process used 3.45 / 4.38 / 5.03 CPU s and reached 242 / 256 / 296 MB sampled peak
resident memory (min / median / max over all 30 processes; a peak can fall between sampler
rounds), with no growth from 1 to 6 threads. That is the cost of holding an agent nearly silent
for two minutes, not of an agent doing model work, with the person's own Claude Code configuration
loaded and no control outside T3 Code (1, 3 and 6 live threads, n=3 runs each, one loaded macOS
machine; [agent sessions](merge-agent-sessions.md#the-concurrency-trial-1-to-6-threads)).
No server-wide cap on the count of agent steps and no token budget was found, and how many working
agent turns at once a server tolerates is unmeasured; on Linux with a systemd user manager all
agents share one slice with memory and CPU limits, and on macOS none applies (read:
`t3code/apps/server/src/process/agentScope.ts:30, 44-48, 104`).

The Symphony uses the word for a fourth thing: the stages a task passes through, set under
`[workflow]` in `symphony.toml` and read by `crates/tasks/src/workflow.rs`
([the steps work passes through](permissions-and-pipelines.md#the-steps-work-passes-through)).
[The feature map](merge-feature-map.md), which owns the counts of features and links, files T3
Code's workflow files and that definition as both, differently: they disagree on where a
definition lives and on how a person approves a step.

## Feature by feature

The rows keep the features a person or the Symphony's agents use from a comparison of 110
features, grouped as the reference list groups them; 30 of those 110 are not established inside
T3 Code
([the reference list](#the-reference-list-and-the-readings)). The state is one of: *works as in
the terminal*, *works, shown differently*, *runs but is not shown*, *replaced by T3 Code's own*,
*absent*, *not established*. CF is the features trial, NW the native workflow trial, and the switch
trial is named in full.

### Commands and skills

A skill is a packaged set of instructions an agent loads by name, typed as `/name`.

| Feature | State | How it shows or what is lost | Evidence |
|---|---|---|---|
| The project's skills | *works, shown differently* | Typed `/hello-skill` ran it; the bubble shows only the typed text, and nothing marks that a skill ran | CF step 3b (run, n=1) |
| The project's commands | *works as in the terminal* | Typed `/hello-cmd` ran it | CF step 3b (run, n=1) |
| The `/` menu | *works, shown differently* | Built from Claude Code's commands, sent as plain text; terminal-only commands are still offered | CF steps 2 and 3j (run, n=1) |
| Built-in commands with arguments | *replaced by T3 Code's own* | Typed `/model` printed text; T3 Code's own pickers replace Claude Code's; the argument forms were not run | CF step 3j (run, n=1) |
| Terminal-only built-ins (`/login` and the like) | *absent* | Signing in is done on the machine, outside T3 Code; the SDK offers none of them | `t3code/apps/server/src/provider/Drivers/ClaudeHome.ts:185` (read) |

### Agents and orchestration

| Feature | State | How it shows or what is lost | Evidence |
|---|---|---|---|
| Sub-agents (the Agent tool, custom agents) | *works, shown differently* | A card and a side panel with prompt, reply, model and duration; read only, so a sub-agent cannot be sent a message | CF step 3c (run, n=1) |
| The Workflow tool | *works, shown differently* | A thread item, a side panel and a child thread per agent | NW step 3 (run, n=1) |
| The Ultracode switch | *works, shown differently* | A footer button on 8 of 14 models in this build's list; started a workflow in 3 of 3 runs with a plain prompt | NW step 1 (run, n=1); switch trial (run, n=3 per arm) |
| The keyword "ultracode" in a prompt | *not established* | Started no workflow in T3 Code or in `claude -p`; why is not known | Switch trial arms E and F (run, n=3 each) |
| Pausing, stopping or restarting one agent, saving a script (Claude Code's `/workflows` view) | *absent* | T3 Code's side panel shows the run, and its two stops end the whole run; nothing finer | NW step 6; switch trial stop runs (run, n=1 and n=2); `ClaudeAdapterV2.ts:8507` (read) |
| Messages between sessions (Claude Code's messaging socket, through which another program can send a running session a message) | *runs but is not shown* | A message from the Symphony's board of tasks reached the session and the agent replied; the thread showed only "Background activity updated" | Complement trial (run, one run) |
| Claude Code's background sessions (`claude --bg`, attach) | *replaced by T3 Code's own* | T3 Code's threads, background runs and delegated children instead; the SDK offers none | Reference; `t3code/docs/user/subagents.md` (read) |
| A workflow waiting out a usage limit | *absent* | Affected agents fail instead of waiting; the SDK offers none | Reference (read) |

### Background work and scheduling

| Feature | State | How it shows or what is lost | Evidence |
|---|---|---|---|
| Background Bash commands | *works, shown differently* | A "Running · … · Details · Stop" row; the finish starts a new run; one Stop interrupts all pending work, so one command cannot be stopped alone | CF step 3i (run, n=1 each at 40 s and 170 s) |
| The Monitor tool | *works, shown differently* | Tracked in T3 Code's background-work list; its events wake the agent | `ClaudeAdapterV2.ts:6902-6926` (read) |
| Background work after the turn ends | *works, shown differently* | The process is kept past the idle release, up to 4 hours of silence | NW step 5b (run, n=1); `t3code/apps/server/src/orchestration-v2/ProviderSessionManager.ts:94-97` (read) |
| ScheduleWakeup | *works, shown differently* | A "Waiting · Scheduled wakeup" row and a sidebar timer; the wake ran; Claude Code rounded up to the next whole minute | CF step 3m (run, n=1 each at 149 s and 241 s) |
| Scheduled tasks | *replaced by T3 Code's own* | T3 Code's scheduled tasks on an interval, at fixed times, once or on a webhook | `t3code/packages/contracts/src/scheduledTask.ts:201-273` (read) |

### Permissions

| Feature | State | How it shows or what is lost | Evidence |
|---|---|---|---|
| Permission prompts | *works, shown differently* | A row with Decline, Approve and More; a sidebar badge; only outside Full access | CF step 3d (run, n=1) |
| Clarifying questions (AskUserQuestion) | *works, shown differently* | An "Input requested" card with options and free text | CF step 3e (run, n=1) |
| Permission modes | *works, shown differently* | T3 Code's four modes (Supervised, Auto-accept edits, Auto, Full access) map to Claude Code's | CF (run: Supervised and Full access); `ClaudeAdapterV2.ts:3889-3966` (read) |
| "Don't ask again" | *replaced by T3 Code's own* | "Always allow this session" is passed as a session-scoped rule and recorded by T3 Code; no rule file is written, and it did not carry over after the idle process was released and resumed (the next command was a different one, so a narrow session rule fits too) | CF step 3h (run, n=1) |
| Allow rules in the project's settings | *not established* | In Supervised all 20 board calls met an approval, 11 of them single commands the rule matches; in the same folder, which Claude Code had not been told to trust, a terminal `claude -p` printed that it ignored the 6 allow entries; trusting the folder was not tried | Complement trial (run) |
| Plan mode and its approval | *replaced by T3 Code's own* | T3 Code has a plan interaction mode, which its server passes to Claude Code as plan mode and which its mobile client and its scheduled tasks carry; the web composer showed no control for it; T3 Code refuses `ExitPlanMode` and keeps the plan as a card with Copy, Download and Save; approval is a typed message | CF step 3g (run, n=1); `ClaudeAdapterV2.ts:3893, 13752-13768`, `t3code/apps/mobile/src/features/threads/ThreadRouteScreen.tsx:652`, `t3code/packages/contracts/src/scheduledTask.ts:260` (read) |

### Configuration and hooks

Hooks are commands Claude Code runs on an event, such as a tool call.

| Feature | State | How it shows or what is lost | Evidence |
|---|---|---|---|
| Settings files and their sources | *works as in the terminal* | The project's skills, commands, agents, `.mcp.json` and hooks all loaded | CF steps 1 and 3a to 3d (run, n=1) |
| Changing settings in a session | *works, shown differently* | Effort, fast mode and Ultracode change live; a thinking change needs a new process, which T3 Code refuses while background work runs | `ClaudeAdapterV2.ts:2453-2461, 14463-14473` (read) |
| The system prompt | *works, shown differently* | Claude Code's own prompt with T3 Code's text appended, which gives Claude instructions meant to steer its behaviour, but no run measured their effect | `ClaudeAdapterV2.ts:2781-2799` (read); sessions trial (run, n=1) |
| Hooks in settings files | *runs but is not shown* | SessionStart and PreToolUse ran; SessionStart events reached T3 Code and were not drawn in the thread or its details panel; no PreToolUse event is sent over the SDK | CF step 3a (run, one view) |
| The `/hooks` view | *absent* | No view of the hooks anywhere; the SDK offers none | Reference (read) |

### MCP and plugins

| Feature | State | How it shows or what is lost | Evidence |
|---|---|---|---|
| The project's MCP servers | *works, shown differently* | Connected with no trust prompt, as in `claude -p`; calls are rows; approval in Supervised | CF step 3d (run, n=1) |
| Managing MCP servers (`/mcp`) | *replaced by T3 Code's own* | `/mcp` gives counts only; T3 Code's own server set is changed by asking an agent; a person's own servers cannot be reconnected or switched off from T3 Code | CF step 3j (run, n=1); `t3code/apps/server/src/mcp/toolkits/environment/tools.ts:137-149` (read) |
| Installed plugins | *works, shown differently* | 6 loaded in T3 Code against 7 in `claude -p` (counts only; the runs differ in mode); a plugin pane that asks for focus fails the turn | CF step 1 (run, n=1); `ClaudeAdapterV2.ts:6166-6179` (read) |
| Installing or switching off plugins | *absent* | No control to install, update or turn off a plugin; plugins reach Claude Code only through the `--plugin-dir` launch argument | A search of `t3code/apps/web/src` for "plugin" finds only editor code and the palette's "Restart agent session" (`t3code/apps/web/src/components/CommandPalette.tsx:1651`); `ClaudeAdapterV2.ts:2671-2674` (read) |

### Memory, context and sessions

A worktree thread is a T3 Code thread that runs in a git checkout of its own.

| Feature | State | How it shows or what is lost | Evidence |
|---|---|---|---|
| The project's `CLAUDE.md` | *not established* | Not testable here: the fixture lay in the trial session's scratch folder, where Claude Code refuses a `CLAUDE.md`, in direct runs too, so the set-up and not T3 Code kept it from loading | CF step 3a (run) |
| The `/memory` editor | *absent* | "isn't available in this environment"; the SDK offers no editor | CF step 3j (run, n=1) |
| Compaction | *not established* | Typed `/compact` reached Claude Code and answered "Not enough messages to compact" (run); read, not run: T3 Code routes a typed `/compact` to the adapter's compaction, which for Claude sends `/compact`, and for Claude alone adds an "Auto-compact after" threshold and the compaction of an idle thread over 200,000 tokens, by default a Compact chip once the prompt cache has expired and in a beta mode `/compact` sent shortly before | CF step 3j (run, n=1); `t3code/apps/server/src/orchestration-v2/RunExecutionService.ts:2324-2345`, `ClaudeAdapterV2.ts:15883-15887`, `t3code/apps/server/src/orchestration-v2/IdleCompaction.ts`, `t3code/packages/contracts/src/settings.ts:862-888`, `t3code/docs/user/providers-claude.md:20-27` (read) |
| `/context` | *works, shown differently* | The context table comes back as an assistant message | CF step 3j (run, n=1) |
| Resume | *works as in the terminal* | After a server kill and restart the next run resumed the same session with its context | CF step 3l (run, n=1) |
| The session picker | *replaced by T3 Code's own* | T3 Code's thread list; from its Welcome page T3 Code imports a project's Claude Code conversations of the last 30 days, at most 100 a pass, and continues them; there is no import of one chosen session | `t3code/docs/user/welcome-page.md:25-38`, `t3code/apps/server/src/project/AgentSessionImporter.ts:243-270` (read); complement trial (run, n=1) |
| Rewind | *works, shown differently* | "Edit from here" rewinds the chat; files come back only on worktree threads; typed `/rewind` is refused | CF steps 3j and 3k (run, n=1) |
| Queueing and interrupting | *replaced by T3 Code's own* | Steer by default, queue, edit or send a queued message; Stop, then Force stop | `t3code/apps/web/src/components/chat/ComposerPrimaryActions.tsx:243` (read) |
| `/export` | *absent* | No transcript file; one message can be copied | `t3code/docs/user/thread-migration.md` (read) |

### Model, tools and interface

| Feature | State | How it shows or what is lost | Evidence |
|---|---|---|---|
| Model and effort | *works, shown differently* | A picker of 14 Claude models and efforts Low to Max | NW step 1 (run, n=1) |
| Built-in file, shell and search tools | *works, shown differently* | Bash as a command row with its output; edits as file changes with a diff | CF step 3a (run, n=1) |
| The todo list | *not established* | No todo tool was offered, in T3 Code or in `claude -p`; whether the build or a setting is the cause is not established | CF step 3f (run) |
| Images in prompts | *works, shown differently* | Dragged, pasted or picked; drawn above the message | CF step 3n (run, n=1) |
| Notifications Claude starts (PushNotification) | *replaced by T3 Code's own* | Not among the T3 Code session's tools; T3 Code sends its own notifications | CF step 1 (run, n=1) |
| Shell mode (`!`) | *absent* | A command and its output cannot go into the conversation in one step; the SDK offers no equivalent | `t3code/apps/web/src/composer-logic.ts:262-298` (read) |

### Remote, review and cost

| Feature | State | How it shows or what is lost | Evidence |
|---|---|---|---|
| Remote Control | *replaced by T3 Code's own* | T3 Code's own phone and web apps instead | `t3code/docs/user/remote-access.md` (read) |
| A pause at a usage limit | *not established* | A notice says the turn is paused until the limit resets; read, not run, the thread is then marked Limited and a person resumes it, has it resume at the reset or snoozes it until then, and a setting off by default (`autoResumeLimitedThreads`) resumes it by itself; no run reached a limit | `ClaudeAdapterV2.ts:5694-5714`, `t3code/docs/user/thread-sidebar.md:75`, `t3code/apps/server/src/orchestration-v2/UsageLimitRecoveryWorker.ts:111-118`, `t3code/packages/contracts/src/settings.ts:1534` (read) |
| Worktrees | *replaced by T3 Code's own* | T3 Code's "New worktree" thread ran; Claude Code's own worktree tool was only listed | CF step 3k (run, n=1) |
| Usage and cost (`/usage`, `/cost`) | *works, shown differently* | Typed `/cost` ran as `/usage`; T3 Code's Usage page shows cost, tokens and limits; per-agent workflow tokens were not in the three workflow views opened | CF step 3j (run, n=1); NW step 3 (run, n=1) |

## What is missing, most consequential first

The cause says who could close the gap: *the SDK* when no program driving Claude Code through the
Agent SDK could have it, so T3 Code cannot add it alone (from the reference list); *T3 Code's
choice* when T3 Code refuses it or puts its own in its place; *not built* when T3 Code could add
it; *not established* when the evidence does not say.

| What a person loses | Cause | Evidence |
|---|---|---|
| Steering a workflow: only the whole run stops; no pause, no stop or restart of one agent | The SDK documents no call for pause or per-agent control | NW step 6 and the switch trial's stop runs (run, n=1 and n=2); `ClaudeAdapterV2.ts:8507` (read) |
| Saving a workflow's script and resuming a stopped run from T3 Code | Not built | `resumeFromRunId` is nowhere in T3 Code's code (read) |
| A running workflow across a server restart: the run is killed and may start again from zero | Not established; the run lives inside the `claude` process, which ended with the server | NW step 7 (run, n=1) |
| "Don't ask again" that builds an allow list; a rules editor | T3 Code's choice | CF step 3h (run, n=1) |
| In the web client, asking for a plan and approving or rejecting it with one control; T3 Code's plan interaction mode exists in its server and mobile client, and whether the mobile client offers a control was not checked | T3 Code's choice | CF step 3g (run, n=1); `ClaudeAdapterV2.ts:3893, 13752-13768` (read) |
| Undoing file edits on a thread that runs in the project folder itself | T3 Code's choice | CF step 3k (run, n=1) |
| Seeing hook output and finding a misbehaving hook | Not built for SessionStart events; the SDK sends no PreToolUse event | CF step 3a (run, one view) |
| Stopping one background command alone | Not built | CF step 3i (run, n=1); `t3code/apps/web/src/components/chat/useThreadLifecycle.tsx:438-470` (read) |
| Reconnecting or switching off a person's own MCP servers | The SDK, for the `/mcp` screen; not built, for a page | CF step 3j (run, n=1) |
| Plugin panes that ask for focus, and installing or switching off plugins | T3 Code's choice for the failing turn; not built for the rest | CF step 1 (run, n=1); `ClaudeAdapterV2.ts:6166-6179, 11953-11973` (read) |
| Editing memory from the session (`/memory`) | The SDK | CF step 3j (run, n=1) |
| A `/` menu that leaves out terminal-only commands | Not built | CF steps 2 and 3j (run, n=1) |
| Changing thinking while background work runs | T3 Code's choice | `ClaudeAdapterV2.ts:14463-14473` (read) |
| Running a command and adding its output in one step (`!`) | The SDK, and not built | `t3code/apps/web/src/composer-logic.ts:262-298` (read) |
| A transcript file of the conversation | Not built | `t3code/docs/user/thread-migration.md` (read) |
| Possibly: a workflow agent's approval or question reaching a person in Supervised mode | Not established | No run tried it; the docs and the adapter disagree ([step by step](#a-workflow-run-in-t3-code-step-by-step)) |
| Possibly: workflow tokens on T3 Code's Usage page | Not established | Per-agent tokens were not in the three views opened; the Usage page was not opened (NW) |

### What T3 Code adds that the terminal lacks

- **The run drawn as a page**: a thread item, a side panel and a child thread per agent (run, n=1).
- **A pinned process and an automatic resume**: the process stays alive while background work is
  pending, and after a restart T3 Code resumes the session and says what was cancelled (run, n=1).
- **Its own Workflows** with triggers and questions to a person (read; Labs, off by default),
  **delegation** to any provider (run, n=1) and **scheduled tasks** (read).
- **Phone, desktop and web clients**, with notifications for completion, approval and input (read).
- **Rewind across repositories on worktree threads, and a diff per turn** (run, n=1;
  [diffs and git](merge-code-changes.md)); **import of terminal conversations** of the last 30 days
  (read; run once in the complement trial).
- **Steer and queue** ([threads and chat](merge-threads-and-chat.md)), and **the Usage page**, with
  cost, tokens and limits (read).

## Beside the Symphony

The Symphony, this repository, is a board of tasks whose coding agents it starts as Claude Code or
Codex sessions, or as sessions of Pi, another coding agent program, where a project switches Pi on
(`crates/tasks/src/launch/defaults.rs:46-51`). For Claude models a Pi agent uses pi-claude-bridge,
a package installed into Pi that runs each turn through Claude Code on the sign-in already on the
machine (`docs/operations/PI.md:47-51`). The Symphony starts Claude Code as the interactive program in a
terminal of its own that outlives the Symphony's server (`--outlive-parent`,
`crates/tasks/src/launch/mod.rs:780`), with `--permission-mode auto`
(`crates/tasks/src/launch/mod.rs:96`, used at :902) and no `--settings`.
Ultracode is therefore on only if the person or their own Claude Code settings turn it on, and
nothing in the Symphony's code names Ultracode or the Workflow tool (read): the workflow losses
above touch its agents only where a person's settings turn Ultracode on or a prompt asks for a
workflow. Its board relies on these features of Claude Code; the complement trial is in
[agent sessions](merge-agent-sessions.md#the-complement-trial).

| Feature | What it does for the board | In the agent's terminal today | Inside a T3 Code thread | Basis |
|---|---|---|---|---|
| The tasks-beat hook | Makes each tool call a heartbeat, the board's sign that an agent is alive, and carries the session's tokens (`crates/symphony/src/hook/tasks_beat.rs`) | Runs as `symphony init` installs it (`crates/symphony/src/init.rs:129-138`) | The project's installed Symphony hooks ran on all 32 tool calls, each Bash call running 2 / 3 / 3 of them (min / median / max, n=26); on a heavily loaded machine with the trial's logging wrapper the tasks-beat hook timed out once in each of 3 of the 5 T3 Code turns that ran tools, losing one heartbeat each and never the tool call; the next beat carries the tokens gained since the last (`crates/symphony/src/hook/tasks_beat.rs:13-14`) | Complement trial (run, two sessions); read |
| The memory-guard hook | Refuses writes to Claude Code's per-project memory folder (`crates/symphony/src/hook/memory_guard.rs:1-19`) | Runs before writes and Bash calls (`crates/symphony/src/init.rs:143-153`) | Ran as installed, before Bash and write calls, not before reads; a refusal inside T3 Code was not tested | Complement trial (run); read |
| The nine skills | Give each role its procedure, from `/work` to `/review-task` (`crates/symphony/shipped/skills/`) | The Symphony types `/work SLUG HANDLE` into the agent's terminal | Expanded natively: `/tasks` typed in the composer and `$review-task …` sent by T3 Code's command line | Complement trial (run, one run each) |
| The six allow rules | Let `just tasks`, `just agent-send`, `just symphony-status`, `just symphony-reply`, `just symphony-ask` and `just land` run with no prompt (`crates/symphony/src/init.rs:174-181`) | Written into the project's Claude Code settings by `symphony init` | In Supervised all 20 board calls met an approval, 11 of them single commands the rule matches; T3 Code showed no warning that Claude Code did not trust the folder, while a terminal `claude -p` in the same folder printed that it ignored the 6 allow entries (n=1); in Full access, the default, T3 Code's documents say commands and edits run with no approval prompt, though Claude Code's own settings can still require one (`t3code/docs/user/permission-modes.md`); board work in Full access was not tried | Complement trial (run); read |
| The native callback | Delivers a board message into the session through Claude Code's messaging socket (`crates/tasks/src/store/callbacks.rs:2096-2112`) | Delivered while the terminal lives | Delivered while T3 Code kept the process alive, and the agent replied; after the idle release (about 2 minutes, one observation) the board found the session's listener gone, retired the callback and kept later messages in its inbox; delivery then needed `t3 thread send` by hand, which resumed the same session | Complement trial (run, one run) |
| `--resume` for restore | Restarts a lost agent in its recorded conversation (`crates/tasks/src/launch/restore.rs:303-318`) | Restore opens a new terminal with `claude --resume` | T3 Code resumes the same session on its own after an idle release or a restart (CF step 3l); the board's restore opens a terminal, not a thread | CF (run, n=1); read |
| Transcript files for tokens | The heartbeat counts tokens from the session's transcript, and a workflow agent's from its run's folder (`crates/tasks/src/usage/transcript.rs:320-328`) | Read at each beat | Claude Code writes its transcripts as in a terminal, and T3 Code reads the workflow agents' ones too; whether workflow agents' hook events reach the board from a T3 Code thread is not established | Read |
| Sub-agents | The preferred staffing (RULES.md `workflow/claude-first-agents`), seen by the board only through hook beats: under a board name (a handle) of their own once they take one, else under their session's (`crates/tasks/src/store/sessions.rs:376-380`) | Native | A card and a side panel, read only (CF step 3c); whether a sub-agent's approval reaches a person is open ([step by step](#a-workflow-run-in-t3-code-step-by-step)) | CF (run, n=1); read |
| The Workflow tool under an orchestrator, the board's agent that staffs tasks | A workflow's agents beat for the handle of the session that started it, keeping it live, and their tokens count on that handle (`crates/tasks/src/store/sessions.rs:376-380`); the Symphony's code names neither Ultracode nor the Workflow tool | Native in the pane, with its own view; the tool is offered, and Ultracode is off unless the person's settings turn it on | Runs natively; only a whole run stops; a server restart kills it | NW (run, n=1); read |

T3 Code passes the SDK no `settingSources`, the option that names which settings files to load, so
every source loads (read); as every complement-trial turn ran with the real home folder, the
person's own Claude Code settings, allow rules, plugins and hooks loaded beside the project's
(inferred from that set-up and the code; user-level hooks were not shown running).

The Symphony's notice of a waiting approval, its pane view and its reap (the closing of idle
terminals) cover only agents the board launched in terminals; sub-agents and `claude -p` runs are
seen only through hook beats. Its seam for another host, execution attempts (the board's record of
each time a task's agent ran on an execution provider, its own terminals being the first), is
unfinished and
installs no provider but the terminal (`docs/engineering/EXECUTION_ATTEMPTS.md:9-10, 247-257`); no
seam for approvals, questions or transcripts was found (all read, not run).

If T3 Code hosts the Symphony's agents, what it drops or weakens of Claude Code is what they lose;
if they stay in terminals, nothing here changes for them. Four facts weigh most for
[which program hosts the agents](merge-agent-sessions.md#the-choice):

1. Restarting T3 Code's server kills a running workflow (run, n=1); the Symphony's agents outlive
   the Symphony's server (read).
2. In T3 Code's Supervised mode, which asks before commands and file changes, all 20 board
   commands met an approval, 11 of them single commands the project's allow rules (settings entries
   that let a matching command run with no prompt) cover; why is not established. In Full access,
   the default, T3 Code's documents say it asks no approval, though Claude Code's own settings can
   still require one; board work in Full access was not tried (complement trial, run; read).
3. A board message stops reaching the agent once T3 Code ends its idle `claude` process, about two
   minutes after a turn, until passed on by hand (complement trial, one run).
4. T3 Code lets a person see a session's tool calls and answer its approvals and questions; the
   board's pages show no tool call and offer no way to answer a session's permission prompts or
   its AskUserQuestion questions (read).

Two consequences follow, from the first and fourth facts: a release that restarts T3 Code's
server kills a running workflow (NW, n=1), while the Symphony's agents outlive its server (read);
and T3 Code would let a person see and answer what the board's pages cannot, at the cost of the
losses in [what is missing](#what-is-missing-most-consequential-first).

![A T3 Code thread in Supervised mode with an MCP tool call waiting for approval, offering Decline, Approve and More.](merge-claude-code-parity/t3-approval-supervised.webp)

## Codex inside T3 Code

The reference comparison was made for Claude Code alone. Codex, OpenAI's coding agent program, is
another harness, the program that gives a model its tools and its loop. How T3 Code runs Codex,
through `codex app-server`, with its resume after restarts, a switch of harness mid-thread and a
delegated Codex child, is in
[agent sessions](merge-agent-sessions.md#the-same-tasks-in-both-systems) (the sessions trial,
gpt-6-luna at low effort, each fact n=1); the picture below is that delegation, whose Codex child
refused, citing the message's "sent by another agent" marking: one refusal by a low-effort model,
not a rule. The person's own Claude Code and Codex configuration loaded in those runs as well, so
some of what they show may come from it.

![A Claude parent thread showing its delegated Codex child's result, a refusal to run build.sh, and the parent's reply.](merge-claude-code-parity/t3-delegate-parent.webp)

Codex's own sub-agents are shown like Claude Code's (read: `t3code/docs/user/subagents.md`). The
rest of Codex's own features inside T3 Code was not examined. Whether T3 Code works with pi and
oh-my-pi, two other coding agent programs, and what the Agent Client Protocol, an open protocol by
which a client drives an agent program, could carry, is
[harnesses as the seam](../../engineering/analysis/merge-harness-seam.md).

## What Paperclip adds to this comparison

The Paperclip trial ran the Claude harness against a loopback model stub through two execution
paths. It measured turns, usage reporting and completion. It did not invoke a Claude Code native
workflow or check whether the workflow’s progress, approvals and result reach its client.
The native-workflow observations on this page therefore remain specific to T3 Code and the
Symphony’s terminal. [Paperclip ACP trial](paperclip-evaluation.md#paperclip-cost-default).

## How it was measured

The document rests on three trials it owns, run in T3 Code (the native workflow, features and
switch trials, below); on three of [agent sessions](merge-agent-sessions.md#how-it-was-measured)
(the complement trial ran the Symphony's agents in T3 Code, the sessions trial each system's agent
sessions, the concurrency trial several threads at once); on the code read; and on a reference list
of 123 features of Claude Code, mostly from its documentation.

T3 Code's code was read at `ec128fa4f9`, with Claude Code 2.1.333 and the Agent SDK 0.3.321;
versions move weekly on both sides. The Symphony's code and documents were read at `b28ecf796` and
checked again at `b67d872b2`, 100 commits later: every line citation of the repository is numbered
at `b67d872b2`, and each statement about the Symphony holds there. The trials ran against
`b28ecf796` or the installed release, as each says, and their figures were not taken again. They ran
on 2026-12-01 on one macOS machine under heavy load (a load average of about 115 to 230 in this
document's three trials; one-minute load means of 84 and 153, peaks 183 and 343, in the sessions
trial it borrows), and every time below is wall clock, loaded machine; the load's effect on the
times and on the hook time-outs was not measured. Each trial ran a T3 Code server on its own port,
with a data folder of its own (T3 Code's `--base-dir`), under the real home folder of the account:
the Claude Code and Codex programs found there were signed in under the machine's own sign-ins, and
the person's own Claude Code and Codex set-up (user-level settings, allow rules, plugins, hooks,
skills, slash commands and MCP servers) loaded beside the fixture's, so the plugin, tool and MCP
counts below include it. Usage access (T3 Code's permission to read each agent's local history for
its Usage page, `t3code/docs/user/usage.md:12`) was denied, text generation was on Claude Haiku 5.5,
one paired headless browser ran in a dark scheme at 1440x900, Claude Haiku 5.5 ran with the main
agent at effort low, and every step was in Full access unless it says Supervised. Other models and
efforts are not established.

### The native workflow trial

**Question.** Does Claude Code's own Workflow tool run inside a T3 Code thread with Ultracode on,
what does T3 Code show of it, and what happens when the turn ends, when a person stops it, past
the idle limit and when the server restarts?

**Set-up.** Port 47370. The fixture was a git repository of three files (`README.md`, `calc.py`,
`notes.txt`) in one commit. The control ran `claude -p` with `--settings '{"ultracode":true}'
--permission-mode default --allowedTools Workflow`. Every prompt but the off thread's began
"ultracode." and named the Workflow tool: step 3 asked for two phases, Greet (two agents
returning ALPHA and BRAVO) and Join (one agent joining them); step 5a asked each of two agents to
run `sleep 200`; steps 5b, 6 and 7 asked them to run a loop of 200 one-second sleeps and the main
agent to end its turn at once. The off thread asked "Reply with only the word: ready".

| Step | What was done | What happened | What T3 Code showed |
|---|---|---|---|
| 1 | Each of the 14 Claude models in the picker | The Ultracode switch is offered on 8: Opus 5.5, Sonnet 5.5, Fable 5.2, Haiku 5.5, Fable 5.1, Fable 5, Opus 5 and Opus 4.8; not on Opus 4.7, Opus 4.6, Opus 4.5, Sonnet 5, Sonnet 4.6 and Haiku 4.5; this build's manifest choice | A footer button and a workflow icon on the chip |
| 1b | Where the choice is kept | In the browser's draft before sending, then in the thread's and each run's model selection; not in a settings file | – |
| 2 | The first init message, off and on | Identical apart from ids: 119 tools, among them Workflow, Task, SendMessage, TaskStop, Monitor and ScheduleWakeup; 82 are T3 Code's own `mcp__t3-code__` tools; permission mode bypassPermissions | – |
| 2b | The `claude` arguments, off and on | The same apart from `--settings` (off `{"showThinkingSummaries":true}`, on `{"ultracode":true,"showThinkingSummaries":true}`) and the session id | – |
| 3 | The Greet and Join workflow | Workflow called once; one `task_started`, four `task_progress` with `workflow_progress`, one completed `task_notification`; 3 agents; the answer ALPHA-BRAVO | The launch reply, a workflow item "Finished", the side panel, each agent's child thread |
| 3b | The turn rows | Run 2 is Claude Code's wake turn, recorded 0.25 s after the notification (this step only) | – |
| 4 | The control, `claude -p` | The same task messages, answer and wake turn; its notification carries `workflow_progress`, T3 Code's logged one does not (cause not found); 34 tools against 119, a difference not put down to T3 Code as the modes differed; the agents used 48,359 tokens against 115,547 in T3 Code, a ratio of 2.39 from setups that differed in permission mode, tools, skills, plugins, MCP servers and the wording of the prompts the main agent wrote for its workflow agents | – |
| 5a | `sleep 200` in two agents | Both agents reported that the Bash tool refused a foreground sleep (seen only through their reports); the wake turn was recorded 1.22 s after the notification | "Finished" and an answer explaining the refusal |
| 5b | The loop in two agents | The launch turn ended; the idle release was deferred at 2 and 4 minutes; the same process lived through the 328 s run; the wake turn was recorded 0.90 s after the notification | "Waiting · … · Details · Stop", "Lineage · 1 running" |
| 6 | One press of the row's Stop while the thread waited | Only `query.close`; the process, its watchdog and the loop shells gone at the next process list, 17 s after the click (11 s after `query.close`); workflow and agents cancelled | "Stopping…", then "Stopped 1m 07s" |
| 7 | SIGTERM to the server while the workflow waited, then a restart | `claude` and the loops gone within 9 s; the session resumed by T3 Code; the agent told the work was cancelled; relaunched with `resumeFromRunId`; both agents returned OK; the wake turn recorded 0.12 s after the notification | "Reconnecting", then "T3 Code restarted and stopped background work" and a new item "Finished" |

**Not done.** The control ran in the default permission mode with only the Workflow tool allowed,
as a bypass of permissions was refused. Step 5 could not run `sleep 200` and used the loop. The
lineage icon was not clicked here (the switch trial did). No question was asked after the stop
to see whether the agent knew of it. No mid-run picture of step 3 was taken. The process sampler
meant for 10 s rounds ran at 22 to 45 s. Ultracode was never separated from the prompt. The
composer's turn stop button was not tried during a launch turn.

**Turns and cost.** About $0.085 ($0.0849), a lower bound that includes the control, over 13
main-agent results with model turns (20 turns in all, the control's 2 results among them), 8
`claude` processes and 16 workflow agents.

**Limits.**

- Every observation is n=1 on Claude Haiku 5.5 at effort low; each behaviour was seen once.
- The prompts named the Workflow tool and began "ultracode.", and the tool is present with the
  switch off too, so this trial gives no figure for what the switch does by itself.
- The result turn is Claude Code's own wake turn; T3 Code records it 0.12 to 1.22 s after the
  notification (0.25 s in step 3 only).
- Only the row's Stop was pressed; whether the agent learns of a stop was not tested.
- After the restart the relaunch followed the hint in Claude Code's own Workflow launch result; no
  agent had finished, so replaying finished agents was not exercised.
- The 2.39 token ratio is one run each from setups that differed in several ways; its cause is not
  established.
- Tokens were looked for in three views only (thread item, side panel, agent thread); the Usage
  page was not opened.
- The foreground-sleep refusal rests on the agents' own words, with no control outside T3 Code.
- The 8 of 14 list is this build's manifest choice, not Claude Code's.
- The sampler ran at 22 to 45 s rounds.

The trial's record is its `result.json` and `notes.md`.

### The features trial

**Question.** Which of the things a person uses in Claude Code's terminal still work when T3 Code
runs it, and how does T3 Code show each? Workflows and Ultracode were left to the other trials.

**Set-up.** Port 47380, three servers in turn; the first inherited the variables of the session
that ran the trial, so its one turn is not used. The fixture was a git repository holding a
`CLAUDE.md` with a marker, a skill `hello-skill` (answers PINEAPPLE), a command `hello-cmd`
(answers WALNUT), a sub-agent `echo-agent`, a SessionStart and a PreToolUse (Bash) hook each
writing `hooks.log`, and a `.mcp.json` naming a small server whose one tool `ping` returns "pong".
Every turn was typed in the web composer. A direct `claude -p` ran in the same fixture as a
control, in another permission mode. The prompts asked, one feature a turn, for the marker, the
skill, the command, the sub-agent, the ping tool, a question, a todo list, a plan, two files
(Supervised), background commands of 40 s and 170 s, eleven typed commands, a rewind, a recall
after a restart, wake-ups of 90 s and 200 s, and the colour of an attached image.

| Feature | Works inside T3 Code | How T3 Code shows it | What a person loses |
|---|---|---|---|
| `CLAUDE.md` | Not tested for the project: Claude Code refused it where it lay | Nothing; no list of loaded memory | `/memory` is not available |
| Hooks | Yes: SessionStart and PreToolUse ran | SessionStart events reached T3 Code and were not drawn; no PreToolUse event is sent over the SDK | Hook output and status, in the one view looked at |
| A skill typed as `/name` | Yes | A plain bubble and the answer | None seen |
| A command | Yes | A plain bubble and the answer | None seen |
| A sub-agent | Yes | A card and a side panel with prompt, reply and model | Not tested: a sub-agent's tool calls |
| The project's MCP server | Yes, with no prompt | An approval row in Supervised; nothing in Full access | `/mcp` gives counts only |
| AskUserQuestion | Yes | "Input requested" with options and free text | None seen |
| A todo list | Not tested: no todo tool was offered | – | – |
| Plan mode | Partly | A Plan card with Copy, Download and Save; `ExitPlanMode` refused by T3 Code; no plan control in the web composer, the picker or the mode menu | No approve, reject or keep-planning choice; approval is a typed message |
| Permission prompts | Yes | Decline, Approve and More, then "Always allow this session" | "Always" is a session-scoped rule; asked again after the idle release (different command) |
| A background shell and its wake | Yes, at 40 s and 170 s | A Running row with Details and Stop; a new run starts by itself | None seen |
| `/context`, `/cost` | Yes, as Claude Code's text | An assistant message | No interactive screens |
| `/compact`, `/model` | Answered as text; no compaction; no switch tried | An assistant message | No interactive pickers |
| `/memory`, `/help`, `/rewind` | No: "isn't available in this environment" | An assistant message | These terminal screens |
| `/agents` | No: its text says the wizard has been removed | An assistant message | – |
| `/mcp` | Partly: counts only | An assistant message | Server details and sign-in screens |
| `/clear` | Partly: T3 Code's own menu item worked; a typed `/clear` sent nothing in one try | "Your next message starts a fresh session" | The fresh-session mark was lost on a page reload |
| Rewind | Yes on worktree threads; chat only on the project folder | An "Edit from here" dialog | File restore on a thread in the project folder |
| Resume after a restart | Yes: same session, context kept | The thread continues | None seen |
| ScheduleWakeup | Yes: 90 s and 200 s became 149 s and 241 s | A Waiting row and a sidebar timer | None seen |
| An image | Yes | The image above the message | None seen |

**Not done.** `CLAUDE.md` loading; a todo list; choosing a skill from T3 Code's `$` menu; "always
allow" within one live process, and its scope; a sub-agent that makes tool calls; the thinking and
fast toggles; output styles; the Usage page; the "More composer controls" menu; a typed `/clear`
with Enter and the menu closed; a `/model` switch; `/compact` on a long thread; an SDK run outside
T3 Code.

**Turns and cost.** About 0.068 USD for 35 paid runs (0.0677 USD over 12 Claude sessions).

**Limits.**

- Every model step is n=1 on Claude Haiku 5.5 at effort low.
- "Always allow this session" is passed as a session-scoped rule and recorded by T3 Code; no
  settings file is written; it did not carry over after the idle process was released and resumed
  (n=1, and the command was different).
- Project `CLAUDE.md` loading was not tested; the trial's files do not show the user-level one
  loading.
- No plan control was found in the web composer, the picker or the mode menu; T3 Code has a plan
  interaction mode in its server, its mobile client and its scheduled tasks (read:
  `ClaudeAdapterV2.ts:3893`, `t3code/apps/mobile/src/features/threads/ThreadRouteScreen.tsx:652`).
- The built-in tool differences between T3 Code and `claude -p` cannot be put down to T3 Code, as
  the control ran in another mode; T3 Code's own 82 `mcp__t3-code__` tools are clearly its own
  (the count varies by run: the sessions trial saw 80).
- SessionStart events reach T3 Code and are not drawn, and PreToolUse events are not sent over the
  SDK; one view, the thread with turn 3a expanded and its details panel, was looked at.
- A typed `/clear` sent nothing in one try; `/compact` answered only "Not enough messages to
  compact"; `/model` printed text and no switch was tried.
- Not tested: the todo display, a sub-agent's tool calls, output styles, the thinking and fast
  toggles, and the `$` menu.
- Claude Code rounded the wake-up delays up to the next whole minute, n=1 each.

The trial's record is its `result.json` and `notes.md`.

### The switch trial

**Question.** Does the switch by itself make Claude Code orchestrate an ordinary task with its
Workflow tool, as the setting does in a terminal? Does the typed keyword? What does it cost, and
what does the lineage stop do?

**Set-up.** Port 47560, Full access. The fixture was a git repository of six JavaScript files of
44 to 55 lines, each with one planted bug, reset after every run. The T3 Code arms set the switch
in the picker and checked it before sending; the terminal arms ran `claude -p --model
claude-haiku-5-5 --effort low --permission-mode default --allowedTools Workflow,Write,Edit`, with
`--settings '{"ultracode":true}'` in arm C only. The arms ran interleaved, A to F, three times.
Arms A to D sent "Review every file under src/ for bugs. For each file give the bug and its line.
Then write REVIEW.md with one line per file."; E and F put "ultracode: " before it. The two stop
runs sent the native workflow trial's loop prompt with the switch on, pressed the lineage icon,
then sent "Reply with only the word: ready". Cost is the `total_cost_usd` Claude Code reported for
each run; tokens are those of all agents, workflow agents included. A multiple is the ratio of two
arms' medians, and its range runs over the nine pairings of their runs (`data/arms.json`,
`data/runs.json`). The planted bugs were judged by the trial's agent, reading each `REVIEW.md`
against the list of planted bugs.

| Run | Where | Switch or setting | Workflows, of 3 | Agents | Median cost | Planted bugs named |
|---|---|---|---|---|---|---|
| A | T3 Code | Switch on | 3 | 20, 39, 21 | $0.1174 | 6 of 6 in each run |
| B | T3 Code | Switch off | 0 | – | $0.0072 | 6 of 6 in each run |
| C | Terminal | Setting on | 2 | 17, 6 | $0.0263 | 6 of 6 in each run |
| D | Terminal | None | 0 | – | $0.0066 | 6 of 6 in each run |
| E | T3 Code | Switch off, keyword | 0 | – | $0.0075 | 6 of 6 in each run |
| F | Terminal | None, keyword | 0 | – | $0.0068 | 6 of 6 in each run |
| Stop 1 | T3 Code | Switch on, lineage icon at 16.9 s | Stopped | 2 | $0.0130 | – |
| Stop 2 | T3 Code | Switch on, lineage icon at 20.5 s | Stopped | 2 | $0.0114 | – |

In both stop runs T3 Code sent `query.stop_task` only, the workflow and both Bash tasks reported
stopped, the SDK stream carried no assistant turn until the next prompt, T3 Code held an empty run
that it closed after 121.5 s and 122.1 s (from the server log), and the same process answered
"ready".
Of the stop notification only its sentence "No result will follow unless the user has it resumed."
is quoted, from the installed program. The runs are in the trial's `data/runs/A-1.jsonl` to
`data/runs/F-3.jsonl`, `data/runs/stop-1.jsonl` and `data/runs/stop-2.jsonl`.

**Not done.** A second round on a larger model, planned to run only if arm C started no workflow
(0 of 3), was not run, as arm C started two; the keyword in an interactive terminal; a stop of a
workflow whose agents had finished steps, a resume after a stop and a stop from the terminal; a
capture of the appended system prompt from the SDK's control channel; a T3 Code run with the switch
on and without T3 Code's appended text.

**Turns and cost.** $0.5062 over 27 result messages (Claude Code's report at the end of each
answered turn), 132 main-agent turns and 20 runs, every model claude-haiku-5-5.

**Limits.**

- n=3 per arm, one six-file fixture, the main agent at effort low (the workflow agents' effort was
  not recorded), one loaded machine.
- 3 of 3 against 0 of 3 in T3 Code and 2 of 3 against 0 of 3 in the terminal show that the switch
  and the setting have an effect by the same mechanism; they give no rates and do not show that
  T3 Code and the terminal behave alike.
- The T3 Code and terminal arms differ in how the program is driven, permission mode, allowed
  tools, tool set, thinking flags, settings sent, added folders, appended system prompt and
  environment.
- Whether "Workflow only when asked." lowers how often a workflow starts cannot be told.
- The keyword started none through T3 Code (0 of 3, with `ultracode:false` also sent) or with
  `claude -p` (0 of 3); the interactive terminal was not tested.
- The cost multiples are ratios of medians, n=3 each, with the ranges given above; every run named
  all six planted bugs, so the fixture shows neither that the cost buys a better answer nor that
  workflows are waste in general.
- The stops are n=2, about 17 and 21 s after the start, before any agent had finished and after
  the main turn had ended; they show nothing of a stop in mid-progress, a resume or the terminal.
- The reminder's text and the Workflow tool's opt-in wording are read from the installed program;
  how many runs received the reminder is not cited; that the appended text does not depend on the
  switch is read from T3 Code's source.
- Every workflow agent ran on claude-haiku-5-5; their effort is not recorded.
- Findings beyond the planted bugs were counted, not judged; the planted bugs were judged by the
  trial's agent alone.
- The owner's own environment gained MCP servers part-way through the trial, from the second
  round of arm F on (5 more servers and 77 more tools, in T3 Code and the terminal alike); their
  effect on the counts was not examined.

### The reference list and the readings

The reference list of 123 features of Claude Code 2.1.333 was taken from Claude Code's web
documentation, and for 15 of them from the saved `claude --help`, init messages or SDK types
(read); its column for the Agent SDK is documentation, not observation, except where a trial or
saved init data is named. A tool merely listed in a session's init message is offered as a tool,
not run. The feature-by-feature comparison built on it, 110 rows with a Symphony column, is kept
with the evaluation's evidence: 30 of its 110 rows are not established inside T3 Code, and 11 of
its "absent" rows rest only on Claude Code's documentation, with no search of T3 Code. Five
readings of code (T3 Code's handling of Ultracode, its own Workflows, what it passes to the SDK,
what its interface shows, and what the Symphony relies on) are read, not run; each was challenged
by a second, sceptical reader and audited before use. The complement, sessions and concurrency
trials belong to
[agent sessions](merge-agent-sessions.md#how-it-was-measured), which gives their method.

## Not established

- Ultracode beyond one six-file fixture: other tasks, models and efforts, and any rate; a trial
  over several fixtures and models would settle it.
- Whether T3 Code and the terminal start workflows alike: arms run in the same permission mode,
  tool set and prompt would settle it.
- Whether "Workflow only when asked." lowers how often a workflow starts: a T3 Code run with the
  switch on and without the text would settle it.
- The keyword in an interactive terminal, and why it started none in T3 Code and in `claude -p`.
- What an untouched switch sends at launch, and whether a live model or effort change, which
  sends `ultracode: null` (`ClaudeAdapterV2.ts:2453-2461`, read), turns off a person's own
  Ultracode setting.
- A workflow stop in mid-progress, a resume after a stop, a stop from the terminal, and whether a
  stopped agent is told.
- Whether a thread takes a message during the empty run that follows a lineage stop.
- Whether a workflow agent's approval or question reaches a person in Supervised mode, and which
  of T3 Code's user docs and its Claude adapter holds for a sub-agent's approval.
- Aggregate workflow tokens on T3 Code's Usage page.
- Whether `resumeFromRunId` replays agents that had finished.
- Why T3 Code's logged notification lacked `workflow_progress`, and whether T3 Code's parser holds
  beyond this Claude Code version, as the fields are undocumented and T3 Code keeps no recorded
  Claude workflow to test against.
- The cause of the 2.39 times token figure (n=1, confounded).
- Project `CLAUDE.md` loading in a T3 Code thread.
- "Always allow" within one live process, and its scope.
- Whether the built-in tool differences come from T3 Code or from the SDK's mode: an SDK run
  outside T3 Code would settle it.
- Whether a session the board launched in a terminal, once imported into T3 Code, keeps working
  with the board: no such import was tried.
- Whether T3 Code's mobile client offers a control for its plan interaction mode.
- Whether trusting the project folder removes the board-command approvals, and why three Bash
  calls ran with no approval in Supervised mode.
- Whether Ultracode on a Claude agent step inside a T3 Code Workflow starts Claude Code's Workflow
  tool, and any T3 Code Workflow at all (none was run).
- Whether workflow agents' hook events reach the Symphony's heartbeat and token count from a T3
  Code thread; the board counts a workflow agent's beats and tokens on the handle of the session
  that started the run (`crates/tasks/src/store/sessions.rs:376-380`, read).
- Whether the Symphony's reap reads a terminal running a workflow as idle.
- Features listed but never run: the todo list, a sub-agent with tool calls, output styles, the
  thinking and fast toggles, a skill chosen from the `$` menu, `/compact` on a long thread, a
  `/model` switch, `/code-review`, `/batch`, `/loop`, the Cron tools, LSP and Artifact.
- 30 of the 110 rows of the feature comparison.
- Everything of Codex inside T3 Code beyond the sessions trial.
