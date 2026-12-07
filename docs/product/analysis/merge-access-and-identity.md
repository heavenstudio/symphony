# Remote access and identity

T3 Code admits paired devices, each acting as the single owner; the Symphony admits named people,
each with powers of their own, so one backend for both must admit both. T3 Code's reach from
anywhere without a VPN or Tailscale rests on the T3 Code project's relay, accounts, hosted web app
and phone push (read, not run). A fork, the owner's own copy of T3 Code, hosts them or goes
without.

Only one test was run the same way on both sides: requests with no credential, sent from the
machine itself. T3 Code answered 401 on its socket and the 4 data or write routes probed; the
Symphony answered every probe but a write naming a foreign origin (run, n=3 each). T3 Code's 17
grantable scopes, or kinds of access, each hold for the whole server; the Symphony's 5 powers are
given per project to a person or group (both read from code). Read from code, the Symphony's gate
(its check of who a request is from) would, as it stands, refuse visitors arriving through T3
Connect, T3 Code's hosted relay for reaching a machine from outside. Both also claim the URL paths
`/` and `/api/projects` (read).

T3 Code was read and run at `ec128fa4f9`. The Symphony was read at commit `b28ecf796` and checked
again at `b67d872b2`, but run from release `fcf4515d4`, whose people and admission code differ;
whether that alters a result was not checked. The page decides nothing itself; its facts bear on
[which program is the front door](../../engineering/analysis/merge-one-backend.md#the-choice) and on
[whether a named agent is a kind of its own beside projects](projects-sessions-agents.md#the-choice).

## The two at a glance

Paths starting with `t3code/` or `paperclip/` refer to those projects. Other paths are this
repository's. In the table, loopback is a request from the machine itself, and the tailnet is
the owner's private Tailscale network. A board is the Symphony's task store, one per project.
A card is a decision put to a person, and a person's queue holds the cards that wait on them.
Upstream is the T3 Code project itself.

| What | T3 Code | The Symphony |
|---|---|---|
| With no credential, from the machine | The web client, a description of the server (its environment descriptor) and the metadata an outside agent (a program calling T3 Code's tools over MCP, the Model Context Protocol) signs in by answer; the socket, `/mcp` and the 4 data or write routes probed answer 401 (run, n=3) | Everything answers: loopback is the person at the machine; of the probes only a write with a foreign `Origin` was refused (run, n=3); a foreign `Host` was refused in the one-roof trial (run, n=3) |
| How a device is admitted | A one-use pairing link, code or QR; a token from the command line; a T3 Connect device key (pairing run, n=3; Connect read) | By address: loopback, or a tailnet node that `tailscale whois` names; nothing to pair (loopback run; tailnet read) |
| How a person is admitted | No person: every paired device is the one owner (read) | A profile with sign-ins, put on a board with powers; a sign-in service signs a header per request (run with a stand-in signer; the shipped service read) |
| The credential and how long it lasts | An HttpOnly cookie of 30 days; an outside agent's token of 30 days (run) | None on loopback or the tailnet; behind a sign-in service a signed header of at most 15 minutes and the service's 12-hour cookie (header rule run; service read) |
| Taking access away | Revoke one session; its open socket closed 266 ms after one click (run, n=1, wall clock, loaded machine) | Take a person off a board or out of a group; their next request is refused, no restart (run, n=3) |
| Kinds of access | 17 grantable scopes (a scope is a named kind of access a session holds), each over the whole server, none per project (counted from code; one narrowed session run) | 5 powers per board, held by a person or through a group (read; read, speak, decide and direct agents run, administer seen only as a page's notice) |
| Several people | None beside the one owner; a guest link, a Labs setting off by default, lets one browser under a name it gives watch one thread for 24 hours and propose messages the owner sends or dismisses, through T3 Connect (read) | People, groups, a queue each, held words (a message on a task, a comment or card message on a document, or a task filed from a page's `+`, from someone who may not direct agents, kept back until someone who may passes it on) (run for a message; comments and held tasks read) |
| Agents as actors | A kind marked on each message (user, agent or system) in a thread, T3 Code's conversation with an agent; an outside agent signs in at one of five levels (Read only run, n=2; the rest read) | A session under a handle (a short name such as `amber-heron`) that it claims and never proves (refusals run; rules read) |
| Reach from beyond the machine, and what is hosted | LAN or tailnet bind, Tailscale Serve, SSH remotes: nothing hosted; T3 Connect: upstream's relay, accounts and hosted app (read) | The tailnet, nothing hosted; or the sign-in service in front, with a Google, GitHub or configured OIDC client and a TLS terminator (read) |
| What is recorded of who did what | Session rows naming the device (run); events and messages carry only a kind (user, agent or system) and a source (read) | Thread and card lines under a person's short name; the commit authored by the checkout's git identity (run, n=1) |

Only the first row was run the same way on both sides; every other row sets a run against a read,
a read against a read, or, for taking access away, two runs that measured different things
([Taking access away](#taking-access-away)).

Paperclip (`7636441c46`) makes a different choice at startup. In `local_trusted` mode on
loopback, each visitor acts as the same local administrator. In authenticated mode the server
records a person's membership and role per company and keeps their read marks per issue
(`paperclip/packages/db/src/schema/company_memberships.ts:17`,
`paperclip/packages/db/src/schema/issue_read_states.ts:19`). In a private instance, the owner,
admin, operator and viewer could perform respectively 20, 18, 17 and 4 of the same 20 actions.
A status change appeared in both people's browsers without a reload in three of three trials.
Both browsers ran on one machine. How this works from separate machines or on a public deployment
remains open. [Paperclip’s two-browser trial](paperclip-evaluation.md#several-people-on-one-instance).

## Shared access in the checked forks

J5code enrolls people and applies their access to T3 device sessions. Yarden's external grant
provider also works on one T3 server. Delegra adds private expert-task access within a Paperclip
company. Shared discussions, exported snapshots and gateways to personal servers answer
different questions. The source readings leave remote concurrent editing and what a losing
editor sees open.
[Access controls, activation and the two Yarden revisions](permissions-and-pipelines.md#added-access-controls-in-forks)
and [shared-instance comparison](orchestration-landscape-forks.md#10-several-people-using-one-instance)

## With no credential, from the machine itself

Both servers were probed by loopback, a request from the machine itself (127.0.0.1), with no
credential, the same requests three times each ([the full tables](#how-it-was-measured)).

| System | Request | Answer (run, n=3, the same each time) |
|---|---|---|
| T3 Code | the web client, `GET /` | 200 |
| T3 Code | `GET /api/auth/session` | 200: not authenticated, the name of the server's admission policy, the session cookie's name |
| T3 Code | `GET /.well-known/t3/environment`, the environment descriptor | 200: environment id, label, OS, server version, 84 capability entries (83 boolean flags and one upload-size object) |
| T3 Code | the MCP sign-in metadata, and client registration | 200, and 201 with a client id |
| T3 Code | the socket `/ws`, `POST /mcp` | 401 |
| T3 Code | the 4 data or write routes probed | 401 |
| The Symphony | the home page, a project's board page, `/api/board`, the event feed | 200 |
| The Symphony | two writes with the server's own `Origin` or none | 400: admitted, refused by validation of the empty body |
| The Symphony | the same write with `Origin: http://other.example.invalid` | 403: "the Host or Origin header does not name this app" |

T3 Code tells any caller that reaches its port without a credential who it is: id, label,
operating system, version and what it can do (seen on loopback; a LAN bind was not tried). Its
policy, `loopback-browser`, is T3 Code's name for a server that listens on this machine alone and
was not started by its desktop app (read,
`t3code/apps/server/src/auth/EnvironmentAuthPolicy.ts:22-27`). An outside agent starts its sign-in
from metadata and a client registration that answer anyone too. No other route was probed; the
controls with a credential are in [Less than full access](#less-than-full-access).

The Symphony takes loopback as the person at the machine, so nothing asks for a credential; this
trial varied only `Origin`. On every route but `/api/front` (where programs on this machine that
start the server ask about it, by loopback's name alone) the code also refuses a `Host` naming
neither this machine nor a signed visitor's origin (read,
`apps/symphony-server/src/projects.rs:533-557`). The one-roof trial sent a foreign `Host` from
loopback and got 403, 3 of 3
([the one-roof trial](../../engineering/analysis/merge-one-backend.md#the-one-roof-trial)).

## Admitting a device or a person

### T3 Code pairs devices

Pairing, by a one-use link or code, turns a browser, phone or program into a trusted device; T3
Code has no table of users, so every paired device is the one owner. A pairing link works once:
200 and a session, then 401 `invalid_credential`, 3 of 3 (run). It lasts 5 minutes by default
(`t3 pair --help`), with no lower bound: the command accepted lifetimes down to 0s (n=1 each;
three of the four rest on one unsaved script's output, [Pairing](#how-it-was-measured)), and
expired links were refused 401, 3 of 3. The browser's credential is one HttpOnly, SameSite=Lax
cookie of 30 days, not Secure over plain http (run, n=3 by HTTP; n=1 in the browser); none of it
is in storage a page's scripts can read, where an analytics device id sits although telemetry was
off (run, n=1). The server keeps pairing codes in plain text, looked up by exact match
(`t3code/apps/server/src/persistence/AuthPairingLinks.ts:242`), so whoever reads its database
reads every code: the trial's held 21, of 12 characters, and how many were still usable was not
recorded.

Settings, Sharing & access lists each paired client with its device, address and scope count, a
dot while connected and a Revoke button, under "Revoke others" and "Create link".

![T3 Code's Settings, Sharing & access seen from one paired browser: network access off, the MCP address, and Authorized clients, 7 clients, the five rows in view (the fifth cut off) showing device, address and "16 scopes" (the two browsers also their OS and browser), with Revoke on every row but the viewer's own](merge-access-and-identity/t3-sharing-access-clients-dark.webp)

Beside pairing, the trial's controls used a token from `t3 auth session issue` (run); an outside
agent signs in over MCP ([Less than full access](#less-than-full-access)); and a device signed in to
the owner's T3 Connect account gets a session T3 Connect mints for it (read, not run,
`t3code/apps/server/src/auth/EnvironmentAuth.ts:63-64`).

### The Symphony admits by address and names people

Loopback is the person at the machine (run). A tailnet address, one on the owner's private
Tailscale network, is admitted only when
`tailscale whois` names a node (a machine) of this tailnet, and whose node it is decides who the
visitor is: a node under the machine's own Tailscale login is the person at the machine, a node
under another login is the person whose profile holds that login, and a tagged node, which
Tailscale places under no person's login, is nobody (read, not run:
`apps/symphony-server/src/gate.rs` module doc and its whois call at 594,
[the server guide](../../../apps/symphony-server/README.md#who-a-request-is-from)).

A signed header is a short-lived signed statement of who a visitor is, added by a sign-in
service in front of the server. It decides alone. With a stand-in Ed25519 signer of the trial's
own, the server admitted valid headers for two made-up people and refused 8 kinds of bad header
(forged, expired, issued ahead, held too long, for another origin, naming Tailscale as the signer,
altered, two in one request) with one 403 body, 24 of 24 (run). Every signed request came from
loopback, where the header overrode loopback; that it decides whatever the address is read, not run
(`apps/symphony-server/src/gate.rs:23-24`). A header lasts at most 900 seconds, 15 minutes
(`crates/symphony/src/signed_in.rs:26`).

People are profiles of the machine, each with sign-ins: `tailscale:LOGIN` for a Tailscale login,
or `SERVICE:SUBJECT`, the service a signed header names and the person's id there. Each project
has a board, the Symphony's task store, and a person's powers are what they may do on it. A
profile is put on a board with powers, of its own or through a group (run on a scratch board, a
copy made for the trial; [TASKS](../../workflow/TASKS.md#people)). The trial's people, mira and
teo, and its group, berthing, are made-up fixtures.

The sign-in service the Symphony ships, `crates/symphony-sign-in`, signs a visitor in with
Google, GitHub or explicitly configured OIDC. The Google/GitHub addresses are compiled in;
OIDC uses pinned issuer discovery. Native apps use its opt-in code and S256 exchange with
factory-scoped credentials ([NATIVE_SIGN_IN](../../operations/NATIVE_SIGN_IN.md)). It
keeps sessions in memory, gives a 12-hour cookie, signs a 5-minute header per request, signs
everyone out when it restarts, and speaks plain HTTP, so an https address needs a TLS
terminator, a program in front that handles the encryption
([SIGN_IN_SERVICE](../../operations/SIGN_IN_SERVICE.md)). The comparison trial read the service
and did not exercise live providers. Running it needed no outside account
([Not established](#not-established)); the merge decision does not turn on it, since the gate
trusts the header, whose check was run.

### Taking access away

On T3 Code, revoking a browser paired on this machine took one click with no confirmation (run,
n=1). Revoking a T3 Connect device, or "Revoke others" with Connect devices present, asks first
only when device approval (a setting that makes a new Connect device wait for a trusted one to
approve it) is off, as by default, and the viewer holds `access:write`, the scope that changes who
has access: with approval off, a revoked Connect device signs straight back in (read,
`t3code/apps/web/src/components/settings/ConnectionsSettings.tsx:807-842`,
`t3code/packages/contracts/src/settings.ts:1463-1466`). The revoked browser's open socket closed
266 ms after the click (n=1, wall clock, loaded machine); its own page listed 6 clients instead of
7 but showed no sign-out until a reload sent it to the pairing page. `t3 auth session revoke`
closed an open socket cleanly 3 of 3 and the next request got 401; when the socket closed is not
measured ([Revoking](#how-it-was-measured)).

![The Authorized clients list seen from the browser that clicked Revoke, about a second later: 6 clients, the revoked browser gone](merge-access-and-identity/t3-clients-after-revoke-dark.webp)

![The revoked browser after a reload: T3 Code's "Pair with this environment" page asking for a pairing token](merge-access-and-identity/t3-revoked-browser-pair-page-dark.webp)

On the Symphony, taking mira out of the group that gave her `decide` turned her test decision from
admitted (400: past the gate, refused for its empty body) to refused (403), and taking teo off the
board turned teo's reads from 200 to 403, 3 of 3 each, with no restart (run). These are not the same
measurement: T3 Code was measured cutting an open socket, the Symphony only on new requests, and
whether a removed person's open feed (the event stream a page keeps open) ends was not tried.

## Less than full access

T3 Code has 18 scope names: one is kept only to read old credentials, so 17 can be granted, and
the default grant holds 16, all but `relay:configure`
(`t3code/packages/contracts/src/auth.ts:31-50`, the default at 156-173). Its 267 WebSocket
methods each need one of those 16, most often `orchestration:read` (99;
[the full count](#how-it-was-measured)); `relay:configure` guards HTTP routes only
(`t3code/apps/server/src/cloud/http.ts:120,128,138`). A call that has the server read
a stored secret also needs `providers:manage` (read,
`t3code/apps/server/src/auth/RpcAuthorization.ts:321-357`). Every scope holds for the whole server,
none per project. A session limited to `orchestration:read` opened the socket (101) and read
`/api/projects` (200), but minting a pairing link was refused 403 `insufficient_scope`, 3 of 3; a
full session minted one (run). T3 Code's security note says a full-scope session "equals a shell
as the server's OS user" (`t3code/SECURITY.md:18-19`).

An outside agent signs in over OAuth (the common standard by which a person approves what an app
may do on their behalf) at one of five levels: Read only, Supervised, Auto-accept edits, Auto and
Full access. Approved at Read only, it got a token of scope `orchestration:read` for 2,592,000 s
(30 days), was shown 62 tools, and a read tool answered while a write tool was refused
`capability_denied`, 3 of 3 each (run, n=2 approvals). The other four levels map to two or four
scopes (read, `t3code/packages/contracts/src/auth.ts:280-290`). The approval page says the agent
"wants to use the threads in every project".

![T3 Code's agent sign-in page: an outside agent asks to use the threads in every project; five levels from Read only to Full access, a sign-in code field, and Approve and Deny](merge-access-and-identity/t3-agent-sign-in-levels-dark.webp)

The Symphony has five powers per board: read, speak, decide, direct agents and administer, held by
a person or through a group. The server checks them on 25 write routes before it reads the body,
and any other write is the person at the machine's alone (read,
`apps/symphony-server/src/powers.rs:32-66`). Filing a quick task, a task filed from a page's `+`,
needs speak alone, and one filed by someone who may not direct agents is held for people, read by
no agent, until someone who may passes it on (read, `apps/symphony-server/src/powers.rs:54-58`,
`crates/tasks/src/store/held.rs:380-389`). Read, speak, decide and direct agents were exercised
in the run; administer was seen only as the People page's notice. What was run:

- teo, who may read and speak, was refused a decision and a quick chat, 403 each, 3 of 3.
- teo's message on a task was held for someone who may direct agents (#1689), and an agent reading
  the task through the board's command line saw only "a message is held for people: #1689";
  mira's message posted at once (n=1 each).
- Through each one's signed header the board counted 5 cards waiting on mira, 0 on teo and 5 on
  the person at the machine, 3 of 3 (from the trial's raw file; no picture shows mira's view). A
  person's queue holds the cards they may decide, a card being a decision put to a person
  ([TASKS](../../workflow/TASKS.md#people)): mira decides through berthing, the group the trial
  gave the documents' folder to, and teo may not decide.
- The People page seen as teo offers no controls: "Changing who is on the board needs administer".

![The People page seen by a person who may only read and speak: "Changing who is on the board needs administer", no controls, the group, and the log of three changes](merge-access-and-identity/symphony-people-as-speaker-dark.webp)

![That person's review queue: Waiting on you (0), nothing to decide, and below it three cards waiting on the agent](merge-access-and-identity/symphony-queue-as-speaker-dark.webp)

![A task's thread: teo's message to the executor marked HELD with a "Pass on" button, mira's message posted under it, and the board's line that mira's message, 1690, reaches no live executor](merge-access-and-identity/symphony-held-message-dark.webp)

A principal is someone the system can grant something to. What each system lets a principal do,
agents included, is
[permissions and pipelines](permissions-and-pipelines.md).

## Who is recorded

| Event | T3 Code | The Symphony |
|---|---|---|
| A device or person admitted | A session row: subject (how it got in), scopes, method, label, address, user agent, device, OS, browser, times (seen in the trial's database) | No session row; each request is judged as it arrives (read) |
| A message or thread line | The kind (user, agent or system) and a source (web, mobile, MCP, provider, server) (read, `t3code/packages/contracts/src/orchestrationV2.ts:101-118`) | The line under an agent's handle or a person's short name (run, n=1) |
| An approval or decision | A pending approval keeps its decision and time, not who (read, `t3code/apps/server/src/persistence/Migrations/005_Projections.ts:95-103`) | The card line reads `mira · approved` (run, n=1); an owner's approve said in chat is a board line naming the orchestrator that recorded it (read, `crates/tasks/src/stamps/read.rs:420-423`) |
| A change of who has access | A revoked session's row keeps its revoke time (seen in the trial's database) | The people log names who changed it: `azure-vole`, the trial's agent session that ran the commands, not a person (run) |
| A commit | Not examined | Authored by the checkout's git identity, not by the person who approved (run, n=1) |
| A guest | A guest link lets one browser watch one thread for 24 hours and propose messages, at most 3 waiting at once, that the owner sends or dismisses, through T3 Connect (read, `t3code/packages/contracts/src/guestShare.ts:18-21`) | None |

On the Symphony an agent is a session with a handle that it names with `--as` on each board
command and never proves (read, `crates/tasks/src/launch/bounds.rs:25`). A message under an
unregistered handle, one under a person's name (`mira`), and a grant of a power through
`just tasks`, the board command agents run, which leaves every change of people to a command that
asks a person first, were each refused with a message, 3 of 3; exit status 0 was recorded for the
unknown handle. Powers do not bind agents: an agent's own board commands are not checked against
them, and the board's store lets any name that is not a person direct agents (read, not run,
`crates/tasks/src/store/held.rs:73-81`; no other check was found on that path). That an agent
never decides a card is the rule written in
[users and identity](users-and-identity.md#agents-beside-people), not measured. One agent writes
an approve that counts as the owner's: a task's orchestrator records an approve the owner gave in
chat as a board line naming the commit approved, the owner's words and its own handle, and the
`owner` stamp, the approve of the owner or of a person who decides the task where a task needs one
before it merges (`docs/workflow/TASKS.md:2576-2577`), reads that line as the owner's. Nothing
proves the owner said the words, and a session that executed, reviews or does not orchestrate the
task is refused (read, `crates/tasks/src/store/work/owner_approve.rs:21-75`,
`crates/tasks/src/stamps/read.rs:420-439`, [TASKS](../../workflow/TASKS.md#needed-stamps)).
Another agent carries the owner's approve: a fresh reviewer's approve of a later tip carries the
owner's approve of an earlier commit over merges of the default branch alone, and a session that
orchestrates the task since that approve gives none (read, `crates/tasks/src/stamps.rs:125-130`,
`docs/workflow/TASKS.md:1854-1866`). On T3 Code an agent is a kind marked on messages, or an
outside client with a session and scopes of its own (run: MCP).

## Reaching it from beyond the machine

No way in from beyond the machine was tried on either side, so every row is read, not run.
Upstream is the T3 Code project itself; a fork is the owner's own copy of T3 Code, merged with the
Symphony.

| System | Way in | Run or read | What the user must have | What must be hosted, and by whom |
|---|---|---|---|---|
| T3 Code | A LAN or tailnet bind (`t3 serve --lan`, `t3 up --lan`, `t3code/docs/user/remote-access.md:21-24`) | Read | Nothing beyond the network; plain HTTP, which the server warns lets anyone on the network read the token (`t3code/apps/server/src/startupAccess.ts:263-264`); the pairing code is "the only lock" (`t3code/apps/server/src/cli/up.ts:190`) | Nothing |
| T3 Code | Tailscale Serve over HTTPS (`t3 pair --tailscale`, `t3code/docs/user/remote-access.md:32-37`) | Read | Tailscale on both devices, with Tailscale's MagicDNS names and HTTPS certificates turned on | Nothing; Tailscale's own service |
| T3 Code | T3 Connect | Read | A T3 Connect account: 3 host machines free, or with a linked paid T3 Chat account 10 on its Pro plan and 100 on Premier; any device signed in to it connects unless device approval is turned on (`t3code/docs/user/remote-access.md:5-19`) | The relay, its accounts, Cloudflare tunnels and DNS, and the hosted app: upstream's, or a fork's to host |
| T3 Code | The phone app (`t3code/docs/user/remote-access.md:3, 24-25`) | Read | The app; pairs by link or QR on a reachable address, or through Connect | Push goes only through the relay, which keeps each phone's push tokens |
| T3 Code | The desktop app's remote servers over SSH (`t3code/docs/user/remote-access.md:43-49`) | Read | SSH access to the host, agent programs on its login path | Nothing |
| T3 Code | The hosted web app `app.t3.codes` (`t3code/docs/user/remote-access.md:25`) | Read | An HTTPS route to the host (Connect or Tailscale HTTPS) | The hosted app's address: upstream's, or a fork's |
| The Symphony | The tailnet (`apps/symphony-server/src/gate.rs:1-20`) | Read | Tailscale on each device | Nothing |
| The Symphony | The sign-in service in front ([SIGN_IN_SERVICE](../../operations/SIGN_IN_SERVICE.md)) | Read | A Google OAuth client, GitHub OAuth app or configured OIDC client, a TLS terminator for https, Rust and `curl` to build and run it; no installed release carries the service | The service and the terminator, by whoever runs the server |
| The Symphony | A hosted board and hosted admission | Read | Nothing yet | Only a place in the server where hosted admission would plug in, tested against a fake host, with no real host ([the server guide](../../../apps/symphony-server/README.md#hosted-admission)); a build feature no release has, and no command reaches a hosted board ([POSTGRESQL](../../operations/POSTGRESQL.md#a-hosted-board)) |

The relay keeps each linked machine's label, public key and addresses, and each phone's platform,
app version and push tokens (read, `t3code/infra/relay/migrations/postgres/`). It, the account
service (Clerk, a hosted sign-in service), the hosted web app and phone push are upstream's today:
[what upstream runs](../../operations/analysis/merge-licence-and-marks.md#services-upstream-runs).
The phone's notices are [notices](merge-notices.md); the desktop app's remote servers and the Mac
app's rule of following plain `http://` servers on loopback or the tailnet only are
[the desktop app](merge-desktop.md).

## Behind one address

A front takes every request on one address and passes each to the server it belongs to, as a
reverse proxy does. If the Symphony's server is the front for T3 Code, T3 Code's checks need what
follows of it. What is marked run comes from the one-roof trial, which used a stand-in front,
not the Symphony's own
([the one-roof trial](../../engineering/analysis/merge-one-backend.md#the-one-roof-trial)).

- **The `Host` kept, or `X-Forwarded-Host` set.** Read, not run
  (`t3code/apps/server/src/auth/EnvironmentAuth.ts:798-818`, applied at 892-901 to every request
  that carries the browser's session cookie, its socket included): T3 Code admits such a request
  when it has no `Origin` header (:805), when its `Sec-Fetch-Site` header is `same-origin` (:806),
  when its `Origin` is on the server's list of trusted origins, its development and desktop-app
  origins (:807, the list at 878-882), or when the host of its `Origin` equals the first value of
  `Host` or of `X-Forwarded-Host` (:815-818); any other `Origin` is refused. Run, in the one-roof
  trial: behind a front that kept the `Host`, T3 Code paired, held its socket and drew Settings and
  a draft view in 3 of 3 fresh browser profiles, and refused a foreign `Origin` with a valid
  cookie, 401, 3 of 3; with the `Host` rewritten and no `X-Forwarded-Host`, every socket upgrade
  got 401 in Chrome (4 rounds); with `X-Forwarded-Host` set, `curl` got 200 and 101, not tried in
  a browser.
- **The client's address appended to `X-Forwarded-For`.** T3 Code takes a loopback peer for a
  local reverse proxy and records the client from that header (read,
  `t3code/apps/server/src/auth/utils.ts:171-179`). A front that passed the client's own header
  through unappended let the client set the recorded address (run, n=3), and without the header
  every device behind the front looks local. Read, not run: when a managed policy (an
  administrator's machine-wide policy file, `t3code/apps/server/src/policy/ManagedPolicy.ts:1-3`)
  allows no remote clients, T3 Code revokes at start every session a one-use link paired, and those
  its startup link (the link the server issues when it starts,
  `t3code/apps/server/src/auth/EnvironmentAuth.ts:1449-1455`) paired only from beyond loopback;
  behind such a front, a browser elsewhere paired by the startup link looks local and escapes (the
  same file, 1818-1846).
- **T3 Code at the root.** Its client sets the API path to `/`
  (`t3code/packages/client-runtime/src/rpc/http.ts:110`), the socket is `/ws`, its router has no
  base path (`t3code/apps/web/src/router.ts`), and the phone's pairing resets the path to `/`
  (`t3code/apps/mobile/src/features/connection/pairing.ts:71`).
- **Its cookie kept from the Symphony's paths.** The session cookie is set at `Path=/`
  (`t3code/apps/server/src/auth/http.ts:218`). On one address it rode on 10 of 10 watched Symphony
  requests, a script on a Symphony page read T3 Code's project list as a signed-in session, and a
  T3 Code page opened the Symphony's browser database (run, reads only, n=3).

The Symphony's gate would refuse some of T3 Code's own visitors (read, not run). A phone or
browser arriving through a T3 Connect tunnel names a public host in `Host` that the gate does not
take as this machine's, and is refused before T3 Code sees it, unless the gate is changed or a
signer in front names that origin, as a signed visitor may
(`apps/symphony-server/src/projects.rs:533-557`). Both claim `/` and `/api/projects`, and since
each Symphony project is served under `/<id>/`, a project named `api`, `ws`, `mcp`, `oauth` or
`pair` would collide with T3 Code's own root paths (`/ws`, `t3code/apps/server/src/ws.ts:3991`;
`/mcp`, `t3code/apps/server/src/httpCors.ts:16`; `/oauth/token`,
`t3code/apps/server/src/auth/http.ts:63`; `/pair`, `t3code/apps/web/src/routes/pair.tsx:9`). T3
Code's desktop app starts its own server from its own bundle
(`t3code/apps/desktop/src/backend/DesktopBackendConfiguration.ts:570-587`), and a second server on
the same state folder exits on that folder's ownership lock, a file that marks one server as its
owner (read, not run: `t3code/apps/server/src/serverOwnership.ts:51`;
[the desktop app](merge-desktop.md)). The
shapes of one backend and their cost are
[one backend](../../engineering/analysis/merge-one-backend.md).

## What one gate has to carry

Read together, the findings above set what a gate in front of both must carry. None of it is a
recommendation.

- **A device and a person.** T3 Code's sessions belong to devices of one owner and name no person;
  the Symphony's powers, queue and held words need one ([Who is recorded](#who-is-recorded)).
- **Who a person is.** T3 Code signs in devices itself, by pairing. The Symphony leaves signing in
  to a service in front that any signer of the same header can replace
  ([users and identity](users-and-identity.md#what-the-symphony-ships-for-signing-in); what the
  Symphony ships for it is [its card](users-and-identity.md#sign-in-service-shipped)).
- **A grant per project and per person.** Only the Symphony has one today: its powers are a named
  person's or a group's on one project's board, and a board answers anyone it has not added as a
  project the server does not hold (`apps/symphony-server/src/powers.rs:32-66`,
  [the server guide](../../../apps/symphony-server/README.md#who-a-request-is-from)). T3 Code's
  scopes hold for the whole server and name no person.
- **What binds an agent.** T3 Code's outside agent holds scopes like any session; the Symphony's
  agents claim a handle, and their board commands are not checked against powers.
- **T3 Connect's visitors, or none.** T3 Code's way in from anywhere without a VPN or a tailnet is
  upstream's relay, and the Symphony's gate as it stands refuses a visitor arriving through it.
- **Cookie and paths kept apart.** On one address T3 Code's session cookie reaches every Symphony
  path, and both claim `/` and `/api/projects`.
- **No hosted admission to start from.** The Symphony's has no real host
  ([hosted ingress](../../operations/analysis/hosted-ingress.md)).

Whether a named agent is a kind of its own beside projects is
[projects, sessions and named agents](projects-sessions-agents.md#the-choice), which leaves how its
grants are kept to a later card, and which program is the door is
[the one-backend choice](../../engineering/analysis/merge-one-backend.md#the-choice).
The graph links Symphony and T3 Code 46 times with at least one end in identity and access.
Of those links, 36 cover part of the other feature, five point to complementary features and
five identify conflicts. The access trial above states which permissions people actually saw
on the tested paths. [Feature-map method](merge-feature-map.md#how-it-was-measured).

## How it was measured

The access trial ran on 2026-12-01. T3 Code's server, built at `ec128fa4f9` (server 0.1.13, database
migration 122), ran on 127.0.0.1 with a data folder of its own (T3 Code's `--base-dir`), under the
real home folder of the account, telemetry off by its environment variable, both providers' usage
access (a provider being a coding agent T3 Code drives, here Claude Code and Codex) set to denied in
its settings, no T3 Code account signed in and no model turn. Under that home T3 Code's start-up
checks ran the Claude Code and Codex programs installed there, both signed in under the machine's
own sign-ins, and read that person's Claude Code and Codex set-up; the data folder afterwards held
what those checks report, usage windows among them, although usage access was denied. Its clients
were `curl`, Node's `fetch` and `WebSocket`, and headless Chrome with three browser profiles, A, B
and C. The Symphony ran from its installed release-2026-11-27 (commit `fcf4515d4`) on a scratch copy
of its seeded fixture board (a board of made-up tasks, 120 of them) with a machine folder of its
own, on 127.0.0.1; the live server was not touched. The Symphony's code and documents were read at
`b28ecf796` and checked again at `b67d872b2`, 100 commits later: every line citation of the
repository is numbered at `b67d872b2`, and each statement about the Symphony holds there. The trials
ran against `b28ecf796` or the installed release, as each says, and their figures were not taken
again. What differs between the release run and `b67d872b2` is limit 7 below. The signed headers
came from a stand-in Ed25519 signer the trial wrote, whose public key and origin the scratch machine
folder's `sign-in.toml` named. No outside service was contacted. Both sides got the same probe shape
(status, content type and the first bytes of the body). Each figure below names the trial's file it
comes from.

**T3 Code with no credential, and the two controls** (`data/t3-unauth-probe.tsv`,
`data/t3-bearer-full-probe.tsv`, `data/t3-bearer-readonly-probe.tsv`; n=3 each, the same status
every time). The controls carry a token from `t3 auth session issue`, full or `--scope
orchestration:read`.

| Request | No credential | Full grant | Read only |
|---|---|---|---|
| `GET /` | 200 | 200 | 200 |
| `GET /ws?orchestrationProtocol=2` | 401 `missing_credential` | 101 | 101 |
| `POST /mcp` | 401 | 401 | 401 |
| `GET /api/auth/session` | 200 | 200 | 200 |
| `GET /api/orchestration/shell` | 401 | 400 | 400 |
| `GET /api/projects` | 401 | 200 | 200 |
| `POST /api/projects/mutate` (empty body) | 401 | 400 | 400 |
| `POST /api/auth/pairing-token` | 401 | 200 | 403 `insufficient_scope` (`access:write`) |
| `GET /.well-known/t3/environment` | 200 | 200 | 200 |
| `GET /health` | 200 (no such route; the client page answers) | 200 | 200 |

The MCP sign-in metadata (`/.well-known/oauth-protected-resource/mcp`,
`/.well-known/oauth-authorization-server`) answered 200 and `POST /oauth/mcp/register` 201, 3 of 3
(`data/t3-mcp-oauth-probe.tsv`). The descriptor's 84 entries are counted in one saved response
(`data/t3-well-known-environment.json`). A normal session is not an MCP credential, so `/mcp`
stays 401 under both grants.

**The Symphony with no credential, from loopback** (`data/sym-unauth-probe.tsv`, n=3 each).

| Request | Answer |
|---|---|
| `GET /` (home) | 200 |
| `GET /tasks` (the board page) | 200 |
| `GET /api/board` | 200, 5 cards waiting |
| `GET /api/feed?since=2` | 200, an event stream |
| `POST /api/message` `{}`, own `Origin` | 400 "path must be a markdown file under docs/" |
| `POST /api/quick-chat` `{}`, own `Origin` | 400 "an empty question" |
| `POST /api/quick-chat` `{}`, no `Origin` | 400 "an empty question" |
| `POST /api/quick-chat` `{}`, `Origin: http://other.example.invalid` | 403 "the Host or Origin header does not name this app" |

**Pairing** (`data/t3-pairing-http.json`, `data/t3-ttl-minimum.txt`, `data/t3-pair-browser.json`).
Times here and under revoking are wall clock, loaded machine.

| Case | n | Result |
|---|---|---|
| A fresh link exchanged twice | 3 | 200 with a cookie, then 401 `invalid_credential`, each time |
| Lifetimes accepted by `t3 pair --ttl` | 1 each | 0s, 1ms, 500ms, 1s accepted; 0s, 500ms and 1s rest on one unsaved script's output, 1ms is also in the HTTP file |
| A 2s link used after expiry | 3 | 401, used 0.22 to 0.28 s after its expiry |
| A 1ms link used after expiry | 3 | 401, used 0.27 to 0.74 s after its expiry (4.4 to 5.6 s after minting began) |
| The cookie | 3 | HttpOnly, SameSite=Lax, no Secure over http, expiring 30.0 days after pairing |
| In the browser, profile A | 1 | admitted, 16 scopes; the one session cookie, 670 characters; browser storage holds 3 local keys (one an analytics device id) and 3 databases, no token |
| In the browser, profile B with A's spent link | 1 | stayed on the pairing page, "Invalid pairing token" |
| In the browser, profile C with an expired link | 1 | refused the same way |

The 21 stored codes of 12 characters were counted with read-only `sqlite3` in the trial's own T3
Code database, which also shows the session columns of [Who is recorded](#who-is-recorded).

**Revoking** (`data/t3-revoke-ui.json`, `data/t3-revoke-cli.json`).

| Way | n | Result |
|---|---|---|
| Settings, one click on Revoke for profile A, from profile B | 1 | no confirmation; A's socket closed 266 ms after the click (wall clock, loaded machine); A's 5 retries in the next 10 s each closed with no frame; A's page went from 7 to 6 clients with no sign-out; its next session check said not authenticated, `/api/projects` 401, a reload landed on the pairing page |
| `t3 auth session revoke` with a socket open | 3 | close code 1000, clean, 3 of 3; next request 401 `invalid_credential`; a new socket refused; the command ran 1.76 to 12.40 s and the close was seen 2 to 6 ms after it returned, so the close time is not measured |

The trial's script also revoked one more session by a mis-aimed click; no result above depends on
it.

**Methods per scope** (`data/t3-rpc-scope-counts.json`, counted from code at `ec128fa4f9` by the
trial's Node script: 73 client entries and 208 server entries merged, 14 overridden, 267 methods).

| Scope | Methods |
|---|---|
| orchestration:read | 99 |
| orchestration:operate | 40 |
| source-control:write | 31 |
| providers:manage | 23 |
| settings:write | 16 |
| filesystem:read | 15 |
| terminal:operate | 10 |
| diagnostics:read | 8 |
| preview:operate | 7 |
| access:write | 6 |
| environment:maintain | 5 |
| access:read | 2 |
| terminal:read | 2 |
| relay:read | 1 |
| relay:write | 1 |
| filesystem:write | 1 |

**An outside agent at Read only** (`data/t3-mcp-oauth-readonly.json`,
`data/t3-mcp-oauth-readonly-calls.json`, n=2 approvals): OAuth's authorization-code flow with PKCE
(a one-time proof that the program finishing the sign-in is the one that started it), approved
from paired profile B; a Bearer token of scope `orchestration:read`, 2,592,000 s; `tools/list` 62
tools, write tools among them; `t3_project_list` answered 3 of 3, `t3_theme_set` refused 3 of 3
with `capability_denied`. The other four levels were not run.

**Signed headers on the Symphony** (`data/sym-signed.json`, `data/sym-signed-nokey.tsv`; every
request `GET /api/board` from loopback unless named).

| Case | n | Answer |
|---|---|---|
| One signed header, before `sign-in.toml` existed | 3 (one header) | 403 "this request's signed sign-in is not taken" |
| Unsigned (the person at the machine) | 3 | 200, 5 cards waiting |
| Valid, mira | 3 | 200, 5 cards waiting |
| Valid, teo | 3 | 200, 0 cards waiting |
| Valid, a sign-in no profile holds | 3 | 403 "the Symphony answers only this machine and its tailnet" |
| Forged, expired, issued 120 s ahead, held 1,000 s, another origin, issuer `tailscale`, altered, two headers | 3 each, 24 | 403 each, one body |
| teo writes a decision | 3 | 403 "teo may not decide on this board" |
| teo writes a quick chat | 3 | 403 "teo may not direct agents on this board" |
| A sign-in no profile holds writes | 3 | 403 |
| mira writes with a foreign `Origin` | 3 | 403 |
| mira writes with no `Origin` | 3 | 400, admitted (the `Origin` rule is for a browser's write) |
| mira writes with the origin | 3 | 400, admitted (empty body) |

**People on the scratch board** (`data/sym-people-commands.txt`, `data/sym-person-writes-2.json`,
`data/sym-power-hookups-show.txt`, `data/sym-approve-commit.txt`, `data/sym-revoke.tsv`). The
group berthing was made with speak and decide; mira was added to it with direct agents of her own,
teo with speak; the area and the docs folder were mapped to the group. Then:

| Step | n | Result |
|---|---|---|
| mira approves a card | 1 | 200; the line `mira · approved — Agreed for this season.`; the commit's author is the scratch checkout's git identity |
| teo posts on a task | 1 | 200, held as #1689; the thread's line "a message is held for people: #1689" |
| mira posts on the same task | 1 | 200, posted |
| mira's decision before and after leaving the group | 3 each | 400 before, 403 "mira may not decide on this board" after; her reads stay 200 |
| teo's reads before and after removal | 3 each | 200 before, 403 after |

**Agents' refusals** (`data/sym-agent-refusals.tsv`, n=3 each, no script kept): a message `--as` an
unregistered handle printed "no session", with exit status 0 recorded; one `--as mira` printed "no
session 'mira'", with no exit status recorded; a grant of a power through the board command agents
run printed that the command refuses a change of people, which asks a person first, and nothing was
written. Each refusal rests on its printed message.

The pictures are single captures, dark, 1440 by 900. A second reader, a skeptic, checked 47 claims
of the trial against its raw files, refuted 4 and found 13 overstated; a later audit recomputed 8
figures from the raw files. The trial's notes and results were repaired after the audit, and the
figures here are those the check lets stand.

The figures of [Behind one address](#behind-one-address) and the foreign `Host` sent to the
Symphony come from the one-roof trial, whose method and tables are
[one backend's](../../engineering/analysis/merge-one-backend.md#the-one-roof-trial).

The limits, each said above where this page relies on it:

1. The sign-in service was read, not run: the server's signed-header check was run with a stand-in
   signer of the trial's own, not the shipped service; the service's 12-hour cookie, 5-minute
   header, sign-out and restart behaviour come from its document and code.
2. No remote path was run on either side: T3 Code's LAN or tailnet bind, Tailscale Serve, T3
   Connect, phone and desktop SSH remotes, and the Symphony's tailnet admission are all read.
3. T3 Code's absence of people (no users table, no who on approvals) is read from its schema; the
   Symphony's people and groups were run on a scratch board.
4. Removing access: T3 Code was measured closing an open socket (UI n=1, 266 ms wall clock; command
   line close time not measured); the Symphony was measured only on new requests after leave or
   remove; an open feed was not tried.
5. T3 Code's 267 WebSocket methods need 16 of its 17 grantable scopes (`relay:configure` guards HTTP
   routes only); counted from code, one narrowed session run.
6. Only T3 Code's Read only MCP level was run; the other four are read.
7. The Symphony run was release-2026-11-27 (`fcf4515d4`) while its code was read at `b28ecf796` and
   checked again at `b67d872b2`. The people code differs between the release and `b28ecf796`
   (`signed_in.rs` 17 lines, `people.rs` and `people/change.rs` about 250), and so does the
   admission code (`gate.rs` 104 lines, `front.rs` 109). Between `b28ecf796` and `b67d872b2` the
   powers code differs again (`powers.rs` 81 lines, `people.rs` 12, `people/ownership.rs` 13) and
   the admission code does not (`git diff --stat` each): a quick task needs speak alone and is held
   for people where its filer may not direct agents (`apps/symphony-server/src/powers.rs:54-58`,
   `crates/tasks/src/store/held.rs:380-389`), and the run filed no quick task.
8. Timings are wall clock on a loaded machine; counts are n=3 unless another n is said (MCP approvals
   n=2; the browser pairings of three profiles, the UI revoke, mira's approve, the two task messages
   and each picture n=1).

## Not established

- The shipped sign-in service, run. It needed no outside account (its own stand-in tests, or a
  built copy with its `curl` calls answered by a stand-in) and was not tried. Neither it nor the
  open-feed check below is needed for the merge decision: the gate trusts the header, whose check
  was run, and removal was shown to hold from the next request.
- Every way in from beyond the machine, on both sides.
- Whether a removed Symphony person's open feed ends.
- On T3 Code: the MCP levels above Read only, renewal of its tokens bound to a device key (DPoP),
  `t3 auth pairing revoke`, Connect device approval and guest links.
- When the socket closes after a command-line revoke.
- Whether the people and admission behaviour of `b67d872b2` matches the release run.
- The lifetimes 0s, 500ms and 1s, which rest on one unsaved script's output.
- T3 Code's outbound requests during this trial, not metered here; the fork-obligations trial
  counted a T3 Code server's own outbound requests under like conditions (telemetry off, usage
  access denied), not during this trial
  ([what leaves the machine](../../operations/analysis/merge-licence-and-marks.md#what-leaves-the-machine)).
- The Symphony's own server, gate or sign-in service in front of T3 Code: the one-roof trial
  used a stand-in front, and T3 Connect through the Symphony's port and the signed-visitor
  exception were not run.
- What a person would be in T3 Code: it has none (read).
