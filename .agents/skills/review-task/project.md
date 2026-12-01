# A reviewer in this repository

This repository's own standing instructions for a reviewer, beside the shipped skill, which
`symphony init` never writes: only what [RULES.md](../../../RULES.md), the
[root guide](../../../AGENTS.md) and [CHECKS](../../../docs/workflow/CHECKS.md) do not say.

- Run in a worktree of your own in `../symphony-wt/`, removed when done, or in the executor's,
  changing nothing. Every run but one the executor left out, for the land to read, runs with
  `TASKS_RECORDER=off`: recorded, it is the task's at its tip.
- For a diff removing or changing the signature of a public Rust item in a crate a consumer
  links, check the consumer-API compile lists and the release and migration evidence under
  [CHECKS](../../../docs/workflow/CHECKS.md#consumer-api-changes).
