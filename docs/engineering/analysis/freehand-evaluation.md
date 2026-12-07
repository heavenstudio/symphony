# FreeHand and T3 Code for Symphony

**Preserve working Symphony surfaces and Rust contracts while testing frontend alternatives.**
FreeHand's transcript navigation, draft recovery and review-to-composer patterns are candidates
alongside selected T3 Code thread interactions. The rejected native UX remains on hold pending
owner review of the replacement design. This report does not select a frontend. FreeHand has a
materially smaller measured source footprint
and its Apple Silicon preview installer is 36–38% smaller than the T3 Code releases sampled. This
does not show that its desktop is faster under the same load or cheaper to integrate. FreeHand's
desktop mainly hosts a browser renderer backed by its own Python authority. It does not implement
per-command approval or a multi-machine grant system. Those are central to Symphony's required
experience, not optional features to remove for a size win.

Scope is full Symphony plus T3-style threads on Electron, iPhone and iPad. This report does not
approve a shell or provider migration, change any gate, or advance
`design/native-workspace-ux` or the narrower `app/task-codex-thread`. It builds on
[the existing client comparison](merge-client.md), [the Rust host decision](merge-one-backend.md),
[local and remote factory boundaries](local-and-remote-factories.md) and
[the harness seam](merge-harness-seam.md). Orkas remains a reference for persistent agent context
and Paperclip for company scope, spend and approval queues. Neither is displaced by a compact
coding workbench.

## What the paper establishes

