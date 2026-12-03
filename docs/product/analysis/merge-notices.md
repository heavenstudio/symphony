# Notices

T3 Code tells a device: its open page or window, when an agent finishes a turn, fails or waits, and
a phone only through T3 Connect, its makers' hosted relay (the phone read, not run). The Symphony
tells named people, by Slack, email or WhatsApp, that a decision or a question waits; neither path
knows the other, so a merged product must choose: a device, a person or both.

T3 Code's two notice settings, thread notifications and in-app toasts, are off by default; with
both off, a finished turn on a hidden page gave 0 notifications and 0 sounds (run, n=1). With them
on, its hidden page (emulated) raised one notification and one sound for a finished turn, a waiting approval,
a waiting question and a failure alike (run, n=1 each). The Symphony's server hands each notice to
a plugin, a separate program for Slack, email or WhatsApp, which each person chooses per kind of
notice: a decision, a question or a verdict. In a run against stand-ins (local programs that answer
as those services would), 14 timed events each made a request for both of the trial's made-up
people, by the way each chose. The person at the machine has a profile (a person's addresses and
the service chosen for each kind) only once they give themselves a name. Until then only the
Symphony's page tells them, with counts and at most one browser notification. That notification
fires when more decisions wait, only with the tab hidden and permission already granted: 3 of 3
then, 0 without, as the page never asks (run).

