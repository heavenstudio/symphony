# Permissions and pipelines

Projects, one-off chat sessions and named agents (agents with a lasting identity, instructions and
grants of their own, working across projects) could share permissions and pipelines, but no system
holds either whole. Permissions say who may do what and pipelines the steps work passes through;
the four systems cover different parts of both. For permissions, the Symphony
grants each person five powers per project, which the server checks on 25 write routes, and grants
its agents none (read). T3 Code caps how freely an agent acts, in four modes with the widest as
default, but knows no people (read). Orkas, a desktop app where one person works with named agents
in group chats, gives each agent its own instructions and tools and sorts risky shell commands into
six classes (read). Paperclip gives people company memberships and named agents grants, some scoped
to projects. One trial exercised human roles and another exercised named agents.

For pipelines, the Symphony moves a project's work through stages and the proofs a change needs,
with no schedule or outside trigger (read). Its recurring work is started by a land: a release run
once enough landings of tasks agents worked have come, and, where a project sets their counts, a
dream or a refactor review once enough tasks have closed (read). A release run may also run on a
daily schedule the owner installs (read). T3 Code and Orkas run work on clocks and triggers, with
no board stages or verdicts (read). Paperclip can schedule an issue with named review or approval
participants. It also carries a company agent's instruction files across projects. Other paths for
project data to reach another project were read in Orkas and T3 Code. In Orkas, memory
is shared by every project, every agent gets the account's connectors (its links to outside
services), and a background review rewrites an agent's notes with nobody approving. In T3 Code, a
live agent may start work in another project.

