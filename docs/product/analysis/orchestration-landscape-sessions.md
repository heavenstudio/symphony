# Open-source orchestration projects: desktop apps and session managers

One family in [the survey of open-source orchestration projects](orchestration-landscape.md): 297
projects, 38 of them read in code. Each has its licence, its figures on GitHub, what it does, what
it would add to the four systems already compared (the Symphony, T3 Code, Orkas and Paperclip) and a
verdict, and each project read in code has an account of what its code shows.

Apps for keeping coding-agent sessions alive, talking to them, reviewing their changes and moving
between desktop, browser, phone and terminal. Many give each session a worktree; others add task
queues, named agents, shared access or memory. A terminal host, a settings editor and a team server
solve different parts of that job.

**Where the four sit.** T3 Code supplies the closest session interface: one server for web, Electron
and mobile clients, several harnesses, threads and per-turn diffs. Orkas brings a desktop app with
named agents and memory. The Symphony brings the board and document decisions through a web client
and a thin Mac app, with agents in outside terminals. Paperclip brings a web control plane for
people, roles, tasks, cost and remote execution. Sharing one backend would still require choosing
which stores, identities and runtime contracts to keep.

## How to read a row

Stars, pushed_at and activity are dated saved observations from 2026-12-02 or 2026-12-03. pushed_at
concerns any branch; a measured default-branch commit, reported activity and later anonymous HEAD
check are labelled separately and must not be relabelled as pushes. Earlier gathering stages used a
2026-10-01 activity cutoff; the later discovery rule used a written 90-day window. Dated stage
eligibility is preserved instead of applying one cutoff retroactively. A declared-source catalogue
scope is not a legal classification. Mixed declarations, absent licence text, package-only
declarations and outside services retain their account-specific qualifications. No current
availability or rights determination follows.

Activity dates distinguish a repository’s last push on any branch from the commit date of the
default head examined. A date labelled recorded activity has no separately confirmed push or
default-head date in the saved evidence.

A sheet is the record one reader made of one project from its code, corrected after a second reader
checked it against the same code.

## Read in code

The 38 projects of this family that were cloned and read, not run, each at the commit its account
names. A second reader checked every reading against the code, and it was revised.

