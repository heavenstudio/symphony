# Settings

T3 Code keeps a setting mostly on one device or in one environment (one running T3 Code server and
its data); the Symphony keeps one mostly in a file committed with the project. Eleven purposes,
such as the default model and the theme, have a setting in both and neither reads the other's, so
a merged product would ask for each twice until one place is chosen. The two also give a committed
project file opposite weight: the Symphony's is the only source of the settings that must be
reviewed, T3 Code's `t3.json` a default that any environment's value overrides.

Of T3 Code's 315 declared settings, 89 belong to one device and 92 to one environment (counted from
code, n=3). A click changes one at once, with no review and no record of the old value found (read,
not run). Of the Symphony's 209, counted from code at `b28ecf796` (n=3), 130 sit in the committed
`symphony.toml`. A commit that only changes values lands (is merged into the default branch) on an
automatic check with no reviewer; a key that runs a command or decides what lands keeps its review.
Only 15 settings can also be set elsewhere: in the store of the board (the Symphony's shared list
of tasks), which records every change. T3 Code's settings window has 23 pages with its feature flags
off; the Symphony's one Settings page shows each setting with where its value comes from, 69 on the
build the trial read. Each side counts by its own unit, and some settings twice, so these figures
size each surface and are not like for like.

The Symphony was read at commit `b28ecf796` and checked again at `b67d872b2`, T3 Code at
`ec128fa4f9`. No setting was saved in either system, so every write is read, not run
([how it was measured](#how-it-was-measured)). The document proposes no settings model: its facts
bear on [which client is the base](../../engineering/analysis/merge-client.md#the-choice), which decides
where a settings page lives, and on
[the one-backend choice](../../engineering/analysis/merge-one-backend.md#the-choice), which decides
which program holds a setting.

## Where settings live

A key is one named setting in a file or schema; a leaf path counts each innermost field, so a key
holding three fields is one key and three leaf paths. A setting row on a page is one labelled
line, which may hold more than one control. Every count of settings is the settings trial's
([how it was measured](#how-it-was-measured)), each repeated 3 times with the same result; "read,
not run" marks a behaviour taken from code, not seen happen.

In T3 Code, a provider is an agent program it drives, such as Claude Code or Codex; an instance is
one configured use of one, and its driver the kind of program it runs, one of 10, which adds 3 to
8 fields to the 7 envelope fields every instance has (driver, name, colour, environment, whether
it is on, usage access, configuration). Server settings, provider instances, source-control hosts
and project overrides all sit in one `settings.json` per environment.

| Store | Scope | Keys | How it is changed | Reviewed or recorded |
|---|---|---|---|---|
| `settings.json` in T3 Code's data folder (its base directory, `~/.t3` by default, which T3 Code calls its home); secret values in files beside it | environment | 92 (131 leaf paths) | a settings page; an edit of the file, which the server watches; a settings patch from a client or an agent's tool | no review; no record of earlier values found (read, not run) |
| Browser storage `t3code:client-settings:v1`, or the desktop app's `client-settings.json` | device | 89 (100 leaf paths) | a settings page; on desktop, the file too | no |
| Project overrides, `projectSettingsOverrides.<projectId>` inside `settings.json` | one project, in one environment | 30 | the page with its scope selector set to a project | no |
| `t3.json` at the repository root | project, every clone | 8 | a commit | as the repository reviews commits; its `worktreeLayout` setup commands approved per environment and project, again when their text changes (`t3code/docs/user/multi-repo-projects.md:42`, `:82`) |
| Provider instances, `providerInstances.<id>` in `settings.json` | environment, switchable per project | 7 envelope fields; 51 driver fields over 10 drivers | the Providers page, a form per driver | no |
| Source-control hosts in `settings.json`, secrets beside it | environment | 10 over 4 hosts | the Source control page | no |
| Managed policy: `policy.json`, a macOS profile or the Windows registry | administrator, the whole machine | 5 top fields and 10 limits; 109 lockable paths, counted apart | deployed by the administrator, checked with `t3 policy check`, read at start-up only | outside T3 Code |
| Desktop app settings | one install | 13 (from code, not seen) | the desktop app | no |

The policy's 5 top fields name its version, organisation, support address, settings and limits;
its 10 limits are caps, such as the most permissive permission mode and the clients allowed; a
path it can lock names a setting by key and, in a group, field (`backgroundActivity.profile`).

The Symphony's stores, in the same columns:

| Store | Scope | Keys | How it is changed | Reviewed or recorded |
|---|---|---|---|---|
| `symphony.toml` at the project root | project, every clone | 130 in 24 tables at `b28ecf796`; 7 more at `b67d872b2`, in `[agents.launch.on]`, `[experiments]` and `[dreams]` | a commit; the page's "Make it the project's" button, which commits a stored value; the command line's `just symphony-cli model` | committed; a value change lands on the settings check with no reviewer, a command or a landing rule keeps review |
| `symphony.local.toml` beside the main checkout's project file | one machine, not versioned | 14 | a hand edit; `just symphony-cli model ROLE MODEL --local` | no record; refuses every reviewed key |
| The board's store, a table in the board's PostgreSQL | project, every machine and page that reads the board | 15 | the Settings page; `just tasks settings set`; the board itself, where an experiment (a change tried on half the tasks) keeps its trial's model for a role (`crates/tasks/src/store/experiments.rs:275-279`) | every change kept: before, after, when and who |
| `symphony-github.toml` at the project root | project, read from the default branch | 26 | a commit | committed; shown on the page as reviewed |
| The machine folder (the Symphony's folder for one computer, outside every project): sign-in, sign-in service, notice programs and senders, three token files | one machine, owner only | 26 over 8 files | a hand edit | no |
| Browser storage | one device | 1, an imported theme | the header's Appearance panel | no |

Changing a T3 Code setting is a click: the page sends a settings patch to the server, which writes
`settings.json` and uses the value at once; a hand edit holds too, as the server watches the file,
and a file that does not parse falls back to the defaults
(`t3code/apps/server/src/serverSettings.ts:1507`, `:990`; read, not run). With "All environments"
chosen in the scope selector a change goes to every connected environment; nine server keys go to
each one the session may write whatever the selector says, the text-generation model only where it
has its provider (`t3code/packages/client-runtime/src/state/sharedSettings.ts:7-17`; read, not
run). A device setting stays in the browser profile that set it, down to which items the details
card of a thread (T3 Code's conversation with one agent) shows
(`t3code/apps/web/src/clientPersistenceStorage.ts:5`; seen on the development instance that
pictured T3 Code for [the redesign](../../design/analysis/merge-redesign.md#t3-code-a-scratch-instance),
which had made-up projects and a data folder of its own under the real home folder of the account).

Changing a Symphony setting is a commit, except for the store's preferences. A preference's Keep
button (`apps/symphony-web/src/settings.tsx:408`) writes it to the board's store, where it holds at
once, and its row then shows the store's record and two controls. "Make it the project's" runs the
settings check on the file it would leave and, if it passes, commits the value straight to the
default branch, or, where the project delivers by pull request, on a branch filed as a task;
"Remove" ends the entry, its record kept, so the files' value holds again
(`docs/operations/PROJECT_FILE.md:101-131`). The page never writes the local file.

![The Symphony's work-in-progress limits on its Settings page: each value with its source file and line, the local file over the project file, and a value held in the board's store with Make it the project's, Remove and its record of one change](merge-settings/symphony-settings-limits-light.webp)

![T3 Code's Threads settings scoped to the trial's project Orchard, with the inheritance popover open on Workspace for the environment named Evaluation, listing four tiers: project, environment, t3.json and default](merge-settings/t3-settings-inheritance-dark.webp)

Both read environment variables too (a text search, approximate): T3 Code names 98 `T3CODE_*` in
the non-test source of its server, desktop and shared packages, 61 of them read, and about 150 in
non-test source across the whole repository ([the licence
document](../../operations/analysis/merge-licence-and-marks.md), counting by other scopes the
names a fork would rename, finds 105 in shipped source files and 194 in every tracked file, tests
included); the Symphony 65 `SYMPHONY_*` and `TASKS_*` in non-test code, 21 in its list
(`crates/symphony-env/src/lib.rs:82`).

Paperclip (`7636441c46`) makes the scope of a preference explicit in its database. A person's
workspace layout and time zone follow their account across companies on the instance. Their
choice of primary agent belongs to the combination of person and company
(`paperclip/packages/db/src/schema/user_workspace_preferences.ts:3-15`,
`paperclip/packages/db/src/schema/user_company_preferences.ts:6-15`). In a private loopback
instance, one person changed their time zone and the other retained their original value.
The first-start trial counted 12 sections in Settings, a measure of navigation. The Symphony
and T3 Code setting-key counts on this page measure stored choices.
[Paperclip’s two-browser trial](paperclip-evaluation.md#several-people-on-one-instance)
and [first-start observations](paperclip-evaluation.md#what-running-it-showed).

## What each interface shows

T3 Code's server feature flags (`T3CODE_FEATURE_FLAGS`) are switches that show hidden parts. Its
settings are a window with a sidebar of 23 pages, counted with those flags off; Secrets, a 24th,
appears only with its `secretProviders` flag. By each system's own count, T3 Code's settings
surface is the larger, each side counting by its own unit ([units](#where-settings-live)). The
Symphony's are one page of five sections (integrations and tools, models and limits, the project,
reviewed settings, this device) and 21 entries of its own, before any a plugin adds
(`crates/symphony/src/settings.rs:394-453`; 18 on the build the trial read), each one thing it
describes, such as a launch agent or GitHub, with its settings; a value with no control shows
read-only with its file and line.

The page calls a setting reviewed when the local file refuses it by name, as it runs a command,
decides what lands or sets the terms of the board's experiments, and a preference otherwise
(`docs/operations/PROJECT_FILE.md:75-77`). On the build the trial read, 37 of its 69 settings
were preferences, but only 13 had a control, the store's 14 less the launch default agent's
switch, drawn with none until another default is picked; the rest change in the committed file.
The store keeps 15, among them the switch of Pi, a third agent the board launches where a project
turns it on (`crates/tasks/src/local.rs:121-130`, `crates/tasks/src/launch/defaults.rs:47`), so
14 have a control. `[dreams]`, the counts at which a land files the board's recurring reviews, is
a preference with none, as only the committed file holds it
(`crates/symphony/src/settings.rs:152-161`).

| Measure | T3 Code (n=3 recounts, identical) | The Symphony (n=3 API reads of the build the trial read, identical) |
|---|---|---|
| Pages | 23 with the flags off; Secrets a 24th with its flag | 1, in 5 sections and 18 entries (21 entries at `b67d872b2`) |
| Setting rows | 221; 128 without the 93 key bindings; per page min 0 / median 7 / max 93 | 69: 37 preference, 32 reviewed; per section min 1 / median 14 / max 21 |
| Switches / selects / text inputs / sliders | 73 / 37 / 69 / 2 | 1 / 2 / 10 / 0 |
| Where a value comes from | the scope selector on 15 of the 23 pages; an inheritance popover behind a layers icon on project-scoped server settings | every row badged by its source (default, project, this machine or this board) with its file and line, and badged reviewed where it is |
| Search | a settings search | none |
| Reset | "Restore device defaults" on General | "Remove" on each stored entry |
| A change made elsewhere | pushed to every open client (`settingsUpdated`; read, not run) | shown when the page is opened again: it reads once, and again after each change made on it (`apps/symphony-web/src/settings.tsx:701`; read, not run) |

The T3 Code pictures are of a seeded development instance other trials used at the same time; the
Symphony's are of its live server, read only, leaving out the page's top, which shows home folders.
How either page would look redesigned is [the redesign's](../../design/analysis/merge-redesign.md).

![T3 Code's Threads settings for all projects across all environments: default model, fallback model, permissions and workspace for new threads](merge-settings/t3-settings-threads-dark.webp)

![T3 Code's Keybindings page: a search, an Add keybinding button and a list of commands, each with its keys and a when condition](merge-settings/t3-settings-keybindings-dark.webp)

![The Symphony's reviewed settings shown read-only: what a land does, how saves are committed, the board's commands and the stamps, each badged reviewed with its file and line or default](merge-settings/symphony-settings-reviewed-light.webp)

## The same thing set twice

A plan would start from these 13 rows. In 11 each system has a key of its own for the purpose and
neither reads the other's; of the other two, the Symphony has no model for short text, and the
last but one compares where each keeps a value set on a page.
The four-system graph has 35 links between Symphony and T3 Code touching the settings area.
Of these, 31 cover part of the other feature, two match and two complement each other. The table
compares the actual precedence and storage of the values in the cited files.
[Feature map](merge-feature-map.md#how-it-was-measured). The
composer is the box at the foot of a T3 Code thread where the next message is written; a worktree
is a second checkout of the repository that an agent works in. The Symphony's roles are the
agents its board launches: an orchestrator staffs tasks, an executor does one, a reviewer reviews
it and an assessor judges what it must prove (`crates/tasks/src/launch/defaults.rs:40`).

| Purpose | T3 Code key and scope | The Symphony's key and scope | What differs |
|---|---|---|---|
| Default model for new work | `defaultModelSelection` (environment, project-overridable); `fallbackModelSelection` (environment only, used when the default's provider is out of usage); the composer's picker, per thread | `[agents.launch] model` and `effort`; `[agents.models]`, one model per role (project file, store or local file), except that while an experiment that changes a role's model is open, a trial task's role starts on the trial's model (`docs/workflow/TASKS.md:3786-3792`) | T3 Code has no roles; the Symphony has no model to switch to when a provider's usage runs out (its `[agents.launch] model` is the fallback for a role with no model of its own) |
| A model for short generated text | `textGenerationModelSelection`, `sourceControlWriterModelSelection`, `reviewGuideModelSelection` (environment, project-overridable) | none; the nearest is the assessor's model | T3 Code names a model per small job, such as a thread's title |
| Which agents run | `providerInstances.<id>.enabled`, per environment or per project, over 10 drivers | `[agents.launch.on] codex`, `claude` and `pi`, Pi off unless written on; `[agents.launch] default` (`docs/operations/PROJECT_FILE.md:374-383`) | named instances of 10 drivers against three agents switched per project |
| Worktrees folder | `worktreesDirectory` (environment), for new threads | `[agents] worktrees` (project file), only for the worktrees a land or the regenerator (which rebuilds generated files after a land) makes | a task's worktree goes beside the repository or under `SYMPHONY_WT_DIR`, no project key |
| Theme | `defaultTheme`, `defaultAppearance` (environment); client fonts, contrast, glass and motion; the standard T3 Code theme and 5 built-in themes (the mobile app adds Material You); environment theme files | `[theme]` (6 keys), committed per project for every reader; one device's imported theme | appearance is mostly a device's in T3 Code and the project's in the Symphony |
| Project identity | `t3.json` `iconPath`; an icon set in Settings, Projects | `[project] name` and `id`; `[theme] icon` | only the icon overlaps |
| Default branch and merging | `pullRequestMergeMethod`, `newWorktreesStartFromOrigin` (environment, project-overridable) | `[project] default_branch`; `[land]`, 10 keys, reviewed | T3 Code's choose how its pull-request tool merges; the Symphony's decide what lands |
| Scripts on events | `defaultProjectScripts`, `projectScriptOverrides`; `t3.json` `scripts` with `runOnWorktreeCreate`, `runOnSettle` | `[board] on_review`, `on_land`, reviewed | saving a T3 Code project script needs the orchestration permission scope; a Symphony command lands only by review |
| GitHub | `sourceControlHosts.github`: hosts, tokens, sign-ins (environment) | `symphony-github.toml`, 26 keys, read from the default branch | a machine's connection against a committed, reviewed file |
| Notifications | `notificationMode`, `inAppNotificationsEnabled`, per device | the machine's notice programs and senders; each person's ways and addresses, on the People page | a device and a medium against a person and a kind of event; [notices](merge-notices.md) |
| Remote access | `requireConnectDeviceApproval`, `guestSharingEnabled`; the desktop's exposure settings | `sign-in.toml`, `sign-in-service.toml` in the machine folder | [remote access](merge-access-and-identity.md); the desktop's own, [the desktop app](merge-desktop.md) |
| Where a value set on a page is kept | one `settings.json` per environment, rewritten whole, no history found | one row per key in the board's store, each change kept | a merged backend keeps one; [the store](../../operations/analysis/merge-store.md) |
| The server's port | `T3CODE_PORT` | `SYMPHONY_PORT` | both environment variables |

**Two that look alike and are not.** The permission mode, how freely an agent may act before it
asks, is a setting in T3 Code alone: `defaultRuntimeMode`, `full-access` unless changed
(`t3code/packages/contracts/src/providerPolicy.ts:32`), overridable per project, chosen again per
thread in the composer and capped by a policy's `maxRuntimeMode`; a thread started from T3 Code's
command line starts at the project's default (`t3code/apps/server/src/cli/thread.ts:273-276`;
seen on [the redesign's development instance](../../design/analysis/merge-redesign.md#t3-code-a-scratch-instance),
whose data folder, not the account's home folder, was scratch).
The Symphony has no such setting: it starts Claude Code with `--permission-mode auto`, Codex in
its `workspace-write` sandbox with network access, and Pi with `--approve`, which trusts the
project's own files for that run, fixed in code (`crates/tasks/src/launch/mod.rs:96`, `:853-860`,
`:874-881`, `:902`; read, not run). So a merge decides once
whether the board's launches take T3 Code's setting; what a board turn met in Supervised mode, and
that the other modes were not tried, is [agent sessions](merge-agent-sessions.md). Under T3 Code's
mode the allow rules `symphony init` writes into a project, which let named commands run and ask
for the rest, are no longer the only gate, and under full access nothing asks (read, not run;
[what a merge must carry over](../../operations/analysis/merge-migration.md)). And `[limits]`
against T3 Code's usage-limit settings (`usageLimitSources`, `snoozeLimitedThreads`,
`autoResumeLimitedThreads`) share a word, not a meaning: the Symphony's say how much work runs at
once, T3 Code's react to a provider's usage cap.

**The order of the tiers differs.** A tier is one place a value can come from, each overriding the
one before. The Symphony reads the default, then the committed project file, then the board's
store, then the local file, and the keys that run a command or decide what lands come only from
the committed file (`docs/operations/PROJECT_FILE.md:217-222`, `:244-247`). T3 Code reads the
default, then `t3.json`, then the environment, then the project's override, and a project's
override is written into the environment's `settings.json`, never into the repository. `t3.json`
takes part in that order for two settings only, `defaultThreadEnvMode` and `worktreeSubmodules`
(`t3code/packages/contracts/src/t3ProjectFile.ts:159`), and any environment value beats it
(`t3code/packages/shared/src/projectSettings.ts:100`; read, not run). In both, a machine's value
beats the committed file for a preference. What cannot stand together is the committed file's
rank: in the Symphony it is the only source of the reviewed keys, in T3 Code the weakest default a
machine overrides. One setting set in both, a model say, would be resolved by one order or the
other, never both.

Below, where each sets a model: the Symphony's live settings, pictured on a loaded machine with
every request but reads blocked, beside T3 Code's development build; neither measures the other.

![The Symphony's Models and limits section: the agent a launch starts, its model and its effort, and the orchestrator's and executor's models, each with its source, a file and line or the default](merge-settings/symphony-settings-models-light.webp)

![T3 Code's composer with the model picker open: provider tabs, a list of models and a reasoning effort column, chosen for one new thread](merge-settings/t3-composer-model-picker-dark.webp)

## What each has that the other has no place for

Only T3 Code:

- Key bindings: 93 default rules, 256 at most, each a key, a command and a `when` condition,
  edited on a page and in `keybindings.json`.
- Appearance and type: the standard T3 Code theme and 5 built-in themes (6 in the web and desktop
  picker, 7 in the mobile app, which adds Material You), with create and add, contrast, glass,
  fonts and motion.
- Voice (17 keys: 11 client, 6 server), the built-in browser (14: 12 client, 2 server),
  SnapShots (7, the desktop app's window capture) and devices.
- Provider instances with a form per driver: 10 drivers and 51 fields, 25 of them hidden from the
  form; secrets held as `apiKey` and `serverPassword`.
- Usage settings: `usageLimitSources`, `usageHistoryRetentionDays`, `usagePriceOverrides`,
  `usageModelAliases`, `usageModelFilter`.
- MCP servers (`mcpServers`, extra tool programs an agent can call) and skills (`disabledSkills`):
  server settings with no web Settings control. An agent can set `mcpServers` through T3 Code's
  own MCP tools (`t3code/apps/server/src/mcp/toolkits/environment/handlers.ts:357`);
  `disabledSkills` is set only through `settings.json` or a settings patch.
- Managed policy: 109 lockable paths over 86 top keys, 6 server keys not lockable, 10 limits; it
  loads at start-up only, and an invalid policy stops the server from starting.
- Project overrides (30), `t3.json` (8 keys) and 13 desktop settings, as in the stores above.

![T3 Code's Add provider dialog showing seven drivers a new provider instance can use, Codex, Claude, Grok Build, OpenCode, Antigravity, Muse Code and Pi, with a Show more control below them](merge-settings/t3-settings-providers-add-dark.webp)

Only the Symphony (each table's purpose from `docs/operations/PROJECT_FILE.md`):

- The landing: `[land]` 10 keys, what a land does beside its merge; `[land.upstream]` 2;
  `[[land.generators]]` 4, commands that rebuild generated files; `[verdicts]` 4, how the owner's
  edits of documents are committed.
- Stamps, what a task must prove before it lands: `[stamps]` 4, `[stamps.NAME]` 4.
- A work-in-progress limit and a model per role: `[limits]` 4, `[agents.models]` 4.
- `[[entrypoints]]`, 6 keys each, each serving one folder of documents at one address.
- The board: `[board]` 17; `[board.external_postgresql]` 11 and its connection budget, for a
  hosted board no command reaches yet.
- `[workflow]` 10, a project's own delivery workflow, with two lists: where a task goes when a
  step is removed, and who signs its approvals. `[releases]` 9, read only by the Symphony's own
  release run; `[plugins]` 3, the project's plugins.
- The board's own loop: `[experiments]` 4, whether the board may try a change on half the tasks
  filed and keep the better arm by its figures, and the terms it decides by; `[dreams]` 2, after
  how many closed tasks a land files a dream (a task that reads the tasks closed since the last
  and files what should change) and a refactor review (`docs/operations/PROJECT_FILE.md:647-678`).
- A value set on the page shared through the board with a record of each change; every value
  shown with its file and line; a check of its own, `symphony settings-check`.

## Who may change a setting, and whether it is reviewed

In the Symphony, where a value comes from decides who may change it. A commit that only changes
the values of settings the Symphony already reads lands once `symphony settings-check` passes on
the branch's last commit, the run recorded as its test, with no reviewer
(`docs/workflow/TASKS.md:1783`). The check refuses an unknown table or key, a value of the wrong
type or one its key refuses, and a required value left out; it judges no model name
(`docs/operations/PROJECT_FILE.md:142-149`). A value that runs a command or decides what lands
keeps review, as do the terms the board's experiments are decided by: nine tables, the ninth
`[experiments]`, and eight keys of `[project]` and `[board]`
(`crates/tasks/src/local.rs:55-65`, `:67-80`). The local file and the store refuse those as
protected, and every other key as no setting a local file overrides, but for the 14 the local file
may hold and, in the store alone, `[agents] panes` (`crates/tasks/src/local.rs:121-130`). At
`b28ecf796` the trial counted 65 protected keys in the eight tables then listed, and 52 of the
other kind ([below](#the-symphony-by-group)). So a place no commit records can neither run a
command nor change the landing gate. "Make it the project's" passes the same check, and its
committer refuses any edit but a preference the store would keep
(`crates/symphony/src/commit/settings.rs`). An agent may set a store preference with
`just tasks settings set`, and the store keeps who did.

In T3 Code, who sends a change decides whether it is allowed. A scope, here, is a permission a
client's session holds, given to a paired device or a token by `t3 pair` or
`t3 auth session issue --scope` (`t3code/docs/user/remote-access.md:105`). A settings patch needs
the scopes of what it touches: settings for an ordinary setting; providers for providers, their
instances, usage sources, text generators, secret providers and MCP servers; access for
`requireConnectDeviceApproval` and `enablePreviewTunnel` (guest sharing needs only settings); and
orchestration for a patch that carries project scripts (`requiredScopesForServerSettingsPatch`,
`t3code/packages/contracts/src/settings.ts:2106-2150`; read, not run). An administrator's policy
can lock any of 109 paths or set defaults, and caps the permission mode, the drivers and the
clients (`t3code/docs/user/managed-policy.md`). A change takes effect at once with no review
step, and no record of changes was found in `serverSettings.ts` (read, not run).

Adopting T3 Code's model as it stands would remove three things the Symphony has: the review of
commands and landing rules, the record of each change, and the file and line every value is shown
with. Keeping the Symphony's rule would ask two things of T3 Code's settings: a home for the 15
store preferences that holds at once and keeps a record, and the reviewed keys kept off every
page. What holding the Symphony's standing rules would cost in T3 Code's code is
[rules and budgets](../../engineering/analysis/merge-rules-and-budgets.md); administrators,
permission caps and who may do what are [permissions and pipelines](permissions-and-pipelines.md).

### Instruction history in the checked forks

At `40336d9e` , Cue keeps shipped instruction-update records with before/after text and
per-install apply/keep dispositions. Asking the person is the default; automatic application skips
locally edited text. Upcomputer at `714b9ec5` carries that lifecycle and adds revisioned
global/project instruction history. A revert checks whether the field still contains the change's
new text before restoring its prior text. These are concrete alternatives to losing instruction
history in a merge. They do not add Symphony's reviewed command and landing-policy boundary to
every T3 setting.
[Cue's update service](https://github.com/imlukef/cue/blob/40336d9e4b0e9198117d5ef1359d96e1dd197210/packages/tasks-server/src/instructionUpdates/InstructionUpdatesService.ts#L173-L224)
and
[Upcomputer's guarded revert](https://github.com/krl-gr/upcomputer/blob/714b9ec506f3ac53d30f338c412032fa40906224/packages/tasks-server/src/persistence/TaskPromptSettingsStore.ts#L494-L523)
.

Foredeck binds role/model/runtime choices and prompt hashes to reviewed execution. That is a more
specific unit than a general settings patch; its project source, verify command and author model
remain prerequisites. These added settings lifecycles do not change either measured product's
denominator. The comparison remains about where a value lives, who may change it and whether a
later change invalidates the prior approval, rather than the number of new settings controls. No
added lifecycle was exercised here.

## What a merge must settle

1. One home and one key for each setting set twice ([the table](#the-same-thing-set-twice)).
2. One order of tiers, and the committed file's rank in it ([the tiers](#the-same-thing-set-twice)).
3. Whether a project's settings stay a committed file. The Symphony reads it in Rust
   (`crates/symphony/src/project.rs`), T3 Code its settings in TypeScript; if T3 Code's server is
   the one backend, the project file's keys (130 at `b28ecf796`) need a reader written again
   ([what a merge must carry over](../../operations/analysis/merge-migration.md)), and the
   settings the Symphony's page shows (69 on the build the trial read) join T3 Code's
   ([one backend](../../engineering/analysis/merge-one-backend.md)).
4. Where the reviewed keys live, and that no page may write them
   ([who may change a setting](#who-may-change-a-setting-and-whether-it-is-reviewed)).
5. Whether device settings stay per browser profile, where T3 Code keeps 89 and the Symphony one
   ([where settings live](#where-settings-live)).
6. What happens to managed policy and key bindings, which have no Symphony counterpart
   ([what each has](#what-each-has-that-the-other-has-no-place-for)).
7. How a merged page shows a value's source: on every row with its file and line, or behind an
   inheritance popover ([what each interface shows](#what-each-interface-shows)).

[A Settings page](settings-page.md) specifies the Symphony's page and store: the page shows
everything in force and writes only preferences ([the page](settings-page.md#the-page),
[what a save writes](settings-page.md#what-a-save-writes)), each kept in the board first
([what the board keeps](settings-page.md#what-the-board-keeps),
[who may change what](settings-page.md#who-may-change-what)); T3 Code's one file per environment
does neither. A fork that adds a setting to T3 Code touches its contracts and settings panels,
measured in [keeping up with upstream](../../engineering/analysis/merge-upstream-tracking.md).

## How it was measured

The settings trial, run on 2026-12-01, counted each system's settings from its code and looked at
each one's running settings pages. The trial's own scripts saved no setting in either system: they
opened pages, menus and dialogs and closed them.

The Symphony's code and documents were read at `b28ecf796` and checked again at `b67d872b2`, 100
commits later: every line citation of the repository is numbered at `b67d872b2`, and each statement
about the Symphony holds there. The trials ran against `b28ecf796` or the installed release, as each
says, and their figures were not taken again.

- **T3 Code, counted.** A script imported the settings contracts from T3 Code's TypeScript source
  (`t3code/packages/contracts/src/settings.ts`, not a build) and walked every settings schema,
  reading which provider fields the form hides and which it treats as secret; T3 Code's own
  `t3 policy settings` listed the lockable paths. As a test of the script, a made-up schema of 3
  keys holding 4 fields counted as 3 keys and 4 leaf paths, and a text count over the source gave
  the same 92 server and 89 client keys. The script ran 3 times with byte-identical rows and policy
  output; the environment-variable files are identical once their keys are sorted.
- **T3 Code, seen.** A seeded development instance, with the server feature flags off, shared with
  other trials. It had a data folder of its own (T3 Code's `--base-dir`) under the real home folder
  of the account, so its start-up checks ran the Claude Code and Codex programs installed there,
  signed in; the pictures of its Providers page that show the account's subscription plans are not
  used. Every settings path was opened and pictured at 1440x900, menus and dialogs were
  opened and closed without saving, and each page's controls were recounted 3 more times with no
  picture and no click, by a count of the page's setting rows and controls.
- **The Symphony, counted.** A port of the readers of its own reference test
  (`crates/symphony/tests/project/reference.rs`) read the keys `docs/operations/PROJECT_FILE.md`
  lists and the fields of the structs the code reads, and added the local file's and the store's
  keys from `crates/tasks/src/local.rs`, the GitHub program's file, the machine folder's files,
  the environment variables and the browser storage. Two controls: one row added to the reference
  in memory moved 130 to 131, one field added to a struct moved 4 to 5. Three runs, identical once
  keys are sorted.
- **The Symphony, seen.** The live server, read only: `/symphony/settings` pictured light and dark,
  and `/api/settings` read 3 times. The browser made 0 requests other than reads.

The trial also timed its own counting scripts; that is the scripts' cost, part of it has no raw
timing, and it says nothing about either system.

### T3 Code by group

n=3 runs, every count identical, so min = median = max. "Changed on a page" gives, for the two
large groups, how many keys the settings pages' code names.

| Group | Keys | Leaf paths | Stored in | Changed on a page | Changed in a file | Shared between devices |
|---|---|---|---|---|---|---|
| Server (environment) settings | 92 | 131 | `userdata/settings.json` in T3 Code's data folder (`--base-dir`, `~/.t3` by default); secrets beside it | 71 of 92 named in the settings pages' code | yes, the file is watched | for every device on that environment; 9 keys written to every connected one the session may write |
| Client (device) settings | 89 | 100 | browser storage `t3code:client-settings:v1`, or the desktop's `client-settings.json` | 82 of 89 named in the settings pages' code | desktop only | no |
| Project overrides | 30 | 30 | `settings.json`, `projectSettingsOverrides.<projectId>` | yes, scope set to a project | yes | per environment |
| `t3.json` | 8 | 9, plus 9 script fields | the repository | no | yes | through git |
| Provider instance envelope | 7 | 7 | `settings.json`, `providerInstances.<id>` | yes | yes | per environment |
| Provider fields, per driver | 51 over 10 drivers, 3 to 8 each | 51 | the same | 26 shown, 25 hidden from the form | yes | per environment |
| Source-control hosts | 10 over 4 hosts | 10 | `settings.json` and secrets | yes | yes | per environment |
| Managed policy document | 5 | 5 | `policy.json`, a macOS profile or the registry | no | yes | per machine |
| Managed policy limits | 10 | 13 | the same | no | yes | per machine |
| Desktop app settings | 13 | 13 | the desktop's state | desktop only, not seen | | per install |
| **Rows** | **315** | | | | | |

The 30 project overrides repeat server keys. Beside the rows: 109 paths an administrator can lock,
over 86 top keys (6 server keys cannot be locked); 93 default key-binding rules (256 at most);
the standard theme and 5 built-in themes (the counter listed 6, the 5 and the mobile default
`t3-code`; the web and desktop picker shows 6 cards,
`t3code/apps/web/src/components/settings/ThemeSettings.tsx:58`, the mobile app 7 with Material You,
`t3code/apps/mobile/src/lib/mobileTheme.ts:25`), with 61 colour roles; 73 browser storage keys;
98 `T3CODE_*` variables in the non-test source of `t3code/apps/server/src`,
`t3code/apps/desktop/src` and `t3code/packages` (61 read, 8 build-time constants, 29 named only).
14 server keys are not named as a word in the web client's source; at least two of them,
`hiddenThreadTags` and `usageModelFilter`, are still read by it through shared state
(`t3code/apps/web/src/state/threads.ts:48`, `t3code/apps/web/src/state/usage.ts:74`).

### The Symphony by group

n=3 runs at `b28ecf796`, identical. At `b67d872b2` the project file holds 7 keys more:
`[agents.launch.on] pi`, which the local file and the store hold as they hold the other switches
(`crates/tasks/src/local.rs:125`, `crates/tasks/src/launch/defaults.rs:47`); `[experiments]`, 4
keys, protected as the ninth table of `PROTECTED` (`crates/tasks/src/local.rs:55-65`); and
`[dreams]`, 2 keys, which neither place holds (`docs/operations/PROJECT_FILE.md:647-678`). At that
commit the local file holds 14 keys and the store 15.

| Group | Keys | Stored in | Changed on the page | Changed in a file | Shared between machines |
|---|---|---|---|---|---|
| `symphony.toml` | 130 in 24 tables; reference 130 = code 130 | project root, committed | 13 through the store; "Make it the project's" commits one | yes | through git |
| … of which refused off the file | 117: 65 as protected, 52 as no setting a local file overrides | | no, shown read-only (the 65 as reviewed) | yes, the 65 landing by review | |
| `symphony.local.toml` | 13: `[agents] launch` 3, `[agents.launch.on]` 2, `[agents.models]` 4, `[limits]` 4 | beside the main checkout, ignored by git | no | yes | no |
| The board's store | 14: the 13 and `[agents] panes` | the board's PostgreSQL, with a record of each change | yes | no | every machine and page that reads the board |
| `symphony-github.toml` | 26 | project root, read from the default branch | no, shown as reviewed | yes | through git |
| Machine folder files | 26 over 8 files: `sign-in.toml` 2, `sign-in-service.toml` 7, `notices/programs.toml` 3, `email.toml` 3, `whatsapp.toml` 8, three token files | the machine folder, owner only | no | yes | no |
| **Rows** | **209** | | | | |

The machine-file counts above are the inventory at the measured commit. The optional
OIDC/Auth0 and native-client keys are specified in
[NATIVE_SIGN_IN](../../operations/NATIVE_SIGN_IN.md#operator-configuration).

Keys per table of `symphony.toml`: `[project]` 6, `[[entrypoints]]` 6, `[plugins]` 3, `[theme]` 6,
`[agents]` 4, `[agents.launch]` 4, `[agents.launch.on]` 2, `[agents.models]` 4, `[verdicts]` 4,
`[land]` 10, `[land.upstream]` 2, `[[land.generators]]` 4, `[board]` 17,
`[board.external_postgresql]` 11, its budget 5 and the budget's classes 2,
`[board.machine_wip.MACHINE]` 2, `[limits]` 4, `[stamps]` 4, `[stamps.NAME]` 4, `[workflow]` 10,
`[[workflow_mappings]]` 2, `[[workflow_authorities]]` 5, `[releases]` 9. The 65 protected keys
are the tables `[plugins]`, `[verdicts]`, `[land]` (with its upstream and generators),
`[releases]`, `[stamps]` (with `[stamps.NAME]`) and the three workflow tables; `[project]`'s
`cargo` and `default_branch`; and six `[board]` keys (`on_review`, `on_land`,
`machine_work_reader`, `postgresql`, `external_postgresql`, `assessments`), counting
`external_postgresql` as one key. Environment variables: 65 `SYMPHONY_*` and `TASKS_*` names in
non-test code, 21 in the `symphony-env` list (`ALL`), 45 read, and 20 named only, by the trial's
own sorting of each name's uses. Browser storage: one setting, the imported theme, beside 14
remembered views and 4 draft families.

### The interface measures

| Measure | T3 Code: 23 pages, flags off (n=3 recounts, identical) | The Symphony: 1 page (n=3 API reads, identical) |
|---|---|---|
| Pages | 23; the old paths `integrations`, `storage` and `beta` redirect to Browser, Maintenance and Labs; `secrets` a 24th page with its flag | 1: 5 sections, 18 entries (21 at `b67d872b2`) |
| Setting rows | 221; 128 without the 93 key bindings; per page min 0 / median 7 / max 93 | 69 (37 preference, 32 reviewed); per section min 1 / median 14 / max 21 |
| Switches | 73; per page min 0 / median 2 / max 14 | 1 |
| Selects | 37; per page min 0 / median 1 / max 9 | 2 |
| Text inputs | 69; per page min 0 / median 1 / max 18 | 10 |
| Sliders | 2 | 0 |
| Scope | selector on 15 pages, absent on 8 | each row badged default, project, this machine or this board, with file and line |

T3 Code's scope selector reads "Applying settings for [All projects or one project] across [All
environments or one]"; it is absent on General, Appearance, Chat, Diffs & pull requests,
SnapShots, About, Sharing & access and Environments.

T3 Code's rows per page (rows / switches / selects / text inputs / sliders), each identical over
the 3 recounts. A row may hold several controls, so a page can show more controls than rows:

| Page | Counts | Page | Counts | Page | Counts |
|---|---|---|---|---|---|
| General | 11 / 7 / 4 / 4 / 0 | Threads | 14 / 6 / 9 / 18 / 0 | Environments | 0 / 0 / 0 / 1 / 0 |
| Appearance | 11 / 2 / 5 / 10 / 2 | Browser | 8 / 4 / 3 / 3 / 0 | Sharing & access | 4 / 2 / 0 / 0 / 0 |
| Chat | 7 / 2 / 5 / 5 / 0 | Devices | 2 / 2 / 0 / 0 / 0 | Maintenance | 8 / 5 / 1 / 1 / 0 |
| Diffs & pull requests | 6 / 3 / 3 / 3 / 0 | Scheduled tasks | 1 / 0 / 0 / 0 / 0 | Diagnostics | 0 / 0 / 0 / 0 / 0 |
| Keybindings | 93 / 0 / 0 / 1 / 0 | Projects | 1 / 0 / 0 / 0 / 0 | Labs | 8 / 7 / 1 / 1 / 0 |
| Voice | 9 / 3 / 2 / 4 / 0 | Source control & issues | 9 / 11 / 2 / 6 / 0 | About | 5 / 0 / 0 / 0 / 0 |
| SnapShots | 1 / 1 / 0 / 0 / 0 | Worktrees | 7 / 4 / 1 / 3 / 0 | Open source licences | 0 / 0 / 0 / 0 / 0 |
| Providers | 15 / 14 / 1 / 9 / 0 | | | Archive | 1 / 0 / 0 / 0 / 0 |

The source-control page was counted half drawn in the first capture (3 switches against 11); the
recount figures are the ones given.

### Conditions and limits

- Each system's counts are of declared settings by its own unit. T3 Code's 315 rows include 30
  project overrides that repeat server keys and 51 per-driver provider fields; the Symphony's 209,
  at `b28ecf796`, count the 13 local-file and 14 store keys again beside the 130 project keys (14,
  15 and 137 at `b67d872b2`: `crates/tasks/src/local.rs:121-130`, and the key rows of
  `docs/operations/PROJECT_FILE.md`). 315 against 209 and 221 against 69 describe the size of each
  surface, not a like-for-like count.
- T3 Code's 221 rows include 93 key-binding rules (128 without them) and were counted on a
  development instance with the server feature flags off; the Secrets page (the `secretProviders`
  flag) exists and was not seen.
- T3 Code's 13 desktop-only settings and its mobile settings were counted from code, not seen. MCP
  servers and skills have no web Settings control but are server settings: an agent can set
  `mcpServers` through T3 Code's MCP tools, and `disabledSkills` is set only through
  `settings.json` or a settings patch (no tool handler names it).
- Whether a T3 Code key is shown in its interface, and both sorts of environment variables, are
  static text searches and approximate; the 98 `T3CODE_*` names cover the non-test source of the
  server, desktop and shared packages only (about 150 non-test names across the whole repository);
  [the licence document](../../operations/analysis/merge-licence-and-marks.md) counts by other
  scopes, 105 in shipped source files and 194 in every tracked file with tests, so the figures do
  not contradict one another.
- The Symphony was counted at `b28ecf796` and seen on the live `release-2026-11-27` build, 15
  commits older, with the same `docs/operations/PROJECT_FILE.md` and `crates/tasks/src/local.rs`;
  there, only 13 settings (14 in the board's store) could be set anywhere but the committed file,
  and the rest were shown read-only. At `b67d872b2` the two lists hold 14 and 15. The local-file
  and store key lists were taken from `crates/tasks/src/local.rs` by hand, not parsed. The page's
  13 stored entries include `[agents] panes`, which the local file cannot hold.
- The T3 Code instance's `settings.json` changed once during the recounts: a project script was
  added, which a recount, opening pages only, does not do. Most likely it came through the
  t3-workspace trial, run on the same instance at the time for
  [threads and chat](merge-threads-and-chat.md#how-it-was-measured), whose log records adding
  that script; but the server's trace does not name the client, and the timing does not rule out
  the last recount. The recounts stayed identical, so the page counts hold.
- The 3 recounts over all 23 pages counted 73, 60 and 55 requests other than reads, without
  recording what or where they were. A probe of 2 pages (General and Threads) recorded every
  request: the only ones other than reads were trace reports to the local server, and nothing
  went beyond it.
- The raw data labels 65 Symphony keys "preference"; that label is not used here: the live page
  counts 37 preference settings by its own class.
- Each of the 35 links counted has a Symphony feature at one end, a T3 Code feature at the
  other and at least one end classified under settings. A feature can appear in several links.
  The map documents the reach of its [independent readings](merge-feature-map.md#how-it-was-measured).

### Pictures

Six pictures are the settings trial's own. Two come from trials
[the redesign](../../design/analysis/merge-redesign.md#how-it-was-measured) owns, which gives
their method: the Symphony's Models and limits section, from the owner's live board on
`release-2026-11-27` taken over an hour while it changed, on a loaded machine behind a guard that
stopped every request other than a read before it reached the server; and T3 Code's composer
model picker, from its development build at `ec128fa4f9` with most threads on the replay agent
(`devReplay`), a free development agent that plays recorded conversations in place of a model,
cropped here to the composer and the panel beside it. No figure of either trial is set against a
figure of the other system.

## Not established

- T3 Code's Secrets page and any flag-gated rows: the flags were off.
- T3 Code's 13 desktop settings and its mobile settings as seen: counted from code only.
- Usage statistics and "Find my projects": never used; usage providers were seen only as an
  empty block.
- Whether a given T3 Code key is shown in its interface: a text search, which misses reads through
  renamed state.
- Both sorts of environment variables: approximate; 20 Symphony names may be read through a
  pattern the trial's sorting misses.
- What requests T3 Code's settings pages make across all 23 pages: only 2 were probed.
- Any write: no setting was saved in either system, so a write, T3 Code's live file watch and the
  Symphony's commit from the page were read, not run.
- Whether an old `symphony.toml` is ever rewritten: looked for by search only, none found.
- The Symphony's browser storage: a static search, not a runtime listing.
- Whether T3 Code keeps any record of past values beyond what `serverSettings.ts` shows.
- How a merged settings page would read or perform: none was built.
- Which settings people actually change, and how often.