The [preprint v1](https://arxiv.org/pdf/2612.02442v1), the [authors' results
page](https://microsoft.github.io/FreeHand/) and [README](https://github.com/microsoft/FreeHand/blob/608160a91accf4c7c445c4a6c0e793cf3388a59a/README.md#results) concern the
**harness**: a short runtime description, a sole built-in bash tool, model-selected command
timeouts, editable provider-native context and a usage meter. The model and CLI are separate
from the desktop renderer. T3 Code is not a harness baseline in the paper. The Codex CLI baseline
does not measure the T3 shell or T3's native App Server integration.

| Claim | Evidence and limit |
| --- | --- |
| Higher scores and lower cost | Author-reported, 11 of 11 frontier settings vs each model's first-party CLI. +5.1 percentage points macro (95% CI +3.3 to +7.0) and 49.2% lower aggregate mean per-task cost (41.5–54.9%). Mean of per-setting cost reductions is 46.4%, a different estimator. Against the highest-scoring baseline in each setting, +2.7 pp (+0.9 to +4.5). Not every individual contrast is significant after multiplicity adjustment. |
| Faster | Author-reported. Table 9's aggregate normalized time contrast versus first-party harnesses is −1.2 min (p = 0.380), which does not establish an overall speedup. Normalization excludes recorded upstream 429/5xx backoff and adjusts for hardware, host concurrency and endpoint speed. Astra TB-Science takes 58.9 vs Codex 35.3 minutes. Appendix H's separate rerun on the selected 44 common normal completions reports 1.17–1.62× mean relative time for alternatives across 10 cells. Raw macro minutes are 6.25 for FreeHand, 7.18 for first-party and 8.70 for OpenCode. Ratios are averaged per cell. |
| Same-machine confirmation | Author-reported. 44 common completed tasks, 440 trials, 5 harnesses × 2 models per task. Counts by suite 20 AutomationBench, 9 ALE, 9 OSWorld, 4 TB4 and 2 TB-Science. Concurrent start, shared endpoints and time window, homogeneous hosts. Selected non-long-tail tasks and common completions exclude failures and long runs. Small strata do not establish p95, recovery time, or load on a real personal machine. |
| Model-tier reversal | Author-reported, TB4, five rounds per configuration. GPT-6 Sol high gets 29.2 ± 5.2% (FreeHand) vs 34.9 ± 1.9% (Codex), at $0.97 vs $2.42 and 16.3 vs 19.3 normalized minutes. Sonnet 5.5 and DeepSeek V4.1 Flash reverse in the same direction on score. Round SD is not a CI. For Sol, the paired score difference is −5.7 pp, 95% CI −13.0 to +1.3 (Table 12), so that contrast is inconclusive at 95%. Sol is not evidence for or against our current `gpt-6.2-sol`. |
| Cheaper or faster desktop | Not tested by the paper. OSWorld is about an agent operating apps in a guest VM, not FreeHand's Electron renderer. The original paper/desktop study made no model benchmark or model API request; the separate operational probes below did use model requests. No independent reproduction of the paper turned up in the bounded literature/web search. Paper mirrors, summaries and the authors' dashboard are not replications. |

Five suites, shown as tasks × rounds per configured harness/model: TB4 63×5, TB-Science 70×3,
ALE 105×3, OSWorld 108×3 and AutomationBench 600×2. Three high-effort frontier models were
`gpt-6-astra`, `claude-opus-5-5` and `gemini-4-carbon`. Gemini only appears on TB4. The
paper reports 175 main-table rounds, 16 frontier ablation rounds and 30 separate lower-tier rounds.
The comparison uses benchmark-specific official scoring (including partial credit for
AutomationBench), isolated Docker or QEMU/KVM environments, matched per-suite resource limits,
and Harbor 0.22.0 or native runners. OSWorld gives other harnesses the official GUI MCP server
with shell access, while FreeHand uses bash only. This is a test of complete configured harnesses,
not a one-variable tool-count experiment. Appendix E separately runs controlled ablations.
Appendix G pairs by task, accounts for repeated rounds with a hierarchical cluster bootstrap
(20,000 draws) and reports per-setting multiplicity adjustments. Leave-one-suite-out supports the
aggregate direction without establishing performance on new Symphony workflows.

Table 4 identifies Codex 0.156.1 (TB4), 0.153.2 (OSWorld) and 0.162.1 (other suites).
Claude Code is 2.1.170 on OSWorld and 2.1.299 otherwise. Gemini CLI is 0.66.0, OpenCode
1.19.0, DeepSeek Harness 0.2.2rc2, Pi 0.87.1 and/or 1.5.2 by suite, and mini-swe-agent 2.4.6
on TB4. Table 3's Codex audit version 0.167.0-alpha.3.2 is not a scored version. Table 4
does not give an immutable FreeHand revision. Appendix C accounts for uncached/cached input and
output at list rates ($10/$1/$50 per million Astra tokens, reasoning included). Claude also
accounts separately for cache writes ($4/$0.20/$5/$20), and Gemini thinking counts as output
($4/$0.20/$20). These costs are not subscription bills. The public
[Harbor adapter](https://github.com/microsoft/FreeHand/blob/608160a91accf4c7c445c4a6c0e793cf3388a59a/src/freehand/integrations/harbor.py) and [run
notes](https://github.com/microsoft/FreeHand/blob/608160a91accf4c7c445c4a6c0e793cf3388a59a/docs/benchmarks.md) fix nonstreaming JSON, omit `prompt_cache_key`, use API-key auth
and give the agent's meter flat Astra rates. That recipe does not by itself recreate the
comparison: exact provider snapshots, per-baseline command/config manifests, task-order/seed and
proxy policy, and full raw paired traces were not independently established. Don't apply the
paper's cost or speed ratio to a Symphony session.

## Source seams and capability coverage

These are findings from the pinned source and documentation unless marked observed. The
[FreeHand desktop](https://github.com/microsoft/FreeHand/blob/608160a91accf4c7c445c4a6c0e793cf3388a59a/desktop/main.js) starts or reuses a loopback Python daemon, loads the same
page a browser gets, and handles folder dialogs, menus, window state, update and recovery glue.
[Preload](https://github.com/microsoft/FreeHand/blob/608160a91accf4c7c445c4a6c0e793cf3388a59a/desktop/preload.js) exposes native functions. The window disables Node integration,
uses context isolation and renderer sandboxing, and checks IPC sender/origin. That sandbox is
for Chromium. It does **not** sandbox model commands. The daemon survives window closure, stops
when idle, and discovers an address and bearer token in a private file. The
[HTTP handler](https://github.com/microsoft/FreeHand/blob/608160a91accf4c7c445c4a6c0e793cf3388a59a/src/freehand/server.py) exchanges the URL token for an HttpOnly, SameSite=Strict
cookie and checks Host and request origin. It is local access under one account, not a remote
grant. Local file and Git actions are HTTP operations, not privileged renderer calls.

T3 Code's [Electron main](https://github.com/pingdotgg/t3code/blob/0919b795f51d24969c4605ae68eb41c4c956694e/apps/desktop/src/main.ts) mediates a bundled or attached environment.
Its [architecture](https://github.com/pingdotgg/t3code/blob/0919b795f51d24969c4605ae68eb41c4c956694e/docs/internals/01_architecture.md) exposes typed RPC subscriptions over a
shared [client runtime](https://github.com/pingdotgg/t3code/blob/0919b795f51d24969c4605ae68eb41c4c956694e/packages/client-runtime), with capability adapters separating provider
protocols. The server owns processes, files, Git and checkpoints. SQLite holds projections,
receipts and transactional outbox records. Reconnect and provider recovery are different:
lost provider effects are retired rather than replayed. [Remote
environments](https://github.com/pingdotgg/t3code/blob/0919b795f51d24969c4605ae68eb41c4c956694e/docs/internals/05_remote.md) and [environment authorization](https://github.com/pingdotgg/t3code/blob/0919b795f51d24969c4605ae68eb41c4c956694e/docs/internals/04_environment-auth.md)
provide useful models but are not Symphony grants. T3 Code's Expo/React Native client can reuse
its runtime. It is not an implementation of a SwiftUI iPhone or iPad client.
T3 scopes pairing/session grants, supports proof-key-bound tokens and uses short-lived WebSocket
tickets plus per-RPC authorization. Its desktop
[connection catalog](https://github.com/pingdotgg/t3code/blob/0919b795f51d24969c4605ae68eb41c4c956694e/apps/desktop/src/app/DesktopConnectionCatalogStore.ts)
uses Electron safeStorage for credentials. That is a different trust boundary from FreeHand's
file-private token, and neither mechanism substitutes for Symphony's authorization policy.

| Required surface | FreeHand stock | T3 Code stock | Symphony use |
| --- | --- | --- | --- |
| Project discovery, navigation, thread search and personal chat | Local folders/projects, worktrees, pinned/recent/archived, running/failed/unread Activity and a persistent no-project workspace. No connected-machine grant selector. | Environment/project/repo sidebar, project search, thread/worktree identity and settlement. | Use T3's explicit machine and project identity. Borrow FreeHand's compact go-anywhere and no-project entry, without making an execution location implicit. |
| Coding thread and composition | Streaming Markdown, tool folding, queue, stop, file mentions and attachments, model/effort selection, retry and reconnect. The ACP path rejects a second prompt while busy. | Provider-specific capabilities, steering, queued turns, questions, subagents and diff-to-composer. | Use capability-gated actions, keep send, queue and steer distinct. Port FreeHand's timeline and follow-latest affordances after testing long histories. |
| Authorization and execution | No command approval or model sandbox by default. Project trust gates instruction loading, not filesystem permission. Optional `pre_bash` hook can refuse. Shell and terminal use the host user's powers. | Per-thread, provider-dependent permission modes. Default Full access is not Symphony policy. A permission UI alone does not guarantee uniform provider enforcement. | Show command, absolute cwd, machine, request identity and consequence. Rust checks scope and expiry and consumes one approval once. No renderer-only decision, hook-as-sandbox or default privilege expansion. |
| Recovery, persistence and context | Sessions/transcripts on disk, editable model-native context, drafts/preferences in SQLite, desktop draft backup. SSE resumes from a bounded 500-event buffer. UI can reload state. Terminal ends if daemon restarts. | Event projections and bounded replay, durable command intent and separate provider-session recovery. | Keep authoritative journal separate from mutable model context, with cursored resume or fresh snapshot and stale-action rejection. Borrow draft acknowledgement and activity cues, not FreeHand's journal semantics. |
| Changes, undo, review and files | Turn/directory snapshots and overlap checks, selective revert preview, changes/files/Git panels, terminal, attachments, line comments held in draft. Undo excludes ignored and large files, outside paths and external side effects. | Worktrees, Git-backed checkpoints, provider-aware rollback, file/diff panes and line comments. | Borrow line-to-draft and clear conflict/overwrite states. Never map file undo to delivery rollback or re-run external effects. Keep revision-bound evidence and board review. |
| Tools, peers and isolation | Bash, configured MCP and ACP session-scoped MCP. Local ACP v1 has init/new/load/prompt/cancel and streaming. No ACP permission requests, remote transport, session listing or fork. Headless sessions can be launched and resumed by ID; no native Symphony callback or T3-style durable delegated child workflow found. | Provider adapters including ACP and native Codex, tool surfaces and named subagent routing. Remote connections/pairing/SSH have their own transport and auth contracts. | Use Rust-owned native protocol first. An optional adapter needs proven stop/reap and enforced grants. A child agent's actions remain attributed to that child and machine. |
| Symphony work and delivery | No equivalent board, task role thread, review queue, design cards, document entrypoints, report/run evidence, catalogue or per-board administration found. | Issue, triage and workflow features are not Symphony's board, committed decisions or landing evidence. The [existing inventory](merge-client.md#a-t3-codes-client-page-by-page) makes the gap concrete. | Retain home, board/task actions, queue/review, docs/cards/comments, reports/runs, agents, people/settings and delivery/artifact links. A coding child links back to a task without becoming its record of authority. |
| Accessibility and compact clients | Keyboard focus, shortcuts, reduced-motion handling and responsive browser panels have source tests. Minimum desktop window 420×480. iPhone/iPad native, VoiceOver, dynamic type and split view not verified. | Responsive browser, keyboard and mobile-specific layouts. Published upstream app is not proof of Swift or tablet parity. | Use native focus, reading order, touch targets, large text, iPad split view, and disconnected/read-only states. Do not ship browser resizing as native parity. |

FreeHand detail comes from [workbench](https://github.com/microsoft/FreeHand/blob/608160a91accf4c7c445c4a6c0e793cf3388a59a/docs/workbench.md),
[web UI behaviors](https://github.com/microsoft/FreeHand/blob/608160a91accf4c7c445c4a6c0e793cf3388a59a/docs/web-ui.md), [ACP capabilities/trust](https://github.com/microsoft/FreeHand/blob/608160a91accf4c7c445c4a6c0e793cf3388a59a/docs/acp.md),
[security](https://github.com/microsoft/FreeHand/blob/608160a91accf4c7c445c4a6c0e793cf3388a59a/docs/security.md), [server stream](https://github.com/microsoft/FreeHand/blob/608160a91accf4c7c445c4a6c0e793cf3388a59a/src/freehand/server.py),
[controller](https://github.com/microsoft/FreeHand/blob/608160a91accf4c7c445c4a6c0e793cf3388a59a/src/freehand/control.py) and [snapshots](https://github.com/microsoft/FreeHand/blob/608160a91accf4c7c445c4a6c0e793cf3388a59a/src/freehand/snapshots.py).
Credentials are private-mode JSON, not a Keychain boundary from the model's shell. Settings can
filter environment names, but the shell still runs with the same OS permissions. Git writes can
trigger user's hooks with their identity, and a renderer-local preview is not an execution
sandbox. Public-link favicons may contact an external service. Symphony must keep vendored assets,
not import that request behavior. T3 details come from [permissions](https://github.com/pingdotgg/t3code/blob/0919b795f51d24969c4605ae68eb41c4c956694e/docs/user/permission-modes.md),
[provider capabilities](https://github.com/pingdotgg/t3code/blob/0919b795f51d24969c4605ae68eb41c4c956694e/docs/internals/03_providers.md),
[subagents](https://github.com/pingdotgg/t3code/blob/0919b795f51d24969c4605ae68eb41c4c956694e/docs/user/subagents.md), [diffs](https://github.com/pingdotgg/t3code/blob/0919b795f51d24969c4605ae68eb41c4c956694e/docs/user/diffs.md) and [mobile layout](https://github.com/pingdotgg/t3code/blob/0919b795f51d24969c4605ae68eb41c4c956694e/docs/internals/11_mobile-layout.md).

### Delegation and recurring board checks

A separate functional follow-up inspected installed **FreeHand 0.1.3**, with the relevant CLI,
controller and runtime files matching [source 1ac2ba4](https://github.com/microsoft/FreeHand/tree/1ac2ba45d915e765b5ad701dcc50dddd1ba31b7d).
These observations do not replace the earlier source pins or measure quality, comparative
speed, cost, sandboxing or production task delivery. The [retained operational evidence](../../history/freehand-session-orchestration.md)
records commands, versions, results and the limits of each probe without local credentials.

| Capability | Evidence and limit |
| --- | --- |
| Launch a helper and recover its result | **Observed:** `freehand -p TASK --json` created a distinct read-only helper on `gpt-6.1-sol` high and emitted session and result records. A successful result is evidence of that bounded assignment, not a board role, grant or general delivery guarantee. |
| Resume the exact conversation | **Observed:** `--resume ID --model gpt-6.2-sol --effort high -p TASK --json` returned the same ID, `resumed: true`, and the requested marker with prior context. A separate 6.2 bootstrap also completed. This is functional model availability and continuity, not a paired model comparison. |
| Address the desktop session | **Observed:** authenticated local API create, state read and title update worked; the empty desktop probe ran no model. No API message, queue, steer, cancellation or reconnect probe was completed. |
| Follow up while busy | **Source-reviewed only:** `/api/sessions/ID/message` distinguishes `mode: "queue"` from `"steer"`. A session running in another process refuses submission rather than durably queueing it there. Headless resume is not a live-message channel; its per-session lock rejects concurrent execution. |
| Observe completion and recover | **Source-reviewed only:** CLI JSONL includes a session ID and terminal result status; exit zero alone does not prove success. API SSE uses turn/idle events, with a 500-event in-memory replay buffer and state/history fallback, not durable event cursors. Stop/reap, interrupted delivery and cross-process recovery remain unproved by these probes. |

**Keep FreeHand conversation identity separate from board identity.** The inspected desktop
session inherited a `CODEX_THREAD_ID` belonging to the other orchestrator despite having its
own `FREEHAND_SESSION`. Registering an autodetected Codex callback would therefore address the
wrong conversation; it was deliberately not attempted. Symphony's examined launcher/callback
code has no native FreeHand adapter. A FreeHand ID is not a board handle, and choosing an OpenAI
model does not make the harness a Codex CLI session. Clear inherited native callback identities;
formal delegates need their own authorized board handle and separate checkout. Do not inherit
the parent's `TASKS_SESSION` or `TASKS_TASK` into an unassigned helper. An existing desktop daemon
supplies its own environment, so cleaning the API caller's environment does not clean the child.

Several additional limits come from source, not successful runtime probes. CLI `--resume`
retains the saved provider; model/effort overrides apply to that invocation without changing
future-session defaults. The API model/effort configuration endpoint also updates defaults,
so it was not used in the trial. The examined headless path does not implement `--fork`, even
though the interactive path does; a conversation copy is not worktree isolation. Trust controls
instruction loading, not execution permissions, and a separately created worktree needs its
trust checked. The local API bearer authorizes powerful host operations, not a narrowly scoped
board notification. Do not publish it or substitute it for a project or device grant.

**Recurring checks are a separate integration, not a stock FreeHand feature established here.**
The examined CLI and documentation describe headless runs and the local daemon/API, but no
built-in recurring scheduler or requirement/recommendation to grant Bash Full Disk Access was
found. A custom 30-minute macOS `launchd` job registered but repeatedly failed with exit 126 and
`Operation not permitted` before its script could access the checkout in Documents. The exact
macOS privacy attribution was not established; there is no successful scheduled check, and the
job is disabled. Broad Full Disk Access for `/bin/bash` would affect other Bash scripts too and
is not a justified default for a reminder or a FreeHand adoption prerequisite.

A narrower custom design to evaluate is an authenticated notification to an already-running
FreeHand session, rather than a background shell reading the checkout. It is **not implemented
or validated** here, still needs credential protection and queue/deduplication tests, and depends
on daemon availability: the documented service can exit after ten idle minutes with no window
open. Neither that proposal nor a timer is a native Symphony board callback. Integration should
prove correct child attribution, bounded authority and recovery before relying on unattended work.

### What the screens support

FreeHand's [stock workbench demo](https://github.com/microsoft/FreeHand/blob/608160a91accf4c7c445c4a6c0e793cf3388a59a/docs/assets/desktop-demo.webp) is an upstream capture,
not a Symphony mockup. The local hidden-window smoke confirmed DOM readiness but returned a
blank captured frame, so it supplies no visual evidence. The
[older pinned T3 capture](merge-client/t3-fork-board-slice-light.webp) is a fork trial, not the
stock board. T3's [stock right panel](https://github.com/pingdotgg/t3code/blob/0919b795f51d24969c4605ae68eb41c4c956694e/docs/user/images/right-panel.webp) and
[settlement capture](https://github.com/pingdotgg/t3code/blob/0919b795f51d24969c4605ae68eb41c4c956694e/docs/user/images/drag-to-settle.webp) show coding surfaces under its
own authority. FreeHand's sample has an Activity badge and branch/model controls under the
composer. T3 identifies the machine on each thread row and opens Diff, Files and Terminal
as secondary surfaces without leaving the thread. The workbench's tool folding, turn timeline and add-lines-to-draft behavior are
better candidates than its entire chrome. FreeHand's workbench menus concentrate local file,
preview and terminal operations, but T3's model/environment and approval cues better match
a person supervising distributed coding. Neither capture proves recovery, an actual approval
boundary or accessible traversal. Reuse the concrete patterns, not proof by screenshot.

## Size and bounded measurements

Source pins are [FreeHand 608160a](https://github.com/microsoft/FreeHand/tree/608160a91accf4c7c445c4a6c0e793cf3388a59a),
[T3 Code 0919b79](https://github.com/pingdotgg/t3code/tree/0919b795f51d24969c4605ae68eb41c4c956694e)
and Symphony `4c638069fc8f156cfb31333455b6654d31acd808`. The [previous T3 client
measurements](merge-client.md#decision-evidence) use a different T3 pin and workload.

| Static count | FreeHand | T3 Code |
| --- | ---: | ---: |
| Desktop shell authored source | 1,145 lines | 51,883 lines |
| Web/desktop renderer authored source | 14,743 lines | 405,386 lines |
| Additional shared client/runtime/contract scope, not import closure | In renderer above | 172,195 lines |
| Core runtime / provider adapters | 5,117 lines | 91,179 lines |
| Service and CLI, excluding previous rows | 16,431 lines | 370,799 lines |
| Mobile and native source scope | Not present | 385,147 lines |
| Whole repo authored source candidates | 38,335 lines, 86 files | 1,683,400 lines, 6,409 files |
| Test/fixture paths | 33,617 source lines, 167 files | 778,283 source lines, 2,743 files |
| Generated/vendor category | 568 source lines, 1,887,317 bytes | 3,947,435 source lines, 224,968,025 bytes |
| Assets outside the previous two categories | 9,305,963 bytes | 33,373,078 bytes |
| Desktop production lockfile closure | 17 npm locations, plus Python service | 379 external snapshots and 29 workspace packages |
| Desktop, web and server combined production closure | Same 17 npm locations and 21 Python dependencies installed in the base environment | 999 external snapshots and 32 workspace packages |
| Whole lock, including development/optional/platform variants | 281 npm locations and 46 non-project uv records | 2,584 pnpm package records |
| Shipped browser JavaScript inventory | 707,491 bytes in 13 source JS files | 49,280,234 bytes in 1,000 built JS files |
| Apple Silicon DMG, published bytes | [0.1.3 preview](https://github.com/microsoft/FreeHand/releases/tag/v0.1.3), 151,445,438 | [0.1.14 non-nightly Beta](https://github.com/pingdotgg/t3code/releases/tag/v0.1.14), 235,875,887, and [0.1.15 nightly](https://github.com/pingdotgg/t3code/releases/tag/v0.1.15-nightly.20261207.5851), 244,140,628 |
| Apple Silicon app bundle, logical regular-file bytes | 331,542,801, FreeHand preview | 574,431,361, T3 Code (Beta) |

Physical lines include comments and blanks. Classifications use the same suffixes and path
rules with explicit generated exceptions. T3's checked-in reference trees under `.repos`
are vendor, not authored source. The shell scope excludes build scripts but includes platform
glue. The whole-repo count includes marketing, scripts and tooling. Unmarked generated content
may still be counted. Test file counts include non-code fixtures. npm install locations and
pnpm snapshots both include transitive and optional dependencies but count peers and versions
differently. Installed Python packages are a third unit. The shell bucket includes GNOME
integration, and renderer and shared scopes include features outside the Mac path. The source
inventory is not an import closure. The JS inventory juxtaposes source files and built chunks and
is neither normalized shipped JS nor bytes loaded on first visit. None of these ratios estimates
porting cost. The release
sizes are GitHub asset metadata at distinct release pins. Bundle sizes are logical installed
payload, measured without following links from SHA-256-verified read-only disk images.
They exclude profile data and filesystem compression, so are not installed disk allocation.
FreeHand's Frameworks directory is 264.3 MB and frozen CLI/Python resource folder is
56.1 MB. T3's Frameworks directory is 251.0 MB and its application archive plus unpacked
archive contents are 279.6 MB. These are directory totals, not exclusive attribution of every
runtime component. See the [text digest](/artifacts/uploads/9129030a0825d28ba3bb69a5689c91ff710f75701f84306ab60ab9ed280da126.txt)
and [reproduction archive with scripts and raw samples](/artifacts/docs/freehand-evaluation/freehand-evaluation-evidence.tar.gz).

| Local observation | FreeHand | T3 Code |
| --- | --- | --- |
| Process launch to stock hidden smoke report | Cold daemon 1.554 s median (1.467–6.786), reused daemon 1.170 s (1.046–1.929), n=5 each. DOM/data ready, not visible composer or model sign-in. | Unknown. No equivalent stock endpoint measured. |
| Read-only mounted release, same hidden smoke report | FreeHand preview cold daemon 1.089 s median (0.999–7.014), reused daemon 0.797 s (0.728–0.884), n=5 each. Main 158,720–159,280 KiB and frozen daemon 72,624–74,176 KiB at report handoff. | Unknown. Packaged profile isolation could not be established on this account. |
| RSS at smoke-report handoff | Main 223,920–225,072 KiB, daemon 55,216–57,232 KiB, renderer 136,768–140,864 KiB where identified. GPU, utility and unnamed helpers in raw data. Snapshots racing helper shutdown are incomplete. | Unknown. |
| Transcript and reconnect evidence | Four browser/HTTP checks pass: 25 heavy turns with live scroll, responsive/IME behavior, 143-turn timeline, scroll ownership and SSE replay. Smaller functional fixtures, not throughput. | 51 Codex native replay and provider recovery tests pass, including approvals, interrupt, streamed command output, child-agent actions and rollback. No renderer measured. |
| Matched idle/streaming RSS, frames, burst and reconnect under planned load | Unknown | Unknown |
| First build and unchanged rerun | 96.77 / 56.90 s, source to ad-hoc unpacked app, including frozen Python and signing | 46.82 / 31.94 s, web/server/desktop bundles without packaging or signing |
| Other validation | Build-dependency contract and 41 updater and release tests passed | Production renderer built, no packaged runtime tested |

Host was Apple M3 Max (`Mac15,8`), 64 GiB, arm64 macOS 26.7.3 (25G342).
FreeHand used Node 22.21.1, Python 3.13.15, uv 0.13.10 and Electron 45.3.4. T3 used
Node 26.13.1, pnpm 12.14.0 and Vite+ 1.8.0, with Electron 44.10.1 pinned.
FreeHand's check uses a fresh Electron profile every time, five fresh private FreeHand data dirs
and a reused daemon per pair. OS caches were not flushed. The upstream `signedIn` field only
means the local URL bearer token was exchanged, not that a model provider was authenticated.
Shared load was not controlled (one-minute load 17.8–19.1 at source launch and 12.7–15.5 at
mounted release launch). Do not infer a source/package speedup from that comparison. Neither
build timing measures edit-to-preview latency. FreeHand cleans and repacks even without changes.

The predeclared matched workload was 500 message pairs, 100 tool events, 2,000 deterministic
text fragments at 100/s and a mid-stream disconnect. Neither the stock hidden FreeHand smoke nor
T3's server replay implements the same packaged client fixture. The smoke exits at DOM readiness.
On this Mac a harmless Electron probe with a scratch HOME and `--user-data-dir` still reported
the real OS home and Application Support as its Electron `home` and `appData`. Node's
`os.homedir()` did return the scratch home, which is what T3's
[main entry](https://github.com/pingdotgg/t3code/blob/0919b795f51d24969c4605ae68eb41c4c956694e/apps/desktop/src/main.ts)
uses to derive its own profile directory. That makes file-profile isolation plausible but
does not isolate macOS Keychain or the packaged application identity. T3 also uses
[native credential storage](https://github.com/pingdotgg/t3code/blob/0919b795f51d24969c4605ae68eb41c4c956694e/apps/desktop/src/electron/ElectronSafeStorage.ts)
and its
[first-launch code](https://github.com/pingdotgg/t3code/blob/0919b795f51d24969c4605ae68eb41c4c956694e/apps/desktop/src/app/DesktopCliCommand.ts)
can install a CLI. A scratch server and file profile do not prove containment of the full
stock launch, and no packaged offline replay mode was established. No T3 desktop launch was
attempted against the existing account. No release app was installed or given system trust.
A valid cross-app speed result needs an isolated OS account or VM, both fixtures, a common
visible/usable endpoint and continued attribution after the initial paint.

A separate **FreeHand browser probe**, n=3 with Chrome 158.0.8127.108 headless, loaded 500
synthetic message pairs via its actual journal. Navigation to all 500 replies took 9.45 s
median (8.12–11.95). The transcript retained 15,500 descendant elements. A 60-frame
programmatic scroll had a 16.7 ms median interval in each run but 16.8–33.3 ms p95 and
about 83 ms worst intervals. The last of 100 synthetic tool results appeared after
17.8 ms median (12.6–95.4). During the 2,000-fragment stream, all marker first occurrences
were in order. Renderer RSS rose from 776,560–833,616 KiB before scroll to
858,432–913,856 KiB during streaming. The Python process includes the fixture itself.
This does not prove deduplication, reconnect under that stream or a comparable Electron
result. Host load was about 9–12 at sample completion. T3's
[bounded thread history and virtualized rows](https://github.com/pingdotgg/t3code/blob/0919b795f51d24969c4605ae68eb41c4c956694e/docs/internals/16_performance-regressions.md#wire-and-payload-budgets)
are worth preserving if a long conversation is common. FreeHand's smaller renderer did
not mean a small retained transcript in this workload.

Separately, **T3's upstream browser benchmark** ran against its built renderer with
Chromium 156.0.8078.4 and a private replay server. The 500-turn seed was stopped when
its serial CLI setup was pacing toward tens of minutes. A bounded 25-heavy-turn run
completed, with one first visit and four revisits per switch. First switch to the seeded
thread painted in 88 ms, with revisits at 80 ms median (56–88). The one cold thread-page
load reported readiness in 512 ms, with 213 scripts totaling 9,076 KiB decoded. The five
wheel-up samples reported 6% median dropped frames and a 73 ms longest animation-frame task.
Post-GC heap went from 60.7 MB at load to 72.2 MB after the rounds, not process RSS. This
run used a different browser, input, transcript and paint endpoint from the FreeHand probe.
Neither the in-app switch nor a post-GC heap count can be divided by FreeHand's navigation
time or RSS. The evidence includes the commands, raw samples and an initial fake-forge
TLS failure that was resolved by selecting Homebrew OpenSSL for fixture certificate generation.

## Integration choices

| Direction | Pieces affected |
| --- | --- |
| Preserve working surfaces, test pattern ports | Prototype timeline navigation, draft acknowledgement, activity cues and review-comment drafts alongside working Symphony surfaces and Rust contracts. No provider change or frontend selection. |
| Copy isolated source | Consider the pure screen model in [terminal.js](https://github.com/microsoft/FreeHand/blob/608160a91accf4c7c445c4a6c0e793cf3388a59a/src/freehand/web/terminal.js) or extract geometry from [timeline.js](https://github.com/microsoft/FreeHand/blob/608160a91accf4c7c445c4a6c0e793cf3388a59a/src/freehand/web/timeline.js). The terminal has no graphics or mouse reporting. Timeline UI depends on DOM, view state and CSS. Prefer porting behavior unless copying demonstrably saves work after accessibility and maintenance. |
| Rebase on FreeHand | Replace its HTTP/session authority inside [app.js](https://github.com/microsoft/FreeHand/blob/608160a91accf4c7c445c4a6c0e793cf3388a59a/src/freehand/web/app.js) and [workbench.js](https://github.com/microsoft/FreeHand/blob/608160a91accf4c7c445c4a6c0e793cf3388a59a/src/freehand/web/workbench.js). Rebuild board and review destinations, grants, approvals, recovery, provider integration, Swift surfaces and release plumbing. Reusing the stock shell without the Python backend does not buy those pieces. |
| Optional harness adapter | ACP is a real seam, but FreeHand's ACP cannot request command approval and runs bash/MCP. A pass-through would bypass Rust grant enforcement. Explore only as a future externally provisioned or Rust-native adapter with a provable enforced execution boundary, not upstream Python bundled or invoked as Symphony tooling. |

The timeline can be ported with a view model of turn IDs, labels, positions and focus. Its two
renderers can share the semantics without sharing DOM code. Draft recovery is a larger slice:
it touches Rust persistence, acknowledgements and replays plus each client's unsent state.
Line references cross the diff viewer and composer but need only the explicit revision/path/line
contract. By contrast, even a renderer-only FreeHand fork needs protocol adapters for project
selection, files, changes, Git and recovery before it can host the same journeys, and then
still needs native Swift views. Avoiding Python alone does not remove that integration work.

The UI boundary is **Electron or Swift → Rust queries/subscriptions and scoped commands →
journal, workspace and provider**. Commands target a named machine/workspace. A reply draft
returns an accepted sequence, not a provider receipt. A review comment names revision, path and
line and becomes draft text, not a write or approval. The optional harness boundary would be
**Rust → isolated adapter → provider**. Rust owns process lifetime, credentials, deadlines,
commands and the durable record. Model-editable context must stay separate from the audit trail,
user obligations, execution grants and approval identity. Reading stdout cannot enforce what a
subprocess ran.

Both sources are MIT. FreeHand has LobeHub/models.dev-derived model assets, Pierre (Apache-2.0)
and Lucide/Feather file icons, and separate bundled Python obligations. T3 has third-party notices
and separate trademark rules. Preserve notices for code actually carried and check transitive
licenses and marks, not just repository labels. Signing, update feeds and brand stay Symphony's.
FreeHand's compact source comes with tight renderer/service coupling. T3's larger scope comes
with maintenance of rapidly changing package and RPC interfaces. An isolated adaptation avoids
tracking either entire fork.
[FreeHand license](https://github.com/microsoft/FreeHand/blob/608160a91accf4c7c445c4a6c0e793cf3388a59a/LICENSE),
[notices](https://github.com/microsoft/FreeHand/blob/608160a91accf4c7c445c4a6c0e793cf3388a59a/THIRD_PARTY_NOTICES.md),
[release workflow](https://github.com/microsoft/FreeHand/blob/608160a91accf4c7c445c4a6c0e793cf3388a59a/.github/workflows/desktop-release.yml),
[T3 license](https://github.com/pingdotgg/t3code/blob/0919b795f51d24969c4605ae68eb41c4c956694e/LICENSE),
[desktop release workflow](https://github.com/pingdotgg/t3code/blob/0919b795f51d24969c4605ae68eb41c4c956694e/.github/workflows/release-desktop.yml),
[trademark](https://github.com/pingdotgg/t3code/blob/0919b795f51d24969c4605ae68eb41c4c956694e/TRADEMARK.md)
and [notices](https://github.com/pingdotgg/t3code/tree/0919b795f51d24969c4605ae68eb41c4c956694e/third-party-licenses).

### What would change the recommendation

1. **Interaction pilot, no runtime change.** In the pending workspace design compare isolated
   source reuse where practical with a pattern port over the same Rust contracts and fake
   fixture. Exercise populated projects and non-project sessions, status, recents and pins,
   task discussion versus coding, a document sidebar using the registered component with a
   reliable return path, diff-to-draft recovery, and a bound approval and receipt. Compare
   parity, added adapters and keyboard, touch, large text and split-view behavior across desktop,
   iPhone and iPad. Preserve working board and review links. Drop treatments that interrupt
   reading during streaming. Matched reuse versus port cost and desktop performance remain open.
2. **Measure equivalent shells.** Compare the packaged fixture against the Symphony baseline,
   reporting first usable paint, bytes, attributed RSS, scroll frames, recovery and draft
   correctness. No-go if any current cap, approval binding or parity journey regresses.
3. **Prove the harness boundary first.** Require process stop/reap, revocation, one-use approval,
   explicit target/cwd, durable replay and no unintended credential scope in fake-provider
   tests. A separately authorized quality experiment can then compare exact model versions
   across paired representative tasks, disclosing quality, cost, time and authorization
   failures. No-go if it needs another authority or cannot meet the runtime rule.
4. **Larger replacement only after parity.** The strongest counterargument is that FreeHand
   has useful local Git, terminal, draft and undo UX in far less code than T3. Test isolated
   features to capture that difference. A replacement needs a measured advantage after board,
   review, native and remote functionality is supplied. Adoption requires an owner decision
   at the relevant design. This report neither asks for nor records a switch.
