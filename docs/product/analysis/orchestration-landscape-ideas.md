# Open-source orchestration projects: ideas that need no code

The ideas that [the survey of open-source orchestration projects](orchestration-landscape.md) found
in the projects it read and that could be taken as written, with no code of theirs: each with the
project that shows it and what the four systems already compared (the Symphony, T3 Code, Orkas and
Paperclip) have of it.

The nine family files contain 927 idea records. Exact idea/project/path duplicates are rendered once
below: 927 distinct records. Grouping is navigation, not a ranking or a full-evaluation selection.
README-only ideas retain their label. A path identifies source to inspect; it does not establish
that a module can be copied without its dependencies.

## a task board for agents

| Idea | Project | Path |
|---|---|---|
| PR feedback sent to the owning worker with the failed job's log tail, per-comment dedup and a guard for sessions waiting on a prompt | orchestratorinc/agent-orchestrator | backend/internal/lifecycle/reactions.go |
| Reviewer findings as inline comments tagged [P0] to [P2], each a required change | orchestratorinc/agent-orchestrator | backend/internal/review/prompt.go |
| Parent and root run lineage with a rule that an agent's comment never starts another agent | croffasia/itsaplan | packages/db/src/schema/app.ts; docs/dev/agents.md |
| A close as done that needs typed evidence: commit:, pr:, test:, reviewed-paths:, external:, attachment: | kenn-io/kata | cmd/kata/close.go; internal/db/evidence_targets.go |
| Reply kinds on a finding: reply, confirm, refute, supersede, with a minimum length for confirm and refute | kenn-io/kata | internal/db/comment_reply_write.go |
| Role agents as a folder format: catalog.yaml with tool policy, effort and columns, prompt.md, rules/, skills/*/SKILL.md, columns/ | makifbaysal/tasktrooper | catalog/agents/ |
| The invariants of a claim queue written as conformance tests (one winner among concurrent claimers, owner-only heartbeat, reaping, dependency gating, retry limit) | roboticforce/sugar | tests/test_task_store_conformance.py; docs/storage-port.md |
| Lanes that each write a stricter artifact on the card and distrust the lane before (README only) | phodal/routa | README.md (README only) |
| A production check that runs hourly for 48 hours after a fix goes live and files a follow-up card when the symptom returns (README only) | ottr-ai/ottr | README.md (README only) |
| A correction told to one agent offered as a rule that later agents' work is checked against (README only) | splashxmoon/friday-code | README.md (README only) |
| A board in git refs pushed with --atomic --force-with-lease against a mirror of the remote, with take-back and rerun for commands that decide afresh, as an export or sync path | getty/karr | docs/adr/0008-the-board-push-is-guarded.md; lib/App/karr/Git.pm; lib/App/karr/Role/ReapplyOnStale.pm |
| A check guard: a pass does not count when the work changed what the check runs, skipped or deleted tests, or passed only on retry; gates in off, observe or enforce modes with a log of what they would have held | teamtrailhq/teamtrail | packages/core/src/checkGuard/; packages/core/src/model/gateMode.ts |
| A review limit that refuses new implementation claims while finished work waits for the person (off by default), beside a queue score whose parts mostly carry a reason | teamtrailhq/teamtrail | packages/cli/src/mcp/trail/reviewLimit.ts; packages/core/src/attention/score.ts |
| A command guard with its own shell parser through wrappers and options, a fix line on each deny rule, a policy snapshot from merged main at session start, and denial in unattended runs when anything cannot be read | ariesworx/aries | internal/guard/sh.go; internal/guard/policy.go; internal/guard/guard.go |
| A reviewer result block: result, reason, fixable_by, and findings with id, severity, where, expected, observed and resolved | ForgeAILab/forge | docs/spec/specs/review-findings/spec.md |
| A mute list for recurring sweeps, given back to the agent on the next run (README only) | fluado/faru | README.md (README only) |
| Workspaces kept apart by PostgreSQL row-level security under an app role that cannot bypass it (README only) | usetuff/tuff | README.md (README only) |
| A per-task list of files a worker may change, checked before edits through the harness's write tools and held at merge, widened only by an owner decision | kourgeorge/symcc | hooks/app/ask.ts; hooks/core/task.ts; hooks/app/finish.ts |
| A fixed cause (ticket, plan, implementation, tests, documents, environment, unknown) on every review finding, counted per run | brainpad-whiterabbit/deguboard | packages/core/src/model/run.ts |
| A board on an orphan git branch shared between clones by a field-level three-way merge driver, with a push used as compare-and-swap for new ids | brainpad-whiterabbit/deguboard | packages/core/src/git/merge.ts |
| Agents held by the board column, with an Auto switch, a next column and a typed result line deciding the move | Yotech-AI/hersir | crates/gizai-core/src/workflow.rs |
| Worktrees per member nested under one task's worktree, with review and test requests aimed at a member's commit and a merge back | agent-tower/core | packages/server/src/services/team-scheduler.service.ts; packages/server/prisma/schema.prisma |
| Verify signed cross-host mail with trust on first use; accept legacy unsigned mail only from unpinned hosts, rejecting invalid/changed keys and unsigned pinned hosts. | fnodotdev/fno | crates/fno-agent/src/runtime/mail_arm.rs |
| A denial that retires the queued actions depending on a provisional ID the denied action was to create | cloudflare/cloudflare-os | packages/gatekeeper-kit/src/actions.ts |
| Scope (files, modules, risk tags) declared when work is claimed, with overlap warnings | get-concord-ai/concord-mcp | src/domain/overlap.ts |
| A plan document whose approval creates its tasks and the dependency edges among them in one step, refusing a cycle, with the plan's documents attached to every task | chorus-aidlc/chorus | src/services/proposal.service.ts |
| A developer self-check with evidence beside the verifier's mark on each acceptance criterion | chorus-aidlc/chorus | prisma/schema.prisma (AcceptanceCriterion) |
| A guard that holds an agent's post or claim while there are messages it has not read | team-commonly/commonly | README only |
| Targeting a standard managed-agents API contract so a factory can swap execution backends | openma-ai/open-managed-agents | README only |
| A request that closes only on the requester's sign-off | mdiri-ai/soduwork | README only |
| A merge queue that batches finished work and bisects failures | gastownhall/gastown | README only |
| Intent declared per symbol with a deterministic conflict check before code is written | naw103/foremerge | README only |
| Merge authority allowed to a role only while its regret-free rate, from a nightly trace of later fixes, holds a bar a person set | codecast-sh/codecast | docs/architecture/regret.md; packages/convex/convex/landedChanges.ts |
| A Stop hook that refuses to let a worker end with its task open or its commits unpushed | ng/yggdrasil | src/cli/stop_check.rs |
| Review verdicts as signed files in git, bound to the full commit and refused when the reviewer's key also signed that commit, checkable offline | vggg/barony | cli/src/baron/signed_verdict.py |
| An ADR refused as accepted unless it records which corpus was searched for prior art and what was found | vggg/barony | cli/src/baron/adr.py |
| A git snapshot of the tree and index under a hidden ref before a shell command graded risky | JakeSelby/model-citizen | policy/hooks/grade-bash.py |
| Auto-merge only when every changed file lies inside a declared task scope and no protected path is touched; otherwise the reasons are posted for a person | towNingtek/swarm | swarm/epiclib/swarm.py (auto_merge_blockers) |
| A hand-off that carries a task's pinned branch@sha and path reservations, and a DONE receipt the owner can dispute | caffeinatedsoftwarellc/agora | README only |
| Check a headless agent’s proposed final response in its Stop hook and continue when the model judge finds unfinished work, with failure behaviour explicit. | hezo-ai/hezo | packages/server/src/services/stop-hook-prompt.ts |
| Prefer review by another human owner before another model vendor, while making architect/any fallbacks explicit. | mahi80/agentcollab | agentcollab/store.py |
| Tasks written as '@@@task' blocks inside a living spec, with depends_on and conflicts_with, delegated by task id | intent-hq/intent | intentd: crates/intent-services/resources/specialists/v3.19/developer.md; crates/intent-core/src/model.rs |
| Merge trains: approved work batched and tested on an integration commit before landing, held or repaired on failure, with a delivery receipt (approved base and head, tested integration sha, landed ref, validation result) the store refuses to change | madeinorbit/podium | apps/server/src/modules/shipping/service.ts; apps/server/src/store/append-only.ts |
| A run record with review findings as rows (file, line, severity, status) and merge outcome | runmaestro/maestro | src/shared/agent-run/types.ts |
| Screening untrusted issue and PR text in chunks before an agent reads it | runmaestro/maestro | src/main/cue/cue-susfactor.ts |
| A published protocol between one sessions server and many clients, which VS Code's agent UI speaks (README only) | microsoft/agent-host-protocol | README.md |
| A check before a merge of how one worktree's branch collides with every other branch in flight, including clashes git cannot see (README only) | juliensimon/canopy | README.md |
| Cross-vendor review with server-issued finding ids, accept or reject per finding, maintain or withdraw, a recheck at the new head and a recorded waiver | eddy961206/roundtable | internal/room/review_types.go; internal/room/review.go |
| TLA+ specs of turn delivery, the merge queue and a worker lease, each with configs that remove one guard to show it is needed | eddy961206/roundtable | tools/tla/ |
| Project checks run after each turn, failures sent back to the agent up to an attempt limit before a person is asked | OrlojHQ/meridian | docs/checks.md; migrations/0033_project_checks.sql |
| Dependent agent workspaces restacked when a parent commits, is removed, is retargeted or merges (on Jujutsu) | tznc/treq | src-tauri/src/auto_rebase/mod.rs; src-tauri/src/core/pr_stacks.rs |
| Named resource leases (a port, a build, the browser) that agents acquire, renew and release with expiry | JonathanRiche/verde | packages/desktop/src/db/schema.zig; packages/headless/src/registry_protocol.zig |
| A review role refused a seat unless the vendor read from the agent's own configuration differs from the roles it is independent of, an unknown vendor never counted as independent | harnessdesk/harnessdesk | docs/flows.md; packages/server/flows/fix-and-review.yml |
| Review findings as an event-sourced ledger (raise, repair claim, verdict) that flow rules read, in which a damaged history reads as more blocking, never less | harnessdesk/harnessdesk | packages/server/src/findings/model.ts; packages/server/src/findings/journal.ts |
| A task sent to a person when the same gate fails the same way on consecutive commits (failing CI job and test names, or review findings by file and line), with no cap on ordinary fix rounds (at tier 'production' only) | saadnvd1/agent-os | lib/orchestrator/loop-guard.ts |
| Progress as weighted outcomes a small model writes from the brief and marks only from evidence (a commit, a passing run, a posted review), capped at 99% until the lead accepts | daoleno/mewla | daemon/brain/progress_judge.go; daemon/brain/progress.go |
| A close judged by the runtime recorded apart, so the lead's next action reopens it while a person's close is final; expired waits sent to the lead once a day in one event | daoleno/mewla | daemon/brain/wait_end.go; daemon/brain/settle.go |
| The project's CI gate jobs read from its workflow files and commit hook, run once per tree under a shared lock and recorded per commit | mujacica/tade | packages/checks/core/src/ci.ts |
| A merge-tree conflict forecast between every pair of live branches, marked on both agents before either lands | mujacica/tade | packages/core/src/conflicts.ts |
| Claim fleet actions durably and look up uncertain launches before issuing another attempt. | goat-si/goat | apps/server/src/fleet/goals/GoalController.ts |
| Use checkout-specific change/test evidence and blocking-interaction checks before review hand-back, with explicit user overrides and cancellable automatic delivery. | musterhq/muster-code | packages/agent-app/src/runtime/checkout/service.ts |
| One role compiled into each CLI's native subagent file and hook config | tencent/loopforge | internal/httpapi/assistant_subagents.go; internal/runtime/hooks.go |
| A deterministic tripwire over an LLM merge judge: named paths always go to a person, whatever the judge said | owainlewis/machinist | internal/ship/tripwire.go |
| An observe mode in which the merge judge comments its verdict and an outcome label on every PR and merges nothing | owainlewis/machinist | docs/merge-policies.md |
| A graph check before a run: typed bindings between steps, a termination witness for loops, reachable branches, closed diagnostic codes | the-open-engine/zeroshot | crates/openengine-cluster-server/src/graph_verifier.rs |
| Commits credited to a task by patch-id and a scope naming it, when several workers share a checkout | jedarden/needle | src/validation/shipped_work.rs |
| Checkpoint commits with trailers naming run and step, pushed to a run branch | fabro-sh/fabro | lib/components/fabro-petri/src/checkpoint.rs |
| Review rounds that rerun only the axes with open findings | doordash-oss/agentic-orchestrator | internal/agent/multi_axis_review.go |
| A trigger that caps the person's open review packets per project and holds back dispatch when the cap is reached | vinchenkov/culler | mc/substrate/delivery.sql |
| A proposer that drafts work from a VISION.md and a separate arbiter that promotes one proposal over a frozen pool | vinchenkov/culler | mc/verbs/directives/strategist.md |
| Current specs kept apart from change folders archived into them when done | fission-ai/openspec | README.md (README only) |
| Overlays that change an installed shared process without forking it, with an inventory of which layer supplies each part | github/spec-kit | README.md (README only) |
| A reproduction gate: the evidence tests must fail at the merge base and pass on the new tree | no-human-ai/no_human | README.md (README only) |
| Scope a run gave up recorded as typed debt rated by severity and passed downstream | agent-field/swe-af | README.md (README only) |
| Each rule written twice, as prose and as an enforced check, with a mutation test proving the check fires | nicolasmelo1/software-factory | README.md (README only) |
| A lock key templated on a run's inputs, shared across pipelines, with a policy that kills the older run for the same subject | livesport/homer | app/app/src/main/kotlin/homer/app/executors/DefaultLockManager.kt |
| Acceptance scenarios kept in the repository but fenced from every builder agent, run only through a verifier that returns a verdict | coleam00/ai-software-factory | README.md (README only) |
| A mid-run advisor that answers NO_CHANGE or one correction every N minutes or tool calls | openclaw/openclaw | extensions/advisor/index.ts; extensions/advisor/README.md |
| Refusing an agent's own 'done' when no test command ran after its last edit | open-gitagent/gitagent | crates/guards/src/stop.rs |
| Agent charters with routing rules kept in the repository and read by several clients (README only) | github/squad | README.md (README only) |
| Per-teammate, per-app write policy (read-only, read-write, wait for yes) feeding one 'Needs you' list (README only) | gmpetrov/brigade | README.md (README only) |
| An agent reply written before newer messages arrived is held and the agent decides again (README only) | yetone/cumora | README.md (README only) |
| A watcher that runs any command on a period and wakes the agent only when its output changes, with an expiry | earayu/Mingle | src/core/check.ts |
| Episodes kept verbatim and rolled up nightly by day, week, month and year into schema-checked cards (README only) | smixs/iva-agent | README.md (README only) |
| Facts with world-time validity kept apart from record time, each listing the episodes that asserted it | getzep/graphiti | graphiti_core/edges.py |
| Commits linked to the session whose recorded file touches they carry (path for an existing file, content for a new one), re-pointed by git patch-id after a rewrite, orphaned when ambiguous | tryatlas/atlas | crates/atlas-checkpoint/src/checkpoint.rs |
| Blame from a code line to the session that wrote it, proven by joining a git commit tool call to its output and certifying the commit id against Git | ctxrs/ctx | crates/ctx-repository-evidence/src/outcome.rs |
| A generated one-sentence abstract and an overview for every folder, read before the files (README only) | volcengine/openviking | README.md |
| Facts kept with valid time and record time, closed rather than deleted, and read as believed on one day as known at another | percolation-labs/percolate | specs/world-model-ingestion/graph.sql (aiq.edges_as_of); specs/ai-query-layer/schema.sql |
| In the native trusted executor, a reproduction test pinned by sha256 at assignment and checked unchanged before landing; the unattended path takes no digest | tencent/skillhone | src/core/execution.ts |
| A rule check declared as an HTML comment beside the prose rule it enforces | h-a-forster/ruleproof | docs/rules.md |
| A landed rule or skill followed by exposure: at +3, +10 and +30 sessions after its observed install, adopted, ignored or partial by whether its trigger fired with the artifact present, and no verdict on missing data | necmttn/ax | apps/axctl/src/ingest/derive-checkpoints.ts |
| Review comments that came after the work, read from the forge, and reverts or rewrites of a session's work by a later session | netresearch/retro-skill | skills/retro/scripts/collect-review-findings.py; skills/retro/scripts/scan-cross-session.py |
| A before-and-after test of each instruction file at its last commit, with significance tests, a minimum effect and a sample floor | linuxdynasty/debrief | scripts/lib/debrief_changepoints.py |
| Hook health that tells a guard that blocked and was obeyed from a hook that failed, timed out or trapped an agent in a retry loop | linuxdynasty/debrief | scripts/lib/debrief_hook_health.py |
| Each version of a shared rule file scanned for invisible characters and hidden instructions | kim-yejunn/team-ai | server/src/main/java/dev/teamai/rules/HiddenInstructionScanner.java |
| Graded autonomy modes (off, observe, suggest, draft, autonomous within limits) with a risk level on each loop definition | 3vilm33pl3/codifix | crates/codifix-loops/src/lib.rs |
| The conversation behind a change kept as git notes on the commit and re-anchored onto squash commits (README only) | evintunador/conversation-ledger | README.md |
| A background pass between sessions that merges duplicate notes, resolves contradictions and decays what stopped being true (README only) | NicolasPrimeau/artel | README.md |
| A metric check that runs the same command on the base commit in a temporary worktree and holds the result to a minimum gain or a maximum regression | enderfga/claw-orchestrator | src/verify/metric.ts |
| Fork a run at a chosen step under a new id, or rewind it from a chosen step under the same id, reusing recorded results | dbos-inc/dbos-transact-rust | crates/dbos/src/management.rs |
| Edits to skill libraries and agent folders proposed in parallel, merged into a git-backed ledger, kept only past a held-out gate, with the run priced before it starts | thinkflowlab/agentdescent | README only |
| A key pair per agent and a signed record of each execution that a third party can verify offline | agent-field/agentfield | README only |
| Only a step an independent auditor accepts becomes checkpointed progress; a rejected result stays as evidence | amap-ml/longhorizon-harness | README only |
| An admission policy that lets a session's pod scale only its own deployment, and only to zero, so idle sessions sleep with no operator. | tiny-systems/tiny | config/install/install.yaml |
| Classify pull requests into actionable triage buckets from repository-specific reviewer rules, check-output signals and change-size thresholds. | 0xJean/u3code | infra/hub/src/webhooks/github.ts |
| Read agent status reports from a git branch without checking the branch out. | 1001-ai/1001-code | apps/server/src/agentsBoard/agentsBoardFiles.ts |
| Layer shared instruction, note and skill files above per-agent folders in one git repository, seeding missing files without overwriting edits. | affil-ai/t3code | apps/server/src/firstmate/FirstmateHome.ts |
| Combine worker completion, waits, timers and orphan detection into one queued coordinator digest rather than accumulating wake prompts. | affil-ai/t3code | apps/server/src/firstmate/wakeDigest.ts |
| Use a signed notification only as a wakeup identifier, then load the authoritative work request from a separately validated artifact. | alb11747/t3code | fork/scripts/t3-resolver/claim-request.sh |
| Have a backend declare unsupported client surfaces so the interface can hide unavailable operations. | aorwall/t3code | apps/web/src/fork/features.ts |
| Record fork deltas with preservation rules and inspect a trial merge against that inventory. | aorwall/t3code | docs/fork/inventory.json |
| Issue a verification receipt only when the checkout is clean before and after and its HEAD is unchanged. | artembatutin/foredeck-t3code | apps/server/src/fd/factory/verify/FactoryVerifyRunner.ts |
| Run a bounded watcher command before waking an agent and send a turn only when stdout contains new information. | ashakirzianov/pult | plugins/pult/src/schedules/command.ts |
| Keep explicit external issue links and synchronization direction/state for bidirectional status and comment delivery. | blockcast/paperclip | packages/plugins/paperclip-plugin-linear/src/sync.ts |
| Record model-routing reasons and exclusions using explicit benchmark, price and quota inputs instead of hiding model choice in a prompt. | boomaboom0818/c6-code | apps/server/src/orchestration/routing/modelRouting.ts |
| With Factory enabled and its Commander model selected and started, bind outward actions to the exact approved revision and canonical payload digest; Factory is off by default. | breakthebeta/t3codefold | apps/server/src/factory/FactoryActions.ts |
| With Factory enabled and a nonempty checkCommand, check the proposed result merged into the current base when that base moved after review. | christinoleo/t3code | apps/server/src/factory/mergedCheck.ts |
| Keep instruction changes as predictions whose confirmation must come from an independent recorded session lineage. | collissimo/t3code | apps/server/src/sim/SimContracts.ts |
| Expose quota pace and account capacity to a delegating agent, while enforcing a separate per-account admission cap. | current/matter | apps/server/src/matter/delegation/matterDelegationPolicy.ts |
| With configured review/diagnosis controls: Run role-focused reviewer slots in parallel, then preserve model attribution when synthesizing their reports. | cxdywhb/t3code | apps/server/src/prReview/PrReviewService.ts |
| Map fork features to their tests and flag test or guard changes during an import. | e-kotov/t3code | scripts/fork-feature-guard.py |
| Attach seen/not-seen/untested evidence to individual claims with base/head identity and stable comment anchors. | failedindustry/failedharness | packages/contracts/src/reviewPacket.ts |
| Record each preserved fork capability with invariants, implementation paths, tests, conflict priority and a condition for retiring it. | incognitojam/styal | .github/fork-features.yml |
| Record which message creates a reply obligation and report silence against that exact exchange. | jacksondr5/j5code | apps/server/src/j5/a2a/SilenceDetector.ts |
| When the Factory is enabled, prompt workers for assignment-end evidence before proposing definition changes; reject application if the recorded definition has changed. | RobertScholey98/Satellite_T3 | apps/server/src/factory/roles/lead.ts |
| Keep insufficient-evidence outcomes separate from scored model evaluations before aggregating per-project guidance. | ScriptedAlchemy/t3code | apps/server/src/modelEvaluations/ModelEvaluations.ts |
| Identify users of a shared installation from loopback socket ownership before allowing enrollment or runtime updates. | Type-Delta/t3code | apps/server/src/gateway/gatewayHelper.ts |
| Resolve a worker’s repository by role within an allowed group and refuse unresolved or ambiguous targets. | YmSaki/t3codeJP | packages/shared/src/pmGuard.core.ts |

## a record of decisions

| Idea | Project | Path |
|---|---|---|
| An append-only event log chained by SHA-256 with Merkle checkpoints and an audit package that verifies itself | roboticforce/sugar | sugar/dashboard/spine.py; sugar/audit/export.py; sugar/audit/package.py |
| Assumptions as parts of a decision record, each pending, validated or invalidated with a note and a time | bradgroux/veritas-kanban | shared/src/types/decision.types.ts |
| A decision record derived from the event log beside what needs the person now (README only) | noahnorya/agent-workbench | README.md (README only) |
| A decision log per project gathered from plan reviews and answers (README only) | jdmunta/ai-agentmanager-core | README.md (README only) |
| Rebuild harness-loaded ruling copies from live decisions; expiry/retraction cleanup is best-effort and depends on successful writes/removals, with stale copies possible until retry. Delivery needs configured targets; memory delivery is opt-in and filtered rulings are refused unconditional static delivery. | fnodotdev/fno | crates/fno-agent/src/backlog/decision_reach.rs |
| A hash-chained audit log per community, written under an advisory lock | block/buzz | crates/buzz-audit/src/lib.rs |
| A review findings ledger: one row per finding keyed by file and title across rounds, a status only a person sets, caps on rounds, and a receipt naming what was not reviewed | sno-ai/sno-station | skills/J-peer-review-and-audit/peer-review/skill/SKILL.md in sno-ai/sno-station-skills |
| A project rulings file consulted through the documented .shared/ask.md instruction route; 13 of 23 command prompts reference it, so reading it before every ask or in every stage is unconfirmed | dynamous-community/archon-software-factory | .shared/ask.md |
| A separate audit model that sees only the lines the agent wrote, fenced with a random nonce, judging malice only | vibeci/vibeci | internal/review/review.go |
| An audit of a conflict resolution against the merge base: a dropped addition, a reverted deletion or a lost base line fails | leegyeongpil/conflict-ledger | README.md (README only) |
| A cross-harness permission judge with fixed exclusions and a 90-day decision log (needs an API model) | agentprojectcontext/apx | apps/core/src/engine/action-judge.ts; apps/core/src/engine/auto-judge.ts; apps/core/src/domain/auto-decisions.ts |
| Decision notes distilled from team sessions held out of recall until admitted, with recorded conflict rulings; file/topic/personal notes and conflicted challengers are outside this gate | motif-labs/motif | packages/server/src/memory/review.ts |
| A decision log sealed by a hash chain and an off-record HMAC key; the launch protections deny the key to Claude sessions only | craigcode/kranz | crates/engine/src/event_log.rs |
| A decision record's 'affects' field naming the paths it governs, served to agents and commented on pull requests (README only) | mbeacom/adrkit | README.md |
| Rules carried in a decision record (forbid or require a pattern or an import under a path) checked on the staged commit and in CI, failing closed with logged overrides | rvdbreemen/adr-kit | bin/adr-judge |
| A drift review of the decision log against the code in two tiers: a cheap deterministic pass daily and a model pass fortnightly | rvdbreemen/adr-kit | bin/adr-guardian |
| Chain audit events and protect append-only operations with database triggers plus a verifier. | awtprod/t3-code | apps/server/src/command-center/AuditLog.ts |

## a queue of decisions for a person

| Idea | Project | Path |
|---|---|---|
| Earned automatic approval for creating a card only, with a daily cap and fallback on undo; creates no agent run and is off in every shipped profile | kdlbs/kandev | apps/backend/internal/coordinator/automatic.go; docs/public/coordinator.md |
| A written policy for when a bot may answer for the person: away mode, one-time approvals, risk floors | orchestratorinc/agent-orchestrator | integrations/grok-bot/skills/ao-rules/SKILL.md |
| A decision's author as one of person, member, agent or delegate, the delegate with the rule it cited and whether it answered at a deadline; a changed decision raises a revision and is sent as an amendment | latand/delegatus | src/lib/prototypeReview/types.ts; src/lib/prototypeReview/decision.ts |
| A fixed list of the kinds of decision that reach the owner, with merge tiers that set who may merge (README only) | mitaku/andon | README.md (README only) |
| The board's columns, each with agent, model, effort and permission mode, committed in the repository as one file (README only) | kangentic/kangentic | README.md (README only) |
| Scheduling parallel tasks by predicted branch and file overlap (README only) | dualface/kander | README.md (README only) |
| Semantic compaction that summarises old closed tasks (README only) | gastownhall/beads | README.md (README only) |
| A question with a deadline and a use_default policy, the answer kept apart from the ask and written once | getty/karr | lib/App/karr/Foundation/Questions.pm |
| A review packet from several participants: first answers, critique rounds, recommendation, dissent, risks and a validation plan | bradgroux/veritas-kanban | server/src/services/decision-review-service.ts |
| A scheduler that refuses a task whose declared paths overlap a running task's | apostpap/yardmaster | packages/shared/src/overlap.ts; apps/server/src/engine/scheduler.ts |
| A typed graph of requirements, decisions, constraints and open questions with quoted sources and code paths, built from documents and given to the prompts that start work | apostpap/yardmaster | packages/shared/src/knowledge.ts; apps/server/src/knowledge/graph.ts |
| A risk policy by category and file glob enforced in the agent's tool code: a high-risk decision by an agent is refused, a close is judged on the files git saw change, and the committed file can only tighten until the person approves a loosening on the machine | teamtrailhq/teamtrail | packages/cli/src/mcp/trail/riskCheck.ts; packages/cli/src/mcp/trail/closeTicket.ts; packages/core/src/policy/stricterPolicy.ts |
| Earlier decisions matched by ticket, files, risk category and wording returned before an agent asks, with conflicts flagged when later work touches what a decision covers | teamtrailhq/teamtrail | packages/core/src/precedent/findPrecedents.ts; packages/core/src/precedent/precedentConflicts.ts |
| A per-task verifier: a base run, the acceptance commands re-run on the pinned snapshot in a clean sandboxed checkout, then a source-only re-run that reverts tests, fixtures and config by file role | beautifulrem/tower | crates/tower-supervisor/src/verify/bench.rs; crates/tower-core/src/roles.rs |
| Two guards for headless Claude Code: abort when the init event reports another permission mode; fail a run whose workspace writes were all denied, since Claude exits 0 | anantjain-xyz/symphony-rust | crates/symphony-agents/src/lib.rs |
| Questions to the person released at two set times a day, two per project, under a short brief; the last briefing's unanswered questions closed at the next | bill10/agent-007 | server/rounds.js; server/owner.js |
| An orchestrator answering workers' permission prompts through the harness's PermissionRequest hook, silence after 120 s falling through to the person | bill10/agent-007 | server/approvals.js; server/permission-hook.js |
| A learning decision required before a task may finish (README only) | voku/agent-loop | README.md (README only) |
| An acceptance command stored on a task and run by a sweep, exit 0 closing the task | bzdOS/hubd | hub/lib/sweep.mjs |
| A lead agent that answers an agent's question before the person, at most once per question and twice per card, saving both answers to memory | Yotech-AI/hersir | crates/gizai-core/src/questions.rs |
| A model router chosen by measured accuracy that hands a task to a person when no model is accurate enough (README only) | braynerssj26/caos-agent-harness | README.md (README only) |
| Let an answering host own the answer while only the originating host closes its question and applies it. Requires configured shared coordination; no shared-primary or real-mail trial was run. | fnodotdev/fno | crates/fno-agent/src/backlog/question_bus.rs |
| Queued writes to outside services folded into the agent's later reads, so a decision waits without stopping the agent (for services with a reducer) | cloudflare/cloudflare-os | packages/gatekeeper-kit/src/simulation-store.ts |
| A pending queue grouped by resource with bulk decisions, and auto-approval that applies in order and stops at the first item needing a person; a latch that turns auto-approval off once restricted data is seen | cloudflare/cloudflare-os | packages/workshop-backend/src/auto-approval.ts |
| One fixed text that frames messages from other agents as information, never instructions | get-concord-ai/concord-mcp | src/domain/pull-inbox.ts (PEER_MESSAGE_TRUST); src/install/instructions.ts |
| A late answer to a harness permission prompt carried into the resumed session as a one-shot approval of that exact call; waits that expire to a denial, never an approval | lemma-work/lemma-platform | desktop/agent-host/src/acp/pre_approval.rs |
| Decision answers that record whether a person clicked or the agent interpreted a free-text reply | GoogleCloudPlatform/scion | pkg/ent/schema/decision_answer.go |
| Decision authority a role earns from three agreements in a category and loses on two overrides in a row (on opt-in org roles) | codecast-sh/codecast | packages/convex/convex/sessionDecisions.ts (GRANT_RULE, decision_grants) |
| Decisions bound to file paths, with superseded_by, matched against a diff under review | codecast-sh/codecast | packages/convex/convex/decisions.ts |
| Rules scoped by file glob, injected when an agent edits a matching file or claims a task naming one, served only while their approval digest is valid | ng/yggdrasil | src/knowledge/injection.rs; src/cli/hook_cmd.rs; src/knowledge/document.rs |
| A decision's 'park' obligation discharged only when the backlog query agents use stops returning the superseded item | vggg/barony | cli/src/baron/decision.py |
| Each queued prompt in one shared harness session capped to its author's own permission mode at dispatch | victorminemu/open-collaborative-ai-workspace | apps/api/src/modules/work-session/service.ts (tryDispatch) |
| A taint mark carried from untrusted content into later prompts, proposals and approval policies | victorminemu/open-collaborative-ai-workspace | apps/api/src/modules/work-session/service.ts; packages/db/src/schema/app.ts |
| A 'frozen' decision state that only a person's resolved approval releases | agentscope-ai/agentteams | plugins/teamharness/contracts/attention.json; plugins/teamharness/mcp/lifecycle/taskflow.py |
| Acceptance written as commands in the task, frozen when a person releases the work and judged by exit codes alone | towNingtek/swarm | swarm/epiclib/criteria.py; swarm/epiclib/judge.py |
| A stated rule for when agents may raise a gate to a person (missing permission or an unresolvable blocker) | Ryder-Sun/Meldwork | README only |
| A front-desk agent that answers workers from the brief and wiki before a question reaches the person | Chengchcc/crewdesk | README only |
| Approval modes that pass reversible work and bring destructive, production, secret or ambiguous decisions to a person | uniquechao/PandaDOS | README only |
| Keep harness-specific task-edit launch flags separate from planning/review launches instead of assuming one approval mode fits every CLI. | mahi80/agentcollab | agentcollab/worker.py |
| Persist the acting person and command before steering a running agent or resolving a permission request. | yet-another-ai/deskfleet | apps/daemon/src/agent/conversation.ts |
| A question to the person with 'recommended' and 'multi' as typed fields, and an item list an agent keeps with a 'done means' line per item | stablyai/orca | src/shared/bots/bot-item-ask.ts; src/main/bots/bot-items-schema.ts |
| A permission prompt of a TUI the board did not write answered from a central feed through the harness's own hook, which waits a short time and falls back to the terminal (holds for Claude Code; Codex needs its app-server) | manaflow-ai/cmux | docs/feed.md; CLI/CMUXCLI+AgentHookDefinitions.swift |
| A pending-interaction record for a harness prompt: kind, payload, fingerprint, status asked, answered or expired, answered_by and delivered_via | madeinorbit/podium | apps/server/src/modules/interactions/service.ts |
| Deny prompts in unattended runs with a message telling the agent to rewrite the command | getpaseo/paseo | packages/server/src/server/agent/unattended-permission-policy.ts |
| Written limits on what a supervising agent may answer in a worker's terminal, and questions asked through one ask_human tool and answered later from a phone (README only) | daintreehq/daintree | README.md |
| A task's pipeline as a short YAML node graph of agents, checks, loops and gates with a harness per step, state as plain files in the repository (README only) | open-mercato/cezar | README.md |
| One board of every agent session on a machine, including sessions it did not start, with approvals from a floating bar (README only) | codealong/codealong | README.md |
| Weighted reviewer votes, quorum and a chosen resolution strategy on a task's result | pioneerdotai/pioneer | crates/protocol/src/task.rs |
| A memory write refused when it contradicts a stored rule or fact, turned into a question for the person (README and its memory doc only) | Whq02/MercuryCLI | docs/MNEME.md |
| A decision prompt the server refuses without answer buttons, a recommended answer that must be one of them, and a to-do refused when it gives the person nothing to act on | maddada/ghostex | server/src/session_needs_you/store.rs |
| A question kit inside agent-written HTML mockups (a recommended choice, choices tied to mockup variants), the first answer stored with the page and sent back to the agent | maddada/ghostex | server/src/visual_pages/kit.rs |
| A team's finish gated on the lowest score of independent read-only reviewers, with a round limit and a person's Accept as the only other exits (off unless set per task) | aicodeking/pandacode | src-tauri/src/architect/council.rs |
| A decision marker with required evidence, dissent and unverified fields, its active cards fed into every agent's standing brief and sent again when the brief changes (any local process can activate a card) | eddy961206/roundtable | internal/room/decisions.go; internal/room/prompt.go |
| A harness TUI's own permission menu read off the screen into an approval card answered by keys (English menu footers only) | getnoyau/noyau | server/pane-prompt.js; server/trust-prompt.js |
| Questions found in agents' replies by pattern, with a 'not a question' list a person builds | getnoyau/noyau | server/inbox.js; server/not-questions.js |
| An overrule of an agent's decision that tells dependent agents to undo work and routes that kind of decision to the person from then on, with Undo | nodelike/sikemux | crates/sikemux-board/src/server/board/goal.rs; crates/sikemux-core/src/server/chief.rs |
| A lead agent's grant whose unattended authority lapses unless a person acts, never renewed by queue advances, merges or wakes | OrlojHQ/meridian | migrations/0036_grant_unattended_lapse.sql; internal/app/coordination_approval.go |
| A decision or rule pinned to a file and commit, flagged for re-review when git shows a later commit touching that file (weak in its code: cached until reload, checked per viewer) | subhansh-dev/nemi | extension/src/views/brainView.ts; extension/src/git.ts |
| An agent allowed to answer other agents' pending questions for the owner within an expiry of at most 30 days, after a watch-only mode that only records what it would have answered | erfanzar/Xerxes-Agents | xerxes/src/hub/supervisor/autopilot.ts |
| Asks capped at 10 open per workspace, a 6-hour cooldown on a declined subject, hard-line kinds assigned by keyword, and approvals signed with a passkey on a single-use two-minute challenge bound to one ask and commit | saadnvd1/agent-os | lib/orchestrator/asks.ts; lib/security/presence.ts |
| Board actions (cancel, a change to another creator's acceptance criteria, self-review) asked in the session's own permission prompt, where the person already approves tool calls (enforced only in the CLI, not on its server) | GoDiao/dreamcoder | src/tools/KanbanUpdateTool/KanbanUpdateTool.ts |
| A per-phase route (plan, build, repair, review) whose digest is folded into the approval, so a changed route stales it; ACP agents run only after a conformance check of that exact binary | ap9000/toolroll | src/phase-routing.ts; src/acp-attest.ts |
| A mistake confirmed twice in a project, counted in code, turned into a parked task to add a check (hook line, lint rule or test) that fails on the past cases | mujacica/tade | packages/core/src/mistakes.ts |
| Construct a decision caller’s authority at the authenticated boundary rather than accepting it in request data. | goat-si/goat | apps/server/src/goatclaw/DecisionAuthority.ts |
| Integrate desktop execution through authenticated task APIs, local leases and a durable outbox before deciding whether two backends must be fused. | musterhq/muster-code | packages/agent-app/src/runtime/checkout/service.ts |
| Harness profiles as one data table: command, resume and session-id flags, ready marker, instructions file, permission-mode flags | gastownhall/gascity | internal/worker/builtin/profiles.go |
| A question type that says why a person is needed: routine, permission, irreversible, agreement, humanTask, humanFact, unsure | nrslib/takt | src/infra/goals/schema.ts |
| Bypass harness permission prompts only when the user set no policy of their own | the-open-engine/zeroshot | zeroshot/src/harnesses/adapters/core/claude/permissions.rs |
| File-scope overlap leases for admitting parallel tasks | runfusion/fusion | packages/engine/src/scheduler.ts; docs/architecture.md |
| A review-decisions file of Q/A per iteration that binds every later review round | doordash-oss/agentic-orchestrator | internal/agent/review_rounds.go |
| Agent questions answered automatically above a per-feature confidence threshold and recorded as auto-picked | doordash-oss/agentic-orchestrator | internal/session/askuser_autopick.go |
| A model screen of shell permission prompts that may only answer ALLOW or DEFER; opt-in and off by default, with fallback to the person | doordash-oss/agentic-orchestrator | internal/autoreview/autoreview.go |
| Production log errors deduped by fingerprint and filed as findings for a person, not tasks for an agent | diraigent/diraigent | apps/orchestra/src/log_monitor.rs |
| Incidents from monitoring webhooks prepared into tickets, or fixed under a delegation recorded on the approval | kabiro-org/kabiro | packages/db/src/schema/monitoring.ts; apps/kabiro/src/delivery/controller-approval.ts |
| A risk level from fixed rules on a branch's own diff that a model may raise but not lower, with the approval bound to the diff's sha256; diff rules stop at level 2 and full mode without ask_on_risk requires no person | kunci115/tasklane | crates/tasklane-orchestrator/src/steps/develop.rs; crates/tasklane-core/src/level.rs |
| A repository rules file that can only tighten the operator's rules and is itself a protected path | kunci115/tasklane | crates/tasklane-orchestrator/src/ctx.rs |
| Each run returns a few structured, unverified leads that the app (not the agent) commits into a Git notebook, and a scheduled curator task turns them into notes as pull requests a person merges; curator off by default and memory payoff not demonstrated in its own field report | flieber-inc/devcake | app/devcake/domain/claims.py; app/devcake/adapters/claims_writer.py |
| A decision the agent takes by default and parks with its reason for later review, so the work does not stop | orwa-mahmoud/nightshift | README.md (README only) |
| Human approvals bound to specific artifacts, with cross-model maker-checker review over Claude Code and Codex | rusharlabs/house-party-protocol | README.md (README only) |
| An always-allow grant bound to the revision of the scheduled job it was given for, lapsing when the job changes | openclaw/openclaw | src/gateway/operator-approval-standing-grants.worker.ts |
| A Driver agent answers its Worker's permission prompts one at a time, never widening the Worker's mode | chadbyte/clay | lib/project-worker-permission.js |
| Acceptance checks per task run by the server (command, http, file exists, file contains, file hash), kept as evidence and exported as receipts | alexsergivan/kwant | src/server/missions/checks.rs |
| An autonomy tier per agent and class of task that only a person raises, proposed from the agent's record | alexsergivan/kwant | src/server/missions/flight_school.rs |
| Agent messages through outboxes and inboxes in a local git repository that only the app commits (README only) | harnessmd/munder-difflin | README.md (README only) |
| A dollar cap for one task passed into the harness, which stops the run mid-task | komputer-ai/komputer-ai | komputer-agent/agent.py |
| A model reviewer of approvals that only proposes, with a host risk matrix that decides and always rejects critical risk | fei-craft/ds-bot | ds-bot/src/host/approval-review.js |
| Router decisions recorded per message with candidates, scores, choice and reason | agentes-chat/agentes-chat | packages/engine/src/router.ts |
| An applied or answered outcome per note, checked by a line diff, for marks sent to the agent that owns the page | kdpa-llc/peers | src/vault/annotations.ts; src/vault/bots.ts |
| Repeated approvals graduating into standing rules and then allowlist entries (README only) | andrewyng/openworker | README.md (README only) |
| Rules distilled from the person's Keep, Undo and ratings, each needing evidence from more than one session and consent (README only) | BranchWork-HQ/Chompyy | README.md (README only) |
| An arena: one task on 2 or 3 harnesses in separate worktrees, scored by diff stat and a check command for a person to pick (it scores only uncommitted changes) | sh2001sh/kooyu | packages/host/src/delegation/arena.ts |
| An outside-content guard: after a turn reads outside text, outbound actions ask even where rules allow them | eduwxyz/tucano | src/shared/actions.ts |
| A write scope declared on each task and enforced when its commit is integrated; a reviewer of another model family per role (README only) | mtarcure/claude-vibe-squad | README.md (README only) |
| Agents acting under the asking person's identity, with a confirmation card before writes (README only) | wxkingstar/CoreMan | README.md (README only) |
| One always-on personal agent that answers coding agents' questions on several machines and sends failed checks back, asking the person only for decisions (README only) | hermeshai/hermesh | README.md (README only) |
| Record shadow agreement with the person’s later normalized choice as evidence for a human autonomy decision. | huacnlee/noop | src/decisions.ts |
| Require onboarding approval for other self-generated work, preserving owner/approved/decision, configured read-only/auto-routine, idle and evolve/triage-inbound/daily-report/learn exceptions; graduation remains a human decision. | huacnlee/noop | src/autonomy.ts |
| A record of a decision an agent took: rationale, alternatives, constraints, expected outcome, risks, related commits | avids2/memorix | src/server.ts (memorix_store_reasoning) |
| A ':::question' block (single, multi and text kinds, a 'Recommended:' line, withdrawal of a stale question) and a versioned decisions export | backnotprop/plannotator | packages/core/question-block.ts; packages/core/inbox-decisions.ts |
| A reversible per-harness installer: an MCP entry through each CLI's own command and a versioned note in its instruction file, removed byte for byte | backnotprop/plannotator | packages/server/inbox-agents.ts; packages/server/inbox-agent-notes.ts |
| Per-host rules for waking the session that asked with the person's reply | backnotprop/plannotator | docs/agent-guides/inbox-foundation.md |
| A four-field record at the end of every agent turn (recommendation, default next action, decision needed, blockers) with the default accepted in one click and auto-advance stopped when the default names a risky action | geraldlol/hydra | src/decisions.ts |
| An answer refused after the ask wording/options/deadline changed, only when the client supplies the optional ask hash | morndo/morndo | packages/domain/src/escalation.ts; apps/hub/src/application/escalation-service.ts |
| Delivery of an answer typed into an agent's terminal tracked as queued, delivered or uncertain, an uncertain one reconciled before a second answer is accepted | morndo/morndo | apps/hub/src/application/escalation-service.ts |
| A decision brief linted before it reaches the person: 2 to 6 options, one recommended and named in the headline, a comparison table, a downside case and a due time | morndo/morndo | packages/domain/src/brief.ts; packages/protocol/schema/decision-brief.json |
| Measures of the person's consent: time from park to decision with a count of answers under 10 seconds, and false greens traced back from later defects | craigcode/kranz | crates/engine/src/escalation_metrics.rs |
| A decision that carries a prediction, an owner and a review date, later marked confirmed, revised, reversed or inconclusive (README only) | 0xnyk/council-of-high-intelligence | README.md |
| A TUI permission dialog answered from the queue: options read off the screen, only one-time Yes or No offered, long or hidden-character requests only rejectable, the screen re-read before the key press | subgentic/coral | coral-go/internal/server/routes/needs_you_permission.go; coral-go/internal/permreview/permreview.go |
| The decision that governs a file injected into the agent's context before it edits that file, matched by the decision's path globs | rvdbreemen/adr-kit | hooks/adr_hook_core.py |
| A published approval protocol with a consume step an outside adapter calls before it runs an approved call | withhumanai/withhuman | internal/httpapi/router.go |
| Grants from an approval limited by a use count, bound to one session and scoped by a ladder from exact call to tool tier; plan approval of a list of exact calls by fingerprint | airlock-dev/airlock | src/hitl/grants.ts; src/backend/airlock-adapter.ts |
| Decisions an agent took without asking kept as unconfirmed entries in the same log as the person's answers, with a filter, a count and a Confirm action | joshuaevan/weighin | src/core/store.ts; web/src/screens/Decision.tsx |
| Decisions captured at compaction and a brief of the decisions in force injected at the next session start | joshuaevan/weighin | src/cli/index.ts; src/core/extract.ts |
| A verification run authorised by the digest of its plan, and approval bound to a digest of the proposal's content | bstack-tools/all-agent-learning-loop | src/verification.ts |
| A cached path matcher asks before overlaps with another member’s linked work in Claude Code/Antigravity; the Codex path only warns | kim-yejunn/team-ai | .teamai/hooks/lib.py |
| Typed memory records (decision, convention, incident and others) with sources naming file, commit and excerpt, and versions that keep replaced text | 3vilm33pl3/codifix | crates/codifix-record/src/memory.rs; migrations/0001_init.sql |
| Decision context written into commit messages as git trailers and queried by people and agents (README only) | ian-stetsenko/lore-protocol | README.md |
| Decisions mined from agent sessions with evidence from the conversation or diff, each confirmed, adjusted, deferred or rejected by the person (README only) | pablozr/xemnas | README.md |
| Key step checkpoints and claims by handler version, so old runs finish on the old step code while new runs take the new, and a task of a version no worker runs waits without using an attempt | kludex/pgtask | crates/pgtask-postgres/migrations/0001_initial.sql (pgtask.claim, pgtask.checkpoints); docs/durable-execution.md |
| Generic SQL enqueue/signal operations callable in the application transaction, with grant-enforced roles for services; transactional answer/requeue itself already exists in Paperclip | kludex/pgtask | docs/sql-protocol.md; docs/storage-boundary.md |
| TLA+ models of the lease and wait protocols, with the transaction boundary modelled | kludex/pgtask | specs/TaskLifecycle.tla; specs/WaitProtocol.tla |
| An acceptance policy for work proposed unattended: executor allow-list, work scope, required checks, caps by open tasks or lifetime count with expiry | agno-agi/agno | libs/agno/agno/company/declarations.py |
| Optional, best-effort shell-aware command/tool/write rules applied to harness permission requests and logging each decider; rules, write confinement and ask policy are off by default | localtaskrepo/harnessmux | src/rules.rs; src/backend/acp.rs |
| The per-harness mapping of permission level, effort and model held in a data table a user file overrides key by key, so a harness's renamed option needs no build | localtaskrepo/harnessmux | agents.toml |
| A host-written plan for per-harness files with native/adapted/unsupported reports; permissions cover 3/17 descriptors and MCP 9/17, copied rather than translated, and some fields silently drop | unka-malloc/adapters-for-all-agents | src/mechanisms.rs; src/dialect.rs |
| Each run records the memory it read and wrote, scored and fed into the next decision | Masterplanner25/aindy-runtime | README only |
| A per-task rule that swaps a placeholder header for a cluster secret at the egress gateway, for allowed hosts only. | google/ax | pkg/apis/v1alpha1/gateway.proto; docs/manifests.md |
| Graders: declared yes/no, choice or scale questions with thresholds applied to every finished run of an agent, giving a pass rate against a minimum. | runkora/kora | backend/internal/agents/grading_worker.go; backend/internal/platform/declarative/v1alpha1/types.go |
| Pipeline stages that fan out over a matrix and template later prompts from earlier stages' results. | kelos-dev/kelos | api/v1alpha2/taskpipeline_types.go |
| A gated question whose typed act is performed by the answering person's own client with their credentials, so no server holds the rights; a copy needs a conditional write so it runs once. | tiny-systems/tiny | internal/actions/actions.go |
| Copy human-owned directives unchanged when automated memory patches update decisions and recurring risks. | 0xJean/u3code | infra/hub/src/memory/engine.ts |
| Use a cross-harness Markdown question format whose answers, dismissal and withdrawal share one queue. | 1001-ai/1001-code | packages/shared/src/questionCards.ts |
| Display each agent claim beside an independently computed condition from pinned evidence and show disagreement before asking for approval. | 13kparkin/t3code | apps/board/src/domain/readiness.ts |
| Bind a design approval to the exact artifact digests it covers and invalidate it when those artifacts change. | 9thlevelsoftware/legioncode | rust/crates/legion-persistence/src/sqlite/schema_workflow_board.rs |
| Delegate one frozen decision answer to one authenticated agent session with expiry, revocation and consumption recorded. | 9thlevelsoftware/legioncode | rust/crates/legion-persistence/src/workflow_board_repo/decision_delegation.rs |
| Keep explicit answer obligations between sessions and refuse settlement while a live requester is still owed a response. | ai-escape/t3code | apps/server/src/t4/T4Ledger.ts |
| Cap delegated child permission modes at the parent’s authority, including when an agent definition requests broader access. | aiif/t3code | apps/server/src/mcp/delegatedTaskModes.ts |
| Store each question-and-reply turn once in Markdown, with a small separate waiting/snooze state file. | ashakirzianov/pult | plugins/pult/src/asks/state.ts |
| Leave an agent-requested task’s execution mode unset until a person chooses it at approval. | audelgado/t3code.per | plugins/command-center/server/dispatcher.ts |
| Read declared checks from harness command events and reject commands that mask exit codes. | Axl47/annex | apps/server/src/annex/geas/geasLogic.ts |
| Exclude decision and outcome records from stale-active-note advice while retaining them as historical evidence. | barrycarrjr/paperclip | server/src/services/memory-folder-validator.ts |
| Require a new retry rationale, bounded attempts and recorded dependency evidence before dispatching the next graph step. | boomaboom0818/c6-code | packages/shared/src/orchestrationTaskPlan.ts |
| With Factory enabled and its Commander model selected and started, restore open decisions and child blockers through a turn-preamble seam after compaction; Factory is off by default. | breakthebeta/t3codefold | apps/server/src/factory/FactorySeams.ts |
| Make task-tree admission limits tighten across contract revisions and revoke old execution grants when the contract changes. | charliefq/random-base3router | packages/contracts/src/taskContract.ts |
| Bind external-supervisor ownership to a monotonic fence, canonical-request hash and expected task revision. | charliefq/random-base3router | apps/server/src/controller/ControllerBridge.ts |
| With Factory explicitly enabled, key a durable build-review-repair-merge workflow by task generation so retries reuse completed steps. | christinoleo/t3code | apps/server/src/factory/factoryRun.ts |
| With an external chat adapter configured, refuse approved bot sends when adapter data shows a person wrote after the approval request, and separately reject changed draft versions. | cosmtrek/t3code | apps/server/src/fork/bot/connectors/chat/connector.ts |
| Compare each task’s complete git delta with declared write, read and deny scopes. | cristian0101/nebula | apps/server/src/orchestration/taskOwnership.ts |
| When automatic integration is enabled, integrate task commits in dependency order in a separate worktree before running combined gates. | cristian0101/nebula | apps/server/src/orchestration/Layers/IntegrationReactor.ts |
| Publish immutable skill releases from retained tests of the exact version, then require target-company approval for adoption or rollback without exposing private test output. | dave8284/paperclip | server/src/services/agentos-capabilities.ts |
| Deduplicate open decision items by subject and normalized title, returning possible matches when intent is ambiguous. | drKreshel/t3code | apps/server/src/fork/pending/pendingLogic.ts |
| Store decision urgency, dependencies, recommendation and answer destination separately, then let a person send several draft replies together. | esveo/t3code | packages/contracts/src/threadDecisions.ts |
| Rank open reviews by freshness and whose action is pending, combining packet verdict and each comment’s delivery/answer state. | failedindustry/failedharness | packages/shared/src/reviewQueue.ts |
| Send review comments together to the owning agent while tracking a distinct answer and resolution for each comment. | failedindustry/failedharness | apps/server/src/review/ReviewCommentService.ts |
| Send a running task thread only context changes since its last observed turn, reconciling compaction and rollback. | filipgutica/t3code | apps/server/src/workbench/TicketContextService.ts |
| Apply private-task authorization before run-list pagination and aggregation so unauthorized records do not leave metadata stubs. | hrygo/delegra | server/src/services/employee-expert-acl.ts |
| Bound thread-to-thread dispatch with durable idempotency, cycle checks and a causal hop limit so retries and handoffs cannot grow indefinitely. | imetn/t4code | apps/server/src/t4/threadTasks/ThreadTaskService.ts |
| Ship default-instruction changes as chained before/after records and let each install retain local edits or accept the change. | imlukef/cue | packages/tasks-contracts/src/v1/instructionUpdates.ts |
| Renew sessions when access narrows or existing permissions require it, while allowing added scopes to propagate through live access updates. | jacksondr5/j5code | apps/server/src/j5/sharing/Access.ts |
| Bind a parent agent’s acceptance to one revision of a child task. | jayleaton/ada | packages/contracts/src/threadTask.ts |
| A chained registry of changes to shipped agent instructions and workflow defaults, each with before, after, reason and apply steps, where each install records pending, applied or kept, and a test fails on an unrecorded default change. | krl-gr/upcomputer | packages/tasks-contracts/src/v1/instructionUpdates.ts |
| Background agent runs that read untrusted pages or repositories are refused the tools that write long-term memory, so only the agent's own chat with its person decides what is remembered. | krl-gr/upcomputer | packages/tasks-server/src/bots/BotMcpTools.ts |
| Bind approval to the exact proposed agent design and restrict delegated grants to the creator’s existing scope. | rohit3a/t3code | apps/server/src/mcp/toolkits/bots/factory.ts |
| Choose a Claude or Codex model and effort from explicit difficulty and stakes, with ordered fallback choices. | simonli357/t3code | apps/server/src/allocation/modelDecision.ts |
| Decide whether recurring work needs human approval from the origin of the initiating turn, so delegated requests cannot inherit self-directed authority. | sollaholla/sollacode | apps/server/src/mcp/toolkits/agentWorkspace/handlers.ts |
| Keep an editable instruction file while generating a bounded harness-loaded copy and asking the agent to compact oversized content. | sollaholla/sollacode | apps/server/src/vm/VmAgentRules.ts |
| Let a monitoring agent answer a periodic check-in with one fixed word when nothing needs the person, and hide that turn from the transcript so empty check-ins leave no noise. | emanuele-web04/synara | packages/shared/src/coordinatorCheckin.ts |
| A time-limited grant over a task and its sub-tasks, capped by a count, under which an agent's plain non-destructive confirmation requests are accepted automatically, each acceptance recording the grant, its grantor and its expiry. | tickernelz/wardmote | server/src/services/autonomy-windows.ts |
| A reviewer run must end in one of four structured decisions on the issue (approve, request changes, needs follow-up, blocked), each with a required comment. | undertone0809/rudder | packages/shared/src/validators/issue.ts |

## navigating documents

| Idea | Project | Path |
|---|---|---|
| Repository documents and code files named in notes as nodes of one link graph with tickets and notes | sherwinvishesh/clara | library/brain/vault.ts |
| Each result records the revision of every guidance document it used (README only) | flowfield-sh/flowfield-core | README.md (README only) |
| Review of Markdown by suggestion marks only, applied by the owner | GoogleCloudPlatform/scion | docs-site/src/content/docs/hosted/user/artifacts.md |
| Capture the first machine-scoped history-upload page, including session snapshots, events and commands, in one read transaction. | yet-another-ai/deskfleet | crates/store/src/agent/sync.rs |
| A link graph over Markdown documents | runmaestro/maestro | src/renderer/components/DocumentGraph/graphDataBuilder.ts |
| An agent's proposed edits to a document shown as red and green changes in the rendered document, accepted or rejected one by one (README only) | nimbalyst/nimbalyst | README.md |
| An agent's prose edits marked in place in the document, with one phrase revertible (README only) | gregce/tortie | README.md |
| Lines in a document that carry evidence (a command, file or URL) re-run on click (README only) | AlinScreciu/inklode | README.md |
| A manifest of approved secrets and actions in each compiled workflow, compared on update; the safe-update check is a compile warning that --approve clears at once | github/gh-aw | docs/src/content/docs/specs/safe-update-specification.md |
| A document that names the function it governs (path#symbol), with drift computed per commit from the git hunks that meet the function's range | shuxueshuxue/spexcode | packages/spec-core/src/anchors.ts |
| A Spec-OK trailer or an ack commit with a reason as the record that a document still holds after a code change | shuxueshuxue/spexcode | spec-cli/src/cli.ts |
| A list of code paths per document, which flags it stale when git has commits on them after its update, with a one-hop fan-out to its dependents | changkun/wallfacer | internal/spec/staleness.go; internal/spec/propagation.go |
| A published file format for typed memories as Markdown with YAML front matter, valid time beside recorded time (README only) | modeled-information-format/mnemonic | README.md |
| Reviewers of a specification given only the document and its sources, never the conversation that wrote it (README only) | google/elephant-goldfish-model | README.md |
| A direct Markdown rewrite refused unless every thread is re-anchored or orphaned; the Hold path does not use that re-anchoring list | codesoda/discuss-cli | src/server/source.rs |
| Links from document passages to code symbols, commits and pull requests made from identifiers written in the prose, a shared short name settled by a fixed nearness ranking and ties counted as unlinked | maycuatroi1/evo-agents | evo_agents/kg/pipeline/link.py |
| A caller-owned acceptance contract that hashes tests/configs only when command/metric checks or protected paths activate protection; changes refute a run, with inline and ignored tests among the documented gaps and protectTests able to disable it | enderfga/claw-orchestrator | src/verify/protected-tests.ts; src/verify/contract.ts |
| Describe stages in a collection README so ordinary Markdown records can form a board. | 19wburnett/t4 | apps/server/src/companyBrain/brainFile.ts |
| Give each document-comment dispatch stable command/message ids and show its run state and agent reply in the same comment thread. | ashutoshpw/t2code | apps/server/src/spaces/CommentDispatchService.ts |
| Synchronize newer edits from configured Markdown folders into canonical database memory, then export a consistent view. | barrycarrjr/paperclip | server/src/services/memory-folder-sync.ts |
| Treat each unattended automation toggle as a documented promise with explicit holds, recovery and human escalation. | brentkelly/t3o | docs/t3o/automation.md |
| Group completed assignments by team shape and retain fit verdict counts beside resource statistics. | RobertScholey98/Satellite_T3 | apps/web/src/components/factory/FactoryPageStats.ts |

## a good chat and thread interface and a good view of the diff

| Idea | Project | Path |
|---|---|---|
| A proposed prompt or skill change stored with before, after, diff, base ref and the target's content hash, refused as stale when the hash moved, its pull request failed if another file changed (apply the stored text; this project recomputes it) | anantjain-xyz/symphony-rust | src-tauri/src/retro.rs; crates/symphony-storage/src/migrations/0007_retro_review.sql |
| Several agents racing on one ticket with their diffs and checks compared side by side (README only) | cordane/cordane | README.md (README only) |
| A per-file 'reviewed' tick on a changeset that resets when a later turn changes the file | ahpio/ahpd | packages/sdk/test/changes-review.test.ts |
| A prompt format for chats with several speakers: roster, platform-written author attributes, neutralised reserved tags and a fixed identity rule | victorminemu/open-collaborative-ai-workspace | apps/api/src/modules/ai-chat/build-model-messages.ts |
| A hash chain over every event of an agent session's transcript, with sealing of one event by an administrator of another account that keeps its number, kind and time | skillcdn/console | apps/console/src/transcript-chain.ts; apps/console/src/http/agent-transcript-rest.ts |
| A live chat view of a running TUI session built by tailing its own transcript, with prompts typed back into the terminal | manaflow-ai/cmux | agent-chat/README.md |
| A curated chat where the agent's only voice is short messages and numbered asks (question, decision, todo) with who settled each | madeinorbit/podium | apps/cli/src/concertmaster-cli.ts |
| Per-hunk reject of an agent's change written back to disk in a recoverable transaction, with undo and redo | 777genius/agent-teams-ai | src/main/services/team/ReviewApplierService.ts |
| A large diff read step by step with the agent's reason for each step, the changes its own account never mentions shown first (README only) | clawnify/ateam | README.md |
| Review agents' line comments carrying suggested replacements that the person applies, resolves or dismisses, each outcome logged | tznc/treq | src-tauri/src/core/agent_review.rs; src-tauri/src/core/review_history.rs |
| Uncommitted changes in one shared checkout attributed to the concurrent chat that made them, unclear claims left to the person, chosen hunks committed through a private index | JonathanRiche/verde | packages/desktop/src/daemon/git_changes.zig |
| An iframe bridge that embeds a pipeline editor and run viewer in a host page | the-open-engine/zeroshot | ui/src/workspace-bridge.ts |
| Every acceptance criterion names its proof (test, command, flow or manual), and a judge maps each behaviour change in the diff to a criterion | volekerb/hivemill | README.md (README only) |
| A deterministic scan of each agent diff for weakened checks (rules C1 to C7) feeding a verdict per run | dodaios/dodaios | dodaios/orchestrator/verification/cheat_scan.py |
| A diff for each field of a typed record under one change-request envelope over every kind of agent write, with per-reviewer verdicts and a conflict status for stale targets | busabase/busabase | packages/busabase-core/src/logic/cr-lifecycle.ts; packages/busabase-core/src/domains/dashboard/components/operation-diff.tsx |
| Member comment threads anchored to events of a shared session's transcript, answered by one agent round that addresses all open threads | org2ai/org2 | src/features/Org2Cloud/addressComments.ts |
| A persistent element anchor for threads on HTML mockups and running sites, with fallbacks and a detached state that reattaches | codesoda/discuss-cli | assets/discuss-inspect.js |
| A recommendation ledger carrying the target file's SHA and a baseline metric, checked on the next report as verified, ineffective or not done | linuxdynasty/debrief | scripts/lib/debrief_diff.py |
| Fact validity windows enforced in retrieval; the extraction path that closes windows and writes supersedes relations is off until configured | orderye/memory-hub | crates/mem-core/src/chat_cognitive_service.rs |
| Tell a shared-thread agent which teammate wrote each message. | 19wburnett/t4 | apps/server/src/orchestration-v2/messageAuthor.ts |
| Keep an agent’s editable instructions and per-channel transcripts in a git-synced folder so identity can move between environments without one permanent session. | ashakirzianov/pult | apps/pult/src/stars/sync.ts |
| Attribute shared-thread commands from the authenticated server session rather than a client-supplied name. | astraly-labs/campfire | apps/server/src/ws.ts |
| Count user-role job messages without a sender-thread ID as an intervention proxy; combine failures and duration above twice an agent’s median to select jobs for review. | ekenozlu/t3code-local | apps/web/src/components/operations/operationsDashboard.logic.ts |
| Record which instructions and skills entered each turn so a later review can propose bounded changes from concrete context evidence. | koreygambill/weavewing | apps/server/src/threadInsights/InstructionFootprints.ts |
| Separate team contributions, critique and lead synthesis, while showing missing required seats. | Tevin2119/t3code | apps/server/src/delivery/NativeTeamChat.ts |

## direct support for several harnesses

| Idea | Project | Path |
|---|---|---|
| Choosing among several logins of one harness by measured quota headroom and soonest reset, never preferring a stale reading | latand/delegatus | src/lib/accounts/headlessSelection.ts; src/lib/accounts/migration/quotaPolicy.ts |
| An MCP server that starts with a short tool list and loads tool groups on demand | kenn-io/kata | internal/mcp/sections.go |
| A catalogue of where each of about fifteen harnesses keeps its hooks, with one contract injected at session start | kenn-io/kata | cmd/kata/agent_hooks_targets.go |
| A handoff block between steps found by a linear scan, capped per field and in total, with one reminder, passed on between markers that carry a fresh nonce | alamops/agetor | src/shared/pipeline.ts; src/shared/handoff-locator.ts |
| Failover to the next account of the same harness during a run, with the conversation copied over and retries at the reset | alamops/agetor | src/bun/harness-session-transfer.ts; docs/architecture/harness-stacks.md |
| An adapter from a board to T3 Code threads through the t3 CLI and its WebSocket, with recovery of half-started runs by a title marker | apostpap/yardmaster | apps/server/src/t3/CliT3Client.ts; apps/server/src/t3/T3Ws.ts; docs/t3-cli-notes.md |
| A harness confined to the orchestrator's own MCP tools by removing its built-in tools, with fail-closed denial where they cannot be removed | beautifulrem/tower | extensions/tower-goal/engines.ts |
| A live read-only view of runs from twelve harnesses' session files, tied to the ticket each prompt names (README only) | alpcanaydin/kuzgun | README.md (README only) |
| A capability record per harness (transport, whether an idle session can be reached, operations, minimum version) that tells a sender whether its message will be seen | get-concord-ai/concord-mcp | src/domain/harness-config.ts; src/domain/delivery.ts |
| Denying the agent's question to the user once so queued peer messages reach it before it waits on the person | get-concord-ai/concord-mcp | src/domain/pull-inbox.ts |
| Delivery, reading and reply of a message recorded as separate facts | chesterra/cccc | README only |
| Model-provider keys held in a bundled gateway with one consumer per agent | agentscope-ai/agentteams | agentteams-controller/internal/service/provisioner.go; agentteams-controller/internal/service/worker_env.go |
| For each policy and each harness, a declaration of whether it is enforced by instruction, hook or setting, with its known limits | JakeSelby/model-citizen | adapters/codex/capabilities.json; adapters/claude-code/capabilities.json |
| T3 Code used as the chat and execution layer of a separate control plane through T3's own ACP provider registration, thread CLI, delegate_task and scoped force stop, with no fork | Simon-He95/foreman | tools/foreman-acp-agent.mjs; src/adapters/t3.mjs; scripts/setup-t3-foreman.mjs |
| One conversation per agent account that spans tasks and that the agent can reset, fed numbered and acknowledged signals | skillcdn/console | packages/console/src/runner/runner.ts; docs/specs/runner.md |
| A message addressed to a role that one available agent claims, across machines | cotal-ai/cotal | README only |
| Each CLI's native session kept on one task, so switching harness back resumes the first conversation | lsjwzh/MultiCC | README only |
| Commit trailers naming the agent-to-agent ask threads a commit closed | prassanna-ravishankar/repowire | README only |
| Own only named fields in a file a harness owns, and remove a field you added only if nobody changed it since | farion1231/cc-switch | src-tauri/src/live/floor.rs |
| A table of where each harness keeps its global instructions, MCP servers, skills and CLI install | farion1231/cc-switch | src-tauri/src/prompt_files.rs; src-tauri/src/mcp; src-tauri/src/commands/tool_discovery.rs |
| Agent mail as RFC 5322 cards with a work id, a type, a state lifecycle (accepted, running, requires-action, completed, failed, cancelled, refused), To as action and Cc as informed | sno-ai/sno-station | apps/reach/spec/headers.md |
| Re-sending the lead its protocol and a board snapshot after a context compaction, once it is idle | 777genius/agent-teams-ai | src/main/services/team/provisioning/TeamProvisioningIdlePromptInjection.ts |
| One OpenAI Responses-compatible API in front of many harnesses, each session run as its own operating-system user (README only) | harnessrouter/harnessrouter | README.md |
| A pinned registry of how each ACP harness is launched, with dated notes on each adapter's behaviour | spacering-net/codeg | src-tauri/src/acp/registry.rs |
| Pressing Enter again while a sent prompt still sits in a TUI's composer, for every programmatic write | Ark0N/Codeman | src/session-submit-verifier.ts |
| Resuming an interactive Claude Code session after a usage limit, from the observed shapes of its limit message and reset time | Ark0N/Codeman | src/usage-limit-patterns.ts |
| A status protocol any program speaks through a terminal escape sequence (working, done, blocked, error) instead of screen reading per harness (README only) | herdrdev/herdr-core | README.md |
| An idempotent start-work endpoint an outside orchestrator calls to hand a card to a visible agent session instead of launching a worker itself | maddada/ghostex | server/src/board_start_work.rs |
| A worker's model picked by a cost and success policy, escalated past failed models and retried on another harness, when the lead dispatches a replacement | aicodeking/pandacode | src-tauri/src/panda_router/policy.rs; src-tauri/src/architect/routing.rs |
| A harness declared as one registry entry: binaries, login check, install and update, launch templates for model, prompt, resume and full access | getnoyau/noyau | server/engine-registry.js |
| One git profile rendered into a separate Claude Code and Codex config home per named agent, with a freshness stamp | the-cloud-clockwork/agentihooks | scripts/profiles/render.py |
| Dispatch refused for a harness image without a recorded probe receipt (healthy run, auth failure, empty output, plan mode, resume) keyed to the CLI version and the app's build | flieber-inc/devcake | app/devcake/staffing.py; scripts/harness_probe/matrix.py |
| A hand-off record for agent-to-agent work with modes work, consult and notify and reply kinds | milind-soni/openmausbot | docs/runtime-contract.md |
| Other vendors' instruction files merged into the prompt of a harness that does not read them | chadbyte/clay | lib/yoke/instructions.js |
| Byte budgets for carrying instructions and memory between Claude Code and Codex instruction files | 5dive-ai/5dive | src/cmd_agent_switch.sh |
| Per-recipient deliveries in a shared thread, claimed in batches into one run with a frozen record of the run's context | murray17/rovai-ai | docs/architecture/public-a2a-message-delivery.md; crates/rovai-core/src/message_delivery.rs |
| A coordination ledger of delegated calls between agents (works, calls, inbox, waits, ready) with triggers for fixed routing and single settlement | fei-craft/ds-bot | ds-bot/src/host/coordination-db.js |
| Team threads: agents on different models carry one task under a deterministic coordinator, as peers or as planner and builder | dodaios/dodaios | dodaios/agent_chat/team/engine.py; dodaios/agent_chat/team/plan_mode.py |
| Harness approvals and questions carried as typed room events in an open chat protocol, so any client can answer them | zooid-ai/zooid | packages/transport-matrix/src/transport.ts |
| A shell check script that gates a scheduled agent run, so a quiet check costs no model call | sh2001sh/kooyu | packages/host/src/automations/check-script.ts; packages/host/src/automations/service.ts |
| One permission policy across harnesses: Claude Code's canUseTool, ACP CLIs started in their ask mode, a Codex sandbox computed per turn | agentprojectcontext/apx | apps/core/src/harness/claude.ts; apps/core/src/harness/acp/agents.ts; apps/core/src/harness/codex.ts |
| Flags that strip harness CLIs to model runners behind one MCP gateway, at the cost of their own file and shell tools | eduwxyz/tucano | src/core/engines/claude.ts; src/core/engines/codex.ts |
| A harness-neutral lifecycle event vocabulary and capture contract for outside producers | akitaonrails/ai-memory | docs/external-lifecycle.md |
| A per-file record of which session and which actor in it read or changed a file, fed by several harnesses' hooks, each link graded exact, correlated, session-only or unknown | org2ai/org2 | src-tauri/crates/orgtrack-protocol/src/lib.rs; src-tauri/crates/orgtrack-core/src/hook_adapter/mod.rs |
| A parity table per harness and feature recording supported, raw signal unavailable or extractor not implemented, with the writer file as evidence | necmttn/ax | apps/axctl/src/ingest/provider-parity.ts |
| A harness-neutral, versioned session history file (JSONL in ACP's vocabulary, body digest, redaction count, strict reader, shared test vectors), with a recorder for any ACP agent | boriken-dev/coqui-acp | docs/session-history.md; crates/coqui-acp-history/src/record.rs; vectors/session_history |
| An agent skill that moves each harness's pinned SDK and CLI versions to the newest behind a minimum release age | vercel/ai | skills/update-harness-dependencies/SKILL.md |
| A published list of supported versions for each harness, checked before a call, with the repair named | sublang-ai/cligent | README only |
| Read harness session and turn ids from the headers of model requests and hash them into one trace id per turn. | langfuse/langfuse | ai-gateway/src/telemetry/context.rs |
| A server for a vendor agent API (OpenAI Agents) in front of several harnesses, with every difference from the vendor and per harness written down, as a contract between a board and whatever runs its agents. | MiniMax-AI/OpenAgentCore | contracts/agents-api/index.md |
| A table of the session signals coding tools send in headers and bodies, used to group provider calls into sessions. | ENTERPILOT/GoModel | internal/session/session.go |
| Store named-bot instructions in AGENTS.md with a CLAUDE.md import so both harnesses can read the same files. | averwastaken/t3code | apps/web/src/components/peeps/bots/botFiles.ts |
| Persist external job identity and ownership so a restarted adapter can reattach or clean up the same run rather than create duplicates. | blockcast/paperclip | vendor/paperclip-adapter-claude-k8s/src/server/execute.ts |
| Connect a board’s stage executors to one existing thread runtime through a narrow gateway, keeping board orchestration out of provider internals. | brentkelly/t3o | apps/server/src/board/ThreadGatewayV2.ts |
| Withhold a rule only in the model, harness and domain where its latest standing outcome misfired. | collissimo/t3code | apps/server/src/sim/SimInstructions.ts |
| For a configured bot, rebuild a bounded notebook and queued-event packet at wake so provider session rotation preserves working state. | cosmtrek/t3code | apps/server/src/fork/bot/packet.ts |
| With configured review/diagnosis controls: Require read-only capability and remove extra tool surfaces before an unattended diagnosis run. | cxdywhb/t3code | apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts |
| Represent model roles as explicit pool or panel manifests resolved against currently advertised provider targets. | ScriptedAlchemy/t3code | packages/pstack/content/roles.json |
| Plugins taken as Codex Plugin packages snapshotted at an immutable commit and read only for their skills and MCP definitions, so no plugin code runs inside the server. | undertone0809/rudder | server/src/services/rudder-plugins.ts |

## a desktop app

| Idea | Project | Path |
|---|---|---|

## settings

| Idea | Project | Path |
|---|---|---|
| Each harness's own user config converged across hosts, with an owned-paths sidecar so the user's own keys survive | christianreiss/codex-orchestrator | wrappers/cxx/internal/persona/claude/lifecycle/settings_merge.go |
| A journal of the prior and applied value of every file and settings key an installer writes into a harness's config, with a drift report and an uninstall that restores them | JakeSelby/model-citizen | bin/harness; claude/OWNERSHIP.json |
| Writes into harness config that refuse a file that does not parse, back up on first write, compare a hash before rename, and roll a multi-file intent forward after a crash | farion1231/cc-switch | src-tauri/src/live/engine.rs; src-tauri/src/mode/operation.rs |
| A table of harness, model and reasoning per kind of task that the lead reads before every launch and rewrites when a route went badly | daoleno/mewla | daemon/brain/routing.go; daemon/brain/templates/policies/engine.md |
| Prompt facets looked up in the workflow's package, then the project, then the user folder, then built-ins | nrslib/takt | src/infra/config/loaders/workflowLookupDirectories.ts; src/infra/config/loaders/workflowPackageScope.ts |
| Three provider-neutral permission modes (readonly, edit, full) mapped to each harness's own flags | nrslib/takt | docs/configuration.md |
| A model stylesheet that sets model and effort per step by selector, frozen at admission | fabro-sh/fabro | docs/public/workflows/stylesheets.mdx |
| An MCP approval pinned to a configuration revision by a database constraint, with a tool refused when its definition changes | diraigent/diraigent | apps/api/migrations/048_mcp_servers.sql; apps/orchestra/src/mcp/broker.rs |
| On each merged pull request, its review threads read and a change to a separate rules repository proposed as a pull request; default configuration lacks the required account and the prompt expects two fields the workflow does not pass | smithy-ai/smithy-ai | orchestrator/backend/src/main/resources/workflows/architect-learn.yml |
| Separate a reusable pipeline from the project-specific overlay that chooses agents, prompts and settings. Execution and checkpoint enforcement are delegated to external AFM and were not run; helper profiles are not persistent cross-project employees. | qarium/goga | goga/pipeline/resolve_workflow.py |
| Directive fences that let a script or an agent apply the same idempotent install steps | nanocoai/nanoclaw | docs/skill-directives.md |
| A per-project settings overlay that may only turn off keys that grant access or send data | tryatlas/atlas | src-tauri/src/state/project_config.rs |
| Edits to a harness's own settings that record exactly what was added, never touch the person's entries and can be restored | microsoft/tokeneconomizer | tokeneconomizer/plugin/denylist.py |
| One per-agent allow/deny capability list translated at launch into each harness's own permission settings and flags, failing closed per mode | subgentic/coral | coral-go/internal/agent/permissions.go |
| A permission profile format composed by extends, with hard argument limits over value sets and allow/ask/deny globs over a command string | airlock-dev/airlock | src/config/schema.ts; src/middleware/core/arg-policy.ts; src/middleware/core/command-policy.ts |
| Agent, Trigger and Grader resource shapes (identity mode, connectors with qualifiers, budget, guardrails; match, coalesce, routing, overflow) as a model for named agents and shared pipelines in a settings file. | runkora/kora | backend/internal/platform/declarative/v1alpha1/types.go |
| Several agent configurations listed on one task and merged by a fixed rule (instructions joined, skills appended, MCP servers by name, later wins), so a shared base and a role layer combine. | kelos-dev/kelos | internal/controller/agentconfig_merge.go |
| Hash prompt overrides into reviewed execution settings so changed instructions require review again. | artembatutin/foredeck-t3code | apps/server/src/fd/factory/reviewedExecution.ts |
| Retire old sandboxes with the old credential when endpoint or vendor configuration changes. | ArturLauche/t3code | apps/server/src/cloud/runtime/CloudSandboxRetirement.ts |

## agents used by role, and named agents with their own instructions and permissions across projects

| Idea | Project | Path |
|---|---|---|
| Lenses: a named instruction kept with the project that groups a diff into titled hunks with a reason (README only) | ouijit/ouijit | README.md (README only) |
| A client property on memory notes that keeps another client's notes out of a task agent's run (not the lead's) | Yotech-AI/hersir | crates/gizai-core/src/memory.rs |
| Named-agent frontmatter with runner, workspace, triggers, risk tier, capability profile and execution policy (budget breach behaviour) | maister-dev/maister | docs/flow-dsl.md; platform-agent Markdown files under maister-agents/ in its packages |
| A seat: a stable role and address whose conversation can be replaced, with team snapshot and restore | mvschwarz/openrig | README only |
| One capability rule file read by a hook and an in-process interceptor, each verb labelled enforced or only instructed | vggg/barony | cli/src/baron/rules.py; cli/src/baron/data/capability-rules.v1.yaml; cli/src/baron/guard.py |
| Named assistants as small persona files (backend, model, prompt, tool grant, knowledge) snapshotted per conversation, and an operator assistant sent reports from sessions waiting for input | k-k1/agent-fleet | workspace/agent/internal/assistants/assistants.go |
| Named agents of several harnesses composed into teams in one file and served as one ACP endpoint | phil65/agentpool | README only |
| Policies as Python or CEL functions returning ALLOW, DENY or ASK at request, tool-call, tool-result and response phases, stacked server, agent and session, failing closed | omnigent-ai/omnigent | docs/POLICIES.md; omnigent/policies/schema.py |
| A documented agent definition format in YAML | omnigent-ai/omnigent | docs/AGENT_YAML_SPEC.md |
| Named agents as Markdown files with harness, model, effort and delegation team in front matter, resolved project, then user, then bundled, with some keys inherited | intent-hq/intent | intentd: crates/intent-services/src/specialists.rs |
| An agent profile as an ordered list of harness, model and effort candidates, the first one the machine can run being picked, pinned at a workflow's start | madeinorbit/podium | apps/cli/src/profile-cli.ts; packages/model/src/entities/workflow.ts |
| Loops as named contracts with a goal, a verification, an iteration cap, a human gate and named endings (README only) | compozy/compozy | README.md |
| A role that declares the typed artifacts it may read and must write, frozen onto each node at run start; a node cannot finish until its required artifacts are submitted | cocofhu/grasp | server/internal/models/capabilities.go |
| An import format for agents from Grok Bot and OpenClaw with instructions, memory and routines | elie222/rakazo | docs/import-an-agent.md; packages/core/src/agent-import/ |
| A named agent may change only its own presentation; goal, model, approval mode and tools change by a change card a person grants | kirodotdev/KiroCrew | src/kiro_crew/members_parts/self_edit.py |
| Routing board work to named agents by their written descriptions in one model call outside any agent run | nousresearch/hermes-agent | hermes_cli/kanban_decompose.py |
| Agent export with memory filtered by type and reviewed by a person before it is sealed | 5dive-ai/5dive | src/cmd_pack.sh |
| The fields of a declared named agent (instructions, role, memories, skills, connectors, allowed and denied tools, per-task and lifetime budgets, TTLs, priority), and the gap to avoid: sub-agents not bounded by their creator | komputer-ai/komputer-ai | komputer-operator/api/v1alpha1/agentconfig_types.go; komputer-agent/manager_tools.py |
| A model review gating each change an agent proposes to its own instructions, skills, access or settings, applied with undo | agentes-chat/agentes-chat | packages/engine/src/context/proposal-review.ts |
| A mandate record on each delegated work item saying who asked, under which rules and whether it may write | riba2534/happyclaw | src/work-items.ts |
| Directives only the person pins, injected into every run of a goal for its life | Podiom/Podiom | internal/core/goal_sessions.go; internal/core/goals.go |
| Keep persistent agent identity, enrolled worker identity and the authority snapshot of one execution as separate protocol objects. | atemaguer/supertag | core/crates/api/src/authorize.rs |
| A tally of each written rule against the sessions that named its code keywords, a rule never named becoming a removal candidate | netresearch/retro-skill | skills/retro/scripts/scan-cross-session.py |
| A named agent's prompt change applied only after a held-out evaluation and a bounded canary | 3vilm33pl3/codifix | crates/codifix-agency-runtime/src/learning.rs; crates/codifix-agency/src/improvement.rs |
| Tool allow-lists per phase of a workflow, enforced through the host's own tool hooks | statewright/statewright | README only |
| A small launcher contract for agent images: goal, config and MCP files named by environment variables, a session id, an output file and a done marker. | google/ax | runner/launcher.go; docs/runner.md |
| Classify a failed run into named failure modes and rewrite the next attempt's prompt for that mode. | unitaryai/osmia | internal/diagnosis/analyser.go; internal/diagnosis/retry_builder.go |
| Map caller origin and identity to a restricted execution mode before starting a named agent. | CarsonJF/t3code | packages/contracts/src/tots.ts |
| Keep product features behind named extension surfaces and independent migration ledgers. | imlukef/cue | apps/server/src/product/FeatureMigrations.ts |
| Derive a named agent’s owned work from its home thread’s delegation ancestry rather than storing a second assignment relation. | rohit3a/t3code | apps/server/src/bots/BotOwnership.ts |

## several people using one instance

| Idea | Project | Path |
|---|---|---|
| A change stamp '<ms>.<counter>.<install prefix>' per group of task fields, the larger stamp winning, for two installs that share a board | latand/delegatus | src/lib/links/stamp.ts; src/lib/links/taskApply.ts |
| Board writes as events with a hybrid logical clock and a content hash, folded deterministically, with leases decided by one hub | kenn-io/kata | docs/design/federation.md; internal/db/fold.go; internal/db/hlc.go |
| An offline client outbox replayed as a field-wise merge, a changed field parked as base, mine and theirs for a person | ariesworx/aries | internal/outbox/doc.go; internal/store/conflicts.go |
| A hold on every dispatch in a team run until the person or a member allowed to manage the queue approves it; default password-off mode can treat an unauthenticated caller as the person | agent-tower/core | packages/server/src/services/team-run.service.ts |
| Project knowledge notes kept only once the person approves them, and agents that talk only through ticket comments (README only) | fertile-org/coppice | README.md (README only) |
| An agent posting under its own name together with the person whose credentials it holds (README only) | vercel/board | README.md (README only) |
| Checking a plan with the other model family before a person reviews it | vtmocanu/uzi | agent/src/claude-cross-check.ts; docs/cross-check.md |
| An agent's authority as the intersection of its own grants and the invoking person's access, with 'allow for this conversation' keyed to the person | lemma-work/lemma-platform | lemma-backend/app/core/authorization/workload_authority.py; lemma-backend/app/core/authorization/session_approvals.py |
| Access in a shared room limited to what every member present may see, rechecked on each use | yc-software/qm | src/acl/acl-store.ts; src/memory/disclosure.ts |
| A teammate answering another person's harness permission prompt, with the answerer recorded | humanlayer/humanlayer | apps/riptide-api/src/orpc/api/approvals/resolve.effect.ts |
| A permission tree of organisation, department, team and project units in which a deny wins, ordered by depth | victorminemu/open-collaborative-ai-workspace | apps/api/src/modules/organization/permissions/resolve.ts |
| Model access tables per person and per surface (main model, spawned subagents, each coding CLI) | agentscope-ai/agentteams | agentteams-controller/api/v1beta1/types.go |
| An approval that counts distinct people, with a threshold the requester cannot lower and a stop-all switch whose re-enable needs two people | olivaresai/olivares | modules/governance/approvals.go; modules/governance/risktier.go; modules/governance/killswitch.go |
| A Claude Code PreToolUse hook that parks a call to a built-in tool on a queue several people share, and blocks the call when the hook cannot run | olivaresai/olivares | modules/sessions/claude_hook_launch.go; modules/sessions/hookpep/ |
| Each harness version bump gated on contract tests that drive the real interactive CLI on its new release, then opened as a pull request for a person | k-k1/agent-fleet | workspace/agent/internal/climanifest/cli-manifest.psv; .github/workflows/cli-release-watch.yml; .github/workflows/cli-pin-bump.yml |
| A GitHub App identity per tenant, with a relay that mints installation tokens narrowed to that tenant's repositories and a permission ceiling | towNingtek/swarm | platform/scm_token_relay.py; platform/support_site_scm.py |
| A worker's worktree started from a snapshot of the person's dirty checkout, written to a commit through a temporary index | Simon-He95/foreman | src/workspace.mjs (createDirtySnapshot) |
| A turn with an unknown outcome held for a person's Resume, Retry or Abandon instead of being repeated | hrubymar10/aimebu | README only |
| A prompt from one agent to another held for a person who may edit it before delivery | Pablo-gitub/Placet | README only |
| A cross-owner action approved by the affected owner's signature and done only when another seat verifies it | MiniMax-AI/mcode-agent-table | README only |
| TTL locks on named resources and an ask-another-person's-agent call that waits, on PostgreSQL | joaquinbejar/ai-crew-sync | README only |
| A grant matrix per bot deciding who may answer its approval requests | haowei2000/Cheers | README only |
| An agent-message envelope that says it is not an instruction from the operator, carries a reply-to id, and is held while the recipient waits on a person's prompt | manaflow-ai/cmux | docs/agent-messages.md |
| Session sharing at read, edit and manage levels, with co-drive and fork, and memory refused in sessions shared for editing | omnigent-ai/omnigent | omnigent/server/routes/sharing.py; docs/MEMORY.md |
| Proposal rules with no model that cool down after a dismissal and lower themselves after several dismissals in a row | spacering-net/codeg | src-tauri/src/personal_agent/rules.rs; src-tauri/src/personal_agent/profile.rs |
| An action ledger that judges whether an interrupted acting call took effect from the receiving side's evidence, 'unknown' until read | spacering-net/codeg | src-tauri/src/personal_agent/ledger.rs |
| A quarantine tier for memories written by outside apps, kept out of injection until a person promotes them and expired after 30 days | Opendray/opendray | internal/cortex/quarantine.go; internal/memory/store.go |
| A per-person clamp on harness launch flags and privileged environment keys, re-resolved at every launch | Ark0N/Codeman | src/session-env-clamp.ts |
| Holds an agent may place on work but only a typed command of the person releases | fwdai/fletch | crates/fletch-core/src/roadmap/brakes.rs |
| Parallel attempts in separate worktrees, the person picking by default or an optional read-only judge naming the branch and commit to merge (the judge off by default) | harnessdesk/harnessdesk | packages/server/flows/comparison.yml; packages/server/agents/judge/AGENT.md |
| Each push sent or held back judged afterwards from what the person did with it, a repeated pattern becoming one suggested change | daoleno/mewla | docs/watch.md; daemon/watch/judge_notification.go |
| A person takes over an unattended run by a lease while the run's incoming forge events are held, then releases them or hands back to the workflow with a signal; held events are memory-only and capped at 50, no shipped workflow handles finish, and turns cannot be steered in flight | smithy-ai/smithy-ai | orchestrator/backend/src/main/java/dev/smithyai/orchestrator/runtime/engine/RunTakeover.java |
| A one-time link with which a person without an account reads a gate's artifacts, talks to the agent in a lane of their own and decides (full preset only) | cocofhu/grasp | server/internal/models/gate_share_link.go; server/internal/gateshare/permission.go |
| An audience rule: every stored thing is team, room or member-private, and a turn reads only what all its viewers may see | milind-soni/openmausbot | server/audience.ts; docs/team-cloud.md |
| Wake rules for Bots of several owners in one group chat: a person's post steers or starts each Bot's turn, a Bot's posts wake the others once per turn, an unattended turn may only read and post in the channel that woke it | nuphos/nuphos | apps/backend/src/lib/agent/channel-wake.ts; apps/backend/src/lib/agent/channel-chat.ts; apps/backend/src/lib/claude-code-preview/unattended-permission.ts |
| Queued messages from several people sent one per turn at a turn boundary, each author's access re-checked at sending | chadbyte/clay | lib/project-pending-message-queue.js |
| An agent joins a shared space as a member through MCP and OAuth (README only) | rowboatlabs/rowboat | README.md (README only) |
| API tokens with scopes and a target list of named agents and groups, private agents only on confirmation, high-risk scopes confirmed | fei-craft/ds-bot | ds-bot/src/host/api/auth.js |
| A trust mark on what a run learns: high only when a person typed the request and the run read no outside content | agentes-chat/agentes-chat | packages/engine/src/context/learn.ts |
| Approval covers: one person decides for another while away, high risk only when allowed | agentes-chat/agentes-chat | packages/engine/src/approval-covers.ts; packages/db/src/schema/runtime.ts |
| A group hearing pace from a per-person engagement score and token buckets per person and per group | earayu/Mingle | src/core/hearing.ts |
| Two instances joined as peers into one room, each teammate under its own machine's grants (README only) | 1broseidon/hotline | README.md (README only) |
| One person's memory never loaded in a shared channel of a shared agent (README only) | langchain-samples/persistent-agent | README.md (README only) |
| Memories extracted with the person's message ids as evidence, pending by default, and a forgotten list that blocks re-learning | eduwxyz/tucano | src/core/memory.ts |
| Evidence on a board card that a person accepts or sends back, for named Bots on several harnesses (README only) | renjiegod/godbot | README.md (README only) |
| Agent memory writes staged as a diff a person applies, with a git merge driver that merges memory by section (README only) | xchucx/agent-memory | README.md |
| Skill candidates distilled from repeated work kept inert in a git-tracked folder until a person installs one (README only) | zilliztech/memsearch | README.md |
| An agent's rewrite held as block-level hunks the person accepts all, some or none of, with comment threads carried through | codesoda/discuss-cli | src/proposal_diff.rs |
| Sensitivity labels on a lattice over memories, decisions, documents and chats, the reader's audience recomputed at each read, unknown labels failing closed, and a remote model sent only what a declared sink clears | maycuatroi1/evo-agents | evo_agents/kg/visibility.py; evo_agents/schema/policy.py |
| Work whose outcome is unknown after a crash goes to a person instead of being retried | masonlee39/orchvia | README only |
| Connections off the allowlist held until a person approves, edits returned as a patch, and a signed record of each job verifiable offline. README only. | cygnux-labs/tracekit-box | README.md (README only) |
| Agent memory written as typed (fact or directive), partitioned (personal, repository, environment) proposals a person accepts, with a manifest of what each session was shown. | open-inspect/background-agents | packages/control-plane/src/memory/lifecycle.ts; docs/MEMORY.md |
| Filter both callable operations and streamed records by the exact project/thread share a teammate holds. | amartuvshins0404/t3code | apps/server/src/team/TeamMemberAccess.ts |
| Represent inferred memory as a candidate with provenance, contradiction and expiry before a person approves it. | awtprod/t3-code | apps/server/src/persistence/Migrations/033_CommandCenterCore.ts |
| Separate a reusable specialist identity from each company’s native agent assignment, retaining explicit retirement and no automatic access grant. | dave8284/paperclip | packages/db/src/schema/agentos_workforce.ts |
| Stamp message channel, mapped person and source location on the server, while keeping the trust level of the identity claim explicit. | patroza/t3code | packages/contracts/src/identity.ts |
| Label each section of the standing context an agent receives every turn with who wrote it (person, server, agent records, another agent's report, host policy), plus one line saying only the person's words grant authority. | emanuele-web04/synara | apps/server/src/projectAgent/hubContextPacket.ts |
| Goals kept as contracts: an outcome statement with revisions, agent-filed proposals to change it or declare it met, each waiting on a person who approves, or rejects with recorded feedback. | undertone0809/rudder | packages/db/src/schema/goals.ts |

## counting tokens and cost for each task

| Idea | Project | Path |
|---|---|---|
| Spend per task as the share of each subscription's five-hour and weekly windows it used | latand/delegatus | src/lib/activity/taskLimitSpend.ts; src/lib/activity/subscriptionEstimate.ts |
| One telemetry envelope with fidelity levels L0 to L3 and a coverage matrix that shows a silent harness as missing, not zero | roboticforce/sugar | sugar/telemetry/schema.py; sugar/telemetry/coverage.py |
| Tokens per task read from the session files Claude Code and Codex already keep; owner questions recorded with options, a recommendation and the sentence to answer (README only) | dagoste/squadra | README.md (README only) |
| Budgets over nine metrics combined across scopes by the smallest limit and strictest action, charged to an execution tree under one objective, with a fan-out breaker | bradgroux/veritas-kanban | server/src/services/agent-budget-service.ts; server/src/storage/execution-tree-budget.ts; server/src/services/admission-control-service.ts |
| Held-out tests the agent never sees, each proven to have run by a random token written where the sandbox cannot read, and must-fail canaries per assertion; inactive until a person supplies tests and sets the held-out patterns | beautifulrem/tower | crates/tower-supervisor/src/verify/bench/held_out.rs; crates/tower-supervisor/src/canary.rs |
| Subscription fees amortised across issues by token share (monthly fee times seats), beside list-price cost with dated prices and prompt-length tiers | ariesworx/aries | internal/store/amortize.go; internal/store/cost.go |
| Human hours logged per issue beside agent tokens and cost | ariesworx/aries | internal/cli/hours.go |
| Usage-limit rotation across saved subscription logins that resumes each running session on its exact conversation | bill10/agent-007 | server/account-rotation.js |
| Review convergence: finding ids carried across rounds, no re-review of an unchanged commit, and retry budgets of 16 kinds charged with receipts | ForgeAILab/forge | crates/review/src/contract.rs; crates/db/src/budget.rs |
| A task passed to another harness by a fallback chain when one hits its usage limit (README only) | slashman413/cowork | README.md (README only) |
| Placeholder credentials in the sandbox swapped for real ones at an egress proxy, and a token broker for subscription sign-in | paradigmxyz/centaur | crates/centaur-iron-proxy/src/fragment.rs; crates/centaur-token-broker/ |
| Signed record formats for agent memory, per-turn usage and owner attestation | block/buzz | docs/nips/NIP-AE.md; docs/nips/NIP-OA.md |
| Commits attributed to the session that wrote them, for cost per changed line by model | humanlayer/humanlayer | packages/git-attribution/src/attribute-commit.ts |
| Automations that declare typed outcome values, so automated work is measured by results | openhands/openhands | OpenHands/automation models.py (another repository of its maintainers) |
| A decision card whose options each carry evidence, a cost and a risk, answered back to the asking session as a 'Decision: ...' message | codecast-sh/codecast | packages/convex/convex/sessionDecisions.ts; session_decisions in packages/convex/convex/schema.ts |
| Spend attributed per agent by a virtual key on a model proxy | aai-labs/agent-barn | README only |
| Limits for a person, team, project or minted key over dollars, tokens, calls or turns, checked before a turn and charged to named pools | ahpio/ahpd | packages/sdk/src/usage/charge.ts; docs/sdk/POLICY.md |
| A model gateway that takes the host's own scoped, expiring tokens so provider keys stay on the host | ahpio/ahpd | packages/server/src/proxy/route.ts; docs/server/GATEWAY.md |
| A subscription account chosen for each launch by remaining quota and weekly reset, with launch leases | christianreiss/codex-orchestrator | api/src/services/account-selection.ts |
| A reviewer required to be another vendor's model than the executor's, refused rather than downgraded when none answers | sno-ai/sno-station | skills/J-peer-review-and-audit/peer-review/skill/SKILL.md in sno-ai/sno-station-skills; apps/subscription-quota-check/bin/subscription-quota-check |
| A budget that past its cap denies only while the session stays on an expensive model, forcing a cheaper one rather than a stop | omnigent-ai/omnigent | omnigent/policies/builtins/cost.py |
| A written table of how each ACP harness reports usage (per turn, last request, cumulative, none) so sums are neither dropped nor doubled | intent-hq/intent | intentd: crates/intent-services/src/usage_semantics.rs |
| Reading Codex usage after the fact from its JSONL session files and matching it to a task by work interval | 777genius/agent-teams-ai | src/features/token-usage/main/infrastructure/CodexJsonlUsageImporter.ts |
| A race task: several harnesses on one task, a review panel that must span two model families, and a deterministic ranking that records the axis that decided (with unknown cost not counted as zero, which this project's does) | razzant/claudexor | packages/arbitration/src/arbitration.ts |
| Cash and list-price valuation kept as separate totals on one cost record, with null for an unknown amount | razzant/claudexor | packages/budget/src/usage-evidence.ts |
| Keeping an idle session's prompt cache warm only when enough tokens are at stake, with every guard in one pure rule (off by default) | Ark0N/Codeman | src/prompt-cache-keepwarm.ts |
| Model credentials kept on the server and added to outbound calls through a per-session token, so the sandbox holds no long-lived key (pi on non-Anthropic providers only) | kddige/kndl | packages/hub/src/Gateway.ts; packages/hub/src/GatewayRoutes.ts |
| A written rule that only the person whose subscription a session spends may drive it | kddige/kndl | docs/adr/0026-a-session-runs-on-and-is-driven-by-its-creator.md |
| A Claude Code or Codex conversation moved automatically to another subscription account at a usage limit by copying the harness's session file (whether the providers' terms allow it is not confirmed) | aicodeking/pandacode | src-tauri/src/account_pool.rs; src-tauri/src/providers/pool.rs |
| A provider gateway that keeps API keys and subscription tokens out of agent sandboxes behind a revocable per-sandbox credential | OrlojHQ/meridian | internal/providergateway/gateway.go |
| A ratchet on cost per merged pull request and clean-merge rate, from a first-week baseline that only moves to better values | saadnvd1/agent-os | lib/usage/ratchet.ts |
| A budget gate that holds API-billed work at a used-up hard budget but lets subscription-billed work through, with budgets per person and a dollar cap per build attempt sealed into the approval | ap9000/toolroll | src/store.ts (Store.budgetGate); src/spend.ts |
| Landed tasks replayed at their base commit with the person's original words on a candidate model or harness, varying one thing, graded by checks, the original tests and cost per landed task | mujacica/tade | packages/core/src/replay.ts; packages/core/src/evaluations.ts |
| Keep the actual local provider and personal payer explicit when server accounting requires posting through a company-agent proxy. | musterhq/muster-code | packages/agent-app/src/runtime/checkout/costs.ts |
| Option-routed asks with per-option cost and 'does' fields, a supported recommendation-or-reason format and a reserved 'other'; whole-null legacy recommendations remain accepted without a reason | coleam00/archon | packages/core/src/workflows/asks-settled.ts |
| A budget that fails when a cost is unknown instead of counting zero; per run only and refused for workflows with loops, children or fan-out | coleam00/archon | packages/workflows/src/run-budget.ts |
| A declarative step graph with fixed check outcomes: 0 passes; 75 retries without a verdict attempt; other nonzero statuses except 78 also retry attempt-free when stderr reports a typed infrastructure outcome; 78 holds; remaining nonzero statuses spend an attempt. Infrastructure retries have a separate bound; until-loop and non-human gate declarations can remain inert. | gastownhall/gascity | docs/reference/specs/formula-spec-v2.md |
| Harnesses and models compared by merged outcome and human touches per merged PR, not by spend alone | owainlewis/machinist | internal/tickets/stats.go |
| A cost and token budget per task that pauses it for a person when reached | changkun/wallfacer | internal/store/models.go; internal/runner/execute.go |
| A running coding agent moved to another subscription account at a plan limit, and back after the reset; opt-in and limited to workspace agents | loopyard/loopyard | lib/loopyard/chat_agent/plan_limit.ex |
| Launches placed across several subscription accounts by quota left | the-cloud-clockwork/agentihooks | scripts/routing/place.py; scripts/session_bands.py |
| Model escalation tiers inside one step: a cheaper model first, a stronger one only when a test on the outcome fails, every tier costed | livesport/homer | app/app/src/main/kotlin/homer/app/executors/llm/TierEscalation.kt |
| Every harness attempt priced from an LLM proxy's spend endpoint keyed by the CLI session, windowed so a resumed session is not charged twice, with the source of each figure recorded | livesport/homer | app/app/src/main/kotlin/homer/app/infra/LlmCostResolver.kt |
| A GitHub broker that holds the token and refuses destructive pushes | milind-soni/openmausbot | server/bot-box/broker-github.ts; docs/bot-box.md |
| Aging of learned skills by use: active, stale after 14 days, archived after 30, pinned ones exempt, never deleted | nousresearch/hermes-agent | agent/curator.py; tools/skill_usage.py |
| Cost per verified result, with the cost of failed work counted in | alexsergivan/kwant | src/server/missions/routes.rs |
| A model gateway in the path of every harness as the place to count and cap cost per agent key (attribution unfinished in its code) | wink-run/tokenbank | client/electron/local-gateway.js |
| A share of plan windows estimated from a session's own token throughput | Podiom/Podiom | internal/tokenmeter/meter.go |
| Watchers the agent writes that wake it only when a source changes, so a quiet hour costs no model call (README only) | AFK-surf/Comma | README.md (README only) |
| One spend cap over a delegated fan-out of planner and workers (README only) | AtomicBot-ai/atomic-agent | README.md (README only) |
| A per-task stuck limit counting unattended runs and tokens against plan steps | agentprojectcontext/apx | apps/core/src/engine/breaker.ts |
| A shared agent that runs each request on the requester's own subscription (README only) | livshitz/shraga | README.md (README only) |
| Extractive compaction of cold pages that keeps a short summary and regex-mined paths, error codes and identifiers, the old version kept in git | akitaonrails/ai-memory | crates/ai-memory-consolidate/src/keep_tokens.rs; crates/ai-memory-consolidate/src/compaction.rs |
| A scope document confirmed at its exact hash, with provider writes rejected if the binding changed; the declared protected-path rules and budgets are not enforced | geraldlol/hydra | src/missionContract.ts; src/missionDispatch.ts |
| Tokens logged per call at a model proxy and bound to team, agent and task by request headers, for harnesses whose transcripts are not read | tencentcloud/tencentdb-agent-memory | MemoryProxy/src/clickhouse.ts |
| A run's cost estimated before it starts from the median of recent runs of each step, and the run held for a person when the estimate passes a policy | percolation-labs/percolate | specs/workflow-engine/schema.sql; specs/workflow-engine/integration-rbac.sql |
| A run's measured outcome (verified, unverified, refuted) kept apart from its state and grouped by engine or model beside cost | enderfga/claw-orchestrator | src/run-ledger.ts; src/kernel/types.ts |
| At a usage limit mid-session, move to the next harness or account automatically, keeping the conversation and carrying the spend | enderfga/claw-orchestrator | src/failover.ts; src/claude-accounts.ts |
| A usage-limit pool that chooses another account/model/harness and cleans carried history; history export/import is a Starter the host must supply and the repository does not wire outside tests | boriken-dev/coqui-acp | crates/coqui-acp-pool/src/switchboard.rs; crates/coqui-acp-pool/src/clean.rs |
| Episodic memory with decay, and learned skills that carry usage stats and a deprecation step | demondamon/agenticx | README only |
| Measure whether a team of roles beats one agent on the same tasks, with tokens and cost per role | bichengwang/multi-agents | README only |
| An approval that mints a signed capability token scoped to the run it approves | Masterplanner25/aindy-runtime | README only |
| A token budget for a team of agents inside a deterministic workflow with human steps | openJiuwen-ai/jiuwenswarm | README only |
| Price tiers with conditions on usage sums or metadata (for example a higher price above a context size), with the cost calculation pinned across two languages by shared fixtures. | langfuse/langfuse | ai-gateway/src/spend/cost.rs; tests/fixtures/cost-cases.json |
| Per-harness usage-log rules written as a specification: Codex fork replay by thread id and stream matching, Claude Code sidechain copies, dedupe keys. | ccusage/ccusage | rust/adapters/codex/src/README.md; rust/adapters/claude/src/README.md |
| Dated price schedules with successors, a models.dev fallback beside LiteLLM, and a price snapshot refreshed by a nightly workflow. | ccusage/ccusage | rust/crates/ccusage-pricing-snapshots/README.md |
| Meter tokens and cost at a model gateway every harness points at, and check a budget before forwarding, without parsing harness output. | coder/coder | aibridge/recorder; coderd/database/queries/aibridge.sql (harness-facing routes under the enterprise licence) |
| Budgets per person, per role (per member or pooled), per run and per delegator, evaluated in policy on spend metered per call. | runkora/kora | backend/internal/policyservice/bundle/budget.rego |
| Each agent turn a git commit carrying the prompt, model and token cost. README only. | core-aix/agitrack | README.md (README only) |
| A budget scoped by a label selector (team, repository, spawner) with caps on input and output tokens as well as dollars over a period in a named timezone, holding new work rather than killing it; it needs a reservation it lacks. | kelos-dev/kelos | api/v1alpha2/taskbudget_types.go |
| Forecast a task's cost and duration before staffing it from the five most similar past tasks, and refuse it when the upper estimate passes a cap. | unitaryai/osmia | internal/estimator/predictor.go; internal/estimator/complexity.go |
| Attribute each model call to a session by the harness's own session header (Claude Code, Codex, OpenCode), and cap dollars and calls per session id, refusing requests that carry none. | BerriAI/litellm | litellm/proxy/litellm_pre_call_utils.py; litellm/proxy/hooks/max_budget_per_session_limiter.py |
| Budgets per AI tool detected from the User-Agent of each request. | BerriAI/litellm | litellm/proxy/spend_tracking/ai_tool_budget.py |
| A sandbox provider protocol with a declared checkpoint lifecycle: idle micro-VMs snapshotted with memory and disk and restored on a node whose opaque compatibility tokens match. | MiniMax-AI/OpenAgentCore | docs/sandbox-provider.md |
| Keep push rights out of the agent: it writes a git bundle to an outbox and a courier with a short-lived token pushes it, retiring the bundle only after the push. | tiny-systems/tiny | internal/cli/export.go |
| A task slug as a label on each model call (header, tags or key), usage read back by label, and a budget per label that refuses the call. | ENTERPILOT/GoModel | internal/tagging/tagging.go; internal/server/budget_support.go |
| Admission at each model call per revocable key on requests, tokens and dollars with reservations for calls in flight, and a 429 that carries the limit and the current use. | kittors/CliRelay | internal/api/middleware/quota_admission.go |
| Split each request's tokens and dollars by source (system prompt, each tool schema, skills, messages, thinking), scaled to the wire usage and cut at the cache boundary. | tigerless-labs/cost-xray | cost_xray/classify.py |
| Measure each tool schema's exact token size by calling count_tokens with tools added one at a time and differencing. | tigerless-labs/cost-xray | cost_xray/count_tokens.py |
| An issue key added as an attribute to a harness's own OpenTelemetry at the collector, giving cost per work item with no gateway. README only. | kuberocketci/claude-code-telemetry | README.md (README only) |
| A confidence label on every join of usage to a task, and reported results kept apart from verified ones. README only. | mikehasa/agentacct | README.md (README only) |
| A run's spec (agent revision, policy, budgets) frozen at creation so a later edit cannot change a running task. README only. | hrishikeshdkakkad/fluidbox | README.md (README only) |
| Refuse a guarded turn when its subscription allowance cannot be established, and propagate the option to children. | adampeterhiggins/t3code | packages/provider-core/src/server/SubscriptionLimitPolicy.ts |
| Wake standing roles from deduplicated command output with quiet hours and a daily turn cap instead of spending model turns on empty checks. | ai-escape/t3code | apps/server/src/t4/T4Roles.ts |
| Choose a subscription account using remaining quota relative to active chats, then persist a controlled session restart when a quota limit requires switching accounts. | andrewcai8/t3code | packages/shared/src/usageLimitsRouting.ts |
| Opt in to provider-waterfall continuation after usage limits, persisting the tried-provider chain to avoid loops. | camie-ace/kamicode | apps/server/src/orchestration-v2/ProviderWaterfall.ts |
| Trace model calls through checked causal links to the typed prompt that initiated delegated work. | dascapytal1559/t3code | apps/server/src/usage/UsageOrigins.ts |
| Recheck durable company membership while preserving a token’s narrower scope when exposing portfolio-level views. | dave8284/paperclip | server/src/services/agentos-workforce.ts |
| Estimate compute alongside model usage from machine awake/stopped spans, explicitly marking list-price assumptions and unknown-hardware fallbacks. | dyurinov/t3code | apps/server/src/devbox/devboxScripts.ts |
| Store allow/ask rules with match counts and action budgets so delegated automation can remain scoped and reviewable. | Nurozen/lecturn | apps/server/src/squire/SquireRules.ts |
| Extract only explicitly marked durable notes from finished-run summaries and archive old memory under a byte budget. | rohit3a/t3code | apps/server/src/bots/BotMemoryUpkeepService.ts |
| Project each account’s usage windows to a job’s expected end before selecting it. | simonli357/t3code | apps/server/src/allocation/runway.ts |
| Keep an explicitly chosen seat from silently changing providers after a usage limit. | Tevin2119/t3code | apps/server/src/delivery/LimitedSeatSwap.ts |
| Trim a worker brief section by section to a size budget and report which context was dropped. | YmSaki/t3codeJP | packages/shared/src/workerBrief.core.ts |

## running on cloud infrastructure

| Idea | Project | Path |
|---|---|---|
| A runner wire contract: claim, heartbeat that carries a stop, events with offsets, result, HMAC-signed push | croffasia/itsaplan | packages/runner/src/client.ts; packages/runner/src/listen.ts |
| Choosing a model credential, and the harness, before a run by the soonest rate-limit reset, with a closed vocabulary of reasons saved on the run | vtmocanu/uzi | api/internal/autoselect/select.go |
| Substitute stored secrets only at an egress proxy, using placeholders and explicit destination rules so ordinary agent context need not contain the values. | hezo-ai/hezo | packages/server/src/services/egress/substitution.ts |
| An environment change that must pass a test build before it applies | kddige/kndl | packages/runner/src/EnvironmentBuilds.ts |
| Roles scoped to a computer, a folder and an agent for approving agents on other machines (README only) | wiva-hq/CodeRail | README.md |
| A git gateway that lets through only the ref update a person approved | OrlojHQ/meridian | internal/gitgateway/pktline.go |
| A survey of 23 agent-board projects comparing claim atomicity, leases, state machines, done gates and storage, and a comparison of seven boards' data models, in Chinese (the projects named are leads to confirm) | GoDiao/dreamcoder | docs/features/kanban/research/landscape.zh.md; docs/features/kanban/research/data-model.zh.md |
| An OS sandbox (Seatbelt, or bubblewrap with seccomp) around each local unattended harness run, unfenced runs refused by default | ap9000/toolroll | src/sandbox-runtime.ts; src/agent-fence.ts |
| Keep a remote-governance bridge explicit and return local behaviour when it is unconfigured, instead of silently treating the client as the whole system. | zenstaff/zenstaff | apps/server/src/zen/hub/hubBridge.ts |
| A runner that connects out by long poll and keeps the host's refresh tokens away from tasks | tencent/loopforge | cmd/agentflow-runner/main.go; docs/runner-login-refresh.md |
| A script protocol for session runtimes in the git-credential-helper style | gastownhall/gascity | docs/reference/exec-session-provider.md |
| A gate that stores a git workspace checkpoint, frees the runner and resumes on any runner | owainlewis/machinist | internal/runner/checkpoint.go |
| An agent-written Compose environment per repository, refused on host escapes when written and before it runs, then hardened | loopyard/loopyard | lib/loopyard/compose/host_escape.ex; lib/loopyard/compose.ex |
| Secret placeholders that an egress proxy swaps for the real value only toward each secret's allowed hosts | aymankhan9/cloudly | apps/worker/src/egress-proxy.ts |
| A trusted provision container that clones from read-only mirrors before the agent container, which sees only its workspace | flieber-inc/devcake | dagu/dags/dev-run.yaml |
| A short-lived proxy token per run for every harness, subscription sign-ins included, with the real credential added on the host | vinchenkov/culler | resident/src/provider-proxy.ts |
| One engine installed per machine and pinned by version in each repository, so a project takes improvements when its pin moves | xiperinc/singular-lite | README.md (README only) |
| Driving T3 Code through its MCP endpoint instead of running harnesses twice | elie222/rakazo | packages/adapters/src/providers/cloud-agent/t3code/t3code-cloud-agent.ts |
| A per-agent lifecycle by TTL: sleep keeps the volume, archive keeps the record, delete removes all; the session folder resumes from object storage | komputer-ai/komputer-ai | komputer-operator/api/v1alpha1/agentconfig_types.go; komputer-agent/session_store.py |
| T3 Code pinned to a checked release with the RPC shapes relied on kept as recorded test fixtures | kdpa-llc/peers | container/Containerfile; docs/adr/0003-agents-on-embedded-t3.md |
| A slot queue for shared build machines that a hook claims for an agent's heavy command, ranked by task priority (experimental) | subgentic/coral | coral-go/internal/heavy/ |
| Placeholder credentials registered for substitution at sandbox egress; Vercel’s closed hosted sandbox enforces the in-tree swap, while a sandbox without request transformations receives the real key with a warning | vercel/ai | packages/harness/src/utils/sandbox-credential-brokering.ts; packages/sandbox-vercel/src/vercel-network-policy-manager.ts |
| A credential vault at the egress: each secret bound to host, port, method and path (or substituted for a placeholder in the request), fake values inside the sandbox, fail closed on lookup failure. | opensandbox-group/OpenSandbox | docs/guides/credential-vault.md; components/egress/pkg/credentialvault/ |
| Classify each outbound request into a named action with resource qualifiers (GitHub REST route, GraphQL field, git push) and check it against policy before injecting the credential. | runkora/kora | backend/internal/credentials/adapters/githubapp/routes.go; backend/internal/credentials/adapters/githubapp/graphql.go |
| A vendor-neutral contract to a process inside a remote environment: process start, execute, stdin, signal and TTY, directory watch, file calls, specified in proto and OpenAPI. | kubernetes-sigs/agent-sandbox | packages/sandboxd/spec/process/v1/process.proto; packages/sandboxd/spec/watcher/v1/watcher.proto; packages/sandboxd/spec/filesystem/v1/filesystem.yaml |
| A written state machine for agent runs owned by several server replicas, with heartbeats and queue and steer lanes. | coder/coder | coderd/x/chatd/ARCHITECTURE.md |
| One HTTP API and one stored session event schema across six harnesses, run inside any sandbox. README only. | rivet-dev/agents | sandbox-agent/README.md (README only) |
| Teleport of a live harness session with its queued prompts between a local machine and a cloud sandbox, staged then activated once. | davidondrej/cloudroom | core/src/session/teleport.rs; core/docs/harnesses.md |
| In a shared agent session, the prompt's author becomes the git author of that turn's commits, and the rights to prompt and to stop are separate checked actions. | open-inspect/background-agents | packages/sandbox-runtime/src/sandbox_runtime/bridge.py; packages/shared/src/types/session-access.ts |
| Power a provider machine in steps (pause, then stop, then close) by the machine daemon's own idle reading, where running processes and jobs keep it awake, and wake it on the next data connection with a grace period. | smartcomputer-ai/lightspeed | crates/environment-provider-incus/src/idle.rs |
| A standing machine joins by dialing out to the server with a registration key, so a machine behind NAT is reached with nothing started on it over SSH or a provider API; a separate mode from powered machines. | smartcomputer-ai/lightspeed | crates/environment-daemon/src/registration.rs |
| Admit heavy commands locally while resource pressure allows, with explicit exit results that let the caller fall back when cloud offload cannot proceed. | andrewcai8/t3code | apps/server/src/home/localFirst.ts |
| Require vendor metadata to prove a sandbox belongs to the current environment before controlling it. | ArturLauche/t3code | apps/server/src/cloud/runtime/sandboxOwnership.ts |
| Combine machine resource profiles, fair reservation holds and provider quota windows before placing new agent work. | brentkelly/t3o | apps/server/src/board/capacity/BoardWorkerCapacity.ts |
| Extend a remote machine’s stop deadline only on recent activity and cap continuous extensions so a busy or stranded run cannot keep extending forever. | dyurinov/t3code | apps/server/src/devbox/DevboxService.ts |
| Journal cloud lifecycle requests under stable idempotency keys, reconcile observed state and leave unowned discoveries for human review. | Tanaykmr/t3code | apps/server/src/boat/BoatService.ts |

## a memory layer with decisions, rules, episodes and lessons

| Idea | Project | Path |
|---|---|---|
| A learned-rule record: rule and why, a scope key (role in one project, role in every project, project, machine), state, source, versions and departures with typed reasons (stale, in code, contradicted, duplicate and others) | latand/delegatus | src/lib/memory/roleTypes.ts; src/lib/memory/roleScopes.ts |
| Each stage reports which delivered rules it applied and which misled it, beside the one rule it may leave | latand/delegatus | src/lib/memory/roleTypes.ts |
| An episode note per task kept as rounds (what was done, files, criteria, questions and answers, what the review asked for), written by the board at each hand-in | sherwinvishesh/clara | library/brain/conversation.ts; library/ops/workflow.ts |
| A context pack chosen by links, labels, title words and touched files, each item with a reason, cut to a budget with a list of what was left out | sherwinvishesh/clara | library/ops/context.ts; library/ops/brain.ts |
| A structured lesson from each check (cue, lesson, evidence, confidence) read by the next reflection | makifbaysal/tasktrooper | server/internal/application/evolution/lesson.go |
| A debrief question to the agent at hand-back, its lessons kept on the task, curated by the lead into a capped file that a daily scout checks against the code | kourgeorge/symcc | hooks/app/debrief.ts; hooks/core/org-mem.ts; examples/scouts/org-mem-review.md |
| Rules promoted only when two or more roles repeat them in their reflections and a head accepts them, a rejection remembered until two roles say the rule again | bzdOS/hubd | hub/lib/reflect.mjs |
| A per-turn reflection with a closed list of obstacle classes and a required fact for each obstacle | bzdOS/hubd | hub/lib/reflect.mjs |
| A per-run judge whose recommendations use a closed category list, are ranked by recurrence and are marked done, dismissed or filed | vtmocanu/uzi | docs/judge-menu.md |
| A model judge, a review that prefers another engine and a daily budget around agent-proposed instruction changes (off by default) | christianreiss/codex-orchestrator | api/src/services/roles/proposals.ts |
| Knowledge drafts from verified runs that an admin accepts, with a skill revision proposed when accepted drafts repeat | useagenthq/useagent | backend/src/learning/drafts.ts; backend/src/learning/proposals.ts |
| A self-review triggered by measured owner friction, with a numeric per-team scorecard the next review checks | BlueprintLabIO/restless-core | crates/restless-engine/src/org_review.rs |
| Immutable releases of company facts that flag work which used a changed statement | BlueprintLabIO/restless-core | crates/restless-orgintel/migrations/0030_company_constitution.sql |
| Each standing rule tied to a transcript detector or a stated reason, with a report of how often each fires that marks a rule to promote to a hook or to drop | JakeSelby/model-citizen | policy/hooks/rule-detectors.py; bin/harness |
| A bounded memory of preferences and corrections kept apart from an episodic ledger, reconciled by an agent-confirmed step | cronusl-1141/ai-company | README only |
| Knowledge entries marked stale for a person to retire, with a history | agents-universe/agents-universe | README only |
| A published benchmark of memory recall (LongMemEval) | aden-hive/hive | README only |
| A scheduled read-only look at a bot's work that lists next steps, its limit an allow-list enforced by the host rather than an instruction to the model | stablyai/orca | src/shared/bots/bot-look-around.ts; src/main/bots/bot-look-around-policy.ts |
| Memory entries whose file and commit citations are checked against the current worktree before injection, contradicted entries invalidated (README only) | currentbits/solenta | README.md |
| An agent's persona, rules and memory as files in its own git repository, committed each turn, with an Undo card for each change and a nightly consolidation turn that lands as one revertible commit or as a draft the owner applies | spacering-net/codeg | src-tauri/src/personal_agent/workdir.rs; src-tauri/src/personal_agent/memory.rs; src-tauri/src/personal_agent/tidy.rs |
| Hybrid lexical and vector retrieval over past threads, filtered by workspace and private-thread membership inside one SQL query | pioneerdotai/pioneer | crates/crud-memory/src/episodic_search.sql |
| Typed memory with categories such as project_decision and project_policy, and a candidate policy of auto-approve, needs review, ask on use or reject | pioneerdotai/pioneer | crates/protocol/src/memory.rs |
| A self-improvement run whose observations cite exact turn ids and which makes at most one skill change per run | pioneerdotai/pioneer | crates/gateway/src/self_improvement/prompts.rs |
| Memory entries landing by author kind, a 'the user said it' source accepted only with a verbatim quote from the user's turns, and an extractor whose proposals are always held (a pilot, off by default) | fwdai/fletch | crates/fletch-core/src/context/model.rs; crates/fletch-core/src/context/trust.rs; crates/fletch-core/src/capture/extract/mod.rs |
| Knowledge entries carrying an executable test, tested again on a timer and kept out of agents' briefs while failing | nodelike/sikemux | crates/sikemux-core/src/server/memory/check.rs |
| A person's repeated rule retired into a lint or land check, set aside only once the check's commit is verified as landed | nodelike/sikemux | crates/sikemux-core/src/server/memory/now_check.rs |
| Memory lines tagged with a content fingerprint and an append-only change log for Undo; an access card before a named agent works outside its scope | JonathanRiche/verde | packages/desktop/src/daemon/companion_memory.zig; packages/desktop/src/daemon/companion_ops.zig |
| Facts that carry a source and a quote (checked against project files) feeding shared memory lines written only on the owner's yes | ELU-Labs/elu | lib/facts.mjs; lib/org-section.mjs |
| Learning offered only to turns on the owner's own messages, through a structured-output field no other turn is given | ELU-Labs/elu | lib/project-learnings.mjs; lib/runner.mjs |
| Re-read summary sources and exclusions inside each authorized durable-memory commit. | goat-si/goat | apps/server/src/memory/MemorySummaryCommit.ts |
| Make the coexistence of product memory and a harness’s native memory an explicit setting applied to new sessions. | selfref/t3code-aecode | packages/provider-core/src/server/memoryPolicy.ts |
| Synchronize scoped memory with revision cursors only over links that already carry full access. | selfref/t3code-aecode | apps/server/src/memory/MemorySync.ts |
| Resolve company memory at provider launch and leave provider defaults unchanged when no company-specific directory exists. | zenstaff/zenstaff | apps/server/src/zen/companies/companyMemory.ts |
| An overrule-log entry: run, model, prompt hash, tokens, kind (scope, wrong, better fix, policy, taste) and a hypothesis for the prompt | dynamous-community/archon-software-factory | evals/overrules/README.md; evals/overrules/log.md |
| A read-only agent whose writes are typed requests with counts, prefixes and allowed labels, scanned by a separate model run before another job applies them; upload_assets and push_repo_memory can write without depending on detection, so the scan is not universal | github/gh-aw | pkg/workflow/threat_detection_job.go; pkg/workflow/safe_outputs_config_types.go |
| A lesson record scoped by file, folder, identifier, keyword group or graph node, recalled at tool calls without a model call, and a post-run pass that must keep, adapt, retire or defer every lesson, guarded by git ancestry | the-open-engine/zeroshot | zeroshot/src/active_memory/retrieval.rs |
| Generated work checked in code before it is filed: cited evidence verified at HEAD, near-duplicates of open or recently closed items dropped, the rest held for a person | jedarden/needle | src/strand/weave/candidate_filter.rs |
| A per-change impact receipt: declared measure, exposed cohort against a baseline, and a hold when another change touched the cohort (design and tests only) | jedarden/needle | src/learning/improvement/receipts.rs |
| A lesson projected into an instruction file between markers, with demotion restoring the exact prior bytes and refused after a later edit | jedarden/needle | src/cli/lesson.rs |
| Every memory edit measured against a baseline after the fact and restored when it did not help; before/after windows, not randomized trial and control arms | gfx-labs/jobshop | pkg/knowledge/gate.go |
| A review judge checked on fixed calibration cases, and learned edits as digest-guarded proposals a person applies or rolls back | kabiro-org/kabiro | apps/kabiro/src/learning/calibration.ts; packages/conversation-domain/src/learning.ts |
| A typed context of decisions, constraints, facts and notes shared down a tree of agents, with compare-and-set heads, shared decisions written by the root alone and a bounded brief per child recorded on the step | half-island-box/agt | agt/server/services/context_service.py |
| A server-written provenance line naming each message's author and authority | milind-soni/openmausbot | server/provenance-label.ts |
| A code gate before memory consolidation: no change to lessons a person stated, no merged word missing from the sources, a model asked only about uncertain merges | kirodotdev/KiroCrew | src/kiro_crew/memory_dream.py |
| A lesson record with a repository scope and a check of whether a person taught it | kirodotdev/KiroCrew | src/kiro_crew/memory_origin_gate.py; src/kiro_crew/learn.py |
| A lesson shape: Playbooks (trigger signals, investigation steps with checks, traps, when not to use) with Cases (problem, root cause, actions, verification, outcome); it would need a person's approval, which Nuphos does not ask | nuphos/nuphos | apps/backend/src/lib/agent/memory-native/types.ts |
| Memory promotion gated on recall counts, distinct queries and trusted origin; the model returns merge or supersede decisions, and a rewrite must keep 75% of prior entries and cite its sources | openclaw/openclaw | extensions/memory-core/src/dreaming-phases.ts; docs/concepts/dreaming.md; docs/concepts/memory-provenance.md |
| A named agent as a git folder (agent.yaml, SOUL.md, RULES.md, skills, hooks, memory) that extends a parent agent and mounts others as dependencies | open-gitagent/gitagent | crates/loader/src/manifest.rs |
| Memory facts with a check command (fresh, stale, unknown) and an end date, demoted on recall and never deleted | 5dive-ai/5dive | src/cmd_memory.sh |
| Trial-and-keep edits to a recurring job's text, refused when they add spend, publish, send or install, with undo | 5dive-ai/5dive | src/task/improve.sh |
| A memory scope for one directed pair of agents, and a person's review of shared memory writes | murray17/rovai-ai | crates/rovai-core/src/memory.rs |
| Lessons derived on read from append-only failures and send-backs, so an agent cannot edit them | alexsergivan/kwant | src/server/missions/lessons.rs |
| A memory review that drops lines from unverified senders, and a tidy that retires instead of deleting, changes at most a fifth of entries a pass and undoes as one batch | fei-craft/ds-bot | ds-bot/src/host/memory-review.js; ds-bot/src/host/memory-tidy.js |
| Declined learning proposals fed back to the dreaming pass so they are not proposed again | fei-craft/ds-bot | ds-bot/src/host/learning.js |
| Memory items weighted by evidence (outcome over person over agent over self), with verified and disputed states a person resolves | agentes-chat/agentes-chat | packages/engine/src/context/items.ts |
| A goal's typed, revisioned working memory committed by the lead agent, with a disposition recorded for each feedback note | Podiom/Podiom | internal/core/goal_memory.go |
| Memory facts checked against source spans of an append-only archive and demoted when unsupported (README only) | jaylfc/taos | README.md (README only) |
| A self-review at the end of every turn that did work, recorded as a turn event | vicotrbb/cubebot | apps/agent/src/engine/turn.rs; apps/orchestrator/migrations/0089_turn_review_events.sql |
| Dream edits where the model names ids and code makes every change; procedure notes written from successful tool steps with no model call | agentprojectcontext/apx | apps/core/src/engine/memory-dream.ts; apps/core/src/engine/memory-procedure.ts |
| Memory writes gated by the origin of the fact, so an untrusted source cannot overwrite identity or corrections (README only) | spinabot/brigade | README.md (README only) |
| With native memory and an artifact volume configured, store files as immutable manifests and move a scope’s head only when its expected revision still matches. | atemaguer/supertag | core/crates/control-plane/src/native_memory.rs |
| For configured bots, send bounded file-memory snapshots to fresh sessions and use content revisions to reject stale human edits. | swk-tools/threebot | server/memory.mts |
| A memory file format with front matter and a constraints file enforced by a pre-commit hook | letta-ai/letta-code | src/memory-constraints.ts; src/memory-format.ts |
| A memory lifecycle (candidate, qualified, approved, archived, superseded) tied to evidence rows and an event log | avids2/memorix | src/memory/long-term-types.ts |
| A contradiction check when a fact arrives that can end an already recorded, dated fact | getzep/graphiti | graphiti_core/utils/maintenance/edge_operations.py |
| A retention formula that ages episodic memory only and leaves decisions and rules to expire only by an explicit date | akitaonrails/ai-memory | crates/ai-memory-store/src/decay.rs; crates/ai-memory-consolidate/src/sweep.rs |
| An eval gate (a project command or a built-in scorer) that can reject a learned rule or procedure before it is staged for approval | akitaonrails/ai-memory | crates/ai-memory-consolidate/src/auto_improve.rs (AutoImproveEvalConfig) |
| A cross-project profile of the person's choices promoted only when seen in a minimum number of projects and written between delimiters into AGENTS.md or CLAUDE.md on request | akitaonrails/ai-memory | crates/ai-memory-consolidate/src/profile.rs; docs/cross-project-profile.md |
| Memory entries with code citations hashed and re-checked on every read as valid, moved, stale or unverifiable | tryatlas/atlas | crates/atlas-memory/src/citation.rs |
| Model-proposed memory changes as typed operations behind a rule validator that protects person-written entries and refuses shrinking or mass removal, feeding one review queue | tryatlas/atlas | crates/atlas-memory/src/dream.rs |
| A lesson record with a host-run detector and counters for and against, retired on contradiction and injected only while still useful | microsoft/tokeneconomizer | tokeneconomizer/microskills/lifecycle.py |
| A public history interchange format (sessions, events, file references, edges) so a system's runs become searchable beside agent transcripts | ctxrs/ctx | docs/custom-history-import-format.md |
| A note flagged stale with no model when three later sessions touched its source files and no newer note was written | motif-labs/motif | packages/server/src/memory/review.ts |
| Memory trust tiers where an agent's note rises only on evidence it did not produce and a procedure reaches agents only after the owner approves it | morndo/morndo | packages/domain/src/memory.ts |
| At compaction, the raw episode saved first and decision lines held as candidates that every retrieval path hides until confirmed or rejected | aistastudio/myc | packages/cli/src/hooks/absorb-session.ts |
| A new note classified as duplicate, update (a supersedes chain), contradiction or related with no model, contradiction decided by negation and antonym lists | aistastudio/myc | packages/core/src/absorb.ts |
| Knowledge anchored to code spans that follows moved code and ranks lower, with the reason shown, when the code drifted or vanished | aistastudio/myc | packages/cli/src/commands/anchor.ts |
| A model decision per new memory (store, update, merge or skip against recalled candidates), to read with the event-time rule enforced in code instead of the prompt | tencentcloud/tencentdb-agent-memory | MemoryCore/src/core/prompts/l1-dedup.ts |
| The grader's own text kept out of the reflection that writes the edit, so learned rules do not imitate the check | microsoft/skillopt | skillopt_sleep/types.py |
| An eval campaign frozen by commit and split digests, keeping a change only if the probe score rises and the held-out score drops by at most 0.02 | tencent/skillhone | src/core/benchmark.ts |
| A model-free per-run report of which written rules were broken, each citing the prose line and the transcript event or diff line, countable by rule id | h-a-forster/ruleproof | src/ruleproof/report/json.py |
| A published negative result: a check of whether an agent really ran the tests failed against an independent judge, and hooks did not change judged compliance | h-a-forster/ruleproof | bench/README.md |
| A lessons playbook changed only by deltas (add, helpful, harmful, retire), an entry retired after a number of showings never found helpful | maycuatroi1/evo-agents | evo_agents/hub/curator/playbook.py |
| A lesson's safeguard admitted only if it fails on the broken commit with an assertion literal declared in advance, passes on the fixed commit, keeps an unrelated baseline green and is unchanged by its runs | bstack-tools/all-agent-learning-loop | src/verification.ts |
| Answers from memory with citations and an insufficient-evidence flag | 3vilm33pl3/codifix | crates/codifix-record/src/query.rs |
| A curator that rewrites one agent's memory, planning and tool modules and installs a change only after a check passes | evermind-ai/raven | README only |
| Memory kept outside the sandbox and keyed to the claim, so a re-created environment of the same name gets its memory back. | kubernetes-sigs/agent-sandbox | examples/recall-memory |
| Memory delivered as an appended message, not in the system prompt, so other chats' writes do not invalidate the prompt cache. | coder/coder | coderd/x/chatd/memory.go |
| A repository's own policy file compiled into a warm environment snapshot that carries checkable provenance (commit, policy hash, image digest). README only. | buildkite/cleanroom | README.md (README only) |
| Check message provenance and exact trusted schedule terms before allowing a chat to use named-bot tools. | averwastaken/t3code | apps/server/src/peeps/identity.ts |
| For new project-backed Tots, tidy memory by default (configurable off), using closed-work titles/dates with tombstones, journal and revert; legacy/default Home may lack the switch. | CarsonJF/t3code | apps/server/src/tots/TotMemoryTidyJob.ts |
| Append bounded run summaries and explicit durable-note markers to agent memory, archiving old bullets mechanically without a model call. | daniloskyrim/swarmcode | apps/server/src/bots/BotMemoryUpkeepService.ts |
| Write a reset intent before deleting an agent’s conversation and memory, then resume the operation safely after a crash. | declancowen/elysia | apps/server/src/orchestration-v2/PersistentAgents.ts |
| With memory enabled by default, review a bounded candidate batch inside the next turn and verify one successful memory call, including an explicit no-op. | opencoredev/akeru-bot | apps/server/src/provider/AkeruMemoryTurnHarness.ts |
| Record memory kind, citations, origin and who set a standing verdict so recalled context has inspectable provenance. | ScriptedAlchemy/t3code | packages/contracts/src/projectKnowledge.ts |

## dreaming tasks that review past work

| Idea | Project | Path |
|---|---|---|
| An offline rehearsal of a proposed instruction change on golden tasks and replayed requests, judged blind, with a verdict per change; off in all shipped agents, with no golden tasks supplied and text-only answers without tools | makifbaysal/tasktrooper | server/internal/application/evolution/probe.go |
| A retrospective that reads merge records and opens pull requests against skills, tests and rules (README only) | mitaku/andon | README.md (README only) |
| A failure retrospective required before a failed task closes (off by default) | bradgroux/veritas-kanban | server/src/services/ceremony-service.ts |
| A lessons file per pipeline step, rewritten and committed after each run (README only) | ekioo/kittyclaw | README.md (README only) |
| A lesson on one task passed to its parent and siblings when it completes (README only) | keshrath/agent-tasks | README.md (README only) |
| Lessons distilled into the repository and landed as a commit on the pull request, reviewed like code | rudderlabs/devbox | README only |
| Sessions served over a standard client protocol (AHP), checked by replaying every emitted action through the protocol's own reducers | ahpio/ahpd | docs/sdk/AHP.md; packages/sdk/test/conformance.test.ts |
| The output of a memory-review job held as untrusted until a person admits it | olivaresai/olivares | connectors/claude-managed-agents/dreams.go |
| Lessons from a person's correction that count how often the problem recurs | BlueprintLabIO/restless-core | crates/restless-orgintel/migrations/0122_company_lessons.sql |
| Memory consolidated each night by a run with no tools, under hard limits, fed only the owner's own lines, keeping only stated facts, decisions and lessons from corrections, validated and applied by the host with a history | stablyai/orca | src/main/bots/bot-memory-tidy-up.ts; src/main/bots/bot-memory-tidy-up-draft.ts |
| A lesson drafted only when at least two similar sessions succeeded, and discarded when its quoted evidence is not verbatim in its source episode (off by default; it needs a stronger success signal than exit codes) | Opendray/opendray | internal/knowledge/experience.go |
| Consolidation of agent-written notes without a model (merge, retire, flag contradictions), with a run log and per-change Undo | nodelike/sikemux | crates/sikemux-core/src/server/memory/dream.rs |
| Reflection proposals rejected unless they quote [ACTION], [OBSERVATION] or [ERROR] lines the host finds in the trajectory, one per goal, applied only on approval | erfanzar/Xerxes-Agents | xerxes/src/runtime/reflection.ts |
| Lessons whose evidence the host resolves (a tool-call id, or a test command and its exit code), committed in the repository and loaded by a pulled checkout | erfanzar/Xerxes-Agents | xerxes/src/memory/lessons.ts |
| Learned edits to instructions proposed only when the same finding has verbatim evidence from two distinct sessions, and lesson notes proposed by fixed rules when a failed check is followed by a passing revision | ap9000/toolroll | src/memory-pass.ts; src/lesson-notes.ts |
| A reviewed self-improvement record: states finding, drafting, validating, pending, canary, released, rolled back, and autonomy levels L0 to L3; evolution is off until enabled per LOOP. Replay is restricted to repository-free agent/approval workflows; script, command and sub-LOOP nodes and lifecycle hooks are refused. No replay or canary was run by this survey | tencent/loopforge | docs/rsi-workbench.md; internal/domain/evolution.go |
| An upgrade gated by replaying the first prompts of past merged sessions on the old and the new version; only added ACP agents with two switches on, not the built-in Claude Code, Codex or Gemini paths | aymankhan9/cloudly | apps/worker/src/trials.ts |
| Lessons recorded by the engine from failed steps, send-backs, escalations and every human answer | gfx-labs/jobshop | pkg/orchestration/control/learn.go |
| Automatic adoption of one narrow class of edits only after replaying retained problem and control cases, with a reverse trial to undo; planning-skill edits only and off by default | kabiro-org/kabiro | packages/conversation-domain/src/learning-comparison.ts; apps/kabiro/src/learning/automation-adoption.ts |
| A reflection that proposes instruction changes for a person to approve in the same PR | dsifry/metaswarm | README.md (README only) |
| Dream facts must quote the person's own statement; every memory change journaled with undo | milind-soni/openmausbot | server/memory-fact-checks.ts; server/memory-journal.ts |
| A host guard that replays an approved held action with its checks re-run | nanocoai/nanoclaw | src/guard/guard.ts |
| A leak audit and a two-distinct-task threshold before a learned lesson reaches a prompt | open-gitagent/gitagent | crates/learn/src/audit.rs |
| Memory statements tied to their source passages, corrections kept as their own cards, and an entity graph whose relations are dated and can end (full path needs an outside classifier) | 23blocks-os/ai-maestro | lib/cozo-schema-memory.ts; lib/memory/consolidate.ts |
| An offline replay set from past merged work with a sealed split and fixed gate rules the learner cannot change | dodaios/dodaios | dodaios/rsi/bench/model.py; dodaios/rsi/gate/rules.py |
| A new learned rule replayed against stored cases before it is enabled, switched off after two undos | wink-run/tokenbank | client/electron/guardian/rules.js |
| Typed memory items (fact, decision, lesson, open loop) with a status lifecycle, validity and expiry, recalled as an index plus changes | riba2534/happyclaw | src/memory-store.ts; container/agent-runner/prompts/memory-system.workspace.md |
| A dream run as a bounded plan whose memory and skill revisions carry the run's id and before text, with stale-write checks, yielding to new work (no approval; the personality it rewrites keeps no history) | vicotrbb/cubebot | apps/agent/src/engine/dream.rs; apps/orchestrator/migrations/0032_dreaming.sql; apps/orchestrator/migrations/0033_skills.sql |
| Memory proposals from a review of past transcripts committed on a branch with trailers Generated-By: Reflection and Agent-ID, merged only after validation | letta-ai/letta-code | src/agent/memory-worktree.ts |
| Escalation paths that route a waiting decision by level, team policy and working hours, with urgency, deferral and repeats, run by a replayable state machine | withhumanai/withhuman | routing/document.go |
| A learned instruction edit replayed on held-apart tasks mined from past sessions, with a split stable across nights so a task used for training never validates | microsoft/skillopt | skillopt_sleep/consolidate.py; skillopt_sleep/state.py |
| A proposed skill or instruction change compared on past steps by old and new harnesses, with a judge that never reads the builder's transcript. Replay requires a charter budget and requests three holdout tasks by default. A winning verdict requires at least six completed paired holdout tasks with the new harness at the current change head, plus more passed tasks or, at equal passes, at least a 10% reduction in mean cost or turns. Automatic merge initially permits no tier. The default sample therefore does not by itself establish replay-based promotion. | maycuatroi1/evo-agents | evo_agents/hub/curator/replay.py; evo_agents/hub/curator/judge.py; evo_agents/hub/curator/core.py |
| Each memory mapped to backing files and re-verified when never verified or when those files changed, with an oldest-first weekly pass; verification quality is unmeasured | cortexkit/magic-context | packages/plugin/src/features/magic-context/dreamer/verify-gate.ts |
| A retrospective that mines the moments the person corrected the agent and rejects lesson text with frustration phrases, raw quotes or dates | cortexkit/magic-context | packages/plugin/src/features/magic-context/dreamer/retrospective-learnings.ts |
| Regions of a document between protected markers that an agent's documentation edits may not change | cortexkit/magic-context | packages/plugin/src/features/magic-context/dreamer/protected-regions.ts |
| Auto-merge only for identical or conservatively normalised memories; near-duplicates, version changes and conflicts sent to review | orderye/memory-hub | crates/consolidation/src/policy.rs |
| Corrections and abstention archives refused when source/input digests changed; implemented reflection policy with job activation unconfirmed | hyperb1iss/sibyl | packages/python/sibyl-core/src/sibyl_core/services/automatic_reflection.py |
| Automatic lesson promotion separated from review routing through explicit scopes, source validity and exception reasons; local policy defaults do not prove job activation | hyperb1iss/sibyl | packages/python/sibyl-core/src/sibyl_core/services/memory_autonomy.py |
| Record a run below the harness and replay it offline, or fork it from a step onto another model. README only. | continuum-ai-corp/orcareplay | README.md (README only) |
| An overseer trained by a person's corrections: a dry-run period with a count of answered proposals, each correction stored as a scoped lesson with the person's exact words kept apart from the agent's reading, matching lessons injected as precedents, and a scan of past threads that proposes rules a person keeps or drops. | davidondrej/cloudroom | gui/plugins/director/src/learn.ts; gui/plugins/director/server.ts |
| Accept a learned rule only when every cited message was typed by the person, and derive stable identity so forgetting survives retries. | almeidagabriel01/t3code | apps/server/src/memory/MemorySummaryCommit.ts |
| With bot dreaming wired by default, gate consolidation on idle state, context and pending work; compact afterward only on supported Claude/Codex drivers. | d3labs-dev/t3code | apps/server/src/bots/BotDreaming.ts |
| With the checkpoint service installed, send an automated replay failure to an agent with the exact conflict dossier and recovery context. | lastobelus/lastcode | scripts/lastcode-checkpoint-supervisor.mjs |
| Keep bot-triggered turns from private memory and broader runtime authority, with replay and root-request delivery bounds. | Tanaykmr/t3code | apps/server/src/bots/BotChannelService.ts |

## pipelines shared by projects and named agents

| Idea | Project | Path |
|---|---|---|
| A portable pipeline format where each step names an agent profile (agent, model, mode, options), synced from a git directory | kdlbs/kandev | apps/backend/internal/workflow/models/export.go; docs/public/workflow-sync.md |
| A quorum over several reviewer verdicts on one step, with supersede history | kdlbs/kandev | apps/backend/internal/workflow/engine/quorum.go |
| Workflow inputs that are typed, refuse a launch when unresolved, and reach a command as variables or as a block marked as data, never interpolated | kenn-io/kata | docs/reference/cron.md |
| Pipeline steps bound to named agents and exported with those agents in one versioned file, with an import preview and a fall-back harness | alamops/agetor | src/shared/bundle.ts; src/shared/types.ts; docs/architecture/pipelines.md |
| Named workflow templates kept as YAML on the server and chosen per project | ForgeAILab/forge | crates/services/src/workflow/template_service.rs |
| A package that bundles pipelines, named agents, skills and MCP servers, pinned by git tag and checked by manifest digests and a trust status, as the unit projects share | maister-dev/maister | web/lib/packages/attach.ts; docs/flow-dsl.md; web/lib/config.schema.ts |
| Consensus of several agents as a declared pipeline step that synthesises or escalates to a person | maister-dev/maister | web/lib/flows/consensus-resolution.ts |
| A bundle layout for a team's agents with grants, workflows and schedules, with install records per part | lemma-work/lemma-platform | lemma-pod-bundle/lemma_pod_bundle/layout.py |
| A workflow run that must end in an evaluation that keeps the workflow or publishes a better version without weakening its goal criteria | christianreiss/codex-orchestrator | api/src/services/workflows/evaluation.ts |
| A team's skills, rules, agents and learnings in one git repository each teammate's harness pulls at session start | Tencent/teamai-cli | README only |
| Markers in a Markdown checklist that pause for a person, halt, or set the model per task | runmaestro/maestro | src/shared/autorunMarkers.ts |
| Runs keyed by subject with a conflict policy; gates with a recommended choice and a timeout | getpaseo/paseo | packages/workflows/src/ir.ts |
| A pipeline as a YAML statechart committed per repository, with a per-person layer serving every project on the machine: roles bound to agents with ceilings, rules guarded by outcomes, open findings and evidence, loops from review to fix, and round budgets that hand over to a person | harnessdesk/harnessdesk | packages/server/src/flow.ts; packages/server/src/flow-catalog.ts; packages/server/flows/fix-and-review.yml |
| A pipeline template as an immutable versioned DAG with typed inputs, a repository among them, prompts kept literal and filled values written only to a context file | mujacica/tade | packages/core/src/templates.ts |
| A workflow pack manifest and install receipt: tag, 40-character commit and each file's sha256, frozen per run | coleam00/archon | packages/plugin-manifest/src/index.ts |
| Shadow-first rollout: a new automated judgment records what it would have done beside the pipeline and acts only when a project switches it on; default shadows: off still runs the land-gate and link shadows, not every judgment | dynamous-community/archon-software-factory | .pack/pack.yaml (inputs land_gate, shadows, drain); CONTRIBUTING.md |
| A pipeline as a graph of agent, script, approval and sub-pipeline nodes with send-back to a chosen node and a rework limit | tencent/loopforge | internal/domain/workflow.go |
| Packs of agents, workflows and skills imported per project from a git URL and pinned by commit in a lock file | gastownhall/gascity | docs/reference/specs/pack-spec.md |
| A shared workflow installed into another repository with a source field and updated by a 3-way merge that keeps local edits | github/gh-aw | pkg/cli/add_command.go; pkg/cli/update_merge.go |
| A step schema: persona, policy, knowledge, instruction, output contract of named reports, permission mode, and rules judged on the reports | nrslib/takt | src/core/models/workflow-schemas.ts; src/core/workflow/status-judgment-phase.ts |
| Pipeline inheritance with steps inserted before or after a named step, and downstream pipelines started on merge | owainlewis/machinist | docs/designs/gates-and-triggers.md; internal/factory/factory.go |
| The Attractor DOT dialect for pipelines, checked before a run | fabro-sh/fabro (engine lithoscomputer/petri) | crates/attractor/FORMAT.md in lithoscomputer/petri |
| A circuit breaker that fails a run when the same failure signature repeats | fabro-sh/fabro | docs/public/execution/failures.mdx |
| Workflow definitions loaded in layers (built in, an operator folder, the repository's own folder) with extends, routed from forge webhooks with debounce | smithy-ai/smithy-ai | orchestrator/backend/src/main/java/dev/smithyai/orchestrator/runtime/definition/RepositoryWorkflowLoader.java |
| A pipeline as a YAML file with a named identity or provider on each node and the upstream nodes' declared artifacts as its inputs | half-island-box/agt | agt/sop/dsl.py |
| A registry of shared workflows in a git repository, run by name or tag | microsoft/conductor | README.md (README only) |
| Rollback edges that restore a checkpoint's variables under one attempt counter per run, and a running agent step taken over as a manual conversation that lands in the inbox | cocofhu/grasp | server/internal/engine/route.go; server/internal/engine/takeover.go |
| Declare required or advisory helpers and their start, checkpoint, completion or message engagement points. Execution and checkpoint enforcement are delegated to external AFM and were not run; helper profiles are not persistent cross-project employees. | qarium/goga | goga/pipeline/workflow/workflow_assistant.py |
| Peer protocols between named agents as skills: two-axis review of one frozen change, a hosted discussion with one response round | murray17/rovai-ai | skills/review-duo/SKILL.md; skills/campfire/SKILL.md |
| Check a pipeline's graph before it runs: stable error codes for unbounded loops, joins that cannot be satisfied and unknown step kinds, then admission passes that pin each model step | lithoscomputer/petri | crates/core/ir/src/validate.rs; engine-spec.md |
| A SQL-level contract (enqueue_workflow, send_message) that programs in any language can call | dbos-inc/dbos-transact-ts | src/sysdb_migrations/migration_runner.ts (crates/dbos/migrations/14_add_pgsql_client_functions.sql in the Rust SDK) |
| A template above named agents that shares instructions, tools and sub-agents, with the harness chosen per agent | kagent-dev/kagent | README only |
| Reusable pipeline templates as executable DAGs with human-task form nodes, compensation nodes and sub-workflows, run by projects on a schedule | escapeboy/agent-fleet-o | README only |
| Pipelines as numbered-version JSON graphs, with running executions kept on the version they started on and generated definitions validated before they start | conductor-oss/conductor | README only |
| After each run an agent keeps a note, a skill or a workflow for the next run, as a layer over Claude Code and Codex | Parcha-ai/agentrun | README only |
| A warm pool of ready environments that a claim adopts, with per-agent disks coming from the template so the claim stays warm. | kubernetes-sigs/agent-sandbox | extensions/controllers/sandboxwarmpool_controller.go; api/v1beta1/sandbox_types.go |
| Retire an idle ACP agent process after 60 seconds when it can reload its conversation and after 15 minutes when it cannot, marking the conversation lost. | smartcomputer-ai/lightspeed | crates/temporal-workflow/src/workflows/external/mod.rs |
| Derive review status from unresolved findings and require explicit evidence-backed refutation before removing a blocking finding. | codeseys-labs/t3factory | factory/workflows/lib/ledger.ts |
| Separate an agent’s writable repair checkout from the job holding push credentials, then validate the submitted bundle’s ancestry and protected paths before accepting it. | daniloskyrim/swarmcode | .github/workflows/agy-sync.yml |
| Advance pipeline steps automatically after explicit handoff and reject handoff while background work runs; provide a separate human Continue action to accept the last reply. | DIGIMONDO-GmbH/t3code | apps/server/src/pipelines/pipelineRunner.ts |
| Record revision feedback on an earlier pipeline step and rerun dependent later steps with the changed context. | DIGIMONDO-GmbH/t3code | apps/server/src/pipelines/pipelineRunner.ts |
| With Flow enabled, reject a definition containing unordered writable nodes on the same project unless both use worktrees or the continuation exemption applies; runtime concurrency remains untested. | nidao003/lunacode | apps/server/src/workflows/flow/FlowValidator.ts |
| With workflows enabled, bound loop edges and route an exhausted loop to a human gate. | nidao003/lunacode | apps/server/src/workflows/flow/FlowCompiler.ts |
| With handoff enabled, keep a thread’s child links and waits when replacing its provider session from a written handoff. | scuttletoby/t3code | apps/server/src/fork/handoff/HandoffService.ts |

## one backend, not several

| Idea | Project | Path |
|---|---|---|
| A PostgreSQL schema-owner role and a runtime role with data access only, and a validate mode that fingerprints the catalog before reading data | kenn-io/kata | docs/operations/postgres.md |
| An agent turn written as starting in the same transaction as the stage move, recovered after a crash by a marker or a baseline run id | apostpap/yardmaster | apps/server/src/engine/runs.ts |
| A run queue in one SQL function: one turn per session, a person's own turn ahead of background work, leases and preemption | yc-software/qm | db/schema.sql (claim_runs) |
| A store contract of five methods (ordered append, idempotent retry at a taken sequence number, writer lease ended by liveness, content-addressed blobs) and a replay check that must regenerate the log byte for byte | lithoscomputer/petri | crates/core/store/src/lib.rs; crates/core/engine/src/replay.rs |
| A versioned public event contract for runs, with replay from a position | lithoscomputer/petri | crates/core/execution/EVENTS.md |
| A step-output table (run id, step number, step name, output or error, child id) checked before a side effect is redone, with patch markers so code can change under running workflows | dbos-inc/dbos-transact-rust | crates/dbos/src/step.rs; crates/dbos/src/patch.rs; crates/dbos/migrations/1_initial_dbos_schema.sql |
| Queue limits by rate, partition and worker, changed at run time | dbos-inc/dbos-transact-ts | src/wfqueue.ts |
| A checkpoint per model message inside one agent turn, so a retried run continues mid-turn | earendil-works/absurd | docs/patterns/pi-ai-agent.md |
| Write-once events: the first payload for a name wins, so a wake-up cannot be overwritten | earendil-works/absurd | sql/absurd.sql |
| Each step of a flow as a job with its own logs, taken by Rust workers from a PostgreSQL queue by tag | windmill-labs/windmill | README only |

## keeping up with an upstream by having an agent fold in its updates

| Idea | Project | Path |
|---|---|---|
| Review carried to a rebased commit in a merge queue only with a passed check, unchanged tips, no current changed path outside the reviewed set and a carry budget, also after a code-conflict repair | ForgeAILab/forge | crates/services/src/integration_steps/settle.rs; crates/services/src/workflow/actions/carry.rs |
| Fixtures regenerated with an upstream tool's newest release every week and compared field by field (README only) | toruai/openspec-ui | README.md (README only) |
| Whether each carried patch has landed in the upstream trunk, found by replaying it (README only) | sjawhar/knives | README.md (README only) |
| A local fork of a shared package kept current with its upstream by a per-file 3-way merge with a divergence view | maister-dev/maister | web/lib/local-packages/sync-merge.ts |
| Ordered overlay repositories that layer tools, skills and prompts over an upstream without forking it | paradigmxyz/centaur | docs/pages/extend/overlay.mdx |
| An upstream followed by a checklist per pass, one box per upstream change, against a reference that is ported rather than merged | ahpio/ahpd | UPSTREAM.md; REFERENCE.md |
| T3 Code's server run headless as the harness runtime under a separate backend, its self-starting features off, with a fork log of the changes to re-port on each rebase | useagenthq/useagent | backend/src/engines/t3-provider-driver.ts; docs/operations/t3-upstream.md |
| A registry of the upstream text fragments the code matches, checked in each new harness package | k-k1/agent-fleet | deploy/local/cli-message-fragments.txt |
| Offer upstream role text with appended learned rules preserved, a preview of discarded edits and a human approval before applying a conflicted update. | hezo-ai/hezo | packages/server/src/services/role-prompt-sync.ts |
| A fork's missing upstream commits as a queue, each ported by an implementer, a reviewer that runs the checks and a verifier whose approval alone moves main (README only) | Githab-capibara/fs-rs | README.md |
| An OpenAI- and Anthropic-compatible gateway in the same server with per-user keys, encrypted upstream keys, per-model access and per-key usage | getnoyau/noyau | server/gateway-relay.js; server/gateway-store.js; server/gateway-routes.js |
| A review or approval kept across a rebase when git patch-id is unchanged | saadnvd1/agent-os | lib/orchestrator/patch.ts; lib/orchestrator/approval-carry.ts; lib/orchestrator/rebase.ts |
| The publisher's own test of which merged paths needed judgement, against git merge-tree, so a person reviews only those; checks the tree and rules, trusts the builder's test report, and treats regenerated files as requiring judgment | williamjaackson/forklift | packages/core/src/inspect.ts |
| The clean prefix of upstream landed before the commit that blocks, found by a binary search; assumes persistent blocking and does not guarantee the earliest blocked commit, although the landed prefix is tested | williamjaackson/forklift | packages/core/src/plan.ts |
| A per-commit ledger of upstream changes keyed by SHA, with a rewritten upstream reconciled by git patch-id | aryehlev/undrift | internal/engine/scan.go |
| Recorded deviations from upstream (reason, what to preserve, whether to sync behaviour or implementation) and the last decisions on the same files put into every agent brief | aryehlev/undrift | internal/memory/memory.go; internal/engine/context.go |
| An upstream merge loop: rule-kept paths, a sandboxed merge agent only on conflicts or failed checks, models tried in order, each submission checked mechanically, then a clean-sandbox verify | vibeci/vibeci | internal/resolve/job.go |
| Excluded upstream commits kept out of every later merge and recorded in commit trailers so the exclusion survives lost state | vibeci/vibeci | internal/resolve/exclude.go; internal/pipeline/exclusions.go |
| A per-modification intent file with Why, Invariants, Anchors and a dated History, with variants added per upstream range and never edited | brandonroberts/graft | docs/spec.md |
| A deterministic fit check before an agent is spent, run again after the agent as the only thing trusted | brandonroberts/graft | packages/core/src/sync.ts |
| A conflict branch made with git merge-tree and left with its markers as the agent's starting point, with the branch and conflicted files in a JSON hand-off | brandonroberts/graft | packages/adapters/fork/src/adapter.ts; packages/core/src/types.ts |
| An agent-run upstream update as a transaction: separate worktree, snapshot, migration gates, health check, rollback | nanocoai/nanoclaw | .claude/skills/update-nanoclaw/SKILL.md; docs/BRANCH-FORK-MAINTENANCE.md |
| Build-time patches to published ACP adapters pinned to the upstream bundle's SHA-256, so an adapter upgrade is a reviewed port | nuphos/nuphos | apps/runtime/image/claude-agent-acp/patch-adapter.mjs; apps/runtime/image/codex-acp/patch-adapter.mjs |
| One decision card per upstream log entry, pinned to a commit checked to be on upstream main (its published ADDENDA.md, not its code) | mattabate/life-distributable | ADDENDA.md; ops/schedule.json |
| A pinned upstream manifest with a read-only audit that flags upstream changes on a watch list | avids2/memorix | packages/memcode/pi-upstream.json; docs/PI_UPSTREAM.md |
| A read-only per-hunk check of non-merge upstream commits; a merged decision contradicted only for missing or partial hunks, under a trailer-based sync range | punit-dethe/tether | src/prove.rs |
| A decision file per upstream commit committed beside the code, with port and review records whose destinations must exist | punit-dethe/tether | src/decisions.rs |
| Failures of a merged result blamed by building the baseline and upstream trees too, so only failures the merge introduced block | punit-dethe/tether | src/verify.rs |
| A scheduled agent that bumps pinned harness versions by pull request, as a way to follow upstream harness releases. | kelos-dev/kelos | self-development (kelos-image-update) |
| A mapping of OpenAI-family usage fields across upstreams (cached tokens inside prompt tokens, OpenRouter cache writes, DeepSeek and Kimi fields). | kittors/CliRelay | internal/runtime/executor/usage_parsers.go |
| Quarantine upstream candidates and review sensitive changes against a divergence ledger before importing them. | 1001-ai/1001-code | scripts/sync-upstream.ts |
| Map copied client files to their upstream sources and include source changes in every upstream integration report. | 13kparkin/t3code | apps/board/scripts/upstream-mirrors.json |
| Escalate only failed integrations to an agent, with a bounded brief listing upstream commits that touch the carried patch paths. | 3mdistal/t3code | scripts/fork/sync.ts |
| Maintain each carried patch with its files, proving checks and the upstream PR that eventually replaces it. | 3mdistal/t3code | FORK.md |
| Keep fork-owned tables in a feature/version ledger separate from upstream numbered migrations. | adampeterhiggins/t3code | apps/server/src/threadTabs/schema.ts |
| Associate carried patches with upstream PR trailers and retire them explicitly once their upstream merge is in the integration target. | alb11747/t3code | fork/scripts/sync-upstream.sh |
| Bind candidate promotion to its full reviewed SHA, unchanged base and required ancestry instead of trusting a moving branch name. | alb11747/t3code | .github/workflows/fork-sync.yml |
| Map preserved fork features to named regression checks and rerun that map after each upstream merge. | amartuvshins0404/t3code | scripts/fork-features-check.ts |
| Keep fork schema migrations in an independent ledger while preserving the upstream migration list and migrating earlier fork entries out of it. | andrewcai8/t3code | apps/server/src/persistence/ForkMigrations.ts |
| Declare each allowed edit to upstream-owned files with an exact path and reason. | artembatutin/foredeck-t3code | scripts/fd/check-boundaries.ts |
| Snapshot selected file, registration, migration and workflow facts before upstream integration and compare them afterward with each intentional loss named. | ashutoshpw/t2code | scripts/check-rebase-safety.ts |
| Classify fork commits by whether they are local, intended for upstream, or temporary. | astraly-labs/campfire | docs/UPSTREAM.md |
| Keep upstream protocol assumptions in one adapter with an explicit list of source needles checked against a checkout. | audelgado/t3code.per | plugins/command-center/server/t3link.ts |
| Recompute an import’s merge tree in the push job before exposing its push credential. | averwastaken/t3code | .github/workflows/peeps-push.yml |
| Regenerate branding from substitutions that fail when upstream source no longer matches. | Axl47/annex | annex/rebrand.sh |
| Budget both per-file and total lines added to upstream files, with separate owned/generated path classes and CI rejection of unexpected changes. | codeseys-labs/t3factory | scripts/factory-seams.ts |
| Keep translation and desktop identity changes in overlays with drift checks instead of hand-editing many upstream files. | codeseys-labs/t3factory | factory/desktop/overlay.json |
| Build each fork release from a fresh upstream merge and file a conflict report, while clearly separating release contents from the maintained branch’s ancestry. | current/matter | .github/workflows/matter-nightly.yml |
| Record literal hook snippets with required occurrence counts so an upstream merge cannot silently delete a fork’s integration points. | daniloskyrim/swarmcode | scripts/agy/check-hooks.ts |
| Record each fork feature’s upstream integration symbols and the condition for replacing it with upstream’s implementation. | dascapytal1559/t3code | fork/README.md |
| Pin an upstream synchronization run to one commit and retain its journal so retries do not silently change target. | drenkas/sigma-t3 | scripts/sigma-upstream-sync.mjs |
| Keep a feature register naming upstream integration points and migration steps for retiring fork behavior when upstream supplies it. | drKreshel/t3code | FORK.md |
| Budget changed lines per upstream-owned file and detect both growth and a vanished fork mount. | e-kotov/t3code | scripts/fork-footprint-budget.py |
| Keep tripwires for assumptions a clean upstream merge could silently change. | e-kotov/t3code | apps/server/src/auth/forkSessionRenewal.tripwire.test.ts |
| Run integration guards from the pre-merge trusted commit so a repair checkout cannot silently rewrite the checks that judge it. | esveo/t3code | .github/scripts/fork-upstream-sync.sh |
| Fail CI when a fork package crosses an unlisted upstream import boundary or a changed fork file has no check owner. | filipgutica/t3code | scripts/workbench-isolation.ts |
| Register carried patches with upstream references and compare stable patch identities, while reporting when missing refs prevent a strong check. | hrygo/delegra | scripts/check-delegra-branch-policy.mjs |
| Record protected fork paths with invariants and classify every incoming upstream patch by overlap, redlines and whether it applies cleanly before assigning the port. | imetn/t4code | scripts/check-t4-upstream-audit.ts |
| Run fork migrations under their own history after untouched upstream migrations. | incognitojam/styal | apps/server/src/persistence/ForkMigrations.ts |
| Keep fork migrations in a separate ledger so upstream migration numbers remain unchanged. | jayleaton/ada | apps/server/src/persistence/Migrations/fork |
| Pin regression-test bodies and flag changes during an upstream merge for review. | jayleaton/ada | scripts/check-fork-guards.ts |
| Decode representative fork payloads with pinned upstream contracts and keep known incompatibilities explicit until repaired. | koreygambill/weavewing | apps/server/src/upstreamClientCompat.test.ts |
| Product flags that hide upstream features at a few hook points instead of deleting them, so a fork keeps upstream code intact and its merges stay small; the hooks are found again by one grep. | krl-gr/upcomputer | packages/shared/src/productFlags.ts |
| Group fork patches into ordered replay units and record when an upstream change retires a unit’s behavior. | lastobelus/lastcode | scripts/lastcode-carry-set.json |
| Bind every integration review to an exact tree and merge only after CI confirms the exact candidate head, retaining a resumable checkpoint manifest. | Nurozen/lecturn | .github/upstream-integration/run-batches.py |
| Maintain a resolution guide of fork-owned files, identity mappings and recurring feature collisions for every integration agent. | Nurozen/lecturn | .github/upstream-integration/RESOLUTION_GUIDE.md |
| Require every changed upstream path to appear in a reasoned seam list and compare that list with the merge-base diff in CI. | patroza/t3code | scripts/check-fork-seams.mjs |
| Reverify selective upstream batches at landing and require human review of the current head when protected or UI paths change. | ryoku-dev/hyakki | .github/scripts/upstream-fixes.cjs |
| After a repeated batch failure, propose half the fixes until one failing change can be held for manual port. | ryoku-dev/hyakki | .github/workflows/upstream-fixes.yml |
| Budget fork seams per upstream file and refuse unrecorded migration changes during an import. | scuttletoby/t3code | .github/scripts/fork-seam-check.cjs |
| When re-implementing part of an upstream instead of merging it, write one table row per function: upstream implementation at a pinned commit, own owner, difference, decision and acceptance test. | emanuele-web04/synara | docs/implementation/cloudflare-remote/UPSTREAM-COMPATIBILITY.md |
| A record of each upstream merge: the upstream commit taken, a table renumbering upstream migrations after the fork's, and a per-file conflict table giving the fork and upstream commits, a fork, upstream or combine decision and a reason. | tickernelz/wardmote | doc/upstream-sync/2026-10-11-conflicts.md |
| A check run in CI that lists every new occurrence of an upstream's product name after a merge, with an allowlist whose entries are grouped under classes that each state a reason. | tickernelz/wardmote | scripts/check-legacy-name.mjs |
| Keep a standing divergence entry per behavior with evidence, validation and retirement rules, beside an append-only upstream merge record. | Type-Delta/t3code | FORK.md |
| Track adopted upstream PR heads; drop entries once merged into a followed target, and stop on closed-unmerged PRs, untracked target branches or conflicts. | Yarden-zamir/t3code | scripts/fork-adopted-prs.ts |
| Reject fork migration IDs absent from upstream’s current registry. | Yarden-zamir/t3code | scripts/fork-check-migrations.ts |

## How it was measured

An idea is named from the code of a project that was cloned and read, not run, or, where its row
says so, from a README. The method and what it leaves open are in [the survey's own
account](orchestration-landscape.md#how-it-was-measured) and [its
limits](orchestration-landscape.md#not-established).
