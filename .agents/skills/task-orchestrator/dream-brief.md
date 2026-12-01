# The dream's brief

When an orchestrator files a dream and what it files it with, by [its page](project.md#dreams).

## When a dream is filed

A dream is a task that reads the tasks closed since the last one and files what they show should
change ([the dream](../../../docs/workflow/analysis/dreaming.md#the-dream)). It is counted and
filed from here, by hand, until the count is built into the land.

- At each pass, before staffing, count the tasks agents worked and landed since the newest
  `dream/` task was filed: top-level, `done`, closed after that task's `created`, and none of the
  regenerator's (`generated/…`), the owner's saves (`docs/owner-save-N`) or a dream. A release
  red's fix counts; a cancelled task or a subtask does not
  ([what counts](../../../docs/workflow/analysis/dreaming.md#what-counts),
  [its card](../../../docs/workflow/analysis/dreaming.md#dream-trigger)):

  ```sh
  just tasks list --all --json --as HANDLE | jq '.tasks as $t
    | ([$t[] | select(.slug | startswith("dream/")) | .created] | max) as $since
    | [$t[] | select(.parent == null and .status == "done" and .in_status_since > $since
        and (.slug | test("^(generated|dream)/|^docs/owner-save-") | not))] | length'
  ```

- At 50, file `dream/DATE` from [the brief](#the-brief), its blanks filled, and staff it as any
  task. While a `dream/` task is open no second is filed: the count goes on from its filing, and
  the next is filed once it has closed and the count is reached.
- Once the second dream has landed, put the owner a card at
  [then judged](../../../docs/workflow/analysis/dreaming.md#6-a-smallest-first-step) for each
  step it names: whether to build the count into the land, and whether to add the refactor
  review, each with what the two dreams found, what of it landed, what they cost and what moved.
- The refactor review (25 by the same count) is not built and nothing files one.

## Experiments

A finding that needs an experiment opens one, never a card
([tried](../../../docs/workflow/analysis/dreaming.md#tried-an-experiment)): the board decides it
by its figures, and nobody is asked.

- While one is open the board gives each top-level task its arm. A trial task's role runs on the
  trial's model: `just tasks launch` and the staffing pass take it themselves; an Agent launch
  passes the model its `just tasks show SLUG` arm line names for the role (`just tasks limits`
  ends with the same), never the one `limits` names for every other task.
- Its end is posted to you on the thread of the task it was opened from. A trial model kept is
  every task's already (the board's store); trial lines kept are a task you file, by the
  create-task skill, into the template that carries them.
- One is open at a time: a second finding that needs one is a task to open it once the open one
  ends.

## The brief

Fill each blank: DATE is today's date, PREV the date in the newest `dream/` task's slug, N the
count, FIRST and LAST the first and last counted task of the window. Write the brief, from
**What and why** to the end, to a file in your scratchpad and file it:

```sh
just tasks create dream/DATE "A dream: what the N tasks landed since dream/PREV show should change" --body-file FILE --link "docs/workflow/analysis/dreaming.md#The dream" --as HANDLE
```

---

**What and why.** A dream: it reads the tasks closed since `dream/PREV` was filed and files what
that record shows should change. N tasks agents worked and landed have closed since, the count
the owner's **dream-trigger** sets (docs/workflow/analysis/dreaming.md, "What counts"), from
FIRST to LAST. Read that document whole first: "The dream" says what a dream reads and writes,
"3. What a proposal is" what a finding is, "5. Risks" what it must not do.

**Do.** One agent.
- **Read** docs/history/dreams/PREV.md first, and the tasks it filed: which landed, which were
  cancelled, what they cost, and whether each moved the measure it named.
- **Read** the window's counted tasks with their subtasks, and beside them the regenerator's
  tasks, the owner's saves and the cancelled ones of the same span (`just tasks list --all
  --json`, `just tasks show`, `just tasks runs`, the reports the server serves; reads only). Read
  the open board, so a finding already in someone's hands is named, not filed twice.
- **Write** docs/history/dreams/DATE.md: the window (first and last task, the counts by kind),
  what the last dream's findings came to, then each finding with its evidence (the tasks, the
  figure), what it proposes, and the measure it will be judged by at the next dream. Say what you
  looked for and did not find. An index line where the docs audit asks for one.
- **File** each finding as a task, `ready`, by the create-task skill, whatever it changes (the
  owner's **dream-applied-kinds**): its brief names this dream, the finding and its measure, and
  it lands by its assessor's stamps and review like any task. A finding against an earlier
  verdict of the owner's is a card that quotes it, never a task that reverses it.
- **Open** an experiment, never a card, for a finding only a trial on half the tasks can settle
  (a role's model, a line every brief would gain): `just tasks experiment open NAME --from
  dream/DATE --measure cost|sent-back|lead --model ROLE=MODEL --lines-file FILE --as HANDLE`,
  either change or both, the measure the one it should move
  (docs/workflow/analysis/dreaming.md, "Tried: an experiment"). Its loop's own terms, a security
  rule and what a trial's lines would have an agent skip are never tried. While one is open
  (`just tasks experiment`), file the finding as a task to open it once that one ends.
- At the end, post `--to @orchestrator` the findings in one list, each with its task's slug, its
  experiment or its card, and what the dream cost (`just tasks show` on this task).

**Hold to.** RULES.md, whole. Reads only: nothing on the board is changed but the tasks, the
experiment and the cards you file. No tracked file names the consuming project; nothing of its
board is read.

**Touches.** docs/history/dreams/DATE.md and its index line. No code.

**Acceptance.** The report lands; every finding is a task, an experiment or a card.

**Evidence.** `just docs-check` recorded at the tip.

**Gates.** That; never `just verify`.

**Communication.** Milestones only, `--to @orchestrator`.
