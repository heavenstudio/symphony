# Pi as a board agent

Whether Pi, the coding agent at pi.dev, and oh-my-pi, a fork of it, can be a Symphony board
agent: started in a Herdr terminal as Claude Code and Codex are, carrying the board by a skill, a
handle, a heartbeat and a native callback, and running on a Claude subscription through the
pi-claude-agent-sdk extension. Read from the sources at the commits named, and tried on a scratch
board, a private port and a stand-in model on 2026-12-01, on an Apple Silicon Mac shared with other
agents. Its first step is built: the Symphony's Pi extension, which `symphony init` installs where a
project turns Pi on ([Pi](../../operations/PI.md)), tried on a Claude model the same day
([a real trial](#a-real-trial-on-a-claude-model)).

The board task `docs/t3code-merge-evaluation` (its item 13) reads Pi and oh-my-pi as a harness for
T3 Code: its Pi driver over RPC, the Agent Client Protocol, and a provider as the join between two
backends. This document is the board-agent side only and does not repeat that part.

## The result

Pi can be a board agent with no change to the board's protocol. What it lacks is installed beside
it, in one extension of about 100 lines; what the board lacks is a third kind in `crates/tasks`.

- **It carried a scratch task.** Its bash tool ran `just tasks show`, `claim`, `callback` and
  `say … --as HANDLE` on a scratch board, and the posts reached the thread
  ([board commands](#board-commands)).
- **A skill is its prompt**, as `/skill:work SLUG HANDLE`, from the project's `.agents/skills/`.
  Pi refused three of the nine shipped skills, `work`, `review-task` and `task-orchestrator`, on
  their YAML until 9db1e1ff6 quoted their descriptions, and the real trial loaded all nine; it
  never reads `.claude/skills/` ([a skill as the prompt](#a-skill-as-the-prompt)).
- **The heartbeat and the board's messages work through an extension**, made of Pi's public API
  alone: each tool call goes to `symphony hook tasks-beat` as a Claude Code event, and a socket
  takes the board's own Claude envelope. A message reached the model as a new turn when Pi was
  idle, and after the running tool call when it was working
  ([the heartbeat](#the-heartbeat), [a board message while it works](#a-board-message-while-it-works)).
- **It resumes by its id.** The launcher can choose the id (`--session-id`), as it does for Claude
  Code, and `--session ID` reopens the conversation ([resumed by its id](#resumed-by-its-id)).
- **Herdr already reads it.** hc 0.1.22 names the terminal's app `pi` and says working, done or
  blocked, with the question it waits on ([Herdr's reading](#herdrs-reading-of-its-state)).
- **The board counts none of its tokens.** Pi writes each turn's tokens and a cost into its session
  file; the board's reader takes Claude Code's transcript format only ([tokens and cost](#tokens-and-cost)).
- **The subscription is unclear.** The extension named signs in through Pi's own login and keeps
  the token in Pi's file; Anthropic's pages, quoted [below](#the-claude-subscription), acknowledge
  Agent SDK and third-party use of a plan's limits and also reserve plan sign-in for Anthropic's
  own applications. The first trial ran on a stand-in model; the second ran through pi-claude-bridge,
  as decided ([a real trial](#a-real-trial-on-a-claude-model)).
- **On Claude models it adds little.** Through the extension, Claude Code answers every turn
  with its own tools turned off: Pi's four tools stand in for them, with no subagents, no
  background commands and no permission check. What Pi adds is other providers' models under one
  harness ([beside Claude Code and Codex](#beside-claude-code-and-codex)).

- [r] **pi-board-agent** — Should the board take Pi as a third kind of agent, beside Claude Code and Codex? Tried with a stand-in model, Pi carried a scratch task: board commands, a skill as its prompt, a heartbeat and board messages through one small extension, a resume by its id, and Herdr seeing when it waits on you. On Claude models it runs Claude Code underneath with Claude Code's own tools turned off, so it adds no model and loses subagents, background commands and the permission check; it adds other providers' models under one harness, as Codex already does for GPT. A: yes, as an opt-in kind behind its own switch, starting with **pi-first-step**. B: not now; nothing is built, and this document says what would change that. Recommended: B. Approve and say A or B in the note, or comment. [[analysis/pi-as-a-board-agent#The result]]
  [2026-12-01 12:40] agent — Posted for the board task `docs/pi-as-a-board-agent`.

    **What was tried.** Pi 1.7.0 from npm in a scratch folder, on a scratch board and a stand-in model on a private loopback port, in an hc terminal of its own. No sign-in, nothing global, and no real model turn; that is **pi-claude-subscription**.

    **A, yes.** A third kind beside the two, off by default, under the switch each agent already has. On Claude models every turn still goes through Claude Code, on the same plan limits. The board gains models no other kind gives (Gemini, DeepSeek, local ones), and an agent whose extension carries its heartbeat and its messages in one file. It costs the work the first-step card names, and an agent with no subagents, no background commands and no permission gate: every command it runs, it runs.

    **B, not now.** The board stays on Claude Code and Codex. Pi on a Claude model is Claude Code with fewer tools, and GPT is Codex's. One fix stands either way: the descriptions of the three skills Pi refuses are not valid YAML, which an Agent Skills frontmatter is.

    **What would change B.** A role that wants a model neither Claude Code nor Codex runs, or the T3 Code evaluation choosing Pi as the harness its client drives.

    **Earlier verdicts checked.** **settings-agent-off** (approved, A) makes off refuse a launch; a third kind would take a third switch under it and does not change that choice. RULES.md `workflow/claude-first-agents` makes this repository's executors and reviewers Claude; Pi through the extension keeps Claude as the model, so it decides neither option. No card asks about a third harness.
  [2026-12-01 16:36] owner · approved — A
  [2026-12-01 16:39] agent — Taken: Pi becomes a third kind, opt-in behind its own switch and off by default. Nothing is built yet: what lands first is **pi-first-step**, and no Pi agent takes a real turn on your Claude plan until **pi-claude-subscription** is answered.
  [2026-12-01 16:39] agent · resolved

## What each is

Read in each repository at the commit named, on 2026-12-01; licences are each repository's.

| | what it is | licence | how alive |
|---|---|---|---|
| **Pi**, [earendil-works/pi](https://github.com/earendil-works/pi) at v1.7.0, `fb0fe823` | Earendil Inc.'s coding agent (`@earendil-works/pi-coding-agent`): a Node CLI with a terminal UI, print, JSON and RPC modes, an SDK, and TypeScript extensions; Node 22.19 or later. `badlogic/pi-mono` now leads to this repository. | MIT | releases 1.5.2, 1.6.0, 1.6.1 and 1.7.0 between 2026-11-10 and 2026-11-27; 320 open issues |
| **oh-my-pi**, [can1357/oh-my-pi](https://github.com/can1357/oh-my-pi) at `211e18d9` (v19.4.0) | Stencil Labs' fork of Pi (`@oh-my-pi/pi-coding-agent`, the `omp` binary): on Bun 1.4.4 or later, with a native addon (an in-process shell, search, a Python kernel), its own extension API, its own Anthropic sign-in, and its state in `~/.omp`. It reads `.claude/`, `.codex/` and `.agents/` skills from a project. | MIT | releases 19.2.1 to 19.4.0 between 2026-11-25 and 2026-11-30; 1,279 open issues |
| **pi-claude-agent-sdk**, [pi-pod/pi-claude-agent-sdk](https://github.com/pi-pod/pi-claude-agent-sdk) at `eaa6fb76` (0.12.1) | The extension named: a provider-only fork of pi-claude-bridge 0.12.0 that runs each turn through the Claude Agent SDK and signs in with Pi's own Anthropic credential. Pi 1.5.1 or later. | MIT | 5 stars, issues turned off, last commit 2026-11-10; 2,907 downloads a month |
| **pi-claude-bridge**, [elidickinson/pi-claude-bridge](https://github.com/elidickinson/pi-claude-bridge) at `bc46bc86` (0.13.2) | Its upstream: the same bridge, which signs in with Claude Code's own login and never Pi's. | MIT | 871 stars, 75 open issues, released 2026-12-01 |
| **pi-claude-code**, [earendil-works/pi-claude-code](https://github.com/earendil-works/pi-claude-code) at `d5b5e04c` | Pi's maintainers' own provider: `claude -p` for each turn, pointed at a local proxy that swaps Pi's history and system prompt into each request. | MIT | 464 stars, 51 open issues, last commit 2026-11-05 |

How the extension named works, from `src/index.ts`, `src/child-env.ts` and `src/usage.ts`:

- **Claude Code answers each turn.** Each turn is a query through `@anthropic-ai/claude-agent-sdk`
  0.3.321, which starts its bundled `claude` program (or `pathToClaudeCodeExecutable`). Claude Code
  runs with `tools: []` and `permissionMode: "bypassPermissions"`, and Pi's own tools are offered
  to it as an in-process MCP server, so Pi executes every tool call and its tool events fire.
- **It keeps a Claude Code session in step with Pi's.** Unchanged history resumes the Claude Code
  session; a changed one is imported into a new one. Claude Code's session files go under
  `CLAUDE_CONFIG_DIR` (else `~/.claude`) `/projects/`, and the bridge's own pointers under
  `claude-bridge/sessions/` in Pi's agent folder.
- **It loads the user's Claude settings, not the project's** (`settingSources: ["user"]`), so the
  hooks in `~/.claude/settings.json` run inside its turns; MCP servers from `~/.claude.json` and
  `.mcp.json` are blocked by default.
- **It prices each turn** from Claude Code's token counts with Pi's catalogue (`calculateCost`),
  at API list prices, whatever the turn was billed against.
- **Bash gets Claude Code's 120-second default timeout** under it, where Pi's own has none.

oh-my-pi was read, not run. The extension's peer dependencies name `@earendil-works` packages, so
it targets Pi; whether oh-my-pi loads it was not tried. oh-my-pi was installed on this machine
before (its `~/.omp` and Herdr's integration for it are there); neither was read past their file
names nor used.

## The Claude subscription

**How the extension named signs in.** With Pi's `/login` (the Claude subscription's OAuth) or an
Anthropic API key, kept in Pi's `auth.json` in its agent folder. Before each Claude Code process,
Pi refreshes the OAuth token when under two hours remain, and the bridge passes it as
`CLAUDE_CODE_OAUTH_TOKEN` (an API key as `ANTHROPIC_API_KEY`), removing any other Claude or
Anthropic credential from the process's environment (`src/child-env.ts`). Its README: "Claude Code
login is not used as a fallback." The upstream bridge does the opposite: "The bridge uses Claude
Code's login, *not* pi's `/login`."

**What it bills against.** The plan's limits, as Claude Code's own turns do, by both bridges'
READMEs. The extension's adds that Anthropic bills some requests to Extra Usage when it reads their
system prompt as a third-party application's, and that the bridge warns when Claude Code reports
one. Pi
has its own setting for the same warning on its built-in Anthropic provider
(`warnings.anthropicExtraUsage`).

**What Anthropic's pages say**, each read on 2026-12-01:

- [Use the Claude Agent SDK with your Claude plan](https://support.claude.com/en/articles/15036540-use-the-claude-agent-sdk-with-your-claude-plan),
  updated 2026-10-30. "Update June 15, 2026: We've paused the previously-announced changes to
  Claude Agent SDK usage. For now, nothing has changed: Claude Agent SDK, claude -p, and
  third-party app usage still draw from your subscription limits." And "Update October 7, 2026:
  … Nothing changes for your plan: when you're signed in with your Claude plan, the Claude Agent
  SDK and claude -p still draw from your subscription limits."
- [Claude Code, legal and compliance](https://code.claude.com/docs/en/legal-and-compliance),
  undated. "OAuth authentication is intended exclusively for purchasers of Claude Free, Pro, Max,
  Ultra, Team, and Enterprise subscription plans and is designed to support ordinary use of Claude
  Code and other native Anthropic applications." And "Anthropic does not permit third-party
  developers to offer Claude.ai login into their own applications, or to route requests through
  Free, Pro, Max, or Ultra plan credentials on behalf of their users. Moreover, developers may not
  collect, store, or intermediate Claude.ai credentials or session tokens — sign-in to a Claude
  account must complete through Anthropic's own flow." And "Advertised usage limits for Pro, Max,
  and Ultra plans assume ordinary, individual usage of Claude Code and the Agent SDK."
- [Agent SDK overview](https://code.claude.com/docs/en/agent-sdk/overview), undated. "Unless
  previously approved, Anthropic does not allow third party developers to offer claude.ai login or
  rate limits for their products, including agents built on the Claude Agent SDK."
- [Consumer Terms of Service](https://www.anthropic.com/legal/consumer-terms), effective
  2025-10-08 by the page. Among what a user may not do: "Except when you are accessing our
  Services via an Anthropic API Key or where we otherwise explicitly permit it, to access the
  Services through automated or non-human means, whether through a bot, script, or otherwise."

**Within, unclear or outside: unclear.** The help page names third-party use of a plan's limits
and says it continues; the legal page keeps plan sign-in for Anthropic's own applications, and
its developer lines are written about products offered to other people, which a person running
their own agents is not. Read route by route:

- **The extension named** keeps the plan's token in a file of Pi's, refreshes it and hands it on,
  which is what "may not collect, store, or intermediate Claude.ai credentials or session tokens"
  speaks of.
- **The upstream bridge** runs Anthropic's own `claude` program, unchanged, on its own sign-in,
  through the Agent SDK: the route the help page names.
- **pi-claude-code** rewrites each request on its way to Anthropic; both bridges' READMEs call
  editing requests on the wire "less clearly within the TOS".

The upstream bridge's [issue #118](https://github.com/elidickinson/pi-claude-bridge/issues/118)
(opened 2026-09-22, still open) reports one account banned within hours of using the bridge on its
plan, with no reason given and the appeal refused; a later comment posts a support reply calling
such bridges allowed. Neither is a published term.

- [r] **pi-claude-subscription** — May a trial, and a Pi agent after it, use your Claude subscription, and through which sign-in? Today nothing of Pi touches it: the trial ran on a stand-in model. Anthropic's pages leave it unclear: the Agent SDK help page says Agent SDK and "third-party app usage still draw from your subscription limits" (its note of 2026-06-15), while the Claude Code legal page keeps plan sign-in for "ordinary use of Claude Code and other native Anthropic applications" and says developers "may not collect, store, or intermediate Claude.ai credentials or session tokens". A: the extension you named: you sign in once with Pi's `/login`, into a scratch Pi folder, and Pi keeps that token in its own file, which the "may not … store" line speaks of. B: its upstream, which runs Claude Code on the sign-in this machine already has: nothing new kept anywhere, but one more program on the credential every agent here uses. C: no model turns; this document stands on the stand-in trial. A and B risk the same account. Recommended: B, for one scratch task. Approve and say A, B or C in the note, or comment. [[analysis/pi-as-a-board-agent#The Claude subscription]]
  [2026-12-01 12:40] agent — Posted for the board task `docs/pi-as-a-board-agent`. Until this is answered, nothing signs in and no second program runs on the existing `claude` sign-in. What each choice reads and writes on this machine:

    | | reads | writes |
    |---|---|---|
    | **A**, pi-claude-agent-sdk | your sign-in, once, in a browser, through Pi's `/login` | the token in the scratch Pi folder's `auth.json`, rewritten at each refresh; Claude Code's sessions under a scratch `CLAUDE_CONFIG_DIR`, so nothing in `~/.claude` |
    | **B**, pi-claude-bridge | the `claude` sign-in already in the keychain, and `~/.claude/settings.json`, whose Herdr hook runs at each of its turns | Claude Code's sessions under `~/.claude/projects/`; the token, when the `claude` it starts refreshes it, as each Claude Code process here does |
    | **C**, none | nothing | nothing |

    Both A and B also put the extension (an npm package) and Pi's own state in the scratch folder only.

    **Why B.** It keeps no plan token in a third program's file, and it is the route the help page names. A is the extension you named, but it is the one the legal page's "may not … store" line reads against. The trial is one scratch task, a few minutes of turns.

    **The risk under A and B.** One report of an account banned while using the upstream bridge on its plan (its issue #118, 2026-09-22, cause unknown); this machine's agents all use the same account.

    **Earlier verdicts checked.** No card decides how a plan is signed in to or billed.
  [2026-12-01 16:38] owner · approved — B
  [2026-12-01 16:45] agent — Taken: a Pi trial, and a Pi agent after it, reaches Claude through pi-claude-bridge on the claude sign-in already on this machine; no plan token is kept in a file of Pi's. The trial is one scratch task on a scratch board, in the board task tools/pi-extension-installed-by-init.
  [2026-12-01 16:45] agent · resolved

## The trial

Pi 1.7.0 was installed from npm into a scratch prefix (164 MB), with its agent folder
(`PI_CODING_AGENT_DIR`) in the session's scratchpad, so `~/.pi` was never made. The scratch board
was a git repository of its own in the scratchpad, read by the main checkout's `tasks` build, with
its own machine folder. The model was a stand-in: an OpenAI chat-completions endpoint on a private
loopback port, answering from a script of steps, added to Pi as a provider in the agent folder's
`models.json`. Herdr's Pi integration was installed into that agent folder
(`herdr integration install pi` honours `PI_CODING_AGENT_DIR`). Written outside the worktree: the
scratchpad, a socket under the session's temporary folder, and npm's download cache. Pi also read
the user-level `~/.agents/skills/`, as it reads that folder for every project.

Pi was started in an hc terminal as a launch starts an agent, with `TASKS_SESSION`,
`PI_CODING_AGENT_DIR` and the extension's settings in its environment and the work skill as its
prompt:

```sh
hc run --bg --no-parent --outlive-parent --keep --name pi-trial --cwd SCRATCH_REPO -- \
  pi --approve --model stub/stub-1 --session-id UUID "/skill:work trial/pi-hello HANDLE"
```

### Board commands

Pi's bash tool runs a command in the session's folder, so `just tasks … --as HANDLE` worked as it
does for the other kinds: `show`, `claim`, `callback uds:… --as HANDLE` and `say … --to
@orchestrator`, each answered and recorded on the scratch board. Its environment carried
`TASKS_SESSION`, as a launch's does. Pi asks no approval before a tool call, so no allow rule is
needed, and none applies.

### A skill as the prompt

Pi reads skills from `.agents/skills/` in the project and its ancestors up to the repository's top,
from `~/.agents/skills/`, and from its own `.pi/skills/`; it never reads `.claude/skills/` (a skill
placed only there was not listed). `/skill:NAME ARGS` loads a skill whole into the user message,
the arguments after it; given on Pi's command line it expanded into `<skill name="work"
location="…">` with the skill's text and `trial/pi-hello HANDLE` after it. So Pi's form of the
launch prompt is `/skill:work SLUG HANDLE`.

Pi parses a skill's frontmatter as strict YAML (the `yaml` package it ships), and three shipped
skills failed it, each on a description holding `: ` unquoted:

```text
[Skill warnings]
  …/.agents/skills/work/SKILL.md
    Nested mappings are not allowed in compact mappings at line 2, column 14:
```

`work`, `review-task` and `task-orchestrator` failed; the other six parsed. A refused skill is not
listed, and its `/skill:` command passes to the model as plain text. With the description quoted,
the same file loaded, and 9db1e1ff6 quoted all three, which
`crates/symphony/tests/hooks/skill_front_matter.rs` holds: the real trial
([below](#a-real-trial-on-a-claude-model)) loaded all nine. A prompt typed in by `hc send` from
another hc terminal arrives wrapped in `<hc from="…">…</hc>`, so Pi does not take it for a
command, and the model is left to read the skill from its list; on the command line it expands at
once.

A project's `.agents/skills/` is one of the resources Pi loads only for a trusted folder. With no
saved decision, the terminal UI asks before anything runs, and the agent waits there (Herdr's
reading, [below](#herdrs-reading-of-its-state)). `--approve` trusts the folder for one process and
saves nothing, which is what a launch would pass.

### The heartbeat

Claude Code's hooks call `symphony hook tasks-beat` around each tool call; Codex runs none. Pi has
no hooks of that kind, but an extension sees every tool call (`tool_call` before it runs,
`tool_result` after). The trial's extension handed each one to `symphony hook tasks-beat` as a
Claude Code `PreToolUse` or `PostToolUse` event: Pi's session id as `session_id`, its session file
as `transcript_path`, `Bash` for Pi's `bash`, and the call's id and input. Every beat exited 0; the
first board command bound Pi's session id in the scratch board's keys folder, and the agents list
showed the executor `live` for as long as Pi worked. The hook needed no change.

### A board message while it works

The board delivers to a Claude Code session by writing
`{"type":"user","message":{"role":"user","content":"…"}}` and a newline to its Unix socket, and to
Codex through `codex queue`. The trial's extension listened on a socket of its own and took that
same envelope: Pi registered it with `just tasks callback uds:/PATH --as HANDLE`, which the board
accepted unchanged. For each message it calls Pi's `sendUserMessage`: a new turn when Pi is idle,
and `deliverAs: "steer"` when it is working, which Pi holds until the running tool calls finish and
sends before the next model call.

| sent | Pi | what the model received |
|---|---|---|
| 12:31:25 | idle | a new turn: `MSG #4 trial/pi-hello from … — … are you there?` |
| 12:31:50, 8 s into a 30-second command | working | at 12:32:12, right after that command's result, `MSG #6 trial/pi-hello from … — … sent while you work …` |

`just tasks callback` with no address detects Claude Code's socket and Codex's thread, not this
one, so the address is given. Pi's bash tool has no background mode, so the board's `wait` in the
background, the fallback of a session with no channel, is not open to it: the extension is its
channel.

### Resumed by its id

`--session-id ID` creates a session with the id the caller chose, as the board chooses Claude
Code's, and `--session ID` reopens it. After the terminal was killed, Pi started in a new one with
`--session` reopened the same file: the model's next call carried the whole conversation (23
messages with the new one), the
extension listened again on the same socket, and the post made after the restore reached the
thread. A session's file is `sessions/--CWD--/TIMESTAMP_ID.jsonl` in Pi's agent folder.

### Herdr's reading of its state

hc 0.1.22 reports Pi itself: `status.app` is `pi`, and its state follows Pi's (`working` during a
turn, `done` after one, `blocked` on a question). Pi's process shows as `node` in the foreground,
its first argument `pi`. Before `--approve`, the trust question left the terminal blocked:

```json
{"app":"pi","kind":"permission","msg":"Trust project folder?","state":"blocked"}
```

```text
 Trust project folder?
 …/scratchpad/trial/repo
 This allows pi to load .pi settings and resources, install missing project packages, and execute project extensions.
 → Trust
   Trust parent folder (…)
   Trust (this session only)
   Do not trust
   Do not trust (this session only)
```

Herdr's own Pi extension reports only in the Herdr app's panes (`HERDR_ENV`), which the hc
terminals here do not set; hc needed nothing from it. The board names an agent from hc's `agent`, `status.app`
or the foreground program, and knows `claude` and `codex` alone, so today it would take this
terminal for no agent's.

### Tokens and cost

Pi writes each assistant message's usage into its session file, with a cost it computes from its
own price catalogue:

```json
{"provider":"stub","model":"stub-1","usage":{"input":400,"output":20,"cacheRead":600,"cacheWrite":0,"reasoning":0,"totalTokens":1020,"cost":{"input":0.002,"output":0.0005,"cacheRead":0.0003,"cacheWrite":0,"total":0.0028,"totalFromProvider":false}}}
```

The board's beat read the whole file (its ledger stood at 22,789 bytes) and counted nothing: its
reader takes Claude Code's lines (`"type":"assistant"`, `input_tokens`,
`cache_read_input_tokens` and the cache-write split by lifetime) and Pi's are
`"type":"message"`, `input`, `cacheRead` and `cacheWrite` with no lifetime. The task showed no
tokens and no cost. Through the bridge, Pi's numbers are Claude Code's counts priced at API list
prices.

## A real trial on a Claude model

On 2026-12-01 from 17:26 to 17:35, after the first step was built
(`tools/pi-extension-installed-by-init`). Pi 1.7.0 and pi-claude-bridge 0.13.2 ran from the
scratchpad, with `PI_CODING_AGENT_DIR` there and `~/.pi` never made. The project was a scratch
repository whose project file turned Pi on, set up by that branch's `symphony init`, which
installed the extension. There was one scratch task on its own board. Pi ran in an hc terminal
with a clean environment, its prompt `/skill:work trial/pi-hello HANDLE` and its model
`claude-bridge/claude-sonnet-5-5`.

- **It did the task on real turns.** It claimed the task, posted its questioning, committed the
  change on the task's branch and posted again, each with `just tasks … --as HANDLE`. All nine
  shipped skills loaded, the three refused before among them.
- **The callback found the extension's socket.** `just tasks callback --as HANDLE` with no address
  registered `uds:/tmp/symphony-pi-UID/PID.sock`, with Pi's process as its owner. The model had
  skipped that step of the skill until it was asked.
- **The beats bound the session.** The first board command made while the board's server was up
  bound Pi's session id in the keys folder, and the agents view showed the executor working and
  live. A scratch board's PostgreSQL stops when the command that started it ends, and a beat never
  starts one. Until a monitor (`just tasks attach`) held the server, the beats reached nothing.
  That is how a scratch board works, not a fault of the extension.
- **Messages arrived as turns.** One sent while Pi was idle was answered on the thread 8 seconds
  later. One sent a few seconds into a 30-second command reached the model right after that
  command's result. The model stopped to ask itself whether a message arriving after a tool result
  was genuine, then answered it.
- **Leaving cleaned up.** Pi quit with exit 0 and removed its socket, and the next message to its
  handle went to its inbox. `hc send` types text for the model to read, so `/quit` sent that way
  reached the model and not Pi; `hc keys … ctrl+d` quit it.
- **No tokens on the task**, as expected. The bridge's Claude Code wrote its turns to a session
  file under `~/.claude/projects/`, in the format the board's reader takes. A later token reader
  could read that file in place of Pi's.

**What B read and wrote**, against the card's table:

- **Read:** the `claude` sign-in, since the turns ran with no `/login`, and
  `~/.claude/settings.json`, whose one hook, Herdr's at `SessionStart`, does nothing outside a
  Herdr pane.
- **Wrote:** one session file under `~/.claude/projects/`, for the scratch folder (110 KB). Neither
  `~/.claude.json`'s projects nor `~/.claude/history.jsonl` gained an entry for that folder. Pi's
  `auth.json` is `{}`, so it kept no token.
- **Not looked at:** whether a Claude Code process refreshed the token, since that means reading
  the keychain.

The table held. It does not name the bridge's own pointers in Pi's folder
(`claude-bridge/sessions/`), but its last line covers them.

## What a pi kind would take

The agent's kind was a string, `codex` or `claude`, with no type of its own; each place that told
them apart was a match, a `codex:` prefix on the stored conversation, or a two-slot array in the
order of `AGENTS`. `just tasks launch --kind pi` was refused by its arguments, which named `codex`
and `claude`; inside, an unknown kind became Codex. Pi's switch was there (`PI`, which the project
file alone held), and the first step built the heartbeat and the board messages. The kind is now
built as the table says, each part with a Pi case beside each Codex and Claude one; an unknown
kind is refused, never read as Codex ([Pi](../../operations/PI.md#launching-it)).

| part | where | for Pi | size |
|---|---|---|---|
| the kind | `crates/tasks/src/launch/defaults.rs` (`AGENTS`, `agent`, `switch`, `[_; 2]`), `launch/mod.rs` (`agent_kind`, `agent_of`), `defaults.rs` (`resolve_as`), `cli/args.rs` (`--kind`), `local.rs`, `launch/running.rs`; `crates/symphony/src/project/file.rs` (`FileSwitches`), `settings.rs`, `project/model_warnings.rs`, `cli/model.rs` | built: `pi` third in `AGENTS` and each array; its switch off where none is written, read from every place the others' are, and the Settings page's | done |
| the launch | `launch/mod.rs` (`claude_args`, `codex_args`, `prompt_text`, `open`), `launch/defaults.rs` (default models), `launch/off.rs` | built: `pi --approve --model M --session-id UUID "/skill:work SLUG HANDLE"`, the prompt on the command line, confirmed by hc's `working` or `done`; refused in a checkout without the extension | done |
| the conversation | `launch/mod.rs` (`CODEX`, `resumable`, `agent_of`), `launch/restore.rs`, `launch/hc.rs` (`conversation`), `launch/cleanup.rs`, `launch/reap/closing.rs`, `launch/recover.rs`, `store/launches.rs`, `cli/agents.rs` | built: a `pi:` prefix (an unprefixed id is Claude's), each reader past it by `launch::bare`, `--session ID` to restore | done |
| Herdr's reading | `launch/hc.rs` (`agent`), `launch/procs.rs` (`harmless`, `named`), `launch/reap.rs`, `launch/close.rs`, `launch/staff.rs` | built: `pi` from `status.app`, else Node running Pi's script; Pi and the Claude Code its bridge runs no work | done |
| the heartbeat | `crates/symphony/src/init.rs` (`install_pi`), `crates/symphony/shipped/pi/symphony.ts` | built: the extension, installed by init into the project's `.pi/extensions/` | done |
| board messages | `crates/tasks/src/store/callbacks.rs` (`validate`, `deliver`), `cli/commands.rs` (detecting the address) | built: the extension's socket, named in `CLAUDE_CODE_MESSAGING_SOCKET`, which `callback` detects as it is; nothing changed in the board | done |
| tokens and cost | `crates/tasks/src/usage/transcript.rs`, `usage/price.rs` with `prices.toml` | built: a reader of Pi's session lines (`usage/pi.rs`), the extension naming its file; the board's prices, Pi's cost being 0 through the bridge | done |
| the skills | `crates/symphony/shipped/skills/`: `tasks` and `task-orchestrator`, which name `--kind codex`, `--kind claude` and the two prompt forms | built: Pi's `/skill:` form and `--kind pi` named | done |
| tests | `crates/tasks/src/bin/fake-hc.rs`, `tests/launch/` (launch, restore, reap, off), the unit tests in `defaults.rs`, `startup.rs`, `hc.rs`, `bounds.rs` | built: a Pi case beside each, the extension's own under Node with no Pi | done |

**What a consuming project installs** is [Pi](../../operations/PI.md#what-a-project-installs)'s:
Node and a pinned Pi, a model Pi reaches (pi-claude-bridge for Claude, as
**pi-claude-subscription** decided), and the extension, from `symphony init`.

- [r] **pi-first-step** — If the board takes Pi, what lands first? A: the small step: the Symphony's own Pi extension (its heartbeat and its board messages, as tried), installed by `symphony init`, and the three skills Pi refuses made valid; a person starts Pi on a task by hand and the board hears it, with no launch kind yet. B: the whole kind at once: `just tasks launch --kind pi`, its restore, Herdr's reading, the conversation record, a reader of Pi's tokens and the extension. Recommended: A. Approve and say A or B in the note, or comment. Not needed if **pi-board-agent** is B. *After:* pi-board-agent. [[analysis/pi-as-a-board-agent#What a pi kind would take]]
  [2026-12-01 12:40] agent — Posted for the board task `docs/pi-as-a-board-agent`.

    **Why A.** It is the part the trial showed working, about 100 lines of TypeScript and three quoted lines, and it lets real turns (on whatever **pi-claude-subscription** allows) show what the kind would be launched into before the launcher, restore, reaping and accounting are written for it: the table under this card, about a dozen files in `crates/tasks` and their tests.

    **B** is that table at once: a kind the board launches, restores, reaps and prices like the other two.

    **Earlier verdicts checked.** **settings-agent-off** (approved, A) holds for either: the kind gets its switch, and off refuses its launch.
  [2026-12-01 16:38] owner · approved — A
  [2026-12-01 16:45] agent — Taken: the small step lands first, as the board task tools/pi-extension-installed-by-init: the Symphony's Pi extension (heartbeat and board messages) installed by symphony init, a person starting Pi on a task by hand, no launch kind yet. The three skill descriptions are already valid (9db1e1ff6).
  [2026-12-01 16:45] agent · resolved

## Beside Claude Code and Codex

| | Claude Code | Codex | Pi |
|---|---|---|---|
| models | Claude | OpenAI's | any provider Pi names; Claude through Claude Code underneath, by the extension |
| on a subscription | the Claude plan | the ChatGPT plan | the Claude plan through the extension, unclear by the terms above; other providers by their own keys or plans |
| its tools | Claude Code's, subagents and background commands among them | Codex's | read, bash, edit and write; extensions add more |
| what it may run | the board's allow rules and the auto permission mode | a workspace-write sandbox | anything, with no approval asked |
| heartbeat | Claude Code's hooks | none | an extension (tried) |
| board messages | Claude Code's socket | `codex queue`, or a steer | an extension's socket, in the board's envelope (tried) |
| resumed by | `--session-id`, `--resume` | `resume THREAD` | `--session-id`, `--session` |
| skills | `.claude/skills/`, linked | `.agents/skills/` | `.agents/skills/`; all nine shipped ones, three refused before 9db1e1ff6 |
| tokens on the board | read from its transcript | none | read from its session file |
| Herdr and hc | read | read | read |

Through the extension Pi gives a board agent no Claude model it lacks, and it changes how the
plan is reached: each turn is a Claude Code process with its tools turned off, Claude Code's own
subagents and background commands are gone, and nothing asks before a command runs. It adds a
harness that runs other providers' models, and extensions in TypeScript that carry, in one file,
what Claude Code needs hooks and a socket for and Codex does not have.

## What was not tried

- oh-my-pi, read from its sources only; its RPC and the Agent Client Protocol are the T3 Code
  evaluation's.
- A launch by the board on a real Pi: it is built and tested against the fake hc only, and both
  trials started Pi by hand.
- A restore on a Claude model: the first trial's ran on the stand-in, and the board's restore is
  tested against the fake hc only.
- The token reader on a whole real session: its tests read lines made up from the trial's shape.
