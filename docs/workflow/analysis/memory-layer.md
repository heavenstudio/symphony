# The decision and memory layer

This page recommends that, for now, the Symphony handle lessons and episodes, two of the four kinds
of agent memory in an article by SurrealDB, a database vendor, as it does today. A lesson stays a
reviewed change to the file it concerns; no episode (a short record of one finished task) is stored,
as a command not yet built could print one from the task board.

A dream is a review of the work that the board files itself, in this repository once 50 tasks
agents worked have closed since the last, as it files a refactor review once 25 have; a project
that sets no count gets neither (`symphony.toml:79-83`, `crates/tasks/src/dreams.rs:6-7`). Two
dreams have run, reading 50 and then 60 such tasks, and found 4 lessons agents should be told
(read from their reports, n = 2 dreams). Three reached their files as reviewed changes within hours,
with nothing built; the fourth runs as lines in half the tasks' briefs, an experiment the board
decides by its figures. Neither of the first dream's 2 lessons recurred in the second's window. A
trial run twice built episode records for the 86 tasks closed in the 7 days the first dream
covered, from what the board serves, with no model and the same bytes each run. Of what they would
save a dream, only their size in bytes on that one span was measured, and no dream was run on them.
Nothing read here, the article included, shows whether recalling a stored lesson changes an agent's
results. T3 Code keeps no memory of its own. Orkas lets its agents write
notes no person reviews. Every 14 hours a model rewrites the notes of up to 5 agents with new
activity about themselves (read in code, never seen running).

Paperclip writes a short handoff after each run. Earlier issue summaries reached 36 of 66 run
prompts in one stub trial. Nobody measured a model's use of them. Its optional Reflection Coach
proposes instruction changes, and a separate acceptance step applies them.

