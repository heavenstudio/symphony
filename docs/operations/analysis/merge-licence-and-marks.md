# Licence, marks and what a fork owes

T3 Code's MIT licence grants a fork, here T3 Code's code shipped in the Symphony under another
name, the rights it lists on one condition: keeping the copyright and permission notice
(`t3code/LICENSE:7-13`). T3 Code's trademark policy asks a published or distributed fork to
"Remove and replace" T3 Code's name, logos, icons and other branding, and to make it
"unmistakably clear" it is unofficial (`t3code/TRADEMARK.md:15-18`). The policy, read whole,
does not say whether identifiers no user reads, such as the package scope `@t3tools/` or the
`T3CODE_` variables, count as "other T3 branding". Whether to rename them is left to the owner, and
[what carries the name](#what-carries-the-name) says what renaming each one breaks.

Of the 487 third-party packages T3 Code's server, web and desktop apps install to run, the Claude
Agent SDK and Cursor SDK carry a licence file reading "All rights reserved" (counted by the trial).
Both files point to their vendors' own terms. Anthropic's, its Legal and compliance page, is quoted
with no reading, on sign-ins and on running Claude Code in a product, in
[the harness seam](../../engineering/analysis/merge-harness-seam.md#what-the-vendors-pages-say).
None of the statements recorded from that page is on redistributing the SDK, and Cursor's terms
were not read. So whether the two SDKs may be redistributed is not established
([third-party terms](#third-party-terms)). The trial's build of
T3 Code lists 351 third-party licence entries for the web client; 47 declare a licence other than
MIT, the two Cursor SDK packages among them. The Symphony's client packaging stops unless every
bundled package declares MIT, so, as written, it stops on any of the 42 packages among those 47
(read in its scripts: [what the Symphony checks](#what-the-symphony-checks)). Another trial ran
a build of the Symphony's client with T3 Code's interface kit, and it stopped there on an
Apache-2.0 package ([the client](../../engineering/analysis/merge-client.md#the-build-that-was-made)).
T3 Tools, T3 Code's publisher, runs a relay for remote access, a hosted web app for sign-ins,
accounts, analytics on by default, the list of current models, releases and the desktop app's
update feed. So as not to depend on them, a fork hosts each anew, points it elsewhere or drops it, as
[the table of services](#services-upstream-runs) says for each. Each is read in code, not run,
apart from the model list, which T3 Code's server fetched on each of 3 starts
([how it was measured](#how-it-was-measured)).

The Symphony was read at commit `b28ecf796` and checked again at `b67d872b2`, and T3 Code at
`ec128fa4f9`. The page rests on those readings and on one trial of its own that built T3 Code and
watched its network. Texts are quoted, not interpreted, and nothing here is legal advice. This
page decides nothing: its facts bear on
[how a fork of T3 Code is held](../../engineering/analysis/merge-upstream-tracking.md#the-choice)
and on the product's name, asked in [the product's name](../../design/analysis/product-name.md),
both reached from [the entry page](../../product/analysis/merge-evaluation.md).

## The licence

T3 Code is "the open-source control plane for coding agents" (`t3code/README.md:9`), a desktop,
web and mobile app published by T3 Tools Inc. "Upstream" is T3 Code as T3 Tools publishes and
serves it.

`t3code/LICENSE` is the standard MIT text, 21 lines, "Copyright (c) 2026 T3 Tools Inc.", with no
added terms. It grants "the rights to use, copy, modify, merge, publish, distribute, sublicense,
and/or sell copies" (`:7-9`), "subject to the following conditions" (`:10`), and one sentence
follows: "The above copyright notice and this permission notice shall be included in all copies or
substantial portions of the Software" (`:12-13`); lines 15 to 21 are the warranty disclaimer. Of
49 workspace packages, 47 carry no `license` field and are private; the published command-line
package (`apps/server`, named `t3`) says MIT.
There is no NOTICE file at the root. Eight sub-folders carry a licence of their own, all MIT but
one: three ship in the web client (the terminal library Ghostty,
`t3code/native/libghostty-vt/LICENSE`; the Symbols Nerd Font; the Office viewers' glue code from
the opencode project), one is a vendored build cache, and four are mobile-only, among them the
Apache-2.0 library wasm2c (`t3code/apps/mobile/modules/t3-highlights/Vendor/wasm2c/LICENSE`).

T3 Code's build generates a third-party notice list (`t3code/scripts/lib/third-party-licenses.ts`,
configured by `t3code/third-party-licenses.config.json`), shown under Settings, About, Open source
licenses; T3 Code's own notice is not one of its entries. The list records the licence each
package declares and its notice text. The generator stops the build only on a package that
declares no licence, `UNLICENSED` or `proprietary`
(`t3code/scripts/lib/third-party-licenses.ts:861-864`, read, not run): the Claude
Agent SDK's "SEE LICENSE IN README.md" passes, and heads the list in the picture. Packages with no
field get one from the configuration, as the two `@electron-webauthn` packages get MIT
(`t3code/third-party-licenses.config.json:446-461`). The list holds 482 entries (468 packages and
14 other items such as sounds and fonts) across every bundle, mobile included. 351 of them are
marked for the web bundle (340 packages, 11 other items): 304 declare MIT and 47 another licence,
among them the two Cursor SDK packages, whose notice text reads "© Anysphere Inc. All rights
reserved" (counted in the trial's build; [how it was measured](#how-it-was-measured)). The 487
packages of [third-party terms](#third-party-terms), what three apps declare and install, count a
different thing.

![T3 Code's Settings page "Open source licenses", listing 482 third-party notices, with the Claude Agent SDK first and marked "SEE LICENSE IN README.md · Server"](merge-licence-and-marks/t3-settings-open-source-licenses.webp)

The Symphony is this repository's product, a local workspace for building a project with agents
(`README.md:3-7`). It is MIT too: its `LICENSE` is the same text word for word, with a copyright
line naming the owner as an individual, and `Cargo.toml:13` sets `license = "MIT"` for every member.
13 members say `publish = true`: they are the crates the Symphony puts on crates.io, where other
projects install them ([RELEASES](../../workflow/RELEASES.md#packages-on-cratesio)). How the two
notices sit together in one product is a reading this page does not make. Orkas, the third
open-source system the evaluation weighed fusing in, was read at `ac61f61801` for its licence
only: its `LICENSE` is the MIT text as well, "Copyright (c) 2026 Orkas contributors"
(`orkas/LICENSE:3`); what else Orkas asks of a fork is in
[Orkas as a third system](../../product/analysis/orkas-evaluation.md#licence-marks-and-what-leaves-the-machine).

## The marks

`t3code/TRADEMARK.md` (38 lines) opens: "The MIT License in this repository applies only to the
source code. It does not grant any rights to T3 Tools, Inc.'s trademarks, service marks, trade
names, trade dress, or branding" (`:3`). It lists as T3 Tools' marks "The names T3 Code, T3
Connect, and T3 Tools" (`:9`; T3 Connect is T3 Tools' hosted service for reaching a server
remotely, with accounts and phone push); "The T3 wordmark, logos, application icons (including the
brand assets in `assets/` and `T3Wordmark`), and visual trade dress" (`:10`); and "Official domains
(`t3.codes`, `app.t3.codes`) and official package or app store listings" (`:11`). Its official
channels include "`t3` on npm" (`:33`). `t3code/README.md:110-121` and `t3code/CONTRIBUTING.md:143`
repeat it.

Line 15 reads: "You are welcome to fork, modify, self-host, and redistribute the MIT-licensed source
code under the terms of the MIT License. However, if you publish or distribute a fork, custom
build, website, package, app store listing, or derivative project:". Three items follow:

- "Remove and replace the T3 Code name, wordmark, logos, application icons, and other T3 branding
  with your own." (`:17`)
- "Make it unmistakably clear that your project is unofficial." (`:18`)
- "You may include a truthful, plain-text attribution statement noting that your project is
  derived from this repository (for example, "An unofficial fork based on the T3 Code source
  code"), provided you do not use T3 logos or wordmarks, do not adopt "T3 Code" as your project's
  name or domain, and prominently state that your project is unofficial." (`:19`)

Line 25 adds: "T3 Tools, Inc. actively enforces its trademark rights, including through platform
takedowns, domain disputes, and legal action."

What the text does not name: identifiers no user reads (the package scope `@t3tools/`, the
`T3CODE_` variables, the `t3code://` scheme, the home folder `~/.t3`); whether "other T3 branding"
reaches them, it does not say. Nor does it name "T3 Chat", another T3 product, whose linked
account raises the relay's tunnel limit (`t3code/apps/web/src/cloud/managedRelayState.ts:150`);
whether "The T3 wordmark" (`:10`) reaches it, it does not say.

### What carries the name

Counts from the trial unless marked "sizing", the evaluation's separate sizing of a rebrand (both
under [how it was measured](#how-it-was-measured)). "Shipped source" is the source of the apps,
packages and native parts without tests or catalogues (4,700 files); "catalogues" the 33
translation files (11 languages each for web, desktop and mobile); "all" the 9,359 tracked files.
"Named by the policy" cites `t3code/TRADEMARK.md`; "Renaming it breaks" says what stops working
with upstream or with a user's installed data.

| Kind | Count | Named by the policy | Renaming it breaks |
|---|---|---|---|
| "T3 Code" in text | 2,565 occurrences in catalogues, 809 in shipped source | yes (`:9`, `:17`) | nothing technical |
| "T3 Connect" in text | 1,758 occurrences in catalogues, 453 in shipped source | yes (`:9`) | nothing technical |
| "T3 Chat" in text | 401 occurrences in catalogues, 61 in shipped source | not listed | nothing technical |
| Images and icons | 238 tracked image files; 77 files hold the marks, 3 inline drawing components among them (sizing) | yes (`:10`) | nothing |
| `T3Wordmark` component | 23 references | yes (`:10`) | nothing |
| Product name and page title | default product name "T3 Code" (`t3code/scripts/build-desktop-artifact.ts:2803`); page title "T3 Code (Beta)" | yes (`:9`) | nothing |
| Domains `t3.codes`, `t3.chat` | 24 and 4 occurrences in shipped source; `t3.codes` 341 in all | `t3.codes` yes (`:11`) | links to T3's sites |
| Package and command `t3` | one npm package with one command (`t3code/apps/server/package.json`) | yes (`:11`, `:33`) | nothing; while the name stays `t3`, `t3 update` installs upstream's package (`t3code/apps/server/src/cloud/npmRelease.ts:66`) |
| Package scope `@t3tools/` | 7,795 occurrences in shipped source; 11,632 in 4,724 files of all | not said | nothing outside the build; what renaming it costs at an upstream merge is in [keeping up with upstream](../../engineering/analysis/merge-upstream-tracking.md#the-rename-a-fork-owes-replayed) |
| Variables `T3CODE_` and `T3_` | 105 distinct `T3CODE_` names in shipped source (194 in all); 132 distinct `T3_` names in shipped source | not said | users' scripts and service files stop being read |
| Bundle and app ids `com.t3tools.*` | 40 distinct ids, 164 occurrences, in all | not said | keychain items and notification permissions do not carry over (sizing, not tried, not traced in code); the macOS service label is the constant `com.t3tools.t3code.service` (`t3code/apps/server/src/cloud/bootService.ts:65`) |
| Home folder `~/.t3` | default at `t3code/apps/server/src/os-jank.ts:296`; 16 occurrences in shipped source | not said | an existing user's state is not found unless migrated |
| URL scheme `t3code://` | 9 occurrences in shipped source, 79 in all; also `t3code-dev`, `t3code-preview` | not said | upstream's mobile and desktop apps stop opening the fork's pairing links (the links by which a T3 Code server admits a device) |
| Server path `/.well-known/t3` | 9 occurrences in shipped source | not said | upstream's clients stop finding a fork's server |
| `t3code`-prefixed strings | 117 distinct strings, most of them client storage keys | not said | a user's client state (drafts, settings, saved environments) is lost unless migrated |
| Project file `t3.json` | one file name (`t3code/packages/contracts/src/t3ProjectFile.ts:8`) | not said | repositories already configured lose their settings |
| Names with the prefix `t3_` | 113 distinct quoted strings (sizing; a name quoted in two styles counts twice), among them the names of T3 Code's MCP tools (99 tools in all, [one backend](../../engineering/analysis/merge-one-backend.md#b-the-symphonys-server-re-implementing-t3-codes)), metric names and prefixes | not said | agents' prompts and saved client configurations that name a tool stop matching |
| Service keys `"t3/…"` | 290 occurrences in shipped source | not said | nothing; internal |

MCP, the Model Context Protocol, is how an agent calls the tools a program offers; T3 Code's MCP
tools are those its server offers. Service keys name T3 Code's internal services in its code, written
with the TypeScript library Effect. Whether the policy reaches the rows it does not name is the
first open point above; the last column holds whatever the answer.

### The size of a rebrand

The sizing counts lines and catalogue entries in all source outside documentation, tests
included, where the table counts occurrences in shipped source without tests. By that count 2,265
source lines in 788 files and 4,114 catalogue entries in 33 files name T3 Code, T3 Connect or T3
Tools; the bare word "T3" as the brand adds 1,547 lines and 702 entries. The 77 mark files are
icon sources and exports, their copies, mobile icons, marketing images, two installer
backgrounds, the README image and three inline drawing components. The catalogues are keyed by
a hash of the English text (`t3code/docs/internals/14_i18n.md:25`), so renaming a source string
drops its translations unless the keys are recomputed. What a rebrand costs at each upstream
merge is in
[keeping up with upstream](../../engineering/analysis/merge-upstream-tracking.md#the-rename-a-fork-owes-replayed).

## Paperclip’s source and marks

Paperclip’s root `LICENSE` at `7636441c46` states “MIT License” and names Paperclip AI in its
copyright line. Lines 10–11 say “The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.” The root file describes the
source at that commit. Component manifests and the packaged model, tool and service dependencies
have their own provenance. The separate Paperclip inventory records which terms it found and
which it did not inspect. A search for product names is a separate question.
[Root licence](https://github.com/paperclipai/paperclip/blob/7636441c46/LICENSE#L1)
and [Paperclip’s
inventory](../../product/analysis/paperclip-evaluation.md#licence-marks-and-what-leaves-the-machine).

## Third-party terms

Production packages are those an app declares to run, not to build or test. Those installed for
the server, web and desktop apps (179, 357 and 328; 487 distinct by name and version) declare MIT
(417), ISC (18), Apache-2.0 (16) and BSD (11). The other 25: 8 declare nothing (the desktop row
below), 3 declare Apache-2.0 AND OFL-1.1 (the Better Office font packs), 3 point to a licence file
(the Claude Agent SDK and the two Cursor SDK packages) and 11 declare one less common licence each
(heic-to, jszip, dompurify, Inter, and seven after the table). "App" is where the trial's walk
found the package; "the build's list" is the notice list above.

| Package | App | What its files say |
|---|---|---|
| @anthropic-ai/claude-agent-sdk 0.3.321 | server | `LICENSE.md`, its one line: "© Anthropic PBC. All rights reserved. Use is subject to the Legal Agreements outlined here: …"; its source repository reports no licence. T3 Code strips its native binaries and runs the user's own `claude` (`t3code/pnpm-workspace.yaml:155-163`); the build's list places the rest in the server bundle |
| @cursor/sdk 1.5.3 | server, web, desktop | `LICENSE.md:3`: "© Anysphere Inc. All rights reserved. Use is subject to Cursor's Terms of Service". The build lists it in all three bundles and ships a 110-line patch over seven files. [SDK patch](https://github.com/pingdotgg/t3code/blob/ec128fa4f9/patches/%40cursor__sdk%401.5.3.patch). |
| @cursor/sdk-darwin-arm64 1.5.3 | server, web, desktop | declares the same `SEE LICENSE IN LICENSE.md` and carries no licence file; not patched; the build's list places it in all three bundles |
| heic-to 1.5.2 | web | `LICENSE:1-4`: "you can redistribute it and/or modify it under the terms of the GNU Lesser General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version"; loaded as its own lazy chunk (`t3code/apps/web/src/lib/imageCompression.ts:584`) |
| jszip 3.10.1 | web, desktop | `LICENSE.markdown:1-2`: "JSZip is dual licensed. At your choice you may use it under the MIT license *or* the GPLv3 license." |
| dompurify 3.4.17 | web | declares `(MPL-2.0 OR Apache-2.0)`; its files are `LICENSE` (the Apache-2.0 text) and `LICENSE-MPL` |
| Better Office font packs 0.5.0 (three) | web | declare `(Apache-2.0 AND OFL-1.1)`; the OFL texts in the `LICENSES/` folder of `@betteroffice/fonts` say in condition 3: "No Modified Version of the Font Software may use the Reserved Font Name(s) unless explicit written permission is granted by the corresponding Copyright Holder." |
| @fontsource-variable/inter 5.3.0 | web | declares `OFL-1.1`; the interface font |
| Eight desktop packages with no `license` field | desktop | six carry a licence file (MIT, Apache-2.0, or MIT and Apache); the two `@electron-webauthn` packages carry none, and the build's configuration names them MIT |

The seven others declare Unlicense, Python-2.0, BlueOak-1.0.0, 0BSD, MIT/X11, `(MIT AND Zlib)` and
`(MIT OR CC0-1.0)`, one each. What the Claude Agent SDK's and the Cursor SDK's lines ask of a
product that ships them is not settled by their files, which point to vendor terms: Anthropic's
page is quoted, on sign-ins and with no reading, in
[the harness seam](../../engineering/analysis/merge-harness-seam.md#what-the-vendors-pages-say);
Cursor's terms were not read.

Upstream patches 47 packages (`t3code/patches/`, listed at `t3code/pnpm-workspace.yaml:242`). The
trial measured those that carry the parts examined here: besides the Cursor SDK, the diff view
`@pierre/diffs` (Apache-2.0, a 351-line patch over 5 files), `@opencode-ai/sdk` (MIT, 49 lines)
and `@muse-code/sdk` (MIT, 46 lines). The Apache-2.0 text, as T3 Code carries it in
`t3code/apps/mobile/modules/t3-highlights/Vendor/wasm2c/LICENSE`, lists among the conditions of
redistribution "You must cause any modified files to carry prominent notices stating that You
changed the files" (`:98-99`) and, where the work has a NOTICE file, "include a readable copy of
the attribution notices contained within such NOTICE file" (`:107-110`). The Markdown renderer
`@pierre/words` is a tarball in `t3code/apps/web/deps/`, built from T3 Code's own branch of the
Apache-2.0 Pierre repository; its NOTICE names CC BY 4.0, Unicode License v3 and OFL-1.1 terms on
its WebAssembly data. A fork's build takes that tarball as it is.

The web build holds 19 WebAssembly files: 12 Better Office viewers for Word, PowerPoint and Excel
files (Apache-2.0, with MIT, BSD-3-Clause and OFL parts), 4 from pdf.js (Apache-2.0), 1 from
sql.js (MIT in the build's list) and 2 from Ghostty (MIT). The clients for Codex, OpenAI's coding
agent (`t3code/packages/effect-codex-app-server/`), and for the Agent Client Protocol, an open
protocol by which a program drives a coding agent (`t3code/packages/effect-acp/`), are T3 Code's
own code generated from Apache-2.0 schemas; whether that owes a notice is not stated.

### What the Symphony checks

The Symphony checks licences at two points (read here; the client's step was also run by the
kit-lift trial, below).

- **The client's notice step.** Packaging the client (`apps/symphony-web/package.sh:71`) runs
  `apps/symphony-web/notices.sh`, which stops with an error unless every package bundled into the
  client declares MIT (`:13`, `:17`). Today the notice it writes lists React, ReactDOM and
  scheduler (`apps/symphony-server/client/public/assets/third-party-c5e6fb65c61a8394.txt`), with
  Dioxus component styles taken under MIT (`apps/symphony-web/src/styles/README.md`). Of the 351
  entries in the notice list of T3 Code's web build, 47 declare a licence other than MIT, 42 of
  them packages; a client that bundles any of those packages stops at this step as written. The
  kit-lift trial, which built the Symphony's client with T3 Code's interface kit, ran this step
  unchanged and stopped on class-variance-authority 0.7.1 (Apache-2.0, exit 2;
  [the client](../../engineering/analysis/merge-client.md#the-build-that-was-made)).
- **The Rust gate.** `deny.toml` is the list the cargo-deny tool checks the Rust crates against:
  14 licence names (`deny.toml:22-39`); its comment sends a newly refused licence to the owner
  rather than adding an exception (`deny.toml:20-21`). It never sees npm packages, and MPL-2.0,
  LGPL-3.0, OFL-1.1 and the vendor SDKs' "All rights reserved" are not on it.

So a merged product widens these lists, builds its notices with T3 Code's generator, or leaves
such packages out; that is for the plan. The repository's own audit
([public readiness](public-readiness.md#findings), not rebuilt) counts 495 external Rust packages,
five of them MPL-2.0 (cssparser, cssparser-macros, dtoa-short, option-ext, selectors), none in the
lockfiles of the published packages; whether they reach a built binary was not established. It
records no notice inventory for the Rust crates built into the Symphony's binaries, and no tracked
file at `b28ecf796` or `b67d872b2` lists one (searched by file name).

## Services upstream runs

Each row from the code (read, not run), apart from the model list, which the trial saw fetched at
every start; addresses with file and line are under [how it was measured](#how-it-was-measured).
A build "made with `.env`" carries T3 Tools' public service identifiers, which
`t3code/.env.example:3` calls "the same public identifiers baked into official release builds".
A managed policy is a JSON file an administrator deploys to lock settings for every user of a
machine (`t3code/docs/user/managed-policy.md:3`).

| Service | What it does | On by default | Points elsewhere or off by | What a fork does |
|---|---|---|---|---|
| T3 Connect relay, `relay.t3.codes` | remote access through managed tunnels, account links, guest links, phone push, held webhooks | in a build made with `.env`, as official releases are | `T3CODE_RELAY_URL` at run time or a build-time value; empty disables (`t3code/apps/server/src/cloud/publicConfig.ts:104`, `t3code/.env.example:1-4`) | host its own from `t3code/infra/relay/`, or go without |
| Hosted web app, `app.t3.codes` | agent sign-in approval, command-line and MCP sign-in, the return from signing in to a provider (a coding agent T3 Code drives) | the default address in code (`t3code/packages/shared/src/connectAuth.ts:10`) | `T3CODE_HOSTED_APP_URL` (`t3code/apps/server/src/cloud/publicConfig.ts:113`) | host its own origin, or drop those flows |
| Accounts (T3's instance of Clerk, a hosted sign-in service) | Connect sign-in and passkeys | in a build made with `.env` | `T3CODE_CLERK_*` (`t3code/.env.example:9-11`); empty disables | its own Clerk instance, or no Connect |
| Product analytics, `ingest.t3.codes` | usage events from the server for every client | yes, in every build, unless run in continuous integration (`t3code/apps/server/src/telemetry/AnalyticsService.ts:155`) | `T3CODE_TELEMETRY_ENABLED=false`, `DO_NOT_TRACK=1` or a managed policy; host and key by `T3CODE_TELEMETRY_HOST` and `T3CODE_TELEMETRY_KEY` | change the default or the target, or every install reports to T3 Tools |
| Agent feedback (`t3 feedback`) | problem reports to T3 Tools, through the analytics ingest | off (`t3code/packages/contracts/src/settings.ts:1454`) | Settings, Labs, Agent feedback | re-point with the analytics, or drop |
| Model list | the current model manifest, from upstream's repository on GitHub | yes (`t3code/packages/contracts/src/settings.ts:1457`) | `enableProviderUpdateChecks: false`; the address is a constant (`t3code/apps/server/src/provider/ModelManifest.ts:28`) | host its own (a code change) or turn it off; the bundled copy is used |
| Releases: npm `t3`, GitHub releases, an install script | `t3 update`, service self-update, remote install over SSH | on use | `T3CODE_RELEASE_BASE_URL` for a mirror (`t3code/packages/shared/src/cliRelease.ts:9`); the repository (`:6`) and the package name (`t3code/apps/server/src/cloud/npmRelease.ts:66`) are constants | publish its own package and archives |
| Desktop update feed | the automatic update of T3 Code's desktop app, built on Electron (a framework that packages a web client as a desktop program) | set at build | `T3CODE_DESKTOP_UPDATE_REPOSITORY` at build (`t3code/scripts/build-desktop-artifact.ts:2731-2753`); a managed policy `feedUrl` | publish its own releases |
| Links and app association | privacy policy, downloads, mobile store links, issues | always | constants | replace them |

The About page shows the last row: T3's mobile apps and privacy policy, which a fork replaces.

![T3 Code's Settings page "About": version 0.1.13, buttons to T3's iPhone and iPad and Android apps, T3's privacy policy and the open source licences entry](merge-licence-and-marks/t3-settings-about.webp)

Connect has more than its relay: the "Publish agent activity" setting sends project and thread
titles, model names and turn status to the relay for phone notifications
(`t3code/docs/user/telemetry.md:32`), and relay traces go to Axiom, a hosted log store, when a
build carries its values (`t3code/apps/server/src/cloud/publicConfig.ts:68-102`). Who can reach a
server is [remote access and identity](../../product/analysis/merge-access-and-identity.md);
signing and the feed are [the desktop app](../../product/analysis/merge-desktop.md). The other
addresses in the code (providers' version channels, the Agent Client Protocol registry, a price
table, other vendors) are not upstream's and need nothing hosted.

## What leaves the machine

A provider is a coding agent T3 Code drives, such as Claude, Codex or Meta's Muse Code
(`t3code/docs/user/install.md:92`); its version channel is the address that names its latest
release (for Codex, `t3code/apps/server/src/provider/Drivers/CodexDriver.ts:108`). The trial ran
T3 Code's built server on 127.0.0.1, each start with a new, empty data folder of its own (T3
Code's `--base-dir`), under the real home folder of the account, telemetry off by environment and
usage access denied for Claude and Codex (the per-provider setting that lets T3 Code read a
provider's usage files and sign-in, `t3code/packages/contracts/src/providerInstance.ts:74`); so
the `claude` and `codex` it probed were those installed under that home, signed in on the machine
and reading that person's own Claude Code and Codex set-up. The figures hold under those
conditions; a default install's
analytics traffic was not measured.

| What was counted | Conditions | n | min / median / max |
|---|---|---|---|
| Server's own outbound HTTP requests in its first minute | as above | 3 starts | 2 / 2 / 2 |
| The same | plus `enableProviderUpdateChecks: false`, about 4.5 minutes each, no browser | 3 starts | 0 / 0 / 0 |
| Web page requests to a host other than 127.0.0.1 | new browser profile, About and licences pages, 20 s idle | 3 visits (956, 958, 960 requests) | 0 / 0 / 0 |
| Control: the same listener on a blank page fetching the npm registry once | shows the listener counts outside requests | 1 | 1 |
| Server fetches of Muse Code's version channel after a visit | as above | 3 visits | 1 / 1 / 1 |

- **At start.** On each of 3 starts the server fetched the model manifest from upstream's
  repository on raw.githubusercontent.com and Codex's version channel from releases.openai.com,
  3 to 21 s after start (wall clock, loaded machine). The manifest is refreshed on demand, with
  an hour's cache (`t3code/apps/server/src/provider/ModelManifest.ts:31`).
- **With update checks off.** On each of 3 starts: no outbound HTTP request and no manifest cache
  over about 4.5 minutes, no browser; the fetch is gated in code (`ModelManifest.ts:254`).
- **The provider probes.** On each of 3 starts, and on the first of 3 visits, the server, under
  the account's real home folder, ran the `claude` and `codex` installed there to read their
  status, on the accounts they are signed in to and with that person's own Claude Code and Codex
  set-up. A sampler of the open sockets of the server and its children caught `claude` on
  api.anthropic.com in 2 of 3 default runs and 2 of 3 runs with update checks off; in run 1,
  `codex` on chatgpt.com and a `git ls-remote` of Anthropic's plugin repository started by
  `codex`; in run 2, a `brew info` command for Claude Code. The Claude probe asks for usage limits
  and sends no prompt (`t3code/apps/server/src/provider/ClaudeProvider.ts:515`). With update
  checks off the probes were seen in 2 of 3 runs. The welcome page offers, ticked, to "show my
  usage stats from these agents, which can read their sign-in to check limits": the usage access
  above.
- **The web client.** The pages reached no other host; the server's Muse Code fetch after each
  visit came although no Muse Code provider was set up
  (`t3code/packages/provider-muse/src/server/maintenance.ts:104`).

From the code, not observed: with telemetry on, the server posts batches to
`https://ingest.t3.codes/batch/` every 10 s
(`t3code/apps/server/src/telemetry/AnalyticsService.ts:46`, `:275`): a boot heartbeat with thread
and project counts, feature use, turns, provider requests and MCP tool calls, under a hashed
random install id, a hashed Connect account id when signed in and random device ids
(`t3code/docs/user/telemetry.md:7`). Prompts, responses, file contents and credentials are left
out unless the person approves an agent feedback report with the conversation attached, up to
16 KB (`:3`, `:28`). The welcome page says "T3 Code collects
pseudonymous product usage data" and points to the privacy policy to opt out, with no switch on
that page.

## A fork's checklist

Each line is a fact with its source, not a recommendation. The first group points to the texts
quoted above and adds no reading of them; the others come from the code.

**What the texts read ask, quoted above.**

- T3 Code's licence: the notice sentence of `t3code/LICENSE:12-13` ([the licence](#the-licence)).
- The trademark policy, for whoever publishes or distributes a fork: the three items of
  `t3code/TRADEMARK.md:17-19` ([the marks](#the-marks)).
- Apache-2.0 packages, the patched `@pierre/diffs` among them: the two conditions of section 4
  quoted under [third-party terms](#third-party-terms).
- The Claude Agent SDK and the Cursor SDK: their `LICENSE.md` lines, which point to vendor terms,
  Anthropic's quoted on sign-ins in
  [the harness seam](../../engineering/analysis/merge-harness-seam.md#what-the-vendors-pages-say)
  and Cursor's not read ([third-party terms](#third-party-terms)).

**Needed so as not to depend on upstream's services.**

- Change the analytics default or target, and turn off or re-host the model list.
- Publish its own package, archives, install script and desktop update feed; left as they are,
  `t3 update` installs upstream's build. Use bundle ids it owns: it cannot sign as T3's team.
- Host a relay, a hosted app and a Clerk instance, or ship without Connect, guest links, phone
  push and the sign-in flows through `app.t3.codes`; replace the links to T3's privacy policy,
  downloads, mobile apps and issues.

**Left to the owner.**

- Whether to rename the identifiers [the table](#what-carries-the-name) marks "not said", at each
  row's cost; whether the policy reaches them is [not established](#not-established).
- Whether to keep upstream's marketing site (`t3code/apps/marketing/`), T3 Tools' own website.
- Whether to set `enableProviderUpdateChecks: false`, under which the server made no request of
  its own in 3 starts (about 4.5 minutes each, no browser connected).

## How it was measured

The fork-obligations trial ran on 2026-12-01, from about 12:27 to 13:31 UTC, against T3 Code
`ec128fa4f9` (`t3 v0.1.13`) built in a copy of the checkout, with Node 26.13.1 and pnpm 12.14.0. The
Symphony's code and documents were read at `b28ecf796` and checked again at `b67d872b2`, 100 commits
later: every line citation of the repository is numbered at `b67d872b2`, and each statement about
the Symphony holds there. The trials ran against `b28ecf796` or the installed release, as each says,
and their figures were not taken again. The Symphony side is a reading of `LICENSE`, `Cargo.toml`,
`deny.toml`, the client's notice script and the repository's dependency listing of 2026-11-17 in
[public readiness](public-readiness.md#findings), which counts 17 workspace packages where
`Cargo.toml:4` lists 23 members; nothing of the Symphony was built. A skeptic checked 62 of the
trial's claims against its raw files; the figures here are those it let stand, in the narrower form
it gave where it asked for one. The trial has a first audit against what it was asked, a repair of
what that audit found and a check of the repair; no second audit was made. `t3code/LICENSE` and
`t3code/TRADEMARK.md` were read whole (the policy file is eight days old at `ec128fa4f9`, commit
`0aeb7921c2`), every tracked licence-like file listed (48 including `.repos/`) and every workspace
`license` field read. T3 Code paths carry the prefix `t3code/`; its `.repos/` (third-party source
kept for reference, never imported) is left out.

**Brand counts.** A shell script with Perl patterns over the tracked files, in the scopes of
[what carries the name](#what-carries-the-name), run three times with identical output (the script
is deterministic, so this shows that, not independence). "T3" inside compound identifiers is
partly counted, and the `t3code`-prefixed list mixes storage keys with schemes, file names, event
names and process names. The sizing of a rebrand is the evaluation's own study of renaming T3
Code, run with `git grep` and reproduced by its own check; it gives the rows marked "sizing" and
[the size of a rebrand](#the-size-of-a-rebrand). The trial's own `t3_` pattern gives 83 distinct
names (103 strings before a name quoted in two styles is counted once), metric names among them;
the sizing's pattern, which counts such a name once per quote style, takes metric names and
prefixes besides tool names, and its scope differs (`apps/server/src` and `packages`, tests left
out).

**Licences.** A script walked each app's installed production closure (every package reached from
`dependencies` and `optionalDependencies`, recursively) and recorded each `license` field and
licence file; three runs gave byte-identical output.

| App | Packages | MIT | ISC | Apache-2.0 | BSD | Other or none |
|---|---|---|---|---|---|---|
| Server | 179 | 162 | 9 | 1 | 4 | 3 |
| Web | 357 | 315 | 11 | 13 | 6 | 12 |
| Desktop | 328 | 280 | 14 | 9 | 8 | 17 |
| Distinct across the three | 487 | 417 | 18 | 16 | 11 | 25 |

The per-app rows are the walk's own tally; the check covered only 487, 417 and 25. Cross-checks:
the build's `third-party-licenses.json` (482 entries, the same unusual names, plus four CC0-1.0
sounds and the KaTeX fonts); pnpm's licence listing, whose counts differ (server 136, web 272,
desktop 145) for a reason not established. The walk leaves out 53, 27 and 36 optional packages
not installed (platform binaries, apart from 3 optional Clerk wallet packages each in web and
desktop), and does not see code bundled inside a package; the web app bundles 22 development
dependencies, so the build's list is the better account of what reaches the browser. The web
figures of [the licence](#the-licence) count the entries of that list whose `bundles` field names
`web` (351) and, among them, those whose `license` field is not `MIT` (47: 42 packages, 4 sounds
and the KaTeX fonts), counted in the trial's copy of the built file; the check did not cover
these two figures. Eight unauthenticated GitHub API requests read the licence of the source
repositories (Pierre, Ghostty, Better Office, Codex, the Agent Client Protocol, the Claude Agent
SDK, T3 Code).

**Hosted services.** Every `http` and `https` address literal was listed in 3,567 files, a
different set from the brand counts': the server, web and desktop apps and the packages, JSON
files included, without the mobile app. The copy was built without `.env`, so its bundles hold no
relay address and no Clerk key; `ingest.t3.codes` is in 1 server bundle file and `app.t3.codes`
in 4 server and 3 web files.

| Service | Address, file and line | Seen in the runs |
|---|---|---|
| Relay | `relay.t3.codes` at build only (`t3code/.env.example:22`); read at `t3code/apps/server/src/cloud/publicConfig.ts:104` | not in the built copy |
| Hosted app | `app.t3.codes` (`t3code/packages/shared/src/connectAuth.ts:10`); `nightly.app.t3.codes` (`t3code/apps/server/src/cloud/publicConfig.ts:118`) | no request |
| Accounts | Clerk key at `t3code/.env.example:9`; read at `t3code/apps/server/src/cloud/publicConfig.ts:184-188` | no key in the built copy |
| Analytics | `ingest.t3.codes/batch/` (`t3code/apps/server/src/telemetry/AnalyticsService.ts:74-75`, `:275`) | off in every run; no request |
| Agent feedback | the same ingest (`t3code/apps/server/src/feedback/FeedbackStore.ts:233`) | not exercised |
| Model list | upstream's `model-manifest.json` on raw.githubusercontent.com (`t3code/apps/server/src/provider/ModelManifest.ts:28-29`) | fetched on each of 3 default starts |
| Releases | `registry.npmjs.org/t3/` (`t3code/apps/server/src/cloud/npmRelease.ts:66`); GitHub releases (`t3code/packages/shared/src/cliRelease.ts:136`); `t3.codes/install.sh` (`t3code/apps/server/src/cli/install.ts:62-63`) | no request |
| Desktop update feed | GitHub releases of the repository set at build (`t3code/scripts/build-desktop-artifact.ts:2731-2753`); policy feed (`t3code/apps/desktop/src/updates/DesktopUpdates.ts:1348-1354`) | desktop app not run |
| Provider version channels | OpenAI (`t3code/apps/server/src/provider/Drivers/CodexDriver.ts:108`), Meta (`t3code/packages/provider-muse/src/server/maintenance.ts:104`), Anthropic (`t3code/apps/server/src/provider/Drivers/ClaudeMaintenance.ts:21`), npm (`t3code/packages/provider-core/src/server/maintenanceResolver.ts:1509`) | Codex's on each of 3 starts; Muse Code's once after each of 3 visits |
| Agent Client Protocol registry | `cdn.agentclientprotocol.com` (`t3code/packages/provider-acp-registry/src/server/AcpRegistrySupport.ts:53`) | no request |
| Price table | LiteLLM's on raw.githubusercontent.com (`t3code/apps/server/src/usage/UsageService.ts:78`) | no request |
| Other vendors | Chrome for Testing (`t3code/apps/server/src/preview/PreviewBrowser.ts:88`), cloudflared (`t3code/packages/shared/src/relayClient.ts:107-133`), Hugging Face (`t3code/apps/server/src/speech/SpeechModelStore.ts:300`), Expo (`t3code/apps/server/src/device/ExpoApi.ts:26`) | no request |
| Links | privacy policy (`t3code/apps/web/src/legalLinks.ts:1`), downloads and mobile (`t3code/apps/web/src/branding.ts:33-35`), issues (`t3code/apps/web/src/lib/bootError.ts:5`), app association (`t3code/apps/web/public/.well-known/`) | none fetched |
| Triage helper, `t3 triage` | upstream's playbook and issue form (`t3code/apps/server/src/triage/triagePrompt.ts:37`, `:146`) | not exercised |

**Network.** The built server ran as `serve --mode web --host 127.0.0.1`, each start with a new
data folder seeded with the settings above, the same build, fixture and environment, and no
browser until the start window was over. Two meters: the server's own trace file, which records
each outbound HTTP call it makes (not its child commands' traffic), and `lsof`, the system's list
of open sockets, sampled over the server and all its descendants, which misses a connection
shorter than its interval. Addresses were named by reverse lookup and the system resolver only.
In the table, "Samples with an outbound socket" counts samples showing a socket to a host other
than 127.0.0.1, and "Last outbound socket seen" is seconds after start, not computed for the off
runs.

| Run | Update checks | Samples | Gap between samples | Window | Server HTTP calls (seconds after start) | Samples with an outbound socket | Last outbound socket seen | Child sockets caught |
|---|---|---|---|---|---|---|---|---|
| 1 | on | 41 | 15 to 17 s | 10 min | 2 (3 s, 6 s) | 1 | 4 s | `codex` on chatgpt.com, `claude` on api.anthropic.com, `git ls-remote` on github.com |
| 2 | on | 92 | about 4 s, then 15 s | 12 min 45 s | 2 (12 s, 18 s) | 3 | 21 s | `claude` on api.anthropic.com |
| 3 | on | 92 | about 4 s, then 15 s | 12 min 45 s | 2 (16 s, 21 s) | 2 | 20 s | none |
| off 1 | off | 60 | median 4 s | about 4.5 min | 0 | 1 | not computed | `claude` on api.anthropic.com |
| off 2 | off | 60 | median 4 s | about 4.5 min | 0 | 1 | not computed | `claude` on api.anthropic.com |
| off 3 | off | 60 | median 4 s | about 4.5 min | 0 | 0 | not computed | none |

All times are wall clock on a loaded machine (load average 40 to 250). The sampler's gaps differ
between run 1 and the others, so the socket columns are not one measure across runs. Runs 2 and 3
started together, and so did the three off runs, whose logs show the login shell timing out on
reading `PATH` and whose migrations took 9.7 to 12.5 s against 0.8 s in run 1; their 0-request
result stands (gated in code; their traces hold database calls but no outbound request), their
socket counts are not comparable. Run 1's trace holds no outbound call after the Muse Code fetch
that followed the last visit, up to about an hour after its start; its child sockets were not
sampled between about 12:47 and 13:19 UTC.

| Visit | Requests seen by the browser | WebSockets (all to 127.0.0.1) | Requests to other hosts | Server-side, after the visit |
|---|---|---|---|---|
| 1 | 960 | 4 | 0 | one Muse Code channel fetch; the `codex` and `claude` probes again |
| 2 | 958 | 3 | 0 | one Muse Code channel fetch |
| 3 | 956 | 3 | 0 | one Muse Code channel fetch |

Each visit used a new browser profile, paired through the server's own pairing command, opened
Settings About and Settings Open source licenses, then stayed idle 20 s, recording every request
of the browser context (page, workers, WebSockets). Nothing was clicked. Controls: the blank page
counted 1 outside request with the same listener; a process holding a TLS socket to the npm
registry was seen by `lsof` in 2 of 4 samples, so short connections fall between samples.

## Not established

- What any quoted line of a licence, the trademark policy or a vendor's terms requires of this
  merge, and how T3 Code's and the Symphony's MIT notices sit together in one product: this page
  quotes and does not interpret.
- Whether "other T3 branding" covers identifiers no user reads, whether the T3 wordmark reaches
  "T3 Chat", and whether the policy reaches a public source repository whose builds all carry
  another name: the policy does not say.
- Whether the Claude Agent SDK or a patched Cursor SDK may be redistributed (Anthropic's page was
  quoted on sign-ins in
  [the harness seam](../../engineering/analysis/merge-harness-seam.md#what-the-vendors-pages-say),
  not read for redistribution; Cursor's terms not read); what LGPL-3.0 asks of `heic-to` as a
  chunk of a bundled browser build; whether code generated from Apache-2.0 schemas owes a NOTICE;
  which of the other 43 patched packages ship.
- T3 Code with telemetry on, the desktop or mobile apps, Clerk, the relay or Axiom as behaviour:
  from the code only. Whether a manifest refresh under use or a longer timer sends more; whether
  `enableProviderUpdateChecks: false` stops a visit's Muse Code fetch (its driver reads it,
  `t3code/packages/provider-muse/src/server/driver.ts:164`); whether `brew info` reached Homebrew.
- Whether T3 Code's Settings offer a switch for analytics: no search of it was recorded.
- Whether the five MPL-2.0 Rust crates reach a built binary, and how they meet `deny.toml`, which
  does not allow MPL-2.0: the gate was not run.
- The Symphony's network behaviour (not measured); the T3 Code website and any trademark text it
  gives (not fetched; the repository's `TRADEMARK.md` was read); anything outside the texts read.
  None of this is a legal opinion.
