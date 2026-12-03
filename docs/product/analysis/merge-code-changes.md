# Diffs, git and pull requests

T3 Code shows a code change more fully than the Symphony, and on three generated test changes its
view cost more to open. T3 Code commits (run), pushes and opens pull requests (read) from a chat
with an agent; the Symphony (read) has GitHub squash a task's pull request into one commit once its
required proofs stand.

On those three changes, of 34, 1,650 and 21,439 lines (run), only T3 Code gave a split view,
syntax colours, a file tree, renames shown as one file and line comments to the agent. T3 Code
also showed a 19,999-line file to its last line; the Symphony shows git's raw patch text and stops
at 256 KiB, about 14,850 lines into it. Across the three changes, opening T3 Code's view cost
0.36–0.85 s of CPU on the page's main thread, against 0.04–0.25 s for the Symphony (run, n=3 per
change). A live 52-file Symphony task cost about as much main-thread CPU as T3 Code on the
21,439-line change (medians, n=3: 0.458 s against 0.471 s). The gap therefore holds for these
changes, not as a rule. The Symphony showed no diff for 30 of 42 live tasks (one scan, run). For
24 of them git could not read the merge that landed the task, which fits a squash; 6 had no
landing or branch recorded.

The Symphony was read at commit `b28ecf796` and checked again at `b67d872b2`, and T3 Code at
`ec128fa4f9`. The trials ran on a shared machine, its load unrecorded; the Symphony's delivery and
T3 Code's pull-request pages were read, not run. This document decides nothing: its facts bear
on [which client is the base](../../engineering/analysis/merge-client.md#the-choice), for the
view of a change, and [which program hosts the agents](merge-agent-sessions.md#the-choice), for
the checkouts and file snapshots the work lives in.

## Reading a change

"Run" in this document means seen in a trial; "read, not run", known from code or documents alone.
T3 Code is a TypeScript server with web, desktop and mobile clients in which a person runs coding
agents such as Claude Code and Codex. A thread is one conversation with an agent, and a turn is an
answer to one message. The Symphony is this repository's server of tasks, documents and reviews: a
task is a unit of work on its board, the shared list of work in PostgreSQL, and a stamp is a proof
a task needs, such as tests or an independent review. A pull request is a branch offered for
merging on a forge, a host of repositories such as GitHub; a squash merges it as one commit.

- **T3 Code** (read, not run) computes the diff on its server with `git diff --find-renames`,
  sends it over its WebSocket (a connection the page keeps open to its server) and draws it with
  the `@pierre/diffs` library and the Shiki highlighter in 2 to 6 background workers, keeping only
  the rows on screen (`t3code/apps/web/src/components/DiffWorkerPoolProvider.tsx`): a preview of
  at most 120,000 bytes, then each file on its own, cut and marked past 1 MiB
  (`t3code/apps/server/src/vcs/GitVcsDriverCore.ts:95-107`, `:5676`). Its Diff pane shows a turn,
  the uncommitted work, the branch against its base, any of the newest 100 commits
  (`t3code/docs/user/diffs.md`) or one tool call (seen, not pictured).
- **The Symphony** (read, not run) lists the files with `git diff --numstat --no-renames` (at most
  500 files, 256 KiB and 5 s of git; `apps/symphony-server/src/api/task_diff.rs:16-18`, `:209`)
  and fetches each opened file's patch over HTTP, cut at 256 KiB, as plain text
  (`apps/symphony-web/src/task-diff-files.tsx:45`). A landed task (one whose branch has gone onto
  the default branch) is read from its landing merge, a commit with two parents, main and the
  branch (`task_diff.rs:118`), which a squash does not make
  ([delivery](#committing-and-delivering)).

[The changes](#the-changes): SMALL, 3 files, one rename; MEDIUM, 25 files with a PNG; LARGE, 2
files, one a new 19,999-line generated file. "Run" cites the trial's own files; "below", shown here.

| Feature | T3 Code | The Symphony | How known |
|---|---|---|---|
| Split view | yes: stacked by default, split by a toggle | no: one unified patch | run, pictures `t3-medium-split.png`, `sym-medium-hunk.png` |
| Word-level marks | yes: changed words marked inside changed lines; where the marks come from was not traced | no | run, pictures `t3-small-hunk.png`, `sym-small-hunk.png` (below) |
| Line colours | yes: added and removed lines coloured | no: `+` and `-` characters, all one colour | run, pictures `t3-medium-hunk.png`, `sym-small-hunk.png` |
| Syntax colours | yes: TypeScript, Rust, JSON and Markdown seen; grammars for 235 languages, loaded on demand | no: plain monospace text | run, pictures `t3-medium-rust.png`, `-json`, `-markdown`, `sym-medium-rust.png`; data `t3-dist-language-chunks.txt` |
| Collapsing files | yes: all collapsed by default; one file or all at once | yes, one at a time: each file a closed box | run, pictures `t3-medium-first.png`, `sym-medium-files.png` |
| File tree | yes | no: a flat list | run, pictures `t3-medium-files.png`, `sym-medium-files.png` (below) |
| Moving between files and hunks (runs of changed lines) | partly: a tree click scrolls to a file; find across files; no key for the next file or hunk | no: page scrolling only | run, pictures `t3-medium-files.png`, `sym-small-hunk.png`; T3 Code's keyboard shortcuts read in code |
| Comment on a line | yes: sent to the thread's agent | no: one message for the whole task, on its thread | run (n=1), pictures `t3-medium-comment-chip.png` and `sym-small-files.png` (below), `t3-comment-sent.png`; data `t3-comment-message-row.json` |
| Mark a file viewed | only in a pull request's review: synced with GitHub; for other forges, kept on T3 Code's server | no | read: `t3code/apps/web/src/components/pullRequest/PullRequestCodeTab.tsx`, `t3code/docs/user/source-control.md:43` |
| Renames | yes: `strings.ts → text.ts` as one file | no: a delete (−21) and an add (+25) | run, pictures `t3-small-first.png`, `sym-small-rename-old.png`, `-new.png` |
| Binary files and images | yes: the PNG drawn | partly: "Binary file" in the list, "Binary files … differ" when opened | run, pictures `t3-medium-image.png`, `sym-medium-image.png` |
| Whitespace | yes: hidden by default, shown by a toggle | no option: always shown | run, pictures `t3-medium-first.png`, `t3-medium-whitespace-shown.png`, `sym-medium-whitespace.png` |
| Expanding context | yes: an "N unmodified lines" bar draws more on a press | no: git's 3 lines, fixed | run, pictures `t3-small-context-before.png`, `-after.png`, `sym-small-hunk.png`; data `t3-small-context.json` |
| Very long lines | yes: wrapped by default, unwrapped by a toggle; colouring stops past 1,000 characters | partly: the line runs on in a box that scrolls sideways | run, pictures `t3-medium-longline-wrapped.png`, `-unwrapped.png`, `sym-medium-longline.png` |
| A 20,000-line file | yes: 52 lines in the page at a time, scrolled to line 19999 | partly: stops at 256 KiB, about 14,850 lines in | run, pictures `t3-large-end.png`, `sym-large-end-bottom.png` (below); data `t3-large-extras.json`, `sym-scratch-patch-api-types.ts.json` |
| Per-tool-call diff | yes: opened from a tool-call row | no: one diff per task branch | T3 Code seen, not pictured |
| A landed change | yes: the Commits source, newest 100 | mostly no: 30 of 42 live tasks answered "unavailable", 24 where git could not read the landing merge (which fits a squash, see [delivery](#committing-and-delivering)) and 6 with no landing or branch recorded | T3 Code read (`t3code/docs/user/diffs.md:12`); the Symphony run, data `sym-diff-sizes.tsv` |

T3 Code's pictures show its own "Evaluation is overloaded" banner, not part of the diff, and the
empty draft thread the panel was opened from; the Symphony's, a scratch server holding the same
branches. First SMALL's `src/app.ts`:

![T3 Code's diff of src/app.ts with syntax colours, changed words marked, bars for unchanged lines and the rename of strings.ts to text.ts listed as one file](merge-code-changes/t3-diff-small-hunk-dark.webp)

![The Symphony's diff of the same src/app.ts as raw patch text in one colour, with strings.ts and text.ts listed below it as a delete of 21 lines and an add of 25](merge-code-changes/symphony-diff-small-hunk-dark.webp)

MEDIUM's files: T3 Code lists 24 beside a tree, the whitespace-only file hidden; the Symphony
lists all 25 flat (its picture shows the top) and says only "Binary file" of the PNG.

![T3 Code's MEDIUM change as a list of 24 files beside a folder tree marking each file added, modified or deleted](merge-code-changes/t3-diff-medium-files-dark.webp)

![The Symphony's MEDIUM change as a flat list of files with their line counts, assets/logo.png said to be a binary file](merge-code-changes/symphony-diff-medium-files-dark.webp)

LARGE's end: T3 Code reaches line 19999 (its header counts both files; its sidebar's `m00.ts L14`
is the draft holding the comment pictured under [commenting](#commenting-on-a-change)); the
Symphony's box stops inside `Record02474` of 3,333, under it "Patch stops at 256 KiB."

![T3 Code's diff of the generated api-types.ts scrolled to its last line, 19999, coloured as TypeScript](merge-code-changes/t3-diff-large-end-dark.webp)

![The Symphony's patch of the same file ending inside Record02474, with the notice that the patch stops at 256 KiB](merge-code-changes/symphony-diff-large-cut-dark.webp)

### What it costs to open

Each figure is open + expand, from the diff's entry point until every file is drawn, in a new
headless browser each run with its cache off. CPU cells are min / median / max over n=3: the
page's main thread, then every thread of its process, T3 Code's highlighting workers among them.
Bytes and DOM nodes (elements on the page) are medians; heap is the range the diff added.

| System | Change | Main-thread CPU, s | Renderer process CPU, s | Fetched over HTTP, bytes | Diff data over the WebSocket, bytes | Heap the diff added, MB | DOM nodes after opening |
|---|---|---|---|---|---|---|---|
| T3 Code | SMALL | 0.358 / 0.490 / 0.631 | 1.346 / 1.614 / 1.873 | 492,265 | 11,617 | 3.04–3.38 | 3,665 |
| T3 Code | MEDIUM | 0.750 / 0.770 / 0.846 | 2.257 / 2.365 / 2.438 | 509,963 | 114,108 | 4.94–5.01 | 7,295 |
| T3 Code | LARGE | 0.466 / 0.471 / 0.594 | 1.690 / 1.777 / 1.995 | 492,265 | 507,722 | 3.87–4.06 | 2,942 |
| The Symphony | SMALL | 0.036 / 0.040 / 0.059 | 0.110 / 0.111 / 0.148 | 2,214 | none: its WebSocket carries the board's feed | 0.11–0.13 | 493 |
| The Symphony | MEDIUM | 0.236 / 0.239 / 0.245 | 0.437 / 0.442 / 0.463 | 22,779 | none | 0.45–0.51 | 934 |
| The Symphony | LARGE | 0.197 / 0.213 / 0.214 | 0.410 / 0.425 / 0.432 | 60,412 | none | 1.24–1.25 | 452 |

T3 Code's HTTP bytes are its diff script, fetched on the panel's first open in a page (MEDIUM adds
the 17,698-byte PNG); the Symphony's are its patch reads ([full tables](#opening), scrolling
included). What bounds the table: synthetic changes, n=3, a shared machine whose load was not
recorded, the two sides' runs not fully interleaved. The Symphony reads one patch per file, so its
cost grows with the files: a live 52-file task cost 0.403 / 0.458 / 0.476 s of main-thread CPU
(n=3), the range of T3 Code's LARGE, below its MEDIUM. T3 Code's first open includes the 492 KB
script fetch; a re-open in the same page fetched none and cost 0.203 / 0.228 / 0.280 s on SMALL
(open + expand, n=3). The workers' share of process CPU was not separated; neither server was
metered. The whole-page heap is mostly each app's shell, 44.2 MB against 4.6 MB before any diff
(SMALL medians, n=3). Bytes are encoded HTTP for the Symphony, WebSocket payload for T3 Code. The
Symphony's LARGE covers the cut patch; SMALL reads 4 files on the Symphony and MEDIUM 24 on T3
Code. 2 of 5 Symphony MEDIUM runs failed to draw every patch and were replaced; in one, 16 of 21
patch reads answered HTTP 504, which the server's code gives when the board, asked before git
runs, answers too late (`crates/symphony/src/taskview/connect.rs:23-28`).

T3 Code's view is built on `@pierre/diffs` 1.7.0-beta.4 (Apache-2.0, patched in T3 Code's own
repository) and Shiki 4.2.0 (MIT), in six script files (chunks) of 515,987 bytes on disk (156,124
with gzip -9), against the Symphony's one 2,718-byte chunk; a first open's 492,265 bytes are its 36
requests as sent, 6 of them trace reports to T3 Code's own server. What that licence asks is
[licence and marks](../../operations/analysis/merge-licence-and-marks.md); what T3 Code's whole
client costs a browser is [the client](../../engineering/analysis/merge-client.md). 47 commits
touched the diff view in the four weeks before the trial and `@pierre/diffs` was upgraded twice
([keeping up with upstream](../../engineering/analysis/merge-upstream-tracking.md)).

The Symphony also reads changes T3 Code does not (read, not run): a document's own commits, renames
followed (`docs/product/DOCUMENT.md:60-62`), and a branch's document against main by rendered
block, marked **Added**, **Changed** or **Removed** (`DOCUMENT.md:64-68`); T3 Code's server gives
no history of one path (no `git log` under `t3code/apps/server/src` follows one). Redesign:
[the redesign](../../design/analysis/merge-redesign.md); diff settings: [settings](merge-settings.md).

## Commenting on a change

**In T3 Code** a person hovers a line, presses the gutter +, writes and presses Comment; the
comment is drawn under its line and becomes a chip in the thread's composer (the box for the next
message). Sent, it is one user message to that thread's agent carrying a `review-comment` record
with the file, the range, the text and a diff excerpt: seen once (n=1), on a replay thread (on T3
Code's development provider, which answers without a model). Comments from several files go in
one message (`t3code/docs/user/diffs.md`). On a pull request, read, not run, line comments are
drafted locally and submitted as a forge review, files can be marked viewed, and an agent can
write a review guide, an ordered tour of the change (beta, `t3code/docs/user/source-control.md`).

**In the Symphony** the diff takes no comment. A person writes on the task's thread, one message
for the whole task, which reaches every agent holding a role on it (its executor or reviewer) and
its orchestrator, the agent that files and staffs tasks (`docs/product/TASK.md:147-170`). A
reviewer's verdict is a line on that thread naming the full commit it read
(`docs/workflow/CHECKS.md:49-55`), from a reviewer that never executed, filed or orchestrated the
task. On a document the owner comments on a block, written into the Markdown
([commenting in place](../../workflow/REVIEW.md#commenting-in-place)); asks are
[threads and chat](merge-threads-and-chat.md).

| Mechanism | Where the words go | Who reads them | Kept | Gates the merge |
|---|---|---|---|---|
| T3 Code line comment | a chip, then one user message in the thread | that thread's agent | in the thread's message, as a context record; on the diff while it waits in the composer (`t3code/apps/web/src/components/diffs/AnnotatableCodeView.tsx:135-138`, read; not looked at after sending) | no |
| T3 Code forge review (read) | the pull request on the forge | the author and the forge | on the forge | only where the forge's branch rules require an approval |
| The Symphony's thread message | the task's thread | every agent holding a role on the task, and its orchestrator | on the thread, in the board | no |
| The Symphony's reviewer verdict | the task's thread, naming the full commit | the board, as the `review` stamp, and everyone on the thread | on the thread, in the board | yes, where the task needs `review`: an approve at the commit that lands |

A comment waiting as a chip in T3 Code, beside the Symphony's changes, thread and one message box.

![T3 Code's diff of m00.ts with a comment drawn under line 14 and the same comment waiting as a chip in the thread's composer](merge-code-changes/t3-diff-line-comment-chip-dark.webp)

![The Symphony's task page with the four changed files of SMALL above the task's thread and a message box sent to everyone on the task](merge-code-changes/symphony-task-changes-thread-dark.webp)

## Worktrees and checkpoints

A worktree is a second checkout of the repository on its own branch; a checkpoint is a snapshot
of the files. **T3 Code works per thread and per turn**, read, not run, except where a run is
named. A thread runs in the current checkout (the default, `t3code/packages/contracts/src/settings.ts:1598`), a new
worktree or a previous one (`t3code/apps/web/src/components/BranchToolbarEnvModeSelector.tsx`). A
worktree's folder is named from a hash of the repository and the branch, so threads on one branch
share it by design ("the name is stable per branch",
`t3code/apps/server/src/vcs/GitVcsDriverCore.ts:6693-6702`); its branch takes the prefix `t3` or a
name a model writes (`settings.ts:1625`); a guard refuses to switch a checkout another thread runs
in (`t3code/apps/server/src/git/sharedCheckoutGuard.ts`). Cleanup, stale checkpoint refs included,
goes by rules all off by default (`settings.ts:1395-1411`, `t3code/apps/server/src/storageCleanup.ts:2149`).

A checkpoint is committed before a thread's first turn and after each turn, each a hidden ref (a
git reference outside the branch and tag lists) under `refs/t3/orchestration-v2/checkpoints/…` in
the project's own repository (`t3code/apps/server/src/orchestration-v2/CheckpointService.ts:37`); a
baseline that would take over 5 s is skipped (`CheckpointService.ts:39-41`). The workspace trial
(T3 Code's git features run once each on one 12-file project, in its web client;
[threads and chat](merge-threads-and-chat.md#the-workspace-trial)) found 15 such refs afterwards
(one repository, read once; its `data/checkpoint-refs.txt`). Rewinding a thread restored its files
("Revert files too") once (its `data/checkpoint-restore.txt`); the code refuses it unless the
thread has a worktree of its own (`t3code/apps/server/src/orchestration-v2/CheckpointRestoreSafety.ts:20`).
After the one stopped turn tried, the "Latest turn" diff showed "Failed to load full thread diff":
the server found no checkpoint range for the turn (`CheckpointTurnRangeUnavailableError`, "requested
1, current 0", in its `data/checkpoint-latest-turn-error.ndjson`). A thread in a new worktree took
the server 3690 / 5333 / 5851 ms to start (min / median / max) against 172 / 521 / 854 ms in the
current checkout (wall clock, loaded machine, n=3, not alternated: indicative only).

![T3 Code's Edit from here dialog, which rewinds the conversation to before a message and offers Revert files too beside Revert and keep changes](merge-code-changes/t3-rewind-revert-files-dark.webp)

**The Symphony works per task** (read, not run; the table below): its branch is named by the
task's slug (its short name, `docs/workflow/TASKS.md:539-540`), a reviewer's worktree is detached
(on the commit, on no branch), and a launch refuses a branch checked out elsewhere
(`crates/tasks/src/launch/mod.rs:353-397`). Before removing a worktree the sweep, its cleaner,
moves what git ignores under the project's artifacts folder, the task's evidence, into the main
checkout; it deletes a branch once merged or squashed into main (`crates/tasks/src/sweep.rs:1-78`).

| | T3 Code | The Symphony |
|---|---|---|
| Unit of work | a thread | a task |
| Where its checkout is | the current checkout by default, a new worktree or a previous one | a worktree per launched agent, `<repo>-wt/SLUG`; a reviewer's beside it |
| Branch name | prefix `t3` by default, or written by a model | the task's slug |
| Per-turn snapshot | a checkpoint ref before the first turn and after each turn (`CheckpointService.ts`) | none |
| Restore | rewind a thread, files too where its worktree is its own | none: the branch is the record |
| Who removes it, and when | storage cleanup, by rules all off by default | the sweep, once merged into main, clean, idle for 2 hours and held by no live session, process or lock |
| Refs it writes | `refs/t3/orchestration-v2/checkpoints/…` | `refs/symphony/delivered/SLUG`, which keeps a squashed task's last head once its branch is deleted (`crates/tasks/src/land/delivery.rs:97`) |

### When both act on one repository

The complement trial ran one board task through T3 Code threads, with Claude's Haiku model at low
effort and T3 Code's Supervised mode, which asks a person to approve an agent's commands and
file changes ([agent sessions](merge-agent-sessions.md#the-complement-trial)). The thread started in the main
checkout (T3 Code's worktree option unused) and the model ran `git checkout -b ledger/berth-fee`
there, so the first land was refused until the main checkout was put back on main by hand. T3
Code wrote 9 checkpoint refs into the project's repository: 5 for the executor's thread, 2 for the
reviewer's, 2 for one imported from a terminal session. One run, one fixture; every turn ran with
the owner's own home folder, so user-level settings, plugins and hooks loaded too; a thread started
in a task's worktree was not tried, and why `git checkout -b` ran without an approval prompt is not
established. Read, not run: the refs do not collide (`refs/t3/…` against `refs/symphony/…`); the
sweep treats every worktree git lists as its own (`crates/tasks/src/sweep.rs:7`) and T3 Code
unlocks a worktree right after making it (`t3code/apps/server/src/vcs/GitVcsDriverCore.ts:6634`),
so the sweep would remove an idle, clean T3 Code worktree whose head is already in main and that no
board session holds, unknown to T3 Code; what follows was not tried
([migration](../../operations/analysis/merge-migration.md)).

## Committing and delivering

**T3 Code** acts from the thread: commit (chosen files, optionally on a new branch), push, open a
pull request, or a chain of these, none a merge (`t3code/packages/contracts/src/git.ts:19-26`); on
the default branch it commits and pushes straight to it after a confirmation dialog
(`t3code/packages/client-runtime/src/state/gitActions.ts:416`, read). A message left blank is
written by a model: in the workspace trial the one-click Commit did so once with Codex, committing
all 3 changed files, an untracked one among them (n=1, 11883 ms, wall clock, loaded machine); with
no agent it failed and committed nothing; the dialog with a typed message committed normally
(pictured; its new to-do file shows +0 / −0). With no remote, "Publish repository" needs a forge
sign-in, by its command-line tool (`gh`, `glab`, `az` and others) or a token, the only way for
Bitbucket (`t3code/docs/user/source-control.md:11-18`); push and publish were not run.

![T3 Code's Commit changes dialog on the default branch, marked Default branch, with two files, a typed message and the buttons Commit and Commit on new branch](merge-code-changes/t3-commit-dialog-dark.webp)

The rest is read, not run (`t3code/docs/user/source-control.md`): pull requests on eight forges;
merge by merge commit, squash, rebase or fast-forward (`t3code/packages/contracts/src/pullRequest.ts:59-64`),
and auto-merge on GitHub, GitLab and Azure DevOps (`source-control.md:48`); a merge or review
refused if the head moved since it was read, T3 Code's only merge guard of its own, as required
checks and approvals are left to the forge; agents that open, review and merge pull requests with
the person's sign-in (`t3code/apps/server/src/mcp/toolkits/pullRequests/tools.ts:794-796`); and a
linked pull request watched every 2 minutes (`source-control.md:68`).

**The Symphony**, read in docs and code: a task lands (its branch goes on the default branch) once
its stamps stand. An assessor (an agent that reads the task and its change) that neither filed,
orchestrated nor executed the task names the stamps it needs (`tests`, `review`, `pictures`,
`owner`; [needed stamps](../../workflow/TASKS.md#needed-stamps)); where `review` is needed, a
reviewer that never touched it approves the exact commit
([the gate](../../workflow/CHECKS.md#the-gate-is-evidence)). The regenerator, the board's program
that rebuilds generated outputs such as the client's bundle, writes the needs of its own rebuild,
where that changes generated outputs alone, as `tests` alone, with no reviewer
(`docs/workflow/TASKS.md:1436-1440`). A move to
review pushes the branch, opens a pull request and writes the evidence as checks of the
Symphony's GitHub App (`symphony/assessment`, one `symphony/STAMP` per stamp, and
`symphony/eligible`, green once every stamp stands at the head); GitHub then squashes it within
seconds ([a land dispatched at review](../../workflow/TASKS.md#a-land-dispatched-at-review)). A slug
lands once, and an agent may only run `just land`, which lands nothing unless the stamps stand
(`docs/workflow/TASKS.md:548-552`). Once the repository's ruleset (GitHub's rules for its default
branch) is on, that branch changes only by a pull request whose `symphony/eligible` is green, and
takes no push from anyone (`docs/operations/GITHUB_SETUP.md:122-124`). Without delivery by pull
request (on here, `symphony.toml:44-45`), [the default landing](../../workflow/TASKS.md#the-default-landing)
makes a merge commit (`--no-ff`) and pushes main. A squash leaves the task page no landing merge to
show, which fits 24 of the 30 live tasks without a diff; 6 had no landing or branch recorded.

| Question | T3 Code | The Symphony |
|---|---|---|
| Who writes the commit message | the person, or a model when left blank (seen once; `t3code/docs/user/source-control.md:40`) | the agent in its worktree; the squash is titled from a hand-written draft or the bare slug (`crates/symphony-github/src/deliver.rs:1301`) |
| Who opens the pull request | the person or an agent, from the thread (read: `t3code/packages/contracts/src/git.ts:19-26`, `source-control.md:67`) | the dispatch at the move to review (`crates/tasks/src/land/dispatch.rs`) |
| Who decides the merge, and by what | whoever presses merge, held by the forge's rules and the head pin (read: `pullRequests/tools.ts:794-796`) | GitHub, once `symphony/eligible` passes (`crates/symphony-github/src/deliver.rs:16-34`, `docs/workflow/TASKS.md:1139-1141`) |
| Can an agent merge | yes, with the person's sign-in, unless the head moved (read: `pullRequests/tools.ts:794-796`) | no: `just land` lands nothing until the stamps stand (`docs/workflow/TASKS.md:548-552`) |
| Can a person push the default branch | yes, after a confirmation dialog (read: `gitActions.ts:416`) | no, once the ruleset is on; nobody can (`docs/operations/GITHUB_SETUP.md:122-124`) |
| Which review counts | a forge review, where the forge requires one (read: `source-control.md:41`) | the board's verdict naming the full commit (`docs/workflow/CHECKS.md:49-55`), from a reviewer that never worked the task (`crates/tasks/src/store/work.rs:1233-1252`) |
| A landed change afterwards | the Commits source, newest 100 (read: `t3code/docs/user/diffs.md:12`) | the landing merge, which a squash cannot show (`apps/symphony-server/src/api/task_diff.rs:118`) |
| Forges | eight (read: the `source-control-*` packages under `t3code/packages/`) | GitHub alone (`crates/symphony-github/src/deliver.rs`) |

On GitHub, T3 Code's pull-request page would list the Symphony's checks beside any others (read,
not run). Who may do what is [permissions and pipelines](permissions-and-pipelines.md); whether
upstream commits with an AI co-author or generated-by line enter the product's history is
[a later card](../../engineering/analysis/merge-upstream-tracking.md#what-a-later-card-decides).

## What each has that the other lacks

**Only T3 Code** (read where not run above): the capability table's reader features
(`t3code/apps/web/src/components/DiffPanel.tsx`), per-turn checkpoints with rewind, line comments
to the agent, uncommitted, per-commit and per-tool-call sources (`diffs.md`); commit and
pull-request text written by a model (`t3code/packages/provider-core/src/server/textGenerationPrompts.ts`);
pull-request pages, reviews, viewed marks, review guides and stacks; a watch on the pull requests
linked to a thread, which wakes its agent (the Symphony's delivery watcher reads only the pull
requests its dispatch armed); eight forges, each a `source-control-*` package under
`t3code/packages/`; issue trackers read and written live (GitHub, GitLab, Azure DevOps, Forgejo,
Linear, Jira Cloud; `t3code/docs/user/source-control.md`), where the Symphony's GitHub issue
exchange imports labelled issues and publishes opted-in tasks, with GitHub alone and when an
operator runs it (`crates/symphony-github/src/plan.rs`).

**Only the Symphony** (read): stamps read at an exact commit, named by an independent assessor
except on the regenerator's rebuilds (`docs/workflow/TASKS.md:1770-1775`, `TASKS.md:1902-1905`,
`TASKS.md:1436-1440`); the owner's approve carried to a later commit only over merges of the
default branch, once a fresh reviewer approves that commit (`TASKS.md:1854-1866`); an approve
from a reviewer that never worked the task (`crates/tasks/src/store/work.rs:1233-1252`);
delivery with nobody merging by hand (`crates/tasks/src/land/dispatch.rs`); a slug delivered
once (`TASKS.md:1242`); generated outputs never landed from a branch (`TASKS.md:1075`); a
document's history with renames followed (`crates/symphony/src/versions.rs`) and its comparison
by rendered block (`crates/symphony/src/docview/comparison.rs`); and a sweep whose `--dry-run`
says why each worktree stays (`crates/tasks/src/sweep.rs:106-110`).

The four-system feature map files 25 Symphony features (at `b67d872b2`) and 41 T3 Code
features under code changes. Of 66 links between these two systems with at least one end in
that area, 55 cover part of the other feature, eight complement it, two match and one conflicts.
[Feature-map method](merge-feature-map.md#how-it-was-measured).
[Orkas](orkas-evaluation.md), a third agent app evaluated, has no worktrees, file checkpoints,
review gates or commits; its in-process agent records its own tools' file changes as a diff.

Paperclip (`7636441c46`) gives a person two places to inspect a change. A task's chat previews
the first 24 lines of a file's unified diff for a turn, with a control to show the rest. The
optional Workspace Changes plugin adds a read-only Changes tab to a workspace for comparing a
branch against its base or inspecting staged and unstaged edits
(`paperclip/ui/src/components/task-chat/TaskChatDiffView.tsx:40-56`,
`paperclip/packages/plugins/plugin-workspace-diff/src/manifest.ts:8-28`,
`paperclip/packages/plugins/plugin-workspace-diff/src/workspace-diff.ts:731-745`). These
findings come from source. The first-start trial did not open the plugin, and there is no
Paperclip timing to compare with the browser measurements on this page.
[Paperclip’s changes in a task](paperclip-evaluation.md#how-its-agents-are-driven).

## What a merge would have to settle

1. **Two ways to hold a worktree.** T3 Code gives a thread the current checkout or a worktree
   named from its branch, with refs per turn; the Symphony gives each task's agent a worktree on
   the slug's branch, which land, sweep and delivery rely on. Both clean up, and the sweep would
   claim T3 Code's idle, clean worktrees whose head is already in main
   ([worktrees](#worktrees-and-checkpoints)). It waits on
   [which program hosts the agents](merge-agent-sessions.md#the-choice).
2. **Two views of a change.** T3 Code's does in full every reading task the trial tested but two
   (moving between files and hunks, in part; viewed marks, in pull-request review only), at the
   cost above; the Symphony's adds the document views and the comparison per task. A merged
   client carries one: [which client is the base](../../engineering/analysis/merge-client.md#the-choice).
3. **One delivery rule.** T3 Code lets a person push the default branch after a dialog, and a
   person or an agent merge a pull request; the Symphony lets nobody do either. With its ruleset
   on, GitHub itself refuses that push and any merge before `symphony/eligible` is green, so T3
   Code would offer actions GitHub refuses; those checks exist on GitHub alone
   ([delivering](#committing-and-delivering)). A merged product picks whether a thread offers
   those actions, and which review the gate counts: a forge review or the board's verdict.

None is recommended here; nor does the evidence say how fast people read or review a change in
either view, or which they prefer ([not established](#not-established)).

## How it was measured

The Symphony's code and documents were read at `b28ecf796` and checked again at `b67d872b2`, 100
commits later: every line citation of the repository is numbered at `b67d872b2`, and each statement
about the Symphony holds there. The trials ran against `b28ecf796` or the installed release, as each
says, and their figures were not taken again.

The diff trial ran on 2026-12-01 and is this document's own: the same three changes opened in
both views and metered. The release it ran, `release-2026-11-27` (`fcf4515d4`), has the same diff
code as `b28ecf796` and `b67d872b2` (`task_diff.rs`, `task_diff/git.rs`, `task-diff.tsx`,
`task-diff-files.tsx` and their styles). The workspace trial (T3 Code's git features on one project) is measured in
[threads and chat](merge-threads-and-chat.md#the-workspace-trial) and the complement trial (one
board task worked through T3 Code threads) in
[agent sessions](merge-agent-sessions.md#the-complement-trial); their methods and limits are there.

### The changes

One git repository, generated by the trial's `make_fixture.py` with seed 20261201, with three
branches each compared with `main`:

| Change | Files | Lines (renames found) | Patch bytes | Contents |
|---|---|---|---|---|
| SMALL | 3 | +29 −5 = 34 | 2,829 | `README.md`, `src/app.ts`, one rename `src/util/strings.ts → text.ts` |
| MEDIUM | 25 | +1,367 −283 = 1,650 | 87,685 | 13 TypeScript, 6 Rust, 3 Markdown and 2 JSON files (one a single 6,318-character line), 1 PNG; one whitespace-only file, one deleted file, new files |
| LARGE | 2 | +20,719 −720 = 21,439 | 480,586 | `src/generated/api-types.ts`, a new generated file of 19,999 lines (333 KB), and a lockfile-like `deps.lock` (+720 −720) |

### The two views and the meter

- **T3 Code.** Its built client at `ec128fa4f9` on a server of its own, with a data folder of its
  own (T3 Code's `--base-dir`), in which usage access was denied before the first start, under the
  real home folder of the account: its start-up checks ran the Claude Code and Codex programs
  installed there, which were signed in. No figure here depends on it, as no model turn ran: the
  panel was opened from a draft thread by "Changes vs main" (the branch against its base), the
  repository checked out on the branch read.
- **The Symphony.** A scratch server running `release-2026-11-27`, its project holding the three
  branches as three tasks, each shown as "Branch from its merge base".
- **The live Symphony.** The owner's live server, read only: pages by GET, and on metered runs
  every request other than a read set to be aborted (none was sent). Its tasks of 3, 26 and 52
  files gave the live rows.
- **The browser.** Headless Chrome 158 through Playwright 1.64.1, dark, 1440x900. A new browser
  each run, its HTTP cache cleared and turned off; each Symphony run on a fresh profile, every T3
  Code run on one kept profile, and any diff panel that profile had left open was closed before
  the first step.
- **Five steps per run**: load (the page up to the diff's entry point), idle (3 s doing nothing),
  open (T3 Code presses "Changes vs main"; the Symphony's list comes with its page), expand (every
  file opened, one patch read each on the Symphony) and scroll (to the end of every file). At
  each: main-thread CPU, renderer process CPU, HTTP bytes (encoded) and requests, WebSocket bytes
  received (payload), JS heap after a forced collection, and DOM nodes.
- **The meter.** Main-thread CPU is the page's main thread and leaves out T3 Code's highlighting
  workers; renderer process CPU counts every thread of the renderer, the workers among them; the
  workers' own share was not separated. Neither server's CPU was read.
- **Runs.** 3 kept per system and size. A first pass ran the two systems without alternating them;
  a second alternated them. 5 of the 9 kept Symphony scratch runs come from the first pass, all 9
  T3 Code runs from the second, and Symphony MEDIUM run 5 ran after both. Symphony MEDIUM keeps
  runs 1, 2 and 5: run 3 drew 19 of 25 patches within 180 s (19 reads sent, all answered 200), run
  4 drew 5 of 25 (16 of 21 reads answered 504).
- **The comment.** One line comment was sent end to end on a replay thread of a development
  instance of T3 Code, whose replay provider answers without calling a model.
- **The figures** below are recomputed from the 27 kept run files by the trial's `costs-table.mjs`
  and agree with its summary file, `data/meter/summary.tsv`. The trial's separate check covered
  the headline figures; the per-change heap ranges, the live rows and the load step come from
  that summary file alone.

### Opening

Open + expand, min / median / max, n=3; HTTP bytes were the same in all 3 runs of a row. The last
column is what the page received over its WebSocket: for T3 Code its diff data; for the Symphony
the board's live feed (`apps/symphony-web/src/feed.ts:1-6`, read), which carries no diff.

| System | Change | Main-thread CPU, s | Renderer process CPU, s | HTTP bytes | WebSocket bytes received (median) |
|---|---|---|---|---|---|
| T3 Code | SMALL | 0.3580 / 0.4896 / 0.6308 | 1.3458 / 1.6141 / 1.8732 | 492,265 | 11,617 |
| T3 Code | MEDIUM | 0.7504 / 0.7696 / 0.8457 | 2.2566 / 2.3646 / 2.4380 | 509,963 | 114,108 |
| T3 Code | LARGE | 0.4656 / 0.4712 / 0.5941 | 1.6903 / 1.7768 / 1.9947 | 492,265 | 507,722 |
| Symphony scratch | SMALL | 0.0364 / 0.0404 / 0.0594 | 0.1104 / 0.1106 / 0.1476 | 2,214 | 5 |
| Symphony scratch | MEDIUM (runs 1, 2, 5) | 0.2356 / 0.2387 / 0.2450 | 0.4368 / 0.4421 / 0.4630 | 22,779 | 10 |
| Symphony scratch | LARGE | 0.1975 / 0.2129 / 0.2145 | 0.4100 / 0.4248 / 0.4324 | 60,412 | 5 |
| Symphony live | 3 files | 0.0427 / 0.0511 / 0.0537 | 0.1265 / 0.1432 / 0.1496 | 2,328 | 5 |
| Symphony live | 26 files | 0.1970 / 0.2110 / 0.2129 | 0.3950 / 0.4146 / 0.4361 | 30,594 | 5 |
| Symphony live | 52 files | 0.4034 / 0.4580 / 0.4755 | 0.7252 / 0.8069 / 0.8285 | 90,830 | 9,336 |

A re-open of T3 Code's panel in the same page, from first-series runs set aside because their
panel started open, fetched no script and cost 0.203 / 0.228 / 0.280 s of main-thread CPU for open
+ expand on SMALL (n=3). Re-opens on MEDIUM and LARGE were fewer than 3 and are not given.

### After opening, and reading to the end

Medians, n=3, except the heap the diff added (heap after expand less heap after idle), a range
over the 3 runs. T3 Code's DOM count leaves out the rows it does not draw; the Symphony scratch
LARGE heap, DOM and scroll figures cover only the patch cut at 256 KiB.

| System | Change | Whole-page heap after expand, MB | Heap the diff added, MB | DOM nodes | Scroll main-thread CPU, s | Scroll process CPU, s |
|---|---|---|---|---|---|---|
| T3 Code | SMALL | 47.5 | 3.04–3.38 | 3,665 | 0.0961 | 0.5218 |
| T3 Code | MEDIUM | 49.4 | 4.94–5.01 | 7,295 | 1.3088 | 2.3689 |
| T3 Code | LARGE | 48.3 | 3.87–4.06 | 2,942 | 6.9186 | 10.4546 |
| Symphony scratch | SMALL | 4.7 | 0.11–0.13 | 493 | 0.0090 | 0.0517 |
| Symphony scratch | MEDIUM | 5.0 | 0.45–0.51 | 934 | 0.1094 | 0.2289 |
| Symphony scratch | LARGE | 5.8 | 1.24–1.25 | 452 | 2.1800 | 2.6591 |
| Symphony live | 3 files | 5.6 | 0.10–0.28 | 1,243 | 0.0174 | 0.0702 |
| Symphony live | 26 files | 6.7 | 0.42–0.59 | 2,792 | 0.1256 | 0.2699 |
| Symphony live | 52 files | 7.3 | 1.32–1.33 | 2,646 | 0.2370 | 0.4590 |

### The page before any diff, and the idle baseline

The load step (medians, n=3) and the 3 s idle step (range over the 3 runs). The idle step is a
near-zero baseline, not a control that shows the meter moves; per run, open + expand read 17 to
576 times it (27 kept runs). The two entry points are not the same work: T3 Code's is its whole
app shell and a draft thread, the Symphony's its task page with gates, timeline and thread.

| System | Change | Load main-thread CPU, s | Load HTTP bytes | Load heap, MB | Idle main-thread CPU, s |
|---|---|---|---|---|---|
| T3 Code | SMALL | 1.4566 | 3,542,180 | 44.2 | 0.0094–0.0280 |
| T3 Code | MEDIUM | 1.4784 | 3,559,878 | 44.4 | 0.0082–0.0197 |
| T3 Code | LARGE | 1.4521 | 3,559,895 | 44.0 | 0.0062–0.0310 |
| Symphony scratch | SMALL | 0.3090 | 186,553 | 4.6 | 0.0007–0.0014 |
| Symphony scratch | MEDIUM | 0.4009 | 186,774 | 4.6 | 0.0009–0.0012 |
| Symphony scratch | LARGE | 0.4275 | 186,535 | 4.5 | 0.0008–0.0016 |
| Symphony live | 3 files | 0.2743 | 203,874 | 5.5 | 0.0009–0.0012 |
| Symphony live | 26 files | 0.3353 | 211,633 | 6.3 | 0.0007–0.0012 |
| Symphony live | 52 files | 0.3284 | 209,675 | 5.8 | 0.0007–0.0104 |

### Limits

1. The changes are synthetic (one generated repository); n=3 per system and size; CPU in seconds
   on a shared machine whose load was not recorded; the two sides' runs were not fully
   interleaved (5 of the 9 kept Symphony scratch runs from the first pass, all 9 T3 Code runs from
   the second).
2. Main-thread CPU leaves out T3 Code's Shiki workers; renderer process CPU, which counts them,
   was 1.35–2.44 s against 0.11–0.46 s to open; the workers' own share was not separated; neither
   server was metered.
3. The heap gap is mostly the app shell (44.2 MB against 4.6 MB before any diff); the diff itself
   added 3.0–5.0 MB against 0.11–1.25 MB.
4. T3 Code's open figure includes a first-time lazy fetch of 492 KB of diff script; a re-open on
   SMALL cost 0.20–0.28 s (open + expand, n=3).
5. The Symphony's cost grows with the number of files it reads: the live 52-file task cost
   0.40–0.48 s, the range of T3 Code's LARGE.
6. The Symphony's LARGE figures cover a patch cut at 256 KiB (about 14,850 of 19,999 lines
   readable); SMALL reads 4 files on the Symphony (no renames) and MEDIUM 24 on T3 Code (the
   whitespace-only file hidden).
7. 2 of 5 Symphony MEDIUM runs failed to draw every patch, on a shared machine whose load was not
   recorded; in one, 16 of 21 patch reads answered 504, which the code gives for a slow board
   read. Three later bursts of 25 concurrent reads all answered 200 in 0.65–4.38 s (wall clock,
   loaded machine).
8. Byte counts are encoded HTTP for the Symphony and WebSocket payload for T3 Code's diff data.
9. Read in code only: T3 Code's viewed marks (pull-request review only) and its Commits source.
   The source of T3 Code's word marks was not traced: the panel passes `lineDiffType: "none"`
   (`t3code/apps/web/src/components/DiffPanel.tsx:1842`). The per-tool-call diff was seen in a
   development client, not metered.
10. The line-comment flow was exercised once (n=1), on a replay thread.
11. Most live Symphony tasks scanned show no diff: of 42 scanned at 10:42 on the day, 30 answered
    unavailable, 24 of them where the landing is not a merge with a second parent and 6 with no
    landing or branch recorded (the trial's `data/sym-diff-sizes.tsv`); the scan does not show
    that all 42, or all 30, had landed.

No live Symphony change is near LARGE: the largest readable one was 4,449 lines over 52 files,
the next 1,338. LARGE was therefore measured on the scratch server with the fixture, and the live
52-file task stands in for the large live case.

### Code, outside requests and counts

- **Code size, not like for like.** The Symphony's diff code at `b28ecf796` is 920 lines without
  tests (1,591 with), against 6,878 for T3 Code's diff view, review service and checkpointing
  code, tests included (5,595 without), a count that leaves out the review-diff code of `GitVcsDriverCore`.
- **First open and grammars.** The 36 requests a first open made are listed in the trial's
  `data/t3-open-step-requests.tsv`. T3 Code's build carries grammars for 235 languages, loaded on
  demand; the trial recorded no size for them.
- **Churn.** The 47 commits and two upgrades of `@pierre/diffs` are a `git log` over T3 Code's
  diff view for the four weeks before the trial, reproduced by its audit.
- **Outside requests.** During the trial the T3 Code server made GET requests of its own to
  `raw.githubusercontent.com` (a model manifest) and `releases.openai.com` (a Codex release
  channel): one pair at start-up and two more about an hour apart, with no detail of the owner in
  them. What leaves the machine is
  [licence and marks](../../operations/analysis/merge-licence-and-marks.md).
- **Feature counts.** The counts of features are read from the built feature graph. The map's
  links were reopened in code and sampled several times, and how far they can be trusted is said
  in [the feature map](merge-feature-map.md#how-it-was-measured), which owns the counts.
- **Pictures.** Eight are the diff trial's, taken in dark at 1440x900; two (the rewind dialog and
  the commit dialog) are the workspace trial's.

## Not established

- T3 Code's pull-request list, detail, review, merge, viewed marks, review guides and
  pull-request watch with a real forge: no forge account was used; all were read only.
- Push and publish in T3 Code.
- T3 Code's Commits source: read in code only.
- Where T3 Code's word-level marks come from.
- The cost of T3 Code's per-tool-call diff.
- Either server's CPU for computing a diff.
- T3 Code's highlighting workers' own share of the renderer process CPU.
- T3 Code's re-open costs on MEDIUM and LARGE.
- A cold page, and the cost at sizes other than the three changes and the three live tasks.
- Whether the machine's load affected the two sides alike: it was not recorded.
- Whether all 30 live tasks whose diff was unavailable had landed: the scan does not say.
- Whether a T3 Code line comment stays drawn on the diff once its message is sent: the code draws
  it from the composer's draft
  (`t3code/apps/web/src/components/diffs/AnnotatableCodeView.tsx:135-138`), and the diff was not
  looked at after sending.
- T3 Code's "Latest turn" diff after more than one stopped turn.
- A T3 Code thread started in a task's worktree working the board.
- How T3 Code treats a thread whose worktree the Symphony's sweep removed.
- Why `git checkout -b` ran without an approval prompt in the complement trial.
- How fast a person reads or reviews a change in either view, and which view people prefer:
  nothing here measures it.
- How a merged diff view would perform: none was built.