The Symphony was read at commit `b28ecf796` and checked again at `b67d872b2`, and T3 Code at
`ec128fa4f9`. This rests on that code and one trial on a heavily loaded machine that counted calls,
not notifications shown, and reached no real service or phone. It decides nothing itself; its
facts bear on
[which backend the merge plan is written for](../../engineering/analysis/merge-one-backend.md#the-choice),
since that choice decides [which notice path, if either, is written again](#where-the-two-meet-in-a-merged-product),
and on [the desktop app](merge-desktop.md#the-choice).

## What tells, in each

The Symphony, this repository's product, is a board of tasks that agents work on, and documents
whose decisions wait on the owner as cards; a thread is T3 Code's conversation with one coding
agent. How a board line or a T3 Code event wakes an agent, not a person, is
[agent sessions](merge-agent-sessions.md); the thread is [threads and chat](merge-threads-and-chat.md).

Each row is one event. "Run": the trial made the event and recorded what came of it, n times.
"Run to stand-ins": a plugin's request reached a small program on the trial's machine that answers
as Slack, a mail server or WhatsApp's API would and keeps each request; nothing reached a phone or a
real service. "Read": from code or documents alone. T3 Code's page was hidden by emulation, made to
report itself hidden ([how](#t3-codes-page)). A turn is one round of an agent's work in answer to a
message; an approval, the agent asking leave before an action such as writing a file. A group is
the set of people the board says a card or task belongs to; Home is a project's first page, and the
queue its page of waiting cards. `harbor` is the trial's made-up project; where each wording comes
from in code is in [How it was measured](#where-the-words-come-from).

| Event | System | Who is told | Through | What it says | Basis |
|---|---|---|---|---|---|
| A turn of the agent completes | T3 Code | the person at that browser | a system notification while the page is hidden or unfocused, a sound, a count on the tab's icon, the mark `Done`; a toast instead, if turned on, while the page is in front and another thread is open | `Thread completed` over the thread's title | run, n=1 (hidden by emulation); toast run, n=1 |
| An approval waits | T3 Code | the person at that browser | as above, the mark `Approval` | `Approval needed` over the title | run, n=1 |
| The agent asks a question (input waits) | T3 Code | the person at that browser | as above, the mark `Input` | `Input needed` over the title | run, n=1 |
| The agent's process ends mid-run | T3 Code | the person at that browser | as above, the mark `Failed` | `Thread failed` over the title | run, n=1 |
| The agent's provider (the program that runs the coding agent, such as Claude Code or Codex; T3 Code calls each a provider) hits its usage limit; a guest (someone given a link to one thread) sends a message, which waits for approval | T3 Code | the person at that browser | as above | `Usage limit reached`, `Guest request` | read |
| A pull-request review guide (a tour of a pull request an agent writes on request) is ready or failed | T3 Code | the person at that browser | a notification while the person is not looking, else a toast with `Open guide`; a sound; nothing while the guide is on screen | `Review guide ready` or `Review guide failed` over the pull request's title or `repository #number` | read |
| Approval, input, completed, failed | T3 Code | phones registered to the T3 Connect account | a push through the relay to Apple's or Google's service | one: the thread's title over `Approval: <project>`, `Input: …`, `Done: …` or `Failed: …`; several: `N agents need attention` or `N agents finished` over the titles | read |
| The person presses Stop on a waiting run | T3 Code | no one | no notification, no sound, no mark | nothing | run, n=1 |
| A turn completes with both notice settings off | T3 Code | no one | the mark `Done` only | nothing | run, n=1 (control) |
| A card starts waiting, or waits again after it had stopped (an approved card reworded) | the Symphony | each member of the card's group, once while it waits, with no reminder | the plugin each chose for cards; the Home and queue counts; one browser notification if granted and the tab is hidden | Slack `A card waits on you in *harbor*. Open it`; mail subject `A card waits on you in harbor`; WhatsApp template `symphony_card`; page `<N> cards wait on you` over the first card in the queue | run to stand-ins, n=8, 2 requests each; page run, n=3 |
| An agent's question to the owner on a task | the Symphony | each member of the task's group, once | the plugin each chose for questions; the Mac app's count (read; the data it counts run, n=3) | Slack `An agent's question waits on you in *harbor*. …`; subject `A question waits on you in harbor`; `symphony_question` | run to stand-ins, n=3, 2 requests each |
| A reviewer's verdict on a task | the Symphony | each member of the task's group, once | the plugin each chose for verdicts | Slack `A reviewer gave a verdict in *harbor*. …`; `symphony_verdict` | run to stand-ins, n=3, 2 requests each |
| A person's words held: a message, a comment or a task filed from the page by someone who may write but not direct agents, waiting until someone who may passes it on | the Symphony | those who may pass it on, never its author; the person at the machine too, once named, where the thing is theirs or, for a task, no one else may | the way each chose for questions | Slack `A person's words wait on you to pass on …`; `symphony_waits` | read in the server's code (`apps/symphony-server/src/live/notices.rs:514-538`, `:590-606`); the plugins' wording run by a hand-written message to the stand-ins |
| A task blocked on the owner's decision | the Symphony | no one outside the page | the board's chip `Your decisions 1` and `On your decision rounding` on the task (`rounding` is the made-up decision) | nothing sent | run, n=1 |
| Agents going stale (no longer showing signs of life) or leaving the board | the Symphony | no one | nothing | nothing | run once, 7 agents |
| A card approved; the server restarted; two unrelated commits; a task line (a message on a task's thread) to no one; a line to `@orchestrator`, the agent that staffs the tasks | the Symphony | no one | nothing | nothing | run, n=1 each, 2 commits |
| A recorded build or test that failed; a release run that failed | the Symphony | no one | nothing | nothing | read |

![T3 Code's thread list with rows marked Input, Approval, Done and Done, after an agent's question was left waiting](merge-notices/t3-sidebar-marks-dark.webp)

T3 Code's thread list after the question step (run); the marks show whatever the two settings say,
as the control's thread, run later with both off, was still marked `Done`.

![T3 Code's in-app toast "Thread completed" with an Open thread button, over a thread list showing Done, Failed and a stopped thread with only its age](merge-notices/t3-in-app-toast-dark.webp)

The toast, with system notifications off and toasts on, while the page was in front (run, n=1); the
stopped thread, third in the list, shows its age and no mark.

![The Symphony's Home page saying 10 cards wait on you across 2 documents, with the next card and the four after it](merge-notices/symphony-home-cards-waiting-dark.webp)

Home after the trial's events: 10 cards wait, up from 6, which is four new cards net of two approvals
and two cards made to wait again; agents' questions are not in this count (run).

![The Symphony's board with the chip Your decisions 1 and a blocked task marked On your decision rounding](merge-notices/symphony-board-blocked-on-you-dark.webp)

The board's mark of a task blocked on the owner's decision; the stand-ins took no request in the
83 s watched (run, n=1).

**By default, almost nothing tells.** T3 Code's two settings default to off, and with both off a
completed turn on a hidden page gave 0 notifications and 0 sounds (run, n=1); only the marks in the
thread list remain. One exception: a review guide that settles shows a toast while the page is in
front, whatever the settings say, as its code never reads the toast setting (read,
`t3code/apps/web/src/components/pullRequest/guide/PullRequestGuideRunCoordinator.tsx:119-140`).
The Symphony tells only people who have a profile, a person's record on the machine with their
addresses and the way chosen for each kind. The person at the machine has one once they give
themselves a name, and on a board that names nobody every thing is theirs; until they do, such a
board sends nothing outside the page, and they see only its counts (read,
`docs/engineering/NOTICES.md:129-133`, `crates/tasks/src/people/ownership.rs:429-437`).

Paperclip (`7636441c46`) gives each signed-in person an inbox. On a private loopback instance,
the join-request badge showed one for the member who could approve and zero for the other two
accounts checked. In a separate trial an agent's request to hire another agent appeared in the inbox and
on an approval detail page. After a person approved it, the requesting agent woke on the linked
task 19 seconds later (one hire, stub harness). Paperclip can also bind an agent's conversations
to outside channels such as Slack or Teams. The trial established the inbox path and left
delivery of a hire notice to an outside service untested
(`paperclip/server/src/services/chat-channels/endpoints.ts`,
`paperclip/server/src/services/chat-channels/provider-catalog.ts`).
[Paperclip’s approval](paperclip-evaluation.md#work-decisions-and-memory-beside-the-other-three)
and [per-person inbox](paperclip-evaluation.md#several-people-on-one-instance).

## The channels and what each needs set up

### In the page

T3 Code's two settings are kept per device, in the browser's storage or, in the desktop app, its
`client-settings.json`: thread notifications (off, the default; notifications; sound; or both) and
in-app toasts (off by default) (run in the browser;
`t3code/packages/contracts/src/settings.ts:280-286` and `:424-428`; the desktop file read,
`t3code/apps/desktop/src/app/DesktopEnvironment.ts:203`). Choosing a mode with
notifications asks the browser for permission, and outside what browsers call a secure context,
such as plain http to another machine, the page refuses with "Notifications need a supported
browser over HTTPS, or the desktop app" (read,
`t3code/apps/web/src/components/settings/NotificationSettings.tsx:49-58`). The page also tells a
screen reader (read, `t3code/apps/web/src/components/BackgroundThreadAnnouncer.tsx:91`).

![T3 Code's settings with Thread notifications set to Notifications with sound and In-app notifications on, each with its description](merge-notices/t3-settings-notifications-dark.webp)

The two settings as the trial set them: thread notifications say they apply to this device while
T3 Code is open, and in-app toasts that they show while the app has focus.

The Symphony's page has no setting for its own notices; the way each person is told outside it,
per kind, is set on its People page (read, `apps/symphony-web/src/people.tsx:692`). The page shows
counts on Home and the queue, the board's chips, and the Activity panel: agents' latest replies and
new cards, with toasts for new items, at most three at once, each batch gone after 7 s (read,
`apps/symphony-web/src/panel-model.ts:100-102`; not pictured). Home raises its one browser
notification, `<N> cards wait on you`, when the count of waiting cards rises, only with permission
already granted and the tab hidden: 3 of 3 with permission, 0 without, as the client never asks
(run, [the page](#the-symphonys-page-and-the-mac-apps-source);
`apps/symphony-web/src/home-board.ts:215-252`). It makes no sound.

### The desktop app

The Symphony's Mac app counts the cards waiting plus agents' questions on each server it follows,
with its windows closed, in its dock badge and menu-bar title. It shows no notification: its
notices are lines on standard error, the program's error output, which nothing puts on screen, and
it makes the page's notification permission read as denied, so the page's one notification never
fires inside it (read: the count at `apps/symphony-desktop/src/follow.rs:335-345`, the line on
standard error at `apps/symphony-desktop/src/bin/symphony-desktop/app.rs:299-309`, the denied
permission in `apps/symphony-desktop/src/notification.ts`; the count's source run, n=3). The card
that approved it asks it to notify too, of questions and verdicts as well as cards
([its card](desktop-client.md#desktop-client)). T3 Code's desktop app sets a dock badge (an overlay
icon on Windows) and raises no notification of its own, so its notices are the page's and stop with
its window (read, `t3code/apps/desktop/src/ipc/methods/notificationBadge.ts`); the rest is
[the desktop app](merge-desktop.md).

### The phone

T3 Code reaches a phone through its native app and the relay (read). It needs a T3 Connect sign-in
on both the phone and the host, "Publish agent activity" turned on at the host, and device
notifications on the phone; the push then goes by Apple's or Google's service from the relay its
makers run on Cloudflare (`t3code/docs/user/mobile-notifications.md:5-9`). The app registers all
four kinds (`t3code/apps/mobile/src/features/agent-awareness/registrationPayload.ts:49-56`); a
completion or failure the relay learns of over 2 minutes late is not pushed at all
(`t3code/infra/relay/src/agentActivity/agentActivityAlerts.ts:14`, `:111`), and alerts are muted
while the app is in front. The same page names Live Activities, an agent's live progress shown by
the phone's system, and a home-screen widget (`t3code/docs/user/mobile-notifications.md:13-16`).
With nothing hosted, the phone's browser gets no system notification over plain http and the native
app gets nothing: no local notification and no web push are in the code (read, by search).

The Symphony has no push of its own. Slack, a mailbox or WhatsApp reach a phone, and each is a
hosted service; a phone that opens the page over the tailnet (the private network Tailscale makes
between one person's machines) sees the counts. A notice's link names the machine by its tailnet
name, `http://NAME:PORT/harbor/…`, even when the server listens on loopback alone, the machine's
own address that no other machine reaches (run: every one of the 14 server-made Slack links;
`apps/symphony-server/src/live/notices.rs:133-142`). Such a link then points a phone at an address
the server does not answer on (read; not tried from a phone).

A fork of T3 Code, the merged product's own copy kept apart from T3 Code's makers (upstream), hosts
its own relay or goes without the phone push:
[licence and services](../../operations/analysis/merge-licence-and-marks.md). Signing in to T3
Connect is [remote access](merge-access-and-identity.md).

### Outside the product

The Symphony's core makes a notice and sends nothing; three plugins apart from it send by Slack,
email and WhatsApp ([its card](users-and-identity.md#notice-program-shipped)). The server hands a
plugin one notice at a time as one JSON line on its standard input (its id, kind, project and
link, and the person's way and address), and reads its exit status: 0 sent, 75 try again later,
any other not sent ([NOTICES](../../engineering/NOTICES.md)). `notices/programs.toml` in the
machine folder (where one machine's server keeps its own state: its registry of projects, the
installed release and people's profiles) names each way's program; nothing in a project's settings
does. No release ships the plugins: whoever runs the server builds them. Each needs a service:

- **Slack**: an app installed in the workspace with the `chat:write` scope and its bot token; it
  reaches `https://slack.com/api`, a constant with no setting
  (`crates/symphony-notice-slack/src/lib.rs:26`; `docs/operations/NOTICE_SLACK.md`).
- **Email**: a mail server or service taking SMTP, an address to send from, and its password or key
  (`docs/operations/NOTICE_EMAIL.md`).
- **WhatsApp**: a Meta WhatsApp Business account with a number, a token, a template approved by
  Meta (the one for any kind is enough; one per kind is optional), the person's agreement, and a
  charge per message (`docs/operations/NOTICE_WHATSAPP.md:45-46`).

T3 Code sends no chat message and no mail about agent work (read, by search); the one mail in its
code is its makers' hosted relay telling a person that their T3 Code account was deleted
(`t3code/infra/relay/src/accounts/AccountEmails.ts:117-122`). It does hand events to outside
programs: they poll, stream or subscribe through HTTPS webhooks, each subscription a lease of up to
an hour, to milestones (a turn settled, input needed, a guest request, a pull-request watch,
workflow events), the newest 1,000 kept in memory (`t3code/docs/user/outside-agents.md:41`,
`t3code/apps/server/src/milestones/MilestoneHub.ts`, read).

| Channel | T3 Code | The Symphony | What must be set up or hosted | Run or read |
|---|---|---|---|---|
| The open page | notification while hidden, sound, tab count, marks, optional toast (run, n=1 each) | counts, board chips, Activity toasts (read), one notification if already granted (run, n=3) | nothing; T3 Code's notification needs a secure context (read) | per cell |
| A desktop app | dock badge from the page; the page's notices while its window is open (read) | dock badge and menu-bar count with windows closed (read; source run, n=3); notices on standard error (read) | each app built and signed: [the desktop app](merge-desktop.md) | read; the Mac app's source run |
| A phone | push and Live Activities through the relay (read) | none of its own; Slack, a mailbox or WhatsApp would reach it (read; the plugins ran to stand-ins only, nothing reached a phone) | T3 Code: T3 Connect sign-in, the relay, Apple's and Google's push (read). The Symphony: Slack, a mail service or Meta (read) | per cell |
| A chat or mail service | none for agent work; the hosted relay mails only an account-deletion notice (read, by search) | Slack, email, WhatsApp (run to stand-ins) | a Slack app, a mail server, a Meta business account with templates and charges (read) | per cell |
| Another program | milestone poll, stream or webhook (read) | any program that takes the notice message (read) | T3 Code: a subscriber. The Symphony: a program named in `notices/programs.toml` | read |

## How soon

For the Symphony, from the start time the trial took for each event to the second request at the
stand-ins (wall clock, loaded machine: a load average above 200, over 200 processes on average
running or waiting to run; [how it was timed](#the-symphonys-server-and-plugins)): a card 0.8 /
3.9 / 9.4 s (min / median / max, n=8), a question 2.1 / 2.3 / 3.5 s (n=3), a verdict 2.1 / 3.7 /
7.4 s (n=3). How they would read on an idle machine was not measured. The server reads the files
as saved, not commits, so a card can be told before it is committed. When a stand-in answered
503, the plugin exited 75 (try again later) and the server handed the same notice, same id, 60.2 s
later (n=1). A restart told nothing twice: 41 requests before it, none new until the next event
3.4 min later (n=1). T3 Code's page tells when its live state of a thread changes (read); its delay
was not measured, so no comparison of speed between the two is made here.

## What each has that the other lacks

Each point read in code unless it says run.

- **Who is told.** The Symphony routes by person and by kind: a profile chooses one way for cards,
  one for questions and one for verdicts (`crates/tasks/src/people.rs:441-450`; run, two people
  each told by a different way per kind). T3 Code's settings are per device, in browser storage
  or the desktop app's settings file (run in the browser), with no rule per event or per project;
  its phone settings are per device too.
- **Quiet times.** The Symphony has no quiet hours, no mute per project and no digest; a person
  turns a kind off by choosing no way for it (`docs/engineering/NOTICES.md:146-147`,
  `crates/tasks/src/people.rs:439-446`). A search of T3 Code's apps, packages, relay and documents
  for quiet hours or do-not-disturb found none; an archived thread tells nothing, and a snoozed
  thread or a stopped run tells no completion
  (`t3code/apps/web/src/components/ThreadNotificationCoordinator.logic.ts:91-100`).
- **Grouping.** T3 Code's phone joins several events into one push (`N agents need attention`),
  and its page replaces a thread's notification by a tag per thread. The Symphony sends one notice
  per thing per person, no digest; its page notification carries the one tag `review-waiting`
  (run), so a newer one replaces the last (`apps/symphony-web/src/home-board.ts:240-241`).
- **A record of what was sent.** The Symphony keeps `notices.json` in the project's artifacts
  folder (its state folder in the checkout), with a digest of each address keyed by the machine's
  own secret, never the address, and logs one `NOTICE` line per outcome (run: 33 lines, 32 sent, 1
  refused and tried again; [the count](#the-symphonys-server-and-plugins)). T3 Code's relay records
  each push to Apple's service, with device, thread, kind and Apple's answer, in its own hosted
  database (`t3code/infra/relay/src/agentActivity/DeliveryAttempts.ts`, used by
  `ApnsDeliveries.ts`); its code for Google's pushes writes no such record (read, by search).
- **Trying again.** The Symphony hands a notice again after an exit 75: a minute later, then twice
  as long each time up to an hour, eight attempts in all
  (`apps/symphony-server/src/notices/runner.rs:18`); the first retry was run. T3 Code's page raises
  a notification once, when it sees the change; how the relay retries was not examined.
- **A pull request.** T3 Code tells when its review guide is ready or failed (read); the Symphony,
  of a reviewer's verdict on a task (run to stand-ins).
- **Sound, icon and screen reader.** T3 Code has all three (sound and icon run). The Symphony's
  page has no sound and no count on the tab's icon; its Activity toasts sit in a region a screen
  reader announces (`apps/symphony-web/src/panel.tsx:245`).
- **Unread.** T3 Code keeps a thread's last visit on its server (`lastVisitedAt`,
  `t3code/packages/contracts/src/orchestrationV2.ts:602`), shared by every device. The Symphony keeps
  which Activity items were seen in one browser's storage (`apps/symphony-web/src/panel.tsx:48-50`),
  so two devices do not share it.
- **What a notice carries.** A Symphony notice is a fixed sentence for its kind and a link: no card
  title, no question's words, no name (run). T3 Code's carries the thread's title and, on the
  phone, the project's name. Which notices a person gets by default, and whether a notice carries
  the words or the link alone, are open items of
  [users and identity](users-and-identity.md#later-rounds).

## A notice and a decision lifecycle

Almeida's T3 Code fork stores a question's options, recommendation, expiry, answer and delivery
state. It gives deliveries stable identities and mirrors provider approval requests. J5code
tracks the exchange a person answered. DrKreshel records pending questions and ties an answer
to later outcomes. These designs add useful parts of a decision record.
[Almeida's decision service](https://github.com/almeidagabriel01/t3code/blob/e768e949e2c26abf7dabf8fe2271086cb98a8f87/apps/server/src/decisions/DecisionService.ts#L44-L108) and [decision-record comparison](orchestration-landscape-forks.md#2-a-record-of-decisions)

The Symphony's document card also keeps the question's context, dates each appended human
verdict and preserves it in Git. A bot inbox or a notice can direct a person to an outstanding
question. The source readings leave timing and live delivery open.
[Decision queues](orchestration-landscape-forks.md#3-a-queue-of-decisions-for-a-person)

## Where the two meet in a merged product

The Symphony's work stops for the owner's decisions, so how the owner learns that something waits
is part of what a merge must keep. Each point below is read in code, not built.

- **A T3 Code thread event as a Symphony notice.** The notice message accepts a kind the plugins do
  not know, and each plugin then says that something waits, with the link
  (`docs/engineering/NOTICES.md`, "Kinds"; each plugin sent one, exit 0, by a hand-written message
  to the stand-ins). A thread would need a page under the project for the link to open.
- **The card queue and agents' questions in T3 Code's page.** Its coordinator watches thread
  states and picks a title by status
  (`t3code/apps/web/src/components/ThreadNotificationCoordinator.tsx:147-158`); cards and
  questions would be a second source in it, under its two settings.
- **T3 Code's milestones as a feed.** A program subscribed to its webhooks could write the
  Symphony's notice message and hand it to the plugins; the milestones are kept in memory, so a
  restart loses what was not yet read.
- **The relay as one more way.** A plugin could post to the relay so that a card reaches T3 Code's
  phone app; it needs the relay hosted, upstream's or the fork's.
- **The Mac app's count.** It reads `/api/projects`, which must carry T3 Code's threads before it
  can count them ([the desktop app](merge-desktop.md#the-choice)).
- **Who is told.** A device, a person of a group, or both: [remote access](merge-access-and-identity.md)
  and [projects, sessions and agents](projects-sessions-agents.md) bear on it.

The plugins read one line on their input, so any server that writes the message can use them. By
the line counts behind [one backend](../../engineering/analysis/merge-one-backend.md#the-choice)
(counted, nothing built):

- **T3 Code's server as the one backend** keeps its page coordinator, settings and relay link, and
  leaves the Symphony's routing by person and kind to write again in TypeScript: the Symphony's
  notices code, plugins included, counted at `b28ecf796`, is 2,801 lines of Rust and 5,627 lines
  of tests.
- **The Symphony's server** keeps the plugins and that routing; T3 Code's thread events come from it
  only once it carries T3 Code's features, and the phone push is lost unless the link to T3 Connect
  is rebuilt in Rust (`t3code/apps/server/src/cloud/`, pairing, T3 Connect and tunnels: 9,697 lines,
  and `t3code/apps/server/src/relay/`, which publishes agent activity to the relay: 974 lines).
- **One server starting the other, or both kept**, adds no notice code and leaves two notice paths
  and two sets of settings side by side.

## How it was measured

The Symphony's code and documents were read at `b28ecf796` and checked again at `b67d872b2`, 100
commits later: every line citation of the repository is numbered at `b67d872b2`, and each statement
about the Symphony holds there. The trials ran against `b28ecf796` or the installed release, as each
says, and their figures were not taken again.

One trial, the notices trial, run on 2026-12-01 on one machine with a load average above 200, every
process on loopback. Each limit is said once, where it applies.

### Where the words come from

The T3 Code titles are from
`t3code/apps/web/src/components/ThreadNotificationCoordinator.tsx:147-158`, the review guide's from
`t3code/apps/web/src/components/pullRequest/guide/PullRequestGuideRunCoordinator.tsx:91-150`, the
phone's from `t3code/infra/relay/src/agentActivity/agentActivityPayloads.ts:114` and
`agentActivityAlerts.ts:121-126` beside it. A usage limit is a provider's rate or usage limit
(`t3code/docs/user/thread-sidebar.md:75`), a guest's message waits for approval
(`t3code/docs/user/guest-links.md:3`), and a review guide is described in
`t3code/docs/user/source-control.md:53`. The Symphony's words are from the module doc of
`apps/symphony-server/src/notices.rs` and from `docs/engineering/NOTICES.md` ("The server's part").
T3 Code keeps its two settings in the browser's storage under `t3code:client-settings:v1`:
`notificationMode` is `off` (the default), `notifications`, `sound` or `notifications-and-sound`,
and `inAppNotificationsEnabled` is false by default.

### T3 Code's page

T3 Code's server at `ec128fa4f9` (its 0.1.13 build) ran on loopback with a data folder of its own
(T3 Code's `--base-dir`), under the real home folder of the account, the default runtime mode set
to ask for approval. Its start-up checks therefore ran the Claude Code and Codex programs installed
under that home, signed in with the machine's own sign-ins and reading that person's Claude Code
and Codex set-up, and the six model turns below went through that Claude Code sign-in. The
project was a made-up git repository of one commit, `t3-project`. Threads were started by T3
Code's command line (`t3 thread start`) on the Claude provider with Claude Haiku 5.5 at the lowest
effort: six model turns in all. One headless Chrome profile (dark, 1440x900), paired with the
server (admitted with a one-time code), had the notification permission granted for the page. A
script the page loaded first wrapped `Notification`, the sound player and the tab's icon, and
recorded every call, title change and toast.

Headless Chrome keeps every tab visible and focused, so the first finished turn (t3-1) gave a sound
and no notification, as the code says. From t3-1b on, the script made the page read as hidden and
unfocused, the two values the coordinator reads. A notification the page made itself while hidden
was recorded, which shows the meter works. No notification was shown by the operating system: what
is counted is the call that makes one. Each event was made once (n=1).

| Step | Page | Event | Notifications | Sound | Tab icon | Toast | Mark |
|---|---|---|---|---|---|---|---|
| t3-1 | visible, focused | turn finished | 0 | 1 | no change | not recorded | Done |
| t3-1b | hidden (emulated) | turn finished | 1 `Thread completed` | 1 | count set, cleared on focus | none | Done |
| t3-2 | hidden | approval waits | 1 `Approval needed` | 1 | set, cleared | none | Approval |
| t3-3 | hidden | the agent's question waits | 1 `Input needed` | 1 | set, cleared | none | Input |
| t3-4, no turn | hidden | Stop pressed on t3-3 | 0 | 0 | no change | none | none; the thread reads "Run interrupted · Stopped by user" |
| t3-5, no turn | hidden | the approval thread's agent process ended | 1 `Thread failed` | 1 | set, cleared | none | Failed |
| t3-6, control | hidden, both settings off | turn finished inside the watch | 0 | 0 | no change | none | Done |
| t3-7 | visible, focused; notifications off, toasts on | another thread's turn finished | 0 | 0 | none | 1 `Thread completed`, `Open thread` | Done |

Every notification was made with the browser's own sound turned off (`silent`), the page playing
its own; its body was the thread's title. The sounds were buffers of 0.60 s (completion) and 0.71 s
(the others). The tab's icon became a red count 4 times of 4 and came back 4 times of 4 on focus.
The settings' keys and defaults were read from the stored settings after each change. In the
pictures, "Evaluation" is the label the trial gave its environment, the banner "Evaluation is
overloaded" is T3 Code's warning of a loaded machine
(`t3code/apps/web/src/components/sidebar/SidebarHostPressureWarning.tsx:171`), and the model chip
belongs to the empty new-thread box, not to the threads. The picture of the settings shows the
first setup; a later picture of the "off" state shows toasts on, the state after the control, and
is not used. T3 Code's delay from event to notification was not
measured. Its phone push, Live Activities, the desktop app's badge, the permission request and its
refusal over plain http, and the usage-limit, guest-request and review-guide notices were read, not
run: the phone and the badge need a T3 Connect sign-in and the relay upstream hosts.

### The Symphony's server and plugins

The machine's one server, the server that serves every project registered on a machine (the
installed release, at commit `fcf4515d4`; the commits between it and `b28ecf796` touch notices only
in tests), served a scratch machine folder and project on loopback. A server started for one
checkout with `--port` tells no one, by the module doc of
`apps/symphony-server/src/notices.rs`; that was read, not run, and the trial used the one server.
No release ships the plugins, so the three were built from the source at `b28ecf796` (with
`cargo build --offline --release`, test dependencies removed from the copies) and run under that
release. Three stand-ins on loopback took their requests: HTTP for Slack and WhatsApp, and an SMTP
server. Email and WhatsApp took the loopback address from their own documented settings. Slack has
no such setting, so it ran through a stand-in `curl` that rewrote its one Slack address to the
stand-in and refused any other; the plugin itself was unchanged. Two made-up people formed one
group, mapped as the board's default, each told by a different way for each kind, so every event
made two requests. Nothing reached a phone or a real service, and WhatsApp's template words live at
Meta, so they were not seen.

Each event was made by a script that took a start time (Python's `time.time()`), made the event and
watched the stand-ins. The waits run from that time to the second request, by the stand-ins' own
clock: for cards they agree with the git commit times, while the question and verdict starts rest on
the start time alone. Git keeps a commit's time to the whole second, which is why the second set
of card waits differs a little from the first. Fourteen events were timed:

| Event | n | Requests at the stand-ins | Wait, start time to the 2nd request, s, min / median / max |
|---|---|---|---|
| A card added to a document and committed (one of them approved and then reworded to wait again; four from the page test) | 8 | 2 each | 0.8 / 3.9 / 9.4; from the commit's second 1.1 / 3.9 / 9.4 |
| An agent's line to the owner on a task | 3 | 2 each | 2.1 / 2.3 / 3.5 |
| A reviewer's verdict asking for changes | 3 | 2 each | 2.1 / 3.7 / 7.4 |
| A card with the Slack stand-in answering 503 once | 1 | Slack 503 then sent 60.2 s later with the same id; mail sent | not counted |

A second card made to wait again, approved and then given an agent's question, was told 28 s
before the commit the script made, as the server reads the files as saved; no save time was kept,
and it is not among the eight.

Controls, each of which had to read zero and did:

| Control | Watched for, s (wall clock, loaded machine) | Requests |
|---|---|---|
| Two unrelated commits, while cards waited | 698, 896 | 0 |
| A task line addressed to no one | 59 | 0 |
| A task line to `@orchestrator` | 147 | 0 |
| A task moved to blocked on the owner's decision | 83 | 0 |
| A card approved | 86 | 0 |
| Seven agents going stale or leaving | not timed | 0; the server's notice lines then were cards, questions and verdicts alone |
| The one server restarted | until the next event, 3.4 min | 0 (41 before) |
| Notices turned on with 6 cards already waiting | not timed | 0: the first look takes what stands as told |

The two long windows are a watch loop slowed by the load, not a setting. Each control was made
once.

What arrived, with every request the stand-ins took: Slack 21 (7 hand-written, 14 from the
server), mail 18 (5 and 13), WhatsApp 13 (7 and 6); a hand-written message that is not JSON, or is
for another way, sends nothing. The plugin's CPU is for each of three hand-written messages (user
and system, with the shell and `curl`, at the 10 ms resolution of the timer):

| Way | What the service is sent | Size as sent, bytes, min / median / max | CPU s per attempt, n=3 |
|---|---|---|---|
| Slack | `POST /api/chat.postMessage` with the bot token, a direct message to the member id, unfurling off | 180 / 193 / 200, n=21 | 0.06 / 0.06 / 0.06 |
| Email | one SMTP mail from `Symphony <from>`, one text part, `Message-ID` from the notice's id, `Auto-Submitted` | 538 / 569 / 581 declared to SMTP, n=18 | 0.02 / 0.02 / 0.03 |
| WhatsApp | `POST /<phone number id>/messages`, a template whose one parameter is the link | 297 / 301 / 304, n=13 | 0.02 / 0.03 / 0.03 |

Hand-written messages to each plugin: a held notice and a kind it does not know were sent (exit 0);
a message that is not JSON, or one for another way, exit 1; a stand-in answering 503 made the Slack
and WhatsApp plugins exit 75, and one answering 404 made them exit 1. That the server then drops a
notice after an exit 1 is read, not run, as are held notices from the server, which need a
signed-in person's write. The server's log holds 33 `NOTICE` lines: two "sent" for each of the 16
events told (the 14 timed, the card told before its commit and the card refused once), 32 in all,
and 1 "not sent this time" for the refused attempt. Links carry the machine's tailnet name
(written `NAME` here) though the server listened on loopback.

### The Symphony's page and the Mac app's source

The Home page ran in the same headless Chrome, hidden by the same emulation, while three cards were
added with the notification permission granted, then one card with the permission left at its
default. Granted: 3 notifications of 3, titled `11 cards wait on you`, `12 …`, `13 …`, each with
the first card in the queue as its body, not the new one, and the tag `review-waiting`. Default: 0
notifications and 0 requests for permission.

`GET /api/projects`, which the Mac app reads every 2 seconds, returned 10 cards waiting, 3 owner
questions and the newest verdict, 3 times of 3, identical; the trial kept no time for these reads,
and their 10 matches Home's count after the events, before the page test's four cards. The app's
badge, which would read 13 (10 cards and 3 questions), and its notices were read, not run.

Pictures of Home, the queue and the board were taken before and after the events (dark,
1440x900). The header's Activity mark showed a dot after the events, but later pictures of Home
taken after new cards show none, so the dot is not tied to a card.

## Not established

- That any operating system notification appeared, in either system: only the calls were counted.
- T3 Code's delay from an event to its notification.
- T3 Code's phone push, Live Activities and widgets, and the relay's delivery and retries.
- T3 Code's desktop badge; the Symphony's Mac app badge and its notices.
- Anything reaching a real Slack workspace, mailbox or WhatsApp number, and the template words Meta
  holds.
- Held notices from the server, held tasks among them; a notice to the person at the machine by
  the name they gave themselves; the server dropping a notice after a refusal; a private server's
  silence.
- T3 Code's usage-limit, guest-request and review-guide notices.
- T3 Code's permission request, and its refusal over plain http.
- The Symphony's Activity toasts.
- How either system behaves with several people, or several devices, at once.
- Whether a person notices any of it, or acts on it.
- How the Symphony's waits read on a machine that is not loaded.
