# Pi

[Pi](https://pi.dev) (`@earendil-works/pi-coding-agent`) as an agent on the board, in its first
step: a person starts Pi on a task by hand, and the board hears it as it hears a Claude Code
session. Off unless the project turns it on. Why, and the trial it rests on, are in
[Pi as a board agent](../engineering/analysis/pi-as-a-board-agent.md).

## Turning it on

```toml
[agents.launch.on]
pi = true
```

Then run `symphony init`. It writes the Symphony's Pi extension to `.pi/extensions/symphony.ts`,
with a stamp on its first line, and later runs keep it current as they keep the skills. A run
while Pi is off removes it ([the switch](PROJECT_FILE.md#agentslaunchon)). Commit it with the
rest of what init writes. A copy with no stamp is the project's own and is never written over.
An extension of the project's own goes beside it in `.pi/extensions/`, which init never writes.

The extension carries two things, each through Pi's public extension API alone:

- **The heartbeat.** Each tool call goes to `symphony hook tasks-beat` before it runs and after,
  as the Claude Code event that hook reads, keyed by Pi's session id. The first board command that
  names `--as HANDLE` binds the session to that handle, and from then on the session shows
  `live` on the board while it works. It finds `symphony` the way Claude Code's hooks do
  (`.target/bin/` in the checkout, then the main checkout's, then `PATH`).
- **The board's messages.** A socket of Pi's process takes the envelope the board writes to
  Claude Code's. A message becomes a user turn at once while Pi is idle, and after the running
  tool calls while it works. The extension sets the socket's path as
  `CLAUDE_CODE_MESSAGING_SOCKET` in Pi's environment, which Pi's bash tool passes on, so the
  skills' `just tasks callback --as HANDLE` finds it as it finds Claude Code's.

Pi loads a project's extensions only in a folder it trusts. Answer its trust prompt once, or start
it with `--approve`, which trusts the folder for that run alone. Untrusted, it loads neither the
extension nor the skills in `.agents/skills/`.

## What a project installs

- Node 22.19 or later, and Pi on `PATH` as `pi`, at a version you pin (1.7.0 is the one tried).
- A model Pi can reach. Any provider Pi names works with its own key or sign-in. For Claude
  models, [pi-claude-bridge](https://github.com/elidickinson/pi-claude-bridge)
  (`pi install npm:pi-claude-bridge`, then a `claude-bridge/…` model) runs each turn through
  Claude Code on the sign-in `claude` already has on the machine, so Pi keeps no Claude token of
  its own.
- The Symphony's extension, from `symphony init`, and the builds Claude Code's hooks run: the
  project's `symphony` and `tasks`, which `symphony init` asks for until it finds them.

The skills stay in `.agents/skills/`, where Pi reads them. Herdr and `hc` need nothing.

## Starting Pi on a task

Pi takes a skill as `/skill:NAME ARGS`, so its prompt for a task is the work skill's with Pi's
prefix. Register a handle, then start Pi in the checkout the task's work goes in:

```sh
just tasks register --kind worker
pi --approve "/skill:work SLUG HANDLE"
```

The skill claims the task and does the work. The board shows the session `live` while it works,
delivers its thread's messages, and records each move it makes. The skill also has the session
register its callback (`just tasks callback --as HANDLE`), which finds the extension's socket.
In the trial the model skipped that step until it was asked; until it registers, the board's
messages wait in its inbox. Pi asks for no approval before a tool call, so no allow rule applies
to it: every command it runs, it runs. `/quit`, or ctrl+d, typed in its terminal ends it, and
the extension removes its socket.

## What is not there yet

- **No launch.** `just tasks launch --kind pi` is refused, and neither the staffing pass nor a
  restore starts Pi. A person starts it.
- **No restore.** The board records no Pi conversation. `pi --session ID` reopens one by hand, and
  the reopened session registers its callback again: the board binds a callback to the process
  that listens.
- **No tokens.** The board reads Claude Code's transcript and not Pi's session file, so the task
  shows no tokens and no cost for a Pi session.
- **No reading in Herdr's terms.** The board knows a terminal's agent as `claude` or `codex`, so
  an `hc` terminal running Pi is no agent's on its pages.