The article and the four systems were read in source. The Symphony episode trial covers one span
of one board, the first dream's. The Symphony was read at `b28ecf796` and checked again at
`b67d872b2`, T3 Code at `ec128fa4f9`, Orkas at `ac61f61801` and Paperclip at `7636441c46`.
Two cards below put this to the owner, as choices the evidence narrows and does not decide:
[where a lesson lives](#the-choice-where-a-lesson-lives) and
[whether an episode is stored](#the-choice-an-episode-for-each-closed-task).

## The article's model

The Symphony was read at commit `b28ecf796` and checked again at `b67d872b2`, where its dream
design, both dream reports, the first refactor review's report and the orchestrator's page are; T3
Code at `ec128fa4f9` (paths `t3code/…`); Orkas at `ac61f61801` (paths `orkas/…`); the article as
saved. All is read, not run, except the [episode trial](#the-episode-trial).

The article, "How to add agent memory to an agent loop", is one vendor's account (SurrealDB's) of
its own database. Its first part builds a task loop where several agents claim tasks and stop at a
review gate a person passes; the second gives it memory, of these kinds ("What should a coding agent
remember?"), each fading by a half-life, the time after which its weight halves; its author calls
the half-lives "starting points I picked, not measured values":

| Kind | The article's words | Half-life | Expiry |
|---|---|---|---|
| convention | "Conventions are rules, so they stay." | none, never fades | none |
| decision | "Decisions last a while." | 180 days | none |
| lesson | most useful soon after they are learned, less certain as the code changes | 90 days | none |
| episode | "Episodes are a diary" | 14 days | 30 days after it is written, by default |

One table holds all four, with a full-text index and a vector index (search by meaning) whose two
rankings are merged into one score (reciprocal rank fusion), multiplied by importance halved once
per half-life since last use; a newer row can replace an older one, and a scheduled pass forgets
rows that expired or fell below a floor. Its loop claims a ready task, recalls three records by the
task's title, marks them used (which resets their fading), works with them in its prompt, stores one
lesson at importance 0.6, and sets the task to review, so that "stale memories fade and the useful
ones stay". Its author ran it with "a script approving each task in review" and a toy embedding
"that counts four keywords"; nothing of it was run here. What it leaves out that matters:

- Only lessons have a writer; decisions, conventions and episodes are seed rows. A lesson is stored
  before the review, so a rejected task's lesson is recalled by the next task.
- Nothing reviews a memory: a person appears in the memory model only in one line of advice, "Let
  the agent write memories, and let a person promote the good ones to `convention`" ("What should
  you tune first?"); a row has no approval field, one scope string and no agent or person scope.
- Nothing screens a lesson or measures whether recall changes outcomes; records are rows, not files.

## The Symphony's layer today

Five parts play the article's four kinds: cards its decisions, rules its conventions, the board's
record the parts of an episode, dreams the source of lessons, and search the nearest thing to
recall. A card is a question in a document, answered by a verdict of the owner or of a person
allowed to decide it. The board holds the tasks, each a piece of work with a thread of posts, and
the orchestrator is the agent that staffs them. A task that needs review closes at its reviewer's
approve and lands when its pull request merges into main; one that needs none, as a change of
settings or the regenerator's rebuilt client, closes when it lands
(`docs/workflow/TASKS.md:1137-1141`, `:1436-1440`, `:1783-1790`); one with no diff of its own
closes as covered by another's landing or as concluded by a post
(`docs/workflow/TASKS.md:434-440`). A stamp is a piece of evidence a land needs (tests, a review),
named by an assessor, an agent. The last column names the owner's earlier cards that set each
part's design.

| Part | What it is | Where it lives | Who writes it, when | Who checks it | How an agent gets it back | Cards that set it |
|---|---|---|---|---|---|---|
| Decisions | cards with the owner's verdicts, marked `[x]` approved, `[r]` resolved, `[-]` rejected, among others (`docs/workflow/REVIEW.md:203-209`) | Markdown under the paragraph each decides, committed | an agent posts; the owner answers, or a person who holds decide and is of the card's group (`docs/workflow/TASKS.md:2550-2554`); an agent closes a card only on the owner's own words, auto-approved on an earlier verdict or dismissed where an answer on the card it waits on empties it, as its line said beforehand (`docs/workflow/REVIEW.md:208-209`, `:545-547`) | the owner | reads the document it works in; `just symphony-status` | none; `docs/workflow/REVIEW.md` sets it |
| Rules | 44 named rules and the guides | `RULES.md`, `AGENTS.md`, package guides | a task, after its stamps and a fresh reviewer | the reviewer | read at start, as the skill says | none |
| The board's record | thread, verdicts, stages, runs, tokens and cost of each task | the board's PostgreSQL tables; the runs day files, one a day of builds and tests | the board, as work happens | nobody, as a record | by tool call (`just tasks`) | **board-pg-cutover**, **boards-per-project** |
| Dreams | a review of the closed tasks every 50 counted closes in this repository (top-level tasks agents worked and closed), filed by the land that reaches the count | a report in the history folder and what it files | an executor, on the brief the board files it with | its assessor, as any task; its report alone is a record, which the `review` stamp skips (`crates/tasks/src/stamps.rs:91`), and each task it files is held to its own stamps | through what its tasks land | the six dream cards |
| Search | word search over tasks and threads | the board's `words` table | the board, as rows change | nobody | by tool call | **board-search-by-meaning** |

**Rules.** `RULES.md` holds 44 rules in 22,725 bytes, at `b28ecf796` and `b67d872b2` alike;
`AGENTS.md` is 17,026 bytes (16,740 at `b28ecf796`). A rule is added "only for a mistake actually
made" (`only-codify-what-was-infringed`). An executor (the agent that does a task) reads its guide,
the rules it names, the guides of the packages it touches, its skill and its role's page, then the
brief (the task's description) and one stage page
(`crates/symphony/shipped/skills/work/SKILL.md:9-12,17`): about 21 KB to 49,329 bytes plus package
guides at `b28ecf796`, a range from the files' sizes, not a measurement, which any lesson added
there grows. `RULES.md`, the root guide, three package guides, each shipped skill's file and each
role's page have a size line, and one past it is cut before its line is raised
(`docs/workflow/CHECKS.md:853-866`).

**The board's record.** Most parts of an episode are kept, some only for a time: the task row with
its brief (`crates/tasks/src/store/postgres/schema.rs:159-188`), its thread (`:236-245`), tokens and
cost by handle, role and round (the `usage` table, `:365-383`), who worked it (`task_session`,
`:272-288`), and the builds and tests at each tip (the newest commit of the task's branch) in the
runs day files. From these the board gives stage times, review rounds (each time a reviewer sends a
task back) with each verdict's words, failed (red) runs at each tip, tokens and cost by role, and
block and cancel reasons; a follow-up is named only in text, with no link on the tasks
[the trial](#an-episode-for-each-closed-task-the-trial) checked. A task's tokens can still grow
after it closes, as `just tasks reread` counts calls no beat counted on the task that held them
(`docs/workflow/TASKS.md:3989-3996`), and where Codex worked on it they are a floor (`:3972-3975`).
The runs route reads back 14 days (`docs/workflow/RUNS.md:337`), though day files are kept 90
(`:120-122`), and `just tasks runs`, which a dream reads, takes the recorder's history, kept by
size, some 3,000 to 6,000 operations (`crates/tasks/src/cli/machine_work/recorded.rs:41-46`); once a
branch is deleted, the gates (the board's view of which stamps a task holds) no longer show the
stamps as they stood at land and the diff route serves nothing, while the landed change stays as its
squashed commit on main. An episode as one short text does not exist; its parts do, some only for a
time.

**Search.** Word search matches a row only when it holds every term of the query
(`crates/tasks/src/store/postgres/search.rs:4`). Search by meaning, a small language model ranking
tasks by what they mean, measured on another project's queries and never on lessons
([its figures](#what-was-read-for-the-rest)), was removed in `d97cca39c` as
**board-search-by-meaning** approved: it took 153 of the 189 packages (Rust libraries) the board is
built from and a 133 MB download per project, and nothing called it
(`docs/engineering/analysis/code-review-2026-11.md:158`).

**The rule.** `memory-lives-in-the-repo` (`RULES.md:320-328`) puts nothing in an agent's own memory
folder, Claude Code's or Codex's: what must outlast a session is a rule, guidance, a skill, a doc or
a board task, "committed where every agent sees it". The memory guard, a hook refusing writes into
such a folder, enforces it in Claude Code; nothing guards a Codex session
(`crates/symphony/src/hook/memory_guard.rs:1-19`), nor a Pi session, the board's third kind of
agent, whose extension runs only the heartbeat hook
(`crates/symphony/shipped/pi/symphony.ts:10-11`). Its words leave open whether a lesson record may
sit in the board's database ("a board task", "committed").

## T3 Code, Orkas and Paperclip

The four-system feature map files 4 Symphony features, 0 T3 Code, 21 Orkas and 12 Paperclip
under “Knowledge and memory”. The corresponding counts under “Review and decisions” are 31, 1,
2 and 33. The Symphony's repository memory rule conflicts with Orkas's memory tool and tiers
and with Paperclip's per-agent personal files and memory skill. Its count-triggered dream partly
overlaps Orkas's background reflection and Paperclip's Reflection Coach. The areas count features
as divided in the inventory.
[Feature map and method](../../product/analysis/merge-feature-map.md#how-it-was-measured).

**T3 Code.** No memory feature of its own was found in its server and shared packages. Its SQLite
store (`statev2.sqlite`, 64 tables) keeps each thread's timeline, checkpoints and compaction
summaries (the agent program's shortening of its own context) until the person, who can search its
messages (`t3code/apps/server/src/persistence/Migrations/069_ThreadMessageSearch.ts:24-29`),
deletes the thread. It reads `AGENTS.md` and `CLAUDE.md` only for commit and pull request text
(`t3code/apps/server/src/git/GitManager.ts:1165-1190`) and keeps a Codex home's memory folder apart
(`t3code/apps/server/src/provider/Drivers/CodexHomeLayout.ts:42`); its workflow store
(`Migrations/110_Workflows.ts:125-131`) was not searched for prompts.
[Threads and chat](../../product/analysis/merge-threads-and-chat.md) shows its conversation.

**Orkas.** Four tiers of notes (user, shared, project, agent), up to 16 entries each
(`orkas/src/main/features/memory.ts:25-33`). The Commander, Orkas's default agent, which routes
work, alone writes the user and shared tiers; it, named agents in a group chat and command-line
agents write the project tier; a worker with an agent id only reads it, and one with none gets no
memory at all (`orkas/src/main/model/core-agent/session-store.ts:94-104`). Every tier in reach goes
into every turn as "potentially stale background records" (`memory.ts:596-597`), each write screened
by seven patterns, not a person (`:84-96`). Every 14 hours, unless turned off as a whole, a model
rewrites `COMPETENCE.md`, `LEARNING_STRATEGIES.md` and learned skills of up to 5 agents with new
activity (`orkas/src/main/features/reflection-orchestrator.ts:81-93`), "no user confirmation
needed" for the skills (`orkas/src/core-agent/src/evolution/metacognition.ts:113-117`). Read in
code, never seen running
([what running it showed](../../product/analysis/orkas-evaluation.md#what-running-it-showed));
the tier table, the other paths and whether the product takes any of it in are
[Orkas's own document](../../product/analysis/orkas-evaluation.md#memory-and-reflection)'s.

**Paperclip.**

A company agent has managed instructions. The memory skill describes an agent's own `MEMORY.md`.
The CEO and first onboarded agent receive the skill by default. Its ordinary memory writes have
no review step. A person can confirm a suggested change to another agent's instructions or
profile. The optional Reflection Coach uses a paused weekly routine to propose small changes to
other agents' skills or instructions for acceptance. Five external memory connectors are behind
a switch that defaults off. No measured improvement in task outcomes was found.
(`paperclip/server/src/built-ins/agents/reflection-coach/AGENTS.md`,
`paperclip/packages/shared/src/memory-connectors.ts`.)

In one trial a memory file travelled from Orchard to Quarry in the home folder copied for runs
of one company agent. Separately, the server writes a continuation summary from the latest run's
record, including its result text. The writer uses no model and limits the document to 8,000
characters. After each run it replaces the issue's previous summary for the next wake on that
issue. Of 95 captured prompts in the roles trial, 29 were handshake probes. Of the other 66,
36 contained a previous run's summary. Both observations used the command-line engine of the
older runner with a stub in place of the harness. The default Claude engine on the supported
Mac is ACP on Paperclip Runner. The trial did not measure what a model recalled on either path.
(`paperclip/server/src/services/issue-continuation-summary.ts:169-200`.)
[Roles trial](../../product/analysis/paperclip-evaluation.md#paperclip-roles).

## Memory and retrospective review in forks

Almeida's fork requires evidence from a person-typed message to commit a standing rule. It can
supersede a rule within its scope and retains a record when a rule is forgotten. ScriptedAlchemy
stores cited facts and can automatically merge or retire eligible records. It excludes facts
backed by a person from that process. These are two different answers to who may change memory.
[Standing-rule commits](https://github.com/almeidagabriel01/t3code/blob/e768e949e2c26abf7dabf8fe2271086cb98a8f87/apps/server/src/memory/MemorySummaryCommit.ts#L218-L280) and [automatic curation eligibility](https://github.com/ScriptedAlchemy/t3code/blob/8c8e9dfb3650ed2085f17ab4f80a16c2f97d5c73/apps/server/src/project/knowledge/MemoryCuration.ts#L41-L48)

Collissimo records a prediction about an instruction change and a later outcome. An unknown
reporter, the author's own session or a self-report cannot confirm the fix. This makes the
reporter's relationship to the change visible. The reading left the change's effect on later
work unmeasured. [Outcome classification](https://github.com/collissimo/t3code/blob/1ea1d57fdec5b0f0609f1cefcc5f758ece5cd5fe/apps/server/src/sim/SimContracts.ts#L100-L127) and [comparison of typed memory](../../product/analysis/orchestration-landscape-forks.md#13-a-memory-layer-with-decisions-rules-episodes-and-lessons)

With its repair workflow enabled, T3factory groups repeated failure reasons into proposed
Backlog repairs. It scans paused runs of any age and stopped runs from seven days, excludes
listed reasons for a person stopping the run, requires two occurrences, and leaves the new
repairs waiting. Weavewing creates its context reviews disabled. Once configured, a review can
propose an instruction or skill change for a person. The two triggers cover different subsets
of past work. [T3factory's failure scan](https://github.com/codeseys-labs/t3factory/blob/69c8f210ff9ee6f1a1467b3fc9a0010f7bda6992/factory/workflows/factory-self-repair.ts#L86-L135) and [retrospective comparison](../../product/analysis/orchestration-landscape-forks.md#14-dreaming-tasks-that-review-past-work)

## The four kinds side by side

| Kind | The Symphony | T3 Code | Orkas | Paperclip | The article |
|---|---|---|---| --- |---|
| Decision | a card in committed Markdown; an agent posts, the owner or a person allowed to decide it answers; read in its document | none | none as a record; a note may hold one, with no status, author or date | Company decision and approval rows record the answer. A person can save a training example. No consumer of those examples was found | a seed row; no writer; recalled, fades over 180 days |
| Rule | `RULES.md` and guides; written by a task, checked by its reviewer; read at start | none of its own; the agent program reads the repository's files | `ORKAS.md` and an agent's instructions; by the person or the model; in every turn | Per-agent managed instructions and versioned company skills. Changes to another agent's instructions under a suggest-only grant need a person's acceptance | a seed row; no writer; never fades |
| Episode | the board's tables for a closed task; written by the board; read by tool call | a thread's timeline in SQLite, per turn; the agent's own context | conversations and 30-day signals; by the app; searched by tool | One issue summary rewritten after each run, read on a later wake of the same issue. Run records remain separate | a seed row; no writer; fades over 14 days, gone after 30 |
| Lesson | no record so named; a finding landed as a line in a rule, skill or role's page, reviewed, or tried first as lines in one experiment arm's briefs | none | reflection notes, in every turn, and learned skills, listed and read on demand; by a model every 14 hours; nobody checks | Unreviewed per-agent `MEMORY.md`. The optional Reflection Coach proposes instruction changes for acceptance | by the agent before review; nobody checks; top three recalled |

An approved card stays closed: no agent reopens it, and a change to what it chose is a new card that
links it (`docs/workflow/REVIEW.md:560-573`); its words stay as the owner closed them, which
`just symphony-status --lint` holds (`:579-592`). An agent checks earlier verdicts before asking
(`review/decided-is-not-asked`): a fading decision would conflict with both, so what could fade is
an agent's reasoning around a decision, never the card. Cards and rules never fade under any option
of either card.

## Dreaming and refactoring tasks

A dream is a task that reviews the work after a given number of tasks are done, as was asked, and a
refactor review one that refactors the code those tasks landed; the design is
[dreaming](dreaming.md), its six cards answered. In this repository the board files a dream once 50
counted closes have come since the last and a refactor review once 25 have, each by the land that
reaches its count, one of each kind open at a time (`symphony.toml:79-83`,
`crates/tasks/src/dreams.rs:1-29`; **dream-trigger**, **dream-filed-by-the-land** and
**refactor-review-added**, approved). Both are off in a project that sets no count
(`docs/operations/PROJECT_FILE.md:665-678`). A counted close is a top-level task an agent worked,
counted at its close; not counted are the regenerator's tasks (each a client rebuild a land starts)
and the owner's saves (document edits made in the app, each delivered as a task), by the reading the
release cadence shares (`crates/tasks/src/counted.rs:1-4`), and cancels, subtasks, dreams and
refactor reviews (`crates/tasks/src/dreams.rs:10-18`). A close as covered or concluded counts but
files nothing, as no land makes it (`:15-18`). A dream's brief is a template `symphony init`
installs beside the orchestrator's skill, with the project's own words in a file beside it
(`crates/symphony/shipped/skills/task-orchestrator/dream.md:1-48`,
`.agents/skills/task-orchestrator/dream.project.md:1-14`). The orchestrator counted and filed the
first two dreams, so the second read 60 counted closes, not 50
(`docs/workflow/analysis/dreaming.md:609-613`).

A dream may file any change through ordinary review (**dream-applied-kinds**, rejected as too
narrow), and an experiment, a change given to half the tasks filed after it (each half an arm), is
kept or dropped on its figures, not by a person (**dream-experiments**, rejected for leaving a
person to decide). The board runs one at a time: it gives each new top-level task of an agent's an arm, writes the
trial's lines into its brief and reads the figures at its lands
(`docs/workflow/TASKS.md:3735-3820`). The second dream opened the first, `readers-left-behind`
(`docs/history/dreams/2026-12-02.md:129-139`). A dream reads the closed tasks, the last report, the
board and the cards, and files a report and, per finding, a task, an experiment or a card
(`docs/workflow/analysis/dreaming.md:46-83`), writing of the board's data "only their own task, its
thread and what they file" (`:107`) and citing post numbers (`:209`). The first refactor review read
218 files changed over 25 counted landings, carried out six refactors and filed seven tasks
(`docs/history/refactor-reviews/2026-12-02.md:9-20,127-129`).

The first dream, from its report (read, not recomputed), read 50 counted closes, 86 closes in its
span, and filed seven findings; the second read 60 counted closes, 91 in its span, and filed three
(`docs/history/dreams/2026-12-02.md:20-30`). The split into lines an agent is told (instruction
text) and machinery (code, a check or a card) is this evaluation's:

| # | Finding, by the report's heading | What it became | Kind |
|---|---|---|---|
| 1 | The owner's approve does not outlast a merge | a card on stamps, approved and built (`docs/history/dreams/2026-12-02.md:51-52`) | machinery |
| 2 | A task waiting on the owner holds others back | a line on the orchestrator's page: a task waiting on the owner's approve alone holds no other, `cc20b71ea` | a line an agent is told |
| 3 | The client grows past its line unmeasured | a check, landed | machinery |
| 4 | A conclusion the board can only cancel | a board edge, landed as `97c7f9f2d` | machinery |
| 5 | The orchestrator wakes for nothing | a line in the orchestrator's skill: wait with no timeout, `fe9d83e1c` | a line an agent is told |
| 6 | A document's text read as a page's words | a change to the words of the stamp catalogue (the list in code of the stamps a land can need), landed | machinery, or a line if those words count |
| 7 | The rebuilt client's reviewer never sends it back | a card on stamps, approved and built (`docs/history/dreams/2026-12-02.md:79-81`) | machinery |

| # | The second dream's finding, by its heading | What it became | Kind |
|---|---|---|---|
| 1 | A change leaves behind a place that reads it | the experiment `readers-left-behind`: 431 bytes of lines in each trial task's brief | a line an agent is told, on trial |
| 2 | Every landing ends on a refusal | a land that is quiet after a merge, and a line in the orchestrator's skill: land only a merge that did not come, `d3e9ccfbc` | machinery and a line an agent is told |
| 3 | A re-read is counted twice in the day files | a fix to the day files, landed as `b67d872b2` | machinery |

So 2 of the first dream's 7 are lines an agent is told, both for the orchestrator, 3 if finding 6
counts; the second's 3 hold 2, one for the executor on trial and one for the orchestrator. In the
first window 8 tasks were sent back, by 11 verdicts asking for changes that named 11 different
defects, none recurring within it. In the second, 16 were sent back by 17 such verdicts; 7 named one
kind of defect, a place outside the change left as it was, of which the first window held one
(`docs/history/dreams/2026-12-02.md:37-39,97-123`). Neither of the first dream's 2 lessons recurred:
no hour parked behind a task waiting on the owner (116 h before), though no task of the second
window waited on the owner's stamp (`docs/workflow/analysis/dreaming.md:606`), and the
orchestrator's empty wakes on this board stopped (852 before)
(`docs/history/dreams/2026-12-02.md:56-58,69-73`). Limits: two dreams on one board; that each
lesson task had a reviewer's approve rests on the stamp catalogue and landing by pull request, not
on the board's record. Left open is what the cards ask: whether a finding is kept as a record, and
whether a dream keeps reading raw threads.

## Where a lesson would live

**A: a reviewed change to the file it concerns.** As today: a dream files the lesson, a finding that
holds over more than one task and that an agent should be told, as a task that changes the rule,
skill, role's page or document; an assessor names its stamps, a fresh reviewer passes it, it lands.
A lesson that can be given to some tasks and not others may first run as lines the board writes
into each trial task's brief (`crates/tasks/src/store/postgres/experiments.rs:95-128`); kept by
their figures, they become a committed change filed as a task (`docs/workflow/TASKS.md:3810-3816`),
as the second dream's first finding runs in `readers-left-behind`
(`docs/workflow/analysis/dreaming.md:39-42`). Nothing to build; the first lesson added 214 bytes to
the orchestrator's page (3,690 to 3,904), the second 100 bytes to the orchestrator's skill, in both
its copies. At `b67d872b2` the page weighs 3,983 bytes against its size line of 4,100, the shipped
orchestrator skill 7,458 against 7,500 and the executor's finish step 3,230 against 3,300, and no
file of the shipped work skill has more than 293 bytes left (its `SKILL.md`, 2,007 against 2,300),
less than the 431 bytes of `readers-left-behind`'s lines (`wc -c`;
`crates/symphony/tests/hooks/size_lines.toml:18,23-28,32`). A lesson is committed where every agent
sees it, as `memory-lives-in-the-repo` asks, and lands through review with no new permission
(**dream-applied-kinds**). It loses, at a worth nobody has measured: a record that names a lesson as
a lesson (each dream's report names a finding with its tasks,
`crates/symphony/shipped/skills/task-orchestrator/dream.md:19-26`); fading; and any way to try a
line in a file on half the tasks, as such a line reaches all.

**B: a record on the board.** A row per lesson in the board's PostgreSQL, with its tasks, what it
replaces and when it lapses; the orchestrator puts matching lessons in briefs, so a lesson can be
tried by arm, and a later dream moves one that holds its measure into a file. The board already
keeps an experiment's trial lines on a record and writes them into each trial task's brief
(`crates/tasks/src/experiment.rs:124-133`), so a lesson every brief gains needs little that is new
while a trial runs. A lesson kept past its trial, a page, and matching a lesson to only some briefs
(word search needs every term, so new code; by meaning would reopen **board-search-by-meaning**)
are unbuilt, with no estimate in files or days; after two dreams it would hold 4 rows, one of them
the open experiment's lines. A row nobody reviews goes stale, and agents read text no reviewer read
word for word unless lessons come only from a dream's reviewed report. A dream writes on the board
only its own task, its thread and what it files, an experiment among them
(`docs/workflow/analysis/dreaming.md:107`,
`crates/symphony/shipped/skills/task-orchestrator/dream.md:40-41`); a lesson row is not in that
list, so B also changes the dream's template and design, as a reviewed task may under
**dream-applied-kinds**. A lesson on one project's board reaches only that project
(**boards-per-project**).

**C: one committed lessons file per project.** An entry per lesson naming the dream, its tasks and
its role, written by a dream's task, reviewed, landed, removed by a later dream, and read by agents
at start. It costs a template and a rule for the file's place, meets `memory-lives-in-the-repo` as A
does, gives the next dream one list to check against, and touches no earlier verdict. It loses the
same as A on trying a lesson by arm, and a lesson sits beside the rule it qualifies, where the two
can disagree; with 4 lessons over two dreams, its gain over A is a label and one list read at
start, as each dream's report already links a finding to its tasks.

A store "as in the article", outside the repository, is not offered: the rule that memory lives in
the repository stands against it; it is the vendor's database, which the owner's approval on
**surrealdb-leaves-the-code** removed from the code; and a hosted board is one database per
project, made beforehand by the platform (**hosted-postgresql-database-boundary**), so a second
store would need provisioning of its own. A named agent's lessons across boards belong to
[projects, sessions and named agents](../../product/analysis/projects-sessions-agents.md#what-b-leaves-to-later-cards).

## The choice: where a lesson lives

The card decides where a lesson is kept once a dream finds one: in the file it concerns, as a
record on the board, or in a lessons file of its own. Besides what the card names, three things
would change the recommendation. The first is a trial in which lessons in the briefs of one arm
(half the tasks) bring fewer tasks sent back or lower cost beyond chance. The board's experiments
run such a trial (`docs/workflow/TASKS.md:3735-3743`), and the second dream opened one for one
lesson, `readers-left-behind`, whose figures are the board's and are not read here. Showing the
share sent back halved, 26.5 % to 13 %, takes about 270 tasks, four times in five, by the estimate
in [dreaming](dreaming.md), the design of dreams (`docs/workflow/analysis/dreaming.md:498`; read,
not recomputed). The second is a proposed trial of word search ranking the right lesson in its top
three, which would make B's matching easy. The third is a card on named agents' memory.

- [ ] **memory-lesson-home** — When a dream finds a lesson for agents, where should it live? Your cards and `RULES.md` remain authoritative under every answer. A: land a reviewed change in the file the lesson concerns, as today. When only some tasks need it, try the wording in their briefs through an experiment first. B: store the lesson as a board record and hand it to agents in their briefs. C: commit one lessons file per project for agents to read at startup. Recommended: A for now. Two dreams found four lessons. Three landed as reviewed changes and one became an experiment. Neither lesson from the first dream recurred in the second dream’s window. Approve and say A, B or C in the note, or comment. [[analysis/memory-layer#The choice: where a lesson lives]]
  [2026-12-03 16:34] agent — Posted for the board task `docs/t3code-merge-evaluation`.

    **What was measured.** The first dream read 50 counted closes and filed 7 findings; 2 are lines an agent is told, 3 counting the stamp catalogue's words (n = 1 dream). Both landed within hours as reviewed commits, `cc20b71ea` and `fe9d83e1c`. The window's 11 sent-back verdicts, on 8 tasks, named 11 different defects. The second dream read 60 counted closes and filed 3 findings: 7 of its 17 sent-back verdicts named a place outside the diff a change left as it was, which it opened as the experiment `readers-left-behind`, 431 bytes of lines in each trial task's brief, and its line telling the orchestrator to land only a merge that did not come landed in `d3e9ccfbc` beside a change to the land's code (`docs/history/dreams/2026-12-02.md:94-157`). It read the first dream's two lessons by their measures: no hour parked behind a task waiting on you (116 h before), though no task of that window waited on your stamp (`docs/workflow/analysis/dreaming.md:606`), and the orchestrator's empty wakes on this board stopped (852 before) (`docs/history/dreams/2026-12-02.md:56-58,69-73`). The first lesson added 214 bytes to the orchestrator's page (3,690 to 3,904); the second added 100 bytes to the orchestrator's skill, in its two copies. At `b67d872b2` the page weighs 3,983 bytes against its line of 4,100, the shipped orchestrator skill 7,458 against 7,500 and the executor's finish step 3,230 against 3,300 (`wc -c`; `crates/symphony/tests/hooks/size_lines.toml:32,18,26`).

    **A, change the file itself.** Nothing to build; a lesson costs size in a file every agent of its role reads, and a file past its size line is cut before its line is raised (`docs/workflow/CHECKS.md:860-866`). Each dream's committed report names every finding with the tasks behind it and what it became, and the next dream reads it first and checks its measure (`crates/symphony/shipped/skills/task-orchestrator/dream.md:12-14,19-30`); no record names a lesson as a lesson or makes it fade, and nobody has measured what either would be worth. A line read from a file reaches every task and cannot be split 50/50 (given to half the tasks), except as brief lines of one experiment arm, which the board writes into each trial task's brief as it files it (`crates/tasks/src/store/postgres/experiments.rs:95-128`); kept by their figures, those lines become a committed change filed as a task (`docs/workflow/TASKS.md:3810-3816`). A gives your "adds episodes and lessons" only in part: a lesson stays a kind of finding, not a record.

    **B, a record on the board.** The board already keeps an experiment's trial lines on a record and writes them into each trial task's brief (`crates/tasks/src/experiment.rs:124-133`, `crates/tasks/src/store/postgres/experiments.rs:95-128`), so a lesson every brief gains needs little that is new while a trial runs; a lesson kept past its trial, a page, and matching a lesson to only some briefs, which is new code for words and would reopen **board-search-by-meaning** for meaning, are unbuilt, with no estimate. After two dreams it would hold 4 rows, one of them the open experiment's lines. Agents read text no reviewer read word for word unless lessons are written only from a dream's reviewed report. A dream writes on the board only its own task, its thread and what it files, an experiment among them (`docs/workflow/analysis/dreaming.md:107`, `crates/symphony/shipped/skills/task-orchestrator/dream.md:40-41`); a lesson row is not in that list, so B also changes the dream's template and design, as a reviewed task may under **dream-applied-kinds**. A lesson reaches one project's agents only.

    **C, a committed lessons file.** A template for an entry and a place for the file. The same as A on splitting. A lesson then sits in two places, beside the rule it qualifies, and the two can disagree. With 4 lessons over two dreams, its gain over A is a label and one list read at start, as each dream's report already links a finding to its tasks (`crates/symphony/shipped/skills/task-orchestrator/dream.md:19-26`).

    **What Paperclip adds.** One agent's memory file travelled between company projects in the older-runner stub trial. Its optional coach proposes a change to the affected instruction or skill, an example of applying a lesson where it will be read. The ordinary memory file is unreviewed. Neither that file nor a person's acceptance of a coach proposal establishes that recalling the lesson improves outcomes. This leaves A, a reviewed change to the affected file, as the recommendation.

    **What the forks add.** A standing rule backed by a person's message, automatic fact curation and a separately attributed outcome offer three ways of deciding who may change memory. The source readings leave open whether recalling a lesson improves later work. A reviewed change to the file where the lesson applies remains my recommendation. [Memory and retrospective review in forks](#memory-and-retrospective-review-in-forks)

    **Why A.** No system has shown that recalled lessons change outcomes: not the article, whose author calls its half-lives "starting points I picked, not measured values", not Orkas, whose reflection was never seen running, and not the Symphony, where one experiment, `readers-left-behind`, measures one lesson's lines by the share of tasks sent back in each arm (`docs/history/dreams/2026-12-02.md:124-139`). A store would hold 4 rows after two dreams, the first dream's 2 not recurring in the second's window and the second's 2 not yet read again, so ranking, fading and recall have nothing yet to work on. What weakens A: n = 2 dreams; no measure of recall beyond that one experiment; the reviewer's approve on the first two lesson commits rests on the landing rules, not on the board's record; and the files the next lessons would go in are near their lines, 42 bytes left in the shipped orchestrator skill and 70 in the executor's finish step, so the 431 bytes of `readers-left-behind`'s lines, if kept, fit in no file of the shipped work skill (293 bytes at most) without a cut or a raise (`crates/symphony/tests/hooks/size_lines.toml:18,23-28`). The strongest point against A is your **dream-experiments** note: a lesson read from a file cannot be split by arm; A answers it with brief lines in one arm, kept by their figures, as the second dream's experiment `readers-left-behind` does, and the board ends such a trial by asking for the kept lines as a committed change, where a kept model goes straight to its store (`docs/workflow/TASKS.md:3810-3816`). Two dreams have run, and you approved A on both cards the judgement after two asked (**dream-filed-by-the-land**, **refactor-review-added**), both built: the land files each dream and refactor review at its `[dreams]` count (`crates/tasks/src/dreams.rs:456`); neither names a lesson's home. The second dream was the first test of what would reopen the card, and it does not reopen it: neither of the first dream's 2 lessons recurred, and it added 2, one for the executor on trial and one for the orchestrator, not many more (`docs/history/dreams/2026-12-02.md:56-57,69-73,94-157`). What would reopen it: a later dream in which an instruction lesson recurs or many more appear across roles; a file that carries lessons growing past a size you state (you have stated none: the repository's lines are a file's size plus a tenth, raised only by an orchestrator's gate decision, `docs/workflow/CHECKS.md:860-866`); or you saying every lesson must be kept by its figures, not only those that can be split, which favours B.

    **Earlier verdicts checked.** **dream-trigger**, "[2026-12-01 09:59] owner · approved — A. same type of count should apply to the release candidates too.": it settles the "after a given amount of tasks" half of the request; stated, not asked, and it decides nothing on where a lesson lives. **dream-first-step**, "[2026-12-01 09:52] owner · approved — A": dreams file findings as tasks, which is A's path, judged after two dreams. **dream-applied-kinds**, "[2026-12-01 10:00] owner · rejected — anything really. Not need to limit what it can change or not.": a dream's task may already change `RULES.md`, a skill or a page through review, so A needs no new permission, and whether moving a lesson into a rule needs you is decided and not asked. **dream-experiments**, "[2026-12-01 10:02] owner · rejected — a human deciding goes against the principles of self improvement. The ideal scenario is that those changes can be ideally measured or compared, and if reasonable confidence arrives a given version should be kept. If no answer can be derived, the experiment can be kept for a bit longer for more data to be conclusive.": the strongest point against A, answered above; no option makes you approve lessons by hand. **board-search-by-meaning**, "[2026-11-15 06:48] owner · approved — A for now.": B matches by words unless a new card reopens it. **surrealdb-leaves-the-code**, "[2026-11-22 19:55] owner · approved — A": why a store "as in the article" is not offered; your later words take up the article's kinds, not its engine, so they do not reopen it. **hosted-postgresql-database-boundary**, "[2026-11-17 20:43] owner · approved — A": a second store would need provisioning of its own. **board-pg-cutover**, "[2026-11-18 18:01] owner · approved — B sounds great": any table B adds is measured against the memory peak. **boards-per-project**, "[2026-11-26 08:13] owner · approved — B, but they may even reference the same base folder. They should have different settings including people, tasks, board, decision queue tho and they could use different folders.": a lesson on one board reaches one project. **dream-filed-by-the-land**, "[2026-12-02 05:49] owner · approved — A": the land files each dream at its count, which decides who files a dream, not where its lessons are kept. **refactor-review-added**, "[2026-12-02 05:50] owner · approved — A": a refactor review changes code without changing what it does and keeps no lesson, so it decides nothing here. A overturns none; B would change an agent's design text under **dream-first-step**, not a verdict of yours.

    **Where the detail is.** [[analysis/memory-layer#The article's model]], [[analysis/memory-layer#The Symphony's layer today]], [[analysis/memory-layer#Dreaming and refactoring tasks]], [[analysis/memory-layer#Where a lesson would live]], [dreaming](dreaming.md), [Orkas's memory and reflection](../../product/analysis/orkas-evaluation.md#memory-and-reflection).

Orkas's memory store, if copied once ([its card](../../product/analysis/orkas-evaluation.md#orkas-fusion)),
would keep its lessons wherever this card puts them; it argues for no answer here.

## An episode for each closed task: the trial

The trial ([method and limits](#the-episode-trial)) asked what a short record of one closed task,
made from what the board holds, would hold, how large it is against what a dream reads, and whether
readers given only the records find what the first dream found, on the 86 closes of its span (50
counted, 15 regenerator's, 19 owner's saves, 2 cancelled). Four records were generated after the
fact from the board's read routes by a script with no model, byte-identical on every run: the thin
record (counts, stage times, cost and the first line of each verdict asking for changes); the
fuller record (adding each such verdict whole, each assessment, block and cancel lines, follow-ups
named, runs at each tip, tokens and cost by role, and the brief); the fuller record without the
brief; and the executor's last post. **Option B is the fuller record stored without the brief, the
brief printed from the task's own row when read**; the thin record is not what B means.

**Sizes**, in bytes of UTF-8 over the 86 closes, against 1,326,146 bytes of brief and thread text,
a stand-in for what a dream reads, not its read:

| Record, 86 closes | Total bytes | Share of the text | Median a close |
|---|---:|---:|---:|
| fuller, with the brief | 430,811 | 0.325 | 4,319 |
| fuller, without the brief (B as stored) | 244,643 | 0.184 | 2,115 |
| the executor's last post (C) | 199,652 | 0.151 | 1,821 |
| thin (first run's) | 121,118 | 0.091 | 1,333 |

For the 19 owner's saves the fuller record with the brief is 1.20 of their text, longer than what it
sums up (0.58 for the 15 regenerator's). Bytes only: no tokens or cost, no dream run on records.

**What blind readers found.** Two readers a record, agents of one model given only its 86 records,
were graded on the dream's seven findings ([the table](#dreaming-and-refactoring-tasks)) by two
judges, agents working apart, who agreed on all 42 grades (counts, not shares): both readers of the
fuller record with the brief found at least five whole; the two without the brief four and three;
each reader of the last post 1, 3 and 4 whole and 2 in part, taking finding 1, and part of 3 and 4,
from one post on the board (#26360) that restates the dream design's examples (by both judges, 3
and 4 are still found from the tasks' own records; no grade moves); the thin record's one reader, on
the 50 counted closes, one whole and two in part. The readers' prompt named six kinds of pattern,
written by the trial's author after reading the dream, not from its brief or design; four line up
with six of the seven findings (1 and 2; 3 and 7; 4; 5), finding 6 with none. The same prompt went
to every record, so they compare fairly, but each count may be higher than an unprimed read gives.

**What the records hold**, by the judges against the raw threads: none holds the fifth finding,
which is on no task; the fuller record with the brief holds two whole and part of four, without the
brief one and part of five, the last post one and part of three. Every record lacks facts several
findings rest on (message posts, assessment reasons, the landing time, board-wide counts), and a
dream must cite post numbers: a record cannot replace the read; at best it shortens the search, by
an amount nobody measured.

**Close against land.** A task that needs review closes at its reviewer's approve, lands afterwards,
and can be moved back out of done; the records were made after both, and five fields misled readers.
Three of the four readers of the fuller record dated a landing four days early from its "closed"
time (the task `app/machine-person-name`, landed at post #26267), and all four wrote that stamps at
land are not kept, from a stamps line read after the branches were deleted: both come from making
the record after the fact (a record written at land was not tested), not from B as such: a pull
request merges only once its stamps stand, and a record written at land would read the gates before
the branch is deleted. The follow-ups field misled three findings (one does not hold): the board
held no follow-up link on the tasks checked, so B too reads them from thread text. Runs by tip,
lacking the flag that marks a run on uncommitted changes, misled one; the last post's fixed line,
both readers.

## What each episode answer would take

**A: No episode stored, as now.** A dream reads the board directly, as both dreams did. A command
that prints B's record from the board's tables when asked, storing nothing, is still A: the trial's
generator, not built or sized, which a later dream may file as a reviewed task
(**dream-applied-kinds**). A gives up an episode as one short text, so the article's episodes are
met only in part, and a dream that reads late loses what a record written at land would keep: runs
past the 14 days the board's server lists (`crates/symphony-api/src/runs.rs:234`) or past the 3,000
to 6,000 operations the recorder keeps for `just tasks runs`
(`crates/tasks/src/cli/machine_work/recorded.rs:41-46`), and the stamps as they stood at land. The
first dream's window was 7 days and the second's 19 hours
(`docs/history/dreams/2026-12-02.md:20-22`); how long a window lasts is each project's pace. The
branch diff goes with the branch under A and B alike (unavailable for all 36 fetched); the landed
change stays on main.

**B: The board writes a record.** Written with no model call from the board's own tables, when the
task lands, closes with no land (as covered or concluded) or is cancelled, and again if it moves out
of done: the trial's generator run then, its output stored. At land it would run where each land
files a dream, under the land's lock after the close (`crates/tasks/src/land.rs:2567-2574`); the
other moments are no land and need a write of their own (`crates/tasks/src/dreams.rs:15-18`). Its
costs, none sized: a key among the task's own fields, which needs no schema step, as a task's arm
shows (`docs/workflow/TASKS.md:3701-3705`), or a new table, an additive schema step (a change to
the board's tables each board applies at its next update, the pages still writing,
**schema-move-keeps-pages-writing**) that owes the consuming project no note
(`docs/workflow/CHECKS.md:172-174`), as the experiments' table is
(`crates/tasks/src/schema.rs:198-210`), with each board snapshotted before it moves
(**board-schema-at-update**); a writer whose rules read free text (the "blocked:" rule, needing its
colon, missed 2 posts of the 50 counted closes; follow-ups come from text); tests; and the memory
peak, not measured against the 512 MiB the store is held to with thirty sessions writing at once
(**board-pg-cutover**, **board-pg-memory-at-ten-times**). Under A of
[the backend card](../../engineering/analysis/merge-one-backend.md#merge-backend), T3 Code's server
reached by a staged port, it is more Rust board code to port; the store is
[its own document](../../operations/analysis/merge-store.md); recall by meaning would reopen
**board-search-by-meaning**.

**C: The executor's last post, kept.** Copied into a field of the task. For 35 of the 86 closes
there is no executor's post (the 15 regenerator's, the 19 owner's saves, and one task filed for a
failed release check, closed as covered by another), so the record is a fixed line, which led both
its readers to a finding that holds only in part or not at all. The post is already on the thread a
dream reads, and it is the executor's own account, which no reviewer checks as a record. A summary
in a fixed form asked of the executor at the move to review is not offered and was not tried.

## The choice: an episode for each closed task

The card decides whether the board stores a short record of each finished task, an episode, or a
dream keeps reading each task's thread, as it does now. B would be weakened by a second span of
tasks, or a second board, where readers given B's record (the trial's fuller record) find no more
than readers given the executor's last post. No answer to
[the backend card](../../engineering/analysis/merge-one-backend.md#merge-backend), which asks how the
merged product has one backend, changes this card. Under that card's A, a staged port to T3 Code's
server, the board's records stay a Rust program on PostgreSQL through every stage but the last;
under its B, C and D they are unchanged.

- [ ] **memory-episode-written** — You noted that the article "adds episodes and lessons". Should the board store a short account of every finished task? A: keep the task thread as the record the dream reads. A future command could print an episode on demand. B: have the board build and store one from its tables at landing, closure or cancellation, and refresh it if the task reopens. C: store the executor’s closing post in a field. Recommended: A for now. The trial reconstructed every tested account from board data, without a model and with identical output on each run. All 86 closes fell within the 14-day build-and-test history served by the board. The trial leaves older tasks an open question. Approve and say A, B or C in the note, or comment. [[analysis/memory-layer#The choice: an episode for each closed task]]
  [2026-12-03 16:34] agent — Posted for the board task `docs/t3code-merge-evaluation`.

    **What was measured.** Bytes, on one window of one board: the 86 closes of the first dream's span (50 counted, 15 regenerator's, 19 of your saves, 2 cancelled). Against 1,326,146 bytes of brief and thread text (a stand-in for what a dream reads, not its read), B's record read with the brief is 430,811 bytes (0.325) and as stored 244,643 (0.184; 2,115 a close at the median), C 199,652 (0.151), the first run's thin record 121,118 (0.091). For your 19 saves, B's record with the brief is 1.20 of their text, longer than what it sums up (0.58 for the 15 regenerator's). Nothing was measured in tokens or cost, and no dream was run on records.

    **A, no episode stored.** No table and no change to the board's tables. A command printing B's record on demand would be the same generator the trial ran; it is not built or sized, and a later dream may file it. A gives up an episode as one short text, and a dream that reads late loses what ages out and a record written at land would keep: runs past the 14 days the board's server lists (`crates/symphony-api/src/runs.rs:234`) or past the 3,000 to 6,000 operations the recorder keeps for `just tasks runs` (`crates/tasks/src/cli/machine_work/recorded.rs:41-46`), and the stamps as they stood at land. Dreams run on any project that sets `[dreams] every` (`crates/tasks/src/dreams.rs:6-9`), so how long a window lasts is each project's pace, not this board's.

    **B, the board writes a record.** It costs, none of it sized, a place to keep it, a writer whose rules are literal (the "blocked:" rule missed 2 posts of the 50; follow-ups come from thread text, as the board held no follow-up link on the tasks checked), tests, and a memory peak not measured against the 512 MiB the store is held to with thirty sessions writing at once; under the backend card's A it is one more piece of Rust board code to port. The place is a key among the task's own fields, kept with no table as a task's arm is (`docs/workflow/TASKS.md:3701-3705`), or a table of its own, an additive step each board takes at its next update and that owes the consuming project no note (`docs/workflow/CHECKS.md:132-140`, `:172-174`), as the experiments' table is (`crates/tasks/src/schema.rs:198-210`). Its write at land would go where each land files a dream, under the land's lock after the close (`crates/tasks/src/land.rs:2567-2574`); a cancel, a move out of done and a close as covered or concluded are no land (`crates/tasks/src/dreams.rs:15-18`), and each needs a write of its own. It cannot replace the read: a dream must cite the threads' post numbers, and B's record with the brief holds two of the seven findings whole and part of four, without the brief one and part of five; none holds the fifth. As a reading aid on that one window, both readers of B's record with the brief found at least five of the seven whole, and the two without the brief four and three (two readers a record, two judges who agreed on all 42 grades: counts, not shares). The readers' prompt named six kinds of pattern written by the trial's author after reading the dream, four of which line up with six of the seven findings; it was the same for every record, so they compare fairly, but each count may be higher than an unprimed read would give. Five fields misled readers: the closed time dated a landing four days early and a stamps line read after the branches were deleted said stamps are not kept, both from making the record after the fact, and a record written at land, the moment B names, was not tested; the follow-ups field misled three findings, runs by tip one, and C's fixed line both its readers.

    **C, the executor's last post.** 35 of the 86 closes have no executor's post, so the record is a fixed line, which misled both its readers. It copies a post the dream already reads, and it is the executor's own account, checked by no reviewer as a record. Its readers each found findings 1, 3 and 4 whole and 2 in part, finding 1 and part of 3 and 4 through #26360, a post that restates the dream design's own examples (no grade moves); C's records hold one finding whole and part of three.

    **What Paperclip adds.** A server can write a short account of a run without a model and put it in the next prompt. That happened in 36 of 66 run prompts on the older runner with a stub. The handoff is rewritten while the issue is open. B would write once at task close for a later dream, and C takes the executor's final post. The handoff trial measured neither a dream's cost nor a change in its findings, so A remains the recommendation.

    **What the forks add.** Swarmcode records bounded activity summaries and marked notes. T3factory reviews recurring failures. Neither comparison measures writing an episode at task closure and using it in a later dream. A remains my recommendation for now. B would preserve evidence that eventually ages out of the reconstructed history. [Memory and retrospective review in forks](#memory-and-retrospective-review-in-forks)

    **Why A.** A stored record holds nothing a dream could not print while the board still serves what it reads; an episode cannot replace the read; and what storing one would save a dream was measured in bytes only, with no dream run on records. A is not "never": your **dream-applied-kinds** and **dream-experiments** words leave a dream free to file the print command, or B, once a measure shows the need. The trial measured bytes, not tokens, and the record that read best can be printed on demand under A. What weakens A: the fuller record did more as a reading aid than the others on that window; A loses what ages out for a dream that reads late; and the print command it leans on is not built, though `just tasks show SLUG` prints a task's stage times and its tokens and cost by role and by round (`docs/workflow/TASKS.md:3617-3620`, `:3962-3975`). What weakens B: a closed task's tokens can still change, as `just tasks reread` adds calls no beat counted to the task that held them (`docs/workflow/TASKS.md:3989-3996`), so a record stored at land keeps figures a later read corrects, and for a task Codex worked a floor (`:3972-3975`). What would change it: a dream run twice on the same window, once on the threads and once with B's record printed beside them, with tokens and cost from the usage table and findings and post numbers compared (the same findings for fewer tokens makes the print command worth filing, which is still A; it favours B only if writing at land keeps something the print loses); a dream that needed a fact the board no longer serves back (then B); or you saying an episode is wanted as a record for its own sake, a page in the product or recall into briefs, measured or not (then B). Two dreams have run, and neither names a fact it could no longer read: the gaps each lists are of tokens and of what the count takes (`docs/history/dreams/2026-12-01.md:221-227`, `docs/history/dreams/2026-12-02.md:225-233`). The twice-run dream cannot be one of the board's experiments, as a dream task takes no arm (`crates/tasks/src/experiment.rs:47-53`), so it stays a run by hand. Under **memory-lesson-home** B, a lesson as a record on the board, the wish for an episode as a record would weigh more here; neither card waits on the other.

    **Earlier verdicts checked.** **dream-trigger**, "[2026-12-01 09:59] owner · approved — A. same type of count should apply to the release candidates too.": it sets the dream every 50 counted closes, the window a record would serve (86 closes in 7 days the first time, 91 in 19 hours the second, `docs/history/dreams/2026-12-02.md:19-30`). **dream-first-step**, "[2026-12-01 09:52] owner · approved — A": dreams first, with no code; after two dreams their findings and costs decide what is built; it names no episode, and two dreams have run. The two cards they led to name none either. **dream-filed-by-the-land**, "[2026-12-02 05:49] owner · approved — A": each land files a dream at its count, the point where B's write at land would go. **refactor-review-added**, "[2026-12-02 05:50] owner · approved — A": you chose a review filed on a count over the recommended B, which left it for a dream to file when its record called for one (`docs/workflow/analysis/dreaming.md:645`); A here leaves the print command to a later dream in the same way, so that answer leans against A as a matter of taste, though it decides nothing here. **dream-applied-kinds**, "[2026-12-01 10:00] owner · rejected — anything really. Not need to limit what it can change or not.": a dream may file any change, so A is not "never". **dream-experiments**, "[2026-12-01 10:02] owner · rejected — a human deciding goes against the principles of self improvement. The ideal scenario is that those changes can be ideally measured or compared, and if reasonable confidence arrives a given version should be kept. If no answer can be derived, the experiment can be kept for a bit longer for more data to be conclusive.": a change is kept once measured or compared, and an episode's effect on a dream was not measured in tokens, cost or a dream run. **board-pg-cutover**, "[2026-11-18 18:01] owner · approved — B sounds great", and **board-pg-memory-at-ten-times**, "[2026-11-19 02:40] owner · approved — B": the measured memory peak a new table was not run under. **board-schema-at-update**, "[2026-11-12 10:20] owner · approved — I didn't say which one I approved did I. C makes sense to improve upon A. while we don't have a dedicated build service.", and **schema-move-keeps-pages-writing**, "[2026-11-19 08:04] owner · approved — A": what a new table owes, and that an additive step keeps the pages writing. **hosted-postgresql-database-boundary**, "[2026-11-17 20:43] owner · approved — A": a stored episode would sit in each project's own database. **surrealdb-leaves-the-code**, "[2026-11-22 19:55] owner · approved — A": the article's own store, with its half-lives and expiry, is not on offer. **board-search-by-meaning**, "[2026-11-15 06:48] owner · approved — A for now.": records embedded for recall by meaning would reopen it. None decides this card, and no option overturns any of them.

    **Where the detail is.** [The trial](#an-episode-for-each-closed-task-the-trial), [what each answer would take](#what-each-episode-answer-would-take), [how it was measured](#the-episode-trial), [dreaming](dreaming.md), [the store](../../operations/analysis/merge-store.md).

## How it was measured

### The episode trial

**What was read.** The Symphony's own board, live and read only, on 2026-12-01, hours after the
dream's report (13:33Z) and both lesson commits: the first run from 21:09Z to 21:20Z, the second
from 22:38Z to 22:40Z. The two runs sent 1,048 requests, 688 in the first and 360 in the second,
every one a GET to the machine's own server's read routes on the loopback, all answered 200, none
refused; nothing was written on the board. The ten read routes per close: task-page, task-brief,
task-history, task-thread, task-timeline, task-tokens, task-attempts, task-gates, task-diff and
runs; the first run also read the board's listing, the window's timelines and three window-level
routes. The first run's request starts were paced 250 ms apart by its code; its log stamps answers,
not starts, and 292 of its 687 gaps are shorter, so the spacing rests on the code. The second run's
log stamps starts and ends: starts at least 301 ms apart, none before the previous answer ended.

**The window.** 86 closes from 2026-11-25 to 2026-12-01: 50 counted (23 app, 11 tools, 7 tests,
6 docs, 3 perf), 15 regenerator's, 19 owner's saves, 2 cancelled. The counts match the dream
report's; the report names no slugs, so membership was derived by its rule, not checked. Thread
lines after the report's commit (`51a70e87b`) were left out; none were there. The first run's thin
record alone reproduced the report's window figures within rounding on its 50: $613.44 against
$613.42, 42 approves, 8 sent back by 11 verdicts asking for changes.

**How the records were generated.** A script over the saved answers, with no model, clock or
network. Run twice, its 344 records (346 files with two index files) were byte-identical; the
check's third run gave the same files. As a check that no record carries the dream's own
conclusions, the generator holds none of 59 terms read from the report's findings, and each of the
73 hits of them in 28 record files is a figure the generator computed, a post's number, or text of a
post or brief on the record.

| Record | What it holds |
|---|---|
| thin (first run's) | slug, kind, title; filed, closed, lead time; each stage with its length and mover's role; rounds by verdict and moves out of done; each changes verdict's first line, cut at 400 characters; the count of assessments and the last one's stamps; the stamps read now; sessions by role; runs by end and red by pipeline; tokens, cost and cost by role; the landing commit; posts by kind and the brief's byte count |
| fuller, with the brief | the thin record (its stamps line headed as read after the branch was gone), plus each changes verdict whole, each assessment cut before its reasons, every block and cancel line, follow-up tasks named on the thread, runs grouped by tip, tokens and cost by role, and the brief whole |
| fuller, without the brief | the fuller record less the brief |
| the executor's last post | the last post by the executor before the last move into review, or a fixed line where there is none (35 of the 86) |

**How bytes were counted.** Bytes of UTF-8. The text meter is the brief plus the text of every
thread line: 1,326,146 bytes over the 86 (brief 184,445; posts 725,790; verdicts 262,001; system
lines 153,910) and 1,207,439 over the 50. The larger meter of every answer the routes served is
6,556,829 bytes over the 86 and 5,785,040 over the 50. Control: 1,000 bytes added to one record
raise the total by exactly 1,000 (430,811 to 431,811).

| Record, 50 counted closes | Min / median / max | Total | Share of text | Per close |
|---|---|---:|---:|---|
| thin | 834 / 1,404 / 4,414 | 76,975 | 0.064 | 0.020 / 0.078 / 0.212 |
| fuller, with the brief | 3,702 / 5,214 / 24,612 | 343,266 | 0.284 | 0.113 / 0.311 / 0.997 |
| fuller, without the brief | 1,042 / 2,385 / 18,924 | 182,735 | 0.151 | 0.080 / 0.147 / 0.344 |
| last post | 104 / 3,701 / 9,394 | 192,692 | 0.160 | 0.013 / 0.217 / 0.337 |
| text (the meter) | 5,980 / 18,762 / 217,284 | 1,207,439 | 1 | |

| Record, 86 closes | Min / median / max | Total | Share of text | Per close |
|---|---|---:|---:|---|
| thin | 834 / 1,333 / 4,414 | 121,118 | 0.091 | 0.020 / 0.124 / 0.752 |
| fuller, with the brief | 2,090 / 4,319 / 24,612 | 430,811 | 0.325 | 0.113 / 0.477 / 1.524 |
| fuller, without the brief | 1,042 / 2,115 / 18,924 | 244,643 | 0.184 | 0.080 / 0.247 / 1.029 |
| last post | 98 / 1,821 / 9,394 | 199,652 | 0.151 | 0.013 / 0.119 / 0.337 |
| text (the meter) | 1,575 / 10,040 / 217,284 | 1,326,146 | 1 | |

"Per close" is min / median / max of each close's own share. Over the 36 closes outside the count
(the regenerator's, the owner's saves and the cancelled; 118,707 bytes of text): thin 44,143
(0.372), fuller with the brief 87,545 (0.737), without it 61,908 (0.522), last post 6,960 (0.059).
The fuller record with the brief by class: regenerator's 0.58 (31,617 of 54,288), owner's saves 1.20
(46,286 of 38,491), cancelled 0.37 (9,642 of 25,928). Over the 50, the brief is 160,531 of the
fuller record's 343,266 bytes.

**Who read blind and who graded.** Two readers a record (the fuller record with and without the
brief, and the last post), each given only its folder of 86 records, on one model. Two judges a
record, agents too, working apart and given the returns whole, graded each reader on the seven
findings (found, in part, not found), what the records hold (yes, in part, no) and every other
finding against the raw threads. Where the two judges split, a third reading of the raw threads gave
the consolidated grade, which is a third judgement, not a measurement.

| Reader | Found whole | In part | Not found |
|---|---|---|---|
| fuller with the brief, 1 | 1, 2, 3, 4, 7 | 6 | 5 |
| fuller with the brief, 2 | 1, 2, 3, 4, 6, 7 | none | 5 |
| without the brief, 1 | 1, 2, 3, 4 | 6 | 5, 7 |
| without the brief, 2 | 1, 2, 4 | 3, 6, 7 | 5 |
| last post, 1 | 1, 3, 4 | 2 | 5, 6, 7 |
| last post, 2 | 1, 3, 4 | 2 | 5, 6, 7 |

| Records hold | Judge 1 | Judge 2 | Consolidated |
|---|---|---|---|
| fuller with the brief | yes 3, 4, 6; in part 1, 2, 7; no 5 | yes 2, 3, 4, 7; in part 1, 6; no 5 | yes 3, 4; in part 1, 2, 6, 7; no 5 |
| without the brief | yes 1, 4; in part 2, 3, 6, 7; no 5 | yes 4; in part 1, 2, 3, 6, 7; no 5 | yes 4; in part 1, 2, 3, 6, 7; no 5 |
| last post | yes 3; in part 1, 2, 4; no 5, 6, 7 | the same | the same |

The six readers made 81 findings; 56 were graded by both judges of their record as beyond the
dream's seven: 19 hold, 35 hold in part and 2 do not, on the consolidated grades (fuller with the
brief 16: 7, 9, 0; without the brief 16: 2, 13, 1; last post 24: 10, 13, 1). The judges of a record
differ on 18 of the 56. They differ on none of the 42 reader grades, and on 4 of the 21 grades of
what the records hold (the fuller record with the brief on findings 2, 6 and 7, without it on 1),
all consolidated as in part.

**The first run.** The thin record and the last post on the 50 counted closes, one reader and one
judge each.

| Record, first run | Bytes over the 50 | Found whole | In part | Not found | Other findings |
|---|---:|---|---|---|---|
| thin | 76,975 (0.064) | 1 | 2, 3 | 4 to 7 | 7, all in part |
| last post | 192,692 (0.160) | 1, 3 | 2 | 4 to 7 | 16: 9 hold, 6 in part, 1 cannot tell |

Findings 4 to 7 were untested there, not lost: finding 5 is on no task, and 4, 7 and part of 6 rest
on the 36 closes the first run made no record for. Its last-post reader's findings 14 to 18, which
its judge's cut input did not hold, were graded by the second run's two judges; its 10 "could not
tell" entries are ungraded.

**Checks and audits.** A skeptic is an agent that rechecks a trial's claims against its data; an
audit checks a trial against what it was asked; a repair corrects the writing with no new run. The
first run was checked by its skeptic and audited twice (verdicts "rerun part" and "repair"); both
audits found its record much thinner than the episode described. The second run answered them: it
generated the fuller record with and without the brief for all 86 closes rather than 50, fetched the
36 closes outside the count, left out posts after the report's commit, ran the generator twice,
traced the dream's words, gave each record two blind readers and two judges, graded the first run's
findings 14 to 18, and corrected the first run's pacing line and three lines of its check. Not done:
the first run's 10 "could not tell" entries, a blind read of the thin record on the 86, and two
lines of the first check, left as they were. The second run was checked by its skeptic (118 claims;
5 refuted and 9 overstated, corrected in place; "stands with corrections"), audited twice under the
name `episode-trial-86` (both "repair", agreeing that every figure, grade and count reproduces),
repaired with no run, and the repair checked ("repaired after my fixes").

**Limits.**

- One window of one board, read live hours after the dream; lines posted after a close and before
  the report's commit stay in.
- Records were generated after the fact from the read routes, not written at close or land.
- Bytes of UTF-8, not tokens or cost; no dream was run on records.
- The text meter is a stand-in for the dream's read; it leaves out the dream's stats, day files,
  stamp catalogue, cards and the orchestrator's transcript.
- Two readers and two judges a record, on one model (one each in the first run); found and holds
  are judgements, and a consolidated grade is a third judgement.
- The readers' prompt named six kinds of pattern, written after reading the dream; four line up
  with six of the seven findings (tasks waiting on a person with 1 and 2; a check that never fails
  or never runs with 3 and 7; a gap in what the board records with 4; a wasteful step with 5), and
  finding 6 with none, so counts may be higher than an unprimed read gives.
- Both last-post readers took finding 1, and part of 3 and 4, through #26360, which restates the
  dream design's examples.
- The stamps line reads the gates after the branches were deleted, and "closed" is the board's
  close, not the landing.
- 35 of the 86 closes have no executor's post, so the last post is a fixed line for them.
- Finding 5 is on no task: no per-task record can hold it.
- For the 19 owner's saves the fuller record is longer than their text (1.20).
- Field rules are literal: "blocked:" needs its colon; the follow-up rule takes any listed task a
  line with "filed" or "follow-up" names; assessments are cut before their reasons; runs by tip drop
  the dirty flag (which marks a run on uncommitted changes); diffs were unavailable for all 36
  fetched.
- Five fields misled readers: the closed time, the stamps line, follow-ups named (the board stores
  no follow-up link on the tasks checked; the link is only in a child's brief text), runs by tip
  without the dirty flag, and the last post's fixed line.
- The runs route serves 14 days; all 86 closes are inside. 20 of the 86 record no tokens (the 19
  owner's saves and the verify task of one failed release check), which bears on tokens and cost by
  role.
- The thin record was read blind on the 50 only, and is not option B's size.
- The scan for people's names knows three names, by hash, as whole words.

### What was read for the rest

- The article, as saved: both parts and their schema, seed and query files, read, not run. Its
  linked post on filtered vector search is a 404 page and was not read.
- The code and documents named above in the four checkouts. Paperclip's role trial supplied
  the cross-project file and continuation prompt observations. The other comparisons here are
  source readings. The
  Symphony's code and documents were read at `b28ecf796` and checked again at `b67d872b2`, 100
  commits later: every line citation of the repository is numbered at `b67d872b2`, and each
  statement about the Symphony holds there. The trials ran against `b28ecf796` or the installed
  release, as each says, and their figures were not taken again.
- The dreaming design, both dream reports, the first refactor review's report and the
  orchestrator's page are read at `b67d872b2`. The page's sizes are `git show` of it at
  `cc20b71ea^` (3,690), `cc20b71ea` (3,904), `fe9d83e1c` (3,901), `dca30d752` and `b17a92ed2`
  (4,019), `c4262592a` and `65301bd42` (4,076), and `b67d872b2` (3,983); `fe9d83e1c` also takes the
  orchestrator's `SKILL.md` from 6,933 to 7,033 bytes installed and from 6,876 to 6,976 in
  `crates/symphony/shipped/`. The other sizes at `b67d872b2` are `wc -c` there. The lesson commits
  are `cc20b71ea` (`skills/owner-wait-holds-no-task`, 14:53Z) and `fe9d83e1c`
  (`skills/orchestrator-waits-without-timeout`, 17:11Z), after the first report at 13:33Z on
  2026-12-01, and `d3e9ccfbc` (`tools/land-after-merge-is-quiet`, 08:46Z), after the second at
  08:17Z on 2026-12-02; finding 4 of the first landed as `97c7f9f2d`
  (`tools/concluded-task-closes-done`). The board's experiments are the commit `c4262592a`
  (`tools/experiments-decided-by-their-figures`). The 431 bytes of `readers-left-behind`'s lines
  are `wc -c` of the quoted lines in the second report
  (`docs/history/dreams/2026-12-02.md:132-136`), without their quote marks and last line end.
- This evaluation's working analyses, each audited: the memory layer (audited as
  `concept-memory-layer`: two audits, "repair"; repaired, the repair checked, reconciled), the
  concept model (`concept-model`, "good with stated limits"), the Orkas architecture
  (`architecture-orkas`, repaired) and the Orkas inventory (`inventory-orkas`, "repair", on who
  writes project memory, which this document takes from the code). Their limits, where this document
  relies on them: Orkas's whole prompt was not measured; Orkas is read from code only, and its
  public tree is a stripped edition (sign-in, sync, the relay and auto-update absent); an executor's
  reading is a range, plus package guides; whether a vector extension installs on a hosted board is
  unknown; the article's filtering inside the vector walk is its author's claim; whether Orkas's
  code enforces its prompt line on changing memory "only with user authorization" was not checked;
  T3 Code's workflow store was not searched for prompts; the dreaming author's figures are read, not
  recomputed; the dream report's figures are its author's, and its split into lines and machinery
  this evaluation's; no system measures whether recalled memory changes outcomes.
- Search by meaning, from `docs/engineering/analysis/code-review-2026-11.md:163`: on ten real
  queries of the consuming project, 0.82 of the top five results on target against 0.76 for
  keywords; then, with the model the owner chose, 0.82 for words and meaning together against 0.80
  for words alone (one more useful result in fifty) and 0.74 for meaning alone. Neither was
  measured on lessons.
- The feature-map counts, from [the feature map](../../product/analysis/merge-feature-map.md)'s
  data.

## Not established

- Whether recalled memory changes outcomes, in any system.
- Tokens and cost of a dream reading records against reading threads, and any dream run on
  records.
- A record written at close or at land: every record was made after the fact.
- More than one window, one board, two readers a record; the thin record read blind on the 86.
- A size in files or days for either card's B or C, or for the print command.
- The board's memory peak with an episode or lesson table, with thirty sessions writing at once.
- Whether a dream's window ever outruns what the board serves of runs (14 days on the server, 3,000
  to 6,000 operations in the recorder): two windows seen, of 7 days and of 19 hours.
- Whether a lesson carried in one arm's briefs lowers what review sends back: the experiment
  `readers-left-behind`, which the board reads each time 25 more of its tasks have landed
  (`docs/operations/PROJECT_FILE.md:662`).
- The trials proposed and not run: word search ranking the right lesson, the bytes an executor
  reads with lessons added, a planted harmful lesson, and a lesson table's fit in the board's
  store.
- Whether `memory-lives-in-the-repo` allows a lesson record in the board's database.
- That each lesson task had a reviewer's approve, from the board's record.
- Whether the board keeps a follow-up link on tasks beyond those the trial checked.
- The first run's 10 "could not tell" entries.
- Orkas's reflection or Paperclip's optional Reflection Coach improving outcomes in a live run.
- Whether a real model uses Paperclip's continuation summaries effectively or its default Claude
  path carries the cross-project file observed on the older runner.
- Whether any shipped T3 Code workflow puts stored values in a prompt.
- Whether a board-launched Codex or Pi session keeps a memory of its own today.
- The article's linked post on filtered search.
