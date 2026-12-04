# The feature map

**[Open the feature graph](merge-feature-map/feature-map.html)** ·
**[Read the interactive report](merge-evaluation/presentation.html)** ·
[Complete offline HTML](merge-evaluation/merge-evaluation.html?raw) ·
[Evaluation and native decision cards](merge-evaluation.md#decisions-for-the-owner)

T3 Code brings a desktop app, agent chat, change review, several agent drivers and a larger settings
surface. Its reusable interface controls can be counted. Design quality still needs a person's
judgement. T3 Code's issues, workflow questions and file browser cover parts of the Symphony's
board, decision queue and document reader. A project-owned task and a decision recorded in the
project's documents remain distinct jobs. The graph places these findings beside Orkas's named
agents and Paperclip's shared work, and informs the decisions on [one
backend](../../engineering/analysis/merge-one-backend.md#the-choice), [the
client](../../engineering/analysis/merge-client.md#the-choice), [projects and
agents](projects-sessions-agents.md#the-choice), [Orkas](orkas-evaluation.md#the-choice) and
[Paperclip](paperclip-evaluation.md#the-choice).

[Explore the feature similarity network](merge-feature-map/feature-map.html "symphony-interactive")

[Open the feature map full size](merge-feature-map/feature-map.html) · [Read the graph data](merge-feature-map/feature-graph.json)

The map records 1,619 features, 43 internal mechanisms, 2,241 dependencies within systems and 2,266
links between systems. The Symphony's records are checked at `b67d872b2`, T3 Code's at `ec128fa4f9`,
Orkas's at `ac61f61801` and Paperclip's at `7636441c46`. Each recorded cross-system link is a reading of two pieces of code.
Two new readers both reproduced the recorded relation for 16 of 24 links that an earlier pair had
read. A decision about behaviour therefore rests on the relevant source or trial. [How it was
measured](#how-it-was-measured)

## The owner's list, tested

A Symphony task belongs to a project board. Several agents and people can speak on its thread. A
decision card belongs to a versioned project document. In T3 Code, a thread holds a conversation
with an agent. These different units of work explain why two products can both show questions,
messages and files while supporting different decisions. [Projects, sessions and named
agents](projects-sessions-agents.md)

| Question about T3 Code | Finding | Evidence |
|---|---|---|
| Does it bring a desktop app? | Its package definitions include installers for three platforms, macOS and Windows signing and an updater. The packaging trial produced an unsigned package. Neither desktop app was launched in the trial. | [The desktop app](merge-desktop.md) |
| Is the interface more mature and better designed? | The source inventory finds 49 shared controls and 61 theme colour roles in T3 Code, and six shared controls in the Symphony. The pictures show what those controls look like. The comparison gives no score for design quality. | [The redesign](../../design/analysis/merge-redesign.md) |
| Does it bring chat and threads? | Yes. T3 Code accepts queued turns and steering in the live agent session. The Symphony's shared task thread partially overlaps T3 Code's queued turns and rich-text composer. | [Threads and chat](merge-threads-and-chat.md) |
| What does it add to a diff? | On three test changes, T3 Code showed split views, syntax colours, a file tree, renames as one file and line comments addressed to the agent. Across three measurements per change, opening its viewer took 0.36–0.85 seconds of main-thread CPU, versus 0.04–0.25 for the Symphony. | [Code changes and the test cases](merge-code-changes.md) |
| Does it support Claude Code and Codex directly? | Yes. T3 Code registers ten built-in drivers, including Claude Code, Codex and Pi. The Symphony launches those three as interactive terminal programs. The map marks the ownership of the session as a conflict for each of the three. | [Agent sessions](merge-agent-sessions.md) and [the harness seam](../../engineering/analysis/merge-harness-seam.md) |
| Does it have many settings? | T3 Code's own inventory covers more settings. The two inventories use different units. The map marks how each resolves a preference through tiers as the same job. | [Settings](merge-settings.md) |
| Is a task board missing? | T3 Code browses external tracker issues and links them to agent threads. The tracker owns the issue. The Symphony owns a task, its roles and its delivery record. | `t3code/apps/server/src/orchestration-v2/ThreadIssueService.ts` and [projects, sessions and agents](projects-sessions-agents.md) |
| Is a decision ledger missing? | The Symphony keeps a dated verdict under its card in committed Markdown. A T3 Code workflow can retain the answer to a question in that run's record. The graph marks workflow questions as partly overlapping the Symphony's decision record. | [The memory layer](../../workflow/analysis/memory-layer.md) |
| Is document navigation missing? | T3 Code browses files and previews Markdown. The Symphony declares which folders are documents, serves each at a route and lets people review cards and comments in place. Its entrypoints overlap T3 Code's workspace files. | `crates/symphony/src/entrypoint.rs` and [the redesign](../../design/analysis/merge-redesign.md) |
| Is a decision queue missing? | With Workflows enabled in Labs, T3 Code put two runs waiting for input in its Needs you queue in one trial. The Symphony's review queue holds decisions across documents. The graph records partial overlaps with workflow questions and the Workflows page. | [Questions outside a thread](merge-threads-and-chat.md#questions-outside-a-thread) |

## How to read the page

**Graph** opens on 11 named neighborhoods covering work in T3 Code, Orkas, Symphony and Paperclip.
To see how the apps keep concurrent changes apart, select **Code and workspaces**, then
**Branches and worktrees**, then **Isolate concurrent work in Git worktrees**. The comparison
shows what each app provides. An implementation opens its own source record, reviewed
recommendation and any published screenshots.

Zoom with the wheel, pinch or zoom buttons to move from neighborhoods to topics to individual feature
concepts. The caption identifies the neighborhood or topic you are exploring. Drag to pan.
Use **Back** to go out one level, **Fit** for the overview, or search for a specific feature.
The app filters narrow the visible set. **Filters** also lets you choose a research domain.
The 21 research domains organize the written studies. The map’s 45 topics group features by
the work their descriptions discuss.

The BGE-small-en-v1.5 model encodes each feature title and description as 384 numbers after
replacing product names with neutral wording. K-means identified the 45 topics. Editors reviewed
a hierarchical clustering of those topics and grouped them into the 11 neighborhoods. A UMAP
projection supplied the starting directions of features within their groups. During publication,
D3’s collision force separates features, topics and neighborhoods, and its enclosing-circle algorithm
fits children inside their parents. The viewer uses these saved positions as you zoom.

The links between features come from the original 384-dimensional descriptions. Each concept
links to its three nearest neighbours by cosine similarity, with additional links to keep the
network connected. A high score is a reason to compare two descriptions. Product quality,
implementation effort and functional equivalence each require separate evidence.

Four-app comparisons group source records on the strength of a recorded same-job relationship or
a reviewed variation in a partial comparison. Open **Connections** to inspect a feature's original
cross-app relationships and dependencies. [Feature similarity data and method](merge-feature-map/feature-similarity.json) ·
[Source relationships](merge-feature-map/feature-graph.json)

![The fitted map shows 11 labeled neighborhoods and their feature counts. Code and workspaces contains 125 concepts before filtering.](merge-feature-map/feature-map-regions-light.webp)

![After opening Branches and worktrees, the selected worktree concept shows recorded equivalents in Symphony, T3 Code and Paperclip and a partial match in Orkas.](merge-feature-map/feature-map-similarity-light.webp)

Under **Symphony coverage**, **Missing** finds user-facing features with no recorded Symphony
counterpart at the evaluated revisions. Two other apps can still share a missing feature.
**Partial** finds features whose strongest recorded Symphony match covers part of the job.

Use **Recommendation** to explore what the study proposes. **Adopt or adapt** combines features
to take as described with features to take with changes. **Defer or omit** combines work to
revisit later with features the study recommends leaving out. You can also select **Keep**,
**Adopt**, **Adapt**, **Defer** or **Omit** individually.

A concept appears when at least one source record matches the selected apps, coverage and
recommendation together. Its card shows all four apps so you can compare their different
recommendations. In **Connections**, the coverage filter chooses starting records. Their
links can lead to records with other coverage.

Choose a category or search by name, description, ID or code path. Paged search results reach all
1,619 features and 43 internal mechanisms. The Connections layout draws one step and up to eight
neighbors at a time; **Previous** and **Next** reach the remaining
neighbors. The visible count names that scope. A dependency's arrow label says which feature
needs the other; cross-app labels distinguish both differently, partly the same, the same and
fit together. **No cross-app counterpart** selects records with no link to any other app,
including when only one app is visible. It does not mean the feature lacks dependencies.

Select a point, or focus it and press Enter, to open its four-app comparison. On a phone the
comparison opens in a detail sheet. Choosing an app in the summary jumps to its source records,
alternatives and implementation notes. Follow a semantic neighbour to compare a nearby concept.
Use **Copy comparison link** to share the selected concept in the network. **Copy Markdown**
embeds its compact four-app comparison card in a Symphony document. An individual source feature has its own card link and Markdown embed.
Browser Back returns to the preceding graph state. Close or Escape returns focus to the graph.

The short explanation leads the detail panel. **Original source description** keeps the full
archived reading. Where a reviewed screenshot is mapped to that exact feature, a captioned image
follows the explanation; click it for the larger picture. Unmapped features show no picture.
The catalog reuses published screenshots from all four apps and records each source section.

**Recommendations** covers the same entire inventory, with app, domain and decision filters.
**Inventory** separates user features from underlying mechanisms. Each accepted recommendation
shows its exact reasoning, source features, evidence and any trade-off or alternative supplied
by the study. A record without an accepted recommendation stays **Review pending**. The native
report embeds this browser directly; its recommendations do not record owner verdicts.

The report has direct chapter navigation and Previous/Next controls. HTML-to-HTML links open the
file itself inside the same sandbox. Native source and card links in that sandbox open a reading
dialog with the relevant finding or options and a selectable native address. Open that address
in a browser tab, or use the [hub's native decision links](merge-evaluation.md#decisions-for-the-owner),
to read the full document or answer a card. The report records no verdicts.

The [complete offline edition](merge-evaluation/merge-evaluation.html?raw) includes the report,
similarity network, source relationships, feature descriptions and all mapped pictures in one file.
Save that HTML to share it. Its full-source addresses point to the optional online documents;
graph navigation, chapters and pictures need no connection. The separate graph HTML embeds its
data and descriptions, but its pictures and report links need their relative folders. Native
decision actions require the served project. Neither HTML edition records a verdict.

The four comparison views remain available:

Use **Comparing** in **By area** to choose any of the six pairs. A bar counts features in that
system and area, grouped by the strongest recorded link to the other system. Click an area to open
its features. **Show the counts as a table** gives the same values as text.

![By area compares the Symphony with T3 Code across product areas. A switch above the chart offers all six system pairs.](merge-feature-map/feature-map-by-area-light.webp)

**Side by side** shows which features meet. The graph calls two features a `conflict` when they do
the same job but one merged implementation would have to choose between their models. `partial`
means one covers part of the other's job. `same` means the same job at comparable detail.
`complements` means the output of one could feed the other. The legend gives them the labels **Both,
differently**, **Partly the same**, **The same** and **Fit together**. **Only in one** means the
graph contains no link to the selected other system.

![Side by side connects agent-session features of the Symphony and T3 Code. The panel on the right counts features by their strongest relation.](merge-feature-map/feature-map-side-by-side-light.webp)

Select a feature to see its description, the files and surfaces where it appears, what it meets in
each system, and the note attached to each link. Test and maturity labels are the reader's
judgement. **Rests on** lets you follow dependencies within one system. **Table** lets you search
for a name and filter by system, area, or relation. It also lists internal mechanisms, modules and
extension points.

![Selecting Launch an agent in its own terminal highlights its links and opens its code paths and standing against each other system.](merge-feature-map/feature-map-feature-open-light.webp)

## The systems area by area

The 21 areas below use the categories in the [graph data](merge-feature-map/feature-graph.json). The
first four columns count features. The last four count Symphony–T3 Code links by the area of the
Symphony end, including links with an internal end. Counting each link once makes the totals add up
to 588. A feature can have several links. The source readers divided each product's code at
different levels of detail, so a larger feature count does not establish a larger product.

| Area | Symphony | T3 Code | Orkas | Paperclip | Conflict | Partial | Same | Complements |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Agent sessions | 32 | 51 | 26 | 68 | 9 | 54 | 0 | 13 |
| Agents as roles | 3 | 0 | 24 | 38 | 0 | 4 | 0 | 3 |
| Knowledge and memory | 4 | 0 | 21 | 12 | 0 | 3 | 0 | 0 |
| Conversation | 11 | 63 | 18 | 23 | 0 | 23 | 1 | 3 |
| Work tracking | 39 | 9 | 15 | 63 | 0 | 47 | 0 | 5 |
| Review and decisions | 31 | 1 | 2 | 33 | 0 | 29 | 0 | 4 |
| Documents | 11 | 27 | 6 | 8 | 1 | 21 | 0 | 0 |
| Code changes | 25 | 41 | 1 | 12 | 1 | 37 | 2 | 3 |
| Verification | 15 | 1 | 2 | 3 | 0 | 10 | 0 | 4 |
| Observability | 22 | 27 | 6 | 60 | 0 | 26 | 0 | 8 |
| Settings | 13 | 33 | 6 | 14 | 0 | 28 | 2 | 1 |
| Identity and access | 20 | 33 | 7 | 49 | 5 | 28 | 0 | 4 |
| Notifications | 17 | 7 | 3 | 8 | 2 | 22 | 0 | 3 |
| Terminals and processes | 2 | 22 | 4 | 5 | 0 | 4 | 0 | 0 |
| Projects and workspaces | 15 | 20 | 12 | 22 | 1 | 20 | 0 | 2 |
| Extensibility | 19 | 18 | 19 | 50 | 3 | 21 | 0 | 6 |
| Platform shell | 20 | 63 | 11 | 31 | 2 | 38 | 1 | 0 |
| Persistence and sync | 28 | 20 | 11 | 17 | 6 | 27 | 2 | 1 |
| Development infrastructure | 33 | 45 | 3 | 31 | 0 | 45 | 1 | 2 |
| Content production | 0 | 0 | 20 | 1 | 0 | 0 | 0 | 0 |
| Other | 0 | 10 | 3 | 0 | 0 | 0 | 0 | 0 |
| **Total** | 360 | 491 | 220 | 548 | 30 | 487 | 9 | 62 |

### Links between systems

These are counts of recorded relations. A single design choice, such as which store runs the board,
can account for several conflict links.

| Pair | All links | Conflict | Partial | Same | Complements |
| --- | ---: | ---: | ---: | ---: | ---: |
| Symphony and T3 Code | 588 | 30 | 487 | 9 | 62 |
| Symphony and Orkas | 114 | 16 | 91 | 2 | 5 |
| Symphony and Paperclip | 528 | 36 | 450 | 13 | 29 |
| T3 Code and Orkas | 163 | 8 | 125 | 22 | 8 |
| T3 Code and Paperclip | 527 | 11 | 465 | 38 | 13 |
| Orkas and Paperclip | 346 | 17 | 297 | 21 | 11 |
| **All pairs** | 2266 | 118 | 1915 | 105 | 128 |

The Symphony has 52 features with no link to T3 Code. The reverse count is 156. Paperclip adds 1,401
cross-system links, including 64 conflicts, 1,212 partial overlaps, 72 instances of the same job and
53 pairs of jobs that fit together. The other three systems account for 865 links.

## Where the two cannot both stand

The graph records 30 Symphony–T3 Code conflicts. The grouping below counts each pair once according
to the job affected. The examples explain what a merged product would have to decide.

| Decision affected | Links | Examples |
| --- | ---: | --- |
| Agent session and launch | 8 | Six links concern launching an agent in a terminal. Others cover how to wake a running agent and who supplies a child agent’s first message. |
| Questions and approvals | 2 | The pending answer can live in an interactive terminal or in the server’s list of requests. |
| Storage and schema | 6 | The related choices are the database engine, where state lives and how a running installation accepts a migration. |
| Access and credentials | 5 | The server can trust the network or signed proxy identity, or require a client credential obtained through pairing. |
| Desktop and notifications | 2 | The two desktop shells own their windows differently. They also take different approaches to showing updates when a thread is elsewhere. |
| Client and wire format | 5 | The choices concern the public client calls, the interchange format for rich text and which shell owns the URL. |
| Project identity | 1 | A machine registry points at projects on disk. T3 Code manages environment-local project records. |
| Delivery | 1 | The two pull-request surfaces assign control over a merge to different actors. |

**Who owns an agent session?** When starting Pi, the Symphony enters an interactive process in a
terminal. T3 Code starts Pi in RPC mode and owns the session through an adapter. For Claude Code the
corresponding choice is a terminal versus the Agent SDK. For Codex it is a terminal versus the
app-server protocol. That choice changes who can answer a prompt, and where an interrupted session
can resume. See `crates/tasks/src/launch/mod.rs`,
`t3code/packages/provider-pi/src/server/adapter.ts` and [agent
hosting](merge-agent-sessions.md#the-choice).

**Who records a pending answer?** The Symphony observes that an agent is waiting, sends a BLOCKED
notice and leaves the question in the terminal. T3 Code keeps an approval or a question as a pending
server request that a client can answer. A merged system needs one record of whether the request is
still open. See `crates/tasks/src/cli/attach/panes.rs`,
`t3code/apps/server/src/orchestration-v2/RuntimeRequestService.ts` and [threads and
chat](merge-threads-and-chat.md).

**Which store carries the board?** The Symphony's board uses PostgreSQL. T3 Code embeds SQLite for
threads and other structured state. Their safeguards around migrations overlap in part. The Symphony
tracks recently active writing programs and their supported schemas. T3 Code locks ownership of a
state folder and conditions migration on that lock. Its command-line tools also write the database
from another process. The two safeguards can coexist. See `crates/tasks/src/store/writers.rs`,
`t3code/apps/server/src/serverOwnership.ts`, `t3code/apps/server/src/persistence/Sqlite.ts` and [the
store trial](../../operations/analysis/merge-store.md).

**What does a client call, and who draws the reply?** The Symphony generates client types from Rust
and exposes HTTP routes, plus its live feed. T3 Code shares TypeScript schemas across its server and
clients and carries calls over a WebSocket. The Symphony also sends structured blocks for its client
to draw, while T3 Code parses assistant Markdown in the client. A client built on either convention
needs an implementation of the other to consume those messages directly. See
`crates/symphony-api/src/lib.rs`, `apps/symphony-web/src/blocks.tsx`,
`t3code/packages/contracts/src/rpc.ts`, `t3code/apps/web/src/components/ChatMarkdown.tsx` and [one
backend](../../engineering/analysis/merge-one-backend.md).

**Who admits the client?** A Symphony server checks the incoming network connection or a signed
identity from its sign-in service. T3 Code exchanges a pairing credential with the client. This
choice determines what a person must present to connect. See `apps/symphony-server/src/gate.rs`,
`t3code/apps/server/src/auth/PairingGrantStore.ts` and [remote access and
identity](merge-access-and-identity.md).

**Who authorises a merge?** The Symphony makes a task's recorded evidence and eligibility check
conditions of its pull request's delivery. T3 Code exposes pull-request actions and a choice of
merge method to the person or agent acting. The decision is which record grants permission to move
the default branch. See `crates/tasks/src/land/delivery.rs`,
`t3code/apps/server/src/pullRequest/PullRequestService.ts` and [code
changes](merge-code-changes.md).

## The same job done twice

Nine Symphony–T3 Code pairs carry the relation **The same**. It describes the job. The two
implementations can still enforce different limits or store different data. The names below are
those displayed when the features are opened on the map.

| Symphony feature | T3 Code feature | What still differs |
| --- | --- | --- |
| Limits and models in three tiers | Settings tiers and project overrides | Which settings a person may override and where the override is kept. |
| A worktree per launched agent | Worktree per thread | How the checkout is named and whether several threads may use it. |
| Finished worktrees removed by themselves | Worktree retention and cleanup | Which merge, retention or inactivity conditions allow removal. |
| SYMPHONY_ environment variables | Environment variable configuration | Which variables a service reads from its own configuration. |
| Machine install and refresh of a release | CLI and server self-update with channels | How a release is obtained and when existing data can move. |
| Pinned toolchain and prerequisites | Pinned toolchain via Vite+ | Which languages and supporting tools each installation pins. |
| Live feed over SSE or WebSocket | Live thread and thread-list subscriptions | How a client obtains a fresh snapshot when its cursor expires. |
| Attachment uploads | File and image attachments | The upload address, limits on attachments and how a file is stored. |
| Device cache with revalidation | Offline-readable cached projections | How a client checks freshness and resumes its subscription. |

## What only one has

The first column counts features with no cross-system link of any kind. The other columns count
features with no link to one named system. A feature without a link to Paperclip, for example, can
still have a link to Orkas. Treat an empty cell as the outcome of the search.

| System | No link to any other system | Symphony | T3 Code | Orkas | Paperclip |
| --- | ---: | ---: | ---: | ---: | ---: |
| Symphony | 23 | — | 52 | 283 | 77 |
| T3 Code | 96 | 156 | — | 372 | 185 |
| Orkas | 34 | 125 | 92 | — | 51 |
| Paperclip | 52 | 179 | 169 | 266 | — |

- **The Symphony.** The 23 features with no recorded link include the two-release consumer API
  guards, authority attestations and interrupt-safe delivery. Among the 77 with no Paperclip link,
  10 are in code changes, nine in development infrastructure and seven each in work tracking and
  notifications. See `crates/symphony/tests/consumer_api.rs`,
  `crates/symphony-plugin/src/authority.rs` and `crates/tasks/src/land.rs`.
- **T3 Code.** Its 96 features with no link include selecting an element in a browser preview for a
  prompt, running agents in Windows Subsystem for Linux and handling the hinge on a foldable Android
  device. Of the 185 without a Paperclip link, 35 are in the platform shell, 19 in documents and 18
  in code changes. See `t3code/apps/desktop/src/preview/PickPreload.ts` and
  `t3code/apps/desktop/src/wsl/DesktopWslBackend.ts`.
- **Orkas.** Of 34 features with no link, 15 are in content production and six in knowledge and
  memory. Of the 51 with no Paperclip link, 17 are in content production and six in knowledge and
  memory. [Orkas on the map](#orkas-on-the-map)
- **Paperclip.** Among 52 features with no link are reporting lines, budget reservations for runs,
  and spend by responsible person. Nine further features have only links to different jobs that fit
  together. These make 61 Paperclip features without a same, partial or conflict relation to any of
  the other systems. See `paperclip/server/src/lib/agent-records.ts`,
  `paperclip/server/src/services/budget-reservations.ts` and
  `paperclip/server/src/services/costs.ts`.

## Orkas on the map

Paperclip puts Orkas's named agents in a different light. Orkas's creation of an agent by hand
partially overlaps Paperclip's person-created agents. Its scheduled automations do the same job as
T3 Code's scheduled prompt tasks and overlap Paperclip's schedules in part. The graph still finds no
cross-system link for Orkas's per-agent output format, research agent with citation checking or
video canvas. The search for counterparts among the Symphony, T3 Code and Orkas began from Orkas
features, and did not re-search lone Orkas features. See `orkas/src/main/features/agents.ts`,
`orkas/src/main/features/auto_tasks.ts`, `orkas/src/renderer/modules/video-canvas.js` and [the Orkas
evaluation](orkas-evaluation.md).

## Paperclip on the map

Paperclip contributes 548 features and three internal mechanisms. The four questions about it
involve different units of work. An invitation grants a person access to a company, a cost display
can report one session or an issue's runs, a role belongs to an agent, and a deployment serves an
instance. Two browsers on one machine exercised shared work. The deployment trial started Paperclip from
source against an external PostgreSQL database. Its container and cloud definitions were read in
source only. [The Paperclip evaluation](paperclip-evaluation.md)

| Question | What the graph links | Evidence |
|---|---|---|
| Can several people share it? | Paperclip's invitation links partially overlap the Symphony's People page and T3 Code's guest and pairing links. The invitation feature has no recorded Orkas link. A guest link to one T3 Code thread and membership in a Paperclip company grant different access. | `paperclip/server/src/routes/access.ts` and [several people on one instance](paperclip-evaluation.md#several-people-on-one-instance) |
| What does per-task cost cover? | Paperclip's task cost display partially overlaps the Symphony's task token counts and cost estimate, and T3 Code's per-turn usage and usage display. It has no recorded Orkas link. The trial distinguishes the default chat display, alternate activity view and ledger entries. | `paperclip/ui/src/pages/IssueDetail.tsx` and [tokens and cost per task](paperclip-evaluation.md#tokens-and-cost-per-task) |
| What does an agent's role mean? | Paperclip's fixed role list partially overlaps the Symphony's agent session kinds. The list itself has no T3 Code or Orkas link. Creating a named agent has a separate partial link to Orkas. Role names, reporting lines and permissions are distinct fields in Paperclip. | `paperclip/packages/shared/src/constants.ts` and [agents by role](paperclip-evaluation.md#agents-by-role) |
| Can it run on a server? | Selecting an external PostgreSQL store partially overlaps the Symphony's hosted board and conflicts with T3 Code's embedded SQLite store. This feature has no Orkas link. A separate feature for Compose with external PostgreSQL has no cross-system link. | `paperclip/packages/db/src/client.ts` and [server and cloud deployment](paperclip-evaluation.md#running-it-on-a-server-or-in-a-cloud) |

The Symphony's document entrypoints partially overlap Paperclip's workspace file browser. That
browser needs a switch that defaults to off. Paperclip's documents attached to issues have no direct
link to those entrypoints. The graph records citations with each feature, including
`crates/symphony/src/entrypoint.rs` and the Paperclip browser's routes. [Paperclip on the feature
map](paperclip-evaluation.md#paperclip-on-the-feature-map)

## How it was measured

The Symphony's code and documents were read at `b28ecf796` and checked again at `b67d872b2`, 100
commits later. Every line citation of the repository is numbered at `b67d872b2`, and each statement
about the Symphony holds there. The feature inventory includes the 42 changed records and seven
added records identified between those commits. Module size and change counts for the Symphony are
measured at `b28ecf796`. The code for T3 Code and Orkas is read on 1 December 2026 and Paperclip on
2 December. The source revisions are in the graph's `systems` field.

### From code to features

The readers and auditors are AI agents. They examine code and documentation by area. A feature
record gives the job, where a person reaches it, the code paths and the reader's assessment of
testing and maturity. The starting
inventories hold 688 records for the Symphony, 745 for T3 Code and 296 for Orkas. Audits sample 40
records per system. In Paperclip's 16 areas, a second reader is asked to check every record against
the code and look for omissions. Its 654 initial records become 712 after that check.

Curators group descriptions of the same behaviour and set apart internal mechanisms and proposals. A
second reader is asked to challenge each proposed fold, classification and move. Across all four systems,
43 records such as proposals and name lists are excluded. The graph retains 43 internal mechanisms
as nodes. Fourteen cross-system links end on an internal mechanism. All are partial overlaps between
the Symphony and T3 Code. Internal mechanisms are linked only to comparable mechanisms in another
system.

Matching readers are asked to open the code at both ends of each proposed link. Other readers
challenge links and look for features whose counterpart was missed. For Paperclip the search goes
both ways, from its features into each of the other systems and from unmatched features in each
system back into Paperclip. Links made by these searches are reopened at the code. Among Paperclip's
614 empty combinations of feature and other system, 279 receive a further search. The other 335 rest
on the first match and counterpart search. For the 52 Paperclip features with no link to any system,
three of their 156 combinations receive only the initial search. All three belong to the activity
gate on a routine.

### How the readers classify a link

The readers ask whether both features do the same job for the same kind of record, work or gesture.
If so, they ask whether one implementation can preserve both models. If it can, the relation is
**The same**. If it cannot, the relation is **Both, differently**. A mechanism that performs only
one part of another feature's job counts as a partial overlap. Sharing a word alone gives no link.

Two readers who work separately and are not told the map's answer read 221 of its 223 conflict and
same links. A third settles their answers against the graph under a fixed rule. Two links are
decided as members of a group of related cases, by one criterion applied throughout the group. These
are T3 Code's embedded SQLite versus Paperclip's external PostgreSQL, and T3 Code's permission modes
versus Orkas's bridge for approval requests. Neither group decision has a blind reading or an audit.

Of the 117 conflicts read by two blind readers, both choose the recorded relation on 95. Both choose
it on 96 of 104 same links. At least one reader calls 101 of the 117 conflicts borderline, as well
as 58 of the 104 same links. Across three collections, the two readers give the same relation on 270
of 314 Paperclip links, 179 of 204 links among the other three systems and 84 of 96 plain Paperclip
links. Agreement between the readers can include a shared answer that differs from the graph.

The readers' instructions illustrate the criterion with six links. A second reading of each omits
its example. Four conflicts retain that classification, the pair of store migration safeguards
becomes partial, and the link between Paperclip's issue documents and the Symphony's document
entrypoints is removed. The records of 7,506 tool calls capable of reading files across all 230
blind readers and auditors name no opened file that reveals the map's answer.

### What the checks can tell a reader

Two auditors weigh each change of relation and each removal from a blind settlement unless a group
decides the pair. This covers 51 of 52, 49 of 52 and 12 of 13 such changes in the three collections.
Both changes from the six examples also receive an audit. The auditors are not told which answer the
map holds. These checks do not cover the 33 notes whose wording changed while their relation stayed
fixed.

| Links presented to the auditors | Links read | Auditors agree | At least one marks it borderline |
|---|---:|---:|---:|
| Settlements involving Paperclip | 66 | 59 | 58 |
| Settlements among the other three systems | 49 | 46 | 36 |
| Settlements from the Paperclip sample | 14 | 12 | 11 |
| Changed examples | 2 | 2 | 1 |

On 32 links with an earlier audited answer, both blind readers reproduce that answer on seven of 14
conflicts, five of eight same links and ten of ten partial ones. A separate repeat gives the
recorded relation from **both** new readers on 16 of 24 links read blind before, from one reader on
six and from neither on two. These controls show how much the comparability of particular jobs
depends on interpretation.

Of the 2,043 partial and complements links, 376 receive a blind double reading. For Paperclip, 568
rest on a matcher or searcher and one skeptic. Of another 432, 155 receive only one reopening after
the searcher and 277 have a second reader at that stage. Among the other three systems, 659 use the
definitions alone without the blind comparison questions. Two samples address the remaining
uncertainty directly.

| Sample of plain links | Sample and result | Why it does not give a rate for the graph |
|---|---|---|
| Paperclip to the other systems | Of 96, 11 end differently. Five are removed, three become same, two conflict and one complements. | Each other system supplies 32, despite different numbers of eligible links. Previously blind-read and collectively decided links are excluded. |
| Pairs among the other three systems | Of 58, seven end differently. Four are removed, one becomes same, one complements and one changes from complements to partial. | Sampling fractions vary by pair. Links with an internal end and those already read blind or decided together are excluded. |

The note attached to a link is a route back to the code. Of 2,266 notes, 492 contain no text shaped
like a file path. In a separate test of 180 links among the Symphony, T3 Code and Orkas, readers
find an incorrect detail in 18 notes. Weighting that sample for its 863-link population gives 10.5%,
with a standard error of 2.2 percentage points. The blind readings focus on relations and provide no
equivalent estimate for notes across all four systems.

### Reading the data

The map embeds a copy of `feature-graph.json` so it also works offline. Its `nodes` array gives
each feature a stable identifier, system, product area, description, source paths, tests label and
maturity label.
Internal mechanisms are marked `k` equal to `m`. In `edges`, `a` and `b` name the endpoints, `r`
names the relation and `note` gives the reader's reasoning. The `depends` relation stays within a
system. Separate `modules` and `seams` arrays record code structure and extension points. The tables
above count the identities, endpoints and relations in this file. [Graph
data](merge-feature-map/feature-graph.json)

## Not established

- Whether an unmatched feature is genuinely unique. The source searches have different coverage by
  system and direction.
- A rate of wrong relations across the four systems, or how far an additional reading of all links
  would move the counts.
- Whether a given note accurately states every detail. A feature's paths identify where to verify a
  claim before using it to choose a design.
- How well tested or mature one feature is relative to another. The labels and the assignment of
  features to areas have no common independent scoring check.
- How two linked features behave together in a running product, or how important they are to the
  owner. None of the links was exercised by running both endpoints. The linked trial documents carry
  their own measurements.
