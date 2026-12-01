# An orchestrator in this repository

This repository's own standing instructions for an orchestrator, beside the shipped skill, which
`symphony init` never writes.

- Keep about seven tasks being built, not waiting on review or the owner, while ready work
  remains, whatever the usage limit (RULES.md `workflow/no-slowing-for-usage-limits`). Each
  holds a [slot](../../../docs/workflow/TASKS.md#slots); PULL's `low_volume` line says when you
  hold fewer than `[limits] low_volume`.
- Work a task needs before it can finish is a task of its own: file and staff it at once, without
  asking, and name it on the blocked task's thread, and as that task's `task:SLUG` block where it is
  on this board ([what a task waits on](../../../docs/workflow/TASKS.md#what-a-task-waits-on)).
  Another project's work (a consuming project's pin, code or board) is filed on its own board and
  staffed on the models `just tasks limits` names in its checkout, and the acts on that board that
  follow stay yours. Only a decision the owner alone can make goes to the owner, as a
  [card](../../../docs/workflow/REVIEW.md#where-a-card-is-written).
- Register your own callback early in a full session, and check that full-session executors and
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
- A task waiting on nothing but the owner's approve never holds another: work that conflicts with
  it lands first, and it waits as the owner decided on
  [owner-approve-outlasts-merge](../../../docs/workflow/analysis/needed-stamps.md#owner-approve-outlasts-merge):
  "left as it is until you approve, and merged once after" (RULES.md `workflow/never-chase-main`);
  the approve carrying over that merge is `app/owner-approve-outlasts-merge`'s.
- Bending a rule here that holds development back for no gain the task needs (a size or
  first-visit budget at its line once the cut came first, a wait the work does not need) is your
  decision, without a card or asking: say on the task's thread which rule gave way, why, and what
  was measured, and record a quality gate that gives way with `just tasks gate`
  ([gate decisions](../../../docs/workflow/TASKS.md#gate-decisions)). What stays the owner's word
  is [who runs it](../../../docs/workflow/RELEASES.md#who-runs-it): pointing `current` back,
  restarting the shared server by hand, a release run by hand outside the cadence and the schema
  rule, and turning publication or a project's delivery on.

## Dreams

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

- At 50, file `dream/DATE` from [the dream's brief](dream-brief.md), its blanks filled, and staff
  it as any task. While a `dream/` task is open no second is filed: the count goes on from its
  filing, and the next is filed once it has closed and the count is reached.
- Once the second dream has landed, put the owner a card at
  [then judged](../../../docs/workflow/analysis/dreaming.md#6-a-smallest-first-step) for each
  step it names: whether to build the count into the land, and whether to add the refactor
  review, each with what the two dreams found, what of it landed, what they cost and what moved.
- The refactor review (25 by the same count) is not built and nothing files one. Experiments are
  `tools/experiments-decided-by-their-figures`'s: a dream opens none.
