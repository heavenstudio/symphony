# The dream's brief

What an orchestrator files a dream with, by [its page](project.md#dreams). Fill each blank: DATE
is today's date, PREV the date in the newest `dream/` task's slug, N the count, FIRST and LAST the
first and last counted task of the window. Write the brief, from **What and why** to the end, to
a file in your scratchpad and file it:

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
  verdict of the owner's is a card that quotes it, never a task that reverses it. Experiments
  are not open (`tools/experiments-decided-by-their-figures`): a dream opens none.
- At the end, post `--to @orchestrator` the findings in one list, each with its task's slug or
  its card, and what the dream cost (`just tasks show` on this task).

**Hold to.** RULES.md, whole. Reads only: nothing on the board is changed but the tasks and
cards you file. No tracked file names the consuming project; nothing of its board is read.

**Touches.** docs/history/dreams/DATE.md and its index line. No code.

**Acceptance.** The report lands; every finding is a task or a card.

**Evidence.** `just docs-check` recorded at the tip.

**Gates.** That; never `just verify`.

**Communication.** Milestones only, `--to @orchestrator`.
