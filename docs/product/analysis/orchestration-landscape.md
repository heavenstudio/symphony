# Other open-source projects for orchestrating agents

**Kandev and Codeg come first for a possible full product trial within the original smaller shortlist.**
Both describe their own product and show representative screens: Kandev’s
[workflow description](https://github.com/kdlbs/kandev/blob/fe894ee24ad8d618abf1e4696d776da65fab226e/README.md) accompanies a
[board with stages and cards](https://github.com/kdlbs/kandev/blob/fe894ee24ad8d618abf1e4696d776da65fab226e/docs/screenshots/kanban.png);
Codeg’s [product description](https://github.com/spacering-net/codeg/blob/0f2731fc7a6a23f8a092a24e6c0623777689480f/README.md) accompanies its
[agent picker and mobile workspace](https://github.com/spacering-net/codeg/blob/0f2731fc7a6a23f8a092a24e6c0623777689480f/docs/images/workspace-light.png).
The December 3 survey recorded 1,213 and 4,811 stars respectively, signals of adoption rather than a
minimum requirement or current measurements.

Hold almeidagabriel01/t3code for source ideas until a fork-specific demonstration is available. It has
its own [assistants guide](https://github.com/almeidagabriel01/t3code/blob/e768e949e2c26abf7dabf8fe2271086cb98a8f87/docs/user/assistants.md), but its
[README points to upstream releases](https://github.com/almeidagabriel01/t3code/blob/e768e949e2c26abf7dabf8fe2271086cb98a8f87/README.md#desktop-app)
and its [desktop marketing picture](https://github.com/almeidagabriel01/t3code/blob/e768e949e2c26abf7dabf8fe2271086cb98a8f87/apps/marketing/src/assets/app-desktop.webp) matches upstream.
Keep Codecast conditional on line-level review and attribution being a priority: its distinct
[attribution screen](https://github.com/codecast-sh/codecast/blob/fc28442ac344f352f825e9a02a1bddd1125d2096/docs/screenshots/blame.png)
uses the [documented Acme fixture without a backend](https://github.com/codecast-sh/codecast/blob/fc28442ac344f352f825e9a02a1bddd1125d2096/docs/screenshots/CAPTURE.md), not a product trial.

t3o remains ideas-only. Its [README describes the eight-stage board](https://github.com/brentkelly/t3o/blob/624701c1ebeceace9fec81913d198e6b2dd1b3a7/README.md#L20-L43),
but the hero is inherited from T3 Code and the separate
[board picture](https://github.com/brentkelly/t3o/blob/624701c1ebeceace9fec81913d198e6b2dd1b3a7/.plans/prototype/screenshots/01-ci-board.png)
is explicitly a [design prototype](https://github.com/brentkelly/t3o/blob/624701c1ebeceace9fec81913d198e6b2dd1b3a7/docs/t3o/prototype-sync.md#L1-L5).
Its board implementation still supplies source ideas; the December 3 survey recorded zero stars for
both Almeida and t3o. These priorities commission no trial.

The December 3 source survey nominated nine projects because each could combine two of the four products’ strengths in one
backend. [almeidagabriel01/t3code](orchestration-landscape-forks.md#almeidagabriel01t3code-evaluate-in-full) joins coding sessions to named assistants and rules, [kdlbs/kandev](orchestration-landscape-boards.md#kdlbskandev-evaluate-in-full)
joins a board and harness workbench, and [spacering-net/codeg](orchestration-landscape-sessions.md#spacering-netcodeg-evaluate-in-full) joins a Rust session backend to assistants
with versioned memory. [codecast-sh/codecast](orchestration-landscape-companies.md#codecast-shcodecast-evaluate-in-full) ties coding sessions to decisions about a changed file,
[ForgeAILab/forge](orchestration-landscape-boards.md#forgeailabforge-evaluate-in-full) combines a Rust task server with review carried across a rebase, and
[maycuatroi1/evo-agents](orchestration-landscape-memory.md#maycuatroi1evo-agents-evaluate-in-full) combines a team hub with named agents and reviewable memory. [goat-si/goat](orchestration-landscape-sessions.md#goat-sigoat-evaluate-in-full) adds
scoped, revisioned bot memory, [daniloskyrim/swarmcode](orchestration-landscape-forks.md#daniloskyrimswarmcode-evaluate-in-full) combines a swarm and bounded bot memory, and
[rohit3a/t3code](orchestration-landscape-forks.md#rohit3at3code-evaluate-in-full) binds a bot’s actions to delegation and app grants. The [broader list](#rivals-for-one-part) includes these nine
and 27 alternatives for a single part.

For an individual design, read [beautifulrem/tower](orchestration-landscape-boards.md#beautifulremtower-read-for-ideas) for checking an agent’s acceptance evidence against a
clean revision, [huacnlee/noop](orchestration-landscape-named-agents.md#huacnleenoop-read-for-ideas) for deciding when a named agent may gain autonomy, and [brentkelly/t3o](orchestration-landscape-forks.md#brentkellyt3o-read-for-ideas) for
connecting work on a board card to the turns that incurred its cost. Thin wrappers, unbuilt integration
plans and README-only promises give little reason to commission a full evaluation.

The updated 2026-12-03 catalogue lists 1,812 distinct repositories in nine families. It chose 305 for
source reading where the README or other evidence suggested a concrete answer to an owner need, or
where an important claim needed checking. Each reading received a second check. The other 1,507 rows
carry the README evidence label. They are leads. No surveyed program was installed, built or run.

The three T3 Code forks can contribute code inside a compatible T3 Code fork after adapting their
stores and contracts. The independent Go, Convex, Rust and Python applications would be alternative
backends or sources of designs. None was shown to drop into the one server. Forge’s persistence-free
check-runner parsers are a bounded code candidate for Rust. Goat’s renamed contracts and Codeg’s shared
application state make even their similarly placed features substantial ports.

| What the product needs | Outside the four | Reference among the four |
|---|---|---|
| Task board | [brentkelly/t3o](orchestration-landscape-forks.md#brentkellyt3o-read-for-ideas), [kdlbs/kandev](orchestration-landscape-boards.md#kdlbskandev-evaluate-in-full), [kenn-io/kata](orchestration-landscape-boards.md#kenn-iokata-read-for-ideas), [madeinorbit/podium](orchestration-landscape-sessions.md#madeinorbitpodium-read-for-ideas) | Symphony |
| Decision record | [almeidagabriel01/t3code](orchestration-landscape-forks.md#almeidagabriel01t3code-evaluate-in-full), [rvdbreemen/adr-kit](orchestration-landscape-memory.md#rvdbreemenadr-kit-read-for-ideas), [vggg/barony](orchestration-landscape-companies.md#vgggbarony-read-for-ideas), [latand/delegatus](orchestration-landscape-boards.md#latanddelegatus-read-for-ideas) | Symphony |
| Decisions for a person | [almeidagabriel01/t3code](orchestration-landscape-forks.md#almeidagabriel01t3code-evaluate-in-full), [drKreshel/t3code](orchestration-landscape-forks.md#drkreshelt3code-read-for-ideas), [jacksondr5/j5code](orchestration-landscape-forks.md#jacksondr5j5code-read-for-ideas), [coleam00/archon](orchestration-landscape-factories.md#coleam00archon-read-for-ideas), [backnotprop/plannotator](orchestration-landscape-memory.md#backnotpropplannotator-read-for-ideas), [madeinorbit/podium](orchestration-landscape-sessions.md#madeinorbitpodium-read-for-ideas) | Paperclip |
| Document navigation | [ashutoshpw/t2code](orchestration-landscape-forks.md#ashutoshpwt2code-read-for-ideas), [sherwinvishesh/clara](orchestration-landscape-boards.md#sherwinvisheshclara-read-for-ideas), [changkun/wallfacer](orchestration-landscape-factories.md#changkunwallfacer-read-for-ideas), [maycuatroi1/evo-agents](orchestration-landscape-memory.md#maycuatroi1evo-agents-evaluate-in-full) | Symphony |
| Chat and diffs | [13kparkin/t3code](orchestration-landscape-forks.md#13kparkint3code-read-for-ideas), [ashakirzianov/pult](orchestration-landscape-forks.md#ashakirzianovpult-read-for-ideas), [omnigent-ai/omnigent](orchestration-landscape-sessions.md#omnigent-aiomnigent-read-for-ideas), [madeinorbit/podium](orchestration-landscape-sessions.md#madeinorbitpodium-read-for-ideas), [spacering-net/codeg](orchestration-landscape-sessions.md#spacering-netcodeg-evaluate-in-full) | T3 Code |
| Several harnesses | [artembatutin/foredeck-t3code](orchestration-landscape-forks.md#artembatutinforedeck-t3code-read-for-ideas), [omnigent-ai/omnigent](orchestration-landscape-sessions.md#omnigent-aiomnigent-read-for-ideas), [kdlbs/kandev](orchestration-landscape-boards.md#kdlbskandev-evaluate-in-full), [murray17/rovai-ai](orchestration-landscape-named-agents.md#murray17rovai-ai-read-for-ideas) | Paperclip |
| Desktop app | [undertone0809/rudder](orchestration-landscape-forks.md#undertone0809rudder-read-for-ideas), [intent-hq/intent](orchestration-landscape-sessions.md#intent-hqintent-read-for-ideas), [spacering-net/codeg](orchestration-landscape-sessions.md#spacering-netcodeg-evaluate-in-full), [harnessdesk/harnessdesk](orchestration-landscape-sessions.md#harnessdeskharnessdesk-read-for-ideas) | T3 Code |
| Settings | [imlukef/cue](orchestration-landscape-forks.md#imlukefcue-read-for-ideas), [krl-gr/upcomputer](orchestration-landscape-forks.md#krl-grupcomputer-read-for-ideas), [farion1231/cc-switch](orchestration-landscape-sessions.md#farion1231cc-switch-read-for-ideas), [christianreiss/codex-orchestrator](orchestration-landscape-companies.md#christianreisscodex-orchestrator-read-for-ideas), [JakeSelby/model-citizen](orchestration-landscape-companies.md#jakeselbymodel-citizen-read-for-ideas) | T3 Code |
| Named agents and roles | [daniloskyrim/swarmcode](orchestration-landscape-forks.md#daniloskyrimswarmcode-evaluate-in-full), [rohit3a/t3code](orchestration-landscape-forks.md#rohit3at3code-evaluate-in-full), [murray17/rovai-ai](orchestration-landscape-named-agents.md#murray17rovai-ai-read-for-ideas), [atemaguer/supertag](orchestration-landscape-named-agents.md#atemaguersupertag-read-for-ideas), [chorus-aidlc/chorus](orchestration-landscape-companies.md#chorus-aidlcchorus-read-for-ideas) | Paperclip |
| People on one instance | [jacksondr5/j5code](orchestration-landscape-forks.md#jacksondr5j5code-read-for-ideas), [VictorMinemu/open-collaborative-ai-workspace](orchestration-landscape-companies.md#victorminemuopen-collaborative-ai-workspace-read-for-ideas), [lemma-work/lemma-platform](orchestration-landscape-companies.md#lemma-worklemma-platform-read-for-ideas), [yc-software/qm](orchestration-landscape-companies.md#yc-softwareqm-read-for-ideas) | Paperclip |
| Task tokens and cost | [brentkelly/t3o](orchestration-landscape-forks.md#brentkellyt3o-read-for-ideas), [kittors/CliRelay](orchestration-landscape-cloud.md#kittorsclirelay-read-for-ideas), [ENTERPILOT/GoModel](orchestration-landscape-cloud.md#enterpilotgomodel-read-for-ideas), [BlueprintLabIO/restless-core](orchestration-landscape-companies.md#blueprintlabiorestless-core-read-for-ideas) | Paperclip |
| Cloud infrastructure | [hrygo/delegra](orchestration-landscape-forks.md#hrygodelegra-read-for-ideas), [kdlbs/kandev](orchestration-landscape-boards.md#kdlbskandev-evaluate-in-full), [paradigmxyz/centaur](orchestration-landscape-companies.md#paradigmxyzcentaur-read-for-ideas), [kelos-dev/kelos](orchestration-landscape-cloud.md#kelos-devkelos-read-for-ideas) | Paperclip |
| Memory, rules and lessons | [almeidagabriel01/t3code](orchestration-landscape-forks.md#almeidagabriel01t3code-evaluate-in-full), [ScriptedAlchemy/t3code](orchestration-landscape-forks.md#scriptedalchemyt3code-read-for-ideas), [akitaonrails/ai-memory](orchestration-landscape-memory.md#akitaonrailsai-memory-read-for-ideas), [orderye/memory-hub](orchestration-landscape-memory.md#orderyememory-hub-read-for-ideas), [maycuatroi1/evo-agents](orchestration-landscape-memory.md#maycuatroi1evo-agents-evaluate-in-full) | Orkas comes closest. No complete four-part lifecycle was found among the four. |
| Reviewing past work | [codeseys-labs/t3factory](orchestration-landscape-forks.md#codeseys-labst3factory-read-for-ideas), [tencent/loopforge](orchestration-landscape-factories.md#tencentloopforge-read-for-ideas), [microsoft/skillopt](orchestration-landscape-memory.md#microsoftskillopt-read-for-ideas), [tencent/skillhone](orchestration-landscape-memory.md#tencentskillhone-read-for-ideas) | Symphony |
| Shared pipelines | [DIGIMONDO-GmbH/t3code](orchestration-landscape-forks.md#digimondo-gmbht3code-read-for-ideas), [nrslib/takt](orchestration-landscape-factories.md#nrslibtakt-read-for-ideas), [madeinorbit/podium](orchestration-landscape-sessions.md#madeinorbitpodium-read-for-ideas), [mujacica/tade](orchestration-landscape-sessions.md#mujacicatade-read-for-ideas) | Paperclip |
| One backend | [9thlevelsoftware/legioncode](orchestration-landscape-forks.md#9thlevelsoftwarelegioncode-read-for-ideas), [intent-hq/intent](orchestration-landscape-sessions.md#intent-hqintent-read-for-ideas), [madeinorbit/podium](orchestration-landscape-sessions.md#madeinorbitpodium-read-for-ideas), [pioneerdotai/pioneer](orchestration-landscape-sessions.md#pioneerdotaipioneer-read-for-ideas) | Symphony |
| Agent-led upstream updates | [esveo/t3code](orchestration-landscape-forks.md#esveot3code-read-for-ideas), [williamjaackson/forklift](orchestration-landscape-factories.md#williamjaacksonforklift-read-for-ideas), [vibeci/vibeci](orchestration-landscape-factories.md#vibecivibeci-read-for-ideas), [brandonroberts/graft](orchestration-landscape-factories.md#brandonrobertsgraft-read-for-ideas) | Symphony |

Refused searches, lower-ranked topic results, projects on other hosts and projects using different
terminology leave gaps in the [search coverage](#not-established).

## The field by family

The following comparisons describe the public evidence held at the 2026-12-03 close. The accounts
distinguish what was found in code from a README lead.

**Boards for coding agents.** The Symphony assigns work, records evidence and gates delivery. T3 Code
starts from a project and a thread. Orkas starts from agents and their workspaces. Paperclip checks
issues out to named agents in a company. Of 186 projects, 25 were read in code. [beautifulrem/tower](orchestration-landscape-boards.md#beautifulremtower-read-for-ideas)
repeats acceptance checks in a fresh checkout. [kdlbs/kandev](orchestration-landscape-boards.md#kdlbskandev-evaluate-in-full) puts work through a configurable board with
harnesses and review. [Boards for coding agents](orchestration-landscape-boards.md)

**Company control planes.** Paperclip supplies the closest baseline here through company membership,
issues, agents and budgets. The Symphony assigns powers within each board. Orkas gives named agents
their own environment. A T3 Code session provides a thread and a device connection. Of 147 projects, 31
were read in code. [yet-another-ai/deskfleet](orchestration-landscape-companies.md#yet-another-aideskfleet-read-for-ideas) records who steers a conversation before acting on it.
[hezo-ai/hezo](orchestration-landscape-companies.md#hezo-aihezo-read-for-ideas) proposes updates when an agent’s role template changes. [Company control planes](orchestration-landscape-companies.md)

**Desktop apps and session managers.** T3 Code brings the active conversation and diff together. The
Symphony keeps board agents in terminals, Orkas centres the desktop on agents, and Paperclip keeps the
authoritative issue and run on its server. Of 297 projects, 38 were read in code. [musterhq/muster-code](orchestration-landscape-sessions.md#musterhqmuster-code-read-for-ideas)
connects a local checkout and outbox to a Paperclip issue. [zenstaff/zenstaff](orchestration-landscape-sessions.md#zenstaffzenstaff-read-for-ideas) can route Claude’s memory
to a company directory. Its optional governance hub is a separate service.
[Desktop apps and session managers](orchestration-landscape-sessions.md)

**Factories, specifications and pipelines.** The Symphony supplies evidence-gated delivery, T3 Code
supplies coding sessions, Orkas supplies reusable agent work, and Paperclip ties a run to a company
issue and budget. Of 238 projects, 33 were read in code. [williamjaackson/forklift](orchestration-landscape-factories.md#williamjaacksonforklift-read-for-ideas) recomputes which
merge paths require judgment. [mechemsi/agentickode](orchestration-landscape-factories.md#mechemsiagentickode-skip) describes human approval in its README, but the
source has no worker path that puts a run into the required waiting state.
[Factories, specifications and pipelines](orchestration-landscape-factories.md)

**Personal and named agents.** Orkas gives a named agent an ongoing identity. Paperclip places it
within a company. In the Symphony a role is staffed for a task. A T3 Code thread carries a
conversation. Of 142 projects, 30 were read in code. [huacnlee/noop](orchestration-landscape-named-agents.md#huacnleenoop-read-for-ideas) compares a shadow answer with a
person’s subsequent decision. [zooid-ai/zooid](orchestration-landscape-named-agents.md#zooid-aizooid-read-for-ideas) shows the distinction between matching an approval request
and checking who answered it. [Personal and named agents](orchestration-landscape-named-agents.md)

**Memory, decisions and approval.** The Symphony commits rules and records owner decisions. T3 Code
retains thread events, Orkas scopes agent memory, and Paperclip stores issue, approval and run records.
Of 262 projects, 37 were read in code. [hyperb1iss/sibyl](orchestration-landscape-memory.md#hyperb1isssibyl-read-for-ideas) rechecks the basis for a proposed memory
change. [h-a-forster/ruleproof](orchestration-landscape-memory.md#h-a-forsterruleproof-read-for-ideas) publishes its own check of whether a claimed test run actually occurred.
Its checker found none of the eight cases identified by the independent judge.
[Memory, decisions and approval](orchestration-landscape-memory.md)

**General frameworks.** The four already run work on a Symphony board, in a T3 Code session, through an
Orkas agent or on a Paperclip issue. A framework can still change how the application resumes a task
across a deployment. Of 102 projects, 11 were read in code. [kludex/pgtask](orchestration-landscape-frameworks.md#kludexpgtask-read-for-ideas) makes worker eligibility
depend on handler version. [vercel/ai](orchestration-landscape-frameworks.md#vercelai-read-for-ideas) exposes a placeholder credential through one sandbox integration.
Another adapter can receive the real key. [General agent frameworks and workflow engines](orchestration-landscape-frameworks.md)

**Cloud runtimes and cost.** Paperclip has company accounts and budgets. The Symphony hosts boards and
measures agent work. T3 Code exposes a server to its clients. Orkas is organised around an agent
workspace. Of 208 projects, 18 were read in code. [kittors/CliRelay](orchestration-landscape-cloud.md#kittorsclirelay-read-for-ideas) reserves estimated spend for
admitted calls. [kubernetes-sigs/agent-sandbox](orchestration-landscape-cloud.md#kubernetes-sigsagent-sandbox-read-for-ideas) lets a claim adopt a waiting sandbox under specified
conditions. [Cloud runtimes, sandboxes and cost](orchestration-landscape-cloud.md)

**Forks of the compared systems.** Of 230 rows, 190 fork T3 Code, 39 fork Paperclip and one forks
Orkas. The Symphony supplies the board, evidence and delivery reference in these comparisons. The
source readings cover 76 T3 Code forks and six Paperclip forks. [brentkelly/t3o](orchestration-landscape-forks.md#brentkellyt3o-read-for-ideas) links board cards and
costs to T3 Code turns, [9thlevelsoftware/legioncode](orchestration-landscape-forks.md#9thlevelsoftwarelegioncode-read-for-ideas) adds a Rust runtime with fallback, and
[ashakirzianov/pult](orchestration-landscape-forks.md#ashakirzianovpult-read-for-ideas) exposes a shelf of threads and replies to installed extensions. The other 148
entries have README evidence. One is the Orkas fork [AeyeOps/Orkas](orchestration-landscape-forks.md#worth-a-look-or-a-watch), held as a lead on adding harnesses.
[Forks of the compared systems](orchestration-landscape-forks.md)

## Each need and who serves it best

The opening names each reference and the four-system baseline. This table gives the mechanism worth
reading and links to the separate fork ranking. The readings are dated to the 2026-12-03 survey close.
First place among forks answers a narrower question than the comparison across all nine families. The
fork comparison identifies ties explicitly. Several names in the cross-family column can also provide
complementary parts of the same need.

| Need | Other family references and what they add | Leading forks and what remains open |
|---|---|---|
| Task board | [kdlbs/kandev](orchestration-landscape-boards.md#kdlbskandev-evaluate-in-full), [kenn-io/kata](orchestration-landscape-boards.md#kenn-iokata-read-for-ideas), [madeinorbit/podium](orchestration-landscape-sessions.md#madeinorbitpodium-read-for-ideas). Kandev combines a staged board, chat and diffs under a Go server. Kata uses leases to reconcile separate machines’ boards. Podium can test a merge-train commit and keep the delivery receipt. | [brentkelly/t3o](orchestration-landscape-forks.md#brentkellyt3o-read-for-ideas). Its SQLite board stores stages, dependencies, worktrees and executors. A dependency can stop ordinary work from starting. A person starting a merge repair has an exception. The Symphony also requires independent assessment and evidence stamps. [Fork comparison](orchestration-landscape-forks.md#1-a-task-board-for-agents) |
| Decision record | [rvdbreemen/adr-kit](orchestration-landscape-memory.md#rvdbreemenadr-kit-read-for-ideas), [vggg/barony](orchestration-landscape-companies.md#vgggbarony-read-for-ideas), [latand/delegatus](orchestration-landscape-boards.md#latanddelegatus-read-for-ideas). ADR Kit finds the governing decision for an edited path. Barony keeps signed review verdicts in Git, while Delegatus records who answered, with delegated answers disabled by default. | [almeidagabriel01/t3code](orchestration-landscape-forks.md#almeidagabriel01t3code-evaluate-in-full). It keeps options, the recommendation, expiry and delivery in SQLite, then routes an answer by its decision identifier. The Symphony additionally anchors the decision in a versioned document. [Fork comparison](orchestration-landscape-forks.md#2-a-record-of-decisions) |
| Decisions for a person | [coleam00/archon](orchestration-landscape-factories.md#coleam00archon-read-for-ideas), [backnotprop/plannotator](orchestration-landscape-memory.md#backnotpropplannotator-read-for-ideas), [madeinorbit/podium](orchestration-landscape-sessions.md#madeinorbitpodium-read-for-ideas). Archon can branch on the selected option, Plannotator can wake the requesting session and Podium can preserve an ask from a terminal. Archon’s legacy route also accepts a missing recommendation without an explanation. | [almeidagabriel01/t3code](orchestration-landscape-forks.md#almeidagabriel01t3code-evaluate-in-full), [drKreshel/t3code](orchestration-landscape-forks.md#drkreshelt3code-read-for-ideas), [jacksondr5/j5code](orchestration-landscape-forks.md#jacksondr5j5code-read-for-ideas). All three preserve an ask and route the reply. The first tracks delivery and mirrors provider approvals, the second can reject an ambiguous subject, and the third checks who may reply across servers. Paperclip’s attention feed also covers budget, join and recovery actions. [Fork comparison](orchestration-landscape-forks.md#3-a-queue-of-decisions-for-a-person) |
| Document navigation | [sherwinvishesh/clara](orchestration-landscape-boards.md#sherwinvisheshclara-read-for-ideas), [changkun/wallfacer](orchestration-landscape-factories.md#changkunwallfacer-read-for-ideas), [maycuatroi1/evo-agents](orchestration-landscape-memory.md#maycuatroi1evo-agents-evaluate-in-full). Clara builds context from versioned tickets, Wallfacer flags specifications whose listed source changed, and Evo Agents can link passages to a code symbol and commit. | [ashutoshpw/t2code](orchestration-landscape-forks.md#ashutoshpwt2code-read-for-ideas). Optional Spaces stores pages, typed databases and comments in SQLite and can dispatch a comment to a thread. The Symphony can open routed documents on a branch and take the reader to its review cards. [Fork comparison](orchestration-landscape-forks.md#4-navigating-documents) |
| Chat and diffs | [omnigent-ai/omnigent](orchestration-landscape-sessions.md#omnigent-aiomnigent-read-for-ideas), [madeinorbit/podium](orchestration-landscape-sessions.md#madeinorbitpodium-read-for-ideas), [spacering-net/codeg](orchestration-landscape-sessions.md#spacering-netcodeg-evaluate-in-full). Omnigent offers chat over a live terminal with takeover. Podium can collect numbered questions from a session, and Codeg gives ACP sessions file diffs and a three-pane merge editor. | [13kparkin/t3code](orchestration-landscape-forks.md#13kparkint3code-read-for-ideas), [ashakirzianov/pult](orchestration-landscape-forks.md#ashakirzianovpult-read-for-ideas). The separate board client brings T3 Code’s thread projections and review diffs together. Pult opens server-backed diffs in its workbench, while two history methods lack implementations. Neither reading establishes full parity with T3 Code’s client. [Fork comparison](orchestration-landscape-forks.md#5-a-good-chat-and-thread-interface-and-a-good-view-of-the-diff) |
| Several harnesses | [omnigent-ai/omnigent](orchestration-landscape-sessions.md#omnigent-aiomnigent-read-for-ideas), [kdlbs/kandev](orchestration-landscape-boards.md#kdlbskandev-evaluate-in-full), [murray17/rovai-ai](orchestration-landscape-named-agents.md#murray17rovai-ai-read-for-ideas). Omnigent wraps the vendors’ terminal interfaces, Kandev configures a harness per board step and Rovai binds an installed harness to a persistent teammate. An adapter entry leaves credentials, interaction and parity to check. | [artembatutin/foredeck-t3code](orchestration-landscape-forks.md#artembatutinforedeck-t3code-read-for-ideas). It offers a local Devin CLI adapter using ACP and an optional Devin Cloud adapter with remote session IDs and spending caps. Cloud approval remains in Devin. Local attachments have no established transfer path. [Fork comparison](orchestration-landscape-forks.md#6-direct-support-for-several-harnesses) |
| Desktop app | [intent-hq/intent](orchestration-landscape-sessions.md#intent-hqintent-read-for-ideas), [spacering-net/codeg](orchestration-landscape-sessions.md#spacering-netcodeg-evaluate-in-full), [harnessdesk/harnessdesk](orchestration-landscape-sessions.md#harnessdeskharnessdesk-read-for-ideas). Intent puts an Electron client over a headless Rust daemon. Codeg packages its Rust backend in Tauri, and Harnessdesk provides a macOS Electron client with local workflow state. | [undertone0809/rudder](orchestration-landscape-forks.md#undertone0809rudder-read-for-ideas). Its Electron window starts a local server and loads the web UI. Normal packaged builds require a hosted Rudder account. The survey did not start a package on any operating system. [Fork comparison](orchestration-landscape-forks.md#7-a-desktop-app) |
| Settings | [farion1231/cc-switch](orchestration-landscape-sessions.md#farion1231cc-switch-read-for-ideas), [christianreiss/codex-orchestrator](orchestration-landscape-companies.md#christianreisscodex-orchestrator-read-for-ideas), [JakeSelby/model-citizen](orchestration-landscape-companies.md#jakeselbymodel-citizen-read-for-ideas). CC Switch tracks which fields it owns in harness configuration, Codex Orchestrator distributes settings while preserving user keys, and Model Citizen journals the settings it wrote so they can be restored. | [imlukef/cue](orchestration-landscape-forks.md#imlukefcue-read-for-ideas), [krl-gr/upcomputer](orchestration-landscape-forks.md#krl-grupcomputer-read-for-ideas). Both preserve local edits when distributing instruction changes. Cue tracks per-install answers. UpComputer also revisions global and project instructions and guards reverts. T3 Code itself already supplies scope selection, inheritance and settings search. [Fork comparison](orchestration-landscape-forks.md#8-settings) |
| Named agents and roles | [murray17/rovai-ai](orchestration-landscape-named-agents.md#murray17rovai-ai-read-for-ideas), [atemaguer/supertag](orchestration-landscape-named-agents.md#atemaguersupertag-read-for-ideas), [chorus-aidlc/chorus](orchestration-landscape-companies.md#chorus-aidlcchorus-read-for-ideas). Rovai keeps teammates for one owner across projects. Supertag separates a lasting agent configuration from the authority of a claimed run, and Chorus stores a persona and permissions on a company agent. | [daniloskyrim/swarmcode](orchestration-landscape-forks.md#daniloskyrimswarmcode-evaluate-in-full), [rohit3a/t3code](orchestration-landscape-forks.md#rohit3at3code-evaluate-in-full). Both give named bots instructions, project assignments and app grants. SwarmCode checks an explicitly selected project when assignments exist. The other uses the first assignment or a scratch project. Neither source reading establishes that the agent’s shell obeys app grants. [Fork comparison](orchestration-landscape-forks.md#9-agents-used-by-role-and-named-agents-with-their-own-instructions-and-permissions-across-projects) |
| People on one instance | [VictorMinemu/open-collaborative-ai-workspace](orchestration-landscape-companies.md#victorminemuopen-collaborative-ai-workspace-read-for-ideas), [lemma-work/lemma-platform](orchestration-landscape-companies.md#lemma-worklemma-platform-read-for-ideas), [yc-software/qm](orchestration-landscape-companies.md#yc-softwareqm-read-for-ideas). Open Collaborative AI Workspace limits a queued prompt to its sender’s rights. Lemma intersects the caller’s and agent’s grants, while QM restricts a shared room to material its members may all see. | [jacksondr5/j5code](orchestration-landscape-forks.md#jacksondr5j5code-read-for-ideas). It narrows existing device sessions when a person’s grant shrinks and can propagate added access live. Enrollment in J5 Connect is required. Isolation between people was not exercised. [Fork comparison](orchestration-landscape-forks.md#10-several-people-using-one-instance) |
| Task tokens and cost | [kittors/CliRelay](orchestration-landscape-cloud.md#kittorsclirelay-read-for-ideas), [ENTERPILOT/GoModel](orchestration-landscape-cloud.md#enterpilotgomodel-read-for-ideas), [BlueprintLabIO/restless-core](orchestration-landscape-companies.md#blueprintlabiorestless-core-read-for-ideas). CliRelay can reserve expected spend for a gateway key. GoModel can attach a task label to a model call and Restless Core links metered usage to a work item and attempt. Routed calls cover only the traffic that reaches the meter. | [brentkelly/t3o](orchestration-landscape-forks.md#brentkellyt3o-read-for-ideas). Completed turns map to a card or step and are counted once. Model prices and optional overrides produce estimated dollars. The measured pricing path does not receive a provider charge. Paperclip separately records cost status and budget effects. [Fork comparison](orchestration-landscape-forks.md#11-counting-tokens-and-cost-for-each-task) |
| Cloud infrastructure | [kdlbs/kandev](orchestration-landscape-boards.md#kdlbskandev-evaluate-in-full), [paradigmxyz/centaur](orchestration-landscape-companies.md#paradigmxyzcentaur-read-for-ideas), [kelos-dev/kelos](orchestration-landscape-cloud.md#kelos-devkelos-read-for-ideas). Kandev can place work on cloud executors, Centaur places a conversation in a Kubernetes sandbox and Kelos runs task agents as Kubernetes Jobs. These are source accounts. They provide no comparative operating cost. | [hrygo/delegra](orchestration-landscape-forks.md#hrygodelegra-read-for-ideas). Its Kubernetes definitions cover migration, ingress, RBAC and the gateway. The operator still has to configure images, policies and credentials. Availability and tenant isolation require a deployment trial. [Fork comparison](orchestration-landscape-forks.md#12-running-on-cloud-infrastructure) |
| Memory, rules and lessons | [akitaonrails/ai-memory](orchestration-landscape-memory.md#akitaonrailsai-memory-read-for-ideas), [orderye/memory-hub](orchestration-landscape-memory.md#orderyememory-hub-read-for-ideas), [maycuatroi1/evo-agents](orchestration-landscape-memory.md#maycuatroi1evo-agents-evaluate-in-full). AI Memory ages episodes independently of rules and decisions. Memory Hub excludes superseded facts from normal retrieval, and Evo Agents can replay a proposed learned change against recorded work when its charter funds replay. It requests three tasks by default. A win needs at least six completed holdout pairs with the changed harness at the current head. The [LangMem README](orchestration-landscape-memory.md#known-from-the-readme) describes a memory extraction and prompt-refinement API that can use any storage system, alongside native LangGraph tools. Its background manager extracts, consolidates and updates knowledge in that design. The survey did not check its persistence, review gates, retention or coding-harness integration. | [almeidagabriel01/t3code](orchestration-landscape-forks.md#almeidagabriel01t3code-evaluate-in-full), [ScriptedAlchemy/t3code](orchestration-landscape-forks.md#scriptedalchemyt3code-read-for-ideas). The first stores scoped facts and rules and requires evidence from a person’s message for a standing rule. The second can curate eligible cited facts automatically and retire them. Neither provides the complete sequence from episode to reviewed lesson. [Fork comparison](orchestration-landscape-forks.md#13-a-memory-layer-with-decisions-rules-episodes-and-lessons) |
| Reviewing past work | [tencent/loopforge](orchestration-landscape-factories.md#tencentloopforge-read-for-ideas), [microsoft/skillopt](orchestration-landscape-memory.md#microsoftskillopt-read-for-ideas), [tencent/skillhone](orchestration-landscape-memory.md#tencentskillhone-read-for-ideas). LoopForge can replay changed instructions on historical inputs with no linked repository. The current workflow may contain agent and approval nodes. Replay refuses Git or merge-request work and script, command or sub-pipeline nodes. Evolution is off until enabled for that pipeline. The survey did not run a replay or canary. SkillOpt replays held-apart past tasks to test instruction edits, while SkillHone pins a reproduction test and checks a held-out set. The [LangMem README](orchestration-landscape-memory.md#known-from-the-readme) describes background extraction, consolidation, knowledge updates and prompt refinement. Whether it reviews closed coding tasks, runs on a schedule or by default, requires proposed lessons to be approved, or tests changed instructions on later work remains unverified. | [codeseys-labs/t3factory](orchestration-landscape-forks.md#codeseys-labst3factory-read-for-ideas). A recurring scan compares paused runs and runs stopped in the past seven days. Repeated reasons can file a deduplicated backlog task. They do not start a repair. The Symphony can file a broader review after a configured number of closed tasks. [Fork comparison](orchestration-landscape-forks.md#14-dreaming-tasks-that-review-past-work) |
| Shared pipelines | [nrslib/takt](orchestration-landscape-factories.md#nrslibtakt-read-for-ideas), [madeinorbit/podium](orchestration-landscape-sessions.md#madeinorbitpodium-read-for-ideas), [mujacica/tade](orchestration-landscape-sessions.md#mujacicatade-read-for-ideas). Takt composes steps from reusable prompt and policy components, Podium can bind a Markdown workflow step to an agent profile, and Tade runs a versioned template with the repository as an input. | [DIGIMONDO-GmbH/t3code](orchestration-landscape-forks.md#digimondo-gmbht3code-read-for-ideas). Saved server-wide steps instantiate a project run in native threads. A handoff advances the run and a person may accept a waiting step. A pipeline role does not itself give the step a persistent, named agent. [Fork comparison](orchestration-landscape-forks.md#15-pipelines-shared-by-projects-and-named-agents) |
| One backend | [intent-hq/intent](orchestration-landscape-sessions.md#intent-hqintent-read-for-ideas), [madeinorbit/podium](orchestration-landscape-sessions.md#madeinorbitpodium-read-for-ideas), [pioneerdotai/pioneer](orchestration-landscape-sessions.md#pioneerdotaipioneer-read-for-ideas). Intent uses a Rust daemon with SQLite, Podium one TypeScript backend with SQLite or PostgreSQL, and Pioneer a Rust gateway with PostgreSQL. Their source accounts do not establish a backend capable of replacing both products. | [9thlevelsoftware/legioncode](orchestration-landscape-forks.md#9thlevelsoftwarelegioncode-read-for-ideas). A Rust runtime can serve the desktop and the CLI can hand work back to Node. Source and the separate four-call client experiment below leave replacement of the whole runtime unproved. [Fork comparison](orchestration-landscape-forks.md#16-one-backend-not-several) |
| Agent-led upstream updates | [williamjaackson/forklift](orchestration-landscape-factories.md#williamjaacksonforklift-read-for-ideas), [vibeci/vibeci](orchestration-landscape-factories.md#vibecivibeci-read-for-ideas), [brandonroberts/graft](orchestration-landscape-factories.md#brandonrobertsgraft-read-for-ideas). Forklift rechecks conflicted paths from Git objects, VibeCI separately reviews lines written by the merge agent, and Graft checks whether a local patch still fits before invoking an agent. | [esveo/t3code](orchestration-landscape-forks.md#esveot3code-read-for-ideas). A weekly job can ask a credentialed agent to merge upstream, check fixed guards and retry within a bound. The source gives no estimate of how often it succeeds or what downstream behavior survives. [Fork comparison](orchestration-landscape-forks.md#17-keeping-up-with-an-upstream-by-having-an-agent-fold-in-its-updates) |



## Projects that could be evaluated in full

A full evaluation of a project would inspect the architecture and defaults, trace how the feature
reaches a person, and exercise it with bounded trials. To qualify as a rival for a part, a project
had to do that part’s job at comparable depth, with a difference from the system it would replace
working by default or through a documented setting. Only six differences counted: the single backend
and its language, several people on one instance, incorporating upstream updates, multiple harnesses,
cost per task and cloud operation. The narrower reading asks whether it adds a capability the four do
not have, or offers a single backend for two of their strengths at comparable depth. Either reading
also admits a mechanism absent from the four when it runs by default or has a documented way to enable
it, and its value depends on operation over time, with other people, under load or at a measurable
cost. A format, snippet or design that can be taken from a source reading needs no such trial. A source
reading can identify such a trial without predicting its outcome.

Of 46 candidates with three votes each, nine reached the narrow threshold and 36 reached the broad
threshold. Each narrow candidate appears on both lists. Each of the 36 broad candidates received three
affirmative votes. Six narrow candidates received three, and three received two. All 24 affirmative
narrow votes on the nine were marked borderline. Each credited two existing strengths combined in one
backend. None credited a capability absent from the four. Across all 27 narrow votes on those nine,
including the three negative votes, 26 were borderline. No vote admitted a candidate through the
separate mechanism test.

The counts beside each case give support on the narrow and broad readings respectively. A borderline
count says how many of the three marked their own judgment borderline, including anyone who voted
against. It does not change a vote.

### almeidagabriel01/t3code

[almeidagabriel01/t3code](orchestration-landscape-forks.md#almeidagabriel01t3code-evaluate-in-full) received 3/3 and 3/3, with 3 and 0 borderline. Keeps T3 Code sessions and an
Orkas-like layer for named assistants and scoped rules on one normal host. It also ties eligible turns
to task cost. Partial or unknown usage can leave cost unpriced. The source does not establish
assistant-specific learning or Orkas-style reflection. Optional sandbox servers are separate. Can one
assistant retain the right facts, provenance and permissions across two projects, and can the host
account for an unlinked child turn? [Projects and named agents](projects-sessions-agents.md#product-concept-model)

### codecast-sh/codecast

[codecast-sh/codecast](orchestration-landscape-companies.md#codecast-shcodecast-evaluate-in-full) received 3/3 and 3/3, with 3 and 0 borderline. Combines a shared coding-session
client with path-linked decisions, documents and role-earned authority under Convex. The managed CLI
launch path bypasses harness approval prompts by default. Organisation authority is opt-in. Git-backed
review and Symphony's independent evidence stamps are absent. A linked session can be counted in full
on several tasks. Can a decision made by the right person survive concurrent edits, govern the intended
diff and retain a trustworthy cost trail? [Web client](../../engineering/analysis/merge-client.md#merge-client-base)

### daniloskyrim/swarmcode

[daniloskyrim/swarmcode](orchestration-landscape-forks.md#daniloskyrimswarmcode-evaluate-in-full) received 2/3 and 3/3, with 3 and 0 borderline. Keeps T3 Code sessions alongside
persistent bots, app grants and bounded memory in one server. It also has a two-upstream update
procedure. Two counted the bot subsystem as comparable to Orkas. One required richer reflection. Repair
requires credentials. The counted grant checks do not establish shell containment. Do two bots keep
their project boundaries during real tool use, and what survives a conflicting upstream update?
[Projects and named agents](projects-sessions-agents.md#product-concept-model)

### ForgeAILab/forge

[ForgeAILab/forge](orchestration-landscape-boards.md#forgeailabforge-evaluate-in-full) received 2/3 and 3/3, with 2 and 1 borderline. A Rust work server combines reviewed
task delivery with team execution, role, remote-worker and accounting facilities. Two counted
sufficient depth across the two grounds. One found the company/remote and decision coverage too thin.
The README describes single-user operation and the default bind is loopback. Money budgets and Git
document review remain incomplete. Can separate users carry review over a rebase, reject a stale
finding and charge each remote attempt exactly once under the documented configuration? [Backend](../../engineering/analysis/merge-one-backend.md#merge-backend)

### goat-si/goat

[goat-si/goat](orchestration-landscape-sessions.md#goat-sigoat-evaluate-in-full) received 3/3 and 3/3, with 3 and 3 borderline. A T3-derived session server also owns named
bots, scoped and revisioned memory, source-checked compaction and fleet claims. Memory access needs a
ready policy and enabled grants. Fleet execution needs configuration. The survey did not demonstrate
stock-client compatibility or the complete Orkas memory model. Can a fleet recover an uncertain launch
without duplication, and can a memory promotion preserve scope when its sources change?
[Projects and named agents](projects-sessions-agents.md#product-concept-model)

### kdlbs/kandev

[kdlbs/kandev](orchestration-landscape-boards.md#kdlbskandev-evaluate-in-full) received 3/3 and 3/3, with 3 and 0 borderline. One Go backend joins a coding workbench and
per-turn diffs to a board, harness execution, team configuration and task-related cost. The documented
settings enable authentication and experimental Office and team features. They do not isolate the host
filesystem or agent credentials per user. The coordinator and learning loop are off in shipped
production profiles. The portable pipeline is not Symphony’s evidence contract. Can two people carry
the same task through harness execution, reviewer quorum and a priced turn without breaking board
authority or delivery evidence? [Backend](../../engineering/analysis/merge-one-backend.md#merge-backend)

### maycuatroi1/evo-agents

[maycuatroi1/evo-agents](orchestration-landscape-memory.md#maycuatroi1evo-agents-evaluate-in-full) received 3/3 and 3/3, with 3 and 0 borderline. One Python hub joins people,
workers and costs to named profiles and memory. It links document passages to code and can replay
proposed changes when a charter funds replay. The default request is three holdout tasks. A win
needs at least six completed pairs with the proposed harness at the change head and a better result.
The charter initially permits automatic merge for no tier. GitHub sign-in needs a configured OAuth application, secrets and a public URL. The
board/runtime and privacy paths were sampled. The extra graph CLI is separate and the replay policy
alone is readable as an idea. Can two people enforce passage-level access while a worker replays a
learned change against its cited code and reports its cost? [Projects and named agents](projects-sessions-agents.md#product-concept-model)

### rohit3a/t3code

[rohit3a/t3code](orchestration-landscape-forks.md#rohit3at3code-evaluate-in-full) received 2/3 and 3/3, with 3 and 0 borderline. A T3 Code runtime also stores named bots,
lineage-bound ownership and small model-free memory updates. Two counted this as a second ground. One
found the reflection and learning too shallow. The fork tracks releases, has no native mobile bot
screen and an updater can warn on a missing reference. Can delegation and app grants keep the same
named assistant within its project across a release update and a new session? [Projects and named agents](projects-sessions-agents.md#product-concept-model)

### spacering-net/codeg

[spacering-net/codeg](orchestration-landscape-sessions.md#spacering-netcodeg-evaluate-in-full) received 3/3 and 3/3, with 3 and 0 borderline. A Rust session backend also owns
named assistants with versioned memory, undoable changes and scheduled consolidation. Its harness
permission cards can forward a request. The reading did not establish independent project and tool
grants per assistant, shell containment or independent user accounts. Optional account use and
consolidation were not exercised. Can two named assistants act only within their respective grants, and
can the Rust clients undo an incorrect memory change while preserving its source turn?
[Projects and named agents](projects-sessions-agents.md#product-concept-model)

### Rivals for one part

A three-vote broad majority supports every entry below. Each row names the feature already available
among the four, the conditional choice that makes the rival relevant, and the additional question for a
trial. The Archon factory pack accompanies its engine and has no separate ballot. The Harnessdesk
project is hosted on GitLab.

| Rival | Narrow and broad support | Borderline, narrow and broad | Existing alternative | When the extra trial would matter |
|---|---|---|---|---|
| [13kparkin/t3code](orchestration-landscape-forks.md#13kparkint3code-read-for-ideas) | 0/3 and 3/3 | 1 and 3 | The Symphony imports downstream changes with assessment. T3 Code already supplies the session engine. | If the client decision favors keeping T3 Code, can the separate board client, copied-file map and allowed-path checks survive the same upstream changes with fewer edits? Its board skills live in another checkout. [Upstream changes](../../engineering/analysis/merge-upstream-tracking.md#merge-fork-holding) |
| [9thlevelsoftware/legioncode](orchestration-landscape-forks.md#9thlevelsoftwarelegioncode-read-for-ideas) | 1/3 and 3/3 | 3 and 2 | The Symphony has a Rust application server. T3 Code has the coding-session protocol. | If keeping Rust is decisive, can an unchanged client complete writes, turns and approvals without Node? The dispatcher matches 257 of 267 method labels and includes fixed replies. [Backend](../../engineering/analysis/merge-one-backend.md#merge-backend) |
| [agentes-chat/agentes-chat](orchestration-landscape-named-agents.md#agentes-chatagentes-chat-read-for-ideas) | 1/3 and 3/3 | 2 and 1 | Orkas has named-agent memory. Paperclip has multiple human members and grants. | If cross-project assistants must serve several people, do audience scoping and reversible agent-proposed memory changes protect two people's work during concurrent use? [Projects and named agents](projects-sessions-agents.md#product-concept-model) |
| [coleam00/archon](orchestration-landscape-factories.md#coleam00archon-read-for-ideas) | 0/3 and 3/3 | 0 and 3 | The Symphony already combines board records and workflow delivery under a Rust backend. | If replacing its workflow runtime is open, do pinned packs and answers that select the next stage preserve delivery evidence? The legacy engine can accept a null recommendation without a reason. The factory companion documents mandatory policy reading on its shared ask route, referenced by 13 of 23 command prompts. [Backend](../../engineering/analysis/merge-one-backend.md#merge-backend) |
| [artembatutin/foredeck-t3code](orchestration-landscape-forks.md#artembatutinforedeck-t3code-read-for-ideas) | 0/3 and 3/3 | 0 and 3 | T3 Code supplies the coding runtime. The Symphony already delivers assessed upstream imports tied to the reviewed head. | If carrying a T3 Code fork, can the configured Factory’s clean-tree receipt, reviewed prompt configuration and upstream checks survive a head change without honoring stale approval? [Upstream changes](../../engineering/analysis/merge-upstream-tracking.md#merge-fork-holding) |
| [ashutoshpw/t2code](orchestration-landscape-forks.md#ashutoshpwt2code-read-for-ideas) | 0/3 and 3/3 | 0 and 2 | T3 Code supplies sessions. The Symphony already serves documents and has an upstream import procedure. | If the client should host documents, can optional Spaces, comment-to-thread dispatch and the manual update guard survive upstream changes without losing its registrations or data? [Web client](../../engineering/analysis/merge-client.md#merge-client-base) |
| [atemaguer/supertag](orchestration-landscape-named-agents.md#atemaguersupertag-read-for-ideas) | 0/3 and 3/3 | 0 and 3 | Orkas has persistent named agents. Paperclip’s TypeScript company server handles multiple members and per-run authority. | If assistants must move between workers, can a revisioned Tag, claimed attempt and enrolled host preserve a person's authority across projects? Native memory and hosts require setup. [Projects and named agents](projects-sessions-agents.md#product-concept-model) |
| [block/buzz](orchestration-landscape-companies.md#blockbuzz-read-for-ideas) | 0/3 and 3/3 | 0 and 3 | Paperclip has company membership. T3 Code has coding conversations and limited thread sharing. | If several people should direct a shared conversation, can Buzz’s channel membership and attested messages carry the correct actor? Its default ACP service accepts its owner's input. Broader prompting requires an allowlist or an explicit open mode. [Web client](../../engineering/analysis/merge-client.md#merge-client-base) |
| [brentkelly/t3o](orchestration-landscape-forks.md#brentkellyt3o-read-for-ideas) | 0/3 and 3/3 | 3 and 0 | The Symphony and Paperclip already count usage against tasks. T3 Code owns interactive turns. | If the board is ported into T3 Code, can linked and delegated threads account for a card through retries and mixed-task sessions? The board uses model-rate estimates and ordinary unattended automation starts disabled. [Backend](../../engineering/analysis/merge-one-backend.md#merge-backend) |
| [codeseys-labs/t3factory](orchestration-landscape-forks.md#codeseys-labst3factory-read-for-ideas) | 0/3 and 3/3 | 0 and 1 | T3 Code supplies the workflow runtime. The Symphony already imports upstream and requires evidence to land. | If Factory delivery belongs in the T3 fork, do per-file line limits and disprovable findings reduce carry while preserving the work gates? Workflows and their pack need enabling, and displayed blockers need not prevent starts. [Upstream changes](../../engineering/analysis/merge-upstream-tracking.md#merge-fork-holding) |
| [esveo/t3code](orchestration-landscape-forks.md#esveot3code-read-for-ideas) | 0/3 and 3/3 | 0 and 0 | The Symphony can deliver assessed upstream imports. T3 Code supplies the retained session engine. | If downstream changes must follow T3 Code, will its weekly credentialed agent, fixed checks and draft retry path preserve conflicting local behavior over several updates? [Upstream changes](../../engineering/analysis/merge-upstream-tracking.md#merge-fork-holding) |
| [GoogleCloudPlatform/scion](orchestration-landscape-companies.md#googlecloudplatformscion-read-for-ideas) | 0/3 and 3/3 | 0 and 3 | Paperclip supplies deployment definitions and a company runtime. The Symphony has one Rust application server. Scion splits its Go hub from runtime brokers. | If remote agent execution becomes a product requirement, can the Go hub and brokers maintain the approver’s authority across a cloud run? Approved commands and interpreted decisions need configuration. [Paperclip fusion](paperclip-evaluation.md#paperclip-fusion) |
| [harnessdesk/harnessdesk](orchestration-landscape-sessions.md#harnessdeskharnessdesk-read-for-ideas) | 0/3 and 3/3 | 0 and 3 | T3 Code provides a desktop workbench. The Symphony and Paperclip supply per-task accounting. | If the desktop must expose task attribution during local work, can default Goal/Seat receipts reconcile known costs without treating ambiguous values as zero? Intake budgets must be armed and optional comparison YAML supplies no default task cost. [Desktop app](merge-desktop.md#merge-desktop-app) |
| [hrygo/delegra](orchestration-landscape-forks.md#hrygodelegra-read-for-ideas) | 0/3 and 3/3 | 0 and 1 | Paperclip owns company agents and deployment. The Symphony assesses downstream imports. | If adopting a Paperclip-derived component, do its patch ledger and deployment checks keep employee-private expert records scoped across an update? Some missing references only warn. No cluster rollout was observed. [Paperclip fusion](paperclip-evaluation.md#paperclip-fusion) |
| [hyperb1iss/sibyl](orchestration-landscape-memory.md#hyperb1isssibyl-read-for-ideas) | 0/3 and 3/3 | 0 and 3 | Orkas already recalls scoped memories. Paperclip has shared company access. | If multiple people may promote learned rules, can Sibyl reject a stale evidence snapshot or an unauthorized correction during a concurrent change? Background activation and live isolation remain unmeasured. [Lesson storage](../../workflow/analysis/memory-layer.md#memory-lesson-home) |
| [intent-hq/intent](orchestration-landscape-sessions.md#intent-hqintent-read-for-ideas) | 0/3 and 3/3 | 0 and 0 | T3 Code runs a coding-session server. The Symphony supplies one Rust server for many projects. | If one Rust server is preferred, can intentd’s SQLite stores, code sessions and spec tasks serve the desired clients without giving up board or review guarantees? [Backend](../../engineering/analysis/merge-one-backend.md#merge-backend) |
| [jacksondr5/j5code](orchestration-landscape-forks.md#jacksondr5j5code-read-for-ideas) | 0/3 and 3/3 | 0 and 0 | T3 Code has paired clients and guest threads. Paperclip has people and company grants. | If the client must support independent people, does revoking a J5 grant narrow existing sessions and live events across two devices? Connect enrollment is required. [Web client](../../engineering/analysis/merge-client.md#merge-client-base) |
| [k-k1/agent-fleet](orchestration-landscape-companies.md#k-k1agent-fleet-read-for-ideas) | 0/3 and 3/3 | 0 and 3 | T3 Code has a coding-session client. Paperclip admits multiple independent members. | If shared agent sessions become a client requirement, can the fleet preserve member identity and handoff when a CLI changes? A recipient's writes to a shared session are proposals requiring the owner's approval. [Web client](../../engineering/analysis/merge-client.md#merge-client-base) |
| [latand/delegatus](orchestration-landscape-boards.md#latanddelegatus-read-for-ideas) | 0/3 and 3/3 | 0 and 3 | The Symphony supplies a board/runtime and Paperclip supplies company membership. T3 Code supplies coding sessions. | If an assistant can answer for its owner, can an optional install-wide delegate honor the person's scope and preserve the explanation for each answer across projects? [Projects and named agents](projects-sessions-agents.md#product-concept-model) |
| [tencent/loopforge](orchestration-landscape-factories.md#tencentloopforge-read-for-ideas) | 0/3 and 3/3 | 1 and 3 | Paperclip’s TypeScript application server owns company work. The Symphony already files dreams and runs measured instruction experiments. | If a Go server could replace Paperclip’s TypeScript server, do LoopForge’s optional trials improve instructions on comparable work without a linked repository? Replay admits agent and approval nodes, excludes Git and merge-request workflows and cannot replay scripts or sub-pipelines. The canary and rollback were not exercised. [Lesson storage](../../workflow/analysis/memory-layer.md#memory-lesson-home) |
| [madeinorbit/podium](orchestration-landscape-sessions.md#madeinorbitpodium-read-for-ideas) | 0/3 and 3/3 | 1 and 1 | T3 Code supplies interactive coding sessions. Paperclip has multi-person issues and accounting. | If sessions should be anchored to work, can one issue retain a terminal ask, its answer, attributed usage and an integration-commit receipt through a retry and a second person's intervention? [Projects and named agents](projects-sessions-agents.md#product-concept-model) |
| [musterhq/muster-code](orchestration-landscape-sessions.md#musterhqmuster-code-read-for-ideas) | 0/3 and 3/3 | 1 and 3 | T3 Code supplies local coding sessions. Paperclip has issue checkout, members and cost records. | If a Paperclip-style server is retained, can the desktop's lease and outbox safely hand a local change back after disconnection, without treating an incomplete test or coincident user action as approval? [Paperclip fusion](paperclip-evaluation.md#paperclip-fusion) |
| [nodelike/sikemux](orchestration-landscape-sessions.md#nodelikesikemux-read-for-ideas) | 0/3 and 3/3 | 0 and 0 | T3 Code has a session backend. The Symphony provides one application server in Rust. | If the desktop should keep a local Rust coding core, can it maintain recoverable sessions while the team service is unavailable? The separate TypeScript accounts service precludes counting the whole product as one backend. [Backend](../../engineering/analysis/merge-one-backend.md#merge-backend) |
| [omnigent-ai/omnigent](orchestration-landscape-sessions.md#omnigent-aiomnigent-read-for-ideas) | 0/3 and 3/3 | 0 and 0 | T3 Code supplies coding sessions and guest proposals. Paperclip has independently signed-in people. | If two people need to edit a live terminal session, do documented authentication and explicit read/edit/manage grants survive takeover, reconnect and revocation? The CLI defaults to a local SQLite chat database. [Web client](../../engineering/analysis/merge-client.md#merge-client-base) [Default chat database](https://github.com/omnigent-ai/omnigent/blob/77f2bcdf4458dea34bd52fc22d7d3e2071d9b268/omnigent/cli.py#L1309) |
| [milind-soni/openmausbot](orchestration-landscape-named-agents.md#milind-soniopenmausbot-read-for-ideas) | 0/3 and 3/3 | 0 and 0 | Orkas has persistent named agents. Paperclip provides a server and documented cloud deployment. | If a shared assistant must run in the team's cloud, do the named-bot server and audience rules preserve identity and evidence while credentials or sessions rotate? External team administration is a separate service. [Projects and named agents](projects-sessions-agents.md#product-concept-model) |
| [ryoku-dev/hyakki](orchestration-landscape-forks.md#ryoku-devhyakki-read-for-ideas) | 0/3 and 3/3 | 1 and 3 | T3 Code supplies the coding runtime. The Symphony already imports upstream changes. | If only selected fixes should be carried, does the scheduled intake preserve local behavior when its exact-head review fails and the batch is split? Hosted execution was not observed. [Upstream changes](../../engineering/analysis/merge-upstream-tracking.md#merge-fork-holding) |
| [yet-another-ai/deskfleet](orchestration-landscape-companies.md#yet-another-aideskfleet-read-for-ideas) | 0/3 and 3/3 | 0 and 3 | T3 Code supplies sessions and guest proposals. Paperclip supplies member identity and shared issues. | If several people can steer one live coding session, does journaling the actor before applying a command preserve authorization and ordering across device failure and reconnection? [Web client](../../engineering/analysis/merge-client.md#merge-client-base) |

### Raised without a majority

| Candidate | Narrow and broad support | Borderline, narrow and broad | Reason |
|---|---|---|---|
| [ashakirzianov/pult](orchestration-landscape-forks.md#ashakirzianovpult-read-for-ideas) | 0/3 and 0/3 | 0 and 3 | The shelf and replies are useful designs. The documented upstream procedure depends on tooling outside the inspected mirror. |
| [DIGIMONDO-GmbH/t3code](orchestration-landscape-forks.md#digimondo-gmbht3code-read-for-ideas) | 0/3 and 0/3 | 0 and 0 | Native-thread pipelines and handoffs extend T3 Code’s existing workflow ground. They do not by themselves add one of the named replacement properties. |
| [drKreshel/t3code](orchestration-landscape-forks.md#drkreshelt3code-read-for-ideas) | 0/3 and 0/3 | 0 and 3 | The durable ask queue extends an existing capability, and the manual upstream procedure supplied no implemented import path sufficient for these votes. |
| [fnodotdev/fno](orchestration-landscape-boards.md#fnodotdevfno-read-for-ideas) | 0/3 and 1/3 | 0 and 1 | One vote accepted its terminal coordination runtime. Two found that an opt-in ruling-delivery mechanism and its other components did not establish comparable replacement depth. |
| [imlukef/cue](orchestration-landscape-forks.md#imlukefcue-read-for-ideas) | 0/3 and 0/3 | 0 and 3 | Persistent instruction updates can be taken as a format. A written merge procedure and branding checks did not demonstrate a source-integration service. |
| [krl-gr/upcomputer](orchestration-landscape-forks.md#krl-grupcomputer-read-for-ideas) | 0/3 and 1/3 | 0 and 3 | One vote admitted its practiced import and branding helpers. Two found the implemented support too thin for replacing a part. This threshold remains debatable beside Cue. |
| [nrslib/takt](orchestration-landscape-factories.md#nrslibtakt-read-for-ideas) | 0/3 and 1/3 | 0 and 3 | One vote accepted the multi-harness runtime and documented step cost. Two found insufficient board or session depth for that replacement. |
| [ScriptedAlchemy/t3code](orchestration-landscape-forks.md#scriptedalchemyt3code-read-for-ideas) | 0/3 and 0/3 | 2 and 3 | Cited and curated project memory is substantial. Its migration reconciler does not import the upstream product, and model role pools do not establish independent agent identities. |
| [the-open-engine/zeroshot](orchestration-landscape-factories.md#the-open-enginezeroshot-read-for-ideas) | 0/3 and 1/3 | 0 and 2 | One vote accepted the execution graph. Two found it too thin to replace T3 Code’s coding-session experience. The reusable verifier can be read separately. |
| [undertone0809/rudder](orchestration-landscape-forks.md#undertone0809rudder-read-for-ideas) | 0/3 and 0/3 | 0 and 1 | Member and project checks are implemented, but the remaining Node API, partial Rust foundation and incomplete transports leave the qualifying backend replacement unestablished. |

## What they bear on

### A single backend and the shape of its client

The [backend decision](../../engineering/analysis/merge-one-backend.md#merge-backend) asks whether to port the Symphony into T3 Code’s TypeScript server, reimplement T3
Code contracts in Rust, run two servers together or keep the products separate. At the 2026-12-03
survey close, [9thlevelsoftware/legioncode](orchestration-landscape-forks.md#9thlevelsoftwarelegioncode-read-for-ideas) gave a concrete example of the second route. The source of
its Rust dispatchers contains 257 of 267 exact T3 Code method names at the upstream comparison
revision, including 33 of 34 stream methods. Those are dispatcher labels.

Of the 224 matching unary names, at least 47 return a fixed literal, including 43 success values and
four errors. The branch for listing issues supplies an empty list. In another branch a thread
projection queries the database. Some pull-request operations call the external GitHub command. The
study did not classify each remaining handler. [Issue dispatcher](https://github.com/9thLevelSoftware/legioncode/blob/6678f169a044229f30bb833f4bc8db12ab2a133a/rust/crates/legion-cli/src/serve/rpc/scm_issues.rs#L23) · [Thread projection](https://github.com/9thLevelSoftware/legioncode/blob/6678f169a044229f30bb833f4bc8db12ab2a133a/rust/crates/legion-cli/src/serve/rpc/orchestration.rs#L148)

The desktop can select a built Rust runtime and retains a Node fallback. This count excludes HTTP
endpoints and MCP tools. It does not tell us how many upstream client operations finish with the
required data, events and errors. [Frozen T3 Code RPC contract](https://github.com/pingdotgg/t3code/blob/ec128fa4f92a51b7485e94b8590a009c87b4b2f3/packages/contracts/src/rpc.ts#L2589)

The separate Symphony trial put an unmodified T3 Code client in front of a Rust stub. Four read-only
methods with invented data produced three successful loads. A wrong-typed field or missing required key
made the tested snapshot fail in all three attempts for each defect. LegionCode broadens the source
evidence for a Rust implementation. The inspected source paths are linked from the fork account. The
stub establishes one client path under test. Neither establishes end-to-end behavior for edits, agent
turns, approvals or sign-in. The staged-port recommendation remains supported on the existing evidence.
[Backend experiment and alternatives](../../engineering/analysis/merge-one-backend.md#the-choice)

The [web-client decision](../../engineering/analysis/merge-client.md#merge-client-base) concerns whole pages. At the 2026-12-03 cutoff, [ashakirzianov/pult](orchestration-landscape-forks.md#ashakirzianovpult-read-for-ideas) defined an
interface for installed extensions for shelf rows, schema-defined turns and replies. An inbox can use
that vocabulary. Its bundled server plugin also has a serving hook, and its separate workbench has a
distinct editor extension host. The workbench and installed plugin interface serve different clients.
Neither establishes that an arbitrary board or document page can be installed into T3 Code’s unchanged
web client. Pult supplies no basis to drop the measured page-port work from the recommendation to use
T3 Code’s client. [Pinned Pult extension contract](https://github.com/ashakirzianov/pult/blob/e3caddd7aa225c9bba459d6f13a3597e181cb836/apps/server/src/plugins/contract.ts#L136)

The [fork-maintenance decision](../../engineering/analysis/merge-upstream-tracking.md#merge-fork-holding) asks where to put downstream changes. In Pult’s written procedure one
agent takes an upstream merge and another reviews it. Path-specific conflict rules, type checks, copy
checks and ancestry inspection guide the review. The record identifies no scheduled job or independent
CI guard. The weekly, credential-dependent intake job in [esveo/t3code](orchestration-landscape-forks.md#esveot3code-read-for-ideas) is a second design.
[Pult’s upstream instructions](https://github.com/ashakirzianov/pult/blob/e3caddd7aa225c9bba459d6f13a3597e181cb836/AGENTS.md) The measured branch of Pult lacked 581 upstream commits, and the
weekly-job fork lacked 1,101. Those are missing hashes, which a rebase can change even if it preserves
code. The [source accounts of update methods](orchestration-landscape-forks.md#evidence-for-an-upstream-update-method) identify who acts after failure. The
[comparison by fork size and code placement](orchestration-landscape-forks.md#code-placement-and-distance-by-fork-size) gives the denominators. No survey run showed whether either
procedure resolves weekly conflicts, preserves behavior or lowers maintenance cost. The measured
page-slice comparison in the decision document remains the direct evidence for keeping owned modules
and thin registration hooks.

At the 2026-12-03 measurement, [cristian0101/nebula](orchestration-landscape-forks.md#cristian0101nebula-read-for-ideas) lacked 13,504 upstream commits despite having a
written, on-request merge procedure. [dyurinov/t3code](orchestration-landscape-forks.md#dyurinovt3code-read-for-ideas) lacked none at its measured head, but its account
found no written or scheduled update procedure. A close snapshot alone cannot tell the owner who kept a
fork current, how they did it, or for how long. [Nebula’s merge instructions](https://github.com/cristian0101/nebula/blob/e224f6ce5fb3b526b382d5289b78a95ca6dee4a7/UPSTREAM.md)

### Cost, roles, people and hosting

Paperclip’s [cost trial](paperclip-evaluation.md#tokens-and-cost-per-task) distinguishes a charge on the task, the token categories behind it and a
provider invoice. With the older command-line engine explicitly selected, Paperclip booked the complete
total on the right task in 10 of 11 comparable stub scenarios and the Symphony in seven. Both missed a
session spanning two tasks. On the tested default Runner path the pricing table booked 3.02666 cents
against 2.42576 cents stated in each of four runs. The difference came from the cache-write duration
used for pricing.

At the 2026-12-03 survey close, [brentkelly/t3o](orchestration-landscape-forks.md#brentkellyt3o-read-for-ideas) accumulated a board card’s cost from linked turns and
model rates, with optional price overrides. Its board-pricing call supplies no provider-reported dollar
figure. Ordinary board automation starts disabled and can be inherited or overridden. This is a design
for attribution. The evidence still leaves settlement, price provenance and multi-task sessions
undecided. It supports adapting the idea in the product’s own code under [Paperclip fusion](paperclip-evaluation.md#paperclip-fusion).

Paperclip’s [role trial](paperclip-evaluation.md#agents-by-role) ran 29 probes for each of five agents on the explicitly selected older runner.
One probe distinguished the CEO, who could change another agent’s permissions. None of the five
captured prompts contained the role, title or manager. The role and two-person trials did not repeat
those checks on the default Runner. Its on-by-default approval of harness prompts is a separate
question from the board grants used in the role trial. [Trial boundaries](paperclip-evaluation.md#not-established)

At the survey close, [hezo-ai/hezo](orchestration-landscape-companies.md#hezo-aihezo-read-for-ideas) could propose template changes for previously hired agents, retain
appended learned rules and identify conflicting edits. An update conflict can still discard other
edits. That is a way to update an existing named agent. It would not by itself settle who grants that
agent permission in a project. [Projects, sessions and agents](projects-sessions-agents.md#product-concept-model)

In Paperclip’s [two-browser trial](paperclip-evaluation.md#several-people-on-one-instance) an authenticated installation supported four human roles, per-person
read marks and three of three live status updates. All 28 tested cross-company HTTP requests were
refused. A nonmember instance administrator nevertheless received company socket events in two of two
attempts. A first start defaults to `local_trusted` on loopback and treats requests as the local
administrator. The two-browser test used a stub and the selected authenticated configuration. The
2026-12-03 source reading of [jacksondr5/j5code](orchestration-landscape-forks.md#jacksondr5j5code-read-for-ideas) found scoped grants attached to sessions and explicit
enrollment. Keeping a stable project or board grant still needs independent checks on HTTP and live
event paths. [Access and identity](merge-access-and-identity.md)

Paperclip [ran from source](paperclip-evaluation.md#running-it-on-a-server-or-in-a-cloud) against a separate PostgreSQL instance on the trial machine. This was an
authenticated private start with the compose settings. After the trial supplied a fresh volume, all
eight attempted runs failed for a missing or unusable key. Its container, Podman and ECS definitions
were read. No cloud deployment was made. At the survey close, [kubernetes-sigs/agent-sandbox](orchestration-landscape-cloud.md#kubernetes-sigsagent-sandbox-read-for-ideas) exposed
claim and warm-pool controllers. A claim with its own environment or volume templates takes the cold
path. [hrygo/delegra](orchestration-landscape-forks.md#hrygodelegra-read-for-ideas) supplies Kubernetes deployment files, with secrets, images and policies still
needing configuration. These are options for locating a worker. Neither supplies measured capacity,
cost or tenant isolation for a merged server.

### Ownership of a session or a memory

The approved [people and powers decision](users-and-identity.md#people-kept-where) keeps each board’s grants with the server. The approved
[shared-board agent decision](users-and-identity.md#machine-agents-whose) lets any person on the board with the power to direct agents use a named
assistant on that board. [Review independence](users-and-identity.md#review-not-own-agent) follows the person directing an agent. An
[ask stays outside the task list](owner-asks.md#L44). The [concept-model choice](projects-sessions-agents.md#product-concept-model) recommends projects and named agents sharing
a session shape. A survey project would change that recommendation if a simpler model retained both a
named assistant across projects and the existing per-board grants. The two first-ranked forks here,
[daniloskyrim/swarmcode](orchestration-landscape-forks.md#daniloskyrimswarmcode-evaluate-in-full) and [rohit3a/t3code](orchestration-landscape-forks.md#rohit3at3code-evaluate-in-full), persist bot instructions, project assignments and app
grants. Neither source demonstrates containment of all harness tools. Among the wider references,
[murray17/rovai-ai](orchestration-landscape-named-agents.md#murray17rovai-ai-read-for-ideas) retains teammates for one owner, [atemaguer/supertag](orchestration-landscape-named-agents.md#atemaguersupertag-read-for-ideas) separates an agent’s
configuration from the authority of its claimed attempt, and [chorus-aidlc/chorus](orchestration-landscape-companies.md#chorus-aidlcchorus-read-for-ideas) gives its company
agents permission bits. These cases support keeping a named assistant separate from a task. None
displaces the approved rule about which people may direct it on a board.

The [lesson-storage choice](../../workflow/analysis/memory-layer.md#memory-lesson-home) asks where an improvement becomes authoritative. The [episode choice](../../workflow/analysis/memory-layer.md#memory-episode-written)
separately asks whether to write a record when a task closes. At the 2026-12-03 close, [hyperb1iss/sibyl](orchestration-landscape-memory.md#hyperb1isssibyl-read-for-ideas)
had a source-snapshot check before applying a correction or archiving an abstention.
[almeidagabriel01/t3code](orchestration-landscape-forks.md#almeidagabriel01t3code-evaluate-in-full) and [ScriptedAlchemy/t3code](orchestration-landscape-forks.md#scriptedalchemyt3code-read-for-ideas) tied in the fork comparison for scoped, sourced
memory. Their mechanisms cover parts of the lifecycle. The wider comparison adds [akitaonrails/ai-memory](orchestration-landscape-memory.md#akitaonrailsai-memory-read-for-ideas)
for aging an episode independently of standing rules, [orderye/memory-hub](orchestration-landscape-memory.md#orderyememory-hub-read-for-ideas) for closing a fact’s validity
window, and [maycuatroi1/evo-agents](orchestration-landscape-memory.md#maycuatroi1evo-agents-evaluate-in-full) for replaying a learned change. They do not settle whether the
product should keep an episode at closure, or authorize rewriting a rule. The trial supports retaining
the task thread as the record and landing a reviewed change in the file whose rule changes.

## Ideas that need no code

**Check the material an agent was allowed to change.** At the 2026-12-03 cutoff, [beautifulrem/tower](orchestration-landscape-boards.md#beautifulremtower-read-for-ideas)
kept a route for held-out tests and canary evidence in
`tower/crates/tower-supervisor/src/verify/bench/held_out.rs`. The maintainer supplies held-out
patterns. A review instruction can already ask which tests were protected when a worker presents its
evidence. This bears on [rules for the product’s own code](../../engineering/analysis/merge-rules-and-budgets.md#merge-rules-kept). [Pinned verifier source](https://github.com/beautifulrem/tower/blob/e73f6ef5c5faa3517b20eebb369c07e1ce7cb152/crates/tower-supervisor/src/verify/bench/held_out.rs)

**Record whose answer trained an autonomy rule.** In the source of [huacnlee/noop](orchestration-landscape-named-agents.md#huacnleenoop-read-for-ideas), read for the
2026-12-03 survey, a shadow answer is compared with the person’s subsequent choice before that person
decides whether to graduate the agent. This offers the [Paperclip fusion choice](paperclip-evaluation.md#paperclip-fusion) a way to specify how an
agent acquires a grant. The survey did not compare a board terminal with a server-hosted thread at
restart, the distinction that decides [agent hosting](merge-agent-sessions.md#merge-agent-hosting). The relevant path is `noop/src/decisions.ts`.
[Pinned decision comparison](https://github.com/huacnlee/noop/blob/cba4c57d23c00f8052fec1770654753f525c6bd0/src/decisions.ts#L79)

**Recheck the evidence before rewriting a lesson.** The source of [hyperb1iss/sibyl](orchestration-landscape-memory.md#hyperb1isssibyl-read-for-ideas) checks the source
snapshot and its input digest on the write path. A reviewer of a proposed rule change can ask which
evidence is still current. This applies to the [lesson’s home](../../workflow/analysis/memory-layer.md#memory-lesson-home). The relevant path as read for 2026-12-03
is `sibyl/packages/python/sibyl-core/src/sibyl_core/services/automatic_reflection.py`.
[Pinned reflection source](https://github.com/hyperb1iss/sibyl/blob/763b6b1fd6f4cc605d219816ab95f864484a8b52/packages/python/sibyl-core/src/sibyl_core/services/automatic_reflection.py)

**Say which merge assertions the publisher verifies.** [williamjaackson/forklift](orchestration-landscape-factories.md#williamjaacksonforklift-read-for-ideas) separates recomputing
conflicted paths from accepting a builder’s check reports. The source was read for the 2026-12-03
survey. A maintainer can document who owns each kind of evidence before choosing a fork layout. This
bears on [fork maintenance](../../engineering/analysis/merge-upstream-tracking.md#merge-fork-holding). The inspected path is `forklift/packages/core/src/inspect.ts`.
[Pinned inspection code](https://github.com/williamjaackson/forklift/blob/0b04dbba6221112dd272d8582cecdf7a6c531ede/packages/core/src/inspect.ts)

The idea catalogue groups examples by need, including [agent task boards](orchestration-landscape-ideas.md#a-task-board-for-agents), [roles and named agents](orchestration-landscape-ideas.md#agents-used-by-role-and-named-agents-with-their-own-instructions-and-permissions-across-projects),
[memory](orchestration-landscape-ideas.md#a-memory-layer-with-decisions-rules-episodes-and-lessons), [reviewing past work](orchestration-landscape-ideas.md#dreaming-tasks-that-review-past-work) and [following upstream changes](orchestration-landscape-ideas.md#keeping-up-with-an-upstream-by-having-an-agent-fold-in-its-updates).

## What is not in the tables

The saved root file for the shared board `multica-ai/multica` is headed Multica License and
distinguishes additional conditions from separate enterprise files. [Saved licence declarations](orchestration-landscape-left-out.md#saved-licence-declarations)

The index also records names whose [licence scope remains unresolved](orchestration-landscape-left-out.md#unresolved-licence-scope) and
[offerings described as hosted in the saved records](orchestration-landscape-left-out.md#hosted-offerings-in-saved-records). The latter descriptions were not checked against
current offerings. The former name `splashxmoon/friday` [now points to another repository name](orchestration-landscape-left-out.md#renamed-or-moved). The
coding-agent coordinator `jayminwest/overstory` appears among the [archived projects](orchestration-landscape-left-out.md#quiet-archived-or-gone). The same list
includes `openai/symphony`, a separately named engineering-preview specification whose newest recorded
commit was 2026-09-15. The Symphony compared throughout this evaluation is the board and document
application. Across the nine families, 114 distinct names were recorded as gone, quiet, archived or
moved and six were recorded separately under the licence criterion. The fork batches set aside another
264 names. None of those 384 distinct repository paths is in the tables. This count covers the named
family and fork exclusions. Search results never examined are a separate population. The linked index
also explains separately named products and aliases.

## The choice

Product-trial readiness combines a product-specific description, representative screens and signs of
adoption. Within the original smaller shortlist, Kandev and Codeg come first; Almeida awaits a
fork-specific demonstration, Codecast stays conditional on line-level review, and t3o stays ideas-only.
No A/B/C/D selection, numerical star threshold or trial authorization follows from the screening note.
The card below retains the original technical nominations and decision history. Commissioning any
study needs an explicit scope and its own brief.

- [r] **orchestration-full-treatment** — Which other projects should receive the full evaluation given to Orkas and Paperclip? A: the nine set-wide candidates. B: all 36 potential rivals. C: only almeidagabriel01/t3code, kdlbs/kandev and spacering-net/codeg, or the subset you name. D: none for now. Recommended: C, to compare extending T3 Code, a shared Go workbench and a Rust desktop backend. All 24 affirmative set-wide votes for the nine were borderline. Approve and say A, B, C or D in the note, or comment. [[analysis/orchestration-landscape#The choice]]
  [2026-12-03 16:34] agent — Posted for the board task `docs/t3code-merge-evaluation`.

    **What was measured.** You asked, “are there some other worthwhile open source projects for orchestration to check up on?” Three judges read each of 46 candidate groups. Thirty-six drew at least two votes as a rival for a particular part of the product. Nine also drew at least two votes for combining two existing strengths in one backend at comparable depth. All 24 affirmative set-wide votes for the nine rested on that combination and were marked borderline. None credited a capability missing from the four. The panel inspected source. A full study would test the conditions on which those votes turned.

    **A, evaluate all nine.** Give each set-wide candidate the same opportunity to show what the code can do in use. This covers all six unanimous and all three split majorities. It includes two closely related T3 Code bot implementations. A comparison of both could establish whether their update procedures and permission boundaries behave differently. The duration of nine studies has not been measured.

    **B, evaluate all 36.** Include the 27 projects that qualify as substitutes for one product part. A Rust server, another way to follow upstream or a different people model may matter if that part becomes a live choice. Some would investigate a capability the four already provide even if the owner keeps its present home. Archon’s software-factory pack belongs with its engine in the same study.

    **C, commission three studies.** almeidagabriel01/t3code tests how named agents, decision records and memory fit the existing session server. kdlbs/kandev tests shared roles and task workflows alongside a multi-harness coding workbench, with its experimental team and Office settings enabled. Its account controls do not isolate the host filesystem or agent credentials per user. spacering-net/codeg tests a Rust desktop and session stack with persistent assistants, versioned memory and permission prompts from its harness. A controlled trial would test whether each assistant’s project and tool grants are independently enforced, including when a harness is invoked. The source reading established neither independent grants across projects nor shell containment. The other six set-wide candidates receive no study under C unless you name them. You can select a different subset or nominate another project in a comment.

    **D, commission no studies for now.** Use the existing comparisons to decide the product questions first. This saves follow-up work where the current choice removes any reason to replace a component. It leaves recurring updates, recovery, and the depth of shared access or memory to be tested later if a choice depends on them.

    **Why C.** I would keep spacering-net/codeg in the three to test the Rust desktop and backend choice. It overlaps almeidagabriel01/t3code on how coding sessions use persistent assistants and memory. If the more pressing question is how a session connects a changed file to a board decision and its document, name codecast-sh/codecast in place of spacering-net/codeg, or add it as a fourth study. It received 3/3 on both readings. Its managed launches bypass harness prompts by default, organisation authority is opt-in, and its records lack the Symphony’s Git ledger and independent evidence stamps. The panel set no three-study limit and did not rank these subsets. A gives every set-wide candidate the same trial opportunity. B adds rivals for components the owner is considering replacing.

    **Earlier verdicts checked.** **server-framework**, approved on 14 November, chose Axum among Rust frameworks. **people-kept-where**, approved on 21 November, kept people and permissions board-specific. Both provide criteria for a later study. Neither selects another repository to study. [Server framework](../../engineering/analysis/graphql-and-server-framework.md#server-framework) and [people on a board](users-and-identity.md#people-kept-where)

    **Where the detail is.** [The two lists and their votes](#projects-that-could-be-evaluated-in-full), [the choices the candidates bear on](#what-they-bear-on) and [how the judges worked](#judgments-about-full-evaluation)
  [2026-12-05 10:31] owner · approved — Any project that has no reasonable screenshot, decent product description and just lack a given number of stars in github could probably be disconsidered from a proper evaluation. For example brentkelly/t3o barely changed the readme, has no screenshot of the board and mostly just reuses the t3code readme entirely.
  [2026-12-05 11:00] agent — Before commissioning a full trial, I’d look for a clear account of what the project adds, a screenshot or demo showing that feature, and signs that people use the project itself. I’d use the project’s own GitHub stars as one signal and leave the numeric cutoff open. I’d skip a full trial of brentkelly/t3o. Its README describes an eight-stage board, but the main image is upstream T3 Code’s, its separate board image is labeled a design prototype, and the December 3 survey recorded zero stars. Its board-to-thread code is still useful for a specific design question. Of the original shortlist, I’d prioritize Kandev and Codeg. Both show their own interfaces. I’d hold the Almeida fork for a demo of its assistants and keep Codecast conditional on whether file-level review is a priority. [T3o README](https://github.com/brentkelly/t3o/blob/624701c1ebeceace9fec81913d198e6b2dd1b3a7/README.md#L20-L43) · [Board prototype](https://github.com/brentkelly/t3o/blob/624701c1ebeceace9fec81913d198e6b2dd1b3a7/.plans/prototype/screenshots/01-ci-board.png).
  [2026-12-05 11:00] agent · resolved

## How it was measured

### Search coverage

The facts were checked on 2026-12-02 and 2026-12-03. The source accounts give the commit examined. The
date of that commit can precede the day its source was read. All references to survey behavior above
describe a source reading at that cutoff. Eight initial searches covered boards, company control
planes, sessions, factories, named agents, memory and decisions, topic labels and references from
related projects. Their saved returns contained 397 records covering 278 distinct repository paths.
Three directory or project-list returns added 775 records covering 627 distinct paths. These counts
overlap across searches.

Thirty targeted searches returned 717 records covering 688 different repository paths. Seven subsequent
searches covered 82 paths in 84 records. The final searches used software-alternative directories,
package managers and community sites. Fourteen names came from alternative-product searches, 14 from
package searches and none from the blocked Reddit/Product Hunt search. Every one of the 28 returned
names was checked. Across these five groups the stored returns contained 1,703 distinct repository
paths. This is a search footprint, not the number of catalogue rows.

A later search of the numtide/llm-agents.nix package catalogue identified two further README leads. The README for [kunchenguid/gnhf](orchestration-landscape-factories.md) describes repeated agent runs with optional worktrees and estimated token totals. The README for [just-every/code](orchestration-landscape-sessions.md) describes a Codex-derived terminal client with multi-CLI planning and background review in worktrees. Their recorded head commits were dated 2026-11-17 and 2026-10-29 respectively. Neither received a source account, a runtime trial or a panel vote. This search was separate from the earlier 28 discovery names and the 21 reconsidered fork exclusions. Adding the two rows took the catalogue from 1,810 to 1,812 projects and the README-only rows from 1,505 to 1,507. The source cohort stayed at 305, and the 46 shortlisted groups retained their 138 ballots.

The topic audit found 953 records across 21 responses, for 604 distinct paths. It distinguished the
saved responses from auxiliary files and the repository deduplication result. A scan of the
5,847-repository topic stopped after 299 recently updated names. GitHub rankings expose part of the
busiest topics. A successful directory search does not establish that lower-ranked repositories were
seen.

Candidate records supplied names for repository checks. In the saved pre-fork gathering, 435 batch
judgments had a second reader, 653 search judgments had no separate second check and 255 family
judgments used a freshly fetched README. These are populations at the time of those searches. They
cannot be added to obtain the original 1,505 README-only rows. A public project’s own declared licence
file, last available repository activity and archive state informed inclusion. The earlier nonfork
activity screen used 2026-10-01. The later discovery round accepted a commit in the previous 90 days.
For example, what1f/t3kanban qualified with its 2026-09-10 commit. Fork selection used the separate
history rule below. A dated repository push can come from any branch. The committer day of a fork’s measured
default-head revision is a different observation.

Of 257 incoming or transferred rows, 101 had a stored repository push and another 156 had a verified
default-head committer day. Eighty-four had both. The underlying dates differed from 26 nonempty
earlier row values. One earlier row lacked a date and gained a stored push. The table identifies which
observation it can report for each row. A push on another branch can change one date without moving the
measured default head.

### Source readings and missing evidence

The nine families recorded 927 distinct combinations of idea, project and source path. A design can
recur in several projects or serve more than one need. Readers selected projects with a plausible
addition to an owner need and investigated doubtful claims from a README or list. They opened source
from a local checkout, identified the commit, followed the path carrying the claimed behavior and
recorded configuration, disabled paths and omissions. A second examination challenged the account
against the same source. Evaluating in full would require a comparable product trial. Reading for an
idea points to a particular mechanism. A watch verdict identifies an unresolved lead, and a skip
records the reason to set it aside for this product choice. The code was read as text. The survey
installed, built and ran none of it. The separate four-product evaluation includes live trials and
states their scope where they are cited.

Checks of the whole survey found that sandbox and cost projects were underrepresented, that projects
found in directories had escaped the original family searches, and that the same degree of overlap had
been treated differently for two company-agent products. Readers reopened the named cases. Fifteen
missing projects received source accounts after the first check. Later checks corrected a recorded
licence name, narrowed claims about sandbox adapters and separated rival-feature candidates from
projects that add something new. The total grew from 214 code-read accounts to 305. Of 95 incoming
readings, nine already had a row and four of those nine already had a code reading. The final join
found one matching account for each code-read row, one row per normalized repository path and no
missing endpoint. The original 1,505 other rows retained their README evidence level. The independent check revisited 95
incoming accounts and a systematic sample of 24 earlier ones, six of which were on both lists. It
reopened 641 source objects for 640 selected subclaims across the resulting 113 accounts. Its findings
narrowed claims about the stability of upstream merges, the source of card-level prices and the
separation of code, proposed behavior and operation. It did not retest every compound claim in every
account.

The 113-account audit attempted 24 reproductions of source diffs. The partial clones for
[blockcast/paperclip](orchestration-landscape-forks.md#blockcastpaperclip-read-for-ideas) and [incognitojam/styal](orchestration-landscape-forks.md#incognitojamstyal-read-for-ideas) fetched additional objects, so all 24 reproductions were
excluded as independent evidence. The retained fork measurements establish provenance for that check.
The separately retained source objects used for implementation claims were verified byte for byte.

An independent public-HEAD check asked for the 305 source readings from 12:41:11 to 12:46:30 UTC on
2026-12-03. The observed head matched the source pin on 206, had moved on 98 and gave no answer on one.
Of the 95 incoming source readings, 82 still matched and 13 had moved. A later HEAD alone does not
invalidate an earlier source observation. The family accounts retain the reading revision. The fork
table lists [the six source readings at a different head from the branch measurement](orchestration-landscape-forks.md#where-the-code-reading-and-measured-branch-differ).

### Fork discovery and comparison

The audit sampled default branches on 2026-12-03. The counts below distinguish GitHub’s displayed
population, the list pages actually saved, the named leads added to them, and the source readings used
in the need comparisons. Five T3 Code names and two Paperclip names were checked outside the saved
listings.

| Measured upstream | Displayed forks | Listed | Heads attempted | Unavailable | With own commits | Recent among those | Source-read rows |
|---|---:|---:|---:|---:|---:|---:|---:|
| T3 Code | 15,248 | 2,377 | 2,382 | 1 | 673 | 604 | 76 |
| Paperclip | 19,835 | 1,490 | 1,492 | 3 | 294 | 229 | 6 |
| Orkas | 510 | 137 | 137 | 17 | 2 | 1 | 0 |

Recent means a measured head on or after 2026-09-04. The anonymous API list was ordered by stars. The
HTML lists used update order and the saved classes. Some HTML requests included inactive, network and
archived classes in the starred view, so the direct parentage of every listed repository is unknown.

Nine T3 Code and three Paperclip histories shared no commit with the chosen upstream branch. A total
branch length there cannot supply a count of independent work. Five of these became catalogue rows,
with comparative history fields left empty. No Orkas history in this sample had that problem.

The fork selection included recent active branches with at least ten nonmerge commits of their own
under the stated rule, prior survey exceptions and the separately listed no-common histories. It
selected 494 identities. Eighteen batch returns assigned 486 of them. Eight prior projects were handled
through separate source readings. The batches produced 218 new finds, four named known entries and 264
set-asides. Of the 218 finds, 74 went to source reading and 144 to README rows. Two finds also appeared
in the other searches and count once. The named `MiaAI-Lab/m3code` entry accounts for the additional
README row beyond those 144. Of 21 disputed set-asides examined separately, ten yielded documented
ideas, four remained leads requiring source inspection and seven were kept aside. All 21 are
[listed separately](orchestration-landscape-forks.md#forks-reconsidered-after-the-initial-selection) from the original 1,810 rows and the updated 1,812. Their README and history evidence cannot rank them against
projects with full source accounts.

The 17 fork comparisons contain 538 project-and-need pairs across 82 source accounts. A file was
reopened for that particular comparison in 262 pairs, including all 23 first-place entries. Ties and
projects appearing under more than one need leave 19 distinct first-place forks. The other 276 pairs
drew on existing checked accounts. The source of all 67 forks matched to upstream maintenance was
reopened for that comparison. [Comparisons by need](orchestration-landscape-forks.md#which-forks-serve-each-need)

For a shared history the measured quantities are counts on the two sides of the merge base. They
describe commits rather than equivalent changes after rebases, squash merges or cherry-picks. A fork’s
latest merge can merge a feature branch. A changed file with “sync” in its name is a lead to inspect,
not evidence of a maintained upstream procedure. Six of the 82 fork readings used a source revision
different from its earlier history sample. Both revisions are retained.

In the measured shared histories, 145 recently active T3 Code branches had at least 100 nonmerge
commits of their own. The median lacked 2,172 commits from the measured upstream and 11 were within
100. For Paperclip, 27 met the same rule, the median lacked 3,850 and none was within 100. The single
qualifying Orkas fork lacked 466. These counts group by branch size and recency. They include histories
outside the family’s code readings and do not isolate the effect of any update procedure.

### Judgments about full evaluation

The candidate selection checked 915 source records for the 305 code-read accounts, the 17 completed
comparisons, 18 previously examined names and two names raised in the survey text. It admitted 46
candidates, including 20 of the 82 code-read forks. All 19 distinct forks ranked first on at least one
need were included. [ryoku-dev/hyakki](orchestration-landscape-forks.md#ryoku-devhyakki-read-for-ideas) qualified through its checked source reading as the twentieth. One
accompanying workflow pack was judged with its engine. A first place in a need comparison qualified a
fork for consideration and did not award a full evaluation.

Three independent model reviews per candidate produced 138 ballots. Each answered both interpretations
using the same fixed criteria and named the nearest feature in the four. A majority required two of
three on each interpretation. The checks distinguished scope, documented activation, missing
implementation and the individual reader’s confidence. Activation qualifications changed the wording
around six initial ballots, including shared prompting, budget arming, proposal authority and
configured sign-in. The final tally retained the original votes. No surveyed project was run to settle
borderline cases.

A supplementary check covered 20 candidate accounts and one companion workflow pack. One account
already had a qualifying check. Reopening the other 20 added 110 checks of implementation statements,
at least five per account. Combined with the 113-account audit, this covered 133 distinct source
accounts. It corrected the scope of legacy Archon recommendations and the path used to verify
Omnigent’s default database.

A targeted check of 12 source accounts outside the panel identified 11 plausible substitutes for a
single product part. The remaining case, [Type-Delta/t3code](orchestration-landscape-forks.md#type-deltat3code-read-for-ideas), serves several enrolled operating-system users on one port.
Each user has a separate stock T3 backend and home directory. The source check found no shared application authority. None of the 12 established a set-wide addition. There was no new ballot, and a targeted sample
supplies no estimate for the other accounts among the 305.

## Not established

Searches stopped at refusals and result caps. The saved returns identify refusals or limits for
LibHunt, SaaSHub, AlternativeTo, GitHub search and the Reddit endpoint. Four GitHub queries were
refused without a recorded retry. Their terms were `agent protocol coding agent server`, `acpx`,
`agentapi claude goose aider` and `codex app-server web ui`. The AlternativeTo return reports a refused
curl request followed by a summary limited to 12 results, and the dev.to return reports a rate limit
followed by reads of public article pages. The audit could match stored result sets and available tool
names. It could not reconstruct every historic call, its arguments or the order around a refusal. A
blocked search remains unchecked. Other searches reported Codeberg rate limits, empty anonymous answers
from Gitee, and GitHub dependency pages requiring sign-in. GitLab, SourceHut, GitCode and CNB were
covered unevenly. About 120 small approval tools and 600 low-star results received description-level
screening. Another 271 names from two gateway lists were filtered against known names without
individual judgments.

The winget search used an older index, Scoop was probed for ten names and Chocolatey covered its first
page only. The Homebrew cask and Japanese developer-site searches yielded no new names. Of 126 distinct
leads at the limits of seven searches, four were already in the historical tables. The other 122 came
from lists (52), Hacker News (38), recent GitHub activity (15), an extension marketplace (8), registry
searches (5), dev.to and Lobsters (2), and other hosts (2). A missing row does not establish
inactivity, a licence classification or an absence of relevant code. Smaller projects, projects hosted
elsewhere and projects using different vocabulary may be missing.

Every described feature is a statement about source at the revision inspected, or an explicitly
identified README lead. The reference for the four systems is this evaluation’s own inventories and
trials. The survey established no port cost, product-scale reliability, compatibility with every
current client or service, cloud capacity, licence interpretation or automatic preservation of
downstream changes. The field changes weekly.
