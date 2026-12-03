# Merging T3 Code and the Symphony

This evaluation compares the Symphony, T3 Code, Orkas and Paperclip at fixed commits, alongside a
survey of open-source orchestration projects. The 38 documents include 16 decision cards.
The four codebases were evaluated without implementing a merge. The implementation plan is a
separate task after the owner has answered the cards.

The recommendation is to move the Symphony’s capabilities into T3 Code’s TypeScript server in stages.
The first stage keeps both application servers and forwards calls to the Symphony. Only the last
stage retires the Rust server. The board could stay a Rust program called by T3 Code and keep
PostgreSQL. If the owner wants one implementation language as well, the board must be ported too.
T3 Code’s server contract grew from 124 to 267 methods over 13 weekly checkpoints. Keeping its
implementation allows upstream changes to arrive as merges. No server port was timed.
[One backend](../../engineering/analysis/merge-one-backend.md#merge-backend)

T3 Code’s client would host the Symphony’s pages one at a time. Across three first visits with an empty
Chrome cache, median transfer was 3,678,392 HTTP bytes for T3 Code’s landing and 118,753 for the
Symphony’s released home page. A board slice met conflicts in each of four weekly merges. No estimate
covers rebuilding all eight missing pages.
[The client](../../engineering/analysis/merge-client.md#merge-client-base)

A person’s own conversations would use T3 Code threads. The recommendation keeps board-launched agents
in terminals. The source reading shows that a server reload leaves those terminals running. T3 Code
ended its agent when its server stopped in two trials. The consequence of keeping terminals is that the
thread view would show the person’s own conversations while board agents would remain in terminals.
[Agent sessions and harnesses](merge-agent-sessions.md#merge-agent-hosting)

## What could change the recommendation

Carrying a complete Symphony capability across weekly upstream merges would test whether the conflicts
seen on one page recur. That trial counted conflicts without timing the repair effort. If the owner
finds that cost unacceptable, the staged port can stop with two backends. If a shared address is
sufficient, the option that puts the servers behind one address already meets that requirement.
[One backend](../../engineering/analysis/merge-one-backend.md#merge-backend)

A trial in which six or more board agents held as threads continue across a server restart, with
their work and approvals preserved, would weigh in favor of hosting those agents as threads.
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
| Could the board switch to SQLite? | A trial rewrote 62 distinct statements for SQLite. Both engines returned the same answers on the tested workload. A board shared by machines would also need a networked owner for the file. | [The store](../../operations/analysis/merge-store.md) |
| Which options end with one backend? | A staged port into T3 Code and a Rust implementation of T3 Code’s server can each end with one backend. A common start command and address can deliver a unified entry point sooner while retaining two backend processes. | [One backend](../../engineering/analysis/merge-one-backend.md) |
| Can the merged product reuse T3 Code’s client and components? | The recommended client is T3 Code’s, with the Symphony’s pages moved one at a time. The fork already includes that client. Rebuilding eight absent Symphony pages has no implementation estimate. | [The client](../../engineering/analysis/merge-client.md) |
| Can an agent take upstream updates and still override modules? | An agent merged four weekly upstream changes into a small board page. Its separate files still needed registration in 12 T3 Code files and met conflicts each week. Beyond workflow scripts, the stock version examined has no runtime loader for arbitrary replacement modules. | [Keeping up with upstream](../../engineering/analysis/merge-upstream-tracking.md) |
| Which factory names and roles deserve consideration? | The naming card recommends a workshop or factory name, with Buildfloor first for a qualified trademark search. Choosing a naming direction and choosing the word for the orchestrator are separate decisions. | [The product's name](../../design/analysis/product-name.md) |
| What would lessons, episodes and dreams change? | A dream is a board-scheduled task that reviews past work directly from board records. A lesson can become a reviewed change to the file it concerns. Two trials derived the same episodes from 86 closed tasks. Their effect on a later dream remains unmeasured. | [The decision and memory layer](../../workflow/analysis/memory-layer.md) |
| Can a named agent work outside a project task? | The proposed model gives a named agent its own identity, instructions and permissions across projects. A one-off request can belong to the agent without creating a task on a project board. | [Projects, chat sessions and named agents](projects-sessions-agents.md) |
| Which permissions and work stages should be shared? | The model separates what someone may do in a project from the stages a piece of work follows. The Symphony has project powers and delivery gates. Orkas has persistent agent instructions. T3 Code has session permission modes. | [Permissions and pipelines](permissions-and-pipelines.md) |
| What would Orkas add? | Its named-agent and automation modules depend on the model runner or conversation bus. The evaluation recommends using it as a source of design examples. Rebuilding those capabilities elsewhere has no estimate. | [Orkas as a third system](orkas-evaluation.md) |
| Can T3 Code run Ultracode, and what differs from Claude Code? | T3 Code switches on Claude Code’s native Ultracode behavior. The thread gives a person less control over a running workflow, its lasting permissions and terminal-only commands. T3 Code’s own beta Workflows run separately. | [Claude Code inside T3 Code](merge-claude-code-parity.md) |
| Could pi, oh-my-pi or ACP join the client and backend? | A T3 Code thread drove pi using pi’s protocol. Six Claude packages tried in oh-my-pi failed to complete the stub prompt as published. The proposed harness and ACP joins between Symphony and T3 Code remain unbuilt. | [Harnesses as the seam: pi, oh-my-pi and the Agent Client Protocol](../../engineering/analysis/merge-harness-seam.md) |
| Can several people use one Paperclip instance? | First start is locally trusted. In authenticated mode, two browsers on one Mac saw a status change without reloading in all three trials. A nonmember instance administrator received company events in both checks, even though all 28 cross-company HTTP requests were refused. | [Paperclip as a fourth system](paperclip-evaluation.md) |
| Is Paperclip’s per-task count better? | On eleven fixed scenarios played the same way, Paperclip’s explicitly selected older command-line path assigned the full token total to the right task in ten cases and the Symphony in seven. On the seven where both totals were complete, Symphony kept all four token categories separate in seven cases and Paperclip in two. | [Paperclip as a fourth system](paperclip-evaluation.md) |
| What does role-based agent usage change? | Work can go to a named agent or a person. Five agents each received 29 permission probes on a local-trusted board using the older command-line driver. One probe type varied by role. Source also shows role filters on queue claims and skills. | [Paperclip as a fourth system](paperclip-evaluation.md) |
| Does Paperclip run in cloud infrastructure out of the box? | An authenticated instance ran from source on one Mac against a separate PostgreSQL. The repository supplies container and cloud deployment files. Their production behavior was assessed from the files alone. | [Paperclip as a fourth system](paperclip-evaluation.md) |
| Which other orchestration projects deserve a full evaluation? | Of 46 groups read by three judges each, 36 earned all three votes as a rival for one part. Nine earned a second majority for combining two existing strengths in one backend. All 24 affirmative votes for those nine relied on that combination. The recommended studies are almeidagabriel01/t3code, kdlbs/kandev and spacering-net/codeg. The survey gives the two vote counts for each of the 46 groups and the reason to test it. | [The orchestration survey](orchestration-landscape.md) |

The three proposed trials ask different questions. Track upstream while testing named assistants
and rules in almeidagabriel01/t3code. Test a board and coding workbench together in kdlbs/kandev.
Test persistent assistants and versioned memory on a Rust session backend in spacering-net/codeg.
If a decision about a changed file matters more than the Rust comparison, codecast-sh/codecast
could replace Codeg or be a fourth study. [The survey decision](orchestration-landscape.md#the-choice)

## Decisions for the owner

The backend, concept model, two memory decisions and naming direction can be considered independently.
The client follows the backend. The choices of fork layout, rules and page budgets then depend on the
selected client and backend. The Paperclip decision follows the backend. The choice of further studies
can be made now. Deciding to replace a particular component would make some of the 27 candidates that
qualify only as rivals more relevant. Each is linked to the owner choice that would justify a closer
look.
[The candidates and their votes](orchestration-landscape.md#projects-that-could-be-evaluated-in-full)

![Decision order for 16 cards. A filled dot marks a direct prerequisite. Six cards can be answered independently.](merge-evaluation/card-order.svg)

[Open the decision diagram at full size](merge-evaluation/card-order.svg). The table gives each
direct prerequisite and the answers that would remove a subsequent choice.

| Card | Question | Recommended answer | After | Other answers that remove this choice |
|---|---|---|---|---|
| [merge-backend](../../engineering/analysis/merge-one-backend.md#merge-backend) | Which server will run the merged product? | A · T3 Code's server, by a staged port | Independent | — |
| [product-concept-model](projects-sessions-agents.md#product-concept-model) | How do projects, one-off sessions and named agents relate? | B · Projects and named agents | Independent | — |
| [memory-lesson-home](../../workflow/analysis/memory-layer.md#memory-lesson-home) | Where should a lesson live? | A · A reviewed change to the file it concerns, as today | Independent | — |
| [memory-episode-written](../../workflow/analysis/memory-layer.md#memory-episode-written) | Should closing a task create an episode? | A · No episode stored, as now | Independent | — |
| [product-name](../../design/analysis/product-name.md#product-name) | Which direction should the name take? | B · A factory or workshop name | Independent | — |
| [merge-client-base](../../engineering/analysis/merge-client.md#merge-client-base) | Which client should draw the pages? | A · T3 Code's client, page by page | merge-backend | merge-backend is D |
| [merge-store](../../operations/analysis/merge-store.md#merge-store) | Which database engine should hold the board? | A · PostgreSQL, as today | merge-backend | — |
| [merge-agent-hosting](merge-agent-sessions.md#merge-agent-hosting) | Where should agents staffed by the board run? | B · Board agents in terminals | merge-backend | merge-backend is D |
| [paperclip-fusion](paperclip-evaluation.md#paperclip-fusion) | What should be taken from Paperclip? | B · Its ideas, built anew | merge-backend | — |
| [orkas-fusion](orkas-evaluation.md#orkas-fusion) | What should be taken from Orkas? | C · Orkas as a reference only | product-concept-model, merge-backend, memory-lesson-home | merge-backend is B, C or D |
| [role-names](../../design/analysis/product-name.md#role-names) | Which words should identify the roles? | B · A plain word for orchestrator | product-name | — |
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
- [The client](../../engineering/analysis/merge-client.md). What T3 Code's web client is made of, what the Symphony's pages could be built from, and what each client costs a browser.
- [Harnesses as the seam: pi, oh-my-pi and the Agent Client Protocol](../../engineering/analysis/merge-harness-seam.md). Whether T3 Code works with pi and oh-my-pi, what a TypeScript extension of pi can carry, what Claude under pi is, and whether such a harness or the protocol could join the Symphony's backend to T3 Code's client.
- [One backend](../../engineering/analysis/merge-one-backend.md). The ways to have one backend, what each costs and loses, measured where it can be.
- [Rules and budgets in a merged product](../../engineering/analysis/merge-rules-and-budgets.md). Which of the Symphony's standing rules and size budgets T3 Code's code meets, and what holding them would take.
- [Keeping up with upstream](../../engineering/analysis/merge-upstream-tracking.md). T3 Code's rate of change, how steady the places an integration touches are, the replay trials, and the ways to hold a fork.

### Operations

- [Licence, marks and what a fork owes](../../operations/analysis/merge-licence-and-marks.md). The text of T3 Code’s licence and trademark policy, third-party terms and the services upstream operates.
- [What a merge must carry over](../../operations/analysis/merge-migration.md). What present users of the Symphony depend on (the consuming project, the agents, the live state) and what each way of merging keeps or breaks.
- [The store](../../operations/analysis/merge-store.md). What each system keeps and in what, what the board needs of PostgreSQL, and whether SQLite could carry it, by trial.

### Design

- [A redesign in T3 Code's language](../../design/analysis/merge-redesign.md). Each surface of the Symphony beside T3 Code's nearest surface, and what a redesign would change.
- [The product's name](../../design/analysis/product-name.md). Where the present name lives, what a rename costs, and the search results for suggested names from the factory floor and other trades.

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
