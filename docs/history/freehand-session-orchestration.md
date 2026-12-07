# FreeHand session orchestration: operational evidence

## Scope and source identity

Recorded 2026-12-07 on the same macOS 26.7.3 arm64 host as the [FreeHand analysis](../engineering/analysis/freehand-evaluation.md#delegation-and-recurring-board-checks).
This is a bounded functional investigation, not a benchmark or a reproduction of the paper.
It changes no product runtime, permissions, frontend decision or standing task workflow.

Installed CLI: `freehand 0.1.3`. The local upstream checkout was
`1ac2ba45d915e765b5ad701dcc50dddd1ba31b7d`, distinct from the original comparison's
`608160a91accf4c7c445c4a6c0e793cf3388a59a`. A byte comparison found installed `cli.py`,
`server.py`, `control.py`, `session.py`, `ui.py`, `runtime/agent.py` and
`runtime/shellenv.py` equal to that checkout's corresponding source files. Source statements
below refer to those files, not a presumed match for every packaged asset.

Raw local evidence is retained in the project's ignored artifacts folder under
`orchestration/freehand-calm-heron-951`. This committed digest makes the conclusions readable
without relying on those machine-local files. It excludes auth files, bearer URLs, credentials,
complete transcripts and inherited native thread IDs.

## Observed CLI launch, completion and exact resume

A separate read-only helper was launched with this command shape, with output redirected to
unique JSONL/stderr files and its PID retained:

```sh
env -u CODEX_THREAD_ID -u CODEX_SESSION_ID -u CODEX_TOOL_CALL_ID -u FREEHAND_SESSION   freehand --provider openai-responses --model gpt-6.1-sol --effort high --json -p "$READ_ONLY_BRIEF"
```

Its brief asked for installed-source inspection of delegation interfaces, no file changes,
board roles, server starts or further model sessions. The helper made source-reading tool calls
and returned a detailed audit. It emitted session ID `20261207-093506-2e988a`, version `0.1.3`,
`resumed: false`, and a terminal result with `status: "done"`, `model: "gpt-6.1-sol"`.
The initial model differed from the clarified default; it is disclosed, not silently relabelled.

After completion, the exact conversation was resumed with:

```sh
env -u CODEX_THREAD_ID -u CODEX_SESSION_ID -u CODEX_TOOL_CALL_ID   -u FREEHAND_SESSION -u TASKS_SESSION -u TASKS_TASK   freehand --resume 20261207-093506-2e988a --model gpt-6.2-sol --effort high --json -p "$RESUME_PROBE"
```

The follow-up prohibited tools and requested a marker plus a fact from the prior audit.
Observed session/result fields, with the result's local session-directory path omitted:

```json
{"type":"session","id":"20261207-093506-2e988a","version":"0.1.3","resumed":true}
{"type":"result","status":"replied","model":"gpt-6.2-sol","summary":"FREEHAND_RESUME_OK — Installed Freehand version: **0.1.3**. Freehand can pass an inherited `CODEX_THREAD_ID` into its shell commands. Symphony’s callback autodetection can then mistake the parent’s Codex thread for the helper’s native callback, causing registration refusal, misdirected messages, or resumption of the wrong conversation. Unset `CODEX_THREAD_ID` before launching the helper; use Freehand’s own session ID with `--resume`."}
```

The result above retains the literal summary while omitting the local path and usage fields.
The exact marker was `FREEHAND_RESUME_OK`; the answer explained the inherited `CODEX_THREAD_ID`
hazard. A third retained functional invocation created session `20261207-093859-bdfc61` directly
on `gpt-6.2-sol` high and returned `status: "done"`, summary `READY_FOR_API`, with no tools.
These results establish bounded model availability and conversation continuity, not comparative
quality, time, cost or a delivered coding task. Assessment/authoring calls are not benchmark data.

Source contracts: [CLI launch/resume](https://github.com/microsoft/FreeHand/blob/1ac2ba45d915e765b5ad701dcc50dddd1ba31b7d/src/freehand/cli.py),
[headless events](https://github.com/microsoft/FreeHand/blob/1ac2ba45d915e765b5ad701dcc50dddd1ba31b7d/src/freehand/ui.py)
and [runtime session lock](https://github.com/microsoft/FreeHand/blob/1ac2ba45d915e765b5ad701dcc50dddd1ba31b7d/src/freehand/runtime/agent.py).
The CLI's first `session.id` is resumable; `result.session` is a filesystem path. Inspect status
and evidence, not exit zero alone. Missing credentials, interruption or lock/startup failure
can prevent the normal pair of records. Resume keeps provider configuration. `--fork` is handled
in the interactive path, not the examined headless path. These edge cases were read, not injected.

## Observed local API operations and identity

Using the existing desktop daemon, authenticated HTTP requests successfully:

1. Read the current conversation's state, reporting its exact FreeHand ID, busy status and model.
2. Created empty conversation `20261207-093714-db416b` with `POST /api/sessions` and an explicit
   project `cwd`.
3. Updated that conversation's title through `POST /api/sessions/ID/title` and read its state.

No prompt was submitted to the empty desktop conversation; no model call or global model-setting
change was made through these requests. The daemon was neither started nor restarted for the
probe. Its private connection file and bearer were read locally but are not included here.

Environment inspection of the current FreeHand desktop session found its own `FREEHAND_SESSION`
alongside an inherited `CODEX_THREAD_ID` equal to the other live orchestrator's native ID.
No wrong-channel callback was registered. Source inspection of Symphony's callback and launcher
showed Claude/Codex callback detection and Claude/Codex/Pi launch kinds, not a native FreeHand
adapter. Board inbox and wait commands were usable without that native callback; a returned wait
event by itself does not automatically start a new FreeHand turn. Neither parent-child board
ownership nor unattended task execution was proven by the unassigned read-only helper.

## Source-reviewed capabilities, not live-tested results

The relevant [HTTP routes](https://github.com/microsoft/FreeHand/blob/1ac2ba45d915e765b5ad701dcc50dddd1ba31b7d/src/freehand/server.py)
and [controller](https://github.com/microsoft/FreeHand/blob/1ac2ba45d915e765b5ad701dcc50dddd1ba31b7d/src/freehand/control.py)
show:

- Message mode `queue` defers a turn; `steer` injects a message into current work. A conversation
  owned by another process refuses submission rather than durably queueing to that process.
- API SSE supplies hello/turn/idle state. Replay uses a 500-event in-memory buffer and can fall
  back to current state/history. It is not a durable, cross-restart event cursor.
- Model/effort API configuration also writes defaults for future sessions. Headless per-run
  model overrides do not. The trial avoided the configuration endpoint.
- Desktop-created agents inherit the daemon environment. The session-creation API does not
  expose a per-child environment override; sanitizing the HTTP caller does not sanitize the daemon.
- A conversation fork does not create an isolated checkout. Worktree creation and project trust
  have their own semantics; instruction trust is not an execution sandbox.
- Local authenticated API access can execute host operations. Its bearer is not a narrow
  task-notification credential or a Symphony authorization grant.

No live message/queue/steer, cancellation, stop/reap, lost-acknowledgement, reconnect or
cross-process race test was completed. These capabilities must not be reported as passed tests.

## Custom recurring-check experiment and privacy correction

A custom per-user macOS LaunchAgent was prepared with a 1,800-second interval. Its proposed
behavior was exact headless resume of the current conversation on `gpt-6.2-sol`, board inbox/PULL
reads, a busy-session skip and native session-lock protection. This was an orchestration
integration assembled for the trial, not a FreeHand built-in or documented scheduler recipe.

The shell passed `bash -n`, the plist passed `plutil -lint`, and launchd accepted registration.
Three invocations failed before executing the script, each with exit 126. Stdout stayed empty;
these two stderr lines repeated (machine-specific path replaced with a label):

```text
shell-init: error retrieving current directory: getcwd: cannot access parent directories: Operation not permitted
/bin/bash: CHECKOUT/artifacts/orchestration/freehand-calm-heron-951/schedule/check-board.sh: Operation not permitted
```

The log grew from 538 to 807 bytes on the final retry, consistent with another pair of denial
lines. This is consistent with macOS privacy restrictions on the Documents checkout, but a
narrow TCC log query returned no matching diagnostics; the responsible permission attribution
was not established. No actual board-check turn, busy-session skip, model invocation or
successful periodic delivery was observed under launchd. Earlier success wording on the task
thread was explicitly corrected after reading the logs. The job was unloaded and its installed
plist removed. No recurring check is active; no retry after the latest reported permission
change was performed.

A subsequent review of the examined release's README, CLI, usage and security documentation
found no built-in recurring scheduler or requirement/recommendation to grant `/bin/bash` Full
Disk Access. Suggesting that broad grant for this reminder was disproportionate. Such a grant
can affect other scripts run by Bash and is not a FreeHand adoption prerequisite; revocation
was recommended. The experiment did not establish that any particular permission grant would
fix the failure. No grant should be inferred merely from use of the app's normal shell tool.

A possible narrower design is an authenticated message to an already-running FreeHand local
session, avoiding a background shell's checkout access. It is only a proposal: no replacement
scheduler is implemented or validated. It still needs protection of the powerful API credential,
queue/deduplication and failure tests, and a service-lifetime plan. The [usage documentation](https://github.com/microsoft/FreeHand/blob/1ac2ba45d915e765b5ad701dcc50dddd1ba31b7d/docs/usage.md)
says the daemon can exit after ten idle minutes when no window is open; the
[security documentation](https://github.com/microsoft/FreeHand/blob/1ac2ba45d915e765b5ad701dcc50dddd1ba31b7d/docs/security.md)
explains that commands and local authenticated API access operate with the user's authority.
Neither a timer nor this proposed message bridge is a native Symphony board callback.
