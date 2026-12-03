# Rules and budgets in a merged product

Set against 25 of the Symphony's standing rules and size budgets, T3 Code meets 1 as its check is
written (no page fetches wasm), 5 in part and 13 not; 6 cannot be judged. The recommendation is to
apply the rules only to the merged product's own code, taking T3 Code's code as a dependency its
own CI checks, and to cap only the page bytes the product adds.

Bringing all of T3 Code's code under the rules is estimated at 44 to 237 agent-days (eight-hour
days of one agent) as a one-off cost, on rates nobody timed. Those edits would fall in files that
upstream, T3 Code's main line, keeps changing: it changed 185 of the 230 non-test files with timers
in four weeks (counted). A first visit to T3 Code's landing page took 3,678,392 HTTP bytes
(measured, median of n=3, WebSocket not counted), 32.0 times the 115,000-byte cap on the
Symphony's home page. 212 of the landing's 215 scripts are T3 Code's shell, the start-up files that
load on every page measured, so any page drawn in its client starts there. At each of four weekly
steps of upstream, the files a first visit to the landing loads grew by over 100,000 bytes, in both
servers' encodings as reproduced by this document's probe. These are bodies of static files, not a
whole visit, and four steps of one page in one period (n=4) support no weekly rate
([the probe](#how-much-t3-codes-shell-moves-by-itself)).

The Symphony was read at commit `b28ecf796` and checked again at `b67d872b2`, and T3 Code at
`ec128fa4f9`; code claims are read, not run. Trials ran on one loaded machine, and none closed a
gap, so closing costs are judged from counts. Two decisions are put to the owner below, each
needed only under some answers to the backend and client cards ([when](#when-the-two-cards-apply)).
One is whether the code rules reach T3 Code's own code ([its card](#merge-rules-kept)); the other
is what the byte caps count on a page T3 Code's client draws ([its card](#merge-page-budgets)).

## When the two cards apply

The backend card ([one backend](merge-one-backend.md#merge-backend)) recommends A, T3 Code's
server reached by a staged port (moved over in stages, the first keeping the Symphony's programs
running behind it), and the client card ([the client](merge-client.md#merge-client-base)) A, T3
Code's client, page by page: under those answers both cards here are needed, and that backend's
first stage, as sized, already draws the board and a task's page in T3 Code's client. Under the
client card's B (the Symphony's client with T3 Code's kit, its set of interface components such as
buttons, selects and dialogs) or C (each client keeps its pages), the three capped pages stay in
the Symphony's client and the page card is not needed; under its B the lifted kit files become the
product's own code, checked as any of its files. Under the backend card's B, C or D with the client
card's B or C, no T3 Code file is edited and the code card's B holds by construction.

## The rules and budgets

The Symphony (this repository: a task board, decision cards and documents for agent work) holds its
own code to standing rules and size budgets. *Set by* is what stands behind a rule: an approved
card, the owner's recorded words, or only its own text ("a rule edit"). All bind alike today; the
difference matters to the code card's C, which would rewrite rules the owner set in words. *Red in
today* is the check that fails when it is broken ("review": only a reviewer catches it). *Card* is
the decision on this page the row belongs to, or "every answer" where it holds whatever is answered.

| Rule | Holds the Symphony to | Written at | Set by | Red in today | Card |
|---|---|---|---|---|---|
| First-visit caps | home 115,000, the board 150,000, a task's page 145,000 bytes | `apps/symphony-web-tests/tests/browser/main.rs:109`, `:114`, `:119` | the test's figures, below the owner's 300 KB on `/` and `/tasks` (recorded at `docs/history/owner-words.md:115-117` and `apps/symphony-web/AGENTS.md:144`); the board's 150,000 raised by the owner (recorded at `main.rs:110-113`); what a cap counts: [first-visit-budget-pings](../../DECISIONS.md#first-visit-budget-pings) | the budget test (`main.rs:553-561`) | page budgets |
| Return cap | 20,000 bytes | `main.rs:120` | recorded as the owner's in the guide alone (`apps/symphony-web/AGENTS.md:144`) | the budget test | page budgets |
| `tools/no-new-python` | no tracked Python; nothing shipped, built, tested or checked runs it | `RULES.md:314` | owner words, recorded at `docs/history/owner-words.md:76-78` | review | code rules |
| `code/no-timed-waits` | no wait by a number; timers through named helpers | `RULES.md:143` | a rule edit, no card or owner words found | `apps/symphony-web/biome.json`, `apps/symphony-web/no-timed-waits.grit` | code rules |
| No `vi.waitFor` | client tests wait through the project's helper | `apps/symphony-web/src/unit-run.test.ts:300` | a rule edit, no card or owner words found | that test | code rules |
| `tests/no-test-fails-on-load` | no wall-clock bound a loaded machine can reach; nothing widened to pass | `RULES.md:191`, `:197-198` | owner words, recorded at `docs/history/owner-words.md:40-48` | review | code rules |
| `workflow/tests-after` | changed behaviour gets tests, run after the code | `RULES.md:170` | a rule edit, no card or owner words found | review | code rules |
| TypeScript only | no hand-written JavaScript | `apps/symphony-web/AGENTS.md:167-170` | the guide; [client-framework](client-framework-comparison.md#client-framework) chose TypeScript | `apps/symphony-web/typescript-only.sh` | code rules |
| `code/pages-explain-nothing` | no sentence on a page that explains it | `RULES.md:378` | a rule edit, no card or owner words found | `apps/symphony-web/src/explain-nothing.test.ts` | code rules |
| Frame sandbox | `allow-scripts` alone | `apps/symphony-web/AGENTS.md:117` | the guide, no card or owner words found | review | code rules |
| `tools/vendor-every-asset` | every script, stylesheet and font a page loads is committed | `RULES.md:373` | a rule edit, no card or owner words found | review | every answer |
| Licence check on what ships | React the only run-time dependency; a licence other than MIT stops packaging until it is selected | `apps/symphony-web/AGENTS.md:164`, `:218-219` | the guide, no card or owner words found | `apps/symphony-web/notices.sh` | every answer |
| Client size line | 2,800,000 bytes for the client builds kept | `tools/size-budget.toml:81` | orchestrators' gate decisions (`tools/size-budget.toml:75-80`) | the size check in the release run; in a task that changes what the client is built from, its client-size reading (`docs/workflow/CHECKS.md:290-293`, `:830-844`) | every answer |
| Size lines of what agents read | the root guide 17,300 bytes, a line for each file agents read | `crates/symphony/tests/hooks/size_lines.toml:6` | `docs/workflow/CHECKS.md:853-868`, no card or owner words found | `crates/symphony/tests/hooks/size_lines.rs` | every answer |
| `workflow/evidence-is-the-gate` | one landing path, each change with its evidence recorded | `RULES.md:19` | owner words, recorded at `docs/history/owner-words.md:15-23` | the landing | every answer |
| `code/consumer-api-two-releases` | a consumer's Rust call keeps working one release | `RULES.md:135` | [its card](../../workflow/analysis/release-candidate.md#consumer-api-break-release) | `crates/symphony/tests/consumer_api.rs` | every answer |
| `commits/no-ai-authorship` | no AI author, co-author or generator named anywhere | `RULES.md:306` | owner words, recorded at `docs/history/owner-words.md:72-74` | review | [a later card](merge-upstream-tracking.md#what-a-later-card-decides) |

The caps bind three pages; the other 8 of the 11 pages the test opens are measured and printed with
no cap (`apps/symphony-web-tests/tests/browser/main.rs:433-454`). A cap or a size line gives way
only by a gate decision: the orchestrator (the agent that staffs a task and sees it landed) records
on the task that the figure may move, and only once a cut was tried first (`RULES.md:83-85`,
`docs/workflow/CHECKS.md:903-906`). The 300 KB and 20 KB are the owner's, which no agent loosens.

## T3 Code against each

T3 Code (a desktop and web app for coding agents) is set against each rule here, its paths prefixed
`t3code/`. "Measured" is a trial's run, "counted" a count in T3 Code's checkout, "judged" a reading.
The byte rows are the client-cost trial's: three visits a page to T3 Code's client as shipped, on a
quiet copy seeded with sample threads, each counted as *HTTP only* (the HTTP requests with headers),
by the *cap rule* (HTTP plus every WebSocket frame counted decoded, as the budget test counts) and
*on the wire* (what a proxy between server and browser saw, compressed). T3 Code has no board page:
its sidebar list of threads is drawn on its landing, so the landing stands against the board's cap
too, and its longest seeded thread against a task's page. The load row draws on the fork-patch trial
(one board page built into T3 Code two ways, each way's code a slice). The distances are of the two
commits read; what closing each would take is a judgement from counts, since no trial did it, and
every agent-day figure is an estimate on assumed rates nobody timed
([the rates](#figures-from-other-trials-and-analyses)).

| Rule | T3 Code's distance | Kind | Source | What closing it would take |
|---|---|---|---|---|
| Home first visit | 3,963,726 bytes cap rule, 34.5x; 3,678,392 HTTP only, 32.0x (medians, n=3) | measured | [client-cost](merge-client.md#how-it-was-measured) | a cut of 97.1 %; nobody built one |
| Board first visit | the same landing runs: 26.4x cap rule, 24.5x HTTP only | measured | client-cost | a cut of 96.2 %; nobody built one |
| Task page first visit | longest seeded thread 4,530,348 cap rule, 31.2x; 3,672,622 HTTP only, 25.3x (n=3) | measured | client-cost | a cut of 96.8 %; nobody built one |
| Return visit | 13.3 to 13.8x cap rule; HTTP part 12,128 bytes, 0.6x; on the wire 69,750, 3.5x; the rest of the cap-rule count is T3 Code's WebSocket snapshot of its state | measured | client-cost | a change of unknown size to T3 Code's sync protocol (how its client receives its state over one WebSocket) |
| No Python | 5 tracked `.py` files; Python in 3 CI steps | counted | `t3code/.github/workflows/ci.yml:341`, `:367`; `t3code/.github/workflows/desktop-macos-preview-publish.yml:269` | port 3 scripts of 293 lines: 0.5 to 2 agent-days |
| No timed waits | 335 timer calls in 230 non-test files; 257 `Effect.sleep` pauses (Effect: the library its code is written with) in 126 | counted | [the counts](#figures-from-other-trials-and-analyses) | 18.5 to 74 agent-days once, 3.5 to 22.4 per four weeks |
| No `vi.waitFor` | 891 calls in 128 test files | counted | the counts | 1.9 to 7.4 agent-days once, 1.3 to 5.8 per four weeks |
| Load | partly: its lints refuse real-time waits and wall clocks in tests; about 2,660 polling waits (`vi.waitFor` and `expect.element`, an assertion that polls until the page matches) keep Vitest's 1 s default; its changed-files gate (CI's fast checks for a branch's changes) red on a browser-connect timeout in 4 of 7 logged runs | counted, measured | `t3code/vite.config.ts:323-331`; [fork-patch](merge-upstream-tracking.md#fork-patch) | 2.8 to 11.3 agent-days to read 90 real-clock test files; whether a raised connect bound is a backstop or a widening is a reading of `RULES.md:195-198` the owner decides |
| Tests with the code | its own guide asks for tests and bug-fix proof | judged | `t3code/AGENTS.md:82` | nothing to count |
| TypeScript only | 90 tracked JavaScript files | counted | the counts | 2.8 to 11.3 agent-days to convert, or exemptions |
| Explaining copy | 408 settings descriptions (an upper bound), 949 over `apps/web/src`; its own lint holds each to 200 characters | counted | `t3code/vite.config.ts:544` | 12.8 to 118.6 agent-days once (408 read at 4 an hour to 949 at 1 an hour), and a check that reads JSX |
| Frame sandbox | 9 frame sites in 7 files: 6 sandboxes allow more, 1 frame unsandboxed for the PDF viewer, 1 Electron `<webview>` (a hosted browser), 1 stricter | counted | `t3code/apps/web/src/components/files/BrowserDocumentFrame.tsx` and 6 other files | the 8 sites in 6 files that are not stricter edited, 0.25 to 1 agent-day, and the features they serve stop working |
| Vendoring | 0 requests to other hosts in 3 first visits of 956 to 960 requests, while the same listener counted 1 on a control page, so it does see such requests; Clerk sign-in (a hosted sign-in service) with a key set, and the office viewers' fonts, not observed | measured | [licence and marks](../../operations/analysis/merge-licence-and-marks.md) | the Clerk path 0 to 1 agent-day; the office fonts unknown |
| Licence check | 351 notice entries in the web bundle, 47 not plain MIT; 69 direct run-time dependencies | counted | the counts | React alone cannot hold; a licence selection, 3.6 to 7.3 agent-days, and 2 entries marked "All rights reserved" that no selection covers |
| Client size line | one web build 133,594,213 bytes against 2,800,000; 70,658,574 without wasm | counted | the counts | not reachable by removing wasm (25.2x without it) |
| Size lines | T3 Code's `AGENTS.md` is 18,415 bytes against 17,300, were it the root guide | counted | `t3code/AGENTS.md` | a split guide, or a raise by gate decision |
| One landing path | squashed pull requests behind its CI `check` job | judged | `t3code/.github/workflows/ci.yml:669-709` | an import (taking a newer upstream version) lands by the product's own path; the replay trials below show what one meets in T3 Code's checks |
| Two-release rule | not measurable: T3 Code exposes no Rust API | judged | none | [one backend](merge-one-backend.md), [the migration](../../operations/analysis/merge-migration.md) |
| AI authorship | 5,592 of 15,609 commits; 1,362 of 6,424 in four weeks | counted | the counts | not an edit: how upstream's history enters the repository |

Every count leaves out `.repos/`, the third-party source T3 Code tracks for reference (24,504
files). A Symphony check that reads every tracked file would see it unless it is excluded:
`typescript-only.sh` refuses JavaScript anywhere in the checkout
(`apps/symphony-web/AGENTS.md:169`), and with `.repos/` there are 243 JavaScript files instead of
90 and 13 `.py` files instead of 5.

## T3 Code's own gates

T3 Code's gates are the checks its CI runs before a merge. What "checked by its own gates" means,
read in its workflows, guide and configs, not run. Its commands run through `vp`, the command of
Vite+, T3 Code's build and check tool.

| CI job | What it runs |
|---|---|
| `lint` | an unused-code check, generated GraphQL checks, the translation catalogue check (`t3code/.github/workflows/ci.yml:116-117`), `vp check` (`:119-120`) |
| `build` | the typecheck, the desktop build and its launch, a boot of the built web client (`:267-270`) |
| `test` | the packages' tests, with Python at two steps (`:341`, `:367`) |
| `test_web`, `test_server` | the web and server tests in shards; the server's with a transfer budget report (`:541-560`) |
| `rust`, `mobile_native_static_analysis`, `release_smoke` | its Rust crates, the mobile app's native sources, the release-only steps |
| `check` | requires every job to pass or be skipped as not needed (`:669-709`) |

Before a push its guide asks for `vp run check:changed`, CI's fast checks for a branch's changes
(`t3code/scripts/check-changed.ts`): "CI owns the full suite" (`t3code/AGENTS.md:80`). Its 36
`t3code/` lint rules (`t3code/vite.config.ts:226`) include test rules that refuse real-time waits,
wall clocks, polling loops, and test timeouts or skips without a reason (`:323-331`), and rules on
untranslated copy (`:621`) and long settings descriptions (`:544`). Its tests run with `retry: 0`,
"Flaky tests are fixed, not retried" (`:134-135`). TypeScript is strict
(`t3code/tsconfig.base.json:13-15`). It holds two size ratchets of its own: a pull request that
grows what T3 Code puts into an agent's context fails unless a maintainer labels it
(`t3code/.github/workflows/agent-context-budget.yml`), and the server tests report transfer
budgets (`ci.yml:541-560`).

What the trials saw, on one loaded machine. In the fork-patch trial upstream's changed-files gate
was green in 1 of 3 runs of one slice and 2 of 3 of the other; 4 of 7 logged gate runs ended on a
browser-session connect timeout. In the six runs at each slice's final commit, every test that ran
passed; in the seventh, at an earlier commit of the second slice, one test of 119 failed because
the fork's migration file sat outside upstream's folder
([fork-patch](merge-upstream-tracking.md#fork-patch)). Two
replay trials merged four upstream weeks over the slice, one with it edited into T3 Code's files
([in place](merge-upstream-tracking.md#the-in-place-replay)), one with it in modules of its own
behind thin hooks ([own modules](merge-upstream-tracking.md#the-own-modules-replay)). In both,
upstream's new translation lint turned the slice's English strings into errors at the week-3 merge
with no text conflict, mended in code ("A +20/-12 at week 3, B +32/-13 after week 4", where A is
the in-place replay and B the own-modules one, not this page's options) and with catalogue keys
holding English text; `vp run i18n:check` fails on the in-place final tree (n=3). How often the
gate goes red on load on an idle machine is unknown.

## What holds under every answer

- **The licence check and vendoring** bind the shipped bundle whatever either card answers: a
  licence cannot be waived for code that ships, and T3 Code's web bundle holds 351 notice entries,
  47 not plain MIT ([licence and marks](../../operations/analysis/merge-licence-and-marks.md)).
- **The client size line** is a gate figure nobody put to the owner
  (`tools/size-budget.toml:75-81`); one T3 Code web build is 133,594,213 bytes against its
  2,800,000. A task that changes what the client is built from reads its newest build against a
  build's share of the line (`docs/workflow/CHECKS.md:830-844`).
- **The root guide's size line** changes by a gate decision (`docs/workflow/CHECKS.md:854-866`).
- **The two-release rule** binds the Rust a consumer calls, whichever backend
  ([one backend](merge-one-backend.md)).

## The code rules

The counts the card turns on, at `ec128fa4f9`, churn in one four-week window
([how](#figures-from-other-trials-and-analyses)):

| Count | Figure |
|---|---|
| Timer and sleep sites outside tests | 592: 335 timer calls in 230 files, 257 `Effect.sleep` in 126 |
| `vi.waitFor` calls in tests | 891 in 128 files |
| Of those files, changed upstream in four weeks | 185 of 230 timer files (1,216 file touches); 113 of 128 `vi.waitFor` files (758) |
| Lines upstream added in four weeks | 106 timer lines, 691 `vi.waitFor` lines |
| Python | 5 tracked files, 3 CI steps |
| JavaScript files | 90 |
| Settings descriptions | 408, an upper bound |
| Frame sites | 9 in 7 files; A would change 8 in 6 |
| Commits with an AI co-author or generated-by line | 5,592 of 15,609 |

The product's own code in the trials looked unlike T3 Code's: the two fork-patch slices (862 and
916 added lines) held 0 timers, 0 `vi.waitFor` and 3 `expect.element` waits (counted). T3 Code's
own rules bind the product's code inside its client too: its translation lint did so in both
replays, so each string the product shows there becomes a translation key in 11 catalogues. That is
a recurring cost from T3 Code's rules even where the product's code costs nothing under the
Symphony's (translating the keys was not measured).

### A: every rule on every line

T3 Code's timers and waits are converted or kept with a reason each (`RULES.md:157-158`), its
Python ported, its JavaScript converted, its explaining copy removed, its frames limited: an
estimate on assumed rates nobody timed of 44 to 237 agent-days once and 9.2 to 45.7 per four weeks,
most of the spread in the explaining copy (12.8 to 118.6). Every import meets the edits again, in
the files upstream changes most. MCP App forms (forms in apps an agent's tool server shows in a
thread), guest HTML forms and popups (visuals an agent publishes, as a person a thread is shared
with sees them), the EPUB and document viewers' same-origin access and the native PDF viewer stop
working. No trial replayed such edits over upstream weeks, so its merge cost is judged from churn
counts. Editing lines does not meet the AI-authorship rule.

### B: the product's own code

Every line the product writes or changes keeps every rule, inside a T3 Code file too; T3 Code's code
is a dependency at a chosen version, checked by its own gates, held in the product's own copy of
T3 Code (its fork) as [the fork card](merge-upstream-tracking.md#merge-fork-holding) decides. An
estimate of 2.5 to 6 agent-days once, on untimed rates with no per-site basis: lint scoped to the
product's folders, and an explain-nothing check that reads JSX, since the present test finds
explaining text by class name and T3 Code styles with utility classes. Folder-scoped lint does not
reach the lines the product changes inside T3 Code's files; under the fork card's B those are a few
thin hooks. The refactor review, a task the board files every 25 counted closes
(`symphony.toml:83`) to refactor the code landed since the last one, reads every Rust and
TypeScript file main changed (`.agents/skills/task-orchestrator/refactor-review.project.md:7-9`);
under B that page leaves T3 Code's folders out. No recurring figure was estimated: the Symphony's
rules add none on T3 Code's code, and T3 Code's translation rule adds the keys above. What B gives
up: T3 Code's own lines meet T3 Code's rules, not the Symphony's. Its tests keep the gate that went
red on load in 4 of 7 logged runs and its CI keeps Python in 3 steps, so the load and Python rules
do not reach them unless the owner extends those words to T3 Code's gate; B then carries those
edits in upstream's files (the Python port estimated at 0.5 to 2 agent-days, reading the real-clock
test files at 2.8 to 11.3). 5,592 of 15,609 upstream commits carry an AI co-author or generated-by
line; whether they enter the product's history is
[a later card](merge-upstream-tracking.md#what-a-later-card-decides), not this one. B is how the
Symphony holds React and its crates today.

### C: rules relaxed to fit

Rule text and checks are rewritten until the merged code meets them, the product's own included. No
work per site; it gives up the guard on the product's own code, where keeping the rules is
estimated at 2.5 to 6 agent-days; the relaxing returns with upstream's new code (106 timer and 691
`vi.waitFor` lines in four weeks); it is the widening `RULES.md:197-198` refuses; and it goes
against the owner's recorded words on Python, load and AI authorship.

### What each answer means for the other decisions

Under [the client](merge-client.md#merge-client-base)'s B with T3 Code's kit lifted, A and B nearly
coincide on the client, the lifted files being the product's own. Under
[the fork card](merge-upstream-tracking.md#merge-fork-holding)'s B (own modules, thin hooks), B here
binds few lines inside T3 Code's files; under A here, the edits sit in them whatever the fork card
says. The page caps are [their own card](#merge-page-budgets).

The checked forks make an ownership boundary concrete without choosing which rules bind it.
Foredeck declares its upstream integration paths; the separate board client checks an allowlist
and records copied sources; esveo keeps import checks at the pre-merge revision. These are
implementation references for tracking owned code. Each still has hooks or copied code whose
changes need judgment. No source comparison establishes that Symphony's timer, loaded-test,
language or page rules hold in any fork. It supplies no authority to relax one. The code-rules
recommendation remains B with the product's changed lines, including those inside upstream files,
governed as the card says.
[Foredeck boundary list](https://github.com/artembatutin/foredeck-t3code/blob/9403ba0e9f375b77f2e12fd644b7af51145b7b52/scripts/fd/integration-files.json)
,
[board boundary check](https://github.com/13kparkin/t3code/blob/7c347587254d034afbdb78ef9f7c1a0aa60b37ba/apps/board/scripts/check-engine-untouched.mjs)
and
[fixed import checks](https://github.com/esveo/t3code/blob/4a01d68ff807a02d594358b21c147fb717746e5c/.github/scripts/fork-upstream-sync.sh#L1-L25)
.

## The choice: the code rules

What is decided is whether the Symphony's rules on how code is written and checked reach T3 Code's
code in a merged product, or stop at the code the product writes itself.

- [ ] **merge-rules-kept** — Under the recommended answer, the code the product writes keeps every rule as today, including the lines it changes inside T3 Code's files. T3 Code's own code is taken as it comes, checked by T3 Code's own checks, so an agent taking in upstream's changes does not rewrite it. In a merged product, do the Symphony's rules on how code is written and checked (no timed waits, tests that hold under load, no Python, TypeScript only, pages that explain nothing, frames limited to `allow-scripts`) bind T3 Code's code too, or only the code the product writes? A: every rule on every line of T3 Code's code. B: the rules bind the product's own code, including the lines it adds or changes inside a T3 Code file; T3 Code's own code is a dependency checked by its own gates. C: the rules are relaxed until the merged code meets them. Recommended: B, because 185 of T3 Code's 230 non-test files with timers changed upstream in four weeks (1,216 touches), and 113 of its 128 test files that wait with `vi.waitFor` (758): a conversion under A is redone against a moving target. Approve and say A, B or C in the note, or comment. Not needed if **merge-backend** is D, or if it is B or C and **merge-client-base** is B or C. *After:* merge-backend, merge-client-base. [[analysis/merge-rules-and-budgets#The choice: the code rules]]
  [2026-12-03 16:34] agent — Posted for the board task `docs/t3code-merge-evaluation`.

    **What was measured.** Counted at `ec128fa4f9`, in one four-week window: 185 of T3 Code's 230 non-test files with timers changed upstream (1,216 touches), and 113 of its 128 test files with `vi.waitFor`, a helper that polls until a condition holds (758). In all, T3 Code holds 592 timer and sleep sites and 891 `vi.waitFor` calls (counted). The product's own code in the trials, two slices of 862 and 916 added lines, held 0 timers and 0 `vi.waitFor` (counted). T3 Code's own gate went red on a browser-connect timeout in 4 of 7 logged gate runs on a loaded machine; in the six runs at each slice's final commit, every test that ran passed, and in the seventh, at an earlier commit of the second slice, one test of 119 failed because the fork's migration file sat outside upstream's folder. Its CI runs Python in 3 steps (counted).

    **A, every rule on every line.** T3 Code's timers and test waits are converted or kept with a reason each, its Python ported, its JavaScript converted, its settings descriptions removed and its frames limited. Its price is an estimate on assumed rates nobody timed: 44 to 237 agent-days once and 9.2 to 45.7 per four weeks (an agent-day is eight hours of one agent's work). The edits sit in the files upstream changes most and meet every import again. MCP App forms, guest HTML forms and popups, the EPUB and document viewers' same-origin access and the native PDF viewer stop working. No trial replayed such edits over upstream weeks, so its merge cost is judged from counts. It overturns no verdict of yours.

    **B, the product's own code.** Every line the product writes or changes keeps every rule; T3 Code's code is a dependency at a chosen upstream version, checked by its own lint, types and tests. About 2.5 to 6 agent-days once (an estimate with no per-site basis); no recurring figure was estimated. What it gives up: T3 Code's gate went red on a browser-connect timeout in 4 of 7 logged runs on this loaded machine, so your load rule does not reach T3 Code's tests; its CI runs Python in 3 steps, so the no-Python rule does not reach it either; if you extend those words to T3 Code's gate, B carries those edits in upstream's files. T3 Code's own translation rule binds the product's code inside T3 Code's client. Under B, the page that sets the refactor review's reach (`.agents/skills/task-orchestrator/refactor-review.project.md:7-9`, every Rust and TypeScript file main changed) leaves T3 Code's folders out, so no review rewrites upstream's files. 5,592 of 15,609 upstream commits carry an AI co-author or generated-by line; whether those enter the product's history is a later card that [keeping up with upstream](merge-upstream-tracking.md#what-a-later-card-decides) names, not this card and not the fork card.

    **C, rules relaxed to fit.** Rule text and checks are rewritten until the merged code meets them. It costs least in edits. It relaxes the rules on the product's own code too, which no figure calls for, and the relaxing comes back with upstream's new code (106 timer and 691 `vi.waitFor` lines added in four weeks). It is the widening `RULES.md` refuses: "No budget, allowance or tolerance is widened to pass". It would rewrite three rules that rest on your words: no Python, tests that hold under load, no AI authorship.

    **Why B.** The evidence narrows the choice and does not decide it. Under A the product's edits sit where upstream changes most and every import meets them again, at a price that rests on rates nobody timed; a changed file is not a conflicting line, so the churn shows where A's edits would be met again, not how many would conflict. Under B the product's own code held 0 timers and 0 `vi.waitFor` in both slices (862 and 916 lines), and B is how the Symphony holds React and its crates today, though B's own estimate has no per-site basis at all. C gives up the guard on the product's own code for nothing a figure shows. B would lose its case if the client card is answered B with T3 Code's kit lifted (A and B then nearly coincide on the client), if a trial applies A's edits and replays weekly merges with few conflicts, or if you say the load and Python words reach T3 Code's gate (B then carries those edits in upstream's files). The page caps are [their own card](#merge-page-budgets).

    **Earlier verdicts checked.** None of A, B or C overturns an approved card; C would rewrite rules you set in words. The first three below bear on this card, and the last says how B is held; the rest fit B and decide nothing. **commits/no-ai-authorship** (your words, no card, 2026-11-11, `docs/history/owner-words.md:72-74`): "no claude code or codex co authorship anywhere". No option meets it by editing lines; under B it holds only if upstream's commits with AI lines stay out of the product's history (the later card); C would relax it. **tools/no-new-python** (your words, no card, 2026-11-13, `docs/history/owner-words.md:76-78`): "By the way, usage of python is acceptable for throw away code." T3 Code's CI Python is not throwaway; A ports it, B leaves it at T3 Code's gate (the rule then does not reach it), C relaxes it. **tests/no-test-fails-on-load** (your words, no card, 2026-11-12 and 2026-11-13, `docs/history/owner-words.md:40-48`): "A test that fail when machine is under load should be rewritten to account for cpu wall clock time usage - not total time spent or be removed from nightly" and "A rerun should not fail or pass based on machine load. If it does, discard the tests and move on". Under B, T3 Code's tests stay upstream's while its gate went red on load in 4 of 7 logged runs; you say whether the words reach them. **blueprint-shape** ("[2026-11-23 11:14] owner · rejected — This should work like the create-react-app used to work like. Which is to have it be and starter but that allows future changes to continue to propagate, as long as the project does not change settings that the blueprint puts in place. Once they do, then this now becomes a separate and its own version, which the user can still ask for upstream changes, but would require an agent task for updates given there's no guarantee of non breaking changes there. This sounds like C? But not exactly"): about blueprints; your own model of upstream code (what is taken follows upstream until the project changes it) is B's line, read per line, not per file. **blueprint-following** ("[2026-11-23 12:21] owner · approved — A"): untouched upstream versions land on the project's checks with no reviewer; it fits "checked by its own gates" and decides nothing. **symphony-update-command** ("[2026-11-11 12:43] owner · approved — B. There will be other projects using it. New releases can be pushed for urgent bugfixes, but generally should be generated based on nightly builds that would do a full verification cycle and conciliation."): following by verified versions fits B's dependency taken at a chosen version; it decides nothing. **components-draw-when-data-arrives** ("[2026-11-15 12:27] owner · approved — A. Code from tanstack can be compared agains the current one so that missing optmizations can be added. If too much is missing, then using a library could be more efficient assuming it is well maintained. Another aspect is that components could load their own "mockups" with the mocked line elements and etc while they wait to get their data. For example individual charts in the reports page could draw an empty chart and animate once data arrives or have a mocked box there."): you accept well-maintained outside code held as a library, B's treatment; it decides nothing. **client-framework** ("[2026-11-14 08:32] owner · approved — Should be moved ro React. Typescript. Will need linting and type checking tooling, as well as vite."): T3 Code is React, strict TypeScript, linted and built by Vite, so B's "its own gates" meet these words; no option overturns it. **consumer-contract-versioning** ("[2026-11-13 19:39] owner · approved — There are multiple A/B/Cs here. No way to decide on all things. Those are separate decisions. For the original question, I agree with approach B"): you asked that separate decisions be separate cards, which is why the page caps are a card of their own; it decides nothing here. **dream-applied-kinds** ([its card](../../workflow/analysis/dreaming.md#dream-applied-kinds), "[2026-12-01 10:00] owner · rejected — anything really. Not need to limit what it can change or not."): rules can change through ordinary review; it is about what a dream may change, not a reversal of your own rules, and decides nothing. **refactor-review-added** ([its card](../../workflow/analysis/dreaming.md#refactor-review-added), "[2026-12-02 05:50] owner · approved — A"): the board files a refactor review every 25 counted closes (`symphony.toml:83`). It changes no behaviour and no test (`crates/symphony/shipped/skills/task-orchestrator/refactor-review.md:22-25`), so it cannot carry out A. Under B its reach leaves T3 Code's folders out; it decides nothing.

    **Where the detail is.** [The code rules](#the-code-rules), [T3 Code's own gates](#t3-codes-own-gates), [T3 Code against each](#t3-code-against-each), [How it was measured](#how-it-was-measured); [one backend](merge-one-backend.md#merge-backend), [the client](merge-client.md#merge-client-base), [keeping up with upstream](merge-upstream-tracking.md#merge-fork-holding).

## The page budgets

A cap counts a whole first visit in a fresh browser, headers and WebSocket frames included
(`apps/symphony-web-tests/tests/browser/main.rs:606-627`). It leaves out pictures, cache hits, idle
prefetches and the keep-alive pings of the feed (the board's live stream of changes), as the card on
what a cap counts, [first-visit-budget-pings](../../DECISIONS.md#first-visit-budget-pings),
approved. No page may fetch wasm (`main.rs:507`).

| Figure | Page | Whose | Recorded at |
|---|---|---|---|
| 300 KB (300,000 bytes in the test's comments), first visit | `/` and `/tasks` | the owner's | `docs/history/owner-words.md:115-117`; `apps/symphony-web/AGENTS.md:144` |
| 20 KB, return visit | `/` and `/tasks` | the owner's, as the guide records it | `apps/symphony-web/AGENTS.md:144`; no dated words found |
| 115,000 | home | the test's, set below 300,000, never raised | `apps/symphony-web-tests/tests/browser/main.rs:106-109` |
| 150,000 | the board | the test's, raised to this by the owner | `main.rs:110-114`, the only record |
| 145,000 | a task's page | the test's, never raised | `main.rs:115-119` |
| 20,000 | each capped page's return | the test's | `main.rs:120` |

T3 Code against the caps, from the client-cost trial (the three counts and the rows that give these
figures are under [T3 Code against each](#t3-code-against-each)): its first visits stand at 26.4 to
34.5 times the caps under the cap rule and 24.5 to 32.0 times on HTTP alone, and its returns at 13.3
to 13.8 times (medians, n=3; the thread's return n=4); the full min / median / max table is the
client's ([method](merge-client.md#how-it-was-measured)). On a return the HTTP part fits the cap;
the rest is T3 Code's WebSocket snapshot of its state, counted decoded.

212 of the landing's 215 scripts load on every page measured, whichever it is, so any page drawn in
T3 Code's client starts at its shell. Under the cap rule the landing would have to lose 92.4 % of
its bytes to reach 300,000 and 97.1 % to reach 115,000, and the thread 96.8 % to reach 145,000
(from the n=3 medians). The same visit took 3,852,472 bytes on the wire against the Symphony home's
154,508, and 1.31 s of main-thread CPU against 0.13 s (n=3; CPU time, loaded machine). The
Symphony figures are of its live board, counted until the page went quiet rather than at the
test's ready point; so counted it read 1.03x, 1.16x and 1.20x its own caps (cap rule), a window
holding traffic the test would not count (on the board, 15 to 20 re-reads of its data and 19 to 26
KB of WebSocket), the cause inferred, not tested. T3 Code was a quiet seeded copy as shipped. In
T3 Code's desktop app the bundle loads from disk, so these bytes matter for web, remote and phone
use. T3 Code caps thread
and shell payloads (`t3code/apps/server/integration/TransferBudgetReport.integration.ts:101-157`);
no byte cap on its bundle was found (read, not run). The budget test was never run against a T3
Code build.

Under the client card's B, where this card is not needed, the kit-lift trial (T3 Code's kit compiled
into the Symphony's client in a scratch copy) gives fixture figures only: the Symphony's own budget
test on its fixture (fixed made-up data) measured 155,173 / 185,752 / 199,652 bytes for home, the
board and a task's page (n=3 a step, byte-identical), each over the test's first-visit cap as built.
The controls a 17-tag inventory found with a kit counterpart were swapped mechanically and select,
tooltip and dialog loaded on first use; tabs, the attach input, panels, skeletons and phase chips
stayed, no menu or popover was used, no page was restyled, and the kit build loads no Inter font,
which T3 Code's look loads; the trial itself opened no swapped control, and a picture probe of the
same build opened two swapped selects and the picture dialog ([the client](merge-client.md)).

### How much T3 Code's shell moves by itself

This document's probe built five unmodified weekly commits of upstream, w0 (the start) to w4, and
counted the bodies of the static files a first visit to the landing loads
([method](#the-shell-drift-probe)).
"Reproduced" is T3 Code's server encoding, rebuilt by the probe; "gzip -9" is the Symphony's
server's encoding, gzip at the best level (`apps/symphony-server/src/api/client/gzipped.rs:218`),
counted with Node's zlib, not the server's own bytes.

| Week | Commit | Date | Upstream commits that week | Shell files | Raw bytes | Reproduced | Change | Gzip -9 | Change |
|---|---|---|---|---|---|---|---|---|---|
| w0 | `cefb544af3` | 2026-11-02 | start | 276 | 8,450,554 | 2,665,919 | start | 2,664,300 | start |
| w1 | `d1aeed2492` | 2026-11-10 | 753 | 274 | 8,839,507 | 2,803,380 | +137,461 | 2,803,947 | +139,647 |
| w2 | `79aa7a7b5c` | 2026-11-17 | 2,206 | 293 | 9,407,992 | 2,994,977 | +191,597 | 2,990,971 | +187,024 |
| w3 | `6f6b978667` | 2026-11-24 | 1,351 | 316 | 9,897,174 | 3,190,933 | +195,956 | 3,189,035 | +198,064 |
| w4 | `ec128fa4f9` | 2026-12-01 | 2,114 | 216 | 10,347,804 | 3,305,522 | +114,589 | 3,317,617 | +128,582 |

The largest step is w2 to w3 under both encodings, the smallest the last, which came with a bundler
update, a second build entry and a re-chunking whose shares were not separated. After four weeks the
reproduced shell had grown by 639,603 bytes. Week 4 read three times was identical, and 10,000 bytes
appended to one chunk raised the raw count by exactly 10,000 (n=1). The limit that goes with every
figure here: bodies of static files, with no headers, favicon, fonts or API traffic, never set
beside the whole-visit 3,678,392; one page, one period, n=4, no rate and no forecast; nothing here
measures what a product page adds. For each option: under A the needed cut grows with each step;
under B the baseline is rebuilt at each version, in the product build's environment (the same
commit built in two environments differed by 228 bytes, one `VITE_` variable the probable cause);
under C the print shows the movement; under D a fixed cap with a margin smaller than a week's step
would have been passed at each of the four imports, each raise the owner's word.

### A: the whole visit, at today's caps

A capped page is drawn in T3 Code's client only once it meets today's caps, and stays in the
Symphony's client until then. Its price is unknown: nobody built a cut. The cut falls on start-up
files upstream changes weekly (in `t3code/apps/web/`, `src/routes/__root.tsx` 11 commits,
`vite.config.ts` 17, `src/index.css` 28 in four weeks,
[counted](#figures-from-other-trials-and-analyses)); the client analysis's one sketch of a board
under 150,000 needs its own HTML entry, plain JSON reads, a forked `lib/utils.ts`, its own
stylesheet and no gt-react runtime (T3 Code's translation library), all estimates and untried, and
would not sit in T3 Code's sidebar ([the client](merge-client.md)). The return visit needs a
change of unknown size to T3 Code's sync protocol, whose data comes over one socket with no
per-read revalidation. The backend's first stage would then move only the decision queue and the
document pages.

### B: only what the product adds

A new meter: a fixture server that answers T3 Code's data the same way at every run, an unmodified
upstream build measured at each version taken, the same meter over the product's pages, and a
subtraction; today's caps hold the difference, and the whole visit and the baseline's change are
printed with no gate. It does not exist; its 1 to 3 agent-days is untimed and leaves out the fixture
server. On HTTP the baseline's three runs were within 432 bytes of each other; with the WebSocket
counted, as the cap rule does, they were 80,416 apart, most of the 115,000 home cap, so B counts the
WebSocket apart. What a product page adds over the shell, the quantity B
would hold, was never measured. B does not stop growth upstream ships, an upstream cut in a chunk
the product also changed can hide the product's growth, and the owner's 300 KB and 20 KB no longer
bound a visit.

### C: measured, not stopped

No cap on pages in T3 Code's client; their whole visit is printed, as for the 8 uncapped pages.
Nothing turns red when a page grows, the product's own code included.

### D: the whole visit, at new caps at T3 Code's size

The owner sets caps at T3 Code's measured size plus a margin, lowered as cuts land and raised only
by the owner; the test already counts a whole visit, though it was never run against a T3 Code
build. Starting figures 3,963,726 for the landing under the cap rule (3,678,392 HTTP only),
4,530,348 for the thread and 276,896 for a return (cap rule, n=3): the landing's is 13.2 times the
owner's 300,000 and the return's 13.8 times the 20,000. The margin must cover the run-to-run spread
(80,416 bytes under the cap rule) and the weekly steps. Over the four weeks measured the steps added
up to +639,603 (reproduced encoding), so a margin larger than a week's step but smaller than that
sum would also have been passed within them.

### What each answer means for the other decisions

Under [the client](merge-client.md#merge-client-base)'s A, A here keeps the capped pages in the
Symphony's client until they fit; under its B or C this card is not needed. A's cuts are edits in
T3 Code's start-up files however [the fork](merge-upstream-tracking.md#merge-fork-holding) is held;
B, C and D need none. The code rules are [their own card](#merge-rules-kept).

The fork comparison supplies no new cold-visit HTTP-byte measurement on the fixture used here. A
separate workbench, desktop bundle or instruction-update UI may move a different amount of code,
but source layout does not quantify it. Token, dollar, action and run caps in those products
concern execution, not page transport. They therefore change none of A–D's byte figures and do not
implement B's missing difference meter. The page-budget recommendation and its loss of a
whole-visit bound remain an owner choice separate from the code-rules card.

## The choice: the page budgets

What is decided is what the byte caps count and stop on home, the board and a task's page once one
of them is drawn in T3 Code's client.

- [ ] **merge-page-budgets** — If home, the board or a task page moves into T3 Code’s client, what should its byte cap stop? Today’s first-visit limits are 115,000, 150,000 and 145,000 bytes respectively, and 20,000 on a return visit. A: keep those caps for the whole visit, delaying a page’s move until it meets them. B: apply them to bytes the product adds above an unmodified T3 Code build at each upstream revision. C: measure the page and report the result without stopping it. D: set new whole-visit caps at T3 Code’s size plus a margin you choose. Recommended: B. T3 Code’s landing transferred 3,678,392 HTTP bytes on a first visit (n=3), and 212 of its 215 scripts loaded on every page measured. Approve and say A, B, C or D in the note, or comment. Not needed if **merge-client-base** is B or C, or **merge-backend** is D. *After:* merge-client-base, merge-backend. [[analysis/merge-rules-and-budgets#The choice: the page budgets]]
  [2026-12-03 16:34] agent — Posted for the board task `docs/t3code-merge-evaluation`.

    **What was measured.** A first visit to T3 Code's landing took 3,678,392 HTTP bytes (n=3). 212 of its 215 scripts load on every page measured. Over four weekly upstream steps (2026-11-02 to 2026-12-01; n=4 steps of one upstream in one period, the landing page only) the static shell of T3 Code's unmodified client grew at every step: +137,461 / +191,597 / +195,956 / +114,589 bytes with T3 Code's encoding reproduced (checked against its server at week 4 only) and +139,647 / +187,024 / +198,064 / +128,582 gzipped as the Symphony's server sends files, every step over 100,000 under both. These are bodies of the static files the landing loads, not a whole visit, never set beside the 3,678,392; no rate and no forecast follow. The same first visit took 3,852,472 bytes on the wire against the Symphony home's 154,508, and 1.31 s of main-thread CPU against 0.13 s (n=3; CPU time, loaded machine).

    **A, the whole visit at today's caps.** It keeps every verdict, and its price is unknown: nobody built a T3 Code client cut toward the caps. What was measured is how much would have to go: 92.4 % of the landing to reach 300,000 bytes and 97.1 % to reach 115,000 (cap rule, n=3). The return visit fails too under that counting. Each import meets the cuts again, in start-up files upstream changes weekly.

    **B, only what the product adds.** Its meter does not exist; its 1 to 3 agent-days is an estimate nobody timed and leaves out the fixture server it needs. It holds the part the product controls. On HTTP the baseline's three runs were within 432 bytes; with the WebSocket counted they were 80,416 apart, so B counts the WebSocket apart. What a product page adds over the shell was never measured. It does not stop growth upstream ships: the printed baseline shows it. Under B your 300 KB and 20 KB no longer bound a visit to those pages.

    **C, measured, not stopped.** No meter to build. No bound on any page drawn in T3 Code's client, the product's own code included; your 300 KB and 20 KB stop applying there.

    **D, new caps at T3 Code's size.** It bounds the whole visit with the meter the test already has. Its starting figures are about 13 times your 300 KB and 20 KB (13.2x and 13.8x, cap rule, n=3). Over the four weekly imports measured, upstream's own growth would have passed a cap with any margin smaller than a week's step at each import, and each raise is your word; a margin larger than a week's step but smaller than the four steps' sum (+639,603, reproduced encoding) would also have been passed within those four weeks. Your present figures are replaced on those pages.

    **Why B.** Under the answers recommended on the two cards this one waits on (backend A, client A) this card is needed from the first stage, since that stage as sized draws the board and a task's page in T3 Code's client; under A here those two pages stay in the Symphony's client until they meet their caps, so that stage would move the decision queue and the document pages only. The evidence narrows the choice and does not decide it: it is a choice of direction, what the caps are for. B holds what the product adds under today's caps without cutting upstream's start-up code and is meant not to turn an import red for upstream's own growth, though whether the difference holds steady across versions was not measured, while A has no price and D, with any margin smaller than a week's step, would have needed your raise at each of the four imports measured; C and D also need no cut, at the price of today's figures. Its weak points, plainly: the meter does not exist, and the visitor's whole cost is no longer bounded. Two facts the choice turns on were not established: what a product page adds over T3 Code's shell, and whether the product is used mainly from the desktop app, which loads its bundle from disk, or over the web and on phones. A is better if a trimmed T3 Code entry for home or the board is built and measured under its caps with few edits in upstream's files, or if you say the caps protect a phone or remote visitor's whole cost (then the choice is between A and D). C is better if a product page turns out to add little over T3 Code's shell (not measured), or if you say page weight matters little once the desktop app loads from disk. D is better if T3 Code's shell were shown to stay within a few kilobytes from version to version; the four steps measured did not, and say nothing of other periods. B itself weakens if a trial of its meter shows the difference is not steady on a fixed fixture. The code rules are [their own card](#merge-rules-kept).

    **Earlier verdicts checked.** A overturns none. B changes what **first-visit-budget-pings** approved a cap to count, for pages in T3 Code's client, and there the 300 KB, the 20 KB and the board's 150,000 no longer bound the visit. C drops all of those as gates there. D replaces the figures with ones about 13 times larger set by you, keeping the counting. **first-visit-budget-pings** (`docs/DECISIONS.md:217-229`): "[2026-11-11 15:18] owner · approved — A and B. This is too close to the limit anyway. Check what can be done to improve upon it for a more reasonable/comfortable range." It decided what a cap counts (everything but the feed's keep-alive pings, real feed content counted); its option C, "raise the cap", was not chosen; the words were said of `/tasks` at 249,982 of 250,000; it was answered for the Symphony's own client and never addressed a page drawn by another client. The only stated reason for a cap on that card is the agent's line under its C, "Cost: the phone's first visit gets heavier each time this is done", not yours. **The 300 KB first-visit cap on `/` and `/tasks`** (your words, no card, 2026-11-11, `docs/history/owner-words.md:115-117`, recorded in `apps/symphony-web/AGENTS.md:144`): "lets increase the budget to 300"; the guide's sentence: "`/` and `/tasks` each have a 300 KB first-visit gzip cap and a 20 KB return-visit cap, the owner's, which no agent loosens." The 20 KB has no dated quote of yours: the guide records it as yours, and `docs/history/owner-words.md` and the decisions inventory hold no words for it. **The board's cap of 150,000** (your words, no card, 2026-11-19, recorded only in the comment at `apps/symphony-web-tests/tests/browser/main.rs:110-113`): "raise budget to 150". You move a cap by your own word, in steps (125,000 to 150,000; 250,000 to 300,000 on 2026-11-11). **client-shared-runtime** (`docs/engineering/analysis/client-shared-runtime.md:62-64`): "[2026-11-13 18:17] owner · approved — A"; and of the same choice, 2026-11-13 (`docs/history/owner-words.md:197-198`): "seems like the obious choice. I'm okay with keeping it t 557 for now, and a follow up to investigate this option". Its Dioxus details are superseded; what survives is that home and the board keep their own caps, chosen over a 7 MB saving that needed the board's cap raised. **desktop-client** (`docs/product/analysis/desktop-client.md:187`): your question of 2026-11-11 15:26, "But considering there will be an iOS app desired to exist too, how would this shape or change the decided upon solution here?", then "[2026-11-11 16:24] owner · approved — A". A question decides nothing; it is the one word of yours found that points to phone and remote use, where first-visit bytes matter most. **client-cache** (`docs/engineering/analysis/client-cache.md:54`): "[2026-11-11 18:48] owner · approved"; and, on its build's thread, undated (`docs/history/owner-words.md:188-189`): "Large documents should not be eager loaded… a given amount of its content could be pre-loaded (equivalent to a screen render or a bit more of it)." The Symphony's small return visits rest on its device cache and its revalidated reads; T3 Code's data comes over one socket. It decides nothing. **dream-applied-kinds** (`docs/workflow/analysis/dreaming.md:323`): "[2026-12-01 10:00] owner · rejected — anything really. Not need to limit what it can change or not." A dream may then file a task that changes a cap, but a finding against your words is a card that quotes them (`crates/symphony/shipped/skills/task-orchestrator/dream.md:27-30`), a cap gives way only by a recorded gate decision once a cut came first (`RULES.md:83-85`), and the guide keeps your 300 KB and 20 KB (`apps/symphony-web/AGENTS.md:144-145`); it changes no option here.

    **Where the detail is.** [The page budgets](#the-page-budgets), [how much T3 Code's shell moves](#how-much-t3-codes-shell-moves-by-itself), [How it was measured](#how-it-was-measured); [the client](merge-client.md#merge-client-base) and its [How it was measured](merge-client.md#how-it-was-measured); [one backend](merge-one-backend.md#merge-backend).

## Spending budgets in Paperclip

Paperclip provides a separate financial control. On its older runner with the command-line
engine, a stub configured at 1.23 cents a run and a three-cent budget admitted two runs and
refused the third when 1.23 cents was reserved for each run. This tests admission under a
configured reservation. It measures neither first-visit transfer bytes nor the engineering cost
of enforcing the product rules. Neither proposed client byte limit depends on that result.
[Budget trial and defaults](../../product/analysis/paperclip-evaluation.md#paperclip-cost-default).

## How it was measured

This document owns one probe, the shell-drift probe. Every other figure says where it comes from,
and its method is in the document that owns its trial. No rule was changed and no cap raised by
this evaluation; the kit-lift trial widened the Symphony client's licence check
(`apps/symphony-web/notices.sh`) in its scratch copy only, so that its build would go through.

The Symphony's code and documents were read at `b28ecf796` and checked again at `b67d872b2`, 100
commits later: every line citation of the repository is numbered at `b67d872b2`, and each statement
about the Symphony holds there. The trials ran against `b28ecf796` or the installed release, as
each says, and their figures were not taken again.

### The shell-drift probe

**What was built.** The five unmodified commits of upstream main that the replay trials used as
weeks 0 to 4 (`cefb544af3`, `d1aeed2492`, `79aa7a7b5c`, `6f6b978667`, `ec128fa4f9`), each in a
worktree of a local clone of its own. Each was installed with the frozen lockfile and package
scripts ignored, with the install filters of the release's bundle job, and built with `apps/web`'s
build script as the release workflow's web test job runs it (its step "Boot the built web client"),
not the release's bundle build and environment (no Clerk or relay values, no telemetry channel).
Builds ran in a sandbox that allowed loopback network only. All five installs and builds exited 0.

**How a first visit was counted.** The static rule: the entry HTML and its static imports, plus
the static closures of `src/main.tsx`, the `_chat` layout and the `_chat.index` landing route, read
from each build's manifest. An independent parse of the built chunks' import statements found the
same files at all five weeks; the rule was checked against a real landing at week 4 only (all 214
scripts the rule names were loaded by the client-cost visit, which loaded one more, the draft
route). Four byte columns were counted per file, bodies only:

- raw, the bytes on disk;
- T3 Code's encoding reproduced in Node: brotli quality 4 in 64 KiB writes, each flushed, for
  compressible files of 1,024 bytes or more, raw otherwise, read from
  `t3code/apps/server/src/http.ts` and the Effect library's compression defaults; checked file by
  file against T3 Code's own server at week 4 only (216 of 216 shell files matched in each of the
  three client-cost visits, each request's encoded bytes 335 to 671 above the reproduced body,
  median 382: header bytes);
- gzip -9, the Symphony's level, from Node's zlib; with the server's rule of sending a file as it
  is when gzip is not smaller the steps move by at most 19 bytes, and the server's own bytes were
  not compared;
- one-shot brotli 11, which neither server sends: under it 3 of 4 steps pass 100,000 bytes, the
  last +87,951.

**The browser count.** Headless Chrome 158.0.8127.91 driven by Playwright 1.64.1, a fresh profile
each visit, against the probe's own static server with T3 Code's encoding and static headers, no
304 answers and 404 for API paths. With no T3 Code server, every week stopped at the same error
card (the page T3 Code's client shows when no server answers) before the chat layout loaded (187,
189, 198, 218 and 114 scripts against the shell's 274, 272, 291, 314 and 214), so these figures
count a different set of files and are not the drift; they are kept as the record control (b)
below compares. Three rounds, one visit a week each, weeks interleaved; with the 404 retries left
out, the three visits of each week agree to the byte.

| Week | Upstream commits touching `apps/web` or its packages | Brotli 11 bytes | Browser first visit at the error card, min / median / max (n=3) |
|---|---|---|---|
| w0 | start | 2,220,098 | 1,903,792 / 1,903,975 / 1,906,354 |
| w1 | 382 of 753 | 2,337,047 | 2,008,806 / 2,009,538 / 2,010,087 |
| w2 | 1,208 of 2,206 | 2,494,356 | 2,105,381 / 2,106,113 / 2,106,296 |
| w3 | 680 of 1,351 | 2,672,984 | 2,331,070 / 2,331,802 / 2,332,534 |
| w4 | 1,386 of 2,114 | 2,760,935 | 2,366,287 / 2,366,287 / 2,367,019 |

**The steps, four columns** (n=4 steps of one upstream; each step about seven days, four weeks in all):

| Step | Raw | Reproduced | Gzip -9 | Brotli 11 (sent by neither) |
|---|---|---|---|---|
| w0 to w1 | +388,953 | +137,461 | +139,647 | +116,949 |
| w1 to w2 | +568,485 | +191,597 | +187,024 | +157,309 |
| w2 to w3 | +489,182 | +195,956 | +198,064 | +178,628 |
| w3 to w4 | +450,630 | +114,589 | +128,582 | +87,951 |
| w0 to w4 | +1,897,250 | +639,603 (+24 %) | +653,317 | +540,837 |
| Steps over 1,000 / 10,000 / 100,000 | 4 / 4 / 4 | 4 / 4 / 4 | 4 / 4 / 4 | 4 / 4 / 3 |

Cumulative from week 0: reproduced +137,461, +329,058, +525,014, +639,603; gzip -9 +139,647,
+326,671, +524,735, +653,317. The w2 to w3 step by source map, in characters, not bytes:
`apps/web/src/components` +270,509, `@pierre/words` +145,431 (new in the shell),
`packages/client-runtime` +135,446, `parse5` -124,322 (it left the shell), 7.8 to 8.6 % attributed
to no source; at chunk level it is mostly code moving between chunks. The 100-file drop in the
last step is re-chunking, not a lost import: files under 1,024 bytes fell from 112 to 62 while raw
bytes still rose by 450,630. The same step moved the build tool's pin from vite-plus 1.4.0 to 1.8.0
(vite-plus-core 1.4.0 to 8.3.8001, vite 8.3.5 to 8.3.8, rolldown 1.2.15 to 1.2.19) and added a
second build entry, `epub-preview.html`; which of these caused it was not tested.

**Controls.**

| Control | What was done | What happened | n |
|---|---|---|---|
| The meter is stable | week 4's build measured three times | identical: 216 files, 10,347,804 raw, 3,305,522 reproduced | 3 |
| The meter moves | 10,000 bytes of random hexadecimal (not incompressible) appended to the largest shell chunk in a copy | raw +10,000 exactly; reproduced +5,175 (the text alone compresses to 5,094) | 1 |
| The same commit built twice | the probe's week-4 build against an earlier build of `ec128fa4f9` | +99 raw, +228 reproduced, in two chunks holding one `VITE_` variable the probe set; the variable is the probable cause, no rebuild without it | 1 |
| (b) Week 4 in the browser against the client-cost visit | browser count against browser count, round 1 of each | 2,367,019 against 3,678,248: the gap is mostly 101 scripts (1,418,483 bytes) the error card never reached, plus 4 trace requests, a second icon request this server answered in full where T3 Code's answered 304, and API answers | 3 + 3 |

**Versions and date.** Node 26.13.1 and pnpm 12.14.0 at all weeks, although weeks 0 and 1 pin
Node 26.12.1; `CI=1` and one telemetry variable set, which ends up in every week's client (the same
99 raw bytes at all five, so it does not move the steps). Measured on 2026-12-01, on a loaded
machine. Build CPU, user plus system, from the build logs: 46.0, 42.2, 47.7, 53.4 and 57.0 s for
weeks 0 to 4.

**Outside requests.** Five anonymous installs from the public npm registry with package scripts
ignored (1,222, 65, 129, 12 and 74 packages downloaded), and at least one registry metadata
request during pnpm's supply-chain verification (one recorded, at week 3; the logs do not show
whether there were others). In the headless browser, four Google hosts were asked for on every
visit and none resolved, and each counted visit logged 7 to 12 failed UDP connect attempts to a
public DNS address (149 over 15 visits), none sending data. Nothing about the owner was carried.

**Limits.** n = 4 weekly steps of one upstream in one four-week period, a period of 753 to 2,206
upstream commits a week and client versions 0.1.6 to 0.1.13, so no rate or forecast follows. One
page, the landing, by its static shell closure; other pages load more. The reproduced encoding was
checked at week 4 only; weeks 0 to 3 rest on the same server code, read, not run. A 100,000-byte
count is said with its column. The last step's bundler update, second entry and re-chunking were
not separated. The builds lack the release's environment, so a rebuilt baseline must use the
product build's. The browser figures are of an error-card page, not the drift. Fonts, the favicon,
the WebSocket and API traffic are not in the shell figure, and a return visit was derived from file
names, not run. The shell figure counts bodies of the static closure only and is never set beside
the whole-visit 3,678,392, which stays D's starting figure; the Symphony's test counts a whole
visit, headers and API answers included. Static serving was the probe's own Node server. Nothing
here says what a product page adds.

**Check, audits and repair.** A skeptic checked 28 claims: none refuted, 8 overstated and narrowed
to the forms used here. Two audits each found that the figures reproduce and asked for the account
to be repaired with no rerun; it was repaired from the saved data, and the repair was checked and
two of its slips fixed.

### Figures from other trials and analyses

| Figure | From | Its method |
|---|---|---|
| First visits, return visits, wire bytes, CPU, the 212 of 215 scripts, the Symphony's live-board readings and what their window holds | the client-cost trial (n=3 a page; the thread's return n=4) | [the client](merge-client.md#how-it-was-measured) |
| The sketch of a board entry under 150,000 bytes inside T3 Code's build | the client analysis: estimates, untried | [the client](merge-client.md) |
| The kit-lift figures (fixture, n=3 a step, byte-identical) | the kit-lift trial; its account was repaired and the repair checked | [the client](merge-client.md#how-it-was-measured) |
| The gate runs, the slices' line counts | the fork-patch trial | [keeping up with upstream](merge-upstream-tracking.md#how-it-was-measured) |
| The translation lint and its mends, `i18n:check` on the in-place tree | the two replay trials | [keeping up with upstream](merge-upstream-tracking.md#how-it-was-measured) |
| 0 outside hosts in 3 first visits | the fork-obligations trial | [licence and marks](../../operations/analysis/merge-licence-and-marks.md) |
| The 351 notice entries, 47 not plain MIT | the web build's notice manifest, counted in the rules-and-budgets analysis and reproduced by its audit | [licence and marks](../../operations/analysis/merge-licence-and-marks.md) |
| The 25 rules and budgets and how T3 Code stands on each: meets 1 as its check is written (no page fetches wasm), 5 in part, 13 not, 6 cannot be judged | the rules-and-budgets analysis's own table, of which the tables above keep the rows a merge decision turns on | this section |
| Code counts | counted in the T3 Code checkout at `ec128fa4f9`, `.repos/` left out | below |

**The code counts**, each a search in the T3 Code checkout:

- Timer sites: calls of `setTimeout(` and `setInterval(` in tracked TypeScript and JavaScript
  under `apps`, `packages`, `infra` and `scripts`, with test files, fixtures, test kits and
  generated files left out; `Effect.sleep(` the same way.
- `vi.waitFor(` calls in the tracked test files; churn: the files of each list that a commit of
  the last four weeks touched, counted by `git log --name-only`; added lines: `+` lines of the same
  log holding the pattern. Polling waits: `vi.waitFor(` and `expect.element(` calls in test files,
  about 2,660, each with Vitest's default 1 s bound.
- Python: tracked `.py` files and the workflow steps that run `python3`. JavaScript: tracked files
  ending `.js`, `.jsx`, `.mjs` or `.cjs`. Settings descriptions: `description=` or `description:`
  in non-test files under `apps/web/src/components/settings`, an upper bound on shown text. Frame
  sites: `iframe`, `webview` and `sandbox` in non-test files of `apps/web/src`, each read.
- AI lines: commits with a `co-authored-by:` line naming an AI tool, or any line saying the commit
  was generated with or by one.
- The client size line: every file of one built web client but source maps and compressed font
  chunks; without wasm, also leaving out `.wasm` files.
- Start-up files: the commits of the last four weeks touching each of
  `t3code/apps/web/src/routes/__root.tsx`, `t3code/apps/web/vite.config.ts` and
  `t3code/apps/web/src/index.css`, counted by `git log` per file.

**The estimates.** Every agent-day figure assumes one agent marks or classifies 15 to 60 sites an
hour, and reads and rewrites 1 to 4 sites an hour, in an 8-hour day; recurring figures are per four
weeks of upstream at the measured pace (6,424 commits). None was timed. The own-code figures (2.5 to
6 agent-days, and B's meter at 1 to 3) have no per-site basis.

## Not established

- **Why the caps exist.** The owner never said; the only stated reason is an agent's line on
  [first-visit-budget-pings](../../DECISIONS.md#first-visit-budget-pings) about a phone's first
  visit.
- **What a product page adds over T3 Code's shell**, the quantity B would cap.
- **The budget test against a T3 Code build.** It was never run, and the Symphony's own build was
  not measured on its fixture in the same trial.
- A T3 Code client cut toward the caps, and so A's price.
- B's meter: not built, its fixture server not sized, and whether the difference it would gate
  holds steady across upstream versions.
- The shell's drift in other periods, on other pages and on the WebSocket, and a return visit in a
  browser.
- The share of the last weekly step that is the bundler update or the second build entry.
- How T3 Code's WebSocket snapshot grows with more threads or with live agents.
- Whether the merged product is used mainly from a desktop app loading from disk, or over the web.
- Whether the Symphony's code rules applied to upstream files survive weekly merges: no trial
  applied them and replayed weeks over them.
- The agent-day rates: assumed, not timed.
- How many of the 592 timer and sleep sites are pacing the timed-wait rule allows (a debounce, a
  throttle, a retry with backoff, a deadline on a wait, a clock's tick or a check for an event its
  watcher can drop, through a named helper).
- How often T3 Code's gate goes red on load on an idle machine.
- T3 Code's full CI gate in any replay week: never run.
- Whether "anywhere" in the owner's AI-authorship words reaches a dependency's history.
- A dated owner quote for the 20 KB return cap.
- "Tests with the code" and "one landing path" for T3 Code's code: judged, not counted.
- The phone budget, layout shift and animation checks on T3 Code, which emits no ready mark they
  wait for.
- The docs audit and the names check over T3 Code's 133 Markdown files.
- Where the office viewers in T3 Code's client take their fonts from.
- Any legal reading of the licences.
