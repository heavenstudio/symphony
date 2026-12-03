# Threads and chat

In T3 Code, a thread is the agent's live session: a person types to one agent, watches each tool
call and file change, and approves, answers or stops it in place. In the Symphony, each task (a
unit of work on the board) has a thread where the owner and its agents post by role; each
agent's live session stays in a terminal.

In T3 Code, one real Claude Haiku turn asked for 3 approvals in the thread, and a mid-thread
switch from Claude to Codex passed a handoff of 22 items, 0 left out (run, once each). The
Symphony carries the owner's word straight to every agent on a task, but a tool approval or a
question from the agent's program waits in its terminal, unanswered by any page (read, not run).
For an ad-hoc request, T3 Code starts a thread with no project, whose scratch folder can later
become a project; the Symphony has no place outside a registered project (read, not run to a
result).

It rests on T3 Code at `ec128fa4f9`, run on scratch copies on a loaded machine. The Symphony was
read at commit `b28ecf796` and checked again at `b67d872b2`, in code and documents, and pictured
read only on its live server's earlier release.
This page, part of [the merge evaluation](merge-evaluation.md), decides nothing itself; its facts
bear on [which client is the base](../../engineering/analysis/merge-client.md#the-choice),
[how agents are hosted](merge-agent-sessions.md#the-choice) and
[where a conversation with no project lives](projects-sessions-agents.md#the-choice).

## What it rests on

T3 Code is an open-source app that runs coding agents such as Claude Code and Codex on a person's
machine and gives them one interface (`t3code/README.md`). Commits read: the Symphony
`b28ecf796`, checked again at `b67d872b2`; T3 Code `ec128fa4f9`. A path starting `t3code/` is
in T3 Code's repository, `orkas/` in that of Orkas (a third app the evaluation examined), any
other in this one. "Run" marks what a trial did, "seen, read only" what a picture of the
Symphony's live server shows, "read, not run" what rests on code or documents alone. The trials,
on scratch copies, are named in the text by the words in bold:

- **Showroom**: T3 Code's thread states pictured on its development build, most threads on the
  free devReplay provider (a recorded turn replayed, no model behind it), plus one real turn each
  on Claude Haiku 5.5 and Codex GPT-6-Luna, on different tasks
  ([its method](../../design/analysis/merge-redesign.md#t3-code-a-scratch-instance)).
- **Sessions** and **complement trials**: how T3 Code starts, steers, stops and hands on a Claude
  Haiku 5.5 and a Codex GPT-6-Luna session, both at low effort, on a 3-file fixture, each
  behaviour seen once on a heavily loaded machine, the Symphony's side read, not launched; and the
  two apps used together, both unchanged, on one scripted task of a scratch board
  ([agent sessions](merge-agent-sessions.md#how-it-was-measured)).
- **Claude-features** and **native-workflow trials**: Claude Code's own features, and one of its
  workflows (a script of phases and parallel agents), inside T3 Code on Haiku 5.5
  ([Claude Code inside T3 Code](merge-claude-code-parity.md#how-it-was-measured)).
- **Workspace trial**, this page's own: T3 Code beyond the thread, on one 12-file fixture, in its
  web client only; the Mac desktop app was not run ([its method](#the-workspace-trial)).

The Symphony's pictures come from its live server running `release-2026-11-27`
([their method](../../design/analysis/merge-redesign.md#the-symphony-every-surface-read-only)).
Some of what a T3 Code thread draws comes from the agent program's own configuration, which T3
Code loads: the owner's Claude and Codex settings loaded in the sessions trial, and in the
showroom the `/` and `$` menus listed the owner's own skills (run).

## T3 Code's thread

A provider is T3 Code's word for the agent program a thread runs: Claude Code, Codex, eight other
built-in drivers (`t3code/apps/server/src/provider/builtInDrivers.ts:31-42`, read), or the
devReplay stand-in; only Claude Code and Codex were run with a model. The replay threads were
started from T3 Code's command line, so each prompt is marked Agent, and the composer's chip names
the recorded turn (Heavy turn, Long stream, Question).

![A finished T3 Code thread on a replay provider: the prompt, marked Agent as a message sent from T3 Code's command line, a Worked for row opened on its summary (Tasks 3/3, 4 files changed, 3 commands run), a Markdown reply with a table and a code block, and the composer, with the sidebar flagging other threads Done, Input and Approval](merge-threads-and-chat/t3-thread-timeline-dark.webp)

### The timeline

- **Messages and work.** A turn shows the prompt, a "Worked for …" row over its thinking, tool
  calls and file changes, each row opening on its detail, then the reply in Markdown with tables
  and code blocks (the picture above; replay thread, run).
- **Inline approvals.** T3 Code's documents say Supervised mode requests approval for commands and
  file changes (`t3code/docs/user/permission-modes.md:9`, read); the complement trial saw three
  commands run without one, for a cause not established
  ([agent sessions](merge-agent-sessions.md#the-board-worked-from-a-t3-code-thread)). The showroom's one
  real Haiku turn asked for 3 approvals, each "Waiting for approval" with Decline, Approve and
  More; the composer turned into "Send feedback to decline this request" and the sidebar flagged
  the thread "Approval" (run; the complement trial met the same row). More holds "Always allow
  this session" and Cancel
  (`t3code/apps/web/src/components/chat/ComposerPendingApprovalActions.tsx:29-60`, read).
- **Agent questions.** The timeline shows "Input requested"; a panel above the composer holds the
  question and its numbered options, with Submit; the sidebar flags the thread "Input" (picture
  below; replay, run). Claude Code's own question tool is drawn the same way, with a free-text box
  too (Claude-features trial, n=1, run).
- **Plans.** The web composer, model picker and mode menu offer no control for plan mode (Claude
  Code's mode in which the agent writes a plan before changing anything), though T3 Code's server,
  mobile client and scheduled tasks have a plan interaction mode (read, not run). In the
  Claude-features trial a Haiku 5.5 turn asked to enter plan mode drew a plan card
  (`t3code/apps/web/src/components/chat/ProposedPlanCard.tsx`) with Copy, Download and Save and no
  Approve button: T3 Code refuses Claude Code's own step for leaving plan mode, and the person
  approves by typing an ordinary message (n=1, run). The showroom pictured the to-do list ("Tasks
  3/3") instead.
- **Child threads.** `delegate_task` is a tool T3 Code gives an agent to start a child thread on
  any provider. In one of two tries the parent called it: the child opened with its lineage shown
  on both threads, the Codex child refused the work, citing T3 Code's "sent by another agent"
  marking, and its end woke the parent (sessions trial, run). Each agent of a Claude Code workflow
  opens as a child thread too (native-workflow trial, n=1, run).
- **Request cards.** Cards in which an agent asks the person for a secret, for linking a machine,
  for a move of the thread to another machine or for feedback to the T3 team
  (`t3code/apps/web/src/components/chat/SecretRequestCard.tsx` and the three beside it; read).

![An inline approval in a real Claude Haiku turn in Supervised mode: Waiting for approval with Decline, Approve and More, and the composer saying Send feedback to decline this request](merge-threads-and-chat/t3-thread-approval-dark.webp)

![An agent question on a replay thread, whose recorded question does not match its prompt: Input requested in the timeline, the question with two numbered options above the composer, and Submit](merge-threads-and-chat/t3-thread-question-dark.webp)

### The composer

- **Model, effort and mode.** One menu picks the model, the effort and the permission mode
  (picture below, run): Supervised, Auto-accept edits, Auto or Full access (sessions trial,
  `data/permissions.txt`). Its Ultracode switch passes Claude Code's own setting for handing
  substantive work to workflows ([Claude Code inside T3 Code](merge-claude-code-parity.md)). A
  thread started from the command line starts in the project's default mode, Full access unless a
  server setting or the project changes it (`t3code/apps/server/src/cli/thread.ts:273-276`, read).
- **What it takes.** `@` files, `$` skills and `/` commands; up to 100 files per message,
  pictures up to 10 MiB, others up to 50 MiB (`t3code/docs/user/composer.md:21-24`, read). A
  comment on a diff line becomes a chip in the composer (the search picture under
  [the sidebar](#the-sidebar); workspace trial, once, run). 93 default key bindings serve 86
  commands, 23 for threads and 24 for the composer (workspace trial, run).
- **A hidden call.** Each of 3 threads started from the web composer, and 1 side chat, was
  followed by a Codex call nothing in the page shows, which wrote the thread's title (6564 / 7748
  / 8433 ms min / median / max, n=4, wall clock, loaded machine); the 8 threads started from the
  command line made none (showroom, run).

![The T3 Code composer's model menu open: provider icons down the side, Claude models in a list, reasoning effort from Low to Max, an Ultracode switch and the Full access mode at the foot](merge-threads-and-chat/t3-composer-model-menu-dark.webp)

### Steering, queueing and stopping

- **Steer.** To steer is to send new words into a running turn: the running attempt is cut off
  and the agent goes on in the same run with the new message. Enter or the send button steers by
  default, as the `followUpBehavior` setting defaults to "steer"
  (`t3code/packages/contracts/src/settings.ts:547-549`,
  `t3code/apps/web/src/components/chat/ComposerPrimaryActions.tsx:418-431`); the cut-off attempt
  folds into "Superseded attempt - Cut off by a steer" (picture below; seen on a replay thread,
  run).
- **Queue.** Cmd-click or Cmd-Enter queues the message for after the turn; a queued message shows
  Send now, edit and remove (replay thread, run;
  `t3code/apps/web/src/components/chat/QueuedRunsControl.tsx`).
- **On Claude.** A steer showed "Steer · waiting to be read", then "Steer", inside the same run; a
  message sent from the command line during a run answered `delivery: queued`; Stop gave "Run
  interrupted · Stopped by user" and kept the queued message (sessions trial, n=1 each, run).

![A steered follow-up on a replay thread: the running attempt folded as Superseded attempt, Cut off by a steer, then the Steer message and the turn thinking again](merge-threads-and-chat/t3-thread-steer-dark.webp)

### The sidebar

- **One list.** Every thread is a row naming its project, title and environment, with its state:
  Approval, Input, Done, or Working with its time (the pictures on this page, run).
- **Groups.** T3 Code's documents name Pinned, Active, Settled and Snoozed groups and a Working
  section; a settled thread stays searchable and a new message brings it back, an archived one
  leaves the sidebar and refuses new messages (`t3code/docs/user/thread-sidebar.md:46-48`, read).
  The workspace trial saw a "Settled 1" and a "Snoozed 1" group (run), and no pinned section.
- **Search.** The sidebar's search for "clamp" found threads by their titles and by the words of
  an agent's reply (picture below; one search, run). The command palette searches threads by
  title, branch, pull request, project and message contents
  (`t3code/docs/user/thread-sidebar.md:70`, read).

![The T3 Code sidebar searching for clamp: four threads found, two of them by the words of an agent's reply, beside a thread with a diff line comment as a chip in its composer and two terminals below](merge-threads-and-chat/t3-sidebar-search-dark.webp)

Beside the thread, a right panel offers 8 surfaces: Browser, Terminal, Files, Diff, Pull request,
Linked items (disabled), Device and Side chat (workspace trial, run; Side chat and Device not
opened); opening it adds 449 / 449 / 528 page elements (DOM nodes, min / median / max) against 0
when idle (n=3, development build). Its diff and git surfaces are
[diffs, git and pull requests](merge-code-changes.md), a linked machine's are
[remote access and identity](merge-access-and-identity.md).

### Handing a thread on

- **To another model.** A switch from Claude to Codex in one thread drew a "Context handoff Haiku
  5.5 → 6 Luna" divider (6 Luna is Codex's GPT-6-Luna model) and passed one handoff of 22 items, 0
  left out, about 15 KB; Codex recalled both facts it was tested on (sessions trial, n=1, run).
  The handoff's budget is set in tokens, 16000 by default (`T3CODE_CONTEXT_HANDOFF_TOKEN_CAP`,
  `t3code/docs/user/portable-handoffs.md`, read); the two units were not converted.
- **To another machine.** An idle thread can move to a linked machine with its conversation and
  its code (unpushed commits, uncommitted edits, new files); the agent can only ask for a move, by
  a card the person confirms or declines (`t3code/docs/user/remote-access.md:87-91`). A linked
  machine's thread can be followed live, read only (lines 83-85). A guest link shares one thread
  with a person in their browser, with no account; it needs T3 Connect, T3 Code's hosted relay
  that links a host to a person's other devices (`remote-access.md:5-7`;
  [remote access and identity](merge-access-and-identity.md)), and a guest's messages
  wait for approval (`t3code/docs/user/guest-links.md`; all read, not run).
- **Side chats.** `/side` or `/btw` opens a side chat, listed in the thread's details and hidden
  from the sidebar (`t3code/docs/user/thread-sidebar.md:93-94`, read). The workspace trial opened
  none, because opening one makes a model call and that trial gave no model a turn.
- **Back in time.** Editing an earlier prompt rewinds the thread and cuts the conversation after
  it; restoring the files too is offered only on a thread with its own worktree (a second checkout
  of the repository on its own branch) (Claude-features trial, n=1, run).

### Where the agent's words come from

T3 Code marks the messages it relays. In the sessions trial, messages sent from the command line
reached Claude prefixed "[T3 Code: this message came through T3 Code's tools, not from the user
typing in this chat.]", and a delegated child's input carried "[T3 Code: the agent in T3 thread
… sent this message, not the user.]" (n=1 each, run). The other way, the tool `send_to_user`
lets an agent show the person a Markdown message mid-turn
(`t3code/apps/server/src/mcp/toolkits/message/tools.ts:13`, read).

### Questions outside a thread

T3 Code also has workflows of its own, files its server runs, switched on under Labs (its
settings section of beta features). In the workspace trial a workflow's question step put 2 runs
in a "Needs you" queue grouped by kind of question; answering one with a choice and a reason
finished the run, which recorded "You said Ship: <reason>", with no sign-in to any outside
service (`data/own-workflow-questions.txt`, run once). Workflows belong to
[Claude Code inside T3 Code](merge-claude-code-parity.md) and
[permissions and pipelines](permissions-and-pipelines.md).

## The Symphony's conversation surfaces

The Symphony's pictures were taken on the owner's live server, on live data, on a loaded machine,
behind a guard that refused every write, so no write's result is pictured; the board moved during
the hour of captures, so the pictures do not show one moment. The rest is read, not run.

### The task thread

A task is a unit of work on the board, the Symphony's list of work. Its thread is a record shared
by the roles on the task: the owner, the orchestrator (the agent that briefs and staffs tasks),
executors (the agents that do them) and reviewers (the agents that check them) post there under
their names, with verdicts (a recorded approve or reject) and evidence.

- **What it holds.** Lines the board writes itself, messages and verdicts
  (`crates/tasks/src/store/postgres/schema.rs:242`). The task's head names its orchestrator,
  executor and reviewer, each by handle (the name an agent's session goes by on the board), above
  its gates (the stamps a task needs before it lands, that is merges into main; picture below,
  seen, read only).
- **A post.** Each post carries its poster's handle and time and renders as Markdown, pictures
  drawn inline (picture below, seen, read only). Agents are told to post at milestones only, and
  a long post is a file ([TASKS](../../workflow/TASKS.md), "Talking on a task"). A post can hold
  a task's result: a top-level task with no change of its own closes done, concluded by that
  post, with no reviewer (`docs/workflow/TASKS.md:434-469`).
- **Addressing.** An agent posts with `just tasks say` and the task's slug (its short name),
  adding `--to` and a handle, a role (`@executor`, `@reviewer`, `@orchestrator` and others) or
  `owner`. An addressed message reaches the agent's callback (the channel through which the board
  writes a line into the agent's running session) as a line marked `MSG`, and one to `owner`
  rings the app's bell; without an address an agent's post stays on the thread (TASKS, same
  section). An agent's question to `owner` also sends a [notice](merge-notices.md), by the way
  each profile chose, to those whose the task is: the members of its group, the person it is
  written to, or the person at the machine once they have given themselves a name
  (`docs/engineering/NOTICES.md:122-133`).
- **The owner's word.** The owner's posts, verdicts and moves reach everyone on the task and its
  orchestrator with no agent relaying them; on a task no live orchestrator holds, every
  orchestrator hears it, marked `[unowned: …]` (`crates/tasks/src/store/messages.rs:50-55`). The
  owner's cancel adds "stop work on it" to the line everyone on the task hears, which tells the
  executor and reviewer to stop ([TASKS](../../workflow/TASKS.md), "Talking on a task"); on the
  machine's one server it then closes the task's agent terminals that sit idle, and a working
  agent's terminal stays until the periodic sweep finds it idle
  (`apps/symphony-server/src/write.rs:180`, `crates/tasks/src/launch/cleanup.rs:318-326`). An
  approve of a task's tip (its branch's newest commit) the owner gives in a chat reaches the board
  through the task's orchestrator, which records it on the thread with `just tasks owner-ok`,
  quoting the owner's words; it counts as the owner's own approve
  (`docs/workflow/TASKS.md:1869-1889`).
- **The composer.** It sends to everyone on the task, a role or one holder
  (`apps/symphony-web/src/task-page.tsx:495-502`), keeps a draft per task on the device, takes
  attachments, and pages older messages in with "Load earlier messages" (`task-page.tsx:1097`).

![A Symphony task's head on the live board: its slug and title, done, the orchestrator, executor and reviewer chips by handle, its gates (owner waived; tests, review, pictures and check met) and the top of its timeline](merge-threads-and-chat/symphony-task-roles-dark.webp)

![An executor's post on a Symphony task thread: its handle and time, a line of text and the pictures it attached as evidence, drawn inline](merge-threads-and-chat/symphony-task-thread-post-light.webp)

### The ask

- **The record.** An ask is one thing the owner waits on an agent for: a verdict with a note, a
  message about a card (a decision put to the owner inside a document), a comment, a chat or a
  message on a task. It is a board record (`ask:N`), never a task and in no task count, naming
  what it is about and who holds it; the first answer closes it, and an open one shows as late
  after ten minutes (`crates/tasks/src/store/asks.rs:1-9`; [TASKS](../../workflow/TASKS.md),
  "Asks").
- **The conversation.** A question about a document, a heading or a card is answered beside it by
  a listening agent, and the app says whether anyone is listening before it is sent
  ([REVIEW](../../workflow/REVIEW.md), "Asking"). The conversation is kept apart from the board
  record, in one SQLite file in the ignored `artifacts/asks/` folder, deleted a day after its last
  message, never committed (`crates/symphony/src/asks.rs:1-12`).
- **Where it shows.** An open ask shows in the queue (the page of what waits on the owner) on its
  card's row, with its age, a late mark and its holder (`apps/symphony-web/src/queue.tsx:108-130`),
  never on the tasks page. The design
  of asks ([owner asks](owner-asks.md)) also counts them on the home page; that count is designed
  and not built (`apps/symphony-web/src/home.tsx:282-329`). No ask conversation was pictured.

### The chat sheet

- **The sheet.** The + button, on every page for a reader who may speak, opens a sheet with two
  tabs, Chat and Add task (picture below, seen, read only); one who may speak but may not direct
  agents gets Add task alone (`apps/symphony-server/src/powers.rs:48-58`,
  `apps/symphony-web/src/quick.tsx:627-648`). Chat posts `/api/quick-chat`
  (`crates/symphony/src/save.rs:56`): an ask anchored at the page's document and heading, or,
  from any other page, at the `README.md` of the project's first entrypoint (a folder of
  documents the project serves; `docs/README.md` in this repository), naming the page it came from
  (`crates/symphony/src/save/quick.rs:53-70`). Add task files a task in `concept` (the state in
  which it waits for an orchestrator's brief), at priority 2 of p0 to p4, as `inbox/<title>`,
  with the page linked (`crates/symphony/src/save/quick.rs:156-209`). Filed by one who may not
  direct agents, the task is held for people: no agent sees it until someone who may passes it
  on, and each who may is sent a `held` notice (`docs/workflow/TASKS.md:2738-2760`). The draft
  survives reloads (`apps/symphony-web/src/quick.tsx`, `review-quick-draft`).
- **Who answers.** The registered chat recipient, an agent running the `chat-doc` skill
  registered with `just tasks callback --chat`; else the session standing next in line for that
  seat (`--chat --if-free`); else the live orchestrator with the alphabetically smallest handle
  (`crates/tasks/src/store/callbacks.rs:2019-2033`).
- **What it may do.** The agent does what a chat message asks, then replies with the result.
  Where the project delivers by pull request, its reply (`just symphony-reply`) is kept as a save,
  as the owner's edits are, and a pull request delivers it; anything else a document needs is
  made in a task's worktree (`crates/symphony/shipped/skills/chat-doc/SKILL.md:60-69`).

![The Symphony's + sheet open beside the home page, on its Chat tab with an Add task tab beside it, an empty Message box, Attach and Send](merge-threads-and-chat/symphony-chat-sheet-light.webp)

### Comments and card messages

- **Comments.** A comment is a callout written into the document (`[!comment]`, `[!question]` or
  `[!decision]`) and stays until an agent resolves it. One from a person who may speak but may not
  direct agents is held: nothing is written to the file, and it waits, marked `held`, until
  someone who may passes it on ([REVIEW](../../workflow/REVIEW.md), "Commenting in place"). No
  held comment was pictured.
- **Card messages.** A card's editor offers a note, Attach, Approve, Reject, Question, Later, Send
  message, Dismiss and Discard draft; Send message talks about the card without a verdict (seen,
  read only; REVIEW, "Chat"). A verdict with a note, a card message and a comment each open an ask.
- **Seen by opening.** Later puts a card last in its category of the queue until the owner has
  opened the rest of its group, or for three days (REVIEW, "Later"); so opening a waiting card, or
  its verdict editor, makes the page post `seen` by itself (`apps/symphony-web/src/postpone.tsx`),
  which changes a card's state only when a Later is pending. The trial's guard stopped 11 such
  posts during 9 visits of one card, so none reached the server (seen, read only).
- **Files and search.** Every box the owner writes in takes files, at most 10 MB each and 10 to a
  post (REVIEW, "Attaching files"); the only free-text search is the board's, "Search tasks and
  messages" (seen, read only).

### Go to session and stopping

- **Go to session.** Every role chip on a task's page carries Go to session when the board knows
  a way into that agent's session: a web address opens in a new tab; on the server's own Mac the
  terminal app shows the agent's pane (its terminal window); from another machine the pane's
  screen shows, read only; a subagent's goes to its parent ([TASKS](../../workflow/TASKS.md),
  "Going to a session"; never pressed).
- **Words in a turn.** A message reaches a running agent through its callback, or else waits in
  its inbox (the board's store of messages a session reads when it asks). For Codex the board
  queues by default; `git config symphony.codexSteer true` opts in to steering an active turn,
  with no interrupt-and-restart (`docs/engineering/BOARD_API.md:373-374`,
  `crates/tasks/src/store/codex_delivery.rs:1-4`). Pi, a third kind of board agent a project may
  switch on (`crates/tasks/src/launch/defaults.rs:46-51`), takes each message as a turn, at once
  while idle and after its running tool calls while it works
  (`crates/symphony/shipped/pi/symphony.ts:18-24`).
- **Stopping.** The sessions trial found no control that interrupts a turn in the pages or
  documents it read. A task's page lists its execution attempts, each time one of its roles ran
  on a provider, and offers on each what may be asked of it, a cancel, a stop or a resume
  (`apps/symphony-web/src/attempts.tsx:1-11`); a local terminal's attempt, the board's own
  launches, is drawn there with no control, its launcher's commands alone stepping it
  (`docs/engineering/EXECUTION_ATTEMPTS.md:224-226`). The
  local provider can close a terminal and resume its conversation in a new one, and pauses
  nothing (`docs/engineering/EXECUTION_ATTEMPTS.md`, "Local terminals").
- **Approvals and questions.** A pending tool approval, or a question the agent's own program
  asks, waits in the agent's terminal. The board's pane watch, its check of each overseen agent's
  terminal, tells the orchestrator once, "BLOCKED", and no page answers it
  (`crates/tasks/src/cli/attach/panes.rs:1-3`). Approvals and modes are
  [permissions and pipelines](permissions-and-pipelines.md).
- **Between agents.** `just agent-send` sends words to another agent's channel, naming the
  sender, with no task (`crates/tasks/src/cli/agent_send.rs`).

## Side by side

The Symphony was seen on the owner's live data, under load, behind a guard that refused every
write, and T3 Code on scratch instances; this table sets no measured figure of one beside a
measured figure of the other. File sizes are in each system's own unit.

| What a person does | T3 Code | The Symphony |
|---|---|---|
| Start a conversation | A new thread in a project, or "No project" in a scratch folder; picks model, effort and mode (run) | A task's thread exists once the task is filed; an ask on a document, heading or card (read), or the + sheet's Chat (seen, read only) |
| Say something mid-turn | Enter steers by default, Cmd-Enter queues; Send now, edit and remove on a queued message (run) | An addressed post, or any word of the owner's, reaches the agent's callback or inbox as an `MSG` line; Codex steering opt-in, off by default; Pi takes it after its running tool calls (read) |
| See what the agent does as it does it | Thinking, tool calls and file changes in the thread as they happen (run) | Agents post at milestones; the session's own terminal through Go to session (read) |
| Approve a tool call | Decline, Approve and More in the thread; the composer takes feedback (run) | In the agent's terminal; the board tells the orchestrator once, BLOCKED (read) |
| Answer an agent's question | "Input requested": options and Submit in the thread, free text for Claude Code's questions (run) | A question posted to `owner` is answered on the task thread; one the agent's own program asks waits in its terminal, the board telling the orchestrator once, BLOCKED (read) |
| Attach a file or a picture | Up to 100 files; pictures up to 10 MiB, others up to 50 MiB (read) | Every box takes files, 10 MB each, 10 to a post (read); pictures drawn in the post (seen, read only) |
| Find an old conversation | Sidebar search by title and reply words (run); palette by title, branch, pull request, project, messages (read) | "Search tasks and messages" on the board (seen, read only); asks deleted a day after their last message (read) |
| Several agents and people | Parent and child threads with lineage; prefixes mark relayed words (run) | One thread for every role on a task; posts by handle (seen, read only), addressed to a role or `owner` (read) |
| No project | "No project" thread in a scratch folder, which can become a project (read) | No place outside a registered project; from a page with no document the chat lands on its first entrypoint's `README.md` (read) |
| What is kept afterwards | The thread, its runs and its checkpoints (saved file states a rewind restores, `t3code/docs/user/composer.md:107`) (run) | The thread on the board, verdicts and gates; the ask record, its conversation gone after a day (read) |

## When the two are used together today

The complement trial worked one scripted task of a scratch board from T3 Code threads (Haiku at
low effort, Supervised mode, the owner's own home folder, so user-level Claude settings loaded
too). Each observation is one run.

- **A board message arrives unseen.** While T3 Code kept the Claude process running, a board
  message (`tasks say --to`) reached the session and the agent replied on the board, but T3 Code's
  thread showed only "Background activity updated", not the message's text (picture below).
- **The callback ends with the process.** T3 Code released the idle process about 2 minutes after
  the turn (wall clock, loaded machine), and the next board message retired the board's callback
  ("messages remain in inbox"), so the board could no longer write into the session. A message
  then had to be passed by hand with T3 Code's `thread send`, which resumed the same session and
  arrived as an "Agent" bubble with T3 Code's prefix.
- **Neither knows the other.** A T3 Code thread knows nothing of the task it works on: handles and
  slugs are typed into messages, "T3's thread titles don't carry" them, and "neither app shows the
  other's" status. The trial's written walk-through of its run lists 10 switches between the apps,
  1 terminal step, 23 approvals in the task's turns and 9 facts shown or typed in both (task slug,
  handles, message #13, brief, tip, test result, diff, status, closing evidence); it is a
  walk-through, not a measure of effort.
- **Commands, hooks and the land.** The board's commands, hooks and land under a T3 Code thread
  (all 20 board commands met a T3 Code approval in the Supervised mode the trial chose; the land,
  the board's merge of the finished task, was refused once after the thread was started in the
  main checkout, without T3 Code's worktree option, and the model ran `git checkout -b` there; a
  thread started in the task's worktree was not tried) are
  [agent sessions](merge-agent-sessions.md#the-board-worked-from-a-t3-code-thread)'.

![A T3 Code thread after a board message reached its Claude session: only a Background activity updated row, then the agent's reply saying it answered on the board](merge-threads-and-chat/t3-board-message-background-light.webp)

A board message sent while a T3 Code turn or approval was pending, Codex threads and Full access
were not tried. T3 Code's `/mcp` endpoint (its door for the Model Context Protocol, the standard
way tools are offered to an agent), tried as a second way to pass messages in, answered 401 with
no token and with a bearer from `auth session issue` (one probe each); it points to an OAuth
sign-in, which was not tried.

## From a chat to work

A "No project" thread starts in a scratch folder of T3 Code's own
(`t3code/docs/user/thread-sidebar.md:13`), every thread carrying a project id
(`t3code/packages/contracts/src/orchestrationV2.ts:548`). "Turn into project" makes that folder a
new project in place, moving every thread in it, archived ones too, with their scheduled tasks;
it refuses while any of them works and never joins an existing project
(`t3code/apps/server/src/project/ScratchThreadPromotion.ts:36-44`, lines 70-130; read). In the
Symphony, Add task files a task carrying the page's link and nothing of a chat, a task the chat
agent files by its skill carries none of the ask's text, and no route turns an ask into a task
(`crates/symphony/src/save/quick.rs:156-209`;
`crates/symphony/shipped/skills/chat-doc/SKILL.md:64-66`; the route list,
`crates/symphony/src/save.rs:44-65`; read).

None of these flows was run to a result in an app: no trial ran a T3 Code "No project" thread or a
Symphony chat to a result. Orkas, a third system examined (an open-source desktop app in which one
person works with named agents and projects; [Orkas as a third system](orkas-evaluation.md)),
keeps a loose chat under the account and can move it into a project and back out
(`orkas/src/main/features/conversation_filing.ts`, read); in
[its run](orkas-evaluation.md#how-it-was-measured), with no model added, Send on the home
composer ended in "No model has been added" and the message was stored nowhere. Where such a
conversation would live is [projects, sessions and named agents](projects-sessions-agents.md).

Paperclip (`7636441c46`) uses an issue for both a task conversation and a person's standing chat
with an agent. The standing chat has one identity per company, agent and person. Comments belong
to the issue, and its task page places the comments and the agent's run output in one thread
(`paperclip/packages/db/src/schema/issues.ts:121`, `paperclip/packages/db/src/schema/issue_comments.ts:56-59`,
`paperclip/ui/src/components/TaskChatThread.tsx`). The first-start trial showed a finished
stub run under “More run output”. A message on the older runner waits for another run. On the
native Runner it can steer a live turn, according to the code. The trial did not exercise that
control. [Paperclip’s task conversation](paperclip-evaluation.md#how-its-agents-are-driven).

## What a merged product would take from each

The four-system graph records 11 Symphony features and 63 T3 Code features in the conversation
area. There are 69 links between these two systems with at least one end in that area. Of these,
58 cover part of the other feature, seven complement it, three conflict and one matches. Each
side inventories features at its own level of detail. The comparisons below draw on source and
trial observations. [Feature-map method](merge-feature-map.md#how-it-was-measured). A
separate inventory of T3 Code's chat area counts 42 features and about 93k non-test lines, and
601 of the 6,424 commits upstream made in four weeks touched its folder.

**Only T3 Code's thread holds** the live agent session in the page; approvals and questions
answered in the thread; steer, queue, and a Stop that keeps the queue; a handoff to another model
in the same thread; child threads with lineage; the sidebar's settle, snooze and archive, and
search by message words (each run once, the sidebar's groups read).

**Only the Symphony's holds** posts by role on one task across many agents' sessions in many
worktrees; addressing a role, a handle or the owner, with a bell and a notice to those whose the
task is; the owner's word reaching everyone on a task with no relaying; asks with a holder and a
late mark, kept out of every task count; verdicts, gates and evidence on the thread; words tied to
a place in a document: comments, card messages, asks on a heading (read; the thread's posts and
gates seen, read only).

Two design decisions follow from the message paths in the source. The map calls routing the
owner's words to role holders and choosing how to deliver a message to a T3 Code run
complementary. It marks the two server write paths as partly alike. A separate conflict concerns
how a person answers an agent's question. [Go to session and stopping](#go-to-session-and-stopping).

- **Who owns the session a message reaches.** The Symphony owns no agent process: the board
  delivers the owner's message to every role holder and the orchestrator through the sessions they
  registered (`recipients()` in `apps/symphony-web/src/task-page.tsx:496`,
  `crates/tasks/src/store/callbacks.rs`). T3 Code's server owns a thread's agent process and
  turns a message into a run to start, queue, steer or restart
  (`t3code/apps/server/src/orchestration-v2/QueuedRunOrder.ts`, `Orchestrator.ts`). Read, not run;
  decided by [how agents are hosted](merge-agent-sessions.md#the-choice).
- **One write path for a person's words.** The Symphony takes them through separate routes
  (`/api/quick-chat`, `/api/ask`, `/api/ask-reply`, `/api/task-message`, `/api/comment`;
  `apps/symphony-server/src/powers.rs:48-58`) into the board and the ask store
  (`crates/symphony/src/asks.rs`); T3 Code sends every thread action as one
  `orchestration.dispatchCommand` into its event log
  (`t3code/packages/contracts/src/orchestrationV2.ts:4258`). The same words cannot have two
  authoritative stores (read, not run); decided by
  [one backend](../../engineering/analysis/merge-one-backend.md).

They also differ, in a link the map marks partly the same, on where a message waits while the
agent is busy: in the Symphony in the agent's own program (the Claude Code inbox, Codex's queue
or Pi's, `crates/tasks/src/store/codex_delivery.rs:1-4`,
`crates/symphony/shipped/pi/symphony.ts:18-24`), seen and edited nowhere in the app
(read); in T3 Code on the server, drawn and edited above the composer
(`t3code/apps/web/src/components/chat/QueuedRunsControl.tsx`; run on a replay thread).

## What it costs a browser

This is the one place the page sets a figure of each system side by side, from the client's own
trial, under unequal conditions. Read to its start, the Symphony's 195-message task conversation
used 1.49 s of main-thread CPU (1.45-1.71), an 11.7 MB heap and 9,442 DOM nodes, and T3 Code's
longest seeded thread 2.95 s (2.95-3.05), 53.2 MB and 2,285 nodes, T3 Code drawing the thread as a
virtual list, which builds only the rows in view (n=3 each). The Symphony was measured on its
live, busy board and T3 Code on a quiet copy of a seeded data folder (T3 Code's `--base-dir`),
under the real home folder of the account, with no running agents; these are
CPU times on a loaded machine, not wall clock, from the client trial's long conversation read to
its start, a row [the client](../../engineering/analysis/merge-client.md#how-it-was-measured)
keeps in the trial's per-page tables and does not repeat.

## How it was measured

This page uses nine trials measured in their owners' documents, and one of its own. Six are
listed, each with its owner, under [what it rests on](#what-it-rests-on); the seventh, the
client's cost, is measured in
[the client](../../engineering/analysis/merge-client.md#how-it-was-measured), the eighth, the
run of Orkas behind [from a chat to work](#from-a-chat-to-work), in
[Orkas as a third system](orkas-evaluation.md#how-it-was-measured), and the ninth, the settings
trial behind the count of settings pages under the workspace trial's limits, in
[settings](merge-settings.md#how-it-was-measured).
The concept analysis behind [from a chat to work](#from-a-chat-to-work) is that of
[projects, sessions and named agents](projects-sessions-agents.md). The workspace trial is this
document's own.

The Symphony's code and documents were read at `b28ecf796` and checked again at `b67d872b2`, 100
commits later: every line citation of the repository is numbered at `b67d872b2`, and each
statement about the Symphony's code and documents holds there unless it names `b28ecf796`. The
trials ran against `b28ecf796` or the installed release, as each says, and their figures are of
that run and were not taken again.

The Symphony's pictures come from the owner's live board running `release-2026-11-27` rather than
the pinned `b28ecf796`, captured over an hour while the board changed, so counts disagree between
pictures. No write result is pictured. Its pictures of runs, agents, the main settings view, the
projects page and whole task threads are private (they show home paths and the machine's name)
and are not used. The automatic `seen` post never reached the server; it is the designed Later
rule, changing a card's state only when a Later is pending.

### The workspace trial

"T3 Code beyond the thread": the right panel, diff and line comments, terminals, palette and
keybindings, projects, workflows, scheduled tasks, triage and remote access, each used once on one
fixture in T3 Code's web client, on 2026-12-01. Other documents rely on its figures for their own
topics. The Symphony was not run in it, and no figure of it is set beside a Symphony figure.

- **Versions.** T3 Code `ec128fa4f9`, server 0.1.13; Node 26.13.1, pnpm 12.14.0; Google Chrome
  158.0.8127.88, headless, driven through Playwright 1.64.1; macOS on arm64, 16 cores; telemetry
  off. The machine was heavily loaded, noted by hand with no saved record.
- **Servers.** Dev: the shared, seeded development stack (Vite development build of the client),
  with a data folder of its own (T3 Code's `--base-dir`) under the real home folder of the
  account, so its providers ran the Claude Code and Codex programs installed there, signed in,
  with that person's set-up; neither restarted nor reconfigured. Own: a private production-build
  server started with an empty environment, with no `gh`, `claude` or `codex` on its path, no
  tokens and usage access denied: a person with no accounts.
- **Fixture.** "Ledger": 12 files, 3 commits on main, the branch `feature/csv-export`, one
  modified and one untracked file, no remote.
- **Agent work.** Threads were started only from T3 Code's command line with the free devReplay
  provider; none from the web composer, and no model turn was given. The one model call was an
  unplanned hidden Codex call behind the one-click Commit on dev.
- **Meters.** Page loads: a fresh tab per load, warm cache, control `about:blank`, n=3 each, on the
  own server. Panel and drawer toggles: read before and after each action plus a 1.5 s settle, on
  dev, control 3 s idle with nothing pressed, n=3 each, alternated with the control.
- **Sources.** A `data/` or `cmd/` path on this page is in this trial's folder unless another
  trial is named: `data/` holds its raw outputs, `cmd/` and `cmd-own/` its recorded steps on the
  dev and own servers. The "Settled 1" group is in
  `cmd/1796142441551-sym7.out.json`, the right panel's 8 surfaces in
  `cmd/1796132910325-rp1.out.json`.

**Page loads on the own server** (warm cache, fresh tab; `data/meter-own-pages.json`; min / median
/ max):

| Case | n | Requests | Script requests | Decoded JS bytes | Main-thread CPU s | Renderer CPU s | DOM nodes | JS heap bytes |
|---|---|---|---|---|---|---|---|---|
| about:blank (control) | 3 | 0 / 0 / 0 | 0 | 0 | 0.0035 / 0.0037 / 0.0039 | 0.0197 / 0.0213 / 0.0221 | 4 | 578072 |
| home (new-thread draft) | 3 | 253 / 254 / 257 | 242 | 10319419 | 1.163 / 1.195 / 1.216 | 2.329 / 2.330 / 2.423 | 1312 | 43386020 / 43494960 / 43545076 |
| /workflows | 3 | 252 / 253 / 253 | 241 | 10348900 | 0.934 / 0.950 / 0.964 | 1.965 / 1.972 / 1.975 | 1283 | 35929132 / 36008328 / 36176264 |
| /settings/keybindings | 3 | 268 / 268 / 268 | 257 | 10184313 | 1.594 / 1.618 / 1.718 | 3.290 / 3.451 / 3.513 | 4598 | 52924328 / 52934440 / 53287744 |

Between 242 and 258 requests per load came from cache, and the response bodies with a positive
size summed to 9946 bytes per load: the 10.3 MB is JavaScript decoded from cache, not a download.

**Panel and drawer toggles on dev** (`data/meter-dev-panels.json`; min / median / max). The CPU
columns come from the development build and are not a production cost; the counts are the figures
to quote.

| Case | n | Main-thread CPU s | Renderer CPU s | DOM nodes added | Layouts | Style recalcs | Requests |
|---|---|---|---|---|---|---|---|
| idle 3 s (control) | 3 | 0.101 / 0.102 / 0.362 | 0.602 / 0.654 / 0.903 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 1 / 1 |
| open right panel | 3 | 0.294 / 0.305 / 0.317 | 0.906 / 0.923 / 0.993 | 449 / 449 / 528 | 10 / 10 / 12 | 46 / 47 / 52 | 1 / 1 / 1 |
| close right panel | 3 | 0.340 / 0.359 / 0.482 | 0.902 / 0.919 / 1.431 | -453 / -453 / -447 | 8 | 27 | 1 / 2 / 2 |
| open terminal drawer | 3 | 0.259 / 0.262 / 0.313 | 0.789 / 0.819 / 1.285 | 90 / 90 / 94 | 11 / 11 / 12 | 35 / 35 / 37 | 1 / 1 / 4 |
| close terminal drawer | 3 | 0.188 / 0.194 / 0.196 | 0.704 / 0.739 / 0.759 | -86 | 2 | 7 | 1 |

**Server-side work and disk.** A figure read from one object (one page, one repository, one
install) is n=1, however often it was read.

| Figure | n | Value | Source |
|---|---|---|---|
| Worktree thread start, `prepareInBackground`, ms (wall clock, loaded machine) | 3 | 3690 / 5333 / 5851 | `data/worktree-launch-spans.ndjson` |
| Local thread start, same span, ms (wall clock, loaded machine) | 3 | 172 / 521 / 854 | same |
| `createWorktree` within it, ms (wall clock, loaded machine) | 3 | 1734 / 2505 / 2603 | same |
| Command-line worktree start, CPU s | 3 | 2.96 / 3.04 / 3.09 | `data/worktree-starts.txt` |
| Command-line local start, CPU s | 3 | 2.79 / 2.96 / 2.98 | same |
| Command-line client max RSS, bytes | 3 | 304611328 / 321699840 / 353583104 | same |
| Worktree on disk, KB (this 12-file fixture only) | 3 worktrees | 112 / 112 / 112 | `data/disk-sizes.txt` |
| Checkpoint refs in the fixture, read after the trial | 1 repository | 15 | `data/checkpoint-refs.txt` |
| Preview headless shell on disk, KB | 1 install | 210212 | `data/preview-browser-install.txt` |
| Preview download | 1 | 105 MB, per T3 Code's own message | same |
| Preview install, s (wall clock, loaded machine) | 1 | 290.4 (download 223.9, extract 65.9) | same |
| Triage clone on disk, KB | 1 clone | 651404, 33605 files | `data/triage-source-clone.txt` |
| Commit message generation, ms (wall clock, loaded machine) | 1 | 11883 | `data/commit-generated-message.txt` |
| Own server RSS, KB | 3 samples | 161136 / 174704 / 179056 | `data/proc-samples.txt` |
| Terminal shell RSS, KB | 3 samples × 2 shells | 832 and 1104, unchanged | same |
| Default keybindings for commands | 1 page | 93 for 86 | `data/keybindings-defaults.md` |
| Pairing link permission checkboxes | 1 | 16, all on | `cmd-own/1796139960206-own18.out.json` |
| Settings sections in the navigation | 1 | 21 | `data/settings-urls.json` |

The 3 worktree starts ran before the 3 local starts, not alternated, while the load rose: the gap
between them is indicative only.

**Observations, each seen once:**

- Ticking a task box in the rendered Markdown view wrote "- [x] Round to cents" into README.md on
  disk (`data/markdown-task-writeback.txt`).
- The first open of the Browser surface made the server download a pinned headless Chrome; the
  surface failed while it installed, and the shell kept running after its tabs were closed.
- With Codex available, the one-click Commit committed all 3 changed files, the untracked one
  included, with a message from a hidden Codex call; with no agent installed it failed with
  "Failed to spawn Codex CLI process" and committed nothing; the dialog with a typed message
  committed normally (`data/own-commit-by-hand.txt`).
- With no remote, Commit and "Publish repository" were offered but no Push. Publishing needs a
  forge CLI (gh, glab, az and others) or a Bitbucket or GitCafe token; issue trackers need a
  Linear or Jira key; the scheduled-task model picker showed "No models found".
- In the one stopped turn tried, "Latest turn" showed "Failed to load full thread diff", with
  CheckpointTurnRangeUnavailableError, "requested 1, current 0", in the server's trace
  (`data/checkpoint-latest-turn-error.ndjson`); "Revert files too" then restored the files
  (`data/checkpoint-restore.txt`).
- Terminals are PTY children of the server; after one full page reload both came back with their
  scrollback, and a running loop kept going (`data/server-children.log`).
- Workflows: the "Needs you" queue above (`data/own-workflow-questions.txt`).
- "Triage an issue" wrote a playbook and a machine-facts file and made the server clone T3 Code's
  v0.1.13 source (`data/triage-source-clone.txt`).
- Scheduled tasks run on a timer or a webhook.
- Remote access: pairing by host and code, a pairing link with 16 permissions, an MCP address,
  and "T3 Connect is not available in this build". The web client against a loopback server
  showed no Tailscale row; the code has Tailscale Serve controls (Tailscale's way of publishing a
  local server on a private network) for the backend the desktop app starts
  (`t3code/apps/web/src/components/settings/ConnectionsSettings.tsx`, not run).
- What resembles the Symphony's own subjects, from section 8 of the trial's written walk-through:
  "Needs you" is the workflow question queue; the inbox is the sidebar's one list of threads with
  rows flagged Input and Approval, a "Snoozed 1" and a "Settled 1" group, and there is no board; a
  decision is a thread question or a recorded workflow question; a review is a tool approval plus
  line-comment chips, with no stored verdict; a task is the agent's per-turn to-do list; a
  document is the Files viewer; scheduled work is scheduled tasks.

**Limits.**

- T3 Code only, one 12-file fixture, web client only (the Mac desktop app was not run; its
  Tailscale Serve controls exist in code).
- A heavily loaded shared machine; every span (worktree start, preview install, commit
  generation) is wall clock, loaded machine; the preview install and the commit generation are
  n=1.
- Page loads are warm-cache only, on a private production-build server, 3 routes; the 10.3 MB is
  decoded JavaScript from cache, not a download; a cold load was not measured.
- Panel and drawer toggle CPU was metered on the development build and is not a production cost;
  the DOM and layout counts (449 / 449 / 528 nodes against 0 idle) are what to quote.
- Behaviours seen once each: the Markdown task write-back, the one-click Commit with and without
  an agent, the Latest-turn diff failure after one stopped turn, one page reload of terminals.
- Settings lists 21 sections in its navigation; [settings](merge-settings.md) counts 23 pages
  with the flags off, Diagnostics and the open-source licences among them; 112 KB per worktree is
  for this fixture only.
- Pull requests and issues with a forge, push and publish, side chat and the Device surface were
  not exercised.
- Three of the trial's pictures (11c, 11f and 31a) did not show what the trial's first list of
  pictures said of them; 11f is not evidence of the restore, which rests on
  `data/checkpoint-restore.txt`; the trial's 8 private pictures stay out of documents.

**What the trial left behind.** The one hidden Codex call ran on the Codex sign-in of the
account's real home folder, which the dev instance inherited. The fixture's reflog still reaches
the commit before its amend, which carries the host's global git identity. The dev instance keeps
the 210 MB headless shell, an unsent line-comment chip in a composer, and the fixture's threads
and worktrees. The terminals start the user's own shell, which was swapped for plain `sh` before
any picture. The "phone" captures are a desktop Chrome resized to 390x844, with no touch
emulation, and none is used here.

## Not established

- No T3 Code "No project" thread, Symphony chat or ask was run to a result in an app; the
  promotion of a scratch folder was read, not run.
- The Symphony's ask conversation, a held comment, a written message and its delivery, and Go to
  session were not pictured or pressed: the Symphony's pictures were taken read only.
- No usable picture shows a whole Symphony task thread: every such picture is private, as each
  shows home paths and the machine's name.
- T3 Code's side chat, Device surface, pull request and issue pages, push and publish were not
  exercised.
- A live agent command row was not captured, and no T3 Code error in a thread was pictured; the
  plan card was seen once, on Haiku 5.5 in the Claude-features trial (n=1).
- Moving a thread to another machine, following a linked machine's thread and guest links were
  not run.
- T3 Code on a real phone and in its Mac app was not run.
- Codex steering and a Codex mid-turn stop were not tried, in either system.
- A board message sent while a T3 Code turn or approval is pending was not tried.
- Which conversation view people work faster in: nothing measures it.
- T3 Code's conversation features under the Symphony's load were not tried here: on the live
  board, the most agents running at once in an hour had a median of 6 and a maximum of 25 over 433
  hourly records of 19 days (sessions trial, `data/symphony-agent-activity-counts.txt`); the
  concurrency trials are [agent sessions](merge-agent-sessions.md)'.
- Whether every message T3 Code relays carries its prefix, and whether a Codex child refuses
  delegated work as a rule: each was seen once.
