# The desktop app

The product requires both a local factory and remote factory access on iOS, Android, macOS,
Linux and Windows. Recommend the shared Rust engine and existing React web/desktop workspace,
with Tauri 2 as the first desktop packaging candidate. Compare existing T3 mobile/RN and target
WebView UI over the same Rust core with SwiftUI on iPhone and Kotlin/Compose on Android before
choosing mobile UI, as described in
[local and connected factories](../../engineering/analysis/local-and-remote-factories.md).
Desktop service lifetime, mobile foreground hosting and remote control are separate contracts;
neither a phone wrapper nor the current Mac shell supplies them all. This proposal preserves
task/thread/review behavior and native integrations without copying a whole desktop runtime.

## Conditional desktop-shell comparison

The comparison and options below concern a T3 fork's desktop packaging. They do not select the
five-platform implementation or satisfy standalone phone execution.

If the product becomes a fork of T3 Code (its own copy of T3 Code's code), the recommended
desktop app is A, T3 Code's app renamed, not B, the Symphony's Mac shell. A is recommended in a
narrow form: built on the owner's Mac, with no installer, signing, updates or other platforms
unless a later card says so. The choice arises only if
[the retained backend option](../../engineering/analysis/merge-one-backend.md#merge-backend) takes
T3 Code's server, in a fork that keeps merging T3 Code's own changes. That
server is reached by a staged port, with two backends until its last stage.

The reason is that the fork holds T3 Code's app in any case, and that app starts the fork's server
as its child. It is an Electron app (one that bundles its own Chromium and Node.js) for Mac,
Windows and Linux, of 45,942 lines of TypeScript. Its code also holds the desktop setup T3 Code
brings, which A leaves unused. That setup is installers for the three platforms, signed macOS and
Windows builds, an updater, and a release workflow naming 13 secrets and 2 variables for signing.
A gives up two things of the Symphony's Mac shell, a small app of 1,108 lines of Rust. Neither line
count separates how much an app does from what it costs. The shell opens one window per Symphony
server on that server's own pages, so a server's release reaches the window with no app update.
With every window closed, it keeps a count in the dock and the menu bar of what waits on the owner:
decision cards (decisions put to the owner inside a document) and agents' questions. Both are in
the Mac app the owner approved on an earlier card,
[the Symphony's desktop design](desktop-client.md#desktop-client). Carrying them into the fork's
app is code in the fork that nobody has sized. T3 Code's app was only built and packaged unsigned,
and the built app, before any installer, is about 581 MiB (run, n=3). Its web client also ran in a
test program around the macOS system web view, which bears only on B
([the probe](#t3-codes-client-in-the-system-web-view)).

What each app does is read in code. The Symphony was read at commit `b28ecf796` and checked again
at `b67d872b2`, T3 Code at `ec128fa4f9`; neither app was launched, since a launch opens windows on
the owner's machine. The evidence narrows the choice and does not decide it:
[the owner decides](#the-choice) between A and B on the card there.

## The Symphony's Mac app

A Symphony server is the one program on a machine that serves every project registered there: its
documents and its board, as web pages under `/<id>/` (`AGENTS.md`). The board is where work is
filed as tasks that agents carry out; a card is a decision put to the owner inside a document.
What waits on the owner is the cards waiting for an answer and the questions agents asked them on
tasks (`apps/symphony-desktop/src/follow.rs`, its module doc). The app, read, not run:

- **A window per server**, a web view on that server's `/`, hidden rather than closed when its
  window is closed (`apps/symphony-desktop/src/bin/symphony-desktop/app.rs:119-124`, `:166-188`).
  The pages are the server's own, so a server's release reaches the window with no app update.
- **This Mac's server, found.** The app reads the record the running server leaves in the machine
  folder and follows the port it names (`apps/symphony-desktop/src/servers.rs:125-133`). It starts
  no server.
- **Other servers, added by address.** `symphony-desktop add URL` saves a server only if it
  answers with a Symphony project list (`apps/symphony-desktop/src/servers.rs:138-161`). The
  admission rule takes plain `http://` to loopback or the tailnet (the private network Tailscale
  makes between one person's machines), by address or `*.ts.net` name
  (`apps/symphony-desktop/src/address.rs:1-15`).
- **What waits, counted.** A follower, a loop inside the app, reads each server's
  `GET /api/projects` every 2 seconds (`apps/symphony-desktop/src/follow.rs:24`,
  `apps/symphony-desktop/src/read.rs`) and adds up the cards waiting and the agents' questions,
  with every window closed. The total is the dock badge and the title of a menu-bar item listing
  each server and project (`apps/symphony-desktop/src/bin/symphony-desktop/app.rs:79-97`).
- **Notices.** The follower decides when a rise in that count, or a verdict on a task (what a
  reviewing agent records after reading the task's work), deserves a notice. The notice is a line
  on standard error, the program's error output, not a macOS notification, so none of the app's
  notices reaches the owner (`apps/symphony-desktop/src/bin/symphony-desktop/app.rs:299-309`).
  The one script the app puts in every page makes the page's notification permission read as
  denied (`apps/symphony-desktop/src/notification.ts`). What each system notifies, and through
  what, is [notices](merge-notices.md#the-desktop-app).
- **No bridge from page to app.** The window stays on its server's origin (the scheme, host and
  port a page is served from); a link to any other `http` or `https` address, every new window and
  every download open in the system browser; any other scheme is refused
  (`apps/symphony-desktop/src/navigation.rs:23-44`).

What it does not have, each read: an installer, a developer signature, an updater, other platforms
(the binary refuses to open off macOS, `apps/symphony-desktop/src/bin/symphony-desktop.rs`). Its
guide lists what is not built yet: notices through the notification centre; screens of its own,
drawn by the app rather than a server (the list of servers, adding one, a server that does not
answer); renaming and removing a server; ⌘1 to ⌘9; and an install recipe
(`apps/symphony-desktop/AGENTS.md`, "Not in it yet"). None of that work was sized.

**How it is built and delivered.** It is built from a clone with `cargo build`
(`apps/symphony-desktop/README.md`, "Getting it"); the one build found is signed ad hoc by the
linker, a signature with no developer identity. A Symphony release carries five programs and the
client, not the app (`crates/symphony/src/machine/release.rs:36`), and no release build of it
exists to measure ([the Symphony's app](#the-symphonys-app)). By scc (a counter of code lines), the
folder holds 1,108 non-test Rust code lines in 11 files; it took 15 commits in the four weeks
before `b28ecf796` and none from there to `b67d872b2` ([code sizes](#code-sizes)).

## T3 Code's desktop app

`t3code/apps/desktop` is package `@t3tools/desktop` 0.1.13, product name "T3 Code (Beta)", on
Electron 44.10.1, packaged by electron-builder 26.16.1 and updated by electron-updater 6.8.9
(`t3code/apps/desktop/package.json`). Upstream is T3 Code's own repository and publisher, which a
fork merges from.

### What it starts and what it shows

Read, not run:

- **Its own server, as a child.** On launch it runs the bundled T3 Code server with the Electron
  binary as Node.js, its settings passed on an extra input, file descriptor 3
  (`t3code/apps/desktop/src/backend/DesktopBackendConfiguration.ts:567-590`). It waits for the
  server to answer, restarts it when it stops and stops it on quit
  (`t3code/apps/desktop/src/backend/DesktopBackendManager.ts:41-58`).
- **One server per T3 home.** T3 Code keeps its state in a folder it calls the T3 home. When any
  other live server holds it, T3 Code's background service or another such as `t3 serve`, the app
  shows an error and quits (`t3code/apps/desktop/src/app/DesktopApp.ts:237-252`). Its message
  offers stopping that server, or setting a separate `T3CODE_HOME` and pairing with the running
  server (`t3code/apps/desktop/src/backend/DesktopHomeOwner.ts:99-132`). Pairing admits a device
  to a server by a one-time link or token ([remote access](merge-access-and-identity.md)).
- **Its own copy of the client.** One window loads the client the app carries, from `t3code://app`
  (`t3code/apps/desktop/src/window/DesktopWindow.ts:465`, loaded at `:929-934`;
  `t3code/apps/desktop/src/electron/ElectronProtocol.ts:15-16`), with a token so its own server
  needs no pairing (`t3code/apps/desktop/src/backend/DesktopLocalEnvironmentAuth.ts`).
- **Other machines.** Saved environments, servers started over SSH, backends in WSL (Windows
  Subsystem for Linux), and exposure of the local server to the network or Tailscale
  (`t3code/apps/desktop/src/ssh/`, `t3code/apps/desktop/src/wsl/`,
  `t3code/apps/desktop/src/backend/DesktopServerExposure.ts`).
- **Badge and notices.** A dock badge counts threads with new notifications, set from the page
  (`t3code/apps/desktop/src/ipc/methods/notificationBadge.ts`). `t3code/apps/desktop/src` names
  no tray (menu-bar) item and no Electron notification ([code sizes](#code-sizes)). Notices are the
  page's own: a sound when the setting asks for one, a toast while its window is in front, else a
  system notification if the page's notification permission is granted
  (`t3code/apps/web/src/components/ThreadNotificationCoordinator.tsx:159-213`).
- **With the window closed.** On macOS the app stays alive
  (`t3code/apps/desktop/src/app/DesktopLifecycle.ts:296-306`) and the window and its page are
  destroyed (`t3code/apps/desktop/src/window/DesktopWindow.ts:1095-1104`), so its notices stop.
  Upstream's guide says closing the last window stops the local server
  (`t3code/docs/user/remote-access.md:9`); which holds on a Mac is
  [not established](#not-established).

### What the client gains inside it

The page reaches the app only through `window.desktopBridge`, which 75 non-test files of the web
client name, over 147 `desktop:*` channels (`t3code/apps/desktop/src/ipc/channels.ts`;
[code sizes](#code-sizes)). The groups below are a hand sorting of that file, not trial data; the
last two rows are approximate and hold the remaining 62 between them. The third column is
upstream's guides (`t3code/docs/user/browser.md:8`, `t3code/docs/user/remote-access.md:24,37`,
`t3code/docs/user/cli.md:12`):

| Group | Channels | What a browser tab of the same client has instead |
|---|---|---|
| Built-in browser panel and port forwarding: tabs, profiles, element picking, annotation, recording, agent control, passkeys, cookie import | 55 | the panel, its tabs run by a windowless Chromium on the server's machine and streamed to the page |
| SnapShots, T3 Code's capture of any window by a global shortcut | 13 | none |
| SSH environments | 11 | remote access by pairing or T3 Connect, the hosted account and relay of T3 Tools, Inc., which owns T3 Code's marks (`t3code/TRADEMARK.md:7`) |
| Updates of the app | 6 | none: there is no app |
| WSL backends, the `t3` command, server exposure, Apple Speech dictation, macOS permissions | about 16 | none; `t3 serve --lan` or `--tailscale-serve` sets exposure from a shell |
| Window, menus, dialogs, theme, badge, locale, settings stores, activation, sign-in callbacks | about 46 | browser file inputs, browser storage, no badge |

Beyond the bridge the app registers the `t3code://` link scheme, so a pairing link opens in it, and
can be the Mac's default web browser (`t3code/apps/desktop/src/app/DesktopClerk.ts`,
`t3code/apps/desktop/src/app/DesktopWebLinks.ts`). It signs in to T3 Connect through Clerk, a
hosted sign-in service, and keeps secrets with Electron's `safeStorage` (read, not run).

### Updates and platforms

electron-updater checks GitHub Releases on two tracks, Stable and Nightly
(`t3code/apps/desktop/src/updates/DesktopUpdates.ts`); nightly installs look first in
`releases.atom`, then in an `update-feed` release, then in the GitHub API
(`t3code/docs/operations/03_release.md:22`). The repository it checks is fixed when the app is
built (`t3code/scripts/build-desktop-artifact.ts:2731-2753`), so a fork's app checks only the
repository its own build names.

The packager builds a dmg (a disk image) and a zip for macOS (arm64, x64, universal), an AppImage
(a one-file app) and a deb (a Debian package) for Linux, and an NSIS installer (an installer
program) for Windows
(`t3code/scripts/build-desktop-artifact.ts`, `createBuildConfig`). Upstream published 898 releases
in the nine months fetched. Figures written x / y / z below are the least, the median and the most:
over the last 90 days the gap between stable releases was 0.07 / 3.54 / 13.59 days (20 gaps), and
over the last 30 days 1 / 4 / 7 nightlies came out a day ([releases](#upstream-releases)). The
folder took 233 commits in the four weeks before the commit read.

### Size, and what a release needs

The unsigned arm64 app built for this evaluation is 609,466,323 bytes, about 581 MiB (median of 3
builds), of which 249,280,484 bytes are the Electron framework and 194,846,639 the built web client
([inside the app](#inside-the-packaged-app)). Upstream's v0.1.13 downloads are 218.4 to 234.4 MiB
for macOS, 350.8 to 377.0 MiB for the Windows installers, 188.8 to 198.9 MiB for the Linux debs and
236.2 to 244.1 MiB for the AppImages ([releases](#upstream-releases)). On a Mac it needs macOS 13
or later ([its property list](#inside-the-packaged-app)), and a thread needs at least one
authenticated provider (a coding agent T3 Code drives), which can be set up from the app's
Settings (`t3code/docs/user/install.md:7`). What a build needs is in
[building](#building-t3-codes-desktop-app).

Signing is where a release starts. `release-desktop.yml` names 13 secrets and 2 variables, all for
Apple's and Microsoft's signing ([what names upstream](#what-names-upstream)):

- Six are Apple's: a Developer ID certificate (Apple's identity for apps handed out outside its
  store) and its password; the key for notarisation (Apple's check of a signed app, which macOS
  asks of a downloaded copy), in three parts; and a provisioning profile (Apple's file tying an
  app's identity and permissions to a developer team).
- Seven are for Azure Trusted Signing, Microsoft's hosted signing of Windows programs.
- The variables are the Apple team id and the domains for passkey sign-in.

Unsigned, the build made here passes `codesign --verify` and is rejected by `spctl --assess`, the
check Gatekeeper (the macOS guard on downloaded apps) applies (run, n=1). A fork's release would
need its own provisioning profile and bundle id (the reverse-domain name macOS knows an app by)
and, to keep T3 Connect, a sign-in instance and relay of its own (read, not run).

### What carries upstream's name

Upstream's identifiers (its GitHub repository, the bundle id `com.t3tools`, the domain `t3.codes`,
the product name with its stage, "T3 Code (Beta)" or "T3 Code (Nightly)", the `t3code://` scheme,
and Clerk) appear in 47 distinct non-test files of the desktop app, its packager, the shared package
and the release workflows ([what names upstream](#what-names-upstream), with where the name is
set): by a recount of the desktop trial's saved list, 28 under `t3code/apps/desktop`, 11 in
`t3code/packages/shared`, and three release workflows and five packaging scripts. The visible name
is counted apart: "T3 Code" appears as text a person reads, outside comments and tests, in 40
desktop files, by the rule of
[the rename replay](../../engineering/analysis/merge-upstream-tracking.md#the-rename-replay), a
trial that renamed T3 Code's visible names and merged four weeks of upstream into the result. Both
are counts of files a rename touches once, not a cost at each merge.

Two effects of a rename reach a person, both stated by the rebrand sizing (a written analysis of a
rename made for this evaluation; not tried, not read in code): a new bundle id is a different app
to the system, so keychain items and notification permissions do not carry over; and a new link
scheme gives the page a new origin, so what the client keeps in browser storage starts empty unless
the rename carries it over, as upstream already does for an earlier name of its own
(`t3code/apps/desktop/src/app/DesktopLegacyLocalStorage.ts:24`). Upstream's trademark policy sets
its duties "if you publish or distribute a fork, custom build, website, package, app store
listing, or derivative project" (`t3code/TRADEMARK.md:15`), the first being "Use your own
branding" (`:17`). What it means is
[licence and marks](../../operations/analysis/merge-licence-and-marks.md#the-marks); what a rename
costs at each merge is
[keeping up with upstream](../../engineering/analysis/merge-upstream-tracking.md#the-rename-a-fork-owes-replayed).

## T3 Code's phone app

`t3code/apps/mobile` is an app for iOS and Android on Expo 58.0.26 (a toolkit for React Native
apps) and React Native 0.88.1 (`t3code/apps/mobile/package.json`). Read, not run: it is a client
only, reaching servers by a pairing link or QR code or through T3 Connect, and background push
comes only through upstream's T3 Connect relay (`t3code/docs/user/mobile-notifications.md:7`). It
ships under T3 Tools' names and bundle ids (`t3code/apps/mobile/app.config.ts:80-100`), was
neither built nor run, and took 875 commits in the four weeks before the commit read
([code sizes](#code-sizes)). It matters here because the Symphony's own desktop design was asked
how an iPhone app would shape it, and its answer kept the phone as a later card of its own
([its card](desktop-client.md#desktop-client)); it is no part of the card below. Push and the
relay are [notices](merge-notices.md) and [remote access](merge-access-and-identity.md).

## T3 Code's client in the system web view

This section bears on B, the shell showing the fork's client, and shows nothing about A. The probe
is a trial that loaded T3 Code 0.1.13's web client, from a T3 Code server on the same machine, in
its own harness: a Swift test program around the macOS system web view, the component the
Symphony's app also shows its pages in. The app itself was not built or run
([the probe](#the-web-view-probe)).

The harness differs from the app's web view, read in code
(`apps/symphony-desktop/src/bin/symphony-desktop/app.rs:166-188` against the harness's source):
its store is not kept between runs, where the app keeps the default store; it records the page's
console and puts in no notification stub; it allows every navigation, where the app keeps a window
on its server's origin; it asks WebKit not to slow a background page and, by a private call, turns
off WebKit's check of whether a window is covered, where the app does neither and hides a closed
window; and its window is transparent, on screen at a place off every display, never taking the
keyboard. Even so, a page whose window was not on screen was slowed (one animation frame in about 4 s).

What happened, in the harness, each with its n (the controls: three scratch Symphony pages drew
there 9 of 9 times with no page error, and every step ran again in headless Chrome):

- **Load.** The client loaded and landed on its pairing page, unpaired (10 runs).
- **Pairing**, the admission of a device by a one-time link or token. By link 3 of 3 and by typed
  token 3 of 3 when the forwarder in front of the server passed the `Host` header (the address the
  page asked for) on unchanged. Behind a forwarder that rewrote `Host`, the case that matters when
  one address fronts both servers, 2 of 3; the third showed T3 Code's "Something went wrong" screen
  until one scripted reload, for a cause not established. So 8 of 9 reached the app without help
  and one failure is unexplained; nine runs are too few for a rate.
- **Session.** Stayed signed in over a reload and a second load of the root in 10 of 10 runs, within
  one harness process; no relaunch was tried.
- **Live connection.** The client's WebSocket to the server was accepted and stayed open through a
  30-second hold in 10 of 10 runs (31.1-32.0 s). Behind the forwarder that rewrote `Host`, the web
  view's, with the session cookie, were accepted 13 of 13 times (3 runs) and headless Chrome's
  refused as not signed in 27 of 27 times (1 run): the web view marked them as coming from the same
  site, which matches T3 Code's origin check
  (`t3code/apps/server/src/auth/EnvironmentAuth.ts:800-818`, read; [the headers](#the-web-view-probe)).
- **Pages.** The thread list, a thread opened by its address, settings, the diff view and the
  terminal drew, as in headless Chrome (3 web view runs, 1 Chrome run).
- **A model turn.** One real turn (n=1), through the Claude Code installed under the account's
  real home folder ([the disclosures](#the-web-view-probe)); its one-word reply was drawn 15.5 s
  after sending (wall clock, loaded machine) without a reload. Chrome was not run for this step,
  so the time has nothing to compare with. Token-by-token streaming was not shown.
- **What the web view lacks.** Media devices (so no microphone button), idle callbacks, the file
  pickers and `userAgentData` were absent in 10 of 10 runs; headless Chrome had them all.
  Microphone, clipboard writes and notifications were not exercised.

![After pairing, T3 Code's composer shows no microphone button, in the probe's harness around the system web view, not the Symphony's app](merge-desktop/t3-client-paired-webview.webp)

![The same page in headless Chrome, with the microphone button beside the model picker](merge-desktop/t3-client-paired-chrome.webp)

In Chrome the microphone button sits between the model picker and the send button; the web view
has nothing there, at twice the scale (one page at two scales, not two layouts). The yellow
"Evaluation is overloaded" notice is T3 Code's own warning that the machine its server runs on,
which the probe named "Evaluation", is under severe load
(`t3code/apps/web/src/components/sidebar/SidebarHostPressureWarning.tsx:45`). The thread's "+1 -0"
change is the probe's own edit of its fixture project, not the model's.

![A thread opened by its address, with the prompt and its one-word reply, in the probe's harness around the system web view, not the Symphony's app](merge-desktop/t3-client-thread-webview.webp)

![The same thread in headless Chrome](merge-desktop/t3-client-thread-chrome.webp)

What the app's code says about showing those pages, read, not run: its navigation rule keeps a
window on its own server's origin, so T3 Code's pages show in it with no code change only when the
server it follows serves them on its own origin (`apps/symphony-desktop/src/navigation.rs:23-34`);
and `add` refuses a server that is not a Symphony (`apps/symphony-desktop/src/servers.rs:138-161`).
What `Host` and `X-Forwarded-Host` (the header by which a forwarder passes the original address
on) must carry when one address fronts both servers is
[remote access](merge-access-and-identity.md#behind-one-address).

## Side by side

Every cell is read in code unless it says run.

| What a desktop app gives | T3 Code's app (A) | The Symphony's Mac app (B) |
|---|---|---|
| A window, and what it shows | has (read): one window, on its own copy of the client | has (read): one window per server, on that server's own pages |
| A window per server at that server's release | has not (read): the client is the app's, at the app's release | has (read) |
| Start at login | has not (read: no `setLoginItemSettings` or `openAtLogin` in `t3code/apps/desktop/src`) | has not (read: no login item in its source) |
| System notices | the page's own, while its window is open and permission is granted (read) | has not (read): decided by the follower, printed on standard error; the page's own read as denied |
| Count with every window closed | has not (read): a dock badge set from the page only | has (read): dock badge and menu-bar item |
| Deep links | has (read): `t3code://` | has not (read): no link scheme |
| Updates | has (read): GitHub Releases, Stable and Nightly | has not (read); the pages update with each server |
| An installer | has (read): dmg, zip, NSIS, AppImage, deb | has not (read) |
| Signing | upstream signs macOS and Windows, not Linux (read); the build made here is unsigned and `spctl` rejects it (run) | ad hoc by the linker, as the one build found shows (inspected, not run) |
| Other platforms | has (read): Windows and Linux | has not (read): refuses off macOS |
| A server it starts | has (read): its own, as a child | has not (read): finds this Mac's running one |
| Several servers | has (read): saved environments, SSH, WSL, pairing | has (read): added by address, loopback or tailnet |
| What it shows offline | its client is in the app, so the window draws with no network (read); what it shows for an unreachable environment was not read | a server that does not answer is greyed in the menu with when it was last reached; its own screen for that is not built (read) |
| The client's desktop functions | has (read): the bridge, 147 channels | has not (read): no bridge; in the probe's harness the web view lacked media devices and file pickers (run, 10 runs) |
| Non-test code lines (scc; scope and cost not separated) | 45,942 TypeScript in 184 files | 1,108 Rust in 11 files |

The rows for A describe T3 Code's app as upstream ships it; A as recommended builds it on the
owner's Mac and turns on no installer, signing or update ([a later card](#what-a-later-card-decides)).

**If the backend card is answered A, the shell has work of its own, read in code and sized by
nobody.** It adds a server only if `GET /api/projects` answers a Symphony project list, and T3
Code's server already answers that path with its own project snapshot
(`t3code/packages/contracts/src/environmentHttp.ts:824`), so one of the two servers must serve its
list at another path. The fork's server must write the machine record the shell reads
(`apps/symphony-desktop/src/servers.rs:125-133`). The count must take in T3 Code's threads waiting
on the owner. Posting system notices is unbuilt in the shell under every answer.

## Paperclip’s browser installation

Paperclip at `7636441c46` supplies a web application manifest and serves its React client from the
Node server. A browser can install that client as a standalone web app. The source inventory
found no native desktop shell comparable to the two packages measured here. It gives a person a
way to open the board separately without supplying the native app, signing and updater that this
decision covers. [Paperclip architecture](paperclip-evaluation.md#how-paperclip-is-built) and
[web app manifest](https://github.com/paperclipai/paperclip/blob/7636441c46/ui/public/site.webmanifest).

## What the earlier answers asked for

The owner's approved cards that bear on a desktop app, each in plain words:

- **The Symphony's desktop design** asks for a thin shell whose windows show each server's own
  pages at that server's release, following several servers, with a count and notices while no
  window is open; an Apple developer account only once the app runs on a second machine; and its
  own few screens in Dioxus, a Rust interface framework; the Symphony's client is React
  (`apps/symphony-web/package.json`), so those screens are an open point
  ([its card](desktop-client.md#desktop-client)).
- **The release run on GitHub** runs a release's checks on GitHub's machines, and no secret goes
  to GitHub ([its card](../../workflow/analysis/release-pipeline.md#release-run-on-github)).
- **How a release reaches a machine**: each release ships in parts, built on the machine now and
  by a hosted build later ([its card](../../engineering/analysis/plugin-delivery.md#release-delivery)).
- **Where PostgreSQL comes from**: the Symphony depends on an installed PostgreSQL and does not
  manage it ([its card](../../operations/analysis/postgresql-binary-source.md#postgresql-binary-source)).

The shell meets the first design by construction, since the design's requirements are its own.
Against it, A does not show each server's own pages at that server's release, keeps no count with
every window closed, has no notices then (the shell decides them and prints them on its error
output only), and opens 147 channels from page to app, all read in code; built on the owner's Mac
with nothing signed, it keeps the Apple account point ([side by side](#side-by-side)).

## What a later card decides

Three decisions arise only under A. They are named here and not posted.

- **Whether and how to publish the app**: signing and notarisation, the update feed, the
  platforms, and where signing runs. Upstream signs in GitHub Actions with 13 secrets and 2
  variables ([what names upstream](#what-names-upstream)); the approved release run says no secret
  goes to GitHub; the approved desktop design puts the Apple account off until the app runs on a
  second machine. No signed or notarised build was made, and signing off GitHub was not tried. A
  Windows build has no board: in the backend's first stage, as sized, the fork's server makes sure
  the Symphony's programs run, and the Symphony's board, server and process tools do not compile
  for Windows (the code that compiles only on Unix is 73 files and 37,653 code lines, counted at
  `b28ecf796` in the sizing of the backend card's answer B, which its audit reproduced). A, as
  recommended, distributes nothing, so that later card keeps those two verdicts or names them as
  overturned.
- **The count and notices across servers with every window closed**, written as fork code in T3
  Code's app or not. `t3code/apps/desktop/src` has no tray item and no Electron notification
  ([code sizes](#code-sizes)); the Symphony's follower and its rule exist in Rust. Not sized, and
  no replay carried fork code in `t3code/apps/desktop` over a merge.
- **Whether the app owns the machine's server or attaches to the long-lived one**, the one server
  agents use with every window closed. The app quits when another server holds its T3 home and
  offers a separate T3 home and pairing (read); if it owns the server, the server stops when it quits. A
  second T3 Code server, as measured, has a memory footprint at ready of 459.9 / 487.1 / 514.0 MiB
  (least / median / most), footprint not resident memory, counting its short-lived claude and
  codex processes (node alone 339.4 / 364.5 / 387.1) (run, n=7, tiny fixtures and no agent, each
  server with a data folder of its own (T3 Code's `--base-dir`) under the real home folder of the
  account, so those processes were the Claude Code and Codex programs installed there reading that
  person's set-up, on a machine at a load average near 203 with runs overlapping, so that trial
  gives no wall-clock time as a property of either system;
  [one backend](../../engineering/analysis/merge-one-backend.md#the-server-cost-trial)); the merged
  server was not built, so its footprint is not known. Not tried, not sized.

## Other desktop implementations in the checked forks

Rudder at `6dde216` adds an Electron lifecycle with server startup, account exchange, packaging
and update source for three platforms. Normal packaged entry requires its hosted account. The
smoke build has a separate entry path. It has no measured shared commit with Paperclip, so its
ancestry gap is unknown. It is not a priced replacement for either desktop choice here.
[Account policy](https://github.com/undertone0809/rudder/blob/6dde216ab4219d28fe0321a9c8d55fbd5c53a925/desktop/src/identity-startup-policy.ts#L52-L78)
.

Pult and `13kparkin/t3code` add separate Electron clients. The latter's explicit packaging path
targets Windows and includes WSL launch handling. Legioncode adds a Rust tao/wry shell and
sidecar, whose runtime must be built and selected. These are source implementations, not signed,
packaged trials made in this evaluation. No added client establishes the Symphony shell's waiting
count and notices with all windows closed or all of T3 Code's bridge behavior. The card therefore
still weighs T3 Code's app against the existing thin shell, with signing, publication, updates and
other platforms left to their own later decisions.
[Pult desktop](https://github.com/ashakirzianov/pult/tree/e3caddd7aa225c9bba459d6f13a3597e181cb836/apps/pult/desktop)
,
[board desktop](https://github.com/13kparkin/t3code/tree/7c347587254d034afbdb78ef9f7c1a0aa60b37ba/apps/board/electron)
and
[Legioncode's Rust workspace](https://github.com/9thLevelSoftware/legioncode/tree/6678f169a044229f30bb833f4bc8db12ab2a133a/rust)
.

## The choice

This card is asked only if the backend card is answered A (T3 Code's server, by a staged port: the
Symphony's capabilities, its board, cards, documents and the rest, moved into T3 Code's server one
stage at a time, inside a fork of T3 Code) and
[the client card](../../engineering/analysis/merge-client.md#merge-client-base), which asks whose
web client is the base, is not answered B (the Symphony's client, with T3 Code's kit). Then the
product ships one desktop app: T3 Code's app kept in the fork under the product's own name, or the
Symphony's Mac shell kept beside the fork. What weakens A: its unsized fork code (the
count with every window closed, and attaching to the machine's long-lived server); 233 upstream
commits in four weeks to `t3code/apps/desktop`, the folder that fork code would sit in, against 15
to the shell's folder; and no board on Windows during the backend's stages. B would rise if a run
of the fork's app against the merged server, kept as the machine's long-lived server, showed that
the app can only own that server or must run a second one; and if what the owner means by a
desktop setup is an installable, signed Mac app rather than T3 Code's app and bridge, which B with
sized packaging, signing and update work could meet. B would fall further if a run of the shell in
its own kept store showed T3 Code's session lost across a relaunch, or a hidden window slowed.
Under backend answer B, C or D, or client answer B, the card is not needed and the approved shell
stands; under client answer C (each client keeps its pages) it is still asked and its
recommendation becomes B.

- [ ] **merge-desktop-app** — What you install and open on your Mac in place of a browser tab: T3 Code's desktop app, renamed and merged with the rest of the fork, or the Symphony's menu-bar app that counts what waits on you with every window closed. Under either answer nothing is signed or sent to another machine; whether, when and where the app is ever signed and published is a later card. Once the product is a fork of T3 Code, which desktop app does it ship? A: T3 Code's app, renamed, built on your Mac, with no installer, signing, update feed or other platforms unless a later card says so. B: the Symphony's Mac shell, showing the fork's pages from the server it follows. Recommended: A, because under the recommended backend the fork holds T3 Code's desktop app in any case (45,942 TypeScript lines, merged with the rest of the fork) and that app starts the fork's server as its child, while the shell starts no server and stays a second program of 1,108 Rust lines outside what the fork merges (both counts measure scope as well as cost). Approve and say A or B in the note, or comment. Not needed if **merge-backend** is B, C or D, or **merge-client-base** is B. *After:* merge-client-base, merge-backend. [[analysis/merge-desktop#The choice]]
  [2026-12-03 16:34] agent — Posted for the board task `docs/t3code-merge-evaluation`.

    **What was measured.** T3 Code's desktop app is 45,942 non-test TypeScript lines and the Symphony's shell 1,108 of Rust (scc, the same in 3 runs). Upstream changed the app in 233 commits in four weeks; the shell took 15 in the same weeks. Its identity stands in 47 files, 28 of them under `t3code/apps/desktop` (a recount of the trial's saved list), and its release workflow names 13 signing secrets and 2 variables. T3 Code's client in the probe's harness around the system web view, not the Symphony's app: 8 of 9 pairings without help, signed in over a reload in 10 of 10 runs within one process, its socket held in 10 of 10, media devices and file pickers absent in 10 of 10. Neither desktop app was launched: what each does is read in code.

    **A, T3 Code's app renamed.** The product's desktop app is T3 Code's Electron app, kept in the fork under the product's own name and merged from upstream with the rest of the fork. It carries its own client, reaches desktop functions through a bridge (browser-panel tabs run natively for the local machine, window capture, SSH and WSL environments, Apple Speech dictation) and starts the fork's server as its child (read in code). As put here it is built on your Mac and gives no installer, signed build or update; their code stays in the fork, unused. It adds the desktop's own identity files and their conflicts, not a second codebase: in the rename replay (a trial that renamed T3 Code's visible names by a codemod, a script making one kind of edit everywhere, and merged four weeks of upstream into it) 3 of 37, 2 of 65, 9 of 182 and 11 of 76 weekly conflicted files were under `t3code/apps/desktop` (a recount; one four-week window of 6,424 commits, weeks of unequal size), mechanical only because the patch held nothing but codemod output; no replay carried hand-written fork code in that folder. A new bundle id is a different app to the system (by the rebrand sizing, not tried). It gives up what the approved Mac app does: a window per server at that server's release, and the count with every window closed, since T3 Code's app has no tray item and its notices come from the page, which closing the window destroys (the shell decides notices with every window closed, but today only prints them on its error output). Carrying the count into the fork's app is fork code nobody sized. The app quits when another server holds its data folder (what T3 Code calls its home), so attaching to the machine's long-lived server is fork code nobody sized, and if it owns the server, the server stops when it quits. While the backend's stages last, the fork's server makes sure the Symphony's programs run (that backend's first stage as sized), so a Windows build has no board, and PostgreSQL stays a separate install.

    **B, the Symphony's Mac shell.** The product keeps the Symphony's Mac app: one window per server on that server's own pages, a dock and menu-bar count across servers with every window closed, other servers added by address. It finds this Mac's running server and starts none; once the work below is done it would show the fork's client as a web page with no bridge (read, not run). It gives none of T3 Code's setup (no installer, signing, updater, Windows or Linux app; sized by no one). It needs work nobody sized: the project-list path T3 Code's server already uses, the machine record, T3 Code's waiting threads in the count; posting system notices is unbuilt in it under every answer. In the probe's harness, never the app, T3 Code's client loaded and paired 8 of 9 times without help (6 of 6 with `Host` kept; one unexplained failure behind a forwarder, recovered by one reload), stayed signed in and held its socket in 10 of 10 runs, and drew threads, settings, the diff view and the terminal; it lacked media devices, idle callbacks, the file pickers and `userAgentData`. One real model turn (n=1). Not tested: the session across a relaunch in the app's own kept store, a hidden window, notices, clipboard, microphone.

    **Why A.** Under the recommended backend the fork exists, and the product takes its own name in any case ([the product's name](../../design/analysis/product-name.md)), so A adds files and conflicts, not a codebase, while B keeps a Rust program beside a TypeScript fork; what holding T3 Code's desktop folder unbuilt, or deleting it at each merge, costs the fork under B was not measured. A also keeps in the product the code of the desktop setup T3 Code brings (the packager for three platforms, the updater, the release workflow) and the bridge's desktop functions, where B has none of them; as put here A turns none of that setup on. The rename under A rests on the product taking its own name, not on T3 Code's trademark policy, whose duties are set "if you publish or distribute a fork, custom build, website, package, app store listing, or derivative project" (`t3code/TRADEMARK.md:15`). B's case is cost and the way back (small, built, approved, distributes nothing, overturns nothing); it does not carry, because the step with no way back is distribution, which A does not contain, so A can be dropped at the cost of the work done. What would change it: **merge-client-base** answered C (each client keeps its pages) makes B the answer here, since the shell shows whatever the fork's server serves on its origin, both clients, while how T3 Code's app would show the other client was not read or sized; you saying that the count and notices with every window closed, or a window per server at its release, are needed and are not to be written into the fork's app; or the backend's staged port (the Symphony's capabilities moved into T3 Code's server one stage at a time) stopping for long with the board still a Rust program. The evidence narrows the choice and does not decide it: it is a choice of product direction, and you decide.

    **Earlier verdicts checked.** **desktop-client**, approved 2026-11-11: "[2026-11-11 16:24] owner · approved — A", on the question as restated at 15:44, whose A is "a thin shell whose windows show each server's own pages, with its own screens in Dioxus". Under A the product's app carries its own client, the layout that card's B offered ("the whole Dioxus client compiled into the app") and that was not chosen (an inference from the code, not a run), and it loses the count with every window closed and the shell's decided, not yet posted, notices: that is what A would overturn of it. Of the answers of 15:26, "4. once it does." (the Apple account, once the app runs on a second machine) is kept, because A distributes nothing; "3. Yeah, why not dioxus." is an open point after **client-framework**, not counted as overturned; the iPhone question ("But considering there will be an iOS app desired to exist too, how would this shape or change the decided upon solution here?") decides nothing. **release-run-on-github**, approved 2026-11-18: "Yes, correct", on a card that says "No secret goes to GitHub."; untouched by A as put here, and the later card on publishing keeps it or names it overturned. **release-delivery**, approved 2026-11-12 with the note "We will move to B in the future.", followed by a sentence putting that off for now; it would limit A's form if the app were ever published (server and client in one bundle updated whole) and decides nothing here. **postgresql-binary-source**, approved 2026-11-15 with a note that begins "C. This project should only depend on it being available, not manage it's installation for now." and goes on to later build options; A's app cannot carry PostgreSQL while the board keeps it, and it decides nothing between A and B. **server-socket-hand-over**, approved 2026-11-15: "A"; it bears on the one long-lived server B attaches to, is overturned by **merge-backend** A unless it is rebuilt in Node, and does not decide this card. **server-framework**, approved 2026-11-14: "A"; overturned by **merge-backend** A, not by this card, and named because B keeps a Rust desktop program after the Rust server retires. **client-framework**, approved 2026-11-14: "Should be moved ro React. Typescript. Will need linting and type checking tooling, as well as vite."; consistent with A, it decides nothing here. **symphony-mark**, approved 2026-11-15: "C"; whether the product keeps the Symphony's name and mark is asked in [the product's name](../../design/analysis/product-name.md) and is decided by neither option here; under A the mark the product carries goes into app icons as well.

    **Where the detail is.** [[analysis/merge-desktop#The Symphony's Mac app]], [[analysis/merge-desktop#T3 Code's desktop app]], [[analysis/merge-desktop#T3 Code's client in the system web view]], [[analysis/merge-desktop#Side by side]], [[analysis/merge-desktop#What a later card decides]], [[analysis/merge-desktop#How it was measured]], [keeping up with upstream](../../engineering/analysis/merge-upstream-tracking.md#the-rename-replay), [the backend card](../../engineering/analysis/merge-one-backend.md#merge-backend), [the client card](../../engineering/analysis/merge-client.md#merge-client-base).

Whichever app the product keeps carries
[the product's name](../../design/analysis/product-name.md); what present users depend on in the
Mac app is [what a merge must carry over](../../operations/analysis/merge-migration.md).

## How it was measured

The Symphony's code and documents were read at `b28ecf796` and checked again at `b67d872b2`, 100
commits later: every line citation of the repository is numbered at `b67d872b2`, and each statement
about the Symphony holds there. The trials ran against `b28ecf796` or the installed release, as each
says, and their figures were not taken again.

Two trials are owned here, the desktop trial and the web view probe, both run on 2026-12-01. The
channel groups in [what the client gains](#what-the-client-gains-inside-it) are a hand sorting of
`t3code/apps/desktop/src/ipc/channels.ts`, not trial data, and the phone app's versions are read
from its `package.json`. The machine is a 16-core Apple silicon Mac on macOS 26.6, which ran other
work at a one-minute load average of 45 to 238 during the desktop trial.

### The desktop trial

T3 Code was read and built at `ec128fa4f9`, the Symphony read at `b28ecf796`, with Node.js 26.13.1,
pnpm 12.14.0 (telemetry off), Rust 1.99.0, Swift 6.4, Electron 44.10.1 and electron-builder 26.16.1.
No app was launched and nothing was signed.

Each build ran under `/usr/bin/time -l`: user plus system CPU seconds of the process and every
descendant it waited for, peak resident memory of the largest process, and wall clock. A detached
grandchild would be missed. Controls, n=3: `true` 0.00 / 0.00 / 0.00 CPU s and a Node.js loop of
5e8 steps 5.75 / 5.77 / 5.77, so the meter moves. CPU seconds count a process's own work and hold
under load better than wall clock, though contention may have raised the packaging's system time
(21 to 27 of its 49 to 56 CPU seconds). The scc and grep counts were each run three times to check
the tool gave one answer; it did every time.

Run: the counts over T3 Code's desktop folder; the bundle compile and each native helper three
times; an unsigned arm64 app three times with electron-builder's `dir` target (an unpacked `.app`,
no dmg or zip), no signing variables and no update repository; a zip of each; read-only inspection
(`du`, `stat`, `codesign`, `spctl`, `plutil`, an archive header reader); one anonymous fetch of
every public release of upstream's repository; and a read-only search of the machine for a built
Symphony app.

#### Code sizes

scc's code column over tracked files, the same in 3 runs; the Symphony's folder was counted at
`b28ecf796`, and no commit from there to `b67d872b2` touches it:

| | All tracked files | Non-test files |
|---|---|---|
| T3 Code `t3code/apps/desktop` | 306 TypeScript files, 84,893 lines; 22 JavaScript, 2,747 | 184 TypeScript files, 45,942 lines; 14 JavaScript, 1,713 |
| T3 Code packaging and release (`wc -l`) | `t3code/scripts/build-desktop-artifact.ts` 4,325; `release.yml` 1,631; `release-desktop.yml` 944 | |
| Symphony `apps/symphony-desktop` | 20 Rust files, 2,889 lines; 1 TypeScript, 16 | 11 Rust files, 1,108 lines; 1 TypeScript, 16 |

Bridge counts, the same in 3 runs: 147 `desktop:*` channels in
`t3code/apps/desktop/src/ipc/channels.ts`; 75 non-test files of `t3code/apps/web` name
`window.desktopBridge`; 0 files of `t3code/apps/desktop/src` name a tray or Electron's native
notification. Commits by `git log` in the four weeks before T3 Code's head commit (from 2026-11-03):
233 to `t3code/apps/desktop`, 15 to `apps/symphony-desktop`; 875 to `t3code/apps/mobile`, recounted
read-only by the same rule for this document.

#### Building T3 Code's desktop app

Packaging also builds a Swift dictation helper and a Rust resource monitor, so it needs cargo,
clang, make, `sips` and `iconutil`; a whole build from source was not measured.

| Step | n | CPU s least / median / most | Output |
|---|---|---|---|
| Desktop bundle compile (annotation CSS, then `vp pack`) | 3 | 4.22 / 4.47 / 4.49 | 30 files, 31,226,398 bytes (8,575,678 without source maps), identical each run |
| Apple Speech Swift helper, cold module cache | 3 | 71.76 / 76.62 / 81.22 | arm64 binary, 141,440 bytes |
| Apple Speech Swift helper, warm module cache | 3 | 2.63 / 2.68 / 3.45 | the same |
| Resource monitor Rust helper, fresh target folder | 3 | 34.75 / 35.99 / 36.95 | 563,264 bytes |
| Repackaging an unsigned app, `dir` target, arm64: server, client and Rust helper already built; Swift helper compiled again on a warm module cache | 3 | 49.06 / 52.29 / 55.89 | the `.app`, 609,466,195 to 609,466,451 bytes |
| Zip of the app (`ditto -c -k`) | 3 | 29.62 / 30.64 / 31.27 | 267,478,872 / 267,479,019 / 267,479,192 bytes |

The repackaging figure is not the cost of building the app. It leaves out the server and client
builds, done before the trial, and the Rust helper's compile: a failed first attempt (`spawn vp
ENOENT`, as the packager calls a global `vp`) had compiled it, and each measured run's log shows
cargo finishing in about a second. The Swift helper is compiled again into each run's new stage
(read in code, `t3code/scripts/build-desktop-artifact.ts:2478-2501`; the Swift compiler prints
nothing on success, so the logs neither show nor rule out the step), on the module cache the
trial's compile runs had filled. Runs 2 and 3 reused run 1's downloads. The 81.22 s cold Swift run
is not labelled cold and its cache setup is not recorded; its time and memory are of the cold
runs' order.

Wall clock, loaded machine: bundle compile 7.7 to 8.3 s, packaging 263 to 326 s, cold Swift helper
115 to 195 s. Peak resident memory of the largest process: bundle compile 921.9 / 943.8 / 954.2 MB,
packaging 419.1 / 432.0 / 466.9 MB.

#### Inside the packaged app

The three builds differ only in the server's V8 bytecode cache (its JavaScript as compiled ahead by
V8, the engine of Node.js and Chromium); every other part is byte-identical. `app.asar` is
Electron's packed archive of the app's own code.

| Part | Bytes (median of 3) | Files |
|---|---|---|
| Whole `.app` (du 595,720 KiB) | 609,466,323 | 229 |
| Electron framework (Chromium and Node.js) | 249,280,484 | 15 |
| Helper apps and update frameworks | 1,778,379 | 26 |
| Main executable | 51,920 | 1 |
| `app.asar`, packed | 278,490,060 | 1 |
| `app.asar.unpacked` (native modules, fonts, models) | 36,652,507 | 126 |
| The server's V8 bytecode cache | 11,395,112 | 40 |
| Resource monitor (Rust) | 563,264 | 1 |
| Apple Speech helper (Swift) | 141,440 | 1 |
| Other resources (Chromium licences, a native package of the Cursor SDK, a library T3 Code's server depends on, `t3code/apps/server/package.json`; the icon) | 31,042,614 | 15 |

Inside the archive, packed plus unpacked: the built web client 194,846,639 bytes; production
packages 65,801,020; the server's code 24,815,998; the repository's `patches/` folder 18,354,306;
the desktop main and preload code 8,575,678 without source maps.

**Signature.** `Signature=adhoc`, `TeamIdentifier=not set`, identifier `com.t3tools.t3code`;
`codesign --verify` exits 0; `spctl --assess --type execute` answers rejected. No `app-update.yml`,
as no repository was given. Minimum system macOS 13.0; link schemes `t3code` and `t3code-dev`.
The local zip of 267,479,019 bytes is 0.17% larger than upstream's signed nightly arm64 zip of
267,028,031 bytes, built 13 commits earlier: a size cross-check, not a reproduction.

#### Upstream releases

One anonymous fetch: 898 releases from 2026-03-02 to 2026-12-01, of which 55 stable, 764 nightly,
60 preview and 19 other. Over the last 90 days, 20 gaps between stable releases of 0.07 / 3.54 /
13.59 days; over the last 30 days, 1 / 4 / 7 nightlies a day (n=30 days). Every stable and nightly
release since October 2026 carries 27 to 28 assets; over the whole period the count ranges from 13
to 28. The stable arm64 dmg grew from 151.4 MiB at v0.1.1 (2026-10-21) to 226.4 MiB at v0.1.13
(read from the asset sizes in the trial's saved release list, not a figure its check stated). The
macOS assets are signed and notarised, the Windows assets signed, the Linux assets unsigned.

| Asset | v0.1.13 (2026-11-26), MiB | Nightly of 2026-12-01, MiB |
|---|---|---|
| macOS dmg, arm64 / x64 | 226.4 / 234.4 | 265.0 / 273.0 |
| macOS zip, arm64 / x64 | 218.4 / 226.4 | 254.7 / 262.6 |
| Windows installer, x64 / arm64 | 377.0 / 350.8 | 444.3 / 417.9 |
| Linux AppImage, x86_64 / arm64 | 244.1 / 236.2 | 276.6 / 268.8 |
| Linux deb, amd64 / arm64 | 198.9 / 188.8 | 237.6 / 225.9 |

#### What names upstream

A grep of non-test files in `t3code/apps/desktop`, the packager, `t3code/scripts/lib`,
`t3code/packages/shared/src` and the three desktop release workflows, the same in 3 runs; the
product-name pattern matches only the names with their stage. Secrets and variables by name:
`release-desktop.yml` 13 secrets
(`CSC_LINK`, `CSC_KEY_PASSWORD`, `APPLE_API_KEY`, `APPLE_API_KEY_ID`, `APPLE_API_ISSUER`,
`MACOS_PROVISIONING_PROFILE` and seven `AZURE_*`) and 2 variables (`APPLE_TEAM_ID`,
`CLERK_PASSKEY_RP_DOMAINS`).

| Pattern | Files | Lines |
|---|---|---|
| `pingdotgg/t3code` | 7 | 11 |
| `com.t3tools` | 10 | 15 |
| `t3.codes` | 7 | 12 |
| Product name with its stage | 4 | 6 |
| `t3code://` or `"t3code"` | 17 | 23 |
| Clerk | 20 | 158 |
| Distinct files, all patterns (34 without Clerk) | 47 | |

A file can match several patterns, so the 47 distinct files are fewer than the per-pattern sum. The
folder split, 28 under `t3code/apps/desktop`, 11 under `t3code/packages/shared` and 8 others
(three workflows, `t3code/scripts/build-desktop-artifact.ts` and four files of
`t3code/scripts/lib`), is a recount of the trial's saved list for this document, not a figure a
check stated. The product name is set at `t3code/apps/desktop/package.json` (`productName`),
`t3code/apps/desktop/src/app/DesktopEnvironment.ts:89`,
`t3code/scripts/build-desktop-artifact.ts:2800-2804` (the nightly name and the fallback) and
`:2894-2911` (the macOS permission strings).

#### The Symphony's app

Every installed release manifest from release-2026-11-16 to release-2026-11-27 lists the server,
`tasks`, `agent-send`, `symphony`, from release-2026-11-22.2 `tasks-move`, and the client, and no
desktop app; the main checkout's build folder holds none. One debug build exists in the build
folder of another worktree (a second checkout of the repository), at commit `fcf4515d4`: 10,007,968
bytes, signed ad hoc by the linker, linking only system frameworks. It was inspected read-only and
never run. It is no release build and is not comparable with T3 Code's packaged app; no release
build was made, so none is measured.

#### Its limits, and where the audit left it

- Neither desktop app was launched. Every runtime behaviour (notifications with the window closed,
  the menu-bar item, the updater, the browser panel, start-up cost, memory) is read in code, not
  observed.
- 49.06 / 52.29 / 55.89 CPU s (n=3) is the cost of repackaging an unsigned arm64 `dir` target from
  an already-built server, client and Rust helper, with the Swift helper compiled again on a warm
  module cache (read in code). It is not the cost of building the desktop app. The cold helper
  builds are 71.76 / 76.62 / 81.22 CPU s (Swift) and 34.75 / 35.99 / 36.95 CPU s (Rust).
- The Symphony Mac app's size is that of one debug binary (10,007,968 bytes) from another worktree
  at `fcf4515d4`. No release build was measured, so no release-against-release size comparison can
  be made.
- Upstream download sizes are of signed, notarised assets built from another commit. The local zip
  being 0.17% larger than the nightly zip is a size cross-check, not a reproduction.
- Upstream identity appears in 47 distinct files (per pattern 7, 10, 7, 4, 17, 20); the
  per-pattern sum, 65, counts a file once for each pattern it matches.
- Download sizes differ by platform (v0.1.13 and the 2026-12-01 nightly): macOS 218-273 MiB,
  Windows installers 351-444 MiB, Linux debs 189-238 MiB, Linux AppImages 236-277 MiB.
- Only macOS and Windows builds are signed upstream. Linux artifacts are unsigned.
- T3 Code's desktop quits when another server holds its T3 home, and its message offers either
  stopping that server (for the background service, `t3 service uninstall`) or setting a separate
  `T3CODE_HOME` and pairing.
- The release cadence comes from one fetch of public data on 2026-12-01. 27-28 assets per release
  holds only since October 2026.
- The code-line counts measure scope as well as cost: T3 Code's desktop carries features the
  Symphony app does not have.

One audit, an independent reading of the trial against what it was asked, looked at it and found
faults to put right (verdict: repair). The repair was applied and checked by a further reading
("repaired after my fixes"); the check settled that only the Rust helper was prebuilt for
packaging and that the Swift helper was compiled again, and a later restore check found the
trial's account whole. There was no second audit.

### The web view probe

**The harness.** A Swift program around the macOS system web view (WebKit 21624.5.1.11.3, macOS
26.6.2), driven by commands on its input, with a store that is not kept, a script recording the
page's console, no notification stub, every navigation allowed, the page's background scheduling
turned off, and a borderless transparent window ordered in (put on screen) off every display, never
made key, with WebKit's occlusion detection turned off by its private
`_setWindowOcclusionDetectionEnabled:` call. Step 0 showed why: with no window ordered in, the page
draws in snapshots but reports itself hidden, runs one animation frame and 9 to 10 timer ticks in
about 4 s, although the background scheduling was turned off in all four of its modes; only the
window ordered in with occlusion detection off gave a visible page. The Symphony's app sets its
web view up differently, read in code and not run: the default kept store, a notification stub
that answers denied, a navigation rule keeping its server's origin, WebKit's default scheduling
and occlusion detection, and a closed window hidden
(`apps/symphony-desktop/src/bin/symphony-desktop/app.rs:119-124`, `:166-188`). T3 Code 0.1.13 ran
from the evaluation's build at `ec128fa4f9`, on loopback, with a data folder of its own (T3 Code's
`--base-dir`) under the real home folder of the account, so its start-up checks ran the Claude Code
and Codex programs installed there, its one model turn ran that Claude Code, and both read that
person's set-up (the disclosures below). Loopback forwarders logged every request and socket
upgrade with its headers: one kept `Host`, one rewrote it to the server's own address and sent no
`X-Forwarded-Host`. Headless Chrome 158, through
Playwright 1.64.1, ran the same steps as the control. In the table, 101 is the server accepting a
socket upgrade (the request that opens the live connection) and 401 its refusal as not signed in;
`Sec-Fetch-Site` is the header by which a browser says whether a request comes from the page's
own site.

| Step | Web view (harness) | Headless Chrome | n |
|---|---|---|---|
| Control: three scratch Symphony pages | 9 of 9 drawn, no page error; feed socket 101 with `Sec-Fetch-Site: same-origin`, 9 of 9 | not run | 9 |
| Load unpaired | lands on the pairing page; socket 401 | the same | 10 / 3 |
| Pair by link, `Host` kept | 3 of 3 | 1 of 1 | 3 / 1 |
| Pair by typed token, `Host` kept | 3 of 3 | 1 of 1 | 3 / 1 |
| Pair by link, `Host` rewritten | 2 of 3 at once; the third showed "Something went wrong" until one scripted reload 93 s later, cause not established | cookie set, every socket upgrade 401, stuck on "Still connecting" | 3 / 1 |
| Pairing link loaded while already on the pairing page | did not pair on that load; paired after one scripted reload | stayed on the form (no reload scripted) | 1 / 1 |
| Session kept over a reload and a second load | 10 of 10, within one process | 2 of 2 with `Host` kept; 0 of 1 rewritten | 10 / 3 |
| Socket held through 30 s | 10 of 10 (31.1-32.0 s) | 2 of 2 with `Host` kept (30.7 s); 0 of 1 rewritten | 10 / 3 |
| `Sec-Fetch-Site` on socket upgrades | 103 of 103, `same-origin` | 0 of 56 | 159 upgrades |
| Upgrades with the cookie behind the `Host`-rewriting forwarder | 13 of 13 got 101 (3 runs) | 27 of 27 got 401 (1 run) | 40 |
| Settings page | drawn, 10 of 10 | drawn 2 of 2 with `Host` kept | 10 / 3 |
| Thread list, a thread, the panel of surfaces, the diff view, the terminal | drawn | drawn | 3 / 1 |
| One model turn | reply drawn at +15.5 s (wall clock, loaded machine) with no reload; no streaming shown | not run | 1 |
| Features the client checks for | no media devices (no microphone button), idle callbacks, file pickers or `userAgentData`; notifications, clipboard writing and WebGL2 present | all present, microphone button shown | 10 / 3 |

Two pairs of its pictures are in [the probe's section](#t3-codes-client-in-the-system-web-view);
the web view's are 2880 by 1800, the Chrome ones 1440 by 900. Neither desktop app has a picture,
because neither was launched; the desktop trial's one picture names other projects and is not used.

Its limits, as the audits settled them:

- Measured in the trial's own Swift harness around the system web view (WebKit 21624.5.1.11.3,
  macOS 26.6.2), not in the Symphony Mac app, which was not built or run; the harness differs in
  store (not kept), user script, notification stub, navigation (all allowed), scheduling policy
  (off) and window (transparent, off every display, never key, occlusion detection off by a
  private call).
- Counts: pairing by link 3 of 3 and by form 3 of 3 with `Host` kept, 2 of 3 behind a
  `Host`-rewriting forwarder; one failure in 9, unexplained, too few for a rate; in it the page
  asked to reload and no request reached the forwarder until a scripted reload 93 s later, which
  recovered it. The link loaded on the pairing page did not pair until one reload.
- Session kept over a reload within one process only (10 of 10 web view runs); no relaunch.
- Socket held 30 s in 10 of 10 web view runs; one one-word reply (n=1) appeared live without a
  reload; no token-by-token streaming shown.
- `Sec-Fetch-Site`: the web view 103 of 103, headless Chrome 158 (Playwright 1.64.1) 0 of 56,
  loopback `http` only; Safari, Firefox, headed Chrome, Electron, iOS and non-loopback or `https`
  origins not measured.
- "A proxy that rewrites `Host` works for the web view and not for Chrome" holds for page and
  socket on one loopback origin through a test forwarder (13 of 13 against 27 of 27, 3 runs against
  1); a proxy that passes `Host` or `X-Forwarded-Host` passes both by T3 Code's code; no Symphony
  proxy was built.
- Missing in the web view: media devices (no microphone button), idle callbacks, the file pickers,
  `userAgentData` (10 web view runs against 3 Chrome runs); microphone, clipboard writes,
  notifications under the app's denied stub, and T3 Code's Browser and Device surfaces were not
  exercised.
- In the harness, threads, settings, the diff view and the terminal drew in 3 web view runs and 1
  Chrome run (settings in 10 web view runs).
- The app keeps WebKit's default background scheduling and hides windows on close; the harness
  turned it off, and its step-0 modes with no window ordered in were slowed even so; the harness
  also turned off occlusion detection, which the app does not. A hidden app window was not
  measured.
- The app as it stands keeps a window on its server's origin and sends other origins to the system
  browser, and `add` refuses a server that is not a Symphony: T3 Code's pages show in it only from
  the Symphony server's own origin, or after a code change (read, not run).
- Disclosures: one permitted model turn ($0.00453679 by T3 Code's provider log) plus T3 Code's own
  title request (cost unrecorded), both through Claude Code under the real home folder from a
  working folder whose path names the account, so nothing can be said about what reached the
  provider; a second server under a scratch home started Codex and Claude Code there and, most
  likely through T3 Code's own maintenance check, fetched a 17,268,664-byte package index from
  Homebrew's public host; the first server ran the owner's login shell; a transparent window was
  ordered in off every display.

Two audits looked at the probe, both with the verdict repair and agreeing. The repair was applied
and checked ("repaired after my fixes"). The one difference between the audits, the socket hold,
was settled from the raw close records: 31.1-32.0 s for the web view (the second audit had
truncated it to 31.1-31.9) and 30.7 s for Chrome.

### Borrowed trials and recounts

Three figures come from trials other documents own, and one statement from an analysis whose
audit did not test it and that no trial tried: "a new bundle id is a different app to the
system", with what does not carry over, is the rebrand sizing's (the evaluation's written sizing
of a rename, audited once and repaired, no second audit), kept here to keychain items and
notification permissions, since `t3code/apps/desktop/src` sets no login item. The
trademark policy's words are the fork obligations trial's (one audit, repaired and checked, no
second audit; no legal advice, and the policy read is the repository's file at `ec128fa4f9`, the
website not fetched;
[licence and marks](../../operations/analysis/merge-licence-and-marks.md#how-it-was-measured)). The
visible name's count (40 desktop files) and the weekly conflicts are the rename replay's (two
audits, repaired and checked; one four-week window of 6,424 commits, weeks of unequal size;
nothing was built;
[keeping up with upstream](../../engineering/analysis/merge-upstream-tracking.md#the-rename-replay)).
The server's memory footprint is the server cost trial's (two audits, repaired and checked;
[one backend](../../engineering/analysis/merge-one-backend.md#the-server-cost-trial)). Two splits are
recounts made for this document from saved lists: the 47 identity files by folder (above), and
the rename replay's weekly conflicted files (37, 65, 182 and 76 rows), of which 3, 2, 9 and 11
paths begin `t3code/apps/desktop/`; by the list's own class column, week 4's 11 are 10 translation
catalogues and 1 other, and weeks 1, 2 and 3 hold 2, 1 and 1 tests. The conflicts were mechanical
only because the patch held nothing but codemod output.

## Not established

- **Neither desktop app was launched.** Start-up, memory, notices firing, the updater, the menu-bar
  item and what either app does with its window closed are read in code for both; in particular
  whether T3 Code's app on a Mac keeps its server after its last window closes (its code keeps the
  app alive, its guide says the server stops).
- Whether the fork's app can attach to the merged server kept as the machine's long-lived server,
  or must own it or run a second one: not tried, not sized.
- The count and notices with every window closed, written as fork code in T3 Code's app: not sized.
- Signing and notarising the renamed app off GitHub: not tried; no signed build was made; only the
  macOS arm64 `dir` target was built; nothing was run on Windows or Linux.
- What the shell needs to match T3 Code's setup (installer, signing, updater, notices through the
  notification centre, Windows and Linux), and what it needs under `merge-backend` A (the
  project-list path, the machine record, T3 Code's threads in the count): not sized.
- T3 Code's client in the Symphony's app itself: its kept store across a relaunch, a hidden window
  under WebKit's default scheduling, tailnet or `https` origins, notices under the app's denied
  stub, microphone and clipboard; the app's navigation rule never met a T3 Code origin.
- Whether the shell's web view loads a `*.ts.net` server over plain HTTP under the exception its
  property list grants (`apps/symphony-desktop/Info.plist`): read, not tried.
- The cost to the fork, under B, of carrying `t3code/apps/desktop` unbuilt or deleting it at each
  merge: not measured.
- How long `merge-backend` A's stages keep the board in Rust, which sets how long A has no board on
  Windows.
- Whether T3 Code's desktop supervisor itself could start the Symphony's Rust server: not tried,
  and stated neither way.
- The cost of building T3 Code's desktop app from source, server and client included; the size of
  a release build of the Symphony's app.
- The cause of the one failed pairing behind the `Host`-rewriting forwarder.