The Symphony was read at commit `b28ecf796` and checked again at `b67d872b2`, T3 Code at
`ec128fa4f9`, Orkas at `ac61f61801` and Paperclip at `7636441c46`. Three trials ran parts
of the first two, and no Orkas permission prompt, mode or automation was run. This page decides
nothing; its facts bear on
[the choice of how one product holds projects, sessions and named agents](projects-sessions-agents.md#the-choice),
which is put to the owner there.

## Who may do what

Here a project is a codebase with its tasks, decisions and roles. Paths of T3 Code carry the
prefix `t3code/`, Orkas's `orkas/` and Paperclip's `paperclip/`. Other paths are this repository's.
Each fact is marked:
(read) when it was read from code or a guide, (run) when a trial ran it, with its n, the number of
runs or samples behind it, and (notes) when it comes from the notes an earlier code reader of this
evaluation kept and was not rechecked. How a device or a person is admitted in the first place is
[remote access and identity](merge-access-and-identity.md).

**The Symphony.** Its people hold powers per board, the board being its store of one project's
tasks (the units of work agents take). The five powers are read, speak, decide, direct agents
(have one's words reach the board's agents) and administer (say who is on the board)
(`crates/tasks/src/people.rs:60-75`), and the server checks them on 25 write routes
(`apps/symphony-server/src/powers.rs:32-65`). Powers are kept with the server and in no repository
([its card](users-and-identity.md#people-kept-where); a card is a decision put to the owner in a
document, and the cards linked here are approved). Agents are sessions, each known by a handle (a
short random name such as `rapid-plover`) with a kind (orchestrator, worker, reviewer, chat, app or
filer, `crates/tasks/src/store/sessions.rs:24-31`) and roles on tasks. An orchestrator, the agent
that staffs and follows a set of tasks, holds its handle on every task it orchestrates
(`crates/tasks/src/cli/agents.rs:14-16`). A handle lasts for the session's life and through its
restores (its conversation resumed in a new terminal), nothing carries it to another project, and
it is claimed with `--as HANDLE` and never proved (`crates/tasks/src/launch/bounds.rs:23-29`).
Every agent session on the owner's machine counts both as the owner's and as the board's shared
agent, so anyone the board lets direct agents can direct any of them
([its card](users-and-identity.md#machine-agents-whose)); a person's own agents act where that
person may act on a task ([its card](users-and-identity.md#review-not-own-agent)). The powers
guard only the server's web routes: agents act through the board's command line, where the store
checks a power only for held words (a person's message kept back until someone who may speak and
direct agents passes it on), for giving stamps (the proofs a change needs before it lands) and for
switching on a project's own workflow, and lets any name that is not a person direct agents
(`crates/tasks/src/store/held.rs:73-81`; read, and no other check was found). A quick task filed
from the server by a person who may not direct agents is held the same way, no task until someone
who may speak and direct agents passes it on (`crates/symphony/src/save/quick.rs:115-118`,
`apps/symphony-server/src/powers.rs:48-53`).

**T3 Code.** A client session is a device that traded a one-use pairing code for a credential.
It holds a subset of T3 Code's scopes: 18 scope names exist
(`t3code/packages/contracts/src/auth.ts:51-70`), 17 can be granted (`review:write` is kept out),
and each of its 267 WebSocket methods needs one of 16 of them, checked by the compiler
(`t3code/apps/server/src/auth/RpcAuthorization.ts:45-261`; the 17th, `relay:configure`, guards HTTP
routes only). No scope is per project. An agent's reach is set per thread (T3 Code's conversation
with one agent) by its runtime mode, which says how freely the agent may act: `approval-required`
(shown as Supervised), `auto-accept-edits`, `auto` or `full-access`, ranked in that order, with
`full-access` the default (`t3code/packages/contracts/src/providerPolicy.ts:25-43`). A project's
`defaultRuntimeMode` is a default for its new threads and no ceiling: no code that compares modes
uses it as one (read).

**Orkas.** Every Orkas chat is a group chat of the person, the Commander (a fixed actor that
routes each message and hands work to agents, `orkas/src/main/data/commander.json`) and named
agents. Each named agent is an `agent.json` holding instructions, a `tool_list`, skills and a
runtime: in Orkas's own process, or as a command-line agent, a program such as Claude Code or
Codex that Orkas starts as a child. The account-wide mode binds only the agents in Orkas's own
process: nothing under `orkas/src/main/features/local_agents/` reads it. A command-line agent
follows its own `permission_policy`, `inherit` (the program's own default, used when nothing is
stored), `ask` or `full_access` (`orkas/src/main/features/local_agents/registry.ts:52-57`). A named
agent's `tool_list` is a starting set, not a limit: in a group chat it gets a tool, `tool_load`,
that loads for one turn (a message of the person and the replies to it) any of 18 tool groups
marked as ones an agent may load, among them workspace read, write and execute, web, connectors,
to-dos and automations, whether or not the list names them
(`orkas/src/main/model/core-agent/runner.ts:1227-1237`;
`orkas/src/main/model/core-agent/tool-surface.ts:95-145`). The tool's description asks the model to
load only "for an in-domain request", which is an instruction, not a check. The Commander and a
named agent in a group chat can also replace the project's rules file, `ORKAS.md`, whole, with no
person approving; the write is refused only when the file changed since it was read or the text is
over 4,000 characters (`orkas/src/main/features/projects.ts:476-480, 564-586`). So an agent can
rewrite the rules meant to rank above it, and that ranking is prompt text the model is asked to
follow, not enforced.

**Paperclip.** Each company a person joins grants them a membership. In an authenticated trial
on one machine using two browsers,
two owners each passed 20 of 20 probes, an admin 18, an operator 17 and a viewer 4. A nonmember
passed none. Owners, the admin and the operator could assign an issue and approve a request.
The viewer could do neither. A named agent has separate grants. The server normally checks
the responsible person's authority as well, with exceptions. An assignment may also be subject
to project policy. In a separate test, five agents across four roles each received 29 probes.
One outcome differed by role. The CEO could change another agent's permissions. This test used
a stub on the older runner's command-line engine in local trusted mode, where the board supplies
an implicit person. It did not test the default Claude engine, ACP on Paperclip Runner.
(`paperclip/server/src/services/authorization.ts:2833-2931`.)
[People trial](paperclip-evaluation.md#paperclip-people), [roles trial](paperclip-evaluation.md#paperclip-roles).

| | The Symphony | T3 Code | Orkas | Paperclip |
|---|---|---|---| --- |
| Principals it knows | The person at the machine; other people, named by a Tailscale login (the private network's account) or by a header a sign-in service in front of the server signs, each mapped to a profile; a device under no login, which is nobody's (`apps/symphony-server/src/gate.rs:66-78`); agent sessions by a claimed handle (people run on a trial's throwaway board; the rest read) | Paired client sessions, which are devices; outside programs calling its tools over MCP (the Model Context Protocol), each at one of five levels; other T3 Code servers linked to it; guests holding a link to one shared thread; agents it launched; no people and no named agents (sessions and the Read only level run; the schema read) | One account; the Commander; named agents; command-line agents; saved apps, small web apps built in chat (read) | Company members, named company agents, the person responsible for a run and instance administrators |
| What a grant is attached to | A person, per board (powers); a harness (the coding agent program: Claude Code, Codex or Pi), per checkout (allow rules: committed files that let it run named commands with no prompt; Pi asks for no approval, so none applies to it); a launch (the fixed mode) (read) | A client session (scopes); a thread (runtime mode); the machine (a managed policy); a project (defaults and switches, not a ceiling) (read) | The account (mode, connectors); a named agent (starting tool set; a command-line agent's policy); one run of one agent in one conversation for one user (read) | Company membership for a person. Persistent grants scoped by principal, project access lists, agent-bound secrets |
| The levels | 5 powers on 25 write routes (read) | 17 grantable scopes, 16 of them over 267 methods; 4 runtime modes; 5 MCP levels, Read only and the four modes (`t3code/packages/contracts/src/auth.ts:271-277`) (read) | 3 modes; 6 classes of risky shell command, network, destructive, privilege, credential path, system package change and outside write (`orkas/src/main/model/core-agent/bash-risk.ts:48-54`), 4 of them grantable for a run (`orkas/src/main/model/core-agent/bash-permissions.ts:36-41`); 5 connector action classes; 3 command-line policies (read) | Four human membership roles. Twelve agent role labels. Five new agents each had 15 grants (run) |
| How long a grant lasts | Allow rules and powers: standing; the launch mode: one launch (read) | An outside agent's token 30 days (run); a paired session 30 days (run, n=3; `t3code/apps/server/src/auth/SessionStore.ts:492`); a session answer until the thread's mode changes (Codex), or for Claude while T3 Code keeps the Claude process alive (in one run it did not carry over an idle release and resume, but the next command was a different one, so a narrow session rule fits too, n=1, [the features trial](merge-claude-code-parity.md#the-features-trial)), longer where the agent program keeps it (read) | Once or one run, in memory, lost on restart (`orkas/src/main/model/core-agent/bash-permissions.ts:1-20`); a command-line agent's question denies itself after 10 minutes (read) | Memberships and agent grants are stored. A run also has its own actor context |
| Who can widen it | A person holding administer on that board; the recipe that changes a board's people always asks first, and a change of people is refused under the unasked mark (a variable set by the recipes agents may run with no prompt; see below; `crates/tasks/src/cli/commands/people.rs:118-120`) (read) | A client holding `access:write`; the person at the thread for its mode; the managed policy for the machine (read) | The user in Settings; a named agent itself, for one turn, through `tool_load` (read) | People with the required authority and, for agent permissions, the CEO in the role trial |
| Whether a child agent can exceed its parent | No child differs: every launch of one harness gets the same fixed mode, and an orchestrator's launch takes no `--prompt` and stays in the project (`crates/tasks/src/launch/bounds.rs`) (read) | Never: a thread an agent starts runs at the mode asked for, never broader than its parent's (`t3code/apps/server/src/mcp/delegatedTaskModes.ts:35-53`); a scheduled task takes its creator's mode (read) | Only the Commander hands work on; the agent it hands to runs under its own policy or the account mode (read) | Each agent has its own grants. The server normally also checks its responsible person's authority. A delegated agent being limited to its manager's grants was not established |
| What an agent may do that a person may not, and the reverse | Any session may direct agents (read), while a person without that power has words held (run, n=1: the trial's made-up person teo had message #1689 held) and a quick task held, no task until passed on (read); an agent gives no verdict on a task it executed, filed or orchestrated (`crates/tasks/src/store/work.rs:1233`), but its executor or orchestrator closes one with no diff of its own as concluded, naming the post that holds its result (`crates/tasks/src/store/work/concluded.rs:1-5`); no agent gives the `owner` stamp, the owner's approval a change may need, which the approve of the owner or of a person holding decide meets, or the owner's approve said in chat, which the task's orchestrator records and nothing on the board can check (`crates/tasks/src/store/work/owner_approve.rs:1-11`; [needed stamps](../../workflow/TASKS.md#needed-stamps)) (read, not run) | An outside agent at Read only cannot write: a write tool returned `capability_denied`, 3 of 3 (run, n=2 approvals) | A named agent can rewrite `ORKAS.md` and load tool groups beyond its list (read); a to-do in review waits for the user, though the agent's tool can still mark it done (notes) | Agents may request a hire. A non-viewer member can approve. Every agent tested was refused approval (run) |
| What is recorded | The board's people log (run, n=1: three changes on the People page); the verdict line `mira · approved` on the card, for the trial's made-up person mira, with the commit authored by the checkout's git identity, not the person (run, n=1) | Session rows with address, browser and operating system (run); events and messages with an actor kind only, user, agent or system (read); a workflow answer's `answeredBy` (read) | Run grants in memory only; whether a decision is logged was not read | Memberships, grants, approval and decision records in PostgreSQL. An activity log records actions |

The Symphony figures marked (run) come from the installed release `fcf4515d4`, whose people code
differs from `b28ecf796`, where the Symphony was read, and from `b67d872b2`, where it was checked
again: at `b67d872b2` a quick task needs speak alone and is held where its filer may not direct
agents, which the run did not try (`apps/symphony-server/src/powers.rs:54-58`). On T3 Code only
the Read only level for outside agents was run. Paperclip supplies persistent per-agent grants and
project access restrictions inside a company.
The merged design would still need to specify what one named agent may do on each Symphony
board and where the board checks it. Orkas's agent policy, T3 Code's project settings and the
Symphony's harness rules attach to different things.

### Added access controls in forks

J5code maps configured people to T3 device-session scopes after J5 Connect enrollment. It renews
sessions when access falls and can extend existing sessions when access grows. Yarden's kitshn
provider maps an external identity and its grants onto the same T3 server and tracks revocation.
Ordinary T3 authentication still handles requests without that identity. Yarden's source reading
used `bb864bce`. Its ancestry measurement used `fa6902af`. [J5code access](https://github.com/Jacksondr5/j5code/blob/bbfc3dae13a641bf5f5ed82ae0e1517c1dcddf48/apps/server/src/j5/sharing/Access.ts#L106-L141) and
[Yarden's grant provider](https://github.com/Yarden-zamir/t3code/blob/bb864bceef18269cd236dfcd4d7ad9655fdacd7b/apps/server/src/fork/kitshn/KitshnGrants.ts#L1-L5)

Delegra builds on Paperclip's company memberships. It limits private expert work, including
its runs, events, artifacts and cost, to the initiating employee or an authorised audit principal.
The comparison read the implementations. The human-role and agent-role trials below measure
separate paths. [Delegra's private-task check](https://github.com/hrygo/delegra/blob/9ad3baacf224a187165ed5a6c280c18dffc8fe50/server/src/services/employee-expert-acl.ts#L26-L58) and [shared-instance comparison](orchestration-landscape-forks.md#10-several-people-using-one-instance)

## Approvals in a session

**T3 Code.** Its guides say a project can change the Full access default, a managed policy's
`maxRuntimeMode` caps every thread ("threads above the cap cannot run until lowered"), some
read-only actions proceed even in Supervised, and a subagent's approval appears in its parent
thread (`t3code/docs/user/permission-modes.md`, `t3code/docs/user/managed-policy.md`, read). Below
Full access, a push through T3 Code's own pull request tool that would run local git hooks asks
every time, with no "always allow"; a plain `git push` in the shell follows the agent program's own
command approval (`t3code/docs/user/permission-modes.md`, read). The agent program a thread runs is
its provider: Claude, Codex, OpenCode and others. A provider's request for permission becomes a
request on the thread, answered `accept`, `acceptForSession` (shown as "Always allow this
session", `t3code/apps/web/src/components/chat/ComposerPendingApprovalActions.tsx:36`),
`acceptAlways`, `decline` or `cancel` (`t3code/packages/contracts/src/providerPolicy.ts:58-64`).
What "for this session" becomes depends on the provider, and in two of them T3 Code widens it
beyond what the provider itself would grant (read, not run):

- Claude: a session rule; when Claude offers no suggestion, T3 Code adds a rule that allows the
  whole tool by name, so one approved Bash call can allow every Bash call in that session
  (`t3code/apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts:5087-5140`).
- Codex: both answers become Codex's own session approval, which covers only the exact command,
  but T3 Code also keeps an allowance of its own in memory and answers every later request of the
  same kind in that thread itself, with no prompt, until the thread's mode changes: an approved
  command covers later commands, an approved file change later file changes
  (`t3code/apps/server/src/orchestration-v2/Adapters/CodexAdapterV2.ts:2531-2571, 6598-6599,
  6671-6672`).
- OpenCode: both answers send OpenCode's native "always"
  (`t3code/packages/provider-opencode/src/server/OpenCodeRuntime.ts:484-496`), which a comment
  says persists "in the asking subagent's project"
  (`t3code/packages/provider-opencode/src/server/v2/adapter.ts:5666`).
- `acceptAlways` asks for a lasting grant from Muse, another agent program T3 Code drives
  (`t3code/packages/provider-muse/src/server/protocol.ts:209-224`), and through Codex's MCP
  elicitations, a tool server's question passed back to the person
  (`t3code/apps/server/src/provider/CodexMcpElicitation.ts:60-74, 134-138`).

So T3 Code stores no standing grant of its own, keeps allowances in memory wider than the
provider's, and lets a provider keep one past the session.

![A T3 Code thread in Supervised mode, running a Claude model, waiting on approval of a file change, with Decline and Approve, and the More menu open on Cancel and Always allow this session](permissions-and-pipelines/t3-approval-allow-session-dark.webp)

**The Symphony.** No prompt reaches the board. A launched agent's harness (the coding agent
program it runs) works in a fixed mode: Claude Code with `--permission-mode auto`
(`crates/tasks/src/launch/mod.rs:96`), Codex with `workspace-write` and network access switched on
(`crates/tasks/src/launch/mod.rs:854, 860`), and Pi, off until a project switches it on, with
`--approve`, which trusts the project's own files for that run so that Pi loads the Symphony's
extension and skills (`crates/tasks/src/launch/mod.rs:32, 874-881`). Pi asks for no approval
before a tool call, so every command it runs, it runs (`docs/operations/PI.md:94-95`, read).
`symphony init` writes allow rules that let six recipes (named commands of a project's command
runner) run with no prompt: `just tasks`, `just agent-send`, `just symphony-status`,
`just symphony-reply`, `just symphony-ask` and `just land` (`crates/symphony/src/init.rs:174-181`).
The Symphony's own repository adds eleven check recipes for Codex alone, `fmt`, `lint-rs`,
`test-rs`, `client-lint`, `client-check`, `client-update`, `client-size`, `symphony-ui-dist`,
`settings-check`, `crates-check` and `docs-check` (`.codex/rules/checks.rules:6-7`), so what an
agent may run unasked differs by harness, not by agent. The board and reply recipes
(`just tasks`, `just symphony-reply`, `just symphony-ask`, `just symphony-status`) set the unasked
mark (`symphony.just:36`), under which a path a command writes to must stay in its checkout or the
main checkout's artifacts folder and never in a git folder (`crates/tasks/src/confine.rs:1-8`). A
hook refuses writes to Claude Code's and Codex's memory folders, and runs for Claude Code only
(`crates/symphony/src/hook/memory_guard.rs:1-19`): Pi's extension hands its tool calls to the
heartbeat hook alone (`crates/symphony/shipped/pi/symphony.ts:10-11, 218-219`). A prompt the
harness raises is answered in its terminal; the board's pane watch, which samples each agent
terminal an orchestrator oversees, posts `BLOCKED` once to that orchestrator when the terminal
waits on an approval or a question (`crates/tasks/src/cli/attach/panes.rs:1-2`).

**Orkas.** Agents in Orkas's own process run under the account-wide mode, shown as Cautious,
Standard (the default) and Trusted (`orkas/src/renderer/locales/en.json:1708-1713`,
`orkas/src/main/features/permissions.ts:41`). Under Cautious and Standard a risky shell command
asks, allow once, allow for this run, or deny, with no timeout
(`orkas/src/main/model/core-agent/bash-permissions.ts:1-20`), and so does any access to a
credential path, reads included (`orkas/src/main/model/core-agent/bash-risk.ts:711-726`). In
Trusted, a shell command still asks when it changes system packages, writes to an outside system,
or destroys something it cannot put back
(`orkas/src/main/model/core-agent/local-tools.ts:4555-4577`), while credential paths no longer ask
(`orkas/src/main/features/permissions.ts:177-179`). Cautious is labelled "Workspace files only":
Orkas's own file tools then refuse a path outside the workspace
(`orkas/src/main/model/core-agent/file-tools.ts:353-362`), but for a shell command an
operating-system sandbox, on macOS only, keeps writes inside the workspace and leaves reads and
the network open (`orkas/src/main/model/core-agent/local-tools.ts:3504-3509`;
`orkas/src/core-agent/src/sandbox/executor.ts:295-307`). Connector actions, actions on Orkas's
links to outside services, are classed read, write, send, delete or unknown, unknown kept
sensitive (`orkas/src/main/features/connectors/action_policy.ts:1-18`), and in Trusted a
connector's confirmation passes with no question
(`orkas/src/main/features/connectors/action_confirm.ts:181`). A command-line agent's own question
becomes one Orkas dialog, denied after 10 minutes, its grant kept in memory "so a resumed native
CLI session cannot carry an old approval into a later task"
(`orkas/src/main/features/local_agents/cli_permissions.ts:1-10, 36`). All of this is read.

![Orkas's account-wide Local operation permissions, Cautious (Workspace files only), Standard (selected) and Trusted, with Automatic agent review, its background review, switched on below](permissions-and-pipelines/orkas-local-operation-permissions-light.webp)

**Paperclip.** A hire or an issue approval is a company decision. A harness asking permission for
a tool call uses a separate route. On Paperclip Runner only an instance administrator may resolve a
command, file or permission approval. The default Claude Runner agents in the cost trial were set
to approve all (three agents). No person was prompted in the tested tool turns. The role trial
used a different runner.
(`paperclip/server/src/services/native-runtime/runtime-request-resolution-authority.ts:97-105`.)
[Default-runner trial](paperclip-evaluation.md#paperclip-cost-default).

**The Symphony's rules inside T3 Code.** In the complement trial, which used the two apps together,
unchanged, T3 Code started Claude Code sessions that took and reviewed a task on a scratch board (a
throwaway board of a made-up project), in Supervised, which T3 Code passes to Claude as permission
mode `default` (`t3code/apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts:3928-3929`).
The project's hooks ran on all 32 tool calls, but all 20 board commands met a T3 Code approval, 11
of them single commands the project's allow rule matches, and a plain terminal `claude -p` in the
same folder said it ignored the 6 allow entries because the folder was not trusted, a warning
T3 Code did not show (run: one run of each step, a small model at low effort, Supervised chosen by
the trial, the owner's real home folder, so user-level settings loaded too;
[the figures](merge-agent-sessions.md#the-complement-trial)).
The approval counts follow from that mode and from how the model shaped its commands. Whether
trusting the folder or Full access (T3 Code's default) would spare the board commands was
not tried, at least 3 of the 9 compound calls (several commands joined in one call) join a command
the allow rule does not cover, and Codex was not tried for board work.

![A T3 Code thread where a Claude Code session T3 Code started waits on approval for `just tasks callback --as rapid-plover`, a command the project's allow rule matches; a notice above says a hook did not answer in time](permissions-and-pipelines/t3-board-command-approval-light.webp)

The picture does not show the thread's mode; the trial ran it in Supervised. The notice above the
approval is the heartbeat hook passing its 10-second timeout on a loaded machine, 3 times in the
trial, and the "Evaluation is overloaded" banner is T3 Code's own warning that the machine running
its server is overloaded
(`t3code/apps/web/src/components/sidebar/SidebarHostPressureWarning.tsx:171`).

| | The Symphony | T3 Code | Orkas | Paperclip |
|---|---|---|---| --- |
| Who answers a prompt | Whoever is at the agent's terminal (read) | A person at a paired client, on the thread (read; run in the complement trial) | The one user (read) | An instance administrator for a Runner harness approval. A company member can answer a hire or issue approval (different route) |
| Where it is shown | In the harness's terminal; a `BLOCKED` line to the orchestrator | In the thread's timeline and above the message box; a subagent's in its parent | One Orkas dialog, for in-process and command-line agents alike | A pending Runner request in the product where the selected engine asks |
| The widest one answer can grant | Whatever the harness's own answer offers; nothing the Symphony stores | Codex: every later request of the same kind (command, or file change) in the thread; Claude: a whole tool for the session | Allow for this run: the risk classes seen, for one run of one agent | Scope of one Runner answer was not exercised. The tested Claude default approved tool use without a prompt |
| How long it lasts | The harness's own rules decide; committed allow rules stand | Until the thread's mode changes (Codex), or while T3 Code keeps the Claude process alive (Claude; in one run it did not carry over an idle release and resume, the next command a different one, so a narrow rule fits too, n=1); longer where a provider keeps it | Once or one run | Duration of an interactive harness answer was not measured |
| What survives a restart | The committed allow rules | Not T3 Code's own allowances (in memory); what a provider keeps is the provider's | Nothing: grants are in memory only | Company decisions and approvals are stored. Retention of a harness grant was not tested |

## The steps work passes through

Each row is one mechanism; everything is read from code unless a trial is named. The columns say
what sets it going, what must hold for work to go on, who or what makes that call, and what is
left behind. The dream, in the table, is a review of a project's closed work, and the refactor
review a review of the code it landed; the land files each once its count of closed tasks is
reached, where the project sets that count.

| Mechanism | What starts it | What must be true to pass | Who or what decides | What is recorded |
|---|---|---|---|---|
| The Symphony: task statuses | A board command or a move on a page | An allowed move among 9 statuses: backlog, concept, design, ready, in progress, review and done in order, then blocked and cancelled (`crates/tasks/src/store/work.rs:62-82`) | The board's table of moves; done only by an approve, a land (the merge of a task's branch), a subtask's own done, a close as covered by another landing, or a close as concluded, naming the post that holds the result of a task with no diff of its own (`crates/tasks/src/store/work/concluded.rs:1-5`) | The status and the task's thread |
| The Symphony: a project's own workflow | A person switching on a graph of statuses and moves committed in the project file | A move marked as guarded needs a signed statement from a signer the file names, valid 900 s at most (`crates/tasks/src/workflow/guard.rs:27`) | The board and the signer | The board's workflow receipts; none is switched on in this repository |
| The Symphony: stamps, the proofs a change needs before it lands | An assessor (the agent that writes which stamps a change needs), at each new tip (newest commit) of the branch | Every needed stamp stands at the tip; the Symphony's own four are tests, review, pictures and owner, with review needed by default (`crates/tasks/src/stamps.rs:53-136, 187-189`); this repository commits no list of its own | The assessor, or for the regenerator's rebuilt client the regenerator itself, `tests` alone (`crates/tasks/src/land/regenerate.rs:1963-1971`); the reviewer; for the owner stamp, the owner or a person who decides the task (holds decide and is of its group or the person it is written for), on the task's page, or the owner's approve said in chat and recorded by the task's orchestrator, an approve carried over merges of the default branch once a fresh reviewer approves the tip (`crates/tasks/src/stamps.rs:125-130`, `docs/workflow/TASKS.md:2576-2577`) | Each gate's state, a gate being a check a task must pass, with who and when ([gates](../../workflow/TASKS.md#gates)) |
| The Symphony: the land dispatched at review | A move to review and every later write to the task's evidence (`crates/tasks/src/land/dispatch.rs`) | The pull request's required check `symphony/eligible`, green once every needed stamp stands | GitHub merges; nothing in the Symphony merges | The pull request and its checks; the board closes the task |
| The Symphony: the server's clock | Every second (`apps/symphony-server/src/live.rs:21`); a sweep every 300 s (`crates/tasks/src/launch/reap.rs:106`) | Work that is due | The server | Events delivered to sessions |
| The Symphony: release cadence | Each land; a daily schedule, where the owner installs one (`docs/workflow/RELEASES.md:1980-1985`) | 20 landings of tasks agents worked since the newest release or a later run that checked the line, not the regenerator's outputs or document saves (`symphony.toml:71`, `crates/tasks/src/counted.rs:1-4`, `docs/workflow/RELEASES.md:1194-1195, 1239`) | The release command (`symphony-build release --due`) | A release run |
| The Symphony: the dream and the refactor review | Each land of a task, after it closes the task (`crates/tasks/src/land.rs:2567-2574`) | In this repository 50 counted tasks closed since the last dream, 25 since the last refactor review (`symphony.toml:81-83`; 0, none filed, by default), and none of the kind open; the regenerator's outputs, document saves and the loop's own tasks not counted (`crates/tasks/src/dreams.rs:6-18`) | The land, by the board's count; an orchestrator staffs the ready task it files | A `dream/DATE` or `refactor-review/DATE` task and its report under `docs/history/` |
| The Symphony: an experiment | An agent's `just tasks experiment open`, a dream's finding among them, where `[experiments] on` is set, as in this repository (`symphony.toml:76-77`; off by default) | Half the top-level tasks filed while it is open take its trial arm, by their slug; the regenerator's, the owner's saves and quick tasks, a person's held task passed on and the loop's own take none; a land reads it every 25 landed tasks by default (`crates/tasks/src/experiment.rs:11-14, 47-54, 206-210`, `docs/workflow/TASKS.md:3774-3783`) | A sequential test on its measure and guard, with nobody asked (`crates/tasks/src/experiment.rs:1-3`) | A row of the board's `experiments` table; a kept trial model written to the board's settings (`crates/tasks/src/store/experiments.rs:275-282`) |
| The Symphony: asks and decision blocks | The owner's words; a task blocked until a named card is decided | The ask answered; the card carrying the owner's verdict (`crates/symphony/src/decided.rs`) | A person; the server's clock ends the block | The ask record ([asks](../../workflow/TASKS.md#asks)); the verdict on the card |
| T3 Code: a queued turn | A person's message sent to wait | The active turn ends | The server | A stored row (`t3code/apps/server/src/persistence/Migrations/092_QueuedTurnInputIndexJsonValid.ts`) |
| T3 Code: delegation | An agent's `delegate_task` or `create_threads`, which start child threads | The child's mode no broader than the parent's (`t3code/apps/server/src/mcp/delegatedTaskModes.ts:35-53`) | The server | The child thread records its parent |
| T3 Code: a scheduled task | An interval, a fixed time, once, or a webhook | A prompt, a required project, a thread mode (a new thread, continue one, or a fresh session) and its own runtime mode (`t3code/packages/contracts/src/scheduledTask.ts:238, 248-260`); a fixed-time run missed by more than 10 minutes is recorded missed (`t3code/apps/server/src/scheduledTasks/Schedule.ts:78-86`) | The scheduler | Run times and counts |
| T3 Code: a Labs workflow (a feature T3 Code marks beta) | A schedule, a webhook, a new issue or pull request; off until turned on (`t3code/packages/contracts/src/settings.ts:1558`) | Each step; an `ask` waits under "Needs you"; a step pool has room | The workflow script; a person for an `ask` | A journal that replays after a restart; `answeredAt` and `answeredBy` |
| T3 Code: the pull request watch | Every 2 minutes (`t3code/apps/server/src/orchestration-v2/PullRequestWatchReactor.ts:58`) | A failed check, a review remark or a conflict | The server wakes the agent | The thread's turn |
| T3 Code: triage | A person, from the command palette | None: a one-off thread with no project and a playbook | The agent; T3 Code's guide says it "always asks before applying fixes or posting anything" (`t3code/docs/user/triage.md`, read) | The thread |
| Orkas: the Commander's plan | A message naming several agents | One model call splits it into runs with dependencies, 8 statuses (`orkas/src/main/features/group_chat/task_board.ts`) | The Commander | The conversation's run board |
| Orkas: to-dos and auto-advance | A tick every 60 s, when switched on for a backlog | A to-do whose dependencies are done; it stops on the switch, another device, an advance still running (held up to 30 minutes), a 2-minute gap or 20 advances a day by default, 200 at most (`orkas/src/main/features/project_driver.ts:44-51`) | The driver; the agent is told to stop at review; the user approves | The to-do and the driver's state, in files |
| Orkas: automations | A schedule, once to monthly, naming a recipient agent | Only the device that made it fires it; the latest missed run up to 12 hours old runs once (`orkas/src/main/features/auto_tasks.ts:1986`) | The scheduler and the recipient agent | One conversation, continued with a handoff note between runs |
| Orkas: background reviews | Every 14 hours (`orkas/src/main/features/reflection-orchestrator.ts:81-98`) | Up to 5 agents with new activity, 120 s each, while the app is idle | No person approves; the setting Automatic agent review (`metacognition_enabled`) turns it off (`orkas/src/main/features/config.ts:232-235`) | Rewritten notes, created or changed skills; note and memory writes pass a pattern scan for injected instructions |
| Paperclip routines | A schedule or webhook fires | A routine names a target agent and creates an issue | The scheduler and the issue's assignee | The routine, issue and run |
| Paperclip issue review and approval | An assignee requests completion on an issue with execution policy | The configured stages pass. The executor is excluded from stage participants and a stage naming only the executor may be skipped | Named people or agents. After three agent review rounds it escalates to the responsible person or human creator if available | Stage decisions on the issue |
| Paperclip deliverable review | An issue requires a quality review | A person approves the current revision of each listed deliverable | The human reviewer | The revision and decision. This supplies no general build or test proof per git tip |

In a T3 Code workflow no named identity runs a step: a local agent step runs at the step's mode or
the default Full access (`t3code/apps/server/src/workflows/WorkflowAgentThreads.ts:217`), and a step
sent to a linked T3 Code server "acts for whoever owns this environment", capped only by the access
the link was paired with (`t3code/apps/server/src/workflows/WorkflowAgentLinks.ts:34-36`).

**What caps work in progress, and what survives a restart.** The Symphony caps each
orchestrator's slots (the tasks it may have being built at once: 8 in this repository,
`symphony.toml:52`), the open tasks one orchestrator holds (16 by default) and the agents on the
machine (`crates/tasks/src/limits.rs:47-63`), and lands one task at a time; its tasks, messages,
roles and asks are in PostgreSQL and its decisions and documents in git, and an agent's terminal
can be restored. T3 Code caps a named step pool and a child's mode; whether it caps concurrent
threads is unknown. Its queued turns, scheduled tasks and workflow journal are in its SQLite
database. Orkas caps advances per day per backlog, 10 model calls at once across the app and 4
workers the Commander starts with no named agent (`orkas/src/main/util/locks.ts:133-153`); its
to-dos, driver state and automations are files, and grants are lost.

**Where a pipeline is defined.** The Symphony's is committed in the repository: the built-in moves
and stamps in code, a project's `[workflow]`, `[stamps]`, `[land]`, `[releases]`, `[experiments]`
and `[dreams]` in its `symphony.toml`, the orchestrator's skill text, and the dream's and the
refactor review's templates, which `symphony init` installs beside that skill
(`crates/symphony/shipped/skills/task-orchestrator/`). T3 Code's is in its database (scheduled
tasks) and in a machine folder, `~/.t3/workflows/`, not a repository. Orkas's is in the account's
files: automation configs and a `driver.json` per project.

**Self-review.** The Symphony's dream and refactor review are per project, filed by the land on
counts of closed tasks; a dream files tasks, experiments or cards
([dreaming](../../workflow/analysis/dreaming.md)). Orkas's background review is per agent, over
every project. Paperclip's optional Reflection Coach proposes changes to another agent's
instructions or skills and waits for acceptance. Its weekly routine is paused by default. No
comparable job was found in T3 Code. What memory and lessons each keeps is
[the memory layer](../../workflow/analysis/memory-layer.md).

### Reusable pipelines in forks

DIGIMONDO's T3 Code fork keeps server-wide step definitions. A run selects a project, then native
T3 threads execute its steps. An automatic handoff waits for background work to finish.
A person can accept a waiting step directly, and revising an earlier step can invalidate later
outputs. The role belongs to the step. Sharing these definitions with a persistent named agent
would require additional work across the run store, coordinator and handoff registration.
[Explicit acceptance of a step](https://github.com/DIGIMONDO-GmbH/t3code/blob/fc82c569c3fcee8c6615e285a5c056590d2610d8/apps/server/src/pipelines/pipelineRunner.ts#L1385-L1405) and [pipeline comparison](orchestration-landscape-forks.md#15-pipelines-shared-by-projects-and-named-agents)

On 3 December the fork had 119 fork-only non-merge commits, lacked 1,123 upstream commits and
shared a commit dated 29 November. The reading left restart recovery, permission coverage
and the cost of a port unmeasured.

## What the two kinds could share

These are facts for the choice between ways of holding projects, sessions and named agents in one
product, not a recommendation; the choice is
[projects, sessions and named agents](projects-sessions-agents.md#the-choice).

**A shared permission model** would have to express principals whose identity is proved, not
claimed (a person, a named agent, one run of it, a device, a service); scopes (machine, project
or board, task or thread, one action); capabilities (reach a project, speak, direct agents, decide,
administer, run a class of command, write a set of paths, use the network, use a connector action
class, get a secret by reference, give a verdict, land); durations (once, run, session, standing),
each with a stated store; ceilings (a child never above its parent, a named agent never above the
person it acts for, a machine ceiling); and enforcement points, the server for its own routes and
the harness for its own tools, with prompts routed to whoever may answer. The nearest system
per part:

- **Per-project grants to an identity: the Symphony.** It grants people five distinct powers on each board,
  and its plugin kit already types an agent principal and a project or board scope
  (`crates/symphony-plugin/src/execution/identity.rs`). It lacks proof of an agent's identity, a
  check on the agent's command-line path, any per-agent grant, routing of prompts, and any secret
  or connector grant.
- **Ceilings and narrowing: T3 Code.** Ranked modes, a child never above its parent, a machine
  ceiling, per-project defaults and switches for MCP servers, skills and browser access
  (`t3code/packages/contracts/src/settings.ts:1268-1302`), and secrets passed by one-use
  reference. It lacks people, named agents and per-project client access, and its session grants
  are wider than the provider's.
- **Per-agent grants and per-action risk classes: Orkas.** A starting tool set per named agent, a
  policy per command-line agent, six shell risk classes, credential paths that ask on any access,
  five connector classes. It lacks more than one person, connector and secret grants narrower than
  the account, and any stored grant.
- **Company membership and persistent agent grants in Paperclip.** The company owns its agents
  and role memberships. In one trial only the agent bound to a secret read it. Narrower project
  access and assignment policies are useful precedents for B. Default grants are broad, and
  the role trial did not prove every action bounded by a person's powers.

T3 Code's ceiling compares two of its own four modes
(`t3code/packages/contracts/src/providerPolicy.ts:41-43`); no checkout defines how the Symphony's
fixed launch modes or Orkas's modes and command-line policies would map onto them.

**A shared pipeline.** The board carries a project's stages, gates and caps and has no schedule or
outside trigger, only counts of closed tasks. T3 Code's scheduled tasks and workflows carry
standing work, questions to a person and replay after a restart, and have no stages, no verdicts
and no identity for whose work a run is. Orkas's automations name an agent as recipient and
continue one conversation, and have no stored grants and nothing per revision. Paperclip combines
a schedule, an issue and optional named review stages. Its quality review can bind a deliverable
revision. A merged pipeline would still need Symphony's per-commit evidence rule. A schedule that
files board tasks would reuse stamps and the land only for work with a branch: a task with no diff
of its own passes neither and closes as concluded, by a post holding its result
(`crates/tasks/src/store/work/concluded.rs:1-5`), and the board's defaults refuse a `[stamps]`
list that requires no stamp and end the default workflow in a land
(`docs/product/analysis/blueprints.md:342-346`). The nearest named-agent case on the
Symphony's side, a personal assistant working for one person, comes third among the blueprints
(ready-made setups a project starts from), after two code projects
([its card](blueprints.md#blueprint-first)), and is designed there as a project blueprint, not a
named agent (`docs/product/analysis/blueprints.md:317`).

The code reading behind this page left nine questions open, below, each with the options it set
out and the strongest objection it recorded. None is put to the owner here; they bear on
[the choice](projects-sessions-agents.md#the-choice) and on the plan that follows it.

| The question | The options, and whose design each is | What the merged product would need | The strongest objection |
|---|---|---|---|
| What is a named agent to the permission model? | A principal on the machine's roster beside people, with powers per board, never above its person (the Symphony's); a credential with scopes and a mode ceiling (T3 Code's); an account agent with tool groups, the same in every project (Orkas's). A named company agent with its own checked grants and a responsible person (Paperclip's) | Proof of an agent's identity, and a check on its command-line path | The first is a design, not a reuse: handles are unproved, while T3 Code's scopes and Orkas's policies are enforced where they sit today |
| Where does a standing grant for an agent live? | In memory, lost on restart (Orkas's); in the provider's session, widened per thread (T3 Code's); stored in a named agent's grants with project restrictions (Paperclip's) | A store keyed by agent and project, and a point that reads it | Orkas keeps grants in memory on purpose; the Symphony's command grants are the harness reading its own rule files, the same for every agent |
| How is an agent's permission prompt answered? | A fixed mode, answered in the terminal (the Symphony's); a request on the task or thread page, answerable by anyone holding the power on that board (T3 Code's shape) | A channel from the Symphony's terminal-run harnesses to its server (T3 Code has one, through the adapters it owns) | Taking T3 Code's routing takes its widening: one Codex answer covers every later command in the thread |
| Where do a named agent's memory and lessons live? | Per project, committed (the Symphony's); shared, per-agent and per-project tiers with no review (Orkas's); per project for facts and per agent for method, a per-agent change landing reviewed (none's) | A reviewed store that crosses projects and sits in no repository | Code cannot tell method from fact, and the third option does not say where the per-agent store lives |
| To whom is a connector or a secret granted? | The account (Orkas's); the machine, switched per project (T3 Code's); a secret bound to a company agent (Paperclip's), or one agent-and-project pair by one-use reference (proposed) | Grants per pair | A reference works only for tools that accept one; Paperclip also binds secrets to particular named agents |
| May an agent in one project start or schedule work in another? | Yes, while its run is live (T3 Code's); only when its named agent may direct agents on the other board (none's); never, a person files it (the Symphony's and Orkas's) | An identity that spans boards and a launch path from one board into another | A Symphony handle lives on one board. Paperclip demonstrated a company agent assigned work in two projects, with no cross-company identity |
| One machinery for project stages and standing work? | The board task as the unit, schedules filing tasks (the Symphony's with T3 Code's schedules); T3 Code's workflows as the unit, the board one store they write; Orkas's automations and auto-advance | A scheduler that files tasks under Symphony's per-commit evidence policy. Paperclip already brings schedules and optional issue stages together | A personal assistant's small actions would each carry a task's statuses, and an assessment and stamps unless it closes as concluded with no diff; no workflow without a land is switched on anywhere |
| Whose grants does a scheduled or triggered run use? | The environment owner's, the step's mode or Full access (T3 Code's workflows); those stored on the schedule, capped by its creator (T3 Code's scheduled tasks); a named company agent with stored grants (Paperclip's). A strict per-board check at fire time remains a design choice | Named agents with stored grants, and prompt routing | Grants read at fire time can change after someone reviewed the schedule, with nobody told, and a run that meets a prompt still stalls |
| How does self-review run? | Per project, counted by closed tasks, filing tasks (the Symphony's dream); per agent on a clock, writing unreviewed notes behind a switch and a scan (Orkas's); Paperclip's optional coach proposes a change to another agent for acceptance. Combining per-project counts with reviewed per-agent changes remains open | A reviewed place for the shared agent's changes | The dream is filed by one project's land, on that project's count, so an agent that spans projects gets nothing from it |

## Where the designs leak across projects

A leak here is a path by which one project's data, instructions or grants reach another project.
The comparison identifies reads, trial observations and earlier notes.

| The leak | The Symphony | T3 Code | Orkas | Paperclip |
|---|---|---|---| --- |
| A named agent's memory and lessons | No agent memory: a hook refuses agent memory folders, for Claude Code and not Codex or Pi (`crates/symphony/src/hook/memory_guard.rs:1-19`, `crates/symphony/shipped/pi/symphony.ts:10-11`) | No agent memory of its own; the harnesses' own memory is left as it is | Per-agent notes go into every prompt in every project; the shared tier holds "cross-project, cross-agent facts" (`orkas/src/main/features/memory.ts:1-31`); the background review reads sessions of every project (`orkas/src/main/features/reflection-transcript.ts:47`) | A file in the agent's instruction folder appeared in runs on two projects of one company (older-runner stub, n=1) |
| Connectors and outside services | None given to agents | MCP servers per environment, switched or added per project (`t3code/packages/contracts/src/agentTools.ts:100-117`) | The account's connector set for every agent in every project (`orkas/src/main/features/local_agents/bridge.ts:248-252`); in Trusted, connector confirmations pass (`orkas/src/main/features/connectors/action_confirm.ts:181`) | Tool connections can be managed for agents. Connector access across projects was not tested |
| Secrets readable by the same user | Agents get none; the GitHub App's key is a key file outside the repository, named in `symphony-github.toml`, refused if others can read it (`crates/symphony-github/src/mint.rs:319-341`), but agents run as its owner | Secret files under its state folder (`t3code/apps/server/src/auth/ServerSecretStore.ts`); a thread at the default Full access can read another project's key files; `request_secret` keeps a value out of the transcript only with `secretRef` delivery (`t3code/packages/contracts/src/orchestratorMcp.ts:934-998`) | Keys in a store whose own header calls it obfuscation (notes); credential paths ask under the two approval modes, a key file under another name does not, and a command-line agent under `inherit` follows its own program's rules | A bound secret was readable only by its assigned agent in the role trial |
| Work started in another project | Refused by the launch bounds and confined writes of the allowed recipes (`crates/tasks/src/launch/bounds.rs`, `crates/tasks/src/confine.rs`); a harness can still run what its mode lets through | Allowed for any live caller (`t3code/apps/server/src/mcp/OrchestratorMcpService.ts:1572-1579`), the scheduled task taking the caller's mode (`:2552`) | The bridge refuses to-do and automation writes to another project (notes) | One company agent was assigned issues in two projects (run). Another company's issue refused that identity |
| Instructions across projects | Skills installed per project by `symphony init`, rules per project; the harness's user-level files sit outside and apply everywhere | Skills and MCP servers per environment, switched per project | An agent's instructions and skills are the same in every project; global skill roots read the user's Claude Code and Codex skill folders unless switched off (notes) | The same managed instruction files reached each project's run in the older-runner stub trial |
| Grants carried between runs | None stored by the Symphony to carry | Within a provider session, widened (`t3code/apps/server/src/orchestration-v2/Adapters/CodexAdapterV2.ts:2531-2571`); whether a scheduled task that continues a thread resumes the session is not traced | Never, by design (`orkas/src/main/features/local_agents/cli_permissions.ts:8-9`) | Stored grants belong to an agent within its company. A standing grant and one harness approval have different lifetimes |

In Orkas the Commander, a named agent in a group chat and a command-line agent through its bridge
all write the current project's memory tier, and only the Commander writes the user tier and the
account's shared tier (`orkas/src/main/model/core-agent/runner.ts:687-690, 753-757`;
`orkas/src/main/features/local_agents/bridge.ts:243, 620-628`). The memory, connector and
cross-project rows are where an Orkas or T3 Code agent reaches another project today, and the
first a design with named agents across projects would meet. Paperclip demonstrates both a memory file
travelling with one agent and a company that bounds assignment of that identity. The Symphony
keeps its allowed recipes in one checkout. Its board agents have no identity or connectors
that travel between projects.

## How it was measured

This document owns no trial. It rests on a code reading and on figures from three trials owned by
other documents, which ran parts of the Symphony and T3 Code: the access trial, which tried who
can reach and change each system ([its figures](merge-access-and-identity.md#how-it-was-measured)),
the complement trial, which used the two apps together, unchanged
([its method](merge-agent-sessions.md#how-it-was-measured)), and the features trial, which ran
Claude Code's features inside T3 Code
([its method](merge-claude-code-parity.md#the-features-trial)).

**What was read.** The Symphony's code and documents were read at `b28ecf796` (2026-12-01) and
checked again at `b67d872b2` (2026-12-02), 100 commits later: every line citation of the repository
is numbered at `b67d872b2`, and each statement about the Symphony holds there. The trials ran
against `b28ecf796` or the installed release, as each says, and their figures were not taken again.
T3 Code was read at `ec128fa4f9` and Orkas at `ac61f61801`, both of 2026-12-01; Orkas's public
source leaves out sign-in, sync between devices, its remote-control relay and auto-update. Every
path written above was opened for this document. Statements from T3 Code's own user guides
(`t3code/docs/user/permission-modes.md`, `managed-policy.md`, `workflows.md`, `triage.md`) are read,
not run.

**The code reading behind this page.** An analysis of permissions and pipelines in the original three
systems, a code reading only, nothing run, kept with the evaluation's working files. A skeptic, a
second reader who checked its claims against the code, checked 124 of them and refuted 16, all
corrected; the corrections that weigh most here are that Orkas's account-wide mode does not cover
command-line agents, that a named agent's `tool_list` is a starting set, and that T3 Code's session
grants are wider than the provider's. A later audit reran 33 of its claims and counts: 31
reproduced, one could not be told (how long OpenCode keeps an "always" grant), and one sentence
misreported its own search without changing its conclusion (T3 Code's ranking function,
`isRuntimeModeAbove`, has callers in 12 files besides its definition, and none uses a project's
default mode as a ceiling). The analysis was repaired after both. Two other audits corrected facts
used here: the concept model's (who writes Orkas's memory tiers, that the account mode binds
in-process agents only, that a named agent can replace `ORKAS.md`, and that a Symphony handle spans
the tasks a session holds roles on), and the Orkas architecture's (`tool_list` is not a fixed set;
the public tree is a stripped edition). The analysis also leans one way on each of the nine
questions; those leanings are its author's judgment and are not carried here, and five of the nine
(the named agent, grant durations, prompt routing, cross-project starts and unattended grants) rest
on an identity or an enforcement point those three lacked. Paperclip supplies a company identity
and server-side grant checks. Its people trial used authenticated private mode on one machine.
Its role trial used a stub on the command-line engine of the older runner in local trusted mode.
Issue stages and runtime-request resolution are source readings
(`paperclip/server/src/services/issue-execution-policy.ts`).

**One figure settled for this document.** `t3code/apps/server/src/auth/RpcAuthorization.ts` holds
208 literal entries (lines 45-261) plus 73 spread from `CLIENT_GUARDED_RPC_SCOPES`
(`t3code/packages/contracts/src/clientRpcPermissions.ts`, lines 21-112), counted with
`grep -o '\[[A-Za-z0-9_.]*\]:'` over each block. Fourteen of the 208 keys override spread keys
(`sort | uniq -d` over both lists gives 14), so the table covers 267 WebSocket methods, the access
trial's figure.

**The Orkas lines read for this document.** The mode labels
(`orkas/src/renderer/locales/en.json:1708-1713`), the one mode that drops sensitive approvals
(`orkas/src/main/features/permissions.ts:173-179`), what still asks in Trusted
(`orkas/src/main/model/core-agent/local-tools.ts:4555-4577`), the connector confirmation in Trusted
(`orkas/src/main/features/connectors/action_confirm.ts:181`), the file tools' workspace check
(`orkas/src/main/model/core-agent/file-tools.ts:353-362`), the write sandbox that only Cautious
turns on (`orkas/src/main/model/core-agent/local-tools.ts:3504-3509`,
`orkas/src/core-agent/src/sandbox/executor.ts:295-307`, whose profile allows everything and denies
writes outside the given folders), the driver's caps and its 30-minute stuck lease
(`orkas/src/main/features/project_driver.ts:44-51`), and the six risk classes
(`orkas/src/main/model/core-agent/bash-risk.ts:48-54`). Orkas's command-line policies also rest on
`orkas/src/main/features/agents.ts:394-396, 1148-1152`, and the 18 loadable tool groups on
`orkas/src/main/model/core-agent/tool-catalog.ts:143-148`.

**Other lines read for this document.** Codex's per-kind allowance in T3 Code
(`t3code/apps/server/src/orchestration-v2/Adapters/CodexAdapterV2.ts:750-753, 6546-6551,
6598-6599, 6616-6620, 6671-6672`), the answer behind "Always allow this session"
(`t3code/apps/web/src/components/chat/ComposerPendingApprovalActions.tsx:36`), the scheduled task's
fields (`t3code/packages/contracts/src/scheduledTask.ts:238, 248-260`) and its creator's mode
(`t3code/apps/server/src/mcp/OrchestratorMcpService.ts:2552`), the Symphony's five powers
(`crates/tasks/src/people.rs:60-75`), its statuses (`crates/tasks/src/store/work.rs:62-82`), its
four stamps (`crates/tasks/src/stamps.rs:53-136`), and the recipes that set the unasked mark
(`symphony.just:36`, its uses in the same file and in the repository's `justfile`).

**The feature links.** [The feature map](merge-feature-map.md) links each feature of one system
to features of another, each link one of four kinds: both, differently (in ways one product could
not keep side by side; `conflict` in the data), partly the same (`partial`), the same (`same`) and
fit together (`complements`); a `depends` link joins two features of one system. The map is of
four systems at the commits named above. To repeat the count from `merge-feature-map/feature-graph.json`,
run this command in the directory containing this document.

```sh
node -e "const g=require('./merge-feature-map/feature-graph.json');
  const re=/permission|approv|grant|schedul|automat|workflow|stamp|reflect|memory/i;
  const by=Object.fromEntries(g.nodes.map(n=>[n.id,n]));
  const L=g.edges.filter(e=>e.r!=='depends'&&by[e.a]&&by[e.b]&&by[e.a].s!==by[e.b].s
    &&(re.test(by[e.a].name)||re.test(by[e.b].name)));
  console.log(L.length)"
```

It keeps 273 cross-system links, including 233 partial matches, 18 complements, 11 same and 11
conflicts. There are 75 Symphony–T3 Code links, 65 T3 Code–Paperclip, 57 Symphony–Paperclip,
39 Orkas–Paperclip, 21 T3 Code–Orkas and 16 Symphony–Orkas. The filter selects by feature name.
In an independent repeat sample, both readers reproduced the final relation for 16 of 24 pairs.
These labels point to mechanisms worth inspecting. [Feature-map method](merge-feature-map.md#how-it-was-measured).

The Symphony's blocked-terminal watch conflicts with T3 Code's runtime-request mechanism and
partly overlaps its inline approvals. T3 Code's inline approvals match Orkas's approval prompts.
The Symphony's memory guard conflicts with both Orkas's tiers and memory tool and with Paperclip's
personal files and memory skill. Its count-triggered dream partly overlaps the Paperclip Reflection
Coach and Orkas's background reflection. T3 Code's scheduled tasks match Orkas's scheduled
automations, with a partial match on how Orkas handles a missed run.

**Figures from trials.** Counts and status codes from the access trial are n=3 unless the cell
gives another n; a (run) cell with no n is a state the trial saw, not a count.

| Figure | Trial | Where its method and tables are |
|---|---|---|
| A session limited to `orchestration:read` refused a pairing link 403, 3 of 3; 267 methods each needing one of 16 scopes; an outside agent at Read only (n=2 approvals): a 30-day token, 62 tools, `capability_denied` on a write, 3 of 3; pairing for 30 days | The access trial, 2026-12-01 | [remote access and identity](merge-access-and-identity.md#how-it-was-measured) |
| Taking the made-up person mira out of a group turned her decision from 400 to 403, taking teo off the board turned his reads from 200 to 403, 3 of 3; teo's message held (#1689, n=1); `mira · approved` on the card, the commit by the checkout's git identity (n=1); the people log's three changes (n=1) | The access trial: the Symphony run was the installed release `fcf4515d4`, its code read at `b28ecf796` | [remote access and identity](merge-access-and-identity.md#how-it-was-measured) |
| Hooks on 32 of 32 tool calls; 20 of 20 board commands met an approval (11 single, 9 compound); 25 approvals over 5 turns, 1 / 3 / 15 (n=5), 23 in the task's four turns; the untrusted-folder warning (n=1); 3 of 22 executor Bash calls unprompted | The complement trial, 2026-12-01: one run of each step, one fixture, a small model (Haiku) at low effort, Supervised chosen by the trial, the owner's real home folder | [agent sessions and harnesses](merge-agent-sessions.md#how-it-was-measured) |
| "Always allow this session" did not carry over an idle release and resume; the next command was a different one (n=1) | The features trial, 2026-12-01: n=1 per step, a small model (Haiku) at low effort | [Claude Code inside T3 Code](merge-claude-code-parity.md#the-features-trial) |

The pictures: T3 Code's approval menu is from the showroom trial, which set up T3 Code with
made-up projects to photograph its screens
([its method](../../design/analysis/merge-redesign.md#t3-code-a-scratch-instance)), the board
command's approval from the complement trial, and Orkas's settings from the Orkas trial
([Orkas as a third system](orkas-evaluation.md)).
The first two are on their trial checks' lists of good pictures; the Orkas one is among the 71
its check looked at and not on its list of bad ones.

## Not established

- The Paperclip role trial used no model and did not exercise the default Claude Runner route.
  Its issue review stages and interactive harness approvals were read in source.
- No Orkas permission prompt, mode, automation firing, auto-advance or background review was run:
  the Orkas trial had no model, and its automation never fired
  ([Orkas as a third system](orkas-evaluation.md)).
- What Claude Code's auto mode and Codex's `workspace-write` sandbox allow (reads, network,
  secrets), and what Pi does with no approval asked: their code is in none of the checkouts read,
  and the Symphony only passes the flags.
- Which login-session variables reach an agent started by `hc`, the terminal host the Symphony
  runs each agent's terminal in (`hc` not read).
- How long OpenCode keeps an "always" grant T3 Code writes.
- Whether a T3 Code scheduled task that continues a thread resumes the provider session and its
  widened grants; whether T3 Code caps concurrent threads.
- Whether the background review's skill writes in Orkas pass the injection scan.
- Whether trusting the folder ends the board-command prompts in T3 Code (the owner's step, not
  tried), and why 3 non-board commands ran unprompted in Supervised.
- Codex inside T3 Code, and Full access, for board work (not tried).
- The shipped Symphony sign-in service and any way in from beyond the machine (read only).
- Whether a removed Symphony person's open event feed is cut.
- Orkas's sync, which the public source does not hold.
- Where a Symphony check of powers on an agent's own board commands would sit, once handles are
  proved.
- The facts marked (notes): the key store's header, the bridge's refusal of cross-project writes,
  the agent tool marking a to-do done, the global skill roots; only the ones the conclusions lean
  on were rechecked.
