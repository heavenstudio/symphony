# Harnesses as the seam: pi, oh-my-pi and the Agent Client Protocol

T3 Code works with pi today, within limits: it drives pi, an open-source harness that runs an
agent's loop and tools, in pi's own protocol, not the Agent Client Protocol (ACP). It is not shown
that pi or its fork oh-my-pi could be the seam between the Symphony's task board and T3 Code: none
of the seven shapes it could take is built. A trial drove pi 1.7.0 in a T3 Code thread (one
conversation with one agent) through approvals, a project extension's guard and question, Stop, a
graceful server restart and rewind, each run twice or more. A pi thread lacks the plan mode,
file-read approval and native resume of T3 Code's Claude and Codex threads (read).

The [FreeHand evaluation](freehand-evaluation.md#integration-choices) covers a separate ACP
adapter whose shell does not request permission. Its protocol is an integration seam,
not a substitute for the execution authority.

Four of the seven shapes need the board to start threads through the endpoint where T3 Code offers
its tools to agents. It refused a program outside T3 Code once with no token and once with a session
token (401, run), and whether a working credential can be had is not known. Ten packages that put
Claude inside pi or oh-my-pi were read: in all ten, Claude is only the model. Claude Code's own loop
and tools are lost, except inside AskClaude, a tool two of them add. Six of the ten,
pi-claude-agent-sdk among them, were tried in oh-my-pi 19.4.0; as published, none completed a prompt
against a stub, a local program answering in the model's place (run, two load attempts each).

The Symphony was read at commit `b28ecf796` and checked again at `b67d872b2`, where its board
starts pi in a terminal as a third, opt-in kind of agent; the other commits are listed below. This
page rests on that code and on [three trials](#how-it-was-measured) whose every model answer came
from such a stub, so nothing here says how well a real model works. It decides nothing itself;
its facts bear on [whether the board's agents run as T3 Code threads or in
terminals](../../product/analysis/merge-agent-sessions.md#the-choice)
and on [how a fork of T3 Code is held](merge-upstream-tracking.md#the-choice).

## T3 Code and pi today

**What was read.** T3 Code at commit `ec128fa4f9` (its paths are written `t3code/…`), pi
`71474f5dd` (`pi/…`), oh-my-pi `211e18d957` (`omp/…`; 377 commits past the 19.4.0 the trials ran,
so lines that differ are cited at tag v19.4.0), the ACP repository `cf69bdd5` (`acp/…`),
claude-agent-acp (the ACP adapter for Claude Code, published under the ACP project's npm scope)
`0ad8bba`, version 0.113.0. The Symphony was read at commit `b28ecf796` and checked again at
`b67d872b2`, whose paths and lines this page cites. Where behaviour matters, "run" marks what a
trial ran, with its number of runs, and "read" what comes from code alone.

T3 Code starts each coding agent (a provider, in T3 Code's words) through one of the ten drivers it
registers ([the two architectures](merge-architectures.md#its-packages-in-layers)); four bear on
this page: Claude Code through the Agent SDK (Anthropic's library that runs Claude Code as a
subprocess), Codex through `codex app-server`, pi through its RPC mode (commands over standard input
and output), and oh-my-pi or an agent from the ACP registry (the public list of ACP agents T3 Code
fetches) through its ACP driver. The board (the Symphony's task
list, which staffs agents) starts its agents, Claude Code, Codex and, where a project switches it
on, pi, apart, in terminals of Herdr, a terminal program made outside this repository, through its
command-line tool hc (here "hc terminals"), and hc reads from the screen whether the agent waits on
a person. For Claude Code, hooks carry the heartbeat (an agent's sign of life to the board) and the
memory guard (the Symphony's hook that refuses writes to an agent's private memory), and messages
reach its inbox socket (the local socket through which a message enters a running Claude Code)
([the two architectures](merge-architectures.md)). A Codex session runs no Claude hook, so its tool
calls send no heartbeat and nothing guards it (`docs/workflow/TASKS.md:3940-3941`,
`crates/symphony/src/hook/memory_guard.rs:19`); its board commands still count as signs of life
(`docs/workflow/TASKS.md:3312-3313`). It takes the board's messages by `codex queue` (Codex's
command that queues a message into a running session) (`crates/tasks/src/codex_queue.rs:38`).
The board starts pi itself, not in pi's RPC
mode: `pi --approve` with its first prompt on the command line
(`crates/tasks/src/launch/mod.rs:874-893`), and a Symphony extension that `symphony init` installs
carries pi's heartbeat and the board's messages, and no guard
(`crates/symphony/shipped/pi/symphony.ts:1-23`).

![T3 Code's server drives Claude Code, Codex, pi (in RPC mode, with an extension T3 Code generates) and oh-my-pi or a registry agent (over ACP) through a driver each, while the Symphony's board agents, drawn as Claude Code, Codex and, where a project turns it on, pi with the Symphony's extension, run apart in hc terminals, where a Claude hook or the pi extension carries the heartbeat, a Claude hook guards Claude Code's writes, and messages reach Claude Code's inbox socket, the socket pi's extension opens or Codex's queue; no arrow joins the two systems.](merge-harness-seam/harness-today.svg)

**How T3 Code drives pi** (read, except where run). `PiDriver` is built in, `enabled` false and
hidden in the form (`t3code/packages/provider-pi/src/settings.ts:13-16`); a person turns it on with
the switch on the Pi provider card, by adding a Pi provider, or from the Welcome page, and the trial
saw pi listed only after Add provider (run). Each thread runs one `pi --mode rpc [--session FILE]`
with the instance's launch arguments and `--extension` with the generated file, an extension
(TypeScript code that runs inside pi's process) of 585 lines
(`t3code/packages/provider-pi/src/server/mcpExtensionSource.ts:16-602`; run); it gets
`T3CODE_THREAD_ID` (`t3code/packages/provider-pi/src/server/adapter.ts:549`), `T3_PI_RUNTIME_MODE`
and, with an MCP session (Model Context Protocol, by which a program offers tools to an agent),
`T3_MCP_URL` and a bearer (`t3code/packages/provider-pi/src/server/mcpInjection.ts:296-320`), and
flags such as `--session` and `--mode` are reserved to T3 Code (`mcpInjection.ts:15-33`). T3 Code
sends 18 RPC commands, drops pi's non-assistant messages, ignores `setTitle`, `set_editor_text` and
every `setWidget` but `subagent-async`, and stops pi with SIGTERM then SIGKILL after 1 s. It stops
the pi of a thread left idle for 30 minutes, against 2 minutes for Claude and Codex, and reopens the
session when the thread is next written to; this page calls that the idle release
(`t3code/apps/server/src/orchestration-v2/ProviderSessionManager.ts:94`, `:96`). The extension's
`tool_call` gate asks before every call except `read`, `grep`, `find`, `ls` and T3 Code's read-only
tools in Supervised, passes edits in Auto-accept edits and everything in Full access (the three of
T3 Code's four runtime modes that its pi driver offers, from asking before tools to asking nothing;
Auto is not offered for pi, `t3code/packages/provider-pi/src/server/status.ts:62`), and falls open
if the mode variable is missing; child processes an extension starts are not gated call by call. pi
runs on the person's own pi home, and project `.pi` resources and `.agents/skills` load only in a
trusted folder or with `--approve`. T3 Code asks for pi 0.84.3 or later
(`t3code/docs/user/providers-pi.md:3`); its pi package began on 2026-10-08 and has 136 commits
since, 101 of them fixes, with 8 test files, all against fake process spawners. pi has no kind of
extension called a frontend extension: its extensions run inside the pi process, so whatever a web
page shows of them is drawn by the host program's code, here T3 Code's.

![T3 Code's Add provider dialog with Pi selected among Codex, Claude, Grok Build, OpenCode, Antigravity and Muse Code.](merge-harness-seam/t3-pi-add-provider-dark.webp)

| Mechanism (T3 Code's declared capabilities, read) | Claude / Codex under T3 Code | pi under T3 Code |
|---|---|---|
| Permissions | native to the harness | the extension's `tool_call` gate; open if the mode variable is missing |
| Plan mode, plan and todo events | yes | no |
| File-read approval | yes | no: reads pass by tool name |
| Mode change | Codex without a restart | a new pi on the same session file (run) |
| Native resume, system context, summaries | yes | no: context goes in as a user message, and T3 Code keeps a session without native resume 30 minutes, not 2, before the idle release |
| Sub-agents | Codex: thread ids, wait, close | read-only through the `subagent-async` widget |
| Messages an extension sends | — | reach the model, not shown (run) |
| Work an extension starts by itself | — | becomes a continuation turn where T3 Code has a way to continue the thread; otherwise T3 Code stops pi (`t3code/packages/provider-pi/src/server/adapter.ts:101-102`) |

| Tried under T3 Code (run, stub model) | Seen | Runs |
|---|---|---|
| Runtime modes | Supervised and Auto-accept edits asked before bash with an inline approval card; Full access asked nothing | 2 per mode |
| A project extension's tool and guard (the trial's extension, `board-probe`) | the tool ran behind T3 Code's approval; the guard blocked a bash call after it and the model got "blocked by board-probe" | 2 each |
| An extension's `ctx.ui.select` | T3 Code's Question card; the choice came back | 2 |
| Messages an extension sends | reach the model, never shown; an idle turn the extension starts shows as "Background activity updated" | 2 idle, 2 busy |
| T3 Code's own MCP tools | 81 in every model request of the trusted thread; `t3_project_list` ran with no approval | 2 |
| Stop; graceful restart | pi gone within about 0.6 s (file times, wall clock, loaded machine); the thread continued the same session file | 2 each |
| "Edit from here" | pi rewound with RPC `fork`; file revert offered only in a worktree thread (one working in a separate git checkout) | 3 |
| Trust | without a trust decision the project's `.pi` extension and skill did not load; with `--approve`, the one route tried, both loaded | 1 each way |

T3 Code offers its own MCP tools 81 at a time to a pi thread and to an ACP agent, and 82 to a
Claude thread, as the native-workflow trial listed
([Claude Code inside T3 Code](../../product/analysis/merge-claude-code-parity.md#the-native-workflow-trial)):
the one more is `t3_background_wait`, which T3 Code hides from a thread whose driver cannot hold
the thread for background work; its Claude driver declares that it can, its pi and ACP drivers do
not (`t3code/apps/server/src/mcp/McpInvocationContext.ts:219-226`,
`t3code/apps/server/src/orchestration-v2/ProviderSessionManager.ts:722-729`,
`t3code/apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts:718`; read, and the three
saved lists compared by name). The 80 the sessions trial counted for a Claude session
([agent sessions](../../product/analysis/merge-agent-sessions.md#the-sessions-trial)) is the list
of tools Claude Code defers, which leaves out `send_to_user` and `request_secret`, the two T3 Code
marks to load at once (`t3code/apps/server/src/mcp/toolkits/message/tools.ts:38`,
`t3code/apps/server/src/mcp/toolkits/orchestrator/tools.ts:224`). Every start of a Claude
session that T3 Code's own provider log kept in that trial's data folder lists the same 82 by name
(read, 9 starts in two threads).

The fixture's three skill copies shared one name, so whether a pi T3 Code starts reads the
Symphony's `.agents/skills` was not shown; T3 Code's "Open diff" inspector for a pi edit was not opened. The
yellow "Evaluation is overloaded" in the pictures is T3 Code's warning that the machine running it
was under load ("Evaluation" is the name the trial gave that environment;
`t3code/apps/web/src/components/sidebar/SidebarHostPressureWarning.tsx:171`).

![A pi thread in T3 Code with a bash call marked "Waiting for approval · Decline Approve More" and the sidebar's Approval badge.](merge-harness-seam/t3-pi-approval-card-dark.webp)

![A project extension's question drawn as T3 Code's Question card with Red and Blue, below two turns that end "blocked by board-probe", the extension's guard.](merge-harness-seam/t3-pi-extension-question-dark.webp)

![Turns an extension started, shown as "Background activity updated" and the stub's replies "inbox idle 1" and "inbox idle 2", with the message text itself not drawn; above them, messages sent from outside through T3 Code's command line show as Agent chips.](merge-harness-seam/t3-pi-background-activity-dark.webp)

## T3 Code and ACP

ACP, the Agent Client Protocol, is the open protocol by which an app drives a coding agent. The
public ACP registry T3 Code fetches lists 46 agents, `pi-acp` (a third-party ACP adapter for pi)
among them and oh-my-pi not (run). ACP has two generations: protocol 1, whose v1 schema is stable,
and protocol 2, whose v2 schema is a preview. T3 Code hides `pi-acp`, `claude-acp` and `codex-acp`
from its search list because its own drivers claim them; "Enter manually" with the id is not blocked
(`t3code/apps/web/src/components/settings/AcpRegistrySearchStep.tsx:44-46`, read). oh-my-pi gets its
own handling only from an executable named `omp`
(`t3code/packages/provider-acp-registry/src/server/adapter.ts:206-208`), so the trials ran oh-my-pi
through a wrapper named `omp`.

| Route for an unlisted local agent, no source change | Result (run, stub agent) | Runs |
|---|---|---|
| `settings.json` local instance (`driver: "acpRegistry"`, `source: "local"`) | worked; oh-my-pi ran this way | 5 threads |
| Settings, Add provider, Local ACP command (an agent added by its command line) | worked, applied live | 1 |
| Registry id with an executable override | worked after a restart | 1 |
| Custom registry URL, environment variable, seeded cache | no URL setting (hard-coded, `t3code/packages/provider-acp-registry/src/server/AcpRegistrySupport.ts:53`) or variable (read); seeding not tested | — |

| An agent sends (stub, protocol 1; 2 runs unless said) | T3 Code draws | T3 Code answers or keeps |
|---|---|---|
| message, thought, plan, slash commands | assistant text, a thought row, "Tasks 1/3", menu entries | — |
| a tool call; an edit with a diff | a command row; "Changed 1 file", the diff body not opened | — |
| permission request in Full access | nothing | allow-once by itself in 19-87 ms (six answers, wall clock, loaded machine) |
| permission request in Supervised | Decline / Approve, not the agent's option names | allow-once or reject-once |
| a form | an "Input requested" card (the plain-list form once) | the choice |
| `fs/*`, `terminal/create`, unknown requests | — | refused with -32601, JSON-RPC's "method not found" |
| `usage_update`, a session title | nothing in the thread view or sidebar | stored |
| an unknown update kind | nothing | an "Unsupported ACP update" row comes only from a protocol-2 agent (read) |

![An ACP agent's permission request in Supervised, drawn as T3 Code's own "Waiting for approval · Decline Approve More" with Cancel and "Always allow this session", and no option name of the agent's.](merge-harness-seam/t3-acp-approval-supervised-dark.webp)

T3 Code asks for protocol 2 with file and terminal capabilities false and accepted protocol-1
agents; each session gets one stdio MCP server, `t3-code` (81 tools; the stub called
`t3_project_list`, 2 runs), and a mode change reloads the agent with `session/load` (run). It pins
`schema-v1.21.0` and `schema-v2.0.0-alpha.3` of 2026-08-20
(`t3code/packages/effect-acp/scripts/generate.ts:16-17`), 17 v1 releases behind `schema-v1.35.0` of
2026-11-23 (`v1.22.0` that day is the Rust crate's tag). Its bridge for MCP carried over ACP itself
follows a draft replaced on 2026-09-25; T3 Code uses that bridge only for an agent that offers it,
and none of the pi adapters or oh-my-pi does (read).

**oh-my-pi under T3 Code** (run, stub model). oh-my-pi 19.4.0 ran as a local `acpRegistry` instance
with no T3 Code source change: text turns, shell approvals, forms, todo as a plan, a slash command,
Stop and resume after a restart worked (the slash command, the restart and the shell approvals in
Supervised and Auto-accept edits once each, the rest twice). From each thread's second request (49
of 51) oh-my-pi offered its model T3 Code's 81 tools as commands to run through its bash, and the
stub never called one, so whether a board agent could use T3 Code's tools that way was not tried;
the project's `.mcp.json` tool never appeared, since its ACP mode turns on-disk discovery off
(`omp/packages/coding-agent/src/main.ts:557-560`, `:616`, at tag v19.4.0, read). It asked permission
only for bash, and one write in Supervised went unasked (n=1, default settings); its code asks only
for bash and for edits that delete or move a file
(`omp/packages/coding-agent/src/session/acp-permission-gate.ts:7-12`). It sends no diff and no
sub-agent stream, so T3 Code drew "Changed 1 file" from its own git view and one "Task" row; its ask
form drew through T3 Code's generic path, since T3 Code's oh-my-pi adapter no longer matches it; and
it reads no Claude Code hook (read).

**pi over ACP, read only.** `pi-acp` wraps `pi --mode rpc` at protocol 1, stores the MCP servers a
client passes without using them, and asks permission only for extension dialogs, so T3 Code's
runtime mode would not bind pi's own read, edit or bash.

| On the generic ACP path, against the native drivers (read) | Lost or changed |
|---|---|
| Sub-agent threads, Workflow runs, background tasks | none; oh-my-pi's task was one row (run) |
| Native resume, provider rollback, system context, Plan mode | rollback starts a replacement session; instructions and modes are prompt text, about 5,600 characters on the first prompt (run) |
| Token usage | per turn only if the flavour reports it; context usage stored, not drawn (run) |
| Permission prompts | only what the agent asks, under T3 Code's Decline / Approve |

## pi and oh-my-pi as upstreams

A seam through a harness would take on upstreams the Symphony does not depend on: oh-my-pi, ACP and
T3 Code's pi driver. The Symphony already runs pi as a third, opt-in kind of board agent
(`crates/tasks/src/launch/defaults.rs:47-51`), which approved cards (decisions the owner has
approved) keep whatever holds board agents ([agent
sessions](../../product/analysis/merge-agent-sessions.md#the-choice)). oh-my-pi is a hard fork of
pi: it merged pi through v0.31.1 on 2026-01-02 and has taken only hand ports since 2026-03-22 (read
from both repositories; counts as read on 2026-12-01).

| | pi | oh-my-pi |
|---|---|---|
| Runtime, licence, maintainer | Node.js, MIT, Earendil Inc. | Bun (another JavaScript runtime) or a Bun-compiled binary, with a Rust addon; MIT; Stencil Labs |
| Releases, June to November 2026 | 57 versions, 1.7.0 of 2026-11-27 | 312 release tags, majors 15 to 19 |
| Breaking sections | 14 of 57, holding 39 entries; 31 name the TypeScript interface that extensions, SDK hosts or providers use (22 if the entries the changelog marks as inherited from pi's lower libraries are left out); 2 more in `[Unreleased]` | 13 of the 19 releases in its changelog |
| Extension interface | unsandboxed TypeScript in the pi process; 41 events, many able to block or rewrite | pi's model with 47 `on()` overloads; lacks pi's events for a settled turn (`agent_settled`), an open dialog (`ui_prompt_*`) and project trust (`project_trust`) |
| A pi extension loads | yes | pi imports rewritten and pi 1.x symbols shimmed, but any extension importing `pi-tui` refused since 19.2.0 |
| ACP | none; third-party adapters only | its own v1 agent, `omp acp`, changed again on the day read; asks only for bash and deleting or moving edits; a mid-turn prompt cancels the turn |
| Screens | terminal only; `pi-web-ui` deleted 2026-05-20 | terminal; dialogs as ACP forms |

So one Symphony extension with all its parts would not load unchanged in both: oh-my-pi lacks those three events, and
three parts of the extension built on them would need another design there (read): the report that
the agent's turn has settled, the report that it waits on a person, and the trust step of loading
the Symphony's skills. ACP itself, Apache-2.0 with Zed named lead, has 82 tags since 2026-06-01 (34
of the Rust crate, 27 of the v1 schema, 21 of v2); no stable v1 definition was removed and its
changelogs mark nothing breaking, though three fixes tightened what receivers accept, while v2, a
Preview since 2026-11-20 and not frozen, drops the client's file and terminal methods,
`session/load` and `session/set_mode` (read).

## Claude inside pi or oh-my-pi

Ten packages were read, the eight most downloaded on npm and two published on git only; at least
nine more of the kind were seen and not read. Six use the Agent SDK with `tools: []`, pi's tools
offered as in-process MCP tools; four start `claude -p`. pi-claude-agent-sdk, the package the
question names, runs `tools: []` on its provider path with `settingSources: ["user"]`, the Agent SDK
option naming which Claude Code settings files load (its `src/index.ts:730`, `:1998`, read). Two
packages add AskClaude, a pi tool that hands a task to a whole Claude Code agent. Downloads are a
week's, as read on 2026-12-01. The Symphony's own pi board agent reaches Claude through
pi-claude-bridge: its default pi model is `claude-bridge/claude-sonnet-5-5`, on the `claude`
sign-in already on the machine, so pi keeps no Claude token of its own
(`crates/tasks/src/launch/defaults.rs:56-59`, `docs/operations/PI.md:47-51`).

| Package | For | Mechanism | Runs the loop | Of Claude Code survives | Downloads, releases | In oh-my-pi 19.4.0 (probe) |
|---|---|---|---|---|---|---|
| pi-claude-bridge 0.13.2 | pi | Agent SDK, pi's tools as MCP | pi | model, effort, caching, the Agent SDK's preset system prompt, user hooks | 71,442; 28 versions from 2026-03-29 | failed to load (n=2) |
| pi-claude-agent-sdk 0.12.1 | pi | the same, provider only; pi's own sign-in passed on | pi | the same | 465; 13 versions to 2026-11-10 | loaded; every prompt failed before a request (n=2) |
| a fork of pi-claude-bridge published under a personal npm scope (0.2.1) | pi | Agent SDK, `settingSources: []` | pi | model, effort, caching; no hooks or CLAUDE.md | 4,834; its README: "Experimental: This is not a stable daily driver." | failed to load (n=2) |
| pi-claude-subscription 0.2.4 | pi | Agent SDK, pi's prompt as the whole system prompt | pi | model, effort, caching | 603; last release 2026-10-16 | failed to load (n=2) |
| omp-claude-bridge 0.1.0 | oh-my-pi | Agent SDK provider plus an AskClaude tool | oh-my-pi; AskClaude: Claude Code | provider: model, effort, caching; AskClaude: Claude Code's tools and settings, `bypassPermissions`, mode "read" | git only, 14 commits | failed to load (n=2) |
| po-claude-bridge 0.1.1-alpha.197 | pi, oh-my-pi | Agent SDK provider plus AskClaude | pi; AskClaude: Claude Code | as omp-claude-bridge | 7,501; 199 versions from 2026-10-18 | failed to load (n=2) |
| pi-claude-tether 0.13.3 | pi | a long-lived `claude -p`, `--tools ""` | pi | model, effort, caching; pi's prompt replaces Claude Code's | 1,044 | not loaded; failure inferred from its `pi-tui` import |
| claude-code-pi 1.2.1 | pi | a fresh `claude -p` per turn | pi | model, effort, hooks, CLAUDE.md (inferred); no cache benefit | 562 | not loaded |
| @pi-plugins/claude-cli 0.4.3 | pi | `claude --print` with pi's request body | pi | sign-in and transport only | 560 | not loaded |
| @earendil-works/pi-claude-code 0.1.0 | pi | `claude -p` with pi's request body through a loopback relay | pi | sign-in and transport only | git only, 27 commits; its README: "The future of this extension is uncertain." | not loaded |

**What survives** (read, from the ten). The model, effort and thinking, a sign-in that differs by
package, and Claude Code's prompt caching in the six Agent SDK packages and pi-claude-tether. Lost
in all ten: Claude Code's own tools, permission prompts, sub-agents, the Workflow tool (Claude
Code's tool for scripted multi-step work), background tasks, skills, slash commands and
file-configured MCP servers. User hooks stay where user settings stay on (pi-claude-bridge,
pi-claude-agent-sdk) or no setting flags are passed (claude-code-pi). The omp and po bridges load
user and project settings on their provider path only when their `appendSystemPrompt` option is
false; with the default they pass no `settingSources`, and what their Agent SDK then loads is not
settled by the code. Only AskClaude keeps Claude Code's own loop under pi: one pi tool call runs a
whole Claude Code agent with `bypassPermissions` (Claude Code's mode that asks no permission) and
default mode "read", whose inner calls fire no pi `tool_call`, so neither T3 Code's gate nor a
Symphony guard would see them. Of pi everything survives; its `tool_call` fires for Claude's calls.

**What was run in pi.** pi-claude-bridge 0.13.2 started its bundled Claude Code 2.1.321 (not the
installed 2.1.333) and got a text reply from a local Anthropic-format stub, 2 runs alone and 2 in a
T3 Code pi thread, where the request carried 88 tools, 81 of them T3 Code's. Its tool calls,
permissions and sign-in were not run; that a bridged tool call reaches pi's `tool_call` event is
read in pi-claude-bridge's `src/index.ts:1003-1009`. An `ANTHROPIC_API_KEY` in T3 Code's server
environment also switched on pi's native anthropic provider (18 models) beside the bridge's 17, with
identical ids for 15 (run).

![A T3 Code pi thread on the bridge's "Haiku 4.5 (latest)" model, with the reply "ok from the anthropic stub", a stub's answer and not a model's, to the prompt "say ok via bridge 2" sent from outside through T3 Code's command line and shown as an Agent chip.](merge-harness-seam/t3-pi-claude-bridge-thread-dark.webp)

Beside it, the complement trial ran real Claude Code turns (Haiku at low effort, one run of each
step) through T3 Code's own Claude driver with the owner's real home folder and no pi, oh-my-pi or
third-party package ([its method](../../product/analysis/merge-agent-sessions.md#the-complement-trial)); what of
Claude Code survives there is [Claude Code inside T3
Code](../../product/analysis/merge-claude-code-parity.md).

| Point | T3 Code's native Claude driver | T3 Code with claude-agent-acp | T3 Code pi thread with a bridge |
|---|---|---|---|
| Who runs the loop | Claude Code | Claude Code, in the adapter | pi |
| Tools | Claude Code's own | Claude Code's own | pi's and T3 Code's, as `mcp__custom-tools__*` |
| Project hooks and skills | the project's hooks on all 32 tool calls; skills expanded (run) | settings named; hooks not tried | project hooks stop; user hooks fire for pi-claude-bridge (read) |
| Permissions | T3 Code's approval UI | an ACP request T3 Code draws | T3 Code's gate on pi's `tool_call` (read) |
| Tried | yes, one run of each step | no; T3 Code hides `claude-acp` and pins a replaced MCP-over-ACP draft (read) | a stub text reply, 2 alone and 2 under T3 Code |

**pi's and oh-my-pi's own Anthropic client** (read, not run). With no bridge, both reach Anthropic
through their own client, with an API key or an OAuth sign-in, and neither uses the Agent SDK or the
`claude` program. Both shape their OAuth requests as Claude Code's: a `claude-cli/<version>` user
agent and Claude Code's identity line as the first system block
(`pi/packages/ai/src/api/anthropic-messages.ts:1190`, `:1380`;
`omp/packages/ai/src/providers/claude-code-fingerprint.ts:37-39`, `:82`), and oh-my-pi also Claude
Code's public OAuth client id. pi's extra-usage warning (statement 69) is drawn only in its
interactive terminal, not in the RPC mode T3 Code uses.

### What the vendor's pages say

The Claude routes on this page carry a Claude sign-in or an Anthropic key through pi or oh-my-pi, so
the page quotes Anthropic's terms on sign-ins and gives them no reading. Every quotation is from the
evaluation's file of statements, read on 2026-12-01 (68 to 70 from the pi repository at the tag
named), numbered as there; the pages changed several times in 2026 and were not searched
exhaustively. Anthropic's own pages:

> Unless previously approved, Anthropic does not allow third party developers to offer claude.ai
> login or rate limits for their products, including agents built on the Claude Agent SDK. Use the
> API key authentication methods described in the Quickstart instead. — Anthropic (vendor); *Agent SDK overview*, <https://code.claude.com/docs/en/agent-sdk/overview>, read 2026-12-01 (statement 0)

> Unless we've mutually agreed otherwise, preinstalling or running Claude Code in your products or
> services (e.g. in hosted sandboxes or other agent infrastructure) requires agreeing to our
> Commercial Terms of Service and complying with the conditions below: The Claude Code binary must
> not be modified. Claude Code must be installed and run as published by Anthropic, and customers
> may not remove, disable, or restrict any authentication method built into it (including methods
> that permit signing in with a Claude account or the user's own API key). — Anthropic (vendor); *Legal and compliance*, <https://code.claude.com/docs/en/legal-and-compliance>, read 2026-12-01 (statement 7)

> Customers may not pay for, resell, or intermediate Claude usage on their end users' behalf. Each
> end user must authenticate with their own Anthropic API key, Claude subscription plan credentials,
> or 3P inference provider credential (Amazon Bedrock, Google Cloud's Agent Platform, Microsoft
> Foundry). That usage is billed directly to the end user under their own agreement with Anthropic
> or, for third-party inference providers, with the applicable provider. — Anthropic (vendor); *Legal and compliance*, <https://code.claude.com/docs/en/legal-and-compliance>, read 2026-12-01 (statement 8)

> Claude Code usage is subject to the Anthropic Usage Policy. Advertised usage limits for Pro, Max,
> and Ultra plans assume ordinary, individual usage of Claude Code and the Agent SDK. — Anthropic (vendor); *Legal and compliance*, <https://code.claude.com/docs/en/legal-and-compliance>, read 2026-12-01 (statement 10)

> OAuth authentication is intended exclusively for purchasers of Claude Free, Pro, Max, Ultra,
> Team, and Enterprise subscription plans and is designed to support ordinary use of Claude Code and
> other native Anthropic applications. — Anthropic (vendor); *Legal and compliance*, <https://code.claude.com/docs/en/legal-and-compliance>, read 2026-12-01 (statement 11)

> Developers building products or services that interact with Claude's capabilities, including
> those using the Agent SDK, should use API key authentication through Claude Console or a supported
> cloud provider. Anthropic does not permit third-party developers to offer Claude.ai login into
> their own applications, or to route requests through Free, Pro, Max, or Ultra plan credentials on
> behalf of their users. Moreover, developers may not collect, store, or intermediate Claude.ai
> credentials or session tokens — sign-in to a Claude account must complete through Anthropic's
> own flow. — Anthropic (vendor); *Legal and compliance*, <https://code.claude.com/docs/en/legal-and-compliance>, read 2026-12-01 (statement 12)

> This does not restrict how customers provision and manage their own API keys or third-party
> inference provider credentials — for example, configuring an API key in a development environment,
> secrets manager, or machine image for use by the customer's own authorized users — provided the
> resulting usage is billed to the key owner under their agreement with Anthropic (or the applicable
> provider) and is not resold or intermediated as described above. — Anthropic (vendor); *Legal and compliance*, <https://code.claude.com/docs/en/legal-and-compliance>, read 2026-12-01 (statement 13)

> Nor does it prevent an end user from signing in to the unmodified Claude Code binary with their
> own Claude subscription, including where a platform hosts Claude Code as described under Can
> customers offer Claude Code in their products? above. — Anthropic (vendor); *Legal and compliance*, <https://code.claude.com/docs/en/legal-and-compliance>, read 2026-12-01 (statement 14)

> Anthropic reserves the right to take measures to enforce these restrictions and may do so without
> prior notice. For questions about permitted authentication methods for your use case, please
> contact sales. — Anthropic (vendor); *Legal and compliance*, <https://code.claude.com/docs/en/legal-and-compliance>, read 2026-12-01 (statement 15)

> Except when you are accessing our Services via an Anthropic API Key or where we otherwise
> explicitly permit it, to access the Services through automated or non-human means, whether through
> a bot, script, or otherwise. — Anthropic (vendor); *Consumer Terms of Service*, <https://www.anthropic.com/legal/consumer-terms>, read 2026-12-01 (statement 22)

> Update June 15, 2026: We've paused the previously-announced changes to Claude Agent SDK usage. For
> now, nothing has changed: Claude Agent SDK, claude -p, and third-party app usage still draw from
> your subscription limits. — Anthropic (vendor); *Use the Claude Agent SDK with your Claude plan*, <https://support.claude.com/en/articles/15036540-use-the-claude-agent-sdk-with-your-claude-plan>, read 2026-12-01 (statement 27)

> Update October 7, 2026: Claude Max, Ultra, and Team plans now include monthly API credits. They
> cover the Claude API, Claude Managed Agents, and the Claude Agent SDK and claude -p when you run
> them with an API key from your linked Claude Console organization. Nothing changes for your plan:
> when you're signed in with your Claude plan, the Claude Agent SDK and claude -p still draw from
> your subscription limits. — Anthropic (vendor); *Use the Claude Agent SDK with your Claude plan*, <https://support.claude.com/en/articles/15036540-use-the-claude-agent-sdk-with-your-claude-plan>, read 2026-12-01 (statement 28)

> API credits cover claude -p and the Claude Agent SDK when you run them yourself with an API key
> from your linked Claude Console organization, because that usage is billed as Agent SDK usage.
> When you're signed in with your Claude plan instead, claude -p and Agent SDK usage still draw from
> your plan's usage limits and don't use your API credits. Runs started by the Claude Code GitHub
> Action, an IDE extension or the Claude desktop app count as Claude Code usage, so API credits
> don't cover them, even with -p. — Anthropic (vendor); *Monthly API credits for Max, Ultra, and Team plans*, <https://support.claude.com/en/articles/17154008-monthly-api-credits-for-max-ultra-and-team-plans>, read 2026-12-01 (statement 29)

The quotations below are not the vendor's words: they are pi's and T3 Code's own docs and program,
and the package authors' READMEs, each that author's words about their own package.

> Each provider decides which plans include API use, which models you get, and how much. Check the
> provider's own terms. — pi coding agent's own docs, not a model vendor's; *Subscriptions (pi docs)*, <https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/subscriptions.md>, read 2026-12-01 (statement 43)

> `warnings.anthropicExtraUsage` | boolean | `true` | Warn when Anthropic subscription
> authentication may use paid extra usage. — pi coding agent's own docs, not a model vendor's;
> *Settings (pi coding agent docs, tag v1.7.0)*, pi repository at tag v1.7.0 (statement 68)

> Anthropic subscription auth is active. Third-party harness usage draws from extra usage and is
> billed per token, not your Claude plan limits. — pi coding agent's own program, not a model vendor's; *interactive-mode.ts (pi source, tag v1.7.0)*, <https://github.com/earendil-works/pi/blob/v1.7.0/packages/coding-agent/src/modes/interactive/interactive-mode.ts> (statement 69)

> Anthropic subscription auth is active for Claude Pro/Max accounts. Third-party harness usage draws
> from extra usage and is billed per token, not against Claude plan limits. — pi coding agent's own docs, not a model vendor's; *Providers (pi docs, tag v0.73.1)*, <https://github.com/earendil-works/pi/blob/v0.73.1/packages/coding-agent/docs/providers.md>; in pi's docs from 2026-05-01 to 2026-09-22 (statement 70)

> Your subscriptions. T3 Code does not resell tokens. It drives the agents you are already signed in
> to. — T3 Code's own docs, not a model vendor's; *T3 Code (README)*, <https://github.com/pingdotgg/t3code>, read 2026-12-01 (statement 55)

> Can I use T3 Code with my Claude Code subscription? Yes. — T3 Code's own docs, not a model vendor's; *FAQ (T3 Code docs)*, <https://github.com/pingdotgg/t3code/blob/main/docs/user/faq.md>, read 2026-12-01 (statement 58)

> Will I get banned for using my subscription? No. T3 Code stays within the TOS of Claude Code,
> Codex, Google Antigravity, Grok Build, and official ACP bindings. — T3 Code's own docs, not a model vendor's; *FAQ (T3 Code docs)*, <https://github.com/pingdotgg/t3code/blob/main/docs/user/faq.md>, read 2026-12-01 (statement 59)

> T3 Code drives your Claude Code installation, login, skills, and plugins. — T3 Code's own docs, not a model vendor's; *Claude (T3 Code docs)*, <https://github.com/pingdotgg/t3code/blob/main/docs/user/providers-claude.md>, read 2026-12-01 (statement 62)

> Right now it works by running Pi's requests through the official Claude Code CLI in
> non-interactive mode (`claude -p`), and that usage counts against your normal Claude subscription
> limits. In May 2026 Anthropic announced that `claude -p`, Agent SDK, and third-party usage would
> move to a separate, smaller "Agent SDK credit" billed at API rates. Anthropic has since put that
> change on hold and says it will give advance notice before any future change. — the pi-claude-code extension's README, not a model vendor's; *pi-claude-code (README)*, <https://github.com/earendil-works/pi-claude-code>, read 2026-12-01 (statement 46)

> The extension uses whatever login Claude Code currently has. You don't need Pi's `/login` or
> `/logout` for this provider. The extension doesn't read, copy, or store your Claude Code
> credentials. — the pi-claude-code extension's README, not a model vendor's; *pi-claude-code (README)*, <https://github.com/earendil-works/pi-claude-code>, read 2026-12-01 (statement 47)

> Yes, as far as I can tell. Anthropic at one point announced and then unannounced a billing change
> for Agent SDK tools like this one. Things could change again, but right now the bridge uses your
> regular subscription quota just like Claude Code. — the package author, pi-claude-bridge 0.13.2 README, not the vendor's; *pi-claude-bridge (README, v0.13.2)*, <https://www.npmjs.com/package/pi-claude-bridge>, read 2026-12-01 (statement 48); the same words in the pi-claude-agent-sdk 0.12.1 README, <https://www.npmjs.com/package/pi-claude-agent-sdk> (statement 64)

> Configure Anthropic authentication in Pi with `/login` (Claude subscription OAuth) or an Anthropic
> API key. Claude Code login is not used as a fallback. — the package author, pi-claude-agent-sdk 0.12.1 README, not the vendor's; *pi-claude-agent-sdk (README, v0.12.1)*, <https://www.npmjs.com/package/pi-claude-agent-sdk>, read 2026-12-01 (statement 65)

> Anthropic reads some system prompts as a third-party app's and bills those requests to Extra Usage
> even when your plan has room, or refuses them with "You're out of extra usage" when Extra Usage is
> off. pi's own prompt before pi 1.5 was one. — the package author, pi-claude-agent-sdk 0.12.1 README, not the vendor's; *pi-claude-agent-sdk (README, v0.12.1)*, <https://www.npmjs.com/package/pi-claude-agent-sdk>, read 2026-12-01 (statement 66)

> Using a subscription through the Agent SDK is subject to Anthropic's terms for your plan. — the package author, pi-claude-subscription 0.2.4 README, not the vendor's; *pi-claude-subscription (README, v0.2.4)*, <https://www.npmjs.com/package/pi-claude-subscription>, read 2026-12-01 (statement 49)

> Requests declare themselves honestly as Agent SDK traffic (`sdk-ts`). ... Observed on a Max plan
> on 2026-10-04: with the Claude prompt, requests ran within the plan's usage limits; with pi's
> default prompt, Anthropic answered `400 Third-party apps now draw from your extra usage`.
> Anthropic's routing can change; see their Agent SDK plan article. — the package author, pi-claude-subscription 0.2.4 README, not the vendor's; *pi-claude-subscription (README, v0.2.4)*, <https://www.npmjs.com/package/pi-claude-subscription>, read 2026-12-01 (statement 67)

> Use Claude inside Pi through the official Claude Agent SDK and the unmodified Claude Code
> executable. Pi owns the transcript, tools, approvals, and retries; Claude Code supplies
> subscription authentication and the model. — the package author, pi-claude-directsdk 1.0.2 README, not the vendor's; *pi-claude-directsdk (README, v1.0.2)*, <https://www.npmjs.com/package/pi-claude-directsdk>, read 2026-12-01 (statement 50)

> A pi extension that routes LLM calls through the Claude Code CLI as a subprocess. Use your Claude
> Pro/Max subscription as the LLM backend — no API key, no separate billing. — the package author, an unscoped pi-claude-cli README (v0.3.1 as reported; no saved copy), not the vendor's; *pi-claude-cli (README, v0.3.1)*, <https://www.npmjs.com/package/pi-claude-cli>, read 2026-12-01 (statement 51); not shown to be the scoped `@saccolabs/pi-claude-cli`

Searched without finding a statement: Anthropic's Agent SDK hosting, troubleshooting and
secure-deployment pages (nothing on a subscription sign-in for a hosted agent); its Enterprise
deployment overview and Agent SDK docs map (no separate authentication page); its Consumer and
Commercial Terms (no clause names OAuth tokens, Claude Code or the Agent SDK); its help article on
Claude Code with a Pro, Max or Ultra plan (nothing on other tools); OpenAI's Codex SDK page
(nothing on sign-in for the SDK or its use in a product for others); OpenAI's Codex docs and help
article on Codex with a ChatGPT plan (nothing on `codex exec` with a ChatGPT sign-in in a product
offered to others); pi's docs and README (no statement on Anthropic's terms for a Claude sign-in);
oh-my-pi's README and docs; the Claude ACP adapter's README; T3 Code's docs (no Anthropic or OpenAI
terms page cited). No Anthropic page read names T3 Code, pi, oh-my-pi or ACP. This section
quotes and gives no reading; whether any route on this page is permitted is listed under [Not
established](#not-established).

## oh-my-pi with a Claude Agent SDK bridge, run

A Claude Agent SDK bridge is a package built on Anthropic's library that runs Claude Code as a
subprocess. A probe ran the combination the question names against a local stub model with no
credential (the only key anywhere was the word "stub"), so it shows plumbing, nothing about a real
model, account or sign-in ([method and full table](#oh-my-pi-with-claude-agent-sdk-bridges)).

- None of the six Claude Agent SDK bridge packages completed a prompt in oh-my-pi 19.4.0 as
  published (two load attempts each, one machine, darwin-arm64).
- Five failed to load (n=2 each): omp-claude-bridge (git 299a1de) and po-claude-bridge
  0.1.1-alpha.197 import `@earendil-works/pi-tui`, which oh-my-pi refuses since 19.2.0 (commit
  7784896434, its CHANGELOG 19.2.0); pi-claude-bridge 0.13.2 lacks the export
  `ToolCallArgumentsStream`, pi-claude-subscription 0.2.4 the export `renderSystemMessageUpdate`,
  and the scoped fork 0.2.1 found no package `@earendil-works/pi-telemetry` (cause inferred, not
  traced); none of those three names occurs in oh-my-pi's source at v19.4.0.
- pi-claude-agent-sdk 0.12.1 loaded and listed 18 claude-bridge models (n=2), but all 4 prompts (2
  text, 2 tool) ended with `registry.getProviderAuth is not a function` and sent no request;
  `getProviderAuth` is a pi API first tagged in pi v0.70.3 that oh-my-pi's model registry lacks.
- In the probe's own throwaway copies, shims (small changes to a package's code) of 7 lines
  (pi-claude-agent-sdk) and 2 lines each (omp-claude-bridge, po-claude-bridge) let a text and a tool
  prompt complete, 2 times each per package; the last two also had a stand-in answering "not found"
  for the macOS security tool, and the first shim covers only the API-key path to the stub. They are
  not fixes and not a general route.
- In those runs the request came from Claude Code itself (user agent claude-cli/2.1.141, 2.1.306 or
  2.1.321) with the Agent SDK system prompt and only oh-my-pi's tools, as `mcp__custom-tools__*`;
  Claude Code's own tools were absent, it asked for `mcp__custom-tools__bash` and oh-my-pi's bash
  ran it (6 tool turns, 2 per package), and nobody was asked for approval in print mode (oh-my-pi
  run alone, answering one prompt with no screen).
- With the shimmed omp-claude-bridge copy (Claude Code 2.1.141, keychain stand-in), T3 Code drove
  oh-my-pi over ACP in one thread: 2 text replies and 3 tool turns, the command row drawn and the
  result shown; this chain used omp-claude-bridge, not pi-claude-agent-sdk. oh-my-pi asked
  permission for each bash call: in Full access T3 Code answered allow-once itself after 38 ms and
  13 ms (n=2, wall clock, loaded machine); in Supervised it showed Approve / Decline and waited
  until the probe's script pressed Approve (n=1). No decline was sent and no person pressed
  anything.
- In that thread T3 Code's instructions block reached the model in the first user message, and T3
  Code's own tools were not tool definitions in Claude Code's request (12 tools, all oh-my-pi's);
  from the second turn oh-my-pi listed T3 Code's 81 tools to the model as commands run through its
  bash (7 of 8 requests), as it does without the bridge, and no such call was tried (one thread,
  n=1).
- The first two thread starts failed with "Claude Code process exited with code 1", because T3 Code
  hands the ACP agent its own PATH; the launch wrapper had to set PATH (one machine). The whole
  chain with an unmodified package was not run: none passed the load-and-prompt step.

## The shapes a harness can take

The merge is the proposal to make T3 Code and the Symphony one product with one backend; the seam
would be the one place where the Symphony's own duties toward a coding agent meet T3 Code, so that
neither T3 Code nor Claude Code is forked. Seven shapes, none built; the one the question describes
is a Symphony extension in a pi or oh-my-pi thread. No shape was tried with Codex board agents or
with several agents at once. The extension, native-Claude, Claude-under-pi and outside-driving
shapes need the board to start and message threads through T3 Code's MCP endpoint, where an outside
probe got 401 `invalid_mcp_credential` both with no token and with a session token issued by T3
Code's own `auth session issue` command, one probe each, in the complement trial, which worked a
board task from T3 Code's own Claude threads ([its
method](../../product/analysis/merge-agent-sessions.md#the-complement-trial)). T3 Code's own setup
for outside agents (`t3code/docs/user/outside-agents.md`) was not followed, so whether a working
credential can be had is not known; the trial notes that the endpoint needs an OAuth MCP client.

In the table, "To build" gives a size class (tens, hundreds or thousands of lines), the
evaluation's own where no code reading sized the shape. "T3 Code files" says what of T3 Code the
shape changes: "settings" only T3 Code's settings, "none" nothing (the shape uses what T3 Code
already offers, or leaves T3 Code out), "source change" T3 Code's own code. "Backend" names the
options of [one backend](merge-one-backend.md#the-choice) the shape fits (A T3 Code's server, by a
staged port; B the Symphony's server, re-implementing T3 Code's; C two backends behind one door; D
no merge, the two linked): the shapes that keep the Symphony's server running beside T3 Code's fit
C or D; the ACP client fits B, where the Symphony's Rust server would speak ACP anyway; pi embedded
fits A; native Claude threads, which change only the harness, fit any.

| Shape | Carries the board's duties | To build, size class | T3 Code files | Backend | Shown in a trial |
|---|---|---|---|---|---|
| Extension in a pi or oh-my-pi thread | an extension in the harness; launch from outside | the extension, about 300 to 2,500 lines; launch path, hundreds | settings | C or D; under A it talks to the merged server | its parts under T3 Code, 2 runs; not the extension |
| The Symphony as an ACP agent | a Symphony program T3 Code starts | the ACP agent side and translation, thousands | settings | a variant of C | a stub agent stood in, 2 runs |
| The server as an ACP client | the client in place of hc | an ACP client in Rust, hc's launch and restore replaced, thousands | none | B, or D | nothing in the Symphony |
| pi embedded in one server | in-process extensions | a pi SDK driver and host drawing, thousands | source change | A | nothing |
| Native Claude threads | the existing hooks, skills and inbox | launch path, hundreds; command binding, tens to hundreds | none | any | the native path, one run of each step |
| Claude under pi | as the extension | the extension, plus tens of settings lines | settings | as the extension | a stub text reply, 2 runs |
| Driving from outside | the board through T3 Code's MCP | an MCP client and credential handling, hundreds | none | C or D | the 401 only |

### A Symphony extension in a pi or oh-my-pi thread

![A Symphony extension, still to be built, loaded inside the pi T3 Code's pi driver starts or inside oh-my-pi under its ACP driver, carrying the guard, heartbeats and messages, while the board would launch threads through T3 Code's MCP endpoint, whose credential was refused; an optional Claude bridge makes Claude the model with Claude Code only carrying its requests.](merge-harness-seam/harness-extension.svg)

Board agents run as T3 Code pi or oh-my-pi threads, and an extension loaded by the instance's launch
arguments (`-e` with `--approve`) or oh-my-pi's extension folder carries the heartbeat, guard, inbox
and the reports of waiting and of a settled turn (three parts redesigned for oh-my-pi). A project
extension's guard blocked bash after T3 Code's approval (run, 2); the heartbeat was not tried
under T3 Code. The Symphony's extension for a pi it starts in an hc terminal carries the heartbeat
and the inbox, not the guard or the two reports (`crates/symphony/shipped/pi/symphony.ts:1-23`).
The shape loses hc and the screen's waiting state, Claude Code's own loop, a pi thread's plan mode,
file-read approval and native resume, and shown messages. The extension stops with the pi process
at the 30-minute idle release, so its inbox closes then (read); after Claude's 2-minute release a
board message stayed in the board's inbox (one run, in [the complement
trial](../../product/analysis/merge-agent-sessions.md#the-complement-trial)). Launch arguments belong
to a provider instance, not a thread, so it loads in the owner's own pi threads too, told apart only
by `T3CODE_THREAD_ID`. Unattended work needs Full access, where T3 Code's gate passes everything and
only the Symphony's guard remains: the other modes stopped each bash on a person (run, 2 per mode),
and `t3_pending_request`, T3 Code's MCP tool for answering a pending question, cannot approve a
permission request (read). Codex board agents: unknown, not tried. It rests on the refused outside
credential.

### The Symphony as an ACP agent that T3 Code starts

![A Symphony ACP agent, still to be built, that T3 Code starts per thread and that drives the real agent in an hc terminal; in red, claiming, review, worktrees, cards and board messages have no protocol place, and permission requests pass unseen in Full access.](merge-harness-seam/harness-acp-agent.svg)

A Symphony program on stdio, registered as a Local ACP command and started per thread, shows a board
agent's work as v1 updates and drives the real harness behind it, with a store that survives T3 Code
restarting it on every mode change. Its size is the evaluation's own class, thousands of lines; for
scale only, T3 Code's side of the same protocol is 12,467 lines
(`t3code/packages/provider-acp/src/server/adapter.ts`). Slash commands and forms reached the person
from a stub agent (run, 2); in Full access, a new thread's default, T3 Code approves permission
requests itself and draws nothing, so board decisions sent that way would pass silently (run).
Claiming, review, worktrees, cards and board messages have no protocol place (read); T3 Code
refused the stub's unknown extension requests with -32601 (run, 2). Codex board agents: unknown, not
tried.

### The Symphony's server as an ACP client, in place of terminals

![The Symphony's server, still to be built as an ACP client, starts every agent over stdio in place of terminals, with T3 Code not in their path; in red, no tool veto, no steering in v1, and agents end with the server.](merge-harness-seam/harness-acp-client.svg)

The server starts each agent over ACP (the Claude adapter, `omp acp`, pi through `pi-acp`, any local
command) and gets structured transcripts and permission and form requests, a stronger waiting state
than the screen (read). It loses agents outliving the server, terminal Go to session, steering in
v1, a veto on tool calls, hooks the agent does not load, and Codex's queue and steer paths (read).
No T3 Code file is touched, but v2 drops `session/load` and `session/set_mode`, which a v1 restore
would use, and each hosted agent churns on its own: `pi-acp` is 0.0.35 and third-party, oh-my-pi's
ACP code changed on the day read, and the Claude ACP adapter published 441 versions from 2026-03-26
to 2026-12-01 (read). Codex board agents: unknown, not tried.

### pi embedded as a library in one TypeScript server

The merged TypeScript server would call pi's SDK per agent and load Symphony hooks as in-process
extensions, on top of the port of the Symphony into T3 Code's server that backend option A already
is. Extensions would run unsandboxed in the server process; Claude Code's own loop, oh-my-pi (it
runs on Bun) and terminal components are lost; pi's SDK broke in 0.80.8 and `[Unreleased]` changes
how sessions open (read). Nothing was tried. Codex board agents: unknown, not tried.

### Board agents as T3 Code's own Claude threads

![Board agents as threads of T3 Code's own Claude driver, where a trial saw the Symphony's hooks run on all 32 tool calls, skills expand and the inbox deliver, driven from outside through T3 Code's MCP endpoint, a path still to be built whose credential was refused.](merge-harness-seam/harness-native.svg)

T3 Code starts Claude Code natively (or through claude-agent-acp, not run) and, passing no
`settingSources`, lets the Agent SDK load all settings. In the complement trial, which ran real
Claude Code turns under T3 Code's own driver (Haiku at low effort, one run of each step, the owner's
real home folder; [its method](../../product/analysis/merge-agent-sessions.md#the-complement-trial)) the project's
hooks ran on all 32 tool calls of two sessions, skills expanded, and a board message reached the
session through the native socket, shown only as "Background activity updated"; after the idle
release about 2 minutes after the turn (one observation, wall clock, loaded machine),
`t3 thread send` resumed it with `--resume`. In Supervised, in an untrusted folder, all 20 Bash
calls holding a board command met an approval; 3 of the 22 Bash calls of the executor session ran
with none, cause not established; the heartbeat hook was cancelled at its 10 s timeout in 3 of the 5
T3 Code turns that ran tools, on a heavily loaded machine with every hook going through the trial's
logging wrapper (the hook never refuses, so a timeout loses one heartbeat); every turn loaded the
owner's user-level Claude settings beside the project's; T3 Code wrote 9 checkpoint refs (git
references marking the files at each turn) into the project's repository. Codex board agents:
unknown, not tried. It rests on the refused outside credential.

### Claude under pi inside a T3 Code pi thread

The extension shape with a bridge such as pi-claude-bridge as pi's model provider, loaded by `-e`
with an Anthropic key in T3 Code's server environment or a Claude Code login in pi's home. The
bridge runs its own bundled Claude Code (2.1.321, not the installed 2.1.333), so that version
follows the bridge's releases (28 versions, 12 of them from 2026-08-09). T3 Code's gate and the
extension would see Claude's tool calls (read, not run); AskClaude runs its inner calls past both.
It loses what [Claude inside pi](#claude-inside-pi-or-oh-my-pi) lists and T3 Code's Claude views.
The vendor statements quoted above bear on it, with no reading here. Codex board agents: unknown,
not tried. It rests on the refused outside credential.

### The Symphony driving T3 Code from outside

The board starts and messages threads with `t3_thread_launch` and `t3_thread_send`, whatever harness
a thread runs. `delegate_task`, `create_threads`, `task_status` and `task_cancel` are hidden from
outside clients, `t3_pending_request` cannot approve, and T3 Code's MCP toolkits changed every week
(read). Only the 401 was shown. Codex board agents: unknown, not tried. It is the refused
credential itself.

### Where shapes combine

A Claude bridge can sit in a pi thread that carries the extension; three shapes need outside driving
to launch; the ACP agent could itself be a client to the real agents (an ACP draft, proxy chains,
describes such an agent); the ACP client can host oh-my-pi, `pi-acp` or claude-agent-acp; native
Claude threads and the extension could run side by side per role, not tried. A change sent upstream
meets T3 Code's CONTRIBUTING (`t3code/CONTRIBUTING.md:23`): "Things we are explicitly NOT interested
in (and we will auto close):", listing "New providers" (`:27`), "Architecture overhauls (extensions,
plugins, new connection methods)" (`:28`) and "Different auth methods" (`:30`); vouched contributors
"can also open a small, focused feature PR without a request. Everything else on the list above is
still closed: UI overhauls, new providers, architecture overhauls, source control, auth, and
platforms." (`:71-73`). Its provider guide adds "A dedicated driver requires a maintainer's explicit
decision to own that integration." (`t3code/docs/internals/03_providers.md:30-32`).

## The Symphony's needs of a harness

A code reading made for this evaluation, at `b28ecf796`, listed twenty points where the Symphony
touches a coding agent, numbered L1 to L20 in the table below. By what they depend on: some points
depend on Claude Code or Codex themselves (program names and flags, skills invoked by slash command,
the hook format, the inbox socket, `codex queue` (Codex's command that queues a message into a
running session), the permission-rule syntax, the Agent tool's `agent_id`); some on the hc terminal
(the start, the first message and its receipt, startup dialogs, BLOCKED (the board's notice that an
agent waits on a person), the reap and close, Go to session (the board's control that opens an
agent's session, here its terminal)); and only L17 and the `on_review` command of L18 (the command
the board runs when a task moves to review) on neither. One point can fall in both groups, so the
groups do not split the twenty. Liveness does not rest on the heartbeat alone: every board command
is a sign of life, and a recorder beats every 20 s during a recorded build or test.

The grades are the code reading's, at `b28ecf796`: "as is" means the column carries the point with
what exists, "work" that it carries it with new code (from tens of lines to thousands), "none" that
it has no place for it, and "as L11" that the point is graded as that row. The extension column
grades what a pi or oh-my-pi extension carries wherever pi runs, with the Symphony's own launcher
starting pi; the pi-thread column grades what T3 Code's pi driver offers when T3 Code starts pi;
the extension shape under T3 Code needs both read together. The last column says whether a trial
showed the point through T3 Code.

| # | Need | pi or oh-my-pi extension | ACP, the Symphony as client | T3 Code hosting a pi thread | T3 Code hosting Claude | Shown through T3 Code? |
|---|---|---|---|---|---|---|
| L1 | Launch | none: stays in the launcher, with pi cases | work: the client spawns | work: `t3_thread_launch`; no per-thread variable | work: the same | No: the outside probe got 401 |
| L2 | Session id | as is: `--session-id` | work: the agent chooses | work: a thread id | work: a thread id, `--resume` | Yes: kept across a mode change and a restart |
| L3 | Model and effort | as is: `--model`, `--thinking` | work: `session/set_config_option` | as is: `modelSelection` | as is | Not tried |
| L4 | Permission mode | work: a `tool_call` gate | work: `session/set_mode`, v1 only | work: three modes, restart on change | as is: `auto` maps to `auto` | Yes: per mode, 2 runs |
| L5 | First prompt | work: `/skill:work` | work: `session/prompt` | work: the launch message | as is: skills as slash commands | Partly: an oh-my-pi command once; `/skill:work` not tried |
| L6 | Startup dialogs | work: `--approve` or a trust handler (pi only) | as is: no screen | as is: `--approve` suggested | as is | Yes: once each way |
| L7 | Skills | work: trust-gated under RPC | work: as commands | work: launch arguments | as is | Partly: the `.pi/skills` copy loaded; which folders pi reads not shown (one name for three copies) |
| L8 | Allow rules | work: a deny list in `tool_call` | work: the client's policy, for what the agent asks | none per command: coarse modes | work: rules loaded, board commands still prompted | Claude: all 20 board Bash calls asked |
| L9 | Heartbeat | work: tool events; bash timeout in seconds | work: tool calls in the stream, no veto | work: an extension by `-e` | as is: hooks ran | Not for pi; Claude: all 32 tool calls |
| L10 | Memory guard | work: `{block: true, reason}` | none in general: the agent may ask | work: a guard extension | as is | Yes, to the model: 2 runs |
| L11 | Message into a running session | work: `sendMessage` behind a socket | work: `session/prompt`; no v1 steering | work: `t3_thread_send`; a turn an extension starts is kept on one path only | work: native socket while T3 Code keeps the process | Partly: through the extension's own HTTP inbox, reached the model, not shown; the board's `uds:` delivery not tried; Claude: one run |
| L12 | BLOCKED | work: `ui_prompt_*` (pi only) | work, stronger: the client gets the requests | as is for reading; cannot approve | as is for reading, same limit | To the person, yes; to the board not tried |
| L13 | Restore | as is: `--session` | work: `session/load` or resume | as is: threads persist | as is: `--resume` | Yes: after a graceful restart |
| L14 | Reap and close | work: `agent_settled` (pi only) | work: `session/close` | work: interrupt, archive | work: the same; 2-minute idle release | Yes: Stop sent `clear_queue` and `abort` |
| L15 | Go to session | as is, if pi runs in hc | none: no terminal | as is: the thread view | as is | Yes |
| L16 | Sub-agents per role | work: no `agent_id` | none for a client-started child | work: a launch per role | work: the same | oh-my-pi's task as one row |
| L17 | Builds and tests recorded | as is: environment inherited | as is | work: no per-thread variable | work: the same | Not tried |
| L18 | Reviews and the assessor | as L1, L5, L13, L16 | as L1, L5, L13 | work: a launch per role | work: as L1, L16 | Claude: the review skill expanded once |
| L19 | Owner chat | as L11 | as L11 | as L11 | as L11 | as L11 |
| L20 | Token usage | as is: `message_end` usage | work: context occupancy only | as is | as is; the board's count partial | oh-my-pi's stored, not drawn |

| Column, counted without rows graded "as" another | As is | Work | None | Scores the shape |
|---|---|---|---|---|
| pi or oh-my-pi extension (18 rows) | 6 | 11 | 1: L1 | the extension and Claude under pi, read with the pi-thread row |
| ACP, the Symphony as client (18) | 2 | 13 | 3: L10, L15, L16 | the ACP client |
| T3 Code hosting a pi thread (19) | 6 | 12 | 1: L8 | the extension and Claude under pi, read with the extension row |
| T3 Code hosting Claude (19) | 11 | 8 | 0 | native Claude threads |

A point "with work" can need tens of lines or thousands, so these counts say how many points need
work, not how much.

In the cells, `agent_settled` and `ui_prompt_*` are the pi events for a settled turn and an open
dialog that oh-my-pi lacks, `t3_thread_launch` and `t3_thread_send` are T3 Code's MCP tools for
starting and messaging a thread, and `uds:` is the board's delivery of a message over a local
socket. No code reading graded the ACP-agent shape, pi embedded or outside driving; outside driving
is the launch path both T3 Code columns assume (L1, L11, L14, L16, L18).

The extension's parts, each with the code reading's size class, sum to about 300 to 2,500 lines, an
estimate and not a count. The low end takes each part near the size of the pi example it resembles,
with the guard calling `symphony hook memory-guard`, and leaves out the optional board tools; the
high end ports the guard to TypeScript, puts the inbox in the hundreds and adds questions to the
owner and the board tools. Sub-agents per role are left out of the sum: the code reading would take
them from T3 Code's thread launch or oh-my-pi's task tool rather than write them.

| Part | Size class | Part | Size class |
|---|---|---|---|
| Binding and identity | tens | Skills and trust under RPC | tens |
| Heartbeat, plus a board-side entry unless the extension hands the hook a Claude Code event | hundreds | Waiting report | tens |
| Guard | hundreds, or tens calling `symphony hook memory-guard` | Settled report | tens |
| Inbox | tens to hundreds | Questions to the owner, if needed | tens |
| Board tools (optional) | hundreds | Sub-agents per role (left out; not recommended by the code reading) | thousands |

For a pi it starts in an hc terminal, the Symphony holds the launcher's side of these points: a pi
command line with `--approve` (`crates/tasks/src/launch/mod.rs:874-893`) and a `/skill:work` first
prompt (`:594`), pi cases in `agent_of` and `agent_kind`, the launcher's functions that tell which
agent program a task runs (`:621-629`, `:651-663`), restore
(`crates/tasks/src/launch/restore.rs:309-310`), hc's agent check
(`crates/tasks/src/launch/hc.rs:565-589`), a launch counted taken once hc says the pi works or is
done (`crates/tasks/src/launch/startup.rs:86`, `:170`), the idle sweep
(`docs/operations/PI.md:76-78`) and its tokens, read from pi's session file
(`crates/tasks/src/usage/pi.rs:1-4`). Its extension, 234 lines (`wc -l`), hands each tool call to
`symphony hook tasks-beat` as the Claude Code event that hook reads
(`crates/symphony/shipped/pi/symphony.ts:10-17`, `crates/symphony/src/init.rs:129`), and takes the
board's messages on a socket (`crates/symphony/shipped/pi/symphony.ts:18-24`). The guard is not in
it: it would move into the extension in place of `MEMORY_GUARD`
(`crates/symphony/src/init.rs:143`), with the waiting and settled reports. Under any shape the hc
and Herdr terminal parts and the Claude Code specifics would not move: hook JSON, transcript paths,
the inbox envelope, the allow rules (`crates/symphony/src/init.rs:174`), `--permission-mode auto`
(`crates/tasks/src/launch/mod.rs:96`), `/NAME` invocation and `agent_id`.

## Paperclip’s use of ACP

Paperclip at `7636441c46` offers a second example of the Agent Client Protocol boundary. Its
older server adapter can invoke Claude through ACP. On the tested Mac a fresh Claude agent used
the separate Paperclip Runner by default. The default-path trial exercised both paths with a
loopback model stub, acpx 0.22.0 and claude-agent-acp 0.73.0. A transport that carries a turn
does not identify who assigns a board role, records a decision or grants an agent access to a
project. Those obligations still belong to the host application. This comparison did not exercise
Pi inside Paperclip or run a Symphony board agent through Paperclip.
[Agent execution](../../product/analysis/paperclip-evaluation.md#how-its-agents-are-driven) and
[ACP trial](../../product/analysis/paperclip-evaluation.md#paperclip-cost-default).

## Added harness transports in the checked forks

Foredeck adds Devin CLI over ACP and a separate optional Devin Cloud adapter. ArturLauche adds
Cline ACP and a default-off Freebuff terminal transport; Freebuff supplies text turns without
structured tools, approvals or resumable conversations. Dedicated Devin, Copilot and DeepSeek
adapters in other forks are additional transport implementations with provider software and
configuration prerequisites. The comparison read them as source and ran none.
[Foredeck's cloud adapter](https://github.com/artembatutin/foredeck-t3code/blob/9403ba0e9f375b77f2e12fd644b7af51145b7b52/apps/server/src/fd/devin-cloud/adapter.ts)
and
[the harness comparison](../../product/analysis/orchestration-landscape-forks.md#6-direct-support-for-several-harnesses)
.

An adapter can retain a remote session without preserving a pending approval or delivering a
Symphony callback after idle release. Neither its provider name nor ACP conformance establishes
native Claude workflow parity, permission-hook equivalence or board-agent restart safety.
Paperclip's ACP client and Runner remain separate from the adapter it drives. The existing pi,
bridge and ACP trials retain their stated bounds; these source additions change no earlier Pi
board-agent or subscription verdict.

## What this seam would and would not give the merge

Set against T3 Code hosting Claude Code and Codex natively, and against terminals as today:

- **What it gives.** A place inside a harness T3 Code already drives for the heartbeat, guard,
  messages and waiting state, with only T3 Code's settings changed (the extension and
  Claude-under-pi shapes), and a guard that runs after T3 Code's own approval (run, 2).
- **What it loses of Claude Code.** Claude Code's own loop, in every shape where pi or oh-my-pi runs
  the loop (it survives only inside one AskClaude tool call, past T3 Code's gate and the guard).
  Native Claude threads, the ACP client hosting claude-agent-acp and the ACP agent driving a real
  Claude Code behind it keep it.
- **What it rests on.** For launch and reap in the extension, Claude-under-pi and native shapes, an
  outside credential no trial has shown ([not established](#not-established)); for unattended pi
  work, Full access; and pi's or oh-my-pi's extension interface, T3 Code's pi driver or ACP code
  and, for Claude, a bridge's releases.
- **What no trial showed.** Codex board agents, several agents at once, a working outside
  credential, a real model through pi under T3 Code (one scratch task ran pi on a Claude model
  through pi-claude-bridge in an hc terminal,
  `docs/engineering/analysis/pi-as-a-board-agent.md:317-361`).

**For the hosting card.** [Which program hosts the board's
agents](../../product/analysis/merge-agent-sessions.md#the-choice) approves A: open the agent's T3
thread from its task to watch tools, answer questions, approve actions and steer it. The first
stage keeps the terminal launcher; recovery and permissions remain unproved migration requirements.
For a pi thread, the evidence is: T3 Code still releases an idle pi, after 30 minutes rather than 2,
and the extension's inbox closes then (read); T3 Code's modes give no per-command allow rules,
though the extension's guard could carry a deny list (read); a stop of the server with a catchable
signal ended pi, as the card's first cost says of a Claude agent, and after the restart the thread
continued the same pi session file (run, 2); a hard kill was not tried. Of the shapes that keep
agents out of T3 Code's threads, the Symphony's server as an ACP client loses agents outliving the
server (read), and the Symphony as an ACP agent keeps the real agent in an hc terminal behind a
program T3 Code starts.

**For the fork card.** [How a fork is held](merge-upstream-tracking.md#the-choice) weighs the cost of
editing T3 Code's files. The extension, ACP-agent and Claude-under-pi shapes change only T3 Code's
settings, and native Claude threads, outside driving and the ACP client change nothing of T3 Code;
pi embedded in the server changes T3 Code's code. But the extension is not built, and the
extension, Claude-under-pi, native and outside-driving shapes rest on the refused outside
credential. A change sent upstream meets T3 Code's contribution rules, quoted under [Where shapes
combine](#where-shapes-combine).

## How it was measured

All three trials and every code reading are of 2026-12-01: T3 Code `ec128fa4f9` on Node v26.13.1; pi
1.7.0; oh-my-pi 19.4.0, build `b28a3d93`, 250,465,584 bytes; pi-claude-bridge 0.13.2 with Claude
Code 2.1.321 bundled; in the probe pi-claude-agent-sdk 0.12.1, omp-claude-bridge (git 299a1de),
po-claude-bridge 0.1.1-alpha.197, pi-claude-bridge 0.13.2, the scoped fork 0.2.1 and
pi-claude-subscription 0.2.4, with Claude Code 2.1.141, 2.1.306 and 2.1.321. Versions, release
counts and download counts are as read that day and move weekly. Every model answer in the three
trials came from a loopback stub with scripted tool calls; no real model, account, sign-in or key
was used (the only key was the word "stub"). The machine had a load average of 40 to 250, so every
wall-clock time is labelled. Each of the three trials was checked independently against its raw
data, audited twice against what it was asked, corrected where the audits found fault, and the
corrections checked again (checked, audited twice, repaired, the repair checked).

### pi under T3 Code

**Question.** Does T3 Code drive pi, and what of a pi extension reaches a person through it?

**Method.** A scratch pi home and a fixture project with a `.pi` extension, `board-probe` (a tool, a
guard on `tool_call`, a question and an inbox of its own on an HTTP port), and one skill copied in
three folders under one name; an OpenAI-format stub for pi and an Anthropic-format stub for Claude
Code; a recording wrapper around pi; the T3 Code server and pi in a sandbox refusing the network
except loopback, the T3 Code server given a scratch home folder as well as a scratch data folder
(T3 Code's `--base-dir`), unlike most of the evaluation's trials, whose servers ran under the real
home folder of the account; the test browser outside it. Run counts: each behaviour twice, the
trust comparison once each way, enabling pi in the UI once, rewind 3 (keep-changes 1, worktree
revert 2).

| Feature | Works | Shown as | Lost | Runs |
|---|---|---|---|---|
| Streamed text | yes | assistant text | — | 2 |
| Reasoning | yes | a collapsed "Worked for" row with the reasoning inside | not inline while streaming | 2 |
| Shell and modes | yes | inline approval card Decline / Approve / More; sidebar Approval badge; read-only tools pass; Full access asks nothing | a mode change restarts pi | 6 |
| Write and edit | partly | approval card; "Changed 1 file" row; diff seen only in the Changes panel (item inspector not opened) | inline diff in the chat row; T3 Code's per-call "Open diff" not looked at | 4 |
| Extension tool | yes | approval card "Board_ping" and result text | — | 2 |
| Extension guard | partly | T3 Code's approval, then "Ran 1 command" with no block mark in the chat row seen (adapter records failed) | blocked marker in the chat row; double gate | 2 |
| Extension question | yes | Question card, options plus free text; sidebar Input badge | — | 2 |
| Extension command and skills | partly | "/" and "$" menu entries; the command runs; the `.pi/skills` copy wins the name | custom message not drawn | 4 |
| T3 Code MCP tool | yes | "T3 Listed projects" row, no approval | — | 2 |
| Message from outside | partly | CLI: an Agent chip or queued bubble; extension inbox: "Background activity updated" and the reply | user text the extension sends is not drawn | 9 |
| Stop | yes | "Run interrupted · Stopped by user"; pi gone within about 0.6 s of the click (file times, wall clock, loaded machine) | pi relaunched next turn; queue clearing not exercised | 2 |
| Server restart | yes | the same thread continues after a graceful stop and restart | pending approvals (read, not tested); a hard kill not tried | 2 |
| Rewind and revert | partly | "Edit from here" dialog, then pi `fork` | file revert only in worktree threads | 3 |
| The extension in pi alone | partly | JSON events | the question has no UI in `--mode json`; interactive mode not run | 6 |
| Claude Code through pi-claude-bridge under T3 Code | yes, on the stub, text reply only | an ordinary pi thread on "Haiku 4.5 (latest)" | needs an environment key or a Claude login; 15 of 17 bridge ids equal native ids; tool calls, permissions and sign-in not tested | 4 |

**Not done.** Claude Code tool calls through the bridge and their approval (read in the bridge's
code, not run); the bridge with a real login or key; extension `input`, `editor` and `notify`;
whether pending approvals survive a restart (read, not tested); a hard kill of the server; T3 Code's
item inspector; trust routes other than `--approve` and the Welcome-page route; a fixture with
distinct skill names; pi's interactive terminal mode; light theme and other sizes; oh-my-pi and
`pi-acp`.

**Limits and rule breaks the independent check records.** T3 Code's "Authenticated" status meant its
probe found the stub's model, not a sign-in. The browser ran outside the sandbox; two deliberate
control requests to an outside host were made; `/bin/ps` was allowed to run outside the profile; the
pi-alone command lines were not kept. The stubs ran outside the sandbox too, and loopback to every
local port stayed open. A bridged tool call reaching pi's `tool_call` event is read in
pi-claude-bridge `src/index.ts:1003-1009`, not run, and whether Claude Code's MCP call times out
while T3 Code's approval card waits is not settled.

### oh-my-pi and a stub agent over ACP

**Question.** What does T3 Code send an ACP agent, what does it draw, how does an unlisted agent get
in, and how does oh-my-pi behave under it?

**Method.** A stub ACP agent of the trial's own (protocol 1), and oh-my-pi 19.4.0 behind a wrapper
named `omp`; a stub model forcing one tool per turn (58 saved requests: 51 oh-my-pi main requests
under T3 Code, 2 sub-agent calls, 2 oh-my-pi alone in print mode, 3 model-list reads); the agents in
a no-network sandbox, the T3 Code server and the browser outside it, the T3 Code server given a
scratch home folder as well as a scratch data folder (T3 Code's `--base-dir`). Most steps ran
twice.

What T3 Code sends (run): `initialize` with protocol 2, client `t3-code 0.0.0`, file and terminal
capabilities false, form and URL elicitation; at each server start an auth probe and a test probe
(`set_config_option` in 3 of 11 test probes); `authenticate` not sent, though Sign in was never
pressed; `session/new` with the working folder and one stdio MCP server `t3-code`, the endpoint and
a bearer in the agent's environment; a first prompt of two text blocks (5,649 and 1,665 characters,
counted in `data/c-first-prompt-cli.json`); cancel as `session/cancel`; after an idle restart,
`session/load` with the same id (once for the stub, once for oh-my-pi).

| Stub agent sends | Works | T3 Code shows | Runs |
|---|---|---|---|
| `agent_message_chunk` | yes | one assistant message | 2 |
| `agent_thought_chunk` | yes | a thought row inside the "Worked for" group | 2 |
| `tool_call` execute | yes | a command row | 2 |
| `tool_call` edit with a diff | partly | "Changed 1 file" and header Changes +1 −1; the diff body not checked | 2 |
| `plan` | yes | "Tasks 1/3 · Change the code" | 2 |
| `available_commands_update` | yes | slash menu entries after T3 Code's own | 2 |
| `current_mode_update` | partly | reflected in the composer in one run of two | 2 |
| modes and a model option | yes | model list, Mode submenu, Permissions footer | 1 |
| permission request, Full access | yes | nothing; allow-once by T3 Code in 19-87 ms (six answers: 19, 25, 34, 35, 64, 87 ms; wall clock, loaded machine) | 2 |
| permission request, Supervised | yes | Decline / Approve / More; the agent's names not shown | 2 |
| form of oh-my-pi's expected shape | yes | "Input requested" card | 2 |
| form, plain list of choices | yes | the same card; answered once, cancelled once by Stop | 1 |
| `fs/*`, `terminal/create` | no | refused with -32601 | 2 |
| `usage_update` | partly | stored, not drawn in the thread view | 2 |
| unknown update kind, extension notification and request | no | nothing drawn for these protocol-1 agents; -32601 for the request | 2 |
| session title | partly | stored, not drawn; sidebar title unchanged | 2 |
| cancel | yes | "Run interrupted · Stopped by user" | 2 |
| restart while idle | yes | the thread continues; `session/load` | 1 |
| T3 Code's MCP tools through the bridge | yes | 81 tools; `t3_project_list` returned the projects | 2 |

| oh-my-pi under T3 Code | Works | Seen | Runs |
|---|---|---|---|
| text turn | yes | assistant message | 2 |
| bash approval, Full access | yes | allow-once by T3 Code (34 ms, 87 ms, wall clock, loaded machine), nothing drawn | 2 |
| bash approval, Supervised | yes | Decline / Approve drawn; allowed after 89.5 s, rejected after 48.9 s (wall clock, loaded machine) | 1 |
| bash approval, Auto-accept edits | yes | Decline / Approve drawn; allowed after 70.3 s (wall clock, loaded machine) | 1 |
| write in Supervised | no | written with no permission request; 4 writes in all, 0 requests (Full access 2, Supervised 1, Auto-accept edits 1) | 1 |
| a `.claude` PreToolUse hook | no | never ran; oh-my-pi reads no Claude Code hook (read) | 2 |
| ask form | partly | T3 Code's generic card; its oh-my-pi adapter does not match | 2 |
| todo as plan | yes | "Tasks 0/3" | 2 |
| task sub-agent | partly | one "Task" row; oh-my-pi streams no sub-agent steps | 2 |
| slash command | yes | the project's command and skill in the menu; the command's text reached the model | 1 |
| T3 Code's MCP tools | partly | offered as bash-run commands from the second request (49 of 51), never called | 2 |
| the project's `.mcp.json` server | no | in 0 of 51 requests; off in oh-my-pi's ACP mode (read) | 2 |
| cancel | yes | "Run interrupted · Stopped by user" | 2 |
| restart and resume | yes | `session/load` with the same id | 1 |

The routes table is in [T3 Code and ACP](#t3-code-and-acp). **Run once:** routes 2 and 3, the stub
restart, the oh-my-pi restart, oh-my-pi's bash approval in Supervised and in Auto-accept edits, its
write in Supervised, the slash command and the plain-list form. **Outside requests:** T3 Code's
server and the test browser ran outside the sandbox; the server fetched the public ACP registry at
least twice, the browser fetched 37 registry icons, 61 Chrome autofill responses and a connection to
a Google accounts host; nothing saved shows owner data in them. Other limits: results are protocol
observations, not model behaviour; oh-my-pi's handling depends on the executable name `omp`; its
permission behaviour was seen on default settings only; the Thread Details panel was not opened.

### oh-my-pi with Claude Agent SDK bridges

**Question.** Does Claude run under oh-my-pi through a Claude Agent SDK bridge, and then under T3
Code?

**Method.** The six packages installed with `--ignore-scripts` from a scratch home; each loaded
twice in oh-my-pi; shims of at most 10 lines in throwaway copies only; a not-found stand-in for the
macOS security tool; one T3 Code thread over ACP, its server run outside the sandbox and given a
scratch home folder as well as a scratch data folder (T3 Code's `--base-dir`); a stub model only.

| What | Happened | n |
|---|---|---|
| Baseline: oh-my-pi alone, its Anthropic provider pointed at the stub | text reply, oh-my-pi's own 13,715-character system prompt and 11 tools; a tool prompt ran bash in oh-my-pi | text 2, tool 2 |
| pi-claude-agent-sdk 0.12.1, unmodified | loads, 18 models; every prompt ends `registry.getProviderAuth is not a function`, 0 requests | load 2, text 2, tool 2 |
| omp-claude-bridge, unmodified | does not load: imports `pi-tui`, refused since 19.2.0 | 2 |
| po-claude-bridge, unmodified | does not load: imports `pi-tui` | 2 |
| pi-claude-bridge 0.13.2, unmodified | does not load: missing export `ToolCallArgumentsStream` | 2 |
| The scoped fork 0.2.1, unmodified | does not load: package `pi-telemetry` not found (cause inferred) | 2 |
| pi-claude-subscription 0.2.4, unmodified | does not load: missing export `renderSystemMessageUpdate` | 2 |
| pi-claude-agent-sdk with a 7-line shim | text and tool turns through claude-cli/2.1.321 with the Agent SDK preset prompt; oh-my-pi's bash ran the tool; API-key path to a stub only | text 2, tool 2 |
| omp-claude-bridge and po-claude-bridge with 2-line shims | loaded once each (8 and 13 models); text and tool turns through claude-cli/2.1.141 and 2.1.306, with the keychain stand-in; two early omp-claude-bridge runs failed before the stand-in existed | 4 succeeded each |
| pi-claude-bridge with a shim | still failed (a missing module, then `r.startsWith is not a function`); stopped past the 10-line limit; 0 requests | load 3, prompts 6 |
| pi-claude-subscription with a shim | loads; both text prompts fail "Not logged in"; it closes the API-key path; 0 requests | load 4 (2 failed), text 2 |
| Chain with an unmodified package | not run: no package passed the load-and-prompt step | 0 |
| Chain, shimmed omp-claude-bridge, one T3 Code thread | text replies; the tool row drawn and the result reply shown; T3 Code's instructions in the first user message; 12 tools in every tools array, all oh-my-pi's; from the second turn 7 of 8 requests listed T3 Code's 81 tools as bash-run commands; none called | text 2, tool 3, 8 requests |
| Who runs the tool, who answers | oh-my-pi asks permission and runs the command; Full access answered by T3 Code in 38 and 13 ms; Supervised approved by the probe's script after 2,080 ms (all wall clock, loaded machine); a decline never sent | Full access 2, Supervised 1 |
| Model menu | the menu's label is the probe's own display name on all 30 entries; the menu does not name each entry's provider | 1 |
| First attempts under T3 Code | two thread starts exited with code 1: T3 Code passes its own PATH | 2 |

**Figures that held under the independent check.** Packages that load unmodified: 1 of 6. Packages
that complete a prompt unmodified: 0 of 6. Shim sizes: 7, 2 and 2 lines. The stub's log: 45 lines,
of which 32 are model requests (9 HEAD, 4 GET). T3 Code's automatic answers in Full access: 38 and
13 ms (n=2, wall clock, loaded machine). CPU seconds at stop, on the loaded machine, come only from
two failed thread starts and a one-turn session (2.80, 2.67 and 2.62 CPU s; the T3 Code server 23.1
CPU s); no cost per working turn was measured.

**What the run replaced.** Before the probe, the code reading of oh-my-pi had inferred six
failures from the packages' imports and symbols. The probe ran five of them: all five failed to
load, four as inferred and the scoped fork earlier, at a missing package, before the symbol the
code reading named; pi-claude-tether was not loaded and its failure stays inferred. An audit had
left pi-claude-agent-sdk's loading open: it loads, then fails before any request.

**Not done.** The chain with an unmodified package; the chain with pi-claude-agent-sdk, even
shimmed; a decline; a call of a T3 Code tool through oh-my-pi's bash; a shim for the scoped fork;
pi-claude-bridge past 12 diff lines; pi-claude-subscription past "Not logged in"; second shimmed
load listings of the omp and po bridges; po-claude-bridge without the stand-in; Claude Code 2.1.141
with the real keychain.

**Outside requests.** One download of the public oh-my-pi binary; 7 anonymous npm invocations with
`--ignore-scripts`; every sandboxed program limited to loopback; the T3 Code server and the headless
browser ran outside the sandbox, their traffic not captured. The sandbox's refusal of outside
requests was tested with curl and node only. The packages were not read whole: their entry,
provider registration and child-environment code were read, and their spawn, network and write
calls scanned.

The borrowed complement trial, in which Claude Code itself ran under T3 Code's own Claude driver, is
owned by [the agent-sessions document](../../product/analysis/merge-agent-sessions.md#the-complement-trial).
The code readings behind every "read" (T3 Code's pi driver and ACP code, pi, oh-my-pi, the ACP
protocol, the Claude-under-pi packages and the Symphony's needs) were made from code at the commits
above, each audited and repaired, nothing run.

The Symphony's code and documents were read at `b28ecf796` and checked again at `b67d872b2`, 100
commits later: every line citation of the repository is numbered at `b67d872b2`, and each statement
about the Symphony holds there. The trials ran against `b28ecf796` or the installed release, as each
says, and their figures were not taken again.

## Not established

The first six decide whether any shape could work at all; the rest are narrower.

1. **A working credential for T3 Code's outside MCP endpoint.** 401 with no token and with a
   session token from T3 Code's `auth session issue`, one probe each; the extension, native-Claude,
   Claude-under-pi and outside-driving shapes rest on it. Follow T3 Code's outside-agents setup and
   repeat the probe.
2. **A real model and a real sign-in through any of these routes.** Every answer on this page was a
   stub's; outside T3 Code, one scratch task ran pi on a Claude model through pi-claude-bridge on
   the machine's own `claude` sign-in (`docs/engineering/analysis/pi-as-a-board-agent.md:317-361`).
   A run with a real model would settle behaviour; this document says nothing about quality or
   latency.
3. **Billing of any route, and whether any route is permitted under Anthropic's terms**, pi's and
   oh-my-pi's own Anthropic sign-in included. Not settled by code; the vendor's pages are quoted,
   and this page gives them no reading.
4. **The Symphony extension in a T3 Code pi thread** (binding, heartbeat, guard, inbox, settled
   report). Not built for a T3 Code pi thread and never run under T3 Code; the Symphony's extension
   for a pi it starts in an hc terminal carries only the heartbeat and board messages
   (`crates/symphony/shipped/pi/symphony.ts:1-23`). Build the rest and run it in a T3 Code pi
   thread against a scratch board.
5. **Codex board agents under any shape.** T3 Code's Codex driver, `codex-acp` and Codex under pi
   are all untried. Run a board agent on each.
6. **Several board agents at once.** One process per thread, a restart on every mode change, and the
   30-minute or 2-minute idle release against the board's liveness. Run several.
7. **Whether the unscoped `pi-claude-cli` of statement 51 and `@saccolabs/pi-claude-cli` are one
   package.** Compare the published packages.
8. **Calling a T3 Code tool listed as an oh-my-pi bash command.** Tried neither in the probe nor in
   the ACP trial. Ask the model to call one.
9. **The literal chain with pi-claude-agent-sdk under T3 Code.** Not run, even shimmed. A published
   fix of its `getProviderAuth` call, then a run, would settle it.
10. **A decline in the oh-my-pi chain.** Never sent; the one Supervised approval was a script's.
    Send one.
11. **The omp and po bridges with the real macOS keychain.** Every successful run had the stand-in.
    Run them without it.
12. **Whether any bridge gets a fix for oh-my-pi's API**, and pi-claude-tether in oh-my-pi (not
    loaded). Load a published version.
13. **pi over ACP (`pi-acp`) under T3 Code.** Run it as a Local ACP command: handshake, MCP through
    the fallback, permissions, thoughts.
14. **claude-agent-acp under T3 Code.** Whether its v2 frames decode on T3 Code's alpha.3 types,
    whether MCP over ACP mismatches, whether project hooks run and the messaging socket is exposed.
    Run it as a registry agent.
15. **Claude tool calls, permissions and a sign-in through pi-claude-bridge under T3 Code.** Only a
    stub text reply ran. A stub that returns a tool call would settle the first two; whether Claude
    Code's MCP call times out while T3 Code's approval card waits would come out of the same run.
16. **Steering a message into a running pi thread.** No checked result. Send one mid-turn.
17. **oh-my-pi's mid-turn prompt cancelling the turn under T3 Code.** Read, not run. Send one.
18. **oh-my-pi's approval settings and whether any makes `write` ask.** Read them through and run.
19. **A hard kill of T3 Code's server and what happens to pi children.** Only a graceful stop ran.
20. **oh-my-pi through T3 Code's pi driver** (its binary path setting). Run it.
21. **BLOCKED, the idle sweep and the first-message receipt for a pi the board launched.** hc
    reports pi's state, blocked on a question included
    (`docs/engineering/analysis/pi-as-a-board-agent.md:277-279`); the board reads a terminal hc
    names `pi` as pi's (`crates/tasks/src/launch/hc.rs:565-589`), its pane watch says BLOCKED for
    an overseen terminal that waits on a question (`crates/tasks/src/cli/attach/panes.rs:1-3`), a
    launch counts as taken once hc says the pi works or is done
    (`crates/tasks/src/launch/startup.rs:86`, `:170`), and the idle sweep takes a pi's conversation
    as it takes the others' (`docs/operations/PI.md:76-78`). Read, not run here. Launch a pi that
    waits on a question, and one left idle.
22. **Which T3 Code MCP tools an ACP agent may call.** The access file was not read.
23. **The "Open diff" inspector for a pi edit, and the item inspector for a guard-blocked call.**
    Open them.
24. **Whether a T3-started pi reads the Symphony's `.agents/skills`.** By code yes once trusted; not
    shown. A pi the board starts with `--approve` in an hc terminal reads them
    (`docs/operations/PI.md:40-42`, `:55`), and a test holds every shipped skill's front matter to
    the strict YAML pi reads (`crates/symphony/tests/hooks/skill_front_matter.rs:1-6`). A fixture
    with distinct skill names would settle it.
25. **Trusting the folder for Claude threads.** Whether it removes the board-command prompts. Trust
    the folder and rerun.
26. **The size of every shape but the extension**, and the extension's own (an estimate). Building
    them would settle it.
27. **The Claude-under-pi packages seen and not read**, at least nine, among them `pi-claude-acp`
    and `pi-claude-bridge-askclaude`. Read them.
28. **The official Rust ACP runtime's size**, the multi-client session proposal, and ACP steering
    and queueing, which live outside the repository read. Read them.
29. **How long any of this holds.** oh-my-pi's ACP code changed on the day read, and pi's
    `[Unreleased]` holds two breaking entries. Re-read at the next release.
30. **What the omp and po bridges load with `appendSystemPrompt` on**, their default: they pass no
    `settingSources`, and the code does not settle what their Agent SDK then loads. Run one with a
    project hook.
