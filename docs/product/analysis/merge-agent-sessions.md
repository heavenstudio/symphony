# Agent sessions and harnesses

The approved direction is A: open a board agent's T3 Code thread from its task to see tool
activity, answer questions, approve actions and steer the agent. The task keeps the shared brief,
role and review record; the agent's thread is its live conversation. Selected T3 frontend views
and necessary interaction logic use Symphony's Rust-owned session contract. The first slice is
a task-linked Codex session with live messages, tool activity and human responses or approvals,
owned by `app/task-codex-thread`. The first stage keeps the current terminal launcher.
Roles move to threads only as their migration requirements are met;
the thread provider has not been built or tried. [The choice](#the-choice) records the approval
and preserves the submitted B recommendation as history.

Recovery and permissions remain requirements to prove. In the sessions trial, stopping T3 Code's
server ended its Claude agent and cut a build; an automatic continuation repeated the build and
asked for its approval again (n=1). The native-workflow trial ended a running workflow at shutdown
(n=1). The concurrency trial timed idle release in all 30 Claude threads at about two minutes.
In the complement trial, an addressed board message missed the agent after idle release (one
run), and all 20 board commands needed approval in Supervised mode (one trial). Symphony's
terminals outlive its server by code and document reading, not a trial. Moving a role requires
preserving work and approvals through restart, delivering idle messages and applying the chosen
permission policy. Their implementation and cost remain unproved.

The Symphony was read at `b28ecf796` and checked again at `b67d872b2`, T3 Code at `ec128fa4f9`.
The trials used few real turns of cheap models on a loaded machine. No board-launched agent has
run in a T3 Code thread; the complement trial worked a scratch board by hand from threads.
[Rust authority](../../engineering/analysis/merge-one-backend.md#merge-backend-authority) is
selected. The complete [client shell](../../engineering/analysis/merge-client.md#the-choice),
[permission policy](permissions-and-pipelines.md) and
[terminal retirement and provider choices](#what-a-later-card-decides) keep their own decisions.
The thread scope includes neither T3's Node backend nor full protocol parity or all its features.

For external account access, see [what a task thread can do with a connected account](../../engineering/analysis/thread-connectors.md).

## What it rests on

Commits read: the Symphony at `b28ecf796`, checked again at `b67d872b2`, T3 Code at `ec128fa4f9`
(version 0.1.13, with the Agent SDK 0.3.321, Anthropic's library for driving Claude Code from a
program, bundled in its server; run against Claude Code 2.1.333; no Codex version is recorded). A
path starting `t3code/` is in T3 Code's repository, any other in this one. "Run" marks what a trial
did, with its n, the number of times it was seen; "read" or "read, not run" marks what rests on code
or documents alone. Three figures written a / b / c are the least, median and most of n
measurements. The sessions trial gave memory in MiB and the concurrency trials in MB (1 MiB is about
1.05 MB). Claude Code and Codex are harnesses, programs that turn a model into a coding agent; T3
Code calls each a provider. This page is part of [the evaluation of a merge of the
two](merge-evaluation.md). Three limits hold for the whole page:

- **The Symphony's side was read**, never observed in a trial: how it launches, restores, messages
  and restarts its agents. What was run is T3 Code's side, and the board worked by hand from it.
- **No agent launched by the board has ever run in a T3 Code thread**, and no launch path exists.
- **Few real turns**, on the cheapest models at low effort in scratch projects: nothing here says
  how well a model works, most behaviours were seen once, and the versions move weekly. Some of
  what a thread did comes from the configuration under the home folder of the person who runs it.

## The two agent paths

Both paths are drawn in [the two architectures](../../engineering/analysis/merge-architectures.md#the-symphony)
(and [T3 Code's section](../../engineering/analysis/merge-architectures.md#t3-code)). A handle is
the name an agent's session goes by on the board; a worktree is a separate checkout of the
repository on the task's branch; Herdr is the terminal app the board starts agents in, and hc its
command line; a hook is a command Claude Code runs around each tool call.

| Step | The Symphony (each cell read) | T3 Code |
|---|---|---|
| Start | A terminal that outlives the server (hc with `--outlive-parent --keep`), in a worktree; Claude Code with a session id the board chose, the handle as its name and permission mode auto, or Codex allowed to write the worktree and reach the network, or Pi, where a project switches it on, trusting the checkout for that run (`--approve`) with a session id the board chose (`crates/tasks/src/launch/mod.rs:96`, `:779-785`, `:842-912`) | A child process of the server, in its own process group; Claude Code over stream-json, its line-by-line JSON output, with a session id on the first turn and a resume after (run, n=1); one process per thread at 1 to 25 threads (run, concurrency trials) |
| First prompt | `/work SLUG HANDLE` for Claude Code and `$work SLUG HANDLE` for Codex, typed into the terminal by `hc send` (`crates/tasks/src/launch/mod.rs:584-601`); the launch counts only when hc answers `started` (`crates/tasks/src/launch/startup.rs:1-10`); Pi takes `/skill:work SLUG HANDLE` on its command line instead (`docs/operations/PI.md:66-69`) | The thread's first message, from the composer or `t3 thread start`; about 6.4k characters of T3 Code's own instructions and 82 of its tools for a Claude session (served over MCP, the Model Context Protocol by which an agent calls outside tools) added (run, n=1 each) |
| Hearing | Its thread posts and board commands; for Claude Code, the tasks-beat hook, the board's hook on each tool call, records its heartbeat (the board's sign that a session lives) and counts its tokens (`crates/tasks/src/cli/beat.rs`); Pi's calls go to the same hook through the Symphony's Pi extension (`crates/symphony/shipped/pi/symphony.ts:10-17`); a Codex session runs no hook (`docs/workflow/TASKS.md:3940`) | Every event the agent emits, stored and streamed (`t3code/apps/server/src/orchestration-v2/EventSink.ts`, read); drawn in the thread as it happens (run) |
| A message to a working agent | The callback, the board's way of writing into a live session, puts one line into Claude Code's own message socket, the socket the Pi extension opens (`crates/symphony/shipped/pi/symphony.ts:18-24`) or the Codex queue, else the message waits in the board's inbox (`crates/tasks/src/store/callbacks.rs:2096-2140`) | Enter steers into the running turn, delivered in the same run; `thread send` from the command line answered "queued" (run, n=1 each) |
| An approval | Auto mode asks little, and Pi asks for none (`docs/operations/PI.md:94-95`); a prompt that comes is answered only in the agent's terminal, and the pane watch, the board's check for a terminal waiting on a prompt, posts BLOCKED, a one-time notice to the orchestrator, the agent that staffs tasks (`crates/tasks/src/store/pane_watch.rs`) | Decline, Approve and More in the thread, answered by a command (`t3code/apps/server/src/orchestration-v2/RuntimeRequestService.ts:118`); four modes, Full access (which asks nothing) the default (read; Supervised run, n=1) |
| Stop | The board closes the terminal by its launcher's commands; on the task's page a local terminal's execution attempt (the board's record of one run of a task's role) has no control (`docs/engineering/EXECUTION_ATTEMPTS.md:224-226`) | Stop gave "Run interrupted · Stopped by user" and kept the queued message (run, n=1) |
| Resume | `tasks restore` resumes the recorded conversation in a new terminal (`crates/tasks/src/launch/restore.rs:271-317`); `reap`, the board's sweep of idle and missing agents, does so once for an agent whose terminal is gone when a message addressed to it has gone unanswered for 30 minutes (`docs/workflow/TASKS.md:3034-3037`) | After the idle release or a restart, the next message resumed the same session (run, n=1 each) |
| A restart of the server | The agents keep running in their terminals; no pane watch, sweep or delivery retries until the server is back ([side by side](../../engineering/analysis/merge-architectures.md#side-by-side)) | The agent ended, a running build was cut, and a continuation started by itself re-ran the build and asked the approval again (run, n=1); a running workflow ended the same way (run, n=1) |
| A crash of the agent | Stale (no sign of life for 90 s), then lost at 600 s if it holds work another session could take (`crates/tasks/src/health.rs:1-10`); resumed once by the sweep when a message to it waited 30 minutes | Not established: no trial crashed an agent, and the code read does not settle it |

The two paths differ most at a restart of the server and at an approval. Each Symphony cell is
documented behaviour and each T3 Code cell one run on a fixture, so the table is not a like-for-like
comparison of reliability, cost or speed. T3 Code's four modes map onto Claude Code's own
(`t3code/apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts:3890-3935`, read):
Supervised (asks before commands and file changes) to `default`, Auto-accept edits (asks before
all but edits) to `acceptEdits`, Auto (the provider approves routine actions) to auto, and Full
access (asks nothing; a new thread's mode, `t3code/packages/contracts/src/providerPolicy.ts:25-32`)
to `bypassPermissions`.

![T3 Code's model picker on a fixture thread: Claude models with Haiku 5.5 checked, reasoning Low, and the Permissions control with its four modes, Supervised selected, Ask before commands and file changes](merge-agent-sessions/t3-permission-modes-light.webp)

Paperclip (`7636441c46`) starts a run when something wakes an agent. It keys the harness session
by company, agent, adapter and task, so a later run can resume the task. In the cost trial, a
second run on the same issue reused that session on the older runner's ACP engine (n=2).
The native Runner also has a way to reattach to a live process. A warm runner gives its
controller seven minutes to reconnect, while a per-turn runner exits with its turn
(`paperclip/packages/db/src/schema/agent_task_sessions.ts:40`,
`paperclip/server/src/services/native-runtime/native-runner-recovery-contract.ts:4-18`). The
trials used stubs on one Mac. None restarted the server during a run with an approval waiting.
[How Paperclip drives an agent](paperclip-evaluation.md#how-its-agents-are-driven).

## What was run

### The same tasks in both systems

The sessions trial gave T3 Code small tasks on a 3-file fixture, with Claude Haiku 5.5 and Codex
gpt-6-luna at low effort, 13 real turns over four server starts on a loaded machine
([its method](#the-sessions-trial)).

- **How an agent runs.** Each Claude agent is a child process of T3 Code's server, in its own
  process group, speaking stream-json with `--permission-prompt-tool=stdio` (approvals go to the
  server), `--session-id` on a thread's first turn and `--resume` after; three environment names
  are added, `T3CODE_THREAD_ID` among them (run, n=1). Codex runs through `codex app-server`,
  Codex's server mode for programs; that Codex threads share one app-server per instance is read in
  `t3code/apps/server/src/orchestration-v2/Adapters/CodexAdapterV2.ts:1774`, not observed. T3 Code
  registers ten built-in drivers, its adapters for agent programs; only Claude and Codex were run.
  Each agent gets about 6.4k characters of T3 Code's instructions and T3 Code's own MCP tools: a
  Claude session's first message listed 82 in the native-workflow trial
  ([its section](merge-claude-code-parity.md#the-native-workflow-trial)). This trial's 80 are the
  ones Claude Code defers behind its tool search, which leaves out the two T3 Code marks to load at
  once, `send_to_user` and `request_secret` (`t3code/apps/server/src/mcp/toolkits/message/tools.ts:38`,
  `t3code/apps/server/src/mcp/toolkits/orchestrator/tools.ts:224`). The 81 an agent listed when T3
  Code drove it over the Agent Client Protocol
  ([harnesses as the seam](../../engineering/analysis/merge-harness-seam.md#t3-code-and-acp)) lack
  `t3_background_wait`, which T3 Code lists only to a provider that can hold a thread for background
  work (`t3code/apps/server/src/mcp/McpInvocationContext.ts:220-226`). The three lists, compared by
  name, differ by how each count was taken and by the provider (one session's list in each trial;
  the cause read in code, not run).
- **The idle release.** An idle Claude process closed 120.02 / 120.08 / 121.03 s after its last
  turn (n=4, T3 Code's log clock), matching `DEFAULT_IDLE_TIMEOUT_MS` of two minutes
  (`t3code/apps/server/src/orchestration-v2/ProviderSessionManager.ts:94`). An agent whose program
  cannot resume its own session, pi among them, is kept 30 minutes, and background work can keep a
  process up to 4 hours (`:95-97`, read). Codex app-servers ended 113 / 116 / 184 s after their
  thread's last turn (n=3); what ends them is not established.
- **Resume.** After an idle server restart, `claude --resume` with the same id recalled the
  codeword given earlier (n=1); a Codex thread recalled its codeword through `thread/resume` after
  two restarts (n=1).
- **Steer, queue and stop**, n=1 each: "Steer · waiting to be read", then delivered in the same
  run; `thread send` answered "queued"; Stop kept the queue.
- **A switch of harness.** A Claude-to-Codex switch passed one "Context handoff" of 22 items, 0
  omitted, about 15 KB, and Codex answered both recall questions (n=1).
- **Delegation.** `delegate_task`, T3 Code's tool by which one thread starts another, was called in
  one of two tries; the Codex child refused, citing the "sent by another agent" marking, and its end
  woke the parent for one more turn. This is one refusal by a low-effort model, not a rule.
- **Per process**, holding a fixture on a loaded machine: a Claude agent 1.57 / 2.35 / 4.68 CPU s
  and 254 / 294 / 323 MiB peak resident memory (n=6); a Codex app-server 1.33 / 1.40 / 1.46 CPU s
  and 182 / 192 / 195 MiB (n=4); the server's peak 338 / 377 / 438 MiB (n=3).
- **Not tried:** Codex steering, a Codex mid-turn stop, two threads at once and a machine reboot.

**The stop at a restart.** A SIGTERM (a stop signal a program can catch) to the server in the
middle of a turn (n=1) ended Claude Code and its shell. The running build, the fixture's
`build.sh long` of 90 one-second steps, was cut at step 40 with exit code 137, a killed process, as
the continuation run read its resumed transcript; that no build survived is not shown. After the
restart T3 Code marked the run "Cancelled because the server shut down before the provider work
completed" and started a continuation with no message from anyone, which re-ran the build and
asked again for the approval already given; a queued message survived. The trial then stopped the
continuation by hand. In the native-workflow trial a running Claude Code workflow was killed the
same way: Claude Code and its loop shells were gone within 9 s, and on restart T3 Code resumed the
session and told the agent the background work was cancelled (n=1,
[its section](merge-claude-code-parity.md#the-native-workflow-trial)).

![A T3 Code thread after a restart: the steered message, the run marked Cancelled because the server shut down before the provider work completed, T3 Code restarted and resumed this turn, the agent rerunning build.sh long, then Run interrupted, Stopped by user, when the trial pressed Stop, with a queued message kept; the approval asked again is not in view](merge-agent-sessions/t3-restart-continuation-light.webp)

**The Symphony's side, read.** Its launch, first message and restore are the table's left column
(`crates/tasks/src/launch/mod.rs:1-34`, `:770-790`, `:842-912`). Over 19 days the board's 433
hourly records count 3,001 sessions started from 2026-11-13 to 2026-12-01. The records identify
930 on Claude models, 252 on Codex and 66 release filers. Another 1,753 have no recorded model,
so 252 is a lower bound for Codex; running agents peaked per hour at 0 / 6 / 25 (n=433). Their
49,539 changes to stale and 1,286 to lost are health changes of the heartbeat, not failures.

### The board worked from a T3 Code thread

The complement trial worked one scripted task of a scratch board from T3 Code threads, both
programs unchanged, Haiku at low effort, in Supervised ([its method](#the-complement-trial)): the
reverse of hosting, since a person drove the threads and the board launched nothing into them. What
a person meets is in [threads and chat](merge-threads-and-chat.md#when-the-two-are-used-together-today).

- **Hooks, settings and skills.** The project's installed Symphony hooks ran on all 32 tool calls
  of the two T3-started Claude sessions, the executor's and the reviewer's (Bash 26, Read 3, Write
  2, Skill 1), each Bash call running 2 / 3 / 3 hooks (n=26). T3 Code's Claude adapter does not
  limit which settings files the SDK loads, so it loads them all (read: `query()` without
  `settingSources`); with the real home folder, the running person's user-level settings loaded
  beside the project's. `/tasks` typed in the composer and `$review-task SLUG HANDLE` sent by T3
  Code's command line expanded natively (one run each).
- **Allow rules.** All 20 Bash calls containing a `just tasks` command met a T3 Code approval: 11
  single commands the allow rule matches (9 plain, 2 with one quoted message) and 9 compound. The
  five Supervised turns of the first server (a setup probe, three of the executor, one of the
  reviewer) asked 25 approvals, 1 / 3 / 15 per turn (n=5), 23 of them in the task's four turns.
  Claude Code warns that it ignores a project's allow rules in a folder its user has not trusted: a
  terminal `claude -p` in the same folder printed that it ignored the 6 allow entries for that
  reason (n=1); T3 Code showed no such warning; trusting the folder was not tried, nor Full access,
  the default, for board work. Three of the executor's 22 Bash calls (the other 4 were the
  reviewer's), one a `git checkout -b`, ran with no approval, for a cause not established.
- **Messages.** While T3 Code kept the Claude process alive, a board message (`tasks say --to`)
  reached the session through Claude Code's own message socket and the agent replied, and the
  thread showed only "Background activity updated" (one run). T3 Code released the idle process
  about 2 minutes after the turn (one observation, wall clock, loaded machine); the next
  `tasks say` retired the callback ("messages remain in inbox"), and `thread send` then delivered
  by resuming the same session (one run). T3 Code's `/mcp` endpoint, the door through which an
  outside program such as the board would start or write to a thread, answered 401 with no token
  and with a bearer from `auth session issue` (one probe each); it points to an OAuth sign-in,
  which was not tried.
- **Hook timeouts.** T3 Code showed "A hook didn't answer in time" once in each of 3 of the 5 turns
  that ran tools: the tasks-beat hook each time, cancelled at 10,613 / 10,699 / 10,474 ms against
  its 10 s limit (wall clock, heavily loaded machine, every hook through the trial's logging
  wrapper). Tasks-beat never refuses, so a timeout loses one heartbeat.
- **The land**, the board's merge of a finished task, was refused once because the thread had
  been started in the main checkout, without T3 Code's worktree option, and the model ran
  `git checkout -b` there; after
  `git checkout main` the task landed. In this run the land report showed a rounded 2M tokens in 30 calls for the two
  sessions. Their transcripts held about 2.25M tokens in 35 calls. The cause of the difference
  was not established. T3 Code wrote 9 checkpoint
  commits (its git snapshots of a thread's files) under `refs/t3/` in the project's own repository.
- **Import.** A per-project import call reads the whole local agent history when its cache is
  empty and imports the project's sessions of the last 30 days (at most 100), in Full access; one
  terminal session was imported and continued natively under one session id (run).

![A T3 Code thread on the scratch board in Supervised mode, the trial's first thread: the board's callback command for rapid-plover waiting for approval with Decline, Approve and More, under T3 Code's notice that a hook did not answer in time](merge-agent-sessions/t3-board-command-approval-light.webp)

![The same T3 Code thread later: a Background activity updated row, the agent's reply that it answered on the board, the board's message #13 passed in and labelled Agent, and a file write waiting for approval](merge-agent-sessions/t3-board-task-approval-light.webp)

![The scratch board's Agents page before the executor's task turn: the orchestrator lunar-sparrow and the T3-started worker rapid-plover, both stale, the heartbeat's state between turns, and idle, the worker's tokens so far 402k in 7 calls, which the land report's 2M in 30 calls for both sessions later replaces, and each one's latest message](merge-agent-sessions/symphony-agents-t3-session-light.webp)

![The scratch board's task page after the land: Berth fee by boat length, done, its orchestrator, executor and reviewer by handle, the review gate met and the top of its timeline](merge-agent-sessions/symphony-task-landed-light.webp)

### Many threads at once

Two concurrency trials started 1 to 25 Claude threads at once on T3 Code's server, Haiku at low
effort, in one shared folder on one loaded macOS machine. Each thread either held (an agent kept
almost silent for two minutes) or worked (seven tool calls)
([1 to 6](#the-concurrency-trial-1-to-6-threads), [6 to 25](#the-concurrency-trial-6-to-25-threads)).

- **At 1, 3 and 6** (n=3 runs each, holding): all 30 threads completed, one `claude` per thread, a
  child of the server, each using 3.45 / 4.38 / 5.03 CPU s and 242 / 256 / 296 MB sampled peak
  resident memory (n=30), with no growth with the number of threads; the server's peak was 236 to
  317 MB. An idle Claude closed 120.02 / 120.15 / 120.85 s after its last result (n=30), the two
  minutes hard-coded with no option (`ProviderSessionManager.ts:94`, `:3985`, read).
  T3 Code sets no count limit on live sessions, no resource limit on macOS, and a shared slice with
  memory and CPU limits on Linux under systemd (`t3code/apps/server/src/process/agentScope.ts:30`,
  read).
- **Completion at 6, 12 and 25.** All 231 of 231 threads made completed over 14 runs. At 25, 4 of
  175 `t3 thread start` commands exited 1 before a thread existed, the command line's write to
  T3 Code's SQLite file meeting "database is locked" (busy timeout 5,000 ms,
  `t3code/apps/server/src/persistence/Sqlite.ts:72`, [the store](../../operations/analysis/merge-store.md));
  0 of 60 failed at 6 and 12; starts through the server's own API are untested.
- **The start pool.** Turn starts pass through a fixed pool of 4 workers that no setting changes
  (`t3code/apps/server/src/orchestration-v2/EffectWorker.ts:1093`, `runDaemon` with no options at
  `:1176`, read): at most 4 ran at once in the traces, 5 once after the 30 s slot wait, and the
  first group of 4 claimed together in 11 of 14 runs. With 25 requests at once the last thread's run
  started 28.1 to 126.5 s after its request over 7 runs, wall clock at a one-minute load of 53 to
  216 at those run starts, moving with load and request spread. A slot covers T3 Code's own start
  of the turn and Claude Code's start-up, so the delay is not the pool's alone.
- **Server cost.** The server's CPU over idle grows by about one CPU second per thread over a 5 to
  7 minute holding run: 1.06 CPU s plus 0.98 a thread, fitted on 16 runs of both trials (1 to 25
  threads), not a straight line through 1 thread; 23 to 27 CPU s at 25, about 6 to 7 per cent of one
  core; no rate is known beyond 25. Its peak resident memory was 327 to 380 MB in holding runs with
  no browser open at 12 to 25, and 425.1, 361.2 and 433.4 MB in the three working runs at 25. Each
  agent process used about 3 to 5 CPU s and 251 to 290 MB median peak and was kept 110 to 123 s
  after its result (n=231).
- **The sidebar.** In the web client, running threads sit on a collapsed "Working N" shelf, a
  setting on by default and absent when threads are grouped by folder, while the opened thread
  stays visible (`t3code/packages/contracts/src/settings.ts:583`); other clients were not looked at.

![T3 Code's web client 29 seconds after 25 threads were started together: one of them, opened from the sidebar, shows only Starting Claude, and the sidebar's Working 25 shelf lists threads each Working 29s](merge-agent-sessions/t3-25-threads-starting-dark.webp)

The pictured thread was second to last to start; its label is the same while a turn waits in the
pool and while the process starts. The board's records show 0 / 6 / 25 running agents an hour
(n=433), so 25 threads is its busiest hour, not its typical one. The figures bound T3 Code's server,
not the board's work: the cheapest model, short tasks, starts from the command line, one client;
nothing above 25 threads, no restart, no Codex, no worktree and no Linux machine was run.

## What the Symphony needs of whatever holds an agent

The board touches an agent at twenty points, from its launch to its token count, listed as L1 to L20
in [harnesses as the seam](../../engineering/analysis/merge-harness-seam.md#the-symphonys-needs-of-a-harness).
The table groups them, with what a T3 Code thread hosting Claude carries today: "as is", or "with
work" (fork code or a new path).

| Group | What the board needs | Inside a T3 Code thread today |
|---|---|---|
| Launch, session id, model, mode (L1-L4) | Start the agent with a known session id, handle, model (on a task of an open experiment, the model of its arm, `docs/workflow/TASKS.md:3786-3791`) and permission mode | With work: an outside launcher would use T3 Code's `t3_thread_launch` tool over `/mcp`, which refused the credentials tried (one probe each); model as is; Claude Code's auto maps through (read) |
| First prompt and skills (L5, L7) | Give `/work SLUG HANDLE` and have the project's skills expand | As is: skills expanded natively (run, one run each) |
| Startup dialogs (L6) | No dialog blocks a fresh start | As is: T3 Code answers its own (read) |
| Allow rules (L8) | The project's rules let board commands through | With work: 20 of 20 board commands met an approval in Supervised (run, one trial) |
| Heartbeat, memory guard, tokens (L9, L10, L20) | The hooks run on each tool call and count tokens | As is: hooks on 32 of 32 calls (run), with three heartbeat timeouts and a partial token count |
| Messages and the owner's chat (L11, L19) | The board writes into the live session | With work: delivered until the idle release, then by `thread send` by hand (run, one run) |
| BLOCKED and pending prompts (L12) | The board sees an agent waiting on a person | As is for reading, answered by a person in the page; T3 Code's `t3_pending_request` tool cannot approve (`t3code/apps/server/src/mcp/toolkits/thread/tools.ts:130-132`, read) |
| Restore (L13) | A lost session resumes with its conversation | As is: T3 Code resumes a thread on its own (run, n=1); the board's restore would become opening the thread (read) |
| Reap, close, Go to session (L14, L15) | Sweep idle and missing agents, close them, and open an agent's live session from the agents page or a task by its Go to session control (`docs/workflow/TASKS.md:3401`) | With work: the thread view stands in for the terminal (read) |
| Sub-agents and reviewers (L16, L18) | One session per role, sub-agents inside it | With work: one thread per role; the Agent tool inside a T3-started session not tried |
| Recorded builds (L17) | Builds and tests name the session that ran them | With work: no per-thread `TASKS_SESSION`; `T3CODE_THREAD_ID` exists (read) |

Two facts, read, hold throughout. The board's callback address for a local socket (`uds:`) takes
any socket, so a thread's socket needs no new kind of address
(`crates/tasks/src/store/callbacks.rs:2043-2055`). A session's liveness does not rest on the
heartbeat alone, since every board command counts and a running build's recorder beats every 20 s
(`docs/workflow/TASKS.md:3312-3313`, `:3365-3369`). Pi, the third kind of board agent, is held as
the other two are: the board launches, restores and closes it in a terminal of its own
(`docs/operations/PI.md:3-5`). Oh-my-pi, another harness, and the Agent Client Protocol, the open
protocol by which an app drives a coding agent, are other ways to hold an agent:
[harnesses as the seam](../../engineering/analysis/merge-harness-seam.md).

## Claude Code's features and a person's thread

A thread drops some of what Claude Code does in a terminal: a running workflow stops only as a
whole (n=1 and n=2) and a server restart kills it (n=1), "Always allow this session" did not carry
over after a release and resume (n=1, the next command a different one, so a narrow session rule
fits too), and the web composer has no plan control and no view of the hooks; a custom sub-agent
shows as a read-only card with a side panel (n=1)
([Claude Code inside T3 Code](merge-claude-code-parity.md#beside-the-symphony)). In a thread a
person sees each tool call as it runs, approves it in place, steers, queues, stops and hands the
thread to another model, while the board's task thread is a shared record of the roles on one task
and each agent's live session stays in a terminal the page links to (read;
[threads and chat](merge-threads-and-chat.md)).

## A: board agents as threads

**What it is.** At the end the board starts every agent it staffs as a thread of the product's one
server, which a person can open, read, approve, answer and steer in the page. The two answers differ
only at the end: at the merge's first stage the board's launcher runs unchanged under A as under B.
Board agents then move to threads as the fork code they need is built, and local terminals stay
one provider of the board's execution attempts, as they are its first today
(`docs/engineering/EXECUTION_ATTEMPTS.md:9-10`, read), until a card of their own retires them.

**What it gains.** Every top-level board agent becomes a thread: its tool calls shown as they run,
its approvals and questions answered in the page, words steered into its turn (run, sessions
trial). The board's pages cannot do this today: a prompt waits in the agent's terminal and BLOCKED
tells the orchestrator once (read). The gain is smaller than it reads. This repository's rule
starts executors and reviewers by default as an in-process sub-agent or a headless `claude -p` run,
and in a terminal of their own only when the work needs one (`RULES.md:121-126`,
`workflow/claude-first-agents`); T3 Code draws a sub-agent as a read-only card (n=1), so the
thread view reaches top-level sessions only. How many of the board's agents run as sub-agents or
`claude -p` runs was not counted, and the records cannot say: 1,753 of 3,001 sessions record no
model at all.

**What it takes**, none of it sized in lines or agent-days: a launch path from the board into the
fork's server, which does not exist; delivery to an idle thread after the hard-coded two-minute
release; a health model that reads a thread's state, since a waiting thread reads stale from 90 s
and lost from 600 s while T3 Code can still resume it (read); stand-ins for restore, reap, the pane
watch, BLOCKED and Go to session, which have no counterpart in T3 Code (read); agents that survive
a restart; a permission mode for board threads
([permissions and pipelines](permissions-and-pipelines.md)); and a start queue at 25 threads
behind the pool of 4. That code falls in T3 Code's most-changed agent files: of the 6,424 commits
in the four weeks to the commit read, 200 touched `Orchestrator.ts`, 156 `ClaudeAdapterV2.ts`, 39
`ProviderSessionManager.ts`, 18 `EffectWorker.ts` and 951 the `orchestration-v2` folder (counts of
commits, not of conflicts). How the fork holds such code is
[keeping up with upstream](../../engineering/analysis/merge-upstream-tracking.md#the-choice), which
recommends keeping the product's code in modules of its own with thin hooks into T3 Code's files.

**Migration requirements from the trials.** Surviving a restart: T3 Code ended its agent when its
server stopped (n=1 in each of two trials). The board's own delivery after the idle release (one
run). The allow rules as the gate (one trial). In one two-session run the board showed a rounded
2M tokens in 30 calls and the transcripts held about 2.25M in 35.
The cause of the difference is open. The trial covered Claude only.
At least 252 of the board's 3,001 sessions started from 2026-11-13 to 2026-12-01 used Codex.
Another 1,753 had no recorded model. Hosting the board's Codex and Pi agents remains untested. If the
product ships T3 Code's desktop app, as [the desktop app](merge-desktop.md#the-choice) recommends,
that app starts the server as its child, so quitting the app would end every hosted agent unless
the server runs on its own (read; [its later card](merge-desktop.md#what-a-later-card-decides)).
Everything of A at the end was read or inferred; nothing of A was run.

## B: board agents in terminals

**What it is.** Through every stage and at the end, the board's launcher starts the agents it
staffs in terminals that outlive the server, as it does today (read). Whether it is ported to
TypeScript or kept as a Rust program follows a later card on where the board itself ends
([one backend](../../engineering/analysis/merge-one-backend.md#what-a-later-card-decides)). A
person's own chats and one-off sessions are T3 Code threads, as T3 Code's client, the one
[the client](../../engineering/analysis/merge-client.md#the-choice) recommends, brings them. A task
links to the threads that worked on it and a thread to its task; how is a detail for the plan.

**What it costs.** The launcher is carried for good outside T3 Code's files:
`crates/tasks/src/launch` holds 10,923 lines with inline tests at `b28ecf796` and saw 138 commits in
the four weeks to it (counted for the card, no audit), and it also launches and restores Pi
(`crates/tasks/src/launch/mod.rs:467`, `crates/tasks/src/launch/restore.rs:310`). The product keeps
two ways of holding an agent, each with its own view: a terminal opened from the board, and a
thread. The links between tasks and threads are neither built nor sized. Since the approved
[machine-agents-whose](users-and-identity.md#machine-agents-whose) makes every agent session on the
owner's machine both personal and the board's, a person's own thread still needs a board delivery
path after the idle release, under B as under A.

**What it loses and keeps.** A board agent is not a thread: no tool calls, approvals, questions or
steering in the page, and its prompt stays a BLOCKED line answered in its terminal (read); usage is
split between the board's count and T3 Code's. Nothing is added to merge from T3 Code's agent
files, every verdict the owner has approved stands (the card lists them), and the way to A stays
open.

## What the fork hosting examples establish

The checked forks make thread-driven board work concrete. T3o links staged cards to native
threads; Foredeck adds verification and reviewed execution settings; the separate board client
launches an orchestrator and delegates through T3. These implementations deserve a narrower claim
than a board-managed fleet preserving work and approvals across a server restart. No surveyed fork
was run for that condition. Reusable workflow state, a new wake or a provider session identifier
is not evidence that the interrupted turn continues once, with the same pending approvals.

Foredeck's optional Devin Cloud path is a useful counterexample to equating remote sessions with
that guarantee. Its adapter explicitly declares `pendingRequestsSurviveRestart: false` and no
local command/file approvals. Approval happens remotely; the provider defaults off and requires
configured access. These examples do not prove the approved A direction's recovery requirements.
A migration trial still needs to exercise restart, duplicate work, delivery and approval
preservation together.
[Adapter capabilities](https://github.com/artembatutin/foredeck-t3code/blob/9403ba0e9f375b77f2e12fd644b7af51145b7b52/apps/server/src/fd/devin-cloud/adapter.ts#L44-L94)
and
[default-off setting](https://github.com/artembatutin/foredeck-t3code/blob/9403ba0e9f375b77f2e12fd644b7af51145b7b52/packages/provider-acp-registry/src/fd/devin-cloud/index.ts#L39-L44)
.

## No third answer, and the other backends

The approved thread UI direction does not select a server or client shell. The current
[backend proposal](../../engineering/analysis/merge-one-backend.md#merge-backend-authority)
weighs Symphony authority with selected T3 UI against T3 authority; either must provide the
board-to-thread launch, permission and recovery path. A thread view alone establishes none of
those capabilities. Keeping two unchanged systems behind one address also leaves the observed
idle-delivery and restart behavior unresolved. With no merge, the original card is not needed.
Retiring local terminals remains a later decision, before that step is taken.

## The choice

The approved card sets A as the end state: the board agent's thread opens from its task, with
live tools, questions, approvals and steering in the product. The initial terminal launcher
remains until roles can move with their work, approvals and addressed messages preserved.
No board-to-thread migration has run. Auto mode or a trusted folder has not been shown to keep
the project's allow rules' effect in this path; the permission policy needs its own decision.
The card below retains its original options, recommendation and evidence, followed by the
owner's verdict and the reply.

- [r] **merge-agent-hosting** — Board agents start in terminals during the first stage. Where should they run once the merge is complete? A: run them as T3 Code threads, with their tool calls and approvals in the product. This requires a way to preserve live work over server restarts. B: keep board agents in terminals opened from the board and use T3 Code threads for your own chats. Recommended: B. T3 Code ended its agent when its server stopped in each of two trials. The Symphony’s terminals outlive its server, which reloads on a green release. The size of a thread implementation that preserves their work and approvals is unknown. Approve and say A or B in the note, or comment. Not needed if **merge-backend** is D. *After:* merge-backend. [[analysis/merge-agent-sessions#The choice]]
  [2026-12-03 16:34] agent — Posted for the board task `docs/t3code-merge-evaluation`.

    **What was measured.** A SIGTERM to T3 Code's server mid-turn ended its Claude agent and cut the running build at step 40 of 90, and after the restart a continuation started by itself re-ran the build and asked again for the approval already given (n=1); a running workflow ended the same way (n=1). T3 Code released an idle Claude process 120.02 / 120.15 / 120.85 s after its last result (least / median / most, n=30), and after that release a board message stayed in the board's inbox until the thread was written to by hand (one run). In Supervised mode 20 of 20 board commands met an approval, 11 of them single commands the allow rule matches (one trial). With 6 to 25 threads at once all 231 completed, at 25 4 of 175 starts were refused on a locked SQLite file, and the last thread started 28 to 127 s after its request (7 runs, wall clock, loaded machine), against the board's 0 / 6 / 25 running agents an hour. No agent the board launched has run in a T3 Code thread: what was run is the reverse, a board task worked by hand from inside T3 Code threads, where the project's hooks ran on all 32 tool calls of two sessions and the heartbeat hook passed its 10 s limit in 3 of the 5 turns that ran tools, on a loaded machine. The Symphony's side was read in code and documents, not run.

    **A, board agents as threads.** At the end every agent the board staffs is a thread of the one server; it starts as B, and local terminals stay one provider of the board's execution attempts until a card of their own retires them. Its gain comes first: the thread view, with approvals and questions answered in the page. It is smaller than it reads, since executors and reviewers here run by default as sub-agents, which show as read-only cards (n=1), or as headless `claude -p` runs, and how many board agents run so was not counted. Its costs: the stop at a restart (n=1 in each of two trials); no board message after the two-minute idle release (one run); the allow rules no longer the gate (one trial); and a land refused once after a thread started in the main checkout, without T3 Code's worktree option, left that checkout on the task's branch (n=1). Each is closed only by fork code in files with 200, 156, 39 and 18 of upstream's 6,424 commits in four weeks (commits, not measured conflicts), none sized, against the recommended B of **merge-fork-holding**, the product's code in modules of its own with thin hooks.

    **B, board agents in terminals.** The board's agents stay in terminals that outlive the server at every stage, and a person's own chats are threads. It keeps two ways of holding an agent for good, and the launcher kept or ported (10,923 lines at `b28ecf796` and 138 commits in the four weeks to it: counted, no audit), which also launches and restores Pi (`crates/tasks/src/launch/mod.rs:467`, `crates/tasks/src/launch/restore.rs:310`). The thread interface then reaches a person's own chats and not the board's agents, and no size exists for the links between a task and its threads. Under the approved **machine-agents-whose** a person's own thread still needs a board delivery path after the idle release, as under A. It adds nothing to merge and keeps every approved verdict. "Terminals only" is not offered: under the recommended backend and client T3 Code's threads are in the product anyway, so it means removing T3 Code's chat from the fork, or leaving it, which is B.

    **Why B.** Every gap A opens for the board's agents (the stop at a restart, no board message after the idle release, the allow rules no longer the gate) is closed only by unsized fork code in T3 Code's most-changed agent files, while B adds nothing to merge, keeps every approved verdict and leaves the way to A open; the way back from A, once terminals are retired, is rebuilding the launcher, restore, reap and the pane watch. How much the restart weighs depends on how often the merged product would restart its server, which is not known. Against B: the thread interface you named does not reach the board's agents, the launcher is carried for good, and two views stay. Weighed by what you asked alone (a thread interface with agents, no separate systems, one backend and harnesses from upstream), A would be the end state, started as B, with retiring terminals a card of its own; that case does not carry, because every loss A brings needs unsized fork code in those files, the thread view reaches top-level sessions only, and nothing of A was run. What would change it: a trial in the fork in which six or more board agents held as threads keep working across a server restart, with no work run again and no approval asked again, makes A the answer; your saying that seeing, approving and steering the board's own agents as threads is what the merge is for, and that an interrupted turn at each release is acceptable, makes A the answer, started as B; **product-concept-model** answered B (projects and named agents, two kinds, with a session shared by both that belongs to a task or to none) weighs toward A ([projects, sessions and named agents](projects-sessions-agents.md#the-choice)). You have not said whether the board's agents must outlive a server restart.

    Paperclip's warm runner gives A a design to examine for reconnecting a board agent. The remaining test is whether the same live turn and its waiting approval survive a controller restart. [The two agent paths](#the-two-agent-paths).

    **Earlier verdicts checked.** None decides this card. B overturns nothing; A as restated overturns nothing at this card; the later card that retires terminals would take back "Local terminals would keep working". **execution-provider-attempts**, approved: "[2026-11-17 20:35] owner · approved — Yes" (`docs/engineering/analysis/remote-execution-attempts.md:72`), on a card that says "Local terminals would keep working." (`:68`). B keeps it; A as restated keeps local terminals as one provider and does not take it back; the later card that retires terminals would, and its attempt record is how A would move roles one at a time. **server-socket-hand-over**, approved: "[2026-11-15 06:48] owner · approved — A" (`docs/engineering/analysis/code-review-2026-11.md:433`). Under A a hand-over would also have to carry the agents, which T3 Code does not do; it is already counted as overturned by **merge-backend** A unless rebuilt in Node, not by this card, and is named once so it is not counted twice. **dream-trigger**, approved: "[2026-12-01 09:59] owner · approved — A. same type of count should apply to the release candidates too." (`docs/workflow/analysis/dreaming.md:199`): a release run counts only landings agents worked, dreams and refactor reviews among them, about one every 27 landings rather than 20 (`docs/workflow/RELEASES.md:1214`, `:1223`, `:1234-1236`), which sets how often a restart would reach agents under A; it says nothing of whether they must outlive one. **pi-board-agent**, approved: "[2026-12-01 16:36] owner · approved — A", and **pi-first-step**, approved: "[2026-12-01 16:38] owner · approved — A" (`docs/engineering/analysis/pi-as-a-board-agent.md:60`, `:397`). Pi is a third kind of board agent, off unless a project switches it on; the board launches it in a terminal that outlives the server and restores it like the other two (`crates/tasks/src/launch/defaults.rs:47`, `crates/tasks/src/launch/mod.rs:467`, `:780`, `crates/tasks/src/launch/restore.rs:310`), but gives it each job by a launch of its own, as `hc send` hands it text it takes for no command (`docs/operations/PI.md:66-69`). Whatever holds board agents must carry it: under B the launcher does as it stands, under A T3 Code's pi driver would, which releases an idle pi after 30 minutes (read). **pi-claude-subscription**, approved: "[2026-12-01 16:38] owner · approved — B" (`docs/engineering/analysis/pi-as-a-board-agent.md:174`): a Pi board agent reaches Claude only through pi-claude-bridge on the machine's own `claude` sign-in and keeps no Claude token of its own (`crates/tasks/src/launch/defaults.rs:59`, `docs/operations/PI.md:47-51`), which the launcher does under B and T3 Code's pi driver would have to do under A; it decides neither. **settings-agent-off**, approved: "[2026-11-21 17:34] owner · approved — A" (`docs/product/analysis/settings-page.md:367`): off refuses a launch and the pages stop offering the agent; either host must honour it. **dream-experiments**, rejected: "[2026-12-01 10:02] owner · rejected — a human deciding goes against the principles of self improvement." (the first of its three sentences, `docs/workflow/analysis/dreaming.md:536`): while an experiment is open the board starts a task's role on the model of its arm (`docs/workflow/TASKS.md:3786-3791`), which either host must honour; the launcher does under B, and A's launch path, not built, would have to. **machine-agents-whose**, approved: "[2026-11-26 08:06] owner · approved — A" (`docs/product/analysis/users-and-identity.md:1521`): every agent session on your machine is both personal and the board's, so a person's own threads (both options) and board threads (A) need the board's power check and a delivery path after the idle release, a condition on both. **review-not-own-agent**, approved: "[2026-11-23 11:10] owner · approved — This should follow the member/owner aspect. If the person can interact with agents on a task, so should their own agents too. This sounds like A" (`docs/product/analysis/users-and-identity.md:1584`): it says where a person's own agents may act, not where they run. [owner-asks](owner-asks.md#L44), approved then rejected: "[2026-11-11 19:33] owner · approved" and "[2026-11-11 22:19] owner · rejected — it should not be in the same page as tasks. That page is already bloated with too many things." (`docs/product/analysis/owner-asks.md:56`, `:58`): it supports keeping a person's chats apart from task work, as both options do. **agents-page-orchestrator-first**, rejected: "[2026-11-17 12:13] owner · rejected — I would like to explore a mix of C and B. A "card" per orchestrator, but instead of column based, make it full width and with more details like in B." (`docs/product/analysis/agents-page.md:184`): more detail per orchestrator is wanted; a thread view (A) is one way, a richer board page (B) another. **desktop-client**, approved: "[2026-11-11 16:24] owner · approved — A" (`docs/product/analysis/desktop-client.md:245`), with the answer of 15:26 on the same card: "Yes. We should also have different users in the future, so that asks / notifications could be targetted to specific people." (`:217`). Notices of agents' questions are wanted: T3 Code's clients notify on approval and input (read), which board agents get under A; under B the board's own notices carry them.

    **Where the detail is.** [The two agent paths](#the-two-agent-paths), [what was run](#what-was-run), [what the Symphony needs](#what-the-symphony-needs-of-whatever-holds-an-agent), [A](#a-board-agents-as-threads), [B](#b-board-agents-in-terminals), [what a later card decides](#what-a-later-card-decides), [how it was measured](#how-it-was-measured); [one backend](../../engineering/analysis/merge-one-backend.md#the-choice), [keeping up with upstream](../../engineering/analysis/merge-upstream-tracking.md#the-choice), [Claude Code inside T3 Code](merge-claude-code-parity.md#beside-the-symphony).
  [2026-12-05 22:26] owner · approved — A - the whole point of T3 code is to have a better UI based approach instead of relying solely on terminal based usage
  [2026-12-05 22:28] agent — A is the target for board agents. Open a task’s agent thread in T3 Code to see tool calls as they happen, answer questions, approve actions, and steer the work. The first stage keeps the current terminal launcher. Before moving a role to threads, we need to show that a server restart preserves its work and approvals, and that messages reach it after it goes idle.
  [2026-12-05 22:28] agent · resolved
  [2026-12-06 06:55] agent — You confirmed A: “start using t3code’s threads for our sessions (instead of only using herdr/terminal).” Reuse the selected thread UI and interaction logic with Symphony’s Rust backend. Start with a task-linked Codex session, live messages and tool activity, and human responses or approvals. Keep the terminal path during migration. This scope does not select the rest of the T3 feature catalogue.

## Task-linked Codex thread landing

The proposed task-linked Codex conversation is opt-in on the host machine and opens alongside
the task discussion and terminal session. It does not migrate board agents or establish
native-app parity. The current result is not ready to land. The UI needs revision in line with
the [fresh workspace direction](../../engineering/analysis/local-and-remote-factories.md#native-workspace-and-remote-execution)
and independent visual critique before a new owner request.

- [-] **task-codex-thread-landing** — On a task page, you can open a Codex conversation, follow its work and allow or deny a command after seeing where it runs. Keep the task discussion and terminal session alongside it. Is the implemented desktop and phone experience at [PR 482](https://github.com/heavenstudio/symphony/pull/482), head `ae4e507520845b123544b78dc4052ea66b562180`, ready to land? [[analysis/merge-agent-sessions#Task-linked Codex thread landing]]
  [2026-12-07 18:00] agent — Pending for `app/task-codex-thread`. [Before views](/task/app/task-codex-thread#message-31854), [updated evidence and checks](/task/app/task-codex-thread#message-31919) and [independent review](/task/app/task-codex-thread#message-31936) are on the task. Updated views: [desktop light](/artifacts/uploads/da2773fdfc0529298c7845579256bbec4b387468b8c03987836da906e2e11234.png), [phone light](/artifacts/uploads/3688acca2a9dd207dfddf033f93cd29d086c36b98aaacbc8b04e9773cdfad4b4.png), [desktop dark](/artifacts/uploads/cd1e79f3e4b995421b988c6cd5bb35c4a602eb287e5d48dc94c1d9040642a66d.png) and [phone dark](/artifacts/uploads/a35a80160bc9f46f57211adf2ddb5a21f7082026be05adcb0529c84e2c096790.png). The resolved [hosting choice](#merge-agent-hosting) sets the direction, not this landing verdict. Neither the independent review nor the size-budget decision supplies that verdict. This card does not ask for native workspace approval or managed service ownership.
  [2026-12-07 18:02] owner · rejected — what do I need to approve there? the design sucks
  [2026-12-07 18:02] agent — Recorded from [the task thread](/task/app/task-codex-thread#message-32373) for this exact head. Keep the technical evidence. This result is no longer awaiting approval, and no backend-only split or landing was authorized.

## What a later card decides

These implementation decisions follow the approved A direction. They are named here and not posted; each row gives the
evidence there is and what is missing.

| Decision | Evidence | Missing |
|---|---|---|
| Retiring local terminals, asked before that step; it would take back "Local terminals would keep working" on [its card](../../engineering/analysis/remote-execution-attempts.md#execution-provider-attempts) | The board's launcher is the first provider of execution attempts (read) | Any run of a board agent as a thread |
| Keeping board agents alive across a server restart, by a hand-over in Node or a host for agents apart from the server | T3 Code ended its agent at a stop (run, n=1 in each of two trials) | Any design or trial of either |
| The idle release as a setting, or board messages through T3 Code's own queue | The two minutes are hard-coded (read); a board message stayed in the inbox after the release (one run) | Fork code that delivers one, and its merge carry |
| Widening the start pool of 4 as fork code | No setting changes it (read); the last of 25 threads started 28 to 127 s after its request (7 runs, wall clock) | A run with a wider pool |
| The permission mode of board threads: Supervised with a trusted folder, Auto, or Full access | 20 of 20 board commands met an approval in Supervised (one trial) | A run of any of the three |
| Who owns T3 Code's worktrees against the board's sweep, and binding a thread to the board by `T3CODE_THREAD_ID` | T3 Code keeps its worktrees in its own data folder by default (`worktrees` under its `--base-dir`, `t3code/apps/server/src/config.ts:166`; a setting moves them) on `t3/` branches (read); a land refused from the main checkout (n=1) | How T3 Code treats a thread whose worktree the sweep removed |
| Pi and Codex board agents under T3 Code's drivers, or in a terminal | On a stub model, under a catchable stop signal, pi's children exited and the thread then continued the same pi session file (two runs, another harness); the board launches Pi in a terminal, where it reaches Claude through pi-claude-bridge (`docs/operations/PI.md:47-51`, `:59-63`); Codex threads share one app-server per instance (read) | Any Codex or Pi board agent under T3 Code |
| The order in which roles move, through the board's execution attempts with threads as one provider beside local terminals: how A would proceed, not a third answer | The attempt record exists (read) | A thread provider for it |

## How it was measured

The Symphony's code and documents were read at `b28ecf796` and checked again at `b67d872b2`, 100
commits later: every line citation of the repository is numbered at `b67d872b2`, and each
statement about the Symphony holds there. The trials ran against `b28ecf796` or the installed
release, as each says, and their figures were not taken again.

The four trials ran on 2026-12-01 on one macOS machine that the Symphony's own agents were loading
at the same time; the board's day files cover 2026-11-13 to 2026-12-01. Wall-clock figures are
"wall clock, loaded machine"; CPU seconds, counts and orders are the figures that load does not
distort. Each trial was checked by a second reader against its raw data, and audited once or twice
more against what it was asked; where an audit asked for repairs, the trial's account was repaired
and the repair checked again.

### The sessions trial

**Question.** How T3 Code starts, hears, steers, stops and resumes a Claude Code and a Codex agent,
set beside how the Symphony does it as read.

**Method.** Four T3 Code server starts on one data folder of its own (T3 Code's `--base-dir`),
under the real home folder of the account, so the Claude Code and Codex programs found there ran
under the machine's own sign-ins and read that person's Claude Code and Codex set-up, with
Supervised set before the first start and usage access denied; a 3-file fixture (`README.md`,
`calc.py`, `build.sh`, which prints one step a second, 90 steps with `long`); driven by T3 Code's
command line and a headless Chrome; a process sampler every 2 s following only the server's
descendants. Versions: T3 Code 0.1.13 at
`ec128fa4f9`, Claude Haiku 5.5 at low effort, Codex gpt-6-luna at low effort. 13 real model turns,
one over the trial's own budget of 12, when a delegated child's end woke its parent. The Symphony's
side was read in its code and documents and pictured read-only (93 GETs, no other method); its day
files were counted read-only, the 66 release filers from
`data/symphony-agent-activity-counts.txt`. The trial hours' one-minute load means were 84 and 153
(peaks 183 and 343).

| Figure | Value | n |
|---|---|---|
| Server start to ready (wall clock, loaded machine, approximate) | 5.7 / 11.9 / 20.6 s | 4 |
| Server CPU at ready | 2.50 CPU s | 1 |
| Server peak resident memory | 338 / 377 / 438 MiB | 3 |
| Idle server CPU, control | 0.08 / 0.10 / 0.31 CPU s per 30 s | 3 |
| Idle time before a Claude process closed (T3 Code's log clock) | 120.02 / 120.08 / 121.03 s | 4 |
| Codex app-server end after its thread's last turn | 113 / 116 / 184 s (±2 s) | 3 |
| CPU of one Claude agent process over its life | 1.57 / 2.35 / 4.68 CPU s | 6 |
| Peak resident memory of one Claude agent process | 254 / 294 / 323 MiB | 6 |
| CPU of one Codex app-server over its life | 1.33 / 1.40 / 1.46 CPU s | 4 |
| Peak resident memory of one Codex app-server | 182 / 192 / 195 MiB | 4 |
| T3 Code's instructions added (Claude / Codex) | 6,415 / 6,428 characters | 1 each |
| Handoff given to Codex on a switch | about 15 KB, 22 items, 0 omitted | 1 |
| Real model turns | 13 (budget 12) | 1 |
| Symphony sessions started per hour | 0 / 2 / 49 | 433 hours |
| Symphony running agents, peak per hour | 0 / 6 / 25 | 433 hours |
| Symphony sessions started, changes to stale, changes to lost (19 days) | 3,001 / 49,539 / 1,286 | 433 hours |

Its eleven limits, in short: each behaviour seen once on a 3-file fixture on a loaded machine; the
Symphony's side documented, not observed; no like-for-like comparison of reliability, cost or
speed (13 fixture turns against 19 days of production); stale and lost are health transitions, not
failed sessions, and 1,753 of 3,001 sessions record no model; Codex steering, a Codex mid-turn
stop, two threads at once, a reboot, the Cost and Tokens tabs and the time to a first token not
tested, and Codex threads sharing an app-server read, not observed; concurrency left to the
concurrency trials; that no build survived the stop not shown, since the build ran in its own
process group outside the one T3 Code's watchdog ends and the sampler followed only the server's
descendants; some behaviour credited to T3 Code comes from the running person's configuration,
which T3 Code loads; ten drivers registered, two run; one delegation refusal by a low-effort model,
not a rule; and the 30-second server-CPU buckets made by a script that was not kept, so of them
only the rounded "about 0.2 against about 0.6 CPU s per 30 s" stands (none is used on this page).
Two audits both asked for repairs; the account was repaired and the repair checked.

### The complement trial

**Question.** Whether the board's contacts work when a board task is worked from inside T3 Code
threads, with neither program changed.

**Method.** A scratch board ("Harbor Ledger") with four tasks filed, of which one,
`ledger/berth-fee`, was worked; an orchestrator handle and the made-up handles rapid-plover
(executor) and coral-gecko (reviewer). Two T3 Code servers, each with a data folder of its own (T3
Code's `--base-dir`): the first, on which the task was worked, under the real home folder of the
account, so its Claude Code and Codex programs ran under the machine's own sign-ins and every
Claude turn read that person's user-level settings, allow rules, plugins and hooks beside the
project's; the second, for the import, under a made-up home holding one terminal transcript, whose
Claude child was given the real home to sign in, a workaround. A scratch Symphony
from the installed release of 2026-11-27 (its code read at `b28ecf796`; the two may differ).
Claude Code 2.1.333, the Agent SDK 0.3.321, Node 26.13.1. The trial chose Supervised; an approver
script pressed Approve; every hook ran through a logging wrapper. 7 Haiku turns at low effort: a
setup probe, three executor turns (one answering the board's message) and a reviewer turn on the
first server, a terminal `claude -p` run, and one turn of the imported session on the second.

| Figure | Value | n |
|---|---|---|
| Approvals per Supervised turn | 1 / 3 / 15 (25 in all, 23 in the task's turns) | 5 turns |
| Board commands that met an approval | 20 of 20 (11 single, 9 compound) | 20 |
| Approvals by kind | 20 board commands, 2 file writes, 3 other commands | 25 |
| Symphony hooks per Bash call | 2 / 3 / 3 | 26 |
| Tool calls with no hook run | 0 of 32 | 32 |
| Wrapper calls during the trial | 164, 158 from the two T3 Code sessions | 164 |
| Turns showing "A hook didn't answer in time" | 3 of 5 turns that ran tools | 5 |
| T3 Code turn length (wall clock, loaded machine, with approval waits) | 26 / 97 / 413 s | 6 |
| Idle release after a turn (wall clock, loaded machine) | about 2 min | 1 |
| Tasks-beat hook CPU, replayed synthetic events for an unbound session: a call with no session key; a read; a board command | 0.01 / 0.01 / 0.02, 0.01 / 0.01 / 0.01 and 0.08 / 0.08 / 0.08 CPU s | 5 each |
| Meter controls: `sh -c true`, a Python loop | 0.00 / 0.00 / 0.00 and 2.64 / 2.70 / 2.73 CPU s | 3 each |
| Tokens the board counted, at the land | 2M in 30 calls | 1 |
| Tokens in the two transcripts | 35 calls, about 2.25M | 35 |
| Checkpoint refs under `refs/t3/` | 9 | 9 |
| T3 Code server 1 CPU over its life | 70.01 CPU s | 1 |
| Imported transcript growth after one turn | 46 to 77 lines, one session id | 1 |

The hook replay is synthetic and unbound: 0.08 CPU s is not the cost of a bound session's beat in a
T3 Code turn, which was not measured. Its eleven limits, in short: one run of each step, the
approval counts a product of the chosen mode and of the model's command shapes; the real home
loaded the running person's settings, and why 3 non-board calls ran without a prompt is not
established, while the 3 hook timeouts were the project's tasks-beat; the untrusted-folder cause
seen only in a terminal run, the trust step not taken; the board's token count partial; the
callback lasting only until the idle release, and `/mcp` needing a client that signs in by OAuth;
the import per project, over the last 30 days, in Full access; the switches between apps a written
walk-through, not a measure; wall-clock figures on an overloaded machine; the land refusal following
from the thread's start in the main checkout; messages during a pending turn or approval, Codex and
Full access for board work not tried; the installed release and the code read possibly different.
Two audits both asked for repairs; the account was repaired and the repair checked.

### The concurrency trial, 1 to 6 threads

**Method.** 1, 3 and 6 Claude threads started at once, n=3 runs per level, each thread holding:
an agent kept almost silent for two minutes by a shell sleep loop, 2 to 4 Haiku requests, in Full
access by default, all in one shared folder. A sampler in rounds 3 to 30 s apart (per-run medians
5 to 15 s), idle and burner controls, and a prober of one light endpoint, which answered 356 of 356
probes with 200 (medians 6 to 17 ms, wall clock). The one-minute load at run starts was 75 to 165.
Cost 0.1363 USD over 75 model requests.

| Level | Server CPU over idle per run | Server peak resident memory | Summed resident memory, largest round |
|---|---|---|---|
| 1 thread | 1.08 / 1.10 / 1.60 CPU s (within idle noise) | 236 / 248 / 268 MB | 509 / 521 / 553 MB (upper bound) |
| 3 threads | 4.39 / 5.66 / 5.76 CPU s | 274 / 279 / 284 MB | 995 / 1027 / 1049 MB (upper bound) |
| 6 threads | 6.49 / 7.17 / 8.26 CPU s | 282 / 313 / 317 MB | 1750 / 1845 / 1853 MB (upper bound) |

At 6 the fifth and sixth threads started 3.2 to 9.4 s after their request against 1.1 to 3.4 s for
the first four, in all 3 runs, which fits the pool of 4 but is inferred. Its sixteen limits, in
short: measured at 1, 3 and 6 only; the 1.2 CPU s per thread an average, not a constant (about 2.0
from 1 to 3 and 0.7 from 3 to 6), which the fit over 1 to 25 below replaces; server memory slope
uncertain; the per-agent figure the cost of holding a process alive, with the running person's
configuration loaded and no outside control; summed memory an upper bound; peaks missable between
rounds; "responsive" meaning only the light endpoint's 356 answers; the Linux slice read, not run;
the pool's role inferred; one folder, no worktree and no Codex; the load; the idle noise at 1; the
probe maxima by level; one picture's status resting on its data file; nothing above 6; one
untimestamped Node warning per thread not looked into. One audit found it good with stated limits;
the account was repaired and the repair checked; there was no second audit.

### The concurrency trial, 6 to 25 threads

**Method.** 14 runs at 6, 12 and 25 threads: holding runs (as above) at 12 and 25, unwatched and
one watched at 25; working runs of 7 tool calls each at 6 and 25, the third of each watched, that
is with one headless Chrome holding T3 Code's web client open; one bridge run, a holding run at 6
to join the first trial's series; a `claude -p` control (n=3). Threads were started only by
`t3 thread start` in one shared folder. Cost 1.548 USD over 1,039 model requests, all Haiku 5.5 at
low effort. Figures come from its `result.json` and `check.json` alone.

| Runs | Completed | Server CPU over idle per run | Server peak resident memory | Last thread's start (wall clock, loaded machine) |
|---|---|---|---|---|
| Holding 6, bridge (n=1) | 6 of 6 | 6.94 CPU s | 324.3 MB | 13.7 s |
| Holding 12 (n=3) | 36 of 36 | 10.13 / 12.07 / 12.28 CPU s | 327.2 to 368.3 MB | 18.2 to 31.2 s |
| Holding 25, unwatched (n=3) | 72 of 72 made, 3 starts refused | 23.02 / 24.96 / 26.88 CPU s | 343.9 to 380.3 MB | 67.7 to 112.9 s |
| Holding 25, watched (n=1) | 25 of 25 | 35.87 CPU s, kept out of the fit | 356.4 MB | 126.5 s |
| Working 6 (n=3, one watched) | 18 of 18 | 8.97 / 10.48 unwatched, 11.12 watched CPU s | 282.6 / 291.5 / 340.8 MB | 7.6 to 12.7 s |
| Working 25 (n=3, one watched) | 74 of 74 made, 1 start refused | 24.88 / 26.90 unwatched, 26.02 watched CPU s | 425.1 / 361.2 / 433.4 MB | 28.1 to 60.2 s |

The server's CPU over idle fits 1.06 + 0.98 CPU s a thread made, a fixed 1.06 plus 0.98 for each
thread (standard error of the slope 0.04; r2 0.98, the share of the spread the line explains),
over 16 unwatched holding runs from 1 to 25 threads, the two trials joined through the bridge run;
the 7 runs at 6 to 25 alone give 1.05 a thread. A straight line fails the test of fit when the
1-thread runs are included and passes from 3 threads up, so the cost a thread is not constant at
the low end. A working thread cost the server about the same CPU as a holding one at 25.

The one-minute load was 53 to 216 at the 7 runs of 25 and 53 to 246 over all 14, recorded at each
run start only. At 25, each run's last thread started, with the load at that run's start: holding
R1 67.7 s (197), R2 112.9 s (216), R3 75.1 s (133), R4 watched 126.5 s (198); working R1 60.2 s
(213), R2 31.2 s (100), R3 watched 28.1 s (53): 31.2 to 112.9 s over the 5 unwatched. A slot of
the pool holds T3 Code's baseline checkpoint (median 1.2 to 3.7 s by level) and `startTurn`, its
start of the turn including Claude Code's start-up (median 3.7 to 8.6 s); before the pool, 2.8 to
21.9 s passed at 25, read from span durations, not a lock trace. Live agents at 25 reached 25 at
once in four runs and 22 in one holding run whose 3 starts failed; the watched counts include
short probe processes. Summed resident memory of the server and all its processes at the peak
sampled round, an upper bound since shared pages count once per process: holding 12 3,008 / 3,166
/ 3,675 MB, holding 25 4,780 / 4,802 / 6,080 MB, working 25 6,619 and 6,224 MB unwatched and
6,509 MB watched. Each agent process used about 3 to 5 CPU s, against 2.61 to 3.12 CPU s for
`claude -p` alone on the holding prompt (n=3).

One light endpoint, the only route probed, answered all 4,731 one-a-second requests. One headless
browser watching (n=1 per level) received 192 to 563 WebSocket frames (0.56 to 1.85 MB) with no
socket dropped and no reload; the page's largest main-thread gap was 207 to 267 ms against 110 to
130 ms in its idle control, and watching made the server start short capability-probe `claude`
processes (28 in the watched holding run at 25, 10 in the watched working run). Nothing is known of
a slowdown from watching: of the two watched runs at 25, one had slower answers, including 3 over
1 s at the light endpoint, and more server CPU, and the other did not. The 231 threads wrote one
Claude Code session file each under the running person's Claude folder (inferred, not looked at).

Its limits, in short: the levels and run counts above, nothing above 25; one provider and model
with short tasks; one client; command-line starts in one folder, no worktree and no composer; the 4
lock failures, the server's own API untested; every wall-clock figure under the load above; the CPU
fit and its joining through one bridge run; the idle baseline one control per level; memory
sampled every 5 s and summed as an upper bound; the per-agent and `claude -p` figures; the pool and
what a slot holds; the last-thread start moving with load; the pre-pool stage read from spans; a
working thread costing the server about the same CPU as a holding one at 25; the watched runs n=1
per level; the shelf in the web client only; the prober's one endpoint; the cells with n=1 or 2;
Linux, Codex, larger models, long sessions and worktrees not run. It was checked, audited twice,
repaired and the repair checked.

### Borrowed trials and recounts

- **Native-workflow trial** (two audits, repaired, checked;
  [its section](merge-claude-code-parity.md#the-native-workflow-trial)): after SIGTERM to the
  server, Claude Code and its loop shells were gone within 9 s, and on restart T3 Code resumed the
  session and told the agent the background work was cancelled (n=1).
- **Claude-features trial** (one audit, repaired, checked; no second audit;
  [its section](merge-claude-code-parity.md#the-features-trial)): the sub-agent card, "Always
  allow this session" not carried after a release and resume (n=1, the next command a different
  one), and the same session id resumed with its context after a server kill and restart (n=1).
- **Pi under T3 Code** and the **ACP seam** (two audits each;
  [harnesses as the seam](../../engineering/analysis/merge-harness-seam.md)): a separate
  observation of another harness, not added to the restart counts above. On a stub model, pi's
  children got SIGTERM and exited when T3 Code's server was stopped with a catchable signal, and
  after restart the thread continued the same pi session file (two runs, no hard kill); T3 Code's
  pi driver releases an idle pi after 30 minutes
  (`t3code/apps/server/src/orchestration-v2/ProviderSessionManager.ts:96`, read).
- **Release tags**: 33 tags on 16 of the 19 days from 2026-11-13 to 2026-12-01, 1 to 4 a day,
  counted with `git for-each-ref refs/tags` in this repository, read-only. This repository's
  cadence over that window, not the fork's. A release run counts only landings of tasks agents
  worked, so it starts about every 27 landings rather than every 20 at this repository's mix
  (`docs/workflow/RELEASES.md:1214`, `:1234-1236`). A green release installs the release and the
  machine's server follows it by its own reload (`docs/workflow/RELEASES.md:1174-1177`,
  `:1391-1393`, `:1514-1517`, read).
- **The launcher's size**: 10,923 lines in `crates/tasks/src/launch`, inline tests included,
  counted with `git ls-files | xargs wc -l` at `b28ecf796`; 138 commits in four weeks, counted for
  the card with no audit.
- **T3 Code's commit counts**: `git log --oneline cefb544af3..ec128fa4f9 -- PATH`, the four weeks
  of 6,424 commits that
  [keeping up with upstream](../../engineering/analysis/merge-upstream-tracking.md#upstreams-pace-and-shape)
  reads, gives `Orchestrator.ts` 200, `ClaudeAdapterV2.ts` 156, `ProviderSessionManager.ts` 39,
  `EffectWorker.ts` 18 and the `orchestration-v2` folder 951: commits, not conflicts.

## Not established

- A restart of T3 Code's server with several board agents working, a hand-over, or a hard kill: the
  stop evidence is one agent in each of two trials; pi on a stub model is a separate observation.
- Any agent launched by the board in a T3 Code thread, and any launch path or callback kind into
  one; T3 Code's `/mcp` refused the credentials tried.
- Whether trusting the folder, or T3 Code's Auto mode, keeps the allow rules' effect; Full access
  for board work.
- Codex and Pi board agents under T3 Code; Codex steering and a Codex mid-turn stop; two Codex
  threads seen sharing one app-server.
- Claude Code's Agent tool, with worktree isolation, inside a T3-started session.
- How many of the board's concurrent agents are terminals, sub-agents or `claude -p` runs (1,753 of
  3,001 sessions record no model).
- The Symphony's launch, restore, messaging and restart behaviour as observed: it was read only.
- What a crash of an agent does under T3 Code.
- A size in lines or agent-days for A's fork parts or B's links, and any merge-carry measure for
  fork edits to the idle release, restart handling or the start pool.
- How T3 Code treats a thread whose worktree the board's sweep removed.
- The per-turn token cost of the about 6.4k characters and the 82 tools T3 Code adds to a Claude
  session.
- Anything above 25 threads, on Linux, with larger models, long sessions, worktrees or a second
  client; whether thread starts through the server's own API meet the SQLite lock.
- What ends a Codex app-server under T3 Code (ends at 113 and 116 s).
- How often the merged product's releases would restart the fork's server: 33 tags in the 19 days
  from 2026-11-13 to 2026-12-01 is this repository's cadence over that window.
- How to meet the migration requirement to preserve a board agent's work and approvals through
  a server restart.