| Repository | Licence, language, stars, activity dates | What it does | What it would add | Verdict |
|---|---|---|---|---|
| omnigent-ai/omnigent | Apache-2.0; Python; 11,643 stars; pushed 2026-12-02 | a Python server, host daemon and runner with web, Electron, iOS and Android clients that drives Claude Code, Codex and about two dozen other CLIs kept running in tmux, for several people on one server | a chat over the vendor's own running TUI with take-over of the terminal, live sharing of one session at read, edit and manage levels with co-drive and fork, policies written as Python or CEL enforced through the CLIs' hooks, and a budget that forces a cheaper model | **read for ideas**: put forward only as a rival for one place |
| intent-hq/intent | Apache-2.0 (intent-hq/intent, intent-hq/intentd, intent-hq/cloudlands-fe); the iOS app is a private submodule; Python; 484 stars; pushed 2026-12-02 | a headless Rust daemon (intentd, SQLite) holding workspaces, specs, tasks and agents, with an Electron desktop app and a phone app, driving 12 harnesses over ACP for several people with their own credentials and roles | named specialists as tiered Markdown files that work across repositories, tasks written as blocks inside a living spec with dependencies and delegated by id, and a per-adapter table of how each ACP harness reports usage | **read for ideas**: put forward only as a rival for one place |
| madeinorbit/podium | Apache-2.0; a hosted cloud module (tenancy, billing, managed agents) is private and not in the repository; TypeScript; 56 stars; pushed 2026-12-02 | a TypeScript server on Bun (SQLite or PostgreSQL) with a daemon per machine, web, Tauri desktop and mobile clients, joining an issue tracker agents operate themselves with chat and terminal sessions over seven harnesses | merge trains tested on an integration commit with append-only delivery receipts, prompts of stock TUIs turned into durable asks a person or a supervising agent answers, a curated chat of numbered asks (Concertmaster), and agent profiles as ordered harness candidates | **read for ideas**: put forward only as a rival for one place |
| spacering-net/codeg | Apache-2.0; Rust; 4,811 stars; pushed 2026-12-01 | a Rust backend built as a Tauri desktop app, a headless server and an MCP companion, driving twenty built-in harnesses and any ACP agent with chat, live diffs, worktree tasks and named assistants, on SQLite for one owner | each named assistant's memory, persona and rules committed to git every turn with an Undo card per change and a nightly consolidation, and proposal rules that lower themselves after dismissals | **evaluate in full** |
| runmaestro/maestro | AGPL-3.0; TypeScript; 3,650 stars; pushed 2026-12-02 | a cross-platform Electron app for a fleet of agents and projects across many harnesses, with Auto Run playbooks from Markdown, cost per session and a document graph | a link graph over Markdown documents, a run ledger with review findings as rows, and rules for live harness prompts learned from transcripts | **read for ideas** |
| getpaseo/paseo | Apache-2.0 (GitHub reports NOASSERTION because of a preamble); TypeScript; 26,678 stars; pushed 2026-12-02 | a T3-Code-like environment with one daemon for desktop, mobile, web and CLI clients, many harnesses, worktrees, diffs and a container image for the daemon | gates with a recommended choice and a timeout, runs keyed by subject with a conflict policy, and prompts denied with an instructive message in unattended runs | **read for ideas** |
| stablyai/orca | MIT; the connector service and the deployment of the cloud parts are not in the repository; TypeScript; 150,678 stars; pushed 2026-12-02 | an agent IDE for one person's coding agents: Electron app, a per-machine daemon serving paired desktop, web and mobile clients, and named bots asked from Slack, Linear, GitHub or Discord through a hosted service not in the repository | a bounded nightly memory tidy-up fed only by the owner's own lines and applied by the host, and a scheduled read-only look-around whose limit the host enforces | **read for ideas** |
| manaflow-ai/cmux | GPL-3.0-or-later for the apps, CLI, cmux-tui and coderouter; web/, several workers/ and services/ directories and a relay are BUSL-1.1, not open source; contributors sign a CLA; Swift; 29,062 stars; pushed 2026-12-02 | a native macOS terminal (Swift, libghostty) that hosts many agent TUIs with a CLI and socket API, plus a Rust multiplexer, an iOS app and a hosted backend in its BUSL parts | answering TUI agents' prompts from one feed through each harness's own hook with a soft wait (full for Claude Code, Codex only through its app-server), a live chat view over a running TUI from its transcript, and agent messages held while a person's prompt is open | **read for ideas** |
| farion1231/cc-switch | MIT; Rust; 158,761 stars; pushed 2026-12-02 | a Tauri desktop app (Rust backend) that sets the provider, MCP servers, skills and prompts of up to 18 coding-agent clients, runs a local proxy in front of them and installs their CLIs, for one person | a field-ownership rule and a crash-safe write engine for switching providers inside six harnesses' own config files, a map of where each harness keeps its global files, and a proxy with failover and opt-in redaction | **read for ideas** |
| sno-ai/sno-station | Apache-2.0; the `sno` CLI core was not found as public source; TypeScript; 1,027 stars; pushed 2026-12-02 | a terminal-only layer over Claude Code, Codex, Cursor, Gemini, Hermes Agent and OpenClaw for one person per machine: a local memory engine, agent mail over tmux and Maildirs, a quota checker, driven by a closed `sno` CLI | a reviewer that must be another vendor's model, a findings ledger only a person rules on with round caps, and a hand-over to another harness at a quota threshold (the last not read: it lives in skills and the closed CLI) | **read for ideas** |
| 777genius/agent-teams-ai | AGPL-3.0 with a CLA; the agent runtime it downloads has no licence file; TypeScript; 2,598 stars; pushed 2026-12-02 | an Electron desktop app for one person where a lead agent puts tasks on a kanban for teammates with roles who review each other, with state in JSON files under Claude’s per-user data directory and agents run by a separately released binary | per-hunk reject written back to disk with undo in a shared checkout, a re-brief of the lead after context compaction, and Codex usage read after the fact from its JSONL | **read for ideas** |
| razzant/claudexor | MIT; TypeScript; 531 stars; pushed 2026-12-02 | a local daemon, CLI and macOS app (macOS 26) that runs seven harnesses and raw API adapters behind one typed interface, for one person per instance | a best-of-N race of harnesses on one task with a review panel spanning two provider families and a deterministic arbiter that records its decisive axis, and cash kept apart from list-price valuation on one cost record | **read for ideas** |
| Ark0N/Codeman | MIT; TypeScript; 856 stars; pushed 2026-11-27 | a Node.js server that runs eleven agent CLIs as TUIs in tmux, locally, in Docker or over SSH, streamed to a web app for phone and desktop, with state in JSON files and an opt-in multi-user mode on one OS account | Claude Code prompts answered from anywhere by keystroke (other CLIs as alerts only), Enter pressed again while a sent prompt sits in the composer, resume after a usage limit read from the screen, and an opt-in prompt-cache keep-warm | **read for ideas** |
| Opendray/opendray | Apache-2.0; Dart (the mobile client; the server is Go); 72 stars; pushed 2026-11-24 | a Go server on PostgreSQL with pgvector that runs six harnesses as TUIs in PTYs on one host, with a React web admin, a Flutter phone app and a large memory layer | lessons drafted only from at least two similar successful sessions with verbatim-checked quotes (off by default), a quarantine tier for memories written by outside apps, and Claude account failover on the rate-limit banner | **read for ideas** |
| kddige/kndl | MIT (LICENSE file); issues and pull requests are open to maintainers only; TypeScript; 2 stars; pushed 2026-10-24 | a Bun and SQLite hub where a team runs Claude Code or pi sessions in one microVM each on runner machines that dial out, and watches them in the browser | a per-person model gateway that keeps provider keys out of the sandbox for pi sessions on non-Anthropic providers only, and a written rule that only the person whose subscription a session spends may drive it | **read for ideas** |
| pioneerdotai/pioneer | MIT; Rust; 22 stars; pushed 2026-12-02 | a Rust gateway on PostgreSQL with pgvector and a native GPUI desktop app for workspaces and threads shared by several people and agents, driving Claude Code, Codex and OpenCode | retrieval over past threads that checks the asker's workspace and private-thread membership in one SQL query, typed memory with a candidate policy, and a cited-turn contract for self-improvement | **read for ideas** |
| maddada/ghostex | MIT (the LICENSE file holds the MIT permission text without a title line; its README says "Free and open source under the MIT License"); Rust; 1,795 stars; pushed 2026-12-02 | a native Rust desktop app (GPUI, Ghostty terminals) over a local Rust daemon on SQLite, for one person per instance, that keeps about 20 harnesses alive in their own session daemons (twelve with a structured mode, opt-in beyond Claude Code, Codex and Antigravity) and lets coordinator threads brief worker threads on any of the person's computers | server rules on decision prompts (answer buttons required, a recommended answer that must be one of them, a to-do with nothing to act on refused); a question kit inside agent-written HTML mockups whose picks go back to the agent; approval cards of whole Claude Code and Codex sessions relayed to one coordinator chat and answered there | **read for ideas**: the server rules on decision prompts and the question kit in HTML mockups; one person on SQLite per machine, no cost per task, many parts off by default, about 185 commits a day |
| aicodeking/pandacode | PandaCode License, MIT text with an added clause (LICENSE); Rust; 1,569 stars; pushed 2026-12-02 | a Tauri desktop app, one Rust process on SQLite for one person, also headless as `pandacode serve`, that drives 26 harness ids by the code over their own protocols or ACP, with a four-stage task board, an architect lead with workers, cloud runs on machines in the person's own account, and per-task tokens and estimated cost for Claude Code, Codex and Pi | an automatic move of a running Claude Code or Codex conversation to another subscription account at a usage limit, by copying the harness's session file (off until a pool is turned on; whether the providers' terms allow it is not confirmed); a cost and success policy that picks a worker's model and, when the lead dispatches a replacement, escalates or retries the same model on another harness; a council score gate with a round limit and a person's Accept as exits; workers scheduled by declared file scope in one checkout | **read for ideas**: the automatic account switch at a usage limit, the model router with escalation and the council score gate; one person on SQLite, no decision record or budgets, and a fork-attribution clause added to its MIT licence |
| eddy961206/roundtable | MIT (LICENSE file); Go; 1 stars; pushed 2026-11-19 | one Go binary with a local web page where Claude Code, Codex, Antigravity and OpenCode seats talk in one room, debate in rounds and split work into worktree parts merged through a queue and reviewed by another vendor's model; one person at the machine, with invited viewers and members only in community spaces | a decision marker with four required fields (decision, evidence, dissent, unverified) whose active cards enter every seat's standing brief, made active through a local API with no sign-in that any local process or agent can call; a cross-vendor review protocol with server-issued finding ids, per-finding replies, a recheck at the new head and a recorded waiver; TLA+ specs of turn delivery, waiting, the merge queue and the remote lease, each with configs that remove one guard | **read for ideas**: required dissent and unverified fields on decisions, active decisions fed into every agent's brief, and the per-finding cross-vendor review; a local tool on files from one maintainer, with no commit since 2026-11-20 |
| fwdai/fletch | AGPL-3.0-only; bundled libkrun is Apache-2.0 and libkrunfw GPL-2.0; Rust; 37 stars; pushed 2026-12-02 | a Tauri macOS desktop app over a Rust engine on SQLite, also a headless host, for one person, that runs six harnesses in libkrun micro-VMs or Seatbelt profiles, with a roadmap queue a PM agent fills and workflows that are a flat list of steps with commit or verdict gates | in a context layer that is a pilot and off by default: landing rules by author kind, a 'the user said it' source accepted only with a verbatim quote of the user, and a per-turn extractor whose proposals are always held for review; holds a PM agent may place but only a typed user command releases; a third-party code graph served to every agent over MCP; a log of every connection and an ask-first posture per host on local micro-VMs | **read for ideas**: the author-kind landing rules, the quote-verified trust check and the one-way holds; the pipeline of named agents with loops, joins, approval gates and budgets that its README describes is not in the code, and workflows refuse projects whose agents run in a box, the default on a Mac |
| getnoyau/noyau | LICENSE is headed GNU Affero General Public License, Version 3. The package manifest declares AGPL-3.0-only. The repository also contains NOTICE, TRADEMARK.md, COMMERCIAL.md and CLA.md.; JavaScript; 0 stars; pushed 2026-12-03 | one self-hosted Node.js server with a React web client, an Electron shell and a Docker image that runs ten named harness TUIs plus ACP agents and a custom command in tmux, with a kanban, a conversation view beside the real terminal, per-turn diffs with comments, and several people with admin and user roles, passkeys and invitations; state in JSON files | approval cards read off a harness TUI's own permission menu and answered by keys (English menu footers only); an inbox that finds questions in agents' replies by pattern, with a 'not a question' list a person builds (judging which were answered needs an outside model endpoint not in the repository); an OpenAI- and Anthropic-compatible gateway in the same server with per-user keys, encrypted upstream keys, per-model access and per-key usage | **read for ideas**: screen-read approval cards, pattern-found questions with a taught exclusion list, and the per-user model gateway; JSON files, two roles, no cost by task, a history squashed into one commit, and AGPL with attribution and renaming terms |
| nodelike/sikemux | MIT License; Rust; 59 stars; pushed 2026-12-03 | a Rust workbench for one person per core: a background core on JSON files, a GPUI desktop app, a headless host and phone apps, with native drivers for nine harnesses plus ACP, a chief chat per project, goals with agents' decisions and a memory layer; several people only through a separate TypeScript and PostgreSQL accounts backend | knowledge entries with an executable test (a path exists, a host answers) re-run every 6 hours and kept out of briefs while failing; an overrule of an agent's decision that tells dependent agents to undo work and routes that kind of decision to the person from then on, with Undo; a repeated correction retired into a lint or land check once its commit is verified as landed; model-free consolidation of agent-written notes with per-change Undo and git-anchored staleness | **read for ideas**: put forward only as a rival for one place |
| OrlojHQ/meridian | Apache-2.0 (LICENSE file); Go; 0 stars; pushed 2026-12-02 | a self-hosted Go daemon on SQLite that runs each task in its own Docker or Kubernetes sandbox, drives seven harnesses through structured adapters, lets a lead spawn subagents of other harnesses under a stored grant, and serves web, Tauri desktop and TUI clients, with an OIDC team mode in which each member's work is private | a provider gateway that keeps API keys and subscription tokens out of the sandbox for every provider; a git gateway that lets through only the ref update a person approved; a lead's grant whose limits are checked in SQL and whose unattended authority lapses unless an operator acts; project checks run after each turn, failures sent back to the agent before a person is asked | **read for ideas**: the provider and git gateways, the grant with its unattended lapse, and check-and-rework before a person is asked; no task board, decision records or cost counting, and its own documents support it only for one person or one trusted team |
| subhansh-dev/nemi | MIT (LICENSE first lines).; TypeScript; 2 stars; pushed 2026-10-17 | a VS Code extension and a small Node relay server where several people, named by a display name and one shared token, share a task session with a lane each; each lane runs Claude Code, Codex or OpenCode as unattended CLI turns on its owner's machine | decisions, gotchas and conventions pinned to a file and commit and flagged when git shows the file changed since; in its code the flag is cached until the window reloads, each viewer checks their own checkout, a failed check reads as unchanged, and the notes are not kept in git | **read for ideas**: a decision or rule anchored to a file and commit and flagged for re-review when the code moves; about two days of commits and none since 2026-10-17, no sign-in, no ownership checks and no token counts |
| tznc/treq | Apache-2.0 (LICENSE file); Rust; 6 stars; pushed 2026-12-03 | a Rust desktop app (a Tauri host drawing GPUI windows) that runs six harness CLIs as TUIs, each in its own Jujutsu workspace, with a diff and review view of hunks, commits and the stack, and a hosted Supabase side for organizations, config sync and cloud machines; one person per install, no token counts | dependent agent workspaces kept stacked: rebased when a parent commits, is removed, is retargeted or merges (it rests on jj recording conflicts, so it does not carry over directly to git worktrees and squash merges); review agents whose line comments carry suggested replacements the person applies, resolves or dismisses, each outcome logged | **read for ideas**: restacking dependent agent workspaces, and agent review comments the person applies, with logged outcomes; no tasks, decisions, named agents, memory, token counts or shared instance, and its core rides on Jujutsu |
| JonathanRiche/verde | MIT License; Zig; 37 stars; pushed 2026-12-02 | a native Zig desktop app with a headless session daemon on SQLite that tiles GUI chats for nine harnesses by the code (and custom ACP agents) beside TUIs, terminals and a browser, with web and phone clients, for one person with several devices | attribution of uncommitted changes to whichever concurrent chat made them in one shared checkout, with 'unclear' claims left to the person and commits of chosen hunks through a private index; named resource leases (a port, a build, the browser) agents take before use; small: fingerprinted memory lines with an Undo log, and an access card before a named agent works outside its scope | **read for ideas**: per-chat change attribution with hunk commits in a shared checkout, and resource leases between agents in one checkout; most of the rest overlaps T3 Code, with no board, decision record, several people or cost per task |
| harnessdesk/harnessdesk | MIT; TypeScript; 0 stars; pushed 2026-12-03 | a macOS Electron app, hosted on gitlab.com, around a loopback Node host on SQLite and files, for one person, that drives Codex through its app-server and other agents over ACP (Claude Code and Cursor through bundled bridges; 15 known agents by the code, 23 harnesses by its README), with chat, a diff and merge view, terminals, a Team board of six columns computed from evidence, and named agents with permission ceilings | Flows: YAML statecharts committed per repository, with a per-person layer serving every project on the machine, rules guarded by outcomes, findings and evidence, loops from review to fix and round budgets; review roles refused a seat unless the vendor read from the agent's own configuration differs; findings as an event-sourced ledger; parallel attempts with an optional judge (off by default) | **read for ideas**: put forward only as a rival for one place |
| erfanzar/Xerxes-Agents | Apache-2.0 (LICENSE); TypeScript; 34 stars; pushed 2026-12-02 | a Bun daemon on SQLite behind an Electron app (macOS builds), a terminal UI, a VS Code extension and a phone web app served by a separate Hub with people, roles and grants, binding Claude Code, Codex and Antigravity per thread over ACP or per-turn CLI runs, with swarms of its own agents in worktrees and a token ledger per round and task | an Autopilot that answers agents' pending questions for the owner within an expiry of at most 30 days, with a watch-only mode that only records what it would have answered; reflection proposals rejected unless they quote lines the host finds in the trajectory; lessons whose evidence the host resolves, committed in the repository | **read for ideas**: Autopilot with its watch-only mode and expiry, reflection proposals held to quoted trajectory lines, and lessons with host-resolved evidence committed to the repository; no board, decision record or document review, and as a chat workspace it is close to T3 Code in shape |
| saadnvd1/agent-os | MIT (LICENSE); TypeScript; 18 stars; pushed 2026-12-02 | a self-hosted web app for one owner, one Node server with Next.js on SQLite, that runs 13 agent CLIs and a shell in tmux by the code, chats over five drivers, and has an orchestrator bound to Claude Code that merges pull requests through gates bound to the head commit and keeps a queue of asks; no desktop source in the repository | a loop guard that sends a task to a person when the same gate fails the same way on consecutive commits (only at tier 'production', not the default); a review or approval kept over a rebase when git patch-id is unchanged; asks capped at 10 per workspace with a 6-hour cooldown on a declined subject, hard-line kinds by keyword and passkey-signed approvals; a ratchet on cost per merged pull request | **read for ideas**: the failure-signature loop guard, the patch-id rule for a rebase, the ask cap with its cooldown, keyword hard lines and passkey signing, and the cost ratchet; its brakes are off by default, its orchestrator has full access by default, and most of the rest has counterparts in the Symphony and Paperclip |
| GoDiao/dreamcoder | MIT (LICENSE); its CLI is derived from Claude Code's source, whose relicensing is not confirmed, and four files say LGPL-3.0-or-later; TypeScript; 515 stars; pushed 2026-12-01 | an Electron desktop app for one person over a Bun sidecar on plain files that runs one harness, its own fork of Claude Code's source, with a board whose cards are driven by the sessions holding owner and reviewer roles and a Needs me view | board actions (cancel, a change to another creator's criteria, self-review) asked in the session's own permission prompt, enforced only in the forked CLI and not on its server; two research notes in Chinese, a survey of 23 agent-board projects and a comparison of seven boards' data models | **read for ideas**: its two research notes on agent boards and board guards asked through the session's permission prompt; one forked harness for one person on a file store, with a CLI derived from Claude Code's source, an MIT LICENSE file for the whole repository and four LGPL-3.0 files its notices do not name |
| daoleno/mewla | Apache-2.0 (LICENSE, NOTICE; TRADEMARKS.md for the name); Go; 16 stars; pushed 2026-12-03 | a per-computer Go daemon on SQLite with its own PTY host, a lead agent and Workers on six CLI harnesses, reached from one TSX client for Android, iOS and the web and a Rust Mac app shell, with hosted relay, account and mail services; for one person | a progress judge: a small model writes 3 to 8 weighted outcomes from a task's brief and marks each only from evidence (a commit, a passing run, a posted review), capped at 99% until the lead accepts; a routing table by kind of task that the lead rewrites; a daily batch of expired waits and a runtime close the lead can reopen; a judgment of each push from what the person did after | **read for ideas**: the evidence-based progress judge, with the lead's routing table, the daily batch of expired waits and the judgment of pushes as narrower variants; one person, phone-first, with no board, roles, several people or cost per task |
| ap9000/toolroll | MIT (LICENSE); TypeScript; 0 stars; pushed 2026-12-02 | one Node daemon on SQLite that queues coding tasks, hands each to an installed agent CLI in its own worktree under an OS sandbox, runs the project's checks and returns the result for a person to approve; a web console, a Rust TUI and Swift macOS and iOS apps are clients of its HTTP API | a budget gate that lets subscription-billed work through a used-up hard budget while API work waits, with budgets per person and a dollar cap per build attempt sealed into the approval; learned edits proposed only with verbatim evidence from two distinct sessions; the per-phase route sealed into the approval; ACP binaries checked before use; an OS sandbox per local harness run | **read for ideas**: the budget gate that passes plan-billed work, the two-session evidence rule with rule-based lesson notes, routes sealed into approvals, ACP binary attestation and an OS sandbox per local harness run; its flows and subagents belong to one repository, so it does not meet the need for pipelines and named agents shared by projects |
| ELU-Labs/elu | MIT (LICENSE); JavaScript; 74 stars; pushed 2026-12-03 | a Node command-line app with a full-screen terminal UI and a background conductor, on JSON and JSONL files, that runs Claude Code, Codex, Antigravity and Grok Build in worktree sessions with an orchestrator, named bots on schedules and a kanban, shared between teammates' computers peer to peer over Hyperswarm | facts that carry a source and a quote (checked only against project files) feeding shared memory lines written only on the owner's yes; learning offered only to turns on the owner's own messages; serverless sharing of projects, sessions and one board with a signed roster | **read for ideas**: source-and-quote facts feeding memory written only on the owner's yes, and learning only from the owner's own words; at its default level the orchestrator has no dollar cap and may approve for the owner, and its terminal-only, file-backed, peer-to-peer shape does not fit one backend |
| mujacica/tade | MIT (LICENSE); TypeScript; 0 stars; pushed 2026-12-02 | a terminal control room for one person, one Node process that starts agents on six harnesses in node-pty or tmux lanes, runs a headless orchestrator, derives task state from git and processes, runs the project's checks and keeps an event journal; also headless on a VPS and reached from a phone web view; macOS and Linux | a mistake confirmed twice in a project turned into a parked task to add a deterministic check, by a rule counted in code; replay of landed tasks on a candidate model scored by checks, the original tests and cost per landed task; CI gate jobs read from the workflow files and run locally; races across harnesses picked by facts; immutable versioned templates with a repository as an input; a merge-tree conflict forecast | **read for ideas**: mistakes seen twice turned into proposed checks, replay of landed tasks scored by cost per landed task, CI gates read from workflow files, races across harnesses and immutable templates that run across projects; one person, with no shared server, board, decision record in git or named agents |
| goat-si/goat | LICENSE states MIT; NOTICE and bundled-component licence files are present.; TypeScript; pushed 2026-12-03; default-head commit 2026-12-03 | a T3-derived desktop, web and mobile application with persistent bots, fleet goals, decision authority and revisioned memory | Implemented fleet reconciliation claims actions before execution and checks uncertain launches. Memory summaries recheck sources and exclusions inside the commit transaction. Memory access depends on policy readiness and enabled grants; fleet execution is configuration-dependent. Fleet activation and runtime reliability remain unconfirmed. Named agents and decisions overlap Orkas, Symphony and Paperclip. Memory and agent access default on, subject to ready policy, task-grant ceilings and dispatch scopes. | **evaluate in full** |
| musterhq/muster-code | MIT in LICENSE; notices in THIRD_PARTY_NOTICES.md; TypeScript; pushed 2026-12-01; default-head commit 2026-11-25 | a desktop coding app that checks out Paperclip tasks through authenticated APIs, keeps a local lease/outbox and conditionally hands work back for review | Authenticated checkout/lease/outbox links personal work to Paperclip. Default automatic Git hand-back requires new work and post-change successful tests when configured. Plain folders gate tests only when a run exists; explicit done can bypass their change check and skip countdown. Blocking interactions hold it, nonBlocking questions do not. It sends work to review. Hindsight/Docker need configuration; behaviour is unmeasured. | **read for ideas**: put forward only as a rival for one place |
| selfref/t3code-aecode | MIT in LICENSE; TypeScript; pushed 2026-11-15; default-head commit 2026-11-15 | a T3-derived session app with default-on scoped MCP memory, optional full-access peer synchronization and an explicit native-memory coexistence policy | Default-on user/environment/project memory exposes MCP recall/save/forget. Peer sync defaults on but requires eligible full-access links. Supported native memory is suppressed while this memory is active; Claude receives a session-start digest. Identical automatic injection in other harnesses and daily rebase success are unconfirmed. | **read for ideas**: Read explicit native-memory coexistence and scoped peer contracts; generic memory already exists in the four, without proof of uniform provider behaviour. |
| zenstaff/zenstaff | MIT in LICENSE; separate hub terms not verified; TypeScript; pushed 2026-11-15; default-head commit 2026-11-15 | a T3-derived desktop and session app with staff/company modules, conditional company memory routing and an optional external governance hub | A conditional Claude launch hook routes native memory to a company folder; no company resolver means upstream behaviour. Hub bridge interfaces expose roles, hosted memory and client approvals, but those require a separate service whose implementation/terms were not verified. Daily upstream merging is a repository claim. | **read for ideas**: Read the company memory hook and explicit local/hub boundary; multiplayer and hosted learning cannot be evaluated from this client repository alone. |

### omnigent-ai/omnigent — read for ideas

Read at `77f2bcdf` (2026-12-02), 1,395 commits in the four weeks before. Licence: Apache-2.0 (the
NOTICE names Databricks, Inc.). About 1.34 million lines in 10,276 files.

**What it is.** A Python server, host daemon and runner with web, Electron, iOS and Android clients.
It drives CLIs kept running in tmux: 26 harness ids by the code (its README lists about fifteen),
plus any ACP CLI. Several people use one server.

**What it adds that none of the four has:**

- A web and phone chat over the vendor's own running TUI: messages typed into the pane, answers read
  back through hooks, transcript and an MCP relay, PermissionRequest prompts as approval cards, and
  take-over of the terminal at any time (omnigent/harnesses/claude_native/bridge.py, hook.py).
- Live sharing of one session between people at read, edit and manage levels, co-driving on the
  owner's machine or forking to one's own; memory is refused in sessions shared for editing
  (omnigent/server/routes/sharing.py). T3 Code's guest links already let a guest watch a thread live
  and propose messages; new against the four are the edit and manage grants, co-drive and fork.
  k-k1/agent-fleet, read for ideas, also shares sessions read-only or read-write.
- Policies as Python or CEL functions returning ALLOW, DENY or ASK at four phases, stacked server,
  agent and session, enforced on the CLI's built-in tools through native hooks for seven harnesses;
  not for antigravity, not confirmed for cursor, qwen, goose and kiro (omnigent/policies/,
  omnigent/native/native_policy_hook.py).
- A budget written as a policy that, past its cap, denies only while the session stays on an
  expensive model, and a per-user daily cap (omnigent/policies/builtins/cost.py).

**Nearest in the four:**

- Symphony: launches TUIs in terminals with no chat over them; fixed allow rules; one owner per
  machine; tokens and cost per task.
- T3 Code: drivers over SDKs and app-server, not the TUI; guest links through which a guest watches
  a thread live and can propose messages; attached viewers sharing one terminal.
- Orkas: messages into a running CLI turn; an approval bridge.
- Paperclip: sandboxes from nine provider plugins, so Omnigent's cloud sandboxes add nothing;
  declarative per-call rules for its tool gateway; several people per company, not co-driving one
  session; richer budgets.

**What taking it would mean.** Taken as a base ([the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full)), a Python server
in place of T3 Code's, landing about 50 commits a day; Databricks ties run through the default
install, and telemetry is on by default. Lifted into the Symphony's Rust server, little code would
move: its agent YAML spec and policy schema are documented formats to mirror.

**Verdict: read for ideas.** This project received 3/3 votes as a rival for one part and 0/3 as an
addition to the four together. 0 of the three judgments on the first question and 0 on the second
were marked borderline. The Python server includes session grants and co-driving. Memory, workflows,
journals, Spaces, two cost views, the proactive agent, the new pull-request page and Factory require
activation. The project’s board of sessions, shared pull-request panel and policy page are on by
default. Sharing, policies and costs were not exercised. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### intent-hq/intent — read for ideas

Read at `d90d4cc` of the meta repository (2026-12-02), with intent-hq/intentd at `c57b587c` and
intent-hq/cloudlands-fe at `bbec27e`. The daemon had 930 commits in the four weeks before. Licence:
Apache-2.0; the NOTICE says it began as 'Intent by Augment'. The iOS app is private and was not
read. About 1.7 million lines of non-test code.

**What it is.** A headless Rust daemon (intentd, SQLite) holding workspaces, specs, tasks and
agents, with Electron desktop and phone clients. It drives 12 harnesses over ACP (13 registry
entries, one a test mock). Several people use one daemon, with hashed credentials and owner,
collaborator and manager roles.

**What it adds that none of the four has:**

- A specialist file format: one Markdown file per named agent, with harness, model, effort,
  delegation team and aliases in front matter, resolved project, then user, then bundled; some keys
  inherit from lower tiers, and Claude Code agent files are read as fallbacks (intentd:
  crates/intent-services/src/specialists.rs). Orkas already has named agents global to a user, with
  a permission policy that Intent's specialists lack.
- A per-adapter table of how each ACP harness reports usage: per turn, last request only,
  cumulative, or not at all (intentd: crates/intent-services/src/usage_semantics.rs).
- Tasks written as '@@@task' blocks inside a living spec, parsed with depends_on and conflicts_with,
  and delegated by task id (intentd:
  crates/intent-services/resources/specialists/v3.19/developer.md).
- Wake conditions checked by an agent-written QuickJS script the daemon runs on an interval
  (docs/ARCHITECTURE.md).

**Nearest in the four:**

- Symphony: one Rust server with per-person sign-in; a board with dependencies; task links inside
  documents; cost per task.
- T3 Code: one server for desktop, web and phone; delegated child threads; a usage dashboard.
- Orkas: named agents in agent.json with harness, model and permission policy; ACP sessions.
- Paperclip: ACP usage capture with cost from usage_update; plan revisions turned into child tasks;
  issue monitors that wake an agent; people with roles and invites.

**What taking it would mean.** Its Rust ACP layer (about 90,000 lines) sits behind a trait a host
could implement; usage_semantics.rs ports alone. Its PostgreSQL store is complete but unshipped.
intentd owns all state, so it is a second backend unless one domain is ported into the other. The
public repositories are a read-only mirror, and code search depends on the original vendor's auggie
CLI.

**Verdict: read for ideas.** This project received 3/3 votes as a rival for one part and 0/3 as an
addition to the four together. 0 of the three judgments on the first question and 0 on the second
were marked borderline. A Rust daemon admits multiple people. The source reading did not establish a
shipped PostgreSQL store, tokens for pi, auggie, droid or cortex, invite links without the tunnel
setting, or an end-to-end shared session. No budgets, decision records or memory layer were found.
See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### madeinorbit/podium — read for ideas

Read at `6aa4d03f1` (2026-12-02), about 3,560 commits in the four weeks before, in bursts: none
dated 26 to 29 November and about 55 in the last week. Licence: Apache-2.0; a hosted cloud module
(tenancy, billing, managed agents) is private and not in the repository. About 1.12 million non-test
lines.

**What it is.** TypeScript on Bun: a server on SQLite or PostgreSQL, a daemon per machine that wraps
agent CLIs, and web, Tauri and mobile clients. Agents operate an issue tracker through a CLI and MCP
tools (subtasks, dependencies, coordinator seats), joined with chat and terminal sessions over seven
harness adapters by the code (its README names six): Claude Code, Codex, Grok, OpenCode, Cursor, Pi,
Antigravity. Members, grants, tokens per issue, workflows and profiles are in code. A concierge
thread per repository files issues but never implements.

**What it adds that none of the four has:**

- Merge trains: approved issues batched, tested on an integration commit, held or repaired on
  failure, each landing leaving a receipt the store refuses to change
  (apps/server/src/modules/shipping/service.ts). The Symphony keeps a receipt too, but lands one
  task at a time.
- Prompts and questions of a stock TUI classified from its screen into durable, de-duplicated asks,
  answered on the web or by a supervising agent (`podium interactions answer`)
  (apps/server/src/modules/interactions/service.ts).
- Concertmaster: a session read through a curated chat whose only voice is `say` messages and
  numbered asks (question, decision, todo) with who settled them
  (apps/cli/src/concertmaster-cli.ts).
- Agent profiles as ordered harness, model and effort candidates, the first the target machine can
  run being picked, stored as `.podium/agents/<name>.md` (apps/cli/src/profile-cli.ts).

**Nearest in the four:**

- Symphony: a board with subtasks, dependencies, asks and a waits-on line; landing by pull request
  with a receipt.
- T3 Code: delegated child threads; side threads; usage by provider and model, not per task; linked
  machines.
- Orkas: commander dispatch; ordered model fallback inside one agent.
- Paperclip: sub-issues, blockers, approvals; daily caps; remote execution.

**What taking it would mean.** Taken as a base ([the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full)), a TypeScript
server with about 118 tables of its own in place of T3 Code's. Lifted into the Symphony's Rust
server, no code would move: the formats to adopt are the receipt fields, the pending-interaction
record and the profile file.

**Verdict: read for ideas.** This project received 3/3 votes as a rival for one part and 0/3 as an
addition to the four together. 1 of the three judgments on the first question and 1 on the second
were marked borderline. Multiple people were not tested end to end. Tokens were counted for four of
seven harnesses and were complete only for Claude Code. Moving a session to another host covers
Claude Code and Codex. No budgets, memory layer, decision records in Git or document review were
found. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### spacering-net/codeg — evaluate in full

Read at `0f2731fc` (2026-12-03) from a clone of its last four weeks: 688 commits, about 86% from one
author address. Licence: Apache-2.0. About 556,000 lines of Rust and 464,000 of TypeScript without
tests, a count from the code.

**What it is.** One Rust backend built three ways: a Tauri desktop app, a headless server (Axum,
WebSocket, Docker) and an MCP companion injected into each agent CLI. It speaks ACP to twenty
built-in harnesses from a pinned registry (Claude Code, Codex and eighteen others) and to any other
ACP agent. A React client shows chat with tool cards and live diffs, a merge editor, a kanban of
worktree tasks through review to merge or pull request, token pages, and named assistants that
dispatch work to any open project. One SQLite file; one workspace with one owner, behind a shared
token or an identity-aware proxy, with no accounts or roles.

**What it adds that none of the four has:**

- Each assistant's persona, rules and memory as files in its own git repository, committed every
  turn, with an Undo card per change and a nightly consolidation landing as one revertible commit or
  a draft (src-tauri/src/personal_agent/workdir.rs, memory.rs, tidy.rs). Paperclip already has
  accepted diffs to instructions and revision rollback; new are the per-turn commit, per-change Undo
  and nightly pass.
- Proposal rules with no model that cool down after a dismissal and lower themselves after repeated
  ones (personal_agent/rules.rs).
- An action ledger that judges whether an interrupted call took effect from the receiving side's
  evidence (personal_agent/ledger.rs); its idempotence alone is not new.

**Nearest in the four:**

- Symphony: a board with dependencies and review; memory in the repository through reviewed commits;
  cost per task.
- T3 Code: an ACP runtime and registry agents; usage from transcripts; guest links.
- Orkas: named agents with background reflection; ACP family sessions.
- Paperclip: Reflection Coach proposals; configuration revisions with rollback; a cost API;
  companies as tenants.

**What taking it would mean.** The ACP layer is bound to its own state; what ports is the registry's
dated notes on each adapter and the upstream agent-client-protocol crate. The assistant folder
(SOUL.md, rules, USER.md, an index and typed entries) is a small format. As it is, it would be a
second backend: SQLite with FTS5 search and engines elected by file locks on one host.

**Verdict: evaluate in full.** This project received 3/3 votes as a rival for one part and 3/3 as an
addition to the four together. 0 of the three judgments on the first question and 3 on the second
were marked borderline. The Rust runtime keeps versioned assistant memory and forwards harness
permission prompts. Independent per-assistant project and tool grants and the effect of the optional
SpaceRing account remain unconfirmed. The account describes single-owner SQLite, list-price cost and
a beta assistant layer. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### runmaestro/maestro — read for ideas

Read at `f9ba4de` (2026-12-01), 277 commits in the four weeks before. Licence: AGPL-3.0.

**What it is.** A cross-platform Electron app for a fleet of agents and projects across many
harnesses, with Auto Run playbooks from Markdown, cost per session and a document graph.

**What it adds that none of the four has:**

- A link graph over Markdown documents (src/renderer/components/DocumentGraph/graphDataBuilder.ts).
- A run ledger with checks and review findings as rows, a task DAG, agent choice by capability and
  load, and a bounded fix loop (src/shared/agent-run/types.ts, src/shared/pianola/).
- Rules for live harness prompts learned from transcripts, staged for approval, high risk always
  escalated (src/shared/pianola/).
- Markers in a Markdown checklist that pause for a person, halt or set the model
  (src/shared/autorunMarkers.ts); screening of untrusted issue text (src/main/cue/cue-susfactor.ts).

**Nearest in the four:**

- Symphony: Dependencies, staffing and review verdicts; triage auto-approve from the owner's
  answers; a document reader with links but no graph.
- T3 Code: Cost across eight harnesses; diff with inline comments; Markdown preview.
- Orkas: A run board with retries; approval prompts.
- Paperclip: Not indexed for this sheet.

**What taking it would mean.** Read and re-implement small pure modules; AGPL-3.0, one person per
install, telemetry on by default.

**Verdict: read for ideas.**

### getpaseo/paseo — read for ideas

Read at `5b2aa7e0` (2026-12-02), 820 commits in the four weeks before. Licence: Apache-2.0 (GitHub
reports NOASSERTION because of a preamble).

**What it is.** A T3-Code-like environment with one daemon for desktop, mobile, web and CLI clients,
many harnesses, worktrees, diffs, and a container image for the daemon. Its team features are in a
separate early repository, getpaseo/hub.

**What it adds that none of the four has:**

- Workflow runs keyed by a subject with a policy for a second event on the same subject, and gates
  with a recommended choice and a timeout (packages/workflows/src/ir.ts; version 0.1.0 of
  2026-11-29).
- Prompts denied with an instructive message in unattended runs and their descendants
  (packages/server/src/server/agent/unattended-permission-policy.ts).
- Slack and Discord thread intake with one session per thread (public-docs/hub/concepts.md, docs
  only).

**Nearest in the four:**

- Symphony: One Rust server and React client; a workflow with gates; plugins as blocks.
- T3 Code: A near twin: the same harness protocols, worktrees, diffs, mobile, relay and schedules.
- Orkas: Desktop only.
- Paperclip: A server with a web UI and Docker.

**What taking it would mean.** A few small ideas; the workflow package is three days old with no
consumer.

**Verdict: read for ideas.**

### stablyai/orca — read for ideas

Read at `5252c951` (2026-12-02) from a clone of its newest commit only, because of its size; its
8,437 commits in the four weeks before were counted in a separate clone without file contents.
Licence: MIT; the connector service for Slack, Linear, GitHub and Discord is not in the repository.
About 4.2 million lines of non-test source, most not read.

**What it is.** An agent IDE for one person's coding agents, in TypeScript: an Electron app, a
daemon per machine that keeps sessions alive and serves paired desktop, web and mobile clients, a
CLI agents call, and relay services run in the maintainers' cloud. State is SQLite per host. 22
agents have a native chat; 44 more run as terminals. Named bots with SOUL.md and MEMORY.md are asked
from Slack, Linear, GitHub or Discord through the hosted service.

**What it adds that none of the four has:**

- A nightly memory tidy-up: a run with no tools reads up to 20 recent chats and the bot's memory and
  returns a draft under hard limits (6 new facts, 20 lines filed, a 60-fact target) that the host
  validates and applies with a history. It reads only the owner's lines and the bot's replies, keeps
  facts the owner stated, the owner's decisions and lessons from the owner's corrections, and drops
  lines that look like secrets (src/main/bots/bot-memory-tidy-up.ts).
- Look around: a scheduled run per bot that lists next steps instead of acting, kept read-only by a
  command allow-list the host enforces; for Claude and Codex bots only
  (src/main/bots/bot-look-around-policy.ts).
- A per-bot item list with a 'done means' line, and 'recommended' and 'multi' as typed fields of its
  questions (src/shared/bots/bot-item-ask.ts).

**Nearest in the four:**

- Symphony: outbound Slack notices; repository memory plus count-triggered dream tasks when
  configured; these review closed task records rather than nightly chats; decision cards with a
  recommended option.
- T3 Code: inline comments on diffs sent to the agent; workflow questions under 'Needs you';
  delegated tasks in worktrees; usage from transcripts with plan limits.
- Orkas: named agents with memory tiers; background reflection that no person approves.
- Paperclip: anchored document annotations; a Slack channel and a GitHub review bot; Reflection
  Coach proposals a person accepts; a decisions queue.

**What taking it would mean.** Little code: modules bound to Electron and its own SQLite wrapper.
The bot home layout and the question shape are small formats. Several people share a host only by
name: a paired desktop carries an unverified account claim and its messages are tagged with a name
and computer, with permission tiers per device but no users or roles.

**Verdict: read for ideas**: the bounded, host-checked nightly tidy-up and the read-only Look
around. Its size and pace rule out following it.

### manaflow-ai/cmux — read for ideas

Read at `1d4e8127` (2026-12-02) from a clone of its newest commit only, because of its size; its
1,005 commits in the four weeks before were counted in a separate clone without file contents.
Licence: GPL-3.0-or-later for the macOS and iOS apps, CLI, cmux-tui and coderouter; BUSL-1.1, not
open source, for web/, several workers/ and services/ directories and a relay; contributors sign a
CLA. About 2.4 million lines.

**What it is.** A native macOS terminal (Swift, libghostty) hosting many agent TUIs, with a CLI and
socket, a Rust multiplexer, a Go daemon for SSH and cloud VMs, an iOS app and, in its BUSL parts, a
hosted backend. Its open part has no tasks, board, decision record, roles, cost per task or shared
instance.

**What it adds that none of the four has:**

- Answering the prompts of agents running as their own TUIs from one Feed and from notification
  buttons: the harness's hook blocks on a socket for up to 120 seconds and falls back to the TUI.
  Full for Claude Code (permissions, plans, questions), tool-call prompts for about nine other
  harnesses, and Codex only under `cmux codex-teams`, where cmux owns the app-server connection,
  because Codex runs these hooks before its own auto-review (docs/feed.md;
  CLI/CMUXCLI+AgentHookDefinitions.swift).
- 'Open terminal as chat': a web page that follows a running Claude Code or Codex TUI by tailing its
  transcript and types prompts back, behind a flag (agent-chat/README.md).
- Agent messages held while the recipient waits on a person's prompt, in an envelope that says the
  message is not from the operator, with a reply-to id (docs/agent-messages.md).
- A host CLI with the verbs the Symphony uses its terminal host for (new workspace with a command,
  split, send, read screen), plus each pane's agent state from hooks (docs/cli-contract.md).
  Untested as a stand-in.

**Nearest in the four:**

- Symphony: reports BLOCKED by sampling screens; delivers agent messages over a socket with an
  outbox; a read-only snapshot of a session.
- T3 Code: answers prompts only for processes it drives; a one-time session import.
- Orkas: a CLI approval bridge for its own runs.
- Paperclip: runtime requests for its own runs.

**What taking it would mean.** No code: Swift, GPL, and BUSL server parts. The hook recipes and
decision shapes (docs/agent-hooks.md, docs/feed.md) can be rewritten from the documents, with their
trust flags: the Codex wrapper adds --dangerously-bypass-hook-trust, and Claude Code is launched
with --allow-dangerously-skip-permissions.

**Verdict: read for ideas**: a board-side PermissionRequest hook with a soft wait for the Claude
Code sessions the board launches. Hibernation of idle agents is off by default. The hook matrix,
hibernation and message delivery were read from its documents, not line by line.

### farion1231/cc-switch — read for ideas

Read at `55f5db0` (2026-12-02), 697 commits in the four weeks before. Licence: MIT. About 360,000
lines: 184,000 of Rust and 176,000 of TypeScript.

**What it is.** A Tauri 2 desktop app with a Rust backend and a React front end, one process per
machine and no server. It sets the API provider, MCP servers, skills and prompts of up to 18
coding-agent clients (its README's title names twelve), runs a local proxy in front of them, and
installs and upgrades the harness CLIs. It has no tasks, agents, decisions, people or memory.

**What it adds that none of the four has:**

- A field-ownership rule for switching providers in six harnesses' own global config (Claude Code,
  Claude Desktop, Codex, Gemini CLI, Grok Build, Antigravity): it rewrites the endpoint, auth, model
  and protocol keys, adds named provider-exclusive keys and removes them on switching out only if
  unchanged, and leaves other keys alone (src-tauri/src/live/floor.rs).
- A write engine for those files: patchers that stop on a parse error (TOML and .env keep their
  layout; JSON keeps keys, values and order but may rewrite escapes and numbers), first-write
  backups, a hash compare before rename, a per-app lock and multi-file operations rolled forward
  after a crash (src-tauri/src/live/engine.rs; src-tauri/src/mode/operation.rs). The compare is
  optimistic: a harness writing between re-read and rename still loses its write. MCP, prompts,
  skills and the other twelve clients use plain atomic writes, and a prompt write replaces the
  person's whole global instructions file.
- A map of where up to 18 harnesses keep instructions, MCP servers, skills and CLI installs in a
  person's own folders (src-tauri/src/prompt_files.rs; src-tauri/src/mcp).
- A local proxy with tokens and cost per request keyed by the harness's session id, circuit
  breakers, failover, and a mode that refuses silent fallback; redaction of secrets is off by
  default and, when on, skips tool results unless a second switch is set (src-tauri/src/proxy/).

**Nearest in the four:**

- Symphony: installs skills, allow rules and hooks per project; tokens and cost per task.
- T3 Code: a per-harness capability contract; CLI install; usage by provider and model.
- Orkas: MCP handed to CLIs; CLI upgrade.
- Paperclip: skills and instructions written into 12 adapters' run-scoped homes, not global folders;
  retries on provider limits.

**What taking it would mean.** The live/ engine (Rust, MIT, about 6,800 lines) could be lifted for
provider files. Its notes are mostly in Chinese; harness formats change monthly.

**Verdict: read for ideas**, for settings and several harnesses. Its cost is by provider, model and
session, not by task, though the session id is a point a task record could join. Its README carries
sponsor advertising for API relays.

### sno-ai/sno-station — read for ideas

Read at `1cfd03c` (2026-12-01), 471 commits in the four weeks before. Licence: Apache-2.0. About
119,000 lines. The `sno` command that drives it is a separate program whose public repository holds
only a downloading launcher; its core source was not found. Behaviour is split across this
repository, sno-ai/sno-station-skills and that closed CLI.

**What it is.** A terminal-only layer over six CLIs, one person per machine: a local memory engine
on SQLite, Bash over tmux and Maildirs for agent mail, a quota checker, and a Rust receiver for mail
between machines. No board, no server for several people, no GUI.

**What it adds that none of the four has:**

- A reviewer that must be another vendor's model, picked by remaining quota; review is refused
  rather than downgraded when no other vendor answers. The reviewer runs without tools and sees only
  the files passed to it (skills/J-peer-review-and-audit/peer-review/skill/SKILL.md in
  sno-ai/sno-station-skills; apps/subscription-quota-check).
- A findings ledger: one row per finding keyed by file and title across rounds, a status only a
  person sets, caps on review rounds, and a receipt naming reviews not covered. Settled rulings can
  be printed for the next review but are not fed to it automatically (same SKILL.md).
- Hand-over of running work to another CLI harness at a quota threshold, with a brief naming branch,
  commit and next step; written as skill instructions, outside scripts and closed CLI commands, none
  read.
- A short agent-mail contract: RFC 5322 cards in Maildirs with X-Work, X-Type and an X-State
  lifecycle, To as action and Cc as informed (apps/reach/spec/headers.md).

**Nearest in the four:**

- Symphony: a reviewer must be another session, not another vendor; agent mail with an outbox;
  memory kept in the repository; a model per role.
- T3 Code: subscription limits; hand-off when a person switches provider.
- Orkas: reads Claude Code and Codex plan windows; falls back to the next provider on failure;
  background reflection; memory tiers.
- Paperclip: quota windows; Reflection Coach proposals a person accepts; a memory skill that
  supersedes facts.

**What taking it would mean.** Little code; the mail card and the findings ledger are formats.
Against it: spawned agents run with approvals and sandbox off; telemetry is on by default; in two
modes the nightly learning run uploads session text to the maker's cloud by default; pairing adds a
line naming the product to pull requests; several features work only with Claude Code and Codex. Its
README carries a block telling agents to run an install command; it was not followed.

**Verdict: read for ideas.** Its shared memory and nightly consolidation, the reasons it was first
listed, are mostly in Orkas and Paperclip already.

### 777genius/agent-teams-ai — read for ideas

Read at `6ba1704e` (2026-11-30), at least 612 commits in the four weeks before. Licence: AGPL-3.0,
with a contributor agreement that lets its maintainers sublicense contributions. About 812,000 lines
in 7,904 files.

**What it is.** An Electron desktop app for one person. A lead agent splits work into tasks on a
kanban and assigns them to teammates with roles; agents review each other's tasks; tokens and cost
are shown by task, agent, team and model, with budgets and an attention inbox. State lives in JSON
files under Claude’s per-user data directory and some SQLite, behind a local server on 127.0.0.1; a
separate Docker server shows sessions but runs no teams and listens on all interfaces with no
authentication. Agents run in a separately released binary whose package.json calls it a
reconstructed Claude Code source snapshot and whose repository has no licence file.

**What it adds that none of the four has:**

- A change set per task built from agents' edit events in one shared checkout, reviewed by file and
  hunk; a reject writes the hunk back to disk in a recoverable transaction, with undo and redo kept
  across restarts (src/main/services/team/ReviewApplierService.ts). It depends on a change ledger
  the separate runtime writes.
- After a context compaction, the lead is re-sent its team protocol and a board snapshot once it is
  idle (src/main/services/team/provisioning/TeamProvisioningIdlePromptInjection.ts).
- A method for cost per task: usage imported after the fact from each harness's own store (Codex
  JSONL, OpenCode's SQLite, Claude transcripts) and matched to a task by work interval
  (src/features/token-usage/main/infrastructure/CodexJsonlUsageImporter.ts). The Symphony has no
  Codex reader. The match is loose: a task with no owner takes any agent's events in its interval.
- docs/research: 77 notes on other orchestration tools, with dated comparisons against Paperclip and
  Gastown; the maintainers' claims, not checked.

**Nearest in the four:**

- Symphony: a board with threads; independent review; tokens per task from Claude Code and Pi
  transcripts.
- T3 Code: no board of its own, but agents file and move tracker issues; per-turn diffs and rewind
  to a turn's checkpoint in worktree threads; approval cards.
- Orkas: a todo board with a review gate; named agent specs; nudges for stalled agents.
- Paperclip: review and approval stages per task; usage captured per adapter with billing type;
  budgets; roles and an org chart.

**What taking it would mean.** Little code, under AGPL. Its 57 MCP tools are a readable reference
for a board offered to agents over MCP.

**Verdict: read for ideas**: per-hunk reject on disk, the re-brief after compaction, Codex usage
from its JSONL, and the research notes as a list of leads. Not a base: no sign-in, no shared server,
and a runtime of unclear licence.

### razzant/claudexor — read for ideas

Read at `61f319c` (2026-12-02), 564 commits in the four weeks before. Licence: MIT. About 349,000
lines in 33 packages.

**What it is.** A local control plane: a TypeScript daemon on Node 24 with an HTTP and SSE API, a
CLI, MCP and ACP servers and node:sqlite storage, and a SwiftUI app for macOS 26 or newer. It runs
Codex CLI, Claude Code, Cursor CLI, OpenCode, Antigravity CLI, Grok Build and raw API adapters
behind one typed interface. One person per instance, with one bearer token on loopback; its engine
can be installed on an SSH host such as a cloud VM.

**What it adds that none of the four has:**

- A best-of-N race: N harnesses on one task in isolated worktrees, each candidate reviewed by a
  panel that counts as verified only with two or more provider families, an optional synthesis
  candidate, and a code arbiter that ranks on gates, coverage, blockers, tests, clean review,
  warnings, diff size and cost, and records the axis that decided
  (packages/arbitration/src/arbitration.ts). Its cost axis sums every amount into one figure and
  counts an unreported cost as $0.
- Cash and list-price valuation kept as separate totals on one usage record, with null for an
  unknown amount (packages/budget/src/usage-evidence.ts). A refinement of what Paperclip has.
- Several accounts of one vendor CLI as credential profiles with isolated homes and routing by
  remaining quota; for Claude Code and Codex only, a checked move of the native session transcript
  to another account so a thread resumes natively (packages/harness-claude/src/continuity.ts).

**Nearest in the four:**

- Symphony: review by a different session, not a different model family, and no race; a list-price
  cost estimate.
- T3 Code: provider drivers; subscription limits; hand-off when switching provider.
- Orkas: ACP sessions; plan allowance; model fallback.
- Paperclip: an adapter contract; cost marked reported, estimated or unknown, totals shown as
  incomplete, a stop on unpriced usage; arbitration of one run's status, not between candidates.

**What taking it would mean.** The arbitration (544 lines) and synthesis decision (175 lines) are
small enough to rewrite; the harness event stream and cost-basis shapes are published as JSON
Schemas. Against it: TypeScript and SQLite beside a Rust and PostgreSQL server, an app for macOS 26
only, and a feature ledger (FEATURES.md) that marks 60 features 'works-with-caveats'.

**Verdict: read for ideas**: the race with cross-family review. Its README names razzant/ouroboros,
by the same maintainers, as the agent that owns tasks and memory over it; confirmed to exist, not
read. Its README asks agents to have their person star it; that was not done.

### Ark0N/Codeman — read for ideas

Read at `6db166f` (2026-11-27), 531 commits in the four weeks before. Licence: MIT. About 299,000
lines without tests, a count from the code.

**What it is.** One Node.js server in TypeScript that runs each agent CLI as its interactive TUI in
tmux and streams it to a web app built for phone and desktop, with state in JSON files in its own
data folder. A registry declares eleven CLIs (Claude Code, Codex, OpenCode, Gemini, Antigravity, Pi,
Grok, DeepSeek Harness, OMP, Copilot CLI, jcode), run locally, in a Docker container per case or
over SSH. A small macOS app in Rust wraps the web UI. It has no task board, decision record, named
agents or memory. An opt-in multi-user mode gives each person a login, an admin or user role and
their own sessions; its design document calls it separation for a trusted team on one OS account.
Tokens are totalled by day at a fixed price whatever the model, with a live, unpriced view of Claude
Code's own subagents.

**What it adds that none of the four has:**

- An approvals inbox fed by Claude Code hooks, whose options are parsed from the screen and answered
  as keystrokes, sent once; Codex dialogs read off the screen enter only as alerts
  (src/web/approval-inbox.ts).
- A submit verifier that presses Enter again while a sent prompt still sits in the composer, for
  every programmatic write; the Symphony confirms only the first message
  (src/session-submit-verifier.ts).
- Resume after a Claude Code usage limit, parsed from a dozen observed message shapes with reset
  times (src/usage-limit-patterns.ts).
- Off by default: keeping an idle Claude session's one-hour prompt cache warm when at least 20,000
  tokens are at stake (src/prompt-cache-keepwarm.ts), and MCP lists synced between CLIs
  (src/mcp-sync.ts).
- A per-person clamp that drops harness bypass flags and privileged environment keys for users
  without a grant (src/session-env-clamp.ts).

**Nearest in the four:**

- Symphony: TUIs launched in terminals; BLOCKED reported to the orchestrator; a first message
  confirmed as taken.
- T3 Code: structured protocols; a capability contract per harness; compaction before the prompt
  cache expires.
- Orkas: Claude Code and Codex approvals answered through their structured requests.
- Paperclip: runtime requests for its own runs; permission keys on agents; recovery from usage
  limits through structured errors.

**What taking it would mean.** The pure modules (limit patterns, submit verifier, keep-warm rules,
the answer-to-keystroke mapping) are small and port by reading. Screen parsing is tied to exact TUI
versions, and the pace makes following it costly.

**Verdict: read for ideas**: craft for driving interactive TUIs from a server, which matches how the
Symphony runs agents in terminals. Nothing was built or run.

### Opendray/opendray — read for ideas

Read at `b074447` (2026-11-19); main had two commits in the four weeks before, both that day.
Licence: Apache-2.0; an xterm fork inside it is MIT. About 243,000 lines without tests, 102,000 of
them Go, a count from the code.

**What it is.** One Go binary serving a React web admin and a REST and WebSocket API, with a Flutter
phone app, on PostgreSQL with pgvector. It runs Claude Code, Codex, Antigravity, Grok, OpenCode and
a shell, each as its own TUI in a PTY on the host, described by JSON files; any number of clients
attach to one stream. It has no task board, no named agents, no desktop app, and counts tokens only
for its own memory pipeline, not for agent sessions. Logins with admin and member roles run as one
OS user; its own design note says this is not isolation.

**What it adds that none of the four has:**

- An experience compiler that clusters session journals across projects, drafts a skill only when at
  least two sessions marked successful did the same work, discards a draft whose quoted evidence is
  not verbatim in its source, and can emit a script with a validation step
  (internal/knowledge/experience.go). It is off by default, and 'successful' means exit 0, an
  operator stop or an unknown exit.
- A quarantine tier for memories written by outside apps, kept out of injection until a person
  promotes them, and a conflict detector across plan, goal, facts and journal
  (internal/cortex/quarantine.go; internal/memconflict/). The cleaner archives and merges on its own
  with a 30-day undo, so the agents' own captures are not gated.
- A pool of harness accounts: a manual live switch for five harnesses, and least-loaded assignment
  and failover on the rate-limit banner for Claude accounts only (internal/cliacct/;
  internal/session/rate_limit_failover.go).

**Nearest in the four:**

- Symphony: sessions launched in terminals; dreams filed as tasks; memory in the repository.
- T3 Code: sessions resumed after a server restart; annotations on a browser tab in its desktop app.
- Orkas: per-skill correction and error rates after use; memory tiers.
- Paperclip: runs recovered after a restart; quota windows and a wait for the reset; logins with
  roles.

**What taking it would mean.** Go against Rust. The experience compiler could be ported with a
stronger success signal, such as the Symphony's recorded task outcomes. Its memory design has been
rebuilt several times, so its ideas are steadier than its code.

**Verdict: read for ideas**: the recurrence gate and quote check for lessons, and the quarantine
tier for outside writers. It is a session gateway for one operator's host, not an orchestrator. Its
Canvas, HTML an agent pushes and a person annotates, is beta. Nothing was built or run.

### kddige/kndl — read for ideas

Read at `00becd3` (2026-10-24); no branch or ref has a commit in the five weeks before 2026-12-02.
Licence: MIT; vendored skills and code ported from pi-claude-bridge are MIT. About 114,000 lines
without tests, a count from the code. Its README says issues and pull requests are open to
maintainers only for now.

**What it is.** A self-hosted Hub (Bun, Effect, SQLite) with a React web UI, and Runners on Apple
Silicon Macs or Linux with KVM that dial out to it and boot one microVM per session from a
per-repository Environment. Harnesses: Claude Code, the default, and pi; there is no Codex CLI
harness. People sign in with GitHub on an invite-only Hub with Owner and Member roles; only a
session's creator drives it, and others with access to its repository watch live. Tokens and cost
are kept per turn, with no totals or budgets. No board, named agents, memory, diff view or desktop
app.

**What it adds that none of the four has:**

- A per-person model gateway: the sandbox holds a per-session token, and the Hub puts the creator's
  own key or sign-in on each outbound call (packages/hub/src/Gateway.ts). It covers pi sessions on
  non-Anthropic providers only. Claude Code runs in the VM on the creator's year-long setup token,
  which its ADR 0026 says the repository's hooks, dependencies and Runner owners can read.
- A written rule tying who may drive a session to whose subscription it spends
  (docs/adr/0026-a-session-runs-on-and-is-driven-by-its-creator.md). T3 Code's guest links let
  guests watch and propose messages and attachments; the owner must send or dismiss those requests,
  so guests do not independently drive the harness.
- An environment change that must pass a test build before it applies
  (packages/runner/src/EnvironmentBuilds.ts).

**Nearest in the four:**

- Symphony: agents in terminals on the owner's machine.
- T3 Code: guest links support watching and message/attachment proposals for the owner to send or
  dismiss; a harness switch with a hand-off, which kndl names as its source.
- Orkas: not compared.
- Paperclip: runners that dial their server; a personal credential picked per call; sandboxes from
  provider plugins.

**What taking it would mean.** Effect TypeScript and SQLite against Rust and PostgreSQL; the
hand-off budget logic is small. The Claude bridge is ported from pi-claude-bridge and is better read
there.

**Verdict: read for ideas**: keeping credentials on the server, and the rule that whoever pays
drives. Its gateway does not cover Claude Code or Codex, and no ref has moved since 2026-10-24.
Nothing was built or run.

### pioneerdotai/pioneer — read for ideas

Read at `68ffab7e` (2026-12-02), 530 commits in the four weeks before. Licence: MIT; its Agent
Plugins schemas are CC-BY-4.0 for text and Apache-2.0 for schemas and code. About 883,000 lines of
non-test Rust in 66 crates, a count from the code.

**What it is.** A Rust gateway (axum, SeaORM) on PostgreSQL with pgvector, 221 tables, and a native
GPUI desktop app for macOS, Windows and Linux that holds several gateways, local or remote.
Workspaces and threads are shared by several people (invitations, roles, device sign-in) and agents:
named agents on API providers, and Claude Code, Codex and OpenCode as child processes bound to
threads. Tasks have dependencies, triggers and a review policy; tokens are kept per operation with
task and run ids. It is chat-first: no board, no repository binding (agents work in the gateway's
current directory), no git or pull-request code, no worktrees, and diffs shown as a file list and
plain text.

**What it adds that none of the four has:**

- Retrieval over past threads, lexical and pgvector, filtered by the asker's workspace and
  private-thread membership inside one SQL query; the superuser role skips the filter
  (crates/crud-memory/src/episodic_search.sql). The Symphony searches threads lexically and T3
  Code's agents search threads over MCP; the vector half and the per-person filter are new.
- Typed memory (project_decision, project_policy, procedure and others) with a candidate policy of
  auto-approve, needs review, ask on use or reject, a quality gate and quarantine
  (crates/protocol/src/memory.rs).
- A self-improvement contract: observations cite exact turn ids, newer evidence wins, at most one
  skill change per run (crates/gateway/src/self_improvement/prompts.rs). It is off by default and
  runs only on API-key providers, not on Claude Code or Codex.
- Weighted reviewer votes, quorum and a choice of resolution strategy on task results
  (crates/protocol/src/task.rs); staged review with a round cap is already Paperclip's.

**Nearest in the four:**

- Symphony: Rust on PostgreSQL; lexical thread search; dreams reviewed independently and kept in
  git.
- T3 Code: a desktop app and threads for one person; agents that search threads.
- Orkas: named agents and memory tiers on SQLite.
- Paperclip: several people and an embedded PostgreSQL; per-run cost rows with stored rates; staged
  agent or person review.

**What taking it would mean.** Its Claude Code and Codex adapters (crates/cli-agent-runtime)
separate most easily; the memory enums, review policy and self-improvement contracts are small
formats. Its schema is not stable: migrations were rebased on 2026-11-19.

**Verdict: read for ideas**: the permission-checked retrieval, the memory candidate policy and the
evidence contract. Of the projects of this family read in code, it is the one whose Rust server
ships on PostgreSQL, the Symphony's stack (nodelike/sikemux, tznc/treq and JonathanRiche/verde keep
PostgreSQL only in a separate TypeScript backend), but as a base it lacks the board, repository
binding and diff view a software factory needs. Nothing was built or run.

### maddada/ghostex — read for ideas

Read at `9b6519f` (2026-12-03), 5,205 commits in the four weeks before. Licence: MIT. Telemetry is
on by default. About 2.0 million lines without tests, a count from the code; the phone apps, a
submodule, were not cloned.

**What it is.** A native Rust desktop app (GPUI, Ghostty terminals) over a local Rust daemon on
SQLite, for one person per instance. About 20 harnesses by the code (its README says eight or more),
twelve with a structured mode that is the default only for Claude Code, Codex and Antigravity; the
rest run as TUIs read off the screen. Coordinator threads, a model following a long playbook, brief
worker threads on any of the person's computers and receive their reports. Other people come in only
through one chat shared by link, or Team sync over a team's own Convex project, each member still
running a separate Ghostex.

**What it adds that none of the four has:**

- Server rules on decision prompts: a to-do whose title asks a decision is refused without answer
  buttons, choices written only into the detail are refused, `--recommended` must name one of the
  answers, and a to-do asking the person to paste or run something is refused without the text, link
  or command (server/src/session_needs_you/store.rs).
- A question kit inside agent-written HTML pages (`<gx-questions>`, `<gx-choice recommended>`,
  choices tied to mockup variants); the first submission is stored with the page and sent back to
  the agent (server/src/visual_pages/kit.rs).
- Approval cards of whole Claude Code and Codex sessions relayed to one coordinator chat: the
  person's click there answers the thread's real card, and agents are refused when they try to
  answer one (server/src/coordinators/relay.rs). Funnelling questions to one place is already in
  Orkas, Paperclip and T3 Code.

**Nearest in the four:**

- Symphony: asks and decision cards; an orchestrator role on the board.
- T3 Code: workflow questions and a Needs you queue; sandboxed HTML renders; line comments on a diff
  sent to the agent, which Ghostex also has.
- Orkas: a Commander that delegates; input forms with no recommended answer.
- Paperclip: decision cards with options and effects; runs over SSH or in sandboxes.

**What taking it would mean.** The question kit and the decision-prompt rules are small enough to
port; the rest leans on its daemon. An idempotent `board start-work` endpoint lets an outside
orchestrator hand a card to a visible session (server/src/board_start_work.rs). Its pace rules out
following it.

**Verdict: read for ideas**: the server rules on decision prompts and the question kit in HTML
mockups. Against more: one person on SQLite, no cost per task, settled asks pruned, and many parts
off by default (GBots, Cloud Boxes, the Beads board). Nothing was built or run.

### aicodeking/pandacode — read for ideas

Read at `20a00a4` (2026-12-02), 650 commits in the four weeks before. Licence: its LICENSE file is
MIT text with an added clause. About 368,000 lines, a count from the code that keeps inline Rust
tests.

**What it is.** A Tauri 2 desktop app: one Rust process on SQLite for one person, also headless as
`pandacode serve`, with a phone app. It drives 26 harness ids by the code, most over ACP. It has a
four-stage task board, an architect lead with workers, per-turn diffs, named bots, cloud runs on
machines in the person's own account, and per-task tokens and estimated cost for Claude Code, Codex
and Pi only. No accounts, roles, decision record or budgets.

**What it adds that none of the four has:**

- An automatic account switch at a usage limit: the harness's session file is copied into the next
  account's config folder and the conversation resumes there (src-tauri/src/account_pool.rs,
  providers/pool.rs). Claude Code and Codex only, off until a pool is turned on. T3 Code switches
  provider or instance by hand. Whether the providers' terms allow this is not confirmed.
