# Dreams and refactor reviews

What an orchestrator does with the dreams and refactor reviews the land files, by
[its page](project.md#dreams).

## Staffing them

The land that reaches a count files the task itself, ready, and the board gives it an orchestrator
as it gives any task ([TASKS](../../../docs/workflow/TASKS.md#dreams-and-refactor-reviews)):
`dream/DATE` once `[dreams] every` counted tasks have closed since the last (50 here), and
`refactor-review/DATE` once `refactor_every` have (25). Nothing is counted or filed by hand.

- Staff it at your next pass as any ready task: an executor on the work skill, on the model
  `just tasks limits` names for the role.
- Its brief is the template beside the shipped skill ([dream.md](dream.md),
  [refactor-review.md](refactor-review.md)), with this repository's words after it
  ([dream.project.md](dream.project.md), [refactor-review.project.md](refactor-review.project.md)).
  A change to what a dream is told is a change to those files: the shipped ones in
  `crates/symphony/shipped/skills/task-orchestrator/`, installed by `symphony init`.
- One of each kind is open at a time: while one is, the land files none, and the next land after
  it closes files the next where the count is reached.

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
