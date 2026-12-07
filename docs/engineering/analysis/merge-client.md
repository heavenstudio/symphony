# The client

Recommend **Symphony as the first-release shell**: open a factory task and its review evidence,
then enter a coding child with an adapted T3 turn, permission and diff view. Keep named-agent
chat and fresh personal chat directly reachable without a project. Put company approvals and
spend under the selected company. This retains the working web/phone delivery path while adding
the missing coding interaction on demand. The [pending choice](#merge-client-workspace) selects
this shell direction. The [host decision](merge-one-backend.md#merge-backend-authority) selects
Symphony's Rust backend and selected T3 thread UI/interaction logic; it leaves the complete shell
choice open. Full T3 protocol parity and the Node backend are outside that scope.
The product also requires a standalone local factory and remote factory access on iOS, Android,
macOS, Linux and Windows. The selected store design uses authoritative SQLite for a standalone
factory and PostgreSQL for a shared factory reached through its API. A shared Rust local engine
and opt-in peer hosting remain proposed implementation, as
[local and connected factories](local-and-remote-factories.md) specifies.
Keep the React web workspace. Cross-platform packaging and mobile rendering comparisons are
technical studies, not the current native UI brief. The
[native workspace design](local-and-remote-factories.md#native-workspace-and-remote-execution)
covers Electron, iPhone and iPad and needs its own owner-reviewed result. The shell proposal in
this document neither supplies that result nor blocks the design work. Sharing the engine
requires no single UI toolkit. Browser delivery alone does not meet the requirement.

**T3 Code as the complete shell is the strongest alternative** if continuous coding and upstream
runtime/stock-client continuity become the primary release objective, and the actual combined
workflow passes current byte, interaction and reconnect gates, or the owner explicitly changes
the conflicting constraint. Today's shipped T3 browser measurements do not meet those caps.
Orkas and Paperclip supply valuable agent/context and company-approval patterns; their complete
shells leave more of the first delivery workflow to build.
The [FreeHand evaluation](freehand-evaluation.md) separates its compact coding workbench from
its agent harness and identifies interaction patterns that do not require adopting its backend.

Compare the [authentic screens](#authentic-screens-by-job), inspect the
[proposed wide and phone UI](#proposed-first-workflow), and read the
[measured costs and limits](#decision-evidence). These designs are **unimplemented**; no merged
workflow is proved. The Rust authority and staged thread direction are selected; the complete
shell, cap changes and terminal retirement remain separate.

Source baselines: Symphony `b28ecf796`, rechecked at `b67d872b2`; T3 Code
`ec128fa4f92a51b7485e94b8590a009c87b4b2f3`; Orkas
`ac61f618013532fd265f91a105448effa702a269`; Paperclip
`7636441c4619cd233cc884dee43e9e11ace5aa8e`. The source paths below refer to those pins unless
explicitly called current. New source checks establish implementation, not a working merge.
The prior [architecture](merge-architectures.md), [Orkas](../../product/analysis/orkas-evaluation.md)
and [Paperclip](../../product/analysis/paperclip-evaluation.md) studies hold the deeper inventories.

## Why this shell first

The root navigation follows the work a person must finish: **space → factory → task/root thread
→ revision-bound review**. A coding session is a child with its own turn and permission, and a
return link to that task. Personal space has **Agents** and **Fresh chat** outside the factory.
Company space has **Approvals** and **Spend**; a company switch changes the scope, not merely the
heading. This applies the [factory/task-root model](../../product/analysis/projects-sessions-agents.md#factories-task-roots-and-agents)
without treating it as shipped navigation or resolving visiting-agent eligibility.

| Complete shell | Wins today | Why it wins or loses this first release |
|---|---|---|
| **Symphony — recommended** | Existing task/board, independent commit gates, document decisions and responsive web actions; smallest measured browser visits of the two tested | Keeps the first delivery job whole. New coding child, personal chats and company destinations still need implementation. Its long-thread DOM count is a weakness, so do not copy that list into the coding child. |
| **T3 Code — conditional alternative** | Continuous coding: steer a turn, scoped tool permission, line-attached comment, virtualized thread; keeping its runtime preserves upstream behavior | Best if coding continuity dominates. Rebuilding eight absent Symphony destinations and carrying board grants/review semantics adds work; current whole-shell browser costs exceed current caps. A complete screen retains its service/runtime contracts. |
| **Orkas** | Discover a durable agent, inspect context/memory, start assistant/app work | Useful personal-work design, but classic-script Electron/IPC screens need an authenticated browser boundary, URLs, phone navigation and delivery review. That is more first-release work; no remote control port or comparable browser load is measured. |
| **Paperclip** | Company issue/inbox, explicit staffing approvals, scoped cost and budget states | Strong company-operations root if that becomes the primary product. It lacks the Git document/card and independent SHA delivery path and T3-quality coding child; company roles do not replace board powers. Its tested event-access and stale-own-comment gaps require repair. |

**Reuse is specific.** Preserve Symphony's whole task, board, document and queue screens with
their existing HTTP/feed contracts. Evaluate the pinned T3 diff controls as **component
adaptations**, supplying explicit base/head/file/comment inputs; its complete thread is coupled
to client-runtime and cannot be imported as a pure widget. Adapt the turn/permission interaction
through an owned API if its runtime cannot be retained narrowly. Redraw Orkas's durable-agent
picker/context and Paperclip's scoped approvals/spend as **interaction patterns**. This proposal
neither swaps in T3's entire kit nor promises stock-client compatibility on another host.

## Authentic screens by job

These are committed captures of the existing products, **not the design below**. Each full-size
link opens the original. Desktop captures are 1440 × 900; the Symphony phone fixture is a
390 × 844 browser emulation at 3× pixels. A report viewed on a phone still shows desktop evidence
for Orkas/Paperclip, not evidence of either product running on a phone. Pins are those above;
Symphony's roles capture is the recorded task at submitted `6b6d1e0`, while its phone view uses
the product-pictures recipe fixture. Screens show available controls; they do not prove an
integrated workflow, reconnect correctness, accessibility or a performance result.

### Review and deliver

![Authentic Symphony task: executor and independent reviewer, four met gates and a waived owner gate, each tied to recorded evidence and revision](../../product/analysis/merge-threads-and-chat/symphony-task-roles-dark.webp)

**Compare the gate rows, actor and SHA**, rather than the general visual theme. This is why the
root stays in Symphony: the unit being accepted is submitted work with independent evidence,
not a successful model turn. The pictured owner gate is waived for that task, not a general
approval policy. [Full capture](../../product/analysis/merge-threads-and-chat/symphony-task-roles-dark.webp)
· [Capture context](../../product/analysis/merge-threads-and-chat.md)

![Authentic Symphony phone fixture: recipe task in review, roles and gates showing changes requested, missing pictures and pending owner approval](../../product/pictures/task-phone.png)

The narrow view keeps the task and its blocked gates visible. It demonstrates responsive
review layout on a fixture, not a physical phone or the proposed coding child.
[Full phone capture](../../product/pictures/task-phone.png) · [Task screen](../../product/TASK.md)

### Steer, answer a command and inspect the diff

![Authentic T3 Orchard coding turn: plan, edit and Waiting for approval with Decline and Approve inside the thread](../../product/analysis/merge-threads-and-chat/t3-thread-approval-dark.webp)

**Compare the prompt's placement beside the agent's plan.** That continuity is T3's strongest
case as a full shell. Borrow it inside the child; an Allow/Decline for execution must not become
a Symphony delivery verdict. This Orchard fixture was run with the trial's harness; the screenshot
is no new model trial. [Full permission capture](../../product/analysis/merge-threads-and-chat/t3-thread-approval-dark.webp)
· [Thread evidence](../../product/analysis/merge-threads-and-chat.md)

**Same-job pair: the SMALL change in `src/app.ts`.** Both views use the same generated
branches. Compare T3's word highlighting/rename grouping with Symphony's raw patch and separate
delete/add files. These are a direct visual comparison, not two unrelated hero screens.

![Authentic T3 SMALL fixture: src/app.ts syntax colors, changed words, unchanged-line controls and grouped strings.ts to text.ts rename](../../product/analysis/merge-code-changes/t3-diff-small-hunk-dark.webp)

[T3 full SMALL capture](../../product/analysis/merge-code-changes/t3-diff-small-hunk-dark.webp).

![Authentic Symphony SMALL fixture of the same src/app.ts: raw patch text and the rename listed separately as deleted strings.ts and added text.ts](../../product/analysis/merge-code-changes/symphony-diff-small-hunk-dark.webp)

[Symphony full SMALL capture](../../product/analysis/merge-code-changes/symphony-diff-small-hunk-dark.webp).
Cold open + expand in fresh cache-off Chrome, n=3: median main-thread CPU **0.040 s Symphony /
0.490 s T3**. T3 reopening cost **0.228 s**, with no new diff script. This buys richer review at
an on-demand cost, not free root navigation. The shared host load was unrecorded and runs were
not fully interleaved; neither server was metered. On the same LARGE generated file,
[T3 reaches line 19,999](../../product/analysis/merge-code-changes/t3-diff-large-end-dark.webp),
while [Symphony marks its 256 KiB cutoff](../../product/analysis/merge-code-changes/symphony-diff-large-cut-dark.webp),
about 14,850 lines in. The smaller Symphony workload is not equivalent complete-file rendering.
[Diff measurement and limits](../../product/analysis/merge-code-changes.md#what-it-costs-to-open).

![Authentic T3 diff trial: changed line 14 with an inline question and the m00.ts L14 reference attached to the composer](../../product/analysis/merge-code-changes/t3-diff-line-comment-chip-dark.webp)

**Compare the selected line and attached composer reference.** Keep that relationship when
adapting the diff. This generated diff fixture proves visible line-comment controls, not a port
or independent review authority. [Full diff capture](../../product/analysis/merge-code-changes/t3-diff-line-comment-chip-dark.webp)
· [Diff method](../../product/analysis/merge-code-changes.md#how-it-was-measured)

### Find a continuing agent or start fresh

![Authentic Orkas AI Team profile for OrchardKeeper with Use, Edit, instructions and an unset workflow](../../product/analysis/orkas-evaluation/orkas-agent-detail.webp)

**Compare the persistent agent identity with Symphony's task-role handles.** A personal agent
needs its own destination and a fresh context action; a new task session is not that agent.
This local source run had no model. [Full profile](../../product/analysis/orkas-evaluation/orkas-agent-detail.webp)
· [Agent trial](../../product/analysis/orkas-evaluation.md#what-running-it-showed)

![Authentic Orkas Orchard project with Commander composer, two to-dos and a saved north-field fact in the project Memory panel](../../product/analysis/orkas-evaluation/orkas-project-memory.webp)

**Compare the visible context scope.** The saved fact says “Every conversation in this project.”
Carry explicit context selection into direct personal chat; this picture does not establish
cross-project model recall or project-free chat behavior. [Full context capture](../../product/analysis/orkas-evaluation/orkas-project-memory.webp)
· [Orkas context](../../product/analysis/orkas-evaluation.md#how-orkas-is-built)

### Approve company work and check spend

![Authentic Paperclip Orchard Works staffing request: hire Sparrow as Engineer, linked issue ORC-87, and Approve, Reject and Request revision actions](../../product/analysis/paperclip-evaluation/paperclip-hire-approval.webp)

**Compare company identity, request payload and linked issue.** This action approves staffing,
not a shell command or commit. Keep a distinct company approval destination with the right
actor grant. [Full approval capture](../../product/analysis/paperclip-evaluation/paperclip-hire-approval.webp)
· [Paperclip trials](../../product/analysis/paperclip-evaluation.md#how-it-was-measured)

![Authentic Paperclip budget fixture: one pending override and paused agent Gus after 4 cents of spending against a 3-cent limit](../../product/analysis/paperclip-evaluation/paperclip-budget-stop.webp)

**Compare recorded spend, limit and resulting state.** Borrow a visible scoped budget signal;
the screenshot's hard stop is Paperclip behavior, not a proposed Symphony usage throttle.
Synthetic fixture values are not subscription prices or a merged ledger.
[Full budget capture](../../product/analysis/paperclip-evaluation/paperclip-budget-stop.webp)
· [Cost study](../../product/analysis/paperclip-evaluation.md)

## Proposed first workflow

**Proposed, unimplemented UI design — illustrative Orchard fixture.** The wide screen and phone
layout depict one task with a child coding turn, then a submitted revision ready for independent
review. They combine states for design inspection; they are not captures of a running merge.
The phone drawing is a scrollable page, with the primary permission action beside its exact
command and a return to the root after the child. Open either original to inspect text at 1:1.

![Proposed unimplemented wide workspace: Orchard Works company, Orchard factory root task, independent review of a17c9e2, Lark coding child, one-command Allow once or Deny, reconnect confirmation, selected diff and separate personal and company navigation](merge-client/workspace-wide.svg)

[Full wide design](merge-client/workspace-wide.svg). The blue outline is keyboard focus on
**Allow once**. The selected diff line stays beside its comment draft. Personal agents and
fresh chat are separate from the company factory.

![Proposed unimplemented phone workflow: root revision review above Lark coding child; reconnect confirms revision 28, permission p42 is pending, exact test command has Allow once and Deny, selected diff and kept draft, company spend, project-free chats and return navigation](merge-client/workspace-phone.svg)

[Full phone design](merge-client/workspace-phone.svg). The short company approval entry opens
its scoped request; the budget is reported spend, not a grant. Bottom navigation and the child
return link retain the root location. This design does not choose the personal-agent eligibility
policy or a native phone technology.

| Action in this workflow | Exact object and authority | Pending, reconnect and focus behavior to implement |
|---|---|---|
| **Allow once / Deny** | Command request `p42`, Lark turn 12, checkout and task shown; host verifies actor and exact request | Submit once, show pending until confirmed. Reconnect reads current status before enabling; a lost reply cannot replay execution. Focus starts at the scoped prompt and returns to its invoking turn. |
| **Comment on line 14 / Send to Lark** | Draft tied to `src/recipes.ts`, base `09bd6a1`, selected line and child turn; sends steering context | Preserve draft/cursor through reconnect. A changed base requires reattachment, not silently moving the comment. Sending a comment grants no execution permission. |
| **Review SHA a17c9e2** | Opens the task's independent review at that submitted SHA; reviewer grant and non-author eligibility checked on host | A final Accept or Request changes records that SHA, never a newer head. Pending verdict stays pending until read back; a head change refuses the stale write. This tap opens review and does not merge. |
| **Company Approvals** | Orchard Works staffing request; company actor/grant checked separately from board and tool powers | Show company and payload before Approve/Reject. Confirm the authoritative request state on return; no inferred success from a toast. |
| **Continue OrchardKeeper / Fresh baseline chat** | Personal space, optional named agent, no required factory/project/task | Resume that conversation or create a new context. Company memory/grants never leak into personal context by changing a selector. |

## Decision evidence

**Actual browser runs, not a merged workflow.** The client-cost trial on 2026-12-01 used n=3
fresh Chrome 158 profiles per route, desktop 1440 × 900 and phone emulation 390 × 844, on a shared
machine at load average 40–250. A CPU model is not recorded here; do not infer a physical-phone speed. First visits exclude images/cache hits/prefetch from HTTP; cap-rule
bytes add decoded received WebSocket frames, whereas actual wire includes the encoded traffic.
Quiet means no open HTTP request for 1.5 s (45 s backstop), then Symphony waits for no busy region.
This is not the budget fixture's ready point. [Full method and spreads](#the-client-cost-trial).

| Observed job / metric · median unless stated | Symphony | T3 Code | What it decides |
|---|---:|---:|---|
| Same 155 KB Markdown · cold HTTP bytes | 165,478 | 4,017,598 | Closest content pair; T3 boots app and opens Files; Symphony draws outline and early sections lazily. Not equal reading completion. |
| Same document · actual wire bytes | 184,926 | 4,458,120 | Transfer cost of these visits, not CPU or a mobile estimate. |
| Same document · main-thread CPU seconds | 0.28 | 2.52 | Work on this loaded desktop host; no elapsed-time ranking. |
| Same document · script heap after collection, bytes | 5,467,224 | 51,422,872 | Browser heap, not process RAM or whole-device memory. |
| Landing · cold HTTP / actual wire bytes | 118,753 / 154,508 | 3,678,392 / 3,852,472 | Busy Symphony board vs quiet seeded T3; unequal jobs/data. |
| Landing · return HTTP / actual wire bytes | 5,686 / 6,199 | 12,128 / 69,750 | T3 HTTP alone hides the live snapshot cost. |
| Landing · return cap-rule bytes | 5,699 | 276,896 | Decoded snapshot charge; T3 exceeds the unchanged 20,000 return cap. |
| Emulated phone landing · cold actual wire / main-thread CPU s | 154,593 / 0.13 | 3,851,695 / 1.23 | Same viewport, unlike fixtures; not physical-phone latency or a coding-child measurement. |
| Long conversation · page nodes | 9,424 | 1,885 | Different transcripts; favors T3-style virtualization, not a 5× speed claim. |
| Kit swap · extra board bytes R3 eager / R4 lazy popups | +93,460 / +56,265 | Kit taken from T3 | n=3 byte-identical fixture runs at historical pin; favors on-demand child imports, not blanket kit replacement. |

**Policy, not a new measurement.** Current fixture caps are home **115,500**, board **150,000**,
task **145,500** first-visit bytes and **20,000** on return (`HOME_FIRST_VISIT_BYTES`,
`TASKS_FIRST_VISIT_BYTES`, `TASK_FIRST_VISIT_BYTES`, `RETURN_VISIT_BYTES` in
`apps/symphony-web-tests/tests/browser/main.rs`). Owner whole-visit caps are **300,000** for
home/board and **20,000** on return. The historical trial used 115,000/150,000/145,000 and live
until-quiet windows; it is not a current fixture failure. Keeping Symphony's root avoids adopting
T3's measured shell cost; a new child still owes its own measured gate. No cap is raised here.

**Orkas: a different denominator.** At `ac61f61801`, n=3 fresh and reused data starts of the local
blocked-egress Electron development app on a loaded arm64 Mac reached visible Search in median
**10.41 / 4.61 whole-process-tree CPU seconds**; wall times were **38.5 / 12.8 s**. CPU sampling
missed children that exited between samples. No model ran. These are process startup figures,
not page CPU/transfer, and cannot rank against the browser table.
[Setup, ranges and memory scope](../../product/analysis/orkas-evaluation.md#how-it-was-measured).

**Paperclip: static production entry footprint, separately measured.** On 2026-12-05 the coordinator rebuilt
unmodified `7636441c46` offline with Node **24.23.0**, Vite **8.2.2**, without a backend, account or
browser. Three independent clean production output builds had matching file hashes. The **four files declared by the entry HTML**, including HTML, main JS, module preload
and CSS, sum to **5,836,991 raw bytes / 1,635,659 summed per-file gzip-9 bytes**. Main JS is
**5,123,556 / 1,531,121**, CSS **703,479 / 100,833** (raw/gzip-9). This is not measured browser
transfer, a phone load time, CPU or heap; an issue route may request more. HTML declarations miss
T3's dynamic entry and Symphony's route loads, so these totals cannot rank against actual Chrome
wire. Including two additional issue-detail preload chunks, **six distinct files** sum to
**8,157,763 raw / 2,280,809 per-file gzip-9 bytes**, before API data. The reproduction is to build
the pinned production UI offline into three separate clean output folders, hash each output,
resolve the entry HTML resources (and those two route preloads), then sum raw lengths and each
file's gzip at level 9, counting shared files once. Coordinator receipt on this task's thread:
`entry-assets/paperclip.json`; neither denominator includes API/live traffic or browser timings.

**Paperclip: actual interaction evidence stays separate.** At `7636441c46`, authenticated
loopback, two browsers on one Mac: cross-user status appeared 3/3 by a 30 s observation limit;
comments from A's other client reached B 3/3 by 20 s, but A's already-open page showed them 0/3
within a further approximately 5 s; reload recovered 1/1. These bounds are not latency
percentiles. The Vite screenshot setup reused a profile with a mandatory two-second quiet period;
its timings are not cold-load evidence. Cross-company HTTP refused 28/28, yet company events
reached a nonmember administrator in both checks. These findings make reconnect/readback and
scope checks release gates, not reasons to import the company socket unchanged.
[Trial](../../product/analysis/paperclip-evaluation.md#several-people-on-one-instance).

## A bounded next implementation criterion

If the owner chooses this direction, the next brief should implement **only the task → coding
child → independent review return** on a disposable board/checkout. Keep the root screens and
stored task/review records. No implementation is commissioned by this study. Record the exact
client/host pins and exercise desktop and 390 × 844 emulation; physical phones are a separate
device claim. Use a stub command/provider with no credentials or paid work.

**Pass:** the command's Allow once and Deny affect only `p42`; disconnect before confirmation and
reopen without duplicate execution; revoke the actor while disconnected and refuse the resumed
write; switch company/factory without exposing another scope; keep the line-comment draft and
base; accept or refuse the exact submitted SHA as an eligible independent reviewer; return to
the same root, scroll and focus. Keyboard/Escape and phone primary actions remain operable.
Measure root cold/repeat visits against the current caps and report child first-open HTTP,
actual wire, decoded events, CPU/heap separately. A screenshot or four-RPC stub is no pass.

**Switch criterion:** compare a T3 complete-shell version of this same slice only if the pinned
child needs the full runtime, cannot preserve steering/permission/reconnect behavior, or continuous
coding with stock-client/upstream continuity becomes mandatory. Choose T3 only after that slice
preserves board grants, independent SHA review, focus/return and current total-byte caps, or after
the owner explicitly changes the failing constraint. Port effort and maintenance cost remain
unmeasured; measure actual edits and checkpoint repairs on that slice rather than extrapolating
source lines. A host answer alone triggers no switch.

**Fail safely:** leave the child behind a reversible route/feature switch, stop its worker and
return to the existing task/review pages and retained links to T3. Keep task ids, evidence and
review authority in place; do not migrate or delete stores as part of the slice. A pending command
stays pending/refused according to the host record, never assumed accepted during rollback.

## Jobs and navigation

| Interface base | What the person opens and can do at the pin | Navigation the merged product must add or preserve |
|---|---|---|
| **Symphony** | A project home, board, task, checks/runs/reports, document and decision queue; assign work, follow its evidence, answer a card and deliver through the board's gate | Keep project-prefixed routes, document headings/card links and return to the task after a decision. Add a persistent personal conversation entry, permission prompts and a rich diff destination. Its task thread addresses board participants; it is not T3's provider session. |
| **T3 Code** | A repository/environment sidebar, coding thread, composer, permission request, terminal, files and change review; steer a turn and comment on a changed line | Keep thread and environment identity in links. Add first-class board, task, delivery proof and document/queue destinations instead of hiding them in the file browser. Tracker issues and workflow input queues do not supply committed document decisions. |
| **Orkas** | A desktop Commander conversation, AI Team, project detail with goal/to-dos, memory, skills, connectors and My Apps; use a named assistant across projects and make a local tool in chat | Its `setView` switches desktop views and conversation ids. Add stable browser URLs and back/forward restoration for project, agent, task and card, plus a board/decision navigator. A conversation belongs to one project even when an assistant serves several. |
| **Paperclip** | A company workspace with issues, agents, projects, runs, approvals/inbox and costs; assign an issue and review company work | Keep the selected company in every link and query. Existing mobile bottom navigation varies with feature flags. Add repository document/card anchors, board gates and the distinction between an issue comment, a tool permission and a durable design verdict. |

Primary navigation evidence: Symphony `apps/symphony-web/shell/shell.ts` and
`apps/symphony-web/src/frame.tsx`; T3 `apps/web/src/routes/` and `components/sidebar/`
([client anatomy](#t3-codes-client-taken-apart)); Orkas
[`boot.js`](https://github.com/Orkas-AI/Orkas/blob/ac61f618013532fd265f91a105448effa702a269/src/renderer/modules/boot.js#L403-L454)
and [`project-detail.js`](https://github.com/Orkas-AI/Orkas/blob/ac61f618013532fd265f91a105448effa702a269/src/renderer/modules/project-detail.js#L185-L215);
Paperclip [`App.tsx`](https://github.com/paperclipai/paperclip/blob/7636441c4619cd233cc884dee43e9e11ace5aa8e/ui/src/App.tsx#L298-L414)
and [`MobileBottomNav.tsx`](https://github.com/paperclipai/paperclip/blob/7636441c4619cd233cc884dee43e9e11ace5aa8e/ui/src/components/MobileBottomNav.tsx#L58-L94).
These are source readings, not a cross-device navigation trial.

## Screens, components and interactions

A **whole screen** carries its routes, state and service calls with it. A **component adaptation**
replaces those inputs while keeping a control's implementation. An **interaction redraw** keeps
the behavior and builds it in the chosen client's vocabulary. None is a measured port estimate.

| Base | Whole screens worth keeping | Components or interactions worth taking elsewhere | Newly built or substantially adapted |
|---|---|---|---|
| **Symphony** | Board/task evidence and delivery, branch-aware document reader, dependent-card queue, People and settings provenance, while their existing HTTP/feed contracts remain | Reuse its plugin-block renderer and document/card links as components with typed data; preserve stale-write refusal, lazy document sections and the queue tree as behaviors when redrawing | Coding composer, streaming provider timeline, permission answering and rich change review. T3's diff panel is a candidate adaptation, not a standalone drop-in; its thread view reads T3 stores. Named assistants/memory/app creation and company budget views also need product work. |
| **T3 Code** | Coding thread/composer, diff/files/terminal and provider settings, when retaining the T3 runtime and compatible server | Lift isolated controls with helper shims; adapt diff rendering with explicit file/comment inputs. Keep thread steering and line-comment-to-agent behavior even if implemented anew | Symphony's board, delivery evidence, document decisions and per-board people. The retained inventory counts eight absent Symphony pages. Orkas-style cross-project assistants and Paperclip-style company approval/budget ownership need new models and destinations. |
| **Orkas** | Commander, agent/project detail, memory and app workspace in the desktop renderer with its main process and IPC | Prefer its assistant/project context selection, memory inspection and tool-approval presentation as interaction redraws. A small pure message-identity helper can be copied with compatible message ids and tests | Browser/phone control UI and authenticated API; Git board/worktrees, independent delivery review, committed cards and per-board powers. Moving its classic-script DOM screens to React is a real port, not importing React components. |
| **Paperclip** | Company issue detail, agent/run views, approval/inbox and budget screens with their company APIs | Adapt issue/run/status components to board data; borrow the phone task/inbox navigation and explicit approval-note interaction. Keep accounting states visible when adapting costs | Git/branch-aware document decisions and queue tree, Symphony delivery proofs and powers, and a T3-quality coding thread/diff flow. A company budget is not the board's role/round ledger or a session permission mode. |

Concrete boundaries matter. Orkas loads classic scripts from `src/renderer/index.html`, not a
React component package. Its
[`conversation-view-model.js`](https://github.com/Orkas-AI/Orkas/blob/ac61f618013532fd265f91a105448effa702a269/src/renderer/modules/conversation-view-model.js#L19-L58)
is a small pure helper for optimistic/persisted message identity, unlike the complete conversation
screen; its [`test`](https://github.com/Orkas-AI/Orkas/blob/ac61f618013532fd265f91a105448effa702a269/test/renderer/conversation-view-model.test.ts#L8-L33)
is a starting point for adaptation, not proof on another store. Paperclip's
[`approvals.ts`](https://github.com/paperclipai/paperclip/blob/7636441c4619cd233cc884dee43e9e11ace5aa8e/ui/src/api/approvals.ts#L4-L25)
shows company listing and explicit approve/reject endpoints. Preserving that screen requires those
semantics, not simply a button calling Symphony's card save. Its
[`IssueDetail.tsx`](https://github.com/paperclipai/paperclip/blob/7636441c4619cd233cc884dee43e9e11ace5aa8e/ui/src/pages/IssueDetail.tsx#L3020-L3050)
also demonstrates that a complete issue view carries much more than a status control.

For a delivery-led product, keep Symphony's board and reader whole first and adapt the rich diff
separately; this avoids replacing known decision semantics just to acquire controls. For coding-led
work, keep T3's complete thread/diff flow and add board/documents as explicit routes, accepting
upstream integration work. For an assistant-led product, keep Orkas's agent/project/app workspace
and budget for the browser/service conversion. For company operations, keep Paperclip's company
inbox/issue/budget flow and adapt delivery/document authority beneath it. These recommendations
favor each base for its own job; they do not select the host or authorize a port.

## Service coupling and trust

The browser displays capabilities but grants none. File access, shell execution, credentials,
agent start/stop, board membership, decision authority and delivery stay on the authenticated
host. Every read, write, subscription and reconnect must enforce the selected board/company and
actor there; hiding a control is insufficient. A desktop preload bridge is a local capability
boundary, not an API to expose unchanged to a phone.

| Client | State and live service assumed | Identity, workspace and sensitive authority | Cost of keeping the screen with a different host |
|---|---|---|---|
| **Symphony** | Project-keyed browser cache and HTTP reads/writes; per-page live feed; PostgreSQL board and git documents owned by the host | External sign-in identifies the person; board-specific powers govern controls and saves. Plugins contribute generic blocks. Execution machine owns repositories, credentials and delivery | T3, Orkas or Paperclip must answer these contracts or the client must gain adapters. Losing branch/card identity or read revalidation changes approved behavior. Consumer Rust/process APIs still need a host-side compatibility path. |
| **T3 Code** | Effect atoms/client-runtime over WebSocket RPC, zustand drafts; client persistence plus server SQLite projections | Paired environments, session scopes, repository/thread/worktree identity; Electron bridge for desktop functions. Provider credentials and tools stay at the execution host | Symphony, Orkas or Paperclip must implement evolving RPC/subscription semantics or adapt the runtime. A copied thread UI without provider event/permission behavior is incomplete. Browser paths need alternatives for bridge-only functions. |
| **Orkas** | Renderer globals and DOM state, IPC invokes/events to Electron main; JSON/Markdown conversation/agent/project files and search/app SQLite | Source app has one local user; run-scoped permissions and local secret handling. Main owns agent loops, file imports, model calls and tools | Any remote host needs authenticated commands/events, stable ids, reconnect and actor/workspace checks instead of `window.orkas`. Even an Orkas host must gain this boundary for web/phone. Do not move keys or raw local paths into the browser. |
| **Paperclip** | React routes, company API reads/mutations and live event socket; browser state over company PostgreSQL records and separately stored files | Core sign-in/company roles, agent/run tokens and workspace execution. Approval, budget reservation and ledger settlement belong to the server | Symphony, T3 or Orkas must map company/issue/run ids, permissions and approval/budget state or replace the data hooks. Preserve company isolation on events as well as HTTP; prior trials found an event-access gap and attribution problems. |

Evidence and limits: [Symphony/T3 stores and wire](merge-architectures.md#side-by-side),
[Orkas IPC and stores](../../product/analysis/orkas-evaluation.md#how-orkas-is-built), its
[`preload.js`](https://github.com/Orkas-AI/Orkas/blob/ac61f618013532fd265f91a105448effa702a269/src/main/preload.js#L46-L89),
and [Paperclip architecture and trials](../../product/analysis/paperclip-evaluation.md#how-paperclip-is-built).
The Paperclip trial refused 28 cross-company HTTP requests but delivered company events to a
nonmember instance administrator in both checks; client reuse must not preserve that gap.

### Pairing a client with a host

Same-name pairings retain the most existing calls, not all the merged product's requirements.
The host's letter and the interface card's letter are independent; name both in a plan.

| Interface base | Symphony host | T3 Code host | Orkas host | Paperclip host |
|---|---|---|---|---|
| **Symphony** | Keep board/documents; add interactive sessions | Serve Symphony HTTP/feed or adapt it to T3 RPC; retain board authority during stages | Build remote API and board/doc authority, then serve/adapt Symphony routes | Map project/board to company explicitly; add document/delivery contracts |
| **T3 Code** | Implement compatible T3 wire or adapt client-runtime; retained four-method stub proves little | Keep coding flow; add board/document routes and permissions | Expose provider/thread events and remote authority; adapt T3 runtime | Map issue/run/workspace to thread events; implement interactive permission semantics |
| **Orkas** | Port renderer bridge to Symphony commands/events, or retain desktop adapter | Port bridge to T3 service and map persistent assistants to sessions | Keep desktop flow; build remote boundary and board/document services | Map assistants/projects/conversations to company/agents/issues; replace IPC |
| **Paperclip** | Implement/adapt company/issue APIs while retaining per-board grants | Add company/issue/approval/budget services or adapt data hooks | Build company authority and remote API, replace data hooks | Keep company flow; add board/document/delivery contracts |

A compatibility adapter can be cheaper than a redraw, but its effort is unmeasured for all these
pairings. Keeping two authorities is the backend card's retained-services fallback, even if one
shell links them. Keeping two clients on one authoritative service is a separate interface
fallback. Neither follows automatically from selecting a host.

## Reading the retained engineering trials

The T3/Symphony anatomy and **A/B/C** sections below retain their headings and anchors for existing
readers. They are historical engineering alternatives, not the letters of the new four-app card
and not four-way benchmarks. In those sections, “recommended backend” means the original staged
T3 proposal, which is not selected; original advice about which cards fall away is historical.
The [current choice](#the-choice) and [follow-on dependencies](#what-a-later-card-decides) govern
the new proposal.

The client-cost, kit-lift and picture trials keep their inputs and limits unchanged. Their caps
were 115,000 / 150,000 / 145,000 at the measured pin. Current documented test caps are **115,500 /
150,000 / 145,500**, plus **20,000** on return (`apps/symphony-web-tests/tests/browser/main.rs`,
`HOME_FIRST_VISIT_BYTES`, `TASKS_FIRST_VISIT_BYTES`, `TASK_FIRST_VISIT_BYTES`, `RETURN_VISIT_BYTES`).
The owner caps of **300,000** first-visit bytes for home/board and **20,000** on return remain
(`apps/symphony-web/AGENTS.md`, Budget). No cap is raised or reinterpreted by this study.

There is no comparable fresh-browser bundle/CPU/memory measurement for all four. Orkas's desktop
scripts loading locally cannot be ranked against T3 or Symphony's HTTP visits. Paperclip's
manifest says nothing about its first task-page cost. T3's 3,678,392 versus Symphony's 118,753
HTTP-byte medians describe unequal landing jobs/data, not the price of completing the same job.
The kit trial measures a mechanical swap, not a finished design or its accessibility. The
one-page weekly replay measures conflicts, not the effort to rebuild all missing screens.

## T3 Code's client, taken apart

Read at the Symphony `b28ecf796`, checked again at `b67d872b2`, and T3 Code `ec128fa4f9` (T3
Code's paths are prefixed `t3code/`; a claim from code alone is read, not run). Sizes come from
two analyses made for this evaluation, one of T3 Code's client as the base and one of the reverse
direction (the Symphony's client taking T3 Code's kit); how they counted is in
[how it was measured](#figures-from-other-trials-and-analyses).

The client is `t3code/apps/web` (1,549 non-test TypeScript files, 381,024 lines in its `src`) plus
three workspace packages it imports (144,502 lines), two of which the server shares. It is React
19. Its pages are routes (a route: one address and the screen that draws it) of TanStack Router, a
routing library, each route in a file of its own and built into a script of its own
(`autoCodeSplitting` at `t3code/apps/web/vite.config.ts:324`). It calls the server by RPC (a named call answered by T3
Code's server) over one WebSocket (a connection that stays open), holds the answers in Effect atoms
(state kept through the Effect library) and the rest in zustand (a small state library), and is
styled with Tailwind 4 (a stylesheet tool of one-purpose classes). In the table, "4 weeks" is the
four weeks to the commit read, and "a week" gives the fewest / median / most over 12 weeks, inside
which upstream's pace rose about 4.8 times, so a 12-week median understates the present pace.

| Layer | Files and lines | What it depends on | How fast it changed |
|---|---|---|---|
| Kit, `components/ui` | 54 files, 7,681 lines | Base UI (a library of unstyled controls), class-variance-authority, tailwind-merge, lucide; 42 files reach Effect, gt-react (the translation library) and the composer's draft store through `lib/utils.ts` | 62 commits in 4 weeks (+2,462 / −493 lines); 5 / 16 / 28 commits a week |
| Shared components | sidebar 12,658 lines; timeline family 29 files, 11,935; composer (the message box) 70 files, 19,021; diff panel 3,773; file browser 109 files, 23,798; settings 187 files, 73,666; right panel 3,465 | client-runtime's state, contracts, zustand, the router | 1,778 commits in 4 weeks for `components` without `ui` (a recount) |
| Screens, `routes` | 47 files, 1,487 lines | the router; every page under the `_chat` layout loads the thread view (a thread: one conversation with a coding agent) | 35 commits in 4 weeks (a recount) |
| State and wire | client-runtime (the package holding the client's state and its RPC client) 74,369 lines, its state 114 files, 32,209, the RPC client 1,435; contracts (the request and answer types shared with the server) 33,365; shared 36,768; zustand in 40 files | Effect atoms over one WebSocket to T3 Code's server | client-runtime 591 commits in 4 weeks (a recount), a median 110 of its 291 source files a week; the RPC method list from 124 to 267 in 12 weeks |
| Styling and tokens, `index.css` | 2,735 lines; 61 colour roles, 5 themes, the Inter typeface | Tailwind 4, Inter loaded from the entry file | 28 commits in 4 weeks (+212 / −48) |
| The whole `apps/web/src` | 1,549 files, 381,024 lines | all of the above | 2,122 commits in 4 weeks (+379,396 / −68,745, of which 149,008 added lines are translations); a median 549 files a week of the 1,581 source files counted over all of `apps/web` |

The weekly figures are from the [seam-stability trial](merge-upstream-tracking.md#seam-stability),
which counted what upstream, T3 Code's new commits, changed each week over 12 weeks; "a recount" is a
[command](#figures-from-other-trials-and-analyses) run for this document. A touch count says how
often a layer changes, not what keeping a patch over it costs.

Server state reaches every screen through three factories in the client runtime, a query, a
subscription and a command, each built from an RPC method of T3 Code's server
(`t3code/packages/client-runtime/src/state/runtime.ts:1014`, `:1063`, `:1107`). A screen that
shows data therefore asks T3 Code's server for it; that is what "bound to the server" means here.

**Which part is a kit.** A file is a kit in the plain sense when nothing it imports, directly or
through other files, reaches an RPC client, the router or a store of T3 Code's. By that test the
analysis of the reverse direction sorts the 54 files into 32 self-contained, 4 that need a small
helper with no state, 5 that read the desktop shell's window controls, 5 that call the translation
runtime, 7 bound to the app (among them `t3code/apps/web/src/components/ui/sidebar.tsx`, tied to
the settings store, and `toast.tsx`, tied to the composer's store and the router) and 1 that draws
T3 Code's wordmark. Three counts of the same 54 files answer different questions. 42 import `cn`
(the function that joins class names) from `t3code/apps/web/src/lib/utils.ts`, which also imports
Effect, gt-react's `msg`, the contracts and, as a value, `DraftId` from the composer's store (lines
1-8, used at line 55): as written, those 42 reach T3 Code's whole runtime. 46 files (5,362 lines),
the first four groups, lift (can be copied out and used apart from T3 Code's server) once a shim, a
small stand-in file, replaces that helper: `cn` is three lines over tailwind-merge, and the shims
come to about 20 to 50 lines for the whole lift (an estimate). The [kit-lift trial](#the-build-that-was-made)
copied those 46 with their 7 helper files, 53 files and 5,827 lines, and compiled them in the
Symphony's client. 8 kit files import gt-react directly: the 5 of the translation group and 3 of
the app-bound ones.

The kit brings 4 run-time packages (Base UI, class-variance-authority, tailwind-merge,
lucide-react) and 9 transitive ones, all under the MIT licence but two: class-variance-authority is
Apache-2.0 and lucide-react ISC. T3 Code's own guide says controls come from `components/ui` and
own their look (`t3code/docs/internals/10_web-ui.md:3-6`); `t3code/apps/web/components.json` names
the style `base-mira` of shadcn (a widely copied set of control recipes) and two public registries
(sites the shadcn tool copies controls from). How the processes, stores and wire fit together is
[the two architectures](merge-architectures.md).

## The Symphony's client, taken apart

The Symphony's client is `apps/symphony-web`: React and react-dom 19.3.1 are its only run-time
dependencies, with no router, no state library and no component library
(`apps/symphony-web/package.json`). At `b28ecf796` it is 132 non-test TypeScript files and 48,048
lines, plus 7,805 lines of plain CSS in 26 files, with 272 components (a component: one function
that draws a part of a page). Vite, the build tool, makes one entry per page kind (a group of pages
that share one script), 12 in all (`apps/symphony-web/src/kinds/`: agents, board, docs, overlay,
panel, people, queue, reports, review, runs, settings, task; home is `review`). Of the client's
55,853 lines, 38,204 are reached by one page kind alone (its "own" lines) and 12,177 by two kinds or
more.

Its controls are its own, their styles and markup adapted from DioxusLabs' dioxus-components under
MIT (`apps/symphony-web/copied-controls.txt`). Its colours carry shadcn's token names
(`apps/symphony-web/AGENTS.md:126-127`), which `apps/symphony-web/src/styles/controls-theme.css`
maps onto the 45 tokens `apps/symphony-web/src/styles/board.css` defines. Beyond pages it carries
four things T3 Code does differently: a device cache whose reads revalidate with the server one
read at a time (`apps/symphony-web/shell/cache.ts`, `apps/symphony-web/src/request.ts`); reads
started before a page's code loads; one live feed per page (`apps/symphony-web/src/feed.ts`); and
22 kinds of plugin block, each drawn by one component (`apps/symphony-web/src/blocks.tsx`). T3 Code
has device caches of its own and streams over RPC, but no per-read revalidation, no reads ahead of
a page's code and no block vocabulary.

Its size rules for a page come in two sets. The budget test (a browser test that loads each page on
its fixture, a stand-in site with canned data, and counts the bytes) fails a first visit over
115,000 bytes for home, 150,000 for the board and 145,000 for a task's page, and a return visit (the
same page again, cache kept) over 20,000 (`apps/symphony-web-tests/tests/browser/main.rs:109`,
`:114`, `:119`, `:120`; the comments at `:106-118` say how each cap was lowered, and that the
board's was raised to 150,000 by the owner). Above them, the owner's own caps of 300,000 bytes for a
first visit and 20,000 for a return hold for `/` (home) and `/tasks` (the board), and no agent
loosens them (`apps/symphony-web/AGENTS.md:144`); a task's page has only the test's cap. The whole
distribution the server embeds has a line of its own, 2,800,000 bytes over the builds it keeps
(`tools/size-budget.toml:81`), which a task that changes the client reads with the `client-size`
recipe (`docs/workflow/CHECKS.md:290-293`); it caps no page. The client guide's other rules that
a kit touches (only MIT packages bundled, React the only run-time dependency, one focus outline,
popups as data, nothing animated at rest, hover under `pointer: fine`) are set out under
[B](#b-the-symphonys-client-with-t3-codes-kit), with each rule's line.

At `b28ecf796`, 101,347 lines of client tests drive its markup: 50,876 in the browser tests' 86 Rust
files and 50,471 in 107 unit test files.

## What each client costs a browser

The [client-cost trial](#the-client-cost-trial) loaded both clients in a fresh headless Chrome,
three first visits a page, and names one of two byte measures with each figure: HTTP only (every
request but images, cache hits and prefetches; WebSocket not counted) or the cap rule (the same
plus every WebSocket frame received, counted decoded, as the budget test counts). The Symphony ran
its release of 2026-11-27 on its live, busy board (18 to 19 open tasks, 11 to 13 agents live), T3
Code on a quiet copy of a seeded data folder (T3 Code's `--base-dir`, which it calls its home),
under the real home folder of the account, with no running agents, so data, idle and repeat
figures are not like for like. Its start-up checks ran the Claude Code and Codex programs of that
account, signed in, and the provider status it sends over the WebSocket, which the cap rule counts,
may carry their skills and slash commands (read, not run; [the trial](#the-client-cost-trial)).

The landing's first visit (T3 Code's `/`, the Symphony's home; n=3, median with min-max):

| Figure | The Symphony | T3 Code |
|---|---:|---:|
| Requests | 21 (21-21) | 229 (228-231) |
| HTTP bytes, HTTP only | 118,753 (118,733-118,754) | 3,678,392 (3,678,248-3,678,680) |
| Bytes on the wire | 154,508 (154,488-160,652) | 3,852,472 (3,834,964-3,853,127) |
| Script decoded, bytes | 302,257 (302,257-302,257) | 9,760,409 (9,760,409-9,760,409) |
| Main-thread CPU, s (CPU time, loaded machine) | 0.13 (0.13-0.13) | 1.31 (1.31-1.43) |
| Script heap after collection, MB | 2.79 (2.76-2.80) | 45.5 (45.1-45.5) |

Each figure below is a first visit divided by the Symphony's cap for that page (T3 Code's landing
stands for the board, which it lacks; n=3 medians). The Symphony's own column was counted on live
data until the page went quiet (no request open for 1.5 s), not at the test's ready point on its
fixture, and the board's visit held 15 to 20 board reads, so it does not show the Symphony over its
caps in general:

| Cap | T3 Code, cap rule | T3 Code, HTTP only | The Symphony, cap rule, live board |
|---|---:|---:|---:|
| Home, 115,000 | 34.5x | 32.0x | 1.03x |
| Board, 150,000 | 26.4x | 24.5x | 1.16x |
| A task's page, 145,000 (T3 Code: its longest thread) | 31.2x | 25.3x | 1.20x |

Every T3 Code first visit decoded 9.75 to 10.65 MB of script from 213 to 236 files, against 0.28 to
0.46 MB for the Symphony's pages. A return to T3 Code's landing used 1.50 s of main thread, more
than its first visit, against 0.13 to 0.28 s for the Symphony's repeats. T3 Code's return visits
are 13.3 to 13.8 times the 20,000-byte cap under the cap rule, all of it its WebSocket snapshot
counted decoded: their HTTP part is 12,128 bytes (0.6x), the wire 69,750 (3.5x), and on a return to
the busiest list and the long conversation its HTTP part is below the Symphony's.

Why T3 Code's pages cost what they do: its scripts are split into chunks (files meant to load only
when needed), but `t3code/apps/web/src/bootstrap.ts` imports `t3code/apps/web/src/main.tsx` at
once, which brings 112 chunks with it, and the `_chat` layout, under which every page measured
sits, imports the thread view (`t3code/apps/web/src/routes/_chat.tsx:3`, its comment at line 13:
it keeps the chat view mounted) and brings 98 more; so 212 of the landing's 215 scripts load on
every page measured, whichever it is. In T3 Code's desktop app the bundle loads from disk, so
these bytes bear on a browser, including one on a phone or another computer; the CPU and heap
figures apply to both. What a cap should count on a page drawn in T3 Code's client is
[a card of its own](merge-rules-and-budgets.md#the-choice-the-page-budgets).

## A: T3 Code's client, page by page

Historical engineering option A; the current workspace choice is [merge-client-workspace](#merge-client-workspace).

The fork is the product's own copy of T3 Code, into which T3 Code's new commits, "upstream", keep
being merged. Under A, T3 Code's client is the base. The Symphony's pages (home, the queue of
decision cards that wait on the owner, cards, the document reader, the board, a task's page,
Reports, Runs) are built again inside the fork's copy of T3 Code's web client, in its shell and
look; T3 Code's chat, diff view, harness pickers (the choice of coding agent, such as Claude, Codex
or pi) and settings come as upstream ships them, merged in by an agent. A page can move as soon as
T3 Code's client can reach the routes it needs. At first the fork forwards those calls to the
Symphony's Rust server. Moving the server logic can follow later. Retiring the Symphony's client
is the last step and has a decision card of its own.

It starts with the backend's [first stage, as sized](merge-one-backend.md#the-first-stage-as-sized):
the board, a task's page, the queue and the documents are drawn in T3 Code's client, and the fork
forwards to the Symphony's server the 51 API routes those four pages call; the feed (the server's
live stream of board changes) is one of the 51 and is counted once more as a stream, 52 calls in
all. The Symphony's own client is kept for its other pages (agents, reports, runs, settings,
people), which call 13 more API routes. The stage is estimated at 48 new files and 21 T3 Code files
edited, 6 of them in the web client (`settingsSearch.ts`, `CommandPalette.tsx`,
`LabsSettingsPanel.tsx`, `SidebarChrome.tsx`, `routeTree.gen.ts`, `mainAppLocation.ts`), with 4 web
routes and 1 raw HTTP route. The range of new files, 39 to 215, runs from pages as simple as the one
board page a trial built up to porting all 91 client files the four pages import; the edited files
rise from 21 to 36 if the fork edits upstream files in place as the trial's in-place variant did and
bundles a copy of the Symphony's programs. The route counts are a static count, at `b28ecf796`, of
the names the pages' code holds, not a trace; the board's column of tasks held for people also calls
`/api/held-tasks` and `/api/held-task-pass` (`apps/symphony-web/src/wire.ts:45-46`), which that
count leaves out.

### What each page takes

Each row is a judgement from what exists to reuse, not effort measured. "Own lines" are the
Symphony's sizes (the lines only that page kind reaches), not lines to write, and the rows overlap
and are never summed. "In T3 Code to reuse" names parts as T3 Code's client has them: used as is,
each kit file named brings `lib/utils.ts` and T3 Code's runtime with it, unless shimmed as above.
"Data" counts the Symphony's API routes the page's code names. The 7 page kinds that draw the 8
pages T3 Code lacks (review, queue, docs, board, task, reports, runs) own 30,225 of the 38,204
lines that one page kind alone reaches, a static count. Lines and routes are counted at
`b28ecf796`; "To build" names what the client draws at `b67d872b2`.

| The Symphony's page | Own lines (kind) | In T3 Code to reuse | To build | Data, from which server |
|---|---:|---|---|---|
| Home | 741 (review) | button, badge, empty, skeleton, group; the `/` route as its place | "Next up" card, the "Then" list, count tiles, the design-docs box | the Symphony's, 4 routes, none beyond the four pages' |
| Project picker | 0 (drawn by the server) | sidebar project grouping, the project route | health dot, per-project counts | the Symphony's server page, 1,431 lines |
| The queue | 839 (queue) | toggle group for topics; the sidebar's "Snoozed" as the pattern for Later | ranking, the tree of cards that wait on others, each under the card it waits on, a line from that card ending in an arrow at it (`apps/symphony-web/src/queue.tsx:232-294`), the spot-check group, the waiting-on-agent group | the Symphony's, 6 routes |
| Document reader | 5,941 (docs) | file browser for the index; the diff panel for versions | a renderer for the server's 22 block kinds; cards in place; comments on blocks; the outline; Related tasks; branch marks | the Symphony's, 23 routes (with cards) |
| A card and its verdict editor | inside docs and queue | textarea, button, attachments; the approval prompt as a model | the seven marks a card can carry, its dated history lines, a settled card folded away | as the document reader |
| Board | 3,922 (board) | badge, popover, select, input, scroll area | stage columns with counts of what tasks wait on, ages, costs, review rounds, the Machine context panel, backlog and done windows, stage tabs on a phone, live updates, the tasks held for people in the `concept` column with Pass on for one who may (`apps/symphony-web/src/board-held.tsx:1-7`) | the Symphony's, 8 routes |
| A task's page | 12,212 (task) | diff panel and file tree for Changes; collapsible for the brief; the thread timeline with an adapter | the multi-lane timeline (stage, roles, builds, tests and gates over time), the gates table with the owner's Approve on its gate's row (`apps/symphony-web/src/gates.tsx:18-21`), a cost marked `≥` where it is a floor (`apps/symphony-web/src/timeline-cost.ts:82-87`), brief sections, attempts | the Symphony's, 30 routes |
| Reports | 4,366 (reports) | the usage page's chart as a pattern | flow charts, the table view, landed tasks, days and weeks cut in the reader's time zone (`apps/symphony-web/src/reports.tsx:795-806`) | the Symphony's, not counted per page |
| Runs | 2,204 (runs) | large-text viewer for a log; table, select | the list of recorded runs, a run's CPU, Now | the Symphony's, not counted per page |
| Agents | 1,371 (agents) | sidebar thread rows with status | board sessions T3 Code did not start, their health, role, task, cost | the Symphony's, not counted per page |
| Settings | 1,075 (settings) | settings layout, sections, rows, reset | each value's source and its line | the Symphony's, not counted per page |
| People | 1,763 (people) | input, checkbox, button; Access settings as the place | powers, groups, the change log | the Symphony's, not counted per page |
| The frame (header, Activity, chat sheet) | 3,770 (panel, overlay) plus the shell's 1,668 | sidebar, breadcrumb header, sheet; a right-panel entry for Activity | the Activity list, the Add task tab, its `+` drawn only for one who may file a task (`apps/symphony-web/src/frame.tsx:423`), the prev and next card bar | the Symphony's, the panel 4 routes |

Four Symphony pages and one part of its frame have a counterpart in T3 Code that would stand in
their place, and each loses something:

- **Settings** becomes T3 Code's settings window (23 pages, with its server feature flags off),
  losing where each value comes from (the project file, this machine, the board's store) and the
  reviewed path for changing it.
- **Agents** becomes sidebar thread rows and the providers settings (T3 Code's page for the
  coding-agent programs it drives, its providers), losing every agent T3 Code did not start
  (every agent the board staffs: Claude Code, Codex, and Pi where a project switches it on,
  `crates/tasks/src/launch/defaults.rs:46-48`), with its health, role and cost.
- **Activity**, in the frame, becomes toasts and sidebar chips, losing the list of new cards and
  replies.
- **People** becomes Access settings (pairing and sessions), losing powers and groups.
- **The project picker** becomes the sidebar's projects, losing health, counts and a page that
  loads with no script.

### The sample that was built

One page was built in a fork as a sample, by the
[fork-patch trial](merge-upstream-tracking.md#fork-patch): a board slice in T3 Code at the commit
four weekly merges before the one read. Its in-place variant edits 20 upstream files (+151 / −3)
at 24 registration points (a place where upstream's code must name the new page: route tree,
palette, sidebar, settings, RPC tables) and adds 11 files of its own (+711): 862 added lines in 31
files. It drew the fixture's 14 tasks in the fixture's 9 columns. Its board has none of the
Symphony board's wait counts, costs or review rounds. Over four weekly merges of upstream it
conflicted in 9, 10, 9 and 7 files, counted without translation catalogues, and upstream's
translation sweep broke it once, mended with +20 / −12 lines; upstream's catalogue check still
fails on the final tree until the slice's 10 keys are in every catalogue. How long a person spent on
each merge was not recorded, and one slice's counts do not scale to a whole product
([the replay](merge-upstream-tracking.md#the-replay-week-by-week)).

![The fork-patch board slice inside T3 Code's shell: a sidebar with Search, Settled and a Back link, and fixture tasks in columns from Backlog to Cancelled, the Cancelled column cut off at the right edge](merge-client/t3-fork-board-slice-light.webp)

The fork-patch slice in T3 Code's shell, light, 2560 by 900; the ninth column is cut off.

![The Symphony's own board as it is: the strip of waits with counts, the stage row and a column per stage with task cards showing wait, cost and executor, the Build column cut off at the right edge](merge-client/symphony-board-live-light.webp)

The Symphony's board, light, 1440 by 900, on the owner's live data, read only, under load, behind
a request guard; its last column is cut off too. The two differ in width, so no size or density
comparison is drawn from them.

### Where A's budget starts

Every page moved starts at T3 Code's shell (212 of 215 scripts load on every page measured), and
that shell grows by itself: T3 Code's unmodified shell for `/` grew +137,461, +191,597, +195,956 and
+114,589 bytes at each of four weekly upstream steps, counted as the bodies of its static files with
T3 Code's server encoding reproduced by the probe (checked against its server at week 4 only; no
headers, favicon, fonts or API traffic, so not a whole visit; n=4 steps of one upstream in one
period, the landing only; no rate follows;
[the probe](merge-rules-and-budgets.md#how-much-t3-codes-shell-moves-by-itself)). A light board
entry under the board's 150,000-byte cap inside T3 Code's build is untested. The analysis names
what it would need, all estimates (byte sizes are after gzip, the compression a served file
travels in): an HTML entry of its own, so as not to load the chunks `main.tsx` pulls (about 1.92 MB
gzip); plain JSON reads, without the Effect runtime and client-runtime's state; a fork-only
`utils.ts` and edits to the 8 kit files that import gt-react, or a forked kit; a stylesheet holding
only its classes, in place of the 75.5 KB gzip Tailwind output; no translation runtime or
catalogue on a first visit; no request for T3 Code's 284,125-byte favicon, which the cap counts;
and, after React's own bytes, about 77,000 to 84,000 bytes of the cap left for the board's code,
data and CSS. Such a page would share T3 Code's look and not its runtime or shell. What a cap
counts on a moved page is [the page-budgets card](merge-rules-and-budgets.md#merge-page-budgets).

### A page supplied by a fork extension

At `e3caddd7`, `ashakirzianov/pult` exposes one client slot to an installed server extension.
An extension can publish a shelf row with actions. Opening the row can show ordered Markdown turns
and a reply box. The schema and client renderer agree on the slot. A decision inbox made of rows
and replies could fit it. A task board with movable columns or a document navigator needs a wider
vocabulary. This is a source comparison. No extension port was run.
[Slot and page schema](https://github.com/ashakirzianov/pult/blob/e3caddd7/packages/contracts/src/extensionUi.ts#L104)
and [client renderer](https://github.com/ashakirzianov/pult/blob/e3caddd7/apps/pult/src/extensions/index.ts#L264).

Pult’s source includes a VS Code workbench with an Open VSX extension host. Its thread view uses
the fork's modified web client. Installed server extensions load at restart under a numbered
contract and an Effect-version check; bundled plugins also have a raw server tier. Both execute as
trusted code inside that server. This is a different boundary from Symphony's process plugins. T3
Code at `ec128fa4f9` has none of Pult's three extension UI RPCs. Adopting the slot therefore
brings Pult's host and renderer or requires implementing their counterparts; it does not provide
arbitrary Symphony pages without a client/server fork. The cost of a general Symphony page remains
open.
[Plugin loader](https://github.com/ashakirzianov/pult/blob/e3caddd7aa225c9bba459d6f13a3597e181cb836/apps/server/src/plugins/PluginLoader.ts#L1-L5)
,
[extension implementation](https://github.com/ashakirzianov/pult/blob/e3caddd7aa225c9bba459d6f13a3597e181cb836/apps/server/src/plugins/ExtensionContract.ts#L29-L48)
and
[slot schema](https://github.com/ashakirzianov/pult/blob/e3caddd7aa225c9bba459d6f13a3597e181cb836/packages/contracts/src/extensionUi.ts#L117-L148)
[Workbench architecture](https://github.com/ashakirzianov/pult/blob/e3caddd7aa225c9bba459d6f13a3597e181cb836/AGENTS.md#L19)
,
[workbench services](https://github.com/ashakirzianov/pult/blob/e3caddd7aa225c9bba459d6f13a3597e181cb836/apps/pult/src/services.ts#L114)
and
[server plugin loader](https://github.com/ashakirzianov/pult/blob/e3caddd7aa225c9bba459d6f13a3597e181cb836/apps/server/src/plugins/PluginLoader.ts#L393)
.

### Where added pages sit in the forks

A separate client is a concrete alternative to editing every upstream page. At `7c347587` ,
`13kparkin/t3code` keeps its board, reader and conversation/diff client under `apps/board` , calls
T3's thread and review RPCs, and checks a small allowlist of upstream edits. The measurement
records five modified/deleted upstream paths across the entire fork. This preserves the engine
boundary by owning an additional client and copied UI groups; its mirror inventory identifies
upstream sources that must be revisited. Its file-backed board does not establish the Symphony's
enforced stage or permission contract.
[Engine boundary check](https://github.com/13kparkin/t3code/blob/7c347587254d034afbdb78ef9f7c1a0aa60b37ba/apps/board/scripts/check-engine-untouched.mjs)
and
[mirror inventory](https://github.com/13kparkin/t3code/blob/7c347587254d034afbdb78ef9f7c1a0aa60b37ba/apps/board/scripts/upstream-mirrors.json)
.

Other additions keep services and pages in named folders while editing upstream registration
points. T3o's board has its own server and web modules; Foredeck declares its integration files.
These show different ways to own additions, not equal implementations tested head to head. The
document comparison establishes no complete replacement for Symphony's entrypoint routing,
waiting-card traversal and branch-aware document pages. None of these source readings prices the
eight missing pages or changes the 862-line sample's bounds.
[T3o's seams](https://github.com/brentkelly/t3o/blob/624701c1ebeceace9fec81913d198e6b2dd1b3a7/docs/t3o/seams.md)
and
[Foredeck's integration list](https://github.com/artembatutin/foredeck-t3code/blob/9403ba0e9f375b77f2e12fd644b7af51145b7b52/scripts/fd/integration-files.json)
.

### What A loses

- Four decisions the owner approved on earlier cards, unless each is rebuilt in the fork as code
  of the product's own: the header that names each page in words, the phone header, the device
  cache with a revalidated read per request, and the settings page that shows where each value
  comes from.
- Per-browser state (unsent drafts, seen marks, the page cache), unless the new client reads the
  same keys on the same origin ([what a merge must carry over](../../operations/analysis/merge-migration.md)).
- Once retired, the Symphony's client and its 101,347 lines of tests (at `b28ecf796`), with no way
  back sized.
- Every string of the Symphony's drawn in T3 Code's client must be marked for translation, or
  T3 Code's lint refuses it: an estimated 500 to 1,200 strings, from a count of 849 capitalised
  strings and text nodes in the client's code at `b28ecf796`, some of which are not text a person
  reads.

## B: The Symphony's client, with T3 Code's kit

Historical engineering option B; this is a kit trial, not the Symphony option on the new card.

Under B the Symphony's client stays the base and is the only client the product ships. It takes T3
Code's kit and look, and chat and threads, the diff view and settings are built again in it. Under
the recommended backend T3 Code's client sits in the fork unused, and the fork's server must
answer the Symphony's routes (64 for the whole client at `b28ecf796`, plus the feed) or the client
moves to T3 Code's RPC; neither was sized.

**What lifting takes** (the analysis of this direction, read at `b28ecf796`, its middle path of the
kit lifted; every byte figure there an estimate): copy 46 kit files (5,362 lines), 7 helpers (465) and a 1,026-line
subset of `index.css`, with shims of about 20 to 50 lines and the import alias `~/` the kit's files
use; add 4 run-time packages and 9 transitive ones, 2 build packages (Tailwind and its Vite plugin)
and about 9 transitive ones, two bundled licences outside MIT; rewrite the Symphony's 9 control
files (1,149 lines) and 6 CSS files (595) and re-point their call sites (104 `Button` tags in 32
files, among others); restyle 7,805 CSS lines in utilities across 56 files, how many survive
unknown; redraw 38 `ghost-*` classes in 18 files (placeholders drawn before a page's data arrives,
each box shaped as the real one's); and in the tests, 224 computed-style reads in 32 browser
test files and up to 1,398 class selectors in 64, near 0 if each class name stays beside the
utilities.

The client guide's rules a kit contradicts:

| Rule | Line | What the kit does |
|---|---|---|
| Only MIT packages are bundled | `apps/symphony-web/notices.sh:9-16` | class-variance-authority is Apache-2.0, lucide-react ISC |
| React the only run-time dependency | `apps/symphony-web/AGENTS.md:164` | 4 direct and 9 transitive packages |
| One focus outline | `apps/symphony-web/src/styles/README.md:23` | draws shadow rings on focus (`ring-2` 15 times) |
| Popups are data | `apps/symphony-web/AGENTS.md:121` | Base UI draws popups as page components through portals |
| A page at rest animates nothing | `apps/symphony-web/AGENTS.md:95` | its skeleton and spinner animate under names the test does not count; held by review only |
| Hover under `pointer: fine` | `apps/symphony-web/AGENTS.md:126-128` | Tailwind's `hover:` checks `hover` only |

**What B does not bring.** T3 Code's own code for what is built again, given as its size and never
as an estimate of a rebuild: the thread interface 95,452 client lines, the diff view 4,487,
settings 73,666. Its diff panel offers a split view, word-level marks, syntax colours, a file tree
and rename detection where the Symphony shows raw patch text ([diffs](../../product/analysis/merge-code-changes.md));
its settings window has 23 pages and 221 rows, 93 of them key bindings, with its server feature
flags off ([settings](../../product/analysis/merge-settings.md)).
The rebuilt features would follow by hand a server contract whose RPC method list grew from 124 to
267 over 13 weekly checkpoints (fewest / median / most added a week: 1 / 13 / 34, n=12 weeks, in
which upstream's pace rose 4.8 times).

**How the kit would be kept current.** It is copied, not merged: an agent reads the changes to
`components/ui` and `index.css` (62 and 28 commits in the four weeks to the commit read) and ports
what it wants, and nothing conflicts by itself. Whether the public registry `@coss` that
`components.json` names serves the same files is unknown.

### The build that was made

The kit-lift trial built B's first step. Into a scratch clone of the Symphony at `b28ecf796` it
copied the 53 kit and helper files, equal to T3 Code's byte for byte, a 1,025-line subset of
`index.css` (one line fewer than the analysis's) and 3 shims, installed 25 packages at T3 Code's
lockfile versions, and ran the budget test at five steps, R0 to R4.

The Symphony's own scripts refused the kit, word for word. Its build script, at R2, ended
"symphony-web: missing or incomplete bundled MIT license inventory: …/licenses.json" (exit 2;
class-variance-authority 0.7.1 is Apache-2.0). Its lint check, at R2, ended "client-lint: red in
lint and types, unit tests" (81 errors and 15 warnings from Biome, the client's linter, all in the
kit; 41 of 3,783 unit tests failing; the type check not reached). To measure, `notices.sh` was
widened by one line in the clone to accept Apache-2.0 and ISC, from R2 on (R1 built with it
unchanged). That widening, React as the only run-time dependency, one focus outline and popups as
data are rules the clone gave up to measure, each a decision the trial does not make.

The controls were swapped mechanically: every occurrence that an inventory of 17 tag names found
with a kit counterpart, with tabs, the attach input, panels, skeletons and phase chips (the
chips that show a card's builds and tests, `apps/symphony-web/src/work-phases.tsx:30`) left as
they were, no menu, popover, checkbox, switch or scroll area used, and one swapped control (the
timeline's message select) losing its arrow keys. No page was restyled, and no behaviour,
accessibility or look was checked in this trial. Each figure is n=3 with byte-identical runs, so
minimum, median and maximum are the one figure; each page cell gives the first visit, its
difference from R0 and how far it sits under or over the cap:

| Step | Home, cap 115,000 | Board, cap 150,000 | A task's page, cap 145,000 | Return visits, home / board / task's page, cap 20,000 |
|---|---:|---:|---:|---|
| R0, unmodified | 113,959 (1,041 under) | 129,487 (20,513 under) | 144,202 (798 under) | 3,243 / 3,816 / 3,665 |
| R1, Tailwind and the kit's stylesheet only | 140,631 (+26,672; 25,631 over) | 156,160 (+26,673; 6,160 over) | 170,875 (+26,673; 25,875 over) | 3,242 / 3,816 / 3,665 |
| R2, the Symphony's Button drawn by the kit's | 153,660 (+39,701; 38,660 over) | 169,178 (+39,691; 19,178 over) | 183,933 (+39,731; 38,933 over) | 3,259 / 3,831 / 3,682 |
| R3, every inventoried control with a counterpart, imported at load | 155,125 (+41,166; 40,125 over) | 222,947 (+93,460; 72,947 over) | 236,866 (+92,664; 91,866 over) | 3,276 / 3,923 / 3,748 |
| R4, as R3 with select, tooltip and dialog loaded on first use | 155,173 (+41,214; 40,173 over) | 185,752 (+56,265; 35,752 over) | 199,652 (+55,450; 54,652 over) | 3,275 / 3,978 / 3,787 |

Every step is over every test cap as built, though on the fixture home and the board stay under the
300,000 bytes the owner set for them. Tailwind scanned all 53 kit files, so each step carries 19,154 bytes of
utilities no page uses. Even with that whole layer gone, home stays over at every step and every
page from R3 on; R1's board would come to 137,006, under its cap, and R2's to 150,024, too close to
call. R1's +26,672 to +26,673 is all in the shared stylesheet. Return visits stay at 3,242 to 3,978
bytes.

Where the board's bytes go, apportioned from one run by source map (an allocation by each part's
own gzip size, not separate measurements):

| Part | R3 | R4 |
|---|---:|---:|
| Base UI with floating-ui and helpers | about 46,588 | about 11,037 |
| Tailwind stylesheet (utilities 19,154) | 27,456 | 27,456 |
| tailwind-merge | 8,643 | 8,643 |
| The kit's own files | 6,347 | 4,601 |
| cva and clsx | 505 | 505 |
| Icons | 751 | 0 |
| The Symphony's own code | 42,422 | 42,753 |

The popups at R4: the trial computed the first open of each lazily loaded popup from the build
manifest (21,793 to 43,858), and the [picture probe](#the-build-in-pictures) then measured it in
Chrome: 43,202 bytes for either select and 21,824 for the dialog, identical in 3 runs and within 29
bytes a file of the computation; 31,460 for the tooltip only with a probe style forcing its trigger
visible. The unmodified client fetches 0 bytes at an open because every page load prefetches its
overlay module (about 6.5 KB of body bytes) beforehand, and at an open its selects and dialog each
still make 2 requests, answered from the cache (0 wire bytes); its popups are not free. At idle,
outside the cap, R3 prefetches 94,268 bytes against R0's 30,882.

**On the owner's live pages, by inference only.** Adding a step's fixture difference to the live
cap-rule medians the client-cost trial counted until quiet (home 118,766, the board 174,640, on
another build, the board's figure holding 15 to 20 board reads and 19 to 26 KB of WebSocket the
test would not count) gives home 159,932 at R3 and 159,980 at R4, the board 268,100 at R3 and
230,905 at R4. This assumes the live pages load the same files as the fixture pages. The kit
build loads no Inter, the typeface T3 Code's look loads from its entry file
(`t3code/apps/web/src/main.tsx:4`); where Inter's 48,256-byte Latin file loads, the board comes to
316,356 at R3, over 300,000, and 279,161 at R4, under, and home to 208,188 and 208,236. The 300,000
is for `/` and `/tasks` only; a task's page's cap stays 145,000.

The reverse analysis's estimates beside the measures ("confirmed": the measure falls inside the
estimate; "corrected": it falls outside, for a different set of controls than the estimate
priced):

| Estimate from code | Measured | Verdict |
|---|---|---|
| The kit alone, 101,000-160,000 | +41,166 on home, +56,265 to +93,460 on the board | corrected for this swap set on these three pages only: the estimate priced 12 primitive kinds, menu, popover, scroll area, checkbox and switch among them, and 19 icons |
| The kit's stylesheet, 25,000-33,000 | 27,456 | confirmed |
| tailwind-merge, cva and clsx, about 9,300 | 9,148 | confirmed |
| The board on the fixture, 226,000-285,000 | 222,947 at R3 | 3,053 below its low end; the estimate priced a larger set of controls |
| Icons, 4,000-12,000 for the kit's 19 | 751 for the icons the swapped controls use | corrected for this set only |

### The build in pictures

A picture probe drew the same R4 build beside the unmodified client on the budget test's stand-in
fixture, never the owner's pages (home, the board, a task's page and a document, light and dark,
home and the board on a phone, one visit a view), and opened the swapped selects and the dialog.
Several fixture endpoints answer 404 on both steps, so those parts are missing in every picture.
Every look change below is a property of a mechanical swap with no restyle on a test fixture, never
a fault of T3 Code's kit as T3 Code uses it.

Part of the change comes with Tailwind compiled in, before any control is swapped. R1 to R4 load
one shared stylesheet, the same file byte for byte, in place of the unmodified client's; it holds
Tailwind's base reset (headings inherit their weight, links their decoration) and the utility
`.collapse{visibility:collapse}`. The headings at regular weight (home's h1 at 400 against 700,
measured on one page) and the links on the task and document pages without their underline match
that reset, read from the stylesheet and not tested; the hidden Collapse button below is that
stylesheet's `.collapse` rule, which was traced. No step before R4 was pictured. Other changes sit
on elements that became kit components, causes not traced: the board's status chips with their dot
outside the chip at its top-left corner, "Machine context" a 36 px bordered button where R0 has a
22 px disclosure, and the document's gallery item a 36 px button with its thumbnail over it where
R0 has an 80 px row. Seen and not attributed: the home tile "6 answered by agents today" collapsed
with its number on the tile's top border, home's thinner link pills, greyed "Whole task" and "−"
beside "+" on the task timeline, and the phone board's "in progress" text cut at the bottom.

![Home on the budget test's fixture, unmodified: a bold greeting, the Next up card with three broken picture frames, the Then list and five count tiles along the bottom edge](merge-client/symphony-home-unmodified-fixture-light.webp)

Home, unmodified, on the budget test's fixture, light; the picture frames and "Then" thumbnails
are broken on both steps, as the fixture answers 404 for them.

![Home on the same fixture with the kit swapped in mechanically: the greeting and card title at regular weight, thinner link pills, and the tile 6 answered by agents today collapsed with its number on the top border](merge-client/symphony-home-kit-swap-fixture-light.webp)

Home with T3 Code's kit, a mechanical swap with no restyle, on the budget test's fixture, light,
with the same broken frames.

The two swapped selects and the picture dialog opened, closed on Escape and gave focus back to
their trigger in 2 of 2 visits each, as R0's did, laid out differently. R4's selects open laid over
their trigger with no check mark, where R0's open below it with one; the task page's Priority
trigger is 70 px wide closed (64 px unmodified) and 144 px while its list is open, and that list
covers the left edge of "Cancel task". R4's picture viewer is a centred card on a blurred backdrop
with the test picture stretched to about the card's width, where R0's is a dark overlay with the picture
at its own size. The document page's own swapped select was never opened.

![The board on the fixture, unmodified, with Finished tasks open: the list below its trigger with a check mark beside Last 24 hours](merge-client/symphony-board-select-unmodified-fixture-light.webp)

The board unmodified, Finished tasks open, on the budget test's fixture, light.

![The board with the kit swapped in, Finished tasks open: the list laid over its trigger without a check mark, the kit's search field in the open filter row, the status chips' dots outside their chips, the heading at regular weight and Machine context a bordered button](merge-client/symphony-board-select-kit-swap-fixture-light.webp)

The board with T3 Code's kit, a mechanical swap with no restyle, on the budget test's fixture,
light; the filter row is open, so the kit's search field shows, and in both board pictures the open
list covers part of the chips row.

The panel's tooltip never opened in 8 attempts as built. Its only trigger is the panel's own
Collapse button, which carries the class name `collapse`, and the compiled stylesheet's Tailwind
utility of that name hides it: this build's clash of class names, present from R1 before any
control is swapped, which in T3 Code's own client has no such button to hide. With a probe style
forcing the trigger visible, R4's tooltip opened on hover and on a first Tab visit but not on every
way R0's did ([the probe](#the-picture-probe) gives the counts). Nothing here checks accessibility
beyond Escape and the return of focus, and nothing shows how a restyled kit would look.

## C: Each client keeps its pages

Historical engineering option C; retained two-client evidence, not the Orkas option on the new card.

Under C two clients stand for good. T3 Code's draws chat, threads, the diff view, harness pickers
and settings; the Symphony's draws its own pages, restyled toward T3 Code's look, with links
between them; the board's pages are never drawn in T3 Code's client. Under the recommended backend
both are served by the fork's server, which, once the Symphony's own server (written in Rust)
retires, must answer two protocols, T3 Code's RPC and the Symphony's HTTP routes and feed (not
sized). A first stage that serves the Symphony's own client through the fork with nothing redrawn
is what B or C would need, and was not sized.

C's one address is not built. Behind a stand-in front written for the trial, never the Symphony's
own server, its gate (the check of who may connect) or its sign-in service (an optional program in
front of it that signs people in), a plain split by path drew 0 of 12 Symphony page loads; writing
the Symphony's base address into its pages and routing by page and script Referer (the header that
names the page or script that made a request) drew 12 of 12, and a deep link reached a Symphony
task 3 of 3 times through that front and 0 of 3 through the plain split. On one origin T3 Code's
session cookie rode on 10 of 10 watched Symphony requests (reads only; signing in once or twice was
not run) ([the one-roof trial](merge-one-backend.md#the-one-roof-trial)).

C keeps every approved verdict and current cap as policy. A deep restyle must meet those caps
or reopen them: the full kit build exceeded the current test limits. What restyling the Symphony's pages toward T3
Code's language would change, surface by surface, is [the redesign](../../design/analysis/merge-redesign.md);
the detail of one address is [remote access](../../product/analysis/merge-access-and-identity.md#behind-one-address).

## The desktop app and phones

The table inventories the studied products, not the complete target. The
[recommended local/remote design](local-and-remote-factories.md) lets each of the five platforms
run its own factory and select a paired one; mobile hosting has platform lifetime limits.

| Base | Desktop and browser | Phone web / installed PWA | Actual native iOS/Android distribution |
|---|---|---|---|
| **Symphony** | Responsive React web and a Mac shell showing the server's own pages; the shell follows servers and pending counts | Existing phone web layouts. A deliberate PWA needs manifest/icons, installation/update and offline policy; an added home-screen shortcut does not establish these | No native phone control project or store artifact is evidenced here. A wrapper or new native UI still needs authenticated remote APIs, safe sessions, links and platform permissions |
| **T3 Code** | React browser UI and Electron desktop with native bridge; desktop scripts load from disk, unlike web visits | Responsive web thread/sidebar layouts; PWA install/offline behavior was not verified in these trials | Separate Expo/React Native app exists, with upstream Apple and Google listings. The proposed fork has no signed/submitted phone artifact; new web board/document screens require native screens too |
| **Orkas** | Electron control app with HTML/CSS/classic JS, local IPC and file import bridge. Source supports desktop operation; packaged-only services are a separate offering | No remotely served browser/mobile control UI is established by the public source. First build service/API and browser navigation, then PWA installation | No native control project or store distribution is evidenced at this pin. Publishing a generated web app is a different product action from controlling Orkas on a phone |
| **Paperclip** | Company-scoped React web, including responsive issue/agent/inbox navigation; no comparable native desktop shell established by the source inventory | Manifest supports standalone installation; service worker caches public build assets and gives offline fallback. It bypasses API/non-GET/private work; it does not enable offline task writes | No native-store target, signed artifact or store listing is established by this study. A wrapper or native UI and its release work remain proposed |

T3's checked-in `apps/mobile/package.json`, `app.config.ts` and
[`installation guide`](https://github.com/pingdotgg/t3code/blob/ec128fa4f92a51b7485e94b8590a009c87b4b2f3/docs/user/install.md#L47-L81)
supply the Expo/React Native and upstream listing evidence. The
[Apple listing](https://apps.apple.com/us/app/t3-code-remote-claude-more/id6787819824) and
[Google Play listing](https://play.google.com/store/apps/details?id=com.t3tools.t3code) were checked
again for this revision. They concern T3 Tools' app, not an approved fork or a test of its added
screens. Sharing `packages/client-runtime` shares connection/domain logic, not React DOM screens.
Its native navigation, touch controls, permissions and board/card/deep-link routes need their own
implementation and device tests. Background push uses T3 Connect; a direct connection does not
supply that relay ([phone delivery](merge-one-backend.md#web-and-phone-delivery)).

The [mobile reuse comparison](local-and-remote-factories.md#t3-mobile-reuse) distinguishes T3's
existing native diff/composer pieces from React Native screens that need new SwiftUI views.
It keeps the later Nitro/Hermes host trial separate from both the evaluated mobile pin and the
isolated native reuse tests; none is a completed local-factory mobile migration.

Orkas's pinned
[`README.en.md`](https://github.com/Orkas-AI/Orkas/blob/ac61f618013532fd265f91a105448effa702a269/README.en.md#L85-L125)
separates local app creation from paid packaged-app publishing and cloud/shared projects.
It is not evidence of a released remote control UI. Paperclip's
[`site.webmanifest`](https://github.com/paperclipai/paperclip/blob/7636441c4619cd233cc884dee43e9e11ace5aa8e/ui/public/site.webmanifest),
[`sw.js`](https://github.com/paperclipai/paperclip/blob/7636441c4619cd233cc884dee43e9e11ace5aa8e/ui/public/sw.js#L101-L161)
and mobile navigation are source evidence, not a physical-phone install or store release.
[Desktop tradeoffs](../../product/analysis/merge-desktop.md) and
[remote access](../../product/analysis/merge-access-and-identity.md) cover the retained probes.

For the remote mode described by these source inventories, the repository, agents, credentials
and board remain on the selected execution host. Remote phone access needs admitted HTTPS,
authenticated subscriptions, reconnect/revocation and safe link handling. The proposed local
mode owns its own tasks/tools/SQLite on the phone and needs no external server; the opt-in peer
listener serves that local factory to others. Desktop file bytes do not predict mobile transfer,
CPU or touch usability. Signing, store accounts/submission, fork branding, push services and
update channels are later work and
are neither performed nor approved by this interface choice.

## The choice

Choose the first-release navigation and workflow, independently of the
[host card](merge-one-backend.md#merge-backend-authority). The proposed UI is available now for
judgment; executing the bounded implementation criterion would need its own subsequent brief.

- [ ] **merge-client-workspace** — Use Symphony as the first-release shell: factory task/review at the root, an on-demand adapted T3 turn/diff/permission child, direct named-agent and fresh personal chat without a project, and separate company approvals/spend. Recommended: A: SHA-bound gates at root, T3 line comments in the child; same small diff, cold open + expand, main-thread CPU 0.040 s Symphony / 0.490 s T3 (median, n=3). A: approve this direction and proposed wide/phone workflow for a bounded implementation brief. B: prioritize the complete T3 shell for continuous coding and upstream runtime/stock-client continuity, only after the same slice preserves grants, SHA review, focus/reconnect and current byte caps, or an explicit owner change to a conflicting constraint. Existing Orkas/Paperclip screens inform interactions; importing their complete shells leaves more delivery work to build. No host, cap increase, retirement or implementation is approved here. Approve A or B, or comment. *Replaces:* merge-client-shells. [Screens](#authentic-screens-by-job) · [Design](#proposed-first-workflow) · [Measured evidence](#decision-evidence) · [Pass/fail and rollback](#a-bounded-next-implementation-criterion). [[analysis/merge-client#The choice]]
  [2026-12-05 12:00] agent — Proposed for `docs/merge-client-workspace`. The earlier owner verdicts and constraints checked on **merge-client-shells** below remain in force: board-specific powers, external identity, versioned consumer contracts, dependent-card tree/return, React/TypeScript, cache/settings/header behavior and byte caps. A keeps existing root screens; new personal/company/coding views must carry their scoped authority. Neither that evidence nor a host choice selects a shell on the owner's behalf. Both earlier cards and their replies are retained verbatim.

### Rejected four-client proposal retained

The following options, recommendation, dependencies and dated notes are historical. They do not
bind the independent **merge-client-workspace** proposal above to the host card.

- [-] **merge-client-shells** — Which application interface should be the merged product's main base? A: Symphony, keeping board/delivery/document screens and adding coding, assistants and company views. B: T3 Code, keeping threads/permissions/diffs and adding board/documents, assistants and company views. C: Orkas, keeping the desktop assistant/memory/app workspace while porting its IPC screens to a remote browser/phone boundary and adding board/company work. D: Paperclip, keeping company issues/inbox/budgets and adding coding, document decisions and delivery. E: retain complementary shells, initially Symphony's board/documents beside T3's coding flow, with explicit links and service adapters; other pairings need their own mapping. F: keep separate linked applications and their authorities. G: defer the interface base for the same bounded job/device pilot on all four. Recommended: G; if choosing now, use the base of the primary job and its costs above. No host, retirement, cap change or distribution is approved here. Approve and say A, B, C, D, E, F or G in the note, or comment. *Replaces:* merge-client-base. *After:* merge-backend-host. [[analysis/merge-client#The choice]]
  [2026-12-05 09:56] agent — The owner rejected **merge-client-base** with “missing orkas and paperclip in the whole analysis”. This proposal compares all four actual interface bases. Its letters differ from the historical A/B/C engineering options below and from **merge-backend-host**; plans name client and host. A linked or deferred host answer does not silently choose or dismiss the interface: linked applications can retain their shells, while a pilot can compare them before either choice. A two-authority backend can have one or several clients; a single host can serve two clients. No separately owned card is answered here.

    **Earlier verdicts checked — what carries.** [people-kept-where](../../product/analysis/users-and-identity.md#people-kept-where), approved B: “This is a board specific setting. There could even be multiple boards for the same project where people have different permissions.” Every base must retain board identity and grants; T3 environment scopes, Orkas's local user and Paperclip company roles are not equivalent. [identity-provider-how-added](../../product/analysis/users-and-identity.md#identity-provider-how-added), approved B, keeps sign-in outside the core and powers with the board. [consumer-contract-versioning](consumer-contract.md#consumer-contract-versioning), approved B (“For the original question, I agree with approach B”), keeps the process contract plus versioned kit/helpers; the client does not replace those host-side obligations or the two-release rule. [card-dependency-queue-tree-2](../../workflow/analysis/card-dependencies.md#card-dependency-queue-tree-2), approved A, preserves the dependency tree; the owner's earlier rejection asked for “root” cards with dependent decisions under them and a “return like arrow”. Keep that behavior under every base or seek explicit supersession. A different inbox name or layout does not implement it.

    **What a replacement must carry or explicitly supersede.** [header-page-names](../../design/analysis/header-names.md#header-page-names), approved; [phone-header-mark-only](../../design/analysis/phone-header.md#phone-header-mark-only), approved; [client-cache](client-cache.md#client-cache), approved; and [settings-page-shape](../../product/analysis/settings-page.md#settings-page-shape), approved B, remain requirements for replaced Symphony surfaces. Symphony keeps them directly; T3, Orkas and Paperclip must adapt/rebuild them, or a later card must quote and supersede the affected decision. [graphql](graphql-and-server-framework.md#graphql), approved A (“let's keep it simple for now”), kept HTTP reads/feed/cache; replacing it with a different client's live data model is not silently authorized. [first-visit-budget-pings](../../DECISIONS.md#first-visit-budget-pings) approved A and B: “This is too close to the limit anyway. Check what can be done to improve upon it for a more reasonable/comfortable range.” The browser caps and asset counting remain; the standing asset rule vendors scripts/styles/fonts locally. A manifest or disk-loaded Electron bundle does not exempt a browser visit. The kit trial's licence/dependency/focus/popup exceptions authorize no rule change. The page-budget and rules cards remain separate.

    **Framework and device constraints.** [client-framework](client-framework-comparison.md#client-framework) approved “React. Typescript” with lint/types/Vite. Symphony, T3 web and Paperclip fit that framework; retaining Orkas's classic-script renderer unchanged would require explicit supersession, while porting its screens/interactions to React carries it at an unsized cost. This makes Orkas more work, not a non-option. [desktop-client](../../product/analysis/desktop-client.md#desktop-client) approved A, keeping server-owned pages, several servers and the closed-window count; replacing that shell must carry these behaviors or supersede them separately. The owner's iOS question there identifies a desired device, not an approved native implementation or store release. [components-draw-when-data-arrives](../../design/analysis/components-draw-when-their-data-arrives.md#components-draw-when-data-arrives), approved A, allows comparison with well-maintained library code; it selects no app. **server-framework** belongs to the host choice, not counted again here.

    **Other choices remain theirs.** **product-concept-model**, **memory-lesson-home**, **orkas-fusion** and **paperclip-fusion** govern concepts, durable memory and scope of code intake. Keeping Orkas's assistant experience does not approve per-user uncommitted memory; keeping Paperclip's company screens does not approve budget-based throttling or its shipped access model. **merge-desktop-app**, **merge-fork-holding**, **merge-rules-kept** and **merge-page-budgets** still contain the original T3/Symphony conditions. They require coordinated proposals if the new pair changes their premise, not a reinterpretation of their old letters. The rejected card and all its notes remain intact below.
  [2026-12-05 10:36] owner · rejected — Same as another card, information provided here in the card and document does not helps narrow down a choice. There's no screenshot comparison, not ui design, no performance data, generally nothing that helps achieve and actual answer instead of "guess which one is better".
  [2026-12-05 11:47] agent — I recommend Symphony for the factory board and task page. Opening a task should show the revision, its checks and the decision. T3’s coding thread and annotated diff would sit alongside on desktop and open in a separate view on a phone. I’d borrow Orkas’s named-agent and memory views and Paperclip’s spending and approval cues. In three fresh desktop Chrome visits to the same 155 KB document, median wire traffic was 185 KB for Symphony and 4.46 MB for T3. Symphony drew the opening sections lazily; T3 started its shell and opened Files. I’d choose T3 as the base if continuous coding is the primary workflow and its factory routes meet the existing budgets. [Symphony task](../../product/analysis/merge-threads-and-chat/symphony-task-roles-dark.webp) · [T3 line review](../../product/analysis/merge-code-changes/t3-diff-line-comment-chip-dark.webp) · [Orkas memory](../../product/analysis/orkas-evaluation/orkas-project-memory.webp) · [Paperclip budget incident](../../product/analysis/paperclip-evaluation/paperclip-budget-stop.webp) · [Measurements](#the-client-cost-trial).

### A comparable interface pilot, proposed

Historical design retained with the rejected proposal; the current next step is the
[one-workflow criterion](#a-bounded-next-implementation-criterion), not this four-way pilot.

Use one scratch repository change, one board/task and document decision, one named assistant with
separate project contexts, and one company issue requiring an approval/budget check. Exercise the
same sequence under each interface base: open a deep link; find the work; read context; steer a
coding turn and answer a permission; inspect the diff; review the document/card; follow checks to
delivery; inspect assistant memory and a local app preview; approve the company issue; then reopen
the same work from another device. Missing steps are recorded as missing and sized, not replaced
by a demo of an unrelated strength. A stub can compare navigation but cannot prove execution,
authorization, delivery or budget enforcement. Paid publishing is unnecessary.

Test desktop browser, narrow mobile web and physical iOS Safari/Android Chrome on identical fixture
records. Try an installed PWA only where implemented, and native desktop/phone artifacts separately
where available. For T3 add native board/card screens; for Orkas first expose the authenticated
control API. For Symphony/Paperclip native phone is additional work, not a failed existing app.
Verify back/forward, copied links after login, focus/Escape, touch targets, keyboard/reader access,
reconnect with a draft, stale-write refusal, revocation and a switch between boards/companies.

Record cold and repeat total transfer, API/live traffic, CPU/heap, completed/missing steps, edits
needed for adapters/redraws, and actual conflict-repair effort with pin/device/repetitions. Keep
separate the cost of whole screens, copied components and new behavior. Use the host study's
[common pilot](merge-one-backend.md#a-comparable-pilot-proposed) so service and interface results
refer to the same job. None of this pilot has run; no four-way bundle ranking, physical-phone
comparison or host selection follows from the retained trials.

### Rejected proposal retained

Historical **merge-client-base** and its notes follow verbatim. Its A/B/C and backend conditions
are not the new proposal's options.

- [-] **merge-client-base** — Under A, the Symphony's pages are redrawn one at a time inside T3 Code's sidebar shell and look, the four pages of the backend's first stage first, and four approved client cards fall unless rebuilt in the fork. Under B one client stays, and T3 Code's chat, diff and settings are built again in it. Under C today's pages stay, restyled, in a second client beside T3 Code's own chat, diff and settings. In the merged product, which web client draws the pages in the end? A: T3 Code's client, page by page; a page can move before its server logic, as the four first-stage pages do by forwarding to Rust; the Symphony's client is retired at the last step, by a card of its own. B: the Symphony's client, with T3 Code's kit, the only client shipped. C: each client keeps its pages, two for good. Recommended: A, a direction choice the evidence narrows and does not decide, because under the recommended backend the fork holds T3 Code's client anyway. That backend's first stage, as estimated, draws four Symphony pages in it, so B or C would need a first stage nobody sized. Approve and say A, B or C in the note, or comment. Not needed if **merge-backend** is D. *After:* merge-backend. [[analysis/merge-client#The choice]]
  [2026-12-03 16:34] agent — Posted for the board task `docs/t3code-merge-evaluation`.

    **What was measured.** Every figure here was taken on the Symphony at `b28ecf796`, or for the landing's first visit on its installed release of 2026-11-27, and on T3 Code at `ec128fa4f9`. T3 Code has no page for 8 of the Symphony's pages, whose page kinds own 30,225 of the 38,204 lines that one page kind alone reaches (a static count). A first visit to T3 Code's landing took 3,678,392 HTTP bytes against the Symphony home's 118,753 (n=3, HTTP only), 212 of its 215 scripts loading on every page measured. One 862-line board slice built in a fork conflicted in 9, 10, 9 and 7 files over four weekly merges of upstream. The Symphony's client with T3 Code's kit, swapped mechanically, measured 155,173 / 185,752 / 199,652 bytes for home, the board and a task's page on the budget test's fixture with popups loaded on first use (n=3 each), over every test cap.

    **A, T3 Code's client, page by page.** A's cost is measured for one slice only, and nobody estimated writing the 8 pages in T3 Code's kit: the 30,225 lines are the Symphony's sizes, not an estimate of effort, and the slice's counts do not scale to a whole product. Every moved page starts at T3 Code's shell, 34.5 times the home cap under the cap rule (n=3), and the first stage moves the board and a task's page, so what a cap counts there is asked from the first stage on. A overturns four approved cards unless each is rebuilt in the fork as the product's own code (below). It is the one option in which the Symphony's pages are drawn in T3 Code's shell; C also keeps T3 Code's chat, diff and settings as upstream ships them.

    **B, the Symphony's client, with T3 Code's kit.** B keeps one client and gives up, unless built again, most of what was listed as T3 Code's reasons for the merge: T3 Code's own code for those features is 95,452 client lines for the thread interface, 4,487 for the diff view and 73,666 for settings, sizes and never an estimate of a rebuild, and the rebuilt features follow by hand a server contract that grew from 124 to 267 RPC methods over 13 weekly checkpoints (n=12 weeks). Its bytes were built and measured on the client at `b28ecf796`: 155,125 / 222,947 / 236,866 with every popup in the first load against 113,959 / 129,487 / 144,202 unmodified (n=3, identical runs), over every test cap (115,000 / 150,000 / 145,000, `apps/symphony-web-tests/tests/browser/main.rs:109`, `:114`, `:119`) as built and under 300,000 for home and the board on the fixture. The kit build loads no Inter font, which T3 Code's look loads, so your live pages are known only by an inference that carries the font, under which the board passes 300,000 with every popup in the first load and stays under with popups on first use. The controls swapped were those an inventory found with a kit counterpart (tabs, the attach input, panels, skeletons and phase chips stayed; no menu, popover, checkbox, switch or scroll area; one swapped control lost its arrow keys); no page was restyled, and the clone is not a usable client. On the fixture, one visit a view, the build changes the look of all four pages pictured (the headings and links through the compiled Tailwind stylesheet, other parts on the swapped controls); the two selects and the picture dialog opened, closed on Escape and gave focus back in 2 of 2 visits each, laid out differently; the panel's tooltip never opened in 8 attempts as built, because a Tailwind utility in the compiled stylesheet, there from the first build that compiled in the kit's styles, before any control is swapped, hides the panel's own button of the class name `collapse`, its only trigger, a clash of class names in this build and not a fault of T3 Code's kit as T3 Code uses it; the first open of a popup fetched 43,202 bytes for either select and 21,824 for the dialog (3 identical runs). Under B no verdict is overturned; the test caps and four rules of the client guide change, yours to say.

    **C, each client keeps its pages.** C keeps every approved verdict and today’s cap policy. A restyle must still pass it. C maintains two clients for good, against the wish not to maintain separate apps. Its one address is not built: 0 of 12 page loads on a plain split, 12 of 12 behind a stand-in front, the session cookie on 10 of 10 watched requests on one origin. Under **merge-backend** A (T3 Code's server, by a staged port) the fork's server then answers two protocols, T3 Code's RPC and the Symphony's routes, once the Symphony's Rust server retires (not sized). C is also where A ends if the first pages moved cost more to keep through upstream's merges than you will take on.

    **Why A.** Under the recommended backend the fork holds T3 Code's client whatever is answered here, and that backend's first stage, as estimated, draws four Symphony pages in it, so A is how that backend starts and A's own cost would first be measured on those pages; B or C would need a different first stage, which nobody sized either. Read as T3 Code's screens, your words "mostly use t3code's ui components, adding only things it doesn't already provides", with T3 Code's client updates taken in by an agent's merge, fit A alone; read as the kit alone, they fit C with the kit first, then B. Against A, plainly: the cost of keeping the fork's changes through upstream's merges is measured for one 862-line slice, the 8 pages are unestimated, every moved page starts at T3 Code's shell, and four approved cards fall unless rebuilt. With backend B (the Rust server answering T3 Code’s stock clients) or C (two servers behind one address), client C is the lower-change choice. Client A is still possible as a frontend-only fork. It must carry its own edits and meet the fork, rules and page-budget decisions even if the server can serve the stock client. It changes too if the first pages moved in the fork cost more to keep current than you will take on (two clients would remain, even if the backend port reaches one server), or if your words mean the kit and not T3 Code's screens (then C with the kit comes before B). The evidence narrows the choice and does not decide it: it is a choice of product direction, and you decide.

    **Earlier verdicts checked.** **header-page-names**, approved 2026-11-11, "[2026-11-11 21:59] owner · approved" (`docs/design/analysis/header-names.md:55`, verdict `:63`): overturned by A for the pages drawn in T3 Code's shell, unless carried as fork code; B and C keep it. **phone-header-mark-only**, approved 2026-11-17, "[2026-11-17 03:49] owner · approved" (`docs/design/analysis/phone-header.md:152`, `:167`): overturned by A, whose phone layout is T3 Code's sidebar sheet, unless carried. **client-cache**, approved 2026-11-11, "[2026-11-11 18:48] owner · approved" (`docs/engineering/analysis/client-cache.md:54`, `:70`): overturned by A for each moved page unless carried, since T3 Code has no revalidated read per request and its data arrives over one socket. **settings-page-shape**, approved 2026-11-20, "[2026-11-20 06:40] owner · approved — B" (`docs/product/analysis/settings-page.md:124`, `:135`): under A T3 Code's settings pages lose where each value comes from unless a settings group of the product's own carries it. **first-visit-budget-pings**, approved 2026-11-11, "[2026-11-11 15:18] owner · approved — A and B. This is too close to the limit anyway. Check what can be done to improve upon it for a more reasonable/comfortable range." (`docs/DECISIONS.md:217`, `:229`), said of `/tasks` at 249,982 of 250,000; with your two words that have no card, "lets increase the budget to 300" (`docs/history/owner-words.md:117`, 2026-11-11) and the board's "raise budget to 150" (2026-11-19, recorded at `apps/symphony-web-tests/tests/browser/main.rs:112-113`). Under A what a cap counts on a moved page is **merge-page-budgets**; under B the test caps rise, yours to say; C leaves them. **client-shared-runtime**, approved 2026-11-13, "[2026-11-13 18:17] owner · approved — A" (`docs/engineering/analysis/client-shared-runtime.md:62`, `:64`): only its constraint survives, home and the board keeping their own first-visit caps; A breaks it for those pages unless **merge-page-budgets** keeps a cap on them. **components-draw-when-data-arrives**, approved 2026-11-15, "[2026-11-15 12:27] owner · approved — A. Code from tanstack can be compared agains the current one so that missing optmizations can be added. If too much is missing, then using a library could be more efficient assuming it is well maintained. Another aspect is that components could load their own "mockups" with the mocked line elements and etc while they wait to get their data. For example individual charts in the reports page could draw an empty chart and animate once data arrives or have a mocked box there." (`docs/design/analysis/components-draw-when-their-data-arrives.md:38`, `:59`): under A the moved pages take T3 Code's data layer, and the words leave room for a well-maintained library; it decides nothing here. **card-dependency-queue-tree-2**, approved 2026-12-01, "[2026-12-01 11:48] owner · approved — A" ([card dependencies](../../workflow/analysis/card-dependencies.md), `docs/workflow/analysis/card-dependencies.md:292`, `:325`): the queue draws each card that waits on another under it, a line from the root's rank ending in an arrow at it (`apps/symphony-web/src/queue.tsx:232-294`, `docs/workflow/REVIEW.md:511-527`), a page T3 Code lacks; under A that built page is drawn again in T3 Code's kit, its tree taken from each card's `after` (`crates/symphony-api/src/lib.rs:280-284`) through the routes the backend's first stage forwards. **card-dependency-queue-pictures**, rejected 2026-12-01, "[2026-12-01 10:04] owner · rejected — Neither. I would like to see a version where it lists the "root" cards, but then has each decision that depends on it under it with some "return like arrow" pointing to." (`docs/workflow/analysis/card-dependencies.md:245`, `:269`): your words give the queue the shape it draws; under A the queue drawn again in T3 Code's kit keeps that shape, which limits how A redraws it and chooses nothing between A, B and C. **card-dependency-queue-tree**, rejected 2026-12-01, "[2026-12-01 10:32] owner · rejected — the idea is right, the design is terrible. redo." (`docs/workflow/analysis/card-dependencies.md:272`, `:288`): you judged the queue's drawing apart from its structure, so under A the queue redrawn in T3 Code's kit is a new drawing for you to judge; it decides nothing here. **client-framework**, approved 2026-11-14, "[2026-11-14 08:32] owner · approved — Should be moved ro React. Typescript. Will need linting and type checking tooling, as well as vite." (`docs/engineering/analysis/client-framework-comparison.md:147`, `:178`): limits no option, as both clients are React and TypeScript built with Vite. **blueprint-shape**, rejected 2026-11-23, "[2026-11-23 11:14] owner · rejected — This should work like the create-react-app used to work like. Which is to have it be and starter but that allows future changes to continue to propagate, as long as the project does not change settings that the blueprint puts in place. Once they do, then this now becomes a separate and its own version, which the user can still ask for upstream changes, but would require an agent task for updates given there's no guarantee of non breaking changes there. This sounds like C? But not exactly" (`docs/product/analysis/blueprints.md:143`, `:160`): about blueprints, not this card, but your own model of following an upstream (untouched parts follow, touched parts update by an agent task), which fits A's merge and C's T3 Code client; B's rebuilt features follow by hand. **desktop-client**, approved 2026-11-11, "[2026-11-11 16:24] owner · approved — A" (`docs/product/analysis/desktop-client.md:187`, `:245`), with the question of 15:26, "But considering there will be an iOS app desired to exist too, how would this shape or change the decided upon solution here?" (`:216-223`): why first-visit bytes matter on the web and a phone; it does not decide this card. **people-kept-where**, approved 2026-11-21, "[2026-11-21 09:48] owner · approved — B. This is a board specific setting. There could even be multiple boards for the same project where people have different permissions. There should however be some "non db id" in use to identify people in their comments and interactions (who decided things for example). So there will be some information that isn't the the DB only." (`docs/product/analysis/users-and-identity.md:551`, `:565`): under A T3 Code's Access settings would stand where the People page is and lack powers and groups unless carried, and the pages A moves first draw controls by the reader's powers: the `+` only for one who may file a task (`apps/symphony-web/src/frame.tsx:423`), and Pass on, on a task held for people that no agent reads until someone passes it on, only for one who may (`apps/symphony-web/src/board-held.tsx:1-7`), so under A those powers are carried from the first stage. **server-framework**, approved 2026-11-14, "[2026-11-14 11:19] owner · approved — A" (`docs/engineering/analysis/graphql-and-server-framework.md:157`, `:173`): overturned by **merge-backend** A, not by this card; named once so that it is not counted twice.

    **Where the detail is.** [A](#a-t3-codes-client-page-by-page), [B](#b-the-symphonys-client-with-t3-codes-kit) with [the build that was made](#the-build-that-was-made), [C](#c-each-client-keeps-its-pages), [what a later card decides](#what-a-later-card-decides), [how it was measured](#how-it-was-measured); [the backend card](merge-one-backend.md#merge-backend), [the page budgets](merge-rules-and-budgets.md#merge-page-budgets), [keeping up with upstream](merge-upstream-tracking.md#the-replay-week-by-week), [the redesign](../../design/analysis/merge-redesign.md).
  [2026-12-05 09:19] owner · rejected — missing orkas and paperclip in the whole analysis
  [2026-12-05 09:51] agent — The original client trial compared only T3 Code and Symphony. I’d keep Symphony’s board, document decisions and approvals tied to the exact commit, and use T3’s thread, terminal and diff for coding. From Orkas I’d take the agent profile that shows its instructions, tools and project context. From Paperclip I’d take the inbox that connects an issue, its assignee and the approval it needs. Paperclip is also a credible starting interface for a team that spends its day on issues. Orkas is a credible starting interface for personal assistants, though its desktop screens depend on Electron. The revised comparison weighs all four as the main interface. The existing browser timings cover only Symphony and T3.

## What a later card decides

| Dependency | What the selected interface changes |
|---|---|
| [Host](merge-one-backend.md#merge-backend-authority) | The proposal recommends Symphony with selected T3 UI on an owned API, with T3 conditional on stock fidelity or failed integration evidence. Size the named client/host pairing separately; the host does not require its same-name client. |
| [Desktop](../../product/analysis/merge-desktop.md#merge-desktop-app) | Reassess shell, bridge and server lifecycle for the selected pairing. The current card is conditional on a T3 fork; it cannot decide Orkas desktop or Paperclip phone distribution. |
| [Fork ownership](merge-upstream-tracking.md#merge-fork-holding) and [rules](merge-rules-and-budgets.md#merge-rules-kept) | Decide which upstream code is followed and where owned adapters live. A single client's choice does not approve intake from all four codebases. |
| [Page budgets](merge-rules-and-budgets.md#merge-page-budgets) | Keep current counting/caps until explicitly changed. Revised applicability must name the actual browser shell, not reuse the old A/B/C conditions. |
| [Concepts](../../product/analysis/projects-sessions-agents.md#factory-task-threads), [memory](../../workflow/analysis/memory-layer.md#memory-lesson-home), [Orkas](../../product/analysis/orkas-evaluation.md#orkas-fusion) and [Paperclip](../../product/analysis/paperclip-evaluation.md#paperclip-fusion) | The factory/task-root direction is independent of the interface; visiting-agent availability, durable memory and code intake keep their own decisions. |
| [Migration](../../operations/analysis/merge-migration.md) | Preserve per-browser drafts/cache/seen state, old document/card/task URLs and actor records; size compatibility, retirement and recovery before retiring a client. |

A restyle is its own bounded choice after the interface: tokens can be adapted without taking a
whole kit; the retained kit build overran historical test caps and changed rules. Replacing the
Symphony client, if chosen, still needs a retirement/return plan; none is sized. A dual-shell pilot
needs explicit navigation and authenticated authority per action. One origin shares script and
cookie trust: the retained stand-in trial saw T3's cookie on 10/10 Symphony requests, reads only.
Two origins need their own login/link handling; neither arrangement is a merged product yet.
Store distribution, signing, push and offline writes need separate implementation evidence and
owner decisions where applicable.

## How it was measured

This document owns three runs: the client-cost trial, the kit-lift trial and its picture probe.
Those three original runs were taken on 2026-12-01, on a shared machine with a load average of 40 to
250; bytes and CPU seconds are quoted, and no wall-clock time is compared.

The Symphony's code and documents were read at `b28ecf796` and checked again at `b67d872b2`, 100
commits later: every line citation of the repository is numbered at `b67d872b2`, and each
statement about the Symphony holds there. The trials ran against `b28ecf796` or the installed
release, as each says, and their figures were not taken again. T3 Code was read at `ec128fa4f9`.

### The client-cost trial

**Builds.** The Symphony: its live server, release 2026-11-27 (commit `fcf4515`, client build
`symphony-shell-48326b983d992ac6.js`), read only through a counting proxy, GET pages only, on this
repository's live board. T3 Code: `ec128fa4f9` built, its production server on a quiet copy of a
seeded data folder (T3 Code's `--base-dir`; 10 seeded threads, no running agents), under the real
home folder of the account, so its start-up checks ran the Claude Code and Codex programs installed
there, signed in, and read that person's set-up (settings, skills, slash commands); the provider
status T3 Code's server sends over its WebSocket, which the cap rule counts, may carry those lists
(`t3code/packages/contracts/src/server.ts:305-339`, read, not run). The pinned Symphony checkout
`b28ecf796` was read for its caps only.

**Browser and visits.** Headless Chrome 158, driven by Playwright, a new profile for every first
visit; a return visit starts a new browser on the same profile and loads the same address. Desktop
1440 by 900, phone 390 by 844, light. A visit is quiet once no HTTP request has been open for 1.5
s (WebSocket ignored), or after 45 s; the Symphony then waits up to 30 s for no busy region. Each
page has n=3 first visits; T3 Code's long conversation has n=4 repeats, because its third round's
first visit went quiet before the thread arrived and was replaced by a fourth. A first visit counts
no images, cache hits or prefetches; the cap rule adds every WebSocket frame received, counted
decoded with about 4 bytes of frame head each.

**The meter moves.** A 1,000 ms busy loop read 0.995 / 1.000 / 1.010 s of main thread; a known 6 s
a minute read a median of 5.975 s; a 250,000-byte page read 250,496 encoded bytes (n=3 each). The
wire proxy, heap and page-node meters have no control.

**First visits, every page** (n=3; median with min-max; the trial's headline table whole, less
its ratio column, with the requests from its per-page tables):

| Page | Figure | The Symphony | T3 Code |
|---|---|---|---|
| Landing | Requests | 21 (21-21) | 229 (228-231) |
| Landing | HTTP bytes, HTTP only | 118,753 (118,733-118,754) | 3,678,392 (3,678,248-3,678,680) |
| Landing | Wire bytes | 154,508 (154,488-160,652) | 3,852,472 (3,834,964-3,853,127) |
| Landing | Script decoded, bytes | 302,257 (302,257-302,257) | 9,760,409 (9,760,409-9,760,409) |
| Landing | Main-thread CPU, s | 0.13 (0.13-0.13) | 1.31 (1.31-1.43) |
| Landing | All Chrome CPU, s | 0.59 (0.58-0.66) | 4.30 (3.95-4.75) |
| Landing | Script heap after collection, bytes | 2,786,684 (2,764,296-2,798,908) | 45,466,472 (45,126,760-45,545,904) |
| Landing | Page nodes | 150 (150-150) | 1,872 (1,872-1,878) |
| Board (T3 Code: its landing) | Requests | 57 (57-63) | 229 (228-231) |
| Board (T3 Code: its landing) | HTTP bytes, HTTP only | 151,888 (149,823-155,074) | 3,678,392 (3,678,248-3,678,680) |
| Board (T3 Code: its landing) | Wire bytes | 252,139 (252,028-255,353) | 3,852,472 (3,834,964-3,853,127) |
| Board (T3 Code: its landing) | Script decoded, bytes | 337,973 (337,973-337,973) | 9,760,409 (9,760,409-9,760,409) |
| Board (T3 Code: its landing) | Main-thread CPU, s | 0.32 (0.31-0.33) | 1.31 (1.31-1.43) |
| Board (T3 Code: its landing) | All Chrome CPU, s | 1.49 (1.42-1.80) | 4.30 (3.95-4.75) |
| Board (T3 Code: its landing) | Script heap after collection, bytes | 4,131,716 (4,071,084-4,149,316) | 45,466,472 (45,126,760-45,545,904) |
| Board (T3 Code: its landing) | Page nodes | 862 (829-872) | 1,872 (1,872-1,878) |
| Long conversation | Requests | 30 (30-30) | 228 (227-231) |
| Long conversation | HTTP bytes, HTTP only | 217,568 (217,495-217,637) | 3,672,622 (3,672,478-3,673,054) |
| Long conversation | Wire bytes | 240,133 (239,993-245,834) | 3,873,921 (3,873,092-3,876,937) |
| Long conversation | Script decoded, bytes | 457,981 (457,981-457,981) | 9,747,525 (9,747,525-9,747,525) |
| Long conversation | Main-thread CPU, s | 0.34 (0.32-0.39) | 1.47 (1.44-1.55) |
| Long conversation | All Chrome CPU, s | 1.34 (1.26-1.61) | 4.42 (4.06-4.67) |
| Long conversation | Script heap after collection, bytes | 6,861,008 (6,849,172-9,266,040) | 48,070,116 (47,975,452-48,196,196) |
| Long conversation | Page nodes | 9,424 (9,422-9,424) | 1,885 (1,885-1,885) |
| Settings | Requests | 18 (18-18) | 248 (247-250) |
| Settings | HTTP bytes, HTTP only | 114,614 (114,614-114,626) | 3,815,314 (3,815,170-3,815,602) |
| Settings | Wire bytes | 147,133 (147,133-147,145) | 3,972,738 (3,971,732-3,972,801) |
| Settings | Script decoded, bytes | 284,131 (284,131-284,131) | 10,131,960 (10,131,960-10,131,960) |
| Settings | Main-thread CPU, s | 0.13 (0.13-0.13) | 1.01 (1.01-1.09) |
| Settings | All Chrome CPU, s | 0.56 (0.50-0.60) | 3.69 (3.65-4.33) |
| Settings | Script heap after collection, bytes | 2,843,040 (2,829,212-2,843,192) | 36,090,576 (35,995,280-36,294,860) |
| Settings | Page nodes | 1,222 (1,222-1,222) | 1,966 (1,966-1,966) |
| A document with cards (T3 Code: a plan file in its Files panel) | Requests | 26 (26-26) | 266 (265-268) |
| A document with cards (T3 Code: a plan file in its Files panel) | HTTP bytes, HTTP only | 165,478 (165,477-165,489) | 4,011,684 (4,011,540-4,011,972) |
| A document with cards (T3 Code: a plan file in its Files panel) | Wire bytes | 184,926 (184,925-184,937) | 4,412,278 (4,410,631-4,412,297) |
| A document with cards (T3 Code: a plan file in its Files panel) | Script decoded, bytes | 371,785 (371,785-371,785) | 10,637,570 (10,637,570-10,637,570) |
| A document with cards (T3 Code: a plan file in its Files panel) | Main-thread CPU, s | 0.28 (0.28-0.29) | 2.60 (2.53-2.77) |
| A document with cards (T3 Code: a plan file in its Files panel) | All Chrome CPU, s | 1.01 (1.00-1.02) | 10.55 (10.26-11.57) |
| A document with cards (T3 Code: a plan file in its Files panel) | Script heap after collection, bytes | 5,467,224 (5,466,932-5,482,740) | 52,180,108 (52,134,996-52,416,552) |
| A document with cards (T3 Code: a plan file in its Files panel) | Page nodes | 2,822 (2,822-2,822) | 3,548 (3,548-3,548) |
| The same 155 KB document (T3 Code: in its Files panel) | Requests | 26 (26-26) | 268 (264-269) |
| The same 155 KB document (T3 Code: in its Files panel) | HTTP bytes, HTTP only | 165,478 (165,477-165,489) | 4,017,598 (4,017,022-4,017,742) |
| The same 155 KB document (T3 Code: in its Files panel) | Wire bytes | 184,926 (184,925-184,937) | 4,458,120 (4,457,591-4,458,716) |
| The same 155 KB document (T3 Code: in its Files panel) | Script decoded, bytes | 371,785 (371,785-371,785) | 10,650,454 (10,650,454-10,650,454) |
| The same 155 KB document (T3 Code: in its Files panel) | Main-thread CPU, s | 0.28 (0.28-0.29) | 2.52 (2.49-2.55) |
| The same 155 KB document (T3 Code: in its Files panel) | All Chrome CPU, s | 1.01 (1.00-1.02) | 10.13 (9.97-10.62) |
| The same 155 KB document (T3 Code: in its Files panel) | Script heap after collection, bytes | 5,467,224 (5,466,932-5,482,740) | 51,422,872 (51,384,248-51,533,796) |
| The same 155 KB document (T3 Code: in its Files panel) | Page nodes | 2,822 (2,822-2,822) | 3,508 (3,508-3,508) |

**The landing at rest and on return, and on a phone** (n=3; median with min-max; from the trial's
per-page tables; renderer CPU is left out, as the limits below say):

| Figure | The Symphony | T3 Code |
|---|---|---|
| Idle 60 s: main-thread CPU, s | 0.051 (0.029-0.059) | 0.185 (0.166-0.222) |
| Idle 60 s: all Chrome CPU, s | 0.48 (0.38-0.58) | 1.08 (1.07-1.30) |
| Idle 60 s: HTTP requests | 0 (0-7) | 5 (4-6) |
| Idle 60 s: WebSocket frames in | 13 (12-19) | 20 (18-22) |
| Idle 60 s: wire bytes | 37,153 (21,646-61,464) | 1,712 (879-2,417) |
| Return: requests | 21 (21-21) | 227 (226-229) |
| Return: cache hits | 15 (15-15) | 216 (216-216) |
| Return: HTTP bytes, HTTP only | 5,686 (5,676-5,686) | 12,128 (11,984-12,416) |
| Return: wire bytes | 6,199 (6,189-6,199) | 69,750 (51,170-72,236) |
| Return: main-thread CPU, s | 0.13 (0.12-0.14) | 1.50 (1.45-1.58) |
| Return: all Chrome CPU, s | 0.43 (0.38-0.57) | 3.57 (3.37-3.75) |
| Phone landing, 390 by 844: requests | 21 (21-21) | 230 (229-232) |
| Phone landing: HTTP bytes, HTTP only | 118,742 (118,733-118,753) | 3,678,536 (3,678,392-3,679,907) |
| Phone landing: wire bytes | 154,593 (154,501-161,530) | 3,851,695 (3,837,944-3,852,833) |
| Phone landing: main-thread CPU, s | 0.13 (0.12-0.14) | 1.23 (1.17-1.30) |
| Phone landing: script heap after collection, bytes | 2,808,044 (2,786,260-2,830,624) | 43,026,516 (42,882,824-43,359,880) |
| Phone landing: page nodes | 150 (150-150) | 1,694 (1,694-1,694) |

The per-page tables also hold the idle and repeat rows of the other pages, the long conversation
read to its start and a run of page-to-page moves in each client; the text uses none of them, and
they are not repeated here.

**Against the caps** (n=3 first visits; T3 Code's task-page row is its longest thread, the return
there n=4):

| Page | System | Cap | First visit, cap rule, min / median / max | x cap, cap rule | x cap, HTTP only | Return, cap rule, median | x 20,000, cap rule | x 20,000, HTTP only |
|---|---|---:|---|---:|---:|---:|---:|---:|
| Home | Symphony | 115,000 | 118,746 / 118,766 / 124,913 | 1.03 | 1.0 | 5,699 | 0.3 | 0.3 |
| Home | T3 Code | 115,000 | 3,893,987 / 3,963,726 / 3,974,403 | 34.5 | 32.0 | 276,896 | 13.8 | 0.6 |
| Board | Symphony | 150,000 | 174,432 / 174,640 / 176,208 | 1.16 | 1.0 | 31,491 | 1.6 | 0.8 |
| Board | T3 Code | 150,000 | 3,893,987 / 3,963,726 / 3,974,403 | 26.4 | 24.5 | 276,896 | 13.8 | 0.6 |
| A task's page | Symphony | 145,000 | 173,875 / 174,017 / 179,715 | 1.20 | 1.2 | 17,030 | 0.9 | 0.8 |
| A task's page | T3 Code | 145,000 | 4,523,876 / 4,530,348 / 4,558,261 | 31.2 | 25.3 | 265,056.5 | 13.3 | 0.6 |

The same visits: their returns' spread, the wire and the owner's 300,000 (cap rule unless named;
no WebAssembly request on any visit):

| Page | System | Return, cap rule, min / median / max | x 300,000, cap rule | Wire, first visit, min / median / max | Wire, return, min / median / max |
|---|---|---|---:|---|---|
| Home | Symphony | 5,689 / 5,699 / 5,699 | 0.4 | 154,488 / 154,508 / 160,652 | 6,189 / 6,199 / 6,199 |
| Home | T3 Code | 191,872 / 276,896 / 280,652 | 13.2 | 3,834,964 / 3,852,472 / 3,853,127 | 51,170 / 69,750 / 72,236 |
| Board | Symphony | 15,310 / 31,491 / 50,852 | 0.6 | 252,028 / 252,139 / 255,353 | 48,203 / 67,512 / 84,859 |
| Board | T3 Code | 191,872 / 276,896 / 280,652 | 13.2 | 3,834,964 / 3,852,472 / 3,853,127 | 51,170 / 69,750 / 72,236 |
| A task's page | Symphony | 16,734 / 17,030 / 30,001 | no owner cap | 239,993 / 240,133 / 245,834 | 35,068 / 35,363 / 48,336 |
| A task's page | T3 Code | 188,886 / 265,056.5 / 291,278 (n=4) | no owner cap | 3,873,092 / 3,873,921 / 3,876,937 | 50,566 / 69,054.5 / 70,525 (n=4) |

The owner's 300,000 covers `/` and `/tasks` only; a task's page's cap is 145,000. On the five
pages examined 22.4 to 24.8 % of T3 Code's 953 script files loaded; 212 of the landing's 215 are
the static closures of `main.tsx` and the `_chat` layout.

**Limits, all fifteen.** The Symphony was measured on its live, busy board and T3 Code on a quiet
copy with no running agents, so data, idle and repeat figures are not like for like. Two byte
measures are used and each is labelled: under the cap rule T3 Code's first visits are 26.4 to 34.5
times the first-visit caps, on HTTP bytes alone 24.5 to 32.0 times. T3 Code's return-visit overrun
(13.3 to 13.8 times, cap rule) is its WebSocket snapshot counted decoded: the HTTP part is 12,128
bytes (0.6x), the wire about 69,750 (3.5x). The owner's 300 KB applies to `/` and `/tasks`; the task
page's cap is 145,000. The Symphony's 1.03x, 1.16x and 1.20x were measured on live data and counted
until quiet, not at the test's ready point on its fixture, the board's first visit including 15 to
20 board reads and 19 to 26 KB of live WebSocket; the cause of the overrun is inferred, and no
fixture run was made. T3 Code was measured as a web client from its own server on the machine; in
its desktop app the bundle loads from disk, so the bytes matter in a browser, on this machine,
another one or a phone, while CPU, heap and node figures apply to both. The figures describe T3
Code's client as shipped, not a trimmed one. Renderer CPU is quoted only as a difference or not at all. T3 Code's
same-document figure includes booting the whole app and opening its Files panel; the Symphony's
page draws an outline and the first sections lazily. The Symphony's long conversation draws 4 to 5
times more page nodes than T3 Code's virtual list. T3 Code's repeat visits use more main-thread CPU
than its first on landing, settings and conversation, and about 10 % less on the two document views.
Wall-clock figures were taken on a loaded machine and are not compared. The ratios of the two whole builds
(T3 Code's 195.7 MB against the Symphony's 0.90 MB without source maps: 218x raw, 392x served) are
not per-page costs. The Symphony's pinned build `0c328571` was measured as
anatomy only. T3 Code's third navigation run went quiet early and was kept.

**Where its check and audits left it.** Each trial here went through the same review: a skeptic's
check (a second reader who held each statement against the raw data and listed what a document may
and may not say), then audits (a later reading against what the trial was asked), a repair of what
they found and a check of that repair. For this trial: the check allowed 15 statements and refused
28, and passed 29 pictures and marked 3 private, none used here; two audits both asked for a
repair; the repair was made; and its check passed after its own fixes.

### The kit-lift trial

**Method.** A scratch clone of the Symphony at `b28ecf796` received the kit as described under [the
build that was made](#the-build-that-was-made). Each changed client reached the budget test through
`SYMPHONY_UI_DIST`; the test and its caps ran unchanged, and it printed every page before its first
failed assertion. Each step ran 3 times, and the three logs of each step give byte-identical
figures; two more logs hold the meter check. R0's first run used the client the test built itself,
the other two the saved R0 build, with the same figures; R0's build equals the committed
distribution at `b28ecf796` in 50 of 51 files.

**The meter moves.** A comment does not move it, because the build strips comments; a live string
of 10,000 hex characters raised home from 113,959 to 120,449 (+6,490; the chunk it went into grew
6,489 at the stand-in's best-level gzip; n=1), and with it removed home returned to 113,959.

**R0 against the test's own comments.** Home 113,959 against the 112,551 recorded (+1,408), the
board 129,487 against about 124,956 implied when its cap was raised (+4,531), a task's page 144,202
against 142,175 (+2,027): the client's growth over 238 client commits since those comments.

**Every step without the whole utilities layer** (each figure minus 19,154, an upper bound on what
a narrower Tailwind scan could save; arithmetic, not a build):

| Step | Home | Board | A task's page |
|---|---:|---:|---:|
| R1 | 121,477 | 137,006 | 151,721 |
| R2 | 134,506 | 150,024 | 164,779 |
| R3 | 135,971 | 203,793 | 217,712 |
| R4 | 136,019 | 166,598 | 180,498 |

**Attribution.** Each file's gzip is allocated to its sources by each part's standalone gzip -9,
from one run; the parts' standalone sums are 3,000 to 6,253 below the measured totals. The board at
R3 splits into Tailwind's sheet 27,456 (utilities 19,154, tokens 5,939, base 1,472, other 891), Base
UI about 46,588, tailwind-merge 8,643, kit files 6,347, cva and clsx 505, icons 751 and the
Symphony's code 42,422; home at R3 holds Base UI 1,634 and kit files 2,589.

**Popups, computed and measured** (bytes at the first open at R4):

| Popup | Computed from the manifest (gzip -9 plus 205 assumed header bytes a file) | Measured by the probe (n=3, identical) |
|---|---:|---:|
| The board's select | 43,177 | 43,202 |
| A task page's select | 43,858 (counting a 681-byte file the page already holds; 43,177 without it) | 43,202 |
| The picture dialog on a task's page | 21,793 | 21,824 |
| The tooltip on home's kind, the panel kind loaded | 31,454 | 31,460, trigger forced visible |
| The picture dialog on home's kind | 27,446 | not measured |

The computed figures share chunks and are not added together.

**Other figures.** Prefetched at idle, outside the cap (n=3 each, identical): R0 30,882, R1 30,882,
R2 30,976, R3 94,268, R4 43,137. Opening the chat added 0 bytes at every step. CPU of the test
process, user / system seconds: R0 13.61-16.18 / 7.23-8.69, R4 11.20-14.19 / 5.33-6.73. The
one-minute load average at the 17 run starts was 68.83 to 231.67.

**Live inference** (a fixture difference added to client-cost's live cap-rule medians, home 118,766
and the board 174,640; not measured):

| Step | Home | Home with Inter's Latin file | Board | Board with Inter's Latin file |
|---|---:|---:|---:|---:|
| R3 | 159,932 | 208,188 | 268,100 | 316,356 |
| R4 | 159,980 | 208,236 | 230,905 | 279,161 |

On the fixture, with the font added, the largest figure is the R3 task page at 285,122.

**Not done.** No picture in the trial itself; no step R5 restyling a page in utilities; no swapped
control opened in a browser by the trial (the probe did that); no build where Tailwind scans only
the kit files used; the lint check not run on R3 or R4, so their sources were never linted,
unit-tested or type-checked; no check of how Tailwind's base layer changes the look at R1; no
recorded confirmation before the runs that the test writes nothing outside its folders.

**Limits, all seventeen.** Fixture figures from the Symphony's own budget test at `b28ecf796` with
T3 Code `ec128fa4f9`'s kit, n=3 a step, byte-identical runs. The controls were swapped mechanically
(every occurrence of the 17 searched tag names, plus listed chips, that had a kit counterpart, in
the kinds home, the board and the task page load or open; tabs, the attach input, panels and sheets,
skeletons and phase chips unchanged; no menu, popover, checkbox, switch or scroll area; no
behaviour, accessibility or look checked; the timeline's message select lost its arrow keys). The
Symphony's own CSS was left in place and no page restyled; nothing measures the cost of restyling
the rest beyond R1's figure. Tailwind scanned all 53 kit files (19,154 served bytes of utilities no
page uses); "every step over every cap" holds as built, and whatever Tailwind scans for home at
every step and every page from R3 on; without the whole utilities layer R2's board sits at 150,024,
24 over, too close to call on an apportioned figure. The 101,000 to 160,000 estimate is corrected
only for this swap set (8 Base UI parts, 751 bytes of icons) on these three pages. First-open bytes
from the manifest are computed, share chunks and are not additive (the probe measured four of them);
Node's gzip -9 differs from the gzip the test lists for the same files by −12 to +29 bytes a file.
Live figures are inference: a fixture difference added to medians counted until quiet, on another
build, with board reads and WebSocket the test would not count, and no Inter. The kit build loads no
Inter, which T3 Code's look loads, and every statement about the live pages carries the font. Four
rules were switched off or given up in the clone (the MIT-only licence rule from R2 on, React as the
only run-time dependency, one focus outline, popups as data), each a decision the trial does not
make. The clone is not a usable client (lint at R2 only: Biome 81 errors, 41 of 3,783 unit tests
failing, type check not reached). The meter check is n=1 each. R0 is above the figures the test's
comments record, the client's growth since. One commit each; nothing on keeping the kit in step with
T3 Code. Attribution is an apportionment of one run, the parts' own sums 3,000 to 6,253 below the
measured totals, and its 750-byte move from the Symphony's own CSS to the kit's tokens is an
artefact of matching selectors. The machine was loaded; no figure depends on the load. Idle prefetch
is outside the cap (R3 94,268 against R0's 30,882). The run logs hold the scratch folder's paths and
are cited only by their figures.

**Where its check and audits left it.** A skeptic's check of 41 statements (1 refuted, 7
overstated); two audits, both asking for a repair, the second agreeing and settling seven
contradictions between the trial's notes and its raw data; the repair, which wrote the account
these figures come from; and a check of the repair, which passed after its own fixes, one statement
reworded by the checker. One slip: early in the trial the key names of the npm configuration file
in the home folder were printed to the session with the values cut out; no key name or value is in
any saved file.

### The picture probe

**Method.** Two copies of the budget test's stand-in site (canned fixture data, no board, no
PostgreSQL, no Symphony server program) served R0 and R4, with a second small site giving a 200 by
200 test picture so the dialog had one to open. The site answers 404 for task costs, gates, tokens,
offer and diff, postponed and held documents, card owners and home's five lamp pictures, the same on
both steps. Ten views a step: home, the board, a task's page and a document in light and dark at
1440 by 900, and home and the board on a phone in light; one load each, all at the test's ready
condition (the first R0 phone-board visit timed out, and both R0 phone views were retaken). Each
swapped select and the dialog were visited twice a step, once per scheme. The first-open figures are
3 runs, a new profile each, as Chrome's encoded bytes (gzip body plus headers; a file from the cache
counts 0). 24 idle waits of 7.2 to 12.3 s (wall clock, loaded machine), 2.7 to 5.2 times as long as
an open, fetched nothing on either step. The tooltip was tried 8 times as built (5 waits for its
trigger that timed out, 3 Tab runs that never reached it), then with a probe style forcing its
trigger visible. With that style, R4's tooltip opened on hover (2 of 2) and on a first Tab visit
(3 of 3), not on a focus set by script (0 of 2) or a second Tab visit (0 of 3), and after Escape
the focus did not stay on its trigger; R0's opened on hover, on a focus set by script and on both
Tab visits, its focus staying on the trigger after Escape. The shared stylesheet of R1 to R4 is one
file of 240,900 bytes with the same hash at each step, in place of R0's 39,178-byte one; the other
11 stylesheets are byte-identical from R0 to R4. Only traffic in the page's own context was logged,
all of it to the local machine.
28 served files (the shell and shared scripts) were hash-checked against the builds and all match;
no stylesheet and no lazily loaded chunk was. The console showed only the 404s and no page error.
The document page's own swapped select was never opened.

**Limits, all eleven.** The stand-in site, not the owner's live pages, with the 404 parts absent or
broken in every picture; R4 only, one commit of each system, R1 to R3 not pictured; a mechanical
swap with no restyle, its look faults this swap's and not T3 Code's kit as T3 Code uses it; two
visits a control, three first-open and three keyboard runs, one load a view; headless Chrome on a
loaded machine, times wall clock on that machine, bytes as Chrome counts them (a file from the cache
counting 0); 28 files hash-checked; traffic outside the page's context not captured; no
accessibility check beyond Escape and focus return; the tooltip as built never opened, every tooltip
figure coming from the forced trigger, and why it opens on the first Tab visit and not the second
not established; R0's 0 bytes at an open follow the idle prefetch of its overlay and panel modules
on every load, while R4 prefetches its overlay but not the select, dialog or tooltip chunks; nothing
about first-visit bytes.

**Where its check and audit left it.** A skeptic's check of 36 statements (3 refuted, 10 overstated;
54 pictures checked, 6 of them named bad and none private); one audit, asking for a repair with no
new run; the repair, which wrote the corrected account every statement here comes from; and a check
of the repair, which passed after its own fixes, so the repair stands. No second audit exists.

### Figures from other trials and analyses

Borrowed figures, each with its owner's section: the fork-patch slice
([fork patch](merge-upstream-tracking.md#fork-patch)), its weekly merges
([the in-place replay](merge-upstream-tracking.md#the-in-place-replay)), the weekly touch counts
([seam stability](merge-upstream-tracking.md#seam-stability); fewest / most files changed in a week
269 / 943 for `apps/web`, 27 / 163 for client-runtime; counted only on files still present at the
last commit, `apps/web`'s median is 528.5 files), the one address
([the one-roof trial](merge-one-backend.md#the-one-roof-trial)), the shell's weekly growth
([the shell-drift probe](merge-rules-and-budgets.md#the-shell-drift-probe)), the diff panel
([diffs](../../product/analysis/merge-code-changes.md#how-it-was-measured)) and the settings pages
([settings](../../product/analysis/merge-settings.md#how-it-was-measured)); each was checked,
audited, repaired and its repair checked. The analyses of T3 Code's client as a base and of the
reverse direction, and of the backend's first stage, are counts read at the Symphony `b28ecf796`
and T3 Code `ec128fa4f9` (line
counts with blank lines and comments, without tests); their page judgements come from what exists
to reuse, not effort measured, and one page was built as a sample and no other. The four commit
counts marked "a recount" were made read-only in T3 Code's checkout with
`git log --since=2026-11-03 --format=%h ec128fa4f9 -- PATH | wc -l` for `apps/web/src/routes`,
`apps/web/src/components` without `ui`, `apps/web/src/state` (94) and `packages/client-runtime/src`;
git takes the day without a time as the current time of day, so the same command gives 2,111 for
the whole `apps/web/src` against the analysis's 2,122, and the recounts are comparable in shape,
not to the commit.

## Not established

Across all four: complete comparable jobs, native-screen parity, actual PWA/phone installation,
new host/client adapters, permissions across reconnect/revocation, port effort and ongoing merge
repair cost. No Orkas browser control port or Paperclip native-store target has been established.
The remaining gaps below belong to the historical T3/Symphony trials, with their original letters.

- No whole Symphony page was built in a fork of T3 Code and carried over weekly merges with the
  mend effort recorded; under A that is the first stage.
- No estimate in lines or days exists for A's 8 pages, for B's rebuilt chat, diff and settings, or
  for the fork's server answering the Symphony's routes under B or C; a first stage serving the
  Symphony's client through the fork with nothing redrawn was not sized.
- A light board entry inside T3 Code's build under 150,000 bytes is untested.
- No way back from retiring the Symphony's client was sized.
- No picture shows a Symphony page in T3 Code's shell beyond the fork-patch board slice; no page
  was restyled with the kit, and how a restyled kit would look is not known.
- The kit-built clone was never type-checked, and R3 and R4 were never linted or unit-tested;
  accessibility was not checked beyond Escape and focus return, nor the swapped controls'
  behaviour beyond 2 visits each.
- The cost of a narrow Tailwind scan; whether Inter loads off a Mac; whether `notices.sh` would
  refuse Inter.
- The owner's live pages with the kit: every live figure is an inference; and the Symphony's own
  caps on the fixture in the same run as the live figures.
- Signing in once or twice behind one address; what one origin does to writes (only reads were
  tried).
- Human time per merge.
