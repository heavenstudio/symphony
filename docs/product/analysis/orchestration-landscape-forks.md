# Open-source orchestration projects: forks of the compared systems

One family in [the survey of open-source orchestration projects](orchestration-landscape.md): 230
projects, 82 of them read in code. Each has its licence, its figures on GitHub, what it does, what
it would add to the four systems already compared (the Symphony, T3 Code, Orkas and Paperclip) and a
verdict, and each project read in code has an account of what its code shows.

Forks of T3 Code (`pingdotgg/t3code`), Paperclip (`paperclipai/paperclip`) and Orkas
(`Orkas-AI/Orkas`) that carry their own changes. The 230 rows include 82 source-read accounts and
148 README-level records: 190 T3 Code forks, 39 Paperclip forks and one Orkas fork. This family
compares additions to each upstream; inherited features remain part of the product but are not
credited as fork inventions. Source was read at the commits and dates stated in each account; no
surveyed software was installed, built or run. Default-branch ancestry was measured separately on
2026-12-03.

**Where the four sit.** T3 Code supplies the session, chat/diff, settings, Electron and harness
foundation that most of these forks extend. Paperclip supplies company membership, governed agents,
issue accounting and deployment; its forks often specialize those existing capabilities. Orkas
supplies named agents, scoped memory and reflection, while its one catalogued fork remains a README
watch. The Symphony is the document/card and reviewed task-delivery comparator, with one machine
server serving projects. No complete typed decision/rule/episode/lesson lifecycle or complete
automatic agent upstream-intake loop is established among the four. A fork's added board, memory or
relay does not by itself establish equivalent depth or one backend covering the proposed fusion.

## Which forks the measurement covers

GitHub reported all forks. The survey listed forks by stars and recent activity and compared default
branches by commit history. The listings overlap. The starred HTML listing requested active,
inactive, network, archived and starred entries. Direct-parent identities were not saved for every
HTML row, so descendants were not enumerated systematically. The study also attempted named branches
absent from the lists. Listed, attempted and readable are separate denominators. A branch with no
common commit has no comparable distance. The code-read column counts published fork entries, a
different sample from the branches measured.

| Upstream and day | Reported forks | Listed / attempted / readable | Shared history and any own commit / ≥1 own non-merge | Recently active | Active with ≥100 own non-merge commits | No shared history | Read in code |
|---|---|---|---|---|---|---|---|
| [T3 Code](https://github.com/pingdotgg/t3code/tree/450925de8a67), 2026-12-03 | 15248 | 2377 / 2,382 / 2,381 | 673 / 673 | 604 since 2026-09-04 | 145 | 9 | 76 |
| [Paperclip](https://github.com/paperclipai/paperclip/tree/741bed66515f), 2026-12-03 | 19835 | 1490 / 1,492 / 1,489 | 294 / 292 | 229 since 2026-09-04 | 27 | 3 | 6 |
| [Orkas](https://github.com/Orkas-AI/Orkas/tree/737fd684ac38), 2026-12-03 | 510 | 137 / 137 / 120 | 2 / 2 | 1 since 2026-09-04 | 1 | 0 | 0 |

## How closely active forks followed upstream

Each upstream has two overlapping groups. The larger-work group has at least 100 fork-only non-merge
commits. Days measure age of the shared commit. Missing commits are upstream hashes unreachable from
the fork. A rebased, squashed or cherry-picked change can survive under a new hash. A recent shared
ancestor does not date a maintainer’s last integration.

| Upstream | Group | Forks | Median shared age (days) | Shared within 7 / 14 / 30 days | Median missing commits | Missing ≤100 / ≤500 / ≤1,000 | Fork-only merge / within 14 days | No fork merge, common commit within 14 days | Filename hints |
|---|---|---|---|---|---|---|---|---|---|
| T3 Code | All active | 604 | 13 | 215 / 317 / 419 | 3,436 | 32 / 95 / 135 | 378 / 239 | 99 | 255 |
| T3 Code | ≥100 own | 145 | 7 | 73 / 93 / 108 | 2,172 | 11 / 32 / 47 | 134 / 99 | 7 | 107 |
| Paperclip | All active | 229 | 54 | 11 / 18 / 60 | 3,850 | 4 / 18 / 27 | 138 / 26 | 6 | 51 |
| Paperclip | ≥100 own | 27 | 54 | 1 / 2 / 8 | 3,850 | 0 / 2 / 2 | 27 / 7 | 0 | 19 |
| Orkas | All active | 1 | 40 | 0 / 0 / 0 | 466 | 0 / 1 / 1 | 1 / 0 | 0 | 0 |
| Orkas | ≥100 own | 1 | 40 | 0 / 0 / 0 | 466 | 0 / 1 / 1 | 1 / 0 | 0 | 0 |

Threshold counts are cumulative. A fork-only merge can join branches within the fork. Rebase and a
recent fork can both leave a recent common commit with no merge. File-name hints count branches with
a changed filename suggesting upstream, fork, sync, patch or related work. The contents require a
separate reading. The survey compared eight fork counts with GitHub’s own ahead and behind figures.

The measurement also included previously named branches. The reading shortlist included earlier rows
and branches without a shared history, including those that could not meet a measurable
ten-own-non-merge threshold. The total history length on an unrelated branch is not a count of
commits added to the upstream. An update procedure in a README is a lead until its instructions or
job are read in source.

## Where the code reading and measured branch differ

The following readings describe a different commit from the branch used to measure distance. The
figures belong to the measured branch. The source links identify the implementation actually
examined.

| Project and source read | Commit read / commit date | Commit measured | Measured branch commit day |
|---|---|---|---|
| [blockcast/paperclip](https://github.com/blockcast/paperclip/tree/868f1cf5) | 868f1cf5 / 2026-12-03T10:04:41Z | [fd9883d3e1f5](https://github.com/blockcast/paperclip/commit/fd9883d3e1f58def0edd4993d7dc00b146e8879a) | 2026-12-02 |
| [CarsonJF/t3code](https://github.com/CarsonJF/t3code/tree/6e03afb9) | 6e03afb9 / 2026-12-03 | [042f69a1d081](https://github.com/CarsonJF/t3code/commit/042f69a1d0814cdbaaea3f812ba98ce8abc506a7) | 2026-12-03 |
| [cxdywhb/t3code](https://github.com/cxdywhb/t3code/tree/100b617d) | 100b617d / 2026-12-03T18:12:33+08:00 | [951977577d3c](https://github.com/cxdywhb/t3code/commit/951977577d3c71caede9f4c6d353468ba66f4120) | 2026-12-03 |
| [emanuele-web04/synara](https://github.com/emanuele-web04/synara/tree/240c0550) | 240c0550 / 2026-11-30T11:13:43+01:00 | [9b8fddcf8a2b](https://github.com/emanuele-web04/synara/commit/9b8fddcf8a2bdfdf37ebd5d33bb9fba9dd994570) | 2026-12-03 |
| [undertone0809/rudder](https://github.com/undertone0809/rudder/tree/6dde216) | 6dde216 / 2026-12-03T06:59:30+08:00 | [f1a43c42dbc9](https://github.com/undertone0809/rudder/commit/f1a43c42dbc937d79202710e8abccc7f9e157c83) | unavailable |
| [Yarden-zamir/t3code](https://github.com/Yarden-zamir/t3code/tree/bb864bce) | bb864bce / 2026-12-03 | [fa6902afb84d](https://github.com/Yarden-zamir/t3code/commit/fa6902afb84d4047506f73a2dc0f3dfece80c736) | 2026-12-03 |

## Which forks serve each need

The comparison considers the checked fork entries in this survey round. It ranks what the code
implements first, then how much work reuse requires, then distance from upstream. An equal rank is a
tie. The number of files changed in upstream code includes modified and deleted files. Each
repository link points to the code reading’s revision.

### 1. a task board for agents

The candidates describe several different kinds of board. Everything was read and nothing run.
Thirteen of 41 candidates were reopened for this need; unopened records retain their checked depth.

brentkelly/t3o goes furthest in the stored-card approach: a separate SQLite migration lineage holds
staged cards, dependencies, worktrees and ordinary T3 thread executors. Its decider gates crossing
from pre-build into build-or-later and ordinary starts on unfinished prerequisites; human-initiated
merge-repair starts are exempt. Board presence is default; unattended planning/build/sign-off/merge
depend on settings, inheritance and bounded system-created flake-card exceptions. This is not
evidence of every automation running by default.

artembatutin/foredeck-t3code supplies a stronger binding between verification and reviewed code: its
Factory requires configured source, verify command and author model, and uses unchanged-head
clean-tree receipts and registered reviewer submissions. christinoleo/t3code composes native durable
workflows into generation-bound build, check, review, repair and merge, but its Factory is off per
project until enabled. cristian0101/nebula adds task/mission dependencies and checks recorded git
deltas against path scopes; that is not an operating-system sandbox.

codeseys-labs/t3factory has comparable native-workflow delivery scope to christinoleo: durable tasks
and attempts feed checks, dual-lens review/disproof, reviewed-head acceptance and merge. Open
blocker/major findings force changes unless explicitly refuted. Inter-task dependency enforcement is
not established, and the workflow pack needs installation and enablement. Its partial label alone
does not justify a lower tier.

Simpler server boards include affil-ai/t3code's per-agent tasks and almeidagabriel01/t3code's
checklist/summary/subtask gate. imlukef/cue and krl-gr/upcomputer connect tasks to workers and
automations; the latter explicitly has no inter-task dependencies or Kanban. Axl47/annex checks
report fields against command events, without binding those checks to a commit. None of these should
inherit the richer dependency or verification claims of the leaders.

audelgado/t3code.per leads the separate-service approach: its dispatcher checks completed
dependencies and an approved runtime mode before starting native T3 threads. It adds another
backend. 1001-ai/1001-code leaves tasks in Linear after client-id setup and sign-in; 0xJean/u3code
needs a deployed hub and provides gates rather than agent execution. The Paperclip forks extend
already-native issues; their new queue, watchdog and synchronization activation remains partial.

13kparkin/t3code uses project files and a separate client, with only five modified/deleted upstream
paths. Its readiness display does not enforce stage order or builder limits. Thread Kanban,
delegated graphs, objectives and flow canvases are narrower again; a displayed dependency is not a
refused transition. Tevin2119/t3code's private engine remains unread.

The Symphony supplies the baseline of persisted briefs, links, roles and cycle-checked dependencies
with independently selected evidence requirements. No candidate here establishes that complete same
delivery contract. Fork modules may be in their own folders, but upstream thread, schema and UI
hooks still require adaptation.

Measured 2026-12-03, brentkelly/t3o has 482 own non-merge commits, 2,108 upstream commits absent
from ancestry and a last shared commit dated 2026-11-26; its whole-fork modified/deleted
upstream-path count is 228. foredeck has 302, 118 and 2026-12-02 respectively, with 529
modified/deleted paths. Shared dates describe common hashes rather than integration dates; these
figures do not prove compatibility.

Among the four compared systems, sym provides the reference for this need.
sym:board-core.task-record; sym:board-core.dependencies. Symphony persists briefs, stages, links,
parent tasks and cycle-checked dependencies, with independent roles and evidence requirements
governing delivery.

| Rank and source | Depth and implementation | What remains missing | Code and placement | Reuse | Upstream files changed (M+D) | Own non-merges / missing commits / shared age in days | Reopened for this need |
|---|---|---|---|---|---|---|---|
| 1. [brentkelly/t3o](https://github.com/brentkelly/t3o/tree/624701c1) | runs by default. Separately migrated SQLite cards retain stages, dependencies, worktrees and thread executors. Dependencies gate build-boundary entry and ordinary starts; human-initiated merge-repair starts are exempt. Automation is configurable. | The Symphony independent-assessment/evidence-stamp contract and several-person board authority; no live stage execution was verified. | apps/server/src/board. both: apps/server/src/board; apps/web/src/board; apps/server/src/mcp/toolkits/board; scripts/t3o-* | with work. Requires adapting fork contracts, persistence and runtime integration. | 228 | 482 / 2108 / 7 | yes |
| 2. [artembatutin/foredeck-t3code](https://github.com/artembatutin/foredeck-t3code/tree/9403ba0e) | runs by default. Work records feed staged Factory deliveries with separate reviewer submission and clean unchanged-head verification receipts. Delivery requires source, verification command and author model. | The complete independently assessed stamp protocol of the Symphony; live delivery remains untested. | apps/server/src/fd/factory/FactoryService.ts. both: src/fd feature folders in server, client and shared packages; exact upstream integration paths are declared in scripts/fd/integration-files.json | with work. Requires adapting fork contracts, persistence and runtime integration. | 529 | 302 / 118 / 1 | yes |
| 2. [christinoleo/t3code](https://github.com/christinoleo/t3code/tree/719eef6e) | behind a documented setting. Opt-in Factory runs retain task generations through builder, checks, independent reviewer, bounded repair and merge, using native durable workflows. | General independent assessment/stamp selection; Factory is disabled until configured per project. | apps/server/src/factory/factoryRun.ts. both: apps/server/src/factory and sourceUpdate, with Workflows, RPC and sidebar integration | with work. Requires adapting fork contracts, persistence and runtime integration. | 208 | 152 / 799 / 3 | yes |
| 2. [codeseys-labs/t3factory](https://github.com/codeseys-labs/t3factory/tree/69c8f210) | partial. Durable task records and attempts feed enabled native workflows with checks, dual-lens review, explicit finding disproof, reviewed-head acceptance and merge. | Inter-task dependency enforcement is not established; workflow pack installation and enablement are required. Orchestrator grants remain instructions. | apps/server/src/factory/FactoryTaskStore.ts; factory/workflows/factory-task.ts; factory/workflows/lib/ledger.ts. both: factory; apps/server/src/factory; apps/web/src/factory; evals/factory-pack | with work. Workflow pack uses native T3 globals; task store, RPCs and Work UI must be integrated. | 23 | 49 / 2399 / 8 | yes |
| 2. [cristian0101/nebula](https://github.com/cristian0101/nebula/tree/e224f6ce) | runs by default. Stored Tasks and mission dependencies launch worktrees; changed paths are checked against write/read/deny rules. | A Symphony-style independently assessed stamp contract; path checks concern git deltas, not all runtime access. | apps/server/src/orchestration/taskOwnership.ts. both: apps/server/src/orchestration task, mission and integration services, packages/shared helpers; core event contracts and projections also change | with work. Requires adapting fork contracts, persistence and runtime integration. | 237 | 141 / 13504 / 104 | yes |
| 3. [almeidagabriel01/t3code](https://github.com/almeidagabriel01/t3code/tree/e768e949) | runs by default. Kanban task automation checks incomplete checklist items, summary and open subtasks before review or done when enabled. | A general dependency/evidence-stamp model; checklist completeness does not establish independently verified execution. | apps/server/src/kanban/definitionOfDone.ts. both: assistants, kanban, decisions, memory, channels and forkUpdates, with device, chat, contracts and orchestration edited in place | with work. Requires adapting fork contracts, persistence and runtime integration. | 1,037 | 1816 / 6168 / 22 | yes |
| 3. [audelgado/t3code.per](https://github.com/audelgado/t3code.per/tree/313778b1) | runs by default. A separate Command Center stores tasks and dispatches only queued tasks whose dependencies are done and runtime mode has been approved. | One integrated backend and the Symphony evidence-stamp model; native T3 servers remain separate. | plugins/command-center/server/dispatcher.ts. in folders of its own: plugins/command-center; upstream server access is through its protocol adapter | with work. Separate plugin owns its database and dispatcher; T3 protocol adapter and deployment must move with it. | 0 | 44 / 10636 / 50 | yes |
| 3. [Axl47/annex](https://github.com/Axl47/annex/tree/b394f173) | runs by default. Work items keep typed revisioned reports; agent review transitions require report fields and command-event check records. | Commit-bound check evidence; exit-code availability and stale results limit verification. | apps/server/src/annex/geas/GeasService.ts. both: apps/server/src/annex, annex and web Annex components; small registration seams remain in upstream files | with work. Requires adapting fork contracts, persistence and runtime integration. | 102 | 63 / 334 / 1 | yes |
| 3. [emanuele-web04/synara](https://github.com/emanuele-web04/synara/tree/240c0550) | runs by default. To-dos and chat Kanban coexist with enabled hub delegated tasks, dependencies, attempts and evidence. | An independently assessed general board completion contract; role labels do not enforce access control. | apps/server/src/todo, apps/web/src/components/kanban, apps/server/src/projectAgent. both: apps/api, apps/analytics, apps/profiles, packages/profile-ui, apps/server/src/projectAgent, apps/server/src/agentGateway, apps/server/src/automation, apps/server/src/externalMcp, apps/server/src/pullRequestAutoFix, apps/server/src/todo | with work. Requires adapting fork contracts, persistence and runtime integration. | 503 | 3942 / 15142 / 254 | yes |
| 4. [9thlevelsoftware/legioncode](https://github.com/9thlevelsoftware/legioncode/tree/6678f169) | partial. Rust board launches staged card threads and records task contracts and artifact-bound approvals. | Confirmed replacement-runtime parity and a default selected backend; file contracts are not a sandbox. | rust/crates/legion-server-runtime/src/workflow_board_stage.rs. both: rust; apps/web/src/components/workflow-board; apps/mobile/src/features/workflow-board | entangled. Requires the Rust replacement runtime, SQLite lineage and fork wire contracts. | 6,024 | 68 / 3657 / 14 | yes |
| 4. [affil-ai/t3code](https://github.com/affil-ai/t3code/tree/dbfc9da4) | runs by default. Per-agent SQLite task records retain intent, definition of done, state, next actor and event history; coordinators manage worker threads. | A dependency graph and independently assessed delivery evidence. | apps/server/src/firstmate. both: apps/server/src/firstmate; apps/server/src/mcp/toolkits/firstmate; apps/web/src/components/firstmate; apps/web/src/components/agents; apps/web/src/components/work | with work. Requires adapting fork contracts, persistence and runtime integration. | 185 | 414 / 6848 / 29 | yes |
| 4. [charliefq/random-base3router](https://github.com/charliefq/random-base3router/tree/470beb1d) | behind a documented setting. Governed threads retain revisioned task contracts, human review and task-tree brakes; ordinary chat remains ungoverned. | A general board dependency lifecycle; controller setup is manual and enforcement covers governed threads only. | packages/contracts/src/taskContract.ts. both: policy, controller, actionGate and routerEvaluation folders, with event sink and execution services edited in place | with work. Requires adapting fork contracts, persistence and runtime integration. | 345 | 404 / 11639 / 62 | yes |
| 4. [declancowen/elysia](https://github.com/declancowen/elysia/tree/43a0d61d) | runs by default. Stored task statuses and assignment start the selected persistent agent. | A deep dependency model and independently assessed completion evidence. | apps/server/src/tasks/TaskService.ts. both: tasks, pages, Elysia provider and agent modules, with chat, runtime policy, contracts and migrations edited in place | with work. Provisional from the checked account; need-specific code dependencies were not reopened. | 6,154 | 199 / 581 / 2 | no |
| 4. [imlukef/cue](https://github.com/imlukef/cue/tree/40336d9e) | runs by default. Task feature packages expose worker-task lists, planner and automations within the T3 server. | The Symphony dependency and independently assessed evidence-stamp contract; task-list UI alone does not establish those gates. | packages/tasks-web/src/ui/TasksPanel.tsx. both: packages/tasks-* and product feature modules, with named hooks in upstream server and client | with work. Requires adapting fork contracts, persistence and runtime integration. | 1,487 | 35 / 2108 / 7 | yes |
| 4. [krl-gr/upcomputer](https://github.com/krl-gr/upcomputer/tree/714b9ec5) | runs by default. SQLite tasks keep free-text statuses, tags, audience and rank; trigger-driven workers and a planner display task runs. | Dependencies between tasks and a Kanban; grouped worker tables are not a dependency board. | packages/tasks-contracts, packages/tasks-server, packages/tasks-web. both: packages/tasks-contracts, packages/tasks-server, packages/tasks-web, packages/computer-use-*, apps/web/src/product and product-surface folders in apps/web/src, apps/server/src/linkedProjects; hooks and changes in 1,242 upstream files | with work. Provisional from the checked account; need-specific code dependencies were not reopened. | 1,329 | 1842 / 3633 / 14 | no |
| 4. [RobertScholey98/Satellite_T3](https://github.com/RobertScholey98/Satellite_T3/tree/429f64d0) | behind a documented setting. Factory assignment records coordinate manager, lead and worker roles. | Default automatic pickup; manager/pickup must be enabled and no independent stamp-selection model is established. | apps/server/src/factory. both: apps/server/src/factory, web Factory components and factory config; shared contracts and registration files also change | with work. Provisional from the checked account; need-specific code dependencies were not reopened. | 379 | 346 / 8399 / 38 | no |
| 5. [13kparkin/t3code](https://github.com/13kparkin/t3code/tree/7c347587) | partial. Project files hold tickets with stages and dependencies; the client validates records and computes readiness. | Enforced transition order, role permissions and builder caps; orchestration depends on external skills. | apps/board/src/domain/ticket.ts. in folders of its own: apps/board; standards | with work. Provisional from the checked account; need-specific code dependencies were not reopened. | 5 | 750 / 1158 / 4 | no |
| 5. [barrycarrjr/paperclip](https://github.com/barrycarrjr/paperclip/tree/1826713fac82915ea83cede9f555eabebd2ca99c) | partial. Additional intake queues use conditional claim and completion over Paperclip state. | Established autonomous end-to-end dispatch for the added queues; upstream issue capabilities are inherited. | server/src/services/work-queues.ts. both: memory and queue services, assistant UI and launcher folders; core Paperclip routes, schema and migrations are also changed | with work. Provisional from the checked account; need-specific code dependencies were not reopened. | 720 | 546 / 6491 / 220 | no |
| 5. [blockcast/paperclip](https://github.com/blockcast/paperclip/tree/868f1cf5) | partial. Watchdog wakes and bidirectional Linear status/comment synchronization extend native Paperclip issues. | Confirmed operational activation and a separately demonstrated dependency engine beyond inherited issues. | server/src/services/task-watchdogs.ts; packages/plugins/paperclip-plugin-linear/src/sync.ts. both: vendor/paperclip-adapter-claude-k8s; packages/plugins/paperclip-plugin-linear; packages/plugins/paperclip-plugin-slack; packages/services/designer | with work. Provisional from the checked account; need-specific code dependencies were not reopened. | 1,276 | 6857 / 5688 / 139 | no |
| 5. [boomaboom0818/c6-code](https://github.com/boomaboom0818/c6-code/tree/42b6ee90) | partial. Enabled thread orchestration stores graph steps, dependencies and bounded attempts; the coordinator reports verification and calls dispatch. | Server-run acceptance verification and autonomous graph advancement. | packages/contracts/src/orchestrationTaskPlan.ts. both: apps/server/src/orchestration/routing; contracts/shared/client graph files beside upstream files | with work. Provisional from the checked account; need-specific code dependencies were not reopened. | 290 | 16 / 100 / 1 | no |
| 5. [drKreshel/t3code](https://github.com/drKreshel/t3code/tree/871ef8c7) | runs by default. Fork storage holds boards, tickets and subtickets linked to native chats. | Enforced requires links, agent-starting columns, task assignees and shared-user authority. | apps/server/src/fork. both: apps/server/src/fork, provider fork files and board/pending components, with thin upstream hooks | with work. Provisional from the checked account; need-specific code dependencies were not reopened. | 240 | 197 / 615 / 2 | no |
| 5. [jayleaton/ada](https://github.com/jayleaton/ada/tree/08273f91) | runs by default. Child-chat task records retain owner acceptance bound to a task revision. | A general dependency board beyond child-thread task states. | apps/server/src/threadTask/ThreadTaskService.ts. both: apps/server/src/threadTask, packages/mcp-gateway, apps/web/src/components/agents and Migrations/fork; shared settings and orchestration files also change | with work. Provisional from the checked account; need-specific code dependencies were not reopened. | 1,993 | 3805 / 2108 / 7 | no |
| 6. [0xJean/u3code](https://github.com/0xJean/u3code/tree/2077d208) | behind a documented setting. Configured hub workflow presets and gate approvals track shared work. | Agent execution; a second deployed hub service and configured authentication are required. | packages/hub-contracts/src/workflow.ts. both: infra/hub, packages/hub-contracts and Cockpit/teamHub folders, with RPC, command palette and branding changes in upstream files | with work. Provisional from the checked account; need-specific code dependencies were not reopened. | 464 | 25 / 1278 / 5 | no |
| 6. [1001-ai/1001-code](https://github.com/1001-ai/1001-code/tree/6cfc2b0d) | behind a documented setting. Configured Linear integration lists and updates tasks held in Linear. | A native dependency and evidence board; client id and sign-in are required. | apps/server/src/board/Board.ts; apps/server/src/board/linearOAuth.ts. both: memory, agentsBoard and question-card modules plus fork scripts; core adapters, RPC and settings seams also change | with work. Provisional from the checked account; need-specific code dependencies were not reopened. | 247 | 164 / 2897 / 10 | no |
| 6. [awtprod/t3-code](https://github.com/awtprod/t3-code/tree/03358f2) | partial. Configured Spaces retain work items within the Command Center. | Established dependency-board depth and general agent delivery; private configuration is required. | apps/server/src/command-center/Service.ts. both: apps/server/src/command-center, packages/command-center-core and fork migrations; shared provider and orchestration files also change | with work. Provisional from the checked account; need-specific code dependencies were not reopened. | 845 | 638 / 8056 / 35 | no |
| 6. [CarsonJF/t3code](https://github.com/CarsonJF/t3code/tree/6e03afb9) | partial. Per-Tot objectives retain attempts and derive status from their native threads. | Task dependencies and a general agent task board. | apps/server/src/tots/TotWorkService.ts. both: apps/server/src/tots, needsYou and companions; shared orchestration-v2, contracts and migration files also change | with work. Provisional from the checked account; need-specific code dependencies were not reopened. | 377 | 207 / 96 / 1 | no |
| 6. [current/matter](https://github.com/current/matter/tree/d054372d) | partial. Personal JSON task records link native threads and launch them by user action. | Dependencies and automatic completion or a governed evidence lifecycle. | apps/server/src/matter/tasks. both: matter; apps/server/src/matter; apps/server/src/bots; apps/web/src/components/matterDesign | with work. Provisional from the checked account; need-specific code dependencies were not reopened. | 603 | 473 / 800 / 3 | no |
| 6. [filipgutica/t3code](https://github.com/filipgutica/t3code/tree/596b47e6) | runs by default. Workbench tickets reference native projects/threads and inject only changed ticket context into turns. | Task dependencies, assignees and independently governed execution. | apps/server/src/workbench/TicketContextService.ts. both: packages/workbench and apps/server/src/workbench, with RPC and web/desktop integration | with work. Provisional from the checked account; need-specific code dependencies were not reopened. | 158 | 694 / 3775 / 14 | no |
| 6. [sollaholla/sollacode](https://github.com/sollaholla/sollacode/tree/30acae57) | partial. Per-agent workspace records keep scheduled tasks, approval states and runs. | Dependencies, cross-agent assignment and a general board. | apps/server/src/persistence/Migrations/051_VmAgentWorkspaces.ts; apps/server/src/vm/VmAgentWorkspace.ts. both: apps/server/src/vm; apps/server/src/orchestrator; apps/server/src/provider/mcpBridge; apps/web/src/components/agents | with work. Provisional from the checked account; need-specific code dependencies were not reopened. | 1,359 | 952 / 14041 / 127 | no |
| 7. [breakthebeta/t3codefold](https://github.com/breakthebeta/t3codefold/tree/95230609) | partial. Opt-in Factory board shows agent trees, cards, wakes and jobs after model selection and explicit start. | An independent task/issue entity rather than a view over factory activity. | apps/server/src/factory/Factory.ts. both: apps/server/src/factory and client-runtime fleet/herdr modules; shared contracts and orchestration seams also change | with work. Provisional from the checked account; need-specific code dependencies were not reopened. | 494 | 2507 / 3122 / 11 | no |
| 7. [camie-ace/kamicode](https://github.com/camie-ace/kamicode/tree/e62118a0) | partial. User-started workflow lanes display cards and dependent thread runs. | Independent task records and a general board lifecycle. | packages/contracts/src/kamiWorkflow.ts; apps/web/src/workflowProjection.ts. both: apps/collab-server, apps/server/src/sharedProjects and provider-waterfall code; shared orchestration, settings and contract files also change | with work. Provisional from the checked account; need-specific code dependencies were not reopened. | 486 | 173 / 3950 / 15 | no |
| 7. [collissimo/t3code](https://github.com/collissimo/t3code/tree/1ea1d57f) | partial. A delegated-agent and step graph displays task progress. | An independent task board, assignment and dependency lifecycle. | packages/client-runtime/src/state/taskGraph.ts; apps/web/src/components/chat/ThreadTaskGraph.tsx. both: apps/server/src/sim, SIM MCP tools and fork scripts; adapters, settings and orchestration seams also change | with work. Provisional from the checked account; need-specific code dependencies were not reopened. | 144 | 117 / 9 / 0 | no |
| 7. [cxdywhb/t3code](https://github.com/cxdywhb/t3code/tree/100b617d) | partial. Configured tracker diagnosis and repair pipelines retain stage records. | A general dependency board; connectors, rules or presets are required. | packages/contracts/src/issueAutomation.ts; apps/web/src/components/issueAutomation/IssueAutomationPage.tsx. both: apps/server/src/prReview, issueAutomation and provider resource helpers; adapters, runtime policy and migrations also change | with work. Provisional from the checked account; need-specific code dependencies were not reopened. | 473 | 104 / 125 / 1 | no |
| 7. [nidao003/lunacode](https://github.com/nidao003/lunacode/tree/810711ee) | partial. Optional Flow studio draws dependencies and run state for workflow definitions. | An independent task/board entity outside the flow. | apps/web/src/lunacode/workflows/LunaFlowCanvas.tsx. both: apps/server/src/workflows/flow, flow MCP tools, web workflow UI and services/lunacode-connect; shared contracts also change | with work. Provisional from the checked account; need-specific code dependencies were not reopened. | 334 | 23 / 1476 / 5 | no |
| 7. [Nurozen/lecturn](https://github.com/Nurozen/lecturn/tree/ddbd34a8) | partial. Configured Stave saga/stage workspace board shows inferred and manual status. | An enforced task dependency engine; Stave setup is required. | apps/server/src/stave/SagaWorkbenchService.ts. both: apps/server/src/squire; apps/server/src/stave; apps/server/src/threadDecisions; apps/server/src/contextual | with work. Provisional from the checked account; need-specific code dependencies were not reopened. | 5,146 | 607 / 7305 / 32 | no |
| 8. [19wburnett/t4](https://github.com/19wburnett/t4/tree/1d1b28fe) | partial. Markdown collections expose stage-field columns over free records. | Task assignees, dependency semantics and an enforced task lifecycle. | apps/server/src/companyBrain/brainFile.ts. both: apps/server/src/companyBrain, companyChannels, connectors, packages/provider-agent-bridge, apps/web/src/components/companyHub; central RPC, auth and orchestration files also change | with work. Provisional from the checked account; need-specific code dependencies were not reopened. | 336 | 36 / 7529 / 33 | no |
| 8. [amartuvshins0404/t3code](https://github.com/amartuvshins0404/t3code/tree/828eae91) | partial. Project views derive working, needs-you and done state from threads. | Independent tasks, assignees and dependency transitions. | apps/server/src/project/projectBoard.ts. both: team, masterAgent and project-board modules, with relay, auth, usage and RPC wiring in upstream files | with work. Provisional from the checked account; need-specific code dependencies were not reopened. | 811 | 194 / 4045 / 16 | no |
| 8. [imetn/t4code](https://github.com/imetn/t4code/tree/8879dc53) | runs by default. Columns display thread states; project todos retain simple work lists. | Todo assignees, task dependencies and an independent agent board. | apps/web/src/components/board; apps/server/src/t4/todo. both: apps/server/src/t4; packages/contracts/src/t4; apps/web/src/components/t4; apps/web/src/components/board | with work. Provisional from the checked account; need-specific code dependencies were not reopened. | 2,965 | 317 / 2483 / 8 | no |
| 8. [scuttletoby/t3code](https://github.com/scuttletoby/t3code/tree/7ddcf887) | partial. Delegated-result views and an external JSON queue contribute progress tracking. | A native independent agent task board. | apps/server/src/fork/delegatedResults; fork-kit/slot-filler/README.md. both: apps/server/src/fork, slots, usage pacing and fork-kit; declared upstream seams remain | with work. Provisional from the checked account; need-specific code dependencies were not reopened. | 147 | 931 / 546 / 2 | no |
| 8. [YmSaki/t3codeJP](https://github.com/YmSaki/t3codeJP/tree/ce3dbb9a) | partial. PM dispatch views and external githive Kanban expose work status. | A native task entity and independent dependency/evidence lifecycle. | apps/server/src/kanban/GithiveKanbanService.ts; apps/web/src/components/pm/PmControlPanel.tsx. both: PM, worklog and MetaProject modules plus shared pure helpers; core RPC, migrations and orchestration files also change | with work. Provisional from the checked account; need-specific code dependencies were not reopened. | 486 | 208 / 3254 / 12 | no |
| 9. [Tevin2119/t3code](https://github.com/Tevin2119/t3code/tree/97eeefa6) | only described. A public board client describes work managed by a separate private engine. | Readable engine storage, execution and permission evidence; delivery defaults off. | apps/web/src/components/delivery. both: apps/server/src/delivery, apps/web/src/components/delivery and sync scripts; core provider and orchestration files also change | with work. Provisional from the checked account; need-specific code dependencies were not reopened. | 450 | 610 / 37 / 1 | no |

### 2. a record of decisions

The 35 records cover human answers, scoped approvals, audit events and decision-like memory.
Everything was read and nothing run. Eleven candidates were reopened for this need.

almeidagabriel01/t3code goes furthest in the general question/answer approach: its decisions table
carries options, recommendation, expiry, answer and delivery state. Stable decision-derived
command/message identities support retried delivery, and a provider-request mirror answers the
original request. This is still a database interaction record, rather than a document-inline git
verdict.

brentkelly/t3o keeps per-card questions, decisions, reasons, flags, deciding actor and time, then
passes decisions into planning. drKreshel/t3code links a question, version-checked answer and later
agent outcome. Its reopen path clears the answer/outcome columns, so it cannot be described as
preserving every prior answer in that row. esveo/t3code validates batched replies under a write lock
before routing them; decision tools default off. incognitojam/styal preserves exact topic/version
answer references in optional reports rather than creating a separate approval ledger.

breakthebeta/t3codefold goes furthest in dedicated action receipts. After enabling Factory,
selecting the Commander model and starting it, receipts bind the chosen card revision and canonical
payload digest. This governs its executor, not every command a harness could run. foredeck binds
reviewed execution and prompt hashes; legioncode binds artifact/spec/plan/task digests with stale
and superseded approval states, behind a built/selected Rust runtime. These are specific approval
boundaries, not interchangeable general decision memory.

awtprod/t3-code chains configured Space audit events and verifies event hashes and chain head.
Nurozen/lecturn stores decision attribution and source-hash/quote-offset provenance, but is disabled
and depends on private paid evaluation. Neither an audit-chain check nor a source quote
independently proves the person authorized a resulting action. ScriptedAlchemy captures typed cited
facts and curates eligible automatic records; this does not establish document-inline, independently
attributed, append-preserved human verdicts. SIM hypotheses, Arena winners and QA verdicts also have
narrower meanings.

File approaches are lighter: 13kparkin/t3code writes decisions.tsv and synara keeps
coordinator-written decisions.md. Their contents must not be presented as independently attributed
human verdicts. Many other candidates retain only workflow markers, chat answers, review comments or
onboarding consent.

The Symphony remains the fullest indexed document-ledger baseline: card context, dated appended
verdicts, git history and a nothing-lost check over owner words. None of the compared additions
establishes that whole combination. Lifting database decision services requires adapting storage,
thread delivery and permission checks; the formats and hash bindings can be reimplemented more
narrowly.

Measured 2026-12-03, almeidagabriel01/t3code has 1,816 own non-merge commits, 6,168 upstream commits
absent from ancestry and a last shared commit dated 2026-11-11; its whole-fork modified/deleted
upstream-path count is 1,037. brentkelly/t3o has 482, 2,108 and 2026-11-26 respectively, with 228
such paths. These are ancestry and change-footprint measurements, not dates of integration or proof
of compatibility.

Among the four compared systems, sym provides the reference for this need.
sym:sym-review-docs.ledger-invariants. Symphony keeps each card at its document context, appends
dated human verdicts and replies, commits history to git and checks that owner words are not lost or
edited.

| Rank and source | Depth and implementation | What remains missing | Code and placement | Reuse | Upstream files changed (M+D) | Own non-merges / missing commits / shared age in days | Reopened for this need |
|---|---|---|---|---|---|---|---|
| 1. [almeidagabriel01/t3code](https://github.com/almeidagabriel01/t3code/tree/e768e949) | runs by default. SQLite decisions retain options, recommendation, expiry, answer and delivery status. Provider requests can be mirrored; settled answers route with stable decision identities. | Git-backed document context and a nothing-lost guarantee for every human verdict. | apps/server/src/decisions/DecisionService.ts. both: assistants, kanban, decisions, memory, channels and forkUpdates, with device, chat, contracts and orchestration edited in place | with work. Requires adapting fork contracts, persistence and runtime integration. | 1,037 | 1816 / 6168 / 22 | yes |
| 2. [breakthebeta/t3codefold](https://github.com/breakthebeta/t3codefold/tree/95230609) | behind a documented setting. Enabled Factory retains structured cards, answers and dedicated action receipts bound to exact card revision, option and canonical payload digest. | General git/document decision preservation; Factory defaults off and does not universally prevent shell bypass. | apps/server/src/factory/FactoryActions.ts. both: apps/server/src/factory and client-runtime fleet/herdr modules; shared contracts and orchestration seams also change | with work. Requires adapting fork contracts, persistence and runtime integration. | 494 | 2507 / 3122 / 11 | yes |
| 2. [brentkelly/t3o](https://github.com/brentkelly/t3o/tree/624701c1) | runs by default. Per-card SQLite decisions retain question, decision, reason, flag, deciding actor and timestamp; planning carries the recorded choices forward. | Document-inline git verdicts and a general nothing-lost owner-word guarantee. | apps/server/src/board/migrations/053_BoardCardDecisions.ts. both: apps/server/src/board; apps/web/src/board; apps/server/src/mcp/toolkits/board; scripts/t3o-* | with work. Requires adapting fork contracts, persistence and runtime integration. | 228 | 482 / 2108 / 7 | yes |
| 3. [9thlevelsoftware/legioncode](https://github.com/9thlevelsoftware/legioncode/tree/6678f169) | partial. Rust board approval rows retain artifact/spec/plan/task digests, revision, approver and valid/stale/superseded states. | A general document decision ledger; runtime build/selection and parity remain unconfirmed. | rust/crates/legion-persistence/src/sqlite/schema_workflow_board.rs. both: rust; apps/web/src/components/workflow-board; apps/mobile/src/features/workflow-board | entangled. Approval rows depend on the replacement Rust runtime, SQLite migration lineage and card lifecycle. | 6,024 | 68 / 3657 / 14 | yes |
| 3. [artembatutin/foredeck-t3code](https://github.com/artembatutin/foredeck-t3code/tree/9403ba0e) | partial. Factory approval records bind reviewed execution and prompt hashes to receipt versions, limits and repository identity. | A general document decision ledger beyond delivery approval. | apps/server/src/fd/factory/FactoryRecord.ts; apps/server/src/fd/factory/reviewedExecution.ts. both: src/fd feature folders in server, client and shared packages; exact upstream integration paths are declared in scripts/fd/integration-files.json | with work. Requires adapting fork contracts, persistence and runtime integration. | 529 | 302 / 118 / 1 | yes |
| 3. [awtprod/t3-code](https://github.com/awtprod/t3-code/tree/03358f2) | behind a documented setting. Configured Command Center audit appends hash-linked actor/action/payload events and verifies previous hashes, event hashes and chain head. | A general document-linked decision lifecycle; consistency checks do not independently authenticate every human verdict. | apps/server/src/command-center/AuditLog.ts. both: apps/server/src/command-center, packages/command-center-core and fork migrations; shared provider and orchestration files also change | with work. Requires adapting fork contracts, persistence and runtime integration. | 845 | 638 / 8056 / 35 | yes |
| 3. [drKreshel/t3code](https://github.com/drKreshel/t3code/tree/871ef8c7) | runs by default. Fork SQLite links question, version-checked human answer and later agent outcome; answers dispatch as queued user turns to owner chats. | Append-only prior-answer preservation; reopening clears the existing answer/outcome fields. | apps/server/src/fork/pending/PendingItemsService.ts. both: apps/server/src/fork, provider fork files and board/pending components, with thin upstream hooks | with work. Requires adapting fork contracts, persistence and runtime integration. | 240 | 197 / 615 / 2 | yes |
| 3. [esveo/t3code](https://github.com/esveo/t3code/tree/4a01d68f) | behind a documented setting. Enabled coordinator decisions preserve context/recommendation and validate batched replies under a write lock before routing them to the coordinator. | Git-backed document context and independent attribution beyond coordinator-maintained records; feature defaults off. | apps/server/src/threadDecisions. both: apps/server/src/threadOrchestration; apps/server/src/threadDecisions; apps/server/src/forkNotes; apps/web/src/components/threadInbox | with work. Requires adapting fork contracts, persistence and runtime integration. | 299 | 1438 / 1101 / 3 | yes |
| 3. [Nurozen/lecturn](https://github.com/Nurozen/lecturn/tree/ddbd34a8) | behind a documented setting. Optional decision records retain attribution, source message hashes/generations, quoted offsets, revisions, lifecycle and evidence availability. | A fully public active ingestion/evaluation path and git-backed owner verdict ledger; evaluation is private and paid. | apps/server/src/threadDecisions. both: apps/server/src/squire; apps/server/src/stave; apps/server/src/threadDecisions; apps/server/src/contextual | entangled. Source-window anchoring, local schemas and a private evaluator must be replaced or integrated. | 5,146 | 607 / 7305 / 32 | yes |
| 4. [codeseys-labs/t3factory](https://github.com/codeseys-labs/t3factory/tree/69c8f210) | partial. Factory workflows keep write-once receipts and findings/rulings. | A general decision memory outside enabled factory workflows. | factory/workflows/lib/records.ts. both: factory; apps/server/src/factory; apps/web/src/factory; evals/factory-pack | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 23 | 49 / 2399 / 8 | no |
| 4. [cristian0101/nebula](https://github.com/cristian0101/nebula/tree/e224f6ce) | partial. Versioned plans, ownership and review/approval states retain task decisions. | A general owner decision ledger in document context. | packages/contracts/src/architectPlan.ts; packages/contracts/src/orchestration.ts. both: apps/server/src/orchestration task, mission and integration services, packages/shared helpers; core event contracts and projections also change | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 237 | 141 / 13504 / 104 | no |
| 4. [dave8284/paperclip](https://github.com/dave8284/paperclip/tree/1a35c9bc) | partial. Capability adoption, refusal and rollback record reason, exact release and expected assignment/configuration state. | General document decisions beyond capability lifecycle records. | server/src/services/agentos-capabilities.ts. both: server/src/services/agentos-workforce.ts; server/src/routes/friday.ts; packages/db/src/schema/agentos_workforce.ts | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 850 | 91 / 3211 / 40 | no |
| 4. [incognitojam/styal](https://github.com/incognitojam/styal/tree/4d8bd8b3) | behind a documented setting. Optional coordinator reports retain topic-versioned human answers; replacement and dismissal apply to exact report references. | General document decision cards and append-preserved verdicts; Labs reports default off. | packages/client-runtime/src/coordinatorReports.ts. both: product report modules and fork migration files, with ChatView, Sidebar and orchestration files edited in place | with work. Requires adapting fork contracts, persistence and runtime integration. | 15,613 | 9703 / 13388 / 97 | yes |
| 4. [jacksondr5/j5code](https://github.com/jacksondr5/j5code/tree/bbfc3dae) | partial. Human answers close exact exchanges; group asks close on their first answer. | A document-linked decision ledger and general verdict history. | apps/server/src/j5/a2a/HumanInboxService.ts. both: apps/server/src/j5 and client j5 folders, plus numbered integration cases in upstream files | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 4,355 | 2498 / 6876 / 30 | no |
| 5. [0xJean/u3code](https://github.com/0xJean/u3code/tree/2077d208) | partial. Configured hub workflows retain role-checked gate approvals. | A general document-linked decision lifecycle beyond workflow gates. | packages/hub-contracts/src/workflow.ts. both: infra/hub, packages/hub-contracts and Cockpit/teamHub folders, with RPC, command palette and branding changes in upstream files | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 464 | 25 / 1278 / 5 | no |
| 5. [averwastaken/t3code](https://github.com/averwastaken/t3code/tree/edc22287) | partial. Bot confirmation audit records bind trusted schedule terms and covered chats. | A general decision ledger beyond bot confirmations. | apps/server/src/peeps/migrations.ts; apps/server/src/peeps/api.ts. both: apps/server/src/peeps, web bot files and peeps tooling; declared hooks remain in upstream files | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 20 | 64 / 346 / 1 | no |
| 5. [cxdywhb/t3code](https://github.com/cxdywhb/t3code/tree/100b617d) | partial. Stored review findings and verdicts retain write-back state. | General owner decision records beyond configured review pipelines. | packages/contracts/src/prReview.ts. both: apps/server/src/prReview, issueAutomation and provider resource helpers; adapters, runtime policy and migrations also change | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 473 | 104 / 125 / 1 | no |
| 5. [koreygambill/weavewing](https://github.com/koreygambill/weavewing/tree/c04e7dd2) | partial. Landed-work QA records person verdicts alongside evidence. | A general git-backed decision ledger beyond QA records. | apps/server/src/evidence/EvidenceService.ts. both: threadWorkspace, waitingItems, evidence, monitoring and threadInsights folders, with orchestrator, client and contracts edited in place | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 1,816 | 2273 / 4273 / 17 | no |
| 5. [RobertScholey98/Satellite_T3](https://github.com/RobertScholey98/Satellite_T3/tree/429f64d0) | partial. Project onboarding answers and assignment protected-path consent persist. | A general decision ledger outside those scoped approvals. | apps/server/src/factory/migrations/FactoryOnboardingResultV1.ts; apps/server/src/factory/migrations/FactoryProtectedPathAsksV1.ts. both: apps/server/src/factory, web Factory components and factory config; shared contracts and registration files also change | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 379 | 346 / 8399 / 38 | no |
| 6. [1001-ai/1001-code](https://github.com/1001-ai/1001-code/tree/6cfc2b0d) | partial. Question answers persist as chat messages; accepted shared memory becomes git changes. | A standalone decision ledger preserving person-attributed verdicts in their document context. | apps/server/src/orchestration-v2/openQuestions.ts; packages/shared/src/questionCards.ts. both: memory, agentsBoard and question-card modules plus fork scripts; core adapters, RPC and settings seams also change | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 247 | 164 / 2897 / 10 | no |
| 6. [13kparkin/t3code](https://github.com/13kparkin/t3code/tree/7c347587) | partial. An orchestrator writes decisions.tsv beside project records. | Independent author attribution and enforced preservation of the person’s exact words. | apps/board/src/orchestrator/brief.md. in folders of its own: apps/board; standards | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 5 | 750 / 1158 / 4 | no |
| 6. [aiif/t3code](https://github.com/aiif/t3code/tree/4b245b2d) | partial. Arena stores a person-selected winner among parallel model candidates. | General decision records beyond Arena candidate selection. | apps/server/src/arena/ArenaService.ts. both: agents, arena and personal-relay modules, with contracts, auth and orchestration edited in place | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 310 | 108 / 3361 / 12 | no |
| 6. [audelgado/t3code.per](https://github.com/audelgado/t3code.per/tree/313778b1) | partial. Decision-kind memory and persisted workflow answers retain choices. | A standalone approval ledger with append-preserved human verdicts. | plugins/command-center/server/memory.ts; plugins/command-center/server/workflows.ts. in folders of its own: plugins/command-center; upstream server access is through its protocol adapter | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 0 | 44 / 10636 / 50 | no |
| 6. [Axl47/annex](https://github.com/Axl47/annex/tree/b394f173) | partial. User answers persist in work-item activity. | Standalone durable decision cards and general approval history. | apps/server/src/annex/geas/geasLogic.ts. both: apps/server/src/annex, annex and web Annex components; small registration seams remain in upstream files | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 102 | 63 / 334 / 1 | no |
| 6. [barrycarrjr/paperclip](https://github.com/barrycarrjr/paperclip/tree/1826713fac82915ea83cede9f555eabebd2ca99c) | partial. Memory validation retains decision/outcome records without treating them as stale active notes. | A general approval ledger beyond retained memory records. | server/src/services/memory-folder-validator.ts. both: memory and queue services, assistant UI and launcher folders; core Paperclip routes, schema and migrations are also changed | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 720 | 546 / 6491 / 220 | no |
| 6. [collissimo/t3code](https://github.com/collissimo/t3code/tree/1ea1d57f) | partial. Default-on SIM records instruction-change hypotheses and independently reported outcomes. | General human approval records; hypothesis outcomes are not human verdicts. | apps/server/src/sim/SimContracts.ts. both: apps/server/src/sim, SIM MCP tools and fork scripts; adapters, settings and orchestration seams also change | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 144 | 117 / 9 / 0 | no |
| 6. [emanuele-web04/synara](https://github.com/emanuele-web04/synara/tree/240c0550) | partial. Each hub keeps a dated decisions.md written by its coordinator. | Person-authored verdict attribution and append-preserved decisions; the coordinator writes the summary. | apps/server/src/projectAgent/projectBotPlaybook.ts. both: apps/api, apps/analytics, apps/profiles, packages/profile-ui, apps/server/src/projectAgent, apps/server/src/agentGateway, apps/server/src/automation, apps/server/src/externalMcp, apps/server/src/pullRequestAutoFix, apps/server/src/todo | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 503 | 3942 / 15142 / 254 | no |
| 6. [failedindustry/failedharness](https://github.com/failedindustry/failedharness/tree/a3be9406) | partial. Review packets retain per-claim evidence and comment history. | A general decision log outside packet review. | packages/contracts/src/reviewPacket.ts. both: apps/server/src/review; apps/server/src/harness; apps/server/src/voiceCall; apps/web/src/components/pullRequest/packet | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 166 | 20 / 1795 / 6 | no |
| 6. [ScriptedAlchemy/t3code](https://github.com/ScriptedAlchemy/t3code/tree/8c8e9dfb) | partial. Eligible capture stores typed cited decision facts and standing verdicts. | Automatic typed fact capture/curation does not establish document-inline, independently attributed, append-preserved human verdicts. | packages/contracts/src/projectKnowledge.ts; apps/server/src/persistence/Migrations/115_ProjectKnowledgeFactVerdict.ts; apps/server/src/project/knowledge/MemoryCuration.ts. both: packages/pstack; apps/server/src/project/knowledge; apps/server/src/modelEvaluations; native/project-memory | with work. Typed fact contracts and curation depend on project SQL history, origin checks, settings and generation services. | 1,022 | 891 / 1121 / 4 | yes |
| 6. [scuttletoby/t3code](https://github.com/scuttletoby/t3code/tree/7ddcf887) | partial. Formatted GitHub issue comments retain owner-question answers. | An immutable app ledger with document context and a nothing-lost check. | docs/fork/owner-questions.md; fork-ci/actions/owner-questions/README.md. both: apps/server/src/fork, slots, usage pacing and fork-kit; declared upstream seams remain | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 147 | 931 / 546 / 2 | no |
| 6. [sollaholla/sollacode](https://github.com/sollaholla/sollacode/tree/30acae57) | partial. Agent workspace records retain task approval, blocker and delegation states. | A general durable decision log. | apps/server/src/vm/VmAgentWorkspace.ts. both: apps/server/src/vm; apps/server/src/orchestrator; apps/server/src/provider/mcpBridge; apps/web/src/components/agents | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 1,359 | 952 / 14041 / 127 | no |
| 7. [ai-escape/t3code](https://github.com/ai-escape/t3code/tree/6804c0b5) | partial. A query gathers prior answered questions and heuristic free-text note labels. | A typed general decision lifecycle with authoritative verdict attribution. | apps/server/src/t4/T4Decisions.ts. both: apps/server/src/t4; apps/server/src/mcp/toolkits/t4; docs/t4 | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 134 | 194 / 2108 / 7 | no |
| 7. [camie-ace/kamicode](https://github.com/camie-ace/kamicode/tree/e62118a0) | partial. Workflow records mark planned, customized and started launch choices. | A standalone person-attributed decision ledger. | packages/contracts/src/kamiWorkflow.ts. both: apps/collab-server, apps/server/src/sharedProjects and provider-waterfall code; shared orchestration, settings and contract files also change | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 486 | 173 / 3950 / 15 | no |
| 7. [filipgutica/t3code](https://github.com/filipgutica/t3code/tree/596b47e6) | partial. Review state keeps the base for edits to an existing nonempty brief and supports acceptance or undo. | A general decision ledger; empty-body edits do not establish a review base. | packages/workbench/src/documentReview.ts. both: packages/workbench and apps/server/src/workbench, with RPC and web/desktop integration | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 158 | 694 / 3775 / 14 | no |
| 7. [Tevin2119/t3code](https://github.com/Tevin2119/t3code/tree/97eeefa6) | partial. Public client forwards approval preview and confirmation data to a private engine. | Readable evidence of engine decision durability and enforcement; delivery defaults off. | apps/server/src/delivery/deploymentOperations.ts. both: apps/server/src/delivery, apps/web/src/components/delivery and sync scripts; core provider and orchestration files also change | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 450 | 610 / 37 / 1 | no |

### 3. a queue of decisions for a person

Everything was read and nothing run. drKreshel/t3code, almeidagabriel01/t3code and jacksondr5/j5code
are tied for the fullest general question-and-answer lifecycle read here. drKreshel keeps separate
pending records, deduplicates subject/title matches, returns ambiguity and links answers to
outcomes. almeidagabriel01 combines explicit decisions with provider-approval mirrors and delivery
state. j5code associates replies with exact exchanges and checks eligibility; everyone-asks close on
the first answer. Their different strengths do not establish one universal winner for this need.

1001-ai/1001-code stores cross-harness Markdown cards and dispositions in messages. pult uses ask
folders with immutable turns plus waiting, snooze and reply state; its default plugin can fail a
home-layout guard. These are reusable formats, but their parsers are only part of a queue: answer
delivery and client state still need host integration.

CarsonJF and weavewing aggregate existing requests and work across machines; the former includes
failed runs, the latter questions, QA and user tasks. swarmcode has bot-scoped inbox rows. esveo
adds a richer coordinator Inbox with recommendations, dependencies and batched answers, but tools
and Inbox default off. A waiting-state projection is different from an independently stored
decision.

Other additions are scoped approvals: goal changes/results in rudder, briefs and instruction updates
elsewhere, or configured action and workflow gates. wardmote's queue is inherited Paperclip; its
distinct change is a time/count autonomy grant for eligible plain confirmations, not all tool
actions. Its WhatsApp path remains experimental. amartuvshins0404 automatically selects recommended
native answers after ten minutes when configuration is null; zero disables it. It should not be
mistaken for additional human review.

Measured on 2026-12-03, drKreshel has 197 own commits excluding merges and lacks 615 upstream
commits, with last shared hash dated 2026-12-01. almeidagabriel01 has 1,816 and 6,168, shared
2026-11-11; j5code has 2,498 and 6,876, shared 2026-11-03. These are shared-hash dates, not dates of
integration, and main-distance is not stable-release freshness. Source modules sit beside upstream
in all three; storage, runtime and client seams require work. No path alone demonstrates
compatibility.

Paperclip's current mixed attention feed remains broader than any new queue established here: it
includes membership, budget and recovery actions. Inherited capabilities are not fork inventions.
Frozen roster coverage excludes unsurveyed candidates and non-default branches. Unopened candidates
keep record-level depths and explicit missing evidence; source execution, deployment, extraction and
security outcomes remain untested.

Among the four compared systems, Paperclip provides the reference for this need.
pc:governance-decisions.attention-feed; pc:governance-decisions.agent-decisions. A mixed Inbox
combines approvals, decisions, questions, joins, recovery, stalled reviews, blockers, failed runs
and budget alerts with inline actions.

| Rank and source | Depth and implementation | What remains missing | Code and placement | Reuse | Upstream files changed (M+D) | Own non-merges / missing commits / shared age in days | Reopened for this need |
|---|---|---|---|---|---|---|---|
| 1. [almeidagabriel01/t3code](https://github.com/almeidagabriel01/t3code/tree/e768e949) | runs by default. SQLite decisions retain options, answers, expiry and delivery state; explicit requests and mirrored provider approvals route answers to their source. | No established full mixed feed covering budget, join requests and recovery actions. | apps/server/src/decisions/DecisionService.ts. both: assistants, kanban, decisions, memory, channels and forkUpdates, with device, chat, contracts and orchestration edited in place | with work. Decision service depends on fork schema, runtime request mirrors and durable answer delivery. | 1,037 | 1816 / 6168 / 22 | yes |
| 1. [drKreshel/t3code](https://github.com/drKreshel/t3code/tree/871ef8c7) | runs by default. Pending items in fork.sqlite retain question, options, answer and outcome; subject/title matching rejects ambiguity, and replies queue turns to the owning chat. | No established current Paperclip breadth of budget, join-request and recovery attention actions. | apps/server/src/fork/mcp/pendingTools.ts; apps/server/src/fork/pending/pendingLogic.ts. both: apps/server/src/fork, provider fork files and board/pending components, with thin upstream hooks | with work. Separate pending modules still require fork database, native chat dispatch, MCP registration and client streams. | 240 | 197 / 615 / 2 | yes |
| 1. [jacksondr5/j5code](https://github.com/jacksondr5/j5code/tree/bbfc3dae) | runs by default. Human Inbox links asks to exact exchanges across servers, checks reply eligibility and closes an everyone-ask on its first answer. | No established complete current Paperclip mixed attention feed; connected people/server setup remains required. | apps/server/src/j5/a2a/HumanInboxService.ts. both: apps/server/src/j5 and client j5 folders, plus numbered integration cases in upstream files | with work. Inbox depends on exchange ledger, participant membership, shared-thread permissions and peer routing. | 4,355 | 2498 / 6876 / 30 | yes |
| 2. [1001-ai/1001-code](https://github.com/1001-ai/1001-code/tree/6cfc2b0d) | runs by default. Cross-harness Markdown question/proposal cards retain answers, dismissal and withdrawal in thread messages, surfaced as a queue. | No established standalone mixed feed of budget, membership and recovery decisions. | packages/shared/src/questionCards.ts. both: memory, agentsBoard and question-card modules plus fork scripts; core adapters, RPC and settings seams also change | with work. Parser is separate; queue integration needs message state, adapters and answer conventions. | 247 | 164 / 2897 / 10 | yes |
| 2. [ashakirzianov/pult](https://github.com/ashakirzianov/pult/tree/e3caddd) | runs by default. Ask folders keep immutable turns and mutable waiting, snooze, settled and reply state, delivering answers to a thread or Star channel. | No established mixed budget, membership and recovery feed; default plugin home-layout guard may prevent initialization. | plugins/pult/src/asks. both: apps/pult; plugins/pult; apps/server/src/plugins | with work. Folder format is separable; ask tools and delivery require plugin and workbench shell services. | 24,901 | 1035 / 581 / 2 | yes |
| 3. [CarsonJF/t3code](https://github.com/CarsonJF/t3code/tree/6e03afb9) | runs by default. NeedsYou collects pending approvals/questions and failed or stopped runs across linked environments, with ordinary response paths and hide/restore. | No established current full mix of budget, join-request and stalled-review actions. | apps/server/src/needsYou/NeedsYou.ts. both: apps/server/src/tots, needsYou and companions; shared orchestration-v2, contracts and migration files also change | with work. Aggregator depends on thread projections, scheduled runs, linked environments and provider response services. | 377 | 207 / 96 / 1 | yes |
| 3. [koreygambill/weavewing](https://github.com/koreygambill/weavewing/tree/c04e7dd2) | runs by default. WaitingItems mirrors question, QA and user-task stores into thread state, supporting waiting-on-you lists across machines. | No established equivalent of budget, join-request and recovery attention actions. | apps/server/src/waitingItems/WaitingItems.ts. both: threadWorkspace, waitingItems, evidence, monitoring and threadInsights folders, with orchestrator, client and contracts edited in place | with work. Mirror depends on workspace/evidence stores, shell snapshots, event streams and orchestrator projection sync. | 1,816 | 2273 / 4273 / 17 | yes |
| 4. [daniloskyrim/swarmcode](https://github.com/daniloskyrim/swarmcode/tree/1d838111) | runs by default. Separate bot inbox rows retain question/approval kind, pending/resolved state, owning thread and runtime-request links. | Bot-scoped items do not establish a complete instance-wide mixed attention feed. | apps/server/src/bots/BotDatabase.ts. both: apps/server/src/agy; apps/server/src/bots; apps/server/src/r3; apps/web/src/components/swarm; scripts/agy | with work. Bot tables and inbox depend on bot identities, request synchronization and native reply delivery. | 283 | 207 / 176 / 1 | yes |
| 5. [esveo/t3code](https://github.com/esveo/t3code/tree/4a01d68f) | behind a documented setting. Opt-in coordinator Inbox retains questions, recommendations, dependencies, snooze and answer routing; batched answers return to its coordinator. | No established instance-wide mixed budget, membership and recovery feed. | apps/web/src/components/threadInbox. both: apps/server/src/threadOrchestration; apps/server/src/threadDecisions; apps/server/src/forkNotes; apps/web/src/components/threadInbox | with work. Separate decision tables still need enabled tools, coordinator routing and Inbox client registration. | 299 | 1438 / 1101 / 3 | yes |
| 6. [amartuvshins0404/t3code](https://github.com/amartuvshins0404/t3code/tree/828eae91) | runs by default. Eligible native questions automatically choose recommended options after a configured wait; null uses ten minutes and zero disables it. | Automatic recommended answers add no independent personal decision queue or full mixed attention feed. | apps/server/src/orchestration-v2/QuestionAutoAnswerWorker.ts. both: team, masterAgent and project-board modules, with relay, auth, usage and RPC wiring in upstream files | with work. Worker depends on due-question projection, settings, PR-lane checks and native auto-answer commands. | 811 | 194 / 4045 / 16 | yes |
| 6. [artembatutin/foredeck-t3code](https://github.com/artembatutin/foredeck-t3code/tree/9403ba0e) | runs by default. Plans, blocked delivery and execution-setting approval. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | apps/server/src/fd/assistant/ownerReview.ts. both: src/fd feature folders in server, client and shared packages; exact upstream integration paths are declared in scripts/fd/integration-files.json | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 529 | 302 / 118 / 1 | no |
| 6. [audelgado/t3code.per](https://github.com/audelgado/t3code.per/tree/313778b1) | runs by default. Agent-requested work waits for mode-setting approval. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | plugins/command-center/server/dispatcher.ts. in folders of its own: plugins/command-center; upstream server access is through its protocol adapter | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 0 | 44 / 10636 / 50 | no |
| 6. [cristian0101/nebula](https://github.com/cristian0101/nebula/tree/e224f6ce) | runs by default. Human plan, gate and ownership approvals. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | apps/server/src/orchestration/ArchitectPlanGeneration.ts. both: apps/server/src/orchestration task, mission and integration services, packages/shared helpers; core event contracts and projections also change | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 237 | 141 / 13504 / 104 | no |
| 6. [d3labs-dev/t3code](https://github.com/d3labs-dev/t3code/tree/11d16763) | runs by default. Bot ask_user and proposal cards extend native pending requests; not a separate decision ledger. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | packages/contracts/src/orchestrationV2.ts. both: apps/server/src/bots and web/mobile bot folders, plus orchestrator, scheduler, projections and contracts edited in place | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 430 | 1167 / 408 / 2 | no |
| 6. [filipgutica/t3code](https://github.com/filipgutica/t3code/tree/596b47e6) | runs by default. Review base tracks edits of an existing nonempty brief; an empty body does not establish a review base. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | packages/workbench/src/documentReview.ts. both: packages/workbench and apps/server/src/workbench, with RPC and web/desktop integration | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 158 | 694 / 3775 / 14 | no |
| 6. [imlukef/cue](https://github.com/imlukef/cue/tree/40336d9e) | runs by default. Per-install instruction updates wait on retain/apply decisions while protecting user edits. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | packages/tasks-server/src/instructionUpdates/InstructionUpdatesService.ts. both: packages/tasks-* and product feature modules, with named hooks in upstream server and client | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 1,487 | 35 / 2108 / 7 | no |
| 6. [opencoredev/akeru-bot](https://github.com/opencoredev/akeru-bot/tree/fa9b8a25) | runs by default. Built-in action approvals bind arguments and expire; connector tools and non-owner principals have separate limitations. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | packages/shared/src/botPermissions.ts. both: apps/server/src/memory, routines, channels, usage and provider/mastra, plus contracts and orchestration files edited in place | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 2,727 | 311 / 13412 / 99 | no |
| 6. [tickernelz/wardmote](https://github.com/tickernelz/wardmote/tree/e120e1c9) | runs by default. Time/count grants over an issue subtree auto-accept eligible plain confirmation cards with a receipt; tool, secret, connection and completion-review cards still wait. | Its queue is inherited Paperclip code; full parity with the current mixed feed and experimental WhatsApp qualification are unconfirmed. | server/src/services/autonomy-windows.ts; packages/db/src/schema/issue_autonomy_windows.ts; server/src/services/issue-thread-interactions.ts. both: folders of its own packages/adapters/omp-local, server/src/services/openwa, apps/local-browser, server/src/services/terminal, ui/public/pixels, doc/upstream-sync; and 5,074 upstream files changed in place | with work. Autonomy grant and consume logic depend on issue ancestry, confirmation policy and transactional interaction resolution. | 7,192 | 1487 / 3832 / 53 | yes |
| 6. [undertone0809/rudder](https://github.com/undertone0809/rudder/tree/6dde216) | runs by default. Goal changes create pending goal_change approvals; result proposals support person acceptance or rejection with feedback. | Goal-specific proposals lack the current Paperclip breadth of cross-domain attention; Codex harness questions may not reach people. | packages/db/src/schema/goals.ts, server/src/services/goals.ts. both: native/ (Rust workspace), desktop/ (Electron) and identity/ (hosted account service) are folders Paperclip lacks; Paperclip's server/, ui/, packages/ and cli/ are reworked in place | with work. Goal services depend on renamed organization schema, approvals, result transitions and agent continuation. | unavailable | unavailable | yes |
| 7. [0xJean/u3code](https://github.com/0xJean/u3code/tree/2077d208) | behind a documented setting. Separate hub and repository policy required; classifier is code, not an observed webhook deployment. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | infra/hub/src/webhooks/github.ts. both: infra/hub, packages/hub-contracts and Cockpit/teamHub folders, with RPC, command palette and branding changes in upstream files | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 464 | 25 / 1278 / 5 | no |
| 7. [awtprod/t3-code](https://github.com/awtprod/t3-code/tree/03358f2) | behind a documented setting. Payload-bound approvals; protected executors may remain unavailable. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | apps/server/src/command-center/RunDispatcher.ts. both: apps/server/src/command-center, packages/command-center-core and fork migrations; shared provider and orchestration files also change | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 845 | 638 / 8056 / 35 | no |
| 7. [breakthebeta/t3codefold](https://github.com/breakthebeta/t3codefold/tree/95230609) | behind a documented setting. Factory is off by default; enable it, select a Commander model and start it separately. Blocking and urgency fields with typed answer outcomes. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | packages/contracts/src/factory.ts. both: apps/server/src/factory and client-runtime fleet/herdr modules; shared contracts and orchestration seams also change | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 494 | 2507 / 3122 / 11 | no |
| 7. [charliefq/random-base3router](https://github.com/charliefq/random-base3router/tree/470beb1d) | behind a documented setting. Governed action approvals and contract decisions; exact activation depends on governed thread creation. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | apps/server/src/actionGate. both: policy, controller, actionGate and routerEvaluation folders, with event sink and execution services edited in place | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 345 | 404 / 11639 / 62 | no |
| 7. [christinoleo/t3code](https://github.com/christinoleo/t3code/tree/719eef6e) | behind a documented setting. Opt-in Factory asks Retry-or-Drop after bounded repair failures; native workflow questions deliver the answer. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | apps/server/src/workflows/WorkflowQuestionWakes.ts. both: apps/server/src/factory and sourceUpdate, with Workflows, RPC and sidebar integration | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 208 | 152 / 799 / 3 | no |
| 7. [codeseys-labs/t3factory](https://github.com/codeseys-labs/t3factory/tree/69c8f210) | behind a documented setting. Needs-you strip over enabled upstream workflow questions. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | apps/web/src/factory/WorkBoard.tsx. both: factory; apps/server/src/factory; apps/web/src/factory; evals/factory-pack | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 23 | 49 / 2399 / 8 | no |
| 7. [cxdywhb/t3code](https://github.com/cxdywhb/t3code/tree/100b617d) | behind a documented setting. Configured repair synchronization and manual review write-back wait for a person. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | apps/web/src/components/issueAutomation/IssueAutomationRepairSyncDialog.tsx; apps/server/src/prReview/PrReviewService.ts. both: apps/server/src/prReview, issueAutomation and provider resource helpers; adapters, runtime policy and migrations also change | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 473 | 104 / 125 / 1 | no |
| 7. [incognitojam/styal](https://github.com/incognitojam/styal/tree/4d8bd8b3) | behind a documented setting. Report questions and project coordinators are disabled by default in Labs. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | packages/client-runtime/src/coordinatorReports.ts. both: product report modules and fork migration files, with ChatView, Sidebar and orchestration files edited in place | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 15,613 | 9703 / 13388 / 97 | no |
| 7. [nidao003/lunacode](https://github.com/nidao003/lunacode/tree/810711ee) | behind a documented setting. Flow gates call upstream workflow questions. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | apps/server/src/workflows/flow/FlowCompiler.ts. both: apps/server/src/workflows/flow, flow MCP tools, web workflow UI and services/lunacode-connect; shared contracts also change | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 334 | 23 / 1476 / 5 | no |
| 7. [Nurozen/lecturn](https://github.com/Nurozen/lecturn/tree/ddbd34a8) | behind a documented setting. Squire permission/proposal cards, not shared human team membership. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | apps/server/src/squire/SquireActions.ts. both: apps/server/src/squire; apps/server/src/stave; apps/server/src/threadDecisions; apps/server/src/contextual | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 5,146 | 607 / 7305 / 32 | no |
| 7. [RobertScholey98/Satellite_T3](https://github.com/RobertScholey98/Satellite_T3/tree/429f64d0) | behind a documented setting. Enabled manager asks for onboarding, protected-path and merge decisions; not a general decision-card system. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | apps/web/src/components/factory/FactoryOnboardingCard.tsx; apps/web/src/components/factory/FactoryProtectedPathAsks.tsx. both: apps/server/src/factory, web Factory components and factory config; shared contracts and registration files also change | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 379 | 346 / 8399 / 38 | no |
| 8. [13kparkin/t3code](https://github.com/13kparkin/t3code/tree/7c347587) | partial. File-backed questions and merge requests; agent records most resolutions. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | apps/board/src/domain/forYou.ts. in folders of its own: apps/board; standards | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 5 | 750 / 1158 / 4 | no |
| 8. [9thlevelsoftware/legioncode](https://github.com/9thlevelsoftware/legioncode/tree/6678f169) | partial. Project decision queue and per-session delegation in the Rust board. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | packages/contracts/src/workflowBoardDecisions.ts. both: rust; apps/web/src/components/workflow-board; apps/mobile/src/features/workflow-board | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 6,024 | 68 / 3657 / 14 | no |
| 8. [ai-escape/t3code](https://github.com/ai-escape/t3code/tree/6804c0b5) | partial. Pending-question API; external queue UI was not examined. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | apps/server/src/t4/T4Http.ts. both: apps/server/src/t4; apps/server/src/mcp/toolkits/t4; docs/t4 | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 134 | 194 / 2108 / 7 | no |
| 8. [ashutoshpw/t2code](https://github.com/ashutoshpw/t2code/tree/97fc00cc) | partial. Document review threads, not a general decision queue. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | apps/server/src/spaces/comments. both: apps/server/src/spaces; apps/web/src/spaces; packages/client-runtime/src/spaces; packages/shared/src/formula | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 6,423 | 294 / 716 / 3 | no |
| 8. [averwastaken/t3code](https://github.com/averwastaken/t3code/tree/edc22287) | partial. Owner confirmation/trust surfaces for bots and schedules; no dedicated general decision queue. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | apps/web/src/components/peeps/activity/ConfirmBot.tsx; apps/web/src/components/peeps/bots/ScheduleTrust.tsx. both: apps/server/src/peeps, web bot files and peeps tooling; declared hooks remain in upstream files | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 20 | 64 / 346 / 1 | no |
| 8. [barrycarrjr/paperclip](https://github.com/barrycarrjr/paperclip/tree/1826713fac82915ea83cede9f555eabebd2ca99c) | partial. Assistant permission cards supplement inherited approvals; backend-wide enforcement was not exhaustively audited. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | ui/src/components/ClippyPermissionCard.tsx. both: memory and queue services, assistant UI and launcher folders; core Paperclip routes, schema and migrations are also changed | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 720 | 546 / 6491 / 220 | no |
| 8. [camie-ace/kamicode](https://github.com/camie-ace/kamicode/tree/e62118a0) | partial. A planned lane set waits for human Start; upstream question queue remains, no new general queue. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | docs/workflows/Workflow.md. both: apps/collab-server, apps/server/src/sharedProjects and provider-waterfall code; shared orchestration, settings and contract files also change | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 486 | 173 / 3950 / 15 | no |
| 8. [cosmtrek/t3code](https://github.com/cosmtrek/t3code/tree/32fbd783) | partial. External chat adapter is not shipped; draft delegation requires one to be configured. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | apps/server/src/fork/inbox/operations.ts; apps/server/src/fork/channels/protocol.ts. both: apps/server/src/fork/{bot,inbox,channels} and small server/client seams, with branding and theme edits in upstream files | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 82 | 116 / 2108 / 7 | no |
| 8. [dascapytal1559/t3code](https://github.com/dascapytal1559/t3code/tree/05b7eda2) | partial. Coordinator can answer worker harness requests through MCP; external orchestrator supplies the governing policy. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | apps/server/src/mcp/toolkits/thread/handlers.ts. both: liveMarkdown and fork components, with usage, orchestration, MCP, contracts and chat files edited in place | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 613 | 458 / 546 / 2 | no |
| 8. [e-kotov/t3code](https://github.com/e-kotov/t3code/tree/52e65fae) | partial. Resolver can stop with a decision artifact or approval issue; review can be skipped; repository/secrets gate the workflow. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | .github/workflows/claude-sync.yml. both: scripts/fork-* manifests and guards, fork-owned tests; upstream source mounts are budgeted per file | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 322 | 1007 / 24 / 1 | no |
| 8. [rohit3a/t3code](https://github.com/rohit3a/t3code/tree/fe97f099) | partial. Bot-creation approval bound to exact design hash; in-thread question, not a separate personal queue. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | apps/server/src/mcp/toolkits/bots/factory.ts. both: apps/server/src/bots; apps/server/src/r3; apps/web/src/components/bots; scripts/r3-* | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 207 | 170 / 461 / 2 | no |
| 9. [adampeterhiggins/t3code](https://github.com/adampeterhiggins/t3code/tree/fd3e5aee) | partial. Client attention inbox aggregates thread waits; answers remain upstream thread/workflow records. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | packages/client-runtime/src/state/attentionInbox.ts; apps/web/src/components/sidebar/SidebarAttentionInbox.tsx. both: fork-maintenance scripts, threadTabs and threadLinkWatch modules; upstream client and orchestration files are also changed | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 1,102 | 561 / 341 / 1 | no |
| 9. [affil-ai/t3code](https://github.com/affil-ai/t3code/tree/dbfc9da4) | partial. Needs-you tasks identify next actor; answers remain coordinator updates. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | packages/client-runtime/src/firstmate/board.ts. both: apps/server/src/firstmate; apps/server/src/mcp/toolkits/firstmate; apps/web/src/components/firstmate; apps/web/src/components/agents; apps/web/src/components/work | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 185 | 414 / 6848 / 29 | no |
| 9. [Axl47/annex](https://github.com/Axl47/annex/tree/b394f173) | partial. Needs-you flags and action/comment responses; not a general durable decision queue. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | apps/server/src/annex/geas/geasLogic.ts. both: apps/server/src/annex, annex and web Annex components; small registration seams remain in upstream files | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 102 | 63 / 334 / 1 | no |
| 9. [brentkelly/t3o](https://github.com/brentkelly/t3o/tree/624701c1) | partial. Waiting cards and input notifications, not one cross-card personal queue. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | apps/web/src/board. both: apps/server/src/board; apps/web/src/board; apps/server/src/mcp/toolkits/board; scripts/t3o-* | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 228 | 482 / 2108 / 7 | no |
| 9. [dave8284/paperclip](https://github.com/dave8284/paperclip/tree/1a35c9bc) | partial. Alternative attention presentation of native decisions and blockers, not a new authority model. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | server/src/services/attention.ts. both: server/src/services/agentos-workforce.ts; server/src/routes/friday.ts; packages/db/src/schema/agentos_workforce.ts | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 850 | 91 / 3211 / 40 | no |
| 9. [DIGIMONDO-GmbH/t3code](https://github.com/DIGIMONDO-GmbH/t3code/tree/fc82c569) | partial. Per-run pause-before and failed/unhanded-off steps wait for the person; not a general decision queue. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | apps/server/src/pipelines/pipelineRunner.ts. both: pipelines, PipelineSchema and host-admission modules, with MCP, sidebar, mobile and issue services edited in place | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 295 | 119 / 1123 / 4 | no |
| 9. [failedindustry/failedharness](https://github.com/failedindustry/failedharness/tree/a3be9406) | partial. Review standing is available; evidence packet content needs an external producer. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | packages/shared/src/reviewQueue.ts. both: apps/server/src/review; apps/server/src/harness; apps/server/src/voiceCall; apps/web/src/components/pullRequest/packet | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 166 | 20 / 1795 / 6 | no |
| 9. [krl-gr/upcomputer](https://github.com/krl-gr/upcomputer/tree/714b9ec5) | partial. A Needs You status that workers end on, listed by grouping tasks by status, and pending instruction updates in Settings and the bell; no decision item of its own. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | packages/tasks-contracts/src/v1/prompts.ts, packages/tasks-server/src/instructionUpdates/. both: packages/tasks-contracts, packages/tasks-server, packages/tasks-web, packages/computer-use-*, apps/web/src/product and product-surface folders in apps/web/src, apps/server/src/linkedProjects; hooks and changes in 1,242 upstream files | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 1,329 | 1842 / 3633 / 14 | no |
| 9. [lastobelus/lastcode](https://github.com/lastobelus/lastcode/tree/74496253) | partial. Event-triggered hiding and family archive confirmation support attention; not a durable design-decision queue. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | apps/server/src/orchestration-v2/LastCodeAnnotationHideTriggers.ts. both: LastCode orchestration and checkpoint modules, with ownership, projections and client contracts integrated into upstream | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 1,191 | 50 / 372 / 2 | no |
| 9. [scuttletoby/t3code](https://github.com/scuttletoby/t3code/tree/7ddcf887) | partial. GitHub-backed owner question inbox. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | apps/web/src/components/fork/ownerQuestions/WaitingOnYouPage.tsx. both: apps/server/src/fork, slots, usage pacing and fork-kit; declared upstream seams remain | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 147 | 931 / 546 / 2 | no |
| 9. [sollaholla/sollacode](https://github.com/sollaholla/sollacode/tree/30acae57) | partial. Per-agent drafts/blockers; no instance-wide decision queue. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | apps/server/src/vm/VmAgentWorkspace.ts. both: apps/server/src/vm; apps/server/src/orchestrator; apps/server/src/provider/mcpBridge; apps/web/src/components/agents | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 1,359 | 952 / 14041 / 127 | no |
| 9. [Tevin2119/t3code](https://github.com/Tevin2119/t3code/tree/97eeefa6) | partial. Delivery-enabled client shows questions/sign-offs; private-engine authority/persistence not read. | No established equivalent of the full mixed attention feed with budget, membership, recovery and stalled-review actions. | apps/web/src/components/delivery/DecisionBar.tsx; apps/web/src/components/delivery/ThreadTaskQuestions.logic.ts. both: apps/server/src/delivery, apps/web/src/components/delivery and sync scripts; core provider and orchestration files also change | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 450 | 610 / 37 / 1 | no |

### 4. navigating documents

Everything was read and nothing run. ashutoshpw/t2code has the broadest added page system: Spaces
combines hierarchical pages, typed databases, comments and comment-to-session dispatch.
spacesEnabled defaults false. Its separate store and service folders make the boundary visible, but
contracts, tools, migrations and client registration still need porting. declancowen/elysia adds
simpler native Pages with folders, project inheritance and revision checks.

Repository readers serve a different purpose. 13kparkin/t3code adds a file tree and format previews
in its separate board client; ashakirzianov/pult adds a workbench reader whose file chips and
frontmatter references navigate through the shell. These and dascapytal1559/t3code share a rank for
ordinary document navigation. The latter goes furthest in a single Markdown editing surface:
outline, links, embeds and reconciliation sit behind explicit host adapters. It is a component to
adapt, not a new project document system. cxdywhb/t3code adds within-file search; e-kotov/t3code
adds passage-to-chat comments; nidao003/lunacode adds repository history.

ryoku-dev/hyakki offers configured library access with visibility checks and bounded keyword reads;
esveo/t3code browses configured Notion pages read-only. filipgutica/t3code reviews ticket briefs,
not an entire documentation tree. audelgado/t3code.per, sollaholla/sollacode and YmSaki/t3codeJP
retain versioned artifacts and share a rank for that narrower capability.

Measured on 2026-12-03, t2code has 294 own commits excluding merges and lacks 716 upstream commits,
with a last shared commit dated 2026-11-30. Elysia has 199 and 581, shared 2026-12-01. The separate
board client has 750 and 1,158, shared 2026-11-29, while pult has 1,035 and 581, shared 2026-12-01.
These dates describe shared hashes, not integration dates. Whole-tree M/D counts include deleted and
non-source files: t2code 6,423, Elysia 6,154, the board client 5 and pult 24,901. They do not
measure this feature's extraction cost. cxdywhb's measured head differs from its source pin.

No fork read here establishes Symphony's combined entrypoint routing, waiting-card traversal and
branch-aware document pages. Upstream T3 Code already has broad file viewers and Markdown link
following, so those inherited features are not credited as fork inventions. The roster contains only
frozen, surveyed default-branch candidates; runtime activation, portability and hosted execution
remain untested.

Among the four compared systems, Symphony provides the reference for this need.
sym:sym-review-docs.document-reader; docs-tree; entrypoints-routes; branch-pages; versions-diffs.
Git entrypoint documents have folder navigation, outlines, stable anchors, waiting-card traversal,
branch comparison and commit history.

| Rank and source | Depth and implementation | What remains missing | Code and placement | Reuse | Upstream files changed (M+D) | Own non-merges / missing commits / shared age in days | Reopened for this need |
|---|---|---|---|---|---|---|---|
| 1. [ashutoshpw/t2code](https://github.com/ashutoshpw/t2code/tree/97fc00cc) | behind a documented setting. Optional Spaces stores hierarchical pages, typed databases and comments in separate SQLite storage, with search and comment-to-thread dispatch. | No established git entrypoint routes, branch-aware document comparison or review-card navigation. | apps/server/src/spaces. both: apps/server/src/spaces; apps/web/src/spaces; packages/client-runtime/src/spaces; packages/shared/src/formula | with work. Separate store and service modules still require contracts, RPC registration, MCP and the page client. | 6,423 | 294 / 716 / 3 | yes |
| 2. [declancowen/elysia](https://github.com/declancowen/elysia/tree/43a0d61d) | runs by default. Pages stores editable documents and folders in SQLite, with project inheritance, revision checks and MCP read/write. | No established branch comparison, git document history or waiting-card traversal. | apps/server/src/pages/PageService.ts. both: tasks, pages, Elysia provider and agent modules, with chat, runtime policy, contracts and migrations edited in place | with work. Page services depend on renamed contracts, project records, SQL migrations and native page UI. | 6,154 | 199 / 581 / 2 | yes |
| 3. [13kparkin/t3code](https://github.com/13kparkin/t3code/tree/7c347587) | runs by default. A separate board client browses project/worktree files and previews Markdown, source, images, PDFs and tables through upstream file access. | No independent review cards, branch-aware document comparison or entrypoint routing. | apps/board/src/files/FilePreview.tsx. in folders of its own: apps/board; standards | with work. Board file components depend on its target model and upstream file RPCs; server is unchanged. | 5 | 750 / 1158 / 4 | yes |
| 3. [ashakirzianov/pult](https://github.com/ashakirzianov/pult/tree/e3caddd) | runs by default. Workbench reader renders Markdown with file chips and frontmatter references, and hands file navigation to its shell. | No established git review-card traversal or branch-aware document comparison. | apps/pult/src/reader/render.ts. both: apps/pult; plugins/pult; apps/server/src/plugins | with work. Reader rendering is separate, but file chips and images require workbench shell adapters. | 24,901 | 1035 / 581 / 2 | yes |
| 3. [dascapytal1559/t3code](https://github.com/dascapytal1559/t3code/tree/05b7eda2) | runs by default. Live Markdown editor adds outline navigation, relative links, image embeds, source-preserving edits and external-change reconciliation through host adapters. | A single-file editor does not add project review-card queues or branch-aware document pages. | apps/web/src/components/files/liveMarkdown. both: liveMarkdown and fork components, with usage, orchestration, MCP, contracts and chat files edited in place | with work. Generic editor hooks are separated; rewrite host file, asset, save and navigation adapters. | 613 | 458 / 546 / 2 | yes |
| 5. [ryoku-dev/hyakki](https://github.com/ryoku-dev/hyakki/tree/ff6cba17) | behind a documented setting. Configured profile/workflow library access lists items and reads text or extracted documents with visibility checks and bounded keyword search. | No established git entrypoint tree, branch comparison or review-card navigation. | apps/server/src/library/LibraryService.ts. both: Yokai/library and picker modules, plus widespread renamed contracts and custom migrations in upstream files | with work. Library service depends on profile access contracts, state-directory storage and document extraction. | 6,543 | 570 / 2303 / 8 | yes |
| 6. [filipgutica/t3code](https://github.com/filipgutica/t3code/tree/596b47e6) | runs by default. Workbench renders ticket briefs and word/block changes against a review base, with Accept or Undo for qualifying existing briefs. | Ticket brief review does not provide project-wide document navigation or branch pages. | apps/web/src/workbench/WorkbenchMarkdownReview.tsx. both: packages/workbench and apps/server/src/workbench, with RPC and web/desktop integration | with work. Workbench package is separate but depends on ticket context, review state and upstream UI integration. | 158 | 694 / 3775 / 14 | yes |
| 7. [audelgado/t3code.per](https://github.com/audelgado/t3code.per/tree/313778b1) | partial. Command Center stores project HTML/Markdown artifacts, version files, metadata, archive state and diffs, exposed through routes and agent tools. | No established document tree, git branch comparison or waiting-card traversal. | plugins/command-center/server/artifacts.ts; plugins/command-center/web/src/Artifacts.tsx. in folders of its own: plugins/command-center; upstream server access is through its protocol adapter | with work. Artifacts are a module in a separate backend; adapt store, routes, tools and host integration. | 0 | 44 / 10636 / 50 | yes |
| 7. [sollaholla/sollacode](https://github.com/sollaholla/sollacode/tree/30acae57) | partial. Thread artifacts publish revisioned bundles with entry paths, file limits and retained versions. | Thread-local artifacts do not provide project document trees, git comparison or review-card traversal. | apps/server/src/artifacts. both: apps/server/src/vm; apps/server/src/orchestrator; apps/server/src/provider/mcpBridge; apps/web/src/components/agents | with work. Artifact service depends on older thread contracts, storage, asset serving and client integration. | 1,359 | 952 / 14041 / 127 | yes |
| 7. [YmSaki/t3codeJP](https://github.com/YmSaki/t3codeJP/tree/ce3dbb9a) | partial. Artifact panel displays HTML/Markdown versions, source and diffs, with checkbox/revision actions and thread association. | No established project document tree, branch pages or waiting-card navigation. | apps/web/src/components/artifact/ArtifactPanel.tsx. both: PM, worklog and MetaProject modules plus shared pure helpers; core RPC, migrations and orchestration files also change | with work. Panel depends on artifact contracts, state atoms, bridge helpers and server persistence. | 486 | 208 / 3254 / 12 | yes |
| 8. [esveo/t3code](https://github.com/esveo/t3code/tree/4a01d68f) | partial. Configured Notion panel reads pages and references, follows breadcrumbs and retains tab history through its Notion integration. | Read-only external pages lack git document review, branch comparison and entrypoint routing. | apps/web/src/components/esveoNotion. both: apps/server/src/threadOrchestration; apps/server/src/threadDecisions; apps/server/src/forkNotes; apps/web/src/components/threadInbox | with work. Notion UI needs configured integration, matching server methods and tab state. | 299 | 1438 / 1101 / 3 | yes |
| 9. [nidao003/lunacode](https://github.com/nidao003/lunacode/tree/810711ee) | partial. Repository-history view pages through commits and file revisions through upstream review APIs. | No added document-review tree, cards or entrypoint routing. | apps/web/src/lunacode/LunaRepositoryHistoryView.tsx. both: apps/server/src/workflows/flow, flow MCP tools, web workflow UI and services/lunacode-connect; shared contracts also change | with work. History client depends on review RPCs, revision queries and Luna navigation helpers. | 334 | 23 / 1476 / 5 | yes |
| 10. [e-kotov/t3code](https://github.com/e-kotov/t3code/tree/52e65fae) | partial. Selection comments from source, Markdown and optional PDF previews quote passages into chat drafts. | Quoting a passage adds no independent document tree, branch document review or card traversal. | apps/web/src/components/files. both: scripts/fork-* manifests and guards, fork-owned tests; upstream source mounts are budgeted per file | with work. Comment components depend on composer drafts, quote mapping and preview integration. | 322 | 1007 / 24 / 1 | yes |
| 11. [cxdywhb/t3code](https://github.com/cxdywhb/t3code/tree/100b617d) | partial. Markdown preview search finds text in chunks and reveals highlighted matches; the record also reports added preview editing. | Within-file search adds no project document relationships, review cards or branch pages. | apps/web/src/components/files/MarkdownPreviewSearch.tsx. both: apps/server/src/prReview, issueAutomation and provider resource helpers; adapters, runtime policy and migrations also change | with work. Search component requires chunk metadata, preview reveal callbacks and shared search UI. | 473 | 104 / 125 / 1 | yes |

### 5. a good chat and thread interface and a good view of the diff

Everything was read and nothing run. This is a source comparison of added chat/thread and diff
features, not a usability result. T3 Code is the fullest baseline: rich streaming threads, native
request controls, review/context links and split/stacked per-turn or repository diffs. Most
candidates inherit that engine; a renamed panel is not a new diff implementation.

13kparkin/t3code and ashakirzianov/pult jointly supply the broadest additional conversation/review
clients. The former keeps a board-client timeline/composer and split/unified diff component in
apps/board, calling upstream thread/review RPCs. Pult puts channel conversations and changes/history
into a VS Code-style workbench. Its SCM history leaves common-ancestor and history-to-chat context
methods undefined, so a full T3 parity claim would be too broad. Separate client folders reduce
source overlap, but neither can be lifted without its contracts and client/runtime dependencies.

esveo/t3code goes furthest in integrated split-thread and commit/range-diff additions. Its named UI
modules reuse upstream diff queries and renderer. adampeterhiggins/t3code integrates tabs, split
focus, context pills and transcript citations through ChatView. affil-ai/t3code embeds a second live
ChatView with its own draft/focus handling. 9thlevelsoftware/legioncode supplies a card worktree
diff with scope labels and digest evidence, but the Rust path must be built/selected and parity is
unrun. Their scope differs from a complete new client.

Conversation coordination is another approach. daniloskyrim/swarmcode shows board posts, members and
mention graphs over ordinary sessions. rohit3a/t3code and Tanaykmr/t3code supply persistent bot or
room conversations. rohit3a/t3code’s bot workspace sends diff and terminal actions to the full
thread view. ScriptedAlchemy/t3code has opt-in peer-conversation waves. Tevin2119/t3code requires
delivery mode for team contribution/critique/synthesis. These extend coordination rather than
replacing the inherited code-review engine.

Other additions are smaller: 3mdistal/t3code adds sidebar filtering and bulk actions;
drenkas/sigma-t3 adds selectable lineage graphs; lastobelus/lastcode extends thread
ownership/archive families. Graphs, workflow receipts, snapshot context, account controls and
wake/send policies do not alone establish a fuller coding conversation. patroza/t3code adds
configured editor/channel clients for existing threads. audelgado/t3code.per uses a separate
controller and opens diffs in T3. The Paperclip candidates add assistant/Slack surfaces without
established coding-diff parity.

All forty accounts/records were read; seventeen candidates were reopened across comparison,
challenge and revision, including every default-running or configured-depth candidate. Unopened rows
keep their frozen recorded depths and provisional integration judgments. No live look,
responsiveness, accessibility or semantic continuity claim was measured. On 2026-12-03, 13kparkin
lacks 1,158 upstream commits with a shared hash dated 2026-11-29; Pult lacks 581/2026-12-01; esveo
lacks 1,101/2026-11-30. Pult's public tree mirrors an external source of truth. Shared hashes are
not integration dates, and older fork pins were not fully checked for current T3 parity. None is
demonstrated to surpass the complete current T3 chat/diff model; the added interfaces are concrete
references for individual needs.

Among the four compared systems, T3 Code provides the reference for this need.
t3:web-chat.virtualized-timeline; t3:web-chat.rich-text-composer; t3:t3-git-changes.diff-viewer;
t3:t3-git-changes.turn-diffs. Rich streaming threads and request/context controls combine with
split/stacked repository and per-turn authored-change diff views.

| Rank and source | Depth and implementation | What remains missing | Code and placement | Reuse | Upstream files changed (M+D) | Own non-merges / missing commits / shared age in days | Reopened for this need |
|---|---|---|---|---|---|---|---|
| 1. [13kparkin/t3code](https://github.com/13kparkin/t3code/tree/7c347587) | runs by default. Separate board client streams upstream thread projections into a timeline/composer and renders split/unified file diffs through upstream review RPCs. | Uses upstream runtime; complete parity with current T3 review, annotations and provider controls was not established. | apps/board/src/chat; apps/board/src/changes/DiffView.tsx. in folders of its own: apps/board; standards | with work. Client lives separately but needs upstream RPCs, shared contracts and copied-source maintenance. | 5 | 750 / 1158 / 4 | yes |
| 1. [ashakirzianov/pult](https://github.com/ashakirzianov/pult/tree/e3caddd) | runs by default. Workbench shelves and channel threads use upstream sessions; SCM change/history integration opens server-backed file diffs in the workbench editor. | History provider leaves common-ancestor and history-to-chat context methods undefined; complete T3 client parity is unconfirmed. | apps/pult/src/changes/view.ts. both: apps/pult; plugins/pult; apps/server/src/plugins | with work. Separate workbench needs its plugin, custom review RPCs and VS Code/Monaco integration. | 24,901 | 1035 / 581 / 2 | yes |
| 2. [esveo/t3code](https://github.com/esveo/t3code/tree/4a01d68f) | runs by default. Split panes retain/reveal threads beside one another; graph selection opens commit, working-tree or arbitrary-range diffs through upstream review queries. | Adds layouts and ranges rather than a new diff engine; live usability and complete current-upstream parity are unconfirmed. | apps/web/src/components/split; apps/web/src/components/gitGraph. both: apps/server/src/threadOrchestration; apps/server/src/threadDecisions; apps/server/src/forkNotes; apps/web/src/components/threadInbox | with work. Named UI modules reuse existing query and renderer contracts; split state and routes still require integration. | 299 | 1438 / 1101 / 3 | yes |
| 3. [adampeterhiggins/t3code](https://github.com/adampeterhiggins/t3code/tree/fd3e5aee) | partial. Tabs and split-pane integration preserve chat focus, context pills and transcript citations over inherited timeline and diff services. | Diff engine remains inherited; full current-upstream parity and usability were not tested. | apps/web/src/components/ChatView.tsx; apps/web/src/components/chat/ChatComposer.tsx. both: fork-maintenance scripts, threadTabs and threadLinkWatch modules; upstream client and orchestration files are also changed | with work. ChatView, composer, persistence and navigation integrate many fork modules. | 1,102 | 561 / 341 / 1 | yes |
| 4. [9thlevelsoftware/legioncode](https://github.com/9thlevelsoftware/legioncode/tree/6678f169) | partial. Card worktree diff renders changed-file contracts, base/snapshot/diff digests, refresh and truncation state through the existing diff component. | Rust backend must be built and selected; no complete client/runtime parity trial, and card diff truncates beyond its file limit. | apps/web/src/components/workflow-board/WorkflowBoardCardDiffViewer.tsx. both: rust; apps/web/src/components/workflow-board; apps/mobile/src/features/workflow-board | with work. Renderer is bounded; card contracts and Rust/legacy backend selection need integration. | 6,024 | 68 / 3657 / 14 | yes |
| 4. [affil-ai/t3code](https://github.com/affil-ai/t3code/tree/dbfc9da4) | runs by default. Second live dock embeds the same ChatView timeline/composer beside a main thread, with separate draft and focus handling. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/web/src/components/work/DockChatPanel.tsx. both: apps/server/src/firstmate; apps/server/src/mcp/toolkits/firstmate; apps/web/src/components/firstmate; apps/web/src/components/agents; apps/web/src/components/work | with work. Dock reuses ChatView, but Work filing, composer state and focus hooks must accompany it. | 185 | 414 / 6848 / 29 | yes |
| 4. [daniloskyrim/swarmcode](https://github.com/daniloskyrim/swarmcode/tree/1d838111) | runs by default. Swarm panel displays message board, members, overview and mention graph; it links to ordinary upstream agent sessions. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/web/src/components/swarm/SwarmPanel.tsx. both: apps/server/src/agy; apps/server/src/bots; apps/server/src/r3; apps/web/src/components/swarm; scripts/agy | with work. Need-specific integration depends on fork UI/runtime contracts. | 283 | 207 / 176 / 1 | yes |
| 5. [artembatutin/foredeck-t3code](https://github.com/artembatutin/foredeck-t3code/tree/9403ba0e) | partial. Factory stage timelines, receipts and plan gates accompany inherited chat/diffs. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/web/src/fd/factory/FactoryItemSection.tsx. both: src/fd feature folders in server, client and shared packages; exact upstream integration paths are declared in scripts/fd/integration-files.json | with work. Provisional checked-entry assessment; need-specific extraction dependencies were not reopened. | 529 | 302 / 118 / 1 | no |
| 5. [boomaboom0818/c6-code](https://github.com/boomaboom0818/c6-code/tree/42b6ee90) | partial. Opt-in graph/list view with per-step evidence and pause/resume; upstream still provides chat and diffs. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/web/src/components/chat/OrchestrationWorkspacePanel.tsx. both: apps/server/src/orchestration/routing; contracts/shared/client graph files beside upstream files | with work. Provisional checked-entry assessment; need-specific extraction dependencies were not reopened. | 290 | 16 / 100 / 1 | no |
| 5. [camie-ace/kamicode](https://github.com/camie-ace/kamicode/tree/e62118a0) | partial. Workflow lane/evidence cards and modes extend inherited chat; no code-state transfer in snapshots. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/web/src/components/chat/KamiWorkEntryCards.tsx. both: apps/collab-server, apps/server/src/sharedProjects and provider-waterfall code; shared orchestration, settings and contract files also change | with work. Provisional checked-entry assessment; need-specific extraction dependencies were not reopened. | 486 | 173 / 3950 / 15 | no |
| 5. [collissimo/t3code](https://github.com/collissimo/t3code/tree/1ea1d57f) | partial. Task graph and a second local dictation path extend inherited chat; upstream already has dictation. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/web/src/components/chat/ThreadTaskGraph.tsx; apps/web/src/components/chat/ComposerDictationButton.tsx. both: apps/server/src/sim, SIM MCP tools and fork scripts; adapters, settings and orchestration seams also change | with work. Provisional checked-entry assessment; need-specific extraction dependencies were not reopened. | 144 | 117 / 9 / 0 | no |
| 5. [cristian0101/nebula](https://github.com/cristian0101/nebula/tree/e224f6ce) | partial. Terminal-center provider/status organization and mission workspace extend inherited threads; no usability trial. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/web/src/components/terminalCenter/terminalCenterLogic.ts. both: apps/server/src/orchestration task, mission and integration services, packages/shared helpers; core event contracts and projections also change | with work. Provisional checked-entry assessment; need-specific extraction dependencies were not reopened. | 237 | 141 / 13504 / 104 | no |
| 5. [failedindustry/failedharness](https://github.com/failedindustry/failedharness/tree/a3be9406) | partial. Packet comments and evidence enhance PR review when content exists. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/server/src/review. both: apps/server/src/review; apps/server/src/harness; apps/server/src/voiceCall; apps/web/src/components/pullRequest/packet | with work. Provisional checked-entry assessment; need-specific extraction dependencies were not reopened. | 166 | 20 / 1795 / 6 | yes |
| 5. [nidao003/lunacode](https://github.com/nidao003/lunacode/tree/810711ee) | partial. Flow/crew and thread-context displays extend inherited chat/diffs; workflow feature is opt-in. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/web/src/lunacode/workflows/LunaLiveCrewPanel.tsx. both: apps/server/src/workflows/flow, flow MCP tools, web workflow UI and services/lunacode-connect; shared contracts also change | with work. Provisional checked-entry assessment; need-specific extraction dependencies were not reopened. | 334 | 23 / 1476 / 5 | no |
| 5. [rohit3a/t3code](https://github.com/rohit3a/t3code/tree/fe97f099) | runs by default. Bot workspace embeds upstream ChatView and groups managed threads; diff and terminal actions open the full thread view. | Bot workspace defers diff/terminal actions to the full thread view; no added diff engine. | apps/web/src/components/bots/BotWorkspaceView.tsx. both: apps/server/src/bots; apps/server/src/r3; apps/web/src/components/bots; scripts/r3-* | with work. Need-specific integration depends on fork UI/runtime contracts. | 207 | 170 / 461 / 2 | yes |
| 5. [sollaholla/sollacode](https://github.com/sollaholla/sollacode/tree/30acae57) | partial. Agent/side chats, voice and revisioned artifacts extend inherited chat/diff views. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/web/src/components/ChatView.tsx. both: apps/server/src/vm; apps/server/src/orchestrator; apps/server/src/provider/mcpBridge; apps/web/src/components/agents | with work. Provisional checked-entry assessment; need-specific extraction dependencies were not reopened. | 1,359 | 952 / 14041 / 127 | yes |
| 5. [Tanaykmr/t3code](https://github.com/Tanaykmr/t3code/tree/4402ffd4) | runs by default. Bot room renders attributed messages, mention-based target selection and delivery links into native participant threads. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/web/src/components/bots; apps/mobile/src/features/bots. both: apps/server/src/boat; apps/server/src/bots; apps/server/src/board; apps/web/src/components/bots; apps/mobile/src/features/bots | with work. Need-specific integration depends on fork UI/runtime contracts. | 171 | 137 / 2172 / 7 | yes |
| 6. [3mdistal/t3code](https://github.com/3mdistal/t3code/tree/27b5c23e) | runs by default. Sidebar adds thread filtering, tag and bulk action paths over inherited threads; chat and diff rendering remain inherited. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/web/src/components/Sidebar.tsx. both: scripts/fork; apps/server/src/resourceLimits; provider-pool modules beside upstream files | with work. Need-specific integration depends on fork UI/runtime contracts. | 223 | 142 / 2108 / 7 | yes |
| 6. [averwastaken/t3code](https://github.com/averwastaken/t3code/tree/edc22287) | partial. Bot roster/chat/activity/schedule surfaces extend inherited coding threads; diff behavior is inherited. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/web/src/components/peeps/BotPage.tsx. both: apps/server/src/peeps, web bot files and peeps tooling; declared hooks remain in upstream files | with work. Provisional checked-entry assessment; need-specific extraction dependencies were not reopened. | 20 | 64 / 346 / 1 | no |
| 6. [current/matter](https://github.com/current/matter/tree/d054372d) | partial. Restyled chat/sidebar/diff presentation runs normally; optional bot bridges and voice require enablement. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/web/src/components/sidebar/matter. both: matter; apps/server/src/matter; apps/server/src/bots; apps/web/src/components/matterDesign | with work. Provisional checked-entry assessment; need-specific extraction dependencies were not reopened. | 603 | 473 / 800 / 3 | no |
| 6. [cxdywhb/t3code](https://github.com/cxdywhb/t3code/tree/100b617d) | partial. Shared terminal and role-review panels extend inherited thread/diff UI; no live usability trial. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/web/src/components/terminal/GlobalTerminal.tsx. both: apps/server/src/prReview, issueAutomation and provider resource helpers; adapters, runtime policy and migrations also change | with work. Provisional checked-entry assessment; need-specific extraction dependencies were not reopened. | 473 | 104 / 125 / 1 | no |
| 6. [drenkas/sigma-t3](https://github.com/drenkas/sigma-t3/tree/1a23a5f3) | runs by default. Selectable lineage canvas labels native threads and subagents by role and model and opens a selected thread; List remains the initial view. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/web/src/components/chat/ThreadLineageGraph.tsx. both: TeamRoles, SigmaMigrations and graph modules, with settings, branding and upstream integration edited in place | with work. Need-specific integration depends on fork UI/runtime contracts. | 367 | 104 / 610 / 2 | yes |
| 6. [lastobelus/lastcode](https://github.com/lastobelus/lastcode/tree/74496253) | runs by default. Cross-project thread ownership extends launch relationships; family archive planner selects owned descendants and coordinates durable archive operations. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/server/src/mcp/threadLaunchOwnership.ts; apps/server/src/orchestration-v2/LastCodeArchivePlanner.ts. both: LastCode orchestration and checkpoint modules, with ownership, projections and client contracts integrated into upstream | with work. Ownership and archive behavior crosses peer protocols, projections and persistence. | 1,191 | 50 / 372 / 2 | yes |
| 6. [patroza/t3code](https://github.com/patroza/t3code/tree/322fe0a3) | behind a documented setting. Configured VS Code client pairs to a T3 server, selects/restores threads and creates worktree-bound conversations; other channel clients are recorded in the entry. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/discord-bot; apps/vscode; apps/server/src/jira; apps/server/src/github. both: apps/discord-bot; apps/vscode; apps/server/src/jira; apps/server/src/github; apps/server/src/identity | with work. Need-specific integration depends on fork UI/runtime contracts. | 92 | 64 / 283 / 1 | yes |
| 6. [ScriptedAlchemy/t3code](https://github.com/ScriptedAlchemy/t3code/tree/8c8e9dfb) | behind a documented setting. Optional peer-conversation waves keep attributed entries and bounded group wake plans over native thread runs. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/server/src/orchestration-v2/GroupConversation.ts. both: packages/pstack; apps/server/src/project/knowledge; apps/server/src/modelEvaluations; native/project-memory | with work. Need-specific integration depends on fork UI/runtime contracts. | 1,022 | 891 / 1121 / 4 | yes |
| 6. [Tevin2119/t3code](https://github.com/Tevin2119/t3code/tree/97eeefa6) | partial. Delivery-enabled multi-model team discussion inside a thread; ordinary mode remains single-harness. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/server/src/delivery/NativeTeamChat.ts; apps/web/src/components/delivery/OrchestratorPanel.tsx. both: apps/server/src/delivery, apps/web/src/components/delivery and sync scripts; core provider and orchestration files also change | with work. Provisional checked-entry assessment; need-specific extraction dependencies were not reopened. | 450 | 610 / 37 / 1 | yes |
| 7. [1001-ai/1001-code](https://github.com/1001-ai/1001-code/tree/6cfc2b0d) | partial. Cross-harness question controls, thread references and queue UI extend inherited chat/diffs. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/web/src/components/questions/QuestionsPage.tsx; packages/shared/src/questionCards.ts. both: memory, agentsBoard and question-card modules plus fork scripts; core adapters, RPC and settings seams also change | with work. Provisional checked-entry assessment; need-specific extraction dependencies were not reopened. | 247 | 164 / 2897 / 10 | no |
| 7. [ai-escape/t3code](https://github.com/ai-escape/t3code/tree/6804c0b5) | partial. Copy-block rendering and scheduling controls extend inherited chat; external dashboard was not read. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/web/src/components/chat/MarkdownCopyBlock.tsx. both: apps/server/src/t4; apps/server/src/mcp/toolkits/t4; docs/t4 | with work. Provisional checked-entry assessment; need-specific extraction dependencies were not reopened. | 134 | 194 / 2108 / 7 | no |
| 7. [alb11747/t3code](https://github.com/alb11747/t3code/tree/41f616d7) | partial. Added account picker, stall controls and reporting-thread presentation; upstream still provides chat and diffs. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/web/src/components/chat/ThreadAccountPicker.tsx. both: fork; .github/workflows/fork-*; companion app files and edits through upstream adapters | with work. Provisional checked-entry assessment; need-specific extraction dependencies were not reopened. | 559 | 731 / 210 / 1 | no |
| 7. [ArturLauche/t3code](https://github.com/ArturLauche/t3code/tree/94cf9f63) | partial. Live output-speed display and added terminal/provider views extend chat; speed is not task cost. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/web/src/components/chat/ComposerStreamingTps.tsx. both: packages/cloud-runtime and apps/server/src/cloud/runtime; provider drivers and settings integration also change | with work. Provisional checked-entry assessment; need-specific extraction dependencies were not reopened. | 121 | 36 / 801 / 3 | no |
| 7. [ashutoshpw/t2code](https://github.com/ashutoshpw/t2code/tree/97fc00cc) | partial. Optional page/block snapshots attach to chat; send-later extends thread controls; upstream diffs remain. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/server/src/spaces/ContextSnapshot.ts; packages/client-runtime/src/state/sendLater.ts. both: apps/server/src/spaces; apps/web/src/spaces; packages/client-runtime/src/spaces; packages/shared/src/formula | with work. Provisional checked-entry assessment; need-specific extraction dependencies were not reopened. | 6,423 | 294 / 716 / 3 | no |
| 7. [dyurinov/t3code](https://github.com/dyurinov/t3code/tree/5b0b4b53) | partial. Sending to a sleeping devbox persists a wake/send request; upstream provides chat and diffs. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/web/src/components/chat/useComposerSend.ts. both: apps/server/src/devbox; apps/web/src/components/devbox; infra/asana-connect | with work. Provisional checked-entry assessment; need-specific extraction dependencies were not reopened. | 167 | 94 / 0 / 0 | no |
| 7. [e-kotov/t3code](https://github.com/e-kotov/t3code/tree/52e65fae) | partial. Machine grouping and quota/cache displays extend inherited chat/diffs; grouping defaults off. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/web/src/components/Sidebar.tsx; apps/web/src/usageCompact. both: scripts/fork-* manifests and guards, fork-owned tests; upstream source mounts are budgeted per file | with work. Provisional checked-entry assessment; need-specific extraction dependencies were not reopened. | 322 | 1007 / 24 / 1 | no |
| 7. [Nurozen/lecturn](https://github.com/Nurozen/lecturn/tree/ddbd34a8) | partial. Added PR-watch/thread controls; Squire rooms and saga screens require their disabled-by-default features. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/web/src/components/pullRequest/PullRequestWatchControls.tsx. both: apps/server/src/squire; apps/server/src/stave; apps/server/src/threadDecisions; apps/server/src/contextual | with work. Provisional checked-entry assessment; need-specific extraction dependencies were not reopened. | 5,146 | 607 / 7305 / 32 | no |
| 7. [scuttletoby/t3code](https://github.com/scuttletoby/t3code/tree/7ddcf887) | partial. Optional calm sidebar and handoff/result displays extend inherited chat/diffs. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/web/src/components/fork. both: apps/server/src/fork, slots, usage pacing and fork-kit; declared upstream seams remain | with work. Provisional checked-entry assessment; need-specific extraction dependencies were not reopened. | 147 | 931 / 546 / 2 | no |
| 8. [audelgado/t3code.per](https://github.com/audelgado/t3code.per/tree/313778b1) | partial. Project orchestrator chat and follow-ups; code diffs open in T3, not this UI. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | plugins/command-center/web/src/ProjectChat.tsx. in folders of its own: plugins/command-center; upstream server access is through its protocol adapter | with work. Provisional checked-entry assessment; need-specific extraction dependencies were not reopened. | 0 | 44 / 10636 / 50 | no |
| 8. [awtprod/t3-code](https://github.com/awtprod/t3-code/tree/03358f2) | partial. Command conversation and inbox surfaces extend inherited threads; configuration required. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/web/src/routes/_chat.command.tsx; apps/web/src/command-center. both: apps/server/src/command-center, packages/command-center-core and fork migrations; shared provider and orchestration files also change | with work. Provisional checked-entry assessment; need-specific extraction dependencies were not reopened. | 845 | 638 / 8056 / 35 | no |
| 8. [barrycarrjr/paperclip](https://github.com/barrycarrjr/paperclip/tree/1826713fac82915ea83cede9f555eabebd2ca99c) | partial. Clippy chat/composer and permission surfaces extend Paperclip UI; native coding diff/chat parity not established. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | ui/src/components/ClippyConversation.tsx. both: memory and queue services, assistant UI and launcher folders; core Paperclip routes, schema and migrations are also changed | with work. Provisional checked-entry assessment; need-specific extraction dependencies were not reopened. | 720 | 546 / 6491 / 220 | no |
| 8. [YmSaki/t3codeJP](https://github.com/YmSaki/t3codeJP/tree/ce3dbb9a) | partial. PM controls and role switch integrate with inherited chat; pending-question writing and PM context prefix remain unwired. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | apps/web/src/components/pm/PmControlPanel.tsx. both: PM, worklog and MetaProject modules plus shared pure helpers; core RPC, migrations and orchestration files also change | with work. Provisional checked-entry assessment; need-specific extraction dependencies were not reopened. | 486 | 208 / 3254 / 12 | no |
| 9. [blockcast/paperclip](https://github.com/blockcast/paperclip/tree/868f1cf5) | partial. Slack declares direct agent tools; plugin installation/activation and live chat behavior remain unconfirmed. | No complete comparison with current T3 chat/diff; the recorded addition extends inherited surfaces. | packages/plugins/paperclip-plugin-slack/src/tools.ts. both: vendor/paperclip-adapter-claude-k8s; packages/plugins/paperclip-plugin-linear; packages/plugins/paperclip-plugin-slack; packages/services/designer | with work. Provisional checked-entry assessment; need-specific extraction dependencies were not reopened. | 1,276 | 6857 / 5688 / 139 | no |

### 6. direct support for several harnesses

Everything was read and nothing run. The comparison concerns additions to each fork, rather than
treating inherited Claude, Codex or generic ACP support as new. Paperclip supplies the broadest
explicit installable adapter catalogue in the four; T3 Code already accepts registry and local ACP
agents, and Orkas already drives DeepSeek and Copilot ACP CLIs.

artembatutin/foredeck-t3code goes furthest in added transport coverage: Devin CLI ACP plus a
separate Devin Cloud session adapter. Cloud is disabled by default and needs an organization and
sensitive API-key setting; approvals remain in the remote Devin session. ArturLauche/t3code adds
Cline ACP and Freebuff terminal transport, also off by default. Freebuff provides text turns rather
than structured tools, approvals or resumable conversations. These are implementation paths, not
evidence of provider operation.

adampeterhiggins/t3code, Nurozen/lecturn and simonli357/t3code form a tied dedicated-ACP tier:
Devin, Copilot and DeepSeek respectively. Each needs installed/configured provider software and
runtime integration. Their differing harness names do not establish a superior implementation.
Nurozen imports renamed runtime and memory services; simonli357 uses older provider contracts. All
need integration work even where the adapter file is separate.

aleksanderstevens191-sudo/agentmayhem adds a key-configured API conversation/tool loop. Its provider
defaults enabled, but the key remains necessary, and per-tool permission requests are absent.
sollaholla/sollacode defines and implements the host side of a versioned external MCP provider
bridge. It needs a separately supplied executable; version 1 refuses fork and rollback. Its bounded
bridge module could be adapted, but its older event interfaces cannot simply be copied into current
T3 Code.

camie-ace/kamicode and Tevin2119/t3code control continuation across inherited providers. The former
requires enabling and configuring its waterfall sequence. The latter requires delivery mode,
configured seats and delivery bindings; a deliberately selected seat is not silently substituted.
Its external-engine and binding dependencies make this less liftable than the waterfall, so the
continuation approaches no longer tie. cxdywhb/t3code shares portable Codex resources only after
opt-in. 19wburnett/t4 has a token-authorized hosted-bot queue rather than an added unified harness
driver.

The default-branch ancestry measurement is dated 2026-12-03. Foredeck lacks 118 upstream commits and
shares a commit dated 2026-12-02; ArturLauche lacks 801, sharing 2026-11-30. The tied ACP tier lacks
341, 7,305 and 11,487 respectively. Those figures describe shared hashes, not integration dates or
whether patches were hand-ported. cxdywhb source and measurement heads differ. No fork establishes a
more complete additional installable harness ecosystem than Paperclip. The campaign read source
only; runtime behavior, credentials, hosted activation and interoperability remain unconfirmed.

Among the four compared systems, Paperclip provides the reference for this need.
pc:adapters-heartbeat.adapter-plugins; pc:adapters-heartbeat.adapter-contract. One
execute/testEnvironment adapter contract supports a broad harness set and installable adapters with
their configuration schemas.

| Rank and source | Depth and implementation | What remains missing | Code and placement | Reuse | Upstream files changed (M+D) | Own non-merges / missing commits / shared age in days | Reopened for this need |
|---|---|---|---|---|---|---|---|
| 1. [artembatutin/foredeck-t3code](https://github.com/artembatutin/foredeck-t3code/tree/9403ba0e) | behind a documented setting. Devin CLI ACP and optional Devin Cloud adapters add local and hosted transports; cloud sessions retain remote IDs, status and ACU caps. | Cloud approval happens in Devin; no local attachment transfer or broad installable adapter catalogue. | apps/server/src/fd/devin-cloud; packages/contracts/src/fd/factory/schemas.ts. both: src/fd feature folders in server, client and shared packages; exact upstream integration paths are declared in scripts/fd/integration-files.json | with work. Bounded fd modules still need provider registry, shared contracts and runtime integration. | 529 | 302 / 118 / 1 | yes |
| 2. [ArturLauche/t3code](https://github.com/ArturLauche/t3code/tree/94cf9f63) | partial. Opt-in Cline ACP and Freebuff PTY adapters extend inherited providers; Freebuff parses terminal screens into assistant turns. | Freebuff lacks structured tools, approvals, resume, fork and rollback; Cline advertises no MCP tools. | apps/server/src/orchestration-v2/Adapters/ClineAdapterV2.ts; apps/server/src/orchestration-v2/Adapters/FreebuffAdapterV2.ts. both: packages/cloud-runtime and apps/server/src/cloud/runtime; provider drivers and settings integration also change | with work. Adapters require fork settings, PTY integration and shared provider runtime. | 121 | 36 / 801 / 3 | yes |
| 3. [adampeterhiggins/t3code](https://github.com/adampeterhiggins/t3code/tree/fd3e5aee) | behind a documented setting. Dedicated Devin CLI ACP driver adds instance settings, auth, usage and adapter wiring; generic Custom ACP is already upstream. | No equally broad added harness catalogue or installable adapter ecosystem. | apps/server/src/provider/Drivers/DevinDriver.ts; apps/server/src/provider/Drivers/CustomAcpDriver.ts. both: fork-maintenance scripts, threadTabs and threadLinkWatch modules; upstream client and orchestration files are also changed | with work. Devin driver requires shared runtime, contracts, auth and usage modules. | 1,102 | 561 / 341 / 1 | yes |
| 3. [Nurozen/lecturn](https://github.com/Nurozen/lecturn/tree/ddbd34a8) | behind a documented setting. Configured GitHub Copilot CLI ACP flavor integrates sessions, permissions and plans through the shared ACP adapter; no native session fork. | No broad added harness catalogue; inherited drivers supply the remaining harnesses. | apps/server/src/orchestration-v2/Adapters/CopilotAdapterV2.ts. both: apps/server/src/squire; apps/server/src/stave; apps/server/src/threadDecisions; apps/server/src/contextual | with work. ACP flavor is bounded but imports renamed runtime and Stave memory services. | 5,146 | 607 / 7305 / 32 | yes |
| 3. [simonli357/t3code](https://github.com/simonli357/t3code/tree/881474b2) | behind a documented setting. Registered DeepSeek Harness ACP driver handles sessions, streaming, permission requests and optional fork/compaction; requires its CLI and API key. | No provider-side rollback or broad added harness catalogue; Orkas already has this CLI. | apps/server/src/provider/builtInDrivers.ts; apps/server/src/provider/Drivers/DeepseekHarnessDriver.ts; apps/server/src/provider/Layers/DeepseekHarnessAdapter.ts. both: apps/server/src/allocation and associated UI; provider, persistence and orchestration files also change | with work. Older provider/event contracts need adaptation to another T3 fork. | 2,094 | 173 / 11487 / 59 | yes |
| 4. [aleksanderstevens191-sudo/agentmayhem](https://github.com/aleksanderstevens191-sudo/agentmayhem/tree/808dbb0d) | behind a documented setting. API-chat ACP process persists JSON conversations and calls Anthropic or OpenAI-compatible services and MCP tools; requires a key. | API loop lacks per-tool permission requests; no broad additional CLI harness catalogue. | packages/provider-api-chat/src/agent.ts. both: packages/provider-api-chat and memory-related files, with settings, MCP exposure and recovery integration | with work. Provider package is bounded; settings, tools and permission design need integration. | 87 | 12 / 5358 / 21 | yes |
| 5. [sollaholla/sollacode](https://github.com/sollaholla/sollacode/tree/30acae57) | behind a documented setting. Configured local executable exposes versioned MCP provider tools for sessions, ordered events, steering, approvals and text generation. | No external provider implementation is bundled; version 1 cannot fork or roll back. | apps/server/src/provider/mcpBridge. both: apps/server/src/vm; apps/server/src/orchestrator; apps/server/src/provider/mcpBridge; apps/web/src/components/agents | with work. Bridge modules are bounded; old provider events and settings need adaptation. | 1,359 | 952 / 14041 / 127 | yes |
| 6. [camie-ace/kamicode](https://github.com/camie-ace/kamicode/tree/e62118a0) | behind a documented setting. Opt-in waterfall selects configured available providers after usage limits and excludes attempted instances to avoid retry loops. | Adds continuation policy, not additional harness adapters or a broader harness catalogue. | apps/server/src/orchestration-v2/ProviderWaterfall.ts. both: apps/collab-server, apps/server/src/sharedProjects and provider-waterfall code; shared orchestration, settings and contract files also change | with work. Small policy depends on projection commands, settings and durable attempted-provider tracking. | 486 | 173 / 3950 / 15 | yes |
| 7. [cxdywhb/t3code](https://github.com/cxdywhb/t3code/tree/100b617d) | behind a documented setting. Opt-in service reads portable Codex skills and MCP configuration for other providers, excluding unsupported restricted tool definitions. | Adds resource sharing, not harness drivers; target adapters still determine supported operations. | apps/server/src/provider/SharedAgentResources.ts. both: apps/server/src/prReview, issueAutomation and provider resource helpers; adapters, runtime policy and migrations also change | with work. Resource discovery and filtering need provider settings and MCP dispatch integration. | 473 | 104 / 125 / 1 | yes |
| 8. [19wburnett/t4](https://github.com/19wburnett/t4/tree/1d1b28fe) | partial. Token-authorized Muse message queue stores claims, leases, progress and replies in SQL; local harnesses remain inherited. | No unified provider adapter for the hosted bot or broad additional harness catalogue. | apps/server/src/muse/MuseBridge.ts. both: apps/server/src/companyBrain, companyChannels, connectors, packages/provider-agent-bridge, apps/web/src/components/companyHub; central RPC, auth and orchestration files also change | with work. Queue and auth depend on fork SQL contracts and separate routes. | 336 | 36 / 7529 / 33 | yes |
| 9. [Tevin2119/t3code](https://github.com/Tevin2119/t3code/tree/97eeefa6) | partial. Delivery-enabled limited-seat swap offers or applies substitute inherited providers; explicitly selected seats require a person to agree. | Adds substitution policy, not new harnesses; delivery engine internals are unavailable. | apps/server/src/delivery/LimitedSeatSwap.ts. both: apps/server/src/delivery, apps/web/src/components/delivery and sync scripts; core provider and orchestration files also change | entangled. Seat substitution depends on delivery bindings, private-engine responses and fork thread projections. | 450 | 610 / 37 / 1 | yes |

### 7. a desktop app

Everything was read and nothing run. Rudder has the broadest fork-added desktop lifecycle in this
roster: its Electron client starts or attaches to a local server, exchanges an account session and
has packaging/update paths for three operating systems. Normal packaged builds require a hosted
Rudder Account; this is a prerequisite, not proof of packaged behavior. It shares no measured commit
with Paperclip, so neither an upstream gap nor a changed-upstream-file count can be assigned.

Pult adds an Electron workbench around its own page and native bridge. Its client sits in
apps/pult/desktop, while server/plugin integration remains elsewhere. The board client of
13kparkin/t3code is similarly separate, but its explicit packaging path targets Windows and engine
launch includes Windows/WSL paths. On the 2026-12-03 measurement Pult has 1,035 own non-merge
commits and lacks 581 upstream commits; the board fork has 750 and lacks 1,158. They share a rank
because both add partial Electron clients and require integration work; neither was packaged here.
Their last shared commit days are December 1 and November 29 respectively; those are not integration
dates.

Legioncode provides a substantially different implementation: a tao/wry Rust shell, custom protocol,
native IPC and managed sidecar. It must be built and selected, and its packaged parity is
unconfirmed. Its own Rust crates and persistence/runtime coupling make it more than a replacement
executable name. It has 68 own non-merge commits and lacks 3,657 upstream commits in the same
measurement.

The remaining additions are narrower. averwastaken/t3code adds Windows background/tray lifecycle;
Lecturn adds a Mac activity panel and menu tray; Matter injects web presentation into the inherited
runtime. Barrycarrjr/paperclip supplies a Windows server launcher whose UI opens in a browser. None
of these additions should be described as a new complete coding client.

The full reference among the four is T3 Code's Electron shell and shared web client. Forks retaining
it inherit those capabilities; absence from a fork-added module does not mean absence from the
product. No packaged trial establishes complete bridge, update, installation or coding-client parity
for the added clients. Lifting code requires its contracts and lifecycle integration; file location
alone establishes neither compatibility nor safety.

Among the four compared systems, T3 Code provides the reference for this need.
t3:desktop.electron-shell. A sandboxed, context-isolated Electron window loads the same web client
and exposes native functions through desktopBridge; curated.jsonl records apps/desktop/src/main.ts.

| Rank and source | Depth and implementation | What remains missing | Code and placement | Reuse | Upstream files changed (M+D) | Own non-merges / missing commits / shared age in days | Reopened for this need |
|---|---|---|---|---|---|---|---|
| 1. [undertone0809/rudder](https://github.com/undertone0809/rudder/tree/6dde216) | runs by default. Electron window manages a local server and loads the React UI, with packaging and update code for macOS, Windows and Linux; normal packaged builds require a hosted Rudder Account. | A hosted-account-free packaged entry path; packaged cross-platform behavior and coding-client parity remain unconfirmed. | desktop/src/main.ts; desktop/src/identity-startup-policy.ts; desktop/package.json. both: native/ (Rust workspace), desktop/ (Electron) and identity/ (hosted account service) are folders Paperclip lacks; Paperclip's server/, ui/, packages/ and cli/ are reworked in place | entangled. Server ownership, identity exchange, local runtime and product packaging are coupled. | unavailable | unavailable | yes |
| 2. [13kparkin/t3code](https://github.com/13kparkin/t3code/tree/7c347587) | partial. Additional Electron board window loads a bundled React client; scripts target Windows packaging and Windows/WSL engine launch, beside the unchanged upstream server. | A verified cross-platform packaged desktop matching T3; its added packaging targets Windows. | apps/board/electron/main.ts; apps/board/package.json. in folders of its own: apps/board; standards | with work. Separate board app needs T3 contracts, client runtime and its Windows/WSL launch paths. | 5 | 750 / 1158 / 4 | yes |
| 2. [ashakirzianov/pult](https://github.com/ashakirzianov/pult/tree/e3caddd) | partial. Separate Electron workbench loads the Pult shell page, persists window state and bridges native functions; inherited T3 desktop remains. | Packaged feature parity with the indexed T3 shell is not confirmed. | apps/pult/desktop/src/main.ts; apps/pult/desktop/package.json. both: apps/pult; plugins/pult; apps/server/src/plugins | with work. Move the shell and bridge together with its Pult page and upstream-host integration. | 24,901 | 1035 / 581 / 2 | yes |
| 4. [9thlevelsoftware/legioncode](https://github.com/9thlevelsoftware/legioncode/tree/6678f169) | partial. Rust tao/wry window loads the shared web client through a custom protocol, dispatches IPC and optionally owns a local sidecar. | Packaged parity with the indexed Electron shell is not confirmed; alternative binary must be built and selected. | rust/crates/legion-desktop-shell/src/main.rs; rust/crates/legion-desktop-shell/src/window_host.rs. both: rust; apps/web/src/components/workflow-board; apps/mobile/src/features/workflow-board | entangled. Rust shell depends on Legion persistence paths, sidecar discovery and fork-specific IPC. | 6,024 | 68 / 3657 / 14 | yes |
| 5. [averwastaken/t3code](https://github.com/averwastaken/t3code/tree/edc22287) | partial. Windows tray and close-choice code can keep the existing app/server alive, expose sign-in controls, watch server state and reopen a hidden window. | A separate client is not added; packaged bot availability remains unconfirmed. | apps/desktop/src/peeps/backgroundApp.ts. both: apps/server/src/peeps, web bot files and peeps tooling; declared hooks remain in upstream files | with work. Adapt a focused Electron lifecycle module and its IPC/preload hooks. | 20 | 64 / 346 / 1 | yes |
| 6. [Nurozen/lecturn](https://github.com/Nurozen/lecturn/tree/ddbd34a8) | partial. Mac-only Electron activity panel and menu-bar tray show agent activity beside the inherited desktop; non-darwin paths return without installing it. | A separate client is not added; other platforms receive no added activity panel. | apps/desktop/src/activity/DesktopActivity.ts. both: apps/server/src/squire; apps/server/src/stave; apps/server/src/threadDecisions; apps/server/src/contextual | with work. Port activity contracts, renderer and desktop IPC hooks together. | 5,146 | 607 / 7305 / 32 | yes |
| 7. [current/matter](https://github.com/current/matter/tree/d054372d) | partial. Build transform injects font/composer setup and shell CSS into the web entry, including macOS presentation markers; desktop runtime is inherited. | A new desktop lifecycle or native client is not established by the presentation overlay. | matter/shell.ts. both: matter; apps/server/src/matter; apps/server/src/bots; apps/web/src/components/matterDesign | with work. Presentation plugin is localized but imports Matter font, composer and stylesheet modules. | 603 | 473 / 800 / 3 | yes |
| 8. [barrycarrjr/paperclip](https://github.com/barrycarrjr/paperclip/tree/1826713fac82915ea83cede9f555eabebd2ca99c) | partial. Windows Rust tray launcher starts the Paperclip server through pnpm and opens its browser UI, with restart/update actions and notification polling. | An embedded desktop coding client, native diff view and T3 desktop bridge. | tools/paperclip-launcher/src/main.rs; tools/paperclip-launcher/Cargo.toml. both: memory and queue services, assistant UI and launcher folders; core Paperclip routes, schema and migrations are also changed | with work. Windows launcher assumes pnpm, repository layout and Paperclip local server endpoints. | 720 | 546 / 6491 / 220 | yes |

### 8. settings

Everything was read and nothing run. Upcomputer and Cue carry the strongest added settings
lifecycle: shipped instruction changes have permanent entries and each installation records
apply/keep decisions. Both opened services skip locally edited text in automatic mode; asking the
person is the default. Upcomputer also exposes revisioned global/project instruction history and
guarded revert. Their shared update mechanism receives a tied first; its contracts, store, UI and
product seams must move together. A narrower lifecycle in averwastaken/t3code preserves
edited/deleted bot-instruction sections and shows changes before rechecking the file and writing. It
has no global per-install decision ledger; that recheck alone establishes no atomic write guarantee.

Foredeck goes furthest at binding delivery configuration to what was reviewed: role/model/runtime
choices and prompt hashes can require review again. It still needs a source, verify command and
author model. T3o provides board stage prompts/models and worker/pipeline settings, while ordinary
automation defaults off; inherited settings and bounded flake-card exceptions matter. These controls
configure workflows rather than replace the whole inherited settings application.

Wardmote adds feature presets and default inheritance for OMP agents. The source narrows its checked
account: defaults are company-scoped, affect omp_local only and fill fields missing from an agent;
other adapter types are unchanged. This is an erratum, not a rewrite of the frozen entry. Its preset
UI and defaults service are localized, but depend on the Paperclip feature catalogue and company
settings.

Other forks add operational settings: bot models, project/app grants and routines; Familiar autonomy
and run counts; standing-role triggers and quiet hours; account pools and CPU/RAM limits. These are
different units and authorities. A run cap is not dollars, a model target is not enforced role
isolation, and a configurable feature need not start enabled. Flow, Squire, delivery-engine,
collaboration and private catalogue requirements remain explicit in the records. Focused endpoint
credentials, channel rotation and a selectable subscription-limit guard are narrower additions.

On the 2026-12-03 measurement, Cue has 35 own non-merge commits and lacks 2,108 upstream commits,
last shared November 26; Upcomputer has 1,842 and 3,633, last shared November 19. Their tied
lifecycle capability does not mean equal upstream freshness. Foredeck has 302 and 118, last shared
December 2. Wardmote has 1,487 and 3,832 Paperclip commits lacking, last shared October 11. Shared
hashes do not date integration.

T3 Code remains the fullest general settings reference: scope selection, search and inspection of
inheritance layers. Forks retaining T3 inherit that foundation. None of the opened added modules
establishes a complete new cross-environment settings system. Thirteen candidates were opened for
this need; the other thirty-six retain checked-record claims, with runtime and lifting details
unconfirmed. Ranks compare added configuration scope/lifecycle, with coarse ties where the records
support no finer functional distinction. Source/measurement snapshots differ for Blockcast
(868f1cf5/fd9883d3), cxdywhb (100b617d/95197757) and Yarden (bb864bce/fa6902af); their figures
describe measured heads.

Among the four compared systems, T3 Code provides the reference for this need.
t3:web-settings.scope-selector; t3:web-settings.inheritance-chain; t3:web-settings.settings-search.
Scoped editing covers device, environment, project and checkout, with settings search and a layer
inspector; curated.jsonl records settingsScope.ts, SettingInheritance.tsx and settingsSearch.ts.

| Rank and source | Depth and implementation | What remains missing | Code and placement | Reuse | Upstream files changed (M+D) | Own non-merges / missing commits / shared age in days | Reopened for this need |
|---|---|---|---|---|---|---|---|
| 1. [imlukef/cue](https://github.com/imlukef/cue/tree/40336d9e) | runs by default. Instruction-update records keep before/after text and per-install decisions; opt-in automatic application skips locally edited text and leaves unresolved updates pending. | No fork-added equivalent of the full T3 search, scope selection and inheritance inspector is established; inherited settings remain distinct. | packages/tasks-contracts/src/v1/instructionUpdates.ts; packages/tasks-server/src/instructionUpdates/InstructionUpdatesService.ts. both: packages/tasks-* and product feature modules, with named hooks in upstream server and client | with work. Move settings history, instruction registry, decision persistence, UI and feature seams together. | 1,487 | 35 / 2108 / 7 | yes |
| 1. [krl-gr/upcomputer](https://github.com/krl-gr/upcomputer/tree/714b9ec5) | runs by default. SQLite stores global and project instruction settings with revisions, change history and guarded revert; shipped updates keep per-install decisions and avoid automatic overwrites of edited text. | No fork-added equivalent of the full T3 search, scope selection and inheritance inspector is established; inherited settings remain distinct. | packages/tasks-server/src/persistence/TaskPromptSettingsStore.ts; packages/tasks-server/src/instructionUpdates/InstructionUpdatesService.ts. both: packages/tasks-contracts, packages/tasks-server, packages/tasks-web, packages/computer-use-*, apps/web/src/product and product-surface folders in apps/web/src, apps/server/src/linkedProjects; hooks and changes in 1,242 upstream files | with work. Move settings history, instruction registry, decision persistence, UI and feature seams together. | 1,329 | 1842 / 3633 / 14 | yes |
| 2. [artembatutin/foredeck-t3code](https://github.com/artembatutin/foredeck-t3code/tree/9403ba0e) | partial. Project delivery settings bind roles, models, runtime ceiling and prompt hashes to a reviewed execution; changed prompts require review again. | Delivery needs configured source, verify command and author model; review binding is narrower than an app-wide settings system. | apps/server/src/fd/factory/reviewedExecution.ts; apps/web/src/fd/factory/PipelineEditor.tsx. both: src/fd feature folders in server, client and shared packages; exact upstream integration paths are declared in scripts/fd/integration-files.json | with work. Adapt contracts, persistence and registration to the destination fork. | 529 | 302 / 118 / 1 | yes |
| 3. [tickernelz/wardmote](https://github.com/tickernelz/wardmote/tree/e120e1c9) | runs by default. Feature presets select catalogue flags; company-scoped OMP defaults fill missing per-agent fields while preserving overrides; other adapter types are unchanged. | OMP defaults are adapter- and company-scoped; no general cross-environment scope/inheritance inspector added. | ui/src/pages/InstanceFeatures.tsx; server/src/services/agent-defaults.ts. both: folders of its own packages/adapters/omp-local, server/src/services/openwa, apps/local-browser, server/src/services/terminal, ui/public/pixels, doc/upstream-sync; and 5,074 upstream files changed in place | with work. Adapt contracts, persistence and registration to the destination fork. | 7,192 | 1487 / 3832 / 53 | yes |
| 4. [averwastaken/t3code](https://github.com/averwastaken/t3code/tree/edc22287) | runs by default. Bot instructions keep immutable shipped versions, merge unchanged sections while preserving person edits/deletions, and display proposed changes before re-reading the shown file and writing. | Bot-only instruction lifecycle; no global per-install disposition ledger. The UI recheck is not proof of an atomic compare-and-write. | apps/web/src/components/peeps/bots/botInstructions.ts; apps/web/src/components/peeps/bots/BotInstructionsUpdate.tsx. both: apps/server/src/peeps, web bot files and peeps tooling; declared hooks remain in upstream files | with work. Section merger is localized; UI, bot-file RPCs and shipped-version registry need integration. | 20 | 64 / 346 / 1 | yes |
| 4. [brentkelly/t3o](https://github.com/brentkelly/t3o/tree/624701c1) | runs by default. Board stage prompts/models/modes and worker/pipeline settings; ordinary automation defaults off; inherited/flake-card exceptions apply. | Ordinary automation defaults off; inherited settings and bounded flake-card paths can enable it. No complete replacement for inherited T3 settings. | apps/server/src/board/projectConfig/BoardProjectFile.ts. both: apps/server/src/board; apps/web/src/board; apps/server/src/mcp/toolkits/board; scripts/t3o-* | with work. Adapt contracts, persistence and registration to the destination fork. | 228 | 482 / 2108 / 7 | yes |
| 5. [Axl47/annex](https://github.com/Axl47/annex/tree/b394f173) | runs by default. Familiar autonomy, modes, daily run caps and project rules; caps count runs, not dollars. | Daily caps count runs, not dollars; planning-only behavior is prompt advice. | packages/contracts/src/annex/familiar.ts; packages/contracts/src/annex/geas.ts. both: apps/server/src/annex, annex and web Annex components; small registration seams remain in upstream files | with work. Adapt contracts, persistence and registration to the destination fork. | 102 | 63 / 334 / 1 | yes |
| 5. [daniloskyrim/swarmcode](https://github.com/daniloskyrim/swarmcode/tree/1d838111) | runs by default. Bot project/app grants, models and swarm controls; optional repair/Hatch setup remains separate. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | packages/contracts/src/bots.ts; packages/contracts/src/agy.ts. both: apps/server/src/agy; apps/server/src/bots; apps/server/src/r3; apps/web/src/components/swarm; scripts/agy | with work. Adapt contracts, persistence and registration to the destination fork. | 283 | 207 / 176 / 1 | no |
| 5. [rohit3a/t3code](https://github.com/rohit3a/t3code/tree/fe97f099) | runs by default. Bot model, runtime mode, project/app grants and routine configuration. | No fork-added equivalent of the full T3 search, scope selection and inheritance inspector is established; inherited settings remain distinct. | packages/contracts/src/bots.ts. both: apps/server/src/bots; apps/server/src/r3; apps/web/src/components/bots; scripts/r3-* | with work. Adapt contracts, persistence and registration to the destination fork. | 207 | 170 / 461 / 2 | yes |
| 6. [affil-ai/t3code](https://github.com/affil-ai/t3code/tree/dbfc9da4) | runs by default. Agent model, coordinator and automation setup through shared/per-agent home configuration. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | apps/server/src/firstmate/FirstmateHome.ts. both: apps/server/src/firstmate; apps/server/src/mcp/toolkits/firstmate; apps/web/src/components/firstmate; apps/web/src/components/agents; apps/web/src/components/work | with work. Adapt contracts, persistence and registration to the destination fork. | 185 | 414 / 6848 / 29 | no |
| 6. [ai-escape/t3code](https://github.com/ai-escape/t3code/tree/6804c0b5) | runs by default. Standing-role triggers, quiet hours, caps and recovery switches; referenced skills/dashboard remain external. | External dashboard and skills remain unexamined; stall recovery starts disabled despite the available settings. | apps/server/src/t4/T4Roles.ts; apps/server/src/t4/T4Config.ts. both: apps/server/src/t4; apps/server/src/mcp/toolkits/t4; docs/t4 | with work. Adapt contracts, persistence and registration to the destination fork. | 134 | 194 / 2108 / 7 | yes |
| 6. [RobertScholey98/Satellite_T3](https://github.com/RobertScholey98/Satellite_T3/tree/429f64d0) | runs by default. Editable team/model/protected-path definitions; manager/pickup remain opt-in. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | packages/contracts/src/factoryDefinitions.ts. both: apps/server/src/factory, web Factory components and factory config; shared contracts and registration files also change | with work. Adapt contracts, persistence and registration to the destination fork. | 379 | 346 / 8399 / 38 | no |
| 6. [sollaholla/sollacode](https://github.com/sollaholla/sollacode/tree/30acae57) | runs by default. Fork agent runtime, approval, voice and provider settings; Agent-mode autoapproval remains conditional. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | packages/contracts/src/settings.ts. both: apps/server/src/vm; apps/server/src/orchestrator; apps/server/src/provider/mcpBridge; apps/web/src/components/agents | with work. Adapt contracts, persistence and registration to the destination fork. | 1,359 | 952 / 14041 / 127 | no |
| 7. [3mdistal/t3code](https://github.com/3mdistal/t3code/tree/27b5c23e) | runs by default. Account-pool routing and machine-resource limits are configurable; full external scheduler setup is not shipped. | Resource limits are CPU/RAM admission controls, not monetary budgets; full private scheduler setup is absent. | apps/web/src/components/settings/ProviderPoolsSettings.tsx; apps/web/src/components/settings/MachineLimits.tsx. both: scripts/fork; apps/server/src/resourceLimits; provider-pool modules beside upstream files | with work. Adapt contracts, persistence and registration to the destination fork. | 223 | 142 / 2108 / 7 | yes |
| 7. [alb11747/t3code](https://github.com/alb11747/t3code/tree/41f616d7) | runs by default. Fork quota, routing and scheduled-script controls; host resolver setup is separate. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | packages/contracts/src/settings.ts. both: fork; .github/workflows/fork-*; companion app files and edits through upstream adapters | with work. Adapt contracts, persistence and registration to the destination fork. | 559 | 731 / 210 / 1 | no |
| 8. [13kparkin/t3code](https://github.com/13kparkin/t3code/tree/7c347587) | runs by default. Per-board role prompts, model targets and requested builder cap; stage/cap compliance remains prompt-directed. | Settings request role models/caps; stage order and cap compliance remain prompt-directed rather than enforced. | apps/board/src/store/roleTargets.ts. in folders of its own: apps/board; standards | with work. Adapt contracts, persistence and registration to the destination fork. | 5 | 750 / 1158 / 4 | yes |
| 8. [audelgado/t3code.per](https://github.com/audelgado/t3code.per/tree/313778b1) | runs by default. Installed CC exposes role defaults, machine slots and workflow configuration; no user tenancy. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | plugins/command-center/server/profiles.ts; plugins/command-center/server/types.ts. in folders of its own: plugins/command-center; upstream server access is through its protocol adapter | with work. Adapt contracts, persistence and registration to the destination fork. | 0 | 44 / 10636 / 50 | no |
| 9. [9thlevelsoftware/legioncode](https://github.com/9thlevelsoftware/legioncode/tree/6678f169) | partial. Card model, runtime and stage configuration; Rust board must be built/selected. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | packages/contracts/src/workflowBoard.ts. both: rust; apps/web/src/components/workflow-board; apps/mobile/src/features/workflow-board | with work. Adapt contracts, persistence and registration to the destination fork. | 6,024 | 68 / 3657 / 14 | no |
| 9. [awtprod/t3-code](https://github.com/awtprod/t3-code/tree/03358f2) | behind a documented setting. Space capability/risk policies, agent wake limits and automations; no Spaces without private configuration. | Space policies need private configuration; no Spaces exist without it and external executors remain incomplete. | packages/command-center-core/src/domain.ts. both: apps/server/src/command-center, packages/command-center-core and fork migrations; shared provider and orchestration files also change | with work. Adapt contracts, persistence and registration to the destination fork. | 845 | 638 / 8056 / 35 | yes |
| 9. [camie-ace/kamicode](https://github.com/camie-ace/kamicode/tree/e62118a0) | partial. Opt-in thread locks, collaboration endpoint/token and provider waterfall configuration. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | apps/web/src/components/ThreadLockDialog.tsx; apps/collab-server/src/config.ts. both: apps/collab-server, apps/server/src/sharedProjects and provider-waterfall code; shared orchestration, settings and contract files also change | with work. Adapt contracts, persistence and registration to the destination fork. | 486 | 173 / 3950 / 15 | no |
| 9. [codeseys-labs/t3factory](https://github.com/codeseys-labs/t3factory/tree/69c8f210) | partial. Pack model, review, placement and grant configuration; workflow execution requires setup. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | factory/workflows/lib/records.ts. both: factory; apps/server/src/factory; apps/web/src/factory; evals/factory-pack | with work. Adapt contracts, persistence and registration to the destination fork. | 23 | 49 / 2399 / 8 | no |
| 9. [cristian0101/nebula](https://github.com/cristian0101/nebula/tree/e224f6ce) | partial. Mission recovery/integration policies; auto integration/completion off, remediation zero and routing manual_only. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | packages/shared/src/recoveryRouting.ts; apps/server/src/orchestration/integrationPolicy.ts. both: apps/server/src/orchestration task, mission and integration services, packages/shared helpers; core event contracts and projections also change | with work. Adapt contracts, persistence and registration to the destination fork. | 237 | 141 / 13504 / 104 | no |
| 9. [cxdywhb/t3code](https://github.com/cxdywhb/t3code/tree/100b617d) | partial. Configured reviewer/synthesis/tracker controls; shared Codex resources default off; manual review start required. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | packages/contracts/src/prReview.ts. both: apps/server/src/prReview, issueAutomation and provider resource helpers; adapters, runtime policy and migrations also change | with work. Adapt contracts, persistence and registration to the destination fork. | 473 | 104 / 125 / 1 | no |
| 9. [dave8284/paperclip](https://github.com/dave8284/paperclip/tree/1a35c9bc) | partial. Explicit portfolio, employee and assignment configuration; operator setup and company authority checks remain required. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | packages/shared/src/agentos-workforce.ts. both: server/src/services/agentos-workforce.ts; server/src/routes/friday.ts; packages/db/src/schema/agentos_workforce.ts | with work. Adapt contracts, persistence and registration to the destination fork. | 850 | 91 / 3211 / 40 | no |
| 9. [nidao003/lunacode](https://github.com/nidao003/lunacode/tree/810711ee) | behind a documented setting. Workflow feature defaults off; flow-local bot modes, models, workspaces and concurrency caps are configurable. | Workflow feature defaults off; flow-local roles are not persistent cross-project identities. | packages/contracts/src/workflowFlow.ts. both: apps/server/src/workflows/flow, flow MCP tools, web workflow UI and services/lunacode-connect; shared contracts also change | with work. Adapt contracts, persistence and registration to the destination fork. | 334 | 23 / 1476 / 5 | yes |
| 9. [Nurozen/lecturn](https://github.com/Nurozen/lecturn/tree/ddbd34a8) | runs by default. Squire scopes, action modes and budgets are configurable; Squires/Decisions start off and Decisions needs private paid evaluation. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | packages/contracts/src/squire.ts. both: apps/server/src/squire; apps/server/src/stave; apps/server/src/threadDecisions; apps/server/src/contextual | with work. Adapt contracts, persistence and registration to the destination fork. | 5,146 | 607 / 7305 / 32 | no |
| 9. [Tevin2119/t3code](https://github.com/Tevin2119/t3code/tree/97eeefa6) | behind a documented setting. delivery.enabled defaults false; configured team seats, substitution policy and engine connection govern added behavior. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | packages/contracts/src/settings.ts; packages/contracts/src/delivery.ts. both: apps/server/src/delivery, apps/web/src/components/delivery and sync scripts; core provider and orchestration files also change | with work. Adapt contracts, persistence and registration to the destination fork. | 450 | 610 / 37 / 1 | no |
| 10. [ashutoshpw/t2code](https://github.com/ashutoshpw/t2code/tree/97fc00cc) | runs by default. Fork Spaces and editor/database settings; Spaces itself starts disabled. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | packages/contracts/src/settings.ts. both: apps/server/src/spaces; apps/web/src/spaces; packages/client-runtime/src/spaces; packages/shared/src/formula | with work. Adapt contracts, persistence and registration to the destination fork. | 6,423 | 294 / 716 / 3 | no |
| 10. [collissimo/t3code](https://github.com/collissimo/t3code/tree/1ea1d57f) | partial. SIM defaults on; orchestrator mode and script tools are opt-in; configurable rules remain scoped. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | packages/contracts/src/settings.ts. both: apps/server/src/sim, SIM MCP tools and fork scripts; adapters, settings and orchestration seams also change | with work. Adapt contracts, persistence and registration to the destination fork. | 144 | 117 / 9 / 0 | no |
| 10. [current/matter](https://github.com/current/matter/tree/d054372d) | runs by default. Fork task/delegation and add-on preferences; all five add-ons start disabled. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | packages/contracts/src/settings.ts. both: matter; apps/server/src/matter; apps/server/src/bots; apps/web/src/components/matterDesign | with work. Adapt contracts, persistence and registration to the destination fork. | 603 | 473 / 800 / 3 | no |
| 10. [drKreshel/t3code](https://github.com/drKreshel/t3code/tree/871ef8c7) | runs by default. Provider/project skill editing and fork settings; not persistent agent identities. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | apps/server/src/fork/skills/SkillsService.ts. both: apps/server/src/fork, provider fork files and board/pending components, with thin upstream hooks | with work. Adapt contracts, persistence and registration to the destination fork. | 240 | 197 / 615 / 2 | no |
| 10. [esveo/t3code](https://github.com/esveo/t3code/tree/4a01d68f) | runs by default. Fork parent-answer, Inbox, notes and cross-project controls; decision/cross-project features default off. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | packages/contracts/src/settings.ts. both: apps/server/src/threadOrchestration; apps/server/src/threadDecisions; apps/server/src/forkNotes; apps/web/src/components/threadInbox | with work. Adapt contracts, persistence and registration to the destination fork. | 299 | 1438 / 1101 / 3 | no |
| 10. [failedindustry/failedharness](https://github.com/failedindustry/failedharness/tree/a3be9406) | runs by default. Coordinator, packet/harness and phone configuration; telephony defaults off and needs external services. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | packages/contracts/src/settings.ts. both: apps/server/src/review; apps/server/src/harness; apps/server/src/voiceCall; apps/web/src/components/pullRequest/packet | with work. Adapt contracts, persistence and registration to the destination fork. | 166 | 20 / 1795 / 6 | no |
| 10. [patroza/t3code](https://github.com/patroza/t3code/tree/322fe0a3) | runs by default. Fork usage-probe, identity/client and GitHub-App controls; external bridge/app activation remains configured. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | packages/contracts/src/settings.ts; apps/server/src/github/GitHubAppConfig.ts. both: apps/discord-bot; apps/vscode; apps/server/src/jira; apps/server/src/github; apps/server/src/identity | with work. Adapt contracts, persistence and registration to the destination fork. | 92 | 64 / 283 / 1 | no |
| 10. [ScriptedAlchemy/t3code](https://github.com/ScriptedAlchemy/t3code/tree/8c8e9dfb) | runs by default. Memory, curation, evaluation and role-pack controls; capture/curation default on, evaluation/group features default off. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | packages/contracts/src/settings.ts. both: packages/pstack; apps/server/src/project/knowledge; apps/server/src/modelEvaluations; native/project-memory | with work. Adapt contracts, persistence and registration to the destination fork. | 1,022 | 891 / 1121 / 4 | no |
| 10. [scuttletoby/t3code](https://github.com/scuttletoby/t3code/tree/7ddcf887) | partial. Assistant, handoff, slots and pacing default off; owner-question inbox and run records are on. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | packages/contracts/src/forkDefaults.ts. both: apps/server/src/fork, slots, usage pacing and fork-kit; declared upstream seams remain | with work. Adapt contracts, persistence and registration to the destination fork. | 147 | 931 / 546 / 2 | no |
| 11. [boomaboom0818/c6-code](https://github.com/boomaboom0818/c6-code/tree/42b6ee90) | runs by default. Benchmark overrides and graph/model routing controls; graph use is per-thread opt-in. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | packages/contracts/src/modelRouting.ts. both: apps/server/src/orchestration/routing; contracts/shared/client graph files beside upstream files | with work. Adapt contracts, persistence and registration to the destination fork. | 290 | 16 / 100 / 1 | no |
| 11. [dyurinov/t3code](https://github.com/dyurinov/t3code/tree/5b0b4b53) | runs by default. Devbox lifecycle, sign-in pool and hardware controls; company-specific provisioning still required. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | apps/web/src/components/settings/DevboxesSettings.tsx. both: apps/server/src/devbox; apps/web/src/components/devbox; infra/asana-connect | with work. Adapt contracts, persistence and registration to the destination fork. | 167 | 94 / 0 / 0 | no |
| 11. [e-kotov/t3code](https://github.com/e-kotov/t3code/tree/52e65fae) | partial. Scheduled-task destination/model defaults and device commands; cache warming is opt-in. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | packages/contracts/src/automationDestinationSettings.ts; packages/contracts/src/deviceCommands.ts; apps/server/src/mcp/scheduledTaskExecution.ts. both: scripts/fork-* manifests and guards, fork-owned tests; upstream source mounts are budgeted per file | with work. Adapt contracts, persistence and registration to the destination fork. | 322 | 1007 / 24 / 1 | no |
| 11. [simonli357/t3code](https://github.com/simonli357/t3code/tree/881474b2) | behind a documented setting. Difficulty/stakes score-table model and effort routing covers Claude and Codex only; other providers require pinned choices. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | apps/server/src/allocation/modelDecision.ts; packages/contracts/src/modelRouting.ts. both: apps/server/src/allocation and associated UI; provider, persistence and orchestration files also change | with work. Adapt contracts, persistence and registration to the destination fork. | 2,094 | 173 / 11487 / 59 | no |
| 11. [Tanaykmr/t3code](https://github.com/Tanaykmr/t3code/tree/4402ffd4) | runs by default. Boat machine and bot persona/model/memory/routine configuration; real guest bootstrap remains unavailable. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | apps/web/src/components/settings/BoatEnvironmentsSettings.tsx. both: apps/server/src/boat; apps/server/src/bots; apps/server/src/board; apps/web/src/components/bots; apps/mobile/src/features/bots | with work. Adapt contracts, persistence and registration to the destination fork. | 171 | 137 / 2172 / 7 | no |
| 11. [YmSaki/t3codeJP](https://github.com/YmSaki/t3codeJP/tree/ce3dbb9a) | partial. PM caps, worktree/target rules and brief-size budgets; PM mode must be selected, not dollar budgeting. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | packages/shared/src/pmGuard.core.ts; packages/shared/src/workerBrief.core.ts. both: PM, worklog and MetaProject modules plus shared pure helpers; core RPC, migrations and orchestration files also change | with work. Adapt contracts, persistence and registration to the destination fork. | 486 | 208 / 3254 / 12 | no |
| 12. [1001-ai/1001-code](https://github.com/1001-ai/1001-code/tree/6cfc2b0d) | behind a documented setting. Configured team catalog selects project integrations, instructions and memory scope; catalog absent by default. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | packages/contracts/src/teamCatalog.ts. both: memory, agentsBoard and question-card modules plus fork scripts; core adapters, RPC and settings seams also change | with work. Adapt contracts, persistence and registration to the destination fork. | 247 | 164 / 2897 / 10 | no |
| 12. [adampeterhiggins/t3code](https://github.com/adampeterhiggins/t3code/tree/fd3e5aee) | behind a documented setting. Selectable stopAtSubscriptionLimit guard. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | packages/provider-core/src/server/SubscriptionLimitPolicy.ts. both: fork-maintenance scripts, threadTabs and threadLinkWatch modules; upstream client and orchestration files are also changed | with work. Adapt contracts, persistence and registration to the destination fork. | 1,102 | 561 / 341 / 1 | no |
| 12. [ArturLauche/t3code](https://github.com/ArturLauche/t3code/tree/94cf9f63) | behind a documented setting. Vendor/endpoint/region credential scoping. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | packages/cloud-runtime/src/credentialName.ts. both: packages/cloud-runtime and apps/server/src/cloud/runtime; provider drivers and settings integration also change | with work. Adapt contracts, persistence and registration to the destination fork. | 121 | 36 / 801 / 3 | no |
| 12. [ashakirzianov/pult](https://github.com/ashakirzianov/pult/tree/e3caddd) | runs by default. Per-channel model and context-rotation settings; schedules can be disabled by file. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | plugins/pult/src/stars/settings.ts. both: apps/pult; plugins/pult; apps/server/src/plugins | with work. Adapt contracts, persistence and registration to the destination fork. | 24,901 | 1035 / 581 / 2 | no |
| 12. [barrycarrjr/paperclip](https://github.com/barrycarrjr/paperclip/tree/1826713fac82915ea83cede9f555eabebd2ca99c) | partial. Queue defaults and configurable memory folders; synchronization requires a configured folder. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | server/src/services/work-queues.ts; server/src/services/memory-folder-sync.ts. both: memory and queue services, assistant UI and launcher folders; core Paperclip routes, schema and migrations are also changed | with work. Adapt contracts, persistence and registration to the destination fork. | 720 | 546 / 6491 / 220 | no |
| 12. [blockcast/paperclip](https://github.com/blockcast/paperclip/tree/868f1cf5) | partial. Plugin configuration adds external memory and integration controls; installation/activation prerequisites remain. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | packages/plugins/paperclip-plugin-gbrain/src/manifest.ts. both: vendor/paperclip-adapter-claude-k8s; packages/plugins/paperclip-plugin-linear; packages/plugins/paperclip-plugin-slack; packages/services/designer | with work. Adapt contracts, persistence and registration to the destination fork. | 1,276 | 6857 / 5688 / 139 | no |
| 12. [Yarden-zamir/t3code](https://github.com/Yarden-zamir/t3code/tree/bb864bce) | behind a documented setting. Cross-machine grants and circle settings depend on an external kitshn installation. | Record-only scope comparison; added settings runtime and inherited-baseline parity were not independently reopened. | apps/server/src/fork/kitshn/KitshnGrants.ts. both: apps/server/src/fork and fork scripts/components/contracts, with sidebar, terminal and orchestration hooks in upstream files | with work. Adapt contracts, persistence and registration to the destination fork. | 678 | 1409 / 9 / 0 | no |

### 9. agents used by role, and named agents with their own instructions and permissions across projects

Persistent bots go beyond the many task-local role labels. Everything was read and nothing run. Of
55 candidates, fourteen were reopened for this need; the others retain their checked entry depth and
provisional extraction assessment.

rohit3a/t3code and daniloskyrim/swarmcode jointly lead the persistent-bot approach. Both keep
instructions, home threads, project assignments and app grants. Their opened app-tool handlers are
byte-identical: listing and calls recheck grants, and read-only access depends on remote tool
annotations. Swarmcode rejects an explicit unassigned launch project only for nonempty assignment
lists. Rohit main-thread creation instead selects the first assignment or scratch project. An empty
list is not deny-all. These are application boundaries, not comprehensive harness or shell
containment.

almeidagabriel01/t3code resolves assistant policy every turn and keeps project scope; Grok native
read-only launch remains unconfirmed. krl-gr/upcomputer combines named, trigger-driven workers for
one or all projects with runtime ceilings checked against the initiating thread. Its permanent bots
each have one backing project. Nurozen/lecturn adds scope-aware rules and action-count budgets,
behind a switch defaulting off. CarsonJF/t3code restricts callers by origin, but its project scope
explicitly describes focus rather than a tool fence.

aiif/t3code leads reusable definition policy: project YAML overrides machine YAML and shipped
definitions, while server delegation checks cap depth, parallelism and child modes. jayleaton/ada
freezes profile revisions into threads; this is a profile, not full employee continuity. Many
remaining candidates supply stage prompts, pipeline roles or coordinator threads rather than
standing identities.

dave8284/paperclip takes a distinct workforce-assignment approach. Reusable employees bind to native
company agents; staffing rereads current owner membership, grants and token scope. Its setup and
company/accounting dependencies make it more entangled than a bot folder. Assignments do not create
universal cross-company authority.

The bot services generally sit in fork-owned server folders with hooks into upstream persistence,
contracts and orchestration. They require adaptation within T3, and a Rust server would reimplement
their policies. No record establishes the complete Paperclip combination of employee lifecycle,
governed permissions, instructions, budgets and company task assignment across this field.
Persistent memory or a named role alone supplies only part of that combination.

Measured on 2026-12-03, daniloskyrim/swarmcode has 207 own non-merge commits and 176 upstream
commits absent from ancestry; rohit3a/t3code has 170 and 461. Their last shared commits are dated
2026-12-02 and 2026-12-01 respectively. The shared dates are hash ancestry, not integration dates.
Their whole-fork modified/deleted upstream-path counts are 283 and 207. These measures describe
maintenance exposure, not proven compatibility; the functional comparison keeps their same-depth
implementation tied.

Among the four compared systems, pc provides the reference for this need.
pc:agents-org.agent-record; pc:pc-access-multiuser.agent-default-grants. Paperclip persists company
agents with roles, instructions, harness/model settings, budget and server-governed permission
grants across project assignments; non-CEO role labels alone confer no authority.

| Rank and source | Depth and implementation | What remains missing | Code and placement | Reuse | Upstream files changed (M+D) | Own non-merges / missing commits / shared age in days | Reopened for this need |
|---|---|---|---|---|---|---|---|
| 1. [daniloskyrim/swarmcode](https://github.com/daniloskyrim/swarmcode/tree/1d838111) | runs by default. Named bots retain instructions, projects and app grants. Explicit launch selection rejects unassigned projects only when assignments are nonempty; app tools recheck grants and annotations. | Comprehensive company governance and independent control of all harness tools; app-grant checks do not prove shell containment. | apps/server/src/bots; apps/server/src/mcp/toolkits/bots/apps.ts; apps/server/src/bots/BotThreadLauncher.ts. both: apps/server/src/agy; apps/server/src/bots; apps/server/src/r3; apps/web/src/components/swarm; scripts/agy | with work. Requires adapting fork contracts, persistence and runtime integration. | 283 | 207 / 176 / 1 | yes |
| 1. [rohit3a/t3code](https://github.com/rohit3a/t3code/tree/fe97f099) | runs by default. Persistent bots retain instructions, home threads, projects and app grants. Main-thread creation chooses the first assignment or scratch project; app tools recheck grants and annotations. | Comprehensive company governance and independent control of all harness tools; app-grant checks do not prove shell containment. | apps/server/src/bots; apps/server/src/mcp/toolkits/bots/apps.ts; apps/server/src/bots/BotThreadLauncher.ts. both: apps/server/src/bots; apps/server/src/r3; apps/web/src/components/bots; scripts/r3-* | with work. Requires adapting fork contracts, persistence and runtime integration. | 207 | 170 / 461 / 2 | yes |
| 2. [almeidagabriel01/t3code](https://github.com/almeidagabriel01/t3code/tree/e768e949) | runs by default. Native assistants retain instructions, scope and access settings; runtime policy is resolved each turn and MCP project scope is limited. | A company permission catalogue; Grok native read-only launch is unconfirmed and containment was not tested. | apps/server/src/assistants/AssistantRuntimePolicy.ts. both: assistants, kanban, decisions, memory, channels and forkUpdates, with device, chat, contracts and orchestration edited in place | with work. Requires adapting fork contracts, persistence and runtime integration. | 1,037 | 1816 / 6168 / 22 | yes |
| 2. [dave8284/paperclip](https://github.com/dave8284/paperclip/tree/1a35c9bc) | partial. Reusable employees map to company-native agents through workforce assignments; current owner membership, grants, token scope and target checks constrain staffing. | A universal cross-company agent authority; assignments preserve separate company agents and permissions, with operator package setup required. | server/src/services/agentos-workforce.ts. both: server/src/services/agentos-workforce.ts; server/src/routes/friday.ts; packages/db/src/schema/agentos_workforce.ts | entangled. Workforce authority depends on company-native agents, memberships, grants, assignment schema and accounting transactions. | 850 | 91 / 3211 / 40 | yes |
| 2. [krl-gr/upcomputer](https://github.com/krl-gr/upcomputer/tree/714b9ec5) | runs by default. Named workers retain role, model, instructions, runtime mode and triggers for one or all projects. Permanent bots have chats; worker starts respect the caller mode ceiling. | Company-level permissions and bot identities spanning projects; permanent bots each have one backing project. | packages/tasks-contracts/src/v1/agents.ts, packages/tasks-server/src/agents/, packages/tasks-server/src/bots/. both: packages/tasks-contracts, packages/tasks-server, packages/tasks-web, packages/computer-use-*, apps/web/src/product and product-surface folders in apps/web/src, apps/server/src/linkedProjects; hooks and changes in 1,242 upstream files | with work. Requires adapting fork contracts, persistence and runtime integration. | 1,329 | 1842 / 3633 / 14 | yes |
| 3. [aiif/t3code](https://github.com/aiif/t3code/tree/4b245b2d) | runs by default. Built-in named definitions and optional project-over-machine YAML supply instructions and delegation limits. Server checks depth, parallelism and child mode ceilings. | Persistent employee lifecycle and independent project/tool grant catalogue beyond delegation ceilings. | apps/server/src/agents/AgentRegistry.ts; apps/server/src/mcp/agentDelegationGuardrails.ts; apps/server/src/mcp/delegatedTaskModes.ts. both: agents, arena and personal-relay modules, with contracts, auth and orchestration edited in place | with work. Requires adapting fork contracts, persistence and runtime integration. | 310 | 108 / 3361 / 12 | yes |
| 3. [Nurozen/lecturn](https://github.com/Nurozen/lecturn/tree/ddbd34a8) | behind a documented setting. Opt-in Squires retain briefs, scope grants, action budgets and Allow/Ask-first rules; grant changes disable out-of-scope rules. | A general company employee lifecycle; Squires are off until explicitly enabled and their action-policy scope is narrower. | apps/server/src/squire. both: apps/server/src/squire; apps/server/src/stave; apps/server/src/threadDecisions; apps/server/src/contextual | with work. Requires adapting fork contracts, persistence and runtime integration. | 5,146 | 607 / 7305 / 32 | yes |
| 4. [CarsonJF/t3code](https://github.com/CarsonJF/t3code/tree/6e03afb9) | runs by default. Tots persist name, instructions, managed thread and scope. Caller-origin lists choose refusal or full, ask and read-only restrictions. | Enforced project scope; the declared scope is advisory, and trusted local callers default to full access. | packages/contracts/src/tots.ts. both: apps/server/src/tots, needsYou and companions; shared orchestration-v2, contracts and migration files also change | with work. Requires adapting fork contracts, persistence and runtime integration. | 377 | 207 / 96 / 1 | yes |
| 5. [affil-ai/t3code](https://github.com/affil-ai/t3code/tree/dbfc9da4) | partial. Named coordinators load shared root files and per-agent crew files. | Per-agent authorization separate from the ordinary thread runtime. | apps/server/src/firstmate/FirstmateHome.ts. both: apps/server/src/firstmate; apps/server/src/mcp/toolkits/firstmate; apps/web/src/components/firstmate; apps/web/src/components/agents; apps/web/src/components/work | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 185 | 414 / 6848 / 29 | no |
| 5. [ashakirzianov/pult](https://github.com/ashakirzianov/pult/tree/e3caddd) | partial. Stars keep editable instructions and channel transcripts and can launch threads across projects. | Per-Star authorization; inherited modes and plugin activation limits remain. | plugins/pult/src/stars. both: apps/pult; plugins/pult; apps/server/src/plugins | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 24,901 | 1035 / 581 / 2 | no |
| 5. [averwastaken/t3code](https://github.com/averwastaken/t3code/tree/edc22287) | partial. Persistent file-backed bots carry instructions; provenance checks govern admission to bot tools. | Comprehensive harness authorization beyond the bot-tool admission boundary. | apps/server/src/peeps/identity.ts. both: apps/server/src/peeps, web bot files and peeps tooling; declared hooks remain in upstream files | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 20 | 64 / 346 / 1 | no |
| 5. [cosmtrek/t3code](https://github.com/cosmtrek/t3code/tree/32fbd783) | behind a documented setting. Created bots rebuild role, notebook, memory and notes into wake packets; approved role changes survive rotation. | A company-wide permission catalogue; worker read-only directions in the packet are instructions. | apps/server/src/fork/bot/packet.ts. both: apps/server/src/fork/{bot,inbox,channels} and small server/client seams, with branding and theme edits in upstream files | with work. Requires adapting fork contracts, persistence and runtime integration. | 82 | 116 / 2108 / 7 | yes |
| 5. [d3labs-dev/t3code](https://github.com/d3labs-dev/t3code/tree/11d16763) | runs by default. Persistent native threads receive named bot profiles, instructions, SOUL, NOW, MEMORY and shared skills. | An independently governed per-agent project/tool permission catalogue. | apps/server/src/bots/BotHarnessProfile.ts. both: apps/server/src/bots and web/mobile bot folders, plus orchestrator, scheduler, projections and contracts edited in place | with work. Requires adapting fork contracts, persistence and runtime integration. | 430 | 1167 / 408 / 2 | yes |
| 5. [declancowen/elysia](https://github.com/declancowen/elysia/tree/43a0d61d) | partial. Claude-only persistent agents keep a thread and memory folder and can be mentioned across projects. | Independent per-agent tool permissions; the company-specific Claude gateway limits portability. | apps/server/src/orchestration-v2/PersistentAgents.ts; packages/provider-core/src/server/runtimeInstructions.ts. both: tasks, pages, Elysia provider and agent modules, with chat, runtime policy, contracts and migrations edited in place | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 6,154 | 199 / 581 / 2 | no |
| 5. [imlukef/cue](https://github.com/imlukef/cue/tree/40336d9e) | partial. Named bots retain instructions, one backing project and an allowed-project list; memory spans permitted work. | A general independently governed identity and tool-permission guarantee beyond the recorded project list. | packages/tasks-contracts/src/v1/bots.ts. both: packages/tasks-* and product feature modules, with named hooks in upstream server and client | with work. Requires adapting fork contracts, persistence and runtime integration. | 1,487 | 35 / 2108 / 7 | yes |
| 5. [opencoredev/akeru-bot](https://github.com/opencoredev/akeru-bot/tree/fa9b8a25) | partial. Persistent bots carry models and built-in tool policies with risk-class decisions and tool overrides. | Wired person/schedule principals and connector-policy enforcement; contract declarations alone do not cover connector tools. | packages/contracts/src/botPermissions.ts. both: apps/server/src/memory, routines, channels, usage and provider/mastra, plus contracts and orchestration files edited in place | with work. Requires adapting fork contracts, persistence and runtime integration. | 2,727 | 311 / 13412 / 99 | yes |
| 5. [ryoku-dev/hyakki](https://github.com/ryoku-dev/hyakki/tree/ff6cba17) | partial. Profiles and team rooms associate native threads with profile memory and library policy. | Fully audited memory activation and a general independent per-agent permission catalogue; the library defaults public. | apps/server/src/yokai/YokaiTeamRoom.ts; packages/contracts/src/library.ts. both: Yokai/library and picker modules, plus widespread renamed contracts and custom migrations in upstream files | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 6,543 | 570 / 2303 / 8 | no |
| 5. [sollaholla/sollacode](https://github.com/sollaholla/sollacode/tree/30acae57) | partial. Named local agents keep a durable chat, purpose and editable rules. | Independent permissions beyond native thread modes; local agents are not isolated virtual machines. | apps/server/src/vm. both: apps/server/src/vm; apps/server/src/orchestrator; apps/server/src/provider/mcpBridge; apps/web/src/components/agents | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 1,359 | 952 / 14041 / 127 | no |
| 5. [Tanaykmr/t3code](https://github.com/Tanaykmr/t3code/tree/4402ffd4) | partial. Persistent personas retain allowed projects; bot MCP policies restrict private chats and require permitted cross-project worktree delegation. | Independent bot permission catalogues beyond operator, DM origin and thread modes. | apps/server/src/mcp/BotMcpPolicy.ts; apps/server/src/bots/botStore.ts. both: apps/server/src/boat; apps/server/src/bots; apps/server/src/board; apps/web/src/components/bots; apps/mobile/src/features/bots | with work. Requires adapting fork contracts, persistence and runtime integration. | 171 | 137 / 2172 / 7 | yes |
| 6. [19wburnett/t4](https://github.com/19wburnett/t4/tree/1d1b28fe) | partial. Project employee records store roles and instructions; hosted-agent queues run ordinary threads. | Cross-project identity and per-employee authorization; collections and channels are advisory. | packages/shared/src/companyTeam.ts. both: apps/server/src/companyBrain, companyChannels, connectors, packages/provider-agent-bridge, apps/web/src/components/companyHub; central RPC, auth and orchestration files also change | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 336 | 36 / 7529 / 33 | no |
| 6. [andrewcai8/t3code](https://github.com/andrewcai8/t3code/tree/e9979de0) | partial. Home and groups retain editable instructions and notes across projects. | Independent per-agent permissions; Home uses full access. | apps/server/src/home. both: apps/server/src/environmentControl; apps/server/src/home; apps/web/src/cloud; packages/client-runtime/src/cloud; scripts/cloud | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 531 | 867 / 233 / 1 | no |
| 6. [audelgado/t3code.per](https://github.com/audelgado/t3code.per/tree/313778b1) | partial. Cross-project profiles prefix prompts and select model and mode defaults through a separate Command Center. | Persistent employee lifecycle and independent per-agent authorization. | plugins/command-center/server/profiles.ts. in folders of its own: plugins/command-center; upstream server access is through its protocol adapter | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 0 | 44 / 10636 / 50 | no |
| 6. [Axl47/annex](https://github.com/Axl47/annex/tree/b394f173) | partial. Persistent Familiar channels carry planning instructions. | Enforced planning-only permissions; channels default to full access. | apps/server/src/annex/familiar/FamiliarService.ts. both: apps/server/src/annex, annex and web Annex components; small registration seams remain in upstream files | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 102 | 63 / 334 / 1 | no |
| 6. [ekenozlu/t3code-local](https://github.com/ekenozlu/t3code-local/tree/3decba8f) | partial. Configured saved profiles apply instructions and native runtime modes to delegated threads. | Per-tool/file permission lists and persistent employee lifecycle beyond profiles. | apps/server/src/mcp/delegatedTaskModes.ts. both: commandCenter, operations and settings modules, with delegation, peer launching, RPC and sidebar integration in upstream files | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 141 | 16 / 5194 / 20 | no |
| 6. [jacksondr5/j5code](https://github.com/jacksondr5/j5code/tree/bbfc3dae) | partial. Default personas select instructions, access mode and model fallback. | Persistent cross-project employee memory and a separate permission catalogue. | apps/server/src/j5/agents/agentPersonaLibrary.ts. both: apps/server/src/j5 and client j5 folders, plus numbered integration cases in upstream files | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 4,355 | 2498 / 6876 / 30 | no |
| 6. [jayleaton/ada](https://github.com/jayleaton/ada/tree/08273f91) | runs by default. Named profile revisions freeze instruction and skill content on each thread with effective-setting provenance. | Persistent employee continuity and per-agent project/tool grants beyond a thread profile. | packages/contracts/src/agentProfile.ts; packages/contracts/src/settings.ts. both: apps/server/src/threadTask, packages/mcp-gateway, apps/web/src/components/agents and Migrations/fork; shared settings and orchestration files also change | with work. Requires adapting fork contracts, persistence and runtime integration. | 1,993 | 3805 / 2108 / 7 | yes |
| 6. [RobertScholey98/Satellite_T3](https://github.com/RobertScholey98/Satellite_T3/tree/429f64d0) | partial. Shared git definitions describe role agents; assignment team snapshots retain copies. | Automatic definition synchronization, persistent cross-project runtime identity and independent permissions. | apps/server/src/factory/config/FactoryConfigRepo.ts. both: apps/server/src/factory, web Factory components and factory config; shared contracts and registration files also change | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 379 | 346 / 8399 / 38 | no |
| 7. [13kparkin/t3code](https://github.com/13kparkin/t3code/tree/7c347587) | partial. Per-board orchestrators use editable role prompts and model settings. | Persistent identities across projects and enforced per-agent grants. | apps/board/src/orchestrator. in folders of its own: apps/board; standards | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 5 | 750 / 1158 / 4 | no |
| 7. [ai-escape/t3code](https://github.com/ai-escape/t3code/tree/6804c0b5) | partial. Standing project threads keep role briefs, trigger state and handoff records. | Cross-project named identity and independent agent permissions. | apps/server/src/t4/T4Roles.ts. both: apps/server/src/t4; apps/server/src/mcp/toolkits/t4; docs/t4 | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 134 | 194 / 2108 / 7 | no |
| 7. [artembatutin/foredeck-t3code](https://github.com/artembatutin/foredeck-t3code/tree/9403ba0e) | partial. Project Factory settings define planner, author and reviewer models and prompt overrides. | Persistent agents spanning projects with independently governed permissions. | packages/contracts/src/fd/factory/schemas.ts. both: src/fd feature folders in server, client and shared packages; exact upstream integration paths are declared in scripts/fd/integration-files.json | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 529 | 302 / 118 / 1 | no |
| 7. [awtprod/t3-code](https://github.com/awtprod/t3-code/tree/03358f2) | partial. Each configured Space can enable an agent with instructions and scoped capabilities. | Persistent cross-project identity; private Space setup and explicit enablement are required. | apps/server/src/command-center/SpaceAgent.ts. both: apps/server/src/command-center, packages/command-center-core and fork migrations; shared provider and orchestration files also change | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 845 | 638 / 8056 / 35 | no |
| 7. [breakthebeta/t3codefold](https://github.com/breakthebeta/t3codefold/tree/95230609) | partial. Optional Factory Commander uses role capsules after enabling Factory, selecting its model and starting it. | Persistent named employees across projects; the role split is narrower. | apps/server/src/factory/FactorySeams.ts. both: apps/server/src/factory and client-runtime fleet/herdr modules; shared contracts and orchestration seams also change | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 494 | 2507 / 3122 / 11 | no |
| 7. [brentkelly/t3o](https://github.com/brentkelly/t3o/tree/624701c1) | partial. Board stages configure prompts, model choices and runtime modes. | Persistent named identities spanning projects and their own permission catalogue. | apps/server/src/board/stageExecutor.ts. both: apps/server/src/board; apps/web/src/board; apps/server/src/mcp/toolkits/board; scripts/t3o-* | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 228 | 482 / 2108 / 7 | no |
| 7. [camie-ace/kamicode](https://github.com/camie-ace/kamicode/tree/e62118a0) | partial. Workflow-local roles carry labels, prompts and model choices. | Persistent cross-project employee identities and their own grants. | packages/contracts/src/kamiWorkflow.ts. both: apps/collab-server, apps/server/src/sharedProjects and provider-waterfall code; shared orchestration, settings and contract files also change | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 486 | 173 / 3950 / 15 | no |
| 7. [cristian0101/nebula](https://github.com/cristian0101/nebula/tree/e224f6ce) | partial. Mission tasks label architect, scout, builder, tester, reviewer and integrator roles. | Persistent cross-project employees and separate identity memory. | packages/contracts/src/orchestration.ts. both: apps/server/src/orchestration task, mission and integration services, packages/shared helpers; core event contracts and projections also change | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 237 | 141 / 13504 / 104 | no |
| 7. [cxdywhb/t3code](https://github.com/cxdywhb/t3code/tree/100b617d) | partial. Configured review presets select pipeline reviewer roles. | Persistent agents with independent identities and cross-project permissions. | packages/contracts/src/prReview.ts. both: apps/server/src/prReview, issueAutomation and provider resource helpers; adapters, runtime policy and migrations also change | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 473 | 104 / 125 / 1 | no |
| 7. [DIGIMONDO-GmbH/t3code](https://github.com/DIGIMONDO-GmbH/t3code/tree/fc82c569) | partial. Pipeline steps select models, skills and capped runtime permissions. | Persistent cross-project named-agent identities. | packages/contracts/src/pipeline.ts. both: pipelines, PipelineSchema and host-admission modules, with MCP, sidebar, mobile and issue services edited in place | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 295 | 119 / 1123 / 4 | no |
| 7. [emanuele-web04/synara](https://github.com/emanuele-web04/synara/tree/240c0550) | partial. Enabled hub coordinators use replaceable playbooks and workers across linked repositories. | Persistent named employees; role and authority labels do not enforce access control. | apps/server/src/projectAgent, apps/server/src/projectAgent/hubContextPacket.ts. both: apps/api, apps/analytics, apps/profiles, packages/profile-ui, apps/server/src/projectAgent, apps/server/src/agentGateway, apps/server/src/automation, apps/server/src/externalMcp, apps/server/src/pullRequestAutoFix, apps/server/src/todo | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 503 | 3942 / 15142 / 254 | no |
| 7. [nidao003/lunacode](https://github.com/nidao003/lunacode/tree/810711ee) | partial. Optional FlowSpec steps configure local bot roles and execution modes. | Persistent agents outside a flow with cross-project identity and grants. | packages/contracts/src/workflowFlow.ts. both: apps/server/src/workflows/flow, flow MCP tools, web workflow UI and services/lunacode-connect; shared contracts also change | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 334 | 23 / 1476 / 5 | no |
| 8. [1001-ai/1001-code](https://github.com/1001-ai/1001-code/tree/6cfc2b0d) | partial. Fixed Inbox and Voice assistant kinds carry instructions. | General user-created persistent employees with per-agent project and tool grants. | apps/server/src/inboxAgent/InboxAgent.ts; packages/contracts/src/lockedAgents.ts. both: memory, agentsBoard and question-card modules plus fork scripts; core adapters, RPC and settings seams also change | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 247 | 164 / 2897 / 10 | no |
| 8. [9thlevelsoftware/legioncode](https://github.com/9thlevelsoftware/legioncode/tree/6678f169) | partial. Rust board stage roles restrict proposal kinds. Built Rust selection is required. | Persistent cross-project employees and independent permissions; stage roles are narrower. | rust/crates/legion-cli/src/serve/mcp_workflow_board_role.rs. both: rust; apps/web/src/components/workflow-board; apps/mobile/src/features/workflow-board | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 6,024 | 68 / 3657 / 14 | no |
| 8. [amartuvshins0404/t3code](https://github.com/amartuvshins0404/t3code/tree/828eae91) | partial. One master thread gathers notices and keeps small key/value memory. | Arbitrary persistent employees, role definitions and independent per-agent grants. | apps/server/src/masterAgent/MasterAgentWatch.ts. both: team, masterAgent and project-board modules, with relay, auth, usage and RPC wiring in upstream files | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 811 | 194 / 4045 / 16 | no |
| 8. [dascapytal1559/t3code](https://github.com/dascapytal1559/t3code/tree/05b7eda2) | partial. Worker replies route to an outside coordinator over native threads. | A persistent named-agent model inside this repository. | packages/client-runtime/src/crewReply.ts. both: liveMarkdown and fork components, with usage, orchestration, MCP, contracts and chat files edited in place | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 613 | 458 / 546 / 2 | no |
| 8. [failedindustry/failedharness](https://github.com/failedindustry/failedharness/tree/a3be9406) | partial. Explicitly opened coordinator threads receive fixed project prompts. | Editable persistent cross-project employee identities and agent-specific permissions. | apps/server/src/project/ProjectCoordinator.ts. both: apps/server/src/review; apps/server/src/harness; apps/server/src/voiceCall; apps/web/src/components/pullRequest/packet | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 166 | 20 / 1795 / 6 | no |
| 8. [incognitojam/styal](https://github.com/incognitojam/styal/tree/4d8bd8b3) | partial. An optional project coordinator uses one native thread; Labs coordination defaults off. | Persistent cross-project employee identity and independent grants. | apps/server/src/orchestration-v2/ProjectCoordinator.ts. both: product report modules and fork migration files, with ChatView, Sidebar and orchestration files edited in place | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 15,613 | 9703 / 13388 / 97 | no |
| 8. [scuttletoby/t3code](https://github.com/scuttletoby/t3code/tree/7ddcf887) | partial. Optional assistant/orchestrator thread pointers and tool profiles define working roles. | Persistent named-agent continuity and memory. | apps/server/src/fork/threadRolesTool.ts; docs/fork/assistant.md. both: apps/server/src/fork, slots, usage pacing and fork-kit; declared upstream seams remain | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 147 | 931 / 546 / 2 | no |
| 8. [simonli357/t3code](https://github.com/simonli357/t3code/tree/881474b2) | partial. Master/worker thread roles inherit a permission ceiling. | Persistent named identities with their own standing instructions. | apps/server/src/orchestration/WorkerControls.ts. both: apps/server/src/allocation and associated UI; provider, persistence and orchestration files also change | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 2,094 | 173 / 11487 / 59 | no |
| 8. [Tevin2119/t3code](https://github.com/Tevin2119/t3code/tree/97eeefa6) | partial. Configured discussion seats carry roles after the delivery feature is enabled. | Established public persistent identities; delivery defaults off and the private engine was not read. | apps/server/src/delivery/NativeTeamChat.ts. both: apps/server/src/delivery, apps/web/src/components/delivery and sync scripts; core provider and orchestration files also change | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 450 | 610 / 37 / 1 | no |
| 8. [YmSaki/t3codeJP](https://github.com/YmSaki/t3codeJP/tree/ce3dbb9a) | partial. PM/worker threads select repository roles through dispatch guards. | Persistent named employees and independent cross-project permission catalogues. | packages/shared/src/pmGuard.core.ts. both: PM, worklog and MetaProject modules plus shared pure helpers; core RPC, migrations and orchestration files also change | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 486 | 208 / 3254 / 12 | no |
| 9. [christinoleo/t3code](https://github.com/christinoleo/t3code/tree/719eef6e) | partial. Optional Factory skills describe worker and reviewer roles. | Persistent named identities or role-specific authorization; the supplied roles are instruction protocols. | workflow/skills/ak/maestro-reviewer/SKILL.md. both: apps/server/src/factory and sourceUpdate, with Workflows, RPC and sidebar integration | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 208 | 152 / 799 / 3 | no |
| 9. [codeseys-labs/t3factory](https://github.com/codeseys-labs/t3factory/tree/69c8f210) | partial. Project orchestrator skills and workflow settings select role models. | Persistent employees and enforced role grants; stated grants are prompt instructions. | factory/skills/t3factory-orchestrator/SKILL.md. both: factory; apps/server/src/factory; apps/web/src/factory; evals/factory-pack | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 23 | 49 / 2399 / 8 | no |
| 9. [collissimo/t3code](https://github.com/collissimo/t3code/tree/1ea1d57f) | partial. Opt-in orchestrator and worker modes inject different instructions. | Persistent identities and independent permissions. | packages/shared/src/orchestratorMode.ts; packages/provider-core/src/server/orchestratorModeInstructions.ts. both: apps/server/src/sim, SIM MCP tools and fork scripts; adapters, settings and orchestration seams also change | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 144 | 117 / 9 / 0 | no |
| 9. [drenkas/sigma-t3](https://github.com/drenkas/sigma-t3/tree/1a23a5f3) | partial. Saved team roles hold several model targets; coordinator instructions request fanout. | Enforced multi-child orchestration and persistent named identity; planning and review independence remain prompt rules. | packages/contracts/src/settings.ts; apps/server/src/orchestration-v2/TeamRoles.ts. both: TeamRoles, SigmaMigrations and graph modules, with settings, branding and upstream integration edited in place | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 367 | 104 / 610 / 2 | no |
| 9. [e-kotov/t3code](https://github.com/e-kotov/t3code/tree/52e65fae) | partial. Configured CI resolver uses fresh fixer, reviewer and follow-up instruction roles. | Persistent named employees and a general cross-project permission model. | scripts/claude-sync.sh. both: scripts/fork-* manifests and guards, fork-owned tests; upstream source mounts are budgeted per file | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 322 | 1007 / 24 / 1 | no |
| 9. [ScriptedAlchemy/t3code](https://github.com/ScriptedAlchemy/t3code/tree/8c8e9dfb) | partial. Role pools and panels turn advertised models into prompt targets. | Enforced spawn roles, persistent employees and independent permissions. | apps/server/src/pstack/pstackModels.ts. both: packages/pstack; apps/server/src/project/knowledge; apps/server/src/modelEvaluations; native/project-memory | with work. Provisional from the checked account; need-specific extraction dependencies were not reopened. | 1,022 | 891 / 1121 / 4 | no |

### 10. several people using one instance

Everything was read and nothing run. J5code has the broadest added person-scope machinery among
these T3 forks: configured people hold access levels, changes coordinate device sessions, reduced
access renews sessions and added scopes can propagate live. It requires J5 Connect enrollment. Its
sharing, persistence and session renewal are coupled; lifting it needs those pieces together.

Paperclip forks start with a fuller membership model. Delegra adds employee-private task boundaries
extending to runs, artifacts and costs, with explicit audit access. Dave8284's portfolio/workforce
service rechecks durable company memberships and scoped tokens rather than treating a portfolio link
as permission. These are additions to inherited company access, not newly invented sign-in systems.
Their configured deployments and isolation were not exercised.

T4 provides member pairing, server-stamped ownership and message authorship. A member may change
threads their sessions started; agents and terminals still run as the machine owner. U3code instead
puts memberships and workflow gates in a separate hub, leaving every person's executor local.
Campfire uses configured Google OIDC and an email allowlist for shared discussions, without an
established role hierarchy.

Sharing alone is narrower. Amartuvshins0404 filters thread/project access across separately hosted
machines. Kamicode adds hosted membership and conversation snapshots, but shared-token callers
self-assert identity headers and agent execution stays local. Wardmote's public issue links offer
live viewing on inherited Paperclip sign-in/memberships. Guest scopes in aiif are not named-person
company membership. Patroza's interactive map claims provide attribution without reliable personal
authentication. Aorwall supplies client browse contracts, while its separate backend was not read.

Yarden-zamir's kitshn provider gates sessions on the same T3 server, maps app/thread access levels
and tracks grant loss for revocation. It belongs with same-server scoped access, ahead of
separate-executor sharing. External identity is required; its daemon and live authorization remain
untested, and native accounts are not added. Lunacode's relay, Dyurinov's personal-machine gateway
and Type-Delta's per-OS-account backend routing do not establish one shared application state. The
last two retain a tied rank. Yarden's source bb864bce differs from measured head fa6902af; file
totals describe the measured head.

Measured on 2026-12-03, J5code has 2,498 own non-merge commits and lacks 6,876 upstream commits,
last shared November 3. T4 has 36 and 7,529, last shared October 31. Delegra has 357 and 493
Paperclip commits lacking, last shared November 19; Dave's fork has 91 and 3,211, last shared
October 24. Shared-commit days do not establish integration dates.

The fuller reference is Paperclip's accounts, human invites, company roles and scoped grants. Forks
inheriting it keep those capabilities; this comparison distinguishes their added access behavior. No
inspected path proves isolation, security or complete authorization coverage.

Among the four compared systems, Paperclip provides the reference for this need.
pc:pc-access-multiuser.human-invites; pc:pc-access-multiuser.permission-grants. Signed-in people
join a company by invite with a role and optional scoped permission grants; routes ask the
authorization service (curated.jsonl; server/src/routes/access.ts and
packages/shared/src/constants.ts).

| Rank and source | Depth and implementation | What remains missing | Code and placement | Reuse | Upstream files changed (M+D) | Own non-merges / missing commits / shared age in days | Reopened for this need |
|---|---|---|---|---|---|---|---|
| 1. [jacksondr5/j5code](https://github.com/jacksondr5/j5code/tree/bbfc3dae) | behind a documented setting. Configured J5 people hold scope levels over T3 device sessions; narrowed access renews sessions and access additions can propagate live. | J5 Connect enrollment required; no live multi-person isolation trial or complete Paperclip governance parity. | apps/server/src/j5/sharing/Access.ts. both: apps/server/src/j5 and client j5 folders, plus numbered integration cases in upstream files | entangled. Scope changes coordinate device sessions, renewal transactions, peer protocol and sharing persistence. | 4,355 | 2498 / 6876 / 30 | yes |
| 2. [hrygo/delegra](https://github.com/hrygo/delegra/tree/9ad3baac) | behind a documented setting. Configured private expert ACLs restrict tasks and associated runs, artifacts and cost records to initiating employees or explicit audit access, alongside inherited company memberships. | Fresh-install activation and live isolation are untested; inherited company access is not a new fork capability. | server/src/services/employee-expert-acl.ts. both: employee-expert services, .delegra policy and deploy/k8s, with core routes, auth and migration 0501 integration | with work. Adapt contracts, persistence and registration to the destination fork. | 185 | 357 / 493 / 14 | yes |
| 3. [dave8284/paperclip](https://github.com/dave8284/paperclip/tree/1a35c9bc) | partial. Portfolio workforce services retain native company admission, refresh durable memberships and grants, and bind staffing authority to responsible users. | Portfolio setup required; no live cross-company isolation trial or newer-upstream parity established. | server/src/services/agentos-workforce.ts. both: server/src/services/agentos-workforce.ts; server/src/routes/friday.ts; packages/db/src/schema/agentos_workforce.ts | with work. Adapt contracts, persistence and registration to the destination fork. | 850 | 91 / 3211 / 40 | yes |
| 4. [19wburnett/t4](https://github.com/19wburnett/t4/tree/1d1b28fe) | runs by default. Member-paired sessions stamp thread ownership and message authors server-side; member changes are limited to threads their sessions started. | Agents and terminals retain machine-owner authority; no OS isolation or full Paperclip role/grant model. | apps/server/src/orchestration-v2/ThreadManagementService.ts; apps/server/src/auth/EnvironmentAuth.ts. both: apps/server/src/companyBrain, companyChannels, connectors, packages/provider-agent-bridge, apps/web/src/components/companyHub; central RPC, auth and orchestration files also change | with work. Adapt contracts, persistence and registration to the destination fork. | 336 | 36 / 7529 / 33 | yes |
| 5. [Yarden-zamir/t3code](https://github.com/Yarden-zamir/t3code/tree/bb864bce) | partial. External kitshn identity levels gate sessions on the same T3 server; grant-backed sessions are tracked and revoked when access is lost. | External daemon trust and live authorization are not confirmed; native person accounts are absent. Same-server grant checks are source-only. | apps/server/src/fork/kitshn/KitshnGrants.ts; apps/server/src/fork/kitshn/kitshnGrantRules.ts; apps/server/src/auth/EnvironmentAuth.ts; apps/server/src/server.ts. both: apps/server/src/fork and fork scripts/components/contracts, with sidebar, terminal and orchestration hooks in upstream files | with work. Grant provider, external daemon protocol, session store and authentication hooks must move together. | 678 | 1409 / 9 / 0 | yes |
| 6. [0xJean/u3code](https://github.com/0xJean/u3code/tree/2077d208) | behind a documented setting. Hub memberships and role-checked gates share coordination; each user retains their own T3 executor. | Hub deployment, connection and JWT secret required; users retain separate T3 executors instead of one shared coding-agent server. | infra/hub/src/routes/workspaces.ts. both: infra/hub, packages/hub-contracts and Cockpit/teamHub folders, with RPC, command palette and branding changes in upstream files | with work. Adapt contracts, persistence and registration to the destination fork. | 464 | 25 / 1278 / 5 | yes |
| 7. [astraly-labs/campfire](https://github.com/astraly-labs/campfire/tree/2dfa3bcf) | behind a documented setting. Google-gated discussion and command attribution; no RBAC. | Google OIDC and allowed users require setup; no RBAC or measured shared-state/restart behavior. | apps/server/src/auth/GoogleOidc.ts; apps/web/src/sidethread. both: apps/server/src/presence, apps/server/src/provider/host, apps/web/src/sidethread, inbox and collaboration, ops/macos; central orchestration and RPC files also change | with work. Adapt contracts, persistence and registration to the destination fork. | 145 | 73 / 14027 / 126 | yes |
| 8. [amartuvshins0404/t3code](https://github.com/amartuvshins0404/t3code/tree/828eae91) | partial. Owner must enable sharing; each machine remains a separate server. | Sharing must be enabled; machine-local servers remain distinct and relay/auth service setup is separate. | apps/server/src/team/TeamMemberAccess.ts. both: team, masterAgent and project-board modules, with relay, auth, usage and RPC wiring in upstream files | with work. Adapt contracts, persistence and registration to the destination fork. | 811 | 194 / 4045 / 16 | yes |
| 9. [camie-ace/kamicode](https://github.com/camie-ace/kamicode/tree/e62118a0) | partial. Hosted membership and conversation snapshots; agent execution stays local and identity headers are self-asserted. | Collaboration is opt-in; shared-token callers self-assert identity headers and execution stays local. | apps/collab-server/src/sharedProjects.ts; apps/collab-server/src/auth.ts. both: apps/collab-server, apps/server/src/sharedProjects and provider-waterfall code; shared orchestration, settings and contract files also change | with work. Adapt contracts, persistence and registration to the destination fork. | 486 | 173 / 3950 / 15 | yes |
| 10. [tickernelz/wardmote](https://github.com/tickernelz/wardmote/tree/e120e1c9) | runs by default. Public issue share links with live updates and web push notifications, on upstream's memberships and sign-in; no feature flag found on the share route. | Public share links add viewing rather than new member roles; company sign-in and memberships are inherited. | server/src/routes/public-issue-share.ts; server/src/services/notifications. both: folders of its own packages/adapters/omp-local, server/src/services/openwa, apps/local-browser, server/src/services/terminal, ui/public/pixels, doc/upstream-sync; and 5,074 upstream files changed in place | with work. Adapt contracts, persistence and registration to the destination fork. | 7,192 | 1487 / 3832 / 53 | yes |
| 11. [aiif/t3code](https://github.com/aiif/t3code/tree/4b245b2d) | partial. Configured guest sessions use limited scopes; not named-person team membership. | Guest-scoped sessions are not named-person team memberships; relay setup remains separate. | apps/server/src/auth/personalGuestPolicy.ts. both: agents, arena and personal-relay modules, with contracts, auth and orchestration edited in place | with work. Adapt contracts, persistence and registration to the destination fork. | 310 | 108 / 3361 / 12 | no |
| 12. [nidao003/lunacode](https://github.com/nidao003/lunacode/tree/810711ee) | partial. Optional connect service has user accounts/admin quotas; agent server remains single-owner. | Optional relay accounts and quotas do not make the single-owner agent server collaborative. | services/lunacode-connect/src/adminRoutes.ts. both: apps/server/src/workflows/flow, flow MCP tools, web workflow UI and services/lunacode-connect; shared contracts also change | with work. Adapt contracts, persistence and registration to the destination fork. | 334 | 23 / 1476 / 5 | no |
| 13. [dyurinov/t3code](https://github.com/dyurinov/t3code/tree/5b0b4b53) | partial. Gateway admits each person to their own machines; no shared team instance or roles. | Company-specific gateway admits users to individual machines, without one shared team state or application role model. | infra/asana-connect. both: apps/server/src/devbox; apps/web/src/components/devbox; infra/asana-connect | with work. Adapt contracts, persistence and registration to the destination fork. | 167 | 94 / 0 / 0 | no |
| 13. [Type-Delta/t3code](https://github.com/Type-Delta/t3code/tree/2638a4e3) | partial. Optional shared installation and port; separate stock backend/database per OS account, not one collaborative application instance. | Administrator setup required; each OS account has a separate backend/database, with no shared application state. | apps/server/src/gateway/gatewayHelper.ts. both: apps/server/src/gateway and checkpointing modules, with desktop IPC, web connection settings, contracts and client authorization edited in place | with work. Adapt contracts, persistence and registration to the destination fork. | 572 | 190 / 1069 / 3 | no |
| 14. [patroza/t3code](https://github.com/patroza/t3code/tree/322fe0a3) | partial. Attribution and admission gates; interactive map claims are not authenticated personal identities. | Interactive map claims can impersonate another mapped person; attribution is not personal authentication. | packages/contracts/src/identity.ts. both: apps/discord-bot; apps/vscode; apps/server/src/jira; apps/server/src/github; apps/server/src/identity | with work. Adapt contracts, persistence and registration to the destination fork. | 92 | 64 / 283 / 1 | yes |
| 15. [aorwall/t3code](https://github.com/aorwall/t3code/tree/f455503f) | partial. Client contracts for ownership and browsing; backend enforcement not read. | Only client browse/ownership contracts are present here; separate backend enforcement was not read. | packages/contracts/src/threadBrowse.ts. both: apps/web/src/fork, docs/fork and .agents/skills/fork-upstream-merge; shared client and contract files also change | with work. Adapt contracts, persistence and registration to the destination fork. | 2,346 | 269 / 1101 / 3 | yes |

### 11. counting tokens and cost for each task

Everything was read and nothing run. brentkelly/t3o goes furthest in card accounting: turns map
through linked/delegated threads to card and step rows, deduplicate on ingestion and retain priced
micro-dollar totals with unpriced, missing and partial markers. The opened pricing path passes no
provider-reported dollar amount; its reported label does not establish reported card charges. The
separate board store and pure pricing functions are useful boundaries, but gateway signals and
transactional cursors need integration.

RobertScholey98/Satellite_T3 stores ended-assignment statistics by team, role, model and member. Its
aggregate cost can omit unpriced model amounts, so it is not a complete billed total.
almeidagabriel01/t3code has a smaller linked-card aggregator that returns null dollars for
incomplete usage or unknown rates, but excludes subagent threads. legioncode exposes partial
stage-run token rows without a complete dollar ledger.

Thread pricing is more common than task accounting. 1001-ai/1001-code follows subagent families and
substitutes available Cursor dashboard bills; unreadable children remain a limit. awtprod/t3-code
retains turn-component price provenance. weavewing prices main and native-subagent usage per
provider instance and has configured automation budgets. akeru-bot has a bot/turn ledger. These
remain different units from a board task. esveo, styal, collissimo, lunacode and sollacode offer
narrower thread totals or displays; equal-scope records share ranks.

charliefq/random-base3router has opt-in task-tree brakes, but production pricing remains unverified:
dollar admission checks the synthetic verified-price path. Asynchronous interrupt requests establish
no real-time spend ceiling. Other forks add member/job tokens, provider-credit readers, allocation
measurements, origin attribution or unwired schema. None of those alone is a task-dollar ledger.

Measured on 2026-12-03, t3o has 482 own commits excluding merges and lacks 2,108 upstream commits,
with last shared hash dated 2026-11-26. Satellite has 346 and 8,399, shared 2026-10-26;
almeidagabriel01 has 1,816 and 6,168, shared 2026-11-11. These are ancestry measurements, not
integration dates or release-target freshness. Whole-tree M/D counts accompany every row and include
non-source files; they are not this feature's footprint.

Paperclip supplies the fullest comparator: issue-linked events, pricing status, idempotent
settlement, issue-tree totals, accounting repair and reconciliation. No read fork establishes that
entire combination. Estimates are not verified subscription bills. Frozen candidate coverage is not
exhaustive; unopened candidates retain their checked records and cannot support new source claims.
Accuracy, activation and portability remain untested.

Among the four compared systems, Paperclip provides the reference for this need.
pc:pc-costs-budgets.run-cost-ledger; exactly-once-settlement; cost-status-provenance;
pc:issues-projects-goals.tree-cost-summary. Issue-linked cost events retain usage and pricing
status, settle runs idempotently and aggregate issue trees, with accounting repair and
reconciliation.

| Rank and source | Depth and implementation | What remains missing | Code and placement | Reuse | Upstream files changed (M+D) | Own non-merges / missing commits / shared age in days | Reopened for this need |
|---|---|---|---|---|---|---|---|
| 1. [brentkelly/t3o](https://github.com/brentkelly/t3o/tree/624701c1) | runs by default. Finished turns map through linked or delegated threads to card/step usage rows, deduplicate by turn, and retain rate-table/override micro-dollar totals and completeness markers. | No established invoice reconciliation, durable budget reservation or provider-reported card dollars on this pricing path. | apps/server/src/board/usage. both: apps/server/src/board; apps/web/src/board; apps/server/src/mcp/toolkits/board; scripts/t3o-* | with work. Separate board store and pricing logic require gateway signals, contracts and transactional cursor integration. | 228 | 482 / 2108 / 7 | yes |
| 2. [RobertScholey98/Satellite_T3](https://github.com/RobertScholey98/Satellite_T3/tree/429f64d0) | runs by default. Ended Factory assignments retain team, role, model and member token/time statistics with rate-table cost estimates. | Unpriced model entries contribute zero to the aggregate; no established complete settlement or invoice reconciliation. | apps/server/src/factory/migrations/FactoryV1.ts. both: apps/server/src/factory, web Factory components and factory config; shared contracts and registration files also change | with work. Statistics depend on Factory membership, provider usage, assignment lifecycle and pricing services. | 379 | 346 / 8399 / 38 | yes |
| 3. [almeidagabriel01/t3code](https://github.com/almeidagabriel01/t3code/tree/e768e949) | partial. Linked-card turns aggregate known tokens/time and estimated dollars; incomplete usage or unknown model rates make the dollar total null. | Subagent threads are excluded; no issue-tree ledger, settlement or invoice reconciliation. | apps/server/src/kanban/cardUsage.ts. both: assistants, kanban, decisions, memory, channels and forkUpdates, with device, chat, contracts and orchestration edited in place | with work. Small pure aggregator needs card/thread links and the host’s pricing tables. | 1,037 | 1816 / 6168 / 22 | yes |
| 4. [9thlevelsoftware/legioncode](https://github.com/9thlevelsoftware/legioncode/tree/6678f169) | partial. Board contracts expose stage-run provider token rows with completeness, retries and truncation markers. | No complete task-dollar ledger, descendant accounting or price settlement is established. | packages/contracts/src/workflowBoard.ts. both: rust; apps/web/src/components/workflow-board; apps/mobile/src/features/workflow-board | with work. Stage usage depends on Rust board runtime, contracts and event projection. | 6,024 | 68 / 3657 / 14 | yes |
| 5. [1001-ai/1001-code](https://github.com/1001-ai/1001-code/tree/6cfc2b0d) | partial. Prices thread families including subagents; available Cursor dashboard bills replace covered estimates; other missing billing uses API estimates. | Thread family is not an issue-linked ledger; unreadable children and subscription spend remain limitations. | apps/server/src/usage/ThreadCost.ts. both: memory, agentsBoard and question-card modules plus fork scripts; core adapters, RPC and settings seams also change | with work. Family collector and billing adapter depend on thread store, provider IDs and usage services. | 247 | 164 / 2897 / 10 | yes |
| 5. [awtprod/t3-code](https://github.com/awtprod/t3-code/tree/03358f2) | partial. Turn-component and thread/automation usage is priced from overrides or model rate tables with price provenance. | No board-task ledger, invoice matching or settled task-tree totals is established. | apps/server/src/usage/turnUsagePricing.ts. both: apps/server/src/command-center, packages/command-center-core and fork migrations; shared provider and orchestration files also change | with work. Pure pricing functions still need usage schemas, model aliases and persisted turn components. | 845 | 638 / 8056 / 35 | yes |
| 5. [koreygambill/weavewing](https://github.com/koreygambill/weavewing/tree/c04e7dd2) | partial. Thread usage prices main and native-subagent tokens per provider instance; configured automation runs have budget support. | No independent board-task ledger or issue-tree settlement is established. | apps/server/src/usage/threadCost.ts. both: threadWorkspace, waitingItems, evidence, monitoring and threadInsights folders, with orchestrator, client and contracts edited in place | with work. Thread and scheduled-run readers require projection tables, usage decoding and pricing services. | 1,816 | 2273 / 4273 / 17 | yes |
| 5. [opencoredev/akeru-bot](https://github.com/opencoredev/akeru-bot/tree/fa9b8a25) | partial. Bot ledger stores per-bot/thread/turn token reservations and reported usage, with estimated price support. | No independent task entity or per-task monetary ledger is established. | apps/server/src/usage/BotUsageLedger.ts; apps/server/src/usage/usagePricing.ts. both: apps/server/src/memory, routines, channels, usage and provider/mastra, plus contracts and orchestration files edited in place | with work. Ledger couples bot identities, reservations, SQL rows and turn settlement services. | 2,727 | 311 / 13412 / 99 | yes |
| 6. [collissimo/t3code](https://github.com/collissimo/t3code/tree/1ea1d57f) | partial. Added local token/cost-history display for providers without limits; no task ledger or spending budget. | No established issue-tree ledger with durable settlement, price provenance and accounting reconciliation. | apps/web/src/components/chat/ThreadDetailsUsage.tsx. both: apps/server/src/sim, SIM MCP tools and fork scripts; adapters, settings and orchestration seams also change | with work. Record-level extraction estimate; this need’s dependencies were not independently opened. | 144 | 117 / 9 / 0 | no |
| 6. [esveo/t3code](https://github.com/esveo/t3code/tree/4a01d68f) | partial. Resolves a thread’s provider sessions and prices their transcript records, aggregating known tokens and estimated cost. | No child rollup, issue-tree ledger or task budget is established. | apps/server/src/usage/ThreadUsageQuery.ts. both: apps/server/src/threadOrchestration; apps/server/src/threadDecisions; apps/server/src/forkNotes; apps/web/src/components/threadInbox | with work. Query depends on thread/native-session mapping, transcript scanner and pricing reports. | 299 | 1438 / 1101 / 3 | yes |
| 6. [incognitojam/styal](https://github.com/incognitojam/styal/tree/4d8bd8b3) | partial. Turn and thread tokens and estimated cost enabled by default; no per-task or project total. | No established issue-tree ledger with durable settlement, price provenance and accounting reconciliation. | apps/server/src/persistence/ForkMigrations/005_ProjectionThreadTokenUsage.ts. both: product report modules and fork migration files, with ChatView, Sidebar and orchestration files edited in place | with work. Record-level extraction estimate; this need’s dependencies were not independently opened. | 15,613 | 9703 / 13388 / 97 | no |
| 6. [nidao003/lunacode](https://github.com/nidao003/lunacode/tree/810711ee) | partial. Client thread-footer API-equivalent cost estimate; no flow/task-cost ledger or budget. | No established issue-tree ledger with durable settlement, price provenance and accounting reconciliation. | apps/web/src/lunacode. both: apps/server/src/workflows/flow, flow MCP tools, web workflow UI and services/lunacode-connect; shared contracts also change | with work. Record-level extraction estimate; this need’s dependencies were not independently opened. | 334 | 23 / 1476 / 5 | no |
| 6. [sollaholla/sollacode](https://github.com/sollaholla/sollacode/tree/30acae57) | partial. Per-thread cost rolled up by project/agent, not separate scheduled-task dollars. | No established issue-tree ledger with durable settlement, price provenance and accounting reconciliation. | apps/server/src/orchestration/projectStatistics.ts. both: apps/server/src/vm; apps/server/src/orchestrator; apps/server/src/provider/mcpBridge; apps/web/src/components/agents | with work. Record-level extraction estimate; this need’s dependencies were not independently opened. | 1,359 | 952 / 14041 / 127 | no |
| 7. [daniloskyrim/swarmcode](https://github.com/daniloskyrim/swarmcode/tree/1d838111) | partial. Tokens per swarm member and swarm totals; no task-dollar ledger or monetary budgets. | No established issue-tree ledger with durable settlement, price provenance and accounting reconciliation. | apps/server/src/agy/swarm/swarmBoard.ts. both: apps/server/src/agy; apps/server/src/bots; apps/server/src/r3; apps/web/src/components/swarm; scripts/agy | with work. Record-level extraction estimate; this need’s dependencies were not independently opened. | 283 | 207 / 176 / 1 | no |
| 7. [e-kotov/t3code](https://github.com/e-kotov/t3code/tree/52e65fae) | partial. Per-thread cache usage/HUD extends upstream usage scans; no task-cost ledger or money budget. | No established issue-tree ledger with durable settlement, price provenance and accounting reconciliation. | apps/server/src/orchestration-v2/ProjectionCacheHud.ts; packages/contracts/src/orchestrationV2.ts. both: scripts/fork-* manifests and guards, fork-owned tests; upstream source mounts are budgeted per file | with work. Record-level extraction estimate; this need’s dependencies were not independently opened. | 322 | 1007 / 24 / 1 | no |
| 7. [ekenozlu/t3code-local](https://github.com/ekenozlu/t3code-local/tree/3decba8f) | partial. Operation Center reads per-job thread input/output tokens and turns, then aggregates agent statistics. | No monetary accounting, issue-tree ledger or price provenance is established. | apps/server/src/commandCenter/OperationsService.ts. both: commandCenter, operations and settings modules, with delegation, peer launching, RPC and sidebar integration in upstream files | with work. Metrics depend on job/thread repositories; the pure attention classifier is smaller than the full service. | 141 | 16 / 5194 / 20 | yes |
| 7. [scuttletoby/t3code](https://github.com/scuttletoby/t3code/tree/7ddcf887) | partial. Run records default on with per-run tokens; usage-window pacing defaults off. No per-task money ledger. | No established issue-tree ledger with durable settlement, price provenance and accounting reconciliation. | apps/server/src/usage/UsagePacer.ts. both: apps/server/src/fork, slots, usage pacing and fork-kit; declared upstream seams remain | with work. Record-level extraction estimate; this need’s dependencies were not independently opened. | 147 | 931 / 546 / 2 | no |
| 8. [charliefq/random-base3router](https://github.com/charliefq/random-base3router/tree/470beb1d) | behind a documented setting. Opt-in governed tasks reserve starts and request asynchronous cancellation from persisted token, dollar and deadline caps; production pricing remains unverified. | Dollar admission accepts only the synthetic verified-price path; no demonstrated production task accounting or real-time spending guarantee. | packages/contracts/src/taskContract.ts; apps/server/src/policy/TaskContract.ts. both: policy, controller, actionGate and routerEvaluation folders, with event sink and execution services edited in place | entangled. Budget policy depends on task contracts, execution leases, usage attempts and cancellation outbox. | 345 | 404 / 11639 / 62 | yes |
| 9. [artembatutin/foredeck-t3code](https://github.com/artembatutin/foredeck-t3code/tree/9403ba0e) | partial. Added Devin/Copilot token and native-credit readers; opt-in Devin Cloud per-session ACU cap. No work-item/delivery cost ledger. | No established issue-tree ledger with durable settlement, price provenance and accounting reconciliation. | packages/provider-acp-registry/src/fd/devin-cli-server/usage.ts; packages/provider-acp-registry/src/fd/copilot-usage/usage.ts; apps/server/src/fd/devin-cloud/api.ts. both: src/fd feature folders in server, client and shared packages; exact upstream integration paths are declared in scripts/fd/integration-files.json | with work. Record-level extraction estimate; this need’s dependencies were not independently opened. | 529 | 302 / 118 / 1 | no |
| 9. [camie-ace/kamicode](https://github.com/camie-ace/kamicode/tree/e62118a0) | partial. Token/cost attribution schema and repository exist but are unwired; no active per-person or per-task accounting. | No established issue-tree ledger with durable settlement, price provenance and accounting reconciliation. | apps/server/src/persistence/Migrations/060_KcWebUserProfiles.ts; apps/server/src/persistence/UserActivityAttribution.ts. both: apps/collab-server, apps/server/src/sharedProjects and provider-waterfall code; shared orchestration, settings and contract files also change | with work. Record-level extraction estimate; this need’s dependencies were not independently opened. | 486 | 173 / 3950 / 15 | no |
| 9. [dascapytal1559/t3code](https://github.com/dascapytal1559/t3code/tree/05b7eda2) | partial. Usage-origin records follow causedBy links toward a typed prompt and preserve root/message attribution. | Causal attribution is not a priced task ledger, settlement or invoice reconciliation. | apps/server/src/usage/UsageOrigins.ts. both: liveMarkdown and fork components, with usage, orchestration, MCP, contracts and chat files edited in place | with work. Origin resolver depends on message provenance, session registration and projection queries. | 613 | 458 / 546 / 2 | yes |
| 9. [simonli357/t3code](https://github.com/simonli357/t3code/tree/881474b2) | partial. Per-turn cost measurements feed allocation; not a board-task accounting ledger. | No established issue-tree ledger with durable settlement, price provenance and accounting reconciliation. | apps/server/src/allocation/learning.ts; apps/server/src/usage/UsageMeasurements.ts. both: apps/server/src/allocation and associated UI; provider, persistence and orchestration files also change | with work. Record-level extraction estimate; this need’s dependencies were not independently opened. | 2,094 | 173 / 11487 / 59 | no |
| 9. [YmSaki/t3codeJP](https://github.com/YmSaki/t3codeJP/tree/ce3dbb9a) | partial. Run calendar; native usage population not established. | No established issue-tree ledger with durable settlement, price provenance and accounting reconciliation. | apps/server/src/worklog/WorklogService.ts. both: PM, worklog and MetaProject modules plus shared pure helpers; core RPC, migrations and orchestration files also change | with work. Record-level extraction estimate; this need’s dependencies were not independently opened. | 486 | 208 / 3254 / 12 | no |

### 12. running on cloud infrastructure

Everything was read and nothing run. Cloud here separates application deployment from remote
workspaces, hosted harnesses and access relays. Paperclip is the fullest comparator: a complete
container/server deployment profile, external PostgreSQL and managed-cloud configuration, plus
execution targets that copy workspace changes back.

hrygo/delegra supplies the broadest added application deployment material: Kubernetes server,
migration, ingress, RBAC and gateway configuration alongside expert runtime authorization. This
requires configured images, secrets and cluster policies; source does not establish live isolation
or availability. andrewcai8/t3code goes furthest in T3 machine provisioning: E2B/Modal Linux and
Namespace Macs with pinned runtime artifacts, warm snapshots or spares and client pairing. These are
configured managers, not a hosted service observed in operation. dyurinov/t3code also provisions
whole T3 devboxes, but its Coder creation and credential paths depend on company tooling; its rescue
is not a backup of unpushed work.

Remote execution is a different contribution. blockcast/paperclip has concrete job identity, secret
projection and recovery handling in vendored Kubernetes adapters; Paperclip already supplies broad
sandbox support. brentkelly/t3o joins prepared remote workers and applies capacity/quota admission.
opencoredev/akeru-bot binds credential-configured sandbox providers. Their tied tier reflects
implemented remote-execution paths without added complete application hosting. The former needs
cluster/runtime integration, the others their board or bot contracts.

artembatutin/foredeck-t3code adds optional Devin Cloud sessions; current/matter adds optional Claude
Cloud sessions and a local teleport path; ArturLauche/t3code puts inherited harness processes behind
a cloud spawner. These share an approach, with different code extent. Matter has an explicit local
teleport path; Foredeck maintains remote session identifiers and controls, while ArturLauche
supplies a process spawner without edit return. The ranks now keep that lower-level path separate.
Foredeck handles approvals remotely. Matter requires Claude subscription login. ArturLauche lacks a
copy-back path, so host diffs cannot show remote edits. 3mdistal/t3code moves held work to linked
machines rather than provisioning cloud infrastructure.

YmSaki/t3codeJP has portable self-host templates, but its Compose command selects the published t3
package. audelgado/t3code.per hosts a separate Command Center; aiif/t3code, camie-ace/kamicode and
nidao003/lunacode host relay or collaboration services while harnesses stay on their own machines.
Tanaykmr/t3code cannot finish real guest creation because its bootstrap implementation is
unavailable.

Most additions occupy named modules or deployment folders, with runtime, settings and authentication
seams elsewhere. Lifting them needs those contracts; a path alone proves no compatibility. The
2026-12-03 default-branch ancestry figures show hrygo lacking 493 upstream commits with a shared
hash dated 2026-11-19, andrewcai8 233/2026-12-02 and dyurinov 0/2026-12-03. Blockcast's measurement
predates its source pin. Shared hashes do not date integration, measure deployed behavior or exclude
manual ports. None of the T3 additions establishes Paperclip's whole managed deployment, tenancy and
workspace-return model; the Paperclip forks inherit much of it. No credential, deployment, failure
recovery or end-to-end interoperability trial was performed.

Among the four compared systems, Paperclip provides the reference for this need.
pc:deploy-cloud.docker-image; pc:deploy-cloud.cloud-managed-profile;
pc:adapters-heartbeat.execution-targets. A complete server/client container and configured
managed-cloud profile use external PostgreSQL/storage and remote execution targets with workspace
copy-back.

| Rank and source | Depth and implementation | What remains missing | Code and placement | Reuse | Upstream files changed (M+D) | Own non-merges / missing commits / shared age in days | Reopened for this need |
|---|---|---|---|---|---|---|---|
| 1. [hrygo/delegra](https://github.com/hrygo/delegra/tree/9ad3baac) | behind a documented setting. Kubernetes manifests deploy server, database migration, ingress, RBAC and gateway control-plane services; expert runtime integration checks run authorization. | Cluster secrets, images and policies need configuration; no live availability or isolation result. | deploy/k8s. both: employee-expert services, .delegra policy and deploy/k8s, with core routes, auth and migration 0501 integration | with work. Deployment material is separate, but expert execution depends on Paperclip runtime and authorization contracts. | 185 | 357 / 493 / 14 | yes |
| 2. [andrewcai8/t3code](https://github.com/andrewcai8/t3code/tree/e9979de0) | behind a documented setting. Configured managers provision Linux E2B/Modal and Namespace Mac environments, prepare pinned T3 runtimes, maintain snapshots/spares and pair clients. | No company tenancy or general cluster deployment profile comparable to Paperclip; vendor behavior remains unconfirmed. | apps/server/src/environmentControl; scripts/cloud. both: apps/server/src/environmentControl; apps/server/src/home; apps/web/src/cloud; packages/client-runtime/src/cloud; scripts/cloud | with work. Lifecycle modules are separate, but contracts, identity, provider routing and clients are integrated throughout. | 531 | 867 / 233 / 1 | yes |
| 3. [dyurinov/t3code](https://github.com/dyurinov/t3code/tree/5b0b4b53) | behind a documented setting. Coder devbox lifecycle installs a T3 server per machine, links it over SSH, tracks usage and extends active-machine deadlines. | Company-specific provisioning/credential tools required; rescue omits unpushed code and full workspace recovery. | apps/server/src/devbox. both: apps/server/src/devbox; apps/web/src/components/devbox; infra/asana-connect | entangled. Coder lifecycle embeds company tooling, credential services and fork thread migration. | 167 | 94 / 0 / 0 | yes |
| 4. [blockcast/paperclip](https://github.com/blockcast/paperclip/tree/868f1cf5) | partial. Vendored Claude/OpenCode Kubernetes adapters create identified jobs, project secrets and acknowledge runtime identity for recovery. | Job execution detail is added; broad app hosting and sandbox support are inherited, activation unconfirmed. | vendor/paperclip-adapter-claude-k8s; vendor/paperclip-adapter-opencode-k8s. both: vendor/paperclip-adapter-claude-k8s; packages/plugins/paperclip-plugin-linear; packages/plugins/paperclip-plugin-slack; packages/services/designer | with work. Vendored adapters depend on fork runtime acknowledgments, job recovery and cluster configuration. | 1,276 | 6857 / 5688 / 139 | yes |
| 4. [brentkelly/t3o](https://github.com/brentkelly/t3o/tree/624701c1) | behind a documented setting. Joined workers execute board threads through remote gateways, with capacity profiles, quota admission and credential revocation. | Requires separately prepared joined hosts; no general infrastructure provisioning or complete application deployment. | apps/server/src/board/workers. both: apps/server/src/board; apps/web/src/board; apps/server/src/mcp/toolkits/board; scripts/t3o-* | with work. Worker gateway boundary is explicit but board stores, tunnels and capacity services are coupled. | 228 | 482 / 2108 / 7 | yes |
| 4. [opencoredev/akeru-bot](https://github.com/opencoredev/akeru-bot/tree/fa9b8a25) | behind a documented setting. Credential-configured sandbox bindings provide remote workspace lifecycle and browser ingress through sandbox-sdk providers including E2B and Daytona. | No full application deployment; live provider lifecycle and workspace recovery are unconfirmed. | apps/server/src/provider/workspace/SandboxProviders.ts. both: apps/server/src/memory, routines, channels, usage and provider/mastra, plus contracts and orchestration files edited in place | with work. Provider bindings are bounded but tied to fork bot/workspace contracts and sandbox SDK. | 2,727 | 311 / 13412 / 99 | yes |
| 5. [artembatutin/foredeck-t3code](https://github.com/artembatutin/foredeck-t3code/tree/9403ba0e) | partial. Optional Devin Cloud provider creates and follows hosted sessions with remote identifiers and ACU limits. | Runs a hosted harness, not the application; approvals and workspace management remain remote. | apps/server/src/fd/devin-cloud. both: src/fd feature folders in server, client and shared packages; exact upstream integration paths are declared in scripts/fd/integration-files.json | with work. Bounded adapter needs provider registry, settings and event integration. | 529 | 302 / 118 / 1 | yes |
| 5. [current/matter](https://github.com/current/matter/tree/d054372d) | behind a documented setting. Optional Claude Cloud service creates hosted sessions and teleports them into fresh local worktrees through configured Claude CLI login. | No general cloud machine provisioning or full application deployment; Claude subscription login required. | apps/server/src/cloud/ClaudeCloudService.ts. both: matter; apps/server/src/matter; apps/server/src/bots; apps/web/src/components/matterDesign | with work. Service depends on add-ons, local CLI, import and worktree services. | 603 | 473 / 800 / 3 | yes |
| 6. [ArturLauche/t3code](https://github.com/ArturLauche/t3code/tree/94cf9f63) | partial. Opt-in cloud spawner archives a workspace and launches existing harness processes remotely with explicit credential scoping. | No return path for remote edits to host diffs and commits; not full application hosting. | packages/cloud-runtime/src/CloudExecutionSpawner.ts. both: packages/cloud-runtime and apps/server/src/cloud/runtime; provider drivers and settings integration also change | with work. Cloud package is bounded but drivers, credentials and runtime lifecycle need integration. | 121 | 36 / 801 / 3 | yes |
| 7. [3mdistal/t3code](https://github.com/3mdistal/t3code/tree/27b5c23e) | partial. Configured overflow moves held threads to linked machines and forwards later messages; capability and resource rules admit destinations. | No general cloud provisioning, full application deployment or complete attachment transfer. | apps/server/src/resourceLimits/Overflow.ts. both: scripts/fork; apps/server/src/resourceLimits; provider-pool modules beside upstream files | with work. Placement depends on linked-host protocols, limits state and private setup conventions. | 223 | 142 / 2108 / 7 | yes |
| 8. [YmSaki/t3codeJP](https://github.com/YmSaki/t3codeJP/tree/ce3dbb9a) | partial. Self-host Compose template starts published t3 CLI with persistent state/workspace mounts, loopback port and health check. | Template targets published t3 package, not a proven fork image; no provisioning, cluster topology or live deployment evidence. | packaging/selfhost/docker-compose.yml; packaging/selfhost/README.md. both: PM, worklog and MetaProject modules plus shared pure helpers; core RPC, migrations and orchestration files also change | as it stands. Small generic template can be copied; it does not package or validate fork-specific code. | 486 | 208 / 3254 / 12 | yes |
| 9. [audelgado/t3code.per](https://github.com/audelgado/t3code.per/tree/313778b1) | partial. Systemd unit hosts the separate Command Center on a VPS/tailnet; it drives independently hosted T3 servers. | Adds another controller backend; no full application/harness deployment in this unit. | plugins/command-center/deploy/command-center.service. in folders of its own: plugins/command-center; upstream server access is through its protocol adapter | with work. Separate plugin has a protocol adapter, but depends on T3 host APIs. | 0 | 44 / 10636 / 50 | yes |
| 10. [aiif/t3code](https://github.com/aiif/t3code/tree/4b245b2d) | behind a documented setting. VPS relay stack combines frps, registry, keys and host routing; T3 hosts retain their own servers and harnesses. | Relay hosting is not full application or agent execution hosting. | infra/personal-relay. both: agents, arena and personal-relay modules, with contracts, auth and orchestration edited in place | with work. Relay service is separate; host auth, keys and client integration still need adaptation. | 310 | 108 / 3361 / 12 | yes |
| 10. [camie-ace/kamicode](https://github.com/camie-ace/kamicode/tree/e62118a0) | partial. Docker and systemd files deploy a collaboration service; agent execution remains on local T3 hosts. | No full application or cloud harness deployment; shared-token identities remain self-asserted. | apps/collab-server/Dockerfile; apps/collab-server/deploy/kamicode-collab.service. both: apps/collab-server, apps/server/src/sharedProjects and provider-waterfall code; shared orchestration, settings and contract files also change | with work. Separate service is bounded but its membership/auth contracts require integration. | 486 | 173 / 3950 / 15 | yes |
| 10. [nidao003/lunacode](https://github.com/nidao003/lunacode/tree/810711ee) | partial. Self-hosted account/relay service handles OAuth, tunnel routing and remote browser access while agent hosts remain separate. | Does not deploy a unified shared agent server or cloud execution fleet. | services/lunacode-connect/src. both: apps/server/src/workflows/flow, flow MCP tools, web workflow UI and services/lunacode-connect; shared contracts also change | with work. Separate Node relay still requires fork auth, tunnel contracts and configured origins. | 334 | 23 / 1476 / 5 | yes |
| 11. [Tanaykmr/t3code](https://github.com/Tanaykmr/t3code/tree/4402ffd4) | partial. Boat service journals lifecycle operations and has an HTTP adapter, but real guest bootstrap is explicitly unavailable. | Cannot complete real guest creation; no full cloud application deployment or verified workspace recovery. | apps/server/src/boat. both: apps/server/src/boat; apps/server/src/bots; apps/server/src/board; apps/web/src/components/bots; apps/mobile/src/features/bots | with work. Journal is separate; real guest installation and sealed pairing must be implemented. | 171 | 137 / 2172 / 7 | yes |

### 13. a memory layer with decisions, rules, episodes and lessons

Everything was read and nothing run. The index establishes no complete four-part typed lifecycle
among the four compared systems. Orkas is the closest broad memory comparator: scoped tiers,
caller-bound writes, conversation evidence for reflection and learned skills. Reflection changes
metacognition/skills, not the memory tiers themselves. This comparison therefore keeps every fork
partial.

almeidagabriel01/t3code and ScriptedAlchemy/t3code are joint firsts for implemented typed/cited
memory. The former requires person-typed message evidence for standing rules, with stable IDs,
tombstones and scoped supersession. The latter captures decision/constraint/convention/note facts,
recalls them and curates eligible automatic facts. Curation may merge or retire without human
review. Their coverage and authority trade-offs do not justify an overall ordering without further
evidence; neither has typed episodes and lessons.

awtprod/t3-code has configured Space candidates with provenance, contradiction, expiry and review,
but no Spaces without private configuration; Space agents have a separate approved-write path.
collissimo specializes in instruction-change predictions and later independently attributed
outcomes. Session-lineage checks establish recorded independence, not causal improvement. These are
narrower memory/governance designs, not a complete learning system.

u3code's configured hub preserves human directives while patching decisions and risks. 1001-code
requires a configured git team catalog and proposed-line acceptance. barrycarrjr synchronizes newer
Markdown edits with canonical database memories. blockcast bridges external recall and extracted
fact pages; one-shot delayed promotion can disappear on restart. dave8284 shares exact tested skill
releases through explicit company adoption/refusal/rollback. External configuration and schema
dependencies travel with these designs.

swarmcode and rohit3a append bounded activity and marked durable notes. CarsonJF tidies from memory
plus closed-work titles/dates, not full transcripts; new project-backed Tots default on, execution
requires memoryTidy=true, and older Home records can lack it. akeru-bot reviews a bounded scope
inside an ordinary admitted turn. Other candidates retain files, facts, briefs or handoff context;
stub extraction is not a learned-memory pipeline.

Measured on 2026-12-03, almeidagabriel01 has 1,816 own commits excluding merges and lacks 6,168
upstream commits, with last shared hash dated 2026-11-11; ScriptedAlchemy has 891 and 1,121, shared
2026-11-29. collissimo has 117 and 9, shared 2026-12-03. Shared-hash dates do not date integration,
and selective ports distort ancestry distance. The leading implementations occupy separate folders
but require native stores, generation services and prompt seams; no direct portability is
established. Whole-tree M/D counts are recorded separately from feature footprints.

The frozen roster is bounded, and unopened candidates retain checked records only. Memory quality,
adversarial behavior, activation and compatibility remain unmeasured.

Among the four compared systems, None for the complete four-part typed lifecycle; closest broad
comparator: Orkas provides the reference for this need. ork:memory-reflection.memory-tiers;
memory-write-authority; reflection-evidence; learned-skills. The index establishes scoped
user/shared/project/agent memory and evidence-based metacognition/skill review, but no unified typed
decisions/rules/episodes/lessons lifecycle.

| Rank and source | Depth and implementation | What remains missing | Code and placement | Reuse | Upstream files changed (M+D) | Own non-merges / missing commits / shared age in days | Reopened for this need |
|---|---|---|---|---|---|---|---|
| 1. [almeidagabriel01/t3code](https://github.com/almeidagabriel01/t3code/tree/e768e949) | partial. Scoped facts, inferences and standing rules retain provenance; rule commits require person-typed message evidence, stable IDs, forgetting tombstones and scoped supersession. | No typed episodes or lessons; Orkas-style cross-tier authority and full reflective evidence are not established. | apps/server/src/memory/MemorySummaryCommit.ts. both: assistants, kanban, decisions, memory, channels and forkUpdates, with device, chat, contracts and orchestration edited in place | with work. Commit rules are isolated, but depend on revision store, provenance schemas, generation results and transactions. | 1,037 | 1816 / 6168 / 22 | yes |
| 1. [ScriptedAlchemy/t3code](https://github.com/ScriptedAlchemy/t3code/tree/8c8e9dfb) | partial. Eligible cited decision/constraint/convention/note capture and recall run with default-on curation that can merge or retire automatic facts. | No complete typed episode/lesson lifecycle; automatic curation is not human review or measured learning. | apps/server/src/project/knowledge. both: packages/pstack; apps/server/src/project/knowledge; apps/server/src/modelEvaluations; native/project-memory | with work. Knowledge modules depend on SQLite fact history, generation providers, settings and native scoring integration. | 1,022 | 891 / 1121 / 4 | yes |
| 2. [awtprod/t3-code](https://github.com/awtprod/t3-code/tree/03358f2) | partial. Configured Spaces retain fact/preference/decision/procedure/archive candidates with provenance, contradictions, expiry and review decisions; absent private configuration, there are no Spaces. | No complete typed episode/lesson layer or measured extraction; Space agents can write approved memory separately from person-reviewed candidates. | apps/server/src/command-center/Service.ts. both: apps/server/src/command-center, packages/command-center-core and fork migrations; shared provider and orchestration files also change | with work. Memory rows and review code require Command Center Spaces, configuration, audit and persistence integration. | 845 | 638 / 8056 / 35 | yes |
| 3. [collissimo/t3code](https://github.com/collissimo/t3code/tree/1ea1d57f) | partial. Default-on SIM stores instruction-change predictions, later outcomes and scoped rules; recorded session-family checks reject self-confirmation. | Specialized instruction outcomes are not general episodes; causal improvement and the full memory lifecycle remain unmeasured. | apps/server/src/sim/SimStore.ts. both: apps/server/src/sim, SIM MCP tools and fork scripts; adapters, settings and orchestration seams also change | with work. SIM has separate modules but needs session lineage, settings, journal storage and instruction injection. | 144 | 117 / 9 / 0 | yes |
| 4. [0xJean/u3code](https://github.com/0xJean/u3code/tree/2077d208) | partial. Configured hub patches deduplicate architecture decisions, update module/risk records and copy human-locked directives unchanged. | No typed episodes/lessons or Orkas-style agent/project tiers with reflection; digest quality unmeasured. | infra/hub/src/memory/engine.ts. both: infra/hub, packages/hub-contracts and Cockpit/teamHub folders, with RPC, command palette and branding changes in upstream files | with work. Patch function is small; full memory engine needs separate hub database, pulses and configured digest generation. | 464 | 25 / 1278 / 5 | yes |
| 4. [1001-ai/1001-code](https://github.com/1001-ai/1001-code/tree/6cfc2b0d) | partial. Configured team-catalog git memory enters turns as a scoped block; agents propose lines and people accept them for self or team. | No complete typed episode/lesson lifecycle or measured extraction; catalog memory is absent without configuration. | apps/server/src/memory/Memory.ts. both: memory, agentsBoard and question-card modules plus fork scripts; core adapters, RPC and settings seams also change | with work. Memory module depends on catalog checkout, proposal store, repository identities and prompt integration. | 247 | 164 / 2897 / 10 | yes |
| 5. [barrycarrjr/paperclip](https://github.com/barrycarrjr/paperclip/tree/1826713fac82915ea83cede9f555eabebd2ca99c) | partial. Configured Markdown folders import newer edits into canonical database memories, then export a consistent view; record-aware validation preserves decision/outcome history. | No complete typed learning lifecycle or verified synchronization races; Orkas-style reflective evidence is not established. | server/src/services/memory-folder-sync.ts. both: memory and queue services, assistant UI and launcher folders; core Paperclip routes, schema and migrations are also changed | with work. Sync module needs memory service/schema, file formats, configured paths and import/export reconciliation. | 720 | 546 / 6491 / 220 | yes |
| 5. [blockcast/paperclip](https://github.com/blockcast/paperclip/tree/868f1cf5) | partial. Configured external graph recall/cache and fact promotion link extracted run memory units to issue and agent pages. | No complete typed rule/episode/lesson lifecycle; delayed one-shot promotion can be lost on restart, and quality is unmeasured. | packages/plugins/paperclip-plugin-gbrain/src/recall.ts; packages/plugins/paperclip-plugin-gbrain/src/fact-promotion.ts. both: vendor/paperclip-adapter-claude-k8s; packages/plugins/paperclip-plugin-linear; packages/plugins/paperclip-plugin-slack; packages/services/designer | with work. Plugin depends on external graph/Hindsight services, credentials, issue mapping and configured execution. | 1,276 | 6857 / 5688 / 139 | yes |
| 5. [dave8284/paperclip](https://github.com/dave8284/paperclip/tree/1a35c9bc) | partial. Configured capability releases bind immutable Markdown skill versions to readable successful tests, with explicit adoption, refusal and rollback under current permissions. | Skill adoption does not itself provide typed episodes/lessons or general automatic memory extraction. | server/src/services/agentos-capabilities.ts. both: server/src/services/agentos-workforce.ts; server/src/routes/friday.ts; packages/db/src/schema/agentos_workforce.ts | with work. Capability sharing depends on workforce identities, company access, skill versions and native runner support. | 850 | 91 / 3211 / 40 | yes |
| 6. [CarsonJF/t3code](https://github.com/CarsonJF/t3code/tree/6e03afb9) | partial. New project-backed Tots default to configurable tidy-up; memoryTidy=true and project binding gate drafts, tombstones, backup, journal and revert from titles/dates. | No full run-log lesson extraction or typed episode store; legacy/default Home may lack the switch. | apps/server/src/tots/TotService.ts; apps/server/src/tots/TotMemoryTidyJob.ts; apps/server/src/tots/totMemoryTidy.ts. both: apps/server/src/tots, needsYou and companions; shared orchestration-v2, contracts and migration files also change | with work. Tidy job depends on Tot identity, provider selection, file locking, bounded drafts and journal state. | 377 | 207 / 96 / 1 | yes |
| 6. [daniloskyrim/swarmcode](https://github.com/daniloskyrim/swarmcode/tree/1d838111) | partial. Default upkeep appends bounded run summaries and extracts explicitly marked remember/decision lines into durable Markdown notes without a model call. | Marked lines are not typed episodes, reviewed decisions or validated learned lessons. | apps/server/src/bots/BotMemoryUpkeepService.ts. both: apps/server/src/agy; apps/server/src/bots; apps/server/src/r3; apps/web/src/components/swarm; scripts/agy | with work. Bounded-note helpers are separable; run hooks and bot file state need host adaptation. | 283 | 207 / 176 / 1 | yes |
| 6. [opencoredev/akeru-bot](https://github.com/opencoredev/akeru-bot/tree/fa9b8a25) | partial. Bot Markdown memory receives scoped bounded candidate review inside the next admitted ordinary turn; one memory-tool call records completion, including no-op. | No typed decisions/rules/episodes/lessons model or demonstrated quality of reflection. | apps/server/src/memory. both: apps/server/src/memory, routines, channels, usage and provider/mastra, plus contracts and orchestration files edited in place | with work. Review helper is small; full process needs scope-bound input batches, leases, file store and tool completion tracking. | 2,727 | 311 / 13412 / 99 | yes |
| 6. [rohit3a/t3code](https://github.com/rohit3a/t3code/tree/fe97f099) | partial. Bounded activity and marked notes; no validated typed lesson extraction. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | apps/server/src/bots/BotMemoryUpkeepService.ts. both: apps/server/src/bots; apps/server/src/r3; apps/web/src/components/bots; scripts/r3-* | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 207 | 170 / 461 / 2 | no |
| 7. [imlukef/cue](https://github.com/imlukef/cue/tree/40336d9e) | partial. Bot facts preserve person-owned entries; no general episodes/lessons store. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | packages/tasks-server/src/bots/BotService.ts. both: packages/tasks-* and product feature modules, with named hooks in upstream server and client | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 1,487 | 35 / 2108 / 7 | no |
| 7. [krl-gr/upcomputer](https://github.com/krl-gr/upcomputer/tree/714b9ec5) | partial. Bot memory only: up to 200 facts, the person's protected from the bot, no writes from task runs; no decisions, rules, episodes or lessons as records. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | packages/tasks-server/src/bots/. both: packages/tasks-contracts, packages/tasks-server, packages/tasks-web, packages/computer-use-*, apps/web/src/product and product-surface folders in apps/web/src, apps/server/src/linkedProjects; hooks and changes in 1,242 upstream files | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 1,329 | 1842 / 3633 / 14 | no |
| 7. [ryoku-dev/hyakki](https://github.com/ryoku-dev/hyakki/tree/ff6cba17) | partial. Profile-owned SQLite memory rejects missing/ambiguous thread owners and disabled memory before agent writes. | No established typed episodes/lessons or reflection quality; profile creation defaults were not audited. | apps/server/src/yokai/YokaiMemoryService.ts. both: Yokai/library and picker modules, plus widespread renamed contracts and custom migrations in upstream files | with work. Memory service depends on profile/thread ownership, settings and persistent memory rows. | 6,543 | 570 / 2303 / 8 | yes |
| 7. [Tanaykmr/t3code](https://github.com/Tanaykmr/t3code/tree/4402ffd4) | partial. User-origin memory/skills, without lesson extraction or dreaming. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | apps/server/src/bots/BotKnowledgeService.ts. both: apps/server/src/boat; apps/server/src/bots; apps/server/src/board; apps/web/src/components/bots; apps/mobile/src/features/bots | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 171 | 137 / 2172 / 7 | no |
| 8. [13kparkin/t3code](https://github.com/13kparkin/t3code/tree/7c347587) | partial. Agent-written standing preferences, decision files and hook rules; no typed episodes, lessons or automatic review. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | apps/board/src/orchestrator/brief.md. in folders of its own: apps/board; standards | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 5 | 750 / 1158 / 4 | no |
| 8. [19wburnett/t4](https://github.com/19wburnett/t4/tree/1d1b28fe) | partial. Shared Markdown brain and signed logs; no typed lessons or episodes. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | apps/server/src/companyBrain/CompanyBrainSource.ts. both: apps/server/src/companyBrain, companyChannels, connectors, packages/provider-agent-bridge, apps/web/src/components/companyHub; central RPC, auth and orchestration files also change | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 336 | 36 / 7529 / 33 | no |
| 8. [affil-ai/t3code](https://github.com/affil-ai/t3code/tree/dbfc9da4) | partial. Agent-edited notes and skills; no automatic review or semantic extraction. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | apps/server/src/firstmate/homeFiles.ts. both: apps/server/src/firstmate; apps/server/src/mcp/toolkits/firstmate; apps/web/src/components/firstmate; apps/web/src/components/agents; apps/web/src/components/work | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 185 | 414 / 6848 / 29 | no |
| 8. [amartuvshins0404/t3code](https://github.com/amartuvshins0404/t3code/tree/828eae91) | partial. Master thread has bounded key/value rules and facts; no episodes, lessons or reflective learning. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | apps/server/src/masterAgent. both: team, masterAgent and project-board modules, with relay, auth, usage and RPC wiring in upstream files | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 811 | 194 / 4045 / 16 | no |
| 8. [ashakirzianov/pult](https://github.com/ashakirzianov/pult/tree/e3caddd) | partial. Editable folder memory and channel transcripts; no typed lesson or decision extraction. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | plugins/pult/src/stars. both: apps/pult; plugins/pult; apps/server/src/plugins | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 24,901 | 1035 / 581 / 2 | no |
| 8. [averwastaken/t3code](https://github.com/averwastaken/t3code/tree/edc22287) | partial. Markdown memory updated by instruction. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | apps/web/src/components/peeps/bots/botFiles.ts. both: apps/server/src/peeps, web bot files and peeps tooling; declared hooks remain in upstream files | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 20 | 64 / 346 / 1 | no |
| 8. [Axl47/annex](https://github.com/Axl47/annex/tree/b394f173) | partial. Tome notes and per-project rules enter agent context; no typed episode/lesson lifecycle. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | apps/server/src/annex/familiar/familiarLogic.ts. both: apps/server/src/annex, annex and web Annex components; small registration seams remain in upstream files | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 102 | 63 / 334 / 1 | no |
| 8. [camie-ace/kamicode](https://github.com/camie-ace/kamicode/tree/e62118a0) | partial. Unversioned project memory read by Claude and Codex, with agent-maintenance instructions. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | apps/server/src/provider/ProjectMemory.ts. both: apps/collab-server, apps/server/src/sharedProjects and provider-waterfall code; shared orchestration, settings and contract files also change | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 486 | 173 / 3950 / 15 | no |
| 8. [cosmtrek/t3code](https://github.com/cosmtrek/t3code/tree/32fbd783) | partial. Role, bounded facts, notes and skills survive provider sessions; no autonomous rule rewrite. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | apps/server/src/fork/bot/packet.ts. both: apps/server/src/fork/{bot,inbox,channels} and small server/client seams, with branding and theme edits in upstream files | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 82 | 116 / 2108 / 7 | no |
| 8. [d3labs-dev/t3code](https://github.com/d3labs-dev/t3code/tree/11d16763) | partial. Bot SOUL/NOW/MEMORY files are injected; no typed episode/lesson store. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | apps/server/src/bots/BotHarnessProfile.ts. both: apps/server/src/bots and web/mobile bot folders, plus orchestrator, scheduler, projections and contracts edited in place | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 430 | 1167 / 408 / 2 | no |
| 8. [declancowen/elysia](https://github.com/declancowen/elysia/tree/43a0d61d) | partial. Default native Claude memory folder and durable reset; no typed rules/episodes/lessons store or app-managed learning. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | apps/server/src/orchestration-v2/PersistentAgents.ts. both: tasks, pages, Elysia provider and agent modules, with chat, runtime policy, contracts and migrations edited in place | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 6,154 | 199 / 581 / 2 | no |
| 8. [emanuele-web04/synara](https://github.com/emanuele-web04/synara/tree/240c0550) | partial. Per hub: person-owned instructions, memory notes with remember and forget tools, decisions.md, generated overview; nothing extracts lessons or keeps episodes. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | apps/server/src/projectAgent, apps/server/src/agentGateway/projectAgentTools.ts. both: apps/api, apps/analytics, apps/profiles, packages/profile-ui, apps/server/src/projectAgent, apps/server/src/agentGateway, apps/server/src/automation, apps/server/src/externalMcp, apps/server/src/pullRequestAutoFix, apps/server/src/todo | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 503 | 3942 / 15142 / 254 | no |
| 8. [esveo/t3code](https://github.com/esveo/t3code/tree/4a01d68f) | partial. Manual thread/project/global notes and editable harness instruction files, without automatic typed episodes or lessons. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | apps/server/src/forkNotes/ForkNotes.ts. both: apps/server/src/threadOrchestration; apps/server/src/threadDecisions; apps/server/src/forkNotes; apps/web/src/components/threadInbox | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 299 | 1438 / 1101 / 3 | no |
| 8. [Nurozen/lecturn](https://github.com/Nurozen/lecturn/tree/ddbd34a8) | partial. Permission rules and optional decisions; no general lesson/dream pipeline. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | apps/server/src/squire/SquireRules.ts. both: apps/server/src/squire; apps/server/src/stave; apps/server/src/threadDecisions; apps/server/src/contextual | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 5,146 | 607 / 7305 / 32 | no |
| 8. [sollaholla/sollacode](https://github.com/sollaholla/sollacode/tree/30acae57) | partial. Self-edited instruction files and conversation history; no episode/lesson process. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | apps/server/src/vm/VmAgentRules.ts. both: apps/server/src/vm; apps/server/src/orchestrator; apps/server/src/provider/mcpBridge; apps/web/src/components/agents | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 1,359 | 952 / 14041 / 127 | no |
| 9. [ai-escape/t3code](https://github.com/ai-escape/t3code/tree/6804c0b5) | partial. Raw prior answers/context and external notebook instructions, not typed lessons. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | apps/server/src/t4/T4ThreadContext.ts. both: apps/server/src/t4; apps/server/src/mcp/toolkits/t4; docs/t4 | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 134 | 194 / 2108 / 7 | no |
| 9. [alb11747/t3code](https://github.com/alb11747/t3code/tree/41f616d7) | partial. Thread context notes and search, without typed rules, episodes or learned lessons. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | packages/contracts/src/threadContextNote.ts. both: fork; .github/workflows/fork-*; companion app files and edits through upstream adapters | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 559 | 731 / 210 / 1 | no |
| 9. [artembatutin/foredeck-t3code](https://github.com/artembatutin/foredeck-t3code/tree/9403ba0e) | partial. Versioned project briefs retain constraints, open questions and revisions; partial contextual memory, without typed episodes or lessons. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | apps/server/src/fd/assistant/migration.ts. both: src/fd feature folders in server, client and shared packages; exact upstream integration paths are declared in scripts/fd/integration-files.json | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 529 | 302 / 118 / 1 | no |
| 9. [audelgado/t3code.per](https://github.com/audelgado/t3code.per/tree/313778b1) | partial. Recallable progress/decision/handoff notes; explicit recall, without typed episodes or autonomous learning. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | plugins/command-center/server/memory.ts. in folders of its own: plugins/command-center; upstream server access is through its protocol adapter | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 0 | 44 / 10636 / 50 | no |
| 9. [boomaboom0818/c6-code](https://github.com/boomaboom0818/c6-code/tree/42b6ee90) | partial. Current-thread verification history updates routing scores; no durable typed rules, episodes or lessons. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | apps/server/src/orchestration/routing/modelRouting.ts. both: apps/server/src/orchestration/routing; contracts/shared/client graph files beside upstream files | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 290 | 16 / 100 / 1 | no |
| 9. [brentkelly/t3o](https://github.com/brentkelly/t3o/tree/624701c1) | partial. Decision/plan artifacts passed to child planning and expiring flaky-test notes; no general episodes/lessons or dreaming. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | apps/server/src/mcp/toolkits/board/planFiles.ts. both: apps/server/src/board; apps/web/src/board; apps/server/src/mcp/toolkits/board; scripts/t3o-* | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 228 | 482 / 2108 / 7 | no |
| 9. [cristian0101/nebula](https://github.com/cristian0101/nebula/tree/e224f6ce) | partial. Structured handoffs and plan versions pass work context forward; no typed rule/episode/lesson store. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | apps/server/src/orchestration/taskHandoff.ts. both: apps/server/src/orchestration task, mission and integration services, packages/shared helpers; core event contracts and projections also change | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 237 | 141 / 13504 / 104 | no |
| 9. [RobertScholey98/Satellite_T3](https://github.com/RobertScholey98/Satellite_T3/tree/429f64d0) | partial. Findings and stale-checked definition proposals preserve assignment lessons; no typed episodic memory. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | apps/server/src/factory/migrations/FactoryV1.ts; apps/server/src/factory/config/applyDefinitionChange.ts. both: apps/server/src/factory, web Factory components and factory config; shared contracts and registration files also change | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 379 | 346 / 8399 / 38 | no |
| 9. [scuttletoby/t3code](https://github.com/scuttletoby/t3code/tree/7ddcf887) | partial. Opt-in handoff notes preserve session context; no typed decisions/rules/episodes/lessons store. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | apps/server/src/fork/handoff/HandoffService.ts. both: apps/server/src/fork, slots, usage pacing and fork-kit; declared upstream seams remain | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 147 | 931 / 546 / 2 | no |
| 9. [YmSaki/t3codeJP](https://github.com/YmSaki/t3codeJP/tree/ce3dbb9a) | partial. Shared repository-group instructions and rule-file import; no memory, episode or lesson store. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | apps/server/src/metaProject/MetaProjectService.ts; apps/server/src/project/importers/projectRulesImport.core.ts. both: PM, worklog and MetaProject modules plus shared pure helpers; core RPC, migrations and orchestration files also change | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 486 | 208 / 3254 / 12 | no |
| 10. [aleksanderstevens191-sudo/agentmayhem](https://github.com/aleksanderstevens191-sudo/agentmayhem/tree/808dbb0d) | partial. Three basic memory tools are deferred for most agents and lack instruction prompting. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | apps/server/src/mcp/McpToolExposure.ts. both: packages/provider-api-chat and memory-related files, with settings, MCP exposure and recovery integration | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 87 | 12 / 5358 / 21 | no |
| 11. [charliefq/random-base3router](https://github.com/charliefq/random-base3router/tree/470beb1d) | partial. Memory schema exists but extraction is a stub and retrieval is not fed into agents. | No complete typed decisions/rules/episodes/lessons lifecycle; Orkas-style tier authority, retrieval context and reflective evidence are not all established. | apps/server/src/dreamMemory. both: policy, controller, actionGate and routerEvaluation folders, with event sink and execution services edited in place | with work. Record-level estimate; this need’s extraction dependencies were not independently opened. | 345 | 404 / 11639 / 62 | no |

### 14. dreaming tasks that review past work

Everything was read and nothing run. No fork here establishes the Symphony's whole
counted-closed-work dream cycle. The closest task-producing form is t3factory: when its workflow
pack is enabled, a daily job groups repeated failure reasons into deduplicated Backlog repairs and
starts none. It scans paused runs of any age and stopped runs from seven days, excluding listed
person-stop reasons and requiring two occurrences. It reviews a failure subset rather than the whole
work window. Its workflow and ledger helpers are separable files but depend on Factory records and
T3 workflow globals.

Weavewing supplies a different useful form: per-turn instruction footprints and a bounded review
runner propose instruction/skill changes with evidence. These reviews are created disabled, require
a configured Claude Haiku model, and leave proposals for a person. Audelgado's Command Center
performs on-demand research and independent review of repository documents and git evidence, then
reconciles a validated report. Satellite's opt-in manager prompts assignment-end retrospectives and
interviews. These are not the same trigger or enforcement model.

Swarmcode and rohit3a/t3code share Hatch's proposal-only friction and waste routines and receive a
tied rank. Interactive setup installs the schedules; the prompts prohibit applying proposals during
a healthcheck. Ekenozlu adds optional operations review using failures, duration and an intervention
proxy; a user message is not proof of an error correction. Collissimo records independent SIM
outcomes but supplies no established scheduled closed-work rater. ScriptedAlchemy's optional
evaluations generate project model guidance, including insufficient-evidence results.

Memory maintenance is narrower than these retrospectives. Akeru reviews within an admitted turn
after a configurable successful-prompt cadence and checks exactly one successful memory call,
including no-op; it counts prompts, not completed tasks. Carson's eligible project-backed Tots tidy
memory using closed-work titles and dates, with tombstones and revert, not full run logs. d3labs
consolidates an idle bot thread. U3code digests project pulses in a separate configured hub. Enabled
Space check-ins in awtprod review recent activity. Foredeck's independent past-batch rater remains
described only.

The 2026-12-03 ancestry measurement reports t3factory at 49 own non-merge commits and 2,399 upstream
commits lacking, last shared November 25; Weavewing at 2,273 and 4,273, last shared November 16;
Swarmcode at 207 and 176, last shared December 2. These are shared hashes, not integration dates.
Carson's source pin differs from its measured branch head, so the 96-commit gap cannot establish
that source's freshness. None of these measurements establishes review quality, repair success or
instruction safety.

Among the four compared systems, Symphony provides the reference for this need.
sym:board-core.dreams-on-a-count. A configured closed-task count files one ordinary dream task,
which reviews the prior report and closed-work window, then files findings into the task pipeline
(curated.jsonl; crates/tasks/src/dreams.rs).

| Rank and source | Depth and implementation | What remains missing | Code and placement | Reuse | Upstream files changed (M+D) | Own non-merges / missing commits / shared age in days | Reopened for this need |
|---|---|---|---|---|---|---|---|
| 1. [codeseys-labs/t3factory](https://github.com/codeseys-labs/t3factory/tree/69c8f210) | behind a documented setting. Scans Factory paused runs of any age and stopped runs from seven days; repeated reasons become deduplicated Backlog tasks, never started. | Reviews recurrent failures rather than all closed work; requires workflow setup and does not execute repairs. | factory/workflows/factory-self-repair.ts. both: factory; apps/server/src/factory; apps/web/src/factory; evals/factory-pack | with work. Workflow pack uses stock T3 workflow globals plus Factory records and ledger helpers. | 23 | 49 / 2399 / 8 | yes |
| 2. [koreygambill/weavewing](https://github.com/koreygambill/weavewing/tree/c04e7dd2) | behind a documented setting. Context-review tasks are created disabled; once configured and enabled, proposals wait for the person, never automatic instruction edits. | Created disabled, requires configured Claude Haiku review; proposals wait for a person and do not become counted dream tasks. | apps/server/src/threadInsights/InstructionFootprints.ts; apps/server/src/monitoring/MonitoringRunner.ts. both: threadWorkspace, waitingItems, evidence, monitoring and threadInsights folders, with orchestrator, client and contracts edited in place | with work. Adapt contracts, persistence and registration to the destination fork. | 1,816 | 2273 / 4273 / 17 | yes |
| 3. [audelgado/t3code.per](https://github.com/audelgado/t3code.per/tree/313778b1) | partial. On-demand agents review repository documents/git history and propose validated progress/checklist changes; no automatic closed-task trigger. | On-demand review, no automatic closed-task trigger; separate Command Center backend and protocol adapter required. | plugins/command-center/server/projectAuditWorkflow.ts; plugins/command-center/server/projectReconcile.ts. in folders of its own: plugins/command-center; upstream server access is through its protocol adapter | with work. Adapt contracts, persistence and registration to the destination fork. | 0 | 44 / 10636 / 50 | yes |
| 4. [RobertScholey98/Satellite_T3](https://github.com/RobertScholey98/Satellite_T3/tree/429f64d0) | behind a documented setting. Prompted end-of-assignment retros; proposed changes need a person. Manager/pickup require opt-in. | Retro sequence is prompted within an opt-in manager; no counted cross-task review or autonomous accepted instruction change. | apps/server/src/factory/roles/manager.ts. both: apps/server/src/factory, web Factory components and factory config; shared contracts and registration files also change | with work. Adapt contracts, persistence and registration to the destination fork. | 379 | 346 / 8399 / 38 | yes |
| 5. [daniloskyrim/swarmcode](https://github.com/daniloskyrim/swarmcode/tree/1d838111) | behind a documented setting. Installing Hatch creates proposal-only friction and waste routines. | Hatch must be installed interactively; scheduled healthchecks propose changes and do not apply them. | apps/server/src/bots/BotHatch.ts. both: apps/server/src/agy; apps/server/src/bots; apps/server/src/r3; apps/web/src/components/swarm; scripts/agy | with work. Take the Hatch template, setup routine and bot scheduler integration together. | 283 | 207 / 176 / 1 | yes |
| 5. [rohit3a/t3code](https://github.com/rohit3a/t3code/tree/fe97f099) | behind a documented setting. Installed Hatch runs proposal-only friction and waste routines. | Hatch must be installed interactively; scheduled healthchecks propose changes and do not apply them. | apps/server/src/bots/BotHatch.ts. both: apps/server/src/bots; apps/server/src/r3; apps/web/src/components/bots; scripts/r3-* | with work. Take the Hatch template, setup routine and bot scheduler integration together. | 207 | 170 / 461 / 2 | yes |
| 6. [ekenozlu/t3code-local](https://github.com/ekenozlu/t3code-local/tree/3decba8f) | behind a documented setting. Review scheduling is optional; interventions are a heuristic, not proof each message corrects an error. | Review scheduling is optional; intervention heuristic is not a correctness measure and human approval is prompt-directed. | apps/server/src/commandCenter/OperationsService.ts; apps/web/src/components/operations/operationsDashboard.logic.ts. both: commandCenter, operations and settings modules, with delegation, peer launching, RPC and sidebar integration in upstream files | with work. Adapt contracts, persistence and registration to the destination fork. | 141 | 16 / 5194 / 20 | yes |
| 7. [collissimo/t3code](https://github.com/collissimo/t3code/tree/1ea1d57f) | partial. Manual SIM audit/observer and independent recorded grading; no scheduled closed-work rater established or causal learning quality measured. | No scheduled closed-work review; recorded grading provenance does not establish causal learning quality. | apps/server/src/sim/SimAuditService.ts. both: apps/server/src/sim, SIM MCP tools and fork scripts; adapters, settings and orchestration seams also change | with work. Adapt contracts, persistence and registration to the destination fork. | 144 | 117 / 9 / 0 | yes |
| 8. [ScriptedAlchemy/t3code](https://github.com/ScriptedAlchemy/t3code/tree/8c8e9dfb) | behind a documented setting. Optional evaluations produce project guidance, including no-score outcomes. | Optional model evaluation and project guidance, not counted cross-task retrospective or accepted instruction-change workflow. | apps/server/src/modelEvaluations/ModelEvaluations.ts. both: packages/pstack; apps/server/src/project/knowledge; apps/server/src/modelEvaluations; native/project-memory | with work. Adapt contracts, persistence and registration to the destination fork. | 1,022 | 891 / 1121 / 4 | yes |
| 9. [opencoredev/akeru-bot](https://github.com/opencoredev/akeru-bot/tree/fa9b8a25) | runs by default. Enabled by default, configurable in-turn review after ten successful prompts; exactly one verified call, including no-op. | Ten successful prompts count turns, not closed tasks; no separate cross-task retrospective task. | apps/server/src/provider/AkeruMemoryTurnHarness.ts; apps/server/src/provider/Layers/agentController/MemoryCadence.ts. both: apps/server/src/memory, routines, channels, usage and provider/mastra, plus contracts and orchestration files edited in place | entangled. Cadence reservations, verified memory calls and provider admission share the memory store. | 2,727 | 311 / 13412 / 99 | yes |
| 10. [CarsonJF/t3code](https://github.com/CarsonJF/t3code/tree/6e03afb9) | partial. New project-backed Tots default to tidy memory using closed-work titles/dates; configurable off, without run-log lesson extraction. | Eligible project-backed Tots only; reads closed-work titles/dates, not complete run logs or a cross-task findings pipeline. | apps/server/src/tots/TotMemoryTidyJob.ts; apps/server/src/tots/totMemoryTidy.ts. both: apps/server/src/tots, needsYou and companions; shared orchestration-v2, contracts and migration files also change | with work. Adapt contracts, persistence and registration to the destination fork. | 377 | 207 / 96 / 1 | yes |
| 11. [d3labs-dev/t3code](https://github.com/d3labs-dev/t3code/tree/11d16763) | partial. Default per-bot idle memory consolidation; no cross-task retrospective. Native compaction applies only to supported Claude/Codex drivers. | Consolidates one idle bot thread; no system-wide closed-work review, and native compaction is driver-specific. | apps/server/src/bots/BotDreaming.ts. both: apps/server/src/bots and web/mobile bot folders, plus orchestrator, scheduler, projections and contracts edited in place | with work. Adapt contracts, persistence and registration to the destination fork. | 430 | 1167 / 408 / 2 | yes |
| 12. [0xJean/u3code](https://github.com/0xJean/u3code/tree/2077d208) | behind a documented setting. Configured digests synthesize recent pulses; scheduled/model-backed operation needs setup and quality is unmeasured. | Configured separate hub digests summarize pulses, not a counted task review; model synthesis and sharing need setup. | infra/hub/src/memory/engine.ts. both: infra/hub, packages/hub-contracts and Cockpit/teamHub folders, with RPC, command palette and branding changes in upstream files | with work. Adapt contracts, persistence and registration to the destination fork. | 464 | 25 / 1278 / 5 | yes |
| 13. [awtprod/t3-code](https://github.com/awtprod/t3-code/tree/03358f2) | partial. Enabled Space check-ins review brief/recent activity and record learning; no closed-task rater or automatic policy rewrite. | Private Space setup and enabled agent required; check-ins do not supply a closed-task retrospective pipeline. | apps/server/src/command-center/SpaceAgent.ts; apps/server/src/command-center/SpaceBrief.ts. both: apps/server/src/command-center, packages/command-center-core and fork migrations; shared provider and orchestration files also change | with work. Adapt contracts, persistence and registration to the destination fork. | 845 | 638 / 8056 / 35 | yes |
| 14. [artembatutin/foredeck-t3code](https://github.com/artembatutin/foredeck-t3code/tree/9403ba0e) | only described. Independent scheduled past-batch rater is proposed, not implemented. | Independent scheduled past-batch review is a proposal without an established implementation. | docs/autopilot/next.md. both: src/fd feature folders in server, client and shared packages; exact upstream integration paths are declared in scripts/fd/integration-files.json | with work. Adapt contracts, persistence and registration to the destination fork. | 529 | 302 / 118 / 1 | no |

### 15. pipelines shared by projects and named agents

Everything was read and nothing run. DIGIMONDO's server-wide definitions are the clearest shared
executable pipeline form in this roster. A definition has no project binding; each run supplies a
project. Native T3 threads execute steps. Automatic progress waits for explicit handoff, background
work blocks it, and revisions can invalidate later outputs. A person can explicitly accept a waiting
step without handoff. Step roles are not persistent named-agent identities.

Audelgado's installed Command Center executes reusable agent/ask/gate JSON workflows with role
profiles, at the cost of a separate service. Lunacode's opt-in declarative flows compile to native
T3 workflows and use flow-local bots. T3factory supplies an enabled workflow pack with per-role
models, findings and person gates. These are reusable execution definitions, unlike prompt-only role
sequences. Their contracts, state stores and runtime integration must accompany copied definitions.

Project delivery is narrower. Foredeck binds delivery execution to project configuration and review;
T3o drives configured card stages with board-wide role defaults, while ordinary automation defaults
off with recorded exceptions. Satellite shares copied workflow/agent definitions through an optional
repository synchronized only on request. Its copied definitions are not one live cross-project agent
identity. Christinoleo's opt-in Factory composes native workflows. C6's coordinator graph validates
dependency/attempt records but does not autonomously advance or run acceptance tests; Nebula's
automatic integration/completion starts off, with zero remediation and manual-only routing.

Bot handoffs, coalesced wakes, reply obligations and schedules can coordinate agents without
becoming a reusable pipeline. The records for Firstmate, T4 roles, bot forks, J5 exchanges,
declancowen/elysia channels and peer dispatch preserve that distinction. Account pools, watcher
notices, branch report protocols and external issue synchronization are still narrower. Four records
describe prompt sequences only; they are not promoted to runtime pipelines.

Measured on 2026-12-03, DIGIMONDO has 119 own non-merge commits and lacks 1,123 upstream commits,
with a last shared commit dated 2026-11-29. T3factory has 49 own non-merge commits and lacks 2,399
upstream commits, last shared November 25; Foredeck has 302 and 118, last shared December 2; T3o has
482 and 2,108, last shared November 26. Those shared-hash dates do not date integration. Their
TypeScript workflow and orchestration dependencies require adaptation even when feature folders are
separate.

Paperclip is the fuller named-agent reference: persistent agents participate in task review/approval
stages and routines, while case workflow prompts are reusable. T3 also supplies durable workflow
definitions. No fork here establishes the complete requested combination as one generic reusable
pipeline object shared by projects and persistent named agents. Thirteen need-specific
implementations were reopened; other depths remain checked-record claims. No runtime, liveness,
authorization or lifting compatibility was measured. Blockcast source 868f1cf5 differs from measured
head fd9883d3, and cxdywhb source 100b617d differs from measured 95197757; their figures describe
measured heads.

Among the four compared systems, Paperclip provides the reference for this need.
pc:governance-decisions.execution-policy-stages; pc:routines.run-now; pc:workflows.case-workflow.
Persistent company agents participate in ordered task review/approval stages and project/agent
routines; case workflow prompts can be shared. The index does not establish one unrestricted
cross-project named-agent graph for all four systems.

| Rank and source | Depth and implementation | What remains missing | Code and placement | Reuse | Upstream files changed (M+D) | Own non-merges / missing commits / shared age in days | Reopened for this need |
|---|---|---|---|---|---|---|---|
| 1. [DIGIMONDO-GmbH/t3code](https://github.com/DIGIMONDO-GmbH/t3code/tree/fc82c569) | runs by default. Server-wide saved step definitions instantiate project runs with native threads; automatic progression requires explicit handoff, and revisions can invalidate later outputs. | Step roles are not persistent named agents; a person can explicitly accept a waiting step without agent handoff. | packages/contracts/src/pipeline.ts; apps/server/src/pipelines/pipelineTemplate.ts; apps/server/src/pipelines/pipelineRunner.ts. both: pipelines, PipelineSchema and host-admission modules, with MCP, sidebar, mobile and issue services edited in place | with work. Definition contracts, run store, runner, coordinator and MCP handoff registration must move together. | 295 | 119 / 1123 / 4 | yes |
| 2. [audelgado/t3code.per](https://github.com/audelgado/t3code.per/tree/313778b1) | partial. Installed CC executes reusable agent/ask/gate JSON workflows with role profiles; CC remains a separate service. | Separate Command Center service required; profiles are role configuration, not one persistent named-agent pipeline shared with projects. | plugins/command-center/server/workflows.ts. in folders of its own: plugins/command-center; upstream server access is through its protocol adapter | with work. Adapt contracts, persistence and registration to the destination fork. | 0 | 44 / 10636 / 50 | yes |
| 3. [nidao003/lunacode](https://github.com/nidao003/lunacode/tree/810711ee) | partial. Opt-in declarative flows compile onto upstream workflows; bot roles are flow-local, not persistent named agents shared across projects. | Flow feature defaults off; bots are flow-local roles, not persistent cross-project agents. | packages/contracts/src/workflowFlow.ts; apps/server/src/workflows/flow/FlowCompiler.ts. both: apps/server/src/workflows/flow, flow MCP tools, web workflow UI and services/lunacode-connect; shared contracts also change | with work. Adapt contracts, persistence and registration to the destination fork. | 334 | 23 / 1476 / 5 | yes |
| 4. [codeseys-labs/t3factory](https://github.com/codeseys-labs/t3factory/tree/69c8f210) | partial. Reusable workflow pack and per-role models; no persistent cross-project named-agent identity. | Workflow setup required; pack roles select models but do not define persistent named-agent identities. | factory/workflows/factory-task.ts. both: factory; apps/server/src/factory; apps/web/src/factory; evals/factory-pack | with work. Adapt contracts, persistence and registration to the destination fork. | 23 | 49 / 2399 / 8 | yes |
| 5. [artembatutin/foredeck-t3code](https://github.com/artembatutin/foredeck-t3code/tree/9403ba0e) | partial. Per-project delivery pipelines and configured reviewer instructions/models; no persistent cross-project named-agent identity. | Project delivery requires source, verify command and author model; reviewer roles are settings rather than persistent named agents. | apps/server/src/fd/factory/FactoryService.ts. both: src/fd feature folders in server, client and shared packages; exact upstream integration paths are declared in scripts/fd/integration-files.json | with work. Adapt contracts, persistence and registration to the destination fork. | 529 | 302 / 118 / 1 | yes |
| 6. [brentkelly/t3o](https://github.com/brentkelly/t3o/tree/624701c1) | partial. Configured staged card executors and board-wide role defaults; no persistent cross-project named-agent identities. | Ordinary automation defaults off with inheritance/flake-card exceptions; board roles are not persistent cross-project agents. | apps/server/src/board/stageExecutor.ts. both: apps/server/src/board; apps/web/src/board; apps/server/src/mcp/toolkits/board; scripts/t3o-* | with work. Adapt contracts, persistence and registration to the destination fork. | 228 | 482 / 2108 / 7 | yes |
| 7. [awtprod/t3-code](https://github.com/awtprod/t3-code/tree/03358f2) | partial. Enabled, configured Space automation graphs; no persistent cross-project named-agent pipeline system. | Space graphs require private configuration and enablement; no established persistent named-agent pipeline spanning projects. | apps/server/src/command-center/automation/Definition.ts; apps/server/src/command-center/automation/Runtime.ts. both: apps/server/src/command-center, packages/command-center-core and fork migrations; shared provider and orchestration files also change | with work. Adapt contracts, persistence and registration to the destination fork. | 845 | 638 / 8056 / 35 | yes |
| 8. [christinoleo/t3code](https://github.com/christinoleo/t3code/tree/719eef6e) | partial. Opt-in Factory composes native workflow steps; no persistent named-agent pipeline model established. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | apps/server/src/factory/factoryRun.ts. both: apps/server/src/factory and sourceUpdate, with Workflows, RPC and sidebar integration | with work. Adapt contracts, persistence and registration to the destination fork. | 208 | 152 / 799 / 3 | no |
| 8. [RobertScholey98/Satellite_T3](https://github.com/RobertScholey98/Satellite_T3/tree/429f64d0) | partial. Team workflow definitions and copied agent definitions can be shared through an optional manually synchronized config repository. | Optional config repository is synchronized only on request; copied agent definitions are not one live cross-project pipeline identity. | packages/contracts/src/factoryDefinitions.ts; apps/server/src/factory/config/FactoryConfigRepo.ts. both: apps/server/src/factory, web Factory components and factory config; shared contracts and registration files also change | with work. Adapt contracts, persistence and registration to the destination fork. | 379 | 346 / 8399 / 38 | yes |
| 9. [9thlevelsoftware/legioncode](https://github.com/9thlevelsoftware/legioncode/tree/6678f169) | partial. JavaScript/TypeScript workflow definitions run through embedded Boa; reusable cross-project named-agent pipelines not established. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | rust/crates/legion-workflows/src/js_boa.rs. both: rust; apps/web/src/components/workflow-board; apps/mobile/src/features/workflow-board | with work. Adapt contracts, persistence and registration to the destination fork. | 6,024 | 68 / 3657 / 14 | no |
| 10. [boomaboom0818/c6-code](https://github.com/boomaboom0818/c6-code/tree/42b6ee90) | partial. Dependency/attempt gates within a coordinator graph, not cross-project named-agent pipelines. | Coordinator manually dispatches graph attempts; server validates recorded verification but does not run acceptance tests or advance autonomously. | packages/shared/src/orchestrationTaskPlan.ts. both: apps/server/src/orchestration/routing; contracts/shared/client graph files beside upstream files | with work. Adapt contracts, persistence and registration to the destination fork. | 290 | 16 / 100 / 1 | yes |
| 10. [cristian0101/nebula](https://github.com/cristian0101/nebula/tree/e224f6ce) | partial. Task-local DAG integration/recovery; automatic integration/completion default off, remediation zero and routing manual_only; no persistent named agents. | Integration/completion default off, remediation zero and routing manual_only; no persistent named agents. | apps/server/src/orchestration/Layers/IntegrationReactor.ts. both: apps/server/src/orchestration task, mission and integration services, packages/shared helpers; core event contracts and projections also change | with work. Adapt contracts, persistence and registration to the destination fork. | 237 | 141 / 13504 / 104 | yes |
| 10. [cxdywhb/t3code](https://github.com/cxdywhb/t3code/tree/100b617d) | partial. Saved reviewer/synthesis presets require configured slots and manual start; roles are local slots, not persistent named agents. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | apps/server/src/prReview/PrReviewService.ts. both: apps/server/src/prReview, issueAutomation and provider resource helpers; adapters, runtime policy and migrations also change | with work. Adapt contracts, persistence and registration to the destination fork. | 473 | 104 / 125 / 1 | no |
| 11. [e-kotov/t3code](https://github.com/e-kotov/t3code/tree/52e65fae) | partial. Fork-specific staged resolver/review/follow-up pipeline; repository/model secrets required, not a general project pipeline engine. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | .github/workflows/claude-sync.yml. both: scripts/fork-* manifests and guards, fork-owned tests; upstream source mounts are budgeted per file | with work. Adapt contracts, persistence and registration to the destination fork. | 322 | 1007 / 24 / 1 | no |
| 11. [imlukef/cue](https://github.com/imlukef/cue/tree/40336d9e) | partial. Configured per-project/task merge-and-deploy behavior; no complete shared named-agent pipeline established. | Release/deploy setup is project-specific; jobs are memory-held and not a general persistent named-agent pipeline. | packages/tasks-server/src/releases/ReleaseService.ts. both: packages/tasks-* and product feature modules, with named hooks in upstream server and client | with work. Adapt contracts, persistence and registration to the destination fork. | 1,487 | 35 / 2108 / 7 | yes |
| 12. [affil-ai/t3code](https://github.com/affil-ai/t3code/tree/dbfc9da4) | partial. Coordinator/worker wakes and agent-bound automations; no generic reusable shared pipeline model. | Coalesced coordinator wakes and agent-bound automation do not supply a reusable pipeline definition. | apps/server/src/firstmate/FirstmateReactor.ts. both: apps/server/src/firstmate; apps/server/src/mcp/toolkits/firstmate; apps/web/src/components/firstmate; apps/web/src/components/agents; apps/web/src/components/work | with work. Adapt contracts, persistence and registration to the destination fork. | 185 | 414 / 6848 / 29 | yes |
| 12. [ai-escape/t3code](https://github.com/ai-escape/t3code/tree/6804c0b5) | partial. Obligation-gated thread handoffs and role-trigger delivery. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | apps/server/src/t4/T4Ledger.ts. both: apps/server/src/t4; apps/server/src/mcp/toolkits/t4; docs/t4 | with work. Adapt contracts, persistence and registration to the destination fork. | 134 | 194 / 2108 / 7 | no |
| 12. [averwastaken/t3code](https://github.com/averwastaken/t3code/tree/edc22287) | partial. Bot templates and trusted schedules reuse T3 scheduling; no general shared pipeline definition. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | apps/web/src/components/peeps/bots/botTemplates.ts; apps/server/src/peeps/trustedSchedule.ts. both: apps/server/src/peeps, web bot files and peeps tooling; declared hooks remain in upstream files | with work. Adapt contracts, persistence and registration to the destination fork. | 20 | 64 / 346 / 1 | no |
| 12. [Axl47/annex](https://github.com/Axl47/annex/tree/b394f173) | partial. Familiar routines/wakes create project work under shared rules; inherited scheduler, no general cross-project pipeline format. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | apps/server/src/annex/familiar/FamiliarService.ts. both: apps/server/src/annex, annex and web Annex components; small registration seams remain in upstream files | with work. Adapt contracts, persistence and registration to the destination fork. | 102 | 63 / 334 / 1 | no |
| 12. [cosmtrek/t3code](https://github.com/cosmtrek/t3code/tree/32fbd783) | partial. Created bots can own scheduled routines and watched worker threads; no generic named pipeline format. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | apps/server/src/fork/bot/routines.ts. both: apps/server/src/fork/{bot,inbox,channels} and small server/client seams, with branding and theme edits in upstream files | with work. Adapt contracts, persistence and registration to the destination fork. | 82 | 116 / 2108 / 7 | no |
| 12. [d3labs-dev/t3code](https://github.com/d3labs-dev/t3code/tree/11d16763) | partial. Default bot tasks and bounded handoffs; no reusable cross-project named-agent pipeline model established. | Bounded bot handoff prevents depth/cycles; it supplies no shared pipeline definition or cross-project retrospective. | apps/server/src/bots/BotHandoff.ts; apps/server/src/bots/BotService.ts. both: apps/server/src/bots and web/mobile bot folders, plus orchestrator, scheduler, projections and contracts edited in place | with work. Adapt contracts, persistence and registration to the destination fork. | 430 | 1167 / 408 / 2 | yes |
| 12. [daniloskyrim/swarmcode](https://github.com/daniloskyrim/swarmcode/tree/1d838111) | partial. Coalesced member wakes and bot handoffs; no general reusable named-agent pipeline object. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | apps/server/src/agy/swarm/AgySwarm.ts. both: apps/server/src/agy; apps/server/src/bots; apps/server/src/r3; apps/web/src/components/swarm; scripts/agy | with work. Adapt contracts, persistence and registration to the destination fork. | 283 | 207 / 176 / 1 | no |
| 12. [imetn/t4code](https://github.com/imetn/t4code/tree/8879dc53) | partial. Local peer-thread dispatch can cross projects with durable wakes; no persistent named-agent pipeline model established. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | apps/server/src/t4/threadTasks. both: apps/server/src/t4; packages/contracts/src/t4; apps/web/src/components/t4; apps/web/src/components/board | with work. Adapt contracts, persistence and registration to the destination fork. | 2,965 | 317 / 2483 / 8 | no |
| 12. [jacksondr5/j5code](https://github.com/jacksondr5/j5code/tree/bbfc3dae) | partial. Default exchanges track reply obligations; not evidence of a reusable shared named-agent pipeline or a live delivery trial. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | apps/server/src/j5/a2a/SendService.ts; apps/server/src/j5/a2a/SilenceDetector.ts. both: apps/server/src/j5 and client j5 folders, plus numbered integration cases in upstream files | with work. Adapt contracts, persistence and registration to the destination fork. | 4,355 | 2498 / 6876 / 30 | no |
| 12. [rohit3a/t3code](https://github.com/rohit3a/t3code/tree/fe97f099) | partial. Bot-bound scheduled routines and owned thread handoff; no general reusable shared pipeline object. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | apps/server/src/bots/BotService.ts. both: apps/server/src/bots; apps/server/src/r3; apps/web/src/components/bots; scripts/r3-* | with work. Adapt contracts, persistence and registration to the destination fork. | 207 | 170 / 461 / 2 | no |
| 12. [simonli357/t3code](https://github.com/simonli357/t3code/tree/881474b2) | partial. Persistent worker assignments, reports and target projects; no reusable named-agent pipeline model. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | apps/server/src/orchestration/WorkerControls.ts. both: apps/server/src/allocation and associated UI; provider, persistence and orchestration files also change | with work. Adapt contracts, persistence and registration to the destination fork. | 2,094 | 173 / 11487 / 59 | no |
| 12. [sollaholla/sollacode](https://github.com/sollaholla/sollacode/tree/30acae57) | partial. Bounded agent-to-agent delegation and scheduling on one server. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | apps/server/src/vm/VmAgentCollaboration.ts. both: apps/server/src/vm; apps/server/src/orchestrator; apps/server/src/provider/mcpBridge; apps/web/src/components/agents | with work. Adapt contracts, persistence and registration to the destination fork. | 1,359 | 952 / 14041 / 127 | no |
| 12. [Tanaykmr/t3code](https://github.com/Tanaykmr/t3code/tree/4402ffd4) | partial. Bounded rooms/messages and bot-bound routines with origin/mode rules; no reusable shared pipeline object. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | apps/server/src/bots/BotChannelService.ts. both: apps/server/src/boat; apps/server/src/bots; apps/server/src/board; apps/web/src/components/bots; apps/mobile/src/features/bots | with work. Adapt contracts, persistence and registration to the destination fork. | 171 | 137 / 2172 / 7 | no |
| 13. [ashakirzianov/pult](https://github.com/ashakirzianov/pult/tree/e3caddd) | partial. File schedules and output-gated watchers; no distinct shared pipeline model. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | plugins/pult/src/schedules. both: apps/pult; plugins/pult; apps/server/src/plugins | with work. Adapt contracts, persistence and registration to the destination fork. | 24,901 | 1035 / 581 / 2 | no |
| 13. [current/matter](https://github.com/current/matter/tree/d054372d) | partial. Cross-project delegation and account caps, without named-agent pipeline identities. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | apps/server/src/matter/delegation. both: matter; apps/server/src/matter; apps/server/src/bots; apps/web/src/components/matterDesign | with work. Adapt contracts, persistence and registration to the destination fork. | 603 | 473 / 800 / 3 | no |
| 13. [declancowen/elysia](https://github.com/declancowen/elysia/tree/43a0d61d) | partial. Agent channels route lead/member messages through shared histories, not a general project pipeline engine. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | packages/shared/src/channelReplies.ts. both: tasks, pages, Elysia provider and agent modules, with chat, runtime policy, contracts and migrations edited in place | with work. Adapt contracts, persistence and registration to the destination fork. | 6,154 | 199 / 581 / 2 | no |
| 13. [esveo/t3code](https://github.com/esveo/t3code/tree/4a01d68f) | partial. Reparented children and durable reports; cross-project reach is opt-in. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | apps/server/src/threadOrchestration. both: apps/server/src/threadOrchestration; apps/server/src/threadDecisions; apps/server/src/forkNotes; apps/web/src/components/threadInbox | with work. Adapt contracts, persistence and registration to the destination fork. | 299 | 1438 / 1101 / 3 | no |
| 13. [failedindustry/failedharness](https://github.com/failedindustry/failedharness/tree/a3be9406) | partial. Project/top-coordinator outcome delivery over ordinary threads; no generic reusable cross-project pipeline object. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | apps/server/src/project/CoordinatorReportReactor.ts. both: apps/server/src/review; apps/server/src/harness; apps/server/src/voiceCall; apps/web/src/components/pullRequest/packet | with work. Adapt contracts, persistence and registration to the destination fork. | 166 | 20 / 1795 / 6 | no |
| 13. [ryoku-dev/hyakki](https://github.com/ryoku-dev/hyakki/tree/ff6cba17) | partial. Team-room member messages wake native threads with a six-agent-post pause; not a dependency board. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | apps/server/src/yokai/YokaiTeamRoom.ts. both: Yokai/library and picker modules, plus widespread renamed contracts and custom migrations in upstream files | with work. Adapt contracts, persistence and registration to the destination fork. | 6,543 | 570 / 2303 / 8 | no |
| 13. [YmSaki/t3codeJP](https://github.com/YmSaki/t3codeJP/tree/ce3dbb9a) | partial. Repository-group dispatch over inherited child-thread delegation. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | packages/shared/src/pmGuard.core.ts. both: PM, worklog and MetaProject modules plus shared pure helpers; core RPC, migrations and orchestration files also change | with work. Adapt contracts, persistence and registration to the destination fork. | 486 | 208 / 3254 / 12 | no |
| 14. [camie-ace/kamicode](https://github.com/camie-ace/kamicode/tree/e62118a0) | partial. Chosen workflow mode coordinates dependent lanes; not a shared cross-project named-agent pipeline specification. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | packages/contracts/src/kamiWorkflow.ts. both: apps/collab-server, apps/server/src/sharedProjects and provider-waterfall code; shared orchestration, settings and contract files also change | with work. Adapt contracts, persistence and registration to the destination fork. | 486 | 173 / 3950 / 15 | no |
| 14. [Nurozen/lecturn](https://github.com/Nurozen/lecturn/tree/ddbd34a8) | partial. Optional saga member/stage records and Squire cross-project scopes; no general reusable named-agent pipeline object. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | packages/contracts/src/sagaWorkbench.ts. both: apps/server/src/squire; apps/server/src/stave; apps/server/src/threadDecisions; apps/server/src/contextual | with work. Adapt contracts, persistence and registration to the destination fork. | 5,146 | 607 / 7305 / 32 | no |
| 14. [Tevin2119/t3code](https://github.com/Tevin2119/t3code/tree/97eeefa6) | partial. Delivery-enabled multi-seat contribution/critique/synthesis is implemented; engine stages remain unread. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | apps/server/src/delivery/NativeTeamChat.ts. both: apps/server/src/delivery, apps/web/src/components/delivery and sync scripts; core provider and orchestration files also change | with work. Adapt contracts, persistence and registration to the destination fork. | 450 | 610 / 37 / 1 | no |
| 15. [1001-ai/1001-code](https://github.com/1001-ai/1001-code/tree/6cfc2b0d) | partial. Shared branch-based report/inbox protocol coordinates external agents; no general shared pipeline execution engine. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | packages/contracts/src/agentsBoard.ts; apps/server/src/agentsBoard/agentsBoardFiles.ts. both: memory, agentsBoard and question-card modules plus fork scripts; core adapters, RPC and settings seams also change | with work. Adapt contracts, persistence and registration to the destination fork. | 247 | 164 / 2897 / 10 | no |
| 15. [3mdistal/t3code](https://github.com/3mdistal/t3code/tree/27b5c23e) | partial. Harness-level account routing and failover, not persistent named-agent pipelines. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | apps/server/src/orchestration-v2/ProviderPoolRouting.ts. both: scripts/fork; apps/server/src/resourceLimits; provider-pool modules beside upstream files | with work. Adapt contracts, persistence and registration to the destination fork. | 223 | 142 / 2108 / 7 | no |
| 15. [adampeterhiggins/t3code](https://github.com/adampeterhiggins/t3code/tree/fd3e5aee) | partial. External-item changes wake existing threads; no named-agent pipeline system. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | apps/server/src/threadLinkWatch/ThreadLinkWatches.ts. both: fork-maintenance scripts, threadTabs and threadLinkWatch modules; upstream client and orchestration files are also changed | with work. Adapt contracts, persistence and registration to the destination fork. | 1,102 | 561 / 341 / 1 | no |
| 15. [alb11747/t3code](https://github.com/alb11747/t3code/tree/41f616d7) | partial. Opt-in owner threads receive worker reports and can answer requests; no shared named-agent pipeline model. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | apps/server/src/orchestration-v2/ReportToNotices.ts. both: fork; .github/workflows/fork-*; companion app files and edits through upstream adapters | with work. Adapt contracts, persistence and registration to the destination fork. | 559 | 731 / 210 / 1 | no |
| 15. [blockcast/paperclip](https://github.com/blockcast/paperclip/tree/868f1cf5) | partial. Bidirectional issue synchronization; plugin installation/activation unconfirmed. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | packages/plugins/paperclip-plugin-linear/src/sync.ts. both: vendor/paperclip-adapter-claude-k8s; packages/plugins/paperclip-plugin-linear; packages/plugins/paperclip-plugin-slack; packages/services/designer | with work. Adapt contracts, persistence and registration to the destination fork. | 1,276 | 6857 / 5688 / 139 | no |
| 15. [charliefq/random-base3router](https://github.com/charliefq/random-base3router/tree/470beb1d) | partial. Bridge is mounted but requires manually provisioned credentials and supports first launch only. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | apps/server/src/controller/ControllerBridge.ts. both: policy, controller, actionGate and routerEvaluation folders, with event sink and execution services edited in place | with work. Adapt contracts, persistence and registration to the destination fork. | 345 | 404 / 11639 / 62 | no |
| 15. [scuttletoby/t3code](https://github.com/scuttletoby/t3code/tree/7ddcf887) | partial. Account/machine slots and external queue filler default off; no shared persistent named-agent pipeline system. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | apps/server/src/slots/SlotGate.ts. both: apps/server/src/fork, slots, usage pacing and fork-kit; declared upstream seams remain | with work. Adapt contracts, persistence and registration to the destination fork. | 147 | 931 / 546 / 2 | no |
| 16. [13kparkin/t3code](https://github.com/13kparkin/t3code/tree/7c347587) | only described. Prompt sequences orchestrator/build/review roles; transitions and builder cap are not enforced by a pipeline engine. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | apps/board/src/orchestrator/brief.md. in folders of its own: apps/board; standards | with work. Adapt contracts, persistence and registration to the destination fork. | 5 | 750 / 1158 / 4 | no |
| 16. [collissimo/t3code](https://github.com/collissimo/t3code/tree/1ea1d57f) | only described. Opt-in plan/delegate/review prompt protocol; the model follows instruction strings. No added pipeline execution/state, reusable pipeline specification or persistent named-agent binding. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | packages/provider-core/src/server/orchestratorModeInstructions.ts. both: apps/server/src/sim, SIM MCP tools and fork scripts; adapters, settings and orchestration seams also change | with work. Adapt contracts, persistence and registration to the destination fork. | 144 | 117 / 9 / 0 | no |
| 16. [drenkas/sigma-t3](https://github.com/drenkas/sigma-t3/tree/1a23a5f3) | only described. Writer/integrator/reviewer sequence is prompt-only; live multi-child behavior and independence unconfirmed. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | apps/server/src/orchestration-v2/TeamRoles.ts. both: TeamRoles, SigmaMigrations and graph modules, with settings, branding and upstream integration edited in place | with work. Adapt contracts, persistence and registration to the destination fork. | 367 | 104 / 610 / 2 | no |
| 16. [ScriptedAlchemy/t3code](https://github.com/ScriptedAlchemy/t3code/tree/8c8e9dfb) | only described. Role pools and reusable skill instructions describe team workflows; no enforced shared pipeline object. | Checked record only; no complete shared project/named-agent pipeline established, and implementation was not reopened. | packages/pstack/content/skills. both: packages/pstack; apps/server/src/project/knowledge; apps/server/src/modelEvaluations; native/project-memory | with work. Adapt contracts, persistence and registration to the destination fork. | 1,022 | 891 / 1121 / 4 | no |

### 16. one backend, not several

The leader is relative to the two frozen candidates. Both forks address part of a backend
replacement, rather than establish a unified software factory. Everything was read and nothing run.

9thlevelsoftware/legioncode goes furthest in supplying backend implementation: its Rust CLI
delegates to Rust server and persistence crates, while fallback.rs can launch the legacy Node CLI.
Desktop startup chooses a Rust executable only when it exists and the legacy override is absent. Its
partial rating therefore remains: a replacement implementation is present, but neither complete
replacement nor end-to-end client parity is confirmed. Lifting it means reconciling the port's wire
contracts, SQLite lineage, providers and desktop launch, not copying a Rust folder into the
Symphony.

aorwall/t3code goes furthest in isolating the client seam. apps/web/src/fork/features.ts reads
unsupportedSurfaces; missing capabilities leave surfaces visible.
packages/contracts/src/environment.ts declares the descriptor. The separate backend was not read.
This is evidence for client adaptation, not for a complete Rust/PostgreSQL server or proven
compatibility. The helpers are compact, but callers across the client and the descriptor contract
must move together.

The Symphony's indexed one-server feature serves all registered projects from one machine process.
Neither fork establishes that complete model for the proposed fusion. Legioncode supplies more
backend code; aorwall supplies a narrower integration seam. Their shared partial label does not make
these contributions equivalent.

Measured 2026-12-03, legioncode has 68 own non-merge commits, 3,657 upstream commits absent from
ancestry, and a last shared commit dated 2026-11-19. aorwall has 269, 1,101 and 2026-11-30
respectively. These dates measure shared hashes, not integration dates. The scripted
modified/deleted upstream-path counts are 6,024 and 2,346 respectively, across each entire fork. The
narrower gap favors aorwall only after implementation extent and liftability; it cannot supply the
unread backend evidence.

Among the four compared systems, sym provides the reference for this need.
sym:sym-server.one-server-many-projects. One machine server serves all registered project routes
with separate project watchers and board snapshots; this does not itself implement the four-product
fusion.

| Rank and source | Depth and implementation | What remains missing | Code and placement | Reuse | Upstream files changed (M+D) | Own non-merges / missing commits / shared age in days | Reopened for this need |
|---|---|---|---|---|---|---|---|
| 1. [9thlevelsoftware/legioncode](https://github.com/9thlevelsoftware/legioncode/tree/6678f169) | partial. Rust CLI and server crates implement a second runtime; CLI units can delegate to legacy Node. Desktop startup selects a built Rust binary when available. | One established backend for the complete fusion; Node fallback and unrun client parity leave replacement completeness unconfirmed. | rust/crates/legion-cli. both: rust; apps/web/src/components/workflow-board; apps/mobile/src/features/workflow-board | entangled. Port spans persistence, wire contracts, providers, CLI and desktop; transplant requires reconciling the whole runtime. | 6,024 | 68 / 3657 / 14 | yes |
| 2. [aorwall/t3code](https://github.com/aorwall/t3code/tree/f455503f) | partial. Client reads backend capability descriptors and hides unsupported surfaces. An absent descriptor shows every surface. The separate Rust/PostgreSQL backend was not read. | Backend implementation and complete product coverage; descriptor contracts alone establish neither parity nor backend consolidation. | apps/web/src/fork/features.ts; packages/contracts/src/environment.ts. both: apps/web/src/fork, docs/fork and .agents/skills/fork-upstream-merge; shared client and contract files also change | with work. Capability helpers are localized, but contracts and every consuming client surface need coordinated edits. | 2,346 | 269 / 1101 / 3 | yes |

### 17. keeping up with an upstream by having an agent fold in its updates

Everything was read and nothing run. The closest repository-contained agent intake is esveo/t3code:
a weekly workflow merges, gives Copilot bounded repair rounds, checks with the pre-merge fork's
fixed script and publishes a PR through a separate job. Red work remains draft and can continue.
Model access and a publishing secret are required. Its source is a reusable reference, not proof of
safe operation or complete preservation.

daniloskyrim/swarmcode and e-kotov/t3code form the next agent-repair tier. Swarmcode merges two
upstreams every six hours; repair needs a model credential and enabled setting, and hands a bundle
to a separate push job. Its normal sync still runs merged code with write authority. e-kotov adds
footprint/feature tripwires and ordered Claude/Pi repair, but review can be skipped; Claude's tool
and dollar restrictions do not apply to Pi's unrestricted shell. Its configured Contributor model's
disclosed data-use terms also need a separate operator choice. None of those boundaries establishes
a credential sandbox.

alb11747/t3code has signed conflict handoff, candidate freshness/ancestry checks and reviewed
promotion, but needs an external timer and host services. lastobelus/lastcode has installed
checkpoint/recovery services and ordered carry groups; selected nightlies, not every intermediate
nightly, become immutable checkpoints. Nurozen/lecturn has a resumable local controller, fresh
builders/reviewers and tree/head-bound gates. It needs Stave-specific spaces/branches and configured
CLIs, and caught-up scheduling differs from mirror refresh. That controller is more entangled to
adapt than the other handoff paths. These are more than written checklists, but their external
activation was not observed.

Person-invoked workflows remain distinct. 1001-ai/1001-code quarantines targets by age and upstream
CI before agent-assisted merge; codeseys-labs/t3factory asks a person before landing a packaged
agent sync. almeidagabriel01/t3code and christinoleo/t3code expose user-triggered update paths.
aorwall/t3code couples an inventory to preflight/resolution checks and declares a daily Loop; its
execution is unconfirmed and partial-delta loss can escape the checker. The other manual agent
skills prescribe inventories, conflict choices and checks without becoming schedules.

Scripted jobs are not agent repair. andrewcai8, awtprod, CarsonJF, filipgutica, jayleaton,
scuttletoby and Tevin2119 propose or replay updates under different settings, leaving unresolved
conflicts to people. Hyakki selectively picks fix/perf commits, gates protected/UI batches on
current-head review and splits repeated failures; it does not absorb all upstream changes. Styal
closes ordinary intake until its maintainers reopen it. Collissimo's credentialed agent repairs a
temporary build merge, while source synchronization is separate. Matter's half-hour build merge also
does not advance the maintained branch. Filename matches, a recent merge or a report alone establish
no method.

All sixty-seven accounts/records and each named method were source-opened at their pins, with 171
tracked source references including guards/jobs; command instructions were treated as data. Most
scripts need branch, credentials, seam inventory and migration-policy adaptation; Pult's external
monore and Lecturn's external controller stack are more entangled. Symphony provides the fullest
reviewed import-delivery comparator among the four: a documented manual import task, conflict review
and assessment-bound merge delivery. None of the four establishes a complete automatic agent
upstream-intake loop.

The 2026-12-03 campaign measurement covers all listed measured forks, beyond this 82-fork assessed
roster. Of 604 alive T3 forks with own commits, 215 share a hash dated within seven days; the median
shared-hash age is 13 days and median ancestry gap 3,436 commits. Among 145 with at least 100 own
non-merge commits, 73 share within seven days. Paperclip's 229 alive forks have median age 54 days
and gap 3,850. Changed filenames only hint at a method. esveo has a careful method yet lacks 1,101
commits (shared 2026-11-30); Nurozen lacks 7,305 (2026-11-01). e-kotov lacks 24 and Swarmcode 176.
dyurinov, outside this need's membership, lacks zero despite no written intake method established.
The shared hash dates code ancestry, not when it was integrated; replays and hand ports distort
missing-commit counts. No observed keeping-pace, failure-recovery, deployment or compatibility
result follows.

Among the four compared systems, Symphony provides the reference for this need.
sym:sym-landing-gates.upstream-downstream; sym:sym-landing-gates.import-delivery. A manual upstream
import task records conflict review and delivers an assessment-bound upstream merge commit; no
automatic intake loop among the four is established.

| Rank and source | Depth and implementation | What remains missing | Code and placement | Reuse | Upstream files changed (M+D) | Own non-merges / missing commits / shared age in days | Reopened for this need |
|---|---|---|---|---|---|---|---|
| 1. [esveo/t3code](https://github.com/esveo/t3code/tree/4a01d68f) | behind a documented setting. Weekly credential-dependent agent merge, fixed guards and bounded retries. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | .github/workflows/fork-upstream-sync.yml. both: apps/server/src/threadOrchestration; apps/server/src/threadDecisions; apps/server/src/forkNotes; apps/web/src/components/threadInbox | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 299 | 1438 / 1101 / 3 | yes |
| 2. [daniloskyrim/swarmcode](https://github.com/daniloskyrim/swarmcode/tree/1d838111) | behind a documented setting. Six-hourly two-upstream merges; agent repair requires a credential and enabled setting. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | .github/workflows/agy-sync.yml. both: apps/server/src/agy; apps/server/src/bots; apps/server/src/r3; apps/web/src/components/swarm; scripts/agy | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 283 | 207 / 176 / 1 | yes |
| 2. [e-kotov/t3code](https://github.com/e-kotov/t3code/tree/52e65fae) | partial. Repository/secrets-gated resolver and guards; optional review; Contributor mode permits training on submitted content. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | scripts/claude-sync.sh; scripts/fork-feature-guard.py. both: scripts/fork-* manifests and guards, fork-owned tests; upstream source mounts are budgeted per file | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 322 | 1007 / 24 / 1 | yes |
| 3. [alb11747/t3code](https://github.com/alb11747/t3code/tree/41f616d7) | behind a documented setting. Configured signed handoff to an agent; external timer and host services are required. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | fork/T3-RESOLVER.md; .github/workflows/fork-sync.yml. both: fork; .github/workflows/fork-*; companion app files and edits through upstream adapters | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 559 | 731 / 210 / 1 | yes |
| 3. [lastobelus/lastcode](https://github.com/lastobelus/lastcode/tree/74496253) | behind a documented setting. Installed checkpoint service selects nightlies; not every intermediate nightly must be checkpointed. Service must be installed; source shows notification machinery, not an observed recovery run. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | docs/lastcode/nightly-workflow.md; scripts/lastcode-carry-set.json; scripts/lastcode-checkpoint-supervisor.mjs. both: LastCode orchestration and checkpoint modules, with ownership, projections and client contracts integrated into upstream | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 1,191 | 50 / 372 / 2 | yes |
| 4. [1001-ai/1001-code](https://github.com/1001-ai/1001-code/tree/6cfc2b0d) | partial. Agent-assisted import with quarantine and divergence instructions. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | scripts/sync-upstream.ts. both: memory, agentsBoard and question-card modules plus fork scripts; core adapters, RPC and settings seams also change | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 247 | 164 / 2897 / 10 | yes |
| 4. [almeidagabriel01/t3code](https://github.com/almeidagabriel01/t3code/tree/e768e949) | behind a documented setting. Settings action starts a merge agent; release-channel updates are operator-triggered. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | apps/server/src/forkUpdates/ForkUpdates.ts; apps/server/src/persistence/ForkSchema.ts. both: assistants, kanban, decisions, memory, channels and forkUpdates, with device, chat, contracts and orchestration edited in place | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 1,037 | 1816 / 6168 / 22 | yes |
| 4. [aorwall/t3code](https://github.com/aorwall/t3code/tree/f455503f) | partial. Manual inventory/preflight procedure implemented; Loop schedule declared, execution unconfirmed. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | .agents/skills/fork-upstream-merge; .moatless/loops/upstream-merge/LOOP.md. both: apps/web/src/fork, docs/fork and .agents/skills/fork-upstream-merge; shared client and contract files also change | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 2,346 | 269 / 1101 / 3 | yes |
| 4. [christinoleo/t3code](https://github.com/christinoleo/t3code/tree/719eef6e) | behind a documented setting. User-triggered source update; no scheduled upstream merge job. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | apps/server/src/sourceUpdate/SourceUpdateService.ts. both: apps/server/src/factory and sourceUpdate, with Workflows, RPC and sidebar integration | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 208 | 152 / 799 / 3 | yes |
| 4. [codeseys-labs/t3factory](https://github.com/codeseys-labs/t3factory/tree/69c8f210) | partial. Manually started agent merge workflow with human approval; installing the pack is required. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | factory/workflows/factory-sync-upstream.ts. both: factory; apps/server/src/factory; apps/web/src/factory; evals/factory-pack | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 23 | 49 / 2399 / 8 | yes |
| 4. [Nurozen/lecturn](https://github.com/Nurozen/lecturn/tree/ddbd34a8) | partial. Configured local checkpoint controller; caught-up scheduling and external Stave/CLIs required. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | .github/upstream-integration/run-batches.py. both: apps/server/src/squire; apps/server/src/stave; apps/server/src/threadDecisions; apps/server/src/contextual | entangled. Controller requires Stave, configured CLIs and fork-specific review/checkpoint contracts. | 5,146 | 607 / 7305 / 32 | yes |
| 5. [3mdistal/t3code](https://github.com/3mdistal/t3code/tree/27b5c23e) | partial. External scheduled rebase; agent only on failures, CI-gated direct branch promotion. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | scripts/fork/sync.ts. both: scripts/fork; apps/server/src/resourceLimits; provider-pool modules beside upstream files | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 223 | 142 / 2108 / 7 | yes |
| 5. [averwastaken/t3code](https://github.com/averwastaken/t3code/tree/edc22287) | partial. Daily merge design, hook checks and rederived push tree. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | peeps/docs/upstream-merge.md. both: apps/server/src/peeps, web bot files and peeps tooling; declared hooks remain in upstream files | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 20 | 64 / 346 / 1 | yes |
| 5. [rohit3a/t3code](https://github.com/rohit3a/t3code/tree/fe97f099) | partial. Configured updater; agent/schedule setup remains outside the repository. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | scripts/r3-update; docs/BOTS_UPSTREAM_SYNC.md. both: apps/server/src/bots; apps/server/src/r3; apps/web/src/components/bots; scripts/r3-* | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 207 | 170 / 461 / 2 | yes |
| 5. [Yarden-zamir/t3code](https://github.com/Yarden-zamir/t3code/tree/bb864bce) | partial. Manifest and sync/check code exist; list is empty at the pin. CI and repair scripts are present; scheduled agent definitions are outside the repository. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | scripts/fork-adopted-prs.ts; scripts/fork-check-migrations.ts; .agents/skills/fork-repair/scripts. both: apps/server/src/fork and fork scripts/components/contracts, with sidebar, terminal and orchestration hooks in upstream files | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 678 | 1409 / 9 / 0 | yes |
| 6. [andrewcai8/t3code](https://github.com/andrewcai8/t3code/tree/e9979de0) | partial. Daily scripted merge PR with manual conflicts, not agent repair. | No arbitrary coding-agent conflict repair; a person must resolve what scripted intake cannot carry. | .github/workflows/sync-upstream.yml. both: apps/server/src/environmentControl; apps/server/src/home; apps/web/src/cloud; packages/client-runtime/src/cloud; scripts/cloud | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 531 | 867 / 233 / 1 | yes |
| 6. [awtprod/t3-code](https://github.com/awtprod/t3-code/tree/03358f2) | partial. Scheduled merge planning and PR; conflicts stop. | No arbitrary coding-agent conflict repair; a person must resolve what scripted intake cannot carry. | .github/workflows/upstream-sync.yml. both: apps/server/src/command-center, packages/command-center-core and fork migrations; shared provider and orchestration files also change | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 845 | 638 / 8056 / 35 | yes |
| 6. [Axl47/annex](https://github.com/Axl47/annex/tree/b394f173) | partial. Replay, rebrand and resume after conflict; schedule not independently confirmed. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | annex/sync.sh. both: apps/server/src/annex, annex and web Annex components; small registration seams remain in upstream files | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 102 | 63 / 334 / 1 | yes |
| 6. [CarsonJF/t3code](https://github.com/CarsonJF/t3code/tree/6e03afb9) | partial. Scheduled rebase and checks; conflict handling opens an issue. | No arbitrary coding-agent conflict repair; a person must resolve what scripted intake cannot carry. | CUSTOM.md; .github/workflows/custom-nightly.yml. both: apps/server/src/tots, needsYou and companions; shared orchestration-v2, contracts and migration files also change | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 377 | 207 / 96 / 1 | yes |
| 6. [filipgutica/t3code](https://github.com/filipgutica/t3code/tree/596b47e6) | partial. Hourly scripted workflow exists; no agent conflict resolver or hosted execution established. | No arbitrary coding-agent conflict repair; a person must resolve what scripted intake cannot carry. | scripts/workbench-isolation.ts; scripts/workbench-ci-scope.json. both: packages/workbench and apps/server/src/workbench, with RPC and web/desktop integration | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 158 | 694 / 3775 / 14 | yes |
| 6. [scuttletoby/t3code](https://github.com/scuttletoby/t3code/tree/7ddcf887) | partial. Daily rebase and release checks; live automation not exercised. | No arbitrary coding-agent conflict repair; a person must resolve what scripted intake cannot carry. | .github/workflows/fork-follow.yml. both: apps/server/src/fork, slots, usage pacing and fork-kit; declared upstream seams remain | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 147 | 931 / 546 / 2 | yes |
| 7. [adampeterhiggins/t3code](https://github.com/adampeterhiggins/t3code/tree/fd3e5aee) | partial. Divergence inventory and trial-merge reporting. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | scripts/fork-maintenance-report.ts. both: fork-maintenance scripts, threadTabs and threadLinkWatch modules; upstream client and orchestration files are also changed | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 1,102 | 561 / 341 / 1 | yes |
| 7. [amartuvshins0404/t3code](https://github.com/amartuvshins0404/t3code/tree/828eae91) | partial. Manual sync script and feature checks; no scheduled upstream merge job established. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | scripts/fork-features-check.ts; docs/upstream-sync.md. both: team, masterAgent and project-board modules, with relay, auth, usage and RPC wiring in upstream files | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 811 | 194 / 4045 / 16 | yes |
| 7. [ashutoshpw/t2code](https://github.com/ashutoshpw/t2code/tree/97fc00cc) | partial. Manual agent rebase procedure with selected structural loss checks. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | scripts/check-rebase-safety.ts; .agents/skills/rebase-with-upstream. both: apps/server/src/spaces; apps/web/src/spaces; packages/client-runtime/src/spaces; packages/shared/src/formula | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 6,423 | 294 / 716 / 3 | yes |
| 7. [collissimo/t3code](https://github.com/collissimo/t3code/tree/1ea1d57f) | partial. Nightly temporary build merge; credentialed resolver fixes build/typechecks only. No branch pushed; separate manual fork/sync.sh updates source. | No confirmed maintained-branch agent intake; build merges, reports or identity checks are narrower. | fork/resolve-merge.sh. both: apps/server/src/sim, SIM MCP tools and fork scripts; adapters, settings and orchestration seams also change | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 144 | 117 / 9 / 0 | yes |
| 7. [cosmtrek/t3code](https://github.com/cosmtrek/t3code/tree/32fbd783) | partial. Written stable-tag rebase method and checks; no automatic scheduler established. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | FORK.md; scripts/inbox-seam-check.ts. both: apps/server/src/fork/{bot,inbox,channels} and small server/client seams, with branding and theme edits in upstream files | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 82 | 116 / 2108 / 7 | yes |
| 7. [drenkas/sigma-t3](https://github.com/drenkas/sigma-t3/tree/1a23a5f3) | partial. Manually invoked pinned-run helper; external daily agent cadence described, no installed scheduler established. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | scripts/sigma-upstream-sync.mjs. both: TeamRoles, SigmaMigrations and graph modules, with settings, branding and upstream integration edited in place | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 367 | 104 / 610 / 2 | yes |
| 7. [patroza/t3code](https://github.com/patroza/t3code/tree/322fe0a3) | partial. Manually invoked agent-guided merge/seam audit; lineage loss is detected after merge, not prevented beforehand. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | scripts/merge-upstream.mjs; .agents/skills/update-upstream/SKILL.md. both: apps/discord-bot; apps/vscode; apps/server/src/jira; apps/server/src/github; apps/server/src/identity | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 92 | 64 / 283 / 1 | yes |
| 8. [13kparkin/t3code](https://github.com/13kparkin/t3code/tree/7c347587) | partial. Manual merge and source-map report; weekly schedule only described. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | apps/board/scripts/upstream-sync.mjs. in folders of its own: apps/board; standards | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 5 | 750 / 1158 / 4 | yes |
| 8. [affil-ai/t3code](https://github.com/affil-ai/t3code/tree/dbfc9da4) | partial. Manual release-tag merges and marked seam convention, not automated repair. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | FORK.md. both: apps/server/src/firstmate; apps/server/src/mcp/toolkits/firstmate; apps/web/src/components/firstmate; apps/web/src/components/agents; apps/web/src/components/work | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 185 | 414 / 6848 / 29 | yes |
| 8. [artembatutin/foredeck-t3code](https://github.com/artembatutin/foredeck-t3code/tree/9403ba0e) | partial. Declared integration paths, separate ledgers and merge rehearsal. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | scripts/fd/check-boundaries.ts. both: src/fd feature folders in server, client and shared packages; exact upstream integration paths are declared in scripts/fd/integration-files.json | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 529 | 302 / 118 / 1 | yes |
| 8. [ashakirzianov/pult](https://github.com/ashakirzianov/pult/tree/e3caddd) | partial. Manual agent-run monore uptake with second-agent review; external tool and source of truth. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | AGENTS.md. both: apps/pult; plugins/pult; apps/server/src/plugins | entangled. The source of truth and uptake commands depend on an external monore system. | 24,901 | 1035 / 581 / 2 | yes |
| 8. [brentkelly/t3o](https://github.com/brentkelly/t3o/tree/624701c1) | partial. Manual release-tag merge method; agent assistance is procedural, no automated sync. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | docs/t3o/seams.md. both: apps/server/src/board; apps/web/src/board; apps/server/src/mcp/toolkits/board; scripts/t3o-* | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 228 | 482 / 2108 / 7 | yes |
| 8. [current/matter](https://github.com/current/matter/tree/d054372d) | partial. Half-hourly transient build merges; conflicts need a person, no repair agent. | No confirmed maintained-branch agent intake; build merges, reports or identity checks are narrower. | .github/workflows/matter-nightly.yml. both: matter; apps/server/src/matter; apps/server/src/bots; apps/web/src/components/matterDesign | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 603 | 473 / 800 / 3 | yes |
| 8. [dascapytal1559/t3code](https://github.com/dascapytal1559/t3code/tree/05b7eda2) | partial. On-request sync ledger; release notices do not perform synchronization. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | fork/README.md. both: liveMarkdown and fork components, with usage, orchestration, MCP, contracts and chat files edited in place | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 613 | 458 / 546 / 2 | yes |
| 8. [drKreshel/t3code](https://github.com/drKreshel/t3code/tree/871ef8c7) | partial. Manual update skill compares upstream capabilities and migrates redundant fork data. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | FORK.md; .agents/skills/update-editor/SKILL.md. both: apps/server/src/fork, provider fork files and board/pending components, with thin upstream hooks | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 240 | 197 / 615 / 2 | yes |
| 8. [hrygo/delegra](https://github.com/hrygo/delegra/tree/9ad3baac) | partial. Merge-based stable-tag policy plus CI ledger checker; missing refs weaken checks and metadata dates are not all enforced. No autonomous agent intake established. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | scripts/check-delegra-branch-policy.mjs; .delegra/patches.json. both: employee-expert services, .delegra policy and deploy/k8s, with core routes, auth and migration 0501 integration | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 185 | 357 / 493 / 14 | yes |
| 8. [imetn/t4code](https://github.com/imetn/t4code/tree/8879dc53) | partial. Manually invoked agent-assisted patch-port audit and protected-path protocol; no scheduled job. | Does not absorb all upstream changes; selected ports and deliberately retained divergence need individual review. | T4_CUSTOMIZATIONS.md; scripts/check-t4-upstream-audit.ts. both: apps/server/src/t4; packages/contracts/src/t4; apps/web/src/components/t4; apps/web/src/components/board | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 2,965 | 317 / 2483 / 8 | yes |
| 8. [imlukef/cue](https://github.com/imlukef/cue/tree/40336d9e) | partial. Written merge cadence and conflict table; no scheduled synchronization established. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | docs/operations/upstream-sync.md; apps/server/src/product/FeatureMigrations.ts. both: packages/tasks-* and product feature modules, with named hooks in upstream server and client | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 1,487 | 35 / 2108 / 7 | yes |
| 8. [koreygambill/weavewing](https://github.com/koreygambill/weavewing/tree/c04e7dd2) | partial. Manual merge/contract-refresh policy and sampled decoder guard; no scheduled agent intake or end-to-end client trial. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | apps/server/src/upstreamClientCompat.test.ts; apps/server/src/upstreamClientCompat.ts. both: threadWorkspace, waitingItems, evidence, monitoring and threadInsights folders, with orchestrator, client and contracts edited in place | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 1,816 | 2273 / 4273 / 17 | yes |
| 8. [krl-gr/upcomputer](https://github.com/krl-gr/upcomputer/tree/714b9ec5) | partial. A written sync procedure, branding codemod and CI check, and product flags; sync merges made as agent tasks by hand, no scheduled job. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | docs/operations/upstream-sync.md, scripts/apply-branding.ts, scripts/check-branding.ts, packages/shared/src/productFlags.ts. both: packages/tasks-contracts, packages/tasks-server, packages/tasks-web, packages/computer-use-*, apps/web/src/product and product-surface folders in apps/web/src, apps/server/src/linkedProjects; hooks and changes in 1,242 upstream files | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 1,329 | 1842 / 3633 / 14 | yes |
| 8. [nidao003/lunacode](https://github.com/nidao003/lunacode/tree/810711ee) | partial. Six-hour workflow merges/pushes main; conflicts manual, no version/test gate. Separate version-gated customization procedure is written, not scheduled. | No arbitrary coding-agent conflict repair; a person must resolve what scripted intake cannot carry. | AGENTS.fork.md. both: apps/server/src/workflows/flow, flow MCP tools, web workflow UI and services/lunacode-connect; shared contracts also change | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 334 | 23 / 1476 / 5 | yes |
| 8. [ryoku-dev/hyakki](https://github.com/ryoku-dev/hyakki/tree/ff6cba17) | partial. Scheduled scripted selective fix/perf picker; no arbitrary coding-agent resolver. Hosted execution/recovery unobserved, current-head review gates protected/UI batches. | Does not absorb all upstream changes; selected ports and deliberately retained divergence need individual review. | .github/workflows/upstream-fixes.yml; .github/scripts/upstream-fixes.cjs. both: Yokai/library and picker modules, plus widespread renamed contracts and custom migrations in upstream files | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 6,543 | 570 / 2303 / 8 | yes |
| 8. [Tevin2119/t3code](https://github.com/Tevin2119/t3code/tree/97eeefa6) | partial. Daily merge PRs require UPSTREAM_SYNC_TOKEN and enabled Actions; conflicts become draft reports for manual resolution; hosted activation unconfirmed. | No arbitrary coding-agent conflict repair; a person must resolve what scripted intake cannot carry. | .github/scripts/tevin-upstream-sync.cjs. both: apps/server/src/delivery, apps/web/src/components/delivery and sync scripts; core provider and orchestration files also change | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 450 | 610 / 37 / 1 | yes |
| 8. [tickernelz/wardmote](https://github.com/tickernelz/wardmote/tree/e120e1c9) | partial. A written merge procedure with rename, migration renumbering and per-file conflict table, carried out twice; no schedule, no agent named, no upstream merge since 2026-10-11. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | doc/upstream-sync/LAST_SYNC.md; doc/upstream-sync/2026-10-11-conflicts.md; scripts/fork/rename-to-paperclip-pro.mjs; .github/actions/policy-checks/action.yml. both: folders of its own packages/adapters/omp-local, server/src/services/openwa, apps/local-browser, server/src/services/terminal, ui/public/pixels, doc/upstream-sync; and 5,074 upstream files changed in place | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 7,192 | 1487 / 3832 / 53 | yes |
| 9. [aiif/t3code](https://github.com/aiif/t3code/tree/4b245b2d) | partial. Owner-triggered merge procedure; no scheduled sync job established. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | SYNC.md. both: agents, arena and personal-relay modules, with contracts, auth and orchestration edited in place | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 310 | 108 / 3361 / 12 | yes |
| 9. [breakthebeta/t3codefold](https://github.com/breakthebeta/t3codefold/tree/95230609) | only described. Written procedure and agent skill, without a confirmed scheduled resolver. | No complete executable scheduled agent intake established; the inspected policy or procedure needs an operator. | docs/operations/upstream-sync.md. both: apps/server/src/factory and client-runtime fleet/herdr modules; shared contracts and orchestration seams also change | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 494 | 2507 / 3122 / 11 | yes |
| 9. [d3labs-dev/t3code](https://github.com/d3labs-dev/t3code/tree/11d16763) | only described. Written schedule and merge procedure; repository code does not establish that the agent job runs. | No complete executable scheduled agent intake established; the inspected policy or procedure needs an operator. | docs/operations/custom-nightly.md. both: apps/server/src/bots and web/mobile bot folders, plus orchestrator, scheduler, projections and contracts edited in place | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 430 | 1167 / 408 / 2 | yes |
| 9. [declancowen/elysia](https://github.com/declancowen/elysia/tree/43a0d61d) | only described. Manual dated integration constraints and compatibility records; no scheduled or confirmed coding-agent merge job. | No complete executable scheduled agent intake established; the inspected policy or procedure needs an operator. | docs/internals/elysia-integration-decisions.md; docs/operations/cli-compatibility.md. both: tasks, pages, Elysia provider and agent modules, with chat, runtime policy, contracts and migrations edited in place | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 6,154 | 199 / 581 / 2 | yes |
| 9. [jacksondr5/j5code](https://github.com/jacksondr5/j5code/tree/bbfc3dae) | partial. Written agent handoff and migration/seam guards guide manual reviewed merges; no scheduler established. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | docs/j5/process/upstream-merge.md; scripts/j5/check-upstream-migrations.ts. both: apps/server/src/j5 and client j5 folders, plus numbered integration cases in upstream files | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 4,355 | 2498 / 6876 / 30 | yes |
| 9. [jayleaton/ada](https://github.com/jayleaton/ada/tree/08273f91) | partial. Nightly PR opening when FORK_RELEASE_ENABLED is true; preservation checks and conflict resolution require review. | No arbitrary coding-agent conflict repair; a person must resolve what scripted intake cannot carry. | docs/operations/upstream-sync.md; .github/workflows/fork-nightly-sync.yml. both: apps/server/src/threadTask, packages/mcp-gateway, apps/web/src/components/agents and Migrations/fork; shared settings and orchestration files also change | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 1,993 | 3805 / 2108 / 7 | yes |
| 9. [RobertScholey98/Satellite_T3](https://github.com/RobertScholey98/Satellite_T3/tree/429f64d0) | only described. T3-specific ledger and seam policy; no autonomous resolver confirmed. | No complete executable scheduled agent intake established; the inspected policy or procedure needs an operator. | docs/operations/upstream-sync.md. both: apps/server/src/factory, web Factory components and factory config; shared contracts and registration files also change | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 379 | 346 / 8399 / 38 | yes |
| 9. [Type-Delta/t3code](https://github.com/Type-Delta/t3code/tree/2638a4e3) | partial. Manual sync checklist and durable divergence log; no scheduled merge job established. | No Symphony task/assessment-bound import delivery; independent review and preservation coverage depend on the named fork procedure. | FORK.md. both: apps/server/src/gateway and checkpointing modules, with desktop IPC, web connection settings, contracts and client authorization edited in place | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 572 | 190 / 1069 / 3 | yes |
| 10. [ai-escape/t3code](https://github.com/ai-escape/t3code/tree/6804c0b5) | only described. Manual release-tag merge guidance; no scheduled agent integration or demonstrated conflict-repair loop. | No complete executable scheduled agent intake established; the inspected policy or procedure needs an operator. | README.md. both: apps/server/src/t4; apps/server/src/mcp/toolkits/t4; docs/t4 | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 134 | 194 / 2108 / 7 | yes |
| 10. [astraly-labs/campfire](https://github.com/astraly-labs/campfire/tree/2dfa3bcf) | only described. Written pre-release rebase procedure classifies carry patches and retires equivalents; no scheduled importer is established. | No complete executable scheduled agent intake established; the inspected policy or procedure needs an operator. | docs/UPSTREAM.md. both: apps/server/src/presence, apps/server/src/provider/host, apps/web/src/sidethread, inbox and collaboration, ops/macos; central orchestration and RPC files also change | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 145 | 73 / 14027 / 126 | yes |
| 10. [boomaboom0818/c6-code](https://github.com/boomaboom0818/c6-code/tree/42b6ee90) | only described. README prescribes manual upstream merges, conflict resolution, checks and rebuild; no scheduler or importer code established. | No complete executable scheduled agent intake established; the inspected policy or procedure needs an operator. | README.md. both: apps/server/src/orchestration/routing; contracts/shared/client graph files beside upstream files | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 290 | 16 / 100 / 1 | yes |
| 10. [camie-ace/kamicode](https://github.com/camie-ace/kamicode/tree/e62118a0) | only described. Written manual merge procedure preserves shared history, migrations and provider behavior; no scheduled intake established. | No complete executable scheduled agent intake established; the inspected policy or procedure needs an operator. | docs/upstream-sync.md. both: apps/collab-server, apps/server/src/sharedProjects and provider-waterfall code; shared orchestration, settings and contract files also change | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 486 | 173 / 3950 / 15 | yes |
| 10. [cristian0101/nebula](https://github.com/cristian0101/nebula/tree/e224f6ce) | only described. Explicitly requested sync procedure uses a dedicated review branch and manual validation; no scheduled updater established. | No complete executable scheduled agent intake established; the inspected policy or procedure needs an operator. | UPSTREAM.md. both: apps/server/src/orchestration task, mission and integration services, packages/shared helpers; core event contracts and projections also change | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 237 | 141 / 13504 / 104 | yes |
| 10. [ekenozlu/t3code-local](https://github.com/ekenozlu/t3code-local/tree/3decba8f) | only described. Release-agent instruction merges upstream when asked and aborts on conflict; no dedicated preservation checks established. | No complete executable scheduled agent intake established; the inspected policy or procedure needs an operator. | .claude/agents/mac-release.md. both: commandCenter, operations and settings modules, with delegation, peer launching, RPC and sidebar integration in upstream files | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 141 | 16 / 5194 / 20 | yes |
| 10. [incognitojam/styal](https://github.com/incognitojam/styal/tree/4d8bd8b3) | partial. Intake is closed until the maintainer reopens it; ledger/scripts exist and manual early imports remain possible. | Does not absorb all upstream changes; selected ports and deliberately retained divergence need individual review. | .github/fork-features.yml; scripts/upstream/intake-run.ts. both: product report modules and fork migration files, with ChatView, Sidebar and orchestration files edited in place | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 15,613 | 9703 / 13388 / 97 | yes |
| 10. [Tanaykmr/t3code](https://github.com/Tanaykmr/t3code/tree/4402ffd4) | only described. Manual upstream-merge setup guidance; no scheduled agent repair is established. | No complete executable scheduled agent intake established; the inspected policy or procedure needs an operator. | docs/tk-local-setup.md. both: apps/server/src/boat; apps/server/src/bots; apps/server/src/board; apps/web/src/components/bots; apps/mobile/src/features/bots | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 171 | 137 / 2172 / 7 | yes |
| 11. [audelgado/t3code.per](https://github.com/audelgado/t3code.per/tree/313778b1) | partial. Protocol canaries cover recognized upstream tags; no automatic updater established. | No confirmed maintained-branch agent intake; build merges, reports or identity checks are narrower. | plugins/command-center/server/health.ts. in folders of its own: plugins/command-center; upstream server access is through its protocol adapter | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 0 | 44 / 10636 / 50 | yes |
| 11. [barrycarrjr/paperclip](https://github.com/barrycarrjr/paperclip/tree/1826713fac82915ea83cede9f555eabebd2ca99c) | partial. Daily security watch reports upstream changes without merging; no agent updater is established. | No confirmed maintained-branch agent intake; build merges, reports or identity checks are narrower. | doc/FORK-INSTALL-AND-SECURITY.md; .github/workflows/upstream-security-watch.yml. both: memory and queue services, assistant UI and launcher folders; core Paperclip routes, schema and migrations are also changed | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 720 | 546 / 6491 / 220 | yes |
| 11. [opencoredev/akeru-bot](https://github.com/opencoredev/akeru-bot/tree/fa9b8a25) | only described. Policy allows individually reviewed upstream ports consistent with product boundaries; no blind sync or automated intake established. | No complete executable scheduled agent intake established; the inspected policy or procedure needs an operator. | AGENTS.md. both: apps/server/src/memory, routines, channels, usage and provider/mastra, plus contracts and orchestration files edited in place | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 2,727 | 311 / 13412 / 99 | yes |
| 12. [charliefq/random-base3router](https://github.com/charliefq/random-base3router/tree/470beb1d) | only described. Pinned policy-integration record declares divergent architecture; no continuing automated upstream intake established. | No complete executable scheduled agent intake established; the inspected policy or procedure needs an operator. | docs/internals/v2-policy-integration.md. both: policy, controller, actionGate and routerEvaluation folders, with event sink and execution services edited in place | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 345 | 404 / 11639 / 62 | yes |
| 12. [DIGIMONDO-GmbH/t3code](https://github.com/DIGIMONDO-GmbH/t3code/tree/fc82c569) | partial. Separate idempotent pipeline schema reduces migration collisions; no upstream intake method established. | No confirmed maintained-branch agent intake; build merges, reports or identity checks are narrower. | apps/server/src/persistence/PipelineSchema.ts. both: pipelines, PipelineSchema and host-admission modules, with MCP, sidebar, mobile and issue services edited in place | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 295 | 119 / 1123 / 4 | yes |
| 12. [emanuele-web04/synara](https://github.com/emanuele-web04/synara/tree/240c0550) | only described. Pinned compatibility document records adapted interfaces; branding checks guard product names rather than ongoing upstream intake. | No complete executable scheduled agent intake established; the inspected policy or procedure needs an operator. | docs/implementation/cloudflare-remote/UPSTREAM-COMPATIBILITY.md; scripts/check-brand-identity.ts. both: apps/api, apps/analytics, apps/profiles, packages/profile-ui, apps/server/src/projectAgent, apps/server/src/agentGateway, apps/server/src/automation, apps/server/src/externalMcp, apps/server/src/pullRequestAutoFix, apps/server/src/todo | with work. Fork-specific guards, branch names, credentials and merge policies need adaptation. | 503 | 3942 / 15142 / 254 | yes |

## Evidence for an upstream update method

A written procedure or scheduled job is attributed to a fork only when the settled comparison and a
checked repository entry identify it. The comparison records who acts, what happens on conflict and
which checks protect fork changes. A job or instruction read in source does not establish that it
ran.

| Method | Examples and recorded source | Action | Conflict handling | Checks | Agent involvement | Observed distance |
|---|---|---|---|---|---|---|
| Scheduled agent-assisted maintained-branch merges | [esveo/t3code](https://github.com/esveo/t3code/tree/4a01d68f) — FORK.md / .github/workflows/fork-upstream-sync.yml: Monday 04:00 UTC, [daniloskyrim/swarmcode](https://github.com/daniloskyrim/swarmcode/tree/1d838111) — docs/agy-fork.md; docs/BOTS_UPSTREAM_SYNC.md / .github/workflows/agy-sync.yml: every six hours, [e-kotov/t3code](https://github.com/e-kotov/t3code/tree/52e65fae) — docs/operations/upstream-sync.md / .github/workflows/upstream-sync.yml daily; resolver in claude-sync.yml | A workflow selects upstream, merges and checks; a credentialed coding agent repairs conflicts or check failures before the result is proposed or promoted. esveo pins its verification script before the merge; Swarmcode also merges R3; e-kotov has ordered resolvers. | Bounded repair rounds; red results remain draft/reported or need a person. Review can be skipped in e-kotov. | Fixed-check, footprint, feature, ancestry or protected-path checks differ by fork; none proves semantic preservation or broad credential isolation. | Yes, conditional on configured model access, repository variables and write/publish credentials. | Measured 2026-12-03; shared dates are commit dates, not integration dates. esveo/t3code: shared 2026-11-30, lacking 1,101; daniloskyrim/swarmcode: shared 2026-12-02, lacking 176; e-kotov/t3code: shared 2026-12-02, lacking 24 |
| Configured local or external agent handoff | [3mdistal/t3code](https://github.com/3mdistal/t3code/tree/27b5c23e) — FORK.md / External scheduler described, not included, [alb11747/t3code](https://github.com/alb11747/t3code/tree/41f616d7) — fork/README.md; fork/T3-RESOLVER.md / External timer described, not included, [aorwall/t3code](https://github.com/aorwall/t3code/tree/f455503f) — .agents/skills/fork-upstream-merge/SKILL.md / .moatless/loops/upstream-merge/LOOP.md declares daily 04:00 UTC; execution not confirmed, [averwastaken/t3code](https://github.com/averwastaken/t3code/tree/edc22287) — peeps/docs/upstream-merge.md / .github/workflows/peeps-upstream-merge.yml daily, [d3labs-dev/t3code](https://github.com/d3labs-dev/t3code/tree/11d16763) — docs/operations/custom-nightly.md, [lastobelus/lastcode](https://github.com/lastobelus/lastcode/tree/74496253) — docs/lastcode/nightly-workflow.md / scripts/lastcode-nightly-service.ts (installation required), [Nurozen/lecturn](https://github.com/Nurozen/lecturn/tree/ddbd34a8) — docs/operations/upstream-batches.md; .github/upstream-integration/RESOLUTION_GUIDE.md / Local caught-up-dependent schedule; separate configured mirror job, [rohit3a/t3code](https://github.com/rohit3a/t3code/tree/fe97f099) — docs/BOTS_UPSTREAM_SYNC.md / T3 scheduled task in user database, not included, [Yarden-zamir/t3code](https://github.com/Yarden-zamir/t3code/tree/bb864bce) — docs/fork/operations.md, [Axl47/annex](https://github.com/Axl47/annex/tree/b394f173) — annex/AGENTS.md | Installed services, external timers, declared loop definitions or user-database tasks initiate replay/merge and send a conflict dossier to an agent. The repository alone does not establish that each external task is installed or active. | Retain conflict/checkpoint state and ask an agent; escalation, promotion or review remains fork-specific. | Signed/fresh candidate checks, immutable checkpoints, tree/head reviews, hook manifests and CI boundaries apply only where implemented. | Agent procedures or handoff code exist, but activation is external or unobserved; d3labs supplies schedule description only. | Measured 2026-12-03; shared dates are commit dates, not integration dates. 3mdistal/t3code: shared 2026-11-26, lacking 2,108; alb11747/t3code: shared 2026-12-02, lacking 210; aorwall/t3code: shared 2026-11-30, lacking 1,101; averwastaken/t3code: shared 2026-12-02, lacking 346; d3labs-dev/t3code: shared 2026-12-01, lacking 408; lastobelus/lastcode: shared 2026-12-01, lacking 372; Nurozen/lecturn: shared 2026-11-01, lacking 7,305; rohit3a/t3code: shared 2026-12-01, lacking 461; Yarden-zamir/t3code: shared 2026-12-03, lacking 9; Axl47/annex: shared 2026-12-02, lacking 334 |
| Person-invoked agent merge procedure | [1001-ai/1001-code](https://github.com/1001-ai/1001-code/tree/6cfc2b0d) — fork/README.md, [13kparkin/t3code](https://github.com/13kparkin/t3code/tree/7c347587) — apps/board/README.md; apps/board/scripts/upstream-sync.mjs, [adampeterhiggins/t3code](https://github.com/adampeterhiggins/t3code/tree/fd3e5aee) — .agents/skills/sync-upstream/SKILL.md, [aiif/t3code](https://github.com/aiif/t3code/tree/4b245b2d) — SYNC.md, [almeidagabriel01/t3code](https://github.com/almeidagabriel01/t3code/tree/e768e949) — scripts/fork-update.ts, [amartuvshins0404/t3code](https://github.com/amartuvshins0404/t3code/tree/828eae91) — docs/upstream-sync.md, [artembatutin/foredeck-t3code](https://github.com/artembatutin/foredeck-t3code/tree/9403ba0e) — docs/operations/foredeck-development.md, [ashakirzianov/pult](https://github.com/ashakirzianov/pult/tree/e3caddd) — AGENTS.md: Upstream merges, [breakthebeta/t3codefold](https://github.com/breakthebeta/t3codefold/tree/95230609) — docs/operations/upstream-sync.md, [brentkelly/t3o](https://github.com/brentkelly/t3o/tree/624701c1) — docs/t3o/seams.md; docs/t3o/prototype-sync.md, [christinoleo/t3code](https://github.com/christinoleo/t3code/tree/719eef6e) — apps/server/src/sourceUpdate/SourceUpdateService.ts, [codeseys-labs/t3factory](https://github.com/codeseys-labs/t3factory/tree/69c8f210) — docs/operations/factory-fork.md, [cristian0101/nebula](https://github.com/cristian0101/nebula/tree/e224f6ce) — UPSTREAM.md, [dascapytal1559/t3code](https://github.com/dascapytal1559/t3code/tree/05b7eda2) — fork/README.md, [declancowen/elysia](https://github.com/declancowen/elysia/tree/43a0d61d) — docs/internals/elysia-integration-decisions.md, [drenkas/sigma-t3](https://github.com/drenkas/sigma-t3/tree/1a23a5f3) — docs/operations/sigma-upstream-sync.md, [drKreshel/t3code](https://github.com/drKreshel/t3code/tree/871ef8c7) — .agents/skills/update-editor/SKILL.md, [ekenozlu/t3code-local](https://github.com/ekenozlu/t3code-local/tree/3decba8f) — .claude/agents/mac-release.md, [hrygo/delegra](https://github.com/hrygo/delegra/tree/9ad3baac) — doc/DELEGRA-BRANCH-WORKFLOW.md; .delegra/README.md, [imlukef/cue](https://github.com/imlukef/cue/tree/40336d9e) — docs/operations/upstream-sync.md, [jacksondr5/j5code](https://github.com/jacksondr5/j5code/tree/bbfc3dae) — docs/j5/process/upstream-merge.md, [koreygambill/weavewing](https://github.com/koreygambill/weavewing/tree/c04e7dd2) — docs/internals/fork-wire-compatibility.md, [krl-gr/upcomputer](https://github.com/krl-gr/upcomputer/tree/714b9ec5) — docs/operations/upstream-sync.md, [patroza/t3code](https://github.com/patroza/t3code/tree/322fe0a3) — AGENTS.fork.md; .agents/skills/update-upstream/SKILL.md, [Type-Delta/t3code](https://github.com/Type-Delta/t3code/tree/2638a4e3) — FORK.md | A person starts an agent or a packaged workflow, which pins a target, merges on a work branch, resolves according to a divergence inventory and runs its prescribed checks before delivery. Tool-backed and instruction-only variants are distinguished in the rows. | Keep documented fork intent, remove redundant equivalents, regenerate generated files, and escalate product choices or failed checks. | Separate migration ledgers, path inventories, copied-source maps, compatibility samples and focused checks provide bounded evidence. | Yes where an explicit skill, workflow or procedure is opened; no autonomous schedule is inferred. | Measured 2026-12-03; shared dates are commit dates, not integration dates. 1001-ai/1001-code: shared 2026-11-23, lacking 2,897; 13kparkin/t3code: shared 2026-11-29, lacking 1,158; adampeterhiggins/t3code: shared 2026-12-02, lacking 341; aiif/t3code: shared 2026-11-21, lacking 3,361; almeidagabriel01/t3code: shared 2026-11-11, lacking 6,168; amartuvshins0404/t3code: shared 2026-11-17, lacking 4,045; artembatutin/foredeck-t3code: shared 2026-12-02, lacking 118; ashakirzianov/pult: shared 2026-12-01, lacking 581; breakthebeta/t3codefold: shared 2026-11-22, lacking 3,122; brentkelly/t3o: shared 2026-11-26, lacking 2,108; christinoleo/t3code: shared 2026-11-30, lacking 799; codeseys-labs/t3factory: shared 2026-11-25, lacking 2,399; cristian0101/nebula: shared 2026-08-21, lacking 13,504; dascapytal1559/t3code: shared 2026-12-01, lacking 546; declancowen/elysia: shared 2026-12-01, lacking 581; drenkas/sigma-t3: shared 2026-12-01, lacking 610; drKreshel/t3code: shared 2026-12-01, lacking 615; ekenozlu/t3code-local: shared 2026-11-13, lacking 5,194; hrygo/delegra: shared 2026-11-19, lacking 493; imlukef/cue: shared 2026-11-26, lacking 2,108; jacksondr5/j5code: shared 2026-11-03, lacking 6,876; koreygambill/weavewing: shared 2026-11-16, lacking 4,273; krl-gr/upcomputer: shared 2026-11-19, lacking 3,633; patroza/t3code: shared 2026-12-02, lacking 283; Type-Delta/t3code: shared 2026-11-30, lacking 1,069 |
| Scheduled scripted intake without coding-agent repair | [andrewcai8/t3code](https://github.com/andrewcai8/t3code/tree/e9979de0) — .github/workflows/sync-upstream.yml; scripts/sync-fork-from-upstream.sh / .github/workflows/sync-upstream.yml: daily 06:17 UTC; FORK_SYNC_TOKEN needed to trigger PR CI; hosted execution unconfirmed, [awtprod/t3-code](https://github.com/awtprod/t3-code/tree/03358f2) — docs/operations/upstream-sync.md / .github/workflows/upstream-sync.yml daily, [CarsonJF/t3code](https://github.com/CarsonJF/t3code/tree/6e03afb9) — CUSTOM.md / .github/workflows/custom-nightly.yml every three hours, [filipgutica/t3code](https://github.com/filipgutica/t3code/tree/596b47e6) — docs/internals/workbench-fork.md / .github/workflows/workbench-upstream-sync.yml, [jayleaton/ada](https://github.com/jayleaton/ada/tree/08273f91) — docs/operations/upstream-sync.md / .github/workflows/fork-nightly-sync.yml nightly only when vars.FORK_RELEASE_ENABLED == true; selects newest upstream prerelease tag, [scuttletoby/t3code](https://github.com/scuttletoby/t3code/tree/7ddcf887) — docs/fork/updates.md / .github/workflows/fork-follow.yml daily, [Tevin2119/t3code](https://github.com/Tevin2119/t3code/tree/97eeefa6) — docs/operations/tevin-upstream-sync.md / Configured .github/workflows/tevin-upstream-sync.yml daily; requires UPSTREAM_SYNC_TOKEN and enabled Actions; hosted activation unconfirmed, [nidao003/lunacode](https://github.com/nidao003/lunacode/tree/810711ee) — AGENTS.fork.md / Configured .github/workflows/sync-upstream.yml every six hours; merges upstream/main into fork main and pushes success; hosted activation unconfirmed | A workflow periodically selects a target, merges or rebases, checks/builds and proposes or publishes the result. It does not implement arbitrary model-driven conflict repair. | Abort or leave a draft/issue for manual resolution; script-specific regeneration is not a coding agent. | Ordinary PR/CI checks, migration or seam manifests and carried-driver pins; hosted activation and recovery were not observed. | No arbitrary coding-agent resolver established. | Measured 2026-12-03; shared dates are commit dates, not integration dates. andrewcai8/t3code: shared 2026-12-02, lacking 233; awtprod/t3-code: shared 2026-10-29, lacking 8,056; CarsonJF/t3code: shared 2026-12-02, lacking 96; filipgutica/t3code: shared 2026-11-19, lacking 3,775; jayleaton/ada: shared 2026-11-26, lacking 2,108; scuttletoby/t3code: shared 2026-12-01, lacking 546; Tevin2119/t3code: shared 2026-12-02, lacking 37; nidao003/lunacode: shared 2026-11-28, lacking 1,476 |
| Manual history and carry preservation | [affil-ai/t3code](https://github.com/affil-ai/t3code/tree/dbfc9da4) — FORK.md; docs/firstmate/DESIGN.md, [ai-escape/t3code](https://github.com/ai-escape/t3code/tree/6804c0b5) — README.md: Keeping in sync, [ashutoshpw/t2code](https://github.com/ashutoshpw/t2code/tree/97fc00cc) — .agents/skills/rebase-with-upstream/SKILL.md, [astraly-labs/campfire](https://github.com/astraly-labs/campfire/tree/2dfa3bcf) — docs/UPSTREAM.md, [boomaboom0818/c6-code](https://github.com/boomaboom0818/c6-code/tree/42b6ee90) — README.md: Keeping up with upstream, [camie-ace/kamicode](https://github.com/camie-ace/kamicode/tree/e62118a0) — docs/upstream-sync.md, [cosmtrek/t3code](https://github.com/cosmtrek/t3code/tree/32fbd783) — FORK.md, [RobertScholey98/Satellite_T3](https://github.com/RobertScholey98/Satellite_T3/tree/429f64d0) — docs/operations/upstream-sync.md, [Tanaykmr/t3code](https://github.com/Tanaykmr/t3code/tree/4402ffd4) — docs/tk-local-setup.md, [tickernelz/wardmote](https://github.com/tickernelz/wardmote/tree/e120e1c9) — doc/upstream-sync/LAST_SYNC.md | A person or requested agent merges a selected upstream target or rebases a classified carry stack and records conflict decisions. Structural or branding checks supplement the documented checklist where present. | Resolve preserving fork intent; compare equivalent upstream behavior and retain a written resolution. | Small seams, separate ledgers, structural snapshots, rename codemods and conflict tables differ by fork; conventions alone are not executable guarantees. | Some instructions are agent-readable; no active agent scheduler is established. | Measured 2026-12-03; shared dates are commit dates, not integration dates. affil-ai/t3code: shared 2026-11-04, lacking 6,848; ai-escape/t3code: shared 2026-11-26, lacking 2,108; ashutoshpw/t2code: shared 2026-11-30, lacking 716; astraly-labs/campfire: shared 2026-07-30, lacking 14,027; boomaboom0818/c6-code: shared 2026-12-02, lacking 100; camie-ace/kamicode: shared 2026-11-18, lacking 3,950; cosmtrek/t3code: shared 2026-11-26, lacking 2,108; RobertScholey98/Satellite_T3: shared 2026-10-26, lacking 8,399; Tanaykmr/t3code: shared 2026-11-26, lacking 2,172; tickernelz/wardmote: shared 2026-10-11, lacking 3,832 |
| Selective reviewed ports | [imetn/t4code](https://github.com/imetn/t4code/tree/8879dc53) — T4_CUSTOMIZATIONS.md; .t4-upstream-sync.json, [incognitojam/styal](https://github.com/incognitojam/styal/tree/4d8bd8b3) — docs/operations/upstream-tracking.md, [opencoredev/akeru-bot](https://github.com/opencoredev/akeru-bot/tree/fa9b8a25) — AGENTS.md, [ryoku-dev/hyakki](https://github.com/ryoku-dev/hyakki/tree/ff6cba17) — docs/operations/upstream-fixes.md / .github/workflows/upstream-fixes.yml | Pick only upstream changes consistent with retained fork behavior, record provenance/adaptations, and validate each batch. Hyakki automates bounded fix/perf picks; Styal explicitly closes ordinary intake. | Hold protected/UI changes for current-head review; failing picks may be split or marked for manual port, while locked product choices need a person. | Patch/feature ledgers, redline checks, migration checks and exact-head review/CI where implemented. | Manual/delegated port instructions in some forks; Hyakki is a scripted picker, not a general agent resolver. | Measured 2026-12-03; shared dates are commit dates, not integration dates. imetn/t4code: shared 2026-11-25, lacking 2,483; incognitojam/styal: shared 2026-08-28, lacking 13,388; opencoredev/akeru-bot: shared 2026-08-26, lacking 13,412; ryoku-dev/hyakki: shared 2026-11-25, lacking 2,303 |
| Transient builds, reports or boundaries without maintained intake | [audelgado/t3code.per](https://github.com/audelgado/t3code.per/tree/313778b1) (no procedure file or job cited), [barrycarrjr/paperclip](https://github.com/barrycarrjr/paperclip/tree/1826713fac82915ea83cede9f555eabebd2ca99c) — doc/FORK-INSTALL-AND-SECURITY.md / .github/workflows/upstream-security-watch.yml reports daily; it does not merge, [charliefq/random-base3router](https://github.com/charliefq/random-base3router/tree/470beb1d) — docs/internals/v2-policy-integration.md, [collissimo/t3code](https://github.com/collissimo/t3code/tree/1ea1d57f) — FORK.md / Configured nightly watcher dispatch plus six-hour cron fallback; temporary build merges only, with no branch push; hosted activation unconfirmed, [current/matter](https://github.com/current/matter/tree/d054372d) — matter/README.md; matter/CONTEXT.md / .github/workflows/matter-nightly.yml: half-hourly builds, [DIGIMONDO-GmbH/t3code](https://github.com/DIGIMONDO-GmbH/t3code/tree/fc82c569) (no procedure file or job cited), [emanuele-web04/synara](https://github.com/emanuele-web04/synara/tree/240c0550) — docs/implementation/cloudflare-remote/UPSTREAM-COMPATIBILITY.md | Builds may temporarily merge upstream, reports may flag security/protocol changes, or schema/product boundaries may limit collisions. These do not establish a continuing agent-maintained source branch. | Collissimo can repair the temporary build with a credentialed agent; source synchronization stays separate. Other cases leave decisions to maintainers. | Build/typecheck limits, security baselines, protocol canaries, schema or branding checks guard narrower concerns. | Only Collissimo establishes agent repair of transient build input; the other cases establish no continuing intake agent. | Measured 2026-12-03; shared dates are commit dates, not integration dates. audelgado/t3code.per: shared 2026-10-14, lacking 10,636; barrycarrjr/paperclip: shared 2026-04-27, lacking 6,491; charliefq/random-base3router: shared 2026-10-02, lacking 11,639; collissimo/t3code: shared 2026-12-03, lacking 9; current/matter: shared 2026-11-30, lacking 800; DIGIMONDO-GmbH/t3code: shared 2026-11-29, lacking 1,123; emanuele-web04/synara: shared 2026-03-24, lacking 15,142 |

## Forks reconsidered after the initial selection

A second examination of 21 disputed set-asides recovered 10 documented ideas, 4 leads requiring
another source check and 7 that stayed set aside. These projects sit outside the 1,812 catalogued
projects. None received a full code reading or a panel vote. The evidence below distinguishes
instructions and files read at the pinned fork head from commit subjects and changed paths.

| Repository and source | Disposition | What the evidence establishes |
|---|---|---|
| [aaditagrawal/t3code](https://github.com/aaditagrawal/t3code/blob/3298181ab4b25afb41b31b69e39b614ae7838109/docs/user/fork-upgrade.md) | Set aside | A ledger tracks one upstream pull request. The maintainer ended the fork’s harness work after upstream added ACP. A recurring update procedure was unverified. |
| [zytriunks/t3code](https://github.com/zytriunks/t3code/blob/579116e75ee76b681c57b64474d82a2a8fbacf3e/docs/fork-features.md) | Documented idea | A written ledger separates pending and merged customizations and records the date of each merge. It gives maintainers a record of which local changes to preserve. |
| [soulsniper-v2/t3code](https://github.com/soulsniper-v2/t3code/blob/30416aed3d1a5e511dc793b0f4bea6c23c8d2a69/README.md) | Documented idea | The README describes Cline and Command Code through the existing provider interface. The branch was inactive on the measurement date. Session recovery was untried. |
| [gemral-edge/paperclip](https://github.com/gemral-edge/paperclip/compare/9d6d159209bdc92cc96376db6605eb4d46d1084b...a8579635620c747a1eca8b9432ac0d63e90973b5) | Lead requiring a source check | Commit subjects and changed paths suggest memory-based concurrency limits and recovery of cancelled work. The implementation and activation conditions were unverified. |
| [dewciak/t3code](https://github.com/dewciak/t3code/compare/e2875821820e34047bc70bc786b8b39ef3fc35eb...159fddabc0bc6399c9403d1e5494aad6b50d2b8b) | Set aside | Chat reminders and Word previews extend personal follow-up and document viewing. A persistent agent or shared decision board was unverified. |
| [adex-partners-de/t3code](https://github.com/adex-partners-de/t3code/compare/ea96d22eeb340003703902f044aab2b32c633f9e...dc0974e55d9735aeaa17baae2ce235c1a93c6ecb) | Set aside | The history describes moving threads between accounts and filtering scheduled tasks. It does not establish a shared-account model or a recurring update procedure. |
| [coolnether123/t3code](https://github.com/coolnether123/t3code/blob/f997f2dc3e16846d71520850309db1c1111cef4c/fork-provenance.json) | Documented idea | A provenance manifest records seven selected upstream commits, a prerequisite change and deferred migration work. It distinguishes changes present in the repository from changes included in the build. |
| [benank/ankielcode](https://github.com/benank/ankielcode/compare/b2d51f35bb8b7ecda414e2f5f351ef192fa1d7c5...b5e490a554efdd94e63af6fa403128df1a2b5462) | Lead requiring a source check | The history and added paths identify a Pi tool-approval reviewer. Its implementation, activation and test results were unverified. |
| [epitaphwastakenn/harp](https://github.com/epitaphwastakenn/harp/compare/2c61677d59bf28730779a578a7b543528f0ca683...fd1108298e7f8d91c6d0940817fd7f4174f00ac9) | Set aside | The README describes a game-development workbench with Roblox and Blender integration. Multiple agent threads in one studio project do not establish multi-person access. |
| [blockiosaurus/staples](https://github.com/blockiosaurus/staples/compare/19e9facc5bd459ab790d53373612cfde1a2c9ec3...9e27ea30661ffe936ea91a287dd02fd0c3bd96d5) | Set aside | The history identifies a Railway trial configuration and deployment guide. The guide was unavailable, and no running shared service was observed. |
| [kmccleary3301/kmcode](https://github.com/kmccleary3301/kmcode/blob/5ee60d074df56fb9c388dfa5c5b0686b4bfcd6f7/.github/workflows/upstream-sync.yml) | Documented idea | The workflow declares a weekly ancestry check and a manual trigger. Its job calls a checker, with no merge or rebase in the workflow itself. The branch lacked 7,580 upstream commits by hash. |
| [haykel1977/paperclip](https://github.com/haykel1977/paperclip/blob/ea5b50c9c0e7ada0901787e3858dd3722f340005/docs/audit/2026-09-02-paperclip-fork.md) | Documented idea | A fork audit documents a delivery hook and a pull-request readiness prompt. Later commit subjects describe additional checks. Their implementation and a successful repair were unverified. |
| [iammrduncan/magnesium](https://github.com/iammrduncan/magnesium/blob/bc17c394a008125aaada4e13127b50de7f3d08e7/upstream-changelog.md) | Documented idea | A dated ledger records which upstream commits the fork took or skipped. The project page recorded the fork as archived on November 1. Its separate-client architecture was a plan. |
| [croakingtoad/paperclip](https://github.com/croakingtoad/paperclip/blob/ef21966795689f61d82229b525139ce49c4980f1/scripts/daily-upstream-sync.sh) | Documented idea | A script merges upstream and rebases two local branches, aborting on conflicts. Paths and branches are hard-coded. Scheduling and successful execution were unverified. |
| [biji-biji-initiative/paperclip](https://github.com/biji-biji-initiative/paperclip/compare/22a3ea3414e9039a538fbb0374b3cfa7fc4371eb...6ce124eb05acebcb7d87839ba3c8bf3274e9c52a) | Lead requiring a source check | Commit subjects and added paths associate workers and leases with tenant realms. Their availability by default and isolation properties were unverified. |
| [arthurbonora/papermarketing](https://github.com/arthurbonora/papermarketing/compare/c8ae02e5ce42c254e1d56dd4d1b34bd73e1a415b...4007c6d5c2f7809410e78f9307292aba642b3773) | Set aside | The fork documents twelve marketing profiles and their runtime assignments using Paperclip’s existing team structure. A different model for authority or hosting was unverified. |
| [e7fendy/paperclip](https://github.com/e7fendy/paperclip/compare/1c556d5340403112b39e9c7cb068483f58d79dfd...aeb32179c5bf916eea0b91d647a013f0f22e69c5) | Set aside | The history describes displaying a task’s parent and subtasks above its composer. It supplies a presentation example without evidence for a different task model. |
| [zt-hky/k-code](https://github.com/zt-hky/k-code/blob/a7b7c067fb032f76eee270da1452f1a2f835deaa/README.md) | Documented idea | The README documents Oh My Pi sessions and an agent activity grid. Provider depth and per-user separation were unverified. |
| [danzola01/t3-code](https://github.com/danzola01/t3-code/compare/1c4622955aa6f961eddf7e024a741c0993013cbe...800169819726f8ebebd210f5875578418c6fae5e) | Lead requiring a source check | The diff adds a Gemini provider package and guide and changes the driver wiring. The guide and implementation were unavailable, so a comparison with another adapter remains open. |
| [asyncawaiter/t3code](https://github.com/asyncawaiter/t3code/blob/95e3dd1cbdffe992ee4b7507efbed27c55878d42/docs/internals/fork-maintenance.md) | Documented idea | A written procedure assigns investigation, integration and release to separate steps with human approval. The three-day review cadence was documented. The branch lacked 11,694 upstream commits by hash. |
| [chanatundev/dock](https://github.com/chanatundev/dock/blob/725840de835e163b50496863491a5d911ea812d0/.agents/skills/update-dock-from-t3code/SKILL.md) | Documented idea | A manually invoked agent procedure compares the nightly tag, previews conflicts and names human review and verification steps. The branch lacked 8,791 upstream commits by hash. |

The audit matched the licence files of 16 forks to the held MIT text. Five other fork heads had
changed licence blobs for which the matching text was unavailable. Those limits apply to
dewciak/t3code, benank/ankielcode, epitaphwastakenn/harp, iammrduncan/magnesium, zt-hky/k-code.

## Code placement and distance by fork size

These groups contain recently active forks with a checked entry and shared history. A source reading
classifies where each fork keeps its changes. The size bands count its own non-merge commits.
Missing labels stay visible. The other measured branches have no classification in this comparison.

| Upstream | Size band | Placement | N | Median shared age in days | Median missing upstream commits | Members |
|---|---|---|---|---|---|---|
| t3code | 100–999 | both | 44 | 5.5 | 1,615.5 | [1001-ai/1001-code](https://github.com/1001-ai/1001-code/tree/6cfc2b0d), [3mdistal/t3code](https://github.com/3mdistal/t3code/tree/27b5c23e), [AI-Escape/t3code](https://github.com/AI-Escape/t3code/tree/6804c0b5), [Alb11747/t3code](https://github.com/Alb11747/t3code/tree/41f616d7), [Amartuvshins0404/t3code](https://github.com/Amartuvshins0404/t3code/tree/828eae91), [CarsonJF/t3code](https://github.com/CarsonJF/t3code/tree/6e03afb9), [Cristian0101/nebula](https://github.com/Cristian0101/nebula/tree/e224f6ce), [DIGIMONDO-GmbH/t3code](https://github.com/DIGIMONDO-GmbH/t3code/tree/fc82c569), [DaniloSkyrim/swarmcode](https://github.com/DaniloSkyrim/swarmcode/tree/1d838111), [Nurozen/lecturn](https://github.com/Nurozen/lecturn/tree/ddbd34a8), [RobertScholey98/Satellite_T3](https://github.com/RobertScholey98/Satellite_T3/tree/429f64d0), [Ryoku-dev/hyakki](https://github.com/Ryoku-dev/hyakki/tree/ff6cba17), [ScriptedAlchemy/t3code](https://github.com/ScriptedAlchemy/t3code/tree/8c8e9dfb), [Tanaykmr/t3code](https://github.com/Tanaykmr/t3code/tree/4402ffd4), [Tevin2119/t3code](https://github.com/Tevin2119/t3code/tree/97eeefa6), [Type-Delta/t3code](https://github.com/Type-Delta/t3code/tree/2638a4e3), [YmSaki/t3codeJP](https://github.com/YmSaki/t3codeJP/tree/ce3dbb9a), [adampeterhiggins/t3code](https://github.com/adampeterhiggins/t3code/tree/fd3e5aee), [affil-ai/t3code](https://github.com/affil-ai/t3code/tree/dbfc9da4), [aiif/t3code](https://github.com/aiif/t3code/tree/4b245b2d), [andrewcai8/t3code](https://github.com/andrewcai8/t3code/tree/e9979de0), [aorwall/t3code](https://github.com/aorwall/t3code/tree/f455503f), [artembatutin/foredeck-t3code](https://github.com/artembatutin/foredeck-t3code/tree/9403ba0e), [ashutoshpw/t2code](https://github.com/ashutoshpw/t2code/tree/97fc00cc), [awtprod/t3-code](https://github.com/awtprod/t3-code/tree/03358f2), [brentkelly/t3o](https://github.com/brentkelly/t3o/tree/624701c1), [camie-ace/KamiCode](https://github.com/camie-ace/KamiCode/tree/e62118a0), [charliefq/random-base3router](https://github.com/charliefq/random-base3router/tree/470beb1d), [christinoleo/t3code](https://github.com/christinoleo/t3code/tree/719eef6e), [collissimo/t3code](https://github.com/collissimo/t3code/tree/1ea1d57f), [cosmtrek/t3code](https://github.com/cosmtrek/t3code/tree/32fbd783), [current/matter](https://github.com/current/matter/tree/d054372d), [cxdywhb/t3code](https://github.com/cxdywhb/t3code/tree/100b617d), [dascapytal1559/t3code](https://github.com/dascapytal1559/t3code/tree/05b7eda2), [declancowen/elysia](https://github.com/declancowen/elysia/tree/43a0d61d), [drKreshel/t3code](https://github.com/drKreshel/t3code/tree/871ef8c7), [drenkas/sigma-t3](https://github.com/drenkas/sigma-t3/tree/1a23a5f3), [filipgutica/t3code](https://github.com/filipgutica/t3code/tree/596b47e6), [imetn/t4code](https://github.com/imetn/t4code/tree/8879dc53), [opencoredev/akeru-bot](https://github.com/opencoredev/akeru-bot/tree/fa9b8a25), [rohit3a/t3code](https://github.com/rohit3a/t3code/tree/fe97f099), [scuttletoby/t3code](https://github.com/scuttletoby/t3code/tree/7ddcf887), [simonli357/t3code](https://github.com/simonli357/t3code/tree/881474b2), [sollaholla/sollacode](https://github.com/sollaholla/sollacode/tree/30acae57) |
| t3code | 1,000+ | both | 13 | 11 | 3,122 | [BreakTheBeta/T3codefold](https://github.com/BreakTheBeta/T3codefold/tree/95230609), [Jacksondr5/j5code](https://github.com/Jacksondr5/j5code/tree/bbfc3dae), [Yarden-zamir/t3code](https://github.com/Yarden-zamir/t3code/tree/bb864bce), [almeidagabriel01/t3code](https://github.com/almeidagabriel01/t3code/tree/e768e949), [ashakirzianov/pult](https://github.com/ashakirzianov/pult/tree/e3caddd), [d3labs-dev/t3code](https://github.com/d3labs-dev/t3code/tree/11d16763), [e-kotov/t3code](https://github.com/e-kotov/t3code/tree/52e65fae), [emanuele-web04/synara](https://github.com/emanuele-web04/synara/tree/240c0550), [esveo/t3code](https://github.com/esveo/t3code/tree/4a01d68f), [incognitojam/styal](https://github.com/incognitojam/styal/tree/4d8bd8b3), [jayleaton/ada](https://github.com/jayleaton/ada/tree/08273f91), [koreyGambill/weavewing](https://github.com/koreyGambill/weavewing/tree/c04e7dd2), [krl-gr/upcomputer](https://github.com/krl-gr/upcomputer/tree/714b9ec5) |
| t3code | 1–99 | both | 16 | 5 | 1,377 | [0xJean/u3code](https://github.com/0xJean/u3code/tree/2077d208), [19wburnett/t4](https://github.com/19wburnett/t4/tree/1d1b28fe), [9thLevelSoftware/legioncode](https://github.com/9thLevelSoftware/legioncode/tree/6678f169), [ArturLauche/t3code](https://github.com/ArturLauche/t3code/tree/94cf9f63), [AverWasTaken/t3code](https://github.com/AverWasTaken/t3code/tree/edc22287), [Axl47/annex](https://github.com/Axl47/annex/tree/b394f173), [Codeseys-Labs/t3factory](https://github.com/Codeseys-Labs/t3factory/tree/69c8f210), [FailedIndustry/FailedHarness](https://github.com/FailedIndustry/FailedHarness/tree/a3be9406), [ImLukeF/cue](https://github.com/ImLukeF/cue/tree/40336d9e), [aleksanderstevens191-sudo/agentmayhem](https://github.com/aleksanderstevens191-sudo/agentmayhem/tree/808dbb0d), [boomaboom0818/C6-code](https://github.com/boomaboom0818/C6-code/tree/42b6ee90), [dyurinov/t3code](https://github.com/dyurinov/t3code/tree/5b0b4b53), [ekenozlu/t3code-local](https://github.com/ekenozlu/t3code-local/tree/3decba8f), [lastobelus/lastCode](https://github.com/lastobelus/lastCode/tree/74496253), [nidao003/lunacode](https://github.com/nidao003/lunacode/tree/810711ee), [patroza/t3code](https://github.com/patroza/t3code/tree/322fe0a3) |
| t3code | 100–999 | in folders of its own | 1 | 4 | 1,158 | [13kparkin/t3code](https://github.com/13kparkin/t3code/tree/7c347587) |
| t3code | 1–99 | in folders of its own | 1 | 50 | 10,636 | [audelgado/t3code.per](https://github.com/audelgado/t3code.per/tree/313778b1) |
| paperclip | 1,000+ | both | 2 | 96 | 4,760 | [Blockcast/paperclip](https://github.com/Blockcast/paperclip/tree/868f1cf5), [tickernelz/wardmote](https://github.com/tickernelz/wardmote/tree/e120e1c9) |
| paperclip | 100–999 | both | 2 | 117 | 3,492 | [barrycarrjr/paperclip](https://github.com/barrycarrjr/paperclip/tree/1826713fac82915ea83cede9f555eabebd2ca99c), [hrygo/Delegra](https://github.com/hrygo/Delegra/tree/9ad3baac) |
| paperclip | 1–99 | both | 1 | 40 | 3,211 | [dave8284/paperclip](https://github.com/dave8284/paperclip/tree/1a35c9bc) |

Outside the age-and-size comparison because of activity, a zero size or missing comparable history:
[astraly-labs/campfire](https://github.com/astraly-labs/campfire/tree/2dfa3bcf),
[undertone0809/rudder](https://github.com/undertone0809/rudder/tree/6dde216).

One member describes a case. Even within a size band, the upstream pace, age, purpose and choice of
forks to read can differ. These snapshots show neither hours spent resolving conflicts nor a causal
effect of layout, an agent or a written procedure on tracking upstream.

## How to read a row

Stars, pushed_at and activity are dated saved observations from 2026-12-02 or 2026-12-03. pushed_at
concerns any branch; a measured default-branch commit, reported activity and later anonymous HEAD
check are labelled separately and must not be relabelled as pushes. Earlier gathering stages used a
2026-10-01 activity cutoff; the later discovery rule used a written 90-day window. Dated stage
eligibility is preserved instead of applying one cutoff retroactively. A declared-source catalogue
scope is not a legal classification. Mixed declarations, absent licence text, package-only
declarations and outside services retain their account-specific qualifications. No current
availability or rights determination follows.

Activity dates distinguish a repository’s last push on any branch from the commit date of the
default head examined. A date labelled recorded activity has no separately confirmed push or
default-head date in the saved evidence.

A sheet is the record one reader made of one project from its code, corrected after a second reader
checked it against the same code.

## Read in code

The 82 projects of this family that were cloned and read, not run, each at the commit its account
names. A second reader checked every reading against the code, and it was revised.

| Repository | Licence, language, stars, activity dates | What it does | What it would add | Verdict |
|---|---|---|---|---|
| 0xJean/u3code | LICENSE states MIT; the upstream licence file is retained.; TypeScript; 0 stars; default-head commit 2026-11-29 | a fork of T3 Code that adds a separate shared team hub, Cockpit board and project-memory digest service. | Configured separate hub provides policy-driven PR triage and human-locked memory directives. Boards, gates and reflection have counterparts in Symphony/Paperclip; hub deployment and scheduled/model digests require setup and live operation is unmeasured. | **read for ideas**: Read PR classification and directive protection; the separate hub adds a backend and does not run agents itself. |
| 1001-ai/1001-code | LICENSE states MIT; the upstream T3 Code notice is retained.; TypeScript; 0 stars; default-head commit 2026-12-01 | a fork of T3 Code that adds shared question cards, scoped git memory and team catalog integration | A Markdown question-card convention spans harnesses and feeds a queue with approvals and memory proposals. With a configured team catalog, scoped memory files are shared through git and proposed changes need a person. The fork-sync tool uses quarantine and a divergence ledger. Shared stores coordinate people who each keep a local server. | **read for ideas**: Read the question-card format and upstream quarantine/ledger method; private build inputs limit reproducing the complete fork. |
| 13kparkin/t3code | MIT in root LICENSE, retained from upstream; external skills terms not confirmed; TypeScript; 0 stars; default-head commit 2026-12-02 | a fork of T3 Code that adds a separate board client over the unchanged server, using agent-written ticket files, role prompts and evidence-based readiness displays | Default claim-beside-recomputation readiness cards and static record audits; a checked upstream-path allowlist and copied-file source map. Board operation requires an external skills checkout. Stage order and concurrency limits are instructions to the orchestrator rather than enforced transitions. | **read for ideas**: put forward only as a rival for one place |
| 19wburnett/t4 | LICENSE states MIT; the upstream T3 Code notice is retained.; TypeScript; 1 stars; pushed 2026-11-25; default-head commit 2026-11-25 | a fork of T3 Code that adds a Markdown company roster and brain, member invites and hosted-agent queues | Default collection parsing and teammate attribution add a shared Markdown company folder, roster and stage-board view. Members change only their own threads; host authority remains shared. A configured hosted-bot bridge adds leased pull queues, a mechanism also present in Paperclip. | **read for ideas**: Read collection-file formats and teammate attribution; employee collections/channels lack per-employee permission/tool enforcement, and the fork adds no task/dependency model beyond inherited threads and hosted-bot queues. |
| 3mdistal/t3code | MIT in LICENSE, retained from upstream; TypeScript; 0 stars; default-head commit 2026-12-02 | a fork of T3 Code that rebases a patch stack onto stable tags, sends failures to an agent and adds harness account pools and machine-resource admission | A configured failure-only rebase/CI/promote loop with bounded repair briefs and backup tags; clean syncs invoke no agent dedupe. Harness account pools route by weekly reset. Upstream workflows are made inert in place while generated fork copies run. Promotion rewrites the branch directly. | **read for ideas**: Read failure-only repair briefs and harness pool routing; their useful details extend existing import and credential features without establishing a new board or memory model. |
| 9thlevelsoftware/legioncode | MIT in LICENSE and rust/Cargo.toml; LICENSE retained from upstream; TypeScript; 0 stars; default-head commit 2026-11-30 | a fork of T3 Code that adds a Rust server and desktop implementation, plus a Rust-only staged workflow board with digest-bound approvals | Source implements artifact-digest approval records, expiring session-bound decision delegation and declared task file contracts. A Rust port and parity fixtures are present but unrun. Generic boards, roles and tip-bound review already exist in the four; file contracts are not OS permissions. | **read for ideas**: put forward only as a rival for one place |
| adampeterhiggins/t3code | LICENSE states MIT; the upstream T3 Code notice is retained.; TypeScript; 0 stars; default-head commit 2026-12-02 | a fork of T3 Code that adds fork-maintenance reports, external-link watches and subscription-limit guards | Default persistence uses a separate fork schema ledger to avoid upstream migration-number changes. Maintenance reports inspect patch growth and trial merges. An optional subscription-limit policy refuses guarded turns when allowance is exhausted or unreadable and propagates to children. This is a guard based on reported windows, not a measured guarantee against all paid overage. | **read for ideas**: Read the fork ledger/report and fail-closed allowance policy; the rest mainly extends T3’s existing thread and integration model. |
| affil-ai/t3code | MIT in LICENSE, retained from upstream; TypeScript; 0 stars; default-head commit 2026-11-04 | a fork of T3 Code that adds server-held boards per named coordinator, shared git instruction folders and merged wake digests | A T3-specific coordinator/board integration with one merged wake digest; shared-root and per-agent git instruction/skill folders. Generic boards, named agents and wake coalescing overlap the four. Work-project synchronization requires an external service; coordinator access is full rather than permission-scoped. | **read for ideas**: Read the shared git-home layout and concrete T3 board integration; broader boards, agents and wake merging overlap existing systems, with private deployment dependencies. |
| ai-escape/t3code | MIT in LICENSE, retained from upstream; TypeScript; 0 stars; default-head commit 2026-12-02 | a fork of T3 Code that adds thread obligation bookkeeping, past-answer queries, standing project roles and release/reply watchers | Default thread obligations can block settlement; a raw resolved-answer query exposes prior questions and heuristic note labels. Configured standing roles poll deduplicated triggers. These are not independent decision adjudication, cross-project identities or verified production-deployment proof. | **read for ideas**: Read settlement-blocking obligations and the bounded trigger/answer-query formats; raw answers are not authoritative memory and the broader dashboard was not studied. |
| aiif/t3code | LICENSE states MIT; the upstream licence file is retained.; TypeScript; 0 stars; default-head commit 2026-12-03 | a fork of T3 Code that adds YAML agent definitions, delegation guardrails, optional personal relays and a comparison arena. | Shipped built-in agents and default delegation guardrails operate without custom YAML. Optional project/machine files override definitions; child mode/depth/concurrency limits are checked by the server. SYNC.md is an owner-triggered manual procedure. Named-agent capability already exists in Orkas/Paperclip. | **read for ideas**: Read the agent format and sync policy; relay setup and shallow identity prevent it from replacing shared factory governance. |
| alb11747/t3code | MIT in LICENSE, retained from upstream; TypeScript; 0 stars; default-head commit 2026-12-03 | a fork of T3 Code that adds quota controls and a dispatched upstream-nightly sync with signed conflict handoff, carried-patch retirement and pinned candidate promotion | Configured conflict handoff sends only a signed run id; the resolver reads authoritative artifacts and a trusted procedure. Carried patches retire by upstream-PR trailers. Promotion checks candidate freshness and ancestry, but secondary GitHub review can be skipped on unavailability or timeout. | **read for ideas**: Read the carried-patch retirement and authoritative conflict handoff for agent-assisted upstream maintenance; the broader fork adds no factory task, memory or multi-user model. |
| aleksanderstevens191-sudo/agentmayhem | LICENSE states MIT; the upstream licence file is retained.; TypeScript; 0 stars; default-head commit 2026-11-23 | a fork of T3 Code that adds configured failed-thread fallback, basic memory tools and an API-chat harness. | No new capability established against the four. Optional configured fallback continues an already failed thread; upstream already supports fallback for new threads. Fallback/plugin lists default empty and memory tools remain deferred. | **skip**: Thin, opt-in extensions add little to the owner’s board, decision, people or learning needs; memory exposure and permissions remain limited. |
| almeidagabriel01/t3code | LICENSE states MIT; the upstream licence file is retained.; TypeScript; 0 stars; default-head commit 2026-11-19 | a fork of T3 Code that adds named assistants, a unified decision queue, kanban automation and evidence-linked memory rules. | Default person-typed evidence restrictions for memory rules and a queue for decisions/mirrored approvals; a user-triggered conflict-predicted updater. Named agents/kanban have counterparts in the four; estimated cost and sandbox behavior remain unmeasured. | **evaluate in full** |
| amartuvshins0404/t3code | LICENSE states MIT; the upstream licence file is retained.; TypeScript; 0 stars; default-head commit 2026-11-18 | a fork of T3 Code that adds team sharing across separate machines, a master thread and recommended-answer automation. | Owner-configured sharing scopes access to separately hosted machines. Eligible recommended answers auto-send after a default ten minutes unless disabled or held by PR-lane checks. A manual feature-to-test register guards sync; master-thread coordination is not uniquely new beyond existing delegation. | **read for ideas**: Read scope filtering and feature checks; this is distributed personal hosting rather than one shared multi-user instance. |
| andrewcai8/t3code | MIT in LICENSE, retained from upstream; TypeScript; 0 stars; default-head commit 2026-12-03 | a fork of T3 Code that provisions per-chat Linux or Mac machines, routes subscription accounts, offloads commands and opens daily upstream merge pull requests | Opt-in per-chat provisioning with Linux snapshots and stopped Mac spares; account routing by remaining quota with provider-session restart on limits; command offload with local fallback. The defined daily merge PR requires FORK_SYNC_TOKEN for CI, with manual conflicts and no agent resolver; a separate fork ledger avoids migration-id collisions. Cloud operation is unmeasured. | **read for ideas**: Read the quota-routing, machine lifecycle and migration-ledger mechanisms for cloud operation and upstream maintenance; none establishes task cost or several-human use. |
| aorwall/t3code | LICENSE states MIT; the upstream T3 Code notice is retained.; TypeScript; 0 stars; default-head commit 2026-12-02 | a fork of T3 Code that adapts the web client to a separate backend and carries explicit fork-preservation tooling | Client logic reads unsupportedSurfaces by default and hides listed operations; missing descriptors leave surfaces visible. Inventory, preflight and drop checks implement a manual merge procedure. A Loop file declares daily agent work, but schedule execution is unconfirmed. The separate Rust/PostgreSQL backend was not read; compatibility remains partial. | **read for ideas**: Read the client capability seam and merge inventory; evaluate backend claims separately before treating this fork as evidence for a one-backend fusion. |
| artembatutin/foredeck-t3code | LICENSE states MIT; the upstream T3 Code notice is retained.; TypeScript; 0 stars; default-head commit 2026-12-03 | a fork of T3 Code that adds Work items and a Factory delivery pipeline with server-produced evidence | Configured Factory delivery: the server runs verification, requires an unchanged clean checkout for a receipt, and records the commit approved by verification and review. Scheduled starts can pause on shared blocks or a failed main check. Prompt overrides are hashed into reviewed execution settings. Commit-bound evidence overlaps Symphony’s existing gate; these are concrete T3 integrations. | **read for ideas**: put forward only as a rival for one place |
| ArturLauche/t3code | LICENSE states MIT; the upstream T3 Code notice is retained.; TypeScript; 0 stars; default-head commit 2026-12-01 | a fork of T3 Code that adds optional vendor sandboxes beneath existing harness protocols | A cloud spawner uploads the workspace and runs supported harnesses remotely while retaining their protocol. Vendor metadata binds sandbox ownership to an environment; credentials are scoped to endpoint and region. Cloud execution is off by default and changes are not copied back, unlike Paperclip’s fuller sandbox transfer. | **read for ideas**: Read sandbox ownership and process-spawner boundaries; the missing copy-back limits using this as a complete cloud coding workflow. |
| ashakirzianov/pult | MIT in root LICENSE and apps/pult/LICENSE; root file retained from upstream; TypeScript; 0 stars; default-head commit 2026-12-03 | a fork of T3 Code that adds a workbench client, git-synced named-agent folders, channel conversations, watcher schedules and file-backed asks | Default named-agent folders hold parallel channel conversations with cache/context-driven rotation and can sync through a configured git origin; configured watcher commands wake only on output. Immutable Markdown ask turns are a useful format. Named agents, question queues, plugins and generic upstream import already exist in the compared systems. | **read for ideas** |
| ashutoshpw/t2code | No root LICENSE at this pin; apps/server/package.json states MIT; the upstream root licence file is not retained; TypeScript; 0 stars; default-head commit 2026-12-01 | a fork of T3 Code that adds optional pages and databases, comment-to-agent dispatch and a manually run structural guard around upstream rebases | A manual snapshot/verify guard checks selected lost files, registrations, migrations and workflow facts. Optional Spaces dispatches comments with stable command ids and tracked run replies, and adds user-defined tables. Spaces defaults off; the guard does not prove all semantics survived. | **read for ideas**: put forward only as a rival for one place |
| astraly-labs/campfire | LICENSE states MIT; the upstream T3 Code notice is retained.; TypeScript; 10 stars; pushed 2026-11-22; default-head commit 2026-08-06 | a fork of T3 Code that adds authenticated team discussions, presence and a shared inbox beside agent threads | Google-only team discussions and server-attributed commands are implemented behind documented OIDC configuration. The optional Codex provider host separates agent-session lifetime from the web server. These are adaptations within T3 Code; Paperclip already supports several people and activity attribution. | **read for ideas**: Read the attribution seam and thin-fork policy; the fork adds no task board, persistent named agents or governed memory. |
| audelgado/t3code.per | LICENSE states MIT; the upstream T3 Code notice is retained.; TypeScript; 0 stars; default-head commit 2026-10-20 | a fork of T3 Code that adds a separate Command Center that drives T3 hosts through their client protocol | A single protocol adapter lists source needles checked offline and at recognized upstream tags. Agent-requested tasks have no runtime mode until a person approves them. Reconcile reports validate evidence references and stable keys. Multi-host dispatch and rollback overlap existing T3 Code and Paperclip features. | **read for ideas**: Read the protocol canary and permission-at-approval pattern; distinguish the offline check from its narrower runtime coverage. |
| averwastaken/t3code | LICENSE states MIT; the upstream T3 Code notice is retained.; TypeScript; 0 stars; default-head commit 2026-12-02 | a fork of T3 Code that adds file-based bots and provenance checks for chats speaking as a bot | Bots have harness-readable instruction and memory files. Server checks derive whether a chat may act as the bot from message provenance and trusted schedule terms. A guarded import pipeline rederives merge trees before using push credentials. Memory itself is maintained by prompt instruction, rather than a learning mechanism. | **read for ideas**: Read native instruction files, bot-tool provenance and the guarded push design; persistent bots do not supply the remaining factory features. |
| awtprod/t3-code | LICENSE states MIT; the upstream T3 Code notice is retained.; TypeScript; 0 stars; default-head commit 2026-11-29 | a fork of T3 Code that adds Command Center items, reviewed memory and a hash-chained audit record | Behind documented configuration: Memory proposals have review states, provenance, contradiction links and expiry. Audit events chain hashes with database triggers protecting append-only operations. Protected actions need a narrow executor, and missing executors fail closed. Hash chains reveal inconsistency within the stored record, not an externally anchored audit guarantee. | **read for ideas**: Read the reviewed-memory schema and audit-chain implementation; neither establishes a complete multi-person software factory. |
| Axl47/annex | LICENSE states MIT; the upstream T3 Code notice is retained.; TypeScript; 0 stars; default-head commit 2026-12-02 | a fork of T3 Code that adds work items with typed reports and persistent Familiar threads | Harness command events can verify declared checks without a wrapper. The match is not bound to a commit or working directory. Agent moves to review require proof; a person can bypass that gate. A scripted replay and rebrand procedure supports upstream imports. | **read for ideas**: Read harness-event check matching as a trade-off and the replay-and-rebrand method; named Familiars overlap Orkas and Paperclip. |
| barrycarrjr/paperclip | LICENSE states MIT and retains the Paperclip upstream notice.; TypeScript; 0 stars; default-head commit 2026-11-02 | a fork of Paperclip that adds a database-to-Markdown memory bridge, validation and assistant chat | Behind configured memory folders: Configured memory folders import newer edits into authoritative database records and export canonical Markdown. Validation excludes decision/outcome records from stale-active-note warnings. Memory, assistant chat and approvals overlap existing systems; the portable difference is the specific round-trip and immutable-record distinction. | **read for ideas**: Read editable memory exports and record-aware validation; this older fork does not establish that it supersedes current Paperclip. |
| blockcast/paperclip | MIT in root LICENSE, retained from upstream; vendored Claude adapter provenance notes missing upstream licence text; TypeScript; 0 stars; default-head commit 2026-12-02 | a fork of Paperclip that adds operational Kubernetes adapters, issue synchronization and tool plugins, with activation and deployment not established here | Concrete vendored job recovery and bidirectional issue-link handling are source references; generic sandbox execution and Slack tools already exist upstream. Adapter/plugin activation is unconfirmed. Source was read at 868f1cf5, while ancestry statistics describe fd9883d3. | **read for ideas**: Read concrete job-recovery and issue-sync contracts; broad company/cloud capabilities are inherited and no default activation or production result was verified. |
| boomaboom0818/c6-code | MIT in LICENSE, retained from upstream; TypeScript; 0 stars; default-head commit 2026-12-02 | a fork of T3 Code that adds opt-in coordinator task graphs, bounded dependency dispatch and benchmark/price/quota model ranking | An opt-in per-step heuristic model ranker with stated exclusions; server-enforced attempt/dependency bookkeeping and evidence passed to later steps. Verification is the coordinator’s own claim, dispatch requires its tool calls, and estimated prices are not counted task cost or measured savings. | **read for ideas**: Read the explainable heuristic ranker and bounded graph bookkeeping; self-reported verification and unmeasured savings limit the case for broader evaluation. |
| breakthebeta/t3codefold | LICENSE states MIT; the upstream T3 Code notice is retained.; TypeScript; 0 stars; default-head commit 2026-11-23 | a fork of T3 Code that adds a role-based Factory, decision cards and payload-bound action execution (Factory off by default) | Factory is off by default; enable it, select a Commander model and start it separately. Its dedicated executor binds an answered card, revision, option and payload hash before a supported outward action. The role preamble restores open cards after compaction. Other shells/tools can bypass this workflow; the approval boundary covers the dedicated executor. | **read for ideas**: Read the opt-in Factory’s payload-bound execution and card structure alongside its written fork-sync policy; other shells and tools can bypass its action boundary. |
| brentkelly/t3o | MIT in LICENSE, retained from upstream; TypeScript; 0 stars; default-head commit 2026-12-03 | a fork of T3 Code that embeds a staged task board, runs stages as upstream threads, counts card usage and places work on joined workers | A board-to-thread gateway inside one T3 server; worker placement combining machine capacity, fair holds and provider quotas; separate board schema lineage. Its unattended automation toggles default off. Decision records and task cost overlap Symphony or Paperclip; runtime reliability is unmeasured. | **read for ideas**: put forward only as a rival for one place |
| camie-ace/kamicode | LICENSE states MIT; the upstream T3 Code notice is retained.; TypeScript; 7 stars; pushed 2026-12-01; default-head commit 2026-12-01 | a fork of T3 Code that adds a hosted membership service and importable conversation snapshots | Configured sharing: a hosted PostgreSQL membership service supplies roles and invites for snapshot sharing. Imports transfer conversation data, not code state. An optional provider waterfall continues a failed run on another provider with a fixed continuation prompt. Per-turn attribution tables exist but are unwired. | **read for ideas**: Read the limited conversation-sharing schema and provider continuation; no code-state handoff or live per-person token accounting was established. |
| CarsonJF/t3code | LICENSE states MIT; the upstream T3 Code notice is retained.; TypeScript; 0 stars; default-head commit 2026-12-03 | a fork of T3 Code that adds persistent Tots and caller-specific restrictions, with tidy-up on by default for new project-backed Tots and configurable off | Caller origin and identity select full, approval-required or read-only execution. Tidy-up defaults on for newly created project-backed Tots, is configurable off, and requires memoryTidy=true plus non-null projectId; legacy/default Home can lack the switch. It uses memory and closed-work titles/dates, with tombstones, backup, journal and revert, without full run-log lesson extraction. Named agents and reflection overlap Orkas and Paperclip. | **read for ideas**: Read caller restrictions, the configured tidy-up record and scheduled rebases; the migration mapping adds compatibility work, and no task cost ledger or multi-person board was added. |
| charliefq/random-base3router | LICENSE states MIT; the upstream licence file is retained.; TypeScript; 0 stars; default-head commit 2026-10-21 | a fork of T3 Code that adds opt-in governed task contracts, start-admission brakes, a supervisor bridge and experimental routing. | Opt-in governed task-tree brakes tighten across revisions, refuse admissions and asynchronously request active-turn cancellation from recorded usage/deadlines. Production prices remain unverified; no hard real-time spending guarantee is established. The fenced supervisor bridge requires manual credentials. | **read for ideas**: Read the brake and supervisor protocol; setup gaps, pinned upstream baseline and stub memory limit broader value. |
| christinoleo/t3code | LICENSE states MIT; the upstream licence file is retained.; TypeScript; 0 stars; default-head commit 2026-12-01 | a fork of T3 Code that adds a durable task-to-merge factory workflow and an in-app agent-assisted source updater. | Factory is off by default per project. Once enabled, native workflow steps form a durable task-generation run; a merged-result check runs only when the base moved and checkCommand is nonempty. Source update is user-triggered with configured Claude, not background synchronization. | **read for ideas**: Read the durable factory composition and source-update conflict policy; most product surfaces remain upstream T3 Code. |
| codeseys-labs/t3factory | MIT in LICENSE, retained from upstream; TypeScript; 0 stars; default-head commit 2026-11-28 | a fork of T3 Code that adds task records and a Work board over optional workflows, findings-based review and tightly budgeted upstream seams | A checked per-file and total upstream line budget; translation/build overlays; findings-derived review verdicts with explicit disproof outcomes. Workflow execution is off until enabled and the pack installed; blockers are displayed without start enforcement, and orchestrator grants remain instructions. | **read for ideas**: put forward only as a rival for one place |
| collissimo/t3code | LICENSE states MIT; the upstream T3 Code notice is retained.; TypeScript; 0 stars; default-head commit 2026-12-03 | a fork of T3 Code that adds a hypothesis-and-outcome memory for instruction changes | Default-on SIM: Instruction changes record predicted outcomes. Same-session and related-lineage reports cannot confirm their own changes. Rules are scoped by harness, model and project and withheld where the latest standing outcome misfired. An observer and scorecard aid later review. This is a narrower mechanism than general-purpose memory. | **read for ideas**: Read independent outcome attribution and domain-specific rule withholding; the remaining application mostly repeats the T3 Code base. |
| cosmtrek/t3code | LICENSE states MIT; the upstream licence file is retained.; TypeScript; 1 stars; default-head commit 2026-12-03 | a fork of T3 Code that adds a bot notebook and personal-chat inbox behind an external adapter protocol. | Partial personal-chat integration requires external unshipped adapters; configured bots rebuild notebooks across session rotation. A manual checked-seam register guides rebasing. Draft-send staleness checks are implemented, but live chat integration is unmeasured. | **read for ideas**: Read the seam discipline and inbox protocol; bot and inbox services do not add shared tenancy or task cost. |
| cristian0101/nebula | LICENSE states MIT and retains the upstream T3 Code notice alongside the fork’s notice.; TypeScript; 1 stars; default-head commit 2026-10-18 | a fork of T3 Code that adds path-scoped Tasks, mission DAGs and batch integration | Task path scopes are checked against git deltas, with human ownership requests. With automatic integration enabled, an integration engine cherry-picks task results in DAG order into a separate worktree and runs final gates. These are post-change checks and integration controls, not a filesystem sandbox that prevents a process touching another path. | **read for ideas**: Read path-ownership validation and DAG integration; reconcile them with existing Symphony gates and current T3 workflows before adopting code. |
| current/matter | MIT in LICENSE, retained from upstream; additional asset notices are listed in third-party-licenses.config.json; TypeScript; 0 stars; default-head commit 2026-12-03 | a fork of T3 Code that adds a personal task view, quota-paced delegation and optional vendor-app bridges, while merging upstream nightlies into release builds | Default quota-paced delegation ranks accounts and holds excess children in an in-memory per-account queue; restart cancels held children. Nightly builds merge upstream transiently and file conflict issues. Optional vendor bots and cloud sessions are default-off and were not exercised. | **read for ideas**: Read pace-ranked delegation and the build-time upstream merge strategy; personal tasks and attention views overlap the four, and optional cloud/bot integrations remain unmeasured. |
| cxdywhb/t3code | LICENSE states MIT; the upstream T3 Code notice is retained.; TypeScript; 1 stars; pushed 2026-12-03; default-head commit 2026-12-03 | a fork of T3 Code that adds multi-model review presets and read-only diagnosis pipelines | Configured presets and manual starts: A review preset starts role-focused reviewer threads in parallel and feeds their reports to a synthesizer. Diagnosis modes check provider capability and restrict Claude to read tools or Codex to its read-only sandbox. This establishes configured controls; the survey did not test sandbox escapes or review quality. | **read for ideas**: Read the reviewer-panel configuration and restricted diagnosis options; broad claims of safe unattended execution remain unmeasured. |
| d3labs-dev/t3code | LICENSE states MIT; the upstream licence file is retained.; TypeScript; 0 stars; default-head commit 2026-12-03 | a fork of T3 Code that adds persistent Bots with memory files, skills, explicit inter-bot tasks and idle consolidation on native T3 threads. | Bot profiles and idle memory consolidation are wired by default, configurable per bot. Native-thread setup is an integration technique, not a new named-agent capability. Compaction follows only supported drivers. The morning upstream-agent schedule is only described; named agents and reflection already exist in Orkas/Paperclip. | **read for ideas**: Read the native-thread bot integration and merge discipline; no shared-user or per-task cost layer was established. |
| daniloskyrim/swarmcode | MIT in LICENSE, retained from upstream; TypeScript; 0 stars; default-head commit 2026-12-02 | a fork of T3 Code that merges R3 bots with a swarm message board and an optional agent-repaired two-upstream sync | A six-hourly two-upstream merge workflow with optional agent repair and separately validated bundle push; literal seam checks; default coalesced swarm wakes and model-free bounded bot run-memory extraction. Repair requires credentials; no execution or security trial was performed. | **evaluate in full** |
| dascapytal1559/t3code | LICENSE states MIT; the upstream licence file is retained.; TypeScript; 1 stars; pushed 2026-12-02; default-head commit 2026-12-02 | a fork of T3 Code that adds coordinator/crew control, cause-chain usage attribution and a live Markdown editing surface. | Default checked cause-chain usage attribution and live Markdown editing; a manual per-feature carry-forward register. External coordinator setup is separate. Attribution is not itself a per-task monetary ledger. | **read for ideas**: Read attribution, editor separation and the carry-forward register; the coordinator itself belongs to another repository. |
| dave8284/paperclip | MIT in LICENSE, retained from upstream; TypeScript; 0 stars; default-head commit 2026-11-09 | a fork of Paperclip that adds reusable portfolio employees mapped to distinct company agents and an explicitly configured coordinator interface | Reusable employees map to distinct company agents without implicit access grants. Portfolio APIs are operator-only; company routes implement delegated CEO/department-head staffing after current owner/grant checks. Evaluated immutable capability releases support explicit adoption/refusal/rollback. All decisions check current permissions/revisions; adoption and rollback additionally require skill-capable native runners. Setup and live authorization remain untested. | **read for ideas**: Read reusable workforce identity, scoped delegated staffing and evaluated capability release/adoption. These extend native company records; cross-company authority and learning quality remain unmeasured. |
| declancowen/elysia | LICENSE states MIT; the upstream licence file is retained.; TypeScript; 0 stars; default-head commit 2026-12-02 | a fork of T3 Code that adds persistent Claude-backed agents, agent channels, tasks and Pages while narrowing upstream provider and remote features. | Default native-thread agents and crash-recoverable reset intents, with Claude-specific memory. Named agents/memory already exist in Orkas/Paperclip; the distinct material is native integration and reset recovery, not broader harness support. | **read for ideas**: Read native-thread agent integration and reset recovery; provider restrictions and database divergence limit it as a fusion base. |
| DIGIMONDO-GmbH/t3code | LICENSE states MIT; the upstream licence file is retained.; TypeScript; 1 stars; pushed 2026-12-01; default-head commit 2026-11-29 | a fork of T3 Code that adds native-thread pipelines with explicit handoff, cascading revisions and host admission. | Default native-thread pipelines use explicit handoff and cascading revisions. Host turn limits and load pacing are off by default, configurable in settings. Upstream already has Workflows; these are state-machine/integration differences, not a new pipeline category. | **read for ideas** |
| drenkas/sigma-t3 | LICENSE states MIT; the upstream licence file is retained.; TypeScript; 0 stars; default-head commit 2026-12-02 | a fork of T3 Code that adds saved multi-model team roles, a prompt-based integration protocol and a scripted merge helper. | Configured multi-model role records and a manually invoked, journaled merge helper. Writer/integrator/reviewer coordination is prompt-only; live multi-child execution remains unconfirmed. No server-enforced independent-review pipeline is established. | **read for ideas**: Read the role schema and sync journal; prompt-based coordination does not establish an enforced shared factory. |
| drKreshel/t3code | LICENSE states MIT; the upstream licence file is retained.; TypeScript; 0 stars; default-head commit 2026-12-01 | a fork of T3 Code that adds boards and a nonblocking pending-item queue through a separate fork database. | Default subject-based pending-item deduplication and linked answer/outcome records; a manually invoked feature-retirement sync register. Boards and asynchronous decision queues already exist in Symphony/Paperclip. | **read for ideas** |
| dyurinov/t3code | MIT in LICENSE, retained from upstream; TypeScript; 0 stars; default-head commit 2026-12-03 | a fork of T3 Code that provisions company-specific Coder devboxes, estimates machine cost, caps wake extensions and fronts each person’s own machines with a gateway | Configured machine-cost estimates from platform awake/stopped spans, with hard-coded prices and silent fallbacks; run-activity-window-based stop extensions with a continuous cap. Thread/attachment rescue is attempted before deletion; forced deletion can lose uncopied records as well as unpushed code. Warm reuse and idle cleanup overlap Paperclip. | **read for ideas**: Read the uptime estimate and capped deadline-extension policy for cloud machines; broader sandbox lifecycle overlaps Paperclip and the rescue does not preserve unpushed code. |
| e-kotov/t3code | LICENSE states MIT; the upstream T3 Code notice is retained.; TypeScript; 0 stars; default-head commit 2026-12-03 | a fork of T3 Code that adds fork-footprint budgets, feature manifests and an upstream merge resolver | Configured CI and manual guards: Per-file edit budgets, feature-to-test manifests and tripwires detect fork damage during imports. The resolver can use Claude Code or Pi. The reviewed-import concept overlaps Symphony; the additional value is the preservation data and checks. | **read for ideas**: Read the preservation guards for the existing import workflow; copying the resolver requires separate decisions about execution authority and credentials. |
| ekenozlu/t3code-local | LICENSE states MIT; the upstream licence file is retained.; TypeScript; 0 stars; default-head commit 2026-11-23 | a fork of T3 Code that adds saved agents and a review dashboard driven by job interventions, failures and duration. | Default job metrics feed a configured review center using intervention proxies, failure and per-agent duration baselines. Review scheduling is optional, and applying proposals lacks a persisted human-approval gate. Agent routing/reflection already exist elsewhere. | **read for ideas**: Read the intervention signal and review-target rule; weak approval enforcement and no memory/cost/shared-user layer limit broader value. |
| esveo/t3code | MIT in LICENSE, retained from upstream; TypeScript; 0 stars; default-head commit 2026-12-02 | a fork of T3 Code that adds durable coordinator reporting, an optional decision Inbox and a weekly agent-assisted upstream merge with pinned checks | A configured weekly Copilot merge runs check/guard code pinned before the merge, with a bounded lost-line audit and continued draft retries. An optional per-coordinator decision schema supports urgency, dependencies, snooze and batched answers. Inbox and cross-project reach default off. | **read for ideas**: put forward only as a rival for one place |
| failedindustry/failedharness | MIT in LICENSE, retained from upstream; TypeScript; 0 stars; default-head commit 2026-12-01 | a fork of T3 Code that adds evidence packets and review standing, comment replies to owning threads and optional urgency-based phone escalation | Review standing combines packet/head/comment state; packet schemas attach per-claim evidence and tracked comments. Packet content needs an external project producer. Optional call/text escalation applies caps and reply codes, but codes vanish on restart and its SMS permission boundary was not traced. | **read for ideas**: Read review standing and per-claim evidence/comment formats; the wider system depends on unshipped producers and configured services rather than adding team or task accounting. |
| filipgutica/t3code | LICENSE states MIT; the upstream licence file is retained.; TypeScript; 2 stars; pushed 2026-11-26; default-head commit 2026-11-25 | a fork of T3 Code that adds Workbench boards, ticket briefs and planning within the same server and database. | Default Workbench integration checks package isolation/CI ownership and sends ticket context deltas. Brief review covers edits to an existing nonempty brief. Hourly upstream intake is scripted in source; hosted execution and an agent conflict resolver are unconfirmed. | **read for ideas**: Read the isolation checks and native-thread context bridge; the thin board does not justify repeating T3’s full evaluation. |
| hrygo/delegra | LICENSE states MIT; the upstream licence notice is retained.; TypeScript; 3 stars; pushed 2026-12-03; default-head commit 2026-12-03 | a fork of Paperclip that adds a patch-ledger branch policy and employee-private expert dispatch for configured cluster deployments. | Deploy-branch CI checks patch carry when required refs exist, with warning gaps for missing evidence. Configured employee-private expert scope covers associated records. Core agents/accounting are inherited; cluster activation and live isolation remain unmeasured. | **read for ideas**: put forward only as a rival for one place |
| imetn/t4code | MIT in LICENSE, retained from upstream; TypeScript; 19 stars; pushed 2026-12-03; default-head commit 2026-12-03 | a fork of T3 Code that adds a thread-status board, project todos, bounded thread dispatch, CI watches and tools for auditing upstream patch ports | An implemented manual locked-path and patch-bucketing audit; default durable dispatch between local threads with cycle and chain-depth bounds. The board remains a view of thread state, and the main SQLite migration list still has a fork-specific numbered entry. | **read for ideas**: Read the protected-path audit and bounded dispatch for maintaining a fork and coordinating sessions; the board and todos overlap capabilities already in the four. |
| imlukef/cue | LICENSE states MIT; the upstream licence file is retained.; TypeScript; 1 stars; pushed 2026-12-03; default-head commit 2026-12-03 | a fork of T3 Code that adds tasks, workers, bots and versioned instruction updates through product extension surfaces. | Default instruction-update registry records per-install choices; named product surfaces and feature migrations are built into the product. Merge-and-deploy requires configured task/project deployment behavior. These are concrete integrations, not a complete shared named-agent pipeline. | **read for ideas** |
| incognitojam/styal | LICENSE states MIT; the upstream licence file is retained.; TypeScript; 3 stars; pushed 2026-12-03; default-head commit 2026-12-03 | a fork of T3 Code that adds a product layer, optional project coordinators, versioned reports and a capability-ledger intake process. | Default CI checks a capability ledger with keep/yield tiers; upstream intake is explicitly closed until reopened. Separate fork migrations run after upstream. Topic-versioned report questions are Labs features off by default; manual early imports remain possible. | **read for ideas**: Read the capability ledger, migration separation and report-version format; a full product trial would largely repeat T3 Code. |
| jacksondr5/j5code | LICENSE states MIT; the upstream licence file is retained.; TypeScript; 5 stars; pushed 2026-12-03; default-head commit 2026-12-03 | a fork of T3 Code that adds agent exchanges, personas, an aggregated human inbox and scoped people access to native T3 threads. | Default Exchanges record owed replies and silence detection; the default Inbox aggregates answers. Scoped people sharing requires J5 Connect enrollment. Persona instructions/access/model fallback are implemented, with no persistent agent memory established; live multi-person behavior remains unmeasured. | **read for ideas**: put forward only as a rival for one place |
| jayleaton/ada | LICENSE states MIT; the upstream T3 Code notice is retained.; TypeScript; 25 stars; pushed 2026-11-30; default-head commit 2026-11-30 | a fork of T3 Code that adds named agent profiles, parent/child task acceptance and a separate fork migration ledger | Default named profiles freeze prompt revisions on T3 threads, and child-task acceptance binds a revision. A manual merge policy combines removal manifests and implemented test-body hash checks; a separate fork migration ledger runs by default. The nightly PR job requires FORK_RELEASE_ENABLED=true and selects the newest upstream nightly release. Profiles overlap Orkas and Paperclip; frozen revisions and native-thread integration are the narrower differences. | **read for ideas**: Read the fork-preservation guards and revision-bound child-task contract; named profiles alone do not justify remapping the T3 base. |
| koreygambill/weavewing | LICENSE states MIT; the upstream licence file is retained.; TypeScript; 3 stars; pushed 2026-12-03; default-head commit 2026-12-02 | a fork of T3 Code that adds waiting items, landed-work QA and sampled upstream-client compatibility checks. | Default sampled wire-compatibility mapping/tests against pinned upstream contracts with explicit gaps; context-review automations are created off by default and, once enabled, use instruction footprints. Decision queues and reflection already exist in the four; live interoperability and database compatibility remain unconfirmed. | **read for ideas**: Read the compatibility test and footprint format; wire mapping does not imply database compatibility or a completed live-client trial. |
| krl-gr/upcomputer | MIT (LICENSE kept from T3 Code with T3 Tools Inc.'s copyright line, plus a copyright line for one of this fork's maintainers); TypeScript; 363 stars; pushed 2026-12-02; default-head commit 2026-11-25 | a fork of T3 Code that adds, for one person per install, a task layer of about 52,000 lines (a count from the code) with free-text statuses and tags, trigger-started workers, bots with a capped memory, a planner and automations, plus computer use | an instruction-updates registry, on by default: each change to shipped instructions, statuses or workflow is an entry each install decides on, applied by a bot after the person agrees; applying it automatically to unedited text is behind a documented setting (default 'ask'); workers started by status, tag and failed-run triggers, on by default; a written method for following T3 Code with agents (a sync every 3 to 4 days, resolution-only merges, a conflict table, a branding check in CI, upstream features hidden behind product flags); no scheduled job | **read for ideas** |
| lastobelus/lastcode | LICENSE states MIT; the upstream licence file is retained.; TypeScript; 1 stars; pushed 2026-12-03; default-head commit 2026-12-02 | a fork of T3 Code that carries grouped patches across upstream nightlies and adds cross-project thread ownership and family operations. | Carry replay and conflict-supervisor automation require installing the checkpoint service. Native ownership and journaled family archive run by default. Carry retirement records and conflict dossiers are maintenance designs; installed operation was not observed. | **read for ideas**: Read carry replay and cross-machine ownership; these are oversight additions to T3 rather than a separate factory. |
| nidao003/lunacode | LICENSE states MIT; the upstream T3 Code notice is retained.; TypeScript; 1 stars; pushed 2026-12-03; default-head commit 2026-11-28 | a fork of T3 Code that adds declarative FlowSpec workflows and a separate account/relay service | With workflows enabled (off by default), FlowSpec compiles role-based agent, script, gate and end nodes onto T3’s workflow engine. Static validation and dry-run report layers, loop bounds and risky shared-root writes. A separate relay can be self-hosted. This is a declarative front end to existing workflows, not evidence that the four lack workflow graphs. | **read for ideas**: Read the validator, dry-run and customization ledger; the execution engine is largely T3 Code’s existing workflow implementation. |
| Nurozen/lecturn | MIT in LICENSE with upstream notice retained; bundled notices are in licenses/; TypeScript; 1 stars; pushed 2026-11-16; default-head commit 2026-11-15 | a fork of T3 Code that implements a checkpointed agent integration controller and optional scoped watcher agents, conversation decisions and saga views | Configured integration binds reviews/checks to a tree and CI to a head, with resumable checkpoints. Optional Squires add scoped action permissions and learned rules. Decisions retain quote provenance but default off and require a private paid evaluator. Controller reliability and historical success counts are unconfirmed here. | **read for ideas**: Read resumable tree/head-bound integration and scoped action rules; broad named agents and decisions overlap the four, with key features disabled or privately evaluated. |
| opencoredev/akeru-bot | LICENSE states MIT; the upstream licence file is retained.; TypeScript; 134 stars; pushed 2026-12-02; default-head commit 2026-11-27 | a fork of T3 Code that replaces coding-focused threads with persistent bots, groups, memory, routines and remote workspaces. | Enabled-by-default, configurable in-turn verified memory review is a scheduling technique beyond existing reflection implementations. Argument-bound approvals, named agents and remote sandbox providers already have counterparts in the four. | **read for ideas**: Only the in-turn review technique merits a narrow reading; permission gaps and store divergence weaken the broader bot layer. |
| patroza/t3code | MIT in LICENSE, retained from upstream; TypeScript; 4 stars; pushed 2026-12-02; default-head commit 2026-12-02 | a fork of T3 Code that adds configured team-message attribution, Discord and Teams clients, issue-driven turns and a checked upstream merge procedure | An enumerated seam footprint checked against upstream ancestry; a manually started agent merge procedure with conflict exits; a post-merge lineage detector. Configured source attribution spans clients and chat bridges but interactive identity claims are trusted-team membership, not verified personal permissions. | **read for ideas**: The checked seam footprint and cross-surface attribution address upstream maintenance and shared conversations, while the trusted-team model leaves per-person authority unresolved. |
| RobertScholey98/Satellite_T3 | LICENSE states MIT; the upstream T3 Code notice is retained.; TypeScript; 1 stars; pushed 2026-11-10; default-head commit 2026-10-27 | a fork of T3 Code that adds a role-based Factory, assignment retrospectives and shared definition files | Team statistics group assignments by team shape. Enabled Factory role prompts request assignment-end interviews before stale-checked definition proposals. Paperclip already proposes instruction changes with consent; Satellite differs in its assignment-end trigger and evidence flow. A separate git checkout distributes agent and team definitions. | **read for ideas**: Read team-shaped statistics, assignment-end interviews and definition synchronization; reflective instruction changes already exist in Paperclip. |
| rohit3a/t3code | MIT in LICENSE, retained from upstream; TypeScript; 6 stars; pushed 2026-12-03; default-head commit 2026-12-03 | a fork of T3 Code that adds named bots over persistent chats, bounded Markdown memory, constrained bot creation and a configured local merge updater | Default bot ownership derives from delegation lineage; memory upkeep extracts marked summary notes without a model call. Bot creation binds approval to a design and limits grants. A configured updater checks persistence/seams, but reference absence can produce warnings; the release-approval playbook is not a publishing gate. | **evaluate in full** |
| ryoku-dev/hyakki | LICENSE.md states MIT and retains the upstream T3 copyright notice; bundled components have separate notices.; TypeScript; 5 stars; pushed 2026-12-02; default-head commit 2026-12-02 | a fork of T3 Code that adds persistent Yokai profiles, team rooms, memory and a permissioned library with selective upstream intake. | Source defines scheduled selective fix/perf intake with exact-head review and failed-batch halving; hosted execution is unmeasured. Native agent/team/library integration requires profiles, with memory activation partly unaudited. Named agents/workflows already exist in the four. | **read for ideas**: put forward only as a rival for one place |
| ScriptedAlchemy/t3code | MIT in LICENSE, retained from upstream; pstack and native memory have their own MIT notice files; TypeScript; 15 stars; pushed 2026-12-03; default-head commit 2026-11-30 | a fork of T3 Code that adds automatic typed project memory, optional model evaluations and group threads, plus prompt-resolved role pools | Default-on eligible memory extraction/curation records citations and standing verdicts without a review queue. Optional blind evaluations produce guidance but may yield no score. Role pools are injected delegation text, not enforced agent identities. Memory requires a suitable configured text-generation provider. | **read for ideas** |
| scuttletoby/t3code | LICENSE states MIT; the upstream T3 Code notice is retained.; TypeScript; 1 stars; pushed 2026-12-03; default-head commit 2026-12-03 | a fork of T3 Code that adds guarded daily fork rebases, session handoff and usage pacing | A seam manifest budgets edits in upstream files and a schema guard refuses migration changes. Opt-in handoff starts a fresh session from a note while keeping thread identity and dependencies. Optional usage pacing reserves allowance for a person and controls delegated starts. These are implementation choices alongside existing account and session controls. | **read for ideas**: Read seam/schema guards and handoff continuity; broader factory and multi-person needs remain outside this fork. |
| simonli357/t3code | LICENSE states MIT; the upstream T3 Code notice is retained.; TypeScript; 1 stars; pushed 2026-12-02; default-head commit 2026-12-02 | a fork of T3 Code that adds learned account allocation and difficulty/stakes model-and-effort routing for Claude and Codex | Behind a configured coordinator, usage-window projections from learned costs rank subscription accounts. The difficulty/stakes table selects model and effort only for Claude and Codex, with fallback rungs; other providers need pinned choices. A distinct DeepSeek ACP driver/session adapter is registered but requires provider configuration and an API key. Orkas already supports that CLI. Accuracy, savings and live execution were not measured. | **read for ideas**: Read the allocation calculations and routing table as designs; they do not supply a multi-person board, decision record or governed memory layer. |
| sollaholla/sollacode | MIT in LICENSE, retained from upstream; TypeScript; 1 stars; default-head commit 2026-11-09 | a fork of T3 Code that adds named local agents, scheduled prompts, origin-sensitive approval drafts and a versioned MCP harness bridge | Default agent workspaces require drafts for externally initiated task changes, while Agent-mode self-created recurring work can auto-approve. Default bounded instruction files protect Claude context loading. A documented optional MCP stdio provider contract offers steering/events; generic harness extensibility already exists in the four. | **read for ideas**: Read the request-origin approval boundary and bounded instruction loading; broader named agents and schedules overlap existing systems, with substantial store/interface divergence. |
| emanuele-web04/synara | MIT (LICENSE); keeps the licence file of T3 Code, with T3 Tools Inc.'s copyright line beside its maintainer's; TypeScript; 2,398 stars; pushed 2026-12-01; default-head commit 2026-12-03 | a fork of T3 Code that drives ten harness kinds and adds to-dos, a Kanban, hubs where a coordinator thread runs workers, automations and a cloud relay, paid when billing is enforced, for one owner per machine; it holds no T3 Code commit after 2026-03-24 | Author labels on each section of the context packet pushed to a hub thread each turn, with a legend that only the person grants authority (runs by default behind a hub gate the code says is on; absent from tool reads, not access control); a SILENT reply that hides an empty coordinator check-in (runs by default, same gate); a per-function table for re-implementing an upstream part from a pinned commit (a document format, used once). | **read for ideas**: three small things only it has: author labels on sections of the per-turn context packet, a SILENT reply hiding empty check-ins, and a per-function table for re-implementing upstream parts. A full evaluation would mostly repeat T3 Code's. |
| Tanaykmr/t3code | MIT in LICENSE, retained from upstream; TypeScript; 0 stars; pushed 2026-11-30; default-head commit 2026-11-30 | a fork of T3 Code that adds named bot DMs/rooms, origin-scoped memory and whiteboards, plus an incomplete cloud-machine controller | Default bot rules bound wake hops/deliveries and memory access by turn origin and runtime mode. Boat persists idempotent operations and usage samples, but real guest bootstrap is unavailable, so release creates cannot supply a working T3 environment. Generic agents and wakeups overlap existing systems. | **read for ideas**: Read bot origin/memory rules and the operation-journal design; the incomplete guest bootstrap and store collisions prevent treating cloud execution as established. |
| Tevin2119/t3code | LICENSE states MIT; the upstream T3 Code notice is retained.; TypeScript; 1 stars; pushed 2026-12-03; default-head commit 2026-12-03 | a fork of T3 Code that adds a board client for an unread private engine and multi-seat discussion controls | Behind documented configuration: The visible code orchestrates contribute, critique and synthesis rounds and handles limited-seat substitutions. Board records, permissions, memory and deployments depend on a private engine. The daily upstream-merge PR workflow requires UPSTREAM_SYNC_TOKEN and enabled Actions. Engine-side enforcement and scheduler behavior are not confirmed by this client reading. | **read for ideas**: Read the public discussion controls and sync workflow; do not treat the private engine’s described board as verified open-source implementation. |
| tickernelz/wardmote | MIT (LICENSE), the licence file of its upstream kept, with the Paperclip AI 2025 copyright line and a 2026 line added for the fork's modifications; TypeScript; 6 stars; default-head commit 2026-12-01 | a fork of Paperclip that keeps its Node.js server, embedded PostgreSQL and React board, runs agents through the Oh My Pi CLI by default, removed the direct Claude Code and Codex adapters, and adds autonomy windows and an experimental WhatsApp owner channel | Autonomy windows (runs by default once a person opens one): a grant of 1 to 24 hours, optionally capped by a count, over an issue subtree, in which agents' plain non-destructive confirmation cards are accepted with a receipt on each. An upstream-sync record with a rename step, migration renumbering and a per-file conflict table (written and carried out twice). WhatsApp as a transport for answering cards, through an unofficial gateway marked experimental; its autonomous mode, off by default, accepts destructive cards with only a digest afterwards | **read for ideas**: the autonomy-window grant bears on the queue of decisions for a person, and the conflict table on following an upstream; almost everything else is Paperclip code they already evaluated, with its harnesses narrowed and its upstream merges stopped |
| Type-Delta/t3code | LICENSE states MIT; the upstream licence file is retained.; TypeScript; 3 stars; pushed 2026-12-03; default-head commit 2026-12-02 | a fork of T3 Code that adds an optional OS-account gateway and Windows-oriented desktop changes while retaining separate backends per member. | Optional, administrator-configured OS-account routing and self-service membership share one installation and port, with a separate stock backend and database per member. The divergence log and sync checklist are a manual, partial following method; existing update and lease mechanisms are extended. | **read for ideas**: The divergence log and optional gateway are useful designs; isolated accounts do not provide shared projects or roles. |
| undertone0809/rudder | LICENSE: Apache-2.0; NOTICE says parts derived from Paperclip keep Paperclip's MIT notice, whose text it keeps as LICENSES/MIT-PAPERCLIP rather than as its LICENSE; TypeScript; 296 stars; pushed 2026-12-02; default-head commit 2026-12-03 | a fork of Paperclip based on an early version, with a control plane for organisations of agents, a Node backend being rewritten in Rust, PostgreSQL, a React client, an Electron desktop app and ten runtime types. | A goal contract: agent-filed proposals to change a goal, each bound to an approval, and agent-filed results a person accepts or rejects with feedback (runs by default). Plugins imported as Codex Plugin packages pinned to an immutable commit and read for skills and MCP definitions, with no plugin runtime (runs by default). Its Rust harness transports port what the four already do in TypeScript; OpenCode's parts are unfinished. | **read for ideas** |
| Yarden-zamir/t3code | LICENSE states MIT; the upstream licence file is retained.; TypeScript; 1 stars; default-head commit 2026-12-03 | a fork of T3 Code that adds setting-gated conveniences and an agent-oriented upstream merge and repair toolkit. | Default fork CI guards migration IDs; manually invoked scripts track adopted-PR heads and repair conflicts. Scheduled merge/repair agents are external documented tasks, not shipped definitions. Remote grants need kitshn; live schedules remain unconfirmed. | **read for ideas**: Read the fork maintenance toolkit; no board, persistent-agent memory, shared-user product model or task-cost layer is added. |
| YmSaki/t3codeJP | LICENSE states MIT; the upstream T3 Code notice is retained.; TypeScript; 2 stars; pushed 2026-12-03; default-head commit 2026-12-03 | a fork of T3 Code that adds repository-group PM dispatch and size-bounded worker briefs | In selected PM mode, dispatch resolves a repository role inside an allowed group; an empty explicit list falls back to group members. Worker briefs are assembled within byte/estimated-token budgets and report omitted sections. A worklog calendar is implemented, but native token-population and pending-question wiring are incomplete. | **read for ideas**: Read the dispatch guard and bounded brief builder; do not treat the calendar as a verified cost ledger or the PM view as a full task board. |

### 0xJean/u3code — read for ideas

Read at `2077d208` (2026-11-29) from a shallow clone of its newest commit only. LICENSE states MIT;
the upstream licence file is retained. A count from the code: 33,924 tracked files and 1,443,050
non-test source lines, excluding reference/generated paths from the line count.

**What it is.** Each person still runs T3 locally; a second hub service holds PostgreSQL/PGlite
state, team roles, project workflow gates, board messages and digests. The hub runs no coding agent.
It must be deployed and connected; live sharing requires replacing the development JWT fallback with
a configured secret. Scheduled/model digests require configuration; live authentication was
untested.

**What it adds that none of the four has:**

- Per-repository policy classifies PRs using reviewer identity, check signals and size limits into a
  human review triage bucket. (behind a documented setting: `infra/hub/src/webhooks/github.ts`).
- Automated memory patches copy human directives unchanged while adding deduplicated decisions and
  risks. (behind a documented setting: `infra/hub/src/memory/engine.ts`).

**Nearest in the four:**

- Symphony: task orchestration, decision cards and recorded upstream imports.
- T3 Code: the inherited chat, diff, desktop, provider adapters and delegated threads.
- Orkas: named specialist agents, delegation and reflective memory.
- Paperclip: agents, task governance, decision queues and shared workspaces.

**How it follows its upstream.** Measured on 2026-12-03 against upstream main: 26 commits of its
own, 25 without merges; 1278 upstream commits lacking; last shared commit dated 2026-11-28; newest
merge 2026-11-29. No written upstream synchronization method, change register or scheduled merge job
was established. The hub leaves T3’s database separate, but contract and client integration still
need maintenance. A recorded newest merge alone is not a sync policy. Its additions are both:
infra/hub, packages/hub-contracts and Cockpit/teamHub folders, with RPC, command palette and
branding changes in upstream files. A reproducible whole-tree line-change ranking was not
established here.

**What taking it would mean.** PR policy and memory-patch rules can be reimplemented; adopting the
service adds another database and backend.

**Verdict: read for ideas**: Read PR classification and directive protection; the separate hub adds
a backend and does not run agents itself. Nothing was run.

### 1001-ai/1001-code — read for ideas

Read at `6cfc2b0d` (2026-12-01); a clone of its newest commit only (shallow). LICENSE states MIT;
the upstream T3 Code notice is retained. Counts from code: 33,829 tracked files; 1,365,133 source
lines, excluding reference repositories, tests/testkits, fixtures, generated routes and lock files.
Blank lines and comments are included.

**What it is.** Shared memory is off without a configured team catalog; the Linear board
additionally needs a client id and sign-in. a fork of T3 Code that adds shared question cards,
scoped git memory and team catalog integration. Some branding and catalog inputs are private and
were not read. Shared memory does not establish simultaneous-user permissions on one server.
Thread/subagent cost uses API estimates when billing is unavailable; available Cursor dashboard
bills replace covered estimates. This is no task ledger or verified subscription spend. No memory PR
or quarantine workflow was run.

**What it adds that none of the four has:** - Use a cross-harness Markdown question format whose
answers, dismissal and withdrawal share one queue; behind a documented setting
(`packages/shared/src/questionCards.ts`). - Quarantine upstream candidates and review sensitive
changes against a divergence ledger before importing them; behind a documented setting
(`scripts/sync-upstream.ts`). - Read agent status reports from a git branch without checking the
branch out; behind a documented setting
([`1001-ai/1001-code/apps/server/src/agentsBoard/agentsBoardFiles.ts`](https://github.com/1001-ai/1001-code/blob/6cfc2b0d0f954b8d0164c22eaed9f8f57cdfa4e9/apps/server/src/agentsBoard/agentsBoardFiles.ts)).

**Nearest in the four:** Symphony: Decision queue and board reads
(`sym:sym-server.board-queue-reads`); T3 Code: Workflow questions and the Needs you queue
(`t3:automation-mcp.workflow-questions`); Orkas: Questions from Claude Code, Codex and other CLI
agents (`ork:conversations.cli-questions`); Paperclip: Inbox: one feed of what waits for people
(`pc:governance-decisions.attention-feed`).

**How it follows its upstream.** Measured 2026-12-03 on the default branch: 181 own commits (164
excluding merges), 2897 upstream commits lacking; last shared commit dated 2026-11-23; newest merge
2026-11-27. merges its upstream. Written in `fork/README.md`. Use the recorded divergence’s conflict
policy and sensitive-change report. both: memory, agentsBoard and question-card modules plus fork
scripts; core adapters, RPC and settings seams also change. Ranking of changed upstream files was
not independently reproduced.

**What taking it would mean.** The designs could inform the fusion; code depends on this fork’s
TypeScript contracts and store. A Rust/PostgreSQL backend would require rewriting the integration.

**Verdict: read for ideas**: Read the question-card format and upstream quarantine/ledger method;
private build inputs limit reproducing the complete fork. Nothing was run.

### 13kparkin/t3code — read for ideas

Read at `7c347587` (2026-12-02) from a shallow clone of its newest commit only. Licence: MIT in root
LICENSE, retained from upstream; external skills terms not confirmed. A count from the code: 34,794
tracked files; 54,271 source lines (fork-added apps/board and standards source only, excluding tests
and evals; the file count covers the whole tree).

**What it is.** An Electron/React board client and Android app using T3 Code’s unchanged server and
harnesses. Its orchestrator writes tickets, decisions and queue resolutions into project files. The
app validates records and recomputes readiness, but does not enforce stage order, builder caps or
read-only roles. Starting orchestration requires an external skills checkout.

**What it adds that none of the four has:**

- Readiness compares six agent claims with evidence files and PR checks; static audits flag unbacked
  records (apps/board/src/domain/readiness.ts; apps/board/evals/board-claims).
- A copied-file source map and categorized sync report expose upstream changes relevant to a
  separate client (apps/board/scripts/upstream-mirrors.json; apps/board/scripts/upstream-sync.mjs).

**Nearest in the four:**

- Symphony: enforced board transitions, evidence stamps and decision cards.
- T3 Code: the actual session engine, delegation, diffs and scheduling.
- Orkas: todo board and approvals.
- Paperclip: issues, role agents, attention feed and completion arbitration.

**How it follows its upstream.** Measured on 2026-12-03: 750 own commits without merges; 1,158
upstream commits absent from ancestry; last shared commit 2026-11-29; newest merge 2026-12-02. The
board README and upstream-sync.mjs prescribe merge commits, an allowlisted footprint and recorded
conflict resolutions. A weekly schedule is only described; no committed job was found. Source lives
in apps/board and standards; only five upstream paths changed, chiefly workspace/configuration
files. The map checks copied upstream client code while the server remains untouched.

**What taking it would mean.** The readiness and mirror-map formats can be studied separately.
Reusing the full board needs T3 Code RPCs and its file conventions; a Rust board would adapt those
ideas.

**Verdict: read for ideas.** This project received 3/3 votes as a rival for one part and 0/3 as an
addition to the four together. 3 of the three judgments on the first question and 1 on the second
were marked borderline. Read the evidence comparison and copied-source map for decision review and
upstream maintenance; the broader board duplicates existing capabilities and relies on
prompt-directed state updates. Nothing was run. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### 19wburnett/t4 — read for ideas

Read at `1d1b28fe` (2026-11-25); a clone of its newest commit only (shallow). LICENSE states MIT;
the upstream T3 Code notice is retained. Counts from code: 29,205 tracked files; 1,028,109 source
lines, excluding reference repositories, tests, fixtures, declarations, generated files and dist
output. Blank lines and comments are included.

**What it is.** a fork of T3 Code that adds a Markdown company roster and brain, member invites and
hosted-agent queues. Employee collections and channels are advisory. Agents run with the machine
owner’s authority; member thread ownership is not operating-system isolation. Git synchronization
needs configuration. No per-task cost, typed decision record or automatic upstream-following method
was found.

**What it adds that none of the four has:** - Describe stages in a collection README so ordinary
Markdown records can form a board; runs by default

([`19wburnett/t4/apps/server/src/companyBrain/brainFile.ts`](https://github.com/19wburnett/t4/blob/1d1b28fe0bb5fa9c054e66eca98a5f93a95a4726/apps/server/src/companyBrain/brainFile.ts)). - Tell a shared-thread agent which teammate wrote each message; runs by default
([`19wburnett/t4/apps/server/src/orchestration-v2/messageAuthor.ts`](https://github.com/19wburnett/t4/blob/1d1b28fe0bb5fa9c054e66eca98a5f93a95a4726/apps/server/src/orchestration-v2/messageAuthor.ts)).

**Nearest in the four:** Symphony: Board people, groups and five powers
(`sym:desktop-identity-notices.board-people-powers`); T3 Code: One-time pairing links
(`t3:t3-auth-remote.pairing-links`); Orkas: Shared projects with members is a public-build
placeholder (`ork:projects-todos-automation.shared-projects`); Paperclip: Invite links for people
(`pc:pc-access-multiuser.human-invites`).

**How it follows its upstream.** Measured 2026-12-03 on the default branch: 49 own commits (36
excluding merges), 7529 upstream commits lacking; last shared commit dated 2026-10-31; newest merge
2026-11-21. not stated. No written procedure confirmed. both: apps/server/src/companyBrain,
companyChannels, connectors, packages/provider-agent-bridge, apps/web/src/components/companyHub;
central RPC, auth and orchestration files also change. Ranking of changed upstream files was not
independently reproduced.

**What taking it would mean.** The designs could inform the fusion; code depends on this fork’s
TypeScript contracts and store. A Rust/PostgreSQL backend would require rewriting the integration.

**Verdict: read for ideas**: Read collection-file formats and teammate attribution; employee
collections/channels lack per-employee permission/tool enforcement, and the fork adds no
task/dependency model beyond inherited threads and hosted-bot queues. Nothing was run.

### 3mdistal/t3code — read for ideas

Read at `27b5c23e` (2026-12-02) from a shallow clone of its newest commit only. Licence: MIT in
LICENSE, retained from upstream. A count from the code: 33,804 tracked files; 1,369,525 source lines
(excluding .repos, tests, fixtures, declarations, lockfiles and named generated paths/files).

**What it is.** Effect/SQLite on upstream clients and harnesses. Configured pools rotate
Claude/Codex accounts; machine resource limits can hold or move work using external
priority/capability files. These are RAM/CPU limits, not semantic memory or money budgets. Private
scheduler and machine tooling prevent reproducing the complete maintenance loop from this tree
alone.

**What it adds that none of the four has:**

- The sync starts an agent only for conflict, red CI or error, with a bounded brief and dedupe
  instructions (scripts/fork/sync.ts).
- Generated fork CI copies run while upstream originals have triggers disabled, with an explicit
  reusable release workflow exception (scripts/fork/ci-workflows.ts).
- Harness pools use weekly-reset routing; Orkas already has credential rotation, so the difference
  is harness-thread handling (apps/server/src/orchestration-v2/ProviderPoolRouting.ts).

**Nearest in the four:**

- Symphony: reviewed merge-based upstream imports and local task caps.
- T3 Code: fallback models and usage-limit recovery.
- Orkas: credential rotation with cooldown, not these harness thread pools.
- Paperclip: quota waits and execution placement.

**How it follows its upstream.** Measured on 2026-12-03: 142 own commits without merges; 2,108
upstream commits absent from ancestry; last shared commit 2026-11-26; newest merge not recorded.
FORK.md prescribes stable-tag rebases and patch entries with files/tests. Promotion directly
rewrites fork/main with a lease and backup, unlike Symphony’s PR delivery. External scheduling is
described rather than included; dedupe runs only after a failure launches an agent. Resource/pool
folders and scripts coexist with upstream adapter and orchestrator edits.

**What taking it would mean.** The bounded failure brief and patch inventory are adaptable formats.
Rebase promotion needs a different delivery adapter for Symphony; resource overflow also needs
removal of private setup assumptions.

**Verdict: read for ideas**: Read failure-only repair briefs and harness pool routing; their useful
details extend existing import and credential features without establishing a new board or memory
model. Nothing was run.

### 9thlevelsoftware/legioncode — read for ideas

Read at `6678f169` (2026-11-30) from a shallow clone of its newest commit only. Licence: MIT in
LICENSE and rust/Cargo.toml; LICENSE retained from upstream. A count from the code: 35,192 tracked
files; 1,683,000 source lines (approximately, excluding .repos, external tests and generated
schemas; Rust inline tests remain).

**What it is.** Rust/axum/rusqlite alongside upstream TypeScript and React. A built Rust binary is
selected conditionally; legacy Node paths remain. The board launches stage threads and extends the
same migration lineage to 161. Workflows default off. No several-person membership or task-dollar
ledger is established.

**What it adds that none of the four has:**

- Approval rows bind spec/plan/task digests and record stale states
  (rust/crates/legion-persistence/src/sqlite/schema_workflow_board.rs).
- Decision grants bind a frozen answer to authenticated sessions with expiry/revocation
  (rust/crates/legion-persistence/src/workflow_board_repo/decision_delegation.rs).
- Task contracts declare file boundaries and verification commands, without proving sandbox
  enforcement (rust/crates/legion-persistence/src/sqlite/schema_workflow_board_m2.rs).

**Nearest in the four:**

- Symphony: Rust server, tip-bound review and task dependencies.
- T3 Code: the client/runtime protocol being reimplemented.
- Orkas: specialist agents and approvals.
- Paperclip: quality stages, decision queues and task cost.

**How it follows its upstream.** Measured on 2026-12-03: 68 own commits without merges; 3,657
upstream commits absent from ancestry; last shared commit 2026-11-19; newest merge 2026-11-30. No T3
sync method or schedule is established; the measured follow-doc filenames describe unrelated
component attribution. rust/ and board UI folders coexist with broad upstream renaming and
RPC/WebSocket edits. Later changes are hand-ported in source; ancestry alone does not describe
parity. The shared migration ledger and renamed headers prevent assuming drop-in upstream
compatibility.

**What taking it would mean.** A shared implementation language does not remove its SQLite and
fork-runtime coupling. Study digest records and decision grants separately; parity requires an
independent run.

**Verdict: read for ideas.** This project received 3/3 votes as a rival for one part and 1/3 as an
addition to the four together. 2 of the three judgments on the first question and 3 on the second
were marked borderline. Read artifact-bound approvals and revocable decision grants; the large unrun
Rust port is a source reference rather than demonstrated replacement parity. Nothing was run. See
[the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### adampeterhiggins/t3code — read for ideas

Read at `fd3e5aee` (2026-12-02); a clone of its newest commit only (shallow). LICENSE states MIT;
the upstream T3 Code notice is retained. Counts from code: 34,879 tracked files; 1,577,309 source
lines, excluding reference repositories, tests, fixtures, third-party paths, declarations and
generated files. Blank lines and comments are included.

**What it is.** a fork of T3 Code that adds fork-maintenance reports, external-link watches and
subscription-limit guards. No persistent named agents, board or memory layer was added. Attention is
a client view over thread state. Live allowance freshness, stop latency and billing outcomes were
not tested. The guard is a selectable provider option, not a universal default.

**What it adds that none of the four has:** - Keep fork-owned tables in a feature/version ledger
separate from upstream numbered migrations; runs by default when thread-tabs persistence initializes

([`adampeterhiggins/t3code/apps/server/src/threadTabs/schema.ts`](https://github.com/adampeterhiggins/t3code/blob/fd3e5aee8061f6b4fbb0583cec389267806314fa/apps/server/src/threadTabs/schema.ts)). - Refuse a guarded turn when its subscription allowance cannot be established, and propagate the
option to children; behind a documented setting
(`packages/provider-core/src/server/SubscriptionLimitPolicy.ts`).

**Nearest in the four:** Symphony: BLOCKED: an agent waiting on a person
(`sym:board-agents.blocked-watch`); T3 Code: Workflow questions and the Needs you queue
(`t3:automation-mcp.workflow-questions`); Orkas: Notifications when work finishes
(`ork:projects-todos-automation.task-notifications`); Paperclip: Inbox: one feed of what waits for
people (`pc:governance-decisions.attention-feed`).

**How it follows its upstream.** Measured 2026-12-03 on the default branch: 745 own commits (561
excluding merges), 341 upstream commits lacking; last shared commit dated 2026-12-02; newest merge
2026-12-02. merges its upstream. Written in `.agents/skills/sync-upstream/SKILL.md`. both:
fork-maintenance scripts, threadTabs and threadLinkWatch modules; upstream client and orchestration
files are also changed. Ranking of changed upstream files was not independently reproduced.

**What taking it would mean.** The designs could inform the fusion; code depends on this fork’s
TypeScript contracts and store. A Rust/PostgreSQL backend would require rewriting the integration.

**Verdict: read for ideas**: Read the fork ledger/report and fail-closed allowance policy; the rest
mainly extends T3’s existing thread and integration model. Nothing was run.

### affil-ai/t3code — read for ideas

Read at `dbfc9da4` (2026-11-04) from a shallow clone of its newest commit only. Licence: MIT in
LICENSE, retained from upstream. A count from the code: 31,751 tracked files; 1,056,107 source lines
(excluding .repos, tests, fixtures, declarations, lockfiles and generated files).

**What it is.** Effect/SQLite adds prefixed startup tables beside upstream state. Each coordinator
chat manages a board and ordinary worker threads. Agents load shared and per-agent files natively.
There are no task dependencies, task-dollar accounting or human membership controls. The optional
worktree pool requires an external binary.

**What it adds that none of the four has:**

- Default shared-root and crew/<slug> files are seeded only when missing and held in one git
  repository (apps/server/src/firstmate/FirstmateHome.ts).
- The T3-integrated reactor merges worker/wait/time/orphan reasons into one coordinator digest;
  generic coalescing is already in Paperclip (apps/server/src/firstmate/FirstmateReactor.ts).

**Nearest in the four:**

- Symphony: server task board, roles, durable delivery and repository memory.
- T3 Code: worker threads, worktrees and schedules.
- Orkas: commander over named specialists.
- Paperclip: agent instruction files, task wakes and merged/deferred wake delivery.

**How it follows its upstream.** Measured on 2026-12-03: 414 own commits without merges; 6,848
upstream commits absent from ancestry; last shared commit 2026-11-04; newest merge 2026-11-04.
FORK.md prescribes manual release-tag merges, owned files, marked registration hooks and prefixed
startup tables. No scheduled repair is included. Firstmate/agent/work folders coexist with larger
chat, panel and cleanup edits, so a one-line rule is a convention rather than a measured universal
property. Work-state sync needs a service outside this tree.

**What taking it would mean.** The shared git-home layout and task intent/next-actor fields are
adaptable. Services depend on T3 orchestration; a Rust backend would implement its own board/runtime
connection.

**Verdict: read for ideas**: Read the shared git-home layout and concrete T3 board integration;
broader boards, agents and wake merging overlap existing systems, with private deployment
dependencies. Nothing was run.

### ai-escape/t3code — read for ideas

Read at `6804c0b5` (2026-12-02) from a shallow clone of its newest commit only. Licence: MIT in
LICENSE, retained from upstream. A count from the code: 33,724 tracked files; 1,358,243 source lines
(excluding .repos, tests, fixtures, declarations, lockfiles and generated files).

**What it is.** Effect/SQLite with a separate t4 database and ordinary upstream threads. Standing
roles retain a project brief and trigger state; their referenced skills/notebooks are external.
Server APIs expose pending requests, but the external dashboard was not examined. No task board or
task-dollar ledger is added.

**What it adds that none of the four has:**

- Default ask/done handoffs record debts; requests from closed askers stop blocking settlement
  (apps/server/src/t4/T4Ledger.ts).
- The answer query returns resolved runtime questions and note-like free text, not a verified rule
  hierarchy (apps/server/src/t4/T4Decisions.ts).
- Configured role triggers batch/dedupe command output under quiet hours and a daily cap
  (apps/server/src/t4/T4Roles.ts).

**Nearest in the four:**

- Symphony: named blocks, decision records and counted dream tasks.
- T3 Code: thread send/wait/settle and scheduled tasks.
- Orkas: named specialists and automations.
- Paperclip: blockers, answer continuation and scheduled wakes.

**How it follows its upstream.** Measured on 2026-12-03: 194 own commits without merges; 2,108
upstream commits absent from ancestry; last shared commit 2026-11-26; newest merge 2026-12-02. The
README prescribes manual release-tag merges and marked t4 fork hooks, with separate database
migrations. No scheduled repair method is supplied. t4/ and its MCP toolkit are mostly separate,
while adapters, MCP and scheduler files carry hooks. The listed changed-file ranking uses hook
counts, not a complete line-change ranking.

**What taking it would mean.** The handoff table and trigger configuration are adaptable formats.
Implementations rely on T3 threads and Effect services; the unseen dashboard/containers cannot be
assumed reusable.

**Verdict: read for ideas**: Read settlement-blocking obligations and the bounded
trigger/answer-query formats; raw answers are not authoritative memory and the broader dashboard was
not studied. Nothing was run.

### aiif/t3code — read for ideas

Read at `4b245b2d` (2026-12-03) from a shallow clone of its newest commit only. LICENSE states MIT;
the upstream licence file is retained. A count from the code: 33,501 tracked files and 1,290,863
non-test source lines, excluding reference/generated paths from the line count.

**What it is.** Shipped built-ins work by default; optional YAML definitions resolve project over
machine over built-ins. Server guardrails cap delegation depth, concurrency, isolation and child
permission modes. Relays require deployment. Arena decisions record a person’s choice; no board,
durable learning or task-cost system was established.

**What it adds that none of the four has:**

- Layered YAML definitions declare delegation limits that the server checks, including a child
  permission ceiling. (behind a documented setting: `apps/server/src/agents/AgentRegistry.ts;
  apps/server/src/mcp/agentDelegationGuardrails.ts; apps/server/src/mcp/delegatedTaskModes.ts`).
- An upstream sync prompt specifies fork recognition, registry unions, migration renumbering and
  repair records. (partial: `SYNC.md`).

**Nearest in the four:**

- Symphony: task orchestration, decision cards and recorded upstream imports.
- T3 Code: the inherited chat, diff, desktop, provider adapters and delegated threads.
- Orkas: named specialist agents, delegation and reflective memory.
- Paperclip: agents, task governance, decision queues and shared workspaces.

**How it follows its upstream.** Measured on 2026-12-03 against upstream main: 121 commits of its
own, 108 without merges; 3361 upstream commits lacking; last shared commit dated 2026-11-21; newest
merge 2026-11-21. SYNC.md is an owner-triggered merge prompt: preserve fork behavior, union
registries and repair migration collisions. No scheduled sync was established. A client’s successful
connection was not tested. Its additions are both: agents, arena and personal-relay modules, with
contracts, auth and orchestration edited in place. A reproducible whole-tree line-change ranking was
not established here.

**What taking it would mean.** The YAML schema and delegation guard are portable as policy; relay
and harness integration rely on T3 auth and Effect.

**Verdict: read for ideas**: Read the agent format and sync policy; relay setup and shallow identity
prevent it from replacing shared factory governance. Nothing was run.

### alb11747/t3code — read for ideas

Read at `41f616d7` (2026-12-03) from a shallow clone of its newest commit only. Licence: MIT in
LICENSE, retained from upstream. A count from the code: 34,189 tracked files; 1,551,603 source lines
(excluding .repos, tests, fixtures, declarations, lockfiles and named generated paths/files).

**What it is.** Effect/SQLite with upstream chat clients and no new task or human-account model. The
fork adds subscription routing and owner-reporting threads. Its sync needs an external timer,
configured webhook/scheduled task, host credentials and a writable dedicated clone. The guide does
not describe that host as a credential sandbox.

**What it adds that none of the four has:**

- Upstream-PR trailers identify patches to revert before merging the upstream equivalent; Related-PR
  does not retire them (fork/scripts/sync-upstream.sh).
- Configured signed run-id handoff leads to authoritative artifact validation and a trusted-main
  procedure (fork/scripts/t3-resolver/claim-request.sh; fork/T3-RESOLVER.md).
- Candidate promotion is tied to a full SHA, freshness and ancestry; secondary GitHub review has a
  checks-only fallback (fork/scripts/t3-resolver/settle-candidate.sh).

**Nearest in the four:**

- Symphony: reviewed upstream import tasks and exact-tip evidence.
- T3 Code: the scheduled webhook, thread and delegation engine used here.
- Orkas: commander supervision and quota visibility.
- Paperclip: review gates, quota waits and agent reporting.

**How it follows its upstream.** Measured on 2026-12-03: 731 own commits without merges; 210
upstream commits absent from ancestry; last shared commit 2026-12-02; newest merge 2026-12-03.
fork/README.md prescribes nightly merges without rewriting fork history, a carried-change list and
narrow hooks. There is no GitHub schedule; the timer is outside the repository. Conflict resolution
uses an agent and a required procedural local review, with bounded retries. Fork tooling has its own
folder, but app patches substantially edit the upstream adapters and orchestrator.

**What taking it would mean.** Patch retirement and request records are portable patterns. Resolver
helpers assume GitHub, T3 webhooks and host paths; quota features are deeper T3-specific changes.

**Verdict: read for ideas**: Read the carried-patch retirement and authoritative conflict handoff
for agent-assisted upstream maintenance; the broader fork adds no factory task, memory or multi-user
model. Nothing was run.

### aleksanderstevens191-sudo/agentmayhem — skip

Read at `808dbb0d` (2026-11-23) from a shallow clone of its newest commit only. LICENSE states MIT;
the upstream licence file is retained. A count from the code: 32,191 tracked files and 1,215,787
non-test source lines, excluding reference/generated paths from the line count.

**What it is.** A small T3 fork adds a default-enabled API-chat provider requiring a configured key,
memory save/search/forget and optional provider fallback. Fallback and plugin lists default empty.
Memory tools are deferred for most agents; API chat lacks per-tool permission requests, including
for T3 actions.

**What it adds that none of the four has:**

No distinct capability established against the four; only the narrower implementation differences
below.

**Nearest in the four:**

- Symphony: task orchestration, decision cards and recorded upstream imports.
- T3 Code: the inherited chat, diff, desktop, provider adapters and delegated threads.
- Orkas: named specialist agents, delegation and reflective memory.
- Paperclip: agents, task governance, decision queues and shared workspaces.

**How it follows its upstream.** Measured on 2026-12-03 against upstream main: 12 commits of its
own, 12 without merges; 5358 upstream commits lacking; last shared commit dated 2026-11-12; newest
merge not recorded. No sustained upstream-following procedure or scheduled sync was established. New
commits, rebased dates or a product rename do not show an agent intake method. Its additions are
both: packages/provider-api-chat and memory-related files, with settings, MCP exposure and recovery
integration. A reproducible ranking of the most-changed upstream files was not established here.

**What taking it would mean.** A small fallback policy could be read as a reference; taking the API
loop would require a separate permission design.

**Verdict: skip**: Thin, opt-in extensions add little to the owner’s board, decision, people or
learning needs; memory exposure and permissions remain limited. Nothing was run.

### almeidagabriel01/t3code — evaluate in full

Read at `e768e949` (2026-11-19) from a shallow clone of its newest commit only. LICENSE states MIT;
the upstream licence file is retained. A count from the code: 33,639 tracked files and 1,326,093
non-test source lines, excluding reference/generated paths from the line count.

**What it is.** Assistants run as native threads under fixed runtime policies. The decision queue
can mirror harness prompts. Kanban has a definition-of-done check and usage attribution. Memory
rules require cited messages typed by the person. Single-user SQLite. Linked-card cost omits
subagents and becomes null for incomplete usage or unknown rates. Grok has no native read-only
launch mode; cost accuracy and sandbox containment were untested.

**What it adds that none of the four has:**

- Memory rules are committed only when every cited message is in userTypedMessageIds; stable IDs
  preserve forgetting and supersession. (runs by default:
  [`almeidagabriel01/t3code/apps/server/src/memory/MemorySummaryCommit.ts`](https://github.com/almeidagabriel01/t3code/blob/e768e949e2c26abf7dabf8fe2271086cb98a8f87/apps/server/src/memory/MemorySummaryCommit.ts)).
- Explicit agent decisions and delayed harness approval mirrors share one queue with answers routed
  to the original request. (runs by default:
  [`almeidagabriel01/t3code/apps/server/src/decisions/DecisionService.ts`](https://github.com/almeidagabriel01/t3code/blob/e768e949e2c26abf7dabf8fe2271086cb98a8f87/apps/server/src/decisions/DecisionService.ts)).
- Conflict prediction and a fixed update-agent prompt precede a scripted merge/build/install path.
  Most fork schema avoids upstream migration IDs, but fork migration 082 is an exception. (behind a
  documented setting: `apps/server/src/forkUpdates/ForkUpdates.ts;
  apps/server/src/persistence/ForkSchema.ts`).

**Nearest in the four:**

- Symphony: task orchestration, decision cards and recorded upstream imports.
- T3 Code: the inherited chat, diff, desktop, provider adapters and delegated threads.
- Orkas: named specialist agents, delegation and reflective memory.
- Paperclip: agents, task governance, decision queues and shared workspaces.

**How it follows its upstream.** Measured on 2026-12-03 against upstream main: 1991 commits of its
own, 1816 without merges; 6168 upstream commits lacking; last shared commit dated 2026-11-11; newest
merge 2026-11-19. fork-update.ts merges a selected stable/nightly tag, with main optional.
ForkUpdates predicts conflicts and the settings action starts an agent with preservation
instructions. ForkSchema keeps most tables outside numbered migrations, but
082_ToolOutputHistoryIndex changes upstream tables under a fork number; reverse stock-server
compatibility was not tested. Main-distance figures are not release-target freshness. Its additions
are both: assistants, kanban, decisions, memory, channels and forkUpdates, with device, chat,
contracts and orchestration edited in place. A reproducible whole-tree line-change ranking was not
established here.

**What taking it would mean.** Rule-evidence and tombstone policy can be ported to Rust; native
assistant services remain tied to T3 sessions and SQLite.

**Verdict: evaluate in full.** This project received 3/3 votes as a rival for one part and 3/3 as an
addition to the four together. 0 of the three judgments on the first question and 3 on the second
were marked borderline. Read rule provenance and approval routing; single-user design and broad
upstream edits weaken it as a maintained base. Nothing was run. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### amartuvshins0404/t3code — read for ideas

Read at `828eae91` (2026-11-18) from a shallow clone of its newest commit only. LICENSE states MIT;
the upstream licence file is retained. A count from the code: 32,687 tracked files and 1,187,736
non-test source lines, excluding reference/generated paths from the line count.

**What it is.** Team members reach individually hosted T3 machines through a self-hosted auth
service and relay. Share scope is thread view/steer or project. A master thread has small key/value
memory and watched-thread notices. Recommended answers can send automatically after a default
ten-minute wait; zero disables them.

**What it adds that none of the four has:**

- Team access uses a default-deny RPC/HTTP allowlist and filters streamed project/thread data
  according to share scope. (behind a documented setting:
  [`amartuvshins0404/t3code/apps/server/src/team/TeamMemberAccess.ts`](https://github.com/amartuvshins0404/t3code/blob/828eae91fd74b10398da835ff68eeb70d26545c5/apps/server/src/team/TeamMemberAccess.ts)).
- Eligible question requests with recommended options auto-answer after the wait; nonpositive wait
  disables this, and red/unreadable PR lanes hold or retry. The answer is recorded in-thread. (runs
  by default:
  [`amartuvshins0404/t3code/apps/server/src/orchestration-v2/QuestionAutoAnswerWorker.ts`](https://github.com/amartuvshins0404/t3code/blob/828eae91fd74b10398da835ff68eeb70d26545c5/apps/server/src/orchestration-v2/QuestionAutoAnswerWorker.ts)).
- A fork-feature check maps each registered behavior to tests, alongside an upstream trap list and
  unnumbered fork tables. (partial: `scripts/fork-features-check.ts; docs/upstream-sync.md`).

**Nearest in the four:**

- Symphony: task orchestration, decision cards and recorded upstream imports.
- T3 Code: the inherited chat, diff, desktop, provider adapters and delegated threads.
- Orkas: named specialist agents, delegation and reflective memory.
- Paperclip: agents, task governance, decision queues and shared workspaces.

**How it follows its upstream.** Measured on 2026-12-03 against upstream main: 244 commits of its
own, 194 without merges; 4045 upstream commits lacking; last shared commit dated 2026-11-17; newest
merge 2026-11-18. docs/upstream-sync.md and upstream-sync.sh prescribe real upstream merges on a
branch, retaining fork features or replacing them with equivalent upstream behavior. Named feature
tests and traps guide checks. No active scheduled sync was established. Its additions are both:
team, masterAgent and project-board modules, with relay, auth, usage and RPC wiring in upstream
files. A reproducible whole-tree line-change ranking was not established here.

**What taking it would mean.** Port default-deny share filtering and the feature-check register;
team networking depends on T3 sessions and its relay.

**Verdict: read for ideas**: Read scope filtering and feature checks; this is distributed personal
hosting rather than one shared multi-user instance. Nothing was run.

### andrewcai8/t3code — read for ideas

Read at `e9979de0` (2026-12-03) from a shallow clone of its newest commit only. Licence: MIT in
LICENSE, retained from upstream. Counts from code: 34,408 tracked files, including 24,504 vendored
references; 1,489,900 source lines outside references, tests, fixtures, snapshots, generated files
and lock files. Blank lines and comments are included.

**What it is.** An Effect/SQLite T3 Code server with React, Electron and mobile clients. Cloud
managers provision E2B or Modal Linux machines and Namespace Macs only after credentials and fork
runtime artifacts are configured. Home is an optional cross-project supervisor with full access
rather than independent per-agent permissions. Usage buckets identify boxes, not task ids.

**What it adds that none of the four has:**

- Configured cloud lifecycle separates Linux snapshots from stopped Mac spares
  (apps/server/src/environmentControl; docs/operations/cloud-provisioning.md).
- Account routing selects quota capacity; switching restarts the provider session and resumes work
  (packages/shared/src/usageLimitsRouting.ts; apps/server/src/environmentControl/accountSwitch.ts).
- Configured command offload has local-pressure admission and fallback
  ([`andrewcai8/t3code/apps/server/src/home/localFirst.ts`](https://github.com/andrewcai8/t3code/blob/e9979de048a2482d68a8eb8b0abf892148bd8ea7/apps/server/src/home/localFirst.ts)).

**Nearest in the four:**

- Symphony: orchestrator roles and task-level usage.
- T3 Code: interactive sessions, SSH environments and linked hosts.
- Orkas: a cross-project commander.
- Paperclip: sandbox providers, leases and workspace recovery; distinct from this interactive box
  lifecycle.

**How it follows its upstream.** Measured on 2026-12-03: 867 own commits without merges; 233
upstream commits absent from ancestry; last shared commit 2026-12-02; newest merge 2026-12-03. The
daily .github/workflows/sync-upstream.yml merges upstream with preserved ancestry, opens an
auto-merge PR and stops for manual conflict resolution. It is scripted rather than an agent repair
loop. FORK_SYNC_TOKEN is needed for the PR to trigger required CI; the fallback token does not.
Hosted execution is unconfirmed. ForkMigrations.ts uses its own ledger. New environmentControl/,
home/ and cloud/ folders coexist with many upstream edits. A ranked upstream-file change list was
not independently reproduced.

**What taking it would mean.** Lifecycle modules rely on T3 Code contracts and services. They could
inform a T3-based integration; a Rust backend would need new implementations and provider
boundaries.

**Verdict: read for ideas**: Read the quota-routing, machine lifecycle and migration-ledger
mechanisms for cloud operation and upstream maintenance; none establishes task cost or several-human
use. Nothing was run.

### aorwall/t3code — read for ideas

Read at `f455503f` (2026-12-02); a clone of its newest commit only (shallow). LICENSE states MIT;
the upstream T3 Code notice is retained. Counts from code: 34,494 tracked files; 1,426,408 source
lines, excluding reference repositories, tests, fixtures, generated/vendor paths, declarations and
lock files. Blank lines and comments are included.

**What it is.** a fork of T3 Code that adapts the web client to a separate backend and carries
explicit fork-preservation tooling. The client reads unsupportedSurfaces by default and hides listed
operations; a missing descriptor leaves surfaces visible. The Rust/PostgreSQL backend is in a
separate repository and was not read here. Client fixtures and capability gates do not establish
end-to-end compatibility. The drop checker explicitly misses partly lost deltas unless a finer
symbol guard covers them.

**What it adds that none of the four has:** - Have a backend declare unsupported client surfaces so
the interface can hide unavailable operations; client logic runs by default

([`aorwall/t3code/apps/web/src/fork/features.ts`](https://github.com/aorwall/t3code/blob/f455503fd3734c64385ac2cb5d9cf08f6cc29e77/apps/web/src/fork/features.ts)). - Record fork deltas with preservation rules and inspect a trial merge against that inventory;
implemented manual procedure
([`aorwall/t3code/docs/fork/inventory.json`](https://github.com/aorwall/t3code/blob/f455503fd3734c64385ac2cb5d9cf08f6cc29e77/docs/fork/inventory.json)).

**Nearest in the four:** Symphony: Upstream/downstream import and selected export
(`sym:sym-landing-gates.upstream-downstream`); T3 Code: Vendored reference repositories
(`t3:t3-dev-infra.reference-repos`); Orkas: Shell command sandbox
(`ork:local-agents-core.shell-sandbox`); Paperclip: Run on the host, over SSH or in a sandbox
(`pc:adapters-heartbeat.execution-targets`).

**How it follows its upstream.** Measured 2026-12-03 on the default branch: 463 own commits (269
excluding merges), 1101 upstream commits lacking; last shared commit dated 2026-11-30; newest merge
2026-12-02. merges its upstream. Written in `.agents/skills/fork-upstream-merge/SKILL.md`. `LOOP.md`
declares daily 04:00 UTC agent work; execution of that schedule was not confirmed. The inventory and
preflight scripts implement a manually invoked merge procedure, not an enabled server setting. Use
inventory verdicts; unresolved decisions or failed verification produce a draft PR, never a merge.
both: apps/web/src/fork, docs/fork and .agents/skills/fork-upstream-merge; shared client and
contract files also change. Ranking of changed upstream files was not independently reproduced.

**What taking it would mean.** The designs could inform the fusion; code depends on this fork’s
TypeScript contracts and store. A Rust/PostgreSQL backend would require rewriting the integration.

**Verdict: read for ideas**: Read the client capability seam and merge inventory; evaluate backend
claims separately before treating this fork as evidence for a one-backend fusion. Nothing was run.

### artembatutin/foredeck-t3code — read for ideas

Read at `9403ba0e` (2026-12-03); a clone of its newest commit only (shallow). LICENSE states MIT;
the upstream T3 Code notice is retained. Counts from code: 34,823 tracked files; 1,443,456 source
lines under apps/, packages/, infra/ and native/, excluding tests, fixtures, vendor/generated/dist
paths, declarations, locales, catalogs and i18n. Blank lines and comments are included.

**What it is.** A delivery requires a configured source, verify command and author model; plan and
merge approval default to the owner. a fork of T3 Code that adds Work items and a Factory delivery
pipeline with server-produced evidence. Single-owner execution and TypeScript/SQLite remain. Roles
are project settings, not persistent cross-project named agents. No per-task token cost, governed
memory or hosted deployment was established. Verification receipts and exact-head pushes were read,
not executed.

**What it adds that none of the four has:** - Issue a verification receipt only when the checkout is
clean before and after and its HEAD is unchanged; runs by default

([`artembatutin/foredeck-t3code/apps/server/src/fd/factory/verify/FactoryVerifyRunner.ts`](https://github.com/artembatutin/foredeck-t3code/blob/9403ba0e9f375b77f2e12fd644b7af51145b7b52/apps/server/src/fd/factory/verify/FactoryVerifyRunner.ts)). - Hash prompt overrides into reviewed execution settings so changed instructions require review
again; runs by default

([`artembatutin/foredeck-t3code/apps/server/src/fd/factory/reviewedExecution.ts`](https://github.com/artembatutin/foredeck-t3code/blob/9403ba0e9f375b77f2e12fd644b7af51145b7b52/apps/server/src/fd/factory/reviewedExecution.ts)). - Declare each allowed edit to upstream-owned files with an exact path and reason; runs by default
(`scripts/fd/check-boundaries.ts`).

**Nearest in the four:** Symphony: Pipeline statuses and moves (`sym:board-core.pipeline-statuses`);
T3 Code: Workflow definition files (`t3:automation-mcp.workflow-definitions`); Orkas: Review gate
for to-dos (`ork:projects-todos-automation.todo-review-gate`); Paperclip: Review and approval stages
on a task (`pc:governance-decisions.execution-policy-stages`).

**How it follows its upstream.** Measured 2026-12-03 on the default branch: 342 own commits (302
excluding merges), 118 upstream commits lacking; last shared commit dated 2026-12-02; newest merge
2026-12-02. merges its upstream. Written in
[`artembatutin/foredeck-t3code/docs/operations/foredeck-development.md`](https://github.com/artembatutin/foredeck-t3code/blob/9403ba0e9f375b77f2e12fd644b7af51145b7b52/docs/operations/foredeck-development.md).
Rehearse a merge in another worktree; keep declared fork boundaries. both: src/fd feature folders in
server, client and shared packages; exact upstream integration paths are declared in
scripts/fd/integration-files.json. Ranking of changed upstream files was not independently
reproduced.

**What taking it would mean.** The designs could inform the fusion; code depends on this fork’s
TypeScript contracts and store. A Rust/PostgreSQL backend would require rewriting the integration.

**Verdict: read for ideas.** This project received 3/3 votes as a rival for one part and 0/3 as an
addition to the four together. 3 of the three judgments on the first question and 0 on the second
were marked borderline. Read clean-checkout receipts, reviewed execution settings and fork
boundaries as implementation ideas for a T3-based delivery pipeline. Nothing was run. See [the case
for a full evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the
reasons and the trial that would test them.

### ArturLauche/t3code — read for ideas

Read at `94cf9f63` (2026-12-01); a clone of its newest commit only (shallow). LICENSE states MIT;
the upstream T3 Code notice is retained. Counts from code: 33,961 tracked files; 1,408,323 source
lines, excluding reference repositories, tests/testkits, fixtures, declarations,
vendor/third-party/generated/eval paths, lock files and JSON. Blank lines and comments are included.

**What it is.** Cloud execution, Cline and Freebuff are off by default.
docs/internals/cloud-runtimes.md documents enabled execution, credential scoping and lifecycle
boundaries. a fork of T3 Code that adds optional vendor sandboxes beneath existing harness
protocols. No real vendor sandbox was run; fake-vendor tests do not establish vendor behavior. Host
diffs and commits cannot see remote edits without a return path. Shared vendor accounts are not a
multi-person application permission model.

**What it adds that none of the four has:** - Require vendor metadata to prove a sandbox belongs to
the current environment before controlling it; behind a documented setting

([`ArturLauche/t3code/apps/server/src/cloud/runtime/sandboxOwnership.ts`](https://github.com/ArturLauche/t3code/blob/94cf9f6380fe6f098516a6ec635a2eee3a9c671e/apps/server/src/cloud/runtime/sandboxOwnership.ts)). - Retire old sandboxes with the old credential when endpoint or vendor configuration changes; behind
a documented setting
([`ArturLauche/t3code/apps/server/src/cloud/runtime/CloudSandboxRetirement.ts`](https://github.com/ArturLauche/t3code/blob/94cf9f6380fe6f098516a6ec635a2eee3a9c671e/apps/server/src/cloud/runtime/CloudSandboxRetirement.ts)).

**Nearest in the four:** Symphony: Launch an agent in its own terminal
(`sym:board-agents.launch-terminal`); T3 Code: Desktop-managed SSH environments
(`t3:t3-auth-remote.ssh-environments`); Orkas: Shell command sandbox
(`ork:local-agents-core.shell-sandbox`); Paperclip: Run on the host, over SSH or in a sandbox
(`pc:adapters-heartbeat.execution-targets`).

**How it follows its upstream.** Measured 2026-12-03 on the default branch: 79 own commits (36
excluding merges), 801 upstream commits lacking; last shared commit dated 2026-11-30; newest merge
2026-12-01. merges its upstream. No written procedure confirmed. both: packages/cloud-runtime and
apps/server/src/cloud/runtime; provider drivers and settings integration also change. Ranking of
changed upstream files was not independently reproduced.

**What taking it would mean.** The designs could inform the fusion; code depends on this fork’s
TypeScript contracts and store. A Rust/PostgreSQL backend would require rewriting the integration.

**Verdict: read for ideas**: Read sandbox ownership and process-spawner boundaries; the missing
copy-back limits using this as a complete cloud coding workflow. Nothing was run.

### ashakirzianov/pult — read for ideas

Read at `e3caddd` (2026-12-03) from a shallow clone of its newest commit only. Licence: MIT in root
LICENSE and apps/pult/LICENSE; root file retained from upstream. A count from the code: 9,698
tracked files; 1,467,561 source lines (excluding tests, declarations, lockfiles, vendor/stubs and
named generated paths/files).

**What it is.** TypeScript/Effect with SQLite and a VS Code workbench/Electron client. Bundled Stars
keep editable instructions, channel transcripts and schedules in folders. They share upstream
permission modes rather than per-Star authorization. The default plugin may fail its home-layout
guard; schedules can be disabled by a file. Public git is a mirror of external monore state.

**What it adds that none of the four has:**

- Default Star channels rotate by context or cache expiry; their folders can sync through a
  configured git origin (plugins/pult/src/stars/sleep.ts; apps/pult/src/stars/sync.ts).
- Configured watcher commands send stdout to a Star only when nonempty, with bounded
  execution/output (plugins/pult/src/schedules/command.ts).
- Asks store immutable Markdown turns plus waiting/snooze state; queue capability itself overlaps
  Paperclip and Symphony (plugins/pult/src/asks/state.ts).

**Nearest in the four:**

- Symphony: decision questions, block comments, process plugins and upstream imports.
- T3 Code: sessions, portable handoffs and schedules.
- Orkas: named agents, folder memory and renewed sessions.
- Paperclip: editable agent homes, session handoffs, human-input queues and plugin contracts.

**How it follows its upstream.** Measured on 2026-12-03: 1,035 own commits without merges; 581
upstream commits absent from ancestry; last shared commit 2026-12-01; newest merge 2026-12-01.
AGENTS.md prescribes agent-run monore uptake, path-specific conflict choices and second-agent
review, not a scheduled job. monore is external and the public repository is a mirror. Added
apps/pult and plugins/pult coexist with server/client hook edits. Measurement counts are retained,
but the shallow clone does not independently substantiate earlier merge dates or changed-line
rankings.

**What taking it would mean.** The agent/ask folder formats and watcher-output policy can be
adapted. The workbench and raw plugin tier are trusted in-process TypeScript coupled to T3 Code; a
Rust server would reimplement them.

**Verdict: read for ideas.** This project received 0/3 votes as a rival for one part and 0/3 as an
addition to the four together. 3 of the three judgments on the first question and 0 on the second
were marked borderline. Read git-synced channel folders, watcher-output gating and immutable ask
turns; broad named-agent, plugin and question capabilities overlap the four. Nothing was run. See
[the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### ashutoshpw/t2code — read for ideas

Read at `97fc00cc` (2026-12-01) from a shallow clone of its newest commit only. Licence: No root
LICENSE at this pin; apps/server/package.json states MIT; the upstream root licence file is not
retained. A count from the code: 34,998 tracked files; 1,487,736 source lines (excluding .repos,
tests, fixtures, declarations, lockfiles and generated files).

**What it is.** Effect/SQLite with React/Electron/mobile clients. Spaces keeps pages, typed
databases and comments in a separate SQLite file; agents use its MCP tools only when enabled.
Comments can start or message project threads. No new human membership, named-agent or task-dollar
model is added.

**What it adds that none of the four has:**

- The manual guard compares selected before/after structural facts, with explicit accepted-loss
  markers (scripts/check-rebase-safety.ts).
- Enabled Spaces comments use stable dispatch ids and show agent-run replies/status; resolve remains
  a user operation (apps/server/src/spaces/CommentDispatchService.ts).
- Enabled Spaces adds user-defined typed tables, formulas and relations alongside pages
  (apps/server/src/spaces/databases).

**Nearest in the four:**

- Symphony: git document navigation, block comments and registered chat callbacks.
- T3 Code: thread runtime and context chips.
- Orkas: file viewers and produced artifacts.
- Paperclip: task documents, anchored annotations and assignee wakes.

**How it follows its upstream.** Measured on 2026-12-03: 294 own commits without merges; 716
upstream commits absent from ancestry; last shared commit 2026-11-30; newest merge not recorded. The
rebase-with-upstream skill prescribes saved branches, structural snapshots, path-specific conflict
choices and force-with-lease. It is manually run, with no schedule. Fork migrations have a separate
ledger. Spaces folders coexist with broad rebranding and upstream RPC/composer changes; stock-client
compatibility was not run.

**What taking it would mean.** The snapshot inventory and idempotent comment/run relationship are
portable designs. Spaces assumes T3 services and SQLite; a Rust backend would reimplement it.

**Verdict: read for ideas.** This project received 3/3 votes as a rival for one part and 0/3 as an
addition to the four together. 2 of the three judgments on the first question and 0 on the second
were marked borderline. Read the structural rebase guard and comment/run feedback loop for
maintained imports and document review; a large page/database layer needs separate product
evaluation. Nothing was run. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### astraly-labs/campfire — read for ideas

Read at `2dfa3bcf` (2026-08-06); a clone of its newest commit only (shallow). LICENSE states MIT;
the upstream T3 Code notice is retained. Counts from code: 15,713 tracked files including 12,961
vendored reference files; 370,409 non-test source lines outside those references.

**What it is.** a fork of T3 Code that adds authenticated team discussions, presence and a shared
inbox beside agent threads. The team layer needs configured Google sign-in; no role separation was
found. The provider host needs its socket setting. Multi-person behavior and restart survival were
not run. Measurements cover main, while the sheet identifies a newer staging branch without reading
its code.

**What it adds that none of the four has:** - Attribute shared-thread commands from the
authenticated server session rather than a client-supplied name.; behind a documented setting:
Google OIDC

([`astraly-labs/campfire/apps/server/src/ws.ts`](https://github.com/astraly-labs/campfire/blob/2dfa3bcf6982af88e3790d88b74179f19cb499ac/apps/server/src/ws.ts)). - Classify fork commits by whether they are local, intended for upstream, or temporary.; only
described: commit-class policy
([`astraly-labs/campfire/docs/UPSTREAM.md`](https://github.com/astraly-labs/campfire/blob/2dfa3bcf6982af88e3790d88b74179f19cb499ac/docs/UPSTREAM.md)).
These are narrow implementation differences or formats; nearby capabilities in the four are not
claimed absent.

**Nearest in the four:** Symphony: Sign in with Google or GitHub
(`sym:desktop-identity-notices.oauth-sign-in`); T3 Code: One-time pairing links
(`t3:t3-auth-remote.pairing-links`); Orkas: Local profile without sign-in
(`ork:platform-account.local-profile`); Paperclip: Email and password sign-in
(`pc:pc-access-multiuser.password-sign-in`).

**How it follows its upstream.** Measured 2026-12-03 on the default branch: 81 own commits (73
excluding merges), 14027 upstream commits lacking; last shared commit dated 2026-07-30; newest merge
2026-08-06. rebases its changes onto its upstream. Written in
[`astraly-labs/campfire/docs/UPSTREAM.md`](https://github.com/astraly-labs/campfire/blob/2dfa3bcf6982af88e3790d88b74179f19cb499ac/docs/UPSTREAM.md).
Prefer upstream unless the local difference remains necessary; range-diff and focused checks before
release. both: apps/server/src/presence, apps/server/src/provider/host, apps/web/src/sidethread,
inbox and collaboration, ops/macos; central orchestration and RPC files also change. Ranking of
changed upstream files was not independently reproduced.

**What taking it would mean.** The designs could inform the fusion; code depends on this fork’s
TypeScript contracts and store. A Rust/PostgreSQL backend would require rewriting the integration.

**Verdict: read for ideas**: Read the attribution seam and thin-fork policy; the fork adds no task
board, persistent named agents or governed memory. Nothing was run.

### audelgado/t3code.per — read for ideas

Read at `313778b1` (2026-10-20); a clone of its newest commit only (shallow). LICENSE states MIT;
the upstream T3 Code notice is retained. Counts from code: 28,281 tracked files; 18,037 source lines
in plugins/command-center only, excluding test files, server fixtures and package-lock.json. Blank
lines and comments are included.

**What it is.** a fork of T3 Code that adds a separate Command Center that drives T3 hosts through
their client protocol. This is another backend rather than a one-backend fusion. Runtime canaries
silently skip unknown fork or local-build tags. The source pin is main; later non-default-branch
activity was not read in code. No several-person identity or task-cost accounting was found.

**What it adds that none of the four has:** - Keep upstream protocol assumptions in one adapter with
an explicit source-needle list used by a manual offline check and the limited automatic runtime
canary (`plugins/command-center/server/t3link.ts`). - Leave an agent-requested task’s execution mode
unset until a person chooses it at approval; runs by default
(`plugins/command-center/server/dispatcher.ts`).

**Nearest in the four:** Symphony: Dependencies and cancellation cascade
(`sym:board-core.dependencies`); T3 Code: Start a task: project, environment, branch, worktree,
model (`t3:t3-mobile.new-task`); Orkas: Review gate for to-dos
(`ork:projects-todos-automation.todo-review-gate`); Paperclip: Run agents on a remote machine over
SSH (`pc:workspaces-git.ssh-environment`).

**How it follows its upstream.** Measured 2026-12-03 on the default branch: 44 own commits (44
excluding merges), 10636 upstream commits lacking; last shared commit dated 2026-10-14; newest merge
not recorded. not stated. No written procedure confirmed. Own code is in plugins/command-center;
upstream server access is through its protocol adapter. Ranking of changed upstream files was not
independently reproduced.

**What taking it would mean.** The designs could inform the fusion; code depends on this fork’s
TypeScript contracts and store. A Rust/PostgreSQL backend would require rewriting the integration.

**Verdict: read for ideas**: Read the protocol canary and permission-at-approval pattern;
distinguish the offline check from its narrower runtime coverage. Nothing was run.

### averwastaken/t3code — read for ideas

Read at `edc22287` (2026-12-02); a clone of its newest commit only (shallow). LICENSE states MIT;
the upstream T3 Code notice is retained. Counts from code: 34,099 tracked files; 1,431,348 source
lines, excluding reference repositories, tests/support files, declarations and generated TypeScript.
Blank lines and comments are included.

**What it is.** a fork of T3 Code that adds file-based bots and provenance checks for chats speaking
as a bot. Single-owner T3 base remains. A provenance check protects bot-tool admission, not every
command a harness can execute. No task board, cost-by-bot ledger, general memory lifecycle or live
reliability trial was established.

**What it adds that none of the four has:** - Check message provenance and exact trusted schedule
terms before allowing a chat to use named-bot tools; runs by default

([`averwastaken/t3code/apps/server/src/peeps/identity.ts`](https://github.com/averwastaken/t3code/blob/edc22287148b9027270453742fbb5efbcce6a715/apps/server/src/peeps/identity.ts)). - Recompute an import’s merge tree in the push job before exposing its push credential; runs by
default (`.github/workflows/peeps-push.yml`). - Store named-bot instructions in AGENTS.md with a
CLAUDE.md import so both harnesses can read the same files; runs by default
([`averwastaken/t3code/apps/web/src/components/peeps/bots/botFiles.ts`](https://github.com/averwastaken/t3code/blob/edc22287148b9027270453742fbb5efbcce6a715/apps/web/src/components/peeps/bots/botFiles.ts)).

**Nearest in the four:** Symphony: Upstream/downstream import and selected export
(`sym:sym-landing-gates.upstream-downstream`); T3 Code: Thread control over MCP
(`t3:automation-mcp.thread-control-tools`); Orkas: Named agent definition (agent.json)
(`ork:agents-commander.agent-spec`); Paperclip: Agent instruction files and editor
(`pc:agents-org.instruction-files`).

**How it follows its upstream.** Measured 2026-12-03 on the default branch: 88 own commits (64
excluding merges), 346 upstream commits lacking; last shared commit dated 2026-12-02; newest merge
2026-12-02. merges its upstream. Written in `peeps/docs/upstream-merge.md`.
.github/workflows/peeps-upstream-merge.yml daily. both: apps/server/src/peeps, web bot files and
peeps tooling; declared hooks remain in upstream files. Ranking of changed upstream files was not
independently reproduced.

**What taking it would mean.** The designs could inform the fusion; code depends on this fork’s
TypeScript contracts and store. A Rust/PostgreSQL backend would require rewriting the integration.

**Verdict: read for ideas**: Read native instruction files, bot-tool provenance and the guarded push
design; persistent bots do not supply the remaining factory features. Nothing was run.

### awtprod/t3-code — read for ideas

Read at `03358f2` (2026-11-29); a clone of its newest commit only (shallow). LICENSE states MIT; the
upstream T3 Code notice is retained. Counts from code: 29,540 tracked files; 1,106,475 source lines,
excluding reference repositories, tests, fixtures, generated routes, declarations and
native/libghostty. Blank lines and comments are included.

**What it is.** Without private configuration the layer has no Spaces; Space agents and automations
are disabled until configured and enabled. a fork of T3 Code that adds Command Center items,
reviewed memory and a hash-chained audit record. The workspace is single-owner. Governed memory
needs a configured Space; protected external action executors are incomplete. No live memory review,
audit tampering trial or multi-person isolation was run.

**What it adds that none of the four has:** - Represent inferred memory as a candidate with
provenance, contradiction and expiry before a person approves it; behind a documented setting

([`awtprod/t3-code/apps/server/src/persistence/Migrations/033_CommandCenterCore.ts`](https://github.com/awtprod/t3-code/blob/03358f2e017080eb3af36a24c0ca211df1f2213b/apps/server/src/persistence/Migrations/033_CommandCenterCore.ts)). - Chain audit events and protect append-only operations with database triggers plus a verifier;
behind a documented setting
([`awtprod/t3-code/apps/server/src/command-center/AuditLog.ts`](https://github.com/awtprod/t3-code/blob/03358f2e017080eb3af36a24c0ca211df1f2213b/apps/server/src/command-center/AuditLog.ts)).

**Nearest in the four:** Symphony: Owner approves an exact commit
(`sym:sym-product-docs.owner-commit-approval`); T3 Code: Head-pinned merges and reviews (the only
merge guard) (`t3:t3-git-changes.head-pinned-writes`); Orkas: Sensitive command approval
(`ork:local-agents-core.sensitive-operation-approval`); Paperclip: Board approvals and cross-issue
decisions (`pc:cli-api.approvals-decisions-api`).

**How it follows its upstream.** Measured 2026-12-03 on the default branch: 808 own commits (638
excluding merges), 8056 upstream commits lacking; last shared commit dated 2026-10-29; newest merge
2026-11-29. merges its upstream. Written in
[`awtprod/t3-code/docs/operations/upstream-sync.md`](https://github.com/awtprod/t3-code/blob/03358f2e017080eb3af36a24c0ca211df1f2213b/docs/operations/upstream-sync.md).
.github/workflows/upstream-sync.yml daily. merge-tree preflight stops on conflicts; do not overwrite
branches with manual work. both: apps/server/src/command-center, packages/command-center-core and
fork migrations; shared provider and orchestration files also change. Ranking of changed upstream
files was not independently reproduced.

**What taking it would mean.** The designs could inform the fusion; code depends on this fork’s
TypeScript contracts and store. A Rust/PostgreSQL backend would require rewriting the integration.

**Verdict: read for ideas**: Read the reviewed-memory schema and audit-chain implementation; neither
establishes a complete multi-person software factory. Nothing was run.

### Axl47/annex — read for ideas

Read at `b394f173` (2026-12-02); a clone of its newest commit only (shallow). LICENSE states MIT;
the upstream T3 Code notice is retained. Counts from code: 33,968 tracked files; 1,412,156 source
lines, excluding reference repositories, test/support files, generated files and lock files. Blank
lines and comments are included.

**What it is.** a fork of T3 Code that adds work items with typed reports and persistent Familiar
threads. Familiar planning-only behavior is prompt advice; channels default to full access. Check
verification depends on providers emitting command exit codes and can retain stale results. Ward is
optional and wraps Codex in full-access mode. Per-file diff rankings were not reproduced.

**What it adds that none of the four has:** - Read declared checks from harness command events and
reject commands that mask exit codes; runs by default

([`Axl47/annex/apps/server/src/annex/geas/geasLogic.ts`](https://github.com/Axl47/annex/blob/b394f1737401e7d4852db384bc0d26b3fe7fcb1b/apps/server/src/annex/geas/geasLogic.ts)). - Regenerate branding from substitutions that fail when upstream source no longer matches;
regenerated whenever sync runs (`annex/rebrand.sh`).

**Nearest in the four:** Symphony: Tasks: file, retitle and rebrief (`sym:board-core.task-record`);
T3 Code: Issues linked to threads and agent issue tools (`t3:automation-mcp.issue-thread-links`);
Orkas: Run board inside a conversation (`ork:projects-todos-automation.conversation-run-board`);
Paperclip: Deliverables and work products (`pc:cli-api.work-products`).

**How it follows its upstream.** Measured 2026-12-03 on the default branch: 63 own commits (63
excluding merges), 334 upstream commits lacking; last shared commit dated 2026-12-02; newest merge
not recorded. rebases its changes onto its upstream. Written in `annex/AGENTS.md`. Own code is both:
apps/server/src/annex, annex and web Annex components; small registration seams remain in upstream
files. Ranking of changed upstream files was not independently reproduced.

**What taking it would mean.** The designs could inform the fusion; code depends on this fork’s
TypeScript contracts and store. A Rust/PostgreSQL backend would require rewriting the integration.

**Verdict: read for ideas**: Read harness-event check matching as a trade-off and the
replay-and-rebrand method; named Familiars overlap Orkas and Paperclip. Nothing was run.

### barrycarrjr/paperclip — read for ideas

Read at `1826713fac82915ea83cede9f555eabebd2ca99c` (2026-11-02); a clone of its newest commit only
(shallow). LICENSE states MIT and retains the Paperclip upstream notice. Counts from code: 4,822
tracked files; 677,812 source lines, excluding tests/specs, fixtures, vendor/third-party paths,
dependencies, reference repositories, build/generated output, benchmarks, protobuf bindings and lock
files; unrecognized generated copies may remain. Blank lines and comments are included.

**What it is.** Memory folders require configuration. a fork of Paperclip that adds a
database-to-Markdown memory bridge, validation and assistant chat. Folder behavior requires
configuration; automatic enablement was not confirmed. PostgreSQL remains authoritative. The
security-watch job reports upstream changes without merging. No synchronization race, installer,
live multi-person or accounting-accuracy trial was run.

**What it adds that none of the four has:** - Synchronize newer edits from configured Markdown
folders into canonical database memory, then export a consistent view.
(`server/src/services/memory-folder-sync.ts`). - Exclude decision and outcome records from
stale-active-note advice while retaining them as historical evidence.
(`server/src/services/memory-folder-validator.ts`).

**Nearest in the four:** Symphony: Decision-ledger guarantees
(`sym:sym-review-docs.ledger-invariants`); T3 Code: Sandboxed Electron desktop shell
(`t3:desktop.electron-shell`); Orkas: Memory import and export
(`ork:memory-reflection.memory-import-export`); Paperclip: An agent’s files and memory folder
(`pc:workspaces-git.agent-personal-files`).

**How it follows its upstream.** Measured 2026-12-03 on the default branch: 574 own commits (546
excluding merges), 6491 upstream commits lacking; last shared commit dated 2026-04-27; newest merge
2026-10-23. not stated. Written in `doc/FORK-INSTALL-AND-SECURITY.md`.
.github/workflows/upstream-security-watch.yml reports daily; it does not merge. both: memory and
queue services, assistant UI and launcher folders; core Paperclip routes, schema and migrations are
also changed. Ranking of changed upstream files was not independently reproduced.

**What taking it would mean.** The designs could inform the fusion; code depends on this fork’s
TypeScript contracts and store. A Rust/PostgreSQL backend would require rewriting the integration.

**Verdict: read for ideas**: Read editable memory exports and record-aware validation; this older
fork does not establish that it supersedes current Paperclip. Nothing was run.

### blockcast/paperclip — read for ideas

Read at `868f1cf5` (2026-12-03) from a shallow clone of its newest commit only. Licence: MIT in root
LICENSE, retained from upstream; vendored Claude adapter provenance notes missing upstream licence
text. A count from the code: 6,036 tracked files; 993,146 source lines (excluding tests, fixtures,
vendor, .repos, build/generated paths and protobuf bindings).

**What it is.** TypeScript/Express/React with PostgreSQL/Drizzle and vendored adapters. Native
Paperclip issues, agents, access and cost remain. Kubernetes jobs, watchdogs and plugin integrations
require operational configuration; no cluster or plugin-install trial ran. Vendored provenance
explicitly distinguishes package licence metadata from upstream licence text.

**What it adds that none of the four has:**

- Partial vendored Kubernetes job identity, secret projection and recovery offer implementation
  details beyond simply having a sandbox provider
  (vendor/paperclip-adapter-claude-k8s/src/server/execute.ts).
- Partial Linear links track bidirectional status/comment synchronization; activation is unconfirmed
  (packages/plugins/paperclip-plugin-linear/src/sync.ts).

**Nearest in the four:**

- Symphony: task orchestration, recorded checks and notices.
- T3 Code: coding sessions and remote hosts.
- Orkas: specialists, connectors and memory.
- Paperclip: the base already supplies company agents, budgets, sandbox providers, wiki and chat
  channels.

**How it follows its upstream.** Measured on 2026-12-03: 6,857 own commits without merges; 5,688
upstream commits absent from ancestry; last shared commit 2026-07-17; newest merge 2026-11-01.
Statistics describe fd9883d3, not the newer source pin 868f1cf5. No complete Paperclip update method
was established; component provenance files describe other upstreams. vendor/plugin/service folders
coexist with core/schema changes. Only change-status counts were supplied, so the most-changed
upstream files by lines are unknown.

**What taking it would mean.** Read bounded adapter/plugin recovery patterns. The full fork adds
substantial schema/operator coupling; provenance facts and untested activation must travel with any
later assessment.

**Verdict: read for ideas**: Read concrete job-recovery and issue-sync contracts; broad
company/cloud capabilities are inherited and no default activation or production result was
verified. Nothing was run.

### boomaboom0818/c6-code — read for ideas

Read at `42b6ee90` (2026-12-02) from a shallow clone of its newest commit only. Licence: MIT in
LICENSE, retained from upstream. A count from the code: 34,012 tracked files; 1,423,534 source lines
(excluding .repos, tests, fixtures, declarations, lockfiles and generated files).

**What it is.** Effect/SQLite stores graph fields in existing plan artifacts. A person enables
Orchestrate for a thread; the coordinator records steps, delegates, writes verification and calls
dispatch again. The server checks dependency/attempt order and concurrency, but runs no acceptance
test and supplies no autonomous graph-advancement loop.

**What it adds that none of the four has:**

- Model ranking combines a bundled benchmark snapshot, prices, quota and local verification history,
  with written reasons (apps/server/src/orchestration/routing/modelRouting.ts).
- Graph dispatch checks dependency verification, new retry rationale and attempt bounds; downstream
  briefs carry recorded evidence (packages/shared/src/orchestrationTaskPlan.ts).

**Nearest in the four:**

- Symphony: dependency graphs, separate review and real-run evidence stamps.
- T3 Code: delegated children and durable code workflows.
- Orkas: planned splits and run boards.
- Paperclip: task blockers, admission gates and approval stages.

**How it follows its upstream.** Measured on 2026-12-03: 16 own commits without merges; 100 upstream
commits absent from ancestry; last shared commit 2026-12-02; newest merge 2026-12-02. The README
prescribes manual upstream merges, conflict resolution and rebuilding; no sync job or repair agent
is supplied. The ranker has its own folder; graph/contracts/client files and hooks also modify
upstream orchestration, MCP and UI. The benchmark dataset is a pinned snapshot, not live capability
evidence.

**What taking it would mean.** Pure ranking and graph-gate functions can be adapted to Rust;
surrounding orchestration depends on T3 Code. The benchmark dataset needs independent freshness and
methodology decisions.

**Verdict: read for ideas**: Read the explainable heuristic ranker and bounded graph bookkeeping;
self-reported verification and unmeasured savings limit the case for broader evaluation. Nothing was
run.

### breakthebeta/t3codefold — read for ideas

Read at `95230609` (2026-11-23); a clone of its newest commit only (shallow). LICENSE states MIT;
the upstream T3 Code notice is retained. Counts from code: 33,793 tracked files; 1,351,101 source
lines, excluding reference repositories, tests, fixtures, declarations, generated schemas and
libghostty-vt. Blank lines and comments are included.

**What it is.** Factory is off by default on each server: Enable Factory, choose a model and start
it separately (docs/user/factory.md). a fork of T3 Code that adds a role-based Factory, decision
cards and payload-bound action execution. Factory approval protects its dedicated executor. Its
preamble tells agents not to bypass it through other commands; universal prevention of shell-based
outward actions was not confirmed. Fleet routing needs a client connected to both servers. No
task-cost or multi-person identity model was added.

**What it adds that none of the four has:** - With Factory enabled and its Commander model selected
and started, bind outward actions to the exact approved revision and canonical payload digest;
Factory is off by default; behind a documented setting

([`breakthebeta/t3codefold/apps/server/src/factory/FactoryActions.ts`](https://github.com/breakthebeta/t3codefold/blob/9523060982c0f0cef0fc3a3c26d9e907cf6731cc/apps/server/src/factory/FactoryActions.ts)). - With Factory enabled and its Commander model selected and started, restore open decisions and
child blockers through a turn-preamble seam after compaction; Factory is off by default; behind a
documented setting
([`breakthebeta/t3codefold/apps/server/src/factory/FactorySeams.ts`](https://github.com/breakthebeta/t3codefold/blob/9523060982c0f0cef0fc3a3c26d9e907cf6731cc/apps/server/src/factory/FactorySeams.ts)).

**Nearest in the four:** Symphony: Decision card Markdown format (`sym:plugins-api.card-syntax`); T3
Code: Workflow questions and the Needs you queue (`t3:automation-mcp.workflow-questions`); Orkas:
Cards that wait for a click (`ork:conversations.staged-action-cards`); Paperclip: Agent decision
cards with options and effects (`pc:governance-decisions.agent-decisions`).

**How it follows its upstream.** Measured 2026-12-03 on the default branch: 2675 own commits (2507
excluding merges), 3122 upstream commits lacking; last shared commit dated 2026-11-22; newest merge
2026-11-23. merges its upstream. Written in
[`breakthebeta/t3codefold/docs/operations/upstream-sync.md`](https://github.com/breakthebeta/t3codefold/blob/9523060982c0f0cef0fc3a3c26d9e907cf6731cc/docs/operations/upstream-sync.md).
Preserve fork features using the documented checklist; separate ledger for fork migrations. Own code
is both: apps/server/src/factory and client-runtime fleet/herdr modules; shared contracts and
orchestration seams also change. Ranking of changed upstream files was not independently reproduced.

**What taking it would mean.** The designs could inform the fusion; code depends on this fork’s
TypeScript contracts and store. A Rust/PostgreSQL backend would require rewriting the integration.

**Verdict: read for ideas**: Read the opt-in Factory’s payload-bound execution and card structure
alongside its written fork-sync policy; other shells and tools can bypass its action boundary.
Nothing was run.

### brentkelly/t3o — read for ideas

Read at `624701c1` (2026-12-03) from a shallow clone of its newest commit only. Licence: MIT in
LICENSE, retained from upstream. A count from the code: 34,813 tracked files; 1,527,257 source lines
(excluding .repos, tests, fixtures, declarations, lockfiles and generated files).

**What it is.** TypeScript/Effect with React/Electron and a separately migrated boards.sqlite
attached to upstream SQLite. Cards carry stages, dependencies, decisions and tokens/priced usage per
card. Stage agents are ordinary upstream threads. Joined workers add remote execution; one local
human identity remains. Five automation options start off in ordinary use; inherited settings and
bounded system-created flake cards can enable them.

**What it adds that none of the four has:**

- A gateway with import-boundary tests connects board steps to upstream orchestration without a
  second harness runtime (apps/server/src/board/ThreadGatewayV2.ts).
- Configured workers combine CPU/RAM/disk profiles, fair holds and quota admission; these are not
  money budgets (apps/server/src/board/capacity/BoardWorkerCapacity.ts).
- The automation contract states consequences and recovery for each opt-in toggle; it was not
  exercised (docs/t3o/automation.md).

**Nearest in the four:**

- Symphony: staged tasks, evidence stamps, task tokens and decisions.
- T3 Code: the harness/thread engine and durable workflows.
- Orkas: todo and execution boards.
- Paperclip: issues, staged policy, task cost and remote execution placement.

**How it follows its upstream.** Measured on 2026-12-03: 482 own commits without merges; 2,108
upstream commits absent from ancestry; last shared commit 2026-11-26; newest merge 2026-11-27.
docs/t3o/seams.md prescribes release-tag merges, preserved merge ancestry, marked one-line seams and
a separate migration ledger. A hand-kept merge log records conflict resolutions; no automated
upstream job is built. Board folders are separate, but service launcher, WebSocket, client state and
GitHub API files also change. Largest-file figures cover only 47 modified files, not a complete
ranking.

**What taking it would mean.** The board assumes T3 Code’s Effect services and SQLite. Pure
placement/pricing logic and the automation contract can inform a Rust implementation; taking the
entire board would require a T3-based server integration.

**Verdict: read for ideas.** This project received 3/3 votes as a rival for one part and 0/3 as an
addition to the four together. 0 of the three judgments on the first question and 3 on the second
were marked borderline. Read the board-thread boundary, worker admission and automation contract for
a T3-based factory; they offer concrete integration references while decisions and task accounting
overlap existing systems. Nothing was run. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### camie-ace/kamicode — read for ideas

Read at `e62118a0` (2026-12-01); a clone of its newest commit only (shallow). LICENSE states MIT;
the upstream T3 Code notice is retained. Counts from code: 32,832 tracked files; 1,336,292 source
lines, excluding reference repositories, third-party/patch/eval paths, declarations, tests, fixtures
and lock files. Blank lines and comments are included.

**What it is.** a fork of T3 Code that adds a hosted membership service and importable conversation
snapshots. Sharing and the waterfall are off by default. Shared-token callers supply their own
identity headers, so role checks do not isolate token holders. Snapshot imports branch from the
receiver’s current HEAD and apply no sender patch. Project memory is wired for Claude and Codex
only.

**What it adds that none of the four has:** - Opt in to provider-waterfall continuation after usage
limits, persisting the tried-provider chain to avoid loops; behind a documented setting
([`camie-ace/kamicode/apps/server/src/orchestration-v2/ProviderWaterfall.ts`](https://github.com/camie-ace/kamicode/blob/e62118a0ee8bac71d49e0b1c6b931236f59b7da8/apps/server/src/orchestration-v2/ProviderWaterfall.ts)).

**Nearest in the four:** Symphony: Board people, groups and five powers
(`sym:desktop-identity-notices.board-people-powers`); T3 Code: Connect other devices list
(`t3:gap-connect-onboarding-tunnel-usage.connect-devices-list`); Orkas: Shared-project members are a
public-build placeholder (`ork:projects-todos-automation.shared-projects`); Paperclip: Companies as
tenants (`pc:pc-access-multiuser.company-tenancy`).

**How it follows its upstream.** Measured 2026-12-03 on the default branch: 234 own commits (173
excluding merges), 3950 upstream commits lacking; last shared commit dated 2026-11-18; newest merge
2026-11-21. merges its upstream. Written in
[`camie-ace/kamicode/docs/upstream-sync.md`](https://github.com/camie-ace/kamicode/blob/e62118a0ee8bac71d49e0b1c6b931236f59b7da8/docs/upstream-sync.md).
Manual merge commits on shared main; no rebasing pushed main; backup/bundle and resolve in a
separate worktree. Preserve migrations, auth, locks, schedules, providers and desktop identity; run
affected typechecks/regressions. both: apps/collab-server, apps/server/src/sharedProjects and
provider-waterfall code; shared orchestration, settings and contract files also change. Ranking of
changed upstream files was not independently reproduced.

**What taking it would mean.** The designs could inform the fusion; code depends on this fork’s
TypeScript contracts and store. A Rust/PostgreSQL backend would require rewriting the integration.

**Verdict: read for ideas**: Read the limited conversation-sharing schema and provider continuation;
no code-state handoff or live per-person token accounting was established. Nothing was run.

### CarsonJF/t3code — read for ideas

Read at `6e03afb9` (2026-12-03) from a clone of its newest commit only. LICENSE states MIT and
retains the upstream notice. Counts from code: 34,514 tracked files; 1,448,783 source lines,
excluding reference repositories, vendored avatars, tests/testkits, declarations, generated schemas
and lock files. Blank lines and comments are included.

**What it is.** A T3 Code fork with persistent Tots, caller-specific restrictions, objectives and an
attention inbox. Tidy-up defaults on for newly created Tots once project-backed, is configurable
off, and may be absent on legacy/default Home records (`TotService.ts:469`). Execution requires
`memoryTidy === true` and non-null `projectId` (`TotMemoryTidyJob.ts:217`). Template schedules start
paused; Look around and provider fallback are off. Project scope is advisory. Trusted local callers
default to full access. Memory is read by agent instruction.

**What it adds that none of the four has:** - Caller origin and identity select execution
restrictions; implemented with seeded defaults (`packages/contracts/src/tots.ts`). - Tidy-up is on
by default for new project-backed Tots and configurable off; legacy/default Home may lack the
switch. With `memoryTidy=true`, a tool-free draft uses memory and closed-work titles/dates; the
server preserves tombstones, backup, journal and revert. It performs no full run-log lesson
extraction
([`CarsonJF/t3code/apps/server/src/tots/TotMemoryTidyJob.ts`](https://github.com/CarsonJF/t3code/blob/6e03afb90280f2c10dc31f14b3e786994f8a2520/apps/server/src/tots/TotMemoryTidyJob.ts);
[`CarsonJF/t3code/apps/server/src/tots/totMemoryTidy.ts:120-151`](https://github.com/CarsonJF/t3code/blob/6e03afb90280f2c10dc31f14b3e786994f8a2520/apps/server/src/tots/totMemoryTidy.ts#L120-L151)).

**Nearest in the four:** Symphony: role models and personal queues. T3 Code: MCP thread control and
usage views. Orkas: named agents and reflective memory. Paperclip: persistent agents and
instruction-change proposals.

**How it follows its upstream.** Measured 2026-12-03 at default-branch head `042f69a1`: 207 own
commits, all non-merges; 96 upstream commits lacking; last shared commit dated 2026-12-02; newest
merge not recorded. That measurement head differs from source pin `6e03afb9`. `CUSTOM.md` prescribes
rebasing onto upstream nightly tags every three hours through
`.github/workflows/custom-nightly.yml`; a sole apps/server/src/provider/agentContextBudget.json
conflict takes upstream’s side and rebase continues; other unresolved conflicts abort and
open/update a failure issue. No coding-agent resolver was confirmed. Fork code is both in its own
tots/needsYou/companions folders and shared upstream orchestration, contracts and migration files. A
line-change ranking was not independently reproduced at the source pin; the initial sheet's ranking
concerns older measurement head `042f69a1` and is not substituted here.

**What taking it would mean.** `CUSTOM.md:77-100` keeps shipped fork migration ids fixed while
renumbering upstream ids by offsets. Every migration from 99 onward must be idempotent for
rewind/replay of reordered histories. This mapping needs upkeep on upstream imports; opening a
fork-migrated database with a stock server was not confirmed. Integration into Rust/PostgreSQL would
require a rewrite.

**Verdict: read for ideas**: caller restrictions, configured tidy-up records and scheduled rebases,
with migration-compatibility work still required. Nothing was run.

### charliefq/random-base3router — read for ideas

Read at `470beb1d` (2026-10-21) from a shallow clone of its newest commit only. LICENSE states MIT;
the upstream licence file is retained. A count from the code: 24,511 tracked files and 872,389
non-test source lines, excluding reference/generated paths from the line count.

**What it is.** Governance applies only to governed threads; ordinary chat is unchanged. Auto
routing is off by default. Controller credentials require manual database setup. Memory extraction
is a stub. Dollar limits refuse new starts when production prices remain unverified; recorded
usage/deadlines can also queue asynchronous turn interrupts; no hard real-time spending guarantee is
established.

**What it adds that none of the four has:**

- Task-tree brakes only tighten across revisions, reserve starts, request cancellation on persisted
  cap/deadline crossings and revoke execution grants when a contract changes. (behind a documented
  setting: `packages/contracts/src/taskContract.ts; apps/server/src/policy/TaskContract.ts`).
- An external supervisor owns a task through a monotonic fence, canonical-request idempotency and
  expected revisions. (partial:
  [`charliefq/random-base3router/apps/server/src/controller/ControllerBridge.ts`](https://github.com/charliefq/random-base3router/blob/470beb1dac2d3e7e9e2074ffc6eecf3022302c01/apps/server/src/controller/ControllerBridge.ts)).

**Nearest in the four:**

- Symphony: task orchestration, decision cards and recorded upstream imports.
- T3 Code: the inherited chat, diff, desktop, provider adapters and delegated threads.
- Orkas: named specialist agents, delegation and reflective memory.
- Paperclip: agents, task governance, decision queues and shared workspaces.

**How it follows its upstream.** Measured on 2026-12-03 against upstream main: 430 commits of its
own, 404 without merges; 11639 upstream commits lacking; last shared commit dated 2026-10-02; newest
merge 2026-10-21. docs/internals/v2-policy-integration.md fixes an execution baseline and admits
later upstream changes only for specific migration defects. No current-following routine or schedule
was found; a newest merge is not proof of an upstream sync. Its additions are both: policy,
controller, actionGate and routerEvaluation folders, with event sink and execution services edited
in place. A reproducible whole-tree line-change ranking was not established here.

**What taking it would mean.** Adopt contract and fence shapes as specifications; their runtime
depends on T3 leases, outbox and SQLite.

**Verdict: read for ideas**: Read the brake and supervisor protocol; setup gaps, pinned upstream
baseline and stub memory limit broader value. Nothing was run.

### christinoleo/t3code — read for ideas

Read at `719eef6e` (2026-12-01) from a shallow clone of its newest commit only. LICENSE states MIT;
the upstream licence file is retained. A count from the code: 34,514 tracked files and 1,401,563
non-test source lines, excluding reference/generated paths from the line count.

**What it is.** Factory is off by default per project; when enabled it composes native T3 Workflows
into build, check, review, repair and merge. Runs belong to the filing chat. One user and SQLite; no
named-agent, shared-user or task-cost layer was established.

**What it adds that none of the four has:**

- A task generation is one durable workflow run with idempotent steps, bounded repair rounds and a
  Retry-or-Drop question. (behind a documented setting:
  [`christinoleo/t3code/apps/server/src/factory/factoryRun.ts`](https://github.com/christinoleo/t3code/blob/719eef6e3564b930f84bfa7c233d7e470158087b/apps/server/src/factory/factoryRun.ts)).
- The reviewed branch is merged into the current base in a scratch worktree and checked when the
  base has moved and checkCommand is nonempty. (behind a documented setting:
  [`christinoleo/t3code/apps/server/src/factory/mergedCheck.ts`](https://github.com/christinoleo/t3code/blob/719eef6e3564b930f84bfa7c233d7e470158087b/apps/server/src/factory/mergedCheck.ts)).
- Update starts a Claude conflict-resolution thread with a fixed merge policy and moves fork logic
  behind small hooks. (behind a documented setting:
  [`christinoleo/t3code/apps/server/src/sourceUpdate/SourceUpdateService.ts`](https://github.com/christinoleo/t3code/blob/719eef6e3564b930f84bfa7c233d7e470158087b/apps/server/src/sourceUpdate/SourceUpdateService.ts)).

**Nearest in the four:**

- Symphony: task orchestration, decision cards and recorded upstream imports.
- T3 Code: the inherited chat, diff, desktop, provider adapters and delegated threads.
- Orkas: named specialist agents, delegation and reflective memory.
- Paperclip: agents, task governance, decision queues and shared workspaces.

**How it follows its upstream.** Measured on 2026-12-03 against upstream main: 183 commits of its
own, 152 without merges; 799 upstream commits lacking; last shared commit dated 2026-11-30; newest
merge 2026-11-30. SourceUpdateService.ts and scripts/self-update.sh merge upstream, never rebase,
and start an agent on conflicts. The user triggers Update; periodic fetching only refreshes status.
CLAUDE.md keeps fork schema outside numbered migrations. Its additions are both:
apps/server/src/factory and sourceUpdate, with Workflows, RPC and sidebar integration. A
reproducible ranking of the most-changed upstream files was not established here.

**What taking it would mean.** FactoryDeps makes the workflow readable as a small design; reusing it
requires T3’s DSL and TypeScript services.

**Verdict: read for ideas**: Read the durable factory composition and source-update conflict policy;
most product surfaces remain upstream T3 Code. Nothing was run.

### codeseys-labs/t3factory — read for ideas

Read at `69c8f210` (2026-11-28) from a shallow clone of its newest commit only. Licence: MIT in
LICENSE, retained from upstream. A count from the code: 33,690 tracked files; 1,359,431 source lines
(excluding .repos, tests, fixtures, declarations, lockfiles and named generated paths/files).

**What it is.** Effect/SQLite stores factory records under a prefix in the existing workflow store.
React Work views show tasks and attempts. Enabled workflows plan, build and review through upstream
agents; worker steps use full access. Default plan/merge questions remain. No new human account,
named-agent memory or task-dollar ledger is added.

**What it adds that none of the four has:**

- Seam checks cap additions per upstream file and in total, alongside generated overlays
  (factory/seams.json; scripts/factory-seams.ts).
- Enabled review workflows derive changes from open blocker/major findings; only explicit refutation
  clears them (factory/workflows/lib/ledger.ts).
- Person-only merge paths require upstream server-stamped session provenance; this is not a new
  multi-user identity model (factory/workflows/lib/records.ts).

**Nearest in the four:**

- Symphony: tasks, independent reviews, receipts and dream findings.
- T3 Code: workflow engine, agent steps and answered-question provenance.
- Orkas: todo boards, approvals and reflection.
- Paperclip: issues, human approvals and quality stages.

**How it follows its upstream.** Measured on 2026-12-03: 49 own commits without merges; 2,399
upstream commits absent from ancestry; last shared commit 2026-11-25; newest merge 2026-11-25. The
runbook prescribes daily planning and Monday/Thursday nightly merges, but the sync workflow is
manually started; CI has no timer. Agent integration asks a person before merging. Own factory/
server/client/eval folders meet upstream through capped seams and generated catalogs. The numbered
upstream migration list is unchanged.

**What taking it would mean.** The pack targets stock T3 Code workflow globals; its Work page
requires fork RPCs. Seam/overlay formats and findings schemas can be adapted separately for a Rust
backend.

**Verdict: read for ideas.** This project received 3/3 votes as a rival for one part and 0/3 as an
addition to the four together. 1 of the three judgments on the first question and 0 on the second
were marked borderline. Read the quantified seam footprint and findings/disproof ledger for
maintained integration and review; the wider task board overlaps existing systems and workflow
execution remains conditional. Nothing was run. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### collissimo/t3code — read for ideas

Read at `1ea1d57f` (2026-12-03); a clone of its newest commit only (shallow). LICENSE states MIT;
the upstream T3 Code notice is retained. Counts from code: 34,161 tracked files; 1,439,648 source
lines, excluding reference repositories, tests, fixtures, declarations, third-party/vendor/generated
paths and lock files. Blank lines and comments are included.

**What it is.** a fork of T3 Code that adds a hypothesis-and-outcome memory for instruction changes.
SIM is enabled by default in settings. Its independent-grader checks concern recorded lineage and
evidence, not proof that a rule caused an improvement. No model run, grading quality or successful
autonomous merge was measured. General named agents and several-person use are absent.

**What it adds that none of the four has:** - Keep instruction changes as predictions whose
confirmation must come from an independent recorded session lineage; runs by default

([`collissimo/t3code/apps/server/src/sim/SimContracts.ts`](https://github.com/collissimo/t3code/blob/1ea1d57fdec5b0f0609f1cefcc5f758ece5cd5fe/apps/server/src/sim/SimContracts.ts)). - Withhold a rule only in the model, harness and domain where its latest standing outcome misfired;
runs by default
([`collissimo/t3code/apps/server/src/sim/SimInstructions.ts`](https://github.com/collissimo/t3code/blob/1ea1d57fdec5b0f0609f1cefcc5f758ece5cd5fe/apps/server/src/sim/SimInstructions.ts)).

**Nearest in the four:** Symphony: Dreams: closed work read on a count
(`sym:board-core.dreams-on-a-count`); T3 Code: What T3 injects into an agent
(`t3:t3-providers.agent-injection`); Orkas: Background agent review
(`ork:memory-reflection.background-reflection`); Paperclip: Reflection Coach background review
(`pc:learning-memory-evals.reflection-coach`).

**How it follows its upstream.** Measured 2026-12-03 on the default branch: 247 own commits (117
excluding merges), 9 upstream commits lacking; last shared commit dated 2026-12-03; newest merge
2026-12-03. merges its upstream. Written in `FORK.md`. Configured nightly watcher dispatch plus
six-hour cron fallback; temporary build merges only, with no branch push; hosted activation
unconfirmed. fork/resolve-merge.sh uses ANTHROPIC_API_KEY or CLAUDE_CODE_OAUTH_TOKEN for temporary
build merge/typecheck failures. Failed build resolution needs manual source sync through
fork/sync.sh; source branch is not updated by release workflow. Per-call resolver budget, pair cache
and watchdog; source sync remains separate. both: apps/server/src/sim, SIM MCP tools and fork
scripts; adapters, settings and orchestration seams also change. Ranking of changed upstream files
was not independently reproduced.

**What taking it would mean.** The designs could inform the fusion; code depends on this fork’s
TypeScript contracts and store. A Rust/PostgreSQL backend would require rewriting the integration.

**Verdict: read for ideas**: Read independent outcome attribution and domain-specific rule
withholding; the remaining application mostly repeats the T3 Code base. Nothing was run.

### cosmtrek/t3code — read for ideas

Read at `32fbd783` (2026-12-03) from a shallow clone of its newest commit only. LICENSE states MIT;
the upstream licence file is retained. A count from the code: 33,804 tracked files and 1,391,875
non-test source lines, excluding reference/generated paths from the line count.

**What it is.** Fork services share the native T3 process but use separate state files. Bots rebuild
a bounded notebook packet at wake. The inbox can delegate messages to threads and send approved
drafts; external chat adapters are not shipped, so that path is partial until separately provided.

**What it adds that none of the four has:**

- With an external adapter configured, the bot chat connector refuses an approved send when adapter
  data shows the person wrote after the approval request; it also rejects changed draft versions.
  (partial: `apps/server/src/fork/bot/connectors/chat/connector.ts;
  apps/server/src/fork/channels/protocol.ts`).
- A bot wake rebuilds role, memory, notes and event context rather than relying entirely on a
  long-lived provider session. (behind a documented setting:
  [`cosmtrek/t3code/apps/server/src/fork/bot/packet.ts`](https://github.com/cosmtrek/t3code/blob/32fbd78396ac27602c6c77e955fef79b13325e8d/apps/server/src/fork/bot/packet.ts)).
- A seam register, seam check and range-diff policy constrain patch replay onto upstream stable
  tags. (partial: `FORK.md; scripts/inbox-seam-check.ts`).

**Nearest in the four:**

- Symphony: task orchestration, decision cards and recorded upstream imports.
- T3 Code: the inherited chat, diff, desktop, provider adapters and delegated threads.
- Orkas: named specialist agents, delegation and reflective memory.
- Paperclip: agents, task governance, decision queues and shared workspaces.

**How it follows its upstream.** Measured on 2026-12-03 against upstream main: 134 commits of its
own, 116 without merges; 2108 upstream commits lacking; last shared commit dated 2026-11-26; newest
merge 2026-12-01. FORK.md rebases the personal branch onto upstream stable tags, checks range-diff
and rule opt-outs, and retires upstreamed fixes by patch identity. Merge dates concern personal
branches; main-distance is not stable-target freshness. Its additions are both:
apps/server/src/fork/{bot,inbox,channels} and small server/client seams, with branding and theme
edits in upstream files. A reproducible whole-tree line-change ranking was not established here.

**What taking it would mean.** The protocol and stale-send rule are portable; bot execution uses
native T3 services and requires adapter implementations for real chats.

**Verdict: read for ideas**: Read the seam discipline and inbox protocol; bot and inbox services do
not add shared tenancy or task cost. Nothing was run.

### cristian0101/nebula — read for ideas

Read at `e224f6ce` (2026-10-18); a clone of its newest commit only (shallow). LICENSE states MIT and
retains the upstream T3 Code notice alongside the fork’s notice. Counts from code: 16,363 tracked
files; 584,185 source lines, excluding reference repositories, tests/specs, fixture/integration
paths, declarations and lock files. Blank lines and comments are included.

**What it is.** Automatic integration and mission completion are off by default; remediation starts
at zero rounds and routing is manual_only. a fork of T3 Code that adds path-scoped Tasks, mission
DAGs and batch integration. Single-owner fork; no cost ledger, named-agent identity or governed
memory was found. The old fork point lacks newer upstream workflows. Path validation detects
recorded git changes after work; behavior outside that delta is not established. No mission or
integration was run.

**What it adds that none of the four has:** - Compare each task’s complete git delta with declared
write, read and deny scopes; runs by default

([`cristian0101/nebula/apps/server/src/orchestration/taskOwnership.ts`](https://github.com/cristian0101/nebula/blob/e224f6ce5fb3b526b382d5289b78a95ca6dee4a7/apps/server/src/orchestration/taskOwnership.ts)). - When automatic integration is enabled, integrate task commits in dependency order in a separate
worktree before running combined gates; behind a documented setting
([`cristian0101/nebula/apps/server/src/orchestration/Layers/IntegrationReactor.ts`](https://github.com/cristian0101/nebula/blob/e224f6ce5fb3b526b382d5289b78a95ca6dee4a7/apps/server/src/orchestration/Layers/IntegrationReactor.ts)).

**Nearest in the four:** Symphony: A worktree per launched agent
(`sym:board-agents.worktree-per-task`); T3 Code: Worktree per thread
(`t3:t3-git-changes.worktree-per-thread`); Orkas: Delete confirmation and outside-path gates
(`ork:local-agents-core.delete-and-outside-path-gates`); Paperclip: Git worktree and branch per task
(`pc:workspaces-git.per-task-worktree`).

**How it follows its upstream.** Measured 2026-12-03 on the default branch: 196 own commits (141
excluding merges), 13504 upstream commits lacking; last shared commit dated 2026-08-21; newest merge
2026-10-18. merges its upstream. Written in `UPSTREAM.md`. Written procedure applies only to an
explicitly requested sync, not startup. Dedicated upstream-sync review branch; merge upstream/main,
resolve documented conflicts, validate, review and open PR. Inspect dirty work/remotes/ancestry;
preserve published main history; no push to upstream. both: apps/server/src/orchestration task,
mission and integration services, packages/shared helpers; core event contracts and projections also
change. Ranking of changed upstream files was not independently reproduced.

**What taking it would mean.** The designs could inform the fusion; code depends on this fork’s
TypeScript contracts and store. A Rust/PostgreSQL backend would require rewriting the integration.

**Verdict: read for ideas**: Read path-ownership validation and DAG integration; reconcile them with
existing Symphony gates and current T3 workflows before adopting code. Nothing was run.

### current/matter — read for ideas

Read at `d054372d` (2026-12-03) from a shallow clone of its newest commit only. Licence: MIT in
LICENSE, retained from upstream; additional asset notices are listed in
third-party-licenses.config.json. A count from the code: 35,024 tracked files; 1,722,028 source
lines (including generated schemas; excluding .repos, tests and lockfiles).

**What it is.** Effect/SQLite with JSON fork state and restyled React/Electron/mobile clients. Tasks
link threads but have no dependency graph or automatic completion. Delegation ranks subscription
pace and limits running children. The five add-ons, including vendor bots, Claude Cloud, voice and
design, start disabled; external bot bridges rely on undocumented desktop internals.

**What it adds that none of the four has:**

- Default delegation uses quota pace and a per-account queue, which is lost across restart
  (apps/server/src/matter/delegation/MatterDelegationQueue.ts).
- The half-hour nightly workflow merges upstream into its build checkout, without advancing the
  maintained branch, and files an issue on conflict (.github/workflows/matter-nightly.yml).

**Nearest in the four:**

- Symphony: task board, per-task usage and manual upstream import.
- T3 Code: delegation, fallback models, usage windows and paired clients.
- Orkas: quota visibility and named specialists.
- Paperclip: task/agent scheduling, quotas, sandbox providers and bot channels.

**How it follows its upstream.** Measured on 2026-12-03: 473 own commits without merges; 800
upstream commits absent from ancestry; last shared commit 2026-11-30; newest merge 2026-12-01.
matter/README.md and CONTEXT.md prescribe fork-owned files, build-time rebranding and low-impact
hooks. The half-hour CI merge affects release builds; branch conflict resolution remains manual,
with no repair agent. matter/, design/, bots/ and delegation folders coexist with upstream composer,
provider and settings edits.

**What taking it would mean.** The pace policy and volatile queue are small T3-specific modules; a
Rust backend would adapt their inputs and persistence. Vendor bridges add separate external
dependencies.

**Verdict: read for ideas**: Read pace-ranked delegation and the build-time upstream merge strategy;
personal tasks and attention views overlap the four, and optional cloud/bot integrations remain
unmeasured. Nothing was run.

### cxdywhb/t3code — read for ideas

Read at `100b617d` (2026-12-03); a clone of its newest commit only (shallow). LICENSE states MIT;
the upstream T3 Code notice is retained. Counts from code: 34,217 tracked files; 1,509,818 source
lines, excluding reference repositories, native code, tests, fixtures, declarations and lock files.
Blank lines and comments are included.

**What it is.** shareCodexResources is off by default; review and diagnosis pipelines require
configured connectors, rules or presets. a fork of T3 Code that adds multi-model review presets and
read-only diagnosis pipelines. Tracker integrations are team-specific. Roles are pipeline slots, not
persistent named agents. No per-review token cost, memory layer or multi-person identity was found.
Provider capability declarations and exact adapter policies determine whether diagnosis is accepted.

**What it adds that none of the four has:** - Run role-focused reviewer slots in parallel, then
preserve model attribution when synthesizing their reports; behind a documented setting: saved
preset, configured slots and manual start

([`cxdywhb/t3code/apps/server/src/prReview/PrReviewService.ts`](https://github.com/cxdywhb/t3code/blob/100b617d6bd703856650b8c421fffadb0fa0da53/apps/server/src/prReview/PrReviewService.ts)). - Require read-only capability and remove extra tool surfaces before an unattended diagnosis run;
behind a documented setting: configured diagnosis integration
([`cxdywhb/t3code/apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts`](https://github.com/cxdywhb/t3code/blob/100b617d6bd703856650b8c421fffadb0fa0da53/apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts)).

**Nearest in the four:** Symphony: Verdicts by an independent reviewer
(`sym:board-core.independent-review`); T3 Code: Agent steps in workflows
(`t3:automation-mcp.workflow-agent-steps`); Orkas: Commander dispatch to agents
(`ork:agents-commander.commander-dispatch`); Paperclip: GitHub review bot
(`pc:chat-channels.github-review-bot`).

**How it follows its upstream.** Measured 2026-12-03 on the default branch: 130 own commits (104
excluding merges), 125 upstream commits lacking; last shared commit dated 2026-12-02; newest merge
2026-12-03. Measurement head `95197757` differs from the source pin; these are separate snapshots.
not stated. No written procedure confirmed. both: apps/server/src/prReview, issueAutomation and
provider resource helpers; adapters, runtime policy and migrations also change. Ranking of changed
upstream files was not independently reproduced.

**What taking it would mean.** The designs could inform the fusion; code depends on this fork’s
TypeScript contracts and store. A Rust/PostgreSQL backend would require rewriting the integration.

**Verdict: read for ideas**: Read the reviewer-panel configuration and restricted diagnosis options;
broad claims of safe unattended execution remain unmeasured. Nothing was run.

### d3labs-dev/t3code — read for ideas

Read at `11d16763` (2026-12-03) from a shallow clone of its newest commit only. LICENSE states MIT;
the upstream licence file is retained. A count from the code: 34,095 tracked files and 1,387,292
non-test source lines, with reference/generated paths excluded from the line count.

**What it is.** Bots are long-lived T3 threads with SOUL, NOW and MEMORY files, shared skills and
supervision. Bot services are wired without a feature flag. Dreaming consolidates one bot’s memory;
it does not review closed work across the system.

**What it adds that none of the four has:**

- A bot profile and setup digest are delivered through upstream harness adapters to long-lived
  native threads, rather than a separate agent runtime. (runs by default:
  [`d3labs-dev/t3code/apps/server/src/bots/BotHarnessProfile.ts`](https://github.com/d3labs-dev/t3code/blob/11d167635e2b235e9b8032abf2103128b802037b/apps/server/src/bots/BotHarnessProfile.ts)).
- Idle consolidation uses context and pending-work gates before native compaction on supported
  Claude/Codex drivers; the fifteen-minute wait leaves Claude’s five-minute cache cold. (runs by
  default:
  [`d3labs-dev/t3code/apps/server/src/bots/BotDreaming.ts`](https://github.com/d3labs-dev/t3code/blob/11d167635e2b235e9b8032abf2103128b802037b/apps/server/src/bots/BotDreaming.ts)).
- An agent’s morning upstream-nightly merge routine and customization boundaries are documented; its
  scheduler is not shipped or verified here. (only described:
  [`d3labs-dev/t3code/docs/operations/custom-nightly.md`](https://github.com/d3labs-dev/t3code/blob/11d167635e2b235e9b8032abf2103128b802037b/docs/operations/custom-nightly.md)).

**Nearest in the four:**

- Symphony: task orchestration, decision cards and recorded upstream imports.
- T3 Code: the inherited chat, diff, desktop, provider adapters and delegated threads.
- Orkas: named specialist agents, delegation and reflective memory.
- Paperclip: agents, task governance, decision queues and shared workspaces.

**How it follows its upstream.** Measured on 2026-12-03 against upstream main: 1511 commits of its
own, 1167 without merges; 408 upstream commits lacking; last shared commit dated 2026-12-01; newest
merge 2026-12-03. custom-nightly.md describes morning checks for upstream nightlies and branch
merges with checks. It prescribes custom CSS and small component hooks. The schedule is described,
not an inspected job. Its additions are both: apps/server/src/bots and web/mobile bot folders, plus
orchestrator, scheduler, projections and contracts edited in place. A reproducible whole-tree
ranking of upstream files by changed lines is not established here.

**What taking it would mean.** The pure dream gate is small; the bot service depends on T3
orchestration and adapters and would need rewriting for Rust.

**Verdict: read for ideas**: Read the native-thread bot integration and merge discipline; no
shared-user or per-task cost layer was established. Nothing was run.

### daniloskyrim/swarmcode — evaluate in full

Read at `1d838111` (2026-12-02) from a shallow clone of its newest commit only. Licence: MIT in
LICENSE, retained from upstream. A count from the code: 34,309 tracked files; 1,479,441 source lines
(excluding .repos, tests, fixtures, declarations, lockfiles and generated files).

**What it is.** TypeScript/Effect, SQLite and JSON state inside T3 Code. Swarm workers exchange
posts; bots retain instructions, project scopes, app grants and Markdown memory. The board is a
conversation board, not a task dependency graph. Token counts per swarm member are distinct from
monetary task cost. Hatch reviews require installing its template.

**What it adds that none of the four has:**

- Optional agent repair edits a checkout with read-only GitHub permissions; a separate job checks
  ancestry and protected paths before pushing a bundle (.github/workflows/agy-sync.yml).
- Default swarm wakes coalesce messages and avoid stacking turn-time prompts
  (apps/server/src/agy/swarm/AgySwarm.ts).
- Default memory upkeep appends bounded run summaries and extracts marked durable notes without a
  model call (apps/server/src/bots/BotMemoryUpkeepService.ts).

**Nearest in the four:**

- Symphony: durable task board and delivery outbox.
- T3 Code: delegated sessions and scheduled prompts.
- Orkas: named specialists, commander groups and memory review.
- Paperclip: agents, mention wakes, approvals and reflection routines.

**How it follows its upstream.** Measured on 2026-12-03: 207 own commits without merges; 176
upstream commits absent from ancestry; last shared commit 2026-12-02; newest merge 2026-12-02.
docs/agy-fork.md prescribes upstream plus R3 merges, native-first removal of redundant features and
literal hooks.json checks. The six-hour workflow offers credential-dependent repair. The push job
does not rerun checks; the normal sync job also executes merged code with write permissions, so this
is not a demonstrated isolation guarantee. agy/, bots/ and r3/ folders sit beside edits to preview,
peer, desktop and chat files.

**What taking it would mean.** The hook manifest and bundle-validation pattern can inform any fork.
Swarm and bot modules depend on T3 Code’s server services; a Rust backend would reimplement them.

**Verdict: evaluate in full.** This project received 3/3 votes as a rival for one part and 2/3 as an
addition to the four together. 0 of the three judgments on the first question and 3 on the second
were marked borderline. Read the two-upstream repair boundaries, literal seam manifest and coalesced
wakes for maintained agent coordination; bots and approvals substantially overlap Orkas and
Paperclip. Nothing was run. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### dascapytal1559/t3code — read for ideas

Read at `05b7eda2` (2026-12-02) from a shallow clone of its newest commit only. LICENSE states MIT;
the upstream licence file is retained. A count from the code: 34,097 tracked files and 1,426,187
non-test source lines, excluding reference/generated paths from the line count.

**What it is.** An outside coordinator drives native worker threads and can answer their permission
requests through MCP. Usage origins trace agent work toward typed prompts. A rendered Markdown
editor preserves source text. No independent task entity, shared-user layer or per-task monetary
total was established.

**What it adds that none of the four has:**

- Usage records follow a checked causedBy chain toward a typed prompt, retain origin device and
  export per-model-call identities. (runs by default:
  [`dascapytal1559/t3code/apps/server/src/usage/UsageOrigins.ts`](https://github.com/dascapytal1559/t3code/blob/05b7eda2bb69af0a46853f5f3198cdafc213dcf0/apps/server/src/usage/UsageOrigins.ts)).
- Rendered Markdown edits and external disk changes preserve source text and editing history while
  supporting outline and chat citations. (runs by default:
  [`dascapytal1559/t3code/apps/web/src/components/files/liveMarkdown`](https://github.com/dascapytal1559/t3code/blob/05b7eda2bb69af0a46853f5f3198cdafc213dcf0/apps/web/src/components/files/liveMarkdown)).
- A per-feature register lists carry-forward symbols and upstream overlap, retiring duplicate fork
  copies. (partial: `fork/README.md`).

**Nearest in the four:**

- Symphony: task orchestration, decision cards and recorded upstream imports.
- T3 Code: the inherited chat, diff, desktop, provider adapters and delegated threads.
- Orkas: named specialist agents, delegation and reflective memory.
- Paperclip: agents, task governance, decision queues and shared workspaces.

**How it follows its upstream.** Measured on 2026-12-03 against upstream main: 499 commits of its
own, 458 without merges; 546 upstream commits lacking; last shared commit dated 2026-12-01; newest
merge 2026-12-02. fork/README.md records every feature’s upstream touch points and overlap,
prescribing retirement when upstream supplies it. Syncs are requested merges of upstream tags.
Release polling only announces updates; no scheduled merge agent was established. Its additions are
both: liveMarkdown and fork components, with usage, orchestration, MCP, contracts and chat files
edited in place. A reproducible whole-tree line-change ranking was not established here.

**What taking it would mean.** The editor is the most separable React component with a rewritten
host adapter; usage and crew logic depend on T3 state.

**Verdict: read for ideas**: Read attribution, editor separation and the carry-forward register; the
coordinator itself belongs to another repository. Nothing was run.

### dave8284/paperclip — read for ideas

Read at `1a35c9bc` (2026-11-09) from a shallow clone of its newest commit only. Licence: MIT in
LICENSE, retained from upstream. A count from the code: 12,532 tracked files; 1,522,116 source lines
(excluding tests, fixtures, vendor, .repos, build/generated paths and protobuf bindings).

**What it is.** TypeScript/Express/React and PostgreSQL extend native Paperclip with
portfolio/workforce tables and Friday conversation views. Setup installs an operator package, binds
the coordinator and configures accounts. Execution, tasks and budgets stay native company records.
No coherent cross-company budget is established; capability sharing is explicit and evaluated, not
universal automatic learning.

**What it adds that none of the four has:**

- Composite foreign keys bind each employee assignment to its portfolio/company/native agent;
  retirement is explicit (packages/db/src/schema/agentos_workforce.ts).
- Portfolio APIs require an operator; company routes allow delegated CEO/department-head staffing
  with refreshed responsible-owner membership/grants and locked target checks
  (server/src/routes/agentos-workforce.ts; server/src/services/agentos-workforce.ts).
- Configured capability publication requires a successful readable test of the exact skill version;
  adoption/refusal/rollback checks current company permissions/revisions; adoption/rollback
  additionally requires supported native runners (server/src/services/agentos-capabilities.ts).

**Nearest in the four:**

- Symphony: project roles and task decisions.
- T3 Code: threads and workflow questions.
- Orkas: named specialists across projects.
- Paperclip: company-local agent identities, human roles and native budgets.

**How it follows its upstream.** Measured on 2026-12-03: 91 own commits without merges; 3,211
upstream commits absent from ancestry; last shared commit 2026-10-24; newest merge not recorded. An
operating-model plan exists, but no executable complete Paperclip update method or schedule was
established. Workforce/Friday folders coexist with schema, authorization and accounting edits.
Name-status data is available, not a largest-file line ranking. Stock store/client compatibility was
not run.

**What taking it would mean.** The identity-versus-assignment schema is the portable design.
Services depend on native company memberships and accounting; taking the broad UI is a larger
integration.

**Verdict: read for ideas**: Read reusable identity with explicit company assignments and access
boundaries; scoped staffing and evaluated capability adoption are implemented, while their
authorization and learning outcomes remain unmeasured. Nothing was run.

### declancowen/elysia — read for ideas

Read at `43a0d61d` (2026-12-02) from a shallow clone of its newest commit only. LICENSE states MIT;
the upstream licence file is retained. A count from the code: 34,322 tracked files and 1,435,780
non-test source lines, excluding reference/generated paths from the line count.

**What it is.** Agents are project records with a persistent thread and native Claude memory folder,
reachable across projects by mention. Agent channels have a lead. Tasks can start agents; Pages
provide documents. It is single-user and depends on a company-specific Claude gateway.

**What it adds that none of the four has:**

- A persistent agent uses native project/thread records and the harness’s own per-agent memory
  folder. (runs by default: `apps/server/src/orchestration-v2/PersistentAgents.ts;
  packages/provider-core/src/server/runtimeInstructions.ts`).
- Reset writes an intent before deletion and resumes recovery through a scheduler while checking
  folder links. (runs by default:
  [`declancowen/elysia/apps/server/src/orchestration-v2/PersistentAgents.ts`](https://github.com/declancowen/elysia/blob/43a0d61d9a1c3501571b89ff41ffd405ecda83f2/apps/server/src/orchestration-v2/PersistentAgents.ts)).

**Nearest in the four:**

- Symphony: task orchestration, decision cards and recorded upstream imports.
- T3 Code: the inherited chat, diff, desktop, provider adapters and delegated threads.
- Orkas: named specialist agents, delegation and reflective memory.
- Paperclip: agents, task governance, decision queues and shared workspaces.

**How it follows its upstream.** Measured on 2026-12-03 against upstream main: 226 commits of its
own, 199 without merges; 581 upstream commits lacking; last shared commit dated 2026-12-01; newest
merge 2026-12-01. AGENTS.md, integration decisions and CLI compatibility history describe upstream
merges with dated superseding constraints and verification limits. No automated sync schedule was
established. Fork migration IDs intentionally diverge from upstream. Its additions are both: tasks,
pages, Elysia provider and agent modules, with chat, runtime policy, contracts and migrations edited
in place. A reproducible whole-tree line-change ranking was not established here.

**What taking it would mean.** Study the persistent-thread and durable-reset design; the
implementation depends on T3/Effect and the company CLI.

**Verdict: read for ideas**: Read native-thread agent integration and reset recovery; provider
restrictions and database divergence limit it as a fusion base. Nothing was run.

### DIGIMONDO-GmbH/t3code — read for ideas

Read at `fc82c569` (2026-11-29) from a shallow clone of its newest commit only. LICENSE states MIT;
the upstream licence file is retained. A count from the code: 33,922 tracked files and 1,410,273
non-test source lines, excluding reference/generated paths from the line count.

**What it is.** Pipelines are saved definitions whose steps use native T3 threads, models and
runtime modes. Explicit handoff advances a step; revision feedback can rerun later steps.
Agent-authored permissions are capped. No new shared-user, named-agent memory or cost layer was
established.

**What it adds that none of the four has:**

- Automatic step progression requires handoff_pipeline_step; the person can explicitly accept a
  waiting step without it. Background work blocks handoff; output references must point backwards.
  (runs by default: `apps/server/src/pipelines/pipelineRunner.ts;
  packages/contracts/src/pipeline.ts`).
- Recorded revisions to an earlier step invalidate later outputs and drive re-execution under a
  coordinator. (runs by default:
  [`DIGIMONDO-GmbH/t3code/apps/server/src/pipelines/pipelineRunner.ts`](https://github.com/DIGIMONDO-GmbH/t3code/blob/fc82c569c3fcee8c6615e285a5c056590d2610d8/apps/server/src/pipelines/pipelineRunner.ts)).
- Host admission is off by default. Once enabled, it reserves capacity and releases waiting parents’
  slots; manual-start and transfer bypasses remain documented. (behind a documented setting:
  [`DIGIMONDO-GmbH/t3code/apps/server/src/orchestration-v2/HostAdmission.ts`](https://github.com/DIGIMONDO-GmbH/t3code/blob/fc82c569c3fcee8c6615e285a5c056590d2610d8/apps/server/src/orchestration-v2/HostAdmission.ts)).

**Nearest in the four:**

- Symphony: task orchestration, decision cards and recorded upstream imports.
- T3 Code: the inherited chat, diff, desktop, provider adapters and delegated threads.
- Orkas: named specialist agents, delegation and reflective memory.
- Paperclip: agents, task governance, decision queues and shared workspaces.

**How it follows its upstream.** Measured on 2026-12-03 against upstream main: 119 commits of its
own, 119 without merges; 1123 upstream commits lacking; last shared commit dated 2026-11-29; newest
merge not recorded. PipelineSchema keeps fork tables outside the upstream migration ladder. A
uniform commit date and no merge commits do not establish rebasing, and no written sync method or
scheduled intake was confirmed. Its additions are both: pipelines, PipelineSchema and host-admission
modules, with MCP, sidebar, mobile and issue services edited in place. A reproducible whole-tree
line-change ranking was not established here.

**What taking it would mean.** The pipeline contract and state transitions can inform Rust; direct
reuse requires T3’s launch, projection and Effect services.

**Verdict: read for ideas.** This project received 0/3 votes as a rival for one part and 0/3 as an
addition to the four together. 0 of the three judgments on the first question and 0 on the second
were marked borderline. Read pipeline format, handoff/revision rules and admission; the
implementation remains tied to T3 orchestration. Nothing was run. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### drenkas/sigma-t3 — read for ideas

Read at `1a23a5f3` (2026-12-02) from a shallow clone of its newest commit only. LICENSE states MIT;
the upstream licence file is retained. A count from the code: 33,893 tracked files and 1,396,942
non-test source lines, excluding reference/generated paths from the line count.

**What it is.** Saved roles hold several model targets; prompt instructions request fanout, with the
saved team empty by default. /orca supplies instructions for isolated writers, an integrator and
fresh reviewers. These are prompt rules, not enforced orchestration. The repository does not
establish real multi-child operation; it adds no board, decisions, shared users, cost or memory.

**What it adds that none of the four has:**

- A role record carries additional model targets; the coordinator prompt asks them to compare
  agreement and disagreement. (partial: `packages/contracts/src/settings.ts;
  apps/server/src/orchestration-v2/TeamRoles.ts`).
- A sync helper pins one upstream commit per run and records lock references and a journal, with
  separate fork migrations. (implemented manual helper: `scripts/sigma-upstream-sync.mjs`).

**Nearest in the four:**

- Symphony: task orchestration, decision cards and recorded upstream imports.
- T3 Code: the inherited chat, diff, desktop, provider adapters and delegated threads.
- Orkas: named specialist agents, delegation and reflective memory.
- Paperclip: agents, task governance, decision queues and shared workspaces.

**How it follows its upstream.** Measured on 2026-12-03 against upstream main: 210 commits of its
own, 104 without merges; 610 upstream commits lacking; last shared commit dated 2026-12-01; newest
merge 2026-12-02. sigma-upstream-sync.md prescribes merge-only runs pinned to one target.
sigma-upstream-sync.mjs uses common-dir lock refs and a journal; conflict-free work can push, while
choices use a PR. Daily cadence is described; live scheduling was not observed. Its additions are
both: TeamRoles, SigmaMigrations and graph modules, with settings, branding and upstream integration
edited in place. A reproducible whole-tree line-change ranking was not established here.

**What taking it would mean.** Use the saved-role schema and pinned-run journal as designs; no
server enforcement can be assumed from coordinator instructions.

**Verdict: read for ideas**: Read the role schema and sync journal; prompt-based coordination does
not establish an enforced shared factory. Nothing was run.

### drKreshel/t3code — read for ideas

Read at `871ef8c7` (2026-12-01) from a shallow clone of its newest commit only. LICENSE states MIT;
the upstream licence file is retained. A count from the code: 34,024 tracked files and 1,435,592
non-test source lines, excluding reference/generated paths from the line count.

**What it is.** Boards, tickets and pending items sit beside upstream storage. A pending answer
becomes a user turn in the owning chat; the agent records the outcome. Blocking chats and
nonblocking items appear together. Requires links are not enforced and columns never start agents.
One user; no new named-agent, memory or task-cost layer was established.

**What it adds that none of the four has:**

- Pending items deduplicate by subject and normalized title, return candidates on ambiguity and
  reopen by ID. (runs by default: `apps/server/src/fork/mcp/pendingTools.ts;
  apps/server/src/fork/pending/pendingLogic.ts`).
- Answers queue a fixed-prefix user turn in the owning chat and retain the subsequent recorded
  outcome. (runs by default:
  [`drKreshel/t3code/apps/server/src/fork/pending/PendingItemsService.ts`](https://github.com/drKreshel/t3code/blob/871ef8c7e7de17dcf736c21cb74e0ee890b44d3c/apps/server/src/fork/pending/PendingItemsService.ts)).
- A feature/touch-point register guides an update agent to retire overlapping fork behavior into
  upstream. (partial: `FORK.md; .agents/skills/update-editor/SKILL.md`).

**Nearest in the four:**

- Symphony: task orchestration, decision cards and recorded upstream imports.
- T3 Code: the inherited chat, diff, desktop, provider adapters and delegated threads.
- Orkas: named specialist agents, delegation and reflective memory.
- Paperclip: agents, task governance, decision queues and shared workspaces.

**How it follows its upstream.** Measured on 2026-12-03 against upstream main: 355 commits of its
own, 197 without merges; 615 upstream commits lacking; last shared commit dated 2026-12-01; newest
merge 2026-12-01. FORK.md inventories features, upstream touch points and data. update-editor merges
upstream, compares overlap and prefers upstream’s equivalent with data migration. No scheduled sync
was established; separate fork storage avoids upstream migration slots. Its additions are both:
apps/server/src/fork, provider fork files and board/pending components, with thin upstream hooks. A
reproducible whole-tree line-change ranking was not established here.

**What taking it would mean.** Port the pending-item identity and answer-delivery policy; storage
and runtime services depend on T3/Effect.

**Verdict: read for ideas.** This project received 0/3 votes as a rival for one part and 0/3 as an
addition to the four together. 3 of the three judgments on the first question and 0 on the second
were marked borderline. Read pending-item identity and retirement discipline; the board’s core
capabilities are already covered by Symphony and Paperclip. Nothing was run. See [the case for a
full evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the
reasons and the trial that would test them.

### dyurinov/t3code — read for ideas

Read at `5b0b4b53` (2026-12-03) from a shallow clone of its newest commit only. Licence: MIT in
LICENSE, retained from upstream. A count from the code: 34,157 tracked files; 1,459,435 source lines
(excluding .repos, tests, fixtures, declarations, lockfiles and generated files).

**What it is.** An Effect/SQLite fork driving Coder and company-specific creation and credential
tools. Remote boxes each run a T3 server. A separate configured Node gateway admits people to their
own machines, not shared team state. No task model or task dollars are added; spares default to
zero.

**What it adds that none of the four has:**

- Compute estimates combine machine activity spans with list-price tables and hardware fallbacks
  (apps/server/src/devbox/devboxScripts.ts).
- A bounded deadline-extension policy uses recent run activity; rescue attempts threads and
  attachments only; forced deletion can lose uncopied records as well as unpushed code
  (apps/server/src/devbox/DevboxService.ts; apps/web/src/components/devbox/DevboxMenuItems.tsx).

**Nearest in the four:**

- Symphony: local task worktrees and token-based cost estimates.
- T3 Code: SSH environments and handoff that can also transfer code.
- Orkas: local harness sessions; nothing near the machine lifecycle.
- Paperclip: sandbox leases, warm reuse, workspace/code sync and idle sleep.

**How it follows its upstream.** Measured on 2026-12-03: 94 own commits without merges; 0 upstream
commits absent from ancestry; last shared commit 2026-12-03; newest merge 2026-12-03. History shows
upstream merges, but no written sync procedure, scheduled job or agent repair policy was found. Its
own devbox/ and gateway folders are wired through upstream composer, connection, settings and RPC
files. Shared-history counts describe ancestry rather than tested compatibility.

**What taking it would mean.** The estimate and lifecycle policies can be reimplemented.
Provisioning depends on company-specific CLI and credential services, while thread migration depends
on T3 orchestration.

**Verdict: read for ideas**: Read the uptime estimate and capped deadline-extension policy for cloud
machines; broader sandbox lifecycle overlaps Paperclip and the rescue does not preserve unpushed
code. Nothing was run.

### e-kotov/t3code — read for ideas

Read at `52e65fae` (2026-12-03); a clone of its newest commit only (shallow). LICENSE states MIT;
the upstream T3 Code notice is retained. Counts from code: 34,731 tracked files; 1,436,491 source
lines, excluding tests/testkits, fixtures, evals, third-party/vendor paths, generated files and lock
files. Blank lines and comments are included.

**What it is.** GitHub sync jobs are repository-gated and require model and sync secrets; copying
the files alone does not enable the job. a fork of T3 Code that adds fork-footprint budgets, feature
manifests and an upstream merge resolver. Claude-specific tool restrictions and dollar caps do not
apply to Pi’s unrestricted shell. The review step may be skipped. Resolver jobs run repository code
with model credentials available; only push credentials are separated. Merge-history counts were not
reproduced from the shallow clone. The resolver documentation says Contributor mode permits training
on submitted prompts, code, files, context and responses; it recommends standard Muse Spark when
that use is unacceptable.

**What it adds that none of the four has:** - Budget changed lines per upstream-owned file and
detect both growth and a vanished fork mount; behind a documented setting
(`scripts/fork-footprint-budget.py`). - Map fork features to their tests and flag test or guard
changes during an import; behind a documented setting (`scripts/fork-feature-guard.py`). - Keep
tripwires for assumptions a clean upstream merge could silently change; behind a documented setting
([`e-kotov/t3code/apps/server/src/auth/forkSessionRenewal.tripwire.test.ts`](https://github.com/e-kotov/t3code/blob/52e65faecf8b626a01d02ec7d262315059b0ddf4/apps/server/src/auth/forkSessionRenewal.tripwire.test.ts)).

**Nearest in the four:** Symphony: Verdicts by an independent reviewer
(`sym:board-core.independent-review`); T3 Code: Affected-job CI pipeline with final gate
(`t3:t3-dev-infra.ci-pipeline`); Orkas: Background agent review
(`ork:memory-reflection.background-reflection`); Paperclip: GitHub review bot
(`pc:chat-channels.github-review-bot`).

**How it follows its upstream.** Measured 2026-12-03 on the default branch: 1345 own commits (1007
excluding merges), 24 upstream commits lacking; last shared commit dated 2026-12-02; newest merge
2026-12-03. merges its upstream. Written in
[`e-kotov/t3code/docs/operations/upstream-sync.md`](https://github.com/e-kotov/t3code/blob/52e65faecf8b626a01d02ec7d262315059b0ddf4/docs/operations/upstream-sync.md).
.github/workflows/upstream-sync.yml daily; resolver in claude-sync.yml. both: scripts/fork-*
manifests and guards, fork-owned tests; upstream source mounts are budgeted per file. Ranking of
changed upstream files was not independently reproduced.

**What taking it would mean.** The designs could inform the fusion; code depends on this fork’s
TypeScript contracts and store. A Rust/PostgreSQL backend would require rewriting the integration.

**Verdict: read for ideas**: Read the preservation guards for the existing import workflow; copying
the resolver requires separate decisions about execution authority and credentials. Nothing was run.

### ekenozlu/t3code-local — read for ideas

Read at `3decba8f` (2026-11-23) from a shallow clone of its newest commit only. LICENSE states MIT;
the upstream licence file is retained. Recorded count from code: 32,164 tracked files and 3,426,585
non-test source lines, including reference repositories. Test, declaration and generated-file
exclusions differ from other forks.

**What it is.** Saved agent profiles live in settings and are applied to native delegation. The
Operation Center reads job histories and proposes profile changes. Its approval requirement is
prompt-only; the apply tool checks calling-thread identity, not a persisted human approval. Reviews
are unscheduled until configured. Center threads run with full access; profile modes supply no
independent tool or file lists.

**What it adds that none of the four has:**

- User-role job messages without senderThreadId count as an intervention proxy, selecting review
  targets alongside failures and duration above twice the agent median. (behind a documented
  setting: `apps/server/src/commandCenter/OperationsService.ts;
  apps/web/src/components/operations/operationsDashboard.logic.ts`).
- Saved agent descriptions and instructions feed native delegation across local projects. (behind a
  documented setting:
  [`ekenozlu/t3code-local/apps/server/src/mcp/delegatedTaskModes.ts`](https://github.com/ekenozlu/t3code-local/blob/3decba8f5a5f5d61ea8be2b51b59884ef18e32a3/apps/server/src/mcp/delegatedTaskModes.ts)).

**Nearest in the four:**

- Symphony: task orchestration, decision cards and recorded upstream imports.
- T3 Code: the inherited chat, diff, desktop, provider adapters and delegated threads.
- Orkas: named specialist agents, delegation and reflective memory.
- Paperclip: agents, task governance, decision queues and shared workspaces.

**How it follows its upstream.** Measured on 2026-12-03 against upstream main: 20 commits of its
own, 16 without merges; 5194 upstream commits lacking; last shared commit dated 2026-11-13; newest
merge 2026-11-23. The mac-release agent guide merges upstream only when asked and aborts on
conflicts, reporting paths. fork-auto-tag only tags; it does not synchronize. No upstream import
since the base was established by the available measurement. Its additions are both: commandCenter,
operations and settings modules, with delegation, peer launching, RPC and sidebar integration in
upstream files. A reproducible whole-tree line-change ranking was not established here.

**What taking it would mean.** The pure attention classifier and metric schema are small; profile
application remains coupled to T3 delegation.

**Verdict: read for ideas**: Read the intervention signal and review-target rule; weak approval
enforcement and no memory/cost/shared-user layer limit broader value. Nothing was run.

### esveo/t3code — read for ideas

Read at `4a01d68f` (2026-12-02) from a shallow clone of its newest commit only. Licence: MIT in
LICENSE, retained from upstream. A count from the code: 34,278 tracked files; 1,434,959 source lines
(excluding .repos, tests, fixtures, declarations, lockfiles and generated files).

**What it is.** Effect/SQLite with fork tables created outside numbered upstream migrations.
Ordinary threads can adopt children and receive durable results. Per-thread usage excludes child
totals. Decision tools and Inbox are disabled initially; enabling them changes live MCP tool
discovery. No persistent named-agent or several-human model is added.

**What it adds that none of the four has:**

- Configured sync runs fixed pre-merge checks, hands repair a bounded budget and leaves unresolved
  work as drafts (.github/scripts/fork-upstream-sync.sh).
- Enabled decision records preserve recommendation/context, answer routing and batched reply drafts
  (packages/contracts/src/threadDecisions.ts).

**Nearest in the four:**

- Symphony: decision cards, per-person queues and reviewed import tasks.
- T3 Code: delegation, workflow questions and harness usage.
- Orkas: handoffs and structured agent questions.
- Paperclip: decision/approval queues and issue-tree cost.

**How it follows its upstream.** Measured on 2026-12-03: 1,438 own commits without merges; 1,101
upstream commits absent from ancestry; last shared commit 2026-11-30; newest merge 2026-12-02.
FORK.md prescribes merges, owned feature folders and marked mount points. The weekly workflow pins
guard code to the pre-merge fork commit, allows bounded repair rounds and continues red drafts. The
lost-line audit allows a threshold, so passing does not prove every behaviour survives. Own folders
coexist with upstream UI, scheduler and WebSocket edits.

**What taking it would mean.** The decision schema and pinned-check boundary can be adapted.
Coordinator and usage code depends on T3 Effect services; a Rust backend would reimplement the
storage and delivery paths.

**Verdict: read for ideas.** This project received 3/3 votes as a rival for one part and 0/3 as an
addition to the four together. 0 of the three judgments on the first question and 0 on the second
were marked borderline. Read pinned integration checks and the optional coordinator decision format;
broader sessions and usage are upstream features, and the audit does not establish complete
preservation. Nothing was run. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### failedindustry/failedharness — read for ideas

Read at `a3be9406` (2026-12-01) from a shallow clone of its newest commit only. Licence: MIT in
LICENSE, retained from upstream. A count from the code: 33,809 tracked files; 1,382,809 source lines
(excluding .repos, tests, fixtures, declarations, lockfiles and generated files).

**What it is.** Effect/SQLite extends upstream chat with project/top coordinator prompts and review
services. Coordinators are opened explicitly, not persistent editable personas. Packet/media views
need produced evidence; no producer ships. Phone is disabled initially and requires configured
external services. No task board, shared human identity or task-cost ledger is added.

**What it adds that none of the four has:**

- Queue logic distinguishes whose move it is from freshness, verdict and comment state
  (packages/shared/src/reviewQueue.ts).
- Packet schemas anchor claims and media to base/head; comments route in a batch and receive
  per-comment replies (packages/contracts/src/reviewPacket.ts).
- Configured escalation maps urgency to app/text/call with caps; reply codes are memory-only
  (apps/server/src/voiceCall/VoiceCalls.ts).

**Nearest in the four:**

- Symphony: personal decision queues, screenshots and review stamps.
- T3 Code: PR lists and batched inline comments.
- Orkas: home pickup and completion notices.
- Paperclip: attention feed, document-bound review and voice/task channels.

**How it follows its upstream.** Measured on 2026-12-03: 20 own commits without merges; 1,795
upstream commits absent from ancestry; last shared commit 2026-11-27; newest merge not recorded. No
upstream method or scheduled integration is established. Review/harness/voice folders coexist with
upstream PR, WebSocket and RPC edits. Fork migration ids 120–123 collide with later upstream
registrations; merging requires an explicit store upgrade design. No stock-client or migration trial
ran.

**What taking it would mean.** Queue logic, packet schemas and anchor formats are small references.
Services depend on T3 projections, ownership and optional telephony; a Rust backend would
reimplement them.

**Verdict: read for ideas**: Read review standing and per-claim evidence/comment formats; the wider
system depends on unshipped producers and configured services rather than adding team or task
accounting. Nothing was run.

### filipgutica/t3code — read for ideas

Read at `596b47e6` (2026-11-25) from a shallow clone of its newest commit only. LICENSE states MIT;
the upstream licence file is retained. A count from the code: 33,249 tracked files and 1,294,654
non-test source lines, excluding reference/generated paths from the line count.

**What it is.** Workbench has a separate package and migration ledger but references native T3
projects and threads. Tickets and brief review are relatively thin; planning supports Codex and
Claude. No dependencies, assignees, shared people, memory or per-task cost layer was established.

**What it adds that none of the four has:**

- An import allowlist and CI ownership map fail on new boundary crossings or unmapped fork files,
  paired with a retirement catalog for upstream edits. (runs by default:
  `scripts/workbench-isolation.ts; scripts/workbench-ci-scope.json`).
- Native threads receive only ticket context changed since the last observed turn, reconciled with
  compaction and rollback. (runs by default:
  [`filipgutica/t3code/apps/server/src/workbench/TicketContextService.ts`](https://github.com/filipgutica/t3code/blob/596b47e6c2310c5b3e2b1962513244778abb76a6/apps/server/src/workbench/TicketContextService.ts)).
- Edits to an existing nonempty brief retain a review base and support Accept or Undo. (runs by
  default: `packages/workbench/src/documentReview.ts`).

**Nearest in the four:**

- Symphony: task orchestration, decision cards and recorded upstream imports.
- T3 Code: the inherited chat, diff, desktop, provider adapters and delegated threads.
- Orkas: named specialist agents, delegation and reflective memory.
- Paperclip: agents, task governance, decision queues and shared workspaces.

**How it follows its upstream.** Measured on 2026-12-03 against upstream main: 984 commits of its
own, 694 without merges; 3775 upstream commits lacking; last shared commit dated 2026-11-19; newest
merge 2026-11-25. workbench-upstream-sync.yml schedules hourly checks of published tags, while
workbench-upstream-sync.ts prepares gated merges. Isolation checks and a catalog of upstream edits
guard the fork; source defines the job, not proof of hosted execution. Its additions are both:
packages/workbench and apps/server/src/workbench, with RPC and web/desktop integration. A
reproducible whole-tree line-change ranking was not established here.

**What taking it would mean.** Use the separate package/store boundary and context-delta design;
services depend on T3 IDs and its TypeScript runtime.

**Verdict: read for ideas**: Read the isolation checks and native-thread context bridge; the thin
board does not justify repeating T3’s full evaluation. Nothing was run.

### hrygo/delegra — read for ideas

Read at `9ad3baac` (2026-12-03) from a shallow clone of its newest commit only. LICENSE states MIT;
the upstream licence notice is retained. A count from the code: 17,597 tracked files and 1,856,452
non-test source lines, excluding reference/generated paths from the line count.

**What it is.** The TypeScript/React/PostgreSQL Paperclip base gains private expert tasks, dispatch
intents and Kubernetes runtime material. ACLs scope associated runs, artifacts and cost records.
Gateway authorization resolves credentials after checks. This is code and deployment configuration,
not a live cluster or isolation result.

**What it adds that none of the four has:**

- A patch registry is checked against stable-base ancestry, carried commits and patch identities;
  absent mirror/PR objects can produce warnings rather than failures. (runs by default:
  `scripts/check-delegra-branch-policy.mjs; .delegra/patches.json`).
- Employee-private task filtering also covers runs, artifacts and cost records before aggregation,
  with explicit audit access. (behind a documented setting:
  `server/src/services/employee-expert-acl.ts`).

**Nearest in the four:**

- Symphony: workflow fences, task ownership and recorded upstream imports.
- T3 Code: harness drivers and native thread sessions.
- Orkas: named agents and memory write-authority boundaries.
- Paperclip: the inherited company board, adapters, approvals, budgets and sandbox providers.

**How it follows its upstream.** Measured on 2026-12-03 against upstream main: 475 commits of its
own, 357 without merges; 493 upstream commits lacking; last shared commit dated 2026-11-19; newest
merge 2026-12-03. doc/DELEGRA-BRANCH-WORKFLOW.md keeps an exact upstream master mirror and merges
accepted stable tags into deploy, never rebasing deploy or directly merging upstream master.
patches.json registers carried patches and retirement information. Main ancestry lag does not
measure stable-target freshness. Branch-policy CI checks ancestry and patch IDs when refs exist.
Missing mirror/PR objects warn; full upstream adoption or an autonomous merge scheduler was not
established. Its additions are both: employee-expert services, .delegra policy and deploy/k8s, with
core routes, auth and migration 0501 integration. A reproducible ranking of the most-changed
upstream files was not established here.

**What taking it would mean.** Adapt the patch schema/checker to the chosen upstream; expert runtime
brings Paperclip native-execution and cluster authorization dependencies.

**Verdict: read for ideas.** This project received 3/3 votes as a rival for one part and 0/3 as an
addition to the four together. 1 of the three judgments on the first question and 0 on the second
were marked borderline. Read executable fork accounting and private-record boundaries; broader
factory coverage is inherited from Paperclip. Nothing was run. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### imetn/t4code — read for ideas

Read at `8879dc53` (2026-12-03) from a shallow clone of its newest commit only. Licence: MIT in
LICENSE, retained from upstream. Counts from code: 34,082 tracked files, including 24,482 vendored
references; 1,430,429 source lines outside references, vendor, tests, testkits, scenarios, fixtures,
declarations, generated schemas and translations. Blank lines and comments are included.

**What it is.** TypeScript/Effect, SQLite, React, Electron and mobile clients. The board displays
thread states; project todos have no assignee or dependency graph. Default dispatch and CI watches
wake agents. These extend upstream sessions rather than create a separate agent runtime.

**What it adds that none of the four has:**

- Manually invoked lock checks parse protected paths and invariants; an audit classifies upstream
  patches before porting (T4_CUSTOMIZATIONS.md; scripts/check-t4-upstream-audit.ts).
- Default thread dispatch persists rounds and wakes with idempotency, a cycle check and depth limits
  (apps/server/src/t4/threadTasks/ThreadTaskService.ts).

**Nearest in the four:**

- Symphony: stored tasks and durable delivery.
- T3 Code: thread states, delegation, watched PRs and harnesses.
- Orkas: a fuller todo record and commander handoffs.
- Paperclip: issues, assignee wakeups and approval inbox.

**How it follows its upstream.** Measured on 2026-12-03: 317 own commits without merges; 2,483
upstream commits absent from ancestry; last shared commit 2026-11-25; newest merge 2026-12-02.
T4_CUSTOMIZATIONS.md and .t4-upstream-sync.json prescribe agent-assisted patch ports, protected
paths and approval before replacing locked behaviour; no schedule is stated. The sync record names a
newer ported baseline, so ancestry counts overstate unported work. Fork modules occupy t4/ and
board/ folders but UI changes also alter upstream files. A whole-tree changed-file ranking is
unconfirmed; the recorded ae203ef62e comparison mixes fork edits with unported upstream work. A
separate t4.sqlite avoids many collisions, yet migration 119 in the main database differs from
upstream; compatibility was not run.

**What taking it would mean.** The manifest and git audit are portable formats; dispatch depends on
T3 Code’s Effect services. A Rust backend would reimplement it.

**Verdict: read for ideas**: Read the protected-path audit and bounded dispatch for maintaining a
fork and coordinating sessions; the board and todos overlap capabilities already in the four.
Nothing was run.

### imlukef/cue — read for ideas

Read at `40336d9e` (2026-12-03) from a shallow clone of its newest commit only. LICENSE states MIT;
the upstream licence file is retained. A count from the code: 34,636 tracked files and 1,494,165
non-test source lines, excluding reference/generated paths from the line count.

**What it is.** A single T3-derived server and database host separate feature packages, with web and
Electron clients and a separate relay. Bots have memory rules, workers and automations. The layer is
single-user; shared tenancy and per-task cost were not established.

**What it adds that none of the four has:**

- Shipped instruction changes are permanent before/after records; each installation tracks whether
  to apply or retain edits and automatic application avoids user-modified text. (runs by default:
  `packages/tasks-contracts/src/v1/instructionUpdates.ts`).
- Product flags hide upstream features, named surfaces replace UI, and feature migrations use
  separate ledgers. (partial: `docs/operations/upstream-sync.md;
  apps/server/src/product/FeatureMigrations.ts`).
- Merge-and-deploy uses a temporary worktree, explicit deploy command and per-project serialization
  before pushing. (behind a documented setting:
  `packages/tasks-server/src/releases/ReleaseService.ts`).

**Nearest in the four:**

- Symphony: task orchestration, decision cards and recorded upstream imports.
- T3 Code: the inherited chat, diff, desktop, provider adapters and delegated threads.
- Orkas: named specialist agents, delegation and reflective memory.
- Paperclip: agents, task governance, decision queues and shared workspaces.

**How it follows its upstream.** Measured on 2026-12-03 against upstream main: 42 commits of its
own, 35 without merges; 2108 upstream commits lacking; last shared commit dated 2026-11-26; newest
merge 2026-12-03. docs/operations/upstream-sync.md prescribes merges every three to four days and
after releases, a conflict table, branding regeneration and hook checks. This is a written cadence,
not a scheduled job. Its additions are both: packages/tasks-* and product feature modules, with
named hooks in upstream server and client. A reproducible ranking of the most-changed upstream files
was not established here.

**What taking it would mean.** Instruction-update schema can inform a Rust implementation;
deployment and bot services rely on T3/Effect.

**Verdict: read for ideas.** This project received 0/3 votes as a rival for one part and 0/3 as an
addition to the four together. 3 of the three judgments on the first question and 0 on the second
were marked borderline. Read instruction-update provenance and the product seams; most runtime
capabilities have deeper counterparts in the four. Nothing was run. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### incognitojam/styal — read for ideas

Read at `4d8bd8b3` (2026-12-03) from a shallow clone of its newest commit only. LICENSE states MIT;
the upstream licence file is retained. A count from the code: 33,086 tracked files and 1,237,865
non-test source lines, excluding reference/generated paths from the line count.

**What it is.** Node/Effect and SQLite with web, Electron, mobile and a separate hosted relay.
Coordinators and report questions are Labs features off by default. Turn/thread usage is enabled. No
board, named persistent agents or per-task cost was established.

**What it adds that none of the four has:**

- A capability ledger records invariants, paths, keep/yield conflict policy and retirement
  conditions; an ordered cherry-pick intake tracks exceptions and adaptations. (partial:
  `.github/fork-features.yml; scripts/upstream/intake-run.ts`).
- Fork migrations use a separate append-only history after verbatim upstream migrations. (runs by
  default:
  [`incognitojam/styal/apps/server/src/persistence/ForkMigrations.ts`](https://github.com/incognitojam/styal/blob/4d8bd8b30701ded54e25ff2a08c10c1b09ee7e49/apps/server/src/persistence/ForkMigrations.ts)).
- Topic-versioned reports close only against the exact version answered, a dismissal or a
  replacement. (behind a documented setting: `packages/client-runtime/src/coordinatorReports.ts`).

**Nearest in the four:**

- Symphony: task orchestration, decision cards and recorded upstream imports.
- T3 Code: the inherited chat, diff, desktop, provider adapters and delegated threads.
- Orkas: named specialist agents, delegation and reflective memory.
- Paperclip: agents, task governance, decision queues and shared workspaces.

**How it follows its upstream.** Measured on 2026-12-03 against upstream main: 9703 commits of its
own, 9703 without merges; 13388 upstream commits lacking; last shared commit dated 2026-08-28;
newest merge not recorded. docs/operations/upstream-tracking.md prescribes ordered cherry-picks,
adaptation trailers, validation and baseline promotion. Keep/yield tiers decide conflicts. Intake is
explicitly closed until the maintainer reopens it; lag reporting is disabled. Cherry-picks make
shared-commit distance overstate missing adopted work. Its additions are both: product report
modules and fork migration files, with ChatView, Sidebar and orchestration files edited in place. A
reproducible ranking of the most-changed upstream files was not established here.

**What taking it would mean.** Use the ledger schema and intake policy as a design. Product services
remain tied to T3’s TypeScript/Effect runtime.

**Verdict: read for ideas**: Read the capability ledger, migration separation and report-version
format; a full product trial would largely repeat T3 Code. Nothing was run.

### jacksondr5/j5code — read for ideas

Read at `bbfc3dae` (2026-12-03) from a shallow clone of its newest commit only. LICENSE states MIT;
the upstream licence file is retained. A count from the code: 34,056 tracked files and 1,390,083
non-test source lines, excluding reference/generated paths from the line count.

**What it is.** The Exchange records asks and owed replies, while Inbox aggregates human work across
servers. Personas select harness/model fallbacks. People and scope levels require J5 Connect setup.
Crew and Fleet are implemented, but runtime use and end-to-end upstream-client interoperability were
not tested.

**What it adds that none of the four has:**

- An exchange records an owed reply and a silence detector notifies the sender when that reply fails
  to arrive. (runs by default: `apps/server/src/j5/a2a/SendService.ts;
  apps/server/src/j5/a2a/SilenceDetector.ts`).
- A personal inbox unifies asks and routed actions across servers; asks to everyone close on the
  first answer. (runs by default:
  [`jacksondr5/j5code/apps/server/src/j5/a2a/HumanInboxService.ts`](https://github.com/jacksondr5/j5code/blob/bbfc3dae13a641bf5f5ed82ae0e1517c1dcddf48/apps/server/src/j5/a2a/HumanInboxService.ts)).
- Scoped people access is layered over T3 device sessions, renewing sessions for narrowing or
  changed permissions; added scopes can propagate live. (behind a documented setting:
  [`jacksondr5/j5code/apps/server/src/j5/sharing/Access.ts`](https://github.com/jacksondr5/j5code/blob/bbfc3dae13a641bf5f5ed82ae0e1517c1dcddf48/apps/server/src/j5/sharing/Access.ts)).

**Nearest in the four:**

- Symphony: task orchestration, decision cards and recorded upstream imports.
- T3 Code: the inherited chat, diff, desktop, provider adapters and delegated threads.
- Orkas: named specialist agents, delegation and reflective memory.
- Paperclip: agents, task governance, decision queues and shared workspaces.

**How it follows its upstream.** Measured on 2026-12-03 against upstream main: 2524 commits of its
own, 2498 without merges; 6876 upstream commits lacking; last shared commit dated 2026-11-03; newest
merge 2026-11-30. FORK.md and docs/j5/process/upstream-merge.md prescribe add-beside modules,
numbered integration cases and agent-executed advance checks. The pin log describes stable-tag
advances; distance from upstream main is not distance from that release target. Its additions are
both: apps/server/src/j5 and client j5 folders, plus numbered integration cases in upstream files. A
reproducible ranking of the most-changed upstream files was not established here.

**What taking it would mean.** Exchange and scope records can inform Rust/PostgreSQL designs; code
depends on T3’s sessions, event store and peer protocol.

**Verdict: read for ideas.** This project received 3/3 votes as a rival for one part and 0/3 as an
addition to the four together. 0 of the three judgments on the first question and 0 on the second
were marked borderline. Exchange, Inbox and scoped access are present in source. Multi-person
behavior remains unmeasured. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### jayleaton/ada — read for ideas

Read at `08273f91` (2026-11-30); a clone of its newest commit only (shallow). LICENSE states MIT;
the upstream T3 Code notice is retained. Counts from code: 33,751 tracked files including 24,482
reference files; 1,377,529 non-test source lines outside those references.

**What it is.** a fork of T3 Code that adds named agent profiles, parent/child task acceptance and a
separate fork migration ledger. With FORK_RELEASE_ENABLED true, the nightly job opens a pull request
for the newest upstream nightly release; it does not resolve conflicts itself. Test hashes detect
changed bodies, not whether a preserved test still proves a fix. No live profile synchronization or
release install was run.

**What it adds that none of the four has:** - Keep fork migrations in a separate ledger so upstream
migration numbers remain unchanged.; runs by default

([`jayleaton/ada/apps/server/src/persistence/Migrations/fork`](https://github.com/jayleaton/ada/blob/08273f91bcacda91f4710028f0b5d609db182231/apps/server/src/persistence/Migrations/fork)). - Pin regression-test bodies and flag changes during an upstream merge for review; partial
automation: an implemented manual check prescribed by the merge procedure
(`scripts/check-fork-guards.ts`). - Bind a parent agent’s acceptance to one revision of a child
task.; runs by default (`packages/contracts/src/threadTask.ts`). These are narrow implementation
differences or formats; nearby capabilities in the four are not claimed absent.

**Nearest in the four:** Symphony: A model for each role (`sym:board-agents.model-per-role`); T3
Code: Per-thread model, runtime mode and interaction mode (`t3:t3-orch-model.thread-modes-model`);
Orkas: Named agent definition (agent.json) (`ork:agents-commander.agent-spec`); Paperclip: Agent as
a company employee record (`pc:agents-org.agent-record`).

**How it follows its upstream.** The nightly PR job is off unless FORK_RELEASE_ENABLED is true and
selects the newest upstream prerelease tag. Measured 2026-12-03 on the default branch: 4208 own
commits (3805 excluding merges), 2108 upstream commits lacking; last shared commit dated 2026-11-26;
newest merge 2026-11-28. merges its upstream. Written in
[`jayleaton/ada/docs/operations/upstream-sync.md`](https://github.com/jayleaton/ada/blob/08273f91bcacda91f4710028f0b5d609db182231/docs/operations/upstream-sync.md).
.github/workflows/fork-nightly-sync.yml opens a nightly merge PR. Merge on a sync branch; preserve
declared removals, re-check touched fork fixes. both: apps/server/src/threadTask,
packages/mcp-gateway, apps/web/src/components/agents and Migrations/fork; shared settings and
orchestration files also change. Ranking of changed upstream files was not independently reproduced.

**What taking it would mean.** The designs could inform the fusion; code depends on this fork’s
TypeScript contracts and store. A Rust/PostgreSQL backend would require rewriting the integration.

**Verdict: read for ideas**: Read the fork-preservation guards and revision-bound child-task
contract; named profiles alone do not justify remapping the T3 base. Nothing was run.

### koreygambill/weavewing — read for ideas

Read at `c04e7dd2` (2026-12-02) from a shallow clone of its newest commit only. LICENSE states MIT;
the upstream licence file is retained. A count from the code: 33,448 tracked files and 1,395,414
non-test source lines, excluding reference/generated paths from the line count.

**What it is.** Questions, QA and user tasks feed a waiting list. Context-review automations are
created disabled; once enabled, instruction footprints support bounded review. Cost is per thread or
automation run. Compatibility tests decode sampled payloads against pinned upstream contracts; live
client interoperability was not run, and the database migration numbering diverges.

**What it adds that none of the four has:**

- Pinned upstream contract snapshots decode sampled fork payloads; enum values are capability-gated
  and accepted gaps remain explicit. (runs by default:
  `apps/server/src/upstreamClientCompat.test.ts; apps/server/src/upstreamClientCompat.ts`).
- Per-turn instruction footprints record loaded files and sizes for automations proposing bounded
  instruction changes. (context review off by default:
  `apps/server/src/threadInsights/InstructionFootprints.ts;
  apps/server/src/monitoring/MonitoringRunner.ts`).

**Nearest in the four:**

- Symphony: task orchestration, decision cards and recorded upstream imports.
- T3 Code: the inherited chat, diff, desktop, provider adapters and delegated threads.
- Orkas: named specialist agents, delegation and reflective memory.
- Paperclip: agents, task governance, decision queues and shared workspaces.

**How it follows its upstream.** Measured on 2026-12-03 against upstream main: 2502 commits of its
own, 2273 without merges; 4273 upstream commits lacking; last shared commit dated 2026-11-16; newest
merge 2026-12-02. fork-wire-compatibility.md requires additive fields and capability mapping.
Snapshot refresh follows upstream changes. Release tooling documents merges, but no scheduled merge
job was established. Fork and upstream databases must remain separate. Its additions are both:
threadWorkspace, waitingItems, evidence, monitoring and threadInsights folders, with orchestrator,
client and contracts edited in place. A reproducible whole-tree line-change ranking was not
established here.

**What taking it would mean.** The snapshot-decoder and capability-mapping method is portable; the
TypeScript schemas and wire handlers need adaptation for Rust.

**Verdict: read for ideas**: Read the compatibility test and footprint format; wire mapping does not
imply database compatibility or a completed live-client trial. Nothing was run.

### krl-gr/upcomputer — read for ideas

Read at `714b9ec5` (2026-11-25) from a clone of its newest commit only; commits counted separately.
MIT; upstream LICENSE and copyright retained, with an added maintainer notice. Code count: about
1.36 million non-test lines, including about 52,000 in its task layer.

**What it is.** A fork of T3 Code (TypeScript, SQLite, Electron) for one person per install. On in
the public build: tasks with free-text statuses and tags, named workers started by triggers, bots
with a memory capped at 200 facts, a planner, automations, linked projects and computer use. Task
runs get no worktree and run full-access by default; nothing counts tokens per task. Guest links are
off by default. A "pro" build is named in the code but not in the repository; what it holds is not
confirmed.

**What it adds that none of the four has:**

- Instruction updates, on by default: each change to shipped instructions, statuses or workflow is a
  registry entry each install decides on; a bot applies it after the person agrees; automatic
  updating of unedited text is a documented setting, off by default; a test fails on an unrecorded
  change (packages/tasks-contracts/src/v1/instructionUpdates.ts). Paperclip's skill releases and the
  Symphony's consumer notes record no per-install decision.
- Workers started by status, tag and project, and fixers started by another worker's failed run; a
  chat cannot start a worker broader than its own mode (packages/tasks-server/src/agents/).
- A written method for following T3 Code with agents (below).

**Nearest in the four:**

- Symphony: a fixed pipeline staffed by an orchestrator; a weekly manual import merge.
- T3 Code: its base; workflows and scheduled tasks, no task board.
- Orkas: to-dos and named agents.
- Paperclip: wake on assignment, pull queues by label, frozen skill releases.

**How it follows its upstream.** On 2026-12-03: 2,084 commits of its own, 1,842 without merges;
3,633 of T3 Code's lacking; last shared commit of 2026-11-19, taken in by its sync of 2026-11-20;
newest merge 2026-11-25. A newer `next` branch is uncounted. docs/operations/upstream-sync.md
prescribes merging upstream every 3 to 4 days, resolutions only in the merge commit, fixes after.
Its conflict table: its own packages win, branding-only lines take upstream's and are re-branded,
its hooks are re-placed in upstream's code. Guards: a branding check in CI, a grep of product-flag
hooks after each merge, its own *.upcomputer.test.ts files, and a nightly and Release QA pass before
the sync pull request lands. No scheduled job. The three November syncs (1,114 to 1,844 upstream
commits, 194 to 335 conflicted files) each carry a Task: trailer and a Claude co-author trailer; how
far a person steers them is not confirmed. Its code is both: 1,032 files added, mostly in
packages/tasks-*, packages/computer-use-* and apps/web/src; 1,242 upstream files changed, most the
translations, release.yml and Sidebar.tsx.

**What taking it would mean.** Its task packages use its own T3 Code feature seam
([`krl-gr/upcomputer/apps/server/src/product`](https://github.com/krl-gr/upcomputer/blob/714b9ec506f3ac53d30f338c412032fa40906224/apps/server/src/product));
Symphony's Rust server would require a rewrite.

**Verdict: read for ideas.** This project received 1/3 votes as a rival for one part and 0/3 as an
addition to the four together. 3 of the three judgments on the first question and 0 on the second
were marked borderline. the instruction-updates registry and the agent-run method for following a
fast upstream, which they want. A full mapping would mostly re-map T3 Code; the unconfirmed "pro"
build argues against building on it. Nothing was run. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### lastobelus/lastcode — read for ideas

Read at `74496253` (2026-12-02) from a shallow clone of its newest commit only. LICENSE states MIT;
the upstream licence file is retained. A count from the code: 35,526 tracked files and 1,567,148
non-test source lines, excluding reference/generated paths from the line count.

**What it is.** The native T3 server and clients gain ownership and archive operations across linked
machines. The carry set is rebased onto selected nightly tags; automation can hand conflicts back to
an agent. No task-board, memory or shared-user layer was established.

**What it adds that none of the four has:**

- Ordered carry groups, retirement trailers and immutable checkpoint/revision tags make fork patches
  replayable on selected upstream nightlies. (behind a documented setting:
  `docs/lastcode/nightly-workflow.md; scripts/lastcode-carry-set.json`).
- A checkpoint supervisor sends a conflict dossier into an app agent thread for repair. (behind a
  documented setting: `scripts/lastcode-checkpoint-supervisor.mjs`).
- Thread ownership and attributed messages extend across projects and linked machines; family
  archive has a durable journal. (runs by default: `apps/server/src/mcp/threadLaunchOwnership.ts;
  apps/server/src/orchestration-v2/LastCodeArchivePlanner.ts`).

**Nearest in the four:**

- Symphony: task orchestration, decision cards and recorded upstream imports.
- T3 Code: the inherited chat, diff, desktop, provider adapters and delegated threads.
- Orkas: named specialist agents, delegation and reflective memory.
- Paperclip: agents, task governance, decision queues and shared workspaces.

**How it follows its upstream.** Measured on 2026-12-03 against upstream main: 50 commits of its
own, 50 without merges; 372 upstream commits lacking; last shared commit dated 2026-12-01; newest
merge not recorded. nightly-workflow.md rebases the complete carry set onto selected nightlies, not
necessarily every nightly. fork-conventions.md keeps small seams. The supervisor can notify an
agent; installed-service operation was not observed. Its additions are both: LastCode orchestration
and checkpoint modules, with ownership, projections and client contracts integrated into upstream. A
reproducible whole-tree line-change ranking was not established here.

**What taking it would mean.** Carry manifests and trailers are portable designs; cross-machine
ownership depends on T3 event and peer protocols.

**Verdict: read for ideas**: Read carry replay and cross-machine ownership; these are oversight
additions to T3 rather than a separate factory. Nothing was run.

### nidao003/lunacode — read for ideas

Read at `810711ee` (2026-11-28); a clone of its newest commit only (shallow). LICENSE states MIT;
the upstream T3 Code notice is retained. Counts from code: 33,930 tracked files; 1,477,949 source
lines, excluding reference repositories, tests/testkits, evals/vendor/dist paths, declarations,
minified files and lock files. Blank lines and comments are included.

**What it is.** a fork of T3 Code that adds declarative FlowSpec workflows and a separate
account/relay service. Flow workflows are off by default. Roles exist only inside a flow. Relay
accounts do not make one shared agent server. No task-cost ledger, persistent named-agent memory or
live flow safety measurement was established.

**What it adds that none of the four has:** - Validate a declarative agent graph; unordered writable
nodes in one project produce an error unless both use worktrees or the continuation exemption
applies; behind a documented setting

([`nidao003/lunacode/apps/server/src/workflows/flow/FlowValidator.ts`](https://github.com/nidao003/lunacode/blob/810711eea1a3d0ad807ec711ffc6f3f52fae41ff/apps/server/src/workflows/flow/FlowValidator.ts)). - Bound loop edges and route an exhausted loop to a human gate; behind a documented setting
([`nidao003/lunacode/apps/server/src/workflows/flow/FlowCompiler.ts`](https://github.com/nidao003/lunacode/blob/810711eea1a3d0ad807ec711ffc6f3f52fae41ff/apps/server/src/workflows/flow/FlowCompiler.ts)).

**Nearest in the four:** Symphony: Custom workflow definitions (format 1)
(`sym:sym-landing-gates.workflow-definition`); T3 Code: Workflow definition files
(`t3:automation-mcp.workflow-definitions`); Orkas: Scheduled automations
(`ork:projects-todos-automation.scheduled-automations`); Paperclip: Routine definition
(`pc:routines.definition`).

**How it follows its upstream.** Measured 2026-12-03 on the default branch: 29 own commits (23
excluding merges), 1476 upstream commits lacking; last shared commit dated 2026-11-28; newest merge
2026-11-28. merges its upstream. Written in `AGENTS.fork.md`. Configured
.github/workflows/sync-upstream.yml every six hours; merges upstream/main into fork main and pushes
success; hosted activation unconfirmed. AGENTS.fork.md separately prescribes version-gated manual
customization-branch imports. Workflow fails on conflicts for manual resolution. Workflow checks
shared ancestry; no version/check gate there. AGENTS.fork.md separately requires version checks,
customization review and focused tests. both: apps/server/src/workflows/flow, flow MCP tools, web
workflow UI and services/lunacode-connect; shared contracts also change. Ranking of changed upstream
files was not independently reproduced.

**What taking it would mean.** The designs could inform the fusion; code depends on this fork’s
TypeScript contracts and store. A Rust/PostgreSQL backend would require rewriting the integration.

**Verdict: read for ideas**: Read the validator, dry-run and customization ledger; the execution
engine is largely T3 Code’s existing workflow implementation. Nothing was run.

### Nurozen/lecturn — read for ideas

Read at `ddbd34a8` (2026-11-15) from a shallow clone of its newest commit only. Licence: MIT in
LICENSE with upstream notice retained; bundled notices are in licenses/. A count from the code:
31,124 tracked files; 1,280,543 source lines (excluding .repos, tests, fixtures, declarations,
lockfiles and generated files).

**What it is.** Effect/SQLite with a Python controller read as source only. The controller requires
Stave and configured agent CLIs. Squires, saga integration and Decisions start off; Teams manages
billing/policy rather than shared conversations. Decisions stores evidence locally while
private-service evaluation is required. No per-task monetary ledger is added.

**What it adds that none of the four has:**

- Configured checkpoint integration ties reviews to trees and hosted CI/merge to expected heads
  (.github/upstream-integration/run-batches.py).
- Optional Squires combine scope grants, action-count budgets and Allow/Deny rules
  (apps/server/src/squire/SquireRules.ts).
- Optional Decisions records quote offsets and attribution, but its evaluator is private and paid
  (apps/server/src/persistence/Migrations/055_ThreadDecisions.ts; docs/operations/decisions.md).

**Nearest in the four:**

- Symphony: reviewed merge imports, decision cards and counted dream tasks.
- T3 Code: thread/harness runtime and PR watch.
- Orkas: named specialists, command approvals and memory.
- Paperclip: agent records, decisions and background coaches.

**How it follows its upstream.** Measured on 2026-12-03: 607 own commits without merges; 7,305
upstream commits absent from ancestry; last shared commit 2026-11-01; newest merge 2026-11-15.
upstream-batches.md prescribes sequential merge checkpoints and RESOLUTION_GUIDE.md records
collision choices. The local schedule starts only after caught-up state; mirror scheduling does not
prove product integration. New squire/stave/decision folders coexist with broad renamed upstream
files and migration remapping. No unattended keeping-pace result is established.

**What taking it would mean.** Controller schemas and tree/head bindings can inform Symphony, but
the Python program is not a repository contribution here. Squire/Decision services need T3
internals; the private evaluator is unavailable for source reuse.

**Verdict: read for ideas**: Read resumable tree/head-bound integration and scoped action rules;
broad named agents and decisions overlap the four, with key features disabled or privately
evaluated. Nothing was run.

### opencoredev/akeru-bot — read for ideas

Read at `fa9b8a25` (2026-11-27) from a shallow clone of its newest commit only. LICENSE states MIT;
the upstream licence file is retained. A count from the code: 18,326 tracked files and 513,865
non-test source lines, with reference/generated paths excluded from the line count.

**What it is.** One Node/Effect server, SQLite, web, Electron and mobile clients. Bots have memory
and built-in tool policies, but connector tools ignore those policies and person principals are not
wired. One owner; the upstream diff interface was removed.

**What it adds that none of the four has:**

- Enabled-by-default, configurable memory review processes a bounded batch inside the next ordinary
  admitted turn; one successful call verifies completion, including a no-op, rather than starting
  another maintenance session. (runs by default:
  [`opencoredev/akeru-bot/docs/internals/memory.md`](https://github.com/opencoredev/akeru-bot/blob/fa9b8a255bf9d89ea60b233675e7cb740b1de8f1/docs/internals/memory.md)).

**Nearest in the four:**

- Symphony: task orchestration, decision cards and recorded upstream imports.
- T3 Code: coding chat, diff review, desktop and delegated threads are comparators; this fork
  removed its upstream diff interface.
- Orkas: named specialist agents, delegation and reflective memory.
- Paperclip: agents, task governance, decision queues and shared workspaces.

**How it follows its upstream.** Measured on 2026-12-03 against upstream main: 312 commits of its
own, 311 without merges; 13412 upstream commits lacking; last shared commit dated 2026-08-26; newest
merge 2026-08-30. AGENTS.md prescribes selective reviewed ports, not blind synchronization; no
scheduled sync was established. Merge dates alone do not identify upstream imports. Its additions
are both: apps/server/src/memory, routines, channels, usage and provider/mastra, plus contracts and
orchestration files edited in place. The five paths listed in the fork record were ranked only among
the 70 largest modified files by size, not the whole tree.

**What taking it would mean.** Read the cadence and lease design; port its policy to Rust. The
memory controller is tied to Effect and Mastra.

**Verdict: read for ideas**: Only the in-turn review technique merits a narrow reading; permission
gaps and store divergence weaken the broader bot layer. Nothing was run.

### patroza/t3code — read for ideas

Read at `322fe0a3` (2026-12-02) from a shallow clone of its newest commit only. Licence: MIT in
LICENSE, retained from upstream. A count from the code: 34,438 tracked files; 1,475,057 source lines
(excluding .repos, tests, fixtures, declarations, lockfiles and generated files).

**What it is.** Effect/SQLite with upstream React, Electron and mobile clients plus a separately
started Discord/Teams bot and VS Code client. Optional identity maps stamp source and participants.
Interactive claims can impersonate map members; approval buttons do not add a person check. This
provides attribution and admission gates rather than a complete multi-user permission system.

**What it adds that none of the four has:**

- The seam list associates changed upstream paths with reasons and rejects unlisted changes
  (fork-seams.txt; scripts/check-fork-seams.mjs).
- A documented merge helper regenerates lockfiles, merges locales and stops for manual conflicts;
  lineage loss is detected after merge (scripts/merge-upstream.mjs;
  .github/workflows/upstream-lineage-guard.yml).
- Configured SourceRef records channel, location and mapped person while explicitly trusting
  interactive claims (packages/contracts/src/identity.ts).

**Nearest in the four:**

- Symphony: people with powers, signed sign-in and weekly upstream import.
- T3 Code: scoped paired clients, guest links and issue tools.
- Orkas: agent connectors; shared human projects are absent from the public build.
- Paperclip: multi-user roles, responsible users and chat identity links.

**How it follows its upstream.** Measured on 2026-12-03: 64 own commits without merges; 283 upstream
commits absent from ancestry; last shared commit 2026-12-02; newest merge 2026-12-02. AGENTS.fork.md
and the update-upstream skill prescribe frequent manual three-way merges, preserving merge parents
and removing redundant fork features. There is no scheduled sync job. Conflict exits require
intervention; the lineage workflow detects bad ancestry afterward. ForkMigrations and separate
translation catalogs reduce collisions. Fork folders coexist with hooks and larger PR-tool edits in
upstream files.

**What taking it would mean.** The seam format is small; the merge script assumes this repository’s
tools. Identity and bridge services depend on T3 Code’s contracts and would need adaptation or a
Rust rewrite.

**Verdict: read for ideas**: The checked seam footprint and cross-surface attribution address
upstream maintenance and shared conversations, while the trusted-team model leaves per-person
authority unresolved. Nothing was run.

### RobertScholey98/Satellite_T3 — read for ideas

Read at `429f64d0` (2026-10-27); a clone of its newest commit only (shallow). LICENSE states MIT;
the upstream T3 Code notice is retained. Counts from code: 28,849 tracked files; 975,745 source
lines, excluding reference repositories, tests/testkits, fixtures, vendor/generated paths and lock
files; large generated GraphQL schema files remain included. Blank lines and comments are included.

**What it is.** Engineering manager and automatic ticket pickup are off by default; the optional
definition repository never synchronizes automatically. a fork of T3 Code that adds a role-based
Factory, assignment retrospectives and shared definition files. Recoveries and review rounds are
means; good-fit and poor-fit results are counts. The fork misses newer upstream issue and workflow
layers. Shared definitions use manual synchronization. Upstream guest links remain, but full
multi-user accounts and cloud execution were not established.

**What it adds that none of the four has:** - Group completed assignments by team shape and retain
fit verdict counts beside resource statistics; runs by default

([`RobertScholey98/Satellite_T3/apps/web/src/components/factory/FactoryPageStats.ts`](https://github.com/RobertScholey98/Satellite_T3/blob/429f64d0d93186fa0c7669a9815d7bd8994c3faf/apps/web/src/components/factory/FactoryPageStats.ts)). - When the Factory manager is enabled, role prompts request worker interviews before proposed
definition changes; application rejects stale definitions
([`RobertScholey98/Satellite_T3/apps/server/src/factory/config/applyDefinitionChange.ts`](https://github.com/RobertScholey98/Satellite_T3/blob/429f64d0d93186fa0c7669a9815d7bd8994c3faf/apps/server/src/factory/config/applyDefinitionChange.ts)).

**Nearest in the four:** Symphony: symphony init project integration
(`sym:plugins-api.symphony-init`); T3 Code: Deferred tool exposure (tool_search)
(`t3:automation-mcp.tool-search`); Orkas: Named agent definition (agent.json)
(`ork:agents-commander.agent-spec`); Paperclip: Company package import and export
(`pc:agents-org.company-package`).

**How it follows its upstream.** Measured 2026-12-03 on the default branch: 423 own commits (346
excluding merges), 8399 upstream commits lacking; last shared commit dated 2026-10-26; newest merge
2026-10-27. merges its upstream. Written in
[`RobertScholey98/Satellite_T3/docs/operations/upstream-sync.md`](https://github.com/RobertScholey98/Satellite_T3/blob/429f64d0d93186fa0c7669a9815d7bd8994c3faf/docs/operations/upstream-sync.md).
Own code is both: apps/server/src/factory, web Factory components and factory config; shared
contracts and registration files also change. Ranking of changed upstream files was not
independently reproduced.

**What taking it would mean.** The designs could inform the fusion; code depends on this fork’s
TypeScript contracts and store. A Rust/PostgreSQL backend would require rewriting the integration.

**Verdict: read for ideas**: Read team-shaped statistics, assignment-end interviews and definition
synchronization; reflective instruction changes already exist in Paperclip. Nothing was run.

### rohit3a/t3code — evaluate in full

Read at `fe97f099` (2026-12-03) from a shallow clone of its newest commit only. Licence: MIT in
LICENSE, retained from upstream. A count from the code: 34,137 tracked files; 1,428,958 source lines
(excluding .repos, tests, fixtures, declarations, lockfiles and generated files).

**What it is.** Effect/SQLite with bot state in a separate database and memory folders. Bots retain
instructions and assigned projects, while ordinary T3 threads run work. Hatch must be installed; the
upstream-sync bot must already exist and is refreshed by a script. No new task board, human
membership or task-dollar ledger is added.

**What it adds that none of the four has:**

- Default ownership follows delegated ancestry rather than side chats or forks
  (apps/server/src/bots/BotOwnership.ts).
- Default upkeep keeps bounded activity and marked remember/decision lines
  (apps/server/src/bots/BotMemoryUpkeepService.ts).
- Interactive factory approval is tied to the design; scheduled turns cannot change the fleet
  (apps/server/src/mcp/toolkits/bots/factory.ts).

**Nearest in the four:**

- Symphony: roles, task usage and counted dream reviews.
- T3 Code: the thread, delegation and scheduling runtime.
- Orkas: persistent specialists and memory.
- Paperclip: agent homes, hiring approval and reflection coach.

**How it follows its upstream.** Measured on 2026-12-03: 170 own commits without merges; 461
upstream commits absent from ancestry; last shared commit 2026-12-01; newest merge 2026-12-03.
docs/BOTS_UPSTREAM_SYNC.md prescribes release-tag merges in a dedicated worktree with
compatibility/build checks. The local updater is configured explicitly; the sync bot and schedule
are hand setup. No repository job guarantees agent operation or publish approval. bots/, r3/ and
scripts coexist with preview, peer, desktop and sidebar seams.

**What taking it would mean.** Bot services depend on T3 orchestration. Folder formats, lineage
ownership and exact-design approval can inform a Rust implementation; gate reference handling needs
explicit treatment.

**Verdict: evaluate in full.** This project received 3/3 votes as a rival for one part and 2/3 as an
addition to the four together. 0 of the three judgments on the first question and 3 on the second
were marked borderline. Read lineage ownership, bounded memory and design-bound creation plus the
seam checks; broader agents and reflection overlap Orkas, Paperclip and Symphony. Nothing was run.
See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### ryoku-dev/hyakki — read for ideas

Read at `ff6cba17` (2026-12-02) from a shallow clone of its newest commit only. LICENSE.md states
MIT and retains the upstream T3 copyright notice; bundled components have separate notices. A count
from the code: 34,655 tracked files and 1,597,098 non-test source lines, excluding
reference/generated paths from the line count.

**What it is.** A renamed TypeScript/Effect T3 app retains coding chat/diff clients and adds
profile-owned memory, bounded team-room wakes and library policy. Workflows are inherited and on;
guest links and linked environments default off. Profile memory rejects ambiguous ownership, but its
creation defaults and quality were not audited.

**What it adds that none of the four has:**

- Selective fix/perf batches are reverified at landing, with current-head human review for
  protected/UI changes and failed batches halved until isolated. (runs by default:
  `.github/workflows/upstream-fixes.yml; .github/scripts/upstream-fixes.cjs`).
- Native profiles couple team-room threads and profile memory with explicit library visibility; this
  is a T3 integration difference, not a new named-agent capability. (partial:
  `apps/server/src/yokai/YokaiTeamRoom.ts; packages/contracts/src/library.ts`).

**Nearest in the four:**

- Symphony: task orchestration, decision cards and recorded upstream imports.
- T3 Code: the inherited chat, diff, desktop, provider adapters and delegated threads.
- Orkas: named specialist agents, delegation and reflective memory.
- Paperclip: agents, task governance, decision queues and shared workspaces.

**How it follows its upstream.** Measured on 2026-12-03 against upstream main: 597 commits of its
own, 570 without merges; 2303 upstream commits lacking; last shared commit dated 2026-11-25; newest
merge 2026-11-30. upstream-fixes.md and upstream-fixes.yml select fix/perf batches every six hours
with backup attempts, reverify picks and halve repeated failures. Review applies to the current
head. This scripted subset is not full adoption; cherry-picks distort ancestry lag. Its additions
are both: Yokai/library and picker modules, plus widespread renamed contracts and custom migrations
in upstream files. A reproducible ranking of the most-changed upstream files was not established
here.

**What taking it would mean.** Use the picker guard and profile/library policy as designs.
Extracting the application carries renamed contracts and broad TypeScript/Effect integration.

**Verdict: read for ideas.** This project received 3/3 votes as a rival for one part and 0/3 as an
addition to the four together. 3 of the three judgments on the first question and 1 on the second
were marked borderline. The native-thread teams and guarded intake can be studied separately.
Selective following of upstream and schema divergence remain unresolved. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### ScriptedAlchemy/t3code — read for ideas

Read at `8c8e9dfb` (2026-11-30) from a shallow clone of its newest commit only. Licence: MIT in
LICENSE, retained from upstream; pstack and native memory have their own MIT notice files. A count
from the code: 34,894 tracked files; 1,451,710 source lines (excluding .repos, tests, fixtures,
declarations, lockfiles and generated files).

**What it is.** Effect/SQLite with a native scoring module. Facts have
decision/constraint/convention/note kinds and provenance. Assisted learning and curation default on;
evaluations, group conversations and summaries default off. Role pools default on but only guide the
model. No task board, human membership or new task-dollar accounting is added.

**What it adds that none of the four has:**

- Default eligible memory capture/recall uses typed provenance and standing checks; curation can
  merge/retire facts without human review (apps/server/src/project/knowledge/MemoryCuration.ts).
- When enabled, model evaluation strips identity in its packet and aggregates scores or
  insufficient-evidence outcomes into project guidance
  (apps/server/src/modelEvaluations/ModelEvaluations.ts).
- Default role pools resolve advertised providers into prompt targets rather than enforced spawn
  roles (apps/server/src/pstack/pstackModels.ts).

**Nearest in the four:**

- Symphony: model roles, measured experiments and counted dream review.
- T3 Code: harnesses and delegation targets.
- Orkas: memory tiers, named specialists and reflection.
- Paperclip: wiki distillation, instruction proposals and eval kernels.

**How it follows its upstream.** Measured on 2026-12-03: 891 own commits without merges; 1,121
upstream commits absent from ancestry; last shared commit 2026-11-29; newest merge 2026-11-30.
History records upstream merges; no T3-specific sync procedure or scheduled repair is established.
The documented pstack import targets a different upstream. Memory/pstack folders coexist with large
orchestration/turn-start edits. Interleaved migration numbering has a one-way upstream reconciler;
stock-server reopening is untested.

**What taking it would mean.** Fact provenance, role manifests and score-guidance records can inform
Rust designs. Services rely on T3 text generation and SQLite; adopting them whole would also carry
migration divergence.

**Verdict: read for ideas.** This project received 0/3 votes as a rival for one part and 0/3 as an
addition to the four together. 3 of the three judgments on the first question and 2 on the second
were marked borderline. Read typed/cited standing memory and optional evidence-aware model guidance;
broad memory and roles overlap existing systems, and model judgments are not measured correctness.
Nothing was run. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### scuttletoby/t3code — read for ideas

Read at `7ddcf887` (2026-12-03); a clone of its newest commit only (shallow). LICENSE states MIT;
the upstream T3 Code notice is retained. Counts from code: 35,564 tracked files; 1,574,353 source
lines, excluding reference repositories, tests/testkits, fixtures, third-party/vendor/dist paths,
generated routes and lock files. Blank lines and comments are included.

**What it is.** Handoff, assistant roles, agent slots and usage pacing are off by default; run
records and the Waiting on you inbox are on. a fork of T3 Code that adds guarded daily fork rebases,
session handoff and usage pacing. Single-owner fork; no persistent agent memory or
task-cost-in-money ledger was established. A successful text handoff does not guarantee semantic
continuity. The daily workflow and guards were read, but rebase, release, pacing quality and
multi-machine behavior were not run.

**What it adds that none of the four has:** - Budget fork seams per upstream file and refuse
unrecorded migration changes during an import; behind a documented setting
(`.github/scripts/fork-seam-check.cjs`). - Keep a thread’s child links and waits when replacing its
provider session from a written handoff; behind a documented setting
([`scuttletoby/t3code/apps/server/src/fork/handoff/HandoffService.ts`](https://github.com/scuttletoby/t3code/blob/7ddcf8875c3fd0aa756cf76535b93ec9f3548819/apps/server/src/fork/handoff/HandoffService.ts)).

**Nearest in the four:** Symphony: Restore a closed conversation (`sym:board-agents.restore`); T3
Code: Context compaction (`t3:t3-providers.compaction`); Orkas: Run record and handoff between runs
(`ork:projects-todos-automation.automation-runs`); Paperclip: Resume a conversation or hand off to a
fresh one (`pc:native-runner.session-resume-handoff`).

**How it follows its upstream.** Measured 2026-12-03 on the default branch: 931 own commits (931
excluding merges), 546 upstream commits lacking; last shared commit dated 2026-12-01; newest merge
not recorded. rebases its changes onto its upstream. Written in
[`scuttletoby/t3code/docs/fork/updates.md`](https://github.com/scuttletoby/t3code/blob/7ddcf8875c3fd0aa756cf76535b93ec9f3548819/docs/fork/updates.md).
.github/workflows/fork-follow.yml daily. both: apps/server/src/fork, slots, usage pacing and
fork-kit; declared upstream seams remain. Ranking of changed upstream files was not independently
reproduced.

**What taking it would mean.** The designs could inform the fusion; code depends on this fork’s
TypeScript contracts and store. A Rust/PostgreSQL backend would require rewriting the integration.

**Verdict: read for ideas**: Read seam/schema guards and handoff continuity; broader factory and
multi-person needs remain outside this fork. Nothing was run.

### simonli357/t3code — read for ideas

Read at `881474b2` (2026-12-02); a clone of its newest commit only (shallow). LICENSE states MIT;
the upstream T3 Code notice is retained. Counts from code: 23,590 tracked files; 738,695 source
lines, excluding reference repositories, tests, integration/test-support paths, generated files and
lock files. Blank lines and comments are included.

**What it is.** a fork of T3 Code that adds learned account allocation and difficulty/stakes
model-and-effort routing for Claude and Codex. The difficulty/stakes score table selects model and
effort only for Claude and Codex; other providers require pinned choices. Allocation needs a
configured coordinator. Learned estimates depend on observed usage and may miss outside use.
Separate private maintenance workflows were not read. The fork changes orchestration and wire
contracts, so compatibility with current upstream was not established.

**What it adds that none of the four has:** - Project each account’s usage windows to a job’s
expected end before selecting it; behind a documented setting

([`simonli357/t3code/apps/server/src/allocation/runway.ts`](https://github.com/simonli357/t3code/blob/881474b282ab2e54ee036e8ec582e681f32144d9/apps/server/src/allocation/runway.ts)). - Choose a Claude or Codex model and effort from explicit difficulty and stakes, with ordered
fallback choices; behind a documented setting
([`simonli357/t3code/apps/server/src/allocation/modelDecision.ts`](https://github.com/simonli357/t3code/blob/881474b282ab2e54ee036e8ec582e681f32144d9/apps/server/src/allocation/modelDecision.ts)).
DeepseekHarnessDriver is registered in builtInDrivers and constructs DeepseekHarnessAdapter, whose
session runtime requires a configured API key; this is separate from deepseekPolicy’s model
restriction. Orkas already supports the DeepSeek ACP CLI. No harness was run.

**Nearest in the four:** Symphony: A model for each role (`sym:board-agents.model-per-role`); T3
Code: Pooled subscription limits and reset credits (`t3:t3-observability.subscription-limits`);
Orkas: Model fallback order and credential rotation
(`ork:local-agents-core.model-fallback-rotation`); Paperclip: Subscription quota windows
(`pc:pc-costs-budgets.provider-quota-windows`).

**How it follows its upstream.** Measured 2026-12-03 on the default branch: 190 own commits (173
excluding merges), 11487 upstream commits lacking; last shared commit dated 2026-10-05; newest merge
2026-11-15. not stated. No written procedure confirmed. both: apps/server/src/allocation and
associated UI; provider, persistence and orchestration files also change. Ranking of changed
upstream files was not independently reproduced.

**What taking it would mean.** The designs could inform the fusion; code depends on this fork’s
TypeScript contracts and store. A Rust/PostgreSQL backend would require rewriting the integration.

**Verdict: read for ideas**: Read the allocation calculations and routing table as designs; they do
not supply a multi-person board, decision record or governed memory layer. Nothing was run.

### sollaholla/sollacode — read for ideas

Read at `30acae57` (2026-11-09) from a shallow clone of its newest commit only. Licence: MIT in
LICENSE, retained from upstream. A count from the code: 17,297 tracked files; 591,981 source lines
(excluding .repos, tests, fixtures, declarations, lockfiles and generated files).

**What it is.** Effect/SQLite with one server and paired devices. Named agents keep a folder and
durable chat, not isolated VMs. Scheduled prompts and bounded delegation are implemented. Agent
Stack defaults on; voice needs configuration. Approval drafts depend on request origin and mode, and
the auto-approval preference defaults on.

**What it adds that none of the four has:**

- External/delegated-origin task changes remain draft despite self-directed auto-approval
  (apps/server/src/mcp/toolkits/agentWorkspace/handlers.ts).
- Oversized instructions get a bounded loaded copy and compaction prompt
  (apps/server/src/vm/VmAgentRules.ts).
- Configured bridge executables implement a versioned tool/event contract, not an OS sandbox
  (docs/providers/mcp-bridge.md).

**Nearest in the four:**

- Symphony: task roles, waits and provider-neutral execution contracts.
- T3 Code: ACP providers, scheduled work and delegation.
- Orkas: named agents and ACP harness sessions.
- Paperclip: agents, adapters, approvals and scheduled routines.

**How it follows its upstream.** Measured on 2026-12-03: 952 own commits without merges; 14,041
upstream commits absent from ancestry; last shared commit 2026-07-29; newest merge 2026-11-01. No
procedure or schedule for taking T3 updates is established; the last shared ancestor remains the
fork point, though hand ports cannot be ruled out. vm/, orchestrator/ and bridge folders coexist
with major upstream chat/reactor edits. Reused migration numbers and changed contracts require
explicit integration work; compatibility was not run.

**What taking it would mean.** The origin rule and bridge schema are compact references. Workspace
services rely on the older T3 event store; a Rust backend would reimplement them.

**Verdict: read for ideas**: Read the request-origin approval boundary and bounded instruction
loading; broader named agents and schedules overlap existing systems, with substantial
store/interface divergence. Nothing was run.

### emanuele-web04/synara — read for ideas

Read at `240c0550` (2026-11-30) from a clone of its last four weeks (327 commits); its full history
in treeless clones. Licence: MIT; LICENSE keeps T3 Tools Inc.'s copyright beside its maintainer's,
and a CI check (scripts/check-brand-identity.ts) fails on the upstream's names outside 13
allowlisted lines. About 1.0 million lines without tests in 10,516 tracked files, a count from the
code.

**What it is.** A desktop app (Electron, Bun, SQLite, React) for one owner per machine. It drives
ten harness kinds and adds to-dos, a Kanban, automations, a pull-request fix on failed CI and
computer use. Hubs (a coordinator thread over one to eight workers, delegated tasks, hub memory, a
coordinator-written decisions.md) sit behind a feature gate that is on in every build at this
commit. Threads run in full-access mode by default. Cost per provider, model and project is the
provider's figure or, where it reports none, estimated from a public price table; totals per
delegated task are not confirmed.

**What it adds that none of the four has:**

- A label on each section of the context packet pushed to a hub thread each turn, naming who wrote
  it, with a legend that only the person grants authority. Tool reads carry none; the role split is
  not access control (apps/server/src/projectAgent/hubContextPacket.ts).
- A SILENT reply that hides a coordinator check-in when nothing needs the person
  (packages/shared/src/coordinatorCheckin.ts).
- A per-function table for re-implementing an upstream part from a pinned commit, used once
  (docs/implementation/cloudflare-remote/UPSTREAM-COMPATIBILITY.md).

**Nearest in the four:**

- Symphony: an orchestrator staffing tasks from briefs; the assessor treats every post but the
  owner's as a claim; a weekly merge-based upstream import.
- T3 Code: its base, which has since built delegated tasks, workflows, a usage dashboard and a
  relay.
- Orkas: a delegating commander; a to-do board; memory injected as background.
- Paperclip: manager agents over their reports' tasks; harness questions and approvals answered on
  the board; tokens and cost per run and task.

**How it follows its upstream.** Measured on 2026-12-03: 3,942 commits of its own without merges,
15,142 of T3 Code it lacks, last shared commit of 2026-03-24, newest merge 2026-11-25, of its own
branches. No later T3 Code commit is in its history; some upstream ideas were ported by hand;
UPSTREAM-COMPATIBILITY.md, the one written method, reads the upstream at a pinned commit and decides
function by function. Nothing prescribes merges, a schedule, an agent or a conflict procedure, and
the brand check would fail a merged file naming the upstream. Its code is both in folders of its own
(apps/api, apps/analytics, apps/profiles; projectAgent, agentGateway, automation, externalMcp under
apps/server/src) and through upstream files: 60 of the 564 at the fork point are unchanged; most
changed are ChatView.tsx, Sidebar.tsx, ProviderCommandReactor.ts and ClaudeAdapter.ts.

**What taking it would mean.** On T3 Code it would bring a second, diverged copy of the base; in the
Symphony's Rust server its three ideas would be rewritten.

**Verdict: read for ideas**: the section labels, the SILENT check-in and the compatibility table
(for upstream parts re-implemented, not merged) are small and only here; a full evaluation would
mostly repeat T3 Code's. Nothing was run.

### Tanaykmr/t3code — read for ideas

Read at `4402ffd4` (2026-11-30) from a shallow clone of its newest commit only. Licence: MIT in
LICENSE, retained from upstream. A count from the code: 33,729 tracked files; 1,346,196 source lines
(outside .repos in 5,131 selected paths; 2,411,243 additional lines occur in 14,359 reference paths;
blanks/comments included and in-tree symlinks followed under the recorded filter).

**What it is.** Effect/SQLite uses ordinary Claude/Codex threads for bots, with persona, allowed
projects and memory/skills. Whiteboards are drawings, not task boards. Boat’s lifecycle journal is
present, but real creation reaches unavailable guest bootstrap; only a development fake covers the
full path. No task dollars or human membership model is added.

**What it adds that none of the four has:**

- Bot-woken turns lose private memory and cannot wake broader-runtime bots; replay/hop/delivery caps
  bound cascades (apps/server/src/bots/BotChannelService.ts).
- Memory writes require a user-authored DM origin (apps/server/src/bots/BotKnowledgeService.ts).
- The incomplete Boat controller journals request-id operations and reconciles state; it cannot
  bootstrap a real guest here (apps/server/src/boat/BoatHttpApi.ts).

**Nearest in the four:**

- Symphony: agent messaging and task-level tokens.
- T3 Code: thread/worktree runtime and linked hosts.
- Orkas: named agents, memory and group chats.
- Paperclip: agents, sandbox lifecycle and comment/mention wakes.

**How it follows its upstream.** Measured on 2026-12-03: 137 own commits without merges; 2,172
upstream commits absent from ancestry; last shared commit 2026-11-26; newest merge 2026-11-27. The
local guide prescribes manual upstream merges, with no scheduled repair. Bot tables avoid numbered
migrations, but Boat/whiteboard migrations 120–123 collide with later upstream ids. Own
boat/bots/board folders still wire through upstream RPC/MCP/mobile files. Compatibility and
deployment were not exercised.

**What taking it would mean.** Origin/mode policies and the operation journal are design references.
T3-coupled services need a Rust rewrite; any T3 integration must also resolve migration numbering
and implement guest bootstrap.

**Verdict: read for ideas**: Read bot origin/memory rules and the operation-journal design; the
incomplete guest bootstrap and store collisions prevent treating cloud execution as established.
Nothing was run.

### Tevin2119/t3code — read for ideas

Read at `97eeefa6` (2026-12-03); a clone of its newest commit only (shallow). LICENSE states MIT;
the upstream T3 Code notice is retained. Counts from code: 34,536 tracked files; 1,483,905 source
lines, excluding reference repositories, tests, fixtures, scenario scripts, declarations, generated
files and lock files. Blank lines and comments are included.

**What it is.** settings.delivery.enabled defaults false; with delivery disabled there is no team
relay or delivery integration. a fork of T3 Code that adds a board client for an unread private
engine and multi-seat discussion controls. The board is off by default and needs the private engine.
Its internal data and permissions could not be read. A client preview or confirmation token does not
prove the engine enforces approval. Team discussion and seat failover were not run.

**What it adds that none of the four has:** - Separate team contributions, critique and lead
synthesis, while showing missing required seats; behind a documented setting

([`Tevin2119/t3code/apps/server/src/delivery/NativeTeamChat.ts`](https://github.com/Tevin2119/t3code/blob/97eeefa63e0ba4c0f4799848e11674802b5e267c/apps/server/src/delivery/NativeTeamChat.ts)). - Keep an explicitly chosen seat from silently changing providers after a usage limit; behind a
documented setting
([`Tevin2119/t3code/apps/server/src/delivery/LimitedSeatSwap.ts`](https://github.com/Tevin2119/t3code/blob/97eeefa63e0ba4c0f4799848e11674802b5e267c/apps/server/src/delivery/LimitedSeatSwap.ts)).

**Nearest in the four:** Symphony: Links between tasks and documents
(`sym:board-core.document-links`); T3 Code: Delegated tasks (agent starts child agents)
(`t3:t3-orch-exec.delegated-tasks`); Orkas: To-do board and To-dos page
(`ork:projects-todos-automation.todo-board`); Paperclip: Delegation, subtasks and blockers
(`pc:cli-api.delegation-and-blockers`).

**How it follows its upstream.** Measured 2026-12-03 on the default branch: 991 own commits (610
excluding merges), 37 upstream commits lacking; last shared commit dated 2026-12-02; newest merge
2026-12-03. merges its upstream. Written in
[`Tevin2119/t3code/docs/operations/tevin-upstream-sync.md`](https://github.com/Tevin2119/t3code/blob/97eeefa63e0ba4c0f4799848e11674802b5e267c/docs/operations/tevin-upstream-sync.md).
Configured .github/workflows/tevin-upstream-sync.yml daily; requires UPSTREAM_SYNC_TOKEN and enabled
Actions; hosted activation unconfirmed. Open a draft with a conflict report; keep earlier sync
branches. apps/server/src/provider/fork-compatibility.json pins carried drivers. both:
apps/server/src/delivery, apps/web/src/components/delivery and sync scripts; core provider and
orchestration files also change. Ranking of changed upstream files was not independently reproduced.

**What taking it would mean.** The designs could inform the fusion; code depends on this fork’s
TypeScript contracts and store. A Rust/PostgreSQL backend would require rewriting the integration.

**Verdict: read for ideas**: Read the public discussion controls and sync workflow; do not treat the
private engine’s described board as verified open-source implementation. Nothing was run.

### tickernelz/wardmote — read for ideas

Read at `e120e1c9` (2026-12-01) from a clone holding only its history since 2026-11-04. Licence:
MIT, its upstream's LICENSE file kept, with a copyright line added for the fork. About 1.44 million
lines of non-test source in 10,496 tracked files, a count from the code.

**What it is.** A renamed hard fork of paperclipai/paperclip: one Node.js process serves the API,
React board and MCP endpoint, on embedded PostgreSQL. Runs go to the Oh My Pi CLI by default,
approval mode yolo, or to the inherited Rust runner, now its only route to Claude and Codex, which
its feature catalogue marks frozen. Its decisions, queues and memory connectors are upstream code;
Pipelines and memory connectors are off by default.

**What it adds that none of the four has:**

- Autonomy windows, with no flag: a person grants 1 to 24 hours, optionally capped by a count, over
  an issue and its descendants, in which an agent's plain non-destructive confirmation cards are
  accepted by a system actor, each recording the window, grantor and expiry. Cards with a tool
  action, a secret or a connection, and completion reviews, still wait
  (server/src/services/autonomy-windows.ts). No standing approval in the four is so limited.
- An upstream-sync record beyond the Symphony's import procedure: a rename of upstream before the
  merge, a migration renumbering table and a dated per-file conflict table with a fork, upstream or
  combine decision and a reason: a written procedure, followed twice, in October 2026
  (doc/upstream-sync/).
- WhatsApp as a transport for answering cards, through an unofficial gateway marked experimental
  (server/src/services/openwa/). Paperclip already resolves cards from Slack, Discord, Telegram,
  Teams and iMessage.

**Nearest in the four:**

- Symphony: per-card auto-approval by a project command; a documented upstream import.
- T3 Code: per-thread permission modes; answers from the phone app.
- Orkas: approval prompts with 'allow for this task'.
- Paperclip: the same decision, queue and cost code; remembered trust rules.

**How it follows its upstream.** Measured on 2026-12-03: 2,234 commits of its own, 1,487 without
merges; 3,832 upstream commits it lacks; last shared commit of 2026-10-11. Its newest merge
(2026-11-30) joins its own branches. doc/upstream-sync/LAST_SYNC.md prescribes merges: rename a copy
of upstream, merge it with --no-ff, resolve each conflict keeping every fork feature plus upstream's
change, record each in a dated table, renumber migrations, regenerate derived files, run gates. It
names no schedule and no agent; two syncs are recorded, in October 2026. Its code sits in folders of
its own (packages/adapters/omp-local, server/src/services/openwa, apps/local-browser) and in 5,074
upstream files it changed, most in server/src/routes/issues.ts, server/src/routes/openapi.ts and
server/src/services/chat-channels.ts. It has since removed twelve adapters upstream keeps and kept
Pipelines, which upstream deleted.

**What taking it would mean.** The autonomy-window record and the conflict-table fields, rewritten
in Rust. The gateway's autonomous mode, off by default, accepts destructive cards with only a digest
afterwards, which the Symphony would not copy.

**Verdict: read for ideas**: the autonomy-window grant bears on the queue of decisions for a person,
and the conflict table on following an upstream; almost everything else is Paperclip code they
already evaluated, with its harnesses narrowed and its upstream merges stopped. Nothing was run.

### Type-Delta/t3code — read for ideas

Read at `2638a4e3` (2026-12-02) from a shallow clone of its newest commit only. LICENSE states MIT;
the upstream licence file is retained. A count from the code: 34,034 tracked files and 1,422,610
non-test source lines, with reference/generated paths excluded from the line count.

**What it is.** An optional administrator-installed gateway shares one machine and port, routing
each OS account to its own T3 backend. It is not collaborative tenancy. Windows is a principal
target. Checksummed updates and workspace leases already exist upstream.

**What it adds that none of the four has:**

- Socket ownership identifies members of a privileged loopback helper for joining, leaving and
  updating the shared runtime. (behind a documented setting:
  [`Type-Delta/t3code/apps/server/src/gateway/gatewayHelper.ts`](https://github.com/Type-Delta/t3code/blob/2638a4e3025a19972aa1fa27644c7e01b378ae80/apps/server/src/gateway/gatewayHelper.ts)).
- A standing divergence log rewrites one entry per behavior, records evidence and validation, and
  pairs a sync checklist with a separate migration ledger. (partial: `FORK.md`).

**Nearest in the four:**

- Symphony: shared board people and powers, with recorded upstream imports.
- T3 Code: scoped client sessions, background services and checksummed updates.
- Orkas: shared-project UI is a public-build placeholder, not a working shared backend.
- Paperclip: company tenancy, human memberships and role permissions.

**How it follows its upstream.** Measured on 2026-12-03 against upstream main: 216 commits of its
own, 190 without merges; 1069 upstream commits lacking; last shared commit dated 2026-11-30; newest
merge 2026-12-01. FORK.md prescribes user-requested merges, a divergence log, migration checks,
render comparison and installer checks. The named syncfork skill was not found; release scheduling
does not schedule upstream synchronization. Its additions are both: apps/server/src/gateway and
checkpointing modules, with desktop IPC, web connection settings, contracts and client authorization
edited in place. A reproducible ranking of the most-changed upstream files was not established here.

**What taking it would mean.** Port the account-routing design to Rust; reusing the TypeScript
gateway also requires desktop, web, IPC and authorization integration.

**Verdict: read for ideas**: The divergence log and optional gateway are useful designs; isolated
accounts do not provide shared projects or roles. Nothing was run.

### undertone0809/rudder — read for ideas

Read at `6dde216` (2026-12-02 UTC) from a shallow clone holding 37 commits, all from 2026-11-21 on.
Licence: LICENSE is Apache-2.0; NOTICE says parts derived from Paperclip keep its MIT notice, kept
as LICENSES/MIT-PAPERCLIP. 5,391 tracked files, about 830,000 lines of source, a count from the
code.

**What it is.** A control plane for organisations of agents, begun from an early Paperclip. A Node
server, a React client and a Rust server process taking over the backend (a plan in progress); an
Electron desktop app, a CLI, PostgreSQL (embedded by default; 187 migrations, about 144 tables,
counts from the code). Ten runtime types, among them Claude Code, Codex, OpenCode, Pi and Cursor;
current Paperclip runs more. Kanban issues with an assignee and a reviewer, typed approvals, budgets
per organisation and agent, cost per issue, memory as files. Packaged desktop builds need a hosted
account. In Codex chat runs harness questions never reach a person. Its learning-promotion contract
is written, not built. Its Rust harness transports port what the four do in TypeScript; OpenCode's
is partly unfinished.

**What it adds that none of the four has:**

- A goal contract: an outcome statement with revisions, agent-filed change proposals each bound to
  an approval, and agent-filed results a person accepts or rejects with feedback; runs by default
  (packages/db/src/schema/goals.ts).
- Plugins imported as Codex Plugin packages pinned to an immutable commit, read for skills and MCP
  definitions, with no plugin runtime; runs by default (server/src/services/rudder-plugins.ts).

**Nearest in the four:**

- Symphony: asks and per-person queues; Claude Code, Codex and Pi in terminals.
- T3 Code: a token budget on a goal; Codex and ACP clients generated from upstream schemas.
- Orkas: a project goal; Claude Code, Codex and ACP sessions.
- Paperclip: goals and session goals; typed approvals; a Reflection Coach whose proposals need
  consent.

**How it follows its upstream.** Measured on 2026-12-03: its history shares no commit with
Paperclip's, so commits without merges, commits lacked and a last shared day cannot be measured;
6,254 is the total default-branch commit count, not a measurement of independent work. NOTICE and
AGENTS.md say only that it began from an early Paperclip; AGENTS.md asks that legacy `paperclip*`
identifiers be renamed compatibly. No file prescribes merging, rebasing or porting; no job or check
does it. Its own code is in both places: folders Paperclip lacks (native/, desktop/, identity/) and
Paperclip's server/, ui/, packages/ and cli/ reworked in place, companies renamed to organisations
by migration 0048. Paperclip's newer decision queues, reflection coach, skill version history and
adapters are absent; taking them would be a port, not a merge.

**What taking it would mean.** The Rust transport crates (Apache-2.0, no database code) could go
into the Symphony's Rust server with a permission supervisor, OpenCode's paths finished and upkeep
per pinned harness release. The rest is Paperclip's earlier schema mid-rewrite.

**Verdict: read for ideas.** This project received 0/3 votes as a rival for one part and 0/3 as an
addition to the four together. 1 of the three judgments on the first question and 0 on the second
were marked borderline. the goal contract and the plugin import pinned by commit are its distinct
ideas; its Rust transports are worth reading for a Rust server. No shared history was measurable and
no upstream-following procedure was found. Nothing was run. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### Yarden-zamir/t3code — read for ideas

Read at `bb864bce` (2026-12-03) from a shallow clone of its newest commit only. LICENSE states MIT;
the upstream licence file is retained. A count from the code: 34,763 tracked files and 1,497,886
non-test source lines, excluding reference/generated paths from the line count.

**What it is.** The native T3 server and clients remain the executor. Fork scripts track adopted
upstream PR heads, guard migration IDs and prepare deterministic conflict repairs. Merge/repair
agents are described as machine-local scheduled tasks; their task definitions and live execution
were not inspected. Machine grants depend on external kitshn.

**What it adds that none of the four has:**

- Adopted upstream PR heads are tracked in a manifest; sync merges changes, drops merged PRs, and
  stops on closed-unmerged PRs, untracked targets or conflicts. (partial:
  `scripts/fork-adopted-prs.ts`).
- CI-wired migration checks prohibit fork-only upstream IDs. Separately invoked repair tooling
  covers generated files and fork test selection. (CI guard/default; repair/manual:
  `scripts/fork-check-migrations.ts; .agents/skills/fork-repair/scripts`).

**Nearest in the four:**

- Symphony: task orchestration, decision cards and recorded upstream imports.
- T3 Code: the inherited chat, diff, desktop, provider adapters and delegated threads.
- Orkas: named specialist agents, delegation and reflective memory.
- Paperclip: agents, task governance, decision queues and shared workspaces.

**How it follows its upstream.** Measured on 2026-12-03 against upstream main: 2588 commits of its
own, 1409 without merges; 9 upstream commits lacking; last shared commit dated 2026-12-03; newest
merge 2026-12-03. docs/fork/operations.md prescribes merge-only PRs, small hooks and separate fork
tests. fork-agents.md defines conflict order and escalation. CI failure notification is implemented,
but the scheduled tasks are not shipped. Measurement head `fa6902af` differs from source pin
`bb864bce`. Its additions are both: apps/server/src/fork and fork scripts/components/contracts, with
sidebar, terminal and orchestration hooks in upstream files. A reproducible whole-tree line-change
ranking was not established here.

**What taking it would mean.** Use migration policy, adopted-PR manifest and repair contracts as
designs; machine-grant code also requires kitshn.

**Verdict: read for ideas**: Read the fork maintenance toolkit; no board, persistent-agent memory,
shared-user product model or task-cost layer is added. Nothing was run.

### YmSaki/t3codeJP — read for ideas

Read at `ce3dbb9a` (2026-12-03); a clone of its newest commit only (shallow). LICENSE states MIT;
the upstream T3 Code notice is retained. Counts from code: 33,588 tracked files; 1,319,488 source
lines, excluding reference repositories, third-party licences, tests/scenarios, fixtures,
declarations, generated schemas and lock files. Blank lines and comments are included.

**What it is.** a fork of T3 Code that adds repository-group PM dispatch and size-bounded worker
briefs. The PM layer delegates through upstream T3 tools. Pending questions and PM context injection
are unwired; worklog cost completeness is not established. No persistent named agents, multi-person
model or governed memory was found.

**What it adds that none of the four has:** - Resolve a worker’s repository by role within an
allowed group and refuse unresolved or ambiguous targets; runs by default
(`packages/shared/src/pmGuard.core.ts`). - Trim a worker brief section by section to a size budget
and report which context was dropped; runs by default (`packages/shared/src/workerBrief.core.ts`).

**Nearest in the four:** Symphony: Orchestrator slots (work-in-progress cap)
(`sym:board-agents.slots`); T3 Code: Delegated tasks (agent starts child agents)
(`t3:t3-orch-exec.delegated-tasks`); Orkas: Commander dispatch to agents
(`ork:agents-commander.commander-dispatch`); Paperclip: Pause, resume, terminate and delete
(`pc:agents-org.lifecycle`).

**How it follows its upstream.** Measured 2026-12-03 on the default branch: 282 own commits (208
excluding merges), 3254 upstream commits lacking; last shared commit dated 2026-11-21; newest merge
2026-12-03. not stated. No written procedure confirmed. both: PM, worklog and MetaProject modules
plus shared pure helpers; core RPC, migrations and orchestration files also change. Ranking of
changed upstream files was not independently reproduced.

**What taking it would mean.** The designs could inform the fusion; code depends on this fork’s
TypeScript contracts and store. A Rust/PostgreSQL backend would require rewriting the integration.

**Verdict: read for ideas**: Read the dispatch guard and bounded brief builder; do not treat the
calendar as a verified cost ledger or the PM view as a full task board. Nothing was run.

## Known from the README

The 148 projects of this family known from repository facts and their README only. A verdict here is
a lead, never a finding, and what a row says a project does is what its README says.

### Worth a look or a watch

| Repository | Licence, language, stars, activity dates | What its README says it does | What it might add | Verdict |
|---|---|---|---|---|
| threadlines/threadlines | MIT; TypeScript; 53 stars; pushed 2026-12-02; default-head commit 2026-12-02 | a development environment begun as a fork of T3 Code that keeps conversation, a live browser, files, terminal and source control together | its README says: a second agent added to a thread to check the first, and token and cost dashboards read from agents' transcripts and merged across machines | **README worth a look**: one idea for mutual review and cost, a checking agent inside the same thread and usage merged across machines |
| issuelt/t3code | LICENSE at HEAD: MIT License, identical to the upstream's LICENSE file.; TypeScript (apps/server, apps/web, apps/desktop, packages/*); 2 stars; pushed 2026-12-03; default-head commit 2026-12-02 | a fork of T3 Code that publishes nightly builds and, by its documents and commits, adds a Decisions view, a Home agent, an auto-fallback for runs and agent skills for building and deploying, and carries open upstream pull requests before they merge. | Its documents describe a Decisions list (docs/user/decisions.md) gathering the approvals, questions and decisions agents leave with a t3_user_decision tool across every thread and connected environment, answered in one place, and a Home agent thread per server acting across projects (docs/internals/home.md); the Symphony already keeps a decision queue. | **README worth a look**: a queue of decisions for a person inside T3 Code, an idea for the Symphony's queue though not a capability the four lack, and a ledger of carried upstream pull requests checked weekly for drift. |
| vardior/t3code | LICENSE at HEAD: MIT License, identical to the upstream's LICENSE file.; TypeScript (apps/server, apps/web, apps/desktop, packages/*); 2 stars; pushed 2026-12-03; default-head commit 2026-12-03 | a fork of T3 Code that adds Bots: long-running agents, each in one home thread, with a charter and schedules, which its README (.github/README.md) and docs/user/bots.md describe; the rest is the upstream's. | Its documents describe named bots defined by a folder with bot.json and charter.md (a job: line routes messages to the right bot), schedules whose check command wakes a bot only when it prints something, worker threads, and open items: questions with suggested and recommended answers and a stated default, answerable from a phone notification. | **README worth a look**: named agents with their own instructions and a list of questions waiting on a person, at a lighter depth than CarsonJF/t3code's (no memory, scope, permissions or several people); Orkas and the Symphony already bring both. |
| AvenYQ/Evie | LICENSE at HEAD: MIT License, identical to the upstream's LICENSE file; its packages/tasks-* folders carry their own LICENSE (MIT) and a NOTICE.; TypeScript (apps/server, apps/web, apps/desktop, packages/*); 0 stars; default-head commit 2026-12-02 | a fork of T3 Code that renames it Evie for macOS, with its own theme and a tasks feature; its README is still the upstream's and its documents, in Chinese, are under docs/evie/. | Its packages/tasks-server, tasks-web and tasks-contracts add a task board with task agents, scheduled automations, bots, instruction updates and an inbox, which its NOTICE says are copied and renamed from krl-gr/upcomputer; its documents describe a method of following built so the daily automatic merge does not conflict. | **README worth a look**: the board is krl-gr/upcomputer's, so its own contribution is the method of following, a daily merge of the upstream nightly with rules that keep conflicts to hook lines. |
| boroworx/iskra | LICENSE at HEAD: MIT License; the fork kept the upstream's copyright line and added one of its own, the only change to the file.; TypeScript (apps/server, apps/web, apps/desktop, packages/*); 0 stars; default-head commit 2026-09-13 | a fork of T3 Code that renames it Iskra and, by its design documents, reshapes it as a Discord-like orchestrator: projects as servers, agents as users, channels by concern and a board of features; all its commits are of 2026-09-13. | Its design (docs/iskra/iskra-concept.md, iskra-spec.md) describes agents as files in the repository (.iskra/agents/NAME.md with role prompt, model, permissions), channels starting read-only runs, cards with a worktree, spec and decision log whose status is derived, one list of what waits on the person, and a track record per agent; its commits add channels and derived-status cards. | **README worth a look**: its design matches several needs (agents defined in git with permissions, a board, a decision log, a waiting list), but the code is one day's work, unmoved since 2026-09-13. |
| atormo/t3code | LICENSE at HEAD: MIT License, identical to the upstream's LICENSE file.; TypeScript (apps/server, apps/web, apps/desktop, packages/*); 0 stars; default-head commit 2026-12-03 | a fork of T3 Code that, as a personal macOS build, adds sidebar folders and spaces, a kanban board of every thread, a skills panel and notes; its FORK.md, in Spanish, documents how it stays current. | Its FORK.md describes following in which an agent folds in the updates: a macOS service fetches the upstream periodically and notifies past a threshold, Check for Updates runs scripts/fork/sync-upstream.sh, and on conflicts or failing checks it offers to open Claude Code to fix them following FORK.md; a table lists each feature's code and hooks, each tested in scripts/fork/check.sh. | **README worth a look**: its features are personal views, but its documented update loop is an example of keeping up with an upstream by having an agent fold in its updates. |
| a-mart/t3code | LICENSE at HEAD: MIT License, identical to the upstream's LICENSE file.; TypeScript (apps/server, apps/web, apps/desktop, packages/*); 1 stars; default-head commit 2026-12-01 | a fork of T3 Code that follows the upstream nightly releases with a few additions documented in fork/README.md: secrets for agents from Bitwarden, and skills and instructions for every host from one repository. | Its fork/README.md describes agents using passwords, tokens and SSH keys from Bitwarden through a secure_bash tool without seeing them, and every host pulling one fleet repository that links its skills into each harness's folders, with shared and per-host instructions; also a table of extension seams naming where fork code goes for each kind of addition. | **README worth a look**: skills shared across hosts and harnesses and its extension-seam table are ideas for keeping a fork in step; the additions themselves are small. |
| DarkEden-coding/t3code-old | LICENSE at HEAD: MIT License, identical to the upstream's LICENSE file.; TypeScript (apps/server, apps/web, apps/desktop, packages/*); 0 stars; default-head commit 2026-11-24 | a fork of T3 Code that, under the upstream's README, adds command watchers (a scheduled task polling a command and running its prompt when the output changes) and fork releases; its name ends in -old, and whether DarkEden-coding/t3code succeeds it is unconfirmed. | Its .github/workflows/fork-sync.yml describes a nightly job that mirrors the upstream, merges its newest nightly, and on conflicts runs Claude Code headless with .github/fork/resolve-conflicts.md, resolving them against .github/fork/FORK_CHANGES.md, validating, making one attempt to fix failures, then landing or opening a sync-blocked issue. | **README worth a look**: its workflow automates what they want, an agent folding in upstream updates against a written list of the fork's changes; its own features are small. |
| DamilolaAlao/coda | LICENSE at HEAD: MIT License; the fork kept the upstream's copyright line and added one of its own, the only change to the file.; TypeScript (apps/server, apps/web, apps/desktop, packages/*); 0 stars; default-head commit 2026-09-20 | a fork of T3 Code that renames it Coda, with a hosted instance, a Hermes harness and a one-container deployment on Zerops; its history shares no commit with the upstream's branch. | Its documents (docs/internals/session-data-isolation.md, docs/operations/hosted-zerops.md) describe a hosted shared server where each GitHub account is a private occupant: snapshots, search, streams, file, git and terminal calls see only that account's projects and threads, with a per-occupant SQLite replica for backup and export; also a Hermes provider. | **README worth a look**: several people on one hosted server, each seeing only their own work, with the isolation model stated plainly, bears on several people and cloud running; newest commit 2026-09-20, provider processes not isolated. |
| munimtechnologies/mtcode | LICENSE at HEAD: Apache License, Version 2.0; its NOTICE file says upstream's MIT text is kept beside it as LICENSE-MIT.; TypeScript; 11 stars; pushed 2026-12-03; default-head commit 2026-12-03 | a fork of T3 Code that a company publishes as a self-updating signed desktop app. Its README lists computer use in the user's browsers and desktop, a live view of a thread's machine, agent-chosen computers, a plugin marketplace, a skills manager and an advisor model. | Its documents describe a merge procedure (docs/internals/mt-fork-merges.md) whose script greps each fork feature's call site and fails listing what a merge dropped, and its README describes an in-app page ranking upstream's latest release and open pull requests for porting into a worktree. Its README also describes agents starting tasks on other machines. | **README worth a look**: its written merge method and upstream-tracking page are ideas for keeping a T3 Code fork in step; its other additions (computer use, themes, desktop extras) add nothing to the owner's needs beyond T3 Code. |
| shuv1337/s2code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc., the same file as upstream's.; TypeScript; 2 stars; pushed 2026-12-03; default-head commit 2026-12-02 | a fork of T3 Code that, its README says, removes analytics, fingerprinting and crash reporting, and publishes nightly desktop builds, an npm CLI and an iOS and Apple Watch beta. It can deploy its own Connect relay on Cloudflare Workers. | Its documents describe an upstream sync with written thresholds that open a sync pull request, a preflight script that writes a work order, stages mechanical resolutions and runs a gate, conflict buckets each with an invariant to keep, and a record of each sync's conflicts, model spend and review rounds. Also a self-hostable relay and cross-project task delegation. | **README worth a look**: its written sync method, with thresholds, buckets with invariants and a gate, is an idea for following an upstream; of the rest, only its own relay bears on running on own infrastructure. |
| amontlabs/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc., the same file as upstream's.; TypeScript; 0 stars; default-head commit 2026-12-02 | a fork of T3 Code that follows each stable T3 Code release and publishes Apple Silicon builds. Its README describes several Claude accounts used in turn, agent aliases on several providers with fallbacks, Antigravity sessions with the user's MCP servers, and per-account limits. | FORK.md describes an hourly workflow that merges the newest stable upstream tag, confines conflicts to listed seams with line budgets checked by a guard, hands conflicts and red checks to headless Claude Code with a cost cap per step and tokens and cost in the run summary, and warns in the sidebar while a stuck sync is open. | **README worth a look**: seams with line budgets, a cost cap per agent step and a stuck-sync warning are written ideas for following T3 Code by agent; its 'agents' are model aliases without instructions or memory. |
| brunosag/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc., the same file as upstream's.; TypeScript; 0 stars; default-head commit 2026-12-03 | a fork of T3 Code that its maintainers deploy on a VPS from each push, with a Linux desktop build and an Android app; its README is still upstream's. Its commits add a limits hub with pooled accounts, read-aloud and dictation, and Colab compute tracking. | FORK.md describes a ledger of retained changes, each a behavioural invariant tied to a test in scripts/fork-check.sh so a merge that breaks one fails, upstream merges through a review worktree with a database backup when migrations arrive, and a deploy workflow that stages the server without restarting running agents. | **README worth a look**: its ledger of retained changes, each tied to a test, is a written idea for following an upstream; its features (limits, voice) are personal and add nothing to the owner's needs. |
| redwolf2019/AgentVela | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc., the same file as upstream's.; TypeScript; 3 stars; pushed 2026-12-02; default-head commit 2026-12-02 | a fork of T3 Code that renames and rebrands it, with its own self-hosted relay in place of T3 Connect and upstream's telemetry and quota polling removed. Its commits add chat translation, a Git history review window, offline developer tools and local usage statistics. | Its runbook describes selective porting: merging a pinned, audited upstream SHA in one merge commit, fully or with only reviewed fixes ported, while recording the deferred range so the merge base stays true, plus a checklist of upstream areas stripped each time. Its commits add local usage statistics priced from a public LiteLLM table. | **README worth a look**: selective porting that keeps the merge base true while deferring most upstream commits is a written idea for following an upstream; its self-hosted relay bears a little on own infrastructure, the rest is rebranding. |
| chhoumann/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc., the same file as upstream's.; TypeScript; 1 stars; pushed 2026-12-03; default-head commit 2026-12-03 | a fork of T3 Code that adds sandboxes: isolated environments each running a T3 Code server, created on Boat in the cloud, in local Docker or through a custom command driver. A fleet hub connects self-hosted machines; its README is still upstream's. | docs/user/sandboxes.md describes running a thread in a cloud or Docker sandbox, a custom command driver over JSON on stdio as a seam for any sandbox host, per-project sandbox templates and a GitHub App signing each sandbox in. Paperclip runs in Docker as a whole; none of the four starts a sandbox per thread. | **README worth a look**: sandboxes per thread through a driver seam bear on the owner's cloud need and are described in docs/user/sandboxes.md; the survey reads sandbox runtimes in code, so the idea is worth a line. |
| Dylan-Grinboju/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc., the same file as upstream's.; TypeScript; 1 stars; pushed 2026-11-29; default-head commit 2026-11-29 | a fork of T3 Code that its maintainers publish as their own Mac and Windows releases, with sidebar and thread-group changes, Peek for file references, Jira previews on task cards and a review inbox for bot work; its README is still upstream's. | FORK.md describes a default of 'no' to fork features (five questions before any code), behaviour-changing features behind toggles, upstream edits kept as small hooks, and an in-app Fork settings page listing every fork feature. | **README worth a look**: a default of 'no' to fork features and an in-app list of them with toggles are written ideas for keeping a fork small; its features are personal and add nothing to the owner's needs. |
| Jarne47/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc., the same file as upstream's.; TypeScript; 1 stars; pushed 2026-12-02; default-head commit 2026-12-02 | a fork of T3 Code that adds sidebar changes and fixes and publishes matching Windows and Mac releases with their own data folder and updater. | FORK.md describes using T3 Code's own scheduled tasks to keep the fork in step: an agent in its own thread and fresh worktree merges the newest upstream nightly tag, resolves conflicts keeping fork behaviour, runs a fork check, builds and publishes, and stops before pushing when a conflict needs a person. | **README worth a look**: using T3 Code's own scheduled tasks to have an agent fold in upstream updates is a written idea the owner can take; its other features are personal and add nothing to the owner's needs. |
| Errantial/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc., the same file as upstream's.; TypeScript; 0 stars; default-head commit 2026-10-26 | a fork of T3 Code that, its README says, turns a project's threads into persistent 'citizens' with a stable identity, lineage, bounded shared context, notes and passive correspondence, with a chronicle in settings; it is off by default and scoped to one project. | Its README describes thread identities that survive provider and session changes, notes and messages shared between agent threads without waking them, and a bounded history per project. Orkas has named agents; none of the four gives T3 Code threads a lasting identity and correspondence. | **README worth a look**: named agent threads with their own notes bear on the owner's named-agent and memory needs, but it has no commit since 2026-10-26 and lags far behind upstream; a new release would change that. |
| htylim/t3code | LICENSE at HEAD states the MIT License, the same file as T3 Code's, unchanged; TypeScript; 2 stars; pushed 2026-12-01; default-head commit 2026-11-30 | a fork of T3 Code that brands its desktop app H3 Code and, by its commits, changes the sidebar and workspace (snoozed threads, shelves, side-chat citations, several app windows, worktree folder names) with telemetry off; its README is upstream's. | Its docs/fork folder describes a written method for following T3 Code: a runbook an agent follows to fold in upstream, pinning source and target commits, checking a matrix of fork features and deciding each upstream change by intent, plus fork guidelines, a feature registry with merge log and release notes. | **README worth a look**: its features are personal interface changes, but its runbook for an agent folding in T3 Code updates is a method that could be reused for following an upstream project. |
| JStaRFilms/Takomi-Code | LICENSE at HEAD states the MIT License, the same file as T3 Code's, unchanged; TypeScript; 1 stars; pushed 2026-11-27; default-head commit 2026-11-27 | a fork of T3 Code that, by its README and commits, integrates Takomi/Pi (packages/takomi-pi-host) and ships its own Windows, Android and npm releases; its docs/tasks folder holds task files of orchestrated agent sessions. | Its repository holds an agent skill for following T3 Code with a reusable weekly prompt, and session task files that record each upstream migration with a parent agent reviewing the staged result before the commit; a possible pattern for an agent folding in upstream updates. | **README worth a look**: Pi is already a T3 Code harness, so its features add little; its agent-run upstream migration skill and recorded migration sessions are a method worth a line. |
| bpdev97/tangent | LICENSE at HEAD states the MIT License, the same file as T3 Code's, unchanged; TypeScript; 0 stars; default-head commit 2026-11-22 | a fork of T3 Code that packages it as Tangent, a personal distribution for macOS, iOS and servers, adding by its commits a Hermes Agent provider, a self-hosted push relay and shared MCP servers for every provider; its README is upstream's. | Its FORK.md describes Hermes Agent as one more harness, through its TUI gateway, and a rebased-stack method for following upstream: one commit per feature with a Fork-Feature trailer, fork code in new files with marked hooks, and a script checking that every commit belongs to a feature. | **README worth a look**: one more harness and a rebase-stack method for following upstream, both shown in FORK.md; the method differs in design from the merge-based ones of other forks found. |
| cramt/t3code | LICENSE at HEAD states the MIT License, the same file as T3 Code's, unchanged; TypeScript; 0 stars; default-head commit 2026-12-02 | a fork of T3 Code that keeps a ledger of every file it changes and adds, by its commits, Android features (car mode, managed servers), trust between servers on a tailnet, a sender label for shared chats and two new kinds of scheduled task. | Its FORK.md describes upstream-triggered scheduled tasks, firing once per new upstream head so an agent runs the sync, and tasks run only when provider quota is ahead of pace. It also labels each message in a shared chat with a self-reported name, without accounts or permissions. | **README worth a look**: its upstream-triggered task is the nearest thing among these forks to an agent folding in upstream updates on its own; its several-people support is a self-reported label only. |
| alihussainiF1/tripp | LICENSE at HEAD states the MIT License, the same file as T3 Code's, unchanged; TypeScript; 0 stars; default-head commit 2026-11-06 | a fork of T3 Code that, by its README and spec, packages it as a Grok Bot style app: named Bots with a job, standing instructions, memory and routines, each a T3 Code project; its commits are a small web layer made in one day. | Its docs/tripp/SPEC.md describes a mapping of named agents onto T3 Code: a Bot as a project folder with bot.json, AGENTS.md, CLAUDE.md and MEMORY.md, routines as scheduled tasks, Bot-to-Bot handoff through thread MCP tools and a primary Bot as the home screen. | **README worth a look**: its spec writes down how named agents 'like a Grok Bot does it' map onto T3 Code; its commits are a thin layer, quiet since 2026-11-06. |
| AymanAhsan/t3code | LICENSE at HEAD states the MIT License, the same file as T3 Code's, unchanged; TypeScript; 0 stars; default-head commit 2026-10-30 | a fork of T3 Code that adds a Team hub: by its docs, a small hub server (apps/hub) shares coordination updates between teammates while each person's agents and code stay on their own machine. | Its docs/user/team-hub.md describes invites and members, presence, repository paths each teammate owns, a contract agreed before an agent hands work into another teammate's area, suggested tasks accepted into a local agent thread, and completion and reopening through MCP tools: several people in a federated form, not one shared instance. | **README worth a look**: it bears on several people and on handing tasks between people's agents, federated rather than one shared instance; its docs show the idea, its commits are small and quiet since 2026-10-30. |
| morrowbyte/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc.; identical to the upstream LICENSE; TypeScript; 1 stars; pushed 2026-11-18; default-head commit 2026-11-18 | a fork of T3 Code that, by its README, keeps its agent server and clients and adds charts, timelines and diagrams streamed into threads, activity summaries, remote environments with a browser and device panel, and voice experiments, with nightly builds of its own. | Its README describes attention surfaces for questions and approvals, delegation over MCP, and a desktop voice assistant ('Jarvis') that hands work to durable threads and cannot approve its own requests. Its files add a scheduled job that merges upstream's nightly and opens an issue on conflict. | **README worth a look**: its attention surfaces for questions and approvals, delegation to durable threads, and scheduled upstream merge bear on a decision queue and on following upstream; the rest is conversation display and platforms. |
| Andrey170170/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc.; identical to the upstream LICENSE; TypeScript; 0 stars; default-head commit 2026-12-02 | a fork of T3 Code that builds and publishes its own packages through Forgejo and carries small server and client fixes. Its README is upstream's. | Its commits add .agents/skills/upstream-sync/SKILL.md, a written method for an agent to fold upstream into a fork: a scout report from a scratch worktree (files changed on both sides, fork patches made redundant, migration ledger, typecheck and tests), a stop for a person's approval, then the merge and a release. | **README worth a look**: its own features are personal, but its upstream-sync skill is a repeatable method for an agent to fold in upstream updates, with a gate where a person approves, which the owner could copy. |
| fcakyon/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc.; identical to the upstream LICENSE; TypeScript; 1 stars; pushed 2026-12-03; default-head commit 2026-12-03 | a fork of T3 Code that keeps bug fixes and provider improvements (Antigravity sessions, usage limits, approval details) on top of upstream, which by its README takes no outside pull requests, and publishes nightly builds from its own release feed. | Its commits add .agents/skills/fork-nightly/SKILL.md and fcakyon-changelog.md: a changelog kept to active fork-only patches, removed when upstream merges or supersedes them, merges in a temporary worktree, an audit of incoming upstream commits even without conflicts, and standards for upstream pull requests. | **README worth a look**: its patches alone would not add to the owner's needs, but its way of following upstream (main mirroring upstream, a nightly branch carrying only listed patches, a scheduled agent sync with review) could be copied. |
| BenTheTacoMan/ben-code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc.; identical to the upstream LICENSE; TypeScript; 0 stars; default-head commit 2026-11-08 | a fork of T3 Code that, by its README, packages a macOS app with a board of threads, a project sidebar with Planner and Merge manager agents, and a nightly notes job. | Its README describes a board derived from live thread state, a read-only Planner whose permissions deny edits and destructive commands, and a Merge manager that ships work and fixes CI. It describes ben/dream_notes.py distilling recent sessions nightly into notes on decisions, lessons and open work. | **README worth a look**: its board for agents, a named Planner with its own permissions, and a nightly 'dreaming' job distilling decisions and lessons map onto needs the owner named; its README and one script show them. |
| MiaAI-Lab/m3code | pushed 2026-11-30; default-head commit 2026-11-28 | a fork of T3 Code that, by its README and commit subjects, prioritises local model servers, with inference queues and fallback, an isolated plugin host, a Vikunja issue-tracker integration and an agent-run upstream merge workflow. | Its documented upstream workflow could inform following T3 Code: failed merges go to Claude Code under a fixed prompt, with a protected-files list and invariants checks. Its other described features favour local models and issue-tracker integration. | **README worth a look**: its described agent-run upstream sync, protected-files list and invariants check bear on following upstream; the feature set itself focuses on local models. |
| cheruvian/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc.; the same as upstream's (not changed); TypeScript, with a JavaScript package (packages/credential-broker); 0 stars; default-head commit 2026-12-01 | a fork of T3 Code that adds packages/credential-broker, which its README describes as approval-gated Bitwarden credentials for agents with grants, expiry and output suppression, plus agent-controlled Chrome profiles and spoken replies. | Its README describes scoped approvals of what an agent may use: an agent asks for a login for a site and a command, a person approves a grant scoped to a thread, project or environment, and the broker runs the command with temporary credentials; grants can be revoked. | **README worth a look**: its credential broker is an idea for agents' permissions and a person's approvals, and its short upstream-sync agent command a second; neither touches boards, several people or cost. |
| DanielGGordon/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc.; the same as upstream's (not changed); TypeScript, as upstream; 0 stars; default-head commit 2026-12-02 | a fork of T3 Code that adds keeping Claude's prompt cache warm or compacting it, header meters for tokens, spend estimate and plan usage, a tile wall of live chats, a touch and car layout with voice input, and two-factor sessions. | Its UPSTREAM_DIVERGENCE.md is a written log of upstream syncs, a way of following an upstream, which the owner wants. Its spend estimate is a header readout, not cost per task. | **README worth a look**: its dated log of each upstream sync (review point, pulled, skipped and why, standing policies) is a plain written way to follow T3 Code; its features are personal conveniences. |
| EvilBorsch/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc.; the same as upstream's (not changed); TypeScript, as upstream; 1 stars; pushed 2026-12-03; default-head commit 2026-12-03 | a fork of T3 Code that adds always-visible usage-limit rings, 't3 .' to open a folder in the desktop app, providers contacted only on demand, a choice of tool groups for agents and telemetry off by default, and publishes its own desktop builds. | Its diff_with_master.md is a handoff document of the fork's whole delta from upstream, which it says is written so a human or an LLM can continue, kept current at each upstream merge, with a list of what upstream absorbed so nobody adds it again. | **README worth a look**: its handoff document of the fork's delta, kept per merge with a do-not-re-add list, is a written way of following T3 Code; its features are personal conveniences. |
| armiiin-jp/t3code | The saved search record identifies the root LICENSE as MIT License. The check did not reopen its bytes at 95955148.; TypeScript, as upstream; 0 stars; default-head commit 2026-12-03 | a fork of T3 Code that adds the GapCode provider with its own accounts and usage, plus small UI changes such as composer motion and right-to-left text; an agent skill (publish-me) publishes its Windows and Linux CLI builds. | Its repository keeps an inventory of the fork's custom changes beside the code, reviewed at each sync, and a scheduled workflow merges upstream automatically. | **README worth a look**: its own additions are personal, but its way of following upstream is written and repeatable: a kept inventory of custom changes with a recorded baseline, and a scheduled upstream merge. |
| brytay04/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc.; the same as upstream's (not changed); TypeScript, with shell scripts under fork/; 0 stars; default-head commit 2026-11-09 | a fork of T3 Code that adds a per-thread Claude account picker, capacity routing, prompt suggestions and named sets of projects in the sidebar; its builds reach its maintainers' machines through a mirror on a private network. | Its workflow and scripts describe a nightly upstream merge that checks the fork's features and publishes a release, and, when the merge fails, a headless Claude agent that tries to repair it on a branch and opens a GitHub issue when it gives up. | **README worth a look**: its nightly merge with an agent that repairs a failed merge is the owner's aim on a small scale, though the measurement shows no merge since it was set up, so success is unconfirmed. |
| DerpcatMusic/z3-code | The saved search record identifies the root LICENSE as MIT License. The check did not reopen its bytes at 1aef4ab5.; Rust (native/zeron) beside upstream's TypeScript; 0 stars; default-head commit 2026-10-12 | a fork of T3 Code that its README describes as a native Linux client, Zeron's Rust interface vendored in native/zeron, on T3 Code's orchestration backend, reusing a running local T3 server or starting one headless. | Its README describes a native desktop client on T3 Code's server, following two upstreams, and a daily report of what upstream changed against the fork's feature coverage, with a scheduled local agent that may port features. | **README worth a look**: its daily check of the adapter against T3's nightly API, pinned upstream commits and an agent that may port features are an idea for following upstream; the fork is small and idle since 2026-10-12. |
| what1f/t3kanban | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc.; the same as upstream's (not changed); TypeScript, as upstream; 31 stars; pushed 2026-09-10; default-head commit 2026-09-10 | a fork of T3 Code that its README describes as a task-first workspace: a thread and a task are one unit with a goal, status, agent run and review trail, shown as a board or list, with an email-style inbox of each task's latest result. | Its README describes a task board across all projects inside T3 Code where task and thread are one record (Todo, In Progress, In Review, Blocked, Done), an inbox of results, questions and approvals for the person, and agents that keep their own task's description and status current. | **README worth a look**: a board inside T3 Code is what the fusion needs and its README shows the idea plainly, but the addition is small and idle since 2026-09-10; Codeseys-Labs/t3factory goes deeper on the same need. |
| devuterian/t3code-korean | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc.; identical to the upstream LICENSE; TypeScript; 1 stars; pushed 2026-12-01; default-head commit 2026-12-01 | a fork of T3 Code that makes an unofficial Korean edition, with about 4,400 translated strings and upstream pull requests its maintainers picked; its commits add image and video region citations and a few sidebar and chat changes. | Its documents describe a ledger, docs/korean-fork/upstream-prs.json, recording for each candidate upstream pull request the day it was asked, a yes or no decision by a person and the day answered: a small queue of decisions about what to fold in from upstream. | **README worth a look**: mostly a translation, but its documents hold an agent-run weekly way of following upstream and a ledger of yes-or-no decisions on upstream pull requests, an idea for following T3 Code. |
| davidlokus/t3code-lmx | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc.; identical to the upstream LICENSE; TypeScript; 0 stars; default-head commit 2026-12-03 | a fork of T3 Code that its maintainers call T3 Lab (Extend), a personal fork with its own desktop identity, an Oh My Pi (OMP) provider, quota views and a read-only AutoSwarm observer panel; its rules are in FORK.md, written in Chinese. | Its fork documents describe a layout for following upstream that could be copied: a mirror branch, an integration branch, a ledger of every sync and every lasting divergence, and sync lessons in LESSONS.md, with rules seen at least twice promoted to FORK.md, as one commit says. | **README worth a look**: the fork itself is personal, but its fork documents describe a layout for following upstream worth copying: mirror and integration branches, a ledger of syncs and divergences, lessons promoted to rules. |
| LingXiFox/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc.; identical to the upstream LICENSE; TypeScript; 1 stars; default-head commit 2026-11-24 | a fork of T3 Code that rebrands it as LingXi T3, a personal edition with its own desktop identity, update channel and signed multi-channel releases, a DeepSeek Harness ACP provider and a theme; all its own commits are from one day. | Its workflows describe following upstream by rebasing rather than merging, with a risk score on each upstream change and an approval step before a high-risk candidate is applied. | **README worth a look**: it follows upstream by rebasing, with a risk score and an approval step written as workflows, a different way from the merging forks; whether the job runs is not confirmed. |
| uiliugang/t3code | LICENSE at HEAD states the MIT License; identical to the upstream's LICENSE file; TypeScript; 2 stars; pushed 2026-12-03; default-head commit 2026-12-03 | a fork of T3 Code that its README, in Chinese, aims at multi-repository work and the internal development flow of the company Meituan, adding a requirements board, multi-repository workspaces, skills management, BYOK model setup and its own macOS, Linux and Android builds. | Its documents describe a requirements board inside T3 Code (kanban or list) over local work items, GitHub Issues and an internal tracker, linked to branches; workspaces of up to 16 repositories with one worktree each; and skills management shared across harnesses. Most of the rest serves one company's internal tools. | **README worth a look**: its documents show a read-only, rules-driven upstream sync plan classifying each upstream commit as sync, skip, optional or partial, and a requirements board linked to branches; most else serves one company's tools. |
| D3SOX/t3code | LICENSE at HEAD states the MIT License; identical to the upstream's LICENSE file; TypeScript; 0 stars; default-head commit 2026-12-02 | a fork of T3 Code that its README says stays in sync with upstream and adds message queue, image, notification, pull-request-watch and sidebar changes, and publishes nightly Android and Arch Linux packages. | Its repository describes a six-hourly upstream sync that merges on green checks, a README kept as the list of the fork's own changes and pruned when upstream adopts one, and agent wake-ups on pull request reviews and CI. | **README worth a look**: its features are personal, but its way of following upstream bears on folding in updates: a six-hourly pull request from upstream main, merged once checks pass, and a README listing only fork changes. |
| Control-Plane-Apps/control-plane | LICENSE at HEAD states the MIT License; identical to the upstream's LICENSE file; TypeScript; 0 stars; default-head commit 2026-12-02 | a fork of T3 Code that its README says has a cleaner interface, a Cursor-style sidebar and signed Mac builds; its newest commits let a user pick which Claude account and plan each machine and role uses. | Its repository describes a weekday upstream merge pull request labelled by scripts/classify-upstream-sync.ts as infra only, mixed (shared runtime or contracts) or UI; its commits add Claude plan ownership synchronised over machine links. | **README worth a look**: its features (interface restyle, Claude account and plan selection across machines) are personal; its follow method bears on folding in updates: a weekday upstream merge pull request labelled by a classifier. |
| NeilTheFisher/t3code | LICENSE at HEAD states the MIT License; identical to the upstream's LICENSE file; TypeScript; 1 stars; pushed 2026-11-28; default-head commit 2026-11-27 | a fork of T3 Code that its README describes as a stack rebased onto upstream, adding richer work logs, inline file diffs, scalable thread history, provider switching mid-thread, Gerrit diff scopes and a commit history screen. | Its README and AGENTS.md describe a rebase discipline in which named capability groups are invariants checked by tests after every upstream rebase; its README lists inline file diffs and provider switching mid-thread, bearing on the diff view and several harnesses. | **README worth a look**: its features are personal, but it writes down a rebase method bearing on folding in updates: feature groups as rebase invariants, a backup ref, git range-diff, focused tests and a browser smoke test. |
| BeFeast/t3code | LICENSE at HEAD states the MIT License; identical to the upstream's LICENSE file; TypeScript; 0 stars; default-head commit 2026-10-15 | a fork of T3 Code that its README says is a public GitHub mirror of a fork kept on a Forgejo server; it adds sidebar sub-project tags, host and link context for the agent, Linux editor deep links and Forgejo CI. | Its repository describes a nightly rebase with an agent repair lane (.forgejo/workflows/sync.yml, .oklabs/rebase-repair-prompt.md, .oklabs/rebase-repair-schema.json) returning RESOLVED, SKIP or GIVEUP, a rule list of features to keep and retired features never to bring back, and failure alerts. | **README worth a look**: its nightly sync, with an agent repairing rebase conflicts under a written prompt and verdict, matches folding in upstream by agent; this mirror's last commit is 2026-10-15, so the job still running is unconfirmed. |
| crstdr/t3code-overseer | LICENSE at HEAD states the MIT License; identical to the upstream's LICENSE file; TypeScript; 0 stars; default-head commit 2026-10-26 | a fork of T3 Code that its README says adds an experimental Overseer agent to coordinate and supervise a team of coding agents, switched on at server start and gated by capability. | Its README and commits describe an overseer role that delegates work to supervised agents through durable, reserved launches, is woken through recoverable mailboxes with receipts, and has approval notices, wake controls and an oversight panel with role icons; this bears on agents by role and a person's approvals. | **README worth a look**: an Overseer agent delegating to other agents, woken through durable mailboxes, with approval notices and an oversight panel bears on agents by role; 41 commits and none since 2026-10-26 keep it below a sheet. |
| jason5545/t3code | LICENSE at HEAD states the MIT License; the file is identical to the upstream's LICENSE.; TypeScript; 2 stars; pushed 2026-12-02; default-head commit 2026-12-02 | a fork of T3 Code that adds an OMP provider on the Pi driver, a Taiwan Traditional Chinese interface, Tailscale pairing and longer-lived MCP sign-ins, set up for its maintainers' machines; its patches.md records each patch and each upstream sync. | Its patches.md describes a patch ledger kept current with each upstream merge: the upstream baseline, where each patch hooks into upstream files and what upstream has since taken over. Its commits also add one more harness (OMP) sharing the Pi driver and machine-to-machine use over a tailnet. | **README worth a look**: its patches.md is a written way of keeping a fork in step with upstream, which bears on folding in upstream updates; its code (OMP provider, Traditional Chinese, Tailscale pairing) is a personal setup. |
| glowdotjpeg/g3code | LICENSE at HEAD states the MIT License; the file is identical to the upstream's LICENSE.; TypeScript; 1 stars; pushed 2026-11-13; default-head commit 2026-11-13 | a fork of T3 Code that, for personal use on Windows, builds on an upstream redesign PR stack and adds a history importer and a DeepSeek harness configured through the existing ACP adapter; its README is the upstream's. | Its workflow describes a scheduled upstream merge job that turns clean merges into PRs with checks on the merged tree and conflicts into an issue listing the affected files; its commits add a read-only SQLite snapshot importer for existing T3 Code history. | **README worth a look**: its scheduled upstream-merge workflow, with PRs for clean merges and issues for conflicts, is a repeatable way of following upstream; what its code adds (redesign stack, history importer, DeepSeek set-up) is personal. |
| colonelpanic8/t3code | LICENSE at HEAD states the MIT License; the file is identical to the upstream's LICENSE.; TypeScript; 0 stars; default-head commit 2026-12-03 | a fork of T3 Code that, for personal use, assembles its default branch by rebasing a stack of named feature branches onto upstream main, recorded in a manifest, with Nix packaging and F-Droid distribution; its README is the upstream's. | Its commits describe a branch-stack assembly with a provenance manifest (stack-build-info.json, nix/assembly-upstream-release.json naming the upstream release it builds on). Branch names suggest agent profiles, shared server settings and a managed fleet of machines; what those branches add was not read. | **README worth a look**: its branch-stack assembly, each branch rebased onto upstream main and recorded in a manifest, is a repeatable way of following upstream; the assembler tool was not found in the repository. |
| Dede98/t3code | LICENSE at HEAD states the MIT License; the file is identical to the upstream's LICENSE.; TypeScript; 0 stars; default-head commit 2026-12-02 | a fork of T3 Code that, for personal use, adds a usage page, account failover for usage-limited threads, a section for agent-started threads and signed alpha builds; its README is the upstream's. | Its agent skill for upstream syncs describes an inventory of fork behaviour that must survive every upstream integration, with where each lives and when to drop it. Its commits add moving a usage-limited thread to another account of the same harness. | **README worth a look**: its sync skill keeps an inventory of fork behaviour to protect at each upstream integration, a written way of following upstream; its code (usage page, account failover, MCP OAuth) is personal. |
| amv146/t3code | LICENSE at HEAD states the MIT License; the file is identical to the upstream's LICENSE.; TypeScript; 0 stars; default-head commit 2026-12-03 | a fork of T3 Code that, for personal use, builds Windows nightlies by merging each upstream nightly automatically and hands merge conflicts to a hosted coding agent through an issue. | Its docs and workflows describe an hourly upstream-nightly merge job and a conflict-repair job that assigns an issue to a hosted coding agent once per fork and upstream commit pair, with PR validation on hosted runners and generated release notes: an agent folding in upstream updates. | **README worth a look**: its workflows have an agent resolve upstream merge conflicts, written down and repeatable, which is how the owner means to follow upstream; its code changes are small Azure DevOps fixes. |
| DamonKoy/DCode-public-fork | LICENSE at HEAD states the MIT License; the file is identical to the upstream's LICENSE.; TypeScript; 0 stars; default-head commit 2026-10-11 | a fork of T3 Code that rebrands it as DCode in Chinese, with CodeBuddy and WorkBuddy agents over ACP and a project-grouped sidebar; its README is an older copy of the upstream's. | Its upstream-sync document describes a merge method that renames the product only at build time through Vite and Babel plugins, keeping upstream text in source, because a rename in source caused most conflicts. Its commits add ACP adapters for two more agents. | **README worth a look**: its upstream-sync document writes down a merge method and a build-time product rename that keeps upstream text in source, an idea for following upstream; its code (zh-CN, two ACP workers) is personal. |
| ch-iwi/t3code | LICENSE at HEAD states the MIT License; the file is identical to the upstream's LICENSE.; TypeScript; 0 stars; default-head commit 2026-11-06 | a fork of T3 Code that rebrands it as DV3 Code, restricted to an allowlist of providers, with telemetry off and remote connection entry points closed; its README lists the fork's differences. | Its FORK.md describes merge-friendly rules for a fork: merge with rerere, mark every edit to an upstream file with a fixed comment so a grep lists them after a sync, prefer new files, list hotspots and check drift. Its commits add a provider allowlist enforced in the server. | **README worth a look**: its FORK.md is a written fork maintenance guide (merge with rerere, marked edits to upstream files, hotspots, a drift check) bearing on following upstream; its code is a compliance rebrand. |
| applejxd/t3code | LICENSE at HEAD states the MIT License; the file is identical to the upstream's LICENSE.; TypeScript; 0 stars; default-head commit 2026-12-01 | a fork of T3 Code that, for personal use, keeps Pi background jobs alive and lets idle sessions be recycled, with its own releases and installer; it tracks upstream release tags on a 'stable' branch. | Its fork-maintenance document (in Japanese) describes a ledger of the intent of each of its patches with its commits and location, deciding conflicts by intent, and a procedure for taking each upstream release tag; its commits add fork release versioning (v<base>-fork.<n>). | **README worth a look**: its fork-maintenance document records each patch's intent and a procedure for taking upstream release tags, a written way of following upstream; its code changes are small. |
| exarch-run/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc., the same file as the upstream's LICENSE.; TypeScript; 0 stars; default-head commit 2026-09-28 | a fork of T3 Code that serves as the engine of a product called Exarch, whose desktop consumers live in a separate Exarch repository; its commits add agent schedules, desktop windows bridged to other computers, a relay with accounts, and Claude handoff and restart repairs. | Its exarch/CHANGES.md describes a written inventory of its changes: each fork policy in its own file under apps/server/src/exarch/, each hooked upstream file listed with reason and covering test, and exarch/base.json pinning the upstream commit. Its commits let agents create and edit scheduled tasks through MCP tools. Its README is an older upstream one. | **README worth a look**: keeping fork code in its own folder with a table of hook points per upstream file is a pattern for following T3 Code; the product depends on a separate Exarch repository not confirmed public. |
| AkaakuHub/VibeCodinger | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc., the same file as the upstream's LICENSE.; TypeScript; 0 stars; default-head commit 2026-11-27 | a fork of T3 Code that renames it VibeCodinger, with its own releases for Windows, Linux, macOS and iPhone; its commits add encrypted RPC over Tailscale and an update check for its own builds. | Its .github/workflows/fork-upstream-review.yml describes a daily job proposing upstream changes as a pull request without running upstream code: it records the last reviewed upstream commit, merges trees, and a guard script restores and verifies the fork's own paths, opening a draft on a conflict. | **README worth a look**: the product changes are a rebrand and transport work; the reviewed-commit stamp and the guard that keeps fork paths are a method for following an upstream, visible from the workflow. |
| amitbet/a2code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc., the same file as the upstream's LICENSE.; TypeScript; 0 stars; default-head commit 2026-10-29 | a fork of T3 Code that is named A2 Code, installs beside the upstream app and adds thread artifacts (portable transcripts, thread references across providers, zip export), queued-prompt steering, side questions and a provider quota meter. | Its FORK_NOTES.md is a journal of every upstream merge: what upstream now owns, where each fork feature moved, a separate fork migration ledger, and known failures. Its README describes thread references that let another agent on another provider read one thread's settled transcript. | **README worth a look**: the merge journal is a detailed example of keeping a fork in step; the features are thread handling and do not reach their needs for a board, roles or cost. |
| TheBlankClub/t3code-alpha | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc., the same file as the upstream's LICENSE.; TypeScript; 1 stars; default-head commit 2026-10-01 | a fork of T3 Code that is named T3 Code Alpha and kept as a small delta for its own releases; its commits change distribution, update channel, telemetry and a few interface details, and its README is still the upstream's. | Its fork-policy.md (under .agents/skills/maintain-alpha-fork/) describes a branch model, one open sync pull request and merge without force-push; .alpha/features/ keeps one record per fork feature with intent, invariants, current delta, last reconciled upstream commit and the conditions for retiring it. | **README worth a look**: feature records with retirement conditions are a reusable way to keep a fork of T3 Code small, visible from the documents; the product adds nothing they asked for. |
| Coriou/txcode | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc., the same file as the upstream's LICENSE.; TypeScript; 0 stars; default-head commit 2026-11-11 | a fork of T3 Code that is named Tx Code and, its README says, stays close to the upstream; its commits add an Oh My Pi provider, a cross-environment drift warning and snooze spacing. | Its README describes a feature table with each feature's upstream status and a rule to drop a fork feature once upstream ships an equal one; .github/workflows/sync-check.yml opens a weekly issue listing new upstream commits and which touch the fork's own files. | **README worth a look**: the check of which upstream commits touch fork files is a small idea for following T3 Code; one more provider is not a reason on its own. |
| alexandros-lekkas/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc., the same file as the upstream's LICENSE.; TypeScript; 0 stars; default-head commit 2026-11-29 | a fork of T3 Code that restyles the web client, which its commits call the Cogenly look; its README is still the upstream's. | Its .github/workflows/fork-sync.yml describes a weekly merge of the latest stable upstream release, then typecheck, lint and tests of what the fork changes; on a conflict or red check Claude Code resolves it under a spending cap, and if still red it opens an issue and pushes nothing. | **README worth a look**: its workflow has an agent fold in upstream updates on a schedule, which they named as a need; the restyle itself is not relevant. |
| cogwal/threadboard | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc., the same file as the upstream's LICENSE.; TypeScript; 2 stars; pushed 2026-12-03; default-head commit 2026-12-01 | a fork of T3 Code that is named Threadboard and whose home screen is a live board of every agent thread; its README says cards move by themselves between four lanes for attention, active work, unread threads and completion, one row per project. | Its README describes actions on thread cards (approve, answer, open the pull request, settle, snooze) and a Needs you lane gathering what waits on a person. fork/UPSTREAM-SYNC.md describes merging without rebasing, a merge-check script grouping conflicts under written recipes, a daily check, and rules keeping merges cheap. | **README worth a look**: the Needs you lane is a queue of what waits on a person and the sync document a clear method; the board shows thread states, not tasks. |
| nodegan/AVACode | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc., the same file as the upstream's LICENSE.; TypeScript; 2 stars; pushed 2026-09-10; default-head commit 2026-09-10 | a fork of T3 Code that is named AVA Code and adds tasks: its README says tasks come from ClickUp or are made by hand, and each keeps its threads and branches attached. | Its README describes a tasks panel with an editable status registry, comments and notes added to a thread's context, several tasks linked to one thread, provider subtasks, and a git graph linking tasks and threads to branches. Its README says it requires OpenCode. | **README worth a look**: a task list linked to threads and branches inside T3 Code serves their task board need; the fork has been quiet since 2026-09-10 and lacks most of the upstream. |
| Anoromi-org/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc., the same file as the upstream's LICENSE.; TypeScript; 0 stars; default-head commit 2026-11-23 | a fork of T3 Code that its maintainers keep for personal use, whose commits add Hyprland desktop integration, a Cloudflare tunnel, a client SDK and a learning service; its README is still the upstream's. | Its commits/ folder describes moving the fork onto a new upstream by reimplementing each fork commit rather than replaying it, with a note per commit and a test retention map naming, for each fork test case, its test on the new branch or its removal. | **README worth a look**: reimplementing each fork commit with a note and a test-case map is a method for keeping their own fork; the product changes are personal. |
| abcamiletto/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc., the same file as the upstream's LICENSE.; TypeScript; 0 stars; default-head commit 2026-11-22 | a fork of T3 Code that is named T3 Paper, adds a LaTeX review workspace and installs beside the official app; its README says agents propose rewrites of a paper and a person reviews them on the built PDF. | Its README describes live LaTeX builds with SyncTeX, comments on the PDF, and proposal cards showing each choice typeset, to accept or answer with feedback to the agent. FORK.md keeps the feature in its own paper/ folders, upstream files only registering it. | **README worth a look**: proposal cards with choices on a rendered document are close to decision cards on documents, and the folder boundary rule is a useful pattern; both are visible from FORK.md. |
| UsefulSoftwareCo/openbot | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc.; the same file as the upstream's, not changed; TypeScript; 13 stars; pushed 2026-09-16; default-head commit 2026-09-16 | a fork of T3 Code that, its README says, is a browser app called OpenBot on T3 Code's server and providers, for project chats, agent threads, routines and computer control; each project has a main chat, and chats exchange messages and share a knowledge store. | Its internals document (docs/internals/openbot.md) describes channel-based project chats whose main chat other chats and projects can message, child chats under a parent, a knowledge store linked to projects that goes into each turn's prompt, replies through an MCP tool, and a computer each chat controls on macOS and Linux. | **README worth a look**: its channels idea bears on named agents working across projects, but it describes no named agents with their own permissions, and it has been quiet since 2026-09-16. |
| JerkyTreats/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc.; the same text as the upstream's, not changed; TypeScript; 1 stars; default-head commit 2026-11-27 | a fork of T3 Code that, its README says, is an opinionated personal fork adding a workspace canvas on Excalidraw that agents read and draw on, and page state that agents write; it merges the upstream in recorded intakes. | Its README and patch.md describe a written way of taking in upstream updates: numbered feature contracts under fork/, a ledger per intake (.ledger/) with revisions, conflicts, integration decisions, invariants checked and gate evidence, a protected path list, and a map from upstream to fork migration numbers. Its own features do not bear on the owner's needs. | **README worth a look**: its written, repeatable intake method bears on keeping a fork in step with its upstream by having an agent fold in updates; its own features serve none of the owner's needs. |
| ahalekelly/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc.; the same text as the upstream's, not changed; TypeScript; 0 stars; default-head commit 2026-12-02 | a fork of T3 Code that, its FORK.md says, is a personal fork built as a stack of branches on upstream release tags, with its own desktop, Android and iOS builds in CI, and developed by agents. | Its FORK.md describes a branch-stack way of following the upstream: main is generated from a manifest naming an upstream release tag and the branches merged onto it, rebuilt on a timer, and a rebase command restacks branches and drops those the upstream merged. The script lives outside the repository, so only the description can be read. | **README worth a look**: its written branch-stack method bears on following an upstream; its features (voice replies, guest links, mobile fixes) are personal and serve none of the owner's needs. |
| zjywill/PinaCode | LICENSE at HEAD: MIT License; the fork added 'Copyright (c) 2026 PinaCode contributors' below the upstream's line; TypeScript; 2 stars; pushed 2026-12-02; default-head commit 2026-12-02 | a fork of T3 Code that, its README says, is an independent Chinese-language fork renamed PinaCode, installable beside T3 Code, adding a dispatcher assistant named Pina and a provider called DimCode. | Its commits add Pina, a dispatcher agent with fixed instructions (apps/server/src/orchestration-v2/pinaInstructions.ts) and tools to list projects, launch and message threads, run a batch coordinator and cancel tasks, and an agent skill (.agents/skills/sync-pinacode-upstream/SKILL.md) for syncing the upstream and checking the merge diff. | **README worth a look**: its single named dispatcher agent bears on agents by role, and its upstream sync skill on having an agent fold in updates; the rest is a rename and one provider. |
| domci/d3-code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc.; the same text as the upstream's, not changed; TypeScript; 0 stars; default-head commit 2026-11-30 | a fork of T3 Code that, its README says, is a personal fork renamed D3 Code, with a tree sidebar, a kanban board of threads on web and mobile, and database reclamation, merging the upstream weekly with a script. | Its docs/operations/upstream-merge.md and scripts/upstream-merge/merge.py describe a scripted weekly merge: naming-only conflicts settled by re-merging against branded text, upstream lockfile and generated files taken, upstream migrations renumbered after the fork's own, git rerere kept on, a replaced component routed through one adapter file. Its Board tab is a kanban of threads, not tasks. | **README worth a look**: its scripted upstream merge bears on following an upstream project; its kanban is a view of threads, not a task board for agents, and the rest is a personal rename. |
| Derpedyea/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc.; the same text as the upstream's, not changed; TypeScript; 0 stars; default-head commit 2026-09-18 | a fork of T3 Code that, its README says, is a personal fork adding a local Devin provider and following upstream nightly releases, with failed merges handed to a bounded agent run in CI. | Its docs/operations/fork-nightlies.md and .github/workflows/fork-nightly.yml describe a scheduled merge of each upstream nightly into a candidate branch, with up to three bounded repair attempts by an OpenCode agent on a temporary runner without the deploy key or token, and main advancing only after CI and desktop builds pass. | **README worth a look**: its bounded agent repair of upstream merges bears directly on having an agent fold in upstream updates, though its last commit is from 2026-09-18; its feature is one more provider. |
| get-aix/aix-code | MIT License in LICENSE at its newest commit, byte-identical to upstream's; TypeScript; 1 stars; pushed 2026-12-02; default-head commit 2026-12-02 | a fork of T3 Code that, renamed aix Code, runs Claude Code, Codex and OpenCode through a team's LiteLLM gateway beside personal subscriptions; its README says every project is Personal or Work and the app shows gateway model catalogs, prices and dollar budgets. | Its README describes cost per thread split into the main thread and each subagent (`/cost`), key and gateway-project budgets, an approval card when an agent asks to use another key, and fork database changes kept in their own ledger with `t3 fork-eject` to remove them. | **README worth a look**: cost per thread with a subagent breakdown bears on cost per task, and its written soft-fork guardrails bear on folding in upstream updates; both are visible only in its README and docs. |
| 13zebras/t13zcode | MIT License in LICENSE at its newest commit, byte-identical to upstream's; TypeScript; 1 stars; pushed 2026-12-03; default-head commit 2026-12-03 | a fork of T3 Code that, as t13z Code, is a personal build for one Mac with unused features switched off and UI changes; its FORK.md documents a nightly upstream merge done by agents. | Nothing toward the needs in the product itself. Its FORK.md describes a method: a scheduled task where a doer agent merges upstream's newest nightly tag in its own worktree, a script checks a table of every upstream file the fork touches, a reviewer agent answers PASS or FAIL, and the land refuses an unreviewed commit. | **README worth a look**: a written, repeatable way to keep a T3 Code fork current with a doer agent, a reviewer agent and a touched-files checklist, bearing on folding in upstream updates; the product adds nothing asked for. |
| HYRMedia-LLC/t3code | MIT License in LICENSE at its newest commit, byte-identical to upstream's; TypeScript; 1 stars; default-head commit 2026-12-02 | a fork of T3 Code that, renamed HYR Code and published by a company, adds a hardened build and LiteLLM gateway support; its README says its Usage page shows gateway spend, thread costs, key budgets and cost by request tag. | Its README describes thread costs, key budgets and cost by request tag through a LiteLLM gateway (a commit tags linked Jira work), a build patch turning off telemetry and the relay, and an hourly upstream merge in which Claude Code resolves conflicts and repairs CI, guided by a written prompt. | **README worth a look**: cost by thread and by request tag bears on cost per task, and an agent-run hourly upstream merge with a written prompt and fork tests bears on folding in upstream updates; README and .github/hardened only. |
| bastosgabriel/t3code-with-plugins | MIT License in LICENSE at its newest commit, byte-identical to upstream's; TypeScript; 0 stars; default-head commit 2026-11-18 | a fork of T3 Code that adds a local plugin runtime and one plugin binding threads to Markdown tickets on boards in an Obsidian vault; docs/user/plugins.md describes the plugins, its README being an older upstream one. | Its docs describe a versioned plugin runtime (packages/plugin-api; Settings → Plugins with install from a folder, staged updates and rollback) and a ticket panel beside a thread, one ticket per thread and several threads per ticket, with receipts and a repair for interrupted writes. | **README worth a look**: a plugin seam in T3 Code and a thread-to-ticket binding show one way a task board could attach to a chat interface; small, and by its own words verified for local desktop use only. |
| avillagran/t3code | No licence file at the newest commit of its default branch o3/pipeline, which holds no source; branch o3/main has a LICENSE byte-identical to upstream's (MIT License); TypeScript; 0 stars; default-head commit 2026-11-29 | a fork of T3 Code that is a patch queue: its default branch holds no source, only a list of patch branches and a workflow that rebuilds each upstream nightly with them; two of its nine patches are named 'task-board' and 'mobile-task-board'. | Its README describes a method: each patch is a branch (`patches/<name>`), rebased every two hours onto the new nightly, merged if it applies, then typechecked, built and published; a patch that stops applying opens an issue and starts a T3 Code scheduled task to rebase it. The task-board patch was not read. | **README worth a look**: its patch queue is a written, repeatable way of following T3 Code; its task-board patch bears on a board inside T3 Code, but nothing describes it and a sheet would have to read that branch. |
| ryankhart/t3code | LICENSE at HEAD: Apache License, Version 2.0; it differs from the upstream T3 Code LICENSE (MIT) and is identical to the LICENSE of its base, munimtechnologies/mtcode.; TypeScript; 1 stars; pushed 2026-12-03; default-head commit 2026-12-02 | a fork of T3 Code that is built as a stack of commits on MT Code (munimtechnologies/mtcode, itself a T3 Code fork): Promptician, a desktop and Android app adding next-prompt buttons, ballots that fill the message box, prompt-to-prompt jumps, read-aloud replies and a tidier sidebar. | Its FORK.md and fork-build.yml describe a scheduled way of following a fork: the commits are re-applied on each new MT Code release, conflicts go to Claude Code with a written prompt, tests run for the touched files and the built installer is checked before main is replaced. | **README worth a look**: its features are interface conveniences, but FORK.md writes down the most automated way of following a base in this batch, which bears on keeping a T3 Code fork in step by agent. |
| andongmin94/Liverary | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc.; identical to the upstream LICENSE.; TypeScript; 0 stars; default-head commit 2026-11-28 | a fork of T3 Code that is Liverary, a Korean-only Windows desktop workspace built on T3 Code v0.1.12 with its own name, theme and Windows computer control; it removed T3 accounts, T3 Connect, the mobile client, guest sharing, the nightly channel and telemetry. | Its documents describe an in-app, agent-run upstream integration: a Settings button starts an agent conversation that follows .github/upstream-maintenance.md to merge the newest stable T3 Code release, keep the fork's requirements over upstream's, translate, verify on Linux and write a release request. | **README worth a look**: the in-app button that has an agent fold in each stable upstream release, by a written procedure, bears on following an upstream; the rest is a Korean-only rebrand with Windows computer control. |
| atlitech/skald-code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc.; identical to the upstream LICENSE.; TypeScript; 0 stars; default-head commit 2026-11-30 | a fork of T3 Code that is Skald Code, the internal agent workspace and execution host of the company that publishes it, with a Linux server, a macOS desktop app and personal mobile apps, connecting environments to a separate planning and delivery service. | Its docs/operations/fork-server.md describes running the server on a VM: attested release archives, switching to a fork build, rolling back to an official version and a recovery drill; its commits add worker dispatch and hand ship delivery to Skald, a service not in this repository. | **README worth a look**: its written server operation guide (cloud VM, rollback, recovery drill) and its written upstream merge method bear on running on cloud infrastructure and following upstream; the Skald planning service is not described publicly. |
| andromidasj/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc.; identical to the upstream LICENSE.; TypeScript; 0 stars; default-head commit 2026-12-02 | a fork of T3 Code that is a personal macOS build carrying client-only patches on each stable upstream release, adding a Board view, Spaces with pinned thread grids, a Bot Dock and a drawer for agents' background threads. | Its FORK.md describes a Board with a Needs me count, scheduled-job health and an Action needed strip for background lanes waiting on an approval, a question or a plan; the board only shows the output of an external bot program, not a board of its own. | **README worth a look**: its Action needed strip and Needs me count bear on a queue of decisions for a person, though only viewing an external program's output; FORK.md's per-patch 'drop when' table shows a way of following upstream. |
| anthonyyu-modal/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc.; identical to the upstream LICENSE.; TypeScript; 0 stars; default-head commit 2026-12-02 | a fork of T3 Code that carries a small linear patch stack on upstream, released from its own repository: shared Excalidraw whiteboards for people and agents, nested side chats and forks in the sidebar, self-updating ad hoc signed macOS builds and other interface changes. | Its FORK.md describes whiteboards stored as JSON files and shared by every thread on a server, with whiteboard_read, whiteboard_edit and whiteboard_view tools for agents and a server-side render; changes reach Claude and Codex agents as a note with the next message. | **README worth a look**: whiteboards that people and agents both draw on, shared by every thread on a server through agent tools, are the idea worth a line, with FORK.md's short rebase method; the rest is interface polish. |
| DimitriGilbert/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc.; identical to the upstream LICENSE.; TypeScript; 0 stars; default-head commit 2026-11-29 | a fork of T3 Code that keeps its README unchanged and whose commits add the Devin and ZCode providers, a Watch screen of widgets and connectors, and Clanker workflows with an editor. | Its docs/user/watch-screen.md describes Watch pages of widgets agents can write and connector packs installed only after a person confirms the hosts, secrets, origin and content hash they ask for; its commits add packages/clanker (a workflow format with a DAG module) and two more harnesses. | **README worth a look**: the person-confirmed install of connector packs and the agent-authored dashboard bear on permissions and on harness support; upstream T3 Code now has workflows, so the workflow part adds less. |
| imavinashsingh/exploro | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc.; identical to the upstream LICENSE.; TypeScript; 4 stars; pushed 2026-11-29; default-head commit 2026-11-23 | a fork of T3 Code that is Exploro, a desktop app in which an agent tests a website in T3's built-in browser while the person watches and reports a verdict with screenshots per scenario; developer features are hidden. | Its README and EXPLORO.md describe a QA memory that learns from every turn and drops verdicts it did not observe, a navigation memory of routes shown as a graph, regression suites saved by agents, and a verdict without a screenshot stored as INCONCLUSIVE. | **README worth a look**: a memory that learns from each run and drops unobserved verdicts bears on the memory layer they want; EXPLORO.md hides upstream features instead of deleting them so merges stay easy. |
| C-Q-D/t3code | LICENSE at HEAD states the MIT License (Copyright (c) 2026 T3 Tools Inc.), byte for byte the upstream file; TypeScript; 0 stars; default-head commit 2026-11-16 | a fork of T3 Code that ships only a Windows x64 installer with a dark theme and a Chinese and English interface; its README describes a multi-agent discussion, a rewrite of Codex replies through Pi, saved web pages and a usage page with cost cards. | Its README (in Chinese, docs/user/discussions.md) describes a turn-based discussion among agent roles (Claude, Codex) with customisable roles and templates, where the user can interject, stop, resume and summarise, and an agent may start and chair a discussion with consent, marked experimental. It claims no board, memory or several people. | **README worth a look**: agents used by role in a structured, templated discussion is an idea for agents by role; the rest (theme, animations, reply rewrite, Chinese interface) is personal and adds to no need. |
| SparshKaushik/s5code | LICENSE at HEAD states the MIT License (Copyright (c) 2026 T3 Tools Inc.), byte for byte the upstream file; TypeScript; 1 stars; default-head commit 2026-12-02 | a fork of T3 Code that rebrands it as S5 Code, with its own Android app id, web address, self-hosted relay and Clerk, a precompiled Linux server that updates itself from the fork's releases, telemetry removed and usage pricing per gateway model. | Its docs describe a written upstream sync runbook: merge commits rather than rebases, upstream migration numbering preserved, a list of fork features to check after each merge, a list of upstream files deleted on purpose, and upstream workflows kept identical but disabled. Its usage tags and gateway prices refine usage and cost counting. | **README worth a look**: its written method of following T3 Code bears on folding in upstream updates; its features (rebrand, relay, Linux server, pricing tags) add little to the other needs. |
| abelkocsis/t3code | LICENSE at HEAD states the MIT License (Copyright (c) 2026 T3 Tools Inc.), byte for byte the upstream file; TypeScript; 0 stars; default-head commit 2026-11-18 | a fork of T3 Code that serves one team's Apple Silicon Macs from a branch named bitsafe with self-updating releases, adding desktop notifications, an always-on-top overlay and step-away window, threads started from a GitHub issue and a few thread fixes. | Its FORK.md describes a rebase alternative for following upstream: the fork branch is replayed onto each new upstream stable release by scripts/fork-update.sh, which stops on conflicts, resumes and refuses to build when tests fail, with releases named after the upstream release they carry (for example v0.0.39-bitsafe.1). | **README worth a look**: its replay-onto-stable-release method bears on folding in upstream updates and differs from the merging forks; its own features are personal and add to no other need. |
| duhell-dev/t3code | LICENSE at HEAD states the MIT License (Copyright (c) 2026 T3 Tools Inc.), byte for byte the upstream file; TypeScript; 0 stars; default-head commit 2026-12-03 | a fork of T3 Code that is built on a self-hosted runner from a branch named duhell, with its own releases and server update path, adding provider failover between accounts, scheduled runs shown under their thread, delegated-task fixes and an automated upstream sync. | Its DUHELL.md and workflow describe an automated upstream merge every two hours: upstream is mirrored into main and merged into the fork branch, recurring conflicts in translation catalogs and a budget file are resolved by a fork-owned script, any other conflict opens an issue, and inherited workflows stay disabled. | **README worth a look**: its automated merge with scripted resolution of data-file conflicts bears on folding in upstream updates; its own features (failover, scheduled runs) are personal and add to no other need. |
| sorafujitani/t3code | LICENSE at HEAD states the MIT License (Copyright (c) 2026 T3 Tools Inc.), byte for byte the upstream file; TypeScript; 2 stars; pushed 2026-12-03; default-head commit 2026-12-03 | a fork of T3 Code that stays close to upstream and adds keyboard thread navigation, a composer status line, and task tree and trajectory views in the timeline. | Its commits and workflow show an hourly upstream merge into main that reports conflicts in a tracking issue, and commit subjects say a scheduled coding agent (Codex started from launchd) resolves those conflicts. This is in commit subjects and scripts, not a document, so the agent’s role in resolving a conflict was not independently observed. | **README worth a look**: it follows upstream with an agent resolving merge conflicts, which is how they mean to fold in updates; the agent part is shown only by commit subjects, and its features are small. |
| AustinKelsay/p3code | LICENSE at HEAD states the MIT License (Copyright (c) 2026 T3 Tools Inc.), byte for byte the upstream file; TypeScript; 0 stars; default-head commit 2026-12-02 | a fork of T3 Code that is named P3 Code and that its README calls privacy-first: T3 Connect and telemetry off by default, Tailscale, LAN or SSH preferred, fencing between private and cloud providers and a private model for background text generation. | Its README describes thread and project fencing: providers opted in as private, fenced threads or projects limited to private providers, enforced on the server for turns, model switches, delegated tasks, new threads, MCP tools, schedules, relays and linked environments, with delegated cloud work run in an empty workspace when explicitly allowed. | **README worth a look**: a server-enforced per-project policy on which harnesses and models an agent may use bears on named agents with their own permissions; its Bots tab only sorts projects. |
| BierDav/t3code | LICENSE at HEAD states the MIT License (Copyright (c) 2026 T3 Tools Inc.), byte for byte the upstream file; TypeScript; 0 stars; default-head commit 2026-11-28 | a fork of T3 Code that keeps only release workflows and a fork-kit manifest on its default branch, with its patches (account fallback for usage-limited threads, placement profiles across accounts) on a branch named placement-profiles and nightly releases after each green sync. | Its docs/custom-fork.md and .fork-kit.toml describe a worked example of fork-kit (BierDav/fork-kit, already in the survey) on T3 Code: one sync pull request that merges itself when clean and green, and a patch ledger naming each patch, the paths it owns and its tests, so a conflict names its patch. | **README worth a look**: a worked example of a patch ledger and self-merging sync pull request on a T3 Code fork bears on folding in upstream updates; its own patches are small. |
| AlexFrontegg/paperclip | LICENSE at HEAD: MIT License, byte-identical to upstream's LICENSE (not changed); TypeScript; 0 stars; default-head commit 2026-11-19 | a fork of Paperclip that a company uses as its deployment of Paperclip; its documents and commits show a fallback between harnesses when one hits its usage limit and a GitHub review bot. | Its doc/FORK.md describes moving runs to a second adapter and AI connection (for example Claude Code to Codex) when the primary hits its limit, with account-health warnings; its commits add a GitHub review bot with its own GitHub App, chat messages that wake blocked tasks, and a written list of fork changes kept for merging upstream releases. | **README worth a look**: doc/FORK.md lists each fork feature with its hook points in upstream files and proving tests, plus a merge procedure; a model for keeping a fork of T3 Code in step. |
| BluePhi09/paperclip | LICENSE at HEAD: MIT License, byte-identical to upstream's LICENSE (not changed); TypeScript; 0 stars; default-head commit 2026-10-19 | a fork of Paperclip that runs it with a Kubernetes sandbox plugin and patches permissions, decisions and the tool gateway, keeping each patch listed with a condition for its removal. | Its commits add an editor for agent permission grants, caps on concurrent runs per agent and per instance, decisions with audiences, briefs and agent discussion, and an outbound MCP connector package; doc/FORK-PATCHES.md lists each patch with its pull request, upstream's state and a removal condition. | **README worth a look**: doc/FORK-PATCHES.md (in German) keeps the fork as upstream plus a patch list with removal conditions and sync rules, a written way of following upstream to learn from. |
| agent-hexa/paperclip | LICENSE at HEAD: MIT License, byte-identical to upstream's LICENSE (not changed); TypeScript; 0 stars; default-head commit 2026-10-03 | a fork of Paperclip that pulls open upstream pull requests in early, records each one it takes, and vendors two third-party plugins that draw agents in an office. | Its doc/plans/2026-10-03-upstream-sync-log.md describes an append-only log of upstream pull requests taken ahead of upstream, with commands, conflict resolutions and what was left out; its commits add vendored plugins with provenance files naming source repository and ref. | **README worth a look**: its upstream sync log records open upstream fixes taken early, with commands and conflict resolutions, a way of following an upstream to learn from; its own features do not bear on the needs. |
| adamried/paperclip | LICENSE at HEAD: MIT License, byte-identical to upstream's LICENSE (not changed); TypeScript; 1 stars; default-head commit 2026-09-26 | a fork of Paperclip that, by its commits and workflow file (its README is upstream's), places people in the org chart above agents, gives each role a default instruction bundle and follows upstream by release tags. | Its commits add human managers for agents, with escalations and approvals routed to an agent's human manager, which bears on several people on one instance; default instruction bundles per role; a custom AI gateway provider for every harness; and a tag-based upstream sync job. | **README worth a look**: a sync job merging the newest upstream tag of a chosen release line, and agents reporting to people with escalations to a human manager; only a sheet would show that model's depth. |
| anhermon/paperclip | LICENSE at HEAD: MIT License, byte-identical to upstream's LICENSE (not changed); TypeScript; 0 stars; default-head commit 2026-10-04 | a fork of Paperclip that, its README says, develops its changes by a benchmark-gated branch process and suggests pull requests upstream; it keeps nine persona agents as configuration files. | Its README describes a development method: journal friction from real use, one concern per branch, merge only when a benchmark suite shows no regression; its commits add benchmarks/ with a CI job, an issue template with an upstream conflict check, persona agent files and trace ids in logs. | **README worth a look**: its README writes a benchmark-gated method for evolving a fork and its issue template asks for an upstream conflict check, ideas for keeping a fork; its other additions are small. |
| E-Businessexpert/paperclip | LICENSE at HEAD: MIT License, byte-identical to upstream's LICENSE (not changed); TypeScript; 0 stars; default-head commit 2026-09-05 | a fork of Paperclip that a company uses for a group of companies; its merge document names a cross-company org chart, chat rooms with agents and a memory plugin, and how to keep them through upstream merges. | Its docs/deploy/paperclip-upstream-merge-handover.md names an org chart across companies, chat rooms for a person with all agents backed by issues, a dual-memory plugin and an agent permissions page, none confirmed in code, and records past upstream merges that went wrong with their fixes. | **README worth a look**: its merge handover document lists the customizations an upstream merge must keep and past merges that went wrong with their fixes, a record of lessons from following an upstream. |
| amen78977/paperclip | LICENSE at HEAD: MIT License, byte-identical to upstream's LICENSE (not changed); TypeScript; 0 stars; default-head commit 2026-10-22 | a fork of Paperclip that translates it into Arabic, right to left, and packages it as a Windows desktop app with automatic updates, following upstream by a daily merge job. | Its commits add Arabic interface labels, a Windows desktop launcher whose updater backs up the database before installing, and a daily job that merges upstream and checks that the customizations survived before pushing. | **README worth a look**: a daily job merges upstream, runs named tests and a script checking its customizations survived, pushes only when all pass, otherwise opens one issue; a repeatable way of following upstream. |
| AsapLoso/paperclip-harness | LICENSE at HEAD: MIT License, byte-identical to upstream's LICENSE (not changed); TypeScript; 0 stars; default-head commit 2026-11-05 | a fork of Paperclip that adds a guarded adapter and keeps itself merged with upstream by a daily job; its README is upstream's. | Its commits add packages/adapters/harness-guarded (adapter interface, observation pack, redaction engine); a commit subject names an LLM wiki graph engine, not confirmed; and a daily sync job that resolves only regenerable conflicts. | **README worth a look**: its daily sync job accepts only conflicts in files it can regenerate, prepares the merge read-only and pushes only if the branch has not moved, a careful way of following upstream. |
| DavidzzFIN/paperclip | LICENSE at HEAD: MIT License, byte-identical to upstream's LICENSE (not changed); TypeScript; 1 stars; pushed 2026-11-30; default-head commit 2026-11-30 | a fork of Paperclip that a company uses as its deployment, with its own defaults and an image built on GitHub; its commits add subscription usage meters and a report-only upstream sync. | Its commits add sidebar meters of five-hour and weekly subscription usage for Claude connections, Codex and Grok and a /usage chat command, which count usage per subscription, not cost per task; and a sync job that reports upstream changes for a person or agent to merge. | **README worth a look**: its sync job never merges itself but keeps one upstream pull request with a conflict report, close to an agent folding in upstream updates as they described. |
| penclipai/paperclip-cn | LICENSE: MIT License, byte-identical to the upstream's LICENSE; TypeScript; 109 stars; pushed 2026-11-30; default-head commit 2026-11-30 | a fork of Paperclip that makes a Chinese (zh-CN) edition, renamed Paperclip CN, with its own site, npm scope (@penclipai) and Windows/Electron desktop installers. Its README is the upstream's with the name changed. | Its README claims no product feature beside the four. Its repository describes a written way of following the upstream: an agent skill that runs each upstream sync as a staged state machine, and a plan document for each sync. | **README worth a look**: adds nothing they asked for as a product, but its written method keeps a heavily changed fork close behind its upstream, which bears on following T3 Code by having an agent fold in updates. |
| dexogen/paperclip | LICENSE: MIT License, byte-identical to the upstream's LICENSE; TypeScript; 0 stars; default-head commit 2026-11-24 | a fork of Paperclip that makes a Russian edition on a branch named russian, translating the UI copy of both UI shells, and publishes its own versioned images and releases. | Its README claims no product feature beside the four. Its repository describes a scheduled, recorded way of following the upstream: a daily job preparing a draft pull request from the newest stable upstream release, a JSON record of the accepted upstream commit, and a version scheme naming both. | **README worth a look**: its method is close to an agent folding in upstream updates; UPSTREAM.md says a scheduled maintenance agent finishes review, merge and deploy, but that agent's document was not fetched. |
| MADEVAL/paperclip | LICENSE: MIT License, byte-identical to the upstream's LICENSE; TypeScript; 29 stars; pushed 2026-11-09; default-head commit 2026-11-09 | a fork of Paperclip that, its README says, adds OpenCode V1/V2 and a gateway adapter, DeepSeek as a provider, decision-model gates in product flows, harness login and a company-wide instruction prefix; its README lists these differences at the top. | The README describes model-assisted classification, duplicate checks, triage, planning and acceptance gates, with escalation to the board and cost accounting. Upstream Paperclip already includes OpenCode. The fork also describes a clean mirror, rebased feature groups and a per-commit capability registry. The implementation and effectiveness of that update method remain unverified. | **README worth a look**: its additions are one maintainer's and Paperclip already has approvals and many harnesses; the mirror-plus-layer method with a registry of its own commits is a repeatable pattern for keeping a fork in step. |
| gentslava/paperclip | LICENSE: MIT License, byte-identical to the upstream's LICENSE; TypeScript; 2 stars; pushed 2026-11-27; default-head commit 2026-10-25 | a fork of Paperclip that builds a 'plus' edition: upstream master with a chosen list of open upstream pull requests and local fixup patches merged on top, published as a container image; its own code changes are small (invite-only sign-up, Codex model catalog). | Its README describes a way of following the upstream that keeps no long-lived fork branch: each build starts from fresh upstream, merges the pull requests listed in a text file, applies patches, and keeps the last good image when anything conflicts. | **README worth a look**: a second pattern for following an upstream such as T3 Code, keeping the fork as a list of pull requests and patches recomposed on upstream daily; whether the daily build still runs is not confirmed. |
| claudegoogl-sudo/paperclip | LICENSE at HEAD: MIT License; identical to upstream LICENSE.; TypeScript (server/src, ui/src, packages/*); 0 stars; default-head commit 2026-12-02 | a fork of Paperclip that, in its deployment documents, carries recovery and handoff fixes, fork-only plugin host methods and an immutable release process. | Its documents describe an agent routine for upstream releases: fixed rules settle trivial conflicts, other conflicts enter review or escalation buckets, and a guard protects fork changes. The method could inform an agent that folds upstream updates into a fork; its scripts were not verified here. | **README worth a look**: its written agent routine, conflict buckets and fork-change guard could inform following upstream; its own features mainly harden one deployment. |
| applyinnovations/paperclip | LICENSE at HEAD: MIT License; identical to upstream LICENSE.; TypeScript (server/src, ui/src); Python and shell for its .xlab scripts, as its documents name them; 0 stars; default-head commit 2026-12-03 | a fork of Paperclip that, by its deployment documents, carries cluster-specific patches over pinned upstream checkpoints, with each carried change recorded separately. | Its documents describe a mirror of upstream, a separate checkpoint-and-patches branch, a record per patch, and a CI guard refusing unrecorded upstream edits. This could inform keeping a T3 Code fork small and reviewing what each update must preserve. | **README worth a look**: its patch records, checkpoint intake and guard describe a repeatable upstream method the owner could copy; its feature patches serve one cluster. |
| gboyles2paperclipAI/paperclip | LICENSE at HEAD: MIT License; identical to upstream LICENSE.; TypeScript (ui/src, server/src, packages/*); 0 stars; default-head commit 2026-11-28 | a fork of Paperclip that, in its governance documents, carries release identity, budget and cost rules, recovery guards and approval scopes, with a register of intended upstream differences. | Its divergence register could inform upstream updates: each difference has a reason, commits, conflict area and retirement condition, including protections lost during reconciliation. Commit subjects also describe coordination of decisions awaiting a person; the depth of that feature is unconfirmed. | **README worth a look**: its divergence register and reconciliation contract could inform following upstream; a commit mentions human-decision coordination, whose depth remains unconfirmed. |
| cromulus/paperclip | LICENSE at HEAD: MIT License; identical to upstream LICENSE.; TypeScript (server/src, ui/src, packages/*); 0 stars; default-head commit 2026-12-01 | a fork of Paperclip that, in its deployment documents, carries Google API connections, a wiki plugin build and SSO in front of the server for one organisation. | Its documents describe a daily upstream merge into a review branch and a draft PR, with no automatic deployment. The deployment note lists behavior to preserve and migration handling. These could inform a simple upstream-following method; its feature changes serve one deployment. | **README worth a look**: its daily review-branch merge, draft PR and preservation checklist could inform following upstream; its own changes serve one deployment. |
| atarim-info/paperclip | LICENSE at HEAD: MIT License; identical to upstream LICENSE.; TypeScript (packages/adapters, ui/src, server/src); 0 stars; default-head commit 2026-12-02 | a fork of Paperclip that, in its commits and adapter documents, adds local harness adapters, deployment and review skills, and small UI fixes. Its root README is upstream’s. | Its commits add crush-local, freebuff-local, kilocode-local and mimo-local under packages/adapters/, with matching docs/adapters/ guides. These could widen the harness list through Paperclip’s adapter seam; task-status tab icons and linked approval references are smaller UI ideas. | **README worth a look**: its documented local adapters widen Paperclip’s harness list through an existing seam; they do not introduce a new orchestration model. |
| amynoox/paperclip | LICENSE at HEAD states the MIT License, Copyright (c) 2025 Paperclip AI; identical to the upstream LICENSE.; TypeScript; 0 stars; default-head commit 2026-11-25 | a fork of Paperclip that tracks a named upstream nightly on a branch per baseline; its README and files show each of its changes as a numbered patch record with its own tests and a condition for retiring it. | Its files describe a per-patch ledger with problem, reason, tests, rollback and retirement conditions, and a pin of the upstream baseline (studio/patches.json, studio/upstream.json), which bears on folding in upstream updates; its commits add a priority filter on the Tasks page, question cards rendered as Markdown and per-agent writable folders. | **README worth a look**: the method of carrying patches over an upstream nightly, each patch recorded with tests, rollback and a retirement condition, is visible from its studio/ files; its code changes are fixes, not new capabilities. |
| copystring/paperclip | LICENSE at HEAD states the MIT License, Copyright (c) 2025 Paperclip AI; identical to the upstream LICENSE.; TypeScript (its own files are JavaScript scripts, JSON and a YAML workflow); 0 stars; default-head commit 2026-10-25 | a fork of Paperclip that holds a 'canary train': a list of upstream and own pull requests to apply on top of upstream, and a workflow that builds and tests that combination on a schedule. Its commits add no product feature. | Its files describe a scheduled build of upstream plus maintained patches, each pinned by pull request head commit, with a sha256-pinned integration patch where a pull request does not apply cleanly (ops/canary-train/patches.json, .github/workflows/canary-patched.yml); this bears on following an upstream project. | **README worth a look**: it adds only a way of following upstream, a scheduled patch-train build over upstream with tests and a migration check, and the idea is visible from two files. |
| dakkah-core/paperclip | LICENSE at HEAD states the MIT License, Copyright (c) 2025 Paperclip AI; identical to the upstream LICENSE.; TypeScript (its own files are JavaScript .mjs scripts); 0 stars; default-head commit 2026-11-12 | a fork of Paperclip that keeps its own integration as an external adapter package and a set of upstream-qualification scripts; its few edits to upstream files are declared one by one in a JSON file that CI checks. | Its files describe a manifest of the directories the fork owns and of each change it makes to upstream files, with purpose, invariant, paths and tests, checked in CI (config/upstream/integration.json, scripts/upstream, .github/workflows/cityos-upstream.yml); keeping a product in an external adapter bears on following upstream. | **README worth a look**: its written boundary for following upstream, owned directories plus each core edit declared and checked in CI, is an idea usable for a fork of T3 Code, visible from its files. |
| DF-Studios-App/paperclip | LICENSE at HEAD states the MIT License, Copyright (c) 2025 Paperclip AI; identical to the upstream LICENSE.; TypeScript; 0 stars; default-head commit 2026-11-17 | a fork of Paperclip that serves internal development; its commits add an adapter for the Antigravity CLI and company-shared accounts with quota failover; its documents say which upstream workflows it disables and how it merged upstream. | Its documents describe a merge plan with a fork-only list and a take-upstream, keep-fork or reconcile conflict policy plus a migration check (doc/plans/2026-11-16-antigravity-upstream-sync.md); its commits add an agy-local harness adapter with per-account quota view and failover, and managers cancelling and waking their reports' runs. | **README worth a look**: its written plan for an upstream merge, with a fork-only list and a keep, take or reconcile conflict policy, bears on folding in upstream updates; its code additions alone would not. |
| Fox0074/paperclip | LICENSE at HEAD states the MIT License, Copyright (c) 2025 Paperclip AI; identical to the upstream LICENSE.; TypeScript (its provisioner is Python); 0 stars; default-head commit 2026-10-14 | a fork of Paperclip that is self-hosted; its commits add configured provider presets to the agent wizard and a host service that creates one isolated container per agent; it keeps its customization on a separate branch. | Its documents describe a cherry-pick runbook for upstream updates (doc/fork-maintenance.md), an optional host provisioner giving each agent its own SSH container (deploy/homelab, doc/execution-presets.md), and a team configuration with versioned prompts and budget hard stops (deploy/team), which bear on named agents and following upstream. | **README worth a look**: its upstream runbook and its per-agent isolated containers and versioned team prompts are visible from its documents; the code is small and was written in two days. |
| cralves2010/paperclip | LICENSE at HEAD states the MIT License, Copyright (c) 2025 Paperclip AI; identical to the upstream LICENSE.; TypeScript; 0 stars; default-head commit 2026-10-01 | a fork of Paperclip that a company publishes as a white label, whose commits add a Slack cockpit sidecar and an agent-outputs plugin; a weekly workflow tries to rebase its branding branch on upstream and files an issue on conflict. | Its workflow describes a weekly fast-forward-and-rebase sync with git rerere that opens or updates a GitHub issue naming conflicting files (.github/workflows/sync-upstream.yml); its commits add a Slack sidecar, a Claude runner image and an agent-outputs plugin. | **README worth a look**: its scheduled rebase on upstream with rerere and an issue on conflict is a pattern worth a line, though the measured branch has not taken upstream since; the rest is the company's own. |
| alvarovillalbaa/agents-os | LICENSE at HEAD states the MIT License, Copyright (c) 2025 Paperclip AI; identical to the upstream LICENSE.; TypeScript; 0 stars; default-head commit 2026-11-10 | a fork of Paperclip that now holds Paperclip plugins, a CRM, Missions and a Shared Harness, each packaged and tested against a published Paperclip release without modifying its core. | Its extension READMEs describe Missions, ordered checkpoints over native tasks with evidence reviews, pause, replanning and explicit completion, bearing on pipelines; a Shared Harness of planner and operator agents sharing one company skill; and a CRM linked to tasks. Building on the plugin interface of a pinned release bears on following upstream. | **README worth a look**: Missions bears on pipelines, and building on the plugin interface of a pinned release instead of patching the core is a way to stay on upstream; visible from extension READMEs, one day's work. |
| gugow06/hive | LICENSE at HEAD states the MIT License, Copyright (c) 2025 Paperclip AI; identical to the upstream LICENSE.; TypeScript; 2 stars; pushed 2026-11-27; default-head commit 2026-11-27 | a fork of Paperclip that rebrands it as Hive and, its README says, adds a shared Markdown knowledge base with a graph view and a memory skill for agents; its commits also add Oracle Cloud object storage with a CI pipeline. | Its README describes a company knowledge base of Markdown documents in folders linked with wikilinks, shown as a tree or a graph, which agents consult before a task and lead agents curate, with a memory skill on by default; this bears on a memory layer and on navigating documents. | **README worth a look**: its README's company-wide linked Markdown memory, consulted by agents and curated by lead agents, bears on the memory layer and document navigation; the code is small and partly a rebrand. |
| carherpi/paperclip | LICENSE at HEAD states the MIT License, Copyright (c) 2025 Paperclip AI; identical to the upstream LICENSE.; TypeScript (desktop shell in Rust, desktop/src-tauri); 0 stars; default-head commit 2026-09-13 | a fork of Paperclip that, its README says, adds a macOS desktop shell that opens a local Paperclip instance in a native window, manages its background service and uses only subscription sign-in through the official CLIs. | Its desktop README describes a Tauri 2 host that installs and reconciles a local Paperclip service as a LaunchAgent, keeps work running when the window closes, shows a recovery screen, and a subscription-only mode signing in through the Codex and Claude Code CLIs; this bears on a desktop app. | **README worth a look**: its README's macOS desktop shell for Paperclip, which the upstream README lists as not started, bears on the desktop app need; all its commits are from one day and nothing followed. |
| box-ai-apps/paperclip | LICENSE at HEAD states the MIT License, Copyright (c) 2025 Paperclip AI; identical to the upstream LICENSE.; TypeScript; 0 stars; default-head commit 2026-10-03 | a fork of Paperclip that, its commits show, adds a relay client so an instance can publish itself through an outbound tunnel, with a relay settings page, CLI wiring and deployment notes. | Its package README describes reaching an instance behind NAT or a firewall by dialing out over WebSocket, with per-user relay credentials stored hashed, a refusal to publish an instance in local_trusted mode and protocol conformance vectors shared with a separate relay server repository; this bears on several people using one instance. | **README worth a look**: its relay client bears on several people reaching one instance from anywhere; the package README makes the idea clear, but the relay server is in another repository, not confirmed. |
| Mr-Dark-debug/Moonfold | MIT License, Copyright (c) 2026 T3 Tools Inc. (the upstream's MIT notice kept); TypeScript; 5 stars; pushed 2026-11-27; default-head commit 2026-11-27 | a fork of T3 Code that, when an agent hits its usage limit, stops the turn and continues the task in another agent with a redacted brief. | its README says: automatic hand-off to another harness on a usage-limit signal, with a brief the person can read first. | **watch**: For several harnesses and usage limits it is aimed at a gap between T3 Code's portable hand-off on a manual provider switch and Paperclip's wait for the limit to reset, but it is a beta whose README lists only Codex and Claude Code as verified for hand-off. |
| andreasmolnardev/codewise | LICENSE at HEAD: MIT License, identical to the upstream's LICENSE file.; TypeScript (apps/server, apps/web, apps/desktop, packages/*); 0 stars; default-head commit 2026-10-19 | a fork of T3 Code that, under the upstream's README, adds a layer called Subpolar in several packages, running agent work in Docker-backed environments behind a manager and a gateway, reached through T3 Code's generic ACP adapter. | Its packages and documents (packages/subpolar-*, docs/subpolar/upstream-compatibility.md) describe an environment manager giving each workspace its own container without network, a managed ACP proxy to workers, provider-scoped agent profiles, MCP administration with credentials brokered outside workers, a tool registry and a gateway image, which bear on running agents on cloud infrastructure. | **watch**: its own document calls a full client turn, a real Pi turn and the production gateway unverified, with no commit since 2026-10-19; new commits and a verified end-to-end turn would justify a sheet. |
| TemMax/t3code | LICENSE at HEAD: MIT License, identical to the upstream's LICENSE file.; TypeScript (apps/server, apps/web, apps/desktop, packages/*); 2 stars; pushed 2026-11-28; default-head commit 2026-11-28 | a fork of T3 Code that, under the upstream's README, adds by its commits thread groups with a lead, a board of topics per lead, a Grok provider package, preference sync and a shared prompt stash. | Its commits add thread groups whose agents queue to each other, report to their lead and see their group (apps/server/src/orchestration-v2/GroupReportReactor.ts), a board of topics per lead thread (migration 120_GroupBoard, apps/web/src/components/board), and a packages/provider-grok harness package; Paperclip and the Symphony already bring roles and a board. | **watch**: nothing beyond its commits and code describes the lead-and-workers group board; a document of the group board or more work on it would make it worth a sheet. |
| AIdoesmyjob/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc., the same file as upstream's.; TypeScript; 0 stars; default-head commit 2026-12-02 | a fork of T3 Code that, by its commits, adds a 'Commander': an agent thread that watches other threads across local and linked machines, wakes on their events, rolls its context over nightly and keeps a work board; its README is still upstream's. | The recorded commit subjects and file changes describe cross-machine supervision of threads, with active, blocked, failed and watched work, pull-request counts and mobile handoff. Orkas already describes a Commander that plans, delegates and combines work. The fork's particular thread and machine supervision remains an implementation lead. | **watch**: a supervisor agent with a cross-machine work board bears on named-agent and board needs, but sits behind an environment flag with one person's constants, undocumented; a write-up or general version would count. |
| ajagekarakshay/t3code-gpui | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc., the same file as upstream's.; Rust (crates/) beside the inherited TypeScript tree; 0 stars; default-head commit 2026-10-13 | a fork of T3 Code that begins a Rust rewrite of its desktop and environment server with GPUI Kit and the Agent Client Protocol, driving Claude Code and Codex through ACP adapters. Its README says the migration is in progress and not feature-complete. | Its commits add Rust crates for a server with pairing, history paging, worktree flows and T3 Connect linking (crates/server, crates/acp, crates/connect). A Rust T3 Code server would bear on the owner's 'one backend' need, since the Symphony's server is Rust. | **watch**: it could stand in for T3 Code's backend, but its commits stop on 2026-10-13; new commits and the native server advertising orchestration V2 compatibility to existing clients would make it worth reading. |
| hoangvu12/laplus | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc., the same file as upstream's.; TypeScript (apps/web) and Rust (server/); 1 stars; default-head commit 2026-09-07 | a fork of T3 Code that becomes a desktop client for the claude CLI: a Rust server driving the agent, a Tauri window and a React UI derived from T3 Code's, published as an npm launcher and a Windows installer. | Its commits add a Rust server answering a counted subset of T3 Code's RPC contracts, with a parity ledger (.scratch/contract-parity/ledger.md) saying how to recount them. A Rust backend behind T3 Code's UI would bear on the owner's 'one backend' need; only Claude is driven. | **watch**: a Rust backend behind T3 Code's UI bears on the 'one backend' need, but it drives one harness and stops on 2026-09-07; later commits and a parity recount against current T3 Code would count. |
| eminuckan/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc., the same file as upstream's.; TypeScript; 0 stars; default-head commit 2026-09-20 | a fork of T3 Code that adds model routing ('Jev') and managed agent teams; its README says little beyond that, and its commits add acceptance-driven teams, reviewed model pools and named agents in a native panel. | Its commits add named agents in teams with durable managed runs, which would bear on agents used by role; its README does not describe them. | **watch**: teams of named agents bear on the owner's needs, but its commits stop on 2026-09-20 and its README does not describe them; new commits and a README describing the teams would make it worth reading. |
| benwilliams0540/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc.; identical to the upstream LICENSE; TypeScript; 0 stars; default-head commit 2026-12-01 | a fork of T3 Code that, by its README, is a prototype shared workspace for people and agents in rooms and channels. This repository holds the clients and agent connectors (OpenClaw and native T3 runtimes); the rooms backend is a separate repository. | Its README describes several people on one instance: rooms with self-hosted sign-in, invitations, room admins and channels, conversation records kept while the agent runtime is down, resident agents reading shared files and diffs, a 'Needs you' dashboard and a headless human MCP server (packages/rooms-human-mcp). | **watch**: it aims at several people on one instance, but membership and history live in a separate Rails and PostgreSQL backend not reachable anonymously; that backend published, or roadmap issue 26 accepted, would show it. |
| linas-lin/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc.; identical to the upstream LICENSE; TypeScript; 1 stars; pushed 2026-12-03; default-head commit 2026-11-27 | a fork of T3 Code that its maintainers call CT Code, customised for a company's internal studio; its README covers only installation and its commits show the rest. | Its commits add a Slack relay in which agents read and answer threads; a personal agent with memory and reflection behind a global toggle that is off by default; a plugin host with settings and keybindings; a multi-repository code explorer; a Monaco diff review workspace; tag-based thread groups. | **watch**: commits claim a personal agent with memory and reflection, off by default, and a Slack relay, undocumented, for one company; a document on that memory, or commits past its first week, would show it. |
| eriqueo/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc.; identical to the upstream LICENSE; TypeScript; 0 stars; default-head commit 2026-12-02 | a fork of T3 Code that keeps the upstream README; its commits add a tracker sidebar that reads work items, domains and domain orchestrators from an outside hub, links conversations to work records and starts close-out agents from a work page. | Its commits add conversations filed under tracker domains and subdomains, bot conversations under their own heading, roadmap and project actions drawn from the hub, and Codex instances confined to a workspace in a separate process per thread; the board itself lives in the unnamed outside hub. | **watch**: its commits show a work tracker bearing on the board need, but the board lives in an unnamed outside hub; a README or document naming the hub and whether it is published would show it. |
| Atheal9k/cloud-agents | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc.; identical to the upstream LICENSE; TypeScript; 0 stars; default-head commit 2026-09-22 | a fork of T3 Code that adds cloud agents, per its commits and folders: agents and environment builds run in Daytona sandboxes, with team pools and self-hosted machines; its README is still the upstream's. | Its commits add a Daytona runtime with secured provider and Git credentials, scheduled runs and automations, agents triggered from GitHub feedback and CI autofix, persistent assistants, team collaboration and team pools, and multi-repository environments: possibly the cloud and several-people needs. | **watch**: its commits add cloud sandboxes, team pools and scheduled runs, but all fall within six days in September with no upstream merge; new commits, a merge or a README on the runtime would show it. |
| arthur-cma/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc.; identical to the upstream LICENSE; TypeScript; 0 stars; default-head commit 2026-10-28 | a fork of T3 Code that keeps the upstream README and has twelve commits on one day, all in apps/web, adding groups, spaces where people and agents talk, with members, direct messages, an org chart, a meeting room and markdown pages. | Its commits add group spaces with mentions of people and agents, invite codes, people with their own AI bindings, a configuration dialog for each agent, markdown pages with wikilinks, backlinks and a page graph, and a board view; the groups may live only in the browser. | **watch**: its commits touch several people, named agents, documents and a board, but are one day of web-only work; server changes that store groups and people, and later commits, would show it. |
| Mohamad82Bz/t3-code | LICENSE at HEAD states the MIT License; identical to the upstream's LICENSE file; TypeScript; 2 stars; pushed 2026-11-25; default-head commit 2026-11-25 | a fork of T3 Code that keeps the upstream README; its commits add bot profiles, session cost, session spectators, quota views and fixes kept across upstream releases. | Its commits add bot profiles with a launcher and avatars, a live estimated session cost in the composer and remote session spectators in the sidebar, bearing on named agents, cost counting and several viewers. | **watch**: only commit subjects speak, two on bots. A document or more commits showing bots with their own instructions, tools or memory, or cost kept per task, would show it worth reading. |
| DROWNING2003/fork.t3code | LICENSE at HEAD states the MIT License; the file is identical to the upstream's LICENSE.; TypeScript; 0 stars; default-head commit 2026-09-13 | a fork of T3 Code that runs agent sessions in hosted sandboxes from one vendor through a web surface limited to sandboxes; its README is an older copy of the upstream's. | Its commits add a sandbox client (packages/sandbox-client) and a sandbox-only web surface that creates, probes and connects to hosted sandboxes, uploads workspace files, previews and deploys to Vercel, which bears on running agents on cloud infrastructure. | **watch**: its sandbox commits bear on running agents in a cloud, but it is tied to one sandbox service; its own README, renewed commits or an upstream merge would show more than a stopped experiment. |
| bigx333/t3code | LICENSE at HEAD states the MIT License; the file is identical to the upstream's LICENSE.; TypeScript; 0 stars; default-head commit 2026-12-01 | a fork of T3 Code that, by its commits, ports group conversations across models, a skills library shared by harnesses and accounts, a Pull Request Oracle and a bundled skill pack with role-based delegation; its README is the upstream's. | Its commits add group conversations of several models, a skills library shared across harnesses and accounts, and a vendored skill pack whose skills delegate to role seats with models, synced by a script recording its source (packages/pstack/UPSTREAM.json). These bear on agents used by role. | **watch**: roles and group conversations bear on the owner's needs, but the source of its ports is unconfirmed; a README of its own, that source or continued work would show it deserves a sheet. |
| AronForti/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc., the same file as the upstream's LICENSE.; TypeScript; 0 stars; default-head commit 2026-11-08 | a fork of T3 Code that its maintainers keep for personal use, whose commits add a Second Brain mode across providers; its README is still the upstream's. | Its commits add a Second Brain mode (an LLM wiki and Obsidian) for every provider, a side panel running one-shot jobs with a default model per action, a quick-ingest bar for PDFs, links and videos, and MCP servers installed once for all providers. | **watch**: a wiki-style memory shared by every harness bears on their memory layer, but there are few commits and no document; a document of the Second Brain store and commits after 2026-11-08 would show it. |
| dtegegn/t3code_letstand | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc., the same file as the upstream's LICENSE.; TypeScript; 0 stars; default-head commit 2026-11-27 | a fork of T3 Code that is named Letstand, slimmed to Windows, macOS and web, and that its README calls a desktop home for projects' agent offices; its commits give each project desks, custom agents with their own files, and a chat each. | Its commits add an Office page with desk files and a front-desk brief, a desk builder, an agent library that loads prepared agents as desks, office routing, guardrails and access, and a built-in development cycle for product builds. | **watch**: named agents with their own files and access, loaded from a library, bear on their named agents; documents of desks and routing, and work after 2026-11-27, would show it. |
| eachann1024/t3code | MIT License in LICENSE at its newest commit, byte-identical to upstream's; TypeScript; 0 stars; default-head commit 2026-12-03 | a fork of T3 Code that, renamed Cooool Agent, its commits detach from upstream, cut to three harnesses (Antigravity, Pi, OpenCode) and strip of tests and the voice module; its short README says little. | Its commit subjects add a 'Bot' that dispatches task work asynchronously, keeps memory upkeep threads, puts the owner's requests first in its queue, wraps up tasks and passes events through a five-stage trigger pipeline with a 'semantic gate'. | **watch**: a named bot with memory and a queue touches the named-agent need, but nothing is written about it and it dropped tests and most harnesses; a document describing the bot would justify reading. |
| Arthur-galvao/t3code | MIT License in LICENSE at its newest commit, byte-identical to upstream's; TypeScript; 0 stars; default-head commit 2026-11-29 | a fork of T3 Code that is a personal fork whose README is still upstream's; its commits add memory tools shared by every provider, automatic distillation of lessons synced to Obsidian notes, context compression and token spend per run. | Its commit subjects add `memory_search` and `memory_write` MCP tools for every provider on a shared per-user agent memory directory scoped to the thread's project, automatic lessons injected into later runs, real token spend per run per provider, and a 'blind judges' review skill. | **watch**: memory and lessons across harnesses touch the memory layer and token counting, but nothing is written about them; a document describing its memory and lesson loop would show whether it deserves a sheet. |
| ticodb/t3code | MIT License in LICENSE at its newest commit, byte-identical to upstream's; TypeScript; 1 stars; pushed 2026-12-02; default-head commit 2026-12-02 | a fork of T3 Code whose README is still upstream's; its commits add configurable agent roles, delegation of child tasks by role, question cards answered in one stepper, and A2UI forms whose buttons message the thread. | Its commit subjects add agent roles set in settings, child tasks delegated by role with fallbacks shown on task cards, agents asking questions as cards with every open card answered in one stepper and a dismissed card reopened, and a packages/a2ui for forms. | **watch**: roles and a stepper over open questions touch agents by role and the decision queue, but it is small and undocumented; roles with own instructions and permissions, or a cross-thread queue, would justify a sheet. |
| aasd13121/t3code | LICENSE at HEAD of the default branch: MIT License, Copyright (c) 2026 T3 Tools Inc.; identical to the upstream LICENSE. The task-board branch's licence was not read.; TypeScript (upstream code; its own changes on the default branch are YAML workflows); 0 stars; default-head commit 2026-11-27 | a fork of T3 Code that publishes a Windows build from a task-board branch, kept in step with upstream nightlies by a scheduled job; its default branch carries only two workflows and its README is upstream's. | Its workflow repairs merge conflicts in flat JSON files (the agent context budget and locale catalogs) on its own, otherwise aborts and opens an issue. What the task-board branch adds is not confirmed. | **watch**: it would become worth a sheet if its task-board branch shows a task board in its code or documents; nothing read so far confirms what that branch adds. |
| AgentWorkforce/t3code | LICENSE at HEAD: MIT License, Copyright (c) 2026 T3 Tools Inc.; identical to the upstream LICENSE.; TypeScript; 1 stars; pushed 2026-11-13; default-head commit 2026-10-08 | a fork of T3 Code that keeps its README unchanged and whose commits add an Agent Relay provider adapter and hooks that surface Claude and Codex sessions started outside T3 Code; its newest commit reverts a merge. | Its commits add an Agent Relay provider (published by the organisation behind agentworkforce/relay) that discovers, spawns and shows Relay workspace agents as T3 Code threads, and authenticated hooks for outside sessions: a possible seam for more harnesses and agents messaging each other. | **watch**: new commits, a release, or the Relay adapter reaching upstream T3 Code would show it worth reading; its work stopped on 2026-10-08 with a revert of a merge. |
| AlexanderDotH/better-t3code | LICENSE at HEAD states the MIT License (Copyright (c) 2026 T3 Tools Inc.), byte for byte the upstream file; TypeScript; 0 stars; default-head commit 2026-12-02 | a fork of T3 Code that is named Better T3 Code and whose README is still an older upstream README; its commits add Deep Plan, usage insights and prices, bundled skills, read-only chat tools, voice controls, a project indexer and settings pages. | Its commits add chat and planning improvements, not a board, roles or several people. Its docs/operations/fork-production-safety.md documents a guard that disables release and deploy workflows copied from upstream unless a repository variable opts in. | **watch**: its README states nothing of its own; it would count if it documented what it is, or if Deep Plan (checklists, sources, a review card) grew into shared plans or tasks. |
| aminosman/t3code | LICENSE at HEAD states the MIT License (Copyright (c) 2026 T3 Tools Inc.), byte for byte the upstream file; TypeScript; 0 stars; default-head commit 2026-11-12 | a fork of T3 Code that is released as Roost, with a mobile app built around Home, Chats, Meetings and Usage tabs; its commits added a card wall of threads and removed it from this repository on 2026-11-08. | Its commits once added a Trello-style card wall of threads (columns, assignment, comments, agents driving cards to done with approval gates, two reviewers when needed), then removed it as its own app, whose location is not confirmed. As it stands: recorded meetings on the phone and MCP OAuth through a fixed loopback redirect. | **watch**: the agent task board it once had is gone from this code; it would count if the card wall app were published as a repository. |
| caozisheng/oh-my-t3code | LICENSE at HEAD states the MIT License (Copyright (c) 2026 T3 Tools Inc.), byte for byte the upstream file; TypeScript; 1 stars; pushed 2026-12-03; default-head commit 2026-12-03 | a fork of T3 Code that its description says adds 'thinkrail features', while its README says only that it is an unofficial fork with a Windows release workflow; its commits add todo, specs and dashboard panels and an oh-my-pi ACP preset. | Its commits add a Specs panel that discovers spec files in the repository, todo panels with nested execution steps and a read-only session dashboard, from commit subjects only. | **watch**: it would count if its specs and todo panels grew into a spec or task workflow, or if its README said what thinkrail is. |
| brokes6/t3code | LICENSE at HEAD states the MIT License (Copyright (c) 2026 T3 Tools Inc.), byte for byte the upstream file; TypeScript; 0 stars; default-head commit 2026-12-03 | a fork of T3 Code that keeps the upstream README; its commits add thread cost, context, limits and spend budgets in the composer, model pricing settings, worker presets with tracked costs and task steps above the composer. | Its commits add cost and a spend budget per thread inside T3 Code, which bears on cost per task (counted per task in Paperclip, here per thread), from commit subjects only. | **watch**: a small cost-per-thread addition; it would count if spend budgets were enforced per task on the server and documented. |
| andreabreu/agent-os | LICENSE at HEAD: MIT License, byte-identical to upstream's LICENSE (not changed); TypeScript; 0 stars; default-head commit 2026-12-01 | a fork of Paperclip that, by its commits and documents, adds a workflow engine with human gates: versioned graphs of agent, approval, form and human steps that run on a case. | Its commits add versioned workflows with approval gates opening in the existing decision queue, forms, human steps, reminders, escalation to a responsible person, a simulator and a visual editor, specified first in spec files; this bears on shared pipelines and decisions waiting for a person. | **watch**: its README is still upstream's and its own document says the run interface is missing; a README or guide of its own, the run interface landing and continued upstream merges would show it worth reading. |
| designingitcom/paperclip | LICENSE: MIT License, byte-identical to the upstream's LICENSE; TypeScript; 0 stars; default-head commit 2026-12-02 | a fork of Paperclip that adds an 'Agent Sources' plugin, a pilot keeping an agent's AGENTS.md and supporting files in a GitHub repository and syncing them into Paperclip agents, plus OpenTelemetry diagnostics and workspace cleanup fixes. | Its README describes agent instructions versioned in git and pulled into named agents at an immutable commit, up to 20 agent mappings per company, authorized by the acting user's own GitHub grant, with a preview, per-file verification and a receipt of the source commit. | **watch**: bears on named agents with instructions kept across projects, but is a one-day pilot and upstream already syncs skills from GitHub; would show worth by leaving pilot, publishing on merge, and use beyond one agent. |
| digitiamo-agency/paperclip | LICENSE: MIT License, byte-identical to the upstream's LICENSE; TypeScript; 0 stars; default-head commit 2026-10-15 | a fork of Paperclip, published by an agency, that adds a per-company dialogue language, a free-tier LLM gateway plugin and a Dokploy deployment. Its README is the upstream's. | Its repository describes following the upstream by selective porting: a script that gathers the upstream delta without merging, and an agent skill meant to sort upstream commits into TAKE / ADAPT / SKIP / DEFER against a manifest of the fork's own surfaces, before any merge. | **watch**: close to an agent folding in upstream updates, but the named skill and manifest are not at HEAD and it never merged upstream; worth reading once the skill is committed and used for a sync. |
| byhashdong/paperclip | LICENSE at HEAD states the MIT License, Copyright (c) 2025 Paperclip AI; identical to the upstream LICENSE.; TypeScript; 0 stars; default-head commit 2026-11-22 | a fork of Paperclip that, its commits show, adds automatic assignment of tasks to agents and model selection by task difficulty, routing of GitHub operations across several accounts and a view of what a live run is doing; its README is upstream's. | Its commits add choosing an agent for an unassigned task by capability, quota, cost and load, difficulty tiers that set a task's model and effort, several GitHub accounts, and run stall flags; routing by cost and difficulty bears on agents by role and cost per task. | **watch**: routing by cost and difficulty bears on agents by role and cost per task, seen only in commit subjects; a document describing that routing, or commits keeping pace with upstream, would show it. |
| AeyeOps/Orkas | LICENSE at its head: MIT License, the same file as the upstream's LICENSE at the shared commit; TypeScript; 0 stars; default-head commit 2026-11-18 | a fork of Orkas that keeps the Electron app with its Commander and specialist agents; its README is an earlier copy of the upstream's, and its own commits add local CLI agents over ACP and let it drive external CLI agents without a built-in model. | Its commits add Cursor, Grok and Antigravity as local CLI agents over ACP beside the upstream's harnesses, external CLI agents usable with no built-in model, a resumed CLI agent told what teammates wrote meanwhile, and a saved executable path per CLI. Whether the ACP seam takes any ACP agent is not shown. | **watch**: more harnesses over ACP bear on several-harness support; worth a sheet once it has a README of its own, an ACP seam taking any ACP agent by configuration, and merges bringing it close to upstream. |

### Skipped

| Repository | Licence, language, stars, activity dates | What its README says it does | Why it is skipped |
|---|---|---|---|
| zesthq/bizbox | MIT; TypeScript; 13 stars; pushed 2026-12-02; default-head commit 2026-10-13 | A fork of Paperclip whose README presents it as orchestration for companies run by agents, with org charts, budgets, governance, goal alignment, heartbeats, several companies per deployment and audit trails. | for a company of agents its README describes Paperclip's own ground, and what it adds over Paperclip is not confirmed; like tickernelz/wardmote, a fork of Paperclip that no longer takes upstream's commits |

## How it was measured

Every row is from the survey whose method and limits are in [its own
account](orchestration-landscape.md#how-it-was-measured) and [its
limits](orchestration-landscape.md#not-established): the figures are GitHub's as read on the
survey's day, a project read in code was read at the commit its account names and not run, and a row
not read in code is a lead from its README or from the entry of a list, never a finding.