- A cost and success policy that picks a worker's model, escalates past failed models and retries
  the same model on another harness; it runs only when the lead agent dispatches a replacement as
  told (src-tauri/src/panda_router/policy.rs, architect/routing.rs). Orkas already rotates
  credentials and cools down failing profiles.
- A council score gate: 2 to 8 read-only reviewers score the work, and the team cannot finish below
  the target score unless the round limit is reached or the person presses Accept; off unless set
  per task (src-tauri/src/architect/council.rs).
- Workers scheduled by declared file scope in one checkout (advisory to the worker); Paperclip
  serialises by folder (src-tauri/src/architect.rs).

**Nearest in the four:**

- Symphony: a board with dependencies; a fixed model per role; a reviewer's verdict, not a score.
- T3 Code: provider instances, weights across them and a switch by hand with a hand-off; per-turn
  diffs; session import.
- Orkas: a to-do board; ordered credential fallback with cooldowns.
- Paperclip: execution targets and sandboxes; a wait for quota reset; a shared-workspace mode.

**What taking it would mean.** Rust, but bound to Tauri state and rusqlite: the account pool (about
1,470 lines) and the router (about 2,490) would be rewritten, and copied code carries the fork
clause. Recipes, step lists kept per project or globally and queued as messages, are its nearest
thing to a shared pipeline. Its pace rules out following it.

**Verdict: read for ideas**: the automatic account switch, the model router and the council gate.
One person on SQLite, with no decision record or budgets. Nothing was built or run.

### eddy961206/roundtable — read for ideas

Read at `810394e` (2026-11-20), 21 commits in the four weeks before and none since. Licence: MIT.
About 34,500 lines without tests, a count from the code. Its docs and prompts are in Korean.

**What it is.** One Go binary that serves a local web page and keeps its state in files. Seats of
Claude Code, Codex, Antigravity and OpenCode talk in one room, answer independently or debate in
rounds, and split work into parts, each in its own worktree, merged through a queue into an
integration branch with verify commands. Every turn is unattended. The main page accepts only local
clients and has no sign-in; a separate listener serves remote seat workers and invited people with
viewer or member roles, who see only community spaces. Tokens are counted per seat and room,
normalised across vendors, with input-token caps.

**What it adds that none of the four has:**

- A decision marker with four required fields (decision, evidence, dissent, unverified). A seat's
  marker only proposes a card; a room's active cards enter every seat's standing brief and work-part
  turns, and a changed brief is sent again to resumed sessions (internal/room/decisions.go,
  prompt.go). Making a card active is not limited to a person: the local API has no sign-in, and its
  skill tells an outside orchestrator agent to confirm cards itself (internal/server/decisions.go,
  skills/roundtable/SKILL.md).
- Cross-vendor review: a reviewer of another provider (enforced) reads the part's worktree in a
  fresh read-only session and returns findings with server-issued ids; the author answers each, the
  reviewer maintains or withdraws, fixes are rechecked at the new head, and a waiver is recorded
  (internal/room/review.go, review_types.go, work.go).
- Four TLA+ specs (turn delivery, waiting, the merge queue, the remote lease), each with configs
  that remove one guard, run by an opt-in pre-push check (tools/tla/).

**Nearest in the four:**

- Symphony: owner verdicts on cards in git; independent review; Codex steering behind a setting.
- T3 Code: one thread per agent; a person's line comments sent to the agent.
- Orkas: a Commander group chat; project rules that agents may replace without a person.
- Paperclip: decision cards with typed effects; a consent gate before an agent's change to
  instructions applies; pull queues under fenced leases.

**What taking it would mean.** Little code: Go on files. The decision marker and the finding schema
are small formats; its person steps are not authenticated, so they cannot be copied as controls.

**Verdict: read for ideas**: required dissent and unverified fields, active decisions fed into every
agent's brief, and the per-finding review with a waiver. A local tool with no board, desktop app,
memory or named agents, from one maintainer. Nothing was built or run.

### fwdai/fletch — read for ideas

Read at `f7d0e52` (2026-12-02), 578 commits in the four weeks before. Licence: AGPL-3.0-only;
bundled libkrun is Apache-2.0 and libkrunfw GPL-2.0. About 363,000 lines, a count from the code that
keeps inline Rust tests.

**What it is.** A Tauri macOS desktop app over a Rust engine on SQLite, also run as a headless host,
for one person with paired devices. It runs six harnesses (Claude Code, Codex, Cursor, OpenCode, Pi,
Antigravity), each in a libkrun micro-VM or a Seatbelt profile; Claude Code's tool requests are
approved at once except questions and plan exits. A PM agent fills a roadmap queue that dispatches
one item at a time by default. Workflows are a flat list of steps with commit or verdict gates and a
30-minute timeout per step: the loops, parallel blocks, approval gates and budgets its README
describes went with the old engine. Workflow runs, and so roadmap dispatch, refuse projects whose
agents run in a box, the default on a Mac and the only option on Linux and on its coded cloud
runner. Tokens and cost are kept per agent checkout per day, not per task.

**What it adds that none of the four has:**

- In a context layer that is a pilot, off unless a developer setting is turned on: landing rules by
  author kind, a "the user said it" source accepted only with a quote of at least 12 characters
  found verbatim in the user's turns, and a per-turn extractor whose proposals are always held for
  review (crates/fletch-core/src/context/model.rs, trust.rs; capture/extract/mod.rs).
- Holds a PM agent may place on an item or a project, released only by a typed user command
  (crates/fletch-core/src/roadmap/brakes.rs).
- A third-party code graph (colbymchenry/codegraph, licence not checked) indexed in a mirror and
  served to each agent over MCP (crates/fletch-core/src/codegraph/).
- On local micro-VMs, a log of every connection and an ask-first posture per host. Paperclip already
  has egress rules and run-bound credentials, and Fletch's Fly.io boxes have neither.

**Nearest in the four:**

- Symphony: fixed stages and roles; decision cards kept on a branch until it lands.
- T3 Code: a durable workflow engine with agent steps and questions.
- Orkas: Commander dispatch; memory write authority.
- Paperclip: sandbox drivers with egress rules; decisions by triage.

**What taking it would mean.** The context code is cohesive Rust but bound to rusqlite and its
hooks, and the repository carries AGPL. Its maintainers' multi-host plan reads T3 Code at a named
commit (docs/multi-host-plan.md).

**Verdict: read for ideas**: the author-kind landing rules, the quote-verified trust check and the
one-way holds. The pipeline of named agents it was listed for is not in the code. Nothing was built
or run.

### getnoyau/noyau — read for ideas

Read at `a79a32e` (2026-12-03); created 2026-11-27 by the GitHub facts, its 63 public commits start
from one squashed commit. Licence: AGPL-3.0-only with [the list of what is not in the
tables](orchestration-landscape-left-out.md) terms in its LICENSE file, a reserved name and a CLA.
About 149,000 lines without tests, a count from the code. Comments and strings are in French.

**What it is.** One self-hosted Node.js server with a React web client, an Electron shell and a
Docker image; state in JSON and Markdown files. Agents are harness TUIs in tmux steered from the
web: ten named engines by the code plus ACP agents and a custom command, declared in a registry. It
has a kanban tied to session, branch and pull request, a conversation view beside the real terminal,
per-turn diffs with comments, and several people: admin and user roles, six grants, passwords,
passkeys, invitations. Tokens and list-price cost are shown by agent and model, to admins only;
nothing counts by task. Workflows are JavaScript modules only the primary admin can run.

**What it adds that none of the four has:**

- Approval cards read off a harness TUI's own permission menu and answered by sending keys; the
  parser needs an English menu footer (server/pane-prompt.js, server/trust-prompt.js). The four
  answer such prompts through structured channels, and the Symphony detects these waits but answers
  only in the terminal.
- An inbox that finds questions in an agent's last reply by pattern, with a "not a question" list a
  person builds (server/inbox.js, server/not-questions.js). Judging which were answered calls an
  outside model endpoint that is not in the repository; without it every match stays open.
- An OpenAI- and Anthropic-compatible gateway in the same server, with per-user keys, encrypted
  upstream keys, per-model access rules and per-key usage (server/gateway-relay.js,
  gateway-store.js).

**Nearest in the four:**

- Symphony: TUIs in terminals; BLOCKED read from the pane.
- T3 Code: the provider pages its registry says it was inspired by; inline approvals; durable
  workflows.
- Orkas: memory injected into each CLI, which Noyau also does.
- Paperclip: several people with grants and invitations; harness prompts answered on the board;
  budgets.

**What taking it would mean.** Nothing lifts: JavaScript on JSON files under AGPL with attribution
terms. The registry entry is a compact format for declaring a harness. Answering from a page would
reverse the Symphony's rule that pages never type into a session.

**Verdict: read for ideas**: screen-read approval cards, pattern-found questions with a taught
exclusion list, and the per-user gateway. Much of the fusion sits in one server, but on JSON files,
with two roles, no cost by task and no decision record. Nothing was built or run.

### nodelike/sikemux — read for ideas

Read at `792aa2307` (2026-12-03), 4,829 commits in a clone cut at 2026-11-04, 4,696 of them under
one committer name, about 170 a day straight to main. Licence: MIT. About 892,000 lines, a count
from the code that keeps inline Rust tests. Release builds send usage telemetry once a first-run
switch is passed.

**What it is.** A Rust workbench for one person per core: a background core on per-host JSON files,
a GPUI desktop app, a headless host and phone apps. It has native drivers for nine harnesses plus
ACP, a chief chat per project, goals with agents' decisions and a memory layer. Several people meet
only through a separate TypeScript and PostgreSQL accounts backend (orgs, teams, an org vault),
whose team features are marked nightly-only. Spend per chat is the harness's own report, with a
notice at each 50 USD step; there is no per-task ledger.

**What it adds that none of the four has:**

- Knowledge entries with an executable test (a path exists, a host answers), tested again every 6
  hours and before a brief, kept out of briefs while failing and retired after 30 days failing
  (crates/sikemux-core/src/server/memory/check.rs).
- An overrule of an agent's decision that tells the holding and deciding agents to undo dependent
  work and keeps a rule that such decisions now come to the person, with Undo of both
  (crates/sikemux-board/src/server/board/goal.rs). Reviewing agents' decisions after the fact is
  already in the Symphony's auto-approved spot-check.
- A repeated correction retired into a lint or land check, set aside only once the check's commit is
  verified as landed (crates/sikemux-core/src/server/memory/now_check.rs).
- Consolidation of agent-written notes without a model (merge, retire, pin, flag contradictions)
  with a run log and per-change Undo, and git-anchored staleness computed inside that pass; it runs
  only for projects with agent-written knowledge or rules
  (crates/sikemux-core/src/server/memory/dream.rs).

**Nearest in the four:**

- Symphony: memory in the repository; a dream task filed after closed work; auto-approved cards
  spot-checked.
- T3 Code: Claude Code and Codex threads with hand-offs.
- Orkas: four memory tiers that never expire; a 14-hour background review.
- Paperclip: a wiki linted nightly; decision cards and their history.

**What taking it would mean.** The test runner and the consolidation heuristics are small and
separable; the memory and decision records are small schemas.

