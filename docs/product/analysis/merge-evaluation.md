# Coding agents in T3 Code, Orkas, Symphony and Paperclip

Suppose an agent needs to fix a failing test. Who takes the work, where can you steer it,
and what makes the result ready to ship? The four apps give different answers.

**[Read the interactive report](merge-evaluation/presentation.html)** ·
**[Explore the feature graph](merge-feature-map/feature-map.html)** ·
**[Browse feature recommendations](merge-feature-map/feature-map.html?raw#v=recommendations)** ·
**[Open the complete offline HTML](merge-evaluation/merge-evaluation.html?raw)**

The presentation and offline edition retain the original naming options. The
[current naming shortlist](../../design/analysis/product-name.md) reflects the owner’s follow-up.

| App | How you give it the work | How you follow up |
| --- | --- | --- |
| **T3 Code** | Start a conversation in a repository thread. You can queue a follow-up or steer an active turn. | Inspect the diff and send the agent a comment attached to a particular line. [Chat and change review](merge-code-changes.md#commenting-on-a-change) |
| **Orkas** | Ask the Commander to handle the request or delegate it to a named specialist with saved instructions and tools. | Follow the work in the conversation’s run board. The specialist can serve another project, while the project keeps its own notes. [Orkas agents and work](projects-sessions-agents.md#orkas) |
| **Symphony** | Put the change on the project board. A session takes the executor role for that task. | Follow its shared thread, inspect checks bound to the submitted revision, and have an independent reviewer accept it or request changes. Project decisions live in the documents. [Symphony tasks and roles](projects-sessions-agents.md#the-symphony) |
| **Paperclip** | Assign a company issue to a person or a named agent. An agent can claim it for one run. | Follow the issue’s activity, approvals and recorded spending. The ledger distinguishes reported, estimated and unpriced use. [Paperclip work and decisions](paperclip-evaluation.md#work-decisions-and-memory-beside-the-other-three) |

The evaluation asks which of these four apps should own the work and which should provide the screens
people use. Those choices can differ. For example, a person could review a change in a T3-style diff
while Symphony records which commit they approved. The selected application authority is
**Symphony's Rust backend**, with selected T3 thread views and necessary interaction logic on an
owned session contract. The selected store is **C: authoritative SQLite for standalone factories,
PostgreSQL for shared factories**; a phone can use its local factory or a shared factory's API.
The thread migration keeps terminals initially. This selects neither T3's Node backend, full
protocol parity, the entire frontend shell nor all its features.
[Authority decision](../../engineering/analysis/merge-one-backend.md#merge-backend-authority)
· [Storage decision](../../operations/analysis/merge-store.md#merge-store)
· [Compare the four clients](../../engineering/analysis/merge-client.md#merge-client-workspace)

## First-release client recommendation

Keep **Symphony as the shell**: factory → task/root thread → independent review of the submitted
SHA, with an on-demand adapted T3 turn/diff/permission child and a return to the task. Personal
named-agent and fresh baseline chat are direct entries without a project; company approvals and
spend keep the selected company scope. Preserve Symphony's whole root screens; adapt selected
T3 components/interactions; redraw Orkas agent/context and Paperclip governance patterns. The
**complete T3 shell** is the named alternative if continuous coding and upstream runtime/stock-client
continuity dominate, after this same slice preserves grants, review, focus/reconnect and current
byte caps, or an explicit owner change to a conflicting constraint. This remains pending and
independent of the host choice.

[Pending workspace card](../../engineering/analysis/merge-client.md#merge-client-workspace) ·
[Authentic job comparisons](../../engineering/analysis/merge-client.md#authentic-screens-by-job) ·
[Proposed wide/phone UI — unimplemented](../../engineering/analysis/merge-client.md#proposed-first-workflow) ·
[Bounded pass/fail and rollback](../../engineering/analysis/merge-client.md#a-bounded-next-implementation-criterion)

| Evidence that changes the choice | Result and limit |
|---|---|
| Same small diff, fresh cache-off Chrome, cold open + expand, n=3 | Main-thread CPU 0.040 s Symphony / 0.490 s T3; T3 reopen 0.228 s, no new script. Richer rendering has a first-open cost. Same large file: T3 reaches line 19,999; Symphony reports a 256 KiB cutoff. |
| Same 155 KB document, desktop fresh Chrome, n=3 | Actual wire 184,926 / 4,458,120 bytes and main-thread CPU 0.28 / 2.52 s (Symphony/T3). T3 opens Files after boot; Symphony draws early sections lazily. |
| Landing return, n=3 | HTTP 5,686 / 12,128; actual wire 6,199 / 69,750; decoded-event cap rule 5,699 / 276,896 bytes. HTTP alone hides the snapshot charge; busy/quiet data differ. |
| Emulated 390 × 844 landing, n=3 | Actual wire 154,593 / 3,851,695 and main-thread CPU 0.13 / 1.23 s; unequal fixtures, no physical-phone latency claim. |
| Long thread and kit trade-offs | T3 1,885 nodes vs Symphony 9,424 on different transcripts. Mechanical kit board addition: +93,460 eager / +56,265 lazy-popup bytes, n=3 historical fixture runs. Favor virtualized turns and on-demand child imports. |
| Orkas local Electron startup | 10.41 / 4.61 median whole-process-tree CPU s, first/reused data, n=3 each, no model, blocked egress, loaded arm64 Mac. Different denominator from browser CPU/heap/transfer. |
| Paperclip pinned production build, three clean matching builds | Four entry-declared files: 5,836,991 raw / 1,635,659 per-file gzip-9 bytes; six including issue-detail preloads: 8,157,763 / 2,280,809. Static assets before API data, not browser transfer, phone load time or CPU. |
| Paperclip live issue trial | Cross-user status 3/3 by 30 s, comments to other user 3/3 by 20 s; own already-open screen 0/3 in a further ~5 s, reload recovered 1/1. Observation limits, not latency percentiles. |

The browser trials used Chrome 158 on a loaded shared host; the separate Paperclip production build was measured on 2026-12-05. Current **policy** caps remain home 115,500,
board 150,000, task 145,500 cold and 20,000 return; owner caps home/board 300,000 and 20,000 return.
Historical live until-quiet visits used different pins/caps/windows from the current fixture.
No budget is raised. The [client evidence](../../engineering/analysis/merge-client.md#decision-evidence)
holds exact pins, denominators, methods, heap figures, production reproduction and remaining gaps.
The Rust host is selected; the complete client shell, implementation validation and terminal
retirement remain separate. The report's client chapter
shows the same actual captures and proposed designs, with full-size views in the offline edition.

## Explore features

[Explore the feature graph](merge-feature-map/feature-map.html "symphony-interactive")

Expand the network to full screen. Begin with one of 11 neighborhoods. For example, open **Code and
workspaces**, then **Branches and worktrees**, then **Isolate concurrent work in Git worktrees**
to compare T3 Code, Orkas, Symphony and Paperclip. Zooming in reveals topics and then individual
feature concepts. Search jumps directly to a feature. Open an implementation to read its evidence
and recommendation. **Connections** shows the relationships recorded by source readers.
To find candidates to add, select **Missing** under **Symphony coverage** and **Adopt or adapt**
under **Recommendation**. Select one or more apps to narrow the results. Each matching feature
opens a comparison with the reasoning for each app’s recommendation. [Map guide](merge-feature-map.md#how-to-read-the-page)

### A four-app feature comparison

Open the Git worktree comparison to see which products isolate concurrent changes, how their
implementations differ, and the evidence behind each source record.

[Isolate concurrent work in Git worktrees](merge-feature-map/feature-map.html#v=card&f=f-8f2415ba59be "symphony-feature")

### Individual feature cards

Open a card to read what the feature does and see its evidence. Use **Copy Markdown** to put
the same feature and its current status in another Symphony document.

[Background thread notifications and announcements](merge-feature-map/feature-map.html#v=card&f=t3%3At3-web-shell.thread-notifications "symphony-feature")

[Project memory on the project page](merge-feature-map/feature-map.html#v=card&f=ork%3Amemory-reflection.project-memory-panel "symphony-feature")

[Task gates on the task page](merge-feature-map/feature-map.html#v=card&f=sym%3Asym-landing-gates.task-gates-view "symphony-feature")

[Reporting lines and chain of command](merge-feature-map/feature-map.html#v=card&f=pc%3Aagents-org.reporting-lines "symphony-feature")

## What to take from each app

The product assessment covers every mapped capability of T3 Code, Orkas, Symphony and
Paperclip. It considers 1,619 features people can use and 43 internal mechanisms. The strategy below
records the feature recommendations and decision dependencies as published on December 3, 2026.
The owner subsequently requested four-way choices for the host and client.
[Current decisions](#decisions-for-the-owner)

<!-- product-strategy:start -->

Independent review covers all 1,662 records.

### Product strategy

Give a person a fast place to explore a change, and give a team a durable account of the work it agreed to ship. Symphony's Rust backend is the selected application authority. Adapt selected T3 Code thread views and the interaction logic needed for messages, tools, questions, approvals and steering through a Rust-owned session contract. Storage is C: authoritative SQLite for a standalone factory and PostgreSQL for a shared factory; a phone can use its local factory offline or connect to a shared factory through its API. The T3 Node backend, full protocol parity, complete frontend shell and whole feature catalogue are outside this scope. The approved board-agent direction is A: open the agent's thread from its task to watch tools, answer questions, approve actions and steer it. Keep the terminal launcher for the initial stage; the thread migration is unimplemented. Use Symphony's project, task, document decision and revision-bound proofs for shared work. Link a thread to a task when its author asks to bring work onto the board. Preserve the original audience when linking, check the destination grant, and show the exact files or messages being shared. A private draft may exist before a board is chosen.

Paperclip contributes two especially valuable patterns: name the run before starting it, and record who must acknowledge or act on an outcome. Rebuild those patterns against board-specific membership. Orkas contributes the ability to inspect what a named worker knows, what it can use and which output came from its reply. Take these as interaction designs. The Orkas trial did not execute a model, and Paperclip's exercised runs used stubs. No evidence here warrants installing either product's whole runtime to obtain these behaviors.

The 21 reviewed studies cover 1,619 user-facing features and 43 internal mechanisms. Of the 1,662 decisions, 325 preserve a working contract, 245 take a behavior substantially as designed, 855 adapt it, 175 defer it pending evidence and 62 omit it. These counts describe individual choices. They do not estimate how much code can be reused. The agent-session study retains its original terminal recommendation as research history; the approved product direction is A.

The comparison starts with the commitments Symphony already makes to its users. Of its 360 user-facing features, 303 keep their contract and 57 need adaptation. None received defer or omit. Keeping the job can require replacing the implementation. For instance, Symphony's Mac host suppresses page notifications while its own sender writes to stderr. Keep the obligation to notify the right person, replace that delivery path with T3's working alerts, and suppress page delivery only after a selected sender can deliver the event. The distribution reflects the decision to preserve existing board and project obligations. It cannot establish that Symphony has the better implementation in every case.

#### 1. Establish ownership

Keep external sign-in, a board-specific grant and an attributable person or delegated run on every consequential action. Give two boards pointing at the same folder distinct members, tasks, settings and decision queues. Keep the project route and existing recipe names.

With two people, two boards and a paired device, check authorization on reads, writes, subscriptions, reconnect and revocation. Verify actor attribution comes from the authenticated request. In Paperclip's two-browser trial all 28 cross-company HTTP requests were refused, yet a nonmember instance administrator received company events in both checks. The evaluated app also accepted substituted activity attribution. Symphony separately exercised two fixture identities on loopback. After revocation it denied new requests in three of three checks for each identity; removal from a board and loss of decision power were tested separately. Whether an already open Symphony event feed ends was untested. [Access and revocation](merge-access-and-identity.md#taking-access-away) · [Paperclip trials](paperclip-evaluation.md#what-running-it-showed)

[Board people, groups and five powers](merge-feature-map/feature-map.html#v=card&f=sym%3Adesktop-identity-notices.board-people-powers "symphony-feature")

[Companies as tenants](merge-feature-map/feature-map.html#v=card&f=pc%3Apc-access-multiuser.company-tenancy "symphony-feature")

[One-time pairing links](merge-feature-map/feature-map.html#v=card&f=t3%3At3-auth-remote.pairing-links "symphony-feature")

#### 2. Deliver one change end to end

Try a T3 personal thread and line comment alongside a Symphony task claimed by a separate worker. Use a focused test at the submitted revision, independent review, and the repository's delivery receipt. Show task phase, live run step and pending document decision as separately named destinations. A personal thread can receive board work subject to its board powers.

Change the submitted head after a review, close a PR without merging, and deliver an addressed message after idle release. Check that the new head needs its own evidence, the closed PR leaves the task outstanding, and the intended worker receives the message once. A three-change trial exercised diff review. A released personal thread missed one addressed wake in a separate trial. [Changes and review](merge-code-changes.md) · [Agent hosting](merge-agent-sessions.md#merge-agent-hosting)

[Diff viewer](merge-feature-map/feature-map.html#v=card&f=t3%3At3-git-changes.diff-viewer "symphony-feature")

[Land delivered by a hosted pull request](merge-feature-map/feature-map.html#v=card&f=sym%3Asym-landing-gates.pr-delivery "symphony-feature")

[Task gates on the task page](merge-feature-map/feature-map.html#v=card&f=sym%3Asym-landing-gates.task-gates-view "symphony-feature")

#### 3. Test a representative product page and service boundary

Build the selected task-linked Codex thread slice against Symphony's Rust authority, adapting only the needed T3 frontend views and interaction logic. Keep board grants, independent review, document routes, focus, touch navigation, assets, stale-write recovery and plugin contributions. Preserve the terminal path during migration. Separately validate authoritative local SQLite, shared PostgreSQL, both engines' migrations and access to a shared factory through its API. The slice belongs to app/task-codex-thread and is not implemented by this report.

Historical fork-trial context and recommendation, retained with its original limits:

Record total and incremental cold transfer, repeat navigation, live message bytes and actual time to resolve conflicts as separate quantities. The three-visit cold HTTP medians were 3,678,392 bytes for the T3 landing and 118,753 for Symphony home. A small board slice touched 12 integration files and conflicted in four of four weekly merges. Neither result sizes all missing pages. Sixty-two rewritten SQL statements agreed on tested results; separately exercise concurrent claims, backups and the network owner for a multi-machine board. Keep the two-server boundary if it already satisfies the chosen objective. [Client measurement](../../engineering/analysis/merge-client.md) · [Weekly fork trial](../../engineering/analysis/merge-upstream-tracking.md) · [Store trial](../../operations/analysis/merge-store.md)

[One board database per repository, shared by all worktrees](merge-feature-map/feature-map.html#v=card&f=sym%3Aboard-store.repo-board-database "symphony-feature")

[First-visit, return-visit and distribution size budgets](merge-feature-map/feature-map.html#v=card&f=sym%3Asym-web.budgets "symphony-feature")

[Capability negotiation in both directions](merge-feature-map/feature-map.html#v=card&f=t3%3At3-wire-runtime.capability-negotiation "symphony-feature")

#### 4. Make interruptions and costs explainable

Keep board workers in independent terminals in the initial stage, then migrate roles to the approved T3 thread UI as recovery and permission requirements are proved. Borrow Paperclip's run-bound usage receipts, durable deadlines and delivery status, plus Symphony's task, role, round and separate cache-write counts. Surface the provider's quota separately from recorded task use. Give an operator a drain and show whether each worker continued, resumed or retried.

With at least six active board workers, restart the service while an approval and an addressed message are pending. Inspect process identity, side effects and receipt replay before migrating roles to threads. The sessions trial cut a build and its continuation repeated the work and approval (n=1); the native-workflow trial ended a workflow at shutdown (n=1). In the complement trial a message missed the idle agent and all 20 board commands required approval in Supervised mode. No board-launched agent has run as a T3 thread; recovery, idle delivery and the selected permission policy remain unproved migration requirements. In 11 matched stub scenarios Paperclip's opt-in CLI got whole totals onto the right task in ten, Symphony in seven. Symphony preserved separate cache writes in five comparable complete cases where Paperclip folded them into input. Both mishandled an unreleased task switch. Repeat with task switching, late usage and missing prices before using results for spending decisions. [Work continuity](merge-agent-sessions.md) · [Comparable token scenarios](paperclip-evaluation.md#cost-compare)

[Tokens recorded per agent, task, role and round](merge-feature-map/feature-map.html#v=card&f=sym%3Aboard-agents.token-usage "symphony-feature")

[Per-run usage and cost ledger](merge-feature-map/feature-map.html#v=card&f=pc%3Apc-costs-budgets.run-cost-ledger "symphony-feature")

[Steer a running turn](merge-feature-map/feature-map.html#v=card&f=t3%3At3-orch-exec.steering "symphony-feature")

#### 5. Add capabilities that depend on the first four stages

Expose reusable workers with inspectable instructions and run-limited grants. Add a shared attention list with a distinct action for each item. Let a person inspect a memory proposal or revised artifact at its origin. Offer enabled connectors and tools through an enforcing host. Keep a user's temporary preview, notes, unread marks and settings separate from shared policy and approved evidence.

Reassign one named worker across two boards, revoke its access mid-run and open the same thread as two people. Check grants, pins, drafts, prompts and receipts independently. Replay a plugin delivery twice and verify its effect once. Compare a proposed memory change with the previous project instructions on a later task. Two episode trials derived the same records from 86 closes; neither measured a future learning benefit. [Named workers and projects](projects-sessions-agents.md) · [Memory experiments](../../workflow/analysis/memory-layer.md)

[Named agent definition (agent.json)](merge-feature-map/feature-map.html#v=card&f=ork%3Aagents-commander.agent-spec "symphony-feature")

[Plugin manifest with declared capabilities](merge-feature-map/feature-map.html#v=card&f=pc%3Apc-plugins-mcp-tools.plugin-manifest-capabilities "symphony-feature")

[Dreams: closed work read on a count](merge-feature-map/feature-map.html#v=card&f=sym%3Aboard-core.dreams-on-a-count "symphony-feature")

#### Desktop host

The desktop choice follows the client and backend. A renamed local T3 Mac build is the first candidate on the fork path because it already carries the native bridge. Demonstrate two server windows, their origin boundaries and the pending count while windows are closed. The thin Mac host already supplies these behaviors and remains useful when the server renders its own pages. Both desktop options begin with a local unsigned build. Signing, installers and other platforms require a subsequent distribution decision. [Desktop tradeoffs](merge-desktop.md#merge-desktop-app)

[Electron desktop shell with sandboxed renderer](merge-feature-map/feature-map.html#v=card&f=t3%3Adesktop.electron-shell "symphony-feature")

[Mac app window per server](merge-feature-map/feature-map.html#v=card&f=sym%3Adesktop-identity-notices.mac-server-windows "symphony-feature")

#### Route each review to the record it can change

Keep documents addressable and revision-checked. Link a decision inbox to the actual document card, a workflow request to its waiting step and a reviewer to the exact submitted head. T3's enabled Workflows showed two waiting runs in one trial. Orkas to-do review offers no enforceable independent reviewer record. Neither is a reason to replace the project decision ledger.

[Card verdicts, comments and messages in documents](merge-feature-map/feature-map.html#v=card&f=sym%3Asym-web.card-verdicts "symphony-feature")

[Workflows page and run feed](merge-feature-map/feature-map.html#v=card&f=t3%3Aautomation-mcp.workflows-ui "symphony-feature")

#### Review changes to shared memory

Keep a project's reviewed instructions and counted improvement work. Borrow Orkas's visible memory panels and Paperclip's change proposals. Leave silently written shared memory out. The Orkas trial saved a local project entry but established no improvement in recall. Reusing a named agent should carry recognizable instructions, with fresh board grants on assignment.

[Project memory on the project page](merge-feature-map/feature-map.html#v=card&f=ork%3Amemory-reflection.project-memory-panel "symphony-feature")

[Dreams: closed work read on a count](merge-feature-map/feature-map.html#v=card&f=sym%3Aboard-core.dreams-on-a-count "symphony-feature")

#### Track attention separately from resolution

Design notifications around a recipient and an action. Use a working foreground or native sender, persist whether the person read an item, and resolve it at its owner. A native stub that only writes to stderr cannot justify suppressing a working page alert. Group repeated alerts without marking the decision answered.

[Background thread notifications and announcements](merge-feature-map/feature-map.html#v=card&f=t3%3At3-web-shell.thread-notifications "symphony-feature")

[Pages never notify inside the app](merge-feature-map/feature-map.html#v=card&f=sym%3Adesktop-identity-notices.page-notification-stub "symphony-feature")

#### Keep specialist production tools optional

Keep generated documents or media as revisioned task outputs, with a viewer and an accountable producing run. Meter expensive tools when enabled. Defer dedicated editing suites, trading workflows, hosted devices and vendor marketplaces until a specific project demonstrates demand, acceptable quality and an operator for the dependency. A no-model Orkas trial and a stub Paperclip trial establish neither output quality nor willingness to pay.

[Image generation tool for native agents](merge-feature-map/feature-map.html#v=card&f=pc%3Anative-runner.image-generation-tool "symphony-feature")

[ImageStudio agent](merge-feature-map/feature-map.html#v=card&f=ork%3Aconnectors-media-apps.image-studio "symphony-feature")

#### Enforce grants when a plugin runs

Keep project plugins behind the existing contribution boundary. Borrow Paperclip's host-enforced capability checks and T3's provider negotiation. Test an actual board or document navigator before betting the client on fork-supplied pages. Pult's source demonstrates a shelf entry, Markdown turns and replies. Mixed-version behavior, restore, cloud failover, native mobile ergonomics and ongoing fork maintenance each need their own evidence.

[Plugin manifest with declared capabilities](merge-feature-map/feature-map.html#v=card&f=pc%3Apc-plugins-mcp-tools.plugin-manifest-capabilities "symphony-feature")

[Plugin trait with 18 seams](merge-feature-map/feature-map.html#v=card&f=sym%3Aplugins-api.plugin-seams "symphony-feature")

#### Show where settings take effect

Preserve inspectable project policy, live board settings, device preferences and machine overrides. Show which writer owns a setting and what effective value reaches a run. Expose setup or recovery diagnostics without exposing credentials. Start with responsive board and review flows before committing to a native phone release.

[Per-machine overrides in symphony.local.toml](merge-feature-map/feature-map.html#v=card&f=sym%3Asym-gap-project-binary-resolution.local-settings-file "symphony-feature")

[Default permission mode](merge-feature-map/feature-map.html#v=card&f=t3%3Aweb-settings.permission-defaults "symphony-feature")

#### Decision order and current answers

The dependencies below follow the original 16-card decision table, whose recommendations and option letters remain history. Symphony's Rust backend is selected as the application authority. Storage is C: authoritative SQLite for standalone factories and PostgreSQL for shared factories, reached through their API. Board-agent hosting is approved as A: selected T3 thread UI and interaction logic opened from the task, with terminals kept during migration. The complete client shell remains open; use the current linked cards. Some answers remove a downstream choice entirely. [Owner's decision table](merge-evaluation.md#decisions-for-the-owner) These recommendations preserve prior decisions on external identity, board-specific membership, separate boards over one folder, independent reviews and counted project improvement work.

The original table groups six decisions as independent. merge-backend determines what an eventual single service means. product-concept-model determines whether a named agent can own one-off work. memory-lesson-home and memory-episode-written independently determine where a durable lesson and a derived episode belong. product-name selects a naming direction. orchestration-full-treatment selects further comparative studies.

In that table, merge-client-base, merge-store, merge-agent-hosting and paperclip-fusion follow the backend choice. The current answers select Rust authority, C storage and the thread UI direction; they do not select the complete client shell, permission policy, all providers or extent of Paperclip reuse. The first task-linked Codex slice remains implementation work in app/task-codex-thread. Comparable behavior in two clients does not establish interchangeable storage, process survival or grant semantics.

After the choices of concept model, backend and lesson home, orkas-fusion determines how heavily to depend on Orkas. Its visible profiles and memory editing can inform a design even if no upstream code is taken.

After the naming direction, role-names chooses the human-facing role terms. Keep stable task and eligibility contracts through any rename.

After the client and backend choices, merge-desktop-app, merge-fork-holding, merge-rules-kept and merge-page-budgets govern the desktop host, ownership of integration code, rules for downstream code and which bytes count. Measure the actual combined page before deciding that an incremental budget satisfies the owner's existing total-byte expectation.

### Domain comparisons

[Agent sessions](merge-feature-map/feature-map.html?raw#v=recommendations&dom=agent-sessions) · [Agents as roles](merge-feature-map/feature-map.html?raw#v=recommendations&dom=agent-roles) · [Knowledge and memory](merge-feature-map/feature-map.html?raw#v=recommendations&dom=knowledge-memory) · [Conversation](merge-feature-map/feature-map.html?raw#v=recommendations&dom=conversation) · [Work tracking](merge-feature-map/feature-map.html?raw#v=recommendations&dom=work-tracking) · [Review and decisions](merge-feature-map/feature-map.html?raw#v=recommendations&dom=review-decisions) · [Documents](merge-feature-map/feature-map.html?raw#v=recommendations&dom=documents) · [Code changes](merge-feature-map/feature-map.html?raw#v=recommendations&dom=code-changes) · [Verification](merge-feature-map/feature-map.html?raw#v=recommendations&dom=verification) · [Observability](merge-feature-map/feature-map.html?raw#v=recommendations&dom=observability) · [Settings](merge-feature-map/feature-map.html?raw#v=recommendations&dom=settings) · [Identity and access](merge-feature-map/feature-map.html?raw#v=recommendations&dom=identity-access) · [Notifications](merge-feature-map/feature-map.html?raw#v=recommendations&dom=notifications) · [Terminals and processes](merge-feature-map/feature-map.html?raw#v=recommendations&dom=terminals-processes) · [Projects and workspaces](merge-feature-map/feature-map.html?raw#v=recommendations&dom=projects-workspaces) · [Extensibility](merge-feature-map/feature-map.html?raw#v=recommendations&dom=extensibility) · [Platform shell](merge-feature-map/feature-map.html?raw#v=recommendations&dom=platform-shell) · [Persistence and sync](merge-feature-map/feature-map.html?raw#v=recommendations&dom=persistence-sync) · [Development infrastructure](merge-feature-map/feature-map.html?raw#v=recommendations&dom=dev-infrastructure) · [Content production](merge-feature-map/feature-map.html?raw#v=recommendations&dom=content-production) · [Other](merge-feature-map/feature-map.html?raw#v=recommendations&dom=other)

<!-- product-strategy:end -->

[Browse feature recommendations](merge-feature-map/feature-map.html#v=recommendations "symphony-interactive")

Filter by app, domain or decision. **Inventory** separates the 1,619 user features from the
43 underlying mechanisms. A selected feature shows the exact reviewed rationale, source
features, evidence and any recorded trade-off. **Review pending** means no accepted recommendation
has been published for that record; it is not an inferred verdict. Recommendations do not answer
the owner's decision cards.

## Read the presentation

[Read the interactive report](merge-evaluation/presentation.html "symphony-interactive")

## Evaluation

This evaluation compares the Symphony, T3 Code, Orkas and Paperclip at fixed commits, alongside a
survey of open-source orchestration projects. The 38 original documents included 16 decision cards.
The four codebases were evaluated without implementing a merge. The implementation plan is a
separate task; the selected direction below does not claim an implemented merge.

Symphony's Rust backend is the selected writable authority, preserving board grants, independent
review and commit-bound landing. Adapt selected T3 React components/views to an owned task/thread
API with a turn/permission/resume worker adapter; this does not promise T3's full wire or select
a client shell. Take durable agents/scoped memory from Orkas and governance/approvals/cost
behaviors from Paperclip. The T3 Node backend, full protocol parity, complete frontend shell and
whole feature catalogue are outside the selected thread scope. The earlier T3-host alternative
remains research history. Start with a task-linked Codex session, live messages, tool activity and
human responses or approvals; `app/task-codex-thread` owns implementation. No merged slice is proved.
[Backend decision](../../engineering/analysis/merge-one-backend.md#merge-backend-authority)

The selected storage answer is C: a standalone factory owns its tasks, agents, approvals and tool
receipts in SQLite; a shared factory owns its data in PostgreSQL. A phone can run its own factory
offline or connect to a shared factory through its API. Today's board still uses PostgreSQL;
the SQLite port, both engines' migrations and shared-factory API remain implementation work.
[Store decision](../../operations/analysis/merge-store.md#merge-store)

For the client, recommend Symphony as the first-release shell: factory task/root thread and
revision-bound review, with an on-demand adapted T3 turn/diff/permission child and return to the
task. Keep named-agent and fresh personal chat directly reachable without a project, and scope
company approvals/spend separately. Orkas informs agent/context interactions; Paperclip informs
company governance. The complete T3 shell is the alternative if continuous coding and upstream
runtime/stock-client continuity dominate, after the same slice preserves grants, independent SHA
review, focus/reconnect and current byte caps, or the owner explicitly changes a conflicting
constraint. The proposed next step is that one bounded workflow, not a four-way pilot; the
client card remains pending and independent of the host choice.
[Client decision](../../engineering/analysis/merge-client.md#merge-client-workspace)

Board agents will use T3 Code threads under the approved A direction. Open an agent’s thread from
its task to see tool activity, answer questions, approve actions and steer the agent. The initial
stage keeps the terminal launcher; moving agents into threads requires recovery and permission
work that has not been implemented or proved. In the sessions trial a server stop cut a build,
then a continuation repeated the build and its approval; a second shutdown trial ended a workflow.
In the complement trial an addressed board message missed the agent after idle release, and all
20 board commands required approval in Supervised mode. Symphony’s terminals outlive a server
reload by source reading. These findings set migration requirements for A.
[Agent sessions and harnesses](merge-agent-sessions.md#merge-agent-hosting)

## Validation and retained alternatives

The original authority proposal retained the following comparator; it is not the selected
implementation path or authorization to replace Rust authority.

Trigger a T3 comparator if the pinned UI adaptation needs T3's application runtime or fails the
permission, independent-review or write/recovery checks, or stock upstream client fidelity is
mandatory. Repeat the same disposable task/child/commit slice with T3 as public authority and
one authenticated Rust helper. Both must preserve grants, stamps and data across an update.
If both pass, compare observed glue/checkpoint repairs against the owner's release priority;
if neither passes, keep the current system. Neither full integration has run. The one-page T3
replay met 9/10/9/7 conflicting files over four updates; all four copied databases required a
ledger-row deletion before migration, without server starts, not a safe production procedure.
[Proposed slice and reversal](../../engineering/analysis/merge-one-backend.md#the-choice)

For the approved board-thread direction, a migration check still needs six or more board agents
to continue across a server restart without repeating work or approvals, receive addressed
messages after idle release and apply the selected permission policy. No such trial has run.
[Agent sessions and harnesses](merge-agent-sessions.md#merge-agent-hosting)

A Rust fork has already declared branches for 257 of T3 Code’s 267 RPC names, including 33 of 34
streams. At least 47 unary branches return a fixed value or error directly, and the launcher retains the
Node server as a fallback. A trial with the unmodified client could change the case for reimplementing
the server.
[The Rust fork](../../engineering/analysis/merge-one-backend.md#how-far-a-rust-fork-carries-the-wire)

Pult’s fork exposes a shelf entry, Markdown turns and replies to a server extension. That could
carry a decision inbox. A trial rendering the task board and document navigator would be needed
to establish a broader extension point. Its upstream instructions prescribe an import and an
independent review. The recurring cost of that procedure remains unmeasured. [The client extension](../../engineering/analysis/merge-client.md#a-page-supplied-by-a-fork-extension)
and [the upstream procedure](../../engineering/analysis/merge-upstream-tracking.md#how-close-other-forks-are-to-their-upstream).

## The questions

| Question | Finding | Evidence |
|---|---|---|
| What desktop app does T3 Code bring? | T3 Code has an Electron app for macOS, Windows and Linux, with installers and an updater. The recommended renamed app would initially be built for the owner’s Mac. | [The desktop app](merge-desktop.md) |
| How mature is the interface, and what needs redesigning? | T3 Code has 49 shared controls and 61 theme colour roles. The Symphony has six controls of its own. Those counts and 18 comparison pictures support a design review. Of 14 Symphony surfaces, three could use a T3 Code surface with additions, eight have a partial counterpart, and home, the board and runs need new surfaces. | [A redesign in T3 Code's language](../../design/analysis/merge-redesign.md) |
| How would people use chat and threads with agents? | A person can watch a T3 Code agent work, answer it, approve actions and stop it in the thread. A Symphony task has a conversation shared by the owner and its agents, with each live agent in a terminal. | [Threads and chat](merge-threads-and-chat.md) |
| How do people review and deliver a change? | On three generated changes, T3 Code showed a split diff, syntax colours, renames and line comments. The Symphony’s landing workflow merges a task after its required proofs stand. | [Diffs, git and pull requests](merge-code-changes.md) |
| Which harnesses can run? | T3 Code hosts Claude Code and Codex in threads. The Symphony launches Claude Code, Codex and, when a project enables it, Pi. Board-agent restart behavior matters to the hosting choice. | [Agent sessions and harnesses](merge-agent-sessions.md) |
| How many settings are there, and where do they live? | T3 Code declares 315 settings and the Symphony inventory counts 209 entries. Eleven purposes, including default model and theme, appear in both. T3 Code emphasizes device or environment settings. The Symphony keeps most project policy in a committed file. | [Settings](merge-settings.md) |
| Which parts of the board, ledger, document navigation and decision queue does T3 Code cover? | T3 Code displays tracker-owned issues, retains answers within a workflow run and browses Markdown files. With Workflows enabled, its Needs you queue showed two runs waiting for input in one trial. The Symphony owns project-board tasks, commits dated decision verdicts and presents documents and pending decisions to the owner. | [The feature map](merge-feature-map.md) |
| What backend and database does each system use? | T3 Code’s TypeScript server runs on Node with state in SQLite. Some command-line operations also write the same file. Symphony’s Rust server and board commands open PostgreSQL independently. | [The two architectures](../../engineering/analysis/merge-architectures.md) |
| Could the board switch to SQLite? | C is selected: authoritative SQLite for a standalone factory and PostgreSQL for a shared factory, reached through its API. A trial rewrote 62 statements and matched answers on the tested workload; it did not implement the Rust board port or migrations. | [The store](../../operations/analysis/merge-store.md) |
| Which options end with one backend? | Symphony's Rust backend is selected as the application authority, with selected T3 thread views and necessary interaction logic on an owned session API. The T3 Node backend and full protocol parity are outside this scope. Orkas and Paperclip contribute behaviors; the integration remains unimplemented. | [Authority decision](../../engineering/analysis/merge-one-backend.md#merge-backend-authority) |
| Can the merged product reuse T3 Code’s client and components? | A trial compiled 46 T3 controls and seven helpers in Symphony. A separate trial carried a board slice in T3’s client through four weekly merges and met conflicts each week. Recommend Symphony root plus an on-demand adapted T3 coding child, direct personal chat and scoped company approvals; the complete T3 shell is conditional on priority, interaction and budget evidence. | [First client workflow](../../engineering/analysis/merge-client.md#merge-client-workspace) |
| Can an agent take upstream updates and still override modules? | Under the scoped Symphony proposal, pin selected T3 files and have agents propose updates with behavior/data checks; automated compatibility is unproved. A T3 host instead merges vendor server/client changes and repairs its board integration. The retained one-page replay conflicted every week; no full integration maintenance cost was measured. | [Keeping up with upstream](../../engineering/analysis/merge-upstream-tracking.md) |
| Which factory names and roles deserve consideration? | The current proposal is to compare Clattermill with Humming Factory, keeping Symphony as the working name. No name is chosen or cleared. Choosing a naming direction and choosing the word for the orchestrator are separate decisions. | [The product's name](../../design/analysis/product-name.md) |
| What would lessons, episodes and dreams change? | A dream is a board-scheduled task that reviews past work directly from board records. A lesson can become a reviewed change to the file it concerns. Two trials derived the same episodes from 86 closed tasks. Their effect on a later dream remains unmeasured. | [The decision and memory layer](../../workflow/analysis/memory-layer.md) |
| How do factories, task conversations and named agents fit? | The current direction makes a board task and its root thread one work object, with personal or company-managed agents assigned across factories. Named-agent and fresh baseline chat need no project or task. Visiting-agent availability is still a choice. | [Factories, task roots and agents](projects-sessions-agents.md#factory-task-threads) |
| Which permissions and work stages should be shared? | The model separates what someone may do in a project from the stages a piece of work follows. The Symphony has project powers and delivery gates. Orkas has persistent agent instructions. T3 Code has session permission modes. | [Permissions and pipelines](permissions-and-pipelines.md) |
| What would Orkas add? | Its named-agent and automation modules depend on the model runner or conversation bus. The evaluation recommends using it as a source of design examples. Rebuilding those capabilities elsewhere has no estimate. | [Orkas as a third system](orkas-evaluation.md) |
| Can T3 Code run Ultracode, and what differs from Claude Code? | T3 Code switches on Claude Code’s native Ultracode behavior. The thread gives a person less control over a running workflow, its lasting permissions and terminal-only commands. T3 Code’s own beta Workflows run separately. | [Claude Code inside T3 Code](merge-claude-code-parity.md) |
| Could pi, oh-my-pi or ACP join the client and backend? | A T3 Code thread drove pi using pi’s protocol. Six Claude packages tried in oh-my-pi failed to complete the stub prompt as published. The proposed harness and ACP joins between Symphony and T3 Code remain unbuilt. | [Harnesses as the seam: pi, oh-my-pi and the Agent Client Protocol](../../engineering/analysis/merge-harness-seam.md) |
| Can several people use one Paperclip instance? | First start is locally trusted. In authenticated mode, two browsers on one Mac saw a status change without reloading in all three trials. A nonmember instance administrator received company events in both checks, even though all 28 cross-company HTTP requests were refused. | [Paperclip as a fourth system](paperclip-evaluation.md) |
| Is Paperclip’s per-task count better? | On eleven fixed scenarios played the same way, Paperclip’s explicitly selected older command-line path assigned the full token total to the right task in ten cases and the Symphony in seven. On the seven where both totals were complete, Symphony kept all four token categories separate in seven cases and Paperclip in two. | [Paperclip as a fourth system](paperclip-evaluation.md) |
| What does role-based agent usage change? | Work can go to a named agent or a person. Five agents each received 29 permission probes on a local-trusted board using the older command-line driver. One probe type varied by role. Source also shows role filters on queue claims and skills. | [Paperclip as a fourth system](paperclip-evaluation.md) |
| Does Paperclip run in cloud infrastructure out of the box? | An authenticated instance ran from source on one Mac against a separate PostgreSQL. The repository supplies container and cloud deployment files. Their production behavior was assessed from the files alone. | [Paperclip as a fourth system](paperclip-evaluation.md) |
| Which other orchestration projects deserve a full evaluation? | Within the original smaller shortlist, Kandev and Codeg come first for a possible product trial: both describe their own product, show representative screens and have GitHub interest as a proxy for adoption. The December 3 panel’s nine technical candidates and votes remain dated source evidence. No trial is commissioned. | [The current shortlist and its evidence](orchestration-landscape.md) |

Kandev shows its staged task board; Codeg shows its agent picker and mobile workspace. Hold Almeida
for source ideas until a fork-specific demonstration is available: its assistants guide is its own,
but its README and marketing picture point back to upstream. Codecast is conditional on line-level
review and attribution; its screen uses a documented fixture. t3o stays ideas-only: its README
describes the board, while its hero is inherited and its separate board picture is a design prototype.
[Pinned descriptions and screens](orchestration-landscape.md) · [The saved decision](orchestration-landscape.md#the-choice)

## Decisions for the owner

Board-agent hosting is A: open the agent’s T3 Code thread from its task, watch tools, answer
questions, approve actions and steer it. Terminals carry the initial stage. Recovery and
permission behavior remain unproved migration requirements. Symphony's Rust backend is the
selected authority. Storage is C: authoritative SQLite for standalone factories and PostgreSQL
for shared factories; phones may connect through a shared factory's API. Selected T3 thread views
and interaction logic do not select its Node backend, full wire, complete shell or all its features.
The first task-linked Codex slice belongs to `app/task-codex-thread`; implementation is outstanding.
The complete client shell remains open. Both earlier rejected backend cards remain history.
[Authority decision and history](../../engineering/analysis/merge-one-backend.md#merge-backend-authority)
· [Storage decision](../../operations/analysis/merge-store.md#merge-store)
· [Which app should supply the main interface?](../../engineering/analysis/merge-client.md#merge-client-workspace)

The concept direction combines factories, task/root conversations and durable named agents.
Its current question is [visiting-agent availability](projects-sessions-agents.md#factory-task-threads),
independent of host or client. The old product-concept-model links and letters below are historical.
The backend, store and agent-hosting rows preserve the submitted recommendations; the current
answers are Rust authority, C storage and A thread hosting on their linked cards.

### Original decision order, December 3, 2026

The backend, concept model, two memory decisions and naming direction can be considered independently.
The client follows the backend. The choices of fork layout, rules and page budgets then depend on the
selected client and backend. The Paperclip decision follows the backend. The choice of further studies
can be made now. Deciding to replace a particular component would make some of the 27 candidates that
qualify only as rivals more relevant. Each is linked to the owner choice that would justify a closer
look.
[The candidates and their votes](orchestration-landscape.md#projects-that-could-be-evaluated-in-full)

![Decision order for 16 cards. A filled dot marks a direct prerequisite. Six cards can be answered independently.](merge-evaluation/card-order.svg)

[Open the decision diagram at full size](merge-evaluation/card-order.svg). The table gives each
direct prerequisite and the answers that would remove a subsequent choice. The diagram retains
the original product-name recommendation. The table reflects its rejection and follow-up.

| Card | Question | Recommended answer | After | Other answers that remove this choice |
|---|---|---|---|---|
| [merge-backend](../../engineering/analysis/merge-one-backend.md#merge-backend) | Which server will run the merged product? | A · T3 Code's server, by a staged port | Independent | — |
| [product-concept-model](projects-sessions-agents.md#product-concept-model) | How do projects, one-off sessions and named agents relate? | B · Projects and named agents | Independent | — |
| [memory-lesson-home](../../workflow/analysis/memory-layer.md#memory-lesson-home) | Where should a lesson live? | A · A reviewed change to the file it concerns, as today | Independent | — |
| [memory-episode-written](../../workflow/analysis/memory-layer.md#memory-episode-written) | Should closing a task create an episode? | A · No episode stored, as now | Independent | — |
| [product-name](../../design/analysis/product-name-decision-record.md#product-name) | Which direction should the name take? | Rejected · Compare Clattermill and Humming Factory | Independent | — |
| [merge-client-base](../../engineering/analysis/merge-client.md#merge-client-base) | Which client should draw the pages? | A · T3 Code's client, page by page | merge-backend | merge-backend is D |
| [merge-store](../../operations/analysis/merge-store.md#merge-store) | Which database engine should hold the board? | A · PostgreSQL, as today | merge-backend | — |
| [merge-agent-hosting](merge-agent-sessions.md#merge-agent-hosting) | Where should agents staffed by the board run? | B · Board agents in terminals | merge-backend | merge-backend is D |
| [paperclip-fusion](paperclip-evaluation.md#paperclip-fusion) | What should be taken from Paperclip? | B · Its ideas, built anew | merge-backend | — |
| [orkas-fusion](orkas-evaluation.md#orkas-fusion) | What should be taken from Orkas? | C · Orkas as a reference only | product-concept-model, merge-backend, memory-lesson-home | merge-backend is B, C or D |
| [role-names](../../design/analysis/product-role-names.md#role-names) | Which words should identify the roles? | B · A plain word for orchestrator | product-name | — |
| [merge-desktop-app](merge-desktop.md#merge-desktop-app) | Which desktop app should ship? | A · T3 Code's app, renamed | merge-client-base, merge-backend | merge-backend is B, C or D, or merge-client-base is B |
| [merge-fork-holding](../../engineering/analysis/merge-upstream-tracking.md#merge-fork-holding) | Where should a fork keep product-specific code? | B · Own modules, thin hooks | merge-backend, merge-client-base | merge-backend is D, or if it is B or C and merge-client-base is B or C |
| [merge-rules-kept](../../engineering/analysis/merge-rules-and-budgets.md#merge-rules-kept) | Which code should the Symphony’s rules govern? | B · The rules bind the product's own code | merge-backend, merge-client-base | merge-backend is D, or if it is B or C and merge-client-base is B or C |
| [merge-page-budgets](../../engineering/analysis/merge-rules-and-budgets.md#merge-page-budgets) | Which bytes should the page limits count? | B · Only what the product adds | merge-client-base, merge-backend | merge-client-base is B or C, or merge-backend is D |
| [orchestration-full-treatment](orchestration-landscape.md#orchestration-full-treatment) | Which other projects should receive a full evaluation? | C · almeidagabriel01/t3code, kdlbs/kandev and spacering-net/codeg, or the subset named by the owner | Independent | — |

## The documents

The feature map compares the four systems by capability. The architecture diagrams show the processes,
stores and protocols behind them. The comparisons give the method, results and limitations for each
trial. The [four-system feature map](merge-feature-map.md) covers 1,619 features, with 2,266 links
between systems and 2,241 within them. Its interactive page lets a reader inspect an individual feature
and follow each relation to the feature at the other end.

### Product

- [Remote access and identity](merge-access-and-identity.md). Who can reach each system, how a device or a person is admitted, what must be hosted.
- [Agent sessions and harnesses](merge-agent-sessions.md). How each system starts, hears, steers, stops and resumes a coding agent, run for real.
- [Claude Code inside T3 Code](merge-claude-code-parity.md). How T3 Code runs Claude Code's own workflows and what else of Claude Code it carries or loses, feature by feature.
- [Diffs, git and pull requests](merge-code-changes.md). How a change is read, committed and delivered in each system.
- [The desktop app](merge-desktop.md). What each desktop app is, and what building and shipping it takes.
- [The feature map](merge-feature-map.md). The graph and area tables for the four systems.
- [Notices](merge-notices.md). Which events tell a person, through what, in each system.
- [Settings](merge-settings.md). What a person can set in each system, where it is kept and how it is shown.
- [Threads and chat](merge-threads-and-chat.md). The conversation with an agent in each system.
- [Orkas as a third system](orkas-evaluation.md). What Orkas is, how it is built, what running it showed, what its licence asks, and what of it could be fused.
- [Paperclip as a fourth system](paperclip-evaluation.md). People, cost by task, agent roles and deployment.
- [Permissions and pipelines](permissions-and-pipelines.md). What projects, sessions and named agents would share.
- [Projects, chat sessions and named agents](projects-sessions-agents.md). The concepts each system has for a project, an ad-hoc session and an agent with a role, and the ways one product could hold all three.
- [Other projects for orchestrating agents](orchestration-landscape.md). The survey, its selection standard and its candidates.
- [Boards for coding agents](orchestration-landscape-boards.md). How tickets, roles and approval stages connect to a coding agent.
- [Agent companies and teams](orchestration-landscape-companies.md). How one service assigns people, agents, budgets and shared work.
- [Coding sessions and workspaces](orchestration-landscape-sessions.md). How a workbench runs harnesses, threads and change review.
- [Software factories](orchestration-landscape-factories.md). How projects express a pipeline, check a stage and hand work to the next one.
- [Named agents](orchestration-landscape-named-agents.md). How an agent keeps its instructions, role and identity across requests.
- [Memory and learning](orchestration-landscape-memory.md). How lessons and decisions are recorded, challenged and retrieved.
- [Orchestration frameworks](orchestration-landscape-frameworks.md). What reusable workflow and agent engines provide to a product built on top.
- [Cloud execution](orchestration-landscape-cloud.md). How remote runners, isolation and costs are tied to work.
- [Forks of the compared systems](orchestration-landscape-forks.md). Which upstream commits a fork retains, what it adds and how it compares on each owner need.
- [Ideas by need](orchestration-landscape-ideas.md). Which designs could be taken from a source reading, with the project and file for each.
- [Projects left out](orchestration-landscape-left-out.md). Why an edition, licence declaration, rename or activity check put a name outside the tables.

### Engineering

- [The two architectures](../../engineering/analysis/merge-architectures.md). Each system's processes, stores, wire, clients, agent path and extension points, with diagrams.
- [The client](../../engineering/analysis/merge-client.md). Compare all four main interfaces and their reusable screens, the two-client browser measurements, and what each choice would entail on a phone.
- [Harnesses as the seam: pi, oh-my-pi and the Agent Client Protocol](../../engineering/analysis/merge-harness-seam.md). Whether T3 Code works with pi and oh-my-pi, what a TypeScript extension of pi can carry, what Claude under pi is, and whether such a harness or the protocol could join the Symphony's backend to T3 Code's client.
- [One backend](../../engineering/analysis/merge-one-backend.md). Symphony authority with selected T3 UI, a conditional T3 alternative, and one reversible proposed slice; retained four-host evidence and device delivery paths.
- [Rules and budgets in a merged product](../../engineering/analysis/merge-rules-and-budgets.md). Which of the Symphony's standing rules and size budgets T3 Code's code meets, and what holding them would take.
- [Keeping up with upstream](../../engineering/analysis/merge-upstream-tracking.md). T3 Code's rate of change, how steady the places an integration touches are, the replay trials, and the ways to hold a fork.

### Operations

- [Licence, marks and what a fork owes](../../operations/analysis/merge-licence-and-marks.md). The text of T3 Code’s licence and trademark policy, third-party terms and the services upstream operates.
- [What a merge must carry over](../../operations/analysis/merge-migration.md). What present users of the Symphony depend on (the consuming project, the agents, the live state) and what each way of merging keeps or breaks.
- [The store](../../operations/analysis/merge-store.md). What each system keeps and in what, what the board needs of PostgreSQL, and whether SQLite could carry it, by trial.

### Design

- [A redesign in T3 Code's language](../../design/analysis/merge-redesign.md). Each surface of the Symphony beside T3 Code's nearest surface, and what a redesign would change.
- [The product's name](../../design/analysis/product-name.md). The current shortlist and links to the separate role wording decision and the naming evidence.

### Workflow

- [The decision and memory layer](../../workflow/analysis/memory-layer.md). Decisions, rules, lessons and episodes.

## How it was measured

The Symphony was read at `b28ecf796` and checked again at `b67d872b2`. Figures measured at the first
commit retain that date. The other system revisions were T3 Code `ec128fa4f9`, Orkas `ac61f61801`
and Paperclip `7636441c46`. The linked studies distinguish source reading, execution, counts and
estimates. [Feature map](merge-feature-map.md) and [Paperclip](paperclip-evaluation.md)

The map links features across systems from readings of both ends. A relation is a reader’s judgment
about what the features do and whether both models could coexist. A count of links cannot settle a
product choice. The map explains how readers disagreed and how the samples were checked.
[The feature map](merge-feature-map.md)

The trials replayed upstream changes over sample forks, measured client and server costs, compared
stores on the board’s workload and sent fixed token scenarios through agent runners. Counts and
bytes are reported with sample sizes. Wall-clock timings came from one heavily loaded machine.
The study has 49 evidence units with a check, including the separate comparison of the two cost
trials. The folder that records Paperclip’s repository identity holds metadata alone and is
excluded. Across the four-system work, 106 first-audit records gave a standard verdict: 88 called
for repair, 14 accepted the result with stated limits, and four called for a partial rerun.
The record contains 91 repairs paired with 91 checks, eight checks on restored evidence, and 28
reconciliations paired with 28 checks. The six source rechecks of the Paperclip document covered
one 938-line snapshot in slices. One reviewer identified 25 findings and a different reader
checked the revised document and diagrams.

The survey had separate audits of the search, fork measurements, catalogue rows, source readings,
panel votes and final synthesis. The whole-survey critic compared all 138 ballots with the two
interpretations and checked the 95 incoming source accounts against the challenges to those accounts.
The source audit examined 113 distinct accounts. A further check of 20 older accounts brought
that total to 133. In one group, two partial clones
fetched objects during an attempted reproduction. All 24 diff results from that check were
discarded. The retained fork measurements document their original provenance. The separate checks
of implementation claims compared the source files byte for byte.
[Survey methods and limits](orchestration-landscape.md#how-it-was-measured)

Symphony test writes used scratch boards and private ports. The episode trial read 86 closed tasks
through the live server. Most T3 Code server trials used private data folders with the account’s regular
home directory. Startup checks read the account’s agent setup and invoked installed agent programs. One
trial printed package-manager configuration key names with values removed. A browser probe used the
machine’s Claude sign-in for a model turn and a title request. The larger concurrency trial made 1,039
model requests at a reported cost of US$1.548. Its 231 threads each produced a session file in the
account’s Claude folder, as inferred from the harness behavior. An earlier check also created an Astro
preference file and may have sent one anonymous telemetry event.
[Memory evidence](../../workflow/analysis/memory-layer.md) and [agent sessions](merge-agent-sessions.md)

Paperclip ran from TypeScript source through tsx on macOS arm64 with stub responses. The trials
exercised no real model, provider account, container, production start or real cloud deployment. The
two-person trial used two browsers on one machine. There was no corresponding live two-person trial
of the Symphony. [Paperclip](paperclip-evaluation.md) and [remote access](merge-access-and-identity.md)

The survey examined public code and default-branch histories. A code reading describes what exists at
the checked commit. For measured forks it also records the shared history and how much each side added.
At the time of panel selection the nine families held 1,810 projects, including 305 read in source. A
later package-catalogue search added two README leads, GNHF in factories and Every Code in session
managers. The final catalogue has 1,812 projects, including 305 source readings and 1,507 catalogue
entries based on READMEs or list descriptions. The separate check of 21 forks initially set aside
recovered ten documented ideas. Of 305 public default heads asked for on December 3, 206 matched the
source reading, 98 had moved and one gave no answer. A targeted second look at 12 accounts outside the
panel found 11 plausible rivals for one part. They did not receive panel votes. The two lists describe
the 46 groups that reached the panel. A fork’s distance counts commits by ancestry. It does not measure
whether equivalent changes arrived under another hash or whether a documented update procedure ran.
[The orchestration survey](orchestration-landscape.md)

## What remains uncertain

The backend, client, store, desktop and agent-hosting options have no measured duration in
agent-days. A one-page fork and four weekly merges do not determine the cost of maintaining a
complete product. The session comparison used short tasks and inexpensive models. The higher
concurrency trial used one provider and model, through 25 threads on one machine. [One backend](../../engineering/analysis/merge-one-backend.md), [following upstream](../../engineering/analysis/merge-upstream-tracking.md)
and [agent sessions](merge-agent-sessions.md)

The independent audit coverage varies by topic. Orkas’s architecture, history and run, the desktop
reading and fork obligations each have one audit. The first concurrency trial and Claude feature
trial each have one. The redesign has its own verification and confirmation but no separate audit.
Each study gives the limits of its conclusions. [Orkas](orkas-evaluation.md), [desktop](merge-desktop.md), [Claude Code](merge-claude-code-parity.md) and [redesign](../../design/analysis/merge-redesign.md)

The naming search covered some registries and jurisdictions. Its shortlist starts a qualified trademark
search. The licence study gives the source wording and identifies terms still to be addressed.
[Product name](../../design/analysis/product-name.md) and
[licence and marks](../../operations/analysis/merge-licence-and-marks.md)

## What follows

The owner’s answers determine the scope and dependencies of a separate planning task. Each linked
study supplies the evidence for its finding and is authoritative if its detail differs from this summary.
