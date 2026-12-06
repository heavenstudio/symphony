# One backend

**Symphony's Rust backend is the selected application authority per factory.** Reuse selected
T3 Code thread views and the interaction logic needed to watch tools, answer questions, approve
actions and steer sessions through a narrow, Rust-owned task/thread API. Keep the working board,
independent review and landing gates. A turn/permission/resume adapter may use separate provider
workers, without a second authoritative product store.

This selects neither T3's Node backend nor full T3 protocol parity, its entire frontend shell or
all its features. Keep terminals during the staged thread migration; their complete retirement
is not selected. The first implementation is a task-linked Codex session, owned by
`app/task-codex-thread`. The integration and its recovery/permission guarantees remain unproved.
[The authority decision](#merge-backend-authority) records the scope; the other hosts and the
conditional T3 comparator below remain research alternatives, not the current direction.

Take Orkas's durable named agents and scoped memory, and Paperclip's governance, approvals and
cost receipts as behaviors under either authority. [Factory/task roots and grants](../../product/analysis/projects-sessions-agents.md#factories-task-roots-and-agents)
remain the work model. Reusing T3 UI pieces selects no client shell; authenticated remote web,
PWA installation and native phone binaries are [separate delivery work](#web-and-phone-delivery).

One authoritative application server may still use worker processes, provider adapters and a
database server. Keeping two independent applications authoritative over their own work is the
[two-server fallback](#c-two-backends-behind-one-door), even behind one address. The architectures
**A** (staged port into T3), **B** (Symphony implements T3's contracts), **C** (both behind one
door) and **D** (separate apps) below keep their names and evidence anchors. They are distinct from
the letters on the rejected seven-option host card: its A/B map to those architectures, E/F to C/D.
The [authority card](#merge-backend-authority) names Symphony and T3 Code without new letters;
its reply selects Symphony.

The source baselines are Symphony `b28ecf796`, rechecked at `b67d872b2`; T3 Code
`ec128fa4f92a51b7485e94b8590a009c87b4b2f3`; Orkas
`ac61f618013532fd265f91a105448effa702a269`; and Paperclip
`7636441c4619cd233cc884dee43e9e11ace5aa8e`. Source evidence says what is implemented at those
pins, not that an integration works. The retained trials cover different slices on a loaded
machine, never a four-host comparison or a merged phone app. The
[broad comparative pilot](#a-comparable-pilot-proposed) is an optional design retained from the
rejected proposal, not the next step; no new product trial, build,
install or release is part of this analysis.

## Local and peer-hosted factories

The product must run a factory and client on iOS, Android, macOS, Linux and Windows, as well as
connect to factories elsewhere. Recommend extracting a shared in-process Rust application
library with the selected authoritative local SQLite and bundled/native local tools. Keep the
React web and reusable desktop workspace, evaluate Tauri 2 packaging, and compare its phone
editor/thread with a native reference before choosing mobile UI. The shared core does not require
one UI toolkit.
An opt-in authenticated HTTP/event listener serves that same factory to peers; the app's own
local adapter calls the core directly.
The [shared architecture and acceptance flow](local-and-remote-factories.md) covers files,
models, credentials and lifecycle. This is proposed extraction/adaptation, not embedding the
existing server/CLI wholesale or a claim that its board already runs on mobile.

One authority means one writer and authorization boundary **for each factory**, not one global
server or a replica on every phone. A shared factory uses authoritative PostgreSQL and its own
grants/revisions. A phone's local tasks, agents, approvals and tools must work without that host;
the two modes need no distributed sync. Desktop services can run separately from the UI; iOS
hosting is foreground and suspension-bound, and Android continuation needs an applicable
foreground-service contract. No always-on mobile server is established. Existing backend
options and trial evidence below retain their scope; the local engine and peer listener owe a
bounded implementation slice on the actual target platforms.

## Four hosts on the same terms

All four are judged on the same jobs: steer a coding conversation and answer a permission prompt;
assign, review and deliver a task in an isolated checkout; read a document and decide its card;
and return to those jobs from another device. A feature inventory or a source path is evidence of
an implementation, not equivalent performance, parity or integration coverage.

| Host | Jobs already served at the pin | What the merged product reuses and what it ports |
|---|---|---|
| **Symphony** | Tasks, workflow gates, independent review, pull-request delivery, document decisions and people per board; terminal agents and a browser/Mac client | Keep the Rust board, consumer packages, process plugins and document contracts. Add interactive chat/provider control. Architecture B can preserve T3 clients by implementing their wire; a narrower new client avoids full wire compatibility but its cost is unsized. T3's later server changes become manual ports. |
| **T3 Code** | Interactive coding threads, agent permissions, terminals, Git/diffs, previews and remote environments | Keep its orchestration and client connection code. Port the Symphony's tasks, decisions, gates, delivery and people model into a fork. A forwards to Rust first, moves one capability at a time and retires the Rust HTTP server only at the final stage. An early stop keeps two authorities. |
| **Orkas** | A personal Commander, named assistants across projects, conversations, memory, tools and scheduled automations | Keep its agent loop, conversation bus and file model as the host. Port board authority, independent review/delivery and document cards; add checkout isolation and a remotely authenticated control API. Its Electron window cannot simply become the React client. This is a conversion of a desktop backend into a service, not an existing headless server. |
| **Paperclip** | Company issues, people/roles, persistent named agents, approvals, budgets, run accounting and deployment configuration | Keep Express, its issue/company model, PostgreSQL and execution drivers. Port Symphony decision documents, delivery gates, consumer interfaces and T3-style interactive screens/contracts. Map a board to company/project authority explicitly; shared PostgreSQL technology does not make the schemas compatible. |

| Host | Sessions, identity and credentials | Storage, migration and runtime consequences |
|---|---|---|
| **Symphony** | Board agents run in terminals/worktrees outside the HTTP server. External sign-in identifies a person; each board grants powers. Model credentials belong to the execution machine. | Board PostgreSQL and git documents stay in place. Rust runs beside PostgreSQL and terminal tooling; commands and agents can outlive the server. Existing port hand-over and consumer APIs remain; web reachability must keep the gate and external identity boundary. |
| **T3 Code** | `ProviderSessionManager` owns provider children and resumable thread sessions. Pairing, sessions and scopes are in the core; provider credentials stay on the execution host. T3 Connect supplies an additional account/relay/push dependency when used. | SQLite state is written by server and CLI. A keeps board PostgreSQL during the port, potentially for good; moving it to SQLite is another migration. Node/Effect and upstream merges replace Rust server maintenance; linked consumer seams, external sign-in and port hand-over need preserving or explicit coordination. |
| **Orkas** | The Electron main process owns in-process assistants and CLI children; permissions are run-scoped. Source builds have one local identity and no account layer. Local secret encryption is not a remote user/authentication system. | JSON/Markdown under a per-user folder, plus search/app SQLite. Moving board data and repository memory into that model is new work; retain the board store behind an adapter during a proposed staged port. Headless lifecycle, remote users, permissions and restart recovery need implementation. Packaged-only cloud features are not supplied by the studied public source. |
| **Paperclip** | A company owns agents. Wakes admit runs to the older adapter or separate Rust Runner. Better Auth handles people in the core; run tokens/Runner actions handle agents. Encrypted secrets require a durable master key or an external secret provider. | PostgreSQL plus attachments, instructions, logs and keys outside it. Keep those volumes/keys across replacements; a DB backup alone is insufficient. Node/Express and optional Runner/sandbox workers can run remotely. Container/configuration source exists; merged deployment, tenant isolation and workspace return remain unmeasured. |

Concrete implementation references at those pins: Symphony's
`crates/tasks/src/launch/mod.rs`, `crates/tasks/src/live.rs`,
`apps/symphony-server/src/gate.rs`, `apps/symphony-server/src/reload.rs` and
`crates/symphony/src/save.rs` ([architecture](merge-architectures.md#the-symphony)); T3's
[`ProviderSessionManager.ts`](https://github.com/pingdotgg/t3code/blob/ec128fa4f92a51b7485e94b8590a009c87b4b2f3/apps/server/src/orchestration-v2/ProviderSessionManager.ts),
[`auth.ts`](https://github.com/pingdotgg/t3code/blob/ec128fa4f92a51b7485e94b8590a009c87b4b2f3/packages/contracts/src/auth.ts)
and [client/server ownership](https://github.com/pingdotgg/t3code/blob/ec128fa4f92a51b7485e94b8590a009c87b4b2f3/docs/internals/01_architecture.md#L3-L21);
Orkas's [`bus.ts`](https://github.com/Orkas-AI/Orkas/blob/ac61f618013532fd265f91a105448effa702a269/src/main/features/group_chat/bus.ts),
[`paths.ts`](https://github.com/Orkas-AI/Orkas/blob/ac61f618013532fd265f91a105448effa702a269/src/main/paths.ts),
[`IPC`](https://github.com/Orkas-AI/Orkas/blob/ac61f618013532fd265f91a105448effa702a269/src/main/ipc/index.ts)
and [`local-secret-store.ts`](https://github.com/Orkas-AI/Orkas/blob/ac61f618013532fd265f91a105448effa702a269/src/main/util/local-secret-store.ts);
Paperclip's [`app.ts`](https://github.com/paperclipai/paperclip/blob/7636441c4619cd233cc884dee43e9e11ace5aa8e/server/src/app.ts),
[`heartbeat.ts`](https://github.com/paperclipai/paperclip/blob/7636441c4619cd233cc884dee43e9e11ace5aa8e/server/src/services/heartbeat.ts)
and [`better-auth.ts`](https://github.com/paperclipai/paperclip/blob/7636441c4619cd233cc884dee43e9e11ace5aa8e/server/src/auth/better-auth.ts).
The [consumer migration study](../../operations/analysis/merge-migration.md),
[Orkas architecture](../../product/analysis/orkas-evaluation.md#how-orkas-is-built) and
[Paperclip architecture](../../product/analysis/paperclip-evaluation.md#how-paperclip-is-built)
hold the detailed boundaries.

### What has actually run

| Host | Retained observations | What they do not establish |
|---|---|---|
| **Symphony** | Server/bridge/proxy trials below; existing board workflow and consumer guards | A new chat host or compatible T3 server; phone delivery or a four-host cost ranking |
| **T3 Code** | One-page upstream replay, 4-method Rust wire stub, stand-in proxy and agent-session trials | A complete port: the stub drew 3/3 normal loads with invented data, not writes/auth/agents. Replay conflicts every week concern one simplified page. No merged browser/native phone client ran. |
| **Orkas** | Source app opened with no configured model ([method](../../product/analysis/orkas-evaluation.md#how-it-was-measured)) | No assistant, automation, remote server or phone workflow was observed; source claims about those jobs remain read-only |
| **Paperclip** | Local multi-person and stub-agent accounting/execution trials; source-server deployment checks ([method](../../product/analysis/paperclip-evaluation.md#what-running-it-showed)) | No model conversation, built container, public deployment, merged workflow, phone install or store artifact was tested |

No absolute timing, line count or method count from these unequal trials ranks all four.
T3's staged-port size is an estimate, not measured effort; no comparable port estimate exists for
Orkas or Paperclip. All four still owe the same integrated jobs and device readout below.

## Web and phone delivery

For **remote control**, propose authenticated responsive web at one reachable HTTPS address for
desktop and phone. This can be hosted remotely; repositories, agents and credentials stay on
that host. It does not provide a PWA, a native binary or the required standalone local factory
described above. If stock upstream interactive/native fidelity is required, T3 Code has the
stronger starting evidence: existing Expo clients and upstream store listings,
with new board screens and fork-owned releases still due. That is the serious conditional host
alternative, not proof of a shippable merged app or an agreed launch priority.

In this remote mode, the **selected host** keeps agents, repositories/worktrees, durable state
and provider credentials. A desktop/mobile browser or installed client displays that state and
sends authenticated actions; installing it does not put the execution environment on the phone.
A proposed deployment uses a
reachable TLS address, validates the browser Origin/socket and the user's board powers, supports
credential/device revocation, and isolates each task's checkout and untrusted preview from the
control app. A phone's `localhost` names the phone. A tunnel or hosted worker can supply access,
but still needs those checks. Neither containerisation nor one shared origin proves isolation;
the retained proxy trial actually observed cross-app reads and cookie sharing.

| Host | Browser and PWA route | Store-distributed iOS/Android route; what remains |
|---|---|---|
| **Symphony** | Existing responsive browser client and Mac webview. Reach it through its admitted private network or external sign-in service. PWA manifest, icons, installation/update behavior and a deliberate offline policy are proposed additions; a home-screen shortcut alone proves none of them. | No iOS/Android control artifact is evidenced by this study. Build a native client or a native webview wrapper for the reachable web app, including pairing/login, safe credential storage, links and platform permissions. Its Rust server/CLI remain on the host. |
| **T3 Code** | Existing web client and authenticated remote host connection. Pinned docs cover LAN pairing, Tailscale HTTPS and T3 Connect. A fork must supply its own service configuration or retain a supported direct route. PWA install/offline behavior was not verified here. | Existing Expo/React Native control client, shared connection/domain runtime and distinct native screens. Extend those screens for board/cards/delivery; web pages added to the fork do not appear automatically in native UI. Rebrand and own its signing/configuration. No merged phone build or parity test exists. |
| **Orkas** | The public source's control window calls Electron IPC, not an HTTP service. Build a browser client and authenticated service boundary first; only then add PWA assets and test remote operation. Packaged desktop collaboration/publishing is not evidence of this control plane. | No released mobile control app or Capacitor integration was found at this pin. A native client or wrapper is proposed work after the service/browser boundary exists. Wrapping the Electron window cannot provide its missing remote API or run Electron's backend on iOS/Android. |
| **Paperclip** | Existing responsive web UI, `site.webmanifest`, service worker and mobile navigation. Deploy the authenticated server behind TLS and rebrand manifest/icons; verify installation on real devices. The service worker excludes `/api` and non-GET work and limits offline fallback to public build assets. | No native control project, signed store artifact or public store listing is evidenced here. A wrapper or native client and its secure login, links and release pipeline must be built. Existing PWA source does not establish offline task writes or agent execution. |

T3's pinned [installation guide](https://github.com/pingdotgg/t3code/blob/ec128fa4f92a51b7485e94b8590a009c87b4b2f3/docs/user/install.md#L47-L81)
links upstream's [Apple listing](https://apps.apple.com/us/app/t3-code-remote-claude-more/id6787819824)
and [Google Play listing](https://play.google.com/store/apps/details?id=com.t3tools.t3code).
Those are upstream listings, not a fork's admission or a device test. Its
[`eas.json`](https://github.com/pingdotgg/t3code/blob/ec128fa4f92a51b7485e94b8590a009c87b4b2f3/apps/mobile/eas.json#L59-L95)
has development/preview/production/TestFlight profiles and Android internal submission;
[the workflow](https://github.com/pingdotgg/t3code/blob/ec128fa4f92a51b7485e94b8590a009c87b4b2f3/.github/workflows/mobile-eas-production-build.yml#L97-L166)
builds/submits `.aab` and `.ipa` files. Checked-in wiring is not proof of a successful run.
[Remote access](https://github.com/pingdotgg/t3code/blob/ec128fa4f92a51b7485e94b8590a009c87b4b2f3/docs/user/remote-access.md#L3-L30)
requires an awake host; [background push](https://github.com/pingdotgg/t3code/blob/ec128fa4f92a51b7485e94b8590a009c87b4b2f3/docs/user/mobile-notifications.md#L3-L15)
specifically requires T3 Connect on phone and host. Direct access alone does not supply that push.

Orkas's [README](https://github.com/Orkas-AI/Orkas/blob/ac61f618013532fd265f91a105448effa702a269/README.en.md#L85-L125)
describes apps made *inside* the desktop product and packaged-only public web publishing, with
Mac/Windows downloads and Linux source support. It supplies no mobile control-plane packaging
evidence. Paperclip's [manifest](https://github.com/paperclipai/paperclip/blob/7636441c4619cd233cc884dee43e9e11ace5aa8e/ui/public/site.webmanifest),
[service worker](https://github.com/paperclipai/paperclip/blob/7636441c4619cd233cc884dee43e9e11ace5aa8e/ui/public/sw.js#L101-L161),
[navigation](https://github.com/paperclipai/paperclip/blob/7636441c4619cd233cc884dee43e9e11ace5aa8e/ui/src/components/MobileBottomNav.tsx)
and [`dev:mobile` instructions](https://github.com/paperclipai/paperclip/blob/7636441c4619cd233cc884dee43e9e11ace5aa8e/README.md#L476-L480)
describe a web implementation, not native packaging.

### Packaging and release, proposed

A web release serves versioned client assets at the project's TLS origin, with its host/API
compatibility checked before rollout. For a PWA, give it a project-owned manifest identity,
name/icons, start URL and display mode; test install, relaunch, update and revocation separately
on iOS Safari and Android Chrome. Installation normally needs HTTPS; service-worker caching and
offline behavior are separate capabilities ([MDN](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/Guides/Making_PWAs_installable)).
No candidate has demonstrated merged offline/reconnect behavior here.

For a native release, the merged product's publisher owns its iOS bundle ID, Android application
ID, URL schemes/associated domains, push configuration and store records. T3's
[`app.config.ts`](https://github.com/pingdotgg/t3code/blob/ec128fa4f92a51b7485e94b8590a009c87b4b2f3/apps/mobile/app.config.ts#L79-L104)
uses upstream identifiers; a fork must configure its own Expo project, update channels and signing
credentials instead of treating those as reusable accounts. The other hosts need an equivalent
native project and build pipeline. Build the signed iOS archive/IPA with the publisher's Apple
certificates/provisioning and the Android AAB with its upload key/Play App Signing; test under
TestFlight and Play internal/closed testing before a separately approved production submission.
[Apple TestFlight](https://developer.apple.com/testflight/) and
[Android's upload guide](https://developer.android.com/studio/publish/upload-bundle) describe
those channels. Store admission is unknown for the merged app: a thin wrapper is not an
admission guarantee under [Apple guideline 4.2](https://developer.apple.com/app-store/review/guidelines/#minimum-functionality).
Signing, hosting/relay/push costs, privacy declarations, licensing/branding review and ongoing
device/release maintenance are unmeasured for every merged candidate
([studied licence and service boundaries](../../operations/analysis/merge-licence-and-marks.md)).

Shipping this merged control product is separate from a project using an agent factory to ship
*its own* web or signed mobile app. A proposed factory workflow builds/tests that project's
artifacts in its isolated checkout, previews them, then deploys to its hosting account or submits
under its own bundle/app IDs, signing secrets, approvals and publisher accounts. The host's app
export, preview or release automation is not that project's deployment approval or store admission.

## A comparable pilot, proposed

This broad four-host/device design is retained as an optional comparison. It is not the current
recommendation or an approved trial. The [choice](#the-choice) proposes one Symphony slice first,
with a T3 comparator only if its explicit trigger is met.

Run none of this until a pilot is authorised. Use one disposable repository/board, identical
fixtures, two people with different powers and a stub provider that records calls without paid
model work. For each candidate implement the smallest vertical slice for the same jobs: create
one task, assign/start it in its own checkout, steer one turn and decide its permission request,
record one check, review/deliver a change, and read/answer one document card. Keep production data,
credentials and shared services outside the pilot.

| Candidate | Smallest slice and what the readout must expose |
|---|---|
| **Symphony** | Keep the board/documents and add one interactive session adapter/screen. If promising compatibility with unmodified T3 clients, cover real writes, auth, turn streaming and approvals as well as the old four-method stub; otherwise report that compatibility as absent. |
| **T3 Code** | Carry one complete board/document capability through the HTTP-forwarding stage, with one authority for each write; add its native screen. Replay one pinned upstream update and disclose conflicts, schema handling and the Rust server still required. |
| **Orkas** | Expose one authenticated remote conversation/board adapter and a browser screen, with isolated checkout execution. Record Electron/display dependencies, identity checks, restart cancellation and every retained Symphony process. |
| **Paperclip** | Map one company/project to the board, add a document-card route and a steered conversation on the selected driver. Demonstrate the external identity/board-power boundary and retained files/master key across replacement. |

The common device success criteria are completion of those same jobs in a desktop browser, iOS
Safari and Android Chrome over TLS, correct attribution/powers, and no cross-person or
cross-checkout access. Install/relaunch the PWA where offered. For any native route claimed,
install a privately signed iOS/Android build and repeat the jobs: a responsive web screenshot
does not pass native delivery. Background and foreground the phone, interrupt the network during
a write, restart the host, reconnect and revoke the device. Pass only if state reconciles without
duplicate work, an unknown write outcome is shown until resolved, and revocation blocks further
actions. Report unsupported offline behavior and missing native jobs explicitly, not as parity.

Use the same fixture sizes and operation counts; record CPU, peak footprint, durable bytes,
agent calls, duplicate/missing events, processes and manual interventions, plus implementation
diffs and update conflicts. Give each observation its commit, device/OS/browser, repetitions and
failure log. Report unsupplied work rather than scoring it zero-cost. No common figures exist yet
for ports/migrations, consumer adaptation, auth/isolation, offline/reconnect, native screens,
signing/store review, operation or upstream maintenance. A host choice can proceed with those
unknowns, or be deferred for this readout; the old A/B/C/D trials cannot settle them.

## The two backends today

T3 Code's backend is a TypeScript program on Node (the npm package `t3`): one server process on
one port keeps its state in one SQLite file (a database in a single file, with no database
server), `statev2.sqlite`, which the server and T3 Code's own command-line commands both write
from their own processes, and it runs coding agents (Claude Code, Codex and others) as its child
processes. Its clients call 267 methods over one WebSocket connection, plus 59 typed HTTP endpoints
and 23 plain HTTP routes (assets, uploads, guest pages, previews, the web client). The Symphony's
backend is a Rust server, one per machine, which keeps its board (the record of tasks, each a piece
of work an agent takes, and of the thread of messages on each) in a PostgreSQL database server it
starts, and its documents in git. [The two architectures](merge-architectures.md) describe both in full; the
picture and the table below set them side by side.

T3 Code took 6,424 commits in the four weeks before it was read, so every count of its code is of
`ec128fa4f9`; every count of the Symphony's lines or files is of `b28ecf796`. T3 Code's paths
carry the prefix `t3code/`; the Symphony's are as in this repository. A claim from code alone says
"read, not run". A figure written a / b / c is the least, the median and the most of n runs.

![Today: two servers, two databases and two clients, with nothing between them. T3 Code's web client talks to its Node server, which starts Claude and Codex sessions and keeps statev2.sqlite; the Symphony's client talks to its Rust server, which keeps the board in a PostgreSQL it runs and the documents in the project's checkout, while agents in terminals reach the board by commands and hooks](merge-one-backend/backend-today.svg)

Today. ProviderSessionManager is the part of T3 Code's server that starts agent sessions; Herdr is
the terminal app the Symphony's agents run in; `/<id>/` is the address under which the one
Symphony server serves each project; "board library, linked in" means the board's code is built
into the server and its commands, with PostgreSQL running beside them. The two share only the
project's checkout, its files in git. In the table, CPU-s are the CPU seconds the processes used,
and footprint is the memory the system charges to them.

| | The Symphony | T3 Code |
|---|---|---|
| Language and runtime | Rust, one compiled server program | TypeScript on Node, built on the Effect library |
| Server processes at ready | 14, 13 of them PostgreSQL | 3 to 4: node, its resource monitor, and short-lived claude and codex processes that read those programs' capabilities |
| Store | the board in PostgreSQL, started on demand when the server or a command needs it (`crates/tasks/src/server.rs:4-6`); documents in git | `statev2.sqlite`, 64 tables, written by the server and by `t3` commands from their own processes |
| How an agent is started and held | interactive programs in terminals and worktrees (second working folders of the repository) that outlive the server, reaching the board by hooks and commands | the server's child processes; an idle Claude is closed about 120 s after its last turn (n=4) |
| What survives a server restart | the board and its PostgreSQL; the hand-over keeps the port open (`apps/symphony-server/src/reload.rs:1-2`) | the SQLite file and its threads; agents end with the server: after an idle restart the next turn resumed the same Claude session (n=1), and a turn cut by stopping the server mid-run was continued automatically after the restart, asking again for an approval already given (n=1) |
| How a client talks to it | HTTP, with a feed of changes by server-sent events or WebSocket (`apps/symphony-server/src/api/feed_socket.rs`) | one WebSocket connection carrying 267 methods, plus 59 typed HTTP endpoints and 23 plain HTTP routes |
| What is installed | a release of 44,821,369 bytes in 97 files, plus PostgreSQL 18 (79,362,615 bytes apparent, plus its dependencies) | a local server build of 397,726,583 bytes, not its shipped artifact; the shipped darwin tarball is 152,008,568 bytes compressed |
| CPU from start to ready | 0.812 / 0.921 / 0.946 CPU-s (n=4) | 5.753 / 6.432 / 7.433 CPU-s (n=7) |
| Footprint at ready | 55.9 / 63.3 / 66.8 MiB (n=4) | 459.9 / 487.1 / 514.0 MiB (n=7), counting the short-lived processes; node alone 339.4 / 364.5 / 387.1 |
| Idle CPU over 300 s, no page | 4.645 / 4.894 / 5.743 CPU-s (n=4) | 2.519 / 2.573 / 3.662 CPU-s (n=3) |
| Idle CPU over 300 s, one page | 4.485 / 4.764 / 5.279 CPU-s (n=4) | 6.092 / 6.791 / 7.104 CPU-s (n=3) |
| Footprint after 300 s idle | 68.1 / 69.1 / 74.4 MiB (n=4) | 257.5 / 260.1 / 260.3 MiB (n=3) |

The idle close of a Claude and the two restarts are [the sessions
trial's](../../product/analysis/merge-agent-sessions.md#the-sessions-trial); every other figure is
[the server cost trial's](#the-server-cost-trial), which gives its limits in full. In short: one
machine at a load of about 203 (one reading, 16 cores), runs of the two systems overlapping, tiny
fixtures and no agent, so ratios are firmer than absolute CPU seconds and no time is a property of
either system; start to ready leaves out the 14 to 31 s after ready, in which T3 Code used another
1.4 to 1.9 CPU-s. About a third of the Symphony's idle CPU is a listing command of Herdr
(`hc ls --json`), installed on this machine, so its idling at about twice T3 Code with no page holds
here only, and it ran as a private one-project server, not the machine's one server. What T3 Code
costs with agents at work is in [the concurrency trials of agent
sessions](../../product/analysis/merge-agent-sessions.md#the-concurrency-trial-1-to-6-threads).

## A: T3 Code's server, by a staged port

![A: T3 Code's server is the one backend, and the Symphony's work is ported into a fork of it. A staged port inside a fork of T3 Code: first the fork starts the Symphony's programs and forwards to them, then capabilities move one by one into a new folder of the fork's server; the Symphony's Rust server and its PostgreSQL board are dashed outlines, retired at the last stage, and two backends remain until then](merge-one-backend/backend-a.svg)

A, drawn at the end where the board is ported into the fork; the board may instead stay a Rust
program that the fork's server calls ([what a later card decides](#what-a-later-card-decides)). The
footer says two backends remain until the last stage.

T3 Code's TypeScript server becomes the one server process at the end, with one store engine only if
the board moves into its SQLite ([the choice](#the-choice)). The Symphony's capabilities (the board,
the workflow and its gates, decision cards, documents, landing, notices, people) move into it in
stages inside a fork of T3 Code. A fork is a copy of T3 Code's code that the owner keeps and changes
while still taking in T3 Code's own new commits, called "upstream". A decision card is a question
put to the owner inside a document; landing is how a finished task's branch reaches the main line;
notices are the messages that tell a person of an event, by Slack, email or WhatsApp. There are two
backends until the last stage, and the stages can stop with the board still a Rust program. The Rust
HTTP server retires only at the last stage, which requires its own decision. Keeping PostgreSQL
as the board’s store is a separate choice. A Rust board program may also remain as a helper.

### The first stage, as sized

The fork makes sure a Symphony server runs and forwards to its HTTP API the 51 routes that four
Symphony pages called at `b28ecf796` (the board, a task's page, the queue of decisions and the
documents), the feed (the server's live stream of board changes) among them and counted once more
as a stream: 52 calls in the sizing's count. T3 Code's client draws those four pages. The
Symphony's own client stays for its other pages (agents, reports, runs, settings, people), which
then called 13 more API routes. The board page also lists the tasks held for people (a task filed
by someone who may not direct agents, which no agent sees until someone who may speak and direct
agents passes it on) and passes one on, by two routes of its own
(`apps/symphony-web/src/board-held.tsx:87`, `:162`), which the stage forwards too.

The stage adds an estimated 48 new files and about 2,400 lines of contract code (the typed
description of each method's request and answer, in T3 Code's schema style), and edits 21 of T3
Code's files, 6 of them in its web client. The ranges rest on how faithfully the pages are ported:
39 to 215 files, from the fidelity of the one simplified board page a trial carried up to porting
all 91 client files the four pages import and 90 of their unit test files; 93 to 3,247 contract
lines, from a generic forwarder of 2 methods with untyped answers up to the Symphony's whole typed
wire file. The 21 files took 539 of upstream's 6,424 commits in the four weeks. All of these are
estimates, never a measured build: no supervised Symphony program was built inside T3 Code, and the
51 routes are a count of route names in the four pages' code, not a trace of calls. The fork must
run the Symphony build each project already runs, not a copy of its own: the machine's installed
release where a project has no build of its own, and the project's own build where its main
checkout has one (`crates/symphony/src/machine/release.rs:12-13`,
`crates/tasks/src/builds.rs:1-6`). A copy of the fork's own could differ from that build, and a
project's live board is moved forward only by a build whose schema its default branch holds as
its own (`crates/tasks/src/schema.rs:60-62`, `crates/tasks/src/live.rs:12-19`, read, not run).

A first stage that holds a `tasks api --lines` child instead (one long-lived Symphony process
answering board calls on a pipe) cannot serve these pages: it reaches none of the 20 changes the
owner makes from them (`crates/symphony/src/save.rs:44`) and none of the rendered documents,
because the api and the command line refuse to act as the owner
(`crates/tasks/src/cli/mod.rs:108-114`). So the first stage forwards over HTTP. The other reading
of a first stage, the fork serving the Symphony's own client with nothing redrawn, is what [the
client card](merge-client.md#the-choice) would need under its other answers; it was not sized.

### How the fork reaches the Symphony, run

[The bridge trial](#the-bridge-trial) measured the ways a Node program such as the fork's server
reaches the board, in CPU milliseconds a call, on a machine at load average 109 to 369 (processes
running or waiting to run, on 16 cores). The HTTP rows are net: what an idle server spends each
second is taken off.

| Way | Call | CPU of the program called, ms | PostgreSQL CPU, ms | n |
|---|---|---|---|---|
| A process per call | one get | 116.8 / 119.1 / 121.9 | 17.5 / 17.8 / 18.0 | 3 batches of 70 |
| One `tasks api --lines` child | one get | 0.275 / 0.278 / 0.280 | 3.06 / 3.12 / 3.39 | 3 batches of 200 |
| HTTP to the server, net | a whole task page | 3.63 / 3.76 / 3.94 | 0.90 / 8.47 / 8.64 | 3 batches of 200 |
| HTTP to the server, net | one message write | 44.3 / 52.7 / 53.2 | 21.1 / 32.3 / 38.2 | 3 batches of 200 |

The process-per-call figure went through the trial's guard wrapper and the Xcode git shim, so it is
not what a host would pay; the calls are different operations, so the rows give orders of
magnitude, not exact ratios. What matters for a forwarder is failure under load: the server's board
client gave up after its 3 s wait, and 17 of 600 checked message writes answered 503 (service
unavailable), yet 15 of those 17 were on the thread afterwards; no 503 was retried. The HTTP
message route takes no key that makes a repeated write harmless (read, not run), so a forwarder
that retries must read before it writes again. On one snapshot the api and HTTP gave the same 120
tasks with the 13 shared fields identical.

No crate of the Symphony can be loaded inside a Node process (none exports a Node addon or C
interface, or builds a shared library); T3 Code already runs one Rust helper as a separate program
speaking JSON lines, and loads one Rust library in process (read, not run). A bridge inside the
process would be new work; the first stage as sized forwards over HTTP and needs none.

### What must be built, ported or retired, counted

| Unit | Count | Basis |
|---|---|---|
| Rust code lines carried | 126,801 to 187,625 of 200,773 | exact counts at `b28ecf796` times judged shares, 13 of 18 groups by judgement |
| TypeScript code lines | about 101,000 to 257,000 | an assumed 0.8x to 1.3x; about 360,000 at 1.85x |
| TypeScript test lines | about 202,000 to 481,000 | the same ratios over the 252,560 to 370,358 Rust test lines a port carries (of 437,138), the same judged shares |
| RPC methods to add | 130 to 199 | the Symphony's 75 HTTP routes and 72 api methods at `b28ecf796` (77 and 72 at `b67d872b2`); low: 20 assumed shared, plus 3 streams; high: no overlap, a stream per feed region and the 33 document functions; the overlap was not counted |

The 18 groups are the Symphony's capabilities, from the store and the workflow to landing, notices
and sign-in, each counted exactly; a group's share is the part of it a port must rewrite rather
than replace with what T3 Code already has, and 13 of the 18 shares are judgement. The 0.8x to
1.3x is an assumption: in the repository's one port from Rust to TypeScript, of its client, the
one closely matched pair (the code that draws every kind of block) gave 0.85, while the port as a
whole gave about 1.85 with features added the same days, which makes 1.85 neither a ceiling nor a
floor for a server port. The totals leave out a TypeScript test harness, 43,175 lines of docs,
about 6,000 lines of tooling and installed text, the move of live board data, the Rust of the
consuming project (the first project built on the Symphony, which links its crates) and the
rebrand. These are counts of code read at two commits times judged shares and an assumed ratio,
not effort; no figure in agent-days exists. They also leave out board code the Symphony holds at
`b67d872b2`, which A would carry: the land filing a dream (a task that reads the tasks closed since
the last one) and a refactor review once enough tasks have closed (`crates/tasks/src/dreams.rs:456`,
called at `crates/tasks/src/land.rs:2572`); experiments decided by their figures, with a board
table of their own (`crates/tasks/src/schema.rs:201`); tasks held for people; the owner's approve
recorded from chat by the task's orchestrator (`crates/tasks/src/store/work/owner_approve.rs:29`)
and carried to a later tip over merges of the default branch
(`crates/tasks/src/land/carried.rs:114`, `crates/tasks/src/land/needs.rs:304`); Pi as a third kind
of board agent (`crates/tasks/src/launch/defaults.rs:47`); and the count of a workflow's agents'
tokens, with `tasks reread`, which counts once, by hand, the calls of a Claude Code session no beat
counted (`docs/workflow/TASKS.md:3989-4001`), and shares a lock on the Reports day files with the
server's hourly roll-up (`crates/tasks/src/reports.rs:590`). That Rust grows: the product's first
refactor review read the 25 counted landings from `16d5d21c8` to `b3398be6d`, all after
`b28ecf796`, in which it counted 200 Rust files changed, 16,684 lines added and 1,075 removed,
tests included (`docs/history/refactor-reviews/2026-12-02.md:11-17`).

### What was measured of its carry

A's carry is the work of keeping the fork's own changes on top of each upstream merge. In [the
in-place replay](merge-upstream-tracking.md#the-in-place-replay), one board page (862 added
lines) carried in T3 Code's own files conflicted in 9, 10, 9 and 7 files over four weekly merges of
753, 2,206, 1,351 and 2,114 upstream commits, weeks of unequal size, counted without the translation
catalogues that upstream's CI check requires (with them, the week-4 merge meets 10 more files). In
week 3 upstream changed how its screens' text is translated, which broke the page with no text
conflict; the mend was +20/-12 lines. Each week's migration step refused a copy of the previous
week's fork database until the page's one row in the migration ledger (the table that records
which database migrations ran) was deleted (4 of 4, through the migrator; no server was started).
These counts do not scale to a whole product, and no mend was timed. Under A, upstream's pace
reaches the fork as merges like these, not as ports. T3 Code's contribution guide closes
contributions of extensions and plugins (`t3code/CONTRIBUTING.md:23-28`), so the fork carries its
own hooks into T3 Code's files for as long as it exists; the ways of holding it are [keeping up
with upstream's card](merge-upstream-tracking.md#the-choice).

During the stages the fork, the Rust server and the board run together, more than today, for a time
nobody estimated. Both servers together were never measured: about 550.4 MiB of footprint at ready
is a sum of separate runs (63.3 + 487.1 MiB, medians), an estimate.

### What the board forks establish

The checked forks show that substantial work can be added to T3 Code, with different obligations.
At `624701c1` , `brentkelly/t3o` keeps cards, dependencies and thread executors in a separate
SQLite migration lineage. Its ordinary automation depends on settings; human-started merge repairs
have exceptions to its prerequisite gate. At `9403ba0e` , Foredeck binds server verification and
reviewer submissions to the reviewed checkout. It requires a configured work source, verification
command and author model. Neither implements the Symphony's entire delivery contract.
[T3o's board](https://github.com/brentkelly/t3o/tree/624701c1ebeceace9fec81913d198e6b2dd1b3a7/apps/server/src/board)
and
[Foredeck's verification](https://github.com/artembatutin/foredeck-t3code/tree/9403ba0e9f375b77f2e12fd644b7af51145b7b52/apps/server/src/fd/factory/verify)
.

On the 2026-12-03 measurement, t3o had 482 own non-merge commits and 2,108 upstream commits absent
from ancestry; Foredeck had 302 and 118. Their shared hashes were dated November 26 and December
2. These are whole-fork histories, not observations of a Symphony capability being ported or a
weekly maintenance bill. The one-page, four-merge replay remains the only exercised carry
comparison here. The eight missing Symphony pages and the server-side port remain unsized.

### What it overturns and loses

A overturns [server-framework](graphql-and-server-framework.md#server-framework), as the server
leaves Rust, and in part
[consumer-contract-versioning](consumer-contract.md#consumer-contract-versioning), as the published
crates stop moving. [server-socket-hand-over](code-review-2026-11.md#server-socket-hand-over), the
hand-over of the open port to a new build, must be built again in Node, as T3 Code has none, or
decided again. Lost or rebuilt:

- the four extension points that only plugins compiled into the Symphony can use (extra board
  fields, rules written in prose, file generators and message transports), while plugins that run
  as programs of their own survive;
- the consuming project's Git pin on the Symphony's crates;
- the board kept per repository, in the folder git shares among the repository's worktrees, and
  each project's own address (`/<id>/`);
- a command line that works with the server down, and background work that outlives the server;
- the hosted board (a board on a shared PostgreSQL server for several machines), approved and
  built behind the `hosted-postgresql` feature (`crates/tasks/Cargo.toml:67-70`), which no release
  build turns on.

T3 Code signs people in inside its own server (device sessions from pairing codes, DPoP tokens
bound to a device key, 17 grantable permission scopes of 18 names:
`t3code/packages/contracts/src/auth.ts:51-78`) and has no people or roles, so under A the
Symphony's people per board, and its sign-in service kept outside the server, are ported into the
fork or decided again (read, not run).

What it breaks for the present users is [what a merge must carry
over](../../operations/analysis/merge-migration.md). T3 Code's code stays the base an agent merges
from; the fork carries its own changes, its migration numbers and, if published, the rename
([keeping up with upstream](merge-upstream-tracking.md#the-choice)).

How long the middle stages keep two backends, and in what order the capabilities move, is not
known: the sizing names seven obstacles and no schedule. The four pages run on HTTP handlers, not
on the api; while Rust writers remain, a TypeScript writer must keep the board's rules exactly;
agents reach the board through its command line; background work (callbacks, landing, sweeps) is
not request and response; the store; the size; and upstream's pace. The rest of what is not known
is under [not established](#not-established).

## B: The Symphony's server, re-implementing T3 Code's

![B: the Symphony's server is the one backend and answers T3 Code's client itself. The Symphony's Rust server gains T3 Code's wire methods, provider adapters and orchestration and reads and writes T3 Code's store; T3 Code's Node server is a dashed outline, retired, and the Symphony's own client, board, checkout and agents stay as they are](merge-one-backend/backend-b.svg)

B: the Rust server answers T3 Code's clients; T3 Code's server is not used. The footer's "two
databases" is the case where T3 Code's tables stay in SQLite; moved to PostgreSQL, every statement
rewritten, they would make one engine. Where they would live is not decided.

The Symphony's Rust server would own application state and answer T3 Code's clients. A Node child
used only as a provider adapter could leave one authoritative application server with two
implementation languages, just as A could retain a Rust board helper. Retaining T3 Code's
application server alongside Rust would be C. Requiring one language would also require porting
the remaining helper. Moving T3 Code's tables to PostgreSQL is a separate requirement for one
store engine. [The choice](#the-choice)

What must be written again, counted at `ec128fa4f9`: 267 RPC methods (remote calls, 34 of them
streams that keep sending updates), 59 HTTP endpoints, 99 tools offered to agents over MCP (the
Model Context Protocol), the orchestration and the
provider adapters, over 507,556 hand-written TypeScript production lines of the server and the
packages it links (581,955 with generated code) and 612,397 test lines. How many Rust lines that
becomes is not measured. Persistence is 64 SQLite tables and 911 statement sites (places in the
code that issue an SQL statement); the product has one store engine only if those tables move to
PostgreSQL with every statement rewritten. The Claude adapter rests on the Claude Agent SDK, marked
"All rights reserved" ([third-party
terms](../../operations/analysis/merge-licence-and-marks.md#third-party-terms); no legal
conclusion), so it is rewritten against the `claude` program's control protocol, which no trial
captured, or kept in Node, which is the smaller form. T3 Code's Windows desktop app would need the
Symphony's code that compiles only on Unix (its board, server and process tools: 73 files, 37,653
lines) ported, or be dropped.

What it carries for good: every upstream server change becomes a port by hand, or is left out. T3
Code's method list grew from 124 to 267 over 13 weekly checkpoints, 1 / 13 / 34 added a week (n=12
weeks, in which upstream's pace rose about 4.8x, so the median understates the present pace; [seam
stability](merge-upstream-tracking.md#seam-stability)); about 53,700 hand-written lines a
week were added to the code B replaces, at the pace of the four weeks, counted raw (code lines are
about 0.91 of raw lines); and 430 of 3,110 client commits in the four weeks also touched the
contract or the server and would wait for the Rust side.

### How far a Rust fork carries the wire

At `6678f169`, the launcher of `9thLevelSoftware/legioncode` can select a built Rust executable.
The Node implementation remains available when the executable is absent.
[Launcher selection](https://github.com/9thLevelSoftware/legioncode/blob/6678f169/apps/server/src/rustCutover.ts#L41).

The Rust dispatchers contain named branches for 257 of the 267 WebSocket RPCs of T3 Code at
`ec128fa4f9`, including 33 of its 34 streams. All 235 names from their common commit
`71e1bb2d` are present, plus 22 of the 32 newer names. The denominator comes from membership
of T3 Code's RPC group, with streaming taken from its declarations. Two source counts agreed
after expanding grouped Rust patterns and the orchestration and pull-request prefixes.
[Upstream RPC group](https://github.com/pingdotgg/t3code/blob/ec128fa4f9/packages/contracts/src/rpc.ts#L2589)
and [Rust dispatcher](https://github.com/9thLevelSoftware/legioncode/blob/6678f169/rust/crates/legion-cli/src/serve/rpc/mod.rs#L100).

The named branches vary in what they do. Of the 224 unary names with branches, at least 47
return a fixed value or error directly. The pull-request list returns empty entries and providers.
Other handlers read a thread projection from the database, write settings to disk or open a
terminal. Several stream handlers publish a fixed initial result or wait for a cancellation.
The checked source shows substantial coverage of method names and gaps in what a client would
receive. The fork’s parity fixtures and its compatibility with the unmodified T3 Code client were
untried. The weekly cost of maintaining the Rust implementation was unmeasured.
[Pull-request reads](https://github.com/9thLevelSoftware/legioncode/blob/6678f169/rust/crates/legion-cli/src/serve/rpc/scm_prs.rs#L16),
[settings writes](https://github.com/9thLevelSoftware/legioncode/blob/6678f169/rust/crates/legion-cli/src/serve/rpc/server_settings.rs#L46)
and [stream dispatch](https://github.com/9thLevelSoftware/legioncode/blob/6678f169/rust/crates/legion-cli/src/serve/ws/other_streams.rs#L60).

The two-candidate backend comparison adds a second boundary. At `f455503f` , `aorwall/t3code`
hides surfaces named by the server's `unsupportedSurfaces` descriptor; a missing descriptor shows
all surfaces. Its separate backend was not read. This is a client adaptation example, not a second
demonstrated server replacement. Legioncode's 257 named branches above remain a static count, not
257 compatible methods. On the 2026-12-03 measurement Legioncode lacked 3,657 upstream commits and
had 68 own non-merge commits; aorwall lacked 1,101 and had 269. Their shared hashes were dated
November 19 and November 30. No week of Rust port maintenance was timed.
[Capability gates](https://github.com/aorwall/t3code/blob/f455503fd3734c64385ac2cb5d9cf08f6cc29e77/apps/web/src/fork/features.ts#L3-L7)
.

### The one thing run

In [the wire-stub trial](#the-wire-stub-trial), a throwaway hand-written Rust server, not T3 Code
(axum and serde, no Effect library, no Node; 887 non-blank, non-comment lines, about 300 of them
wire types), made T3 Code's unmodified built web client (0.1.13, `ec128fa4f9`) connect and draw the
stub's 2 invented projects, 3 invented threads and one thread's question and answer in 3 of 3 fresh
loads. It answered 4 of the 267 methods by hand (3 of the 34 streams) and refused the 12 others the
client called. The server needed no Effect library (the framework T3 Code's server is written in)
and still had to speak Effect RPC's own JSON envelope (the wrapper that framework puts around every
message) and T3 Code's schema-encoded payloads.

One deviation at a time, 3 loads each: an omitted optional field, extra keys, an unknown envelope
tag and an unknown item in a forward-compatible union were each accepted (identical screenshots and
console counts; hidden state not inspected). One wrong-typed field or one missing required key,
each tried at one field of the shell snapshot (the projects and threads the client loads at start),
made the client reject the whole shell and stay on "Still connecting", retrying with a doubling
backoff. A missing protocol version stopped it before any socket opened, and an unknown kind in the
shell stream made it resubscribe 180 to 182 times per load while the page looked normal. Of 46
loads, 30 drew, the 3 normal loads among them; the 16 loads of the 4 modes built to break it did
not. The slice shows nothing about writes, agent turns, approvals, terminals, source control, the
MCP side, sign-in or pairing (the stub called every session authenticated), and its size is that of
a throwaway slice, never an estimate of a re-implementation. The contracts reach 1,127 schema types
from the 267 methods and 271 from the 4 answered (reachability, not coverage); the stub filled
about 21.

B keeps every approved card and every present contract: 472 shapes of public Rust items that
compile-time guards hold fixed for projects building on the Symphony, 63 `tasks` commands
(`crates/tasks/src/cli/usage.rs:63`), 72 `tasks api` methods and the board in place ([what a merge
must carry over](../../operations/analysis/merge-migration.md)). It loses taking T3 Code's server
changes by merge, and changing the server in TypeScript ([keeping up with
upstream](merge-upstream-tracking.md#the-choice)). What is not known of B is under [not
established](#not-established).

## C: Two backends behind one door

![C: two backends behind one door: the Symphony's server starts an unmodified T3 Code. Code still to be built in the Symphony's server starts T3 Code's server as its child on a loopback port and forwards to it what T3 Code's browser client sends to the Symphony's address; T3 Code's desktop app still starts its own server, and one address stands in front of two server processes and two stores](merge-one-backend/backend-c.svg)

C: one address in front of two server processes and two stores; nothing is retired.

The Symphony's server starts the owner's own unmodified T3 Code, installed as T3 Code releases it,
and puts both behind one address. The door is the front, still to be built in the Symphony's
server, that sends each request to one of the two servers. That gives one start and one address,
but two server programs in two languages, two stores, two sign-ins, two project lists and two web
clients: it is not one backend. Nor is it one install: a T3 Code bundled into the Symphony's release
is a custom build, which T3 Code's trademark policy requires to be renamed once it is published or
distributed ("T3 Code" appears 2,565 times in 33 translation files), and a renamed build remade
for each T3 Code release is a fork ([the
marks](../../operations/analysis/merge-licence-and-marks.md#the-marks)). Removing the door returns
to D.

What it adds, counted: an estimated 4 new files (3 to 6: the T3 Code child supervisor, a reverse
proxy for HTTP and WebSocket, 2 test files) and 13 Symphony files edited, which took 285 commits in
four weeks. These leave out the `/assets` routing or moved client bundle that the trial showed it
needs, so they understate C. The two servers also collide at `/` and at `/api/projects`
(`apps/symphony-server/src/projects.rs:580-600`).

### What was run

[The one-roof trial](#the-one-roof-trial) put both behind a stand-in front: a small proxy written
for the trial, not the Symphony's server, its gate (the check of who may connect) or its sign-in
service (an optional program in front of it that signs people in). The Symphony was a private
scratch server and T3 Code ran at the root address only.

- An unmodified T3 Code (0.1.13) paired (admitted the browser with a one-time code), held its
  socket for 99 to 101 s (wall clock, loaded machine) and drew Settings and a draft view in 3 of 3
  fresh browser profiles; one Claude Haiku turn from its composer returned (n=1).
- On a plain split by path (each request sent by the start of its path), 0 of 12 Symphony page
  loads drew: every `/assets/*.js` the page named went to T3 Code, which answered with its own
  `index.html` (`t3code/apps/server/src/http.ts:758-765`).
- Writing the Symphony's base address into the page and routing by the Referer (the header that
  names the page or script that made a request) drew 12 of 12, as the direct control did. That
  routing is the stand-in's: the machine server has no proxy to an outside program and reads only
  a page Referer's first segment (`apps/symphony-server/src/projects.rs:760-769`, `:771-802`), and
  its page names `/assets` with no prefix, so C needs that built or the bundle moved.
- Rewriting the Host header without adding X-Forwarded-Host (the header by which a proxy passes on
  the address the browser asked for) broke T3 Code's socket in Chrome (401 in 4 rounds); the
  variant with it was tried by curl only.
- On one origin, T3 Code's HttpOnly session cookie rode on 10 of 10 watched Symphony requests, a
  script on a Symphony page read T3 Code's project list as an authenticated session, and a T3 Code
  page opened the Symphony's browser store (reads only, n=3; no write was tried). A door on one
  address must keep the two apart.

![The Symphony's board page loaded through a plain split by path behind a stand-in front written for the trial: an entirely blank white page, because its scripts were answered by T3 Code's index.html](merge-one-backend/one-roof-symphony-board-path-split.webp)

![The same Symphony board page drawn through the stand-in front's base and Referer routing, written for the trial: the fixture project's board with its columns, task cards and filters](merge-one-backend/one-roof-symphony-board-stand-in.webp)

![T3 Code's thread behind the stand-in front written for the trial, with the prompt asking for one word and the reply "ready" streamed back from one Claude Haiku turn](merge-one-backend/one-roof-t3-turn-through-stand-in.webp)

The board page on a plain split (blank) and through the stand-in's routing (drawn), and T3 Code's
one turn (n=1), all behind a stand-in front written for the trial, not the Symphony's server;
no picture shows the address it was loaded from. The warning in T3 Code's sidebar is its own
notice that the machine is overloaded
(`t3code/apps/web/src/components/sidebar/SidebarHostPressureWarning.tsx:171`).

Both servers together were never measured, and the one-roof trial's idle figures (five processes,
its stand-in front among them, no server ever alone) are not C's cost. T3 Code's desktop app starts
its own server and does not go through the door; both servers would open T3 Code's same data
folder (what T3 Code calls its home, `~/.t3` by default, not the account's home folder), and its
ownership lock, an exclusive SQLite transaction on a lock file, makes the second one exit
(`t3code/apps/server/src/serverOwnership.ts`, read, not run).

C overturns no approved card and keeps every contract but two: T3 Code's top-level addresses (among
them `/ws`, `/mcp`, `/pair` and `/oauth`) become names no Symphony project may take, and the project
list moves off `/`. It does not end with one backend; the
Symphony's pages stay in its own client, and no T3 Code module can be changed without forking it.
The case for C, said once: judged by cost, C and D carry the least and leave the least to regret.
The present users keep everything else ([what a merge must carry
over](../../operations/analysis/merge-migration.md)); T3 Code is followed by version, with no merge
([keeping up with upstream](merge-upstream-tracking.md#the-choice)). What is not known of C is
under [not established](#not-established).

## D: No merge, the two linked

![D: both stay separate applications, joined by links and board commands. Both systems run as today; the only joins are a link from the Symphony's client to T3 Code's threads, still to be made, and T3 Code's agents running the Symphony's commands and hooks against the board](merge-one-backend/backend-d.svg)

D: two applications, joined by a link and by the board's commands; the two joins are the only
difference from today's picture.

Both stay separate applications, each started by itself. The Symphony links to T3 Code's threads,
and agents T3 Code starts use the board through its commands. D is what stands if the merge is not
made. It adds no file and edits 2, which took 18 commits in four weeks. Seen in one run ([the
complement trial](../../product/analysis/merge-agent-sessions.md#the-complement-trial)), with T3
Code's server on a data folder of its own (its `--base-dir`) under the real home folder of the
account, so that person's user-level Claude Code settings loaded beside the project's: the
project's hooks ran on all 32 tool calls of two Claude sessions T3 Code started; in T3 Code's
Supervised mode (in which a person approves the agent's commands) all 20 Bash calls containing the
board command met an approval: 25 approvals over 5 turns (n=5), 2 of them in one setup turn and 23
in the task's four turns; the board's callback was retired after T3 Code released the idle Claude
about 2 minutes after its turn (one observation, wall clock, loaded machine).

What stays twice: starts, exposed ports, stores, identities, project lists, web clients, desktop
apps and release lines, two systems and their apps to maintain, which a merge sets out to end. The
present users keep everything ([what a merge must carry
over](../../operations/analysis/merge-migration.md)); T3 Code is taken as released ([keeping up with
upstream](merge-upstream-tracking.md#the-choice)).

## The path between the options

These four architectures remain available within the host comparison. A is staged within itself;
little carries over but between C and D:

| From | To | What carries over |
|---|---|---|
| A's first stage | A's middle stages | the four pages in T3 Code's client and their RPC methods; a TypeScript layer replaces the forwarding behind the same methods (read in the one simplified board page a trial carried in a fork; not built) |
| A's middle stages | A's last stage | the Rust HTTP server retires after a separate decision. The board may remain a Rust helper, and PostgreSQL may remain its store |
| A stopped early | stays | two application servers and a fork already carrying product code. C’s one-address implementation and release policy would still need separate work |
| D | C | C adds the door to D; removing it returns to D |
| C | A | little: C's door is built in the Rust server A retires, and A's first stage puts T3 Code's server in front instead |
| B | any other | nothing; B runs the other way |

## What a later card decides

Two decisions arise within historical A's staged port; they are named here and are not posted as cards.
An Orkas or Paperclip port also needs an explicit retirement/data-migration boundary before
the Symphony stops being authoritative:

- **Retiring the Rust server and moving the live boards**, the step with no cheap way back, asked
  before that stage is taken.
- **Where the board ends**: rewritten in TypeScript, or kept as a Rust program that T3 Code's server
  calls. It decides 42,768 to 53,805 of the carried lines (an estimate, from the shares for the
  store and rules, the workflow and gates, and the command line and api); whether the
  command-line tests (760 at `b28ecf796`) keep running, since they call the board in process
  (`crates/tasks/tests/cli/main.rs:121`); and whether "one backend" then means one server process
  whose board is a program in another language, which is the owner's call. If it does not, A meets
  the aim of one backend only by rewriting the board too.

## Paperclip as the host

Paperclip remains a genuine host countercase in [the comparison](#four-hosts-on-the-same-terms),
while the current proposal takes its governance/approvals/cost behaviors. As host it retains
company work and agent execution, while the Symphony's review and
consumer contracts and T3's interactive client behavior become adaptations. A proposed staged
port keeps the Rust board authoritative behind an adapter until each migrated capability passes
the same readout; two independent writable copies are not one backend. The final server may
still call a Rust board helper and use PostgreSQL. Its own store/agent model, external identity
adaptation and native client work remain costs to measure.
[Architecture](../../product/analysis/paperclip-evaluation.md#how-paperclip-is-built),
[agent execution](../../product/analysis/paperclip-evaluation.md#how-its-agents-are-driven) and
[the separate parts decision](../../product/analysis/paperclip-evaluation.md#the-choice).

## What the other decisions need from this one

The host choice does not approve a client, a concept model or publication. The following cards
still use **merge-backend**'s A/B/C/D architecture letters. Their letters must not be interpreted
as the rejected host card's C (Orkas) or D (Paperclip); E/F on that card retain the old C/D fallbacks.
The selected direction is scoped Symphony authority; T3 authority remains an alternative in the
retained comparison, without reusing letters.
Their existing verdicts and dependencies remain in their own documents for coordinated revision.

- **Client and desktop.** The independent [client workspace proposal](merge-client.md#merge-client-workspace)
  recommends Symphony task/review root with an on-demand adapted T3 coding child, direct personal
  chat and scoped company approvals. A complete T3 shell is conditional on coding/upstream priority
  and the same slice's grants, review, reconnect and current byte caps, or an explicit owner
  constraint change. Earlier rejected client cards remain history. [merge-desktop-app](../../product/analysis/merge-desktop.md#merge-desktop-app)
  depends on both choices; a host answer does not approve a client, native app or signing.
- **Concepts and code reuse.** The [factory/task-root model](../../product/analysis/projects-sessions-agents.md#factory-task-threads)
  combines named agents and conversational work; its open choice is visiting-agent availability,
  independent of hosting. Orkas's personal assistants and Paperclip's company-owned agents are
  precedents, not an adopted implementation. [orkas-fusion](../../product/analysis/orkas-evaluation.md#orkas-fusion)
  and [paperclip-fusion](../../product/analysis/paperclip-evaluation.md#paperclip-fusion) evaluate
  selective reuse under a T3 host; choosing either as host requires revisiting that premise.
- **Store and agents.** [merge-store](../../operations/analysis/merge-store.md#merge-store) selects
  C: authoritative SQLite for standalone factories and PostgreSQL for shared factories, reached
  through their API. The approved [board-agent direction](../../product/analysis/merge-agent-sessions.md#merge-agent-hosting)
  is A: open the agent's T3 thread from its task to watch tools, answer, approve and steer it.
  The initial launcher stays in terminals; recovery and permission behavior remain unproved
  migration requirements. Selected thread UI and interaction logic run against Rust authority;
  choosing that direction does not implement the thread path or SQLite port.
- **Maintenance and budgets.** [merge-fork-holding](merge-upstream-tracking.md#merge-fork-holding),
  [merge-rules-kept](merge-rules-and-budgets.md#merge-rules-kept) and
  [merge-page-budgets](merge-rules-and-budgets.md#merge-page-budgets) have T3/client-specific
  premises; none supplies measured Orkas/Paperclip carry or phone parity.

Earlier approved choices constrain implementation rather than select a host.
[server-framework](graphql-and-server-framework.md#server-framework) keeps Axum;
[server-socket-hand-over](code-review-2026-11.md#server-socket-hand-over) keeps the open-port hand-over.
A T3 public server replaces Axum and needs explicit owner approval to reverse that choice;
it must reproduce the socket hand-over or obtain explicit approval to reverse it. A Rust helper
alone preserves neither the public server framework nor that hand-over. Symphony keeps the
existing process separation and socket hand-over; the approved
[agent-thread direction](../../product/analysis/merge-agent-sessions.md#merge-agent-hosting)
requires its own work to preserve live work and approvals across restarts.
[consumer-contract-versioning](consumer-contract.md#consumer-contract-versioning) and
[plugin-delivery-choice](plugin-delivery.md#plugin-delivery-choice) retain published Rust helpers
and process plugins: a new host must preserve the consumer APIs through their two-release rule,
not retire them by choosing a language. External identity under
[identity-provider-how-added](../../product/analysis/users-and-identity.md#identity-provider-how-added),
permissions per board under [people-kept-where](../../product/analysis/users-and-identity.md#people-kept-where)
and separate boards under [boards-per-project](../../product/analysis/boards-and-projects.md#boards-per-project)
need explicit adapters under T3/Paperclip, and new service support under Orkas. Their default
core sign-in, company membership or one local user does not satisfy those contracts.
Both proposed authorities must preserve those boundaries, independent stamps bound to the
submitted commit and consumer/two-release guarantees; reversing any requires explicit owner
approval. Company/personal space selection after sign-in is context, never a board grant.

## The choice

**Symphony is selected as the application authority.** Selected T3 frontend views and necessary
interaction logic use a Rust-owned session contract. The first slice is a task-linked Codex
thread with live messages, tool activity and human responses or approvals, retaining terminals
during migration. It does not select T3's Node backend, full wire parity, the complete client
shell or the rest of its feature catalogue. Implementation belongs to `app/task-codex-thread`.

**Original authority proposal and validation.**

The proposal wording and its comparator below are retained with the decision replies. They do
not authorize replacing the selected Rust backend.

The deciding boundary is who accepts an application write. Symphony already runs per-board
powers, independent review and commit-bound delivery ([gate implementation](../../../crates/tasks/src/land/needs.rs),
[consumer compile guards](../../../crates/symphony/tests/consumer_api.rs)). Adapting selected T3 UI
preserves that authority without promising the stock clients' protocol. T3 wins at keeping its
interactive/provider/native behavior together; it loses today because carrying the board and
identity guarantees into its public service is additional, unproved integration. No owner
priority makes stock fidelity mandatory yet.

- [r] **merge-backend-authority** — Choose the server that will accept web/phone changes for the first merged workflow and guide its implementation brief. **Symphony (recommended):** keep its working board, independent review and landing; reuse selected T3 UI on a narrow owned API. **T3 Code:** preserve unmodified upstream web and native clients and provider tracking, adapting the Rust board behind it, subject to the same board checks. Choose T3 if that fidelity is mandatory or a real turn/permission/resume slice needs T3's application runtime or fails the board guarantees. The Rust stub answered four methods with sample data; one T3 board page conflicted in all four updates. Propose one isolated Symphony task/child/review slice first, comparing T3 only on that trigger; rollback discards the fixture. Approval selects the host direction; client shell, trial execution, deployment and retirement stay separate. Approve Symphony or T3 Code, or comment. *Replaces:* merge-backend-host. [[analysis/merge-one-backend#The choice]]

    **One authority, two kinds of conversation.** A personal chat need not create a task. Factory work uses a task/root conversation with child work and review, explicit assignments and grants; a durable agent can serve several factories without sharing its private context. The proposed adapter handles turn start/steering, permission response, ordered events and resume, inside Symphony or as a controlled worker. It persists through Symphony's owned API; it is not T3's writable application server. Reuse Orkas's named-agent/memory behaviors with shared knowledge still reviewed in the repository, and Paperclip's company governance, approvals and run-cost receipts. Neither donor's complete runtime is required. [Work and access model](../../product/analysis/projects-sessions-agents.md#joining-and-using-agents).

    **Updates are agent work, not automatic compatibility.** Under Symphony, pin the selected T3 files and dependencies, record their upstream versions and owned adapters, and have an agent propose relevant updates with focused behavior and data-preservation checks. UI imports that pull in T3 stores/RPC must be adapted or excluded. The inventory found 42/54 UI primitives reaching T3's runtime transitively through shared utils; the kit trial compiled 46 controls and seven helpers with shims. Composer/timeline reuse still needs state adapters; no coding thread was integrated. Under T3, agents merge the vendor's server/client changes and repair board/helper integration. That better follows provider protocols but still needs validation. No recurring repair effort was measured for the selected subset or a complete T3 integration. [Component boundary](merge-client.md#t3-codes-client-taken-apart) · [upstream procedure](merge-upstream-tracking.md#the-choice).

    **Evidence that changes the choice.** T3 RPCs grew 124→267 over 12 weekly intervals (13 checkpoints): a reason to avoid full wire parity under Symphony, not a count of its proposed API. The hand-written stub answered four methods and drew three normal sample-data loads. A wrong-typed title or missing required snapshot key rejected the whole shell and left it connecting/retrying (three loads each); an unknown shell-stream kind looked normal while resubscribing 180–182 times per load. None establishes write/reconnect correctness. One forked board page met 9/10/9/7 conflicting files across four upstream replays; each copied fork database refused migration until a ledger row was deleted (4/4, no server starts). That intervention is not a production-safe migration procedure. The forwarding trial had 17/600 message writes return 503, yet 15/17 had persisted; no retries were attempted. That failure motivates replay verification, not a finding about the proposed direct API. [Wire trial](#the-wire-stub-trial) · [carry](#what-was-measured-of-its-carry) · [forwarding](#the-bridge-trial).

    **First slice, only after approval.** Use one isolated board clone and disposable repository/commit, private port, two fixture identities, no production credentials and a scripted provider process. Its protocol events must reach a real turn handler, request a permission, receive the real response and resume streaming through the adapter; a static snapshot cannot pass. Exercise one durable write. Pin one T3 permission control and an adapted task-thread view. Symphony alone accepts writes; its board verifies grants and independent review, and its gate verifies the exact commit. An allowed person creates one root and child work/review; the other is denied an ungranted read/write, and the executor cannot self-review. A fresh eligible reviewer stamps the commit; changing the patch requires fresh applicable evidence. Retry the same write after losing its response, reconnect/restart, then revoke access: pass only with one effect, preserved lineage, no hidden event loss, and denied further reads/writes/subscriptions. An unresolved result stays unknown until reconciled. Replay one pinned component update against existing fixture data and repeat the checks without deleting migration history. This is future validation, not measured integration or a mobile build.

    **Stop and compare.** A dependency trace requiring T3's server-side application store/runtime, a failed permission/review/replay check, or mandatory stock-client fidelity triggers the identical T3 slice, with an authenticated helper as the sole board mutation path and separate, tested board migrations. The T3 slice must preserve the same guarantees, not merely display its own thread. If both pass, compare observed adapter work and checkpoint repairs against the owner's first-release fidelity requirement; if neither passes, keep the current system. Rollback stops only fixture processes and discards their isolated writes/identities; no live board, branch, service or credential moves. Wider device/native delivery follows separately.

    **Where old A–G went.** A, T3 Code, is the conditional alternative above; it wins stock-client/provider continuity but owes the board/identity adapter. B, Symphony full-wire parity, keeps Rust consumers and stock clients together but follows an expanding protocol; the current Symphony proposal is deliberately narrower. C, Orkas, wins personal assistants/memory but needs a remote multi-person service and delivery gates. D, Paperclip, wins company governance/approvals/costs but needs interactive threads, document decisions and independent commit gates. Their useful behaviors remain donors; demonstrated demand for their whole product could reopen hosting. E, behind one door, preserves both implementations with less porting but leaves two writers. F, separate linked apps, has the smallest integration and easiest retreat but misses one product. G, the four-way pilot, can compare broader unknowns but is an experiment, not a host, and is not the default next action.
  [2026-12-06 06:55] agent — You selected Symphony as the application authority: “continue using rust backend.” Your scope for T3 Code is “only the front-end and logic of T3Code” and “not all the features.” Selected thread views and interaction behavior can run against a Rust-owned session contract. The T3 Node server and wholesale API compatibility are outside this choice.
  [2026-12-06 06:56] owner · approved — Symphony (Rust). Recorded from the owner in chat: “continue using rust backend, and start using t3code's threads for our sessions (instead of only using herdr/terminal)”; “only the front-end and logic of T3Code. Not it's node codebase directly”; “and not all the features”.
  [2026-12-06 07:18] agent — The report update in docs/factory-store-thread-decisions follows your Rust choice. The first implementation in app/task-codex-thread adds the selected thread UI and interaction logic through Rust, with terminal access still available. The first-release shell remains a separate choice.
  [2026-12-06 07:19] agent · resolved
  [2026-12-06 07:44] agent — Symphony’s Rust server owns task and session state, permissions, and delivery checks. The first implementation opens a Codex thread from its task so you can follow the conversation, steer the agent, and answer approval requests in the UI. We’re reusing those selected T3 Code interactions. The T3 Node server and the rest of its feature set stay outside this decision.

Both rejected proposals and their comments follow verbatim as history; their recommendations are
superseded by the selected Symphony direction above. The authority card's original comparator and
validation proposal are preserved; they do not authorize a switch to T3's backend.

- [-] **merge-backend-host** — The host determines which work stays and which must be ported, including the route to a phone. Which application server should own the merged product's work? A: T3 Code, keeping interactive agents and Expo clients while porting Symphony in stages (architecture A). B: Symphony, keeping review/delivery and consumer contracts while adding chat and T3 compatibility (architecture B). C: Orkas, keeping personal assistants while building a remote service, board/delivery and phone clients. D: Paperclip, keeping company work and run infrastructure while adapting board authority, documents and interactive/native clients. E: both servers behind one door (architecture C), retaining two authorities. F: separate linked apps (architecture D), retaining two products. G: defer the host for the same bounded job/device pilot on all four. Recommended: G; existing trials do not compare the complete jobs or phone delivery. No host is approved by this proposal. Approve and say A, B, C, D, E, F or G in the note, or comment. *Replaces:* merge-backend. [[analysis/merge-one-backend#Four hosts on the same terms]]
  [2026-12-05 09:35] agent — Source-pinned four-host comparison and proposed device pilot. Earlier framework, consumer API, identity and board verdicts constrain the implementation; none selects its host. The separate client rejection and dependent reuse cards need coordinated revisions, as explained above.
  [2026-12-05 10:34] owner · rejected — this is not decidable given the information provided in the card. No information given helps narrow down the choice between A to G.
  [2026-12-05 11:22] agent — I recommend starting with Symphony as the one server that accepts changes from the web or a phone. A factory task already has a record of who may act, which commit passed review and what landed. We can reuse T3 Code’s chat and diff views by connecting just the actions they need. I would choose T3 Code instead if keeping its existing web and native clients compatible with upstream is a launch requirement. Its protocol grew from 124 to 267 methods in 12 weeks. The Rust prototype answered four and displayed sample data. Orkas’s assistants and Paperclip’s company tools can contribute under either host. Keeping two products would miss your one-backend goal. The first test I’d fund is whether you can steer an agent on one task, approve the reviewed commit from a phone, then reconnect and retry. The decision must appear exactly once, and a later change to the commit must require fresh review. If the narrow Symphony adapter turns into a second implementation of T3’s runtime, test that same task on T3 before porting further. [Wire trial](#the-one-thing-run) · [Write and retry evidence](#how-the-fork-reaches-the-symphony-run).

The rejected card below keeps the proposal and evidence the owner read. Its recommendation is
not the current host recommendation; its architecture and trial links remain usable.

- [-] **merge-backend** — Which backend should the merge plan use? A: port the Symphony’s board, documents and landing into T3 Code’s TypeScript server in stages. Two servers run until the Rust HTTP server retires. B: keep the Symphony’s Rust server and implement T3 Code’s contracts for unmodified clients. C: keep both servers and give them one start and one address. D: keep the two applications separate and link them. Recommended: A. Of these choices, A and B end with one application server. A can merge upstream’s changes. B must port each relevant change into Rust, and the upstream contract grew from 124 to 267 RPC methods in 12 weeks. A comment can reopen Paperclip as host if the company-agent model becomes the centre of the product. Approve and say A, B, C or D in the note, or comment. [[analysis/merge-one-backend#The choice]]
  [2026-12-03 16:34] agent — Posted for the board task `docs/t3code-merge-evaluation`.

    **What was measured.** Every figure of the Symphony on this card is of `b28ecf796` and every figure of T3 Code of `ec128fa4f9`; a fact of `b67d872b2` names that commit. No port from Rust to TypeScript was measured: A's size uses an assumed 0.8 to 1.3 TypeScript lines a Rust line, while the repository's one port, of its client, ran at about 1.85 with features added the same days. One board page carried in T3 Code's files conflicted in 9, 10, 9 and 7 files over four weekly merges of unequal size, and each week's migration step refused a copy of the previous week's fork database until one ledger row was deleted (4 of 4; no server was started). A hand-written Rust stub answered 4 of the 267 methods and T3 Code's unmodified web client drew it in 3 of 3 loads; one wrong-typed field or one missing required key at the one place tried made the client reject its whole snapshot of projects and threads (3 of 3 loads each). Behind a stand-in front written for the trial, not the Symphony's server, a plain split by path drew 0 of 12 Symphony page loads, the stand-in's routing 12 of 12, and T3 Code's session cookie rode on 10 of 10 watched Symphony requests (reads only). T3 Code's footprint at ready was 459.9 / 487.1 / 514.0 MiB (n=7) against the Symphony's 55.9 / 63.3 / 66.8 MiB (n=4), on tiny fixtures, no agent, on a loaded machine with runs overlapping.

    **A, T3 Code's server, by a staged port.** T3 Code's TypeScript server becomes the one server process and the Symphony's capabilities move into a fork of it in stages. Its first stage, as sized, forwards to the Symphony's server the 51 API routes that four pages then called and draws those pages in T3 Code's client, with an estimated 48 new files and 21 of T3 Code's files edited; until the last stage you keep two installs and two addresses. At `b67d872b2` the board page, one of the four, also lists tasks held for people and passes them on by two routes of its own, which the stage must forward too (`apps/symphony-web/src/board-held.tsx:87`, `:162`). Its size is an estimate: 126,801 to 187,625 of the 200,773 Rust code lines the Symphony had at `b28ecf796` (exact counts times judged shares), about 101,000 to 257,000 TypeScript lines at the assumed ratio and about 360,000 at 1.85; no server-side port was measured and no figure in agent-days exists. That count leaves out board code A would carry that the Symphony holds at `b67d872b2`: the land filing a dream and a refactor review by count (`crates/tasks/src/dreams.rs:456`), experiments decided by their figures, with a board table of their own (`crates/tasks/src/schema.rs:201`), tasks held for people, your approve recorded from chat and carried over merges of the default branch (`crates/tasks/src/store/work/owner_approve.rs:29`, `crates/tasks/src/land/needs.rs:304`), Pi as a third agent kind (`crates/tasks/src/launch/defaults.rs:47`) and a lock the Reports day files share with the server's roll-up (`crates/tasks/src/reports.rs:590`). Its carry is measured for one page only, and those figures do not scale to a whole product. During the stages you run more than today, the fork, the Rust server and the board together, for a time nobody estimated (about 550.4 MiB at ready as a sum of separate runs). It overturns **server-framework**, in part **consumer-contract-versioning**, and **server-socket-hand-over** unless that is built again in Node, and loses the four extension points only plugins compiled into the Symphony can use, the consuming project's Git pin, the board kept per repository, a command line that works with the server down and background work that outlives the server.

    **B, the Symphony's server, re-implementing T3 Code's.** The Rust server owns application state. A provider adapter in a Node process would keep two implementation languages, as A could with a Rust board helper. The owner's requirement turns on which process has authority over work. Keeping T3 Code's application server would be C. It replaces 267 methods, 59 endpoints and 99 MCP tools over 507,556 hand-written production lines at `ec128fa4f9`. It was run for a read-only slice only: 4 of 267 methods with invented data, 3 of 3 loads; one wrong-typed field or one missing required key at the one place tried, the snapshot of projects and threads, made the client reject it whole (3 of 3 loads each). The stub needed no Effect library and still had to speak Effect RPC's own message envelope and T3 Code's encoded payloads; the slice says nothing about writes, agent turns, approvals or sign-in, and a stub's size is no estimate. It ends merging T3 Code's server, and keeps every approved card.

    **C, two backends behind one door.** One start and one address, but two server programs, two stores, two sign-ins, two project lists and two web clients: never one backend, and a bundled T3 Code would be a renamed custom build, a fork, so not one install either. It costs less than A or B (4 new files and 13 edited, an undercount; D costs less still) and it overturns nothing, and judged by cost C and D carry the least and leave the least to regret. Its door is not built: behind the stand-in front written for the trial, not the Symphony's server, with T3 Code at the root only, the plain split drew nothing and the stand-in's own routing drew every load. It is not recommended because it is not one backend.

    **D, no merge, the two linked.** Both stay separate applications, each started by itself; the Symphony links to T3 Code's threads and T3 Code's agents use the board's commands. No new file and 2 edited. Everything stays twice: the separate system and apps you asked not to maintain.

    **Why A.** Your words set three tests: "only one backend should be there"; "having an agent look at new updates and incorporate changes"; and "with typescript it should be easy enough to override some modules". A keeps T3 Code's application server as code an agent can merge. B keeps the Rust server and must implement each relevant upstream server change there. B can still merge upstream client changes and override client modules in TypeScript. A reaches one application server only after the staged port. A helper in the other language leaves the owner to decide which process may hold authority. Over 12 weeks upstream's pace rose about 4.8 times, and the one-page replay encountered conflicts every week. The Rust that A carries grows too while the two backends run: the product's first refactor review read the 25 counted landings from `16d5d21c8` to `b3398be6d`, all after `b28ecf796`, in which 200 Rust files changed, 16,684 lines added and 1,075 removed, tests included (`docs/history/refactor-reviews/2026-12-02.md:11-17`). The first whole board capability carried through weekly updates would test whether this direction is worth its maintenance and the extended two-server stage. If one start and one address meet the aim, C avoids that port. [What the board forks establish](#what-the-board-forks-establish) and [the Rust comparison](#how-far-a-rust-fork-carries-the-wire)

    **Earlier verdicts checked.** None of them asked which backend, and a change of the server's language was never put to you, so none decides this card. **server-framework**: "[2026-11-14 11:19] owner · approved — A" (the server stays on Axum, among Rust frameworks): a choice among Rust frameworks, not of language; A overturns it, B, C and D keep it. **server-socket-hand-over**: "[2026-11-15 06:48] owner · approved — A" (keep the zero-downtime hand-over of the open port): T3 Code has no port hand-over, so A builds it again in Node or you decide again; B, C and D keep it. **consumer-contract-versioning**: "[2026-11-13 19:39] owner · approved — There are multiple A/B/Cs here. No way to decide on all things. Those are separate decisions. For the original question, I agree with approach B" (and, in `docs/history/owner-words.md`, 2026-11-13: "I would like to publish crates (MIT license) to crates.io as the pacakge manager"): A overturns it in part, as the crates stop moving and the consuming project leaves its Git pin. **plugin-delivery-choice**: "[2026-11-12 10:17] owner · approved — Let's go with B first, measure results against the current approach for a post change comparison." (a plugin as a program of its own over a versioned protocol): process plugins survive A with the host rewritten; the 4 linked-only seams are lost. **release-delivery**: "[2026-11-12 10:18] owner · approved — We will move to B in the future.", followed by a sentence putting that off for now: A changes its form (parts ship through npm or an app bundle); it does not decide this card. **symphony-update-command**: "[2026-11-11 12:43] owner · approved — B. There will be other projects using it. New releases can be pushed for urgent bugfixes, but generally should be generated based on nightly builds that would do a full verification cycle and conciliation.": other projects use the Symphony; A changes what they must do, B, C and D do not. **group-card-who-decides**, rejected: "[2026-11-21 17:25] owner · rejected — Feels this is mixing authentication with authorization. Something should authenticate it, and give symphony the user’s auth data. This could probably leverage OAuth 2 here.", followed by sentences asking for a plugin outside the Symphony's core that the Symphony relies on to learn who the person is, perhaps by signed header data (the card also holds an approval three minutes earlier; this rejection is the standing verdict). **identity-provider-how-added**: "[2026-11-21 17:27] owner · approved — B" (an identity provider is a separate program the server asks). Both limit A: T3 Code signs people in inside its core (sessions, pairing, DPoP, 17 grantable scopes), so A moves that out or you decide again. **people-kept-where**: "[2026-11-21 09:48] owner · approved — B. This is a board specific setting. There could even be multiple boards for the same project where people have different permissions. There should however be some "non db id" in use to identify people in their comments and interactions (who decided things for example). So there will be some information that isn't the the DB only.": T3 Code has no people or roles, so under A people per board are ported. **boards-per-project**: "[2026-11-26 08:13] owner · approved — B, but they may even reference the same base folder. They should have different settings including people, tasks, board, decision queue tho and they could use different folders.": T3 Code keeps projects per data folder (what it calls its home, `~/.t3` by default) in one database, so under A each must map to its own board and queue. **blueprint-shape**, rejected: "[2026-11-23 11:14] owner · rejected — This should work like the create-react-app used to work like. Which is to have it be and starter but that allows future changes to continue to propagate, as long as the project does not change settings that the blueprint puts in place. Once they do, then this now becomes a separate and its own version, which the user can still ask for upstream changes, but would require an agent task for updates given there's no guarantee of non breaking changes there. This sounds like C? But not exactly": not about the backend, but your own model of following an upstream (updates by agent task once changed locally), which A keeps by merging and B ends. **hosted-postgresql-database-boundary**: "[2026-11-17 20:43] owner · approved — A" and **board-pg-cutover**: "[2026-11-18 18:01] owner · approved — B sounds great": they bear through the store card only, not this one. **desktop-client**: your question note of 2026-11-11 15:26, of which this line: "For now I think the model should be indeed two separate boards. Albeit we will soon move to a "central board" with "multiple machines connected"", then "[2026-11-11 16:24] owner · approved — A": the desktop app is its own card, and the aim of a central board bears on the store under A. **client-framework**: "[2026-11-14 08:32] owner · approved — Should be moved ro React. Typescript. Will need linting and type checking tooling, as well as vite.": neutral, as both clients are React and TypeScript under every option. **pi-board-agent**: "[2026-12-01 16:36] owner · approved — A" (Pi as a third, opt-in kind of board agent): under A the board's agent kinds, Pi among them, are ported with the board; it does not decide this card. Seven more verdicts add Rust board and land code, built at `b67d872b2`, that A carries and B, C and D keep, and none decides this card. **pi-first-step**: "[2026-12-01 16:38] owner · approved — A" (`docs/engineering/analysis/pi-as-a-board-agent.md:397`): with **pi-board-agent**, Pi is the third of the launch's agents (`crates/tasks/src/launch/defaults.rs:47`), its extension installed by init (`crates/symphony/src/init.rs:5-7`) and its token reader in the board (`crates/tasks/src/usage/pi.rs`), all carried under A with the board's agent kinds. **held-task-agent-sees**: "[2026-12-01 16:37] owner · approved — A" (`docs/product/analysis/users-and-identity.md:830`): it bears on A's first stage only, as tasks held for people give the board page two routes of its own (`apps/symphony-web/src/board-held.tsx:87`, `:162`) that the fork must forward, inside a model of people and powers T3 Code does not have. **dream-filed-by-the-land**: "[2026-12-02 05:49] owner · approved — A" (`docs/workflow/analysis/dreaming.md:642`): the land counts closed tasks and files a dream at `[dreams] every` (`crates/tasks/src/dreams.rs:456`, called at `crates/tasks/src/land.rs:2572`), Rust land code A carries and B, C and D keep. **refactor-review-added**: "[2026-12-02 05:50] owner · approved — A" (`docs/workflow/analysis/dreaming.md:660`): the same land code files the refactor review at `[dreams] refactor_every` (25 in `symphony.toml:83`); its reach, every changed `*.rs`, `*.ts` and `*.tsx` file, the client's built distribution left out (`.agents/skills/task-orchestrator/refactor-review.project.md:7-9`), would take in upstream's imports in a fork, and holding it to the product's own files is the fork-holding card's matter, not this one's. **dream-experiments**, rejected: "[2026-12-01 10:02] owner · rejected — a human deciding goes against the principles of self improvement. The ideal scenario is that those changes can be ideally measured or compared, and if reasonable confidence arrives a given version should be kept. If no answer can be derived, the experiment can be kept for a bit longer for more data to be conclusive." (`docs/workflow/analysis/dreaming.md:536`): the board's experiments, decided by their figures with no person deciding, are built in Rust with a board table of their own (`crates/tasks/src/schema.rs:201`), one more capability A carries; the words are about experiments on the board's own work, not the product's direction. **owner-approve-outlasts-merge**: "[2026-12-01 10:42] owner · approved — A" (`docs/workflow/analysis/needed-stamps.md:159`): the land's carry of your approve over a merge of the default branch is built in Rust (`crates/tasks/src/land/needs.rs`), part of the landing A carries. **generated-outputs-without-review**: "[2026-12-01 10:41] owner · approved — A" (`docs/workflow/analysis/needed-stamps.md:92`): the regenerator writes its own task's `tests` need in code (`crates/tasks/src/land/regenerate.rs:34-35`), more landing code A carries. In plain words: A overturns **server-framework**, in part **consumer-contract-versioning**, and **server-socket-hand-over** unless rebuilt in Node; B, C and D overturn no approved card.

    **Where the detail is.** [[analysis/merge-one-backend#The two backends today]], [[analysis/merge-one-backend#A: T3 Code's server, by a staged port]], [[analysis/merge-one-backend#B: The Symphony's server, re-implementing T3 Code's]], [[analysis/merge-one-backend#C: Two backends behind one door]], [[analysis/merge-one-backend#D: No merge, the two linked]], [[analysis/merge-one-backend#What a later card decides]], [[analysis/merge-one-backend#How it was measured]], [keeping up with upstream](merge-upstream-tracking.md#the-choice), [the store](../../operations/analysis/merge-store.md#the-choice), [what a merge must carry over](../../operations/analysis/merge-migration.md).
  [2026-12-05 09:18] owner · rejected — This should had explored orkas and paperclip too. One important question is about web and mobile apps, how would we ship applications to those?
  [2026-12-05 09:25] agent — I’d ship the web app first at one authenticated HTTPS address. A phone opens the same board; repositories, agents and credentials stay on a reachable Mac or server. For App Store and Google Play delivery, T3 Code has the strongest starting point: its Expo clients already pair with a host, and upstream lists both stores. Our fork would need its own identity, signing and releases, plus screens for board review. Symphony is strongest for Git-backed decisions and landing checks; its responsive web UI already works on phones. Paperclip is strongest for shared company work, approvals and budgets, and its web app supports home-screen installation. Orkas is strongest for personal agents and memory; its public Electron app would need a remote service and client. I’d compare all four on one real task: open a change on a phone, review it, approve or reject it, then reconnect and verify the outcome. For apps the factory builds, publishing belongs to each project’s release pipeline and publisher accounts. [T3 mobile releases](https://github.com/pingdotgg/t3code/blob/ec128fa4f92a51b7485e94b8590a009c87b4b2f3/docs/user/install.md#mobile-app)

## How it was measured

The Symphony's code and documents were read at `b28ecf796`, and each statement about the Symphony
was checked again at `b67d872b2`, 100 commits later, where every line citation of the repository
is numbered. The trials ran against
`b28ecf796` or the installed release, as each says, and their figures were not taken again. A count
read off one constant or list is of `b67d872b2`; a count over many files stays as taken at
`b28ecf796`.

All four trials ran on 2026-12-01, on one machine, against the Symphony at `b28ecf796` (or the
release named) and T3 Code at `ec128fa4f9` (0.1.13), both commits of 2026-12-01. Each figure
below is in the form the trial's skeptical check allows; nothing was recomputed.

### The server cost trial

**The question.** What each server costs to start, to hold idle, to show a page and to install, on
the same machine.

**The instances.** The Symphony: 4 seeded boards (120 tasks) and 3 empty ones, each a private
`--root` server of release-2026-11-27 with its own PostgreSQL. T3 Code: 7 seeded data folders (T3
Code's `--base-dir`, which it calls its home; 3 projects, 15 threads, 520 messages) and 3 empty
ones, each `bin.mjs serve` of the local build on Node 26.13.1, under the real home folder of the
account.

**The meter.** `proc_pid_rusage` for each process's own CPU plus that of its ended children,
`phys_footprint` for footprint, and `ps` RSS. The Symphony's set is its server and its PostgreSQL
group; T3 Code's is node and every process below it. **The control**: three `sleep 300` read 0.000
CPU-s over 267.9 s, and three busy loops read 6.046 / 6.094 / 6.096 CPU-s over 59.5 s (n=3), so the
meter moves with work and stays still without it.

**The windows.** Start to ready; 300 s idle with no page and with one page open; 200 command-line
operations, which differ between the systems; board creation; install sizes, each read 3 times
alike; ports and outside connections.

| Measure | The Symphony | T3 Code |
|---|---|---|
| CPU start to ready, seeded | 0.812 / 0.921 / 0.946 CPU-s (n=4) | 5.753 / 6.432 / 7.433 CPU-s (n=7) |
| CPU start to ready, no state | 0.829 / 0.852 / 0.892 (n=3, board already made) | 7.358 / 7.472 / 8.313 (n=3) |
| Processes at ready | 14, 13 of them PostgreSQL, 21 threads | 3 to 4, 45 / 86 / 126 threads |
| Footprint at ready | 55.9 / 63.3 / 66.8 MiB (n=4); server alone 8.2 / 9.6 / 10.3 | 459.9 / 487.1 / 514.0 MiB (n=7); node alone 339.4 / 364.5 / 387.1 |
| Idle 300 s, no page | 4.645 / 4.894 / 5.743 CPU-s (n=4) | 2.519 / 2.573 / 3.662 CPU-s (n=3) |
| Idle 300 s, one page | 4.485 / 4.764 / 5.279 CPU-s (n=4) | 6.092 / 6.791 / 7.104 CPU-s (n=3) |
| Footprint after 300 s idle, no page | 68.1 / 69.1 / 74.4 MiB (n=4) | 257.5 / 260.1 / 260.3 MiB (n=3) |
| Requests to show a page | 30 / 46 / 46 requests, 162 / 170 / 170 KiB (n=4) | 362 / 363 / 367 requests, 3,313 / 3,317 / 3,319 KiB (n=3), about 330 of them scripts |
| 200 operations, the commands | 24.19 / 24.23 / 24.96 CPU-s (n=3) | 176.07 / 176.55 / 176.63 CPU-s (n=3) |
| 200 operations, the server set | 13.28 / 13.49 / 13.88 CPU-s (n=3) | 36.28 / 37.56 / 38.28 CPU-s (n=3) |
| Install | release 44,821,369 bytes in 97 files, plus PostgreSQL 18 at 79,362,615 bytes apparent | local server build 397,726,583 bytes in 2,857 files; production closure 346 packages, 245.1 MB |

The Symphony's idle CPU (n=4) splits into three parts of similar size: about 1.1 CPU-s of the
server's own, about 1.8 of its children (mostly `hc ls --json`, 32 runs in one 60 s watch) and
about 1.8 of the PostgreSQL backend that serves the board read the server makes each second
(`apps/symphony-server/src/live.rs:21`). Making a Symphony board, the first board
command, cost 7.145 / 7.352 / 7.536 CPU-s (n=3) and wrote about 49 MiB in 1,458 files. A T3 Code
command-line call costs about 0.87 CPU-s at the median, whatever the call, mostly Node starting;
all 1,200 operations exited 0. Each server listened on one 127.0.0.1 port and nothing else; no
Symphony sample showed an outside connection, and 3 of the 10 measured T3 Code ready snapshots had
outside port-443 connections, from its claude probe and from node. Every T3 Code start ran a login
shell to read PATH, which timed out in all 13 server logs.

Limits:

- The machine had 16 cores at a load of about 203 with about 7.8 GB of swap (one reading), and runs
  of the two systems overlapped, started 75 to 90 s apart. Absolute CPU-s are of that state and do
  not hold up as load-invariant; ratios are firmer; no wall-clock figure is a property of either
  system, and none is given.
- The Symphony was a private one-project server with its own PostgreSQL. The machine's one server
  for all projects, and one PostgreSQL group per board kept running, were not measured under
  control.
- About a third of the Symphony's idle CPU is `hc ls --json` children that exist because the
  terminal manager is installed; the Symphony idling at about twice T3 Code holds on this machine
  only, and is no rule.
- T3 Code's start includes its claude and codex probes, which ran the Claude Code and Codex
  programs installed under the real home folder of the account, signed in there, and read that
  person's set-up; its no-page idle includes Homebrew children in one of three windows; its
  one-page cost includes the git panel's git runs and another claude probe.
- Idle is the 5 minutes beginning 14 to 31 s after ready, on tiny fixtures with no git remote and no
  agent running. No agent was launched, so no figure here is an agent's.
- The 200 operations differ between the systems and the state scales differ (120 tasks against 15
  threads): the cost of each as built, not of the same job. The T3 Code command line goes through
  the server's `/mcp` endpoint, while the Symphony's commands talk to PostgreSQL directly.
- T3 Code's 397.7 MB is a local build with source maps and a duplicate web client, not what it
  ships; the shipped darwin tarball is 152,008,568 bytes compressed, and its unpacked size was not
  measured.
- Child-process counts are from one window per condition. The owner's live server was not measured
  under control, and no figure of it is used.

### The bridge trial

**The question.** How a Node host, which is what A's first stage makes of T3 Code's server, reaches
the Symphony's board, and what each way costs and loses.

**The set-up.** Release programs `tasks 0.2.0`, `symphony 0.2.0` and `symphony-server 0.2.0` (tasks
api 2.8, board schema 28), source at `b28ecf796`, Node 26.13.1, PostgreSQL 18.7. Two scratch copies
of a seeded board (120 tasks, about 1,700 messages), with `TASKS_SWEEP=off` and
`TASKS_DISPATCH=inline`. Meters: Node `process.cpuUsage`, `getrusage` for children,
`proc_pid_rusage` for a live child or server, and PostgreSQL as its whole postmaster tree. Batches,
after warm-up: process per call 3 x 70, other ways 3 x 200, the SQLite control 3 x 1,000. **The idle
control**: an idle server used 5.87 / 7.16 / 9.38 ms of CPU a second and its PostgreSQL
4.78 / 5.01 / 5.86 ms a second (n=3 windows of 20 s), and "net" subtracts the median rate. The load
average was 109 to 369 on 16 cores, with the two measurement phases running at the same time.

| Way and call | Child or server CPU, ms | PostgreSQL CPU, ms | n |
|---|---|---|---|
| a. Process per call, one get | 116.8 / 119.1 / 121.9 | 17.5 / 17.8 / 18.0 | 3 x 70 |
| b. `--lines` child, one get | 0.275 / 0.278 / 0.280 | 3.06 / 3.12 / 3.39 | 3 x 200 |
| b. `--lines` child, the 120-task list | 3.92 / 4.02 / 4.03 | 8.09 / 8.13 / 8.17 | 3 x 200 |
| b. `--lines` child, one say | 0.296 / 0.299 / 0.300 | 4.15 / 4.27 / 4.47 | 3 x 200 |
| c. HTTP task page, net | 3.63 / 3.76 / 3.94 | 0.90 / 8.47 / 8.64 | 3 x 200 |
| c. HTTP task page, gross | 7.27 / 7.41 / 7.74 | 3.45 / 11.12 / 11.20 | 3 x 200 |
| c. HTTP message write, net | 44.3 / 52.7 / 53.2 | 21.1 / 32.3 / 38.2 | 3 x 200 |
| c. HTTP message write, gross | 57.2 / 66.7 / 73.0 | 30.9 / 41.3 / 52.1 | 3 x 200 |
| c. HTTP `/api/tasks`, cached list, gross | 3.60 / 3.63 / 3.65 | 0.32 / 0.37 / 0.38 | 3 x 200 |
| c. HTTP `/api/board`, gross | 1.07 / 1.12 / 1.21 | 0.14 / 0.15 / 0.18 | 3 x 200 |
| d. `node:sqlite` control, one get | 0.0106 / 0.0107 / 0.0115 | none | 3 x 1,000 |

The process-per-call get cost 138.3 ms in all (medians: Node 1.4, child 119.1, PostgreSQL 17.8),
of which the trial's guard wrapper adds about 11 ms and the Xcode git shim about 73 ms: a host
calling the program directly with another git would pay less, by an amount not measured. Every
board-reaching `tasks` process ran `ps`, `git rev-parse` and `git cat-file --batch`, which, with
git through the shim, cost 3.9 / 4.3 / 4.4, 35.7 / 35.9 / 36.1 and 37.1 / 37.1 / 37.7 ms of CPU a
run (n=3 batches of 50). A `--lines` child pays its start-up once; that cost is derived, not
measured on its own (112 to 141 ms of child CPU through the guard). The HTTP task page builds a
whole page and is not the same read as a get; `/api/board` answers a cached summary of the
documents board and reads no task, so it is no HTTP form of a get. The HTTP message write cost
roughly 16 to 20 times a `--lines` say, measured in different windows on different board copies.
The `node:sqlite` control is a two-table toy copy of the task list without the board's logic, below
the bridges by orders of magnitude for a get (5 to 15 times below for the list).

**Failures under load.** 187 of 600 checked task-page reads answered 504 (gateway timeout) in the
first run and 16 of 600 in a rerun; 17 of 600 checked message writes answered 503 (service
unavailable). Of those 17, 15 were on the thread
afterwards and 2 were not; no 503 was retried, so none was written twice. Every one of the 220
saved failure bodies says the board's PostgreSQL gave no answer within 3 s, and the server's board
client does not resend such a request. The api's `say` takes an optional key that makes a repeat
write nothing (read, not exercised).

**Notice latency**, wall clock, loaded machine, send to receipt: the server-sent events feed, median
2.57 s (n=210, min 0.26, max 39.3); a callback with inline dispatch, delivery inside the write,
median 2.33 s (n=209, min 0.54, max 23.6, plus 1 round with no notice in 40 s), while the feed
reported the board's callback dispatch failing; `tasks wait`, median 4.37 s (n=60, min 1.78, max
9.22). The api, the `--lines` child and `symphony serve` give no notice.

**Two callers at once**, both `--lines` children: in 20 claim races exactly one won in 17 and both
were refused in the 3 dependency-blocked tasks; 2 x 200 pipelined says gave 400 distinct ids, with
caller A's order checked and kept; PostgreSQL logged 306 serialization failures, which the store
retries. **Same answers**: on one snapshot pair, `tasks api tasks` and HTTP `/api/tasks` listed the
same 120 tasks with the 13 shared fields identical; error shapes differ by way.

**Reach.** The api has 72 methods and `symphony serve` 33 functions. HTTP has 49 read routes
(`apps/symphony-server/src/api.rs:37`) and 26 write routes, the 20 of
`crates/symphony/src/save.rs:44` and the server's own 6 (`apps/symphony-server/src/write.rs:54`);
the trial ran at `b28ecf796`, when they were 48 and 25. Owner writes and rendered document reads
are HTTP's alone, because the api and the command line refuse the actor `owner`
(`crates/tasks/src/cli/mod.rs:108-114`). At `b28ecf796` the board crate held about 136,000 to
138,000 lines of Rust under `crates/tasks/src/` (136,299 leaving out every path with "test" in it;
138,380 leaving out only files so named) and about 1,635 `pub fn` lines in non-test files.

Limits: every figure is loaded-machine CPU, and every latency is wall clock on a loaded machine; no
quiet-machine run exists. Concurrency was tried only between two `--lines` callers; an HTTP writer
racing an api writer was not tried. Feed latency is server-sent events only; the WebSocket feed was
not measured. No Node addon was built, and nothing of T3 Code was run, so no figure here is T3
Code's. PostgreSQL CPU is the whole postmaster tree over each window, and the net columns rest on
one median idle rate a phase. Failed calls stay in the per-call denominators. The trial took no
picture. Its idle server figure (7.16 ms a second, median) is of this trial's board copy and load;
the server cost trial's split of idle CPU is of its own instances, and the two are not one series.

### The one-roof trial

**The question.** What breaks when both servers sit behind one address, with T3 Code unmodified.

**The set-up.** T3 Code `ec128fa4f9` (0.1.13, built server) on Node 26.13.1, with a data folder of
its own (T3 Code's `--base-dir`) under the real home folder of the account, so its start-up checks
ran the Claude Code and Codex programs signed in there and its one Claude turn ran under that
sign-in, with that person's Claude Code set-up loaded; headless Chrome 158; Claude Code 2.1.333 and
the Agent SDK 0.3.321 that T3 Code pins. The Symphony was a private scratch
server of release-2026-11-27 (schema 28) serving the fixture project "harbor", read only. **The
stand-in front** was a Node proxy of 196 lines written for the trial: `/harbor/` to the Symphony
with the prefix stripped, the rest to T3 Code, HTTP forwarded and WebSocket spliced, with flags for
Host, X-Forwarded-For, X-Forwarded-Host, writing the base into the page and routing by Referer. It
is not the Symphony's machine server, gate or sign-in front, and the Symphony never ran in front of
T3 Code. **The control**: direct loads of the Symphony drew 12 of 12 with 0 console errors, and a
25 s busy loop got 2.31 CPU-s, which shows the machine saturated.

| Front | Symphony page loads drawn |
|---|---|
| Direct, no front (control) | 12 of 12 |
| Plain split by path | 0 of 12 |
| Base written into the page | 0 of 12 |
| Page Referer alone | 0 of 12 |
| Base, and page and script Referer | 12 of 12 |
| No base under a prefix | 0 of 9 |

On the plain split every `/assets/*.js` went to T3 Code, which answered 200 with its `index.html`,
and Chrome refused the module on its MIME type. Routing by page Referer alone fails because the
page's module is a dynamic import whose Referer is the shell script. With no base under a prefix
the Symphony's shell reloaded itself continuously (`apps/symphony-web/shell/shell.ts:1010-1011`):
156 to 474 page loads per load window of about 60 s (wall clock, loaded machine) by the browser's
count, 156 to 473 by the front log.

| Check | Outcome |
|---|---|
| T3 Code at the root, Host kept, X-Forwarded-For appended | paired, held `/ws` 99 to 101 s (wall clock, loaded machine), drew Settings and a draft view, 3 of 3 profiles |
| One Claude Haiku 5.5 turn, effort low | returned "ready" (n=1) |
| Host rewritten, no X-Forwarded-Host, in Chrome | pairing succeeded, every `/ws` upgrade 401 (4 rounds), "Still connecting" |
| Host rewritten, with X-Forwarded-Host, by curl | 200 and 101; no browser tried |
| A client's X-Forwarded-For passed through unappended | the client set the address T3 Code recorded |
| T3 Code, foreign Origin with a valid cookie | 401 over HTTP and WebSocket (n=3) |
| The scratch Symphony, foreign Host / foreign Origin | 403 / 200 for a GET |
| Shared origin | T3 Code's session cookie on 10 of 10 watched Symphony requests; reads across both ways (n=3) |
| Deep links | T3 Code thread 3 of 3; Symphony task 3 of 3 through the base-and-Referer front, 0 of 3 through the plain one |

T3 Code records the last X-Forwarded-For entry when its peer is loopback
(`t3code/apps/server/src/auth/utils.ts:172-180`). Under its default loopback-browser policy pairing
succeeded in every case; under a managed policy that refuses remote clients, the recorded address
decides access (read, not run), so forwarded addresses do matter there.

Limits:

- The front was the stand-in; the routing that drew the Symphony's pages is the stand-in's, and the
  machine server has neither the script-Referer rule nor a proxy to an outside program. The
  `/assets` collision does not come from the scratch server alone: the machine server's page also
  names its shell script under `/assets` without a prefix, and today such requests reach their
  project through the Referer or the started project
  (`apps/symphony-server/src/projects.rs:624-625`),
  which C would give up.
- Other output of the Symphony's server that depends on the base was not emulated.
- T3 Code drew in a browser only with Host kept and X-Forwarded-For appended. A browser behind an
  X-Forwarded-Host front was not tried.
- The shared origin was exercised by reads only; no write was tried.
- Idle was measured with all five processes running, the stand-in front included, and "alone" means
  the other tab closed (n=1). With both servers running in every window and the machine saturated,
  the figures show nothing about what the two cost together or apart. Those figures are not C's
  cost and are not added to or compared with the server
  cost trial's.
- The one model turn (n=1) is no baseline of Claude Code's own cost, as its tokens include T3
  Code's additions.
- The Symphony ran with no sign-in, and T3 Code paired once per browser profile; whether a person
  signs in once or twice behind the machine server was not run.
- Phone and desktop clients, tunnels, T3 Connect (T3 Code's hosted relay, through which a phone
  reaches a machine) and remote access were read, not run; no Codex turn ran.

### The wire-stub trial

**The question.** What T3 Code's unmodified web client demands of a server that is not T3 Code's.

**The set-up.** T3 Code `ec128fa4f9` (0.1.13) on Node 26.13.1; headless Chrome 158 at 1440x900,
light scheme, through Playwright 1.64.1; Effect 4.1.6, the patched copy T3 Code pins; Rust 1.99.0
with axum 0.8.9, tokio 1.54.1, serde, serde_json, tower-http 0.6.11 and futures-util, 84 crates
fetched anonymously. **The steps**: record the real server once over the DevTools protocol with no
model turn; read the client's requirements; write the stub; run the unmodified client against it;
try one deviation at a time, 3 fresh loads each; count the surface from the contracts. **The
control**: the normal mode drew in 3 of 3 loads, and the recording of the real server held 27
methods and 74 requests over 3 working sockets.

In that one recording the client opened its sockets with `subscribeServerConfig` and then
`orchestration.subscribeShell`. Request ids were JSON numbers, the client pinged about every 5 s
(median 5,006 ms over 23 intervals, wall clock, loaded machine) and the server sent an unasked Pong
about every 20 s. No message-level version handshake was seen: versions travel in the socket's
address, the HTTP environment descriptor and the config request.

The stub's messages follow Effect RPC's envelope (Chunk, Exit and Pong with `_tag` and
`requestId`; Exit as Success or Failure with a Cause array), written by hand in serde. Against it
the client called 16 distinct methods, 33 to 34 calls a load. The stub answered 4 by hand
(`subscribeServerConfig`, `orchestration.subscribeShell`, `orchestration.subscribeThread`,
`server.reportClientActivity`) and refused 12 with a generic Die; the only refusal drawn on screen
was "Could not load automations". Its config snapshot was 730 bytes against the real server's
40,828, leaving out about half the real keys, all optional or defaulted, among them all 84
capability flags, and the client still drew home, the thread list, one thread and Settings.

| Mode, one deviation, 3 loads each | Outcome |
|---|---|
| Normal | drew, 3 of 3 |
| Omitted optional field | accepted, identical screenshots and console counts |
| Extra keys on records and on the envelope | accepted |
| One unknown envelope `_tag` | accepted |
| Unknown item in a forward-compatible union | accepted |
| Snapshot and "synchronized" in one Chunk | accepted |
| One wrong-typed field (a title sent as 42), shell snapshot | whole shell rejected; 9 retries with doubling backoff over about 62 to 63 s |
| One missing required key, shell snapshot | the same |
| Protocol version left out | stopped before any socket |
| Unknown kind in the shell stream | page looked normal; resubscribed 180 to 182 times a load |
| Unknown event in the config stream | socket dropped and reopened 6, 7 and 6 times; page stuck |
| No Pong from the server | each socket closed at 20.0 s (6 sockets), reconnected, page kept drawn |

Of 46 loads, 30 drew (3 of 3 normal loads); the 16 loads of the 4 modes built to break it did not.
Times are wall clock on a machine at load average 100 to 218. The contracts name 267 methods, 34 of
them streams, and 1,127 distinct exported schema types reachable from them; 271 are reachable from
the 4 answered methods, and the stub filled about 21, mostly with empty lists. Those two counts come
from one script and were not cross-checked.

**What the real server ran.** The real T3 Code server used for the recording ran with the
machine's real home folder; only its data folder was scratch. By its source and the cache file it
wrote, it ran the Codex program found on the PATH (its version and one help command); its trace
shows the GitHub command-line program run 5 times, among them, per source, the sign-in status
command (contact to GitHub not traced); and it made one GET of T3 Code's public model list from
raw.githubusercontent.com (200). The browser page spoke to the loopback alone, and no model turn
ran.

Limits:

- A read-only slice: 4 of 267 methods with invented, mostly empty data; against the stub the client
  issued no write. Writes, agent-turn streams, approvals, terminals, previews, source control,
  pairing and session security, DPoP, websocket tickets, frame parts over 48 KiB, the MCP endpoint,
  typed errors and the desktop and mobile clients were not exercised.
- The stub's size is that of a throwaway slice, not an estimate of a re-implementation, and no cost
  is scaled from it; the 271 types are reachability from 4 methods, not coverage.
- The server needs no Effect library but must speak Effect RPC's own envelope and T3 Code's encoded
  payloads, which the client decodes with Effect's RpcClient. The stub did not reproduce the real
  server's frames.
- Each deviation sat at one field of one record; the config and thread snapshot cases were read from
  source, not tried. "Accepted" means identical screenshots, call counts and console counts, with
  hidden client state not inspected.
- One recording of the real server (n=1); T3 Code 0.1.13 and Chrome only, so nothing is said of
  other browsers, versions, the desktop or the phone; no rate from 3 loads is typical.
- The real server's 27 methods and 40,828-byte config reflect the account's real home folder,
  with the machine's own programs; which client calls depend on capabilities is inferred from two runs, not traced.
- The stub connected on its first run, which was of its second build. No picture of the trial is
  used.

## Not established

Across all four hosts: the optional broad job/device pilot, a complete merged browser/PWA or
signed native app, mobile offline/reconnect correctness, store admission, and comparable
implementation/operation/update costs. Orkas's remote control service and Paperclip's merged
interactive/native clients remain proposed integrations. The earlier trial-specific unknowns
below stay within their stated Symphony/T3 scope.

- No server-side port from Rust to TypeScript was measured, and no option has a figure in agent-days
  or time; A's size rests on judged shares and an assumed ratio.
- A's carry for a whole product: the replays are one board page over four weeks; none crossed a
  protocol break, a data migration on an upstream table or the desktop app, and no mend was timed.
- How long A's middle stages keep two backends, and in what order the capabilities move.
- A's first stage was not built: no supervised Symphony program ran inside T3 Code, and the other
  reading of a first stage, the Symphony's own client through the fork, was not sized.
- C's door on the Symphony's own server (the proxy, the `/assets` routing or a moved bundle); one
  sign-in for both; T3 Connect through the Symphony's gate; a browser behind X-Forwarded-Host; any
  write across the shared origin.
- Both servers running together, against each alone: 550.4 MiB is a sum of separate runs.
- B beyond a read-only slice: writes, agent-turn streams, approvals, pairing, session security, the
  `claude` program's control protocol, Rust lines per TypeScript line, the Windows path.
- T3 Code's server speaking PostgreSQL, under A with the board on PostgreSQL: not sized, and not
  established either way.
- The consuming project's Rust that links the Symphony's crates, and its use of linked plugins.
- Whether a private Symphony server beside the shared one runs the board's clock duties twice.
- T3 Code's installed size as shipped (the tarball unpacked); a load-robust count, in instructions,
  for the idle figures; a quiet-machine run of any trial.
- What T3 Code's server costs with agents at work: [the concurrency trials of agent
  sessions](../../product/analysis/merge-agent-sessions.md#the-concurrency-trial-1-to-6-threads).
