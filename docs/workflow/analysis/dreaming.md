# Dreaming and the refactor review

Two tasks that look back on a count. A *dream* reads the tasks closed since the last one and
changes what that record shows should change: a skill's words, a brief's shape, a check, a doc, a
setting. A *refactor review* reads the code that changed since the last one and refactors it. Each
change is applied outright or tried in an experiment and then decided. The ask and its words are on
the thread of the board task `docs/dreaming-and-refactor-cadence`. Of this page the board builds
the experiment alone, which it keeps and decides by its figures ([tried](#tried-an-experiment));
every other choice is a card at the place it decides, and nothing is filed until the owner answers.

"Measured" here means this repository's board on 2026-12-01, read only (`just tasks list --all
--json`, `just tasks show SLUG --json`, `just tasks runs`, `just tasks stats`, and the Reports
page's landed tasks, `/api/reports/landed`), with main at `b28ecf796`. Costs are the board's
estimates at API list prices read 2026-11-16, never money spent; tokens are recorded since
2026-11-21, so a cost before that is missing, not zero.

## The result

- **Half of what closes is no agent's work.** Of the last 50 top-level tasks closed, 23 were
  worked by agents and 3 were release reds; 10 were the regenerator's client builds, 12 were the
  owner's document saves and 2 were cancelled. A count of "tickets" that takes every close runs
  about twice as often as one of agent-worked landings ([what counts](#what-counts)).
- **50 is under a day here, or two weeks.** Agents' tasks landed at 60 to 90 a day from
  2026-11-14 to 11-23, 28 a day on average from 11-20 to 12-01, and 16 in all in the four days
  since 11-27.
- **A dream costs about what one task does.** Reading 50 closed tasks and writing what it found is
  the size of the analysis tasks already run here, which cost $11 and $15: $10 to $20. The 50
  tasks it reads cost about $620. A refactor review over 25 landings reads about 16,000 changed lines of Rust and TypeScript;
  the one run by hand cost $39 itself and $174 in the 17 refactors it filed.
- **The record holds findings worth acting on.** [Three from the last 50](#three-found-in-the-last-50):
  an approved task re-reviewed nine times while it waited for the owner ($41); small client
  landings that together crossed the client's size line, then four tasks to take it back ($22);
  and two results the board could only close as cancelled.
- **An experiment of 50 tasks settles very little here.** Task costs vary by a factor of 2.3 (one
  standard deviation), so 25 tasks an arm see only a change that halves or doubles the typical
  cost, and a quarter of tasks are sent back by review, so 25 an arm see only a change of 35
  points in that. A fifth off the cost needs about 445 tasks
  ([how many tasks give an answer](#how-many-tasks-give-an-answer)).
- **Most changes a dream proposes cannot be split 50/50.** A skill or a guide every agent reads
  from main, the board's code, a check that is red on main: each is one thing for every task. What
  can be tried is what differs task by task: the brief, the model a role is launched on, a line
  of instructions the brief carries.

## 1. The two recurring tasks

### The board's record

What a task leaves on the board, which both tasks read:

- its stages and how long each took (`just tasks show SLUG --json`: `stages`), and how often
  review sent it back (`bounces`);
- each review round's verdict, with what a `changes` named;
- its recorded builds and tests at each tip, red and green (`just tasks runs SLUG --tip SHA`);
- its tokens and cost by role and by round (`tokens`), and the landed tasks' cost, lines and
  review rounds by day (`/api/reports/landed`);
- why it was blocked or cancelled, the questions its executor asked, the follow-ups its reviewer
  left, and its assessor's stamps and reasons, all on its thread;
- the cards and their verdicts (`just symphony-status --json`), which say what is already decided.

### The dream

- **Reads** every top-level task closed since the last dream, its subtasks with it, done or
  cancelled, whoever worked it: the regenerator's and the owner's saves too, since a stale build
  cancelled is a finding as well. It reads the last dream's report first, to see whether what it
  applied moved what it was meant to move. It reads the open board, so a finding already in
  someone's hands is named and not filed twice.
- **Writes** a report under `docs/history/dreams/`, one file a dream, named by its date: each
  finding with its evidence, what it proposes and the measure it will be judged by
  ([what a proposal is](#3-what-a-proposal-is)). The report is its diff, so its task lands and
  closes like any other: a task that concludes with no diff can only be cancelled today
  ([the third example](#a-conclusion-the-board-can-only-cancel)). Then, for each finding, what
  [applied, or tried](#4-applied-or-tried) allows: a task filed ready, an experiment opened, or
  a card where the thing it decides is said.
- **Who runs it.** An executor on the `work` skill, its brief
  [the dream's template](../../../.agents/skills/task-orchestrator/dream.md) with this
  repository's words after it ([dream.project.md](../../../.agents/skills/task-orchestrator/dream.project.md)),
  on the model `[agents.models]` names for an executor (today `opus`). A role of its own in `[agents.models]`
  is a setting to add only if its model should differ.
- **What it costs.** The analysis tasks run here so far cost $11.03 (`tests/slow-tests-reviewed`,
  1.2 h) and $14.77 (`docs/product-docs-for-users`, 0.6 h, which also filed nine tasks). A dream
  reads more threads (one of the last 50 has 195 posts), so $10 to $20, and its assessor's few
  cents. The 50 tasks it reads cost about $620 at the mean of $12.44 a task, so a dream is 2 to 3
  % of the work it reads, before the tasks it files, which cost what tasks cost.

### The refactor review

- **Reads** the code main gained since the commit the last refactor review read (named in its
  report): every Rust and TypeScript file changed, with the guides of the packages it touches.
  Measured: since the 25th agent-worked landing back (`7da4cdade`), 185 such files, 14,335 lines
  added and 2,005 removed; since the 50th (`c874a2287`), 503 files, 29,582 and 6,611.
- **Writes** what the review filed by hand on 2026-11-21 (`tools/codebase-review-and-refactor`)
  wrote: its findings ranked by what each costs a reader or a change, the small ones carried out
  as slices of its own branch with their tests, and the larger ones filed as tasks. Its report
  goes under `docs/history/refactor-reviews/`, naming the commit it read to.
- **Who runs it.** An executor on the `work` skill, as for the dream, its model a setting, its
  brief [its template](../../../.agents/skills/task-orchestrator/refactor-review.md) with
  [this repository's words](../../../.agents/skills/task-orchestrator/refactor-review.project.md).
- **What it costs.** That review read the whole workspace (about 200,000 lines) and cost $38.88,
  $33.95 of it its executor, in 19.4 hours with eight slices. Its 17 filed refactors cost $173.97
  together, $10.23 each on average, and 5 of the 17 were sent back by review at least once. A
  review of 16,000 changed lines is smaller: an estimate of $15 to $40 with its slices, and $10
  a refactor it files. Every 25 landings, which cost about $310, that is 5 to 13 % before the
  refactors.

### What neither touches

- the board's data: both read it and write only their own task, its thread and what they file;
- a card's lines or an owner's verdict: a finding against a verdict is a new card that quotes it,
  never a change;
- behaviour, for the refactor review: a refactor changes no output, status or stored value, and
  every existing test stays as it is;
- a file an open task holds, named on the thread before each slice;
- another project's board: a project's dreams read its own.

## 2. The trigger

A dream is filed once a count of tasks has closed since the last dream, and a refactor review once
a smaller count has. The release cadence is the pattern ([RELEASES](../RELEASES.md#the-cadence)):
nothing ticks, each landing asks whether one is due, and the count is read from the record each
time, never added to.

### What counts

| a close | counted | why |
|---|---|---|
| a top-level task landed by an agent's work, a release red's fix among them | yes | the work the record is about |
| a dream or a refactor review | no | they would count themselves |
| what the regenerator filed (`generated/outputs-at-…`) | no | a build of main, no agent's work; 10 of the last 50 closes |
| the owner's save filed as a task (`docs/owner-save-N`) | no | the owner's own words delivered; 12 of the last 50 |
| a cancelled task | no | nothing landed; 2 of the last 50, 19 of the last 400 |
| a subtask | no | its parent counts once |
| a task sent back after it closed and landed again | once | as `just tasks stats` counts done per day |
| a task closed as covered by another landing, or as concluded with no diff | yes, filing nothing itself | an agent's work done, closed by no land: the next land counts it and files what is due |

Which landing is the regenerator's and which a save is one reading, the release cadence's
([RELEASES](../RELEASES.md#the-count)), which counts the same agents' landings toward a release
run ([its card](#dream-trigger)). This count follows it, and leaves out besides only what is its
own to: a dream or a refactor review, which would count themselves, and a cancelled task or a
subtask, which land nothing of their own.

The dream still reads what the count leaves out. Measured over the closes of the last 11 days:

| last closes | from | agent-worked | release reds | regenerator | owner saves | cancelled |
|---|---|---|---|---|---|---|
| 50 | 2026-11-26 | 23 | 3 | 10 | 12 | 2 |
| 100 | 2026-11-25 | 58 | 5 | 16 | 19 | 2 |
| 200 | 2026-11-23 | 131 | 14 | 30 | 19 | 6 |
| 400 | 2026-11-20 | 299 | 23 | 40 | 19 | 19 |

### How often that is

Counted tasks landed each day, by this machine's day, 2026-11-14 to 2026-12-01: 87, 83, 71, 89,
64, 73, 17, 59, 74, 58, 43, 23, 22, 7, 0, 0, 8, 1. So 50 is under a day at mid-November's pace,
two days at the 28 a day of 2026-11-20 to 12-01, and two weeks at the last week's; 25 is half
that. A count follows the work: a quiet week files no dream, since there is nothing new to read.

### The settings

```toml
[dreams]
every = 50            # a dream once this many counted tasks closed since the last; 0 is off
refactor_every = 25   # a refactor review likewise; 0 is off
```

With nothing written both are `0`, in this repository and in a consuming project alike: a dream
spends a project's money and reads its own board, so a project turns it on in its own
`symphony.toml` ([PROJECT_FILE](../../operations/PROJECT_FILE.md)), and `symphony init` writes
neither.

### Where the count is kept, and who files the task

- **Kept nowhere.** The count is read from the board each time: the counted closes since the
  newest dream task was filed, one read of the tasks. The newest dream marks where the next one's
  window starts, so the windows follow one another with no gap and no overlap, and nothing is lost
  when an ask is missed: the next one reads the whole window.
- **Asked at each land.** Once a land has closed its task, the board asks whether a dream or a
  refactor review is due, as it starts the regenerator, and files it if it is: `dream/DATE` or
  `refactor-review/DATE`, ready, from its template, for the orchestrator. Nothing waits on it.
- **Staffed as any ready task.** A live orchestrator staffs it at its next pass; with none, it
  waits ready, and `just tasks stats` shows it among the ready work with no executor.
- **One open at a time.** While a dream is open no second is filed, however many close; the count
  goes on from the open one's filing, so once it closes the next land files the next if the count
  is reached. A dream and a refactor review are each one of their kind and do not wait for each
  other.

- [r] **dream-trigger** — A dream (a task that reads the closed tasks and changes what they show should change) and a refactor review would each be filed by the board after a set number of tasks close, with nobody asking. Which closes count, and how many? A: 50 and 25 of the tasks agents worked and landed, leaving out the regenerator's builds and your own saves. B: 50 and 25 of every closed task, as "tickets" says. C: by the calendar, once a week each, whatever closed. Recommended: A. In each, a project that writes no number has neither. Approve and say A, B or C in the note, or comment. [[analysis/dreaming#2. The trigger]]
  [2026-12-01 09:20] agent — Posted for the board task `docs/dreaming-and-refactor-cadence`. Your ask: "a task that gets ran every X tickets (maybe 50?)", and the refactor one "could be less then 50".

    **What each means here.** Of the last 50 closes, 23 were agents' work and 3 release reds; 10 were the regenerator's client builds, 12 your document saves, 2 cancelled.
    - **A** reads 50 agents' tasks each time. At mid-November's pace that is a dream a day and a refactor review two or three times a day; at the 28 a day of the last fortnight, a dream every two days; at last week's pace, about one in two weeks.
    - **B** runs about twice as often, half of each window being builds and saves that carry no agent's work to learn from.
    - **C** runs on quiet weeks with little to read and waits a week on busy ones, when 300 tasks may have closed.

    **Why A.** The count measures what a dream learns from, and the regenerator and the saves are machinery whose own faults the dream still reads.

    **Off unless set.** `[dreams] every` and `refactor_every` are 0 when a project writes nothing, and this repository sets its numbers. A consuming project's board is its own data and its own choice.

    **Earlier verdicts checked.** No card sets a dream or any count of tasks. The release cadence counts landings for a release run, which this leaves alone.
  [2026-12-01 09:59] owner · approved — A. same type of count should apply to the release candidates too.
  [2026-12-01 10:02] agent — A it is: 50 and 25 of the tasks agents worked and landed. Your note is the board task `tools/release-cadence-counts-agent-landings`: the release cadence stops counting the regenerator's builds and your saves toward a run.
  [2026-12-01 10:23] agent · resolved

## 3. What a proposal is

A finding, its evidence, the change it proposes and how its effect would be seen:

- **The finding**, in a line: what keeps happening and what it costs.
- **The evidence**: the tasks it read, by slug, and the number: how many of the window, how many
  rounds, hours or dollars, the threads' post numbers where a reader can check it.
- **The change**: one change, of a kind [applied, or tried](#4-applied-or-tried) names, and the
  file or setting it changes.
- **How its effect is seen**: the measure the next dreams read, its value now, and what would show
  the change worked or did not. A change whose effect no record shows is not proposed.

A finding needs more than one task behind it, or a cost no single review would see. What one
task's reviewer already caught, a dream leaves alone.

### Three found in the last 50

Each was found by reading the last 50 closes the way a dream would. They show the kind of thing it
finds, not what it would apply: each names the kind of change and whether it could be tried.

#### An approved task kept current while it waited on the owner

- **Finding.** A task whose one missing stamp is the owner's is merged with main each time main
  conflicts with it, and each merge sends it back to review; the waiting costs agents' rounds.
- **Evidence.** `app/machine-person-name`, the dearest of the 50 at $123.07, needed the owner's
  stamp from its first assessment. Its reviewer first approved it on 2026-11-24 at `f029d5bd7`. It
  landed on 2026-12-01 at the owner's approve of `b532edf29`. Between them its orchestrator moved
  it back from done to review nine times, each for a merge of main that conflicted or a lint rule
  main gained, and its reviewer gave ten more verdicts. Rounds 3 to 13 cost $40.93. One of those
  verdicts was a real `changes`: once main's `app/signed-word-check` met the branch, the People
  page left out a sign-in field it still needed. Before the 50, `app/workflow-guard-panel` did
  the same twice ($15.40 after its second round). Of the 149 closes among the last 200 that were
  neither builds nor saves, two needed the owner's stamp.
- **Already in hand.** `app/owner-approve-by-orchestrator` and `app/task-page-approve-at-the-gate`
  (open) make the owner's approve reach the board sooner. Neither changes what happens to a branch
  while it waits.
- **Change.** While a task waits on nothing but the owner's approve, it is not merged to stay
  current; it is merged once, after the approve, if its pull request then conflicts, and the
  owner's approve carries over a merge whose own reviewer approves it. The kind: the owner's
  stamp, a task like any finding.
- **Seen by.** The rounds after a task's first approve, and their cost, on the tasks that need
  the owner's stamp. Two in 149 tasks is too few to split; each such task is read.

#### Small landings over the client's size line

- **Finding.** The embedded client crosses its size line through landings that each add a little,
  none of which owes a size measurement; the red then costs a raise and three tasks to take it back.
- **Evidence.** `tests/release-red-verify-size-check-15`: the client's three kept builds were
  2,755,669 bytes against a line of 2,680,000. Each build had grown 31,161 bytes since the last
  green, over eight landings: `app/timeline-zoom` 12,622, `app/timeline-quiet-bands` 12,088,
  `app/timeline-navigation` 4,098, `app/held-comments-in-review-queue` 1,567 and four under 400
  each; four of them, 25,209 bytes, among the 50. The two largest recorded `just lint-rs`,
  `just client-lint` and their browser rows at their tips, and no size measurement:
  [CHECKS](../CHECKS.md) asks for one only of a change that adds a dependency's weight. The red was answered by a raise of the line to
  2,860,000, then `perf/timeline-chunk-reduction`, `perf/client-jsx-esm-binding` and
  `tools/client-size-line-down` took it back: $22.06 with the red's own task. Over the board, 15
  release reds of the size check and 3 on main were filed from 2026-11-16 to 11-26; the six with
  tokens recorded cost $42.51.
- **Change.** A task that changes the client reports its build's size beside the line from the
  client build it already makes, with no release build, and a growth past a set number of bytes a
  build is posted with its evidence. The kind: a check that adds evidence, applied by the ordinary
  landing.
- **Seen by.** Size reds per 50 counted tasks, now 18 in the 11 days to 2026-11-26. It cannot be
  tried 50/50: the red is main's, made by both arms' landings together.

#### A conclusion the board can only cancel

- **Finding.** A task that concludes with a result and no diff, as `RULES.md`
  `workflow/simplest-thing-that-solves-it` asks, has no edge to close it but cancel, so the record
  counts finished work as abandoned.
- **Evidence.** `tools/cargo-gc-trial` (a measurement, cargo-gc not adopted, three tasks filed)
  and `tools/regenerator-clears-stale-client-builds` (13.36 GB deleted once, no code owed), both
  among the 50. `just tasks done` refused the first twice, as it is no subtask, and its
  orchestrator cancelled it as "Concluded, not abandoned". Of the last 19 cancelled top-level
  tasks, 5 concluded with a result and no diff, 8 were the regenerator's stale builds, 3 release
  reds fixed outside the repository or caused by the machine's sleep, 2 duplicates and 1 not
  needed. The five have no lead time in `just tasks stats` and no day in its done per day.
- **Change.** A board edge that closes a top-level task as concluded, naming the post that holds
  its result, as a close covered by another landing names that landing
  ([TASKS](../TASKS.md#a-task-another-landing-covers)). The kind: the board's code, applied by the
  ordinary landing with tests and review.
- **Seen by.** Cancel reasons: a cancelled task that concluded is none. It cannot be tried: the
  board has one set of edges.

## 4. Applied, or tried

The ask names two ways for a change: applied outright, or tried in an experiment and then decided.
Neither leaves a finding waiting on the owner: what is applied is filed and landed; a finding
that needs an experiment opens one, never a card, which runs until its figures decide; and only a
finding against an owner's verdict is a card.

### Applied outright

An applied change is a task the dream files, ready, with the finding as its brief and the measure
in it, whatever it changes: a refactor, a doc, a check, a per-role page or a brief, the board's
code, a setting, `RULES.md`, a shipped skill, the dream's own template and skill
([its card](#dream-applied-kinds)). No list of kinds holds a finding back. It is carried and
landed by the ordinary landing: its assessor names the stamps its diff needs from the catalogue
([needed stamps](needed-stamps.md)), a fresh reviewer approves it where `review` applies (a skill,
a rule, a check or code), and its pull request merges once they stand. Nothing new is built for
it.

What a finding does not do is reverse an owner's verdict: one that disagrees with a verdict is a
new card that links it ([before a card goes to the owner](../REVIEW.md#before-a-card-goes-to-the-owner)),
never a change. Example: 2 of the 39 `changes` verdicts among the last 200 closes named a new test
that a reviewer's mutation showed could not fail. Executors may not plant a fault
(`workflow/tests-after`), reviewers may (**reviewer-mutations**, approved B), so a dream that
wants executors to mutate puts a card, and applies nothing.

- [-] **dream-applied-kinds** — What a dream or a refactor review may change by itself, through the ordinary review and landing, with no card for you. A: refactors, docs that are wrong, a check that asks for more evidence, this repository's per-role pages and briefs, and the board's code where it falls short of what the rules ask; never `RULES.md`, the shipped skills, a limit, a budget, a model, a security rule or its own terms. B: A, and `RULES.md` wording that keeps each rule's meaning. C: refactors and wrong docs only; everything else a card. Recommended: A. Approve and say A, B or C in the note, or comment. [[analysis/dreaming#Applied outright]]
  [2026-12-01 09:20] agent — Posted for the board task `docs/dreaming-and-refactor-cadence`. Your ask: "Those changes should be either automatically applied or A/B experimented with to then be decided".

    **What each means.**
    - **A** puts on a task, reviewed by a fresh reviewer and landed with no card, the three examples' second and third kinds (a check for the client's size, a board edge for a conclusion). The first, the owner's stamp, is a card under every option.
    - **B** adds rule wording, which every agent reads; its reviewer would judge that each rule's meaning stayed, as the compaction of the rules was judged (`skills/rules-and-skills-compacted`).
    - **C** sends you a card for every finding that is not a refactor or a wrong doc: on the last 50, two of the three examples.

    **Why A.** It is what was done with the one-off reviews of 2026-11-21: the 23 tasks two of them filed all landed with no card. `RULES.md`, money and the loop's own terms stay with you because a loop that changes the words its agents work under, its own budget or its own trigger is the risk this design exists to keep small.

    **Earlier words checked.** Your words in chat on those three reviews, 2026-11-21, relayed on `tools/codebase-review-and-refactor`: "I should not need to act upon the result of the research - that is self improvement loop basically, their findings should generate tasks to be put into progress after it automatically". They were about three reviews you had ordered, not a standing loop that may change skills, settings and rules, so they do not decide which kinds; A follows them, and C would change them. **needed-stamps** (approved) decides the landing: each change takes the stamps its assessor names, so this card does not ask it.
  [2026-12-01 10:00] owner · rejected — anything really. Not need to limit what it can change or not.
  [2026-12-01 10:02] agent — Taken as decided by your words: no list of kinds. A dream files every finding as a task, whatever it changes, and each lands by the ordinary review and stamps. The first dream (`dream/2026-12-01`) has been told, and this document is being rewritten to say so (`skills/orchestrator-page-counts-dreams`).
  [2026-12-01 10:22] agent — Applied on the board task `skills/orchestrator-page-counts-dreams`. "Applied outright" now says a dream files every finding as a task, whatever it changes (`RULES.md`, a shipped skill, a setting, its own template and skill among them), and each lands by its assessor's stamps and review like any task. No list of kinds is kept. "What neither touches", "5. Risks" and the first example no longer hold anything back for a card, and the dream's brief beside the orchestrator's page files by the same rule. One line stays: a finding that disagrees with a verdict you gave is a new card that links it, never a change (`RULES.md` `review/decided-is-not-asked`). Your note is about what a dream may change, not about reversing your own decisions; say so if you meant that too.

### Tried: an experiment

A change that can be given to some tasks and not others, whose effect is not certain, is tried:
half the tasks filed after it get it, half do not, and the figures decide. A finding of that kind
opens an experiment, never a card: when the figures give the stated confidence the better arm is
kept, when they do not it runs on for more, and past its ceiling it ends with no difference seen.
Nobody is asked at any step. The board keeps it and decides it
([TASKS](../TASKS.md#experiments)).

#### An experiment's record

- **Opened** by the task whose finding it tries (a dream's): `just tasks experiment open NAME
  --from SLUG --measure MEASURE …`, naming what the trial arm changes, the measure it is judged
  by and the arm kept if the ceiling comes with no answer, all before any task is in it. The
  record keeps them, the settings in force when it opened, every reading and how it ended.
- **One open at a time.** A task holds one arm, so a second experiment would split the first's
  arms again. The next waits.
- **Off unless set.** `[experiments] on = true` in a project's `symphony.toml`
  ([PROJECT_FILE](../../operations/PROJECT_FILE.md#experiments)) lets one be opened; this
  repository sets it, and a consuming project has none until it does.

#### How a task is put in an arm

- **By its slug's hash, when it is filed.** While one is open the board writes the arm on each
  task it takes, in the filing's own write: the first bit of the slug's SHA-256, so the split is
  near half, nobody chooses it and anyone can check it. `control` gets what every task gets today,
  `trial` the change. The arm never changes.
- **Which tasks.** The top-level tasks filed while it is open, but the owner's (a save or a quick
  task, acknowledged on its one write, which waits on no read first, and a person's held task
  passed on, the quick task it is), the regenerator's
  (`generated/`) and the loop's own (`dream/`, `refactor-review/`), which are no agent's work or
  would try the loop on itself. A subtask takes none of its own: its parent's figures hold its
  work, and it runs on its top-level task's arm. A cancelled task is in no figure. An arm given by
  hand (`--arm`) is refused while one is open.

#### What differs between arms

Only what is given to one task and not another, and only in the trial arm:

- **A role's model.** The executor's, the reviewer's or the assessor's: `tasks launch` starts the
  role on the model of the task's arm, and `just tasks limits` names it for an Agent launch. Never
  the orchestrator's, as one orchestrator serves both arms.
- **Lines of a brief.** The board adds the trial's lines to the brief of each trial task as it
  files it, so every agent that reads the task reads them: a brief's shape, a line for its
  executor or reviewer, a check it asks for.

#### What it is judged by

Each landed task of the experiment gives one figure a measure, read from the board:

| measure | a task's figure | guarded by |
|---|---|---|
| `cost` | the log of its cost at the board's prices, its subtasks' with it; a task with none recorded gives none | `sent-back` |
| `sent-back` | 1 if review sent it back at least once, else 0 | `cost` |
| `lead` | the log of its time from filing to close | `sent-back` |

Cost and lead are read on a log scale because they spread by a factor (2.3 and 5.3 a standard
deviation, [below](#how-many-tasks-give-an-answer)): a change halves or doubles them. Each measure
has a guard that must not worsen, as each can be bought by doing less: cost falls when review is
skipped, which sends more back; fewer are sent back when tasks are made dearer; a shorter lead by
less care. A red after landing would guard all three, but no task's record holds one: a release
red names a range of commits, not a task.

#### How it is decided

By a rule made for looking more than once: the mixture sequential probability ratio test, whose
chance of ever naming a winner where none is stays under one minus the confidence however many
times it is read and wherever it stops. A fixed-sample test read at each set point does not: read
every 25 tasks to 300 at 95 %, it names a false winner about one time in five. The mixture test
needs no number of reads fixed in advance, as a group-sequential design does, which a board whose
tasks close unevenly cannot promise, and it is a closed form.

At each read, for each of the two measures, from the arms' figures:

- `n_c` and `n_t` the tasks with a figure in each arm, and the gap `d` between their means;
- `s²` their pooled variance (for `sent-back`, `p(1 − p)` of the pooled share sent back);
- `V = 1/n_c + 1/n_t` and `z² = d² / (s² V)`;
- the rule's figure `Λ = √(V / (V + τ²)) · exp(z² τ² / (2 (V + τ²)))`, with `τ = 0.5`: the
  changes it is most sensitive to are about half a standard deviation, a factor of 1.5 in cost
  (0.3 gave the same results);
- beyond chance when `Λ ≥ 1 / (1 − confidence)`, 20 at 95 %, with at least 10 tasks with a figure
  in each arm. The lower mean is the better arm.

At 95 % that is a gap of 0.89 standard deviations at 25 tasks an arm, 0.61 at 50 and 0.36 at 150.
Then, in this order:

1. **The guard read worse in the trial**: control is kept. The guard only vetoes: read worse in
   control it decides nothing, so only the measure named before the start can keep the trial, and
   the chance of keeping one where nothing changed stays the measure's.
2. **The measure read better** in one arm: it is kept.
3. **The ceiling reached**, the experiment's landed tasks at least `ceiling`: the arm named at
   opening is kept, the cheaper model or the arm without the lines, and the record says no
   difference was seen.
4. **Else it runs on** to the next set point.

A land that closes one of its tasks reads it once its landed tasks reach the next multiple of
`read_every` since the last reading; `just tasks experiment read` makes a read that is due by hand.

#### The settings, and why these

```toml
[experiments]
on = true          # experiments may be opened; nothing written is off
confidence = 0.95  # the confidence a winner is named at
read_every = 25    # the experiment's landed tasks between two reads
ceiling = 300      # its landed tasks past which it ends with no difference seen
```

Measured on simulated arms with this board's spreads (a log cost of standard deviation 0.84, 26.5
% sent back), each arm a task in two, read every 25 to 300 at 95 %, 3,000 runs a row:

| what is true | a winner named by 300 | median landed tasks at it | named the wrong way |
|---|---|---|---|
| no difference in cost | 1.8 %, each false | | |
| no difference in sent back | 1.2 %, each false | | |
| cost halved | 100 % | 75 | never |
| cost a third less | 90 % | 150 | never |
| cost a fifth less | 31 % | 200 | never |
| sent back halved, to 13 % | 48 % | 200 | never |
| sent back a quarter of today's, 6.5 % | 96 % | 125 | never |

Those rows read the measure alone. Read as the rule reads them, cost guarded by sent back, with
control kept at the ceiling (simulated as `experiment::rule`'s tests do, 1,000 runs a row, 2,000
for the first):

| what is true | the trial kept | the guard ended it, control kept |
|---|---|---|
| no difference in either | 0.9 %, each false | 0.4 % |
| cost halved | 100 % | none |
| cost halved, sent back doubled to 53 % | 75 % | 25 % |
| cost halved, sent back to 76.5 % | 18.5 % | 81.5 % |
| cost alike, sent back doubled | 1.1 % | 95 % |

A guard reads a harm only once it is beyond chance, as the measure reads its saving: a halved cost
is 0.82 standard deviations and read at about 75 tasks, sent back doubled from 26.5 % is 0.54 and
read later. So the guard stops a harm larger than the saving bought with it, and a smaller one
only some of the time.

- **95 %** keeps false winners under 2 %; at 90 % they rise to 3 % for an answer to a third less
  in cost at 125 tasks instead of 150.
- **25** is about a day of counted tasks at the last fortnight's pace. Reading at every land
  instead made 2.9 % false winners and no earlier answers.
- **300** answers a third less in cost nine times in ten: 11 days at 28 counted tasks a day, 75
  at the last week's 4. A ceiling of 400 answers it 97 % of the time and halving the sent back 65
  %, for four more days; a fifth less in cost needs more than either.

#### What deciding writes

- **The kept arm becomes what every task gets.** A trial model kept is written at once to the
  board's store as that role's model (`agents.models.ROLE`,
  [PROJECT_FILE](../../operations/PROJECT_FILE.md#the-boards-store)), which holds from the next
  launch and needs no landing. Trial lines kept are a committed change: the board's post asks the
  orchestrator to file them as a task into the template that carries them. Control kept changes
  nothing.
- **A line on the record**: each arm's tasks and mean on both measures, `Λ` for each, which end it
  came to and what was kept.
- **A post to `@orchestrator`** on the thread of the task that opened it, saying the same.

The owner reads every experiment and its figures (`just tasks experiment`, `just tasks experiment
show NAME`, and each arm's lead, review time and bounces in `just tasks stats`), and can end one by
hand (`just tasks experiment end NAME --why TEXT`), which keeps control. The tasks keep their
arms, so the comparison stays readable after.

#### How many tasks give an answer

Read once, at a fixed count, from the record (285 agent-worked landed tasks with cost, 324 landed
tasks for rounds), for an answer right four times in five, at the usual 5 % chance of a false one:

| measure | spread here | 50 tasks, 25 an arm, see | to see a smaller change |
|---|---|---|---|
| cost a task | a factor of 2.3 a standard deviation (log 0.84) | only a halving or a doubling of the typical cost | a fifth less: about 445 tasks; a fifth more: about 670 |
| sent back by review | 26.5 % of tasks | only a change of 35 points, to almost none or to 61 % | halving it, to 13 %: about 270 tasks |
| lead time | a factor of 5.3 a standard deviation (log 1.66) | only a change of 3.7 times | a fifth less: about 1,750 tasks |

The kinds of task here differ by about that much: the client's tasks (`app/`) cost a median of
$13.35 and 41 % were sent back, the tests' (`tests/`) $5.21 and 16 %. So 50 sees a change in cost
as large as that gap, and a change in rounds only if it is larger than that gap. At 28 counted
tasks a day, 270 is ten days; at the last week's 4 a day, over two months. The rule above reads
the same spreads, a price paid for reading more than once: it answers a halving of cost at about
75 tasks and a third less at about 150, and a fifth less seldom by its ceiling. A change that is
cheap to undo is better applied and read in the next dreams than held for an answer the count
cannot give.

#### What cannot be tried

- a change every agent reads from one checkout: `RULES.md`, a shipped skill, a guide, a package's
  `AGENTS.md`. Both arms' agents read main;
- the board's code, schema or edges: one board serves both arms;
- a check or a red on main, such as the size line: both arms' landings make main together;
- a setting with one value for the machine: the release cadence, `[limits]`, the orchestrator's
  own model;
- anything one orchestrator does for every task at once, unless it can read the arm;
- the loop itself: its trigger, this rule and its settings, and a security rule, which no
  experiment's arm can change and no trial's lines may ask an agent to skip.

These are applied or carded, and their effect is read before and after, with the week's pace and
mix beside it, since before and after differ in more than the change.

- [-] **dream-experiments** — When a change can be given to half the tasks, the board would split the next tasks 50/50 by a hash of their slug and you would decide from each half's figures. How long does an experiment run? A: 50 tasks, then decided, as you said. B: read at 50, decided then only if the gap is larger than 50 tasks can show here, else run to 150 and decided then. C: no experiments yet: a change that cannot be applied outright is a card, and experiments come once a dream proposes one worth the wait. Recommended: B. Approve and say A, B or C in the note, or comment. [[analysis/dreaming#Tried: an experiment]]
  [2026-12-01 09:20] agent — Posted for the board task `docs/dreaming-and-refactor-cadence`. Your ask: "A/B experimented with to then be decided (say after another 50 tasks in a 50/50 split)".

    **What 50 can show here.** 25 tasks an arm see only a change that halves or doubles a task's typical cost, or moves the share sent back by review (26.5 %) by 35 points. Smaller real effects read as noise at 50, and noise reads as an effect about one time in twenty.
    - **A** decides at 50 whatever the gap: quick, and often a coin toss.
    - **B** decides at 50 when the gap is that large, and otherwise goes on to 150 (two days at mid-November's pace, five at the last fortnight's), which sees a change of about 20 points in the share sent back.
    - **C** builds nothing for experiments until one is wanted; until then a change that cannot be applied is a card.

    **What it builds (A and B).** The arm named by the board from the slug's hash while an experiment is open, the launch's model per arm, and cost by arm beside `stats`' arms. One experiment at a time.

    **Earlier verdicts checked.** **process-ab-experiments** (approved B, 2026-11-08, on the board task `tools/board-experiments`) gave the board its arm label and each arm's figures; the build was then shrunk to the label alone, its assignment by slug hash and its winning rule dropped. A and B bring the assignment back, which that shrink took out, so this is asked. No rule picks a winner under any option: you decide.
  [2026-12-01 10:02] owner · rejected — a human deciding goes against the principles of self improvement. The ideal scenario is that those changes can be ideally measured or compared, and if reasonable confidence arrives a given version should be kept. If no answer can be derived, the experiment can be kept for a bit longer for more data to be conclusive.
  [2026-12-01 10:06] agent — Taken as decided by your words: nobody decides an experiment. It is read at set points, kept when the gap is beyond chance at a stated confidence, run on when it is not, and ended as no difference at a ceiling. The build is the board task `tools/experiments-decided-by-their-figures`; you can read each experiment's figures and end one by hand.

## 5. Risks

- **A loop that edits the words its own agents work under.** A dream that changes a skill changes
  the next dream's executors too. Kept small: each applied change names its finding and measure,
  lands by its assessor's stamps and a fresh reviewer as any task does, and the next dream reads
  that measure first. A change that made it worse is undone by a task of its own, never edited in
  place.
- **Drift from the owner's rulings.** A dream reads the cards before it proposes. A finding that
  goes against an approved card is a new card linking it, never a change, and a card it posts says
  which verdicts it checked ([REVIEW](../REVIEW.md#before-a-card-goes-to-the-owner)). An earlier
  verdict is never reversed by a dream.
- **Cost.** A dream is 2 to 3 % of what the tasks it reads cost, a refactor review 5 to 13 %, and
  what they file costs what tasks cost. Both are on the board's costs as any task is, and each
  report says what the last one's findings cost and saved, so a loop that costs more than it
  returns shows it. `0` turns either off.
- **Noise.** Proposals nobody wants: a finding needs more than one task or a cost no review sees,
  names its measure, and is not filed again once its task was cancelled unless the evidence grew.
  Each report counts how many of the last report's findings landed and how many were cancelled.
  The two reviews of 2026-11-21 that filed tasks filed 23 between them, and all 23 landed.
- **Experiments colliding.** One at a time, as a task holds one arm. A change applied during an
  experiment reaches both arms alike, so it may not touch what the experiment varies.
- **A consuming project's board.** Its own data and its own choice: both settings are off until
  that project sets them, a dream reads only its own project's board, and nothing here names one.
- **The record's gaps.** Tokens before 2026-11-21 and a Codex session's are not recorded, and a
  session's last reply is never read ([TASKS](../TASKS.md#where-the-tokens-go)). A dream says which
  of its figures a gap touches.

## 6. A smallest first step

The smallest thing that answers whether dreams pay: the dream alone, by count, with no code.

- **The count by hand.** The orchestrator's page (`.agents/skills/task-orchestrator/project.md`)
  gains the count, the counted closes since the newest `dream/` task, read from `just tasks list
  --all --json` at each pass, and the dream's brief as a template. At 50 it files `dream/DATE`.
- **The dream as a task.** An executor on the `work` skill reads the window, writes its report
  under `docs/history/dreams/`, and files each finding as a task
  ([applied outright](#applied-outright)), or opens an experiment where only a trial of it on half
  the tasks can say whether it pays ([tried](#tried-an-experiment)).
- **Then judged.** After two dreams, their findings, what landed of them, what they cost and what
  moved say whether to build the count into the board's land and add the refactor review.

The orchestrator counted and filed the first two dreams from its page. Since
**dream-filed-by-the-land** and **refactor-review-added** ([then judged](#then-judged)), the land
files each dream and refactor review at its count ([TASKS](../TASKS.md#dreams-and-refactor-reviews)),
from the templates `symphony init` installs beside the orchestrator's skill, and
[its page](../../../.agents/skills/task-orchestrator/dream-brief.md) keeps staffing them and the
experiments.

- [r] **dream-first-step** — What comes first. A: dreams alone, counted and filed by the orchestrator from its page with no code, each filing its findings as tasks from its first run. B: the same, but the first two only report: their findings come to you as one card each to read before anything is filed. C: everything at once: the count in the board, the refactor review beside the dream, and experiments. Recommended: A. Approve and say A, B or C in the note, or comment. [[analysis/dreaming#6. A smallest first step]]
  [2026-12-01 09:20] agent — Posted for the board task `docs/dreaming-and-refactor-cadence`.

    **What each costs.** A and B build nothing: one page's lines and a brief template, and each dream $10 to $20. C is several build tasks before the first dream runs: the count and its filing in the land, the settings, the refactor review's template, and the experiment's assignment, model per arm and cost by arm.

    **Why A.** It is the smallest thing that shows whether a dream finds what is worth changing, and the examples on this page already show the kind of thing it finds. B puts each finding before you first, which your words on the reviews of 2026-11-21 asked not to need ("I should not need to act upon the result of the research"), though it would let you see two dreams' judgement before any of it is applied. C spends the builds before knowing the dreams pay.

    **Earlier verdicts checked.** No card decides a dream or its rollout.
  [2026-12-01 09:52] owner · approved — A
  [2026-12-06 07:19] agent — Your A was carried out. The first two dreams filed findings as tasks, and their results are in the Then judged section below. The separate memory cards ask where future lessons live and whether each closed task needs a stored account.
  [2026-12-06 07:19] agent · resolved

### Then judged

What the first two dreams came to, read 2026-12-02 from their reports
([the first](../../history/dreams/2026-12-01.md), [the second](../../history/dreams/2026-12-02.md))
and the board, with main at `441a94ded`. Costs are the board's, at the prices above; times are
this machine's.

| dream | its window | it cost | its findings | what landed of them | what moved |
|---|---|---|---|---|---|
| `dream/2026-12-01` | 50 counted, 11-25 05:59 to 12-01 09:31, $613 of work | $10.53 | 7: five tasks and two cards, both approved and built | 6 tasks, $79.15 ($85.84 with one review's follow-ups); the seventh was in hand already | 4 of 7: no client size red (1 before) and 6 of 10 client tasks posting their size (0 of 9); the orchestrator's empty wakes on this board stopped; no document assessed for pictures once the fix landed (4 of 25 before); the regenerator $1.39 per 50 counted (was $9.19). The other 3 met no case: no task needed or waited on the owner's stamp, none concluded |
| `dream/2026-12-02` | 60 counted, 12-01 10:15 to 12-02 04:56, $715 of work | $9.85 | 3: two tasks and the experiment `readers-left-behind` | none yet: both tasks in progress, $3.39 so far; the experiment has no landed task | not known yet: the third dream reads them |

- **The count by hand.** The second dream was filed at 60, not 50. The orchestrator's page counts
  at each pass, but it counted once, at 04:57, when the board was clear: the 50th counted task had
  closed at 00:33, and in between it made 242 calls and ran 12 lands (its transcript). Nothing
  went unread, as each window starts where the last dream was filed, and the dream of 60 cost less
  than the one of 50. Filing it took about five of its calls, under a dollar at the window's $0.09
  a call.
- **What a refactor review would have caught.** None of the ten findings: each changed a
  behaviour, a rule, a check or a board edge, which a refactor may not. The nearest is the second
  dream's first: of the nine places a change left behind, three were code keeping one fact in two
  places (how a close's line is read, in `alarm.rs` and the release candidate's settle; how a
  reservation is written and read back; a report's hours, on the server and in a client trim),
  which a refactor could gather into one. The other six were documents, tests' expected texts, a
  perf bound and a staffing rule. A review reads code once it has landed, after those rounds were
  spent.
- **The code a review would read.** Between the two dreams' landings main gained 372 changed Rust
  and TypeScript files, 31,183 lines added and 2,549 removed: about 14,000 lines each 25 landings,
  as [the design](#the-refactor-review) estimated, and two reviews at 25.

- [r] **dream-filed-by-the-land** — Each dream is counted and filed by the orchestrator by hand, and the second came at 60 landings instead of 50, over four hours late, as the orchestrator only counted once the board went quiet. Should the board file each dream itself, at the land that reaches the count? A: build it: each land counts, and at 50 files `dream/DATE` from its brief (`[dreams] every`, off for a project that sets nothing); the orchestrator's count goes; one board task. B: keep it by hand, the orchestrator counting after every landing it sees rather than when the board is quiet: a line on its page, no code. C: keep it as it is. Recommended: A. Approve and say A, B or C in the note, or comment. [[analysis/dreaming#Then judged]]
  [2026-12-02 05:28] agent — Posted for the board task `docs/dreams-judged-after-two`: the first of the two steps **dream-first-step** left until two dreams had run.

    **What the two dreams showed** ([the table](#then-judged)). They cost $10.53 and $9.85, under 2 % of the work each read. All seven of the first's findings landed, and four of their measures moved in the next window; the other three met no case. The dreams go on under every option: this card asks only who counts.

    **What counting by hand cost and missed.** The count is one read of the board, and filing the second dream took the orchestrator about five calls, under a dollar. What it missed: its page says to count at each pass, but it counted once, at 04:57, when the board was clear. The 50th landing had closed at 00:33, and in between it made 242 calls and ran 12 lands. Nothing went unread, as each window starts where the last dream was filed, and the dream of 60 cost less than the one of 50. But the busier the board, the later the dream.

    **What A takes.** The setting, read with the project file; the count at each land's close, the read the orchestrator makes today (top-level tasks done since the newest dream was filed, leaving out the regenerator's, your saves and the dreams); the brief moved from the orchestrator's page into a template the board fills and `symphony init` installs; one dream open at a time; tests of each edge. About $20 to $40, from the tasks of its size here: the release cadence's count of agents' landings cost $10.42, the experiments' record and rule $53.86. A refactor review, if **refactor-review-added** adds one, takes its count from the same read.

    - **B** builds nothing, and is on time only as far as the orchestrator follows its page, which is what failed.
    - **C** builds nothing, and a dream comes later whenever the board is busy.

    **Why A.** The lateness comes from leaving the count to the orchestrator's attention, which B leaves in place. Built, every land files the dream at the count, as the trigger was designed, and a consuming project turns dreams on with a setting, where today only this repository has them, from its orchestrator's page.

    **Earlier verdicts checked.** **dream-trigger**, approved: "A. same type of count should apply to the release candidates too." Every option of that card had the board filing, so it chose which landings count and how many, not whether to build the filing now; each option here keeps its 50 of agents' landings. **dream-first-step**, approved A, put this after two dreams. **dream-applied-kinds**, rejected: "anything really. Not need to limit what it can change or not." A dream could have filed this build itself; neither did, as nothing went unread. **dream-experiments**, rejected: "a human deciding goes against the principles of self improvement." That is how an experiment ends, and the loop's trigger, one thing for every task, is never tried. None decides this, so it is asked.
  [2026-12-02 05:49] owner · approved — A
  [2026-12-02 06:31] agent — A it is, built by the board task `tools/dream-filed-by-the-land`: each land that closes a task counts as the orchestrator did, and at `[dreams] every` (50 here) files `dream/DATE` ready from the template `symphony init` installs, with this repository's words beside it ([TASKS](../TASKS.md#dreams-and-refactor-reviews)). The orchestrator's count is gone from its page.
  [2026-12-05 09:14] agent · resolved

- [r] **refactor-review-added** — A refactor review would be filed every 25 counted landings: it reads the code they added and refactors it, changing nothing anything does, filing the larger refactors as tasks. Should it be added now? A: add it as designed, at 25 by the same count as the dreams, counted as **dream-filed-by-the-land** decides: about three a day at the last window's pace, $15 to $40 each and about $10 a refactor it files. B: not on a count: a dream files a refactor review, or the refactor itself, as a finding when its window shows the same code sending tasks back. Recommended: B. Approve and say A or B in the note, or comment. [[analysis/dreaming#Then judged]]
  [2026-12-02 05:28] agent — Posted for the board task `docs/dreams-judged-after-two`: the second of the two steps **dream-first-step** left until two dreams had run. Your ask, 2026-12-01: the refactor one "could be less then 50".

    **What it is** ([the refactor review](#the-refactor-review)). It reads every Rust and TypeScript file main changed since the last one and ranks what it finds by what each costs a reader or a change: the small refactors carried out on its own branch with their tests, the larger filed as tasks, its report under `docs/history/refactor-reviews/`. A refactor changes no output, and every test stays as it is. The one run by hand on 2026-11-21 cost $38.88 and filed 17 refactors, $173.97, 5 of them sent back once.

    **What the two dreams found that it would catch.** None of their ten findings: each changed a behaviour, a rule, a check or a board edge, which a refactor may not. The nearest is the second dream's first: of nine places a change left behind, three were code keeping one fact in two places, which a refactor could gather into one. A review reads code once it has landed, so it would have come after those rounds; the experiment `readers-left-behind` now tries the executor's own search for such places, before review.

    **What it would cost.** Between the two dreams main gained about 14,000 changed lines each 25 landings, as the design estimated: 5 to 13 % of the work a review reads, before the refactors it files. At the last window's pace, 60 landings in 19 hours, that is three reviews a day; at the first's, 50 in six days, one every three days.

    - **A** adds it as you asked for it, at the count you set. Its effect is read only before and after, as for any change that cannot be tried: no measure on the board shows what a refactor saves.
    - **B** files none on a count. A dream that reads the same code sending tasks back files the review or the refactor with the measure it should move, as it files any finding.

    **Why B.** At this pace a review on a count spends $45 to $120 a day on an effect nothing the board keeps would show, and the dreams, which read what each task cost and why review sent it back, found nothing yet that calls for one. Under B the record says when one is due, as it does for every other change.

    **Earlier verdicts checked.** **dream-trigger**, approved: "A. same type of count should apply to the release candidates too." It set 25 as the refactor review's count; A keeps it, and B, filing none on a count, leaves it unused rather than changed, as **dream-first-step**, approved A, put whether to add the review after two dreams. **dream-applied-kinds**, rejected: "anything really. Not need to limit what it can change or not." That already lets a dream file a refactor review or a refactor, which B rests on. **dream-experiments**, rejected: "a human deciding goes against the principles of self improvement." A refactor of main reaches both arms, so a review cannot be tried on half the tasks and those words do not decide it; B leaves the call to the record. None decides this, so it is asked.
  [2026-12-02 05:50] owner · approved — A
  [2026-12-02 06:31] agent — A it is, built by the same task: the land files `refactor-review/DATE` at `[dreams] refactor_every` (25 here) by the same count, from a template of its own begun from `refactor/2026-12-02`'s brief. With none of its kind on the board, the first is counted from the landing of the newest report under `docs/history/refactor-reviews/`.
  [2026-12-05 09:14] agent · resolved
