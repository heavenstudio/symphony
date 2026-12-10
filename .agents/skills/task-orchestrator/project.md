# An orchestrator in this repository

This repository's own standing instructions for an orchestrator, beside the shipped skill, which
`symphony init` never writes.

- Keep about seven tasks being built, not waiting on review or the owner, while ready work
  remains, whatever the usage limit (RULES.md `workflow/no-slowing-for-usage-limits`). Each
  holds a [slot](../../../docs/workflow/TASKS.md#slots); PULL's `low_volume` line says when you
  hold fewer than `[limits] low_volume`.
- Staff no assessor or reviewer for a `generated/…` task: the regenerator records its tests and
  writes its needs.
- Work a task needs before it can finish is a task of its own: file and staff it at once, without
  asking, and name it on the blocked task's thread, and as that task's `task:SLUG` block where it is
  on this board ([what a task waits on](../../../docs/workflow/TASKS.md#what-a-task-waits-on)).
  Another project's work (a consuming project's pin, code or board) is filed on its own board and
  staffed on the models `just tasks limits` names in its checkout, and the acts on that board that
  follow stay yours. Only a decision the owner alone can make goes to the owner, as a
  [card](../../../docs/workflow/REVIEW.md#where-a-card-is-written).
- Hear the board early in a full session (step 1), and check that full-session executors and
  reviewers do too before working ([the connected stage](../work/connected.md)).
- A `BLOCKED` notice is an observation, not leave to approve: inspect that terminal's exact prompt,
  task and command as they are now before approving what the task authorizes. Leave another
  orchestrator's sessions to it.
- Fix a repeated permission prompt durably: a narrow project rule for the named command in
  [the check rules](../../../.codex/rules/checks.rules), in their form with examples, and guidance
  for its caller. Never allowlist arbitrary shells, recorder commands or whole-directory access.
- A Codex session that prompts for a check: read its command against the root guide's
  [forms](../../../AGENTS.md#checks-from-a-codex-session) first. Codex loads its checkout's
  [rules](https://developers.openai.com/codex/rules) at process start when the project is
  trusted: a process older than a rule needs a fresh process or a safe resume, an untrusted
  project its trust resolved through the active approval flow. Never forcibly cycle an active
  worker, edit its branch or change global trust.
- A task that moves the board's schema (raises `VERSION` in `crates/tasks/src/schema.rs`): while
  `just release --status` shows a run in progress or a release candidate open, and for nothing
  else, hold its last stamp and its reviewer's start. Once the board's landed line is on its
  thread, run `just release` at once, without asking, unless the land's own `--due` started one
  ([the cadence](../../../docs/workflow/RELEASES.md#the-cadence)).
- A task waiting on the owner's approve alone holds no other: conflicting work lands first, and
  it is "left as it is until you approve, and merged once after" (the owner's A on
  `owner-approve-outlasts-merge`).
- Bending a rule here that holds development back for no gain the task needs (a size or
  first-visit budget at its line once the cut came first, a wait the work does not need) is your
  decision, without a card or asking: say on the task's thread which rule gave way, why, and what
  was measured, and record a quality gate that gives way with `just tasks gate`
  ([gate decisions](../../../docs/workflow/TASKS.md#gate-decisions)). What stays the owner's word
  is [who runs it](../../../docs/workflow/RELEASES.md#who-runs-it): pointing `current` back,
  restarting the shared server by hand, a release run by hand outside the cadence and the schema
  rule, and turning publication or a project's delivery on.

## Dreams

The land files each dream and refactor review at its count: staff it as any ready task, and an
experiment as [the page beside this one](dream-brief.md) says. The same
[board cadence](../../../docs/workflow/TASKS.md#dreams-and-refactor-reviews) can file release
candidate tasks for a project. It is off here, where the release run owns verification and the
held candidate.