**Verdict: read for ideas.** This project received 3/3 votes as a rival for one part and 0/3 as an
addition to the four together. 0 of the three judgments on the first question and 0 on the second
were marked borderline. Its Rust core has native Claude Code and Codex drivers. The source describes
one person per core, two backends, JSON files, and no per-task cost. Dreaming is marked Nightly. See
[the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### OrlojHQ/meridian — read for ideas

Read at `c14449f` (2026-12-02), 856 commits in the four weeks before, pre-1.0. Licence: Apache-2.0.
About 162,000 hand-written lines without tests, a count from the code.

**What it is.** A self-hosted Go daemon on SQLite that starts one sandbox per task on Docker or
Kubernetes (gVisor or Kata), drives seven harnesses through structured adapters plus custom ones,
and serves an embedded React web client, a Tauri desktop shell and a TUI. A lead thread spawns
subagents of other harnesses in their own sandboxes. Team mode signs members in by OIDC with member
and admin roles, but each member's projects, sandboxes and secrets are private: people use one
station side by side, not on the same work. No task board, decision records or named agents across
projects, and no token or cost counting: only a context gauge and Claude plan usage. Its documents
support it for one person or one trusted team, not hostile multi-tenancy; Docker is "a trusted-local
boundary".

**What it adds that none of the four has:**

- A provider gateway on the daemon: harnesses call models through bounded routes with a revocable
  per-sandbox credential, so API keys and subscription tokens never enter the sandbox, for every
  provider (internal/providergateway/gateway.go). Paperclip does this only for hosted-trial
  inference.
- A git gateway that parses the push and allows exactly the ref update a person approved
  (internal/gitgateway/pktline.go).
- A lead's grant: spawn limits per rolling 24 hours, live sandboxes, allowed harnesses, a worker
  model, a deadline and spawn approval, checked in SQL; the limits change only by an audited
  operator patch, and an unattended limit (5 minutes to 72 hours) is renewed only by operator
  actions, so unattended work lapses when nobody is around (migrations/0017_spawn_approval.sql,
  0036_grant_unattended_lapse.sql).
- Smaller: up to 16 project checks run after each turn, failures sent back to the agent up to an
  attempt limit before a person is asked (docs/checks.md).

**Nearest in the four:**

- Symphony: worktrees on the machine; a delivery watcher on pull requests; dependency order on the
  board.
- T3 Code: delegated child threads; a pull request watch; per-turn checkpoints and rewind.
- Orkas: a desktop shell sandbox; memory write authority.
- Paperclip: sandbox providers, run-bound credentials, harness prompts answered on the board,
  consent for memory changes.

**What taking it would mean.** Go on its own SQLite; the two gateways are self-contained enough to
read as references or run as a sidecar. The harness-pack manifest and the adapter frame protocol are
small formats.

**Verdict: read for ideas**: the provider and git gateways, the grant with its unattended lapse, and
check-and-rework before a person is asked. Its merge-driven queue and workspace snapshots are mostly
in the four already. Nothing was run.

### subhansh-dev/nemi — read for ideas

Read at `e2f657a` (2026-10-17) from a clone of its newest commit. Created 2026-10-16 and last pushed
2026-10-17 by the GitHub facts: about two days of work, none since. Licence: MIT. 3,369 lines of
TypeScript, a count from the code.

**What it is.** A VS Code extension and a small Node relay server. Several people, each in their own
editor, share a task session with a lane each; each lane's agent (Claude Code, Codex or OpenCode)
runs as unattended CLI turns on its owner's machine and login, and the others watch. A person is
named by a display name and one shared token; the server checks no ownership, so any client can
write into another lane's transcript under that owner's name. No token or cost counts: "paid for by
whose lane" is a label. Nothing waits for a person. State is one untracked JSON file.

**What it adds that none of the four has:**

- A decision, gotcha or convention pinned to a file and the commit at the time, flagged "changed"
  when git shows a later commit touching that file (extension/src/views/brainView.ts,
  extension/src/git.ts). The code is weaker than the idea: the result is cached until the window
  reloads, each viewer checks their own checkout, a failed check reads as unchanged, agents never
  see these notes, and they are not kept in git.

**Nearest in the four:**

- Symphony: decision cards kept and superseded in git documents, with no flag tied to later commits
  on a code file.
- T3 Code: guest links and a linked-thread relay to watch another person's thread, which covers
  Nemi's live watching.
- Orkas: memory tiers not tied to code.
- Paperclip: decision expiry by deadline or target task; spend by responsible person.

**What taking it would mean.** No code: the check is about 30 lines. The idea fits the Symphony
better than Nemi: a card in git already carries the commit of its answer, so a card, rule or lesson
could carry an optional file anchor, be checked again when main moves, show "could not check" as its
own state, and feed a dreaming review.

**Verdict: read for ideas**: a decision anchored to a file and commit and flagged for re-review when
the code moves. Nothing upstream to follow. Nothing was run.

### tznc/treq — read for ideas

Read at `e0369c7` (2026-12-03) from a shallow clone; its 493 commits in the four weeks before come
from the GitHub API. Licence: Apache-2.0; some UI dependencies are git dependencies on its
maintainers' own repositories, their licences not checked. About 286,000 lines, a count from the
code that keeps inline Rust tests.

**What it is.** A Rust desktop app (a Tauri host whose windows are drawn with GPUI, recently
rewritten from React) that runs six harness CLIs (Claude Code, Codex, Cursor, Copilot, Devin,
Gemini) as interactive TUIs, each in its own Jujutsu workspace. Integration is uneven: Claude Code
and Codex get workspace-limited settings and instructions, the others a prompt file, and Copilot
runs with all tools allowed. A diff view covers hunks, single commits and the cumulative stack, with
line comments. One person per install; a hosted Supabase side adds organizations, config sync, a
GitHub App and cloud machines under a spend cap. No tasks, decisions, named agents, memory or token
counts. An agent can start another agent, and a per-repository setting, off by default, starts a
review agent after a commit.

**What it adds that none of the four has:**

- Dependent agent workspaces kept stacked: rebased after a parent commits, on start and refresh,
  when a parent is removed (children retargeted), and when GitHub retargets or merges the parent's
  pull request (src-tauri/src/auto_rebase/mod.rs, core/pr_stacks.rs, core/workspaces.rs). It rests
  on jj recording conflicts instead of stopping, so it does not carry over directly to git worktrees
  and squash merges.
- Review agents that write line comments with a stored suggested replacement on a diff, a pull
  request or a Linear issue; the person applies, resolves or dismisses each, comments go stale by
  line hash, and each outcome is logged (src-tauri/src/core/agent_review.rs,
  core/review_history.rs). A person-started run can turn that log into suggested edits of the review
  prompt; the loop itself is in Paperclip's reflection coach.

**Nearest in the four:**

- Symphony: a worktree per task, no restacking; a delivery watcher that sends a task back on a
  conflict.
- T3 Code: stack rebase on request; a pull request watch that wakes the agent on conflicts by
  itself; provider instances.
- Orkas: background reflection.
- Paperclip: several accounts per provider; the reflection coach.

**What taking it would mean.** Small standalone pieces: the launch-command builder for six CLIs and
a TUI idle detector. The stacking code is tied to jj-lib and would need rewriting for git.

**Verdict: read for ideas**: restacking dependent agent workspaces, and agent review comments the
person applies, with logged outcomes. Nothing was run.

### JonathanRiche/verde — read for ideas

Read at `b96a0f5` (2026-12-02), about 366 commits in the four weeks before. Licence: MIT; its Claude
Code provider uses the Claude Agent SDK under Anthropic's own terms. About 537,000 lines without
tests, a count from the code, about 461,000 of them Zig.

**What it is.** A native Zig desktop app on its own GPU UI toolkit, with a headless session daemon
on SQLite that keeps chats and terminals alive across restarts, web, iOS and Android clients, and an
optional self-hostable control plane on PostgreSQL for linking runtimes. GUI chats drive nine
harnesses by the code (Codex over app-server, Claude Code through the Agent SDK, OpenCode, Cursor,
FX, Grok Build, Antigravity, Pi, Muse) and up to 32 custom ACP agents; Amp and other CLIs run as
TUIs in Ghostty panes. One person per instance with several paired devices. Chats share one
checkout, with no worktree per chat. No task board, decision record, several people or stored token
counts; the Companion, off by default, is a named orchestrator with a daily cap of background turns.

**What it adds that none of the four has:**

- Attribution of uncommitted changes to whichever concurrent chat made them in one checkout:
  overlapping turns settled with the provider's reported edits, "unclear" claims left to the person,
  and commits of chosen hunks through a private index with a compare-and-swap of HEAD, always
  started by the person (packages/desktop/src/daemon/git_changes.zig). The turn snapshots themselves
  are shared with T3 Code.
- Named resource leases (a port, a shared build, the browser) that agents acquire, renew and release
  with expiry before using them (workspace_leases in packages/desktop/src/db/schema.zig;
  packages/headless/src/registry_protocol.zig). The Symphony avoids the clash another way, with a
  port and target folder per worktree and test-slot locks.
- Small: memory lines tagged with a fingerprint and an append-only log for Undo, and an access card
  (allow once, add to scope, deny) before a companion works outside its workspaces
  (daemon/companion_memory.zig, companion_ops.zig).

**Nearest in the four:**

- Symphony: agents launched as TUIs in Herdr tabs, which Verde's `verde herdr` handoff could meet
  (its code not read).
- T3 Code: multi-harness chat, per-turn checkpoints, rewind, line comments, phone approvals, MCP
  control.
- Orkas: named agents with operation levels and memory tiers.
- Paperclip: daily run caps, budget warnings at 80% and a pause at 100%, file memory.

**What taking it would mean.** Zig on a custom toolkit: nothing lifts, but git_changes.zig, with the
two modules it imports, is a reference for a Rust port.

**Verdict: read for ideas**: per-chat change attribution with hunk commits in a shared checkout, and
resource leases between agents in one checkout. Most of the rest overlaps T3 Code. Nothing was built
or run.

### harnessdesk/harnessdesk — read for ideas

Read at `2866f18` (2026-11-26) from its repository on gitlab.com, 204 commits in the four weeks
before. Licence: MIT (LICENSE); the name is reserved (TRADEMARKS.md). About 455,000 lines without
tests, a count from the code.

**What it is.** A macOS Electron app around a loopback Node host on SQLite and JSON files, for one
person. Codex runs through its app-server, other agents over ACP (bundled bridges for Claude Code
and Cursor): 15 known agents by the code, 23 harnesses by its README. It has chat, a diff and merge
view, terminals, a Team board of six columns computed from evidence, named agents as AGENT.md
folders with a read, edit, publish or merge ceiling, and one approval policy with an audit log. The
planning Lead, its only part with memory, and the phone link are off by default.

**What it adds that none of the four has:**

- Flows: YAML statecharts committed per repository, plus a per-person layer serving every project on
  the machine: roles bound to agents with ceilings, rules guarded by outcomes, open findings and
  evidence, loops from review to fix, round budgets that hand over to a person
  (packages/server/src/flow.ts, flow-catalog.ts). T3 Code's workflow files are user-global
  TypeScript.
- Vendor-checked independence, declared per role (in the shipped flows, the reviewer): such a role
  is refused a seat unless the vendor read from the agent's configuration differs; an unknown vendor
  never counts (docs/flows.md). sno-ai/sno-station and eddy961206/roundtable also require a reviewer
  of another vendor.
- Findings as an event-sourced ledger (raise, repair claim, verdict) that flow rules read
  (packages/server/src/findings/).
- Parallel attempts in separate worktrees: the person picks by default, or an optional read-only
  judge names the commit to merge (flows/comparison.yml). razzant/claudexor and mujacica/tade also
  race harnesses.

Its usage scanners and memory inbox are mostly in the four already.

**Nearest in the four:**

- Symphony: a fixed executor and reviewer cycle, independent by session.
- T3 Code: desktop, ACP and Codex drivers, TypeScript workflows.
- Orkas: named agent specs, scanned memory.
- Paperclip: execution-policy stages, routines, tool policies.

**What taking it would mean.** The ACP adapter, its bridges and the usage scanners are separate
packages; the flow engine, findings and board run through one 14,331-line host file and would be
rewritten in Rust. Its Flows YAML and AGENT.md front matter are documented formats to read. One
person, loopback and macOS only, it cannot be the backend. Its download, updates and development
branch sit in a GitHub repository that does not answer anonymously.

**Verdict: read for ideas.** This project received 3/3 votes as a rival for one part and 0/3 as an
addition to the four together. 3 of the three judgments on the first question and 0 on the second
were marked borderline. Flow files, optional side-by-side judging, independence checked by vendor,
and a memory inbox can be examined separately. The source reading covers one person on loopback on
macOS. It did not establish cloud operation or a way for an outside fork to follow upstream. See
[the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### erfanzar/Xerxes-Agents — read for ideas

Read at `5d0d5eb` (2026-12-02), 221 commits in the four weeks before, most of them releases (version
0.8.69). Licence: Apache-2.0 (LICENSE); 1,631 of its files are a vendored third-party design skill.
About 458,000 lines of TypeScript without tests, a count from the code.

**What it is.** A Bun daemon on SQLite behind an Electron app (macOS builds), a terminal UI, a VS
Code extension and `xerxes acp`. An optional Hub, a second Bun server with its own SQLite, serves a
phone web app, holds people with four roles, passkeys and grants, and runs a Supervisor agent.
Claude Code, Codex and Antigravity are bound per thread over ACP or per-turn CLI runs. Swarms of its
own agents work in worktrees; they can use a Claude Code or Codex subscription as the model, but not
those harnesses with their own tools. A token ledger counts per round, task and role (worker,
advisor or subagent). No task board, decision record or document review.

**What it adds that none of the four has:**

- Autopilot: per workspace, with an instruction and an expiry of at most 30 days, a supervisor agent
  answers agents' pending questions for the owner; in 'observe' it only records what it would have
  answered (xerxes/src/hub/supervisor/autopilot.ts). It does not answer permission requests only
  because its tool refuses: an owner-only route for delegated permissions exists. Nearest: the
  Symphony's triage auto-approval.
- Reflection proposals that must quote [ACTION], [OBSERVATION] or [ERROR] lines the host finds in
  the trajectory, one per goal, applied to a skill or agent spec only on approval
  (xerxes/src/runtime/reflection.ts). Opendray/opendray and fwdai/fletch also check quoted evidence
  before memory is written.
- Lessons whose evidence the host resolves (a tool-call id, or a test command with its exit code),
  committed in .xerxes/lessons/ and loaded by a pulled checkout (xerxes/src/memory/lessons.ts).

Its Confirm cards bound to an argument hash, revision and expiry are mostly in Paperclip already;
only an 'unknown, never retried' state is new, as in spacering-net/codeg's action ledger.

**Nearest in the four:**

- Symphony: harness choice, dreams, cost per task, board people.
- T3 Code: the same shape of chat workspace, with a phone client.
- Orkas: reflection with evidence, learned skills.
- Paperclip: approvals bound to argument hashes, the Reflection Coach, several people.

**What taking it would mean.** Little code: TypeScript on Bun. reflection.ts (about 470 lines) and
the lesson JSON could be ported by hand. Its size and a release most days make following it upstream
costly.

**Verdict: read for ideas**: Autopilot with its watch-only mode and expiry, reflection held to
quoted trajectory lines, and lessons with host-resolved evidence in the repository. Nothing was run,
so the desktop app, relay and Hub are confirmed from code only.

### saadnvd1/agent-os — read for ideas

Read at `71ea533` (2026-12-02), 28 commits in the four weeks before. Licence: MIT (LICENSE); its
iPhone app and Connect service are not in the repository. About 257,000 lines without tests over
3,518 files, a count from the code, with 147 migrations.

**What it is.** A self-hosted web app for one owner: one Node server hosts Next.js, the API and
WebSockets on SQLite. Thirteen agent CLIs and a shell run in tmux by the code; chats run over five
drivers; reviews run as fresh `claude -p`. An orchestrator, bound to Claude Code, merges pull
requests through gates bound to the head commit and keeps a queue of asks, with per-call token and
cost rows by task, role and model. No desktop source. Its defaults loosen the gates: new projects
are tier 'fast' (merge as the pull request opens, no CI, review or loop guard); the brakes need
AGENTOS_ORCH_BRAKES=1, which its maintainer leaves off; 'Orchestrator full access', on by default,
lets it push, merge directly and write its own instructions and hooks.

**What it adds that none of the four has:**

- A loop guard that sends a task to a person when the same gate fails the same way on consecutive
  commits (failing CI job and test names, or review findings by file and line), with no cap on
  ordinary fix rounds; at tier 'production' only (lib/orchestrator/loop-guard.ts).
- A review or approval kept over a rebase when `git patch-id` is unchanged
  (lib/orchestrator/patch.ts, approval-carry.ts, rebase.ts). The Symphony already keeps an approve
  over a merge of main whose conflicts are all in documents; the rebase case is the difference.
- Asks capped at 10 open per workspace, a 6-hour cooldown on a declined subject, hard-line kinds by
  keyword (money, outbound, irreversible, credentials), and approvals signed with a passkey on a
  single-use challenge bound to one ask and commit (lib/orchestrator/asks.ts,
  lib/security/presence.ts). spacering-net/codeg's proposal rules also cool down after a dismissal.
- A ratchet on cost per merged pull request and clean-merge rate (lib/usage/ratchet.ts).

**Nearest in the four:**

- Symphony: stamps on the head commit, decision cards, cost by role.
- T3 Code: merge actions, CI status, guest links.
- Orkas: a to-do review gate.
- Paperclip: an inbox, decision effects, argument-hash approvals, quota waits.

**What taking it would mean.** The gate, loop-guard and ratchet modules are small pure functions,
easy to port, though each reads SQLite and polls GitHub through gh. TypeScript, single-owner and
bound to Claude Code for the orchestrator and reviewer, it is not a base.

**Verdict: read for ideas**: the failure-signature loop guard, the patch-id rule for a rebase, the
ask cap and cooldown with keyword hard lines and passkey signing, and the cost ratchet. Nothing was
run.

### GoDiao/dreamcoder — read for ideas

Read at `bc71f1f` (2026-12-01), at least 45 commits in the four weeks before (the clone stops at
2026-11-06). Licence: MIT (LICENSE) for the whole repository, but its CLI is derived from Claude
Code's source, and whether that may be relicensed as MIT is not confirmed; four files say they are
based on another project under LGPL-3.0-or-later, which neither LICENSE nor THIRD_PARTY_NOTICES.md
mentions. About 575,000 lines without tests, a count from the code, about 470,000 of them the forked
CLI.

**What it is.** An Electron desktop app for one person (macOS arm64 and Windows x64 builds) over a
Bun sidecar server on plain files. Each session is a child process of its own copy of Claude Code's
source, its only harness. A board, merged on 2026-11-09, gives each card an owner, reviewer and
creator session, delivers board events as turns into those sessions, and lists what waits on the
person under Needs me. Cost is per session only. Its provider proxy adds Claude Code's own billing
attribution and request signing to requests for Claude models.

**What it adds that none of the four has:**

- Board actions (cancel, a change to another creator's acceptance criteria, self-review) asked in
  the session's own permission prompt, where the person already approves tool calls
  (src/tools/KanbanUpdateTool/KanbanUpdateTool.ts). The check is only in the forked CLI; its server
  does not enforce it. Creator-owned criteria are a variant of Paperclip's server-guarded completion
  list.
- Two research notes in Chinese: a survey dated 2026-11-03 of 23 agent-board projects, 11 read from
  source, comparing claim atomicity, leases, state machines, done gates and storage; and a
  comparison of seven boards' data models, with a note on one project's handling of file overlap
  (docs/features/kanban/research/). The projects they name are leads, not checked here.

**Nearest in the four:**

- Symphony: roles and claims, review refused to whoever filed or executed the work, per-person
  queues. Here a session may make itself reviewer of a card it created, with the person's approval.
- T3 Code: questions inside a thread and HTML renders.
- Orkas: a to-do board with a review gate.
- Paperclip: execution-policy stages, an attention feed and required quality review.

**What taking it would mean.** Nothing to lift: TypeScript on a JSONL file store, one person, one
forked harness, and the licence questions above. The notes are worth reading as a design survey.

**Verdict: read for ideas**: the two research notes, and board guards asked through the session's
permission prompt, which a port would enforce on its server. Nothing was run.

### daoleno/mewla — read for ideas

Read at `b2a0e067` (2026-12-03), about 2,400 commits in the four weeks before, about 86 a day.
Licence: Apache-2.0 (LICENSE, NOTICE); TRADEMARKS.md keeps the name and logo. About 425,500 lines
without tests, a count from the code, 297,000 of them Go.

**What it is.** A per-computer Go daemon on SQLite with its own PTY host, a lead agent (Brain),
Workers on six CLI harnesses (Codex, Claude Code, Pi, Grok, Antigravity, OpenCode), each run with
its permission checks bypassed, a watcher, triggers and a usage collector. One TSX client serves
Android, iOS and the web, and a Rust Mac app hosts it. Hosted services relay traffic, give each
computer a hostname and agents their own e-mail; usage counts are on by default. One person; no
board, roles or cost per task (cost is per model, project and day). Its push with answer buttons is
matched by T3 Code's.

**What it adds that none of the four has:**

- A progress judge: a small model writes 3 to 8 outcomes from a task's brief, each weighted 1 to 3,
  and marks each todo, doing or done only from evidence (a commit, a passing run, a file, a posted
  review); the shown value stops at 99% until the lead accepts, and the judge's runs and spend are
  reported (daemon/brain/progress_judge.go, progress.go).
- routing.md: a table of executor, model and reasoning per kind of task that the lead reads before
  every launch and rewrites when a route went badly (daemon/brain/routing.go). The Symphony's
  experiments already write a kept trial model as a role's model; the difference is a table the lead
  owns.
- Once a day, every task whose wait has run out listed for the lead in one event, and a close judged
  by the runtime that the lead's next action reopens, while a person's close is final
  (daemon/brain/wait_end.go, settle.go). Waits with an end that wake an agent are in Paperclip.
- Watch: each push sent or held back judged afterwards from what the person did with it, a repeated
  pattern becoming one suggested change (docs/watch.md, daemon/watch/judge_notification.go); read
  from its doc and rules, not its judge code in full.

**Nearest in the four:**

- Symphony: auto-staffing, a model per role, experiments, asks.
- T3 Code: phone pushes and Live Activities.
- Orkas: a commander agent.
- Paperclip: delegation, decision expiry, the Reflection Coach.

**What taking it would mean.** Go and SQLite on its own client framework, one person throughout, and
a pace at which copied code goes stale within days: ideas only.

**Verdict: read for ideas**: the evidence-based progress judge, with the lead's routing table, the
daily batch of expired waits and the judgment of pushes as narrower variants. Nothing was run.

### ap9000/toolroll — read for ideas

Read at `d173838` (2026-12-02), 423 commits in the four weeks before; npm version 0.9.133, schema
v195. Licence: MIT (LICENSE), with bundled parts under Apache-2.0, MIT, CC0 and OFL. About 501,000
lines without tests over 3,183 files, a count from the code.

**What it is.** One Node daemon on SQLite that queues coding tasks, hands each to an installed agent
CLI in its own worktree under an OS sandbox, runs the project's checks and returns the result for a
person to approve. A web console, a Rust TUI and Swift macOS and iOS apps (read only through their
manifests) are clients of its HTTP API; approvals can be answered from the phone and chat apps.
Flows and named subagents with a soul file belong to one repository each. Interactive threads and
approval policies are off by default.

**What it adds that none of the four has:**

- A budget gate that lets work billed only to subscription plans through a used-up hard budget while
  API work waits, with budgets per person too, and a dollar cap per build attempt sealed into the
  approval (src/store.ts Store.budgetGate, src/spend.ts). Paperclip already classes runs as metered
  or subscription and books subscription at $0.
- A backward pass that also reads Claude Code and Codex session files on the machine and proposes
  instruction or decision edits only with verbatim evidence from two distinct sessions and a
  person's accept, plus lesson notes proposed by fixed rules when a failed check is followed by a
  passing revision (src/memory-pass.ts, src/lesson-notes.ts). Opendray/opendray also asks for two
  sessions before it drafts a skill.
- A per-phase route (plan, build, repair, review) folded into the approval digest; ACP agents run
  only after a conformance check of that exact binary (src/phase-routing.ts, src/acp-attest.ts).
- An OS sandbox (Seatbelt, or bubblewrap with seccomp) around each local unattended harness run,
  unfenced runs refused by default (src/sandbox-runtime.ts). It limits a local process and runs
  nothing in the cloud; there is no container target.

Its Standing Directions are Orkas's project rules in another form.

**Nearest in the four:**

- Symphony: a board, asks, dreams, a model per role.
- T3 Code: worktrees, quota sources.
- Orkas: project rules, background reflection, a shell sandbox.
- Paperclip: billing classes, hard-stop budgets, the Reflection Coach, cloud sandboxes.

**What taking it would mean.** TypeScript and SQLite, about 500,000 lines, migrations that refuse
schemas older than v190: ideas, not code or an upstream.

**Verdict: read for ideas**: the budget gate, the two-session evidence rule with lesson notes,
routes sealed into approvals, ACP attestation and a sandbox per local run. It does not meet the need
for pipelines and named agents shared by projects. Nothing was run.

### ELU-Labs/elu — read for ideas

Read at `b55b818` (2026-12-02) from its full history: 1,073 commits since its first on 2026-11-11,
837 in the first three days; npm version 0.1.65. Licence: MIT (LICENSE, the publishing company's
copyright). About 63,000 non-blank lines without tests, a count from the code.

**What it is.** A Node command-line app: a terminal UI, a background conductor for queued turns,
schedules and wakes, and a stdio MCP server per Claude turn that answers permission prompts. It runs
Claude Code, Codex, Antigravity and Grok Build behind one adapter interface, a worktree per session,
a kanban with a Needs you column, up to 30 named bots with instructions, model, schedule and MCP
that any project can use, and an orchestrator bot. State is JSON and JSONL files. Teammates'
computers share projects, sessions and one board peer to peer over Hyperswarm with a signed roster;
a teammate's runs are Claude only. At its default level, Full, the orchestrator has no dollar cap,
starts sessions in Full access, may approve for the owner, and is kept from its own cap file only by
a text match on shell commands. A local relay rotates several Claude subscription logins at 98% of a
window; whether the vendor's terms allow that is not confirmed.

**What it adds that none of the four has:**

- Facts that carry a source and a quote (required unless the owner is the source, checked only
  against project files), append-only, feeding shared 'Organization' memory lines written only on
  the owner's yes (lib/facts.mjs, lib/org-section.mjs). Each half exists apart in the four; the
  facts stay on one computer and hold findings, not decisions or rules.
- Learning offered only to turns on the owner's own messages, through a structured-output field no
  other turn is given, written as dated lines without a yes for each (lib/project-learnings.mjs,
  lib/runner.mjs).

Its autonomy levels with numeric caps are a variant of Paperclip's per-agent grants, tool policies
and budgets; its lessons run over archived sessions is in the Symphony, Orkas and Paperclip already.

**Nearest in the four:**

- Symphony: harness choice, worktrees, a board, dreams, board people on a server.
- T3 Code: drivers, a usage dashboard.
- Orkas: agent specs, reflection, model rotation.
- Paperclip: grants, tool policies, budgets with hard stops, consent before instruction changes.

**What taking it would mean.** Plain JavaScript on files, terminal only, peer to peer where the
owner wants one backend in the cloud, and very fast change: the two memory rules only.

**Verdict: read for ideas**: source-and-quote facts feeding memory written only on the owner's yes,
and learning only from the owner's own words. Nothing was run, so the Antigravity and Grok Build
paths and the peer sharing are not confirmed.

### mujacica/tade — read for ideas

Read at `15ee533` (2026-12-02), 603 commits in the four weeks before; version 0.4.4. Licence: MIT
(LICENSE). About 343,000 lines without tests, a count from the code.

**What it is.** A terminal control room for one person on macOS and Linux: one Node process with no
build step starts agents in node-pty or tmux lanes on six harnesses (pi, Claude Code, Codex, Grok
Build, OpenCode and ACP), runs a headless orchestrator spoken or typed to, derives each task's state
from git and processes, runs the project's checks and writes an event journal. `tade serve` runs it
headless on a VPS; a phone reaches a web view. Budgets warn at 80%. Pushes are held only under
approvals mode 'policy', not the default 'bypass'. Its judge needs a third-party paid API. No shared
server, board, decision record in git or named agents.

**What it adds that none of the four has:**

- A mistake confirmed twice in a project, counted in code, turned into a parked task to add a check
  (hook line, lint rule or test) that fails on the past cases (packages/core/src/mistakes.ts). The
  Symphony's dream already files tasks that may add checks; the rule counted in code is the
  difference. nodelike/sikemux retires a person's repeated rule into a lint in a similar way.
- Replay of landed tasks at their base commit with the person's original words on a candidate model
  or harness, varying one thing, graded by checks, the original tests and cost, with a scorecard of
  cost per landed task by harness, model, persona and template (packages/core/src/replay.ts,
  evaluations.ts).
- The project's CI gate jobs read from .github/workflows and the commit hook, run once per tree
  under a shared lock and recorded per commit (packages/checks/core/src/ci.ts).
- Races: one request to two to four agents, each on its own harness or model in its own worktree,
  ordered by facts, a person picking (packages/core/src/race.ts); razzant/claudexor and
  harnessdesk/harnessdesk also race.
- Templates: an immutable versioned DAG of agents with typed inputs, a repository among them, so one
  template runs across projects (packages/core/src/templates.ts).
- A merge-tree conflict forecast between live branches (packages/core/src/conflicts.ts), and a judge
  calibration table counted only from verdicts others wrote.

**Nearest in the four:**

- Symphony: dreams, experiments measured by cost, recorded checks; no budgets.
- T3 Code: usage pricing; replay fixtures for developers.
- Orkas: background reflection.
- Paperclip: budgets, the Reflection Coach, versioned routines.

**What taking it would mean.** TypeScript and a file journal with frequent renames: its rules port,
its code does not.

**Verdict: read for ideas**: mistakes turned into checks, replay scored by cost per landed task, CI
gates read from workflow files, races, and immutable templates shared across projects. Nothing was
run.

### goat-si/goat — evaluate in full

Read at `064e2b2814d05951c0493410f04582e56ea94243` (2026-12-03); a shallow clone of the pinned
source. LICENSE states MIT; NOTICE and bundled-component licence files are present. Counts from
code: 40,066 tracked files; 2,027,049 source lines, excluding tests/specs, fixtures,
vendor/third-party paths, dependencies, reference repositories, build/generated output, benchmarks,
protobuf bindings and lock files; unrecognized generated copies may remain. Blank lines and comments
are included.

**What it is.** a T3-derived desktop, web and mobile application with persistent bots, fleet goals,
decision authority and revisioned memory. No fleet, memory generation, real harness or billing trial
was run. Conversation memory and agent access default on; readiness, task-grant ceilings and
dispatch scopes still gate access. General human-team tenancy and stock T3 compatibility are
unconfirmed. Fork ancestry figures and a largest-file ranking were not supplied.

**What it adds that none of the four has:** - Claim fleet actions durably and look up uncertain
launches before issuing another attempt; behind a documented setting

([`goat-si/goat/apps/server/src/fleet/goals/GoalController.ts`](https://github.com/goat-si/goat/blob/064e2b2814d05951c0493410f04582e56ea94243/apps/server/src/fleet/goals/GoalController.ts)). - Re-read summary sources and exclusions inside each authorized durable-memory commit; runs by
default within an authorized generation

([`goat-si/goat/apps/server/src/memory/MemorySummaryCommit.ts`](https://github.com/goat-si/goat/blob/064e2b2814d05951c0493410f04582e56ea94243/apps/server/src/memory/MemorySummaryCommit.ts)). - Construct a decision caller’s authority at the authenticated boundary rather than accepting it in
request data; runs by default
([`goat-si/goat/apps/server/src/goatclaw/DecisionAuthority.ts`](https://github.com/goat-si/goat/blob/064e2b2814d05951c0493410f04582e56ea94243/apps/server/src/goatclaw/DecisionAuthority.ts)).

**Nearest in the four:** Symphony: decision authority and gated work. T3 Code: durable workflows,
remote threads and coding diffs. Orkas: named agents and memory tiers. Paperclip: agent decisions
and persistent roles.

**What taking it would mean.** Fleet and memory modules depend on renamed contracts, SQLite/event
stores and policy services. The chase runbook describes rename-normalized imports; its success was
not measured.

**Verdict: evaluate in full.** This project received 3/3 votes as a rival for one part and 3/3 as an
addition to the four together. 3 of the three judgments on the first question and 3 on the second
were marked borderline. The bot, fleet and memory implementation was read. Defaults, deployment and
reliability still need measurement. See [the case for a full
evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for the reasons and
the trial that would test them.

### musterhq/muster-code — read for ideas

Read at `6824dc81` (2026-11-25) from a local clone holding 41 reachable commits. Licence: MIT in
LICENSE; notices in THIRD_PARTY_NOTICES.md. A count from the code: 2,283 tracked files; 182,093
source lines (excluding tests, fixtures, vendor, .repos, build/generated paths and protobuf
bindings).

**What it is.** TypeScript desktop/runtime with local SQLite and a Paperclip REST backend. GET-only
import is separate from mutable checkout. Personal usage may be posted through a stand-in company
agent with billing metadata, not the actual model identity. Optional Hindsight recall defaults on
once configured, retain defaults ask. Docker network defaults none with explicit resource caps.

**What it adds that none of the four has:**

- Linked checkout records leases and durable outgoing work with server-state preconditions, not a
  replaced Paperclip backend (packages/agent-app/src/runtime/checkout/service.ts;
  packages/agent-app/src/runtime/checkout/outbox-policy.ts).
- Git hand-back requires new committed/dirty work and successful post-change tests when a test setup
  exists. Plain folders gate tests only when a run exists; explicit user done can bypass their
  changed-work check and the countdown. Blocking interactions hold hand-back; nonBlocking questions
  do not. Ordinary automatic mode offers cancellation and sends work to review
  (packages/agent-app/src/runtime/checkout/service.ts:823–899).
- Personal cost receipts distinguish payer/attribution from the company agent used for posting
  (packages/agent-app/src/runtime/checkout/costs.ts).

**Nearest in the four:**

- Symphony: task execution, review and usage evidence.
- T3 Code: desktop coding chat, diffs and local worktrees.
- Orkas: local specialists and memory tooling.
- Paperclip: the authoritative task/people/approval server consumed through APIs.

**What taking it would mean.** The authenticated checkout/lease/outbox boundary is a direct
integration alternative to backend fusion. Its local state and provider receipts still need testing;
optional memory/sandbox services add dependencies.

**Verdict: read for ideas.** This project received 3/3 votes as a rival for one part and 0/3 as an
addition to the four together. 3 of the three judgments on the first question and 1 on the second
were marked borderline. The local checkout and review hand-back connect the desktop to Paperclip.
Hindsight, Docker isolation and the accuracy of its receipts require configured trials. See [the
case for a full evaluation](orchestration-landscape.md#projects-that-could-be-evaluated-in-full) for
the reasons and the trial that would test them.

### selfref/t3code-aecode — read for ideas

Read at `329bbb14` (2026-11-15) from a shallow clone of its newest commit only. Licence: MIT in
LICENSE. A code count gives 32,508 tracked files and 1,258,975 source lines, including blank/comment
lines and excluding tests, fixtures, vendored/generated paths and lockfiles; generated files outside
those path names may remain.

**What it is.** TypeScript/Effect and SQLite add bounded memory services and Settings editors to
existing T3 clients. Saved decisions are text, not a typed human authority ledger. There is no new
workforce, task board, task budget or reflection process. Its separate app identity uses separate
data; the README describes a linear rebase stack without measured cadence.

**What it adds that none of the four has:**

- Default memory policy explicitly controls new-session native memory and the saved startup digest
  (packages/provider-core/src/server/memoryPolicy.ts).
- Full-access linked peers exchange revision/cursor-based memory changes when sync is enabled
  (apps/server/src/memory/MemorySync.ts).

**Nearest in the four:**

- Symphony: git decisions, rules and dream review.
- T3 Code: the harness/thread base and linked environments.
- Orkas: memory tiers and agent tools.
- Paperclip: memory connectors and agent home files.

**What taking it would mean.** The scope/source/cursor and native-memory policy contracts are useful
designs. Implementation depends on T3 identities, SQL and provider hooks; universal injection and
stock compatibility need separate verification.

**Verdict: read for ideas**: Read explicit native-memory coexistence and scoped peer contracts;
generic memory already exists in the four, without proof of uniform provider behaviour. Nothing was
run.

### zenstaff/zenstaff — read for ideas

Read at `02dbed71` (2026-11-15) from a local clone containing 3 commits. Licence: MIT in LICENSE;
separate hub terms not verified. A code count gives 9,302 tracked files and 1,397,779 source lines,
including blank/comment lines and excluding tests, fixtures, vendored/generated paths and lockfiles;
generated files outside those path names may remain.

**What it is.** TypeScript/Effect with React/Electron/mobile clients reuses T3 threads and
schedules. Local staff/company features coexist with an optional hub; no hub/sign-in falls back to
local behaviour. This tree therefore does not establish one self-contained multiplayer backend or
verified shared-memory learning. ZEN.md describes owned folders, thin hooks and a branding codemod.

**What it adds that none of the four has:**

- Conditional company routing adds autoMemoryDirectory to Claude launch settings for the current
  session (apps/server/src/zen/companies/companyMemory.ts).
- The optional hub bridge has explicit local fallbacks; remote governance is a separate, unverified
  dependency (apps/server/src/zen/hub/hubBridge.ts).

**Nearest in the four:**

- Symphony: project workflows and document decisions.
- T3 Code: the session, provider and workflow base.
- Orkas: named specialist agents and memory.
- Paperclip: companies, human roles and governed agent access.

**What taking it would mean.** The company-memory resolver and thin-hook/codemod organization are
bounded references. Staff services are T3-coupled; hub behaviour needs its own source assessment. No
measured upstream cadence is supplied.

**Verdict: read for ideas**: Read the company memory hook and explicit local/hub boundary;
multiplayer and hosted learning cannot be evaluated from this client repository alone. Nothing was
run.

## Known from the README

The 259 projects of this family known from repository facts and their README only. A verdict here is
a lead, never a finding, and what a row says a project does is what its README says.

### Worth a look or a watch

| Repository | Licence, language, stars, activity dates | What its README says it does | What it might add | Verdict |
|---|---|---|---|---|
| coollabsio/jean | Apache-2.0; TypeScript; 1,446 stars; pushed 2026-12-02 | a Tauri and Rust desktop over ten harnesses that also runs as a headless jean-server on Linux | its README says: one desktop sidebar over local and remote servers' projects, each action run on the server that owns the project | **README worth a look**: one idea for the desktop app and cloud running, a desktop that is also a client of several headless servers |
| open-mercato/cezar | MIT; TypeScript; 1,195 stars; pushed 2026-12-01 | a control centre for Claude Code, Codex and others, local or on a VPS, with a worktree per task and state in plain files | its README says: a task's pipeline as a short YAML node graph of agents, checks, loops, gates, pull requests and CI with a harness per step, and tokens and cost per run | **README worth a look**: one idea for pipelines shared by projects, a step graph mixing harnesses kept as a YAML file in the repository, with cost per run |
| nimbalyst/nimbalyst | MIT; TypeScript; 2,136 stars; pushed 2026-11-29 | a desktop workspace for Claude Code, Codex and OpenCode where agents' work is edited as Markdown, mockups and diagrams beside tracked tasks | its README says: an agent's edits shown as red and green changes in the rendered document, accepted or rejected one by one, and sessions linked to the files they touched | **README worth a look**: one idea for document review and navigation, accepting an agent's proposed edits in the rendered document rather than in a text diff |
| harnessrouter/harnessrouter | Apache-2.0; Python; 4,631 stars; pushed 2026-12-02 | one OpenAI Responses-compatible API over 31 harnesses, self-hosted in one Docker container | its README says: persistent sessions, streaming, files and cancellation, each session run as its own operating-system user | **README worth a look**: one idea for several harnesses from one backend, a single interface in front of many harnesses instead of an adapter per harness |
| daintreehq/daintree | Apache-2.0 (LICENSE file; the GitHub API reports NOASSERTION); TypeScript; 90 stars; pushed 2026-12-02 | a meta-harness and IDE that runs a person's own agent CLIs as a hierarchy of a global assistant, project assistants and workers | its README says: an ask_human tool whose questions go end-to-end encrypted to a phone through a relay in the person's own Cloudflare account, and written limits on what supervising agents may answer | **README worth a look**: one idea for the decision queue and for agents by role, written rules that bound what a supervising agent may answer in a worker's terminal |
| traycerai/traycer | MIT; TypeScript; 1,874 stars; pushed 2026-12-02 | a desktop app that runs several agents in parallel on a person's own subscriptions | its README says: boards shared by a team with tickets assigned to agents, real-time co-editing, and loops where agents debate an architecture or review code | **README worth a look**: bears on a task board, several people and mutual review; whether the sharing runs on a server in this repository is not confirmed, since its privacy section describes the maintainers' own services and Team plans |
| currentbits/solenta | MIT; JavaScript; 20 stars; pushed 2026-11-28 | a desktop app that runs six harnesses in parallel, a worktree per thread, with one local memory server injected into every session | its README says: a ledger of what earlier sessions ruled out, a trust score for the agent that wrote each entry, and citations checked against the current worktree before an entry is injected | **README worth a look**: one idea for the memory layer, checking a memory entry's file and commit citations against the code before injecting it and invalidating contradicted entries |
| slopus/happy | MIT; Swift; 24,942 stars; pushed 2026-12-02 | a mobile app, CLI and relay server for running Claude Code, Codex, Grok and any ACP agent on a person's own hardware, end-to-end encrypted | its README says: a colleague invited into a live session, both watching and either steering, through a relay server that is in the repository | **README worth a look**: one idea for several people, two people steering the same live chat session through a self-hostable encrypted relay |
| compozy/compozy | MIT; Go; 2,928 stars; pushed 2026-12-02 | runs the Claude Code, Codex and Cursor CLIs a person already has as always-on named agents with one main session per project | its README says: a scheduled read-only review of each project that leaves proposals, and Loops as named contracts with a goal, a verification, an iteration cap, a human gate and seven named endings | **README worth a look**: two ideas, a named agent's scheduled read-only review of its project (near dreaming tasks) and a bounded loop with named endings (near shared pipelines); its release binary asks for a Google or GitHub sign-in, which source builds skip |
| herdrdev/herdr | Apache-2.0; Rust; 53,890 stars; pushed 2026-12-01 | one Rust binary that keeps agents' terminals in a background server and spans several machines in one window | its README says: panes marked working, blocked or idle, and a CLI and socket API for agents to spawn panes, prompt each other and wait until another agent is blocked | **README worth a look**: the Symphony's agents live in terminals of an outside host, and this is such a host, headless and in Rust, that detects a blocked agent and lets agents address each other |
| openchamber/openchamber | MIT; TypeScript; 13,466 stars; pushed 2026-12-02 | a workspace for running and reviewing coding work on desktop, web, VS Code and mobile, on OpenCode | its README says: session goals checked after every turn, one task run on up to five models with the strongest results fused, a guided walkthrough of a large diff, and cost per session | **README worth a look**: one idea for the chat and diff view, running one task on several models and fusing the results; OpenCode is its only harness |
| codealong/codealong | Apache License, Version 2.0, January 2004; Rust; 78 stars; pushed 2026-12-02 | a macOS and Linux app that finds every Claude Code, Codex, OpenCode, Antigravity and Cursor session on the machine, wherever it was started, and shows them on one board by project, repo, worktree, branch and pull request | its README says: one queue of approvals, questions and pull requests to review, for sessions it did not start, plus new work sent to the account with room under its plan limit | **README worth a look**: For the decision queue it shows one way to gather what waits on a person from sessions started in an outside terminal or app, by reading the records each harness already writes. |
| patoles/agent-flow | Apache License, Version 2.0, January 2004; TypeScript; 1,826 stars; pushed 2026-11-20 | a live node-graph view of Claude Code and Codex sessions, fed by Claude Code hooks and by tailing Codex rollout files, as a VS Code extension or a web app | its README says: a graph of subagent branching and tool calls as they happen, with a timeline, a file attention heatmap and a transcript | **README worth a look**: For the thread interface it adds a graph view of subagents and tool calls that none of the four shows (T3 Code has a typed turn timeline and thread links, not a graph). |
| dspv/caprock | Apache License, Version 2.0, January 2004; Go; 58 stars; pushed 2026-12-02 | a desktop app and local daemon that runs and tracks Claude Code, Codex, OpenCode and Gemini CLI sessions in tabs, prices every turn at API list prices per repository, and shows plan windows | its README says: each pull request's checks and agent spend in one pipeline view, and the price of a session's next call at the context it carries | **README worth a look**: For cost per task it adds two views the four lack by name: agent spend carried onto the pull request through CI, and the cost of re-sent context per call; its opt-in task runner with a budget and test-command done criteria is close to what Paperclip already does. |
| tempestai-dev/tempest | Apache License, Version 2.0, January 2004; TypeScript; 200 stars; pushed 2026-11-27 | a desktop app (Node and Rust) that runs Claude Code, Codex, Gemini CLI, OpenCode, Copilot CLI, Cline and Goose in parallel worktrees under a per-OS process sandbox | its README says: a local code-knowledge graph built once and queried by every parallel session instead of each reading the files | **README worth a look**: For token cost it adds a shared code index that none of the four has; the 55 to 88% saving is from the maintainers' own benchmark and not confirmed elsewhere. |
| oll4com/spaceapp | MIT License; TypeScript; 30 stars; pushed 2026-11-28 | a self-hosted web app on Docker Compose (React, Fastify, Temporal, PostgreSQL with pgvector) where rooms hold panes of up to 16 coding CLIs, browsers and tools, with a shared memory of decisions | its README says: a coordinating agent that reads every pane's progress, sends next steps toward a goal, and asks the person only about releases, deletes, third parties, money and changes of direction | **README worth a look**: For the decision queue it shows an escalation rule at the level of a goal: a coordinating agent asks the person only about releases, deletes, third parties, money and direction, with allowances off by default. Orkas already classifies shell commands into named classes with allow-once or allow-the-class and Paperclip parks risky tool calls for a person; what differs is that the classes are about the goal and the coordinator decides, not the command. Its licence moved from Apache-2.0 to BSL 1.1 to MIT across versions, MIT from 1.1.7. |
| raysonmeng/agent-bridge | MIT License; TypeScript; 443 stars; pushed 2026-12-02 | a local bridge that keeps Claude Code and Codex as live peers in one working session, passing only their agent messages over an MCP channel and the Codex app-server protocol | its README says: review comments pushed into the other harness mid-turn, task splits negotiated between the two, and a handoff to the other side when one subscription window runs out | **README worth a look**: For several harnesses it pairs a live Claude Code session and a live Codex session on one task, passing review comments into the other's thread mid-turn with tag filtering so contexts do not merge. Messages between agent sessions of both harnesses already exist in the Symphony, and the quota hand-over was read in code in sno-ai/sno-station, so the one idea left is review during the turn by the other harness rather than after it. |
| altharide/althar | Apache License, Version 2.0, January 2004; TypeScript; 27 stars; pushed 2026-12-02 | a desktop app for macOS, Windows and Linux where a coordinator that knows the repositories, rules and past decisions splits work into tasks, gives each to Claude Code, Codex, Copilot, OpenCode, Junie or other agents, and shows them on one board | its README says: review by a model from another lab where the lead fixes each finding or sets it aside with its reason, shown with the diff, checks and screenshots in one Needs-you lane of a desktop board | **README worth a look**: Against the four and the projects read in code: its parts are each already in one of the four or read in code elsewhere. A Needs-you queue is Paperclip's inbox; skills chosen per agent and synced into each harness are Paperclip's; a coordinator splitting work is and the Orkas Commander; memory with rules and project knowledge in every prompt is Orkas'; moving to another account at a limit is. Review by another vendor's model with a per-finding ledger and a hand-over at a quota threshold were read in code in sno-ai/sno-station, and a desktop board with a coordinator and many ACP harnesses in kdlbs/kandev. What is left is one idea: the cross-lab review loop placed in the board's Needs-you lane, visible from its README; its "past decisions" are one sentence with no description of where they are kept, so a sheet would rest on the README's words about itself. |
| avirtual/clodex | Apache License, Version 2.0; JavaScript; 139 stars; pushed 2026-12-02 | an Electron desktop app and headless Linux node that runs Claude Code and Codex as terminals, with an agent message bus, a proxy for per-turn token and cost telemetry, and peered machines in one fleet | its README says: message delivery that is aware of the prompt cache: a non-urgent message to a cache-cold Claude session waits instead of re-billing its context | **README worth a look**: For cost per task, its README describes a cost rule none of the four states (holding a message to a cache-cold session so its context is not billed again), plus per-turn cost and cache warmth read by a proxy. Per-turn usage with cache tokens is already Paperclip's and a cache-stable prompt order is Orkas's; holding a message by cache warmth is in neither. |
| block/berd | Apache License, Version 2.0; TypeScript; 1,073 stars; pushed 2026-11-24 | a Tauri and React desktop app over a pinned Goose backend sidecar, published by Block, built so organizations can make private distributions | its README says: a pattern for following an upstream: the backend is pinned by a lockfile commit with a sync command, and private distributions overlay settings and resources through declared seams instead of forking the source | **README worth a look**: It fails the several-harnesses need (one Goose backend). For keeping up with an upstream, the four already follow upstreams: the Symphony documents a private downstream that merges upstream by an import task, Paperclip admits only pinned harness versions and T3 Code syncs pinned reference repositories. What differs, per its README, is that a private distribution overlays settings and resources through declared seams so there is no fork to fold upstream into, and the upstream backend is bumped by a lockfile commit and a sync command. |
| cristicretu/diri | GNU Affero General Public License, Version 3; Rust; 507 stars; pushed 2026-11-30 | a native Rust and GPUI app that runs more than a dozen agent CLIs side by side, locally or over SSH, with worktrees, diffs, notes as plans and schedules | its README says: harness support as data: one JSON manifest per agent says how to launch and resume it, which keys answer its prompts and how to read its status from the screen | **README worth a look**: For several harnesses, the four add a harness in code (Paperclip's adapter contract, ACP clients in Orkas and T3 Code), while its README says a new terminal agent is one data file, which suits watching terminals as the Symphony does. Paperclip's adapters are code behind one contract, T3 Code's adapters declare capability flags in code, Orkas runs ACP CLIs through one client; none describes a terminal agent by a data file. |
| jackalope-dev/jackalope | Apache License, Version 2.0; Rust; 5 stars; pushed 2026-12-02 | a Tauri desktop app that runs Codex, Claude Code, Gemini CLI and other ACP agents in worktrees with task queues, planning, review and quota-aware account routing | its README says: one prompt sent to up to four agents at once with their results compared side by side | **README worth a look**: For several harnesses, none of the four states running one prompt on several harnesses and comparing the results; its README says team collaboration, remote execution and budgets are future work. the closest features are T3 Code's thread fork and Orkas's split of one message into parts for several agents; neither runs the same prompt on several harnesses to compare. |
| juliensimon/canopy | GNU Affero General Public License, Version 3, 19 November 2007 (its README adds that commercial licences are offered; the GitHub API reports NOASSERTION); Swift; 113 stars; pushed 2026-10-20 | a native macOS app that runs several Claude Code sessions in tabs, each in its own worktree and optional sandbox, and merges each branch back | its README says: a pre-flight before a merge that shows how one worktree's branch collides with every other worktree in flight, including clashes git cannot see such as two migrations with the same sequence number | **README worth a look**: For a board running parallel tasks it names one idea none of the four lists, a cross-branch collision check before a merge; it drives Claude Code alone, so it adds nothing to the need for several harnesses. |
| kc1t/alethe-agents | GNU Affero General Public License, Version 3, 19 November 2007; TypeScript; 1,251 stars; pushed 2026-12-01 | a local-first Tauri desktop app that runs Claude Code, Codex, Copilot and shells in PTY panes, with an optional orchestration board where a lead agent delegates to Claude and Codex workers | its README says: playbooks drawn as a canvas whose conditions on quota, model price and spend pick each worker's model, and a card per worker carrying its cost, tokens and diff | **README worth a look**: Paperclip already counts cost per task and keeps budgets, but routing a task to a cheaper or spare model by live quota and spend, saved as a playbook file a skill plans with, is one idea for cost per task that none of the four lists. |
| seemseam/claude_codex_bridge | AGPL-3.0 - GNU Affero General Public License v3.0; Python; 3,637 stars; pushed 2026-11-25 | a TUI and daemon that runs Codex, Claude, Gemini and other CLI agents in visible panes, with /ask delegation between them, FIFO message queues, a shared memory file and an Android remote | its README says: role Packs under a separate host-neutral Agent Roles Spec: a specialist agent's skills, memory and tool dependencies packaged once and mounted onto a chosen harness | **README worth a look**: For named agents with their own instructions across projects and harnesses, its README names a role package format published as its own host-neutral specification, bound to a harness when the role is mounted (`ccb roles add agentroles.ccb_self:codex`) and removable again. The four have agent definitions and packages tied to their own product: Orkas's agent.json and Paperclip's company package of agents with role, skills and instructions plus a.paperclip.yaml, each agent bound to a harness by its adapter. What the README adds is the idea of one format outside any one product that also carries memory and tool dependencies; it gives one paragraph on it, so the substance is in the spec repository, SeemSeam/agent-roles-spec, which was not judged. The board, several people and cost are not named. |
| vilmire/adhdev | GNU Affero General Public License, Version 3 (README: AGPL-3.0-or-later); a separate cloud edition is not in the repository; TypeScript; 126 stars; pushed 2026-12-02 | a self-hosted daemon and web dashboard that drives seven coding CLIs and several IDEs, with a pull-based task queue shared by paired machines, a coordinator agent and a 'Refinery' that merges finished worktrees into main when the repository's gates pass | its README says: routing each task by a difficulty grade (easy, medium, difficult) to a slot of provider, model and thinking level, skipping a subscription whose 5-hour or weekly window is nearly out and spending first the quota that would expire unused, with a forecast shown before the run; and harness integrations written as data manifests a user can override locally | **README worth a look**: For several harnesses and cost per task, quota routing alone is read in code in latand/delegatus and vtmocanu/uzi, but grading tasks by difficulty into per-provider model slots combined with quota windows is not in any of the four (Paperclip and Orkas only read the windows or fall back in a fixed order), and the provider manifests bear on keeping many harnesses current; the merge gate, cross-provider second opinion and shared queue are read in code elsewhere. |
| adrianeyre/lanewise | MIT (LICENSE file); TypeScript; 0 stars; pushed 2026-12-02 | a Tauri desktop Git client with a commit graph, hunk staging, side-by-side diffs and pull requests | its README says: a base, ours and theirs conflict view where the resolution is built one hunk at a time, with model suggestions a person accepts | **README worth a look**: for a person reviewing an agent's merge of upstream changes, a three-way view built hunk by hunk, which none of the four has; it drives no harness |
| agent-squid/squid | MIT License; Python; 20 stars; pushed 2026-12-01 | browser UI (a FastAPI server) that runs Claude Code, Codex, Cursor Agent, OpenCode, Pi and Antigravity as named #topic@agent lanes with per-prompt usage. | its README says: a one-off turn that carries only the last N exchanges, shown beside the full-session turn with the tokens and cost of each, so the cost of the context in a session can be measured prompt by prompt. | **README worth a look**: For counting tokens and cost, its README describes comparing a resumed session against a turn that carries only the last N exchanges, with the tokens and cost of each. The Symphony counts tokens per task, role and round and runs experiments across tasks by their figures, and Paperclip shows quota windows, but none of the four was found to compare context sizes prompt by prompt. Its README does not say where it stores history (no SQLite is named). |
| AlinScreciu/inklode | MIT; TypeScript; 1 stars; pushed 2026-11-24 | a Tauri desktop Markdown notes app over a plain folder with an MCP server for agents and git authorship | its README says: changes made outside the app held in a review inbox until accepted, and lines carrying evidence (a command, file or URL) the app re-runs on click | **README worth a look**: for document review, agent edits held until a person accepts them and claims checked by re-running their evidence; the Symphony reviews documents with cards but re-runs no evidence; version 0.1.0 |
| cesarferreira/stax | MIT (LICENSE file); Rust; 138 stars; pushed 2026-12-02 | a Rust CLI for stacked branches and pull requests that rebases the rest of a stack when a base changes | per its published crate docs: only the conflicted files of a rebase sent to a configured agent before the rebase resumes, and agent worktree lanes kept rebased on trunk | **README worth a look**: for keeping up with an upstream by agent, conflicts of a rebase handed to an agent file by file; T3 Code rebases pull-request stacks without an agent |
| clawnify/ateam | Dual: GNU General Public License v3.0 or later, or a commercial licence (LICENSE: "1. Open source: GNU General Public License v3.0 or later (GPL-3.0-or-later)."); TypeScript; 20 stars; pushed 2026-12-02 | electron and iPhone app running Claude Code, OpenCode, Codex and Antigravity, one git worktree per task, with a hook-driven kanban, a Lead chat across machines and a Needs You queue of agent questions and proposed tasks. | its README says: a changes view that, for a change of eight or more files, reads the diff step by step with the agent's reason for each step and shows first the changes the agent's own account never mentions | **README worth a look**: For the diff-view need, none of the four orders a diff by the agent's stated steps and puts first what the agent did not mention; the rest (worktrees, kanban, question cards, VPS boxes) the four already have. |
| cyl-castillo/agent-console | GNU Affero General Public License, Version 3, 19 November 2007; Rust; 10 stars; pushed 2026-12-02 | tauri desktop app that runs Claude Code, Codex or OpenCode per session and writes every prompt, approval, tool result and diff into a hash-chained ledger, with a per-turn verdict computed from witnessed checks. | its README says: one idea visible in its README: a verdict per turn computed from the checks the console saw run after the last edit (verified, unverified, claim contradicted), and one versioned approval policy file compiled into what Claude Code, Codex and OpenCode each enforce | **README worth a look**: The core is already in the four: Paperclip treats a run's finish as a claim and classifies it against evidence, the Symphony gates a land on recorded runs (evidence-is-the-gate), Paperclip and the Symphony keep approval queues, and the Symphony's decision cards already live in git history. Its hash-chained ledger records tool approvals, not the owner's decisions. Its policy is per repository, not per named agent, so it does not meet the named-agent permissions need; what is new (a verdict per turn rather than per task, one policy compiled into each harness's own permission settings, where Paperclip enforces tool policies at its gateway) can be read from the README without a sheet. |
| dateo/marathon | AGPL-3.0; Go; 2 stars; pushed 2026-12-02 | one to five Claude Code agents in Docker on a Linux machine, each with its own login, with shared MCP services in their own containers | its README says: permission prompts, questions, open points of finished turns and interrupted tasks in one inbox, first answer winning | **README worth a look**: for the decision queue, the open points of a finished turn turned into inbox items beside prompts and questions, which none of the four records in that form; Claude Code only, so nothing for several harnesses |
| devlint/GitWand | MIT (LICENSE file); TypeScript; 201 stars; pushed 2026-12-02 | a Tauri desktop Git client with pull-request review across six forges, cross-fork pull requests and agent tabs in worktrees | its README says: a conflict predictor that runs the merge it predicts, and deterministic resolution of trivial conflicts before an agent | **README worth a look**: for folding in upstream changes and the diff view, conflict prediction and deterministic resolution ahead of an agent; T3 Code has diffs and merge actions but no conflict engine |
| devswha/ovis | MIT License; TypeScript; 2,300 stars; pushed 2026-12-03 | desktop, phone and browser client built on herdr that shows agents running on a computer as chats, with approvals as cards and the live terminal one click away. | its README says: a chat and phone view over the same herdr panes the Symphony already starts agents in (its 'Go to session' focuses a Herdr pane), without moving sessions into another app | **README worth a look**: For the chat-interface need, T3 Code has its own phone clients but runs its own sessions; Ovis reads the herdr sessions the Symphony launches today, which is one idea worth reading in its guide. |
| domios-dev/domios | AGPL-3.0; Rust; 79 stars; pushed 2026-12-02 | a desktop app that runs Claude Code, Codex and other agents with memory of facts and decisions, overnight dreams, Planner, Worker and Orchestrator teams, and Blueprints | its README says: 'Neighbors', a trusted contact's agents asking across an explicit access grant | **README worth a look**: for several people, agents of two people asking each other under an explicit grant; its memory, dreams and teams each have a near equivalent in Orkas, the Symphony and Paperclip |
| edgehero/pi-dispatch | MIT License; JavaScript; 202 stars; pushed 2026-12-02 | runs the Pi coding agent as background jobs in throwaway containers on a machine or server, with spending limits nested per job, project and day, a review job, and one web page for what needs a person. | its README says: proposals of a cheaper model per job role with the numbers to compare, and a capped trial of a newer Pi version or extension on a real job before a person adopts it | **README worth a look**: For the cost need Paperclip already counts cost per task and enforces budgets, and ordered fallback models are in T3 Code and Orkas; none of the four proposes a cheaper model per role from measured runs or trials a new agent version on a capped real job before adopting it. That is adjacent to, not the same as, the owner's wish to fold an upstream project's updates in with an agent. It drives only Pi. |
| gaurav8936/oneroof | MIT; Swift; 8 stars; pushed 2026-11-28 | a macOS app that runs Claude Code, Codex, Gemini CLI, Kimi and Antigravity sessions in one window | its README says: one inbox of every session's asks, urgent first, with each answer kept in the session's history, and a morning page of what failed overnight | **README worth a look**: for the decision queue, asks of five harnesses' terminal sessions in one inbox with the answers kept per session, and a morning page of overnight failures; Paperclip's inbox holds only its own tasks' approvals |
| Gentleman-Programming/gentle-shell | MIT License (its copyright line is dated 2025 and names an individual, not the repository owner); TypeScript; 3,144 stars; pushed 2026-12-03 | a workspace package for the Pi coding agent: a parent agent that delegates to explorer, writer and verifier subagents, with live per-subagent cost, diffs, model profiles with fallbacks and permission modes, plus a desktop app built on Herdr. | its README says: written rules for when a parent agent works inline, sends one read-only explorer, splits work among parallel writers or calls an independent verifier, with the benchmark runs that set those rules. | **README worth a look**: For agents used by role, its README states a sizing rule (understood, low-risk work inline; an explorer past about 3 calls and 10k tokens; parallel writers only for independent units; a verifier only for a named high-risk item) measured against cost and acceptance. The closest of the four is the Orkas Commander, which answers light requests itself and delegates the rest, with no stated threshold or measurement; Paperclip lets agents make subtasks with no rule for when. It supports only the Pi harness, so it adds nothing to the several-harness need, and its memory is a separate package (Engram) that is not bundled. Its benchmarks are single runs (n=1), as its README says. |
| Githab-capibara/fs-rs | MIT (LICENSE file); Rust; 0 stars; pushed 2026-11-24 | a Rust desktop dashboard that watches forks and lists the upstream commits each fork lacks, rated by a local model | its README says: one upstream commit at a time ported by an implementer, a reviewer that runs linters and tests, and a verifier whose approval alone moves main | **README worth a look**: for following an upstream with an agent, a queue of a fork's missing upstream commits each ported by three agent roles; the Symphony imports upstream by a merge task; it runs OpenCode only and its interface is partly in Russian |
| gregce/tortie | Apache License, Version 2.0; TypeScript; 97 stars; pushed 2026-12-03 | a macOS agent multiplexer over its own bundled tmux, with an editor, Git sidebar, diffs, an iPhone app and 13 CLI agent profiles added by JSON file. | its README says: a Redline tab that marks an agent's edits to a Markdown or text file since the last commit in place and lets a person revert one phrase or accept all; and a 'Catch Me Up' view that shows a person's asks and the agent's closing answers verbatim from the agent's own log. | **README worth a look**: For document review, the Symphony's branch pages mark blocks as added, changed or removed, and T3 Code and Paperclip show code diffs, but no indexed feature of the four lets a person revert one phrase of an agent's prose edit in place, which the Redline tab does. |
| herdrdev/herdr-core | Apache License, Version 2.0; Rust; 1,041 stars; pushed 2026-12-03 | a headless runtime (hc) that keeps programs and agents in persistent terminals on local and SSH machines, lets agents start child agents from role templates and hear back, and exposes an OpenRPC API. | its README says: a harness-neutral status protocol: a program reports working, done, blocked or error through a terminal escape sequence (OSC 7501), and the runtime stores that instead of guessing from screen text or knowing agent brands. | **README worth a look**: For several harnesses, the four each write one adapter per harness (Orkas, Paperclip) or read one transcript format per harness (the Symphony's heartbeat), while its README defines one status protocol any program can speak, which is an idea to weigh before adding harness number four; it is young (created 2026-10-16). |
| hoxiai/hoxi | Apache-2.0 (LICENSE file); its README says signed installers add optional commercial parts; Go; 2 stars; pushed 2026-12-02 | a Go and Wails desktop workbench that runs seven CLIs or its own engine, with approvals and OS sandboxing for destructive commands | its README says: project-scoped links with which a PM or tester files issues with screenshots and marks retests on the developer's machine | **README worth a look**: for several people, scoped links for people who are not developers to file and retest issues against one developer's instance; its README says signed installers add optional commercial parts |
| icesword0760/matou | GNU General Public License, Version 3, 29 June 2007; Rust; 80 stars; pushed 2026-12-02 | a Rust and GPUI desktop workbench running Claude Code, Codex, Antigravity and DSH side by side, with provider and account switching, cross-harness dispatch, a fork graph, a four-column board and a context and cache optimizer. | its README says: a context and cache optimizer for Claude Code: it compresses oversized command output while keeping the raw log searchable, warns on repeated reads of unchanged files, shows prompt-cache reuse and remaining cache lifetime per session, and can warm the cache by hand. | **README worth a look**: For cost per task, the Symphony, T3 Code and Paperclip count cache reads and writes after the fact, and Orkas orders its own agent prompt to keep the cache stable and compacts history. None of the four trims a harness tool output, warns on repeated reads, shows cache time left or warms the cache for a Claude Code session, which its README says it does. Its account switching and cross-harness dispatch are already covered by Orkas credential rotation and Paperclip per-agent harness and accounts. |
| joaoh82/yardsort | GNU General Public License, Version 3, 29 June 2007; Rust; 15 stars; pushed 2026-11-30 | tauri desktop app that runs terminal agents in git worktrees, with hand-off briefs, YAML workflows, triggers, usage counts and project memory. | its README says: smoke tests an agent writes as YAML in the repository and the app runs step by step with outputs and screenshots, and each changed file marked with the agent that wrote it. | **README worth a look**: For the need of checking agent work and recording it, its README describes agent-written, person-gated smoke tests kept in the repository and per-file authorship of changes, which none of the four lists; its workflows, hand-off and approved-lesson memory overlap T3 Code's workflows and portable hand-off and Paperclip's reflection proposals. |
| junyudev/nodex | Apache License, Version 2.0; TypeScript; 71 stars; pushed 2026-12-02 | cross-agent desktop and mobile workspace where a chat in one harness delegates parts to others, with an Inbox, Pages on a Board and Team Spaces. | its README says: an Inbox that suggests project, agent, model and effort for each dropped message while weighing what each plan and key has left. | **README worth a look**: For several harnesses and cost, its README says the Inbox reads each plan's remaining usage before it picks a model for new work, which none of the four does (T3 Code delegates to a chosen provider, Paperclip waits for a limit to reset); its cross-harness delegation itself is already in T3 Code's delegate_task. |
| leepokai/Codync | Apache License, Version 2.0; Rust; 2,589 stars; pushed 2026-12-03 | rust host plus phone, desktop and terminal clients that turn ~40 ACP coding agents into named persistent bots with group chats and bot-to-bot requests. | its README says: the Grok Bot model on any harness: a bot with a name, standing instructions, one persistent chat, its own folder plus project folders, a permission policy, and long work pushed to threads. | **README worth a look**: For named agents across projects it states it follows Grok Bot, the model they named, but Orkas already has named agents backed by local CLIs with a permission policy and project rosters, so the one idea to take is its bot shape (one chat per bot, an event box feeding threads, a team MCP server for bot-to-bot requests). |
| marcinwadon/hennery | AGPL-3.0 (LICENSE); Rust; 3 stars; pushed 2026-12-02 | a self-hosted Rust cockpit for ACP sessions on several machines, a collector serving the browser UI and a host process per machine that connects out to it | its README says: Agent Skills directories and hook sets distributed to chosen hosts, and an MCP gateway with per-project 'hats' | **README worth a look**: for settings shared by agents across projects and machines, skills and hook sets pushed to chosen hosts and an MCP gateway scoped by project path; the Symphony installs skills per project and Paperclip writes them into run-scoped homes, neither across a person's machines; one owner per collector, in early testing |
| MarlBurroW/sillage | MIT License; TypeScript; 38 stars; pushed 2026-12-02 | desktop or self-hosted server (Docker, Kubernetes) driving six coding CLIs, with worktrees, a board, shared memory, schedules, cost per session and phone access. | its README says: benchmarks that run one prompt across agents, models and effort levels for side-by-side comparison, and one project memory of decisions and pitfalls written by whichever CLI ran. | **README worth a look**: For several harnesses and cost, its README describes user-facing benchmarks that run one prompt across harnesses, models and effort levels, side by side, with corrections sent back; Paperclip has only a developer-side eval matrix runner and the others none. Its board, cost per session and project memory overlap the Symphony's board, Paperclip's cost counting, T3 Code's usage dashboard and Orkas's project memory tier. |
| microsoft/agent-host-protocol | MIT (LICENSE); TypeScript; 490 stars; pushed 2026-12-03 | the specification and client SDKs (Rust, Swift, Go, .NET, TypeScript) of a protocol between a standalone sessions server and the clients that share a synchronized view of its agent sessions | its README says: one published protocol, whose reference server is the VS Code agent host, that a fused server could speak so outside clients open its sessions | **README worth a look**: for one backend serving several clients, a published protocol that VS Code's agent UI already speaks, which a fused server could host instead of a protocol of its own; none of the four speaks it, and T3 Code syncs its clients over its own protocol |
| mrmans0n/alas | MIT License; Swift; 29 stars; pushed 2026-12-03 | native macOS workspace running agents in libghostty terminals or ACP chat panes across worktrees, with line review, PR shepherding and in-app merge. | its README says: review comments on any line, changed or not, that the agent itself reads, answers and resolves one by one, so each comment is a thread the agent closes. | **README worth a look**: For the diff need, T3 Code already sends line comments to the agent in one message, lets a person reply and resolve on the host and wakes the agent on failed checks, reviews and conflicts, so the CI shepherd is not new. The one idea to learn from is the agent answering and resolving each review comment as its own thread. |
| NekroAI/kitestring | AGPL-3.0; Go; 23 stars; pushed 2026-12-03 | a board of every Claude Code, Codex and Antigravity session on a person's machines, with a list of what needs the person and phone notifications | its README says: a requirement board where agents record requirements the person confirms, hands to a session and accepts with screenshots | **README worth a look**: for the task board and the queue for a person, requirements filed by agents that a person confirms before work and accepts with screenshots after; the Symphony's agents file tasks and its owner decides cards, without acceptance by screenshot |
| Paradigm-Study/claude-share | MIT (LICENSE file).; TypeScript; 1,347 stars; pushed 2026-10-30 | a Claude Code plugin and room server on Cloudflare Workers through which a host shares a live session by link | its README says: a guest prompts into the host's session from their own Claude Code, with every edit, command and network call asking the host first | **README worth a look**: for several people, a guest prompting another person's live session while the host approves each tool call; omnigent-ai/omnigent, read in code, shares sessions at read, edit and manage levels; Claude Code only, and not end-to-end encrypted |
| puemos/lareview | MIT OR Apache-2.0 (LICENSE-MIT, LICENSE-APACHE); Rust; 185 stars; pushed 2026-11-12 | a local review workbench for a pull request, local refs or a pasted diff, working with the person's own coding agent | its README says: a diff reorganised into flows ordered by risk before a person reads it | **README worth a look**: for a good view of the diff, a change regrouped into flows and ordered by risk; T3 Code shows per-turn diffs by file |
| purlis/purlis | Apache-2.0; Rust; 12 stars; pushed 2026-12-03 | a Tauri desktop app (Rust core) running Claude Code, Codex and opencode chats side by side across workspaces, each in a sandbox for its harness | its README says: workspaces, agent roles, journals, todos and memory kept as plain files in a git repository the person owns and shares by pushing | **README worth a look**: for named agents across projects and memory, roles and memory in a git repository of the person's own, shared and reviewed by pull request; Orkas keeps agents and memory in its app's store, and the Symphony keeps rules in each project's repository |
| quanticstudios/pitwall | MIT License; Go; 24 stars; pushed 2026-12-02 | desktop terminal for several coding agents with a status sidebar, an inbox and board of agents by what they need, a Claude Code/Codex desktop chat over the live TUI, and a fleet mode of workers | its README says: fleet lanes: the orchestrator agent starts each worker on a small, normal or big lane, each lane a preset of harness, model and effort, and pitwall restarts a worker on the big lane (or tells the orchestrator) when its checks fail again after two rounds of sent failures; also a report of agents' hook-reported errors grouped by cause with an estimate of their tokens, copied by hand to an agent | **README worth a look**: For agents used by role it shows one idea: pick the model by the size of a task and move a worker to the strongest model when its CI keeps failing. The rest is visible from the README and close to what the survey already holds: the lane is chosen by the orchestrator agent through `pitwall worktree new --lane small`, not measured; the error report is copied to the clipboard by hand, where Orkas already reviews agents' activity on a timer and rewrites their notes and skills and Paperclip keeps a failure cause on each run; and the README gives time per task from prompt to merge, not cost per task (its costs are per agent and per day at API prices, tokens per session). Model choice by task kind is already read in code elsewhere in the survey (runfusion/fusion resolves a token budget by task size; fabro routes models by a stylesheet). Not enough for a sheet. |
| RAIT-09/obsidian-agent-client | Apache License, Version 2.0; TypeScript; 2,490 stars; pushed 2026-11-17 | obsidian plugin that chats with Claude Code, Codex, Gemini CLI and other ACP agents beside notes, which the agent reads and edits | its README says: a live agent chat embedded inside a document by a code block, @-mentions of notes down to selected lines, and note edits shown as word-level diffs in the chat | **README worth a look**: For navigating documents it shows one idea the four lack in this shape: an agent conversation that lives inside a note and survives restarts, where the Symphony's documents take comments and callbacks rather than an agent working in place. |
| rclsilver/threavia | Apache-2.0 (LICENSE file); Go; 2 stars; pushed 2026-11-18 | a Core on PostgreSQL and S3-compatible storage with backends that dial out to it by gRPC from a laptop or Kubernetes pods, and web and VS Code clients, for Claude Code and Codex | its README says: projects keeping instructions, tasks with dependencies, decisions, history, memory and skills across conversations, with permissions and questions answered from either client | **README worth a look**: for one backend on PostgreSQL with execution on a laptop or in pods, a Core that execution backends connect out to, holding tasks, decisions and memory per its README; two harnesses only |
| rends-east/reemoat | GNU Affero General Public License, Version 3; TypeScript; 31 stars; pushed 2026-12-01 | self-hosted daemon, control plane and relay to run six coding CLIs on your own machines and supervise them end-to-end encrypted from a desktop or phone app | its README says: a relay that forwards bytes it holds no key for, machine-scoped short-lived capabilities from a self-hosted control plane, and agents of different harnesses messaging each other across machines through an MCP server | **README worth a look**: For running agents on your own servers and reaching them from anywhere it shows one design idea the four do not state: an end-to-end encrypted relay with per-machine capability tokens, plus cross-machine, cross-harness agent messages that wake an idle session. |
| Ryrahul/session-relay | AGPL-3.0; TypeScript; 10 stars; pushed 2026-11-23 | /share and /pickup commands in seven harnesses that pass a session from one person to another, with a self-hosted web app to read shares | its README says: a hand-off carrying goal, decisions, done work, next steps and open questions, picked up by another person on another harness | **README worth a look**: for several people across harnesses and the record of decisions, hand-offs between people that carry decisions; T3 Code's hand-off is between providers inside one person's thread, and Paperclip's case hand-offs stay inside its own runs |
| sheprd-labs/sheprd | Apache License, Version 2.0; Rust; 2,409 stars; pushed 2026-12-03 | native Rust/GPUI desktop workspace over herdr or tmux terminals with repositories, worktrees, agent chat, change review, pull requests, plan usage and SSH and cloud machines | its README says: teleport, which moves a worktree to another host with its uncommitted changes, running programs and agent sessions | **README worth a look**: For running on cloud infrastructure it shows one idea none of the four states: moving a live worktree with its agent sessions from the laptop to a remote host; the rest (review notes sent to the agent, plan usage) T3 Code has. |
| SirAllap/agentglass | MIT License; TypeScript; 350 stars; pushed 2026-12-01 | desktop workspace attached to tmux agent sessions with diffs, pull request review, a browser agents drive, a queue of held tool calls, cost per session and an Android companion | its README says: a per-project orchestrator whose policy, set in Settings, names which engine orchestrates and which work, what a worker may touch, and rules that change that when a plan's quota runs low | **README worth a look**: For agents used by role with permissions it shows one idea the four lack as stated: a role policy that switches engines when a plan's quota runs low, where Paperclip waits for a reset and Orkas falls back only on failure; the rest overlaps T3 Code and the Symphony's queue. |
| tacyan/zaivern-code | Apache License, Version 2.0; Rust; 59 stars; pushed 2026-12-01 | single-binary desktop cockpit for 30+ coding CLIs with an optional line-range ownership ledger enforced by git hooks | its README says: a ledger of which lines each live agent owns, which refuses an overlapping write before it lands | **README worth a look**: For several agents working one repository it shows one idea none of the four has: line-range ownership checked by git hooks; its own README says it prevents conflicts by refusing writes and does not catch semantic conflicts. |
| Thurbeen/thurbox | MIT License; Rust; 122 stars; pushed 2026-12-03 | tUI over Fleet, an engine that keeps agent sessions as declared resources reconciled by controllers, with ssh and WSL machines and a Lua interface | its README says: agent work as declarative resources (Task, TaskConfig, EnvProvider, ChangeRequest, CronTask) in a file store with compare-and-swap writes and controllers that record intent before acting | **README worth a look**: For pipelines shared by projects it shows one model none of the four uses: a spec-and-status reconcile loop over agent tasks, with shared launch configs and scheduled tasks driven by `fleet apply`. |
| weellio/gander | MIT.; JavaScript; 12 stars; pushed 2026-11-30 | a local web dashboard for Claude Code fed by its hooks, with phone, Telegram and Slack alerts and answers, installed as a Claude Code plugin | its README says: spend split by shipped and abandoned work, runaway alerts in dollars per minute, and per-session budgets with an optional hard stop | **README worth a look**: for counting cost, spend split by work that shipped and work that was abandoned; Paperclip already enforces budgets; Claude Code only, and per session, not per task |
| Whq02/MercuryCLI | Apache License, Version 2.0 (LICENSE.md); TypeScript; 35 stars; pushed 2026-12-02 | its own terminal coding agent over 23 model providers, with parallel sessions, crewmates delegated into worktrees under file leases, and a local hybrid memory. | its README says: memory writes checked for contradictions: its memory doc (docs/MNEME.md) says a candidate fact that overlaps a stored one with a flipped polarity, a negation or a different number is refused, naming the stored record, and the model is told to ask the person which is true; a pinned rule the person asked for changes only after a yes or no card to that person | **README worth a look**: For the memory need, and the queue of decisions for a person: pinned rules loaded whole into every session are close to Orkas's project rules, and a note handed to the next run is already in Orkas and Paperclip, so those two do not add. What none of the four states is refusing a memory write that contradicts a stored rule or fact and turning the conflict into a question for the person. Its memory doc spells out the test, so reading the doc settles the idea; the harness itself is its own and adds nothing to the several-harnesses need. |
| wiva-hq/CodeRail | Apache-2.0; TypeScript; 74 stars; pushed 2026-11-05 | a self-hosted remote control in one Docker container, a bridge per computer running Claude Code and Codex over ACP, used by several people | its README says: Owner, Operator and Viewer roles scoped to a computer, a folder and an agent, with every change audited | **README worth a look**: for several people on one instance, roles scoped down to a computer, a folder and an agent for approving agents on other machines; Paperclip's roles are per company with permission grants per agent, and the Symphony's people are per board |
| y5ez3g/facadecode | MIT (LICENSE.txt); the IDE fork keeps VS Code's MIT notice, its README says; TypeScript; 639 stars; pushed 2026-12-03 | a VS Code extension (and a VS Code fork) that runs six native agent CLIs in terminal tabs and lets agents start, stop and message each other, read each other's screens and press keys, across windows and SSH machines. | its README says: a lead agent that supervises interactive CLI agents through their terminals: it is told when a child waits 20 seconds for permission, an answer or sign-in, and can answer it | **README worth a look**: For the several-harnesses need, and agents working with each other: it keeps each CLI interactive under its own sign-in and lets the agent that started a child read its screen and press keys for it, notified after the child waits 20 seconds for permission, an answer or sign-in. In the four a harness's permission prompt or question goes to a person: Paperclip turns it into a runtime request a board user answers; Orkas's Commander is woken when a delegated agent finishes or the user answers it; the Symphony has agent-to-agent messages. None states a parent agent answering a child's prompt itself. Its README also says agents run without approval prompts by default (yolo on), which is a caution for the owner's permissions need. |
| ericwang915/agent-hive | MIT (LICENSE); not confirmed; 32 stars; pushed 2026-12-01 | a macOS app that runs Claude Code, Codex, Gemini CLI, Antigravity, Cursor Agent or any CLI that takes a prompt as named 'bees', each in its own folder with its own chat, scheduled, started by events, chained into relays where one writes and another reviews, or grouped under a coordinator ('Queen') | its README says: named agents on several harnesses with schedules and event triggers, cost and tokens counted per round, and a daily budget that holds back automatic runs | **README worth a look**: its Show HN post calls it Grokbot-like agentic teams, which matches the owner's 'like a Grok Bot' wish for named agents, and its README counts cost per round. It is a Mac app from one maintainer, created 2026-11-17, so reading the README is the right step for now |
| Kewton/CommandMate | MIT; TypeScript; 44 stars; pushed 2026-12-02 | a local server and phone web app that runs several coding agent CLIs side by side (Claude Code, Codex, Gemini CLI, Copilot, OpenCode, Antigravity, Command Code, local models), each task in its own git worktree, at three levels: parallel sessions, delegation of one issue at a time judged by the project's own checks, and a PM agent that plans, assigns and checks work | its README says: named roles (PM, development lead, workers, reviewer, judge) fixed when a session starts and addressed with send --role; work counted as done when lint and tests pass, not when the agent says so; task contracts as YAML files; approval from the phone | **README worth a look**: its README describes roles, delegation by issue and completion gated by checks over many harnesses, which bears on agents by role and several harnesses. Paperclip and T3 Code cover much of it, and the README is specific enough to read before any code. The README marks its memory and look-back features as not built yet |
| amady/mergerie | AGPL-3.0; JavaScript; 0 stars; pushed 2026-11-29 | a single-user Node and SQLite web app, hosted on gitlab.com (github.com/debugall/mergerie has the same HEAD), for agent-assisted review of merge and pull requests and automated development sessions through claude or copilot; the person does the merging | its README says: review and session history shared by a team through a git repository instead of a shared server | **README worth a look**: its README describes a local cockpit that reviews merge and pull requests with an agent and runs development sessions through claude or copilot (Codex and Gemini said to be wired from their docs), with a team sharing its accumulated work through a git repository and no server, which bears on several people without one shared instance. Which of its two copies is primary is not confirmed |
| ashlrai/phantom | MIT (LICENSE); TypeScript (inferred from package.json and tsconfig.json); 8 stars; pushed 2026-12-03 | an open-source workbench (CLI, browser and a macOS desktop app) for running coding agents and a fleet of them, with jobs routed to providers by quota | its README says: one workbench over signed-in coding CLIs, cloud and API resources and local models, connecting several computers over a durable agent bus and routing jobs by capability, capacity and quota | **README worth a look**: running across machines and several harnesses bears on the owner's needs for cloud running and several harnesses. Its repository root holds many staging, result and patch files, so its state is hard to read from outside |
| cvelasquez/agent-workbench | MIT (LICENSE); TypeScript (inferred from its pnpm workspace and tsconfig); 14 stars; pushed 2026-12-02 | a local browser workbench that starts the Claude Code, Codex, OpenCode, Antigravity and Pi CLIs already installed, without touching credentials or making network calls of its own; its repository has an Android folder | its README says: chat and diff over five harnesses, the part T3 Code holds | **README worth a look**: it sits in T3 Code's place (chat and diff over several harnesses), so it is a comparison for that part |
| myco-ai/myco | MIT; Go; 199 stars; pushed 2026-12-03 | a desktop app with a hub server, written in Go, that connects Claude Code, Codex and other agents across a person's computers and phone, which can delegate to each other and to a teammate's agents | its README says: a project's goal, shared memory and documents reaching every agent working on it, across 19 supported agents and several computers, through one self-hosted hub, with a coordinator agent that splits the work and schedules that run the project | **README worth a look**: it bears on projects, memory, documents and running in the cloud. Its README addresses a setup sentence to the reader's own agent; that was not followed |
| takkub/agent-takkub | MIT; Python; 4 stars; pushed 2026-12-02 | a desktop app for Windows and macOS that runs a team of agent panes under one Lead, each on its own worktree, the roles on Claude Code, Codex, Antigravity, OpenCode or Cursor | its README says: a role catalogue with a provider and model per role, reports flagged when they cite no evidence, and a PM chat across projects, in a desktop app | **README worth a look**: a desktop cockpit in which one Lead agent picks roles and runs them in parallel panes, with a model for each role and a PM tab across projects, which bears on agents by role. The roles are chosen for each run; they are not named agents with permissions of their own |
| juliakrivchikova/AccordAgents-desktop-app | LICENSE: Apache-2.0; TypeScript; 7 stars; pushed 2026-12-03 | a desktop app for macOS and Windows runs CLI coding agents as a team in one project chat. Members are addressed by handle, can ask each other for help, and ask the person through approval cards. | Its README describes named members with their own role, model and permissions in a multi-harness chat, with decisions kept across sessions. This could inform named agents with permissions beside the chat features of T3 Code and Orkas. | **README worth a look**: named members with their own permissions and a decision history bear on the owner’s agent roles; other chat features overlap T3 Code and Orkas. |
| opcodehq/zuse | LICENSE: AGPL-3.0; Rust; 72 stars; pushed 2026-12-03 | native GPUI and browser WebAssembly clients share one Rust engine for coding agents, processes, workspaces and durable conversations. It has a native harness and an authenticated cloud API under construction. | Its README describes one Rust engine behind desktop and browser clients, with a cloud target. This could inform a single backend across those clients; hosted-cloud claims still point to implementation plans. | **README worth a look**: a shared Rust engine bears on the desktop and single-backend needs; the hosted-cloud rewrite remains under construction in its account. |
| opencoven/coven | MIT License; Rust; 79 stars; pushed 2026-12-01 | a Rust daemon and CLI that runs Codex, Claude Code and GitHub Copilot CLI as PTY sessions inside a project boundary, with event logs in SQLite, for other clients to present | its README says: a harness-neutral session runtime behind a versioned local IPC API (coven.daemon.v1) that several clients share | **watch**: It is aimed at running several harnesses from one Rust backend, but its README calls it an early MVP and keeps support to three harnesses until its adapter contracts are stable, and Paperclip and T3 Code already have one adapter layer for many harnesses. |
| kungfu-systems/kungfu | Apache-2.0; C++; 4,544 stars; pushed 2026-11-24 | keeps one durable unit of Work moving across Codex, Claude, OpenCode, Amp or a custom surface through recorded Attempts in a project-local .kungfu/ folder | its README says: work and its decisions survive a switch of agent, a disconnect or a crash, with review by a second agent | **watch**: it bears on the decision record and several harnesses, but its README calls it alpha and says onboarding still needs a real agent for independent review, so what works is not confirmed |
| intentic/intentic | MIT License; TypeScript; 103 stars; pushed 2026-12-02 | runs Claude Code, Codex, Cursor and Gemini in a Docker sandbox on a machine the user controls, each on its own worktree, reached from any browser | its README says: a board sorted by who needs the person with model, branch, diff size and cost on each card, plan approval before code, and agents started on events | **watch**: It is aimed at the board, the decision queue and cost per card, but sign-in goes through the maintainers' platform and the browser reaches the sandbox through their relay; the README says the platform code is in the repository, but whether it can be run without the hosted sign-in is not confirmed. |
| gclinian/smurg | MIT (LICENSE first lines).; Rust; 10 stars; pushed 2026-12-02 | a desktop app and CLI with which each person's Claude Code asks other people's agents questions and hands them tasks through an encrypted relay | its README says: an incoming request from another person's agent waiting in the receiver's inbox with allow once, always allow and deny | **watch**: for several people, one person's agent asking another person's agent under that person's control, which none of the four does across people; its own status file says nothing was tested between two real computers through the shared relay beyond logins, and it is Claude Code only |
| smagnuso/hydra-acp | MIT (LICENSE); TypeScript; 55 stars; pushed 2026-12-03 | an experimental ACP session daemon, multiplexer and TUI to which many clients (TUI, editor, browser, Slack) attach at once | its README says: one live session shared by several kinds of client, prompts serialized per session, the first answer to a permission request winning, and compacted history searchable by a recall tool | **watch**: for the thread interface, it serves one live ACP session to several kinds of client at once, where T3 Code serves its threads only to its own clients; its README calls it experimental |
| spacesheep-dev/sessionpipe | Apache-2.0 (LICENSE); TypeScript; 47 stars; pushed 2026-12-02 | a draft open protocol and CLI that installs hooks in eight harnesses and sends each session event, filtered to a privacy tier with secrets removed on the machine, to a receiver | its README says: a harness-neutral event feed from sessions no server started, with permission answers and queued prompts signed by a passkey | **watch**: for one backend that sees every harness's sessions, a draft protocol of hook events filtered and redacted on the machine, which none of the four has; its README marks it pre-release |
| OldKrab/OpenAIDE | AGPL-3.0; Rust; 4 stars; pushed 2026-12-03 | a desktop app and VS Code extension that run Agent Client Protocol agents and keep each run as a task, every shell on the same Rust server | its README says: one Rust server shared by the desktop, editor and web shells, with task history that survives a failed run | **watch**: its README describes ACP agent runs kept as tasks that can be inspected, stopped and resumed, behind one Rust app server shared by a desktop app, a VS Code extension and a web app. One backend for several shells matches a stated need, but today it runs single agents and orchestrates nothing |
| cloveric/tarobird | AGPL-3.0; not confirmed; 384 stars; pushed 2026-12-03 | a self-hosted environment for coding agents that works like a chat app, each agent a bot in a conversation, over Codex, Claude Code, Kimi Code, DeepSeek Harness, Antigravity and Pi; bots ask other bots for help by message, and a phone app picks up tasks from the computer | its README says: bots that send requests to each other, with a permission for each direction, and a chat and thread interface over several harnesses on desktop and phone | **watch**: it bears on the chat and thread interface and on several harnesses, which T3 Code already covers; only the bot-to-bot messaging is new. AGPL-3.0 |
| ashwarsadh/relaymote | MIT; JavaScript; 2 stars; pushed 2026-11-29 | a control room for people who run many Claude Desktop Code-tab sessions, mirroring every session to the phone and any browser, with a local conductor that routes requests to the right project, a board of everything waiting on the person, auto-resume and one sidebar across several Claude accounts | its README says: one board of what waits on the person, including questions buried in sessions, with goals shown as late, stuck or blocked and the reason | **watch**: its board of what waits on the person touches the decision queue, but it works only with Claude Desktop, and its README says it is unofficial |
| just-every/code | Apache-2.0 (root LICENSE at dd8a84a2); Rust; 4,058 stars; pushed 2026-10-29; default-head commit 2026-10-29 · [README](https://github.com/just-every/code/blob/dd8a84a21b04686e4b5c71fecba582d847d2b277/README.md) · [licence](https://github.com/just-every/code/blob/dd8a84a21b04686e4b5c71fecba582d847d2b277/LICENSE) | Its README describes a Codex-derived terminal coding runtime with multi-CLI plan, code and solve commands, Auto Drive and background reviews in separate worktrees. | Its README describes resumable sessions, browser integration, permission modes and project memory files. Upstream compatibility, self-healing and review quality remain unverified claims. | **README worth a look**: a Rust-oriented session and harness-coordination reference; shared access and replacement of the existing backend were not established from this README. |

### Skipped

| Repository | Licence, language, stars, activity dates | What its README says it does | Why it is skipped |
|---|---|---|---|
| paradevai/paradev | MIT; TypeScript; 17,070 stars; pushed 2026-12-02 | parallel coding agents of several makers, each task in its own worktree, branch and terminal, with diff, PR and merge in the app | the parts that would serve several people and cloud running are on its paid plans; the open part is one person's parallel worktrees with diff, line comments sent to the agent and merge, and its README shows nothing there that T3 Code lacks or does better |
| iofficeai/aionui | Apache-2.0; TypeScript; 34,627 stars; pushed 2026-11-05 | a desktop cowork app with its own agent and external agent CLIs side by side, reached from chat apps | several harnesses side by side for one person, with no board, roles or several people |
| coder/xum | AGPL-3.0; TypeScript; 2,083 stars; pushed 2026-12-02 | a desktop agent multiplexer with local, worktree or SSH workspaces and a cost and token view | it runs its own agent loop rather than Claude Code or Codex as harnesses, and its cost view is per person, not per task |
| get-bb/bb | MIT; TypeScript; 6,296 stars; pushed 2026-12-02 | agents in live threads that can be followed, steered or handed off from desktop, web, CLI or HTTP API | its threads serve the chat need for one person and add nothing to it; its README says its development server API is unauthenticated and allows command execution |
| generalaction/emdash | Apache-2.0; TypeScript; 6,335 stars; pushed 2026-12-02 | parallel coding agents in isolated git worktrees, locally or over SSH | running agents with a team, the need it could serve, is pointed to a hosted product; the open part is one person's worktrees with diffs |
| happier-dev/happier | MIT; TypeScript; 2,357 stars; pushed 2026-12-02 | an end-to-end encrypted app for phone, desktop and browser over Claude Code, Codex, OpenCode, Pi and ACP agents on a person's machines | its additions serve one person's sessions across devices; its README shows no board, roles or several people on one instance |
| siteboon/claudecodeui | AGPL-3.0; TypeScript; 14,879 stars; pushed 2026-12-01 | a web and mobile UI over local Claude Code, Cursor CLI and Codex sessions | the team and always-on parts, which would serve several people and cloud running, are its hosted service |
| smtg-ai/claude-squad | AGPL-3.0; Go; 8,913 stars; pushed 2026-11-13 | a terminal app managing several agent instances in tmux sessions with their own git workspaces | parallel tmux sessions with per-task worktrees, with no board, roles, several people or cost |
| winfunc/opcode | AGPL-3.0; TypeScript; 22,484 stars; pushed 2026-11-06 | a Tauri desktop app for Claude Code sessions with custom agents, background runs and a usage dashboard | Claude Code only, so nothing for several harnesses; its custom agents and cost view are per person |
| different-ai/openwork | MIT outside /ee; /ee under the OpenWork Enterprise Edition licence; TypeScript; 24,654 stars; pushed 2026-12-02 | a desktop app on OpenCode where agents work on a person's files, with skills and connections shared across teammates | it runs on OpenCode alone, sharing skills across people goes through its hosted endpoint or the Den control plane, and /ee is not open source |
| eigent-ai/eigent | Apache-2.0; TypeScript; 15,952 stars; pushed 2026-12-01 | a desktop cowork app with its own multi-agent workforce built on CAMEL-AI for office tasks | it drives no coding harness, so it serves none of the coding needs |
| hkuds/deepcode | MIT; Python; 16,889 stars; pushed 2026-12-01 | TUI, desktop and web clients over one local service running its own coding agent | its own agent rather than a manager of Claude Code or Codex, with one person's clients |
| johannesjo/parallel-code | MIT; TypeScript; 1,114 stars; pushed 2026-12-02 | agents of several makers in their own worktrees, showing what each changed and checked before a person chooses what ships | diff comments sent back to the agent are read in code in stablyai/orca and multi-model comparison is in openchamber/openchamber; it has no server, so nothing for several people or cloud running |
| imbue-ai/sculptor | MIT; Python; 288 stars; pushed 2026-12-02 | a desktop app running coding agents in isolated workspace copies with review and merge, integrating Claude Code and Pi | one person's workspaces with two integrated harnesses; its README calls it an experimental research preview |
| benord-labs/frink | MIT; TypeScript; 61 stars; pushed 2026-11-26 | a desktop app running parallel agents and flows of agent, command, script and approval steps started by schedules, webhooks or tracker events | its flows and queue run on one person's computer while the app is open, with nothing for shared pipelines or several people |
| gaurav-gosain/tuios | MIT; Go; 6,875 stars; pushed 2026-12-02 | a Go terminal multiplexer whose daemon keeps sessions alive and lets agents in panes report state and message each other | the terminal-host idea is better seen in herdrdev/herdr and manaflow-ai/cmux; it adds no board, roles or several people |
| kagan-sh/kagan | Apache-2.0; Rust; 5 stars; pushed 2026-12-02 | a desktop app over Claude Code, Codex and others in terminals, each thread in a worktree | its README shows one person's threads in worktrees and names no board, roles, several people or harness list |
| warpdotdev/warp | AGPL-3.0 (UI framework crates MIT); Rust; 66,195 stars; pushed 2026-12-02 | a terminal-born development environment with its own agent or a CLI agent of the person's choice | the part that would serve shared pipelines, Warp Factories, is early access and not in the repository |
| zed-industries/zed | GPL-3.0-or-later, with Apache-2.0 components where marked; Rust; 96,189 stars; pushed 2026-12-02 | a multiplayer code editor that hosts external agents through the Agent Client Protocol | its multiplayer is shared editing of code, not several people on one board or session, and it describes no orchestration |
| stagewise-io/stagewise | AGPL-3.0; TypeScript; 6,833 stars; pushed 2026-11-28 | a browser-centred IDE with its own coding agent that reads the tab's console and debugger | it runs its own agent on model APIs, not Claude Code or Codex as harnesses |
| 0-ai-ug/cate | MIT License; TypeScript; 2,264 stars; pushed 2026-12-02 | an infinite-canvas IDE with terminals, agent panels, editors and browsers for parallel coding agents, whose workspace other devices and invited people join live | Its README names several people and cost, but for several people on one instance every paired device has full workspace access with no roles or permissions, and its cost view is by agent and model rather than per task, both of which Paperclip already goes further on. |
| agent-of-empires/agent-of-empires | MIT License; Rust; 5,287 stars; pushed 2026-12-02 | a tmux-based orchestrator that runs agents in persistent sessions, optionally on their own branch and in a container, steered from a TUI, a web dashboard or an HTTP API | It now calls itself the building blocks for a software factory, but its README names no task board, roles, decision record or cost, only parallel tmux sessions with a dashboard and diff review. |
| andyrewlee/amux | MIT License; Go; 169 stars; pushed 2026-11-27 | a TUI for running several coding agents in parallel in tmux, with workspaces backed by git worktrees, a diff view, commit and merge | It has no board, roles, decision queue or cost, and its diff view and worktree workspaces are less than T3 Code's diffs and Paperclip's workspaces already give. |
| arul28/daex | GNU Affero General Public License, Version 3, 19 November 2007; TypeScript; 147 stars; pushed 2026-12-02 | one app (formerly ADE) for Claude Code, Codex, Cursor, Factory Droid and OpenCode, with a background service on each machine and chats synced across desktop, web, iPhone and terminal | For running on cloud infrastructure its cloud lanes are a hosted service of the maintainers, not something to run on one's own cloud, and it names no board, roles, several people or cost per task. |
| asheshgoplani/agent-deck | MIT License; Go; 1,346 stars; pushed 2026-12-01 | a Go and tmux TUI that runs many coding-agent CLIs in one terminal and shows which are working, waiting or done | For several harnesses and the thread interface it is one person's terminal switcher over tmux; T3 Code already gives a thread view over several harnesses and Paperclip already counts cost per run, and the README names no board, roles or several people. |
| bennykok/omg.dev | MIT License; TypeScript; 562 stars; pushed 2026-12-02 | a self-hosted web harness for Claude Code, Codex and about a dozen other agents, used from a phone, with schedules, an inbox, bots and a shared desktop with a browser | For the chat interface and several harnesses it repeats what T3 Code (threads over several harnesses, mobile) and Orkas (scheduled automations) do, for one person on a server with no built-in authentication, and names no board, roles or cost. |
| elirantutia/vibeyard | MIT License; TypeScript; 1,397 stars; pushed 2026-11-26 | an Electron app for Claude Code, Codex CLI and Gemini CLI sessions with a kanban board whose cards start sessions, cost per session and P2P sharing of live terminals | For several people on one instance it adds nothing: its README example of several Claude profiles is one person's work and personal licences, and a private harness home with only the credentials bound to the run is already Paperclip's, with Orkas rotating several credentials. Its P2P sharing of one live terminal with a PIN lets a teammate watch or type, which is not several people on one instance. Its board and cost per session add nothing over the Symphony's board and Paperclip's cost per run. |
| epilande/ccmux | MIT License; TypeScript; 250 stars; pushed 2026-12-02 | a tmux daemon and TUI that tracks agent sessions as idle, working or waiting and lets a person answer them from a preview or a notification | For a decision queue it detects terminals waiting on a person, which the Symphony's BLOCKED watch of overseen terminals already does and manaflow-ai/cmux already shows in code, and it names no board, roles or several people. |
| greenfield-inc/pane | GNU Affero General Public License, Version 3; TypeScript; 706 stars; pushed 2026-12-02 | a desktop app and phone web app that runs any terminal agent in worktrees, with an orchestrator terminal, an approvals queue fed by a notify tool, to-dos, loops and handoff of a session to another machine | For the decision queue and other machines, its approvals queue is what the Symphony's asks and decision queue do, and moving or importing a session is what T3 Code's 'continue a thread on another machine' and native session import do; it adds no new need. |
| hardbeat920/monocode | MIT License; Rust; 4,270 stars; pushed 2026-11-12 | a Tauri desktop app (with a Rust and GPUI preview) over the installed subscriptions of about eleven agent CLIs, with experimental 'Monos' that work across projects | For named agents across projects, Orkas already has named agents with memory and scheduled automations, and T3 Code already gives a desktop thread view over several harnesses; it names no board, several people or cost. |
| hitianqi/troupe | MIT; TypeScript; 145 stars; pushed 2026-11-13 | Its README says it puts Claude Code and Codex sessions on one team in tmux: an orchestrator proposes roles and a plan that the person approves, each role works in its own worktree, a reviewer checks each branch, and the person approves the pull request. | for agents by role across Claude Code and Codex, an approved plan, a worktree per role and review of each branch are what the Symphony's board does; its README adds only the rule that overlapping planned file changes need an explicit order |
| iishyfishyy/operator-oss | Apache License, Version 2.0; TypeScript; 211 stars; pushed 2026-11-26 | a self-hostable web control room where each task gets a persistent Claude Code or Codex session in a worktree, with task dependencies that start work when unblocked | For the board and pipelines, task dependencies with automatic start are what the Symphony's --depends and Orkas's auto-advance already do, and its prompt inspector is close to Orkas's CLI run archive; it names no several people or decisions. |
| j3n5en/ensocode | The saved root LICENSE, lines 3–4, is headed GNU Affero General Public License, Version 3.; TypeScript; 165 stars; pushed 2026-12-02 | a local-first Electron workbench on the pi harness with subagents, long-lived coworkers, git checkpoints, an encrypted phone companion and a headless server | For several harnesses it runs one harness (pi), and its checkpoints, rewind and phone companion are what T3 Code's turn checkpoints, rewind and mobile app already do; it names no board, several people or decisions. |
| kbwo/ccmanager | MIT License; TypeScript; 1,281 stars; pushed 2026-10-27 | a terminal session manager for Claude Code, Codex, Gemini CLI, Cursor Agent, Copilot CLI, OpenCode, Kimi, Grok Build and others across worktrees and projects | Its harness list is detected by reading each terminal's state, not driven through structured adapters as T3 Code and Paperclip do, and its other parts (worktree creation, session restore, AI auto-approval of prompts) serve one person at one terminal, not a board, roles or several people. |
| leularia/volt | MIT License; TypeScript; 37 stars; pushed 2026-11-28 | an editor built on the VS Code core that drives Claude Code, Codex, Grok and other agents over the Agent Client Protocol, or a local model through Ollama | For the thread and diff need its hunk-by-hunk keep or undo is already read in code in 777genius/agent-teams-ai and its Git checkpoint per turn matches T3 Code's checkpoints; the rest is an IDE for one person, which no named need asks for. |
| mertkayacs/reevesagents | Apache License, Version 2.0, January 2004; TypeScript; 112 stars; pushed 2026-12-02 | a CLI, terminal UI and local web UI that run 26 coding CLIs side by side in tmux windows, one of which can drive the rest over MCP | Its harness support is pasting text and keys into tmux windows, weaker than the structured adapters of T3 Code and Paperclip, and its developer-and-reviewer flow is also a review loop with nothing the Symphony's review lacks: no stamps, no recorded evidence, no several people. |
| mmnavarr/overseer | MIT License; Luau; 120 stars; pushed 2026-12-02 | a plugin for the Tern terminal app on macOS that shows one row per branch in flight with its worktree, agent state, pull request and Linear ticket | It is also a board of work items, with nothing the Symphony's board lacks for several people: no review, no decisions, no roles, and its sub-task coordination (a parent agent woken when a child's agent asks, fails or opens a PR) needs the omp agent and the Tern host app. |
| monorepo-labs/dray | Apache-2.0; Rust; 166 stars; pushed 2026-12-02 | Its README says it is a Tauri desktop app (Rust backend) that wraps Claude Code, Codex, pi, fx and Grok in a native chat, each session with its own worktree, diff view, PR and issue panels and an embedded browser, with an iPhone client of a Linux Dray server. | for chat, diff and a desktop app, its README lists the pieces T3 Code has and shows nothing to say it does them better; it names no board, roles, cost or several people |
| morapelker/hive | MIT License; TypeScript; 479 stars; pushed 2026-12-02 | a desktop app that runs OpenCode, Claude Code and Codex sessions in git worktrees with a file explorer, inline diffs and git actions | Its thread and diff view is what T3 Code already gives, and its one distinct idea, linking two worktrees to share context, serves one person comparing branches, not a board, decisions or several people; its roadmap lists team features as not yet built. |
| ness-dev/ness | MIT License; TypeScript; 105 stars; pushed 2026-12-02 | an Electron app for running many Claude Code or Codex sessions in worktrees, with diffs, PR and CI status, and a headless server for a remote dev box | Its README now names Codex beside Claude Code, but its remote headless server with one chip per backend is what T3 Code and Paperclip already do over SSH, and the rest serves one person's worktrees, not a board or several people. |
| neuralnomadsai/codenomad | MIT License; TypeScript; 2,683 stars; pushed 2026-12-02 | a desktop and browser workspace for OpenCode V2 with projects, nested sessions, worktrees, remote access and plugin activation | It drives OpenCode alone, so it adds nothing to the need for several harnesses, and its session and worktree views are what T3 Code already gives. |
| openwong2kim/wmux | MIT License (LICENSE; the bot character artwork under ASSETS-LICENSE.md); TypeScript; 472 stars; pushed 2026-12-02 | an Electron app with a session daemon that runs Claude Code, Codex, Gemini and other CLIs side by side in panes on Windows and macOS, with an iPhone app for answering them | Its hunk selection across tasks is already read in code in 777genius/agent-teams-ai, its Fleet list of what needs the person matches Paperclip's Inbox and T3 Code's Needs you queue, its pause at a usage limit matches T3 Code's, and its named bots start Claude Code workers only, so they add nothing to Orkas's named agents. |
| ordewell/ordewell | Apache License, Version 2.0, January 2004; TypeScript; 217 stars; pushed 2026-12-02 | a desktop app, terminal app and VS Code extension that turn one goal into an editable plan of dependent tasks, each run by its own chosen agent in its own worktree, for the person to review and merge | A plan of dependent tasks with an agent picked per task is already read in code in intent-hq/intent and madeinorbit/podium, and its rule that a task passes only on evidence adds nothing to the stamps the Symphony's board already requires before a land. |
| penso/arbor | MIT License; Rust; 850 stars; pushed 2026-10-27 | a native Rust and GPUI desktop app over repositories, issue-driven worktrees, terminals, managed processes, diffs and ACP agent chat, backed by one daemon that also serves a web UI, a CLI and an MCP server | Its one daemon behind desktop, web, CLI and MCP is the shape the Symphony's single server already has, its remote outposts over SSH match Paperclip's SSH environments, and it still names no board, roles, decisions, several people or cost per task. |
| powerfooi/roamgate | MIT License; TypeScript; 328 stars; pushed 2026-12-02 | a browser and PWA client for a running Herdr server: sessions, terminals, files and diffs with line comments, on desktop and phone | For the chat and diff view it adds line comments on a diff from a phone, which T3 Code's diff review with comments already does, and it cannot run without another tool's server. |
| pungme/superagent-desktop | MIT License; TypeScript; 40 stars; pushed 2026-12-02 | a Mac app for Claude Code, Codex and Antigravity where a Conductor chat starts, briefs and tracks agents, each on its own branch, beside a browser and an iOS Simulator the agent drives | For the decision queue inside a chat in a desktop app, each part its README names is already a feature of the four: Orkas's Commander chat runs named agents with a run board inside the conversation that holds a waiting_input state and shows a CLI agent's questions in a dock; T3 Code lists open questions with choices under Needs you; Paperclip holds typed approvals and stages before a land. It is one person on one Apple Silicon Mac, and its README names no several people and counts tokens per conversation, not cost per task. The reader's upgrade rested on these parts sitting in one surface, which Orkas's Commander chat already is. |
| purplefish-ai/factory-factory | MIT License; TypeScript; 55 stars; pushed 2026-12-02 | a local browser workspace manager that runs Claude Code and Codex over ACP, each workspace a worktree and branch started from a GitHub or Linear issue, with chat, diffs, terminals and PR status | For the board it adds an issue-to-PR flow for one person; its one distinct step, a follow-up agent on a red check or a review comment, is close to Paperclip's review bot steering new comments into a run and the Symphony's red check said on the task's thread, and it names no several people or cost per task. |
| raine/workmux | MIT License; Rust; 3,109 stars; pushed 2026-12-01 | a command-line tool that pairs git worktrees with tmux (or kitty, WezTerm, Zellij) windows, with a TUI dashboard, sandboxes and remote agents over SSH | It is a terminal workflow for one person with no chat interface, no board, no decisions and no cost, so it adds nothing to the desktop app or the diff view the owner wants. |
| receptron/mulmoterminal | MIT License; TypeScript; 284 stars; pushed 2026-12-02 | a browser terminal grid for parallel sessions of seven agent CLIs, with worktrees, diffs, PR phase per branch, phone push and a canvas that draws documents and forms an agent sends over MCP | For cost per task it counts per session and per day only, and reading usage from each harness's own output is already done by Paperclip's adapters, which fold it into a cost row per run and task. |
| rustykuntz/clideck | MIT License; JavaScript; 162 stars; pushed 2026-11-25 | a local browser workspace that runs Claude Code, Codex, Gemini CLI, OpenCode, Pi and shells, grouped into projects, with resumable sessions, previews of what agents produce and monitors that wake a session | For the chat interface it adds a list of terminal sessions in the manner of a messaging app for one person; its monitors are a form of the scheduled routines Paperclip already runs, and it names no board, decisions, several people or cost per task. |
| simion/termic | GNU AFFERO GENERAL PUBLIC LICENSE Version 3, 19 November 2007; TypeScript; 342 stars; pushed 2026-12-02 | a desktop app (macOS, Linux, Windows experimental) that runs eleven agent CLIs in worktrees, with broadcast, races, a board derived from terminal state, diff comments, PR checks, plan usage windows, SSH servers and a phone remote | For the desktop app and diff view each part it names has a counterpart among the four or in a sheet: diff comments in T3 Code, quota windows, multi-repo tasks and SSH hosts in Paperclip, races in razzant/claudexor; it stays one person's sessions with no decisions, several people or cost per task. |
| snomiao/agent-yes | MIT License; TypeScript; 33 stars; pushed 2026-12-01 | a wrapper that runs agent CLIs unattended by answering their confirmation prompts, with restarts, a web console, a fleet file of named roles, a shared todo list and cron reminders | For the decision queue it goes the other way, answering the harness's own questions automatically, and its README warns it can run commands without the user's confirmation. |
| thinkany-ai/termany | GNU Affero General Public License, version 3 (with a separate commercial licence offered by its company); TypeScript; 527 stars; pushed 2026-11-27 | a terminal app for many agent sessions with status tags, diffs, per-pane SSH, named Bots over ACP with skills and group chats led by one member, and a usage view from transcripts | For named agents its Bots and lead-led group chats are what Orkas's named agents and Commander-led group chat already do, and its cost view is by model and project, not by task. |
| tlbx-ai/tlbx | GNU AFFERO GENERAL PUBLIC LICENSE Version 3, 19 November 2007; C#; 120 stars; pushed 2026-12-02 | a self-hosted web terminal and agent environment with terminal sessions and an ACP conversation view with approval buttons, reachable from other devices through an encrypted WebRTC link | For the chat interface its ACP conversation view with question and approval buttons is what T3 Code and Orkas already show, and it names no board, roles, several people or cost. |
| umputun/agterm | MIT License; Swift; 788 stars; pushed 2026-12-02 | a native macOS terminal on the Ghostty engine with named workspaces, agent status hooks and a socket control API an agent can script, including ask and pick dialogs | For the desktop app it is a terminal host, and its scripted sessions and status rows are the need manaflow-ai/cmux was read in code for; it names no board, decisions kept, several people or cost. |
| vicoa-ai/vicoa | GNU AFFERO GENERAL PUBLIC LICENSE Version 3, 19 November 2007; Python; 557 stars; pushed 2026-11-30 | a self-hostable stack (FastAPI and PostgreSQL backend, Next.js web, Electron desktop, Flutter mobile) where a daemon on each machine runs Claude Code, Codex and 40 other agents, with a task board and automations | For one backend with a desktop app and machines in the cloud, its README's shape is already in the four: Paperclip runs one PostgreSQL server whose runners dial in from the server, an SSH host or a sandbox with a phone web app; T3 Code's desktop keeps saved remote environments, its hosted app adds computers by `t3 connect` and it has a mobile diff review. Its board is one line in the README (plan work, start a session from a task, automations pick tasks up) with no dependencies, review or decisions named, below Paperclip's board. Several people sharing work and cost per task are not named. |
| wainmann/agent-manager | Apache License, Version 2.0; Go; 719 stars; pushed 2026-12-02 | a Go terminal app that runs fourteen coding CLIs in persistent tmux sessions with live status, worktrees, forks and a diff review pane | For the diff view and several harnesses it repeats T3 Code's line comments to the agent and adds a terminal list of sessions for one person, with no board, no record of decisions and, by its README, no cost tracking yet. |
| wavyrai/tmux-ide | MIT License; TypeScript; 576 stars; pushed 2026-12-02 | a terminal app and per-machine daemon over tmux that lists every agent pane on local and SSH machines with working, blocked, done or idle status, notifications and restore after a crash | For the chat and thread interface and several harnesses it offers terminal panes with status for one person, with no board, no diff view, no cost and no decisions, all of which the four already cover or exceed. |
| yicheng47/runner | MIT License (its README says versions released from 2026-08-22 through 2026-09-22 were GPL-3.0-only); Rust; 593 stars; pushed 2026-12-02 | a native desktop app (macOS, Windows, Linux beta) that runs Claude Code, Codex, Antigravity CLI and pi as saved roles in reusable crews, each in its own terminal, with a shared mission feed | For agents by role and shared pipelines, roles composed into crews and exported as files are what Paperclip's team templates catalogue and company packages already do, and several harnesses on one task is read in code in razzant/claudexor; it serves one person per machine. |
| yuuichieguchi/calyx | MIT License; Swift; 367 stars; pushed 2026-11-30 | a native macOS terminal for seven agent CLIs with an approval inbox, a 'Mission Map' of panes, per-line diff comments sent to an agent, worktree tasks and agent-to-agent messages over a built-in MCP server | For the desktop app and diff view it is a terminal for one person on macOS 26 whose additions are already in T3 Code, Orkas or Paperclip, or read in code in manaflow-ai/cmux. |
| zeronsh/zeron | MIT License; Rust; 3,842 stars; pushed 2026-12-02 | a Rust desktop app and a headless Linux engine that control about eleven coding CLIs locally, with optional sync between devices signed in to one account | For the desktop app and cloud running, its README describes one account's sessions synced across that person's devices, with no board, no several people, no cost and no decisions; it is too short to show more. |
| efim0v/brow | GNU General Public License, Version 3 (its README says 0.2.0 and earlier were MIT); Swift; 14 stars; pushed 2026-11-29 | a macOS notch app that shows the 5-hour and weekly limits of several Claude Code accounts and runs parallel sessions in workspaces of worktrees across several repositories | For several harnesses it serves Claude Code alone, and for cost per task it shows account limits, not cost per task; multi-repository workspaces are in T3 Code and Paperclip. |
| zachealy1/orchestrator | MIT License; TypeScript; 12 stars; pushed 2026-12-02 | a Tauri macOS app for Codex alone with conversations, a kanban board, subagent inspection, local review and draft pull or merge requests on GitHub and GitLab; an experimental beta | For the board and several harnesses it runs only Codex, and its board, local review and forge publishing are already in the Symphony's board and T3 Code's pull request review; its README also says installation activity goes to PostHog by default. |
| alekla0126/alchemist-coder | GNU Affero General Public License, Version 3 for the Community edition in this repository; the Pro edition is proprietary; TypeScript; 12 stars; pushed 2026-12-02 | an Electron app that runs Claude Code, Codex, Gemini CLI and Grok Build over ACP with a live subagent tree, a coordinator over an organization of named agents, an 'Arena' where one to four agents solve one plan in worktrees, and full-text search of the four CLIs' histories | For several harnesses the open AGPL edition does not use the person's Claude or Codex accounts, by its own table; its other ideas (best-of-N in worktrees, cross-harness history search, an org chart, lessons after mistakes) are read in code in razzant/claudexor, ctxrs/ctx, Paperclip and Orkas. |
| ademisler/codexpigeon | MIT; TypeScript; 1 stars; pushed 2026-10-10 | a desktop app and CLI that give each Codex worktree a repository-local mailbox the agent reads at checkpoints | Codex only, so nothing for several harnesses; messages to a working agent are already delivered by the Symphony through its outbox |
| aemresrbyk/pilothouse | MIT; TypeScript; 10 stars; pushed 2026-11-29 | an Electron app with a terminal tab per project for five harnesses, worktree tabs and answering from a phone | for the decision queue and several harnesses, a cross-harness inbox of terminal prompts is read in code in manaflow-ai/cmux and Ark0N/Codeman, and a hand-off at a quota threshold is described in sno-ai/sno-station's skills; it serves one person |
| aha-duoduoduo/OrZen | MIT (LICENSE); TypeScript; 15 stars; pushed 2026-12-02 | a host program per machine that stores conversations of Claude Code, Codex, Pi and other ACP agents, with Mac, iPhone and iPad clients | for settings across machines it is the same idea as marcinwadon/hennery, which its README carries further with project scopes; the clients are one person's remote control, which T3 Code has |
| AliHamzaAzam/repomon | Apache License, Version 2.0; Rust; 24 stars; pushed 2026-11-29 | rust daemon with a Tauri desktop app and a TUI over Claude Code and Codex lanes across many repositories. Its sessions survive app restarts, and it keeps a local cost ledger. | On decisions waiting for a person, its README gives one line on policy-based handling of permission dialogs, with stall nudges and an audit trail. Paperclip already turns a harness's own permission prompt into a request on the task that a person answers while the run waits, keeps ordered allow, block and require-approval rules over tool calls and wakes stalled work. Its cost ledger per agent, model, repo and session is what the Symphony records per task and role. |
| AltanS/collie | MIT License; TypeScript; 1,735 stars; pushed 2026-12-03 | phone web app (PWA, served over Tailscale) that shows terminal agents running in Herdr, tmux, zellij and other multiplexers and lets the person answer them. | On decisions waiting for a person and phone access, it reads terminal panes and turns prompts into buttons. Its "Asks" (an agent leaves a question that is answered later) is what the Symphony's per-person queues and T3 Code's questions answered later already do, and T3 Code has a native mobile app. It is single-user by its README. |
| antasphere/clave | MIT License; TypeScript; 53 stars; pushed 2026-12-01 | electron macOS app (Windows early) that runs Claude Code, Antigravity, Codex and Pi sessions in PTYs in split or grid layouts, with a git panel, SSH remote sessions and an optional self-hosted server. | As a desktop app for several harnesses it shows terminals in splits, with a git diff panel and SSH hosts. T3 Code already has threads with diffs, remote environments and more harnesses. The usage analytics the list mentioned are not confirmed in its README. |
| asafofer/perch | MIT License; Swift; 43 stars; pushed 2026-11-16 | macOS notch app that reads Claude Code, Codex, OpenCode, pi and Cursor session files and hooks, and shows which sessions finished or wait. It answers permission prompts and questions with one key. | On decisions waiting for a person, it queues harness permission prompts and questions on one Mac, with snooze, but keeps no record and ties nothing to a task. The Symphony's decision queue is a kept record, and T3 Code and Orkas already raise finished or waiting work. |
| autonomous-ai/openharness | MIT License; TypeScript; 1,563 stars; pushed 2026-12-03 | flutter desktop app, CLI, daemon and relay. It runs Claude Code, Codex, Hermes and others in tmux on several linked machines over an end-to-end encrypted relay. | For named agents with their own instructions across projects, its harness.json folder (engine, instructions, skills, template, checks, viewer) installed from a store is what Orkas already does with its agent.json (name, instructions, tool groups, skills, runtime) installed from its marketplace with its skills, and what Paperclip's company package carries for agents with role, skills and instructions. What harness.json adds is a project template and a live viewer for crafts such as CAD and music, which the owner did not ask for. Its links between machines over an encrypted relay are what T3 Connect does. |
| ayuayue/PiDeck | MIT; TypeScript; 1,267 stars; pushed 2026-12-03 | an Electron workbench for many Pi and DeepSeek Harness sessions, importing Codex and Claude sessions for browsing and resuming | two harnesses outside the owner's main ones, and importing native sessions is what T3 Code already does |
| BrokkAi/mjolnir | GPL-3.0 (LICENSE); Rust; 125 stars; pushed 2026-12-03 | a terminal dashboard and background service for eight harnesses whose sessions run on the laptop, in a container, over SSH or on EC2 | for several harnesses and remote machines, moving a session is close to T3 Code's provider hand-off and Paperclip's archived harness home that lets a run continue elsewhere; it is one person's terminal dashboard, and by default it sends recent conversation text to a hosted classifier |
| buhuipao/agent-console | MIT OR Apache-2.0 (README and Cargo.toml; LICENSE-MIT and LICENSE-APACHE files, no plain LICENSE file); Rust; 42 stars; pushed 2026-11-30 | rust TUI, with a web view, that finds recent Codex, Claude Code and pi sessions, shows their state and resumes the native agent UI beside shell panes. | For several harnesses it lists sessions found in their transcripts and reopens them in their own CLI. T3 Code already imports history and raises waiting threads, and there is no board, record or cost in it. |
| butterlatte-zhang/vigil | GNU General Public License, Version 3, 29 June 2007 (README: GPL-3.0-or-later); Swift; 26 stars; pushed 2026-11-23 | native macOS app (Swift) where a root manager agent spawns workers and sub-managers through MCP tools, and each node runs Claude Code, Codex or OpenCode in its own native TUI. | For agents used by role, its manager-and-worker tree is what T3 Code's delegated tasks already do: an agent starts child threads with their own harness, model, modes and worktree, the result comes back to the parent, a child's question goes to the parent and a child cannot get broader modes than its sender. Its per-role model in a machine file with a project override is the Symphony's model for each role in symphony.toml and symphony.local.toml, and per-agent tool groups are Orkas's. Its licence is GPL-3.0-or-later. |
| carlos-algms/agentic.nvim | MIT License; Lua; 671 stars; pushed 2026-11-08 | neovim chat plugin for any Agent Client Protocol agent, with diff preview, tool approval and session restore. | For several harnesses it is a Neovim client for ACP agents. Paperclip and Orkas already drive harnesses through ACP and T3 Code has the chat and diff view; the owner asked for no editor plugin. |
| cfal/garcon | GNU General Public License, version 3 (LICENSE: "under the terms of the GNU General Public License as published by the Free Software Foundation, version 3 of the License"); TypeScript; 109 stars; pushed 2026-12-03 | self-hosted browser workspace (Rust server, SvelteKit client) that runs eight coding CLIs, with delegated child chats, tickets, diff staging, cost by day, agent and model, and remote executors. | For the chat, diff and several-harness needs it repeats T3 Code (thread control over MCP, forks, portable handoffs, per-turn diffs), and for cost per task it counts less than Paperclip, which sums cost over an issue tree. |
| chenzhen7/akari | MIT; TypeScript; 185 stars; pushed 2026-11-11 | a Windows Electron and web app that runs several agents in parallel, each in its own worktree, with a diff view, merges, canvas and kanban views | parallel sessions in worktrees with diffs and merges for one person are what T3 Code gives; its kanban is a view, with no dependencies, decisions or cost |
| chryzxc/herm | MIT License; Swift; 62 stars; pushed 2026-12-02 | native macOS notch companion and chat front end for Hermes Agent alone. | It drives only Hermes Agent, so it adds nothing to the several-harness need, and its chat and diff cards are weaker than T3 Code's thread and per-turn diff views. |
| comcreate/touryou | MIT; TypeScript; 1 stars; pushed 2026-12-02 | a Claude Code plugin, daemon and MCP server that binds sessions in a tree of one integrating session and workers | Claude Code only, so nothing for several harnesses; an integrating agent over workers with a list for the person is Orkas's Commander and the Symphony's orchestrator with its decision queue |
| crazzybot/folio | MIT (LICENSE); TypeScript; 9 stars; pushed 2026-12-03 | a desktop reader for folders of Markdown (specs, ADRs, notes) with highlights and notes sent back to a coding agent | for navigating documents, the Symphony's document review in a browser and Paperclip's anchored comments already send notes to agents; it differs only in being a desktop app |
| culiops/culibox | Apache-2.0; Go; 4 stars; pushed 2026-12-02 | a self-hosted panel that starts Claude Code sessions in containers for operations and cloud work, with cost and stuck-session flags | Claude Code only, so nothing for several harnesses; time-limited cloud credentials serve operations work, a need the owner did not name, and its cost is per session, not per task |
| DeepMyst/Mysti | Apache License 2.0; TypeScript; 1,163 stars; pushed 2026-12-01 | vS Code extension where Claude Code, Codex and other providers are addressed by @mention, answer independently, hand work to each other and debate in a Brainstorm mode. | For the several-harness and agents-by-role needs, Orkas already routes @mentions to named agents in a group chat and T3 Code hands context between providers, and Mysti lives inside VS Code, not in a desktop app or a server. |
| defremont/Shipyard | Apache License 2.0; TypeScript; 29 stars; pushed 2026-12-02 | electron command centre with milestone kanban boards, Git, terminals, files, a 29-tool MCP server, and task runs with any coding CLI in a worktree. | For the task-board need it is also a board with nothing the Symphony's board lacks: no task dependencies, no review or approval stages, no recorded evidence; data lives in local JSON files. |
| dokyit/Trek | Apache License 2.0; Rust; 29 stars; pushed 2026-12-01 | native Rust and GPUI desktop app running thirteen coding CLIs and ACP agents from one inbox, with per-turn changes, worktrees, PR cards and an iPhone companion for approvals. | For the chat, diff, desktop and several-harness needs it repeats T3 Code (threads, per-turn diffs, PR lifecycle, mobile clients) and Orkas (CLI approvals, group chat). |
| ebibibi/ebi-agent-chat-relay | MIT (LICENSE file).; Python; 68 stars; pushed 2026-12-02 | one process that runs Claude Code, Codex, local models, pi and AG-UI agents, reached from a web console, Discord or Microsoft Teams | for several people, the Symphony and Paperclip already sign people in, and roles among people are not shown; a manager delegating to cheaper child agents is Orkas's Commander, and Teams is no surface the owner named |
| egoist/waku | GNU General Public License v3.0 only (LICENSE: "GNU GENERAL PUBLIC LICENSE Version 3, 29 June 2007"); Rust; 1,625 stars; pushed 2026-10-02 | native Rust and GPUI desktop app, a client of a separate daemon, for nine local coding CLIs with sessions, transcripts, diffs and Git checkpoints kept on the machine. | For the desktop, harness and chat needs it repeats T3 Code (a server with desktop and web clients, several providers, per-turn diffs) and adds no board, decision record, cost per task or several-person use. |
| essendyx/herdr-pocket | MIT; TypeScript; 1 stars; pushed 2026-12-02 | a Bun server and phone web app for the Herdr multiplexer that lists agents by status and starts Claude Code, Codex or opencode agents | for answering agents in the Herdr panes the Symphony launches, devswha/ovis covers the same ground as chats over every harness; this answers Claude Code prompts only and counts cost per session, not per task |
| firstintent/ccteam | MIT; Rust; 647 stars; pushed 2026-11-29 | a single-binary daemon with a web console and Telegram, Slack and Feishu bridges that runs eight coding CLIs on one person's subscriptions | cross-harness delegation with results returned is T3 Code's delegated tasks, and approvals from chat apps are Paperclip's channel question cards; it serves one person |
| flyhero/antumi | Apache License 2.0; TypeScript; 523 stars; pushed 2026-12-02 | desktop workbench (Chinese and English READMEs) for fourteen coding CLIs that takes issues from sources, answers colleagues' code questions in Feishu, DingTalk or Slack, delegates to saved agents, teams and group chats, and switches subscription accounts when quota runs out. | For named agents, several people and cost, Orkas has saved named agents and group chat, Paperclip has Slack chat with agents, quota windows and waits for a quota reset, and its one new piece, account switching at quota, is not something the owner asked for. |
| formulahendry/ahp-acp-gateway | MIT (LICENSE); TypeScript; 25 stars; pushed 2026-11-11 | a Node.js gateway that serves the Agent Host Protocol over WebSocket and runs configured ACP agents as subprocesses, with session state in SQLite | for several harnesses from more than one client, the protocol is the idea and is judged on microsoft/agent-host-protocol's row; running ACP agents as subprocesses is what T3 Code, Orkas and Paperclip already do |
| gal064/muxflow | MIT License; Rust; 122 stars; pushed 2026-12-02 | a desktop and Android front end over tmux sessions on local or SSH hosts, with agent notifications, voice replies, files, Git and port forwarding. | For the desktop app and the thread interface it shows agents as raw tmux panes, not as threads with a diff view. Its phone notifications and voice replies are already in the four: T3 Code has a phone app and background notifications, Orkas has voice input and Paperclip voice calls. Its persistent sessions on SSH hosts are terminal persistence, not the cloud running the owner asked for. |
| Gilbert09/talyn | MIT; TypeScript; 30 stars; pushed 2026-12-02 | a desktop and web app where each session is a branch with Claude Code or Codex, a diff and a terminal in a cloud sandbox | for running on one's own cloud, its sandboxes are run by the hosted service and self-hosting them is not confirmed; a merge queue that repairs failures is read in code in madeinorbit/podium's merge trains |
| giuliastro/harness-remote | Apache-2.0 (LICENSE); JavaScript; 455 stars; pushed 2026-12-02 | a local-first control plane with desktop, web and Android clients over native sessions of nine harnesses, one gateway per machine | for several harnesses and remote control, continuing a thread on another machine or with another provider is what T3 Code's linked machines and provider hand-off do; it differs by leaving sessions owned by each harness, for one person, and adds nothing to the board, decisions, people or cost |
| gug007/lpm | MIT License; TypeScript; 149 stars; pushed 2026-12-02 | a desktop app that detects and starts a project's dev services and runs coding agents beside them in per-agent copies of the project, with a phone companion. | For the desktop app it is a service launcher with agent terminals, not a thread interface with diffs, and for the memory layer its only offer is an 'lpm-memory' skill that saves work notes for the next agent, far short of the decisions, rules, episodes and lessons the owner asked for. |
| hallsamuel90/craig | MIT License; TypeScript; 8 stars; pushed 2026-12-02 | a keyboard-driven TUI giving each task its own branch, worktree and PTY, with a review panel for diffs, pull requests and checks, for Claude Code, Codex and Cursor. | For the task board it is a list of tasks each bound to one worktree and agent terminal, without dependencies, review stamps or decisions, and its diff and pull-request status view is already covered by T3 Code and the Symphony's pull-request dispatch; its orchestration ('Fury workflows') is only named in the README, not described. |
| HarjjotSinghh/helicon | MIT License; TypeScript; 120 stars; pushed 2026-12-01 | a Tauri desktop app, web app and VS Code extension for one harness, the Muse Code CLI, with threads per project, inline diffs, approvals and cost at API rates. | For the chat and thread interface it repeats what T3 Code has (threads by project, inline diffs, approvals, a usage page) for one harness only, so it adds no harness the owner's list needs beyond a Muse Code adapter, and Paperclip already lists Muse as a runner. |
| herder-sh/herder | Apache-2.0 (LICENSE); Rust; 29 stars; pushed 2026-12-02 | a Rust daemon that runs Claude Code, Codex, Cursor and OpenCode across one person's accounts and Linux machines, with a terminal UI and native apps | for several harnesses and running across machines it serves one person's accounts; account failover at a limit is read in code in razzant/claudexor (Claude Code and Codex) and Opendray/opendray (Claude only), where Paperclip waits for the reset, and its README warns that providers may flag accounts used this way |
| herdrdev/herdr-app | Apache License, Version 2.0; Rust; 3,788 stars; pushed 2026-12-02 | a native desktop app that arranges terminals and coding agents from herdr-core into spaces, tabs and panes, with an agents sidebar of attention states and JavaScript mods. | For the desktop app it shows terminals, not threads with diffs, and its attention states come from herdr-core, which is judged on its own row; its JavaScript 'mods' that draw panels are a terminal-window extension, not a settings or plugin need the owner named. |
| HKUDS/AutoSwarm | MIT; Python; 2,725 stars; pushed 2026-11-29 | a skill installed into any agent that selects among the agents on the machine, shares context and memory between them and runs subtasks in parallel, with a desktop app | for several harnesses and a team of agents, delegation to other local CLIs is Orkas's and T3 Code's delegated tasks; which CLIs it supports is not confirmed (its README lists them as images) |
| imchenway/zeus | Apache-2.0; TypeScript; 3 stars; pushed 2026-12-02 | a local desktop for macOS and Windows with project tasks, AI sessions, Git and automation, and per-session worktrees across repositories | which harnesses it runs is not confirmed, so it adds nothing to several harnesses; named agents with memory are Orkas's, and pipelines of named agents are better looked at in fwdai/fletch |
| itsryanarmani/vibeshare | MIT (LICENSE first lines).; TypeScript; 0 stars; pushed 2026-11-13 | a live terminal session of any agent CLI shared by URL from the host machine, read-only by default | for several people, sharing a live session with co-drive is read in code in omnigent-ai/omnigent; needing no server is the opposite of the one shared instance the owner wants |
| izll/agent-session-manager-desktop | MIT License; Go; 30 stars; pushed 2026-12-02 | a Wails desktop app over tmux or psmux where each session holds agent and shell tabs, with an attention inbox, phone push, per-hunk diff revert and history search across agents. | For the queue for a person, its attention inbox answers a terminal prompt with yes, no, Enter or Esc, which is a narrower form of Paperclip's inbox and the Symphony's decision queue, and its diff with hunk revert and its usage windows are already in T3 Code and Orkas. |
| jasonsuhari/gridbash | MIT License; Rust; 132 stars; pushed 2026-12-02 | a terminal grid of up to 100 PTY panes running Codex, Claude and other CLI agents in parallel, with worktrees per pane, input routed to sets of panes and a per-grid director agent. | For agents used by role, its roles are pane titles ('gridbash agent rename "Reviewer"') and its director that briefs panes and supervises a goal gets one line in the README, less than Orkas' Commander or Paperclip's delegation already give, and its many agent profiles are terminal launches without threads or diffs. |
| jazzenchen/agent-hud-open | Apache-2.0; Rust; 1,137 stars; pushed 2026-12-02 | a Rust desktop app and a page served from one's own computer showing every session of about 27 agents by project | one approval surface over sessions it did not start is read in code in manaflow-ai/cmux; quota per agent is Orkas's plan allowances and Paperclip's quota windows, not cost per task |
| johnnyjack123/hearth | AGPL-3.0 (LICENSE file).; TypeScript; 1 stars; pushed 2026-12-01 | a self-hosted chat for language models shared by several people with their own encrypted keys, whose coding agent runs in a sandbox on a Windows PC | for cost and several people, a daily cap per user is read in code in omnigent-ai/omnigent and Paperclip enforces budgets; its coding agent runs only on Windows and drives no named harness |
| jomvick/komet | MIT; Rust; 26 stars; pushed 2026-12-02 | one Rust gpui binary that drives thirteen coding agents (Claude Code by stream-json, Codex by app-server, others by ACP) in one session model | a desktop over several harnesses with diffs is T3 Code's shape; CRDT sync joins one person's devices, not several people |
| jstuart0/agentpulse | MIT; TypeScript; 35 stars; pushed 2026-11-23 | a self-hosted dashboard for Claude Code, Codex CLI, Copilot CLI and OpenCode sessions across machines, launching sessions from templates | for the decision queue across machines, answering approvals of sessions started by hand is read in code in manaflow-ai/cmux, and take-over of a running TUI in omnigent-ai/omnigent; it serves one person |
| juan294/summon | MIT License; TypeScript; 64 stars; pushed 2026-11-30 | cLI that opens a project's editor, agents, Git UI and dev server as Ghostty or Rex panes from a remembered layout. | For the desktop and settings needs it only lays out terminal panes from a per-project file; it runs no agents itself and has no chat, diff view, board or record. |
| kabmo-labs/kabmo | MIT (LICENSE); TypeScript; 14 stars; pushed 2026-12-02 | a web console that reads Oh-My-Pi's session store or an ACP agent's protocol for fifteen others and writes back through the same channel | for the chat interface and several harnesses, a web chat over ACP agents is what T3 Code's ACP runtime gives; it adds no board, decision record, people or cost |
| keli-wen/cospan | MIT License; JavaScript; 142 stars; pushed 2026-12-02 | plugin for Antigravity, Codex, Claude Code, DeepSeek Harness and Grok Build that lets a host agent dispatch background jobs to another harness and collect them. | For several harnesses, a host agent sending work to a child on another provider and being given the result back is already T3 Code's delegate_task with child threads; its bounded 8 KiB observe snapshots are a detail of that, and it keeps no board, record or memory. |
| KimYx0207/Claudecode-Codex-Gemini | MIT License, Copyright (c) 2025 AI Orchestrator Contributors; Python; 119 stars; pushed 2026-10-16 | slash commands, a skill and MCP wrappers that make Claude Code plan and hand code generation to Codex and review to Gemini (Chinese README). | For several harnesses used by role it fixes one split (Claude plans, Codex writes, Gemini reviews) in Claude Code commands, which T3 Code's cross-provider delegation and Paperclip's roles already allow, and its changelog stops in December 2025. |
| komovaar/kolo | AGPL-3.0 (LICENSE first lines).; Go; 9 stars; pushed 2026-10-29 | one Go binary with a hub opened in browsers and a host that runs Claude Code, Codex CLI or opencode in a terminal; an alpha for trusted teams | for several people, driving one session together is read in code in omnigent-ai/omnigent at read, edit and manage levels; kolo does it over a plain terminal with no accounts or per-person credentials |
| lightup-data/polaris | Apache-2.0 (LICENSE first lines).; TypeScript; 0 stars; pushed 2026-11-11 | Claude Code sessions recorded through hooks and streamed to a Slack channel each, with a web dashboard of who works on what | Claude Code only (Cursor and Codex are planned), so nothing for several harnesses; it records no decisions or cost per task |
| LiuTianjie/LinkShell | MIT (LICENSE); TypeScript; 53 stars; pushed 2026-12-02 | a host daemon and iPhone, Apple Watch, Android and browser apps to follow, steer and approve Claude Code, Codex and other agents on one's computer | for the chat interface and approvals away from the desk, T3 Code's phone clients already follow and steer threads; the Lock Screen and watch change where one person sees a prompt, not a need the four fail |
| localixai/localix-code | MIT License; Rust; 37 stars; pushed 2026-12-02 | native Rust macOS workspace with one work session per task (chat through ACP, terminals, files, browser pages) and a per-project kanban. | For the board it is a kanban kept as.localix/board.json whose cards return to Review for the person to accept, with nothing the board of the Symphony lacks (no dependencies, no decision record, no several people), and its chat and diff overlap T3 Code. |
| marcus/sidecar | MIT; Go; 1,098 stars; pushed 2026-10-08 | a terminal workspace that runs agents in embedded terminals beside panes for tasks, files, git diffs and Jira or GitHub | it serves one person in a terminal; the board, diff and thread views it puts side by side are the Symphony's and T3 Code's |
| martianacademy/olympus-coder | Apache-2.0 (LICENSE); TypeScript; 17 stars; pushed 2026-12-01 | a desktop app and headless server for every ACP coding agent, with a parallel orchestrator and phone access through an encrypted relay | for the memory layer, one folder of rules and notes read by every harness is what the Symphony's repository-kept AGENTS.md and RULES.md already are for Claude Code, Codex and Pi; it adds no decisions, episodes or review of past work, and its desktop over ACP agents is T3 Code's shape |
| matt1398/claude-devtools | MIT (LICENSE file); TypeScript; 4,060 stars; pushed 2026-11-28 | a desktop app that reads Claude Code's logs and shows transcripts, tool calls and an execution tree per subagent | Claude Code only, so nothing for several harnesses; a per-subagent view with tokens is read in code in Ark0N/Codeman, and the Symphony already reads Claude Code transcripts for tokens per task |
| mco-org/mco | MIT License; Python; 563 stars; pushed 2026-11-06 | python CLI that sends one task to chosen harnesses and models in parallel and returns each raw answer, with chain, debate and divide modes. | For several harnesses, running one review on several providers in parallel is something T3 Code's delegate_task to child threads of chosen providers can already do, and the side-by-side comparison idea is recorded on marlburrow/sillage; it keeps no board, record or memory and manages no worktrees. |
| melucasleite/ultracodefactory | MIT; Swift; 0 stars; pushed 2026-10-24 | a native macOS kanban over a folder of Markdown cards where Run Work starts a Claude Code agent with its terminal shown live | Claude Code only, so nothing for several harnesses; question cards are in T3 Code's threads and Orkas's CLI questions to the user |
| Mouseww/Bambao | AGPL-3.0; TypeScript; 79 stars; pushed 2026-12-03 | a self-hosted workbench where one session is used from desktop, phone, browser, terminal and chat apps, over Pi, Claude Code, Codex, OpenCode, Qwen Code and ACP agents | for several harnesses, changing harness with history carried is T3 Code's provider hand-off, also read in code in kddige/kndl; per-file review and merge are T3 Code's |
| munvard/dockterm | MIT License; TypeScript; 54 stars; pushed 2026-10-13 | terminal workspace wrapped around the real claude CLI, with a checkpoint rail, live subagent view, diffs, Git and a notch indicator. | It fails the several-harnesses need (Claude Code only), and its diff view and usage-limit display are already in T3 Code's diff review and Paperclip's subscription quota windows. |
| Nexting-ai/nexting | MIT License; C; 2,427 stars; pushed 2026-12-01 | phone and wearable remote control that attaches to Claude Code, Codex, Grok and Cursor sessions through a hosted relay. | For the chat need it adds only a phone remote through its own hosted relay, and the repository holds the hardware, an OpenClaw plugin and a bus, not the app or the relay, so there is no orchestration to learn from. |
| Nightbr/factorai | MIT License; TypeScript; 34 stars; pushed 2026-11-18 | desktop agentic development environment where each session is the real claude or codex CLI in a terminal, with cron routines and transcript search. | For the desktop and chat need it is a terminal session manager for two harnesses, with a diff and commit graph beside the terminal, and nothing T3 Code's threads and diff view lack. |
| nimrod-teich/lookout | MIT License; TypeScript; 6 stars; pushed 2026-11-16 | vS Code extension that shows every Claude Code, Codex and Copilot session on one board grouped by Needs you, Finished, Working and Idle, with notes and answers from the card. | For the queue need it shows harness permission prompts and questions read from disk inside VS Code, not decisions with a record, and Paperclip's Needs you and the Symphony's decision queue already gather what waits on a person. |
| nmelo/initech | MIT; Go; 32 stars; pushed 2026-11-27 | a team of coding agents in terminal panes, each with a role, every task a bead, with progress and scheduled jobs | for agents by role and the queue, messages held until the recipient is free are read in code in manaflow-ai/cmux, and a panel of blocked and waiting work is the Symphony's waits-on line; roles here are pane labels for one person |
| Noopher-AI/oat-agents | MIT License; Rust; 62 stars; pushed 2026-11-02 | rust CLI and TUI where a meta-agent splits a goal and launches member agents, each a Claude Code or Codex session in tmux on its own worktree and branch. | For the roles-across-projects need, a team kept as Markdown files with a role, instructions, model and harness per agent is already Paperclip's company package and team templates, Orkas's agent.json is global to the account and used in any project, and the Symphony names a model per role. Pinning the team by git commit in each repository is a delivery detail, and its meta-agent with member agents in tmux worktrees adds nothing to the Symphony's board and Paperclip's delegation. |
| Northglass-Labs/idle | MIT; TypeScript; 0 stars; pushed 2026-12-01 | a remote control for Claude Code, Codex, Gemini, OpenClaw and ACP agents from iOS or the web through an encrypted relay; its licence names the Happy Coder contributors | answering permission requests from a phone is close to slopus/happy, judged on its own row; ACP as a route serves no need that row fails |
| novadeck-org/novadeck | GNU General Public License Version 3, 29 June 2007 (README: GPL-3.0-or-later, contributions under a CLA); TypeScript; 77 stars; pushed 2026-12-02 | desktop terminal app running Claude Code, Codex, Antigravity, OpenCode and Pi in focus, grid and canvas views, with one inbox for permission prompts, plans and questions. | For the queue need its inbox gathers harness prompts rather than recorded decisions, and agents messaging each other by handle with a lead that answers first is already how the Symphony's board threads and Paperclip's delegation work. |
| NVIDIA/rumpelpod | Apache-2.0; Rust; 25 stars; pushed 2026-10-26 | a CLI that keeps named workspaces of a repository, each a full clone in a Docker or Podman container or a Kubernetes pod, local or over SSH | for running on cloud infrastructure, agents in containers or pods from provider plugins are Paperclip's; this has no interface, cost counting or decisions |
| opentandem/opentandem | GNU Affero General Public License Version 3, 19 November 2007; JavaScript; 18 stars; pushed 2026-11-05 | open CLI and Runner that connect a computer's agent CLIs (18 listed) to a hosted workspace reached by phone and web. | For the several-people need, the shared workspace, teams and tasks live in its hosted web app and server, which its README says is a hosted service and not in the repository; the open part is only a runner, and Paperclip already serves several people on one instance. |
| Ovalene2333/Codecks | MIT (LICENSE); TypeScript; 13 stars; pushed 2026-10-23 | a web console that forwards Codex CLI, Claude Code, OpenCode and ACP sessions to a browser or phone, with approvals, tasks and usage | the part none of the four has, waking a session when a long outside job ends, serves no need the owner named; its sub-sessions and saved presets are T3 Code's delegated tasks and Orkas's named agents |
| patrickdappollonio/dux | MIT License; Rust; 72 stars; pushed 2026-12-02 | terminal UI running any agent CLI in a PTY, each in its own git worktree, with companion terminals, macros, staging and AI commit messages. | For the desktop and chat need it is a TUI, not a desktop app, and its config-only providers and staging pane add nothing to T3 Code's harness support and diff view. |
| persiyanov/herdr-reviewr | MIT License; Rust; 1,041 stars; pushed 2026-11-28 | terminal code-review pane, a plugin of herdr, that shows an agent's diff in four scopes and sends line comments to the agent. | For the diff need, T3 Code already has turn-by-turn diffs and line comments that reach the agent in one message, which is what this pane does. |
| petritavd/airoom | Apache-2.0; TypeScript; 41 stars; pushed 2026-11-15 | a desktop app that reads Claude Code transcripts and shows each project as a room and each session as a desk with its state | Claude Code only, so nothing for several harnesses; its queue of waiting sessions is a narrower form of the asks read in code in madeinorbit/podium and manaflow-ai/cmux |
| ProjectHax/muxel | GNU General Public License Version 3, 29 June 2007 (README: dual-licensed, GPL-3.0 or a commercial licence); Rust; 50 stars; pushed 2026-12-02 | gPU-rendered native multiplexer (Rust, GPUI) with a terminal per agent pane, presets, worktrees, status tracking, scheduled loops and SSH projects. | For the memory need its memory is one.muxel/MEMORY.md file agents append lessons to, with no decisions, rules or review of past work, and its panes, presets and schedules add nothing to T3 Code and Orkas. |
| prometeucorp/prometeu | MIT License; Rust; 67 stars; pushed 2026-12-02 | desktop app (macOS, Linux) running Claude Code, Codex, Cursor CLI and Antigravity in parallel worktrees with a git review view | For the chat-and-diff and several-harnesses needs it is another client of the same CLIs: worktrees, side-by-side diffs with review notes, a chat or native-TUI mode per conversation and stored token and cost history per session are what T3 Code already has, and it has no board, decisions or cost per task. Its end-to-end encrypted shared conversations, continued from companion devices while the run stays on the owner's Mac, go further than T3 Code's read-only 24-hour guest links, but the same keyless-relay idea is the reemoat row's in this batch, so nothing is lost by skipping it. |
| rayzhudev/vibecraft | Apache License, Version 2.0; TypeScript; 36 stars; pushed 2026-11-04 | canvas workspace laid out as a strategy game where Claude and Codex agents, folders, terminals and browser panels are units | For the desktop-app and interface needs it is a different layout of terminals on a canvas with two harnesses, no diff view, no board and no cost, so it adds nothing T3 Code or the Symphony lack. |
| riffpad/riffpad | Apache-2.0, relay BSL per README; Go; 113 stars; pushed 2026-10-21 | a daemon and phone web app to watch, steer and approve Claude Code, Codex, DeepSeek and Kimi sessions through an encrypted relay | phone approvals for one person's sessions, which T3 Code's mobile clients give; its README puts the relay under BSL, so the part that reaches the phone is not open source |
| RizRiyz/luvus | Apache-2.0; Rust; 1,024 stars; pushed 2026-12-02 | a Rust terminal workspace with a background server that keeps panes and named sessions alive and shows each agent's state, tokens and cost | forking a session is T3 Code's thread fork, one prompt to several agents is jackalope-dev/jackalope's idea, and its counts are per session, not per task |
| sachinjain024/longclaw | MPL-2.0; TypeScript; 2 stars; pushed 2026-12-02 | a Markdown issue tracker whose tickets are directories of text in the repository, with a Mac board app | for the task board, the Symphony's board already has dependencies, review and threads; this early v0 adds only the in-repository ticket format |
| solutionscay/skiff | MIT License; Rust; 22 stars; pushed 2026-12-02 | terminal app with a session daemon where its own agent hands tasks to other sessions and project agents and tracks them in a ledger | For the task board it is a ledger of handed-off tasks between sessions, and its README states no dependencies, review, stamps or costs, so it has nothing the board of the Symphony lacks. |
| sountstars/VibeHelm | MIT; Rust; 1 stars; pushed 2026-12-02 | a menu-bar app for macOS and Windows with a card per session of six assistants showing model, tool, context, tokens and money | one queue of harness prompts across sessions is read in code in manaflow-ai/cmux and Ark0N/Codeman; its cost is per session, not per task |
| spaceamoeba-t/tapq | Apache-2.0; Swift; 646 stars; pushed 2026-10-30 | a macOS command-line program that relays speech to Claude Code or Codex, reads their prompts aloud and takes spoken answers | answering prompts by voice serves no need the owner named; Orkas already takes voice input in its composer |
| steipete/CodexBar | MIT (LICENSE file); Swift; 23,542 stars; pushed 2026-11-21 | a macOS menu bar app and a Linux app that show the plan limits, reset times, credits and spend of many AI coding providers | for counting cost it shows plan windows per provider, not per task; Orkas shows Claude and Codex allowances and Paperclip quota windows, so it differs only in the number of providers |
| swarajbachu/zuse | GNU Affero General Public License, Version 3; TypeScript; 250 stars; pushed 2026-11-23 | chat-first desktop app wrapping seven coding CLIs with worktrees, a PR and changes pane, and hosted E2B cloud workspaces | For the chat interface and cloud running it repeats T3 Code's chat, worktrees and diffs, and its E2B workspaces do what Paperclip's remote sandboxes and T3 Code's remote hosts already do. |
| termio-sh/termio | MIT License; Swift; 716 stars; pushed 2026-11-30 | macOS terminal where agents' hooks report working, idle or needs-you, with a session daemon, worktrees, a read-only diff and SSH hosts | For the desktop app it is a terminal with status dots, a read-only diff and remote SSH sessions, all of which T3 Code covers with a fuller diff and chat. |
| tiann/hapi | AGPL-3.0 (LICENSE); TypeScript; 5,496 stars; pushed 2026-12-03 | a local hub that wraps the official CLIs of ten harnesses and controls them from a web app, native apps or a Telegram Mini App | for the chat interface and several harnesses, steering one's own sessions from a phone is what T3 Code's mobile clients do; it differs by wrapping the official CLIs in place and adding Telegram, which serves one person, not the board, several people or cost |
| Tigerdwgth/Hare | MIT; JavaScript; 8 stars; pushed 2026-12-02 | a self-hosted web console for Claude Code, Codex and OpenCode sessions in zmx or tmux on several machines, with to-do lists and Feishu alerts | for navigating documents, discussing a passage with people and agents is what the Symphony's document comments with agent callbacks do; Feishu sync is no need the owner named |
| try2love/codex-mobile-bridge | AGPL-3.0 (LICENSE); Python; 251 stars; pushed 2026-12-02 | a desktop gateway that lets a phone or browser continue Codex, Claude Code, DeepSeek Harness and ZCode sessions running on a computer | remote control of one person's sessions from a phone is what T3 Code's mobile clients do for its threads; it adds nothing to the board, decisions, people or cost |
| unstablebuild/rune | GNU General Public License, version 3 (or any later version, its README says); Go; 1,858 stars; pushed 2026-12-02 | a native GPU-drawn IDE and terminal multiplexer with a built-in agent, peer-to-peer sync between machines and a headless Docker node. | For the desktop app need it is an editor and terminal multiplexer: its README names no task board, no thread view across harnesses, no review of an agent's diff and no token or cost count. Its headless Docker node and encrypted network between machines bear on running in the cloud, but T3 Code already delegates tasks to a linked machine and its desktop app already has threads and diffs. |
| usestring/gate-inbox | Apache-2.0; Go; 11 stars; pushed 2026-12-03 | a terminal board that runs Claude Code, Codex and OpenCode each in tmux and lines up every session that needs the person; a modified copy of yoanwai/agent-manager | for the decision queue, a priority order over waiting sessions is a small step over the feeds read in code in manaflow-ai/cmux and madeinorbit/podium, for one person |
| utensils/claudette | MIT; Rust; 93 stars; pushed 2026-11-30 | a Tauri (Rust and React) desktop app running Claude Code, Codex, Ollama or the OpenAI API in parallel git worktrees, with plan approvals, checkpoints, workspace forks, remote workspaces and a CLI that fans out a YAML batch of workspaces. | For the chat, diff and desktop needs it is another worktree session app: parallel worktrees, several providers, forks, remote machines and pull request status are all in T3 Code already, and its YAML batch fan-out is a smaller form of the task boards of the Symphony and Paperclip. |
| v0l/agentbench | GPL-3.0; Rust; 2 stars; pushed 2026-12-03 | a server that runs coding agents in a project's git worktrees, a chat per worktree beside an issue tracker, with desktop, web and Android clients | for the board and thread interface, a chat per worktree beside issues is what T3 Code's worktree threads and the Symphony's board give; it names no several people, cost or decisions |
| vibex-ai/vibex | AGPL-3.0 (LICENSE); Rust; 349 stars; pushed 2026-12-03 | a local-first desktop on ACP for Claude Code, Codex and other ACP agents, with delegation to child agents, a worktree per session and phone clients | for several harnesses, a local proxy with provider failover is read in code in farion1231/cc-switch, and the desktop, worktrees, delegation and phone clients are T3 Code's |
| xenodium/agent-shell | GNU General Public License, version 3; Emacs Lisp; 2,131 stars; pushed 2026-11-30 | an Emacs client that talks to 25 agents through the Agent Client Protocol (ACP), in ordinary Emacs buffers. | For the several-harnesses need it reaches agents through ACP, which Paperclip and Orkas already drive, and its interface lives only inside Emacs, so it adds no desktop or thread view the owner could fold in. |
| xseman/pando | Apache License, Version 2.0; Go; 9 stars; pushed 2026-12-02 | a Go daemon and terminal UI that runs Claude, Codex or other agent CLIs in worktrees, resumes them after a restart, and shows VS Code-style diffs, GitHub pull requests and plan-limit meters. | For the diff and harness needs it is a terminal workspace whose worktree sessions, diff review and per-account limit meters T3 Code already has (T3 pools quota windows per provider), and a TUI is not the desktop app the owner wants. |
| y49/tlive | MIT; TypeScript; 216 stars; pushed 2026-11-09 | a daemon that uses Claude Code and Codex hooks to push status and approval cards to Telegram or Feishu, with a web dashboard and terminal | for the decision queue, answering prompts of sessions it did not start through each harness's hook is read in code in manaflow-ai/cmux and Ark0N/Codeman; it serves one person |
| yanairon/taskpods | MIT (its LICENSE reads "Copyright (c) 2025 Your Name", a placeholder holder); Python; 5 stars; pushed 2026-10-08 | a one-file Python CLI that makes a worktree pod per task, starts any agent CLI in it, and commits, pushes and opens a pull request or aborts it. | For the task board need it is a worktree wrapper with no board, no dependencies, no review and no record: start, done, abort, list and prune only. |
| yanhs/agentkennel | AGPL-3.0 (LICENSE file).; Python; 2 stars; pushed 2026-12-01 | real Claude Code terminals in tmux on one's own VPS, opened from a browser tab or Telegram | Claude Code only, so nothing for several harnesses; terminals on a VPS serve one person, which T3 Code's remote server already does |
| ybouane/melon | Apache License, Version 2.0; Swift; 60 stars; pushed 2026-12-02 | a macOS Chromium browser built around project Spaces, each with tabs, terminal, Monaco editor, git, notes and Claude or Codex agents, with end-to-end encrypted sync and remote servers over SSH. | For the desktop and chat needs it is a browser that groups a project's tools; its agents are Claude and Codex in a tab with inline approvals and change review, less than the thread and diff views of T3 Code, and it states no board, roles or cost count. |
| Yllib/socketagent | MIT (LICENSE); TypeScript; 2 stars; pushed 2026-12-02 | a server per computer that puts Claude Code, Codex and Gemini agents behind a WebSocket reached from Android, Windows or a browser | remote control of one person's agents, which T3 Code's clients and relay already give; it adds nothing to the board, decisions, people or cost |
| YTwsy/Team-Cross | GPL-3.0 (LICENSE file).; Go; 7 stars; pushed 2026-11-06 | a macOS tool for sharing material from Codex and Claude Code sessions with colleagues and their agents, in a space hosted on the initiator's Mac | for several people it has no server sign-in or roles, so it is not one shared instance; picking parts of past sessions to share serves none of the owner's named needs |
| yx0716/clawd-insights | AGPL-3.0 (LICENSE file).; JavaScript; 44 stars; pushed 2026-11-11 | a local Node app that scans sessions of Claude Code, Codex, OpenClaw, Cursor and others into a timeline | for dreaming tasks, the Symphony's dreams already review past work and file findings as tasks; a per-session report a person reads changes no memory or rule |
| zenolab124/monet | MIT; Rust; 288 stars; pushed 2026-11-16 | a Tauri desktop app that reads Claude Code and Codex session files read-only into one archive and runs many sessions side by side | a race of one task on several harnesses is read in code in razzant/claudexor with cross-family review; an archive of one person's session files serves none of the owner's needs |
| zhukunpenglinyutong/jetbrains-cc-gui | MIT; Java; 7,873 stars; pushed 2026-12-02 | a JetBrains IDE plugin (renamed CC GUI) giving a chat panel over Claude Code, Codex and other CLIs, with permission modes, diffs, session history and usage statistics. | For the chat and diff need it is a chat panel inside IntelliJ with the session history, permission prompts and diffs T3 Code already has across harnesses, and an IDE plugin is not the desktop app the owner wants. |
| zjgsuzjx/web-codex-server | Apache-2.0; TypeScript; 0 stars; pushed 2026-12-01 | a self-hosted Codex web workspace for a small trusted group, running the official Codex CLI on the server | Codex only, so nothing for several harnesses; per-member harness sign-in on one server is a narrower form of Paperclip's, and its README says the operator can read stored data |
| ZMGID/kivio | GPL-3.0; Rust; 587 stars; pushed 2026-12-03 | a native desktop app that detects and drives ten local coding CLIs, with git worktrees, a line diff dock and its own agent loop | for settings, provider overrides scoped to launched processes are close to Paperclip's run-scoped harness homes, and one CLI asking another is T3 Code's delegated tasks |
| zzunkie/yardlet | MIT; Swift; 49 stars; pushed 2026-12-03 | a native Swift macOS app that runs Codex, Claude Code, OpenCode and other agent CLIs side by side, writes nothing into their settings, and keeps sessions in each agent's own store. | For the token-count need: the Symphony already reads each session's Claude Code or Pi transcript and adds its tokens to the task, role and review round, and Paperclip sums cost and tokens over an issue tree. Quota windows are pooled per provider by T3 Code and read by Paperclip and Orkas. What is left, several accounts per provider and a new task started on the one with quota left, is no need the owner named, and as a native macOS app running agent CLIs side by side with a diff pane it adds nothing to T3 Code's desktop app. |
| nikhilsoman/synlynk | Apache-2.0; Python; 1 stars; pushed 2026-12-03 | Its README says it is a Python CLI, a 'neutral control plane', that dispatches scoped tasks to Claude, Codex, Agy, Grok or local models, each in an isolated worktree with project context injected, records cost and lifecycle events per job and verifies what changed. | one person's CLI with no server, board or several people; a worktree per task is in the Symphony, several harnesses in T3 Code and tokens per task in the Symphony, and its README does not say how its cost attribution differs |

## How it was measured

Every row is from the survey whose method and limits are in [its own
account](orchestration-landscape.md#how-it-was-measured) and [its
limits](orchestration-landscape.md#not-established): the figures are GitHub's as read on the
survey's day, a project read in code was read at the commit its account names and not run, and a row
not read in code is a lead from its README or from the entry of a list, never a finding.
