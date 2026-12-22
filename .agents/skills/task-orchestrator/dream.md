---
title: A dream: what the last {N} tasks closed show should change
---

**What and why.** A dream, filed by the land that reached its count (`[dreams] every`): it reads the
tasks closed since the last one ({PREV}) and files what that record shows should change. {N} tasks
agents worked have closed since, from {FIRST} to {LAST}: top-level and done, a release red's fix
among them, leaving out the regenerator's builds, the owner's document saves, cancelled tasks,
subtasks and the dreams and refactor reviews themselves. It is staffed as any ready task.

**Do.** One agent.
- **Read** the last dream's report first (docs/history/dreams/, named by its date; none before a
  project's first) and the tasks it filed: which landed, which were cancelled, what they cost, and
  whether each moved the measure it named.
- **Read** the window's counted tasks with their subtasks, and beside them the regenerator's
  tasks, the owner's saves and the cancelled ones of the same span (`just tasks list --all
  --json`, `just tasks show SLUG`, `just tasks runs SLUG`, `just tasks stats`; reads only). Read
  the open board, so a finding already in someone's hands is named, not filed twice.
- **Find** what keeps happening and what it costs. A finding is one thing that recurs: its
  evidence (the tasks by slug, how many of the window, the rounds, hours or dollars, the posts a
  reader can check), one change, and the measure the next dream reads to see whether it worked. It
  needs more than one task behind it, or a cost no single review would see; what one task's
  reviewer already caught is left alone, and a change whose effect no record shows is not proposed.
- **Write** docs/history/dreams/{DATE}.md: the window (its first and last task, the counts by
  kind), what the last dream's findings came to, then each finding with its evidence, what it
  proposes and its measure. Say what you looked for and did not find.
- **File** each finding as a task, ready, by the create-task skill, whatever it changes: its brief
  names this dream, the finding and its measure, and it lands by its assessor's stamps and review
  like any task. A finding against a verdict the owner gave is a card that quotes it, never a task
  that reverses it.
- **Open** an experiment, never a card, for a finding only a trial on half the tasks can settle (a
  role's model, a line every brief would gain), where the project's experiments are on:
  `just tasks experiment open NAME --from dream/{DATE} --measure cost|sent-back|lead --model
  ROLE=MODEL --lines-file FILE --as HANDLE`. The loop's own terms, a security rule and what a
  trial's lines would have an agent skip are never tried. While one is open (`just tasks
  experiment`), file the finding as a task to open it once that one ends.
- At the end, post `--to @orchestrator` the findings in one list, each with its task's slug, its
  experiment or its card, and what the dream cost (`just tasks show dream/{DATE}`).

**Hold to.** Reads only: nothing on the board is changed but the tasks, the experiment and the
cards you file. Nothing of another project's board is read. The code the window landed is read on
a count of its own by the refactor review (`refactor-review.md`, its template), and a release
candidate is cut on another (`release-candidate.md`, its template).

**Touches.** docs/history/dreams/{DATE}.md. No code.

**Acceptance.** The report lands; every finding is a task, an experiment or a card.

**Communication.** Milestones only, `--to @orchestrator`.
