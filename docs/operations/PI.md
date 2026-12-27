# Pi

[Pi](https://pi.dev) (`@earendil-works/pi-coding-agent`) as an agent on the board, beside Claude
Code and Codex: the board launches it, restores it, closes it when idle and counts its tokens,
and hears it as it hears a Claude Code session. Off unless the project turns it on. Why, and the
trial it rests on, are in [Pi as a board agent](../engineering/analysis/pi-as-a-board-agent.md).

## Turning it on

Pi's switch is `[agents.launch.on] pi`, and Pi is off where no place writes it. The board reads
it from each place it reads the other agents' switches
([the switch](PROJECT_FILE.md#agentslaunchon)), but only the project file's makes `symphony init`
install the extension, and a launch needs that in its checkout:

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
  `live` on the board while it works. While a tool call runs, the session beats again each
  minute, so a long test or build reads live however long it takes. It finds `symphony` the way
  Claude Code's hooks do (`.target/bin/` in the checkout, then the main checkout's, then `PATH`).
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
- A model Pi can reach. Any provider Pi names works with its own key or sign-in; a key Pi reads
  from the environment, but Anthropic's, is one the project
  [names](PROJECT_FILE.md#the-variables-an-agent-is-started-with). For Claude
  models, [pi-claude-bridge](https://github.com/elidickinson/pi-claude-bridge)
  (`pi install npm:pi-claude-bridge`, then a `claude-bridge/…` model) runs each turn through
  Claude Code on the sign-in `claude` already has on the machine, so Pi keeps no Claude token of
  its own.
- The Symphony's extension, from `symphony init`, and the builds Claude Code's hooks run: the
  project's `symphony` and `tasks`, which `symphony init` asks for until it finds them.

The skills stay in `.agents/skills/`, where Pi reads them. Herdr and `hc` need nothing.

## Launching it

`just tasks launch SLUG --kind pi` starts Pi on a task as it starts the other two, in a terminal
of its own:

```sh
pi --approve --model MODEL --session-id UUID "/skill:work SLUG HANDLE"
```

- **Its prompt is on its command line**, where Pi reads `/skill:NAME ARGS` as a skill: a
  reviewer's is `/skill:review-task SLUG HANDLE`. Nothing is sent, as `hc send` hands Pi its text
  wrapped as another terminal's message (`<hc from=…>`), which Pi takes for no command; so the
  staffing pass never gives a job to an idle Pi, and the job goes to a launch. The launch is
  confirmed once hc sees Pi at work on it (or done with it). `--approve` trusts the checkout for
  that run alone, so Pi loads the extension and the skills with no question.
- **Its model** is the one `[agents.models]` names for the role, else `[agents.launch] model`,
  else the board's own for Pi, `claude-bridge/claude-sonnet-5-5`. A Pi model is `PROVIDER/ID`,
  and the model warnings read such a name as Pi's. An effort is Pi's `--thinking` level, Claude's
  `max` being Pi's `xhigh`.
- **Its conversation** is recorded on the task as `pi:UUID`, the id the launch chose. `just tasks
  restore` reopens it with `--session UUID`, what it is told on its command line, and the idle
  sweep, cleanup and the recovery of an unanswered post take it as they take the others'.
- **Refused** while Pi's switch is off, with the words a launch of another agent turned off
  gets, where the machine has no `pi` on `PATH`, and in a checkout with no
  `.pi/extensions/symphony.ts`: without it the board would neither hear Pi nor reach it. A
  restore is refused the same ways.

Herdr names a terminal's agent `pi` (`hc`'s status), and its foreground process is `node`
running Pi's script, which the board reads as Pi, so `just tasks agents` and the board's pages
name the kind. What runs under Pi that is Pi, or the Claude Code its bridge runs, is no work to
keep an idle terminal open; a test or build Pi runs is.

The skill has the session register its callback (`just tasks callback --as HANDLE`), which finds
the extension's socket. In the trial the model skipped that step until it was asked; until it
registers, the board's messages wait in its inbox. A restored session is told to register it
again, as the board binds a callback to the process that listens.

Pi asks for no approval before a tool call, so no allow rule applies to it: every command it
runs, it runs. `/quit`, or ctrl+d, typed in its terminal ends it, and the extension removes its
socket. A person may still start Pi by hand in the task's checkout:
`just tasks register --kind worker`, then `pi --approve "/skill:work SLUG HANDLE"`.

## Its tokens

Each beat names Pi's session file as its transcript, and the board counts the model calls in
it on the session's task, as it counts a Claude Code transcript's: each assistant message, and
each call Pi makes beside the conversation (a `usage` entry), once, priced from the board's own
table. Pi's own cost is not read, as Pi prices no model that answers through pi-claude-bridge. The
bridge's own Claude Code session, under `~/.claude/projects/`, is named by no beat, so nothing is
counted twice. A branched session file begins with its parent's entries, which the parent's beats
counted: they are passed over.
