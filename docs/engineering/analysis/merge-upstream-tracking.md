# Keeping up with upstream

If the merged product (the Symphony joined with T3 Code) edits T3 Code's code, it becomes a fork:
its own copy, carrying its changes and merging in T3 Code's new commits, called upstream here. An
agent merging upstream once a week is workable for one small page, at a cost every week; the
recommendation is to keep the product's own code in files of its own ([the choice](#the-choice)).

Upstream moves fast: [its history](#upstreams-pace-and-shape) shows a median 1,294.5 commits a
week over the last 8 weeks (n = 8 weeks, min 589, max 2,204). One page of the Symphony's task
board was written into T3 Code in place and in files of its own, and each was merged with
[four weeks of upstream](#the-replay-week-by-week) (run, one merge a week). In each of the four
merges, upstream changed 17 to 19 (18, 19, 19, 17) of the 20 T3 Code files the in-place page
edits, and none of its 11 files of its own. The own-files page still needed registration lines,
entries in T3 Code's lists that make T3 Code find it, in 12 T3 Code files; they conflicted every
week, and it did less than the other. Overriding T3 Code's modules from outside is not easy
either: beyond workflow files (scripts that chain agents and steps into runs), T3 Code loads no
code at run time (read, not run).

Both ways share the largest costs. Each week upstream took the number of the fork's database
migration, and the previous week's database was refused until one row was deleted (4 of 4 weeks,
on database copies, no server started). An upstream commit that wrapped the app's strings for
translation broke the code of both pages with no conflict. A published or distributed fork owes
its own name and marks, and a scripted rename of the name people see touches 758 files at
`ec128fa4f9`. Held as a committed patch over four weekly merges (run), it conflicted in 37, 65,
182 and 76 files, settled only by re-running the script each time. It rests on T3 Code at
`ec128fa4f9` (2026-12-01) and replays of one small page, one merge a week. The Symphony was read
at commit `b28ecf796` and checked again at `b67d872b2`. No merge was timed, so lines and hunks
(blocks of conflicting lines) count text, not time. [The choice](#the-choice) puts A, edited in
place, or B, own modules, to the owner; it is not asked where [one backend](merge-one-backend.md)
and [the client](merge-client.md) leave T3 Code's files unedited, so no fork is made.

## Upstream's pace and shape

Upstream moves fast: 6,424 commits in the four weeks from `cefb544af3` to `ec128fa4f9`, each pull
request one squashed commit on a linear history. The pace is counted from upstream's history
alone by the trial called seam-stability (named for the registration points, or seams, it also
counted; [how](#seam-stability)), in 7-day windows back from `ec128fa4f9`. The replays' weeks
[below](#the-replay-week-by-week) run between other commits, so the two series differ.

| week, 7 days back from `ec128fa4f9` | commits | distinct files changed |
|---|---|---|
| the most recent week | 2,117 | 3,262 |
| the week before | 1,351 | 3,812 |
| two weeks before | 2,204 | 3,556 |
| three weeks before | 752 | 2,626 |
| last 8 weeks, min / median / max (n = 8) | 589 / 1,294.5 / 2,204 (10,745 in all) | 2,626 / 3,467 / 5,215 |
| last 12 weeks, min / median / max (n = 12) | each week in [who commits](#seam-stability) | 1,070 / 3,181 / 5,215 |

The pace rose inside the 12 weeks: a mean of 1,343 commits a week over the last 8 weeks against
278 in the 4 before, 4.8x, so every 12-week median here understates the present pace. By folder,
the server (`apps/server`) took a median 487.5 commits a week over the last 8 weeks and the web
client (`apps/web`) 418.5; every folder is [in the method](#seam-stability).

**Who commits.** 744 distinct authors in the last 4 weeks. The top five author 62% of the commits,
and the most active maintainer account authored 35%.

**How releases are cut.** 18 stable tags in 12 weeks (v0.0.42 to v0.0.45 and v0.1.0 to v0.1.13),
all commits on main, with no maintenance branch: 3 / 496 / 1,924 commits and 0.1 / 3.5 / 13.9 days
apart (min / median / max, n = 18 gaps), beside 319 nightly and 62 preview tags (git tags marking
upstream's other builds; [the detail](#seam-stability)). There is no changelog and no CODEOWNERS
file. A fork that follows stable releases instead of main takes the same changes in batches, a
median 496 commits at a time (read from the tag gaps; no fork followed releases).

**What changes between releases.** The parts a fork builds on change every week (min / median /
max a week, n = 12 weeks, in which the pace rose 4.8x): 1 / 4 / 18 migrations added; contract
definitions (the types client and server exchange) changed other than by adding 6 / 22 / 49 times;
the WebSocket method list (the calls a client can make to the server) grew from 124 to 267, with
methods removed in 2 of the 12 weeks, 17 in all ([the detail](#seam-stability)). The one protocol
break of the window (the client-server protocol moved from version 1 to 2, `de34391427`, 1,907
files) lies before the replays' base `cefb544af3`, so no replay crossed it.

## The places an integration touches

T3 Code paths carry the prefix `t3code/`, and a claim from code alone is marked read, not run.
A registration point, or seam, is a line in an upstream file that lists the product's page, route,
setting, server part or migration so that upstream's code finds it. seam-stability picked 33 such
files and counted their change over 12 weeks (n = 12, the pace rising 4.8x inside them): 19 / 29.5
/ 33 of them touched a week, by 42 / 110.5 / 208 distinct commits; leaving out the 11
repository-wide sweeps (commits of 300 files or more), the median of files touched a week is 28.5.
95.3% of the touches came from commits that are not comment, translation, naming, dependency or
lint changes (classed by subject). The 33 files are the trial's own pick, and an integration edits
a subset. The fourth column counts the weeks in which a file's way of registering changed, as far
as the trial's signals caught it (a lower bound); the last says how a change there reached the fork
in the in-place replay [below](#the-replay-week-by-week) ("not observed": no replay met a break).

| seam file | registers | commits a week, min / median / max | weeks its way of registering changed | how a change reached the fork |
|---|---|---|---|---|
| `t3code/apps/web/src/routes/*` and `routeTree.gen.ts` | page routes, and the generated route tree | 0 / 1.5 / 3 (the tree) | 1: Settings and Usage became modals (`3faeb9e6f9`) | text conflict in the generated tree, weeks 1 and 2 |
| `t3code/apps/web/src/routes/__root.tsx` | the app shell | 1 / 4 / 10 | 1: chrome sync moved out (`148d2fdc0e`) | not observed |
| `sidebar/SidebarChrome.tsx`, `sidebar/mainAppLocation.ts` | sidebar entries, the active page | 0 / 3.5 / 4 and 0 / 0.5 / 4 | 0 for the first; 1 for the second, created nine weeks back (`9a91177c3e`) | text conflict, weeks 2 and 3; a lint error from the translation sweep, no conflict |
| `CommandPalette.tsx` | the command palette | 5 / 10 / 17 | 3: one split removed 957 lines | text conflict, weeks 1 and 2; lint errors from the sweep |
| `settings/settingsSearch.ts`, `SettingsPanels.tsx` | settings sections, search and panels | 3 / 10 / 19 and 2 / 8 / 16 | 2 and 1 | text conflict in week 1; in week 3 the sweep renamed a helper the slice called: a type error, no conflict |
| `t3code/packages/contracts/src/rpc.ts` | the method list and `WsRpcGroup`, the group of all methods | 2 / 10 / 15 | 1, when the old orchestration methods were replaced; methods were also deleted in one other week | text conflict, weeks 2 and 3 |
| `t3code/packages/contracts/src/settings.ts` | the settings schema | 5 / 12.5 / 20 | 1 | text conflict, week 1 |
| `t3code/apps/server/src/ws.ts` | the map from each method to its handler | 4 / 21 / 34 | 2: instrumentation moved (`d021f57bf3`); the new orchestration code (`de34391427`) | text conflict, weeks 2, 3 and 4 |
| `t3code/apps/server/src/server.ts` | the list that assembles the server's parts | 3 / 11 / 28 | 1: all 49 part names renamed | text conflict, week 4 |
| `t3code/apps/server/src/auth/RpcAuthorization.ts` | `RPC_REQUIRED_SCOPES`, the permission each method needs | 1 / 6 / 17 | 1: restructured, rows 178 to 161 (`28ce9d1c17`) | text conflict, weeks 3 and 4 |
| `t3code/apps/server/src/persistence/Migrations.ts` | the migration import list | 1 / 4.5 / 21 | 0 flagged; grew 49 to 122 imports | text conflict every week, and at run time: the id taken, the older database refused |
| `t3code/packages/client-runtime/package.json` | the export map | 2 / 8.5 / 14 | 0 flagged; grew 57 to 170 exports | text conflict, week 3 |
| translation catalogues (`t3code/apps/*/src/i18n/translations/*.json`) | the app's strings, keyed by a hash of the English text | not among the 33 | | no conflict in the weekly replays, which carried no keys; see below |

The catalogues reach a fork another way: upstream's CI check of the catalogues fails until the
fork's keys are in every catalogue, and once they are, the week-4 merge meets 1 conflict hunk in
each of 10 catalogues (in-place replay, one probe). Only `Migrations.ts` and the client-runtime
`package.json` grew at every weekly checkpoint with no flagged change of shape, and both were edited
in all 12 weeks. The permission table changed shape seven weeks back from `ec128fa4f9`, and the
routes five weeks back. Five named upstream features each edited 9 to 21 existing files
([the list](#seam-stability)). Eleven sweeps fell in 6 of the 12 weeks; the new orchestration code
(the server code that drives agent threads, the protocol break above) and a comment-pruning sweep
each touched 29 of the 33 seam files.

**Where an integration hooks in without editing upstream's files** (read, not run; each count is
seam-stability's commits over 12 weeks to that surface, a measure of how often it changes):

- MCP servers (programs that give an agent tools over the Model Context Protocol) a person adds in
  `settings.json` under `mcpServers` (`t3code/docs/user/tools.md:1-25`); MCP toolkits 292 commits,
  in every week.
- ACP agents (agents speaking the Agent Client Protocol) from the registry or a local command
  (`t3code/docs/user/providers-acp.md`; `provider-acp` 243 commits and the provider adapter
  interface, through which T3 Code's server drives each kind of agent, 61, both counted from seven
  weeks back); ACP as a seam is
  [harnesses as the seam](merge-harness-seam.md).
- Outside agents over T3 Code's MCP endpoint (`t3code/docs/user/outside-agents.md`, 23 commits).
- Workflow scripts a person drops in T3 Code's workflows folder, a feature of Labs (T3 Code's
  settings page of switches for features in beta) that is off until turned on there
  (`t3code/docs/user/workflows.md:3, 9`; the server's workflow code took 47 commits, all in the
  last 2 weeks);
  `t3.json`, a project file of shared actions (`t3ProjectFile.ts`, 13); a managed policy, an
  administrator's locked settings (`t3code/docs/user/managed-policy.md`, 3); the environment's HTTP
  API (37); themes (`t3code/docs/user/appearance.md`, not counted).

**Where it cannot.** T3 Code loads no code at run time beyond workflow files, so overriding its
modules (replacing part of its code from outside it) is not easy. A page, a route, a sidebar entry,
a setting, a server part and a table each need a line in a static list in upstream's files: A
edited 20 upstream files at 24 points for one page, and upstream's own test "registers every
migration file" refused a migration kept outside `t3code/apps/server/src/persistence/Migrations/`
([the sample](#the-sample-integration)). The way of sending such hooks upstream is closed: the
contribution guide auto-closes "Architecture overhauls (extensions, plugins, new connection
methods)" and new features from outside the team, save a small feature from a vouched contributor
(`t3code/CONTRIBUTING.md:8, 23-28`), and invites forks with their own branding
(`t3code/CONTRIBUTING.md:141-143`).

## The sample integration

The trial called fork-patch built a small copy of the Symphony's board (its page of tasks in
columns by stage), called the slice here, into T3 Code at `cefb544af3` two ways
([how](#fork-patch)). A writes it into T3 Code's own files in upstream's patterns; B keeps it in
files of its own and adds to T3 Code's files only the registration lines it must have. The slice
is a board page with a saved filter by executor (the agent assigned to a task),
a sidebar entry, a palette action and a switch that shows the Done column, placed in Labs,
T3 Code's settings page of switches for features in beta (`LabsSettingsPanel.tsx:40` in
`t3code/apps/web/src/components/settings`). This trial measured both variants itself, so its table
sets them side by side; both were then merged with four weeks of upstream
([the replay](#the-replay-week-by-week)).

| | A, edited in place | B, own modules, thin hooks |
|---|---|---|
| upstream files modified | 20 (+151 / -3) | 12 (+48 / -0) |
| registration points, hand-counted | 24 | 13 |
| files of its own | 11 (+711) | 14 (+868) |
| of the upstream lines | 126 hand-written in 17 files, 4 in 2 test files, 21 in the generated `routeTree.gen.ts` | 25 hand-written in 10 files (11 registration, 12 import, 2 blank), 2 in a test, 21 in the generated `routeTree.gen.ts` |
| its migration | in upstream's folder and list | in upstream's folder too, moved there after upstream's test refused it outside |
| what it does that the other does not | a Back link and a settings-search hit (both seen); a capability gate and upstream's own sidebar item (both read in code) | none: it carries a 29-line copy of `SidebarUtilityItem` instead |
| its own checks | `tsc` for 4 packages, the server test 3/3, the route test 2/2 | the same |

Both worked on a development stack: the migration ran, 14 fixture tasks showed in 9 columns, the
filter `amber-heron` was kept after a reload and "Open board" was in the palette; that turning the
Labs switch off removed the Done column was checked in the light scheme only.

Where in each of upstream's lists the fork puts its line (its placement, or slot) changes how
much it conflicts. A probe merged each variant onto `ec128fa4f9` in one jump with `git merge-tree`,
textually, with nothing built at that commit (3 identical runs): A 17 files and 41 hunks, B 9 files
and 24 hunks at the one placement chosen, 11 hunks of each in the route tree. 15 hunks of each are
forced whatever the placement (4 by the migration id, 11 in the route tree). Placed again, B's
figure falls to 3 files and 15 hunks with slots picked in hindsight, and to 7 and 22 with every
line placed first in its list.

![The in-place board page inside T3 Code at ec128fa4f9 after four weekly merges: columns Backlog to Blocked with the fixture tasks, Cancelled clipped at the right edge](merge-upstream-tracking/t3-fork-board-in-place-dark.webp)

The in-place variant at `ec128fa4f9` after four weekly merges: 14 fixture tasks, Cancelled clipped
at the right, the board's Notifications region (a tenth area) out of frame, a Back link at the
bottom left. The orange sidebar notice is T3 Code's own warning that the trial's environment,
labelled Evaluation, is under heavy load (`SidebarHostPressureWarning.tsx:171` in
`t3code/apps/web`, read).

![The own-modules board page at ec128fa4f9 with the executor filter amber-heron applied: three cards in Concept, In progress and Review](merge-upstream-tracking/t3-fork-board-own-modules-filtered-dark.webp)

The own-modules variant on the same commit after its translation mend, with the executor filter
`amber-heron` chosen; the replay recorded it still chosen after a reload.

![T3 Code's Labs settings at ec128fa4f9 with the slice's switch "Board: show the done column" turned on among upstream's rows](merge-upstream-tracking/t3-fork-board-setting-dark.webp)

The in-place variant's switch among upstream's Labs rows, at `ec128fa4f9`.

## The replay, week by week

Each variant of the slice was merged with upstream at four weekly checkpoints: `cefb544af3`
(2026-11-02) to `d1aeed2492` (2026-11-10), 753 commits; to `79aa7a7b5c` (2026-11-17), 2,206; to
`6f6b978667` (2026-11-24), 1,351; to `ec128fa4f9` (2026-12-01), 2,114. An agent resolved the
conflicts; after each merge and, where one was needed, a hand fix of the code (a mend), a typecheck
of four packages and the slice's own two tests ran and passed. Each
variant's figures stay in its own table, because each trial's check allows only one comparison of
the two ([side by side](#the-two-ways-side-by-side)).

### Edited in place

The in-place replay, one merge a week ([how](#the-in-place-replay)). Conflict lines are the lines
inside conflict markers on both sides; resolution lines are the diff of each conflicted copy against
the result. A catch-up merge takes all four weeks in a single merge; a rebase replays the slice's
commits onto the new base instead of merging. Upstream's gate is its own check command,
`vp run check:changed`, which lints, typechecks and tests what changed; "green" means passed.

| replay week | conflicted files | hunks | conflict lines | resolution lines | errors in the slice after the merge | mend lines | the slice's own checks after the mend |
|---|---|---|---|---|---|---|---|
| 1, to 2026-11-10 | 9 | 16 | 98 | 82 | 0 | 0 | green |
| 2, to 2026-11-17 | 10 | 27 | 176 | 110 | 0 | 0 | green |
| 3, to 2026-11-24 | 9 | 14 | 96 | 39 | 1 type, 12 lint | +20 / -12 in 5 files | green |
| 4, to 2026-12-01 | 7 | 12 | 82 | 32 | 0 | 0 | green |
| four weeks | 35 | 69 | 452 | 263 | 13 | 32 | |
| one catch-up merge, resolved knowing the weekly answers | 17 | 41 | 531 | 173 | | | same final tree |
| rebase of week 1, resolved knowing the weekly answers | 9 | 16 | 98 | 58 | | | same tree `b10c0eeed5`; no hook ran |

"Green" is the slice's own checks: upstream's full gate was not run in those weeks. The catch-up
merge met more conflict lines than the four weeks together (531 against 452) and was resolved
knowing the weekly answers, so its 173 resolution lines are no measure of effort. The rebase's 58
resolution lines against the merge's 82 come from how the count reads each conflicted copy, not
from less work: it gave the same tree as the merge. Most conflicts were upstream features appended
at the slice's own registration lines, such as the Issues page in week 2 and thread handoff in
week 4, and no file was renamed or moved ([each week's](#the-in-place-replay)). The migration list
and its reconcile test (an upstream test that checks the list against the migration files) made 16
of the 69 hunks and 192 of the 452 conflict lines; the server registration lines and a test's mock
made 19 hunks. The toolchain moved under the fork: a new type checker, browser driver, Node and
build tool in four weeks ([the versions](#the-in-place-replay)).

### Own modules, thin hooks

The own-modules replay, one merge a week ([how](#the-own-modules-replay)). This trial gives the
lines written by hand in resolving as added and removed (markers excluded), without and with the
regenerated route tree.

| replay week | conflicted files | hunks | conflict lines | hand-written lines, no route tree | with the route tree | migration renamed | type errors | lint errors |
|---|---|---|---|---|---|---|---|---|
| 1, to 2026-11-10 | 5 | 10 | 44 | +8 / -8 | +9 / -8 | 79 to 81 | 0 | 0 |
| 2, to 2026-11-17 | 6 | 18 | 140 | +8 / -8 | +21 / -17 | 81 to 99 | 0 | 0 |
| 3, to 2026-11-24 | 4 | 6 | 64 | +7 / -7 | +7 / -7 | 99 to 112 | 0 | 13 |
| 4, to 2026-12-01 | 4 | 6 | 52 | +7 / -7 | +7 / -7 | 112 to 123 | 0 | 13 |
| four weeks | 19 | 40 | 300 | +30 / -30 (60) | +44 / -39 (83) | 4 | 0 | 13, mended once |
| one catch-up merge, resolved knowing weeks 1 to 3 | 9 | 24 | 402 | +14 / -14, the translation mend left out | +27 / -27 | 1 | | never linted |
| rebase of week 1 in two steps, resolved knowing the weekly answers | 5, then 1 | 10, then 1 | 44, then 4 | | | | | same tree; no hook ran |

The rebase stopped once for each of the slice's two commits, hence two figures per cell. Its
typecheck and its own tests passed after every merge; 3 route-test runs failed for reasons of the
test machine and were run again. Upstream's lint was red from week 3 until the mend described
below. The migration seam (its entry in the list and the reconcile test) made 16 of the 40 hunks,
192 of the 300 conflict lines and 20 of the 30 hand-written lines; the one-line registration sites
made 10 hunks and 49 lines. Placing the fork's lines first in each list over the four weekly merges
did not help: 17 files, 38 hunks and 301 lines against 19, 40 and 300 as placed (textual). The
slice's own files met no conflict, and fell behind two upstream patterns with nothing in them to
flag it: upstream moved its sidebar items to a shared tooltip (`ea3328c50c`, a 2-line import
conflict in upstream's `SidebarChrome.tsx` only) while the slice's item keeps its own, and
upstream's Labs panel went from 0 to 11 calls of `useSearchableSetting` while the slice's settings
row has none.

### What broke with no conflict

- **The translation sweep.** Upstream's commit `055b44919e` in week 3 wrapped the app's strings for
  translation, renamed `searchableSetting` to `useSearchableSetting` and added the lint rule
  `no-untranslated-copy`. In place: 1 type error and 12 lint errors, mended with +20 / -12 lines;
  upstream's pre-commit hook (a git hook in T3 Code's repository that lints the staged files when
  a commit, here the merge commit, is made) saw 7 of the 12. Own modules: 13 strings became lint
  errors in 4 files, the hook passed in weeks 3 and 4, and upstream's gate failed on lint alone
  until a mend of +32 / -13 code lines and +209 / -11 catalogue lines (9 keys in 11 catalogues).
- **The catalogue check.** Upstream's CI runs `vp run i18n:check`
  (`t3code/.github/workflows/ci.yml:116-117`). It fails on the in-place final tree (n = 3) and
  passes on upstream's own week-3 commit; it passes once the slice's 10 keys are in every
  catalogue, +20 / -1 lines in each of 10 catalogues. New keys carry the English text
  (`t3code/docs/internals/14_i18n.md`): nothing was translated.
- **The migration id.** A migration is a numbered database change the server applies. Upstream
  added 44 migrations, ids 79 to 122, and took the fork's id every
  week: 79 to 81, 81 to 99, 99 to 112, 112 to 123, in both replays. The migrator runs only ids above
  the highest recorded one, and `assertV2MigrationsCanRun` refuses a database whose recorded name
  for an id differs (`t3code/apps/server/src/persistence/Migrations.ts:295-315`, read, not run). The
  previous week's database was refused 4 of 4 times in each replay, on copies through
  `runMigrations()`, no server started; after the fork's row in that table was deleted, 3, 19, 14
  and 12 migrations ran. That repair is safe only because the slice's table is created only if
  absent; the fork's row was kept on saved copies.

### The two ways side by side

Each trial's figures were checked afterwards by a second reader, whose check lists the sentences a
document may state from it. The one comparison both replays' checks allow, word for word (a hunk
is one block of conflicting lines, the markers are the lines git writes around it, the route tree
is the web app's generated list of pages, and the i18n code mend is the hand fix after the
translation sweep):

> Over the same four weekly merges of upstream T3 Code (cefb544af3 to ec128fa4f9), without
> translation catalogs variant A conflicted in 35 files / 69 hunks / 452 lines and variant B in 19 /
> 40 / 300 (each week's conflicted files summed, lines inside the markers on both sides, one merge
> per week), and resolving them changed 263 lines in A and 83 in B (diff of each conflicted copy
> against the result, markers excluded; both include 23 lines of the regenerated route tree, B also
> 8 lines of migration-id edits outside the conflicts, and neither includes the i18n code mend, A
> +20/-12 at week 3, B +32/-13 after week 4). With the catalog keys that upstream's CI check
> i18n:check requires (A 10, B 9 per locale, the English text in every locale, added by script),
> only the week-4 merge changes, measured the same way against the same upstream commit (git
> merge-tree, 3 identical rounds): appended, the catalogs add 10 files / 10 hunks / 3,348 lines for
> A and 3,338 for B (totals 45 / 79 / 3,800 and 29 / 50 / 3,638); placed first, 220 and 210 lines
> (totals 672 and 510); all but 19 (A) or 18 (B) lines per catalog are upstream's own new catalog
> text. Lines written with the catalogs cannot be set side by side: B added its keys once after
> week 4 (+209/-11 in 11 catalogs) and resolved no merge that carried them, while A added +200/-10
> at week 3 and then resolved the week-4 merge (400 lines for the 10 catalogs by the same diff
> count, a 20-line block counted removed and re-added, plus +20/-1 in the new pl.json).

B's slice has no capability gate (A shows the board entries only when the server reports the
board), no settings-search entry and no Back link, so it does not carry
the same behaviour as A's. Its count also depends on where its lines sit: in the one-jump probe B
went from 9 files and 24 hunks as placed to 3 and 15 or 7 and 22 placed otherwise (textual).

### What a slice this small cannot tell

- The in-place slice is 862 added lines in 31 files, the own-modules slice 916 in 26; neither
  count scales to a whole product.
- Its one table is created only if absent; no data migration on an upstream table was tried, and
  nothing under `apps/mobile`, `apps/desktop` or `packages/shared` was touched.
- Upstream's own tests were not run in the weeks; one translation wave fell in the window; four
  weeks are one sample, one merge a week; effort is in lines, hunks and steps, not time; the changes
  that would have written the slice with fewer conflicts are inferred, not tested.

## The rename a fork owes, replayed

A published or distributed fork must "Use your own branding" (`t3code/TRADEMARK.md:17`); what the
policy and the licence ask is [licence and marks](../../operations/analysis/merge-licence-and-marks.md).
The trial called rebrand-replay wrote a display codemod, a script that rewrites "T3 Code",
"T3 Connect" and "T3 Tools" to a stand-in name in every text a person sees, re-keys the catalogues
and replaces the mark images ([how](#the-rename-replay)). At `cefb544af3` it changed 552 files and
1,278 lines; at `ec128fa4f9` 758 files and 6,157 lines, because upstream added its 33 catalogues
inside the window (0 to 33; 2,451 lines with "T3 Code" at the end). Catalogue keys are hashes of
the English text, so the rename re-keys 379 entries ([by area](#the-rename-replay)).

Holding the rename as a committed patch, merged over the same four-week range at four weekly
checkpoints of its own (723, 2,205, 1,338 and 2,158 commits), not the replays' checkpoints:

| rename merge, at its own checkpoint | conflicted files | hunks | files merged clean yet holding new upstream names |
|---|---|---|---|
| 1 | 37 | 38 | 68 |
| 2 | 65 | 80 | 74 |
| 3 | 182 | 337 | 98 |
| 4 | 76 | 98 | 62 |

The four merges sum to 360 conflict events over 303 distinct files and 553 hunks; one merge over
the whole range gives 230 files and 342 hunks. The two are not a like-for-like cost: 52 files
conflicted in more than one merge and count once for each in the 360, and each weekly merge's
conflicts are smaller and newer. Every week, taking upstream's side and re-running the script
settled each conflict, which held only because the patch was nothing but script output. A real
rename carries hand edits; an estimate, not a merge, puts 144 of 483 such lines (79 of 201 files),
about 30%, among the lines upstream changed or abutted by `ec128fa4f9`. The files that merged clean
yet held new names show the script must run again at every merge. Each week upstream also added
lines that name the brand in forms the script does not rewrite (a bare "T3", "T3 Chat",
`t3.codes`): 114, 209, 293 and 167 such lines outside the catalogues, a regex upper bound, 45% of
them in tests.

- Renaming the identifiers too (package scope, variables, schemes, the name of T3 Code's data
  folder) raises the one merge to 1,684 files and 2,230 hunks, one unresolved merge.
- The renamed tree was never installed, built or tested. As written, the script edits three patch
  files the lockfile pins, so a frozen-lockfile install is expected to fail; it also breaks the
  asset names of the Arch Linux packages (AUR), authorship fields and comments, and the article
  before the stand-in name in about 46 lines ([how](#the-rename-replay)).
- Both sample slices merge with the display rename with no conflict; merged with `ec128fa4f9`,
  rename and slice give 244 files and 383 hunks (A) and 236 and 366 (B), the rename's 230 and 342
  plus each slice's own.

The policy does not say whether identifiers no person sees count as branding;
[licence and marks](../../operations/analysis/merge-licence-and-marks.md#not-established) quotes the
policy without interpreting it, lists that question among what is not established, and leaves
renaming the identifiers to the owner.

## Taking upstream without a fork

- **The Symphony's server in front of T3 Code** (run with a stand-in, the one-roof trial): behind
  a front program written for the trial in the place of the Symphony's server, which was never run
  there, an unmodified T3 Code 0.1.13 at the root address, with the Host header kept, paired
  (admitted the browser with a one-time code), held its socket and drew Settings and a draft view
  in 3 of 3 fresh browser profiles ([the one-roof trial](merge-one-backend.md#the-one-roof-trial)).
- **T3 Code's client against another server** (run, the wire-stub trial): a throwaway Rust server
  answering 4 of 267 methods with invented data made the unmodified web client connect and draw, in
  3 of 3 loads; a read-only slice that says nothing about re-implementing the server
  ([the wire-stub trial](merge-one-backend.md#the-wire-stub-trial)).
- **MCP servers, outside agents and ACP agents** (read): the hooks
  [listed above](#the-places-an-integration-touches) need no code edit, and draw no page.
- **Pages inside threads** (read, never tried): MCP servers that support MCP Apps "render
  interactive UIs directly below their tool calls" (`t3code/docs/user/html-renders.md:15`), and
  interacting with one "requires the thread's agent session to be running" (`:18`). It is the one
  listed way that would draw the product's pages inside an unmodified T3 Code; whether a board is
  usable that way was never tried.
- **An unmodified T3 Code installed from upstream** (read) updates itself to upstream's build and
  carries upstream's name: its self-update reads upstream's repository
  (`t3code/packages/shared/src/cliRelease.ts:6`) and the npm package `t3`
  (`t3code/apps/server/src/cloud/npmRelease.ts:66`).

## How close other forks are to their upstream

On 2026-12-03, the GitHub lists examined held 2,377 of T3 Code’s reported 15,248 forks, 1,490 of
Paperclip’s 19,835 and 137 of Orkas’s 510. Five additional T3 Code forks and two Paperclip forks
were studied by name. Measurements thus covered 2,382, 1,492 and 137 attempted default branches,
respectively. The T3 Code upstream head for these counts was `450925de8a`. Among measured
branches with a shared history and fork-only commits, 604 T3 Code forks,
229 Paperclip forks and one Orkas fork had a commit since 2026-09-04. The following comparison
takes the subset with at least 100 non-merge commits of its own.

| Upstream | Qualifying forks | Median days since the last shared commit | Median upstream commits missing by hash |
|---|---:|---:|---:|
| T3 Code | 145 | 7 | 2,172 |
| Paperclip | 27 | 54 | 3,850 |
| Orkas | 1 | 40 | 466 |

Of the 145 T3 Code forks, 73 shared a commit dated within seven days and 93 within fourteen.
For each listed branch the counts use the default head, its merge base with the measured upstream
head and the commits reachable from only one side. The date is the shared commit’s date.
A cherry-picked change can be present with a different hash. The listings omit many forks, and
a branch without a common commit has no comparable age. A one-fork cell has no spread to estimate.

These figures describe the observed histories. They cannot price a week of maintenance or establish
that a particular merge procedure caused a fork to stay close. The four-week replay above measured
the conflicts and repairs for one board page. Paperclip also had 4,551 commits in the 12 weeks to
`7636441c46`. Porting a Paperclip subsystem would add another source to follow. Building from its
ideas would leave that source outside the product’s merge history.
[Paperclip development history](../../product/analysis/paperclip-evaluation.md#how-it-is-developed)
and [fusion options](../../product/analysis/paperclip-evaluation.md#the-ways-to-take-something).

Pult’s written procedure assigns one agent to import upstream with `monore uptake upstream`,
resolve conflicts by path and run targeted checks. A second agent reviews before the mirror is
published. Its own workbench and plugin directories coexist with edits to the T3 server and web
client. The procedure gives no schedule, the external `monore` state was unavailable, and this
survey did not run an import. [Pult’s upstream instructions at `e3caddd7`](https://github.com/ashakirzianov/pult/blob/e3caddd7/AGENTS.md#L52).

### Source boundaries and agent intake

The checked examples do not establish that separate folders cause a fork to keep pace. On the
2026-12-03 default-branch measurement, these T3 forks had the following whole-fork footprints and
histories:

| Fork | Own non-merge commits | Upstream commits absent by ancestry | Shared commit dated | Modified/deleted upstream paths |
|---|---:|---:|---|---:|
| Foredeck | 302 | 118 | 2026-12-02 | 529 |
| Swarmcode | 207 | 176 | 2026-12-02 | 283 |
| 13kparkin's board client | 750 | 1,158 | 2026-11-29 | 5 |
| T3o | 482 | 2,108 | 2026-11-26 | 228 |
| esveo/t3code | 1,438 | 1,101 | 2026-11-30 | 299 |
| e-kotov/t3code | 1,007 | 24 | 2026-12-02 | 322 |

Foredeck is closer by ancestry despite more changed upstream paths than T3o. The five-path board
fork still owns copied UI and another client. These are counterexamples to a simple
footprint-to-lag claim, not a controlled comparison of placement: purposes, behavior, size, age
and intake targets differ. Shared dates are commit dates, not integration dates; differently
hashed ports can be present. None of these numbers measures a maintainer's time or a Symphony
port.

The closest repository-contained agent intake in the comparison is `esveo/t3code` at `4a01d68f` :
a weekly workflow merges, gives the agent bounded repair rounds, uses the pre-merge fork's fixed
check script and publishes from a separate job. Failed checks leave draft work that can continue.
Model access and a publishing secret are prerequisites. Source inspection establishes the
mechanism, not an observed successful import or verified isolation.
[Workflow](https://github.com/esveo/t3code/blob/4a01d68ff807a02d594358b21c147fb717746e5c/.github/workflows/fork-upstream-sync.yml#L25-L28)
and
[fixed-script boundary](https://github.com/esveo/t3code/blob/4a01d68ff807a02d594358b21c147fb717746e5c/.github/scripts/fork-upstream-sync.sh#L1-L25)
.

Swarmcode's two-upstream job needs credentials and repair must be enabled. Its normal sync leaves
the isolation boundary unverified. E-kotov adds footprint and feature checks. Review is optional
and its repair controls differ by harness. Aorwall documents a Loop and inventory checks. Whether
the procedure recovers an incomplete update remains open. Pult needs its external monore source. A
written skill, declared schedule or current ancestry gap therefore supports a different claim from
a completed, reviewed import.
[The upstream comparison](../../product/analysis/orchestration-landscape-forks.md#17-keeping-up-with-an-upstream-by-having-an-agent-fold-in-its-updates)
owns the full list and its qualifications.

## What an agent doing the weekly merge needs

Each line is something a replay met, not a design; no time per merge was measured.

- Run upstream's gate (`vp run check:changed`) and its catalogue check after every merge: the
  pre-commit hook lints staged files only (it saw 7 of 12 errors in place, and passed the
  own-modules tree in weeks 3 and 4), and the week-1 rebase in each replay ran no hook (one event
  each).
- Renumber the fork's migration whenever upstream adds an id at or above it, and repair the fork's
  row in the table of applied migrations on the fork's databases (refused 4 of 4 in each replay, on
  copies, no server started); that repair is safe only for a migration that can run again.
- Regenerate `routeTree.gen.ts` (the router's Vite plugin does it under `vp dev` and `vp build`;
  there is no script of its own); after a translation change, add the fork's keys to every
  catalogue, knowing that is English text, not translation.
- Re-run the rename script at every merge, with the lockfile fixed, and expect the toolchain to
  move under the fork.

## The choice

The merged product is the Symphony, this repository's task board, decision cards and documents for
agent work, joined with T3 Code, a desktop and web app for coding agents. When an earlier answer
makes the product a fork, its own code sits in one of two places: written
into T3 Code's files, in upstream's patterns, or kept in files of its own with only the
registration lines, or hooks, that T3 Code's static lists require. The place decides where each
weekly merge meets upstream's changes, and what a later reader can tell apart by path. The card
below puts that to the owner (the person who decides for this repository); it is asked only if
[one backend](merge-one-backend.md#merge-backend) is answered A (T3 Code's server becomes the one
backend, inside a fork of T3 Code) or [the client](merge-client.md#merge-client-base)
is answered A (the Symphony's pages rebuilt inside a fork of T3 Code's web client), since their
other answers leave T3 Code's files unedited.

- [ ] **merge-fork-holding** — If an earlier answer changes T3 Code's code, the product becomes a fork that an agent keeps merging as T3 Code moves (a median 1,294.5 commits a week over 8 weeks); this card picks where the product's own code sits, which sets where each merge meets upstream's changes. When the merged product has to change T3 Code's code, are those changes written into T3 Code's own files, or kept in files of the product's own with only short registration lines in T3 Code's files? A: edited in place, in T3 Code's files and upstream's patterns. B: own modules, thin hooks, with only the registration lines it must have in T3 Code's files and a direct change there an exception each later merge meets. Recommended: B, because in each of four weekly merges upstream changed 17 to 19 (18, 19, 19, 17) of the 20 T3 Code files the in-place page edits, and none of its 11 files of its own. Approve and say A or B in the note, or comment. Not needed if **merge-backend** is D, or if it is B or C and **merge-client-base** is B or C. *After:* merge-backend, merge-client-base. [[analysis/merge-upstream-tracking#The choice]]
  [2026-12-03 16:34] agent — Posted for the board task `docs/t3code-merge-evaluation`.

    **What was measured.** One page of the board was built into T3 Code two ways and merged with four weeks of upstream, one merge a week (n = 1 a week). Upstream changed 18, 19, 19 and 17 of the 20 upstream files the in-place page edits and none of its 11 own files. For the page, A edits 20 upstream files at 24 points and B 12 at 13 (one build each, points counted by hand). Side by side, in the trial's words: "Over the same four weekly merges of upstream T3 Code (`cefb544af3` to `ec128fa4f9`), without translation catalogs variant A conflicted in 35 files / 69 hunks / 452 lines and variant B in 19 / 40 / 300 (each week's conflicted files summed, lines inside the markers on both sides, one merge per week), and resolving them changed 263 lines in A and 83 in B (diff of each conflicted copy against the result, markers excluded; both include 23 lines of the regenerated route tree, B also 8 lines of migration-id edits outside the conflicts, and neither includes the i18n code mend, A +20/-12 at week 3, B +32/-13 after week 4)." Counted with the translation catalogues, only the week-4 merge's figures change ([the whole paragraph](#the-two-ways-side-by-side)). B's page did less: no capability gate, no settings-search entry, no Back link. In both, upstream took the fork's migration number every week and the previous week's database was refused 4 of 4 times, on copies; a translation sweep broke the code with no conflict.

    **A, edited in place.** The product's code goes into T3 Code's files, in upstream's patterns. Most of its conflicts were upstream features appended at the page's own registration lines; the week-3 translation sweep gave 1 type error and 12 lint errors; upstream's catalogue check fails on the final tree until the keys are in. The product's lines cannot be told from T3 Code's by path, so finding, checking or lifting them out means a diff against upstream (inferred). For the same reason no list of paths keeps the refactor review the board files on a count to the product's lines: its template has it read every source file its window changed, each weekly import's included, and a refactor it made in T3 Code's files is one more edit each merge meets (`crates/symphony/shipped/skills/task-orchestrator/refactor-review.md:17-25`, read, not run). It gives the fuller behaviour of the page measured, and leaves direct changes to T3 Code's code, when needed, with no exception rule.

    **B, own modules, thin hooks.** For one page it still edited 12 upstream files (+48 lines, 21 of them in the generated route tree) at 13 points, and its migration had to move into upstream's folder. Its migration entry and the test that checks the migration list were 16 of 40 hunks, 192 of 300 conflict lines and 20 of 30 hand-written lines. Its count depends on where its lines sit in upstream's lists (3 files and 15 hunks to 7 and 22, against 9 and 24 as placed, textual). Its lint was red from week 3 until a mend the commit hook did not prompt. Its hooks cannot be sent upstream: the contribution guide auto-closes extensions and plugins. Its page did less (no capability gate, no settings-search entry, no Back link, a 29-line copy of an upstream component). Its own files fell behind two of upstream's patterns (a shared tooltip, a settings-search hook) with no error and no conflict in them. The refactor review the board files on a count would not find them either, as it reads only the files its window changed (`crates/symphony/shipped/skills/task-orchestrator/refactor-review.md:17`). A list of T3 Code's paths keeps that review out of upstream's code, and with it out of the product's hooks in 12 upstream files and its migration in upstream's folder. A direct change inside T3 Code's files becomes an exception everyone who edits must keep, and "thin" is shown for one page only.

    **Why B.** The evidence narrows the choice and does not decide it: one page of the board, four weekly merges. Upstream's change reached 17 to 19 of the 20 upstream files the in-place page edits each week and none of its 11 own files; in the own-modules replay the page's own files met no conflict either, so under B the product's own files sit where no merge met them and only its registration lines (in 12 upstream files for one page) meet upstream's changes, and those still conflicted every week. The refactor review the board files on a count leans the same way, since only under B does a list of paths keep it mostly to the product's code; it cures none of B's weak points. What weakens it, plainly: the gap is not all placement, since B's page did less and its count moves with where its lines sit; the largest costs are the same under both and do not choose (the migration number taken every week with the refusal until one row of the table of applied migrations was deleted, 4 of 4, on copies; a translation sweep that broke the code with no conflict; the rename at every merge if the product is published or distributed); one page over four weeks shows the kinds of break and that each was mended, not the size of a whole product's carry; no replay crossed a protocol break, a data migration on an upstream table, the mobile or the desktop app, and no mend was timed. A is the better answer if a replay carrying more than one page with the same behaviour both ways, or a count of the hooks the whole product needs, shows B's hooks reach as many upstream files as A's edits; or if the product needs to change T3 Code's own behaviour often, not only add its own pages. A trial of MCP Apps inside an active thread, or a suitable extension interface accepted upstream, could remove some frontend hooks and reopen **merge-client-base**. This card falls away only if the selected backend, client and desktop all require no changes to T3 Code. Backend A still puts the board into a T3 Code server fork.

    **What the forks add.** Foredeck lacks fewer upstream commits than T3o despite more changes to upstream files. The five-path board fork also maintains copied UI code and its own client. Whole-fork histories leave the cause of those differences and the time spent on updates open. Pult's shelf and reply controls provide a narrower extension example. [Source boundaries and agent intake](#source-boundaries-and-agent-intake)

    **Earlier verdicts checked.** Neither option overturns an approved card. **symphony-update-command**, "[2026-11-11 12:43] owner · approved — B. There will be other projects using it. New releases can be pushed for urgent bugfixes, but generally should be generated based on nightly builds that would do a full verification cycle and conciliation.": how projects follow the Symphony; how often the fork takes T3 Code (stable tags or main) is the plan's, the same for A and B. **blueprint-shape**, rejected, "[2026-11-23 11:14] owner · rejected — This should work like the create-react-app used to work like. Which is to have it be and starter but that allows future changes to continue to propagate, as long as the project does not change settings that the blueprint puts in place. Once they do, then this now becomes a separate and its own version, which the user can still ask for upstream changes, but would require an agent task for updates given there's no guarantee of non breaking changes there. This sounds like C? But not exactly": about blueprints; it shows a model of a changed copy of an upstream in which untouched parts follow and changed parts become the project's own, taking changes by an agent task. B keeps that line by path; A spreads it through upstream's files. It decides nothing here. **blueprint-following**, "[2026-11-23 12:21] owner · approved — A": an analogy only (untouched parts arrive by themselves once checks pass); the replays show those checks must include upstream's lint and catalogue check, which the commit hook did not run. **consumer-contract-versioning**, "[2026-11-13 19:39] owner · approved — There are multiple A/B/Cs here. No way to decide on all things. Those are separate decisions. For the original question, I agree with approach B" (and, in `docs/history/owner-words.md`, 2026-11-13: "I would like to publish crates (MIT license) to crates.io as the pacakge manager"): if the merged product is published, the trademark duties apply and the rename is carried at every merge, under A and B alike; whether they reach a product used only by you and a consuming project is a question for a lawyer. **symphony-own-names**, "[2026-11-11 22:02] owner · approved — B - … remove the bandaid quickly. Break things then fix them ASAP" (one word left out): a precedent about the Symphony's own names; under a fork the T3 Code rename is not done once but met again at each merge, under A and B alike. **release-run-on-github**, "[2026-11-18 12:54] owner · approved — Yes, correct": a fork cannot take upstream's release pipeline as it is; [the desktop app](../../product/analysis/merge-desktop.md) owns that, the same for A and B. **client-framework**, "[2026-11-14 08:32] owner · approved — Should be moved ro React. Typescript. Will need linting and type checking tooling, as well as vite.": it makes a fork of T3 Code's client possible in the same stack and decides nothing between A and B. **plugin-delivery-choice**, "[2026-11-12 10:17] owner · approved — Let's go with B first, measure results against the current approach for a post change comparison.": a project's own code kept in a program of its own behind a versioned protocol; it leans toward keeping the product's code apart and decides nothing here. **refactor-review-added** (`docs/workflow/analysis/dreaming.md:660`), "[2026-12-02 05:50] owner · approved — A": the board files a refactor review, a task that reads the source files changed since the last one and refactors them, once `[dreams] refactor_every` counted tasks have closed, 25 in this repository (`crates/tasks/src/dreams.rs:71-77`, `symphony.toml:83`, `crates/symphony/shipped/skills/task-orchestrator/refactor-review.md:11-17`). In a fork each weekly import is a counted task too (`crates/tasks/src/counted.rs:27-35`, `crates/tasks/src/dreams.rs:103`), so under A and B alike reviews and dreams come sooner and take in upstream's changes, unless the project's words for the review leave T3 Code's code out (today every changed `*.rs`, `*.ts` and `*.tsx` file, the client's built distribution left out, `.agents/skills/task-orchestrator/refactor-review.project.md:7-9`). That is mostly a list of paths under B and none under A: it leans toward B and decides nothing. **dream-applied-kinds** (`docs/workflow/analysis/dreaming.md:323`), "[2026-12-01 10:00] owner · rejected — anything really. Not need to limit what it can change or not.": a dream or a refactor review may change any file through the ordinary review, and the review reads AGENTS.md, the package guides and RULES.md whole (`.agents/skills/task-orchestrator/refactor-review.project.md:9-10`). So a line saying what the loop leaves of T3 Code's code, and under B that a direct change there is an exception, binds it only once written in those files, under A and B alike; it decides nothing. **dream-experiments** (`docs/workflow/analysis/dreaming.md:536`), "[2026-12-01 10:02] owner · rejected — a human deciding goes against the principles of self improvement." (the first of its three sentences): an experiment puts each task in an arm by a hash of its slug (`crates/tasks/src/experiment.rs:542`), and a change to the code reaches both arms alike (`docs/workflow/analysis/dreaming.md:558-559`). Where the product's code sits cannot be tried on half the tasks, so those words do not decide this card. The rule `commits/no-ai-authorship` (your words of 2026-11-11, not a card): "no claude code or codex co authorship anywhere"; under A and B alike a merge with upstream's history brings 5,592 commits with AI lines, and [the later card](#what-a-later-card-decides) settles that, not this one.

    **Where the detail is.** [[analysis/merge-upstream-tracking#The replay, week by week]], [[analysis/merge-upstream-tracking#The two ways side by side]], [[analysis/merge-upstream-tracking#The rename a fork owes, replayed]], [[analysis/merge-upstream-tracking#How it was measured]]; [one backend](merge-one-backend.md#merge-backend), [the client](merge-client.md#merge-client-base), [the desktop app](../../product/analysis/merge-desktop.md), [rules and budgets](merge-rules-and-budgets.md#merge-rules-kept), [the refactor review](../../workflow/analysis/dreaming.md#the-refactor-review).

## What a later card decides

If a fork is made, how upstream's history enters the product's repository is a decision of its
own, not made here. Of upstream's commits, 5,592 of 15,609 in all history and 1,362 of 6,424 in the
four weeks carry an AI co-author or a generated-by line (one `git log` count at `ec128fa4f9`; the
definition: a `co-authored-by:` line naming an AI, or any line saying the commit was generated with
or by a tool). seam-stability counts 1,367 of the same 6,424 by its own list of identities, a
different definition. The Symphony's rule `commits/no-ai-authorship` (`RULES.md`) is about its own
commits and rests on words recorded on 2026-11-11 in `docs/history/owner-words.md`: "no claude
code or codex co authorship anywhere". The Symphony's own import doctrine for its consuming
projects is "Merge, never squash or rebase" (`docs/operations/UPSTREAM_DOWNSTREAM.md:73`).

This decision follows only if a fork is made, and no import without history was tried. Three ways,
each read, not run, with what it costs an agent that merges weekly:

- **One squashed snapshot per import, kept on a branch of its own.** The product's history holds
  no upstream commit; the agent reads what changed in an upstream clone, and the merge base is the
  previous snapshot.
- **A rewritten history.** Every rewritten commit gets a new hash, so each import must be rewritten
  the same way or the merge base is lost.
- **The history accepted as third-party work.** The rule would need an exception for imported
  commits, and at the pace of the four weeks measured (6,424 commits) each four weeks of upstream
  brings about 1,362 such commits.

## How it was measured

The Symphony's code and documents were read at `b28ecf796` and checked again at `b67d872b2`, 100
commits later: every line citation of this repository is numbered at `b67d872b2`, and each
statement about the Symphony holds there. The trials below measured T3 Code and forks of it only,
so none of their figures depends on the Symphony's commit, and none was taken again.

All runs below were made on 2026-12-01, against T3 Code clones at the commits named, on one
heavily loaded machine. CPU figures are user plus system CPU seconds unless marked user CPU, min /
median / max with n; no wall clock is given. Each trial was checked afterwards by a second reader
(the skeptic check) and later audited against what it was asked; each check lists the statements a
document may make from the trial, and the figures above appear only in those forms. In the three
trials that built code (fork-patch and the two replays), a control shows the CPU meter reads work:
an idle command against a busy one of about 2 CPU seconds. No figure of these trials compares
T3 Code with the Symphony: they measured T3 Code and forks of it only.

### Seam stability

History only, no patch rebased: `git log` and `git show` over upstream's history at `ec128fa4f9`,
12 weeks back, in 7-day windows ending at that commit. The extraction ran three times with
byte-identical output (104.2 / 124.7 / 126.6 user CPU s, n = 3); the control of `ec128fa4f9`
against itself reads 0 changes, and `LICENSE` reads 0 commits in the window. Area shares divide the
source files changed in a week (no tests, generated files or translations) by the source files at
`ec128fa4f9`, min / median / max over 12 weeks (n = 12): `apps/server` 159 / 385.5 / 679 of 904
(43%), `apps/web` 269 / 549 / 943 of 1,581 (35%), `packages/contracts` 15 / 43.5 / 63 of 86 (51%)
and `packages/client-runtime` 27 / 110 / 163 of 291. These count paths since deleted or renamed;
counted only on paths present at `ec128fa4f9`, `apps/server` is 359 (40%) and `apps/web` 528.5
(33%). Over the last 8 weeks (n = 8) the medians are 398, 669.5, 44.5 and 115. A share counts files
touched, not what a merge costs. Commits were classed by subject
alone; release notes and pull-request metadata were not read. Upstream only: no figure here is set
beside the Symphony's own pace.

Where the commits land, by folder (`apps/server` is the server, `apps/web` the web client,
`apps/mobile` the phone app, `packages/contracts` the wire types client and server share,
`packages/client-runtime` code the clients share, `packages/shared` code all parts share):

| folder | median commits a week, last 8 weeks (n = 8) | last 12 weeks (n = 12) |
|---|---|---|
| `apps/server` | 487.5 | 278.5 |
| `apps/web` | 418.5 | 307.5 |
| `apps/mobile` | 221 | 178.5 |
| `packages/contracts` | 85 | 77 |
| `packages/client-runtime` | 121.5 | 93 |
| `packages/shared` | 91.5 | 71.5 |

How upstream adds things, over the last 8 weeks (existing files edited per commit, tests and
generated files included, true medians; some shares true in part by construction, as a class is
defined by the file it edits):

| addition | commits | existing files edited, min / median / max |
|---|---|---|
| RPC method | 58 | 5 / 32.5 / 208 |
| server service | 49 | 1 / 26 / 208 |
| setting | 34 | 4 / 25.5 / 89 |
| SQL migration | 61 | 2 / 7 / 208 |
| route or page | 12 | 11 / 26.5 / 78 |
| MCP tool | 21 | 6 / 26 / 100 |
| provider | 10 | 20 / 32 / 244 |

The seam files by group, touched a week over 12 weeks (n = 12):

| seam group | files | touched a week | distinct commits a week | file-commit touches a week |
|---|---|---|---|---|
| web | 11 | 7 / 9.5 / 11 | 20 / 37 / 51 | 32 / 54.5 / 77 |
| contracts | 7 | 4 / 7 / 7 | 11 / 37.5 / 61 | 11 / 54.5 / 80 |
| server | 11 | 5 / 9 / 11 | 13 / 45 / 112 | 16 / 74.5 / 138 |
| client-runtime and shared | 4 | 1 / 4 / 4 | 2 / 17.5 / 26 | 2 / 21.5 / 30 |
| all | 33 | 19 / 29.5 / 33 | 42 / 110.5 / 208 | 67 / 205.5 / 303 |

A file-commit touch counts one commit once per seam file it touches; distinct commits count it
once. Over the last 8 weeks (n = 8): 26 / 30 / 33 files touched, by 74 / 116 / 208 distinct
commits. Touch counts include the comment and translation sweeps; without the 11 sweeps the median
is 28.5. "No change of shape" is a lower bound: the trial flagged only the changes its signals saw.
The five named features and the existing files each edited: a route and panel (`85dcfa61ca`) 21,
an RPC method (`8969e1d8d0`, one call a client makes to the server) 15, a server service
(`20501a0221`) 17, a setting (`48a64a8b68`) 9 and a migration (`4aab23cd72`) 18. A sweep is a
commit of 300 files or more.

Who commits, by 7-day window back from `ec128fa4f9` (bot-authored and reverts are commits):

| weeks back | commits | distinct authors | top-5 share | bot-authored | reverts |
|---|---|---|---|---|---|
| 0, the most recent | 2,117 | 200 | 74% | 3 | 1 |
| 1 | 1,351 | 276 | 60% | 1 | 0 |
| 2 | 2,204 | 381 | 64% | 5 | 0 |
| 3 | 752 | 128 | 61% | 5 | 2 |
| 4 | 1,238 | 241 | 55% | 6 | 2 |
| 5 | 864 | 52 | 85% | 5 | 3 |
| 6 | 1,630 | 334 | 54% | 3 | 12 |
| 7 | 589 | 121 | 57% | 3 | 1 |
| 8 to 11 | 359 / 230 / 270 / 254 | 56 / 46 / 41 / 35 | 70 to 78% | 7 to 9 | 1 to 2 |

744 distinct authors in the last 4 weeks and 1,170 in 12; the top five author 62% of the commits
over 4 weeks and 56% over 12; the most active maintainer account authored 35% of the last 4 weeks'
commits. No author is named here.

The stable tags of the last 12 weeks are all commits on main; the seven most recent:

| stable tag | date | commits main has moved past it at `ec128fa4f9` | commits since the previous stable | days since the previous |
|---|---|---|---|---|
| v0.1.7 | 2026-11-04 | 6,253 | 659 | 3.6 |
| v0.1.8 | 2026-11-09 | 5,743 | 510 | 5.8 |
| v0.1.9 | 2026-11-11 | 5,545 | 198 | 1.5 |
| v0.1.10 | 2026-11-16 | 3,621 | 1,924 | 5.5 |
| v0.1.11 | 2026-11-20 | 2,978 | 643 | 3.4 |
| v0.1.12 | 2026-11-25 | 1,886 | 1,092 | 5.0 |
| v0.1.13 | 2026-11-26 | 1,485 | 401 | 1.5 |

Over all 18 stable gaps of the 12 weeks (v0.0.42 to v0.0.45 and v0.1.0 to v0.1.13): 3 / 496 /
1,924 commits and 0.1 / 3.5 / 13.9 days. The five measured consecutive steps (v0.1.8 to v0.1.13)
changed 767 to 3,096 files outside `.repos/`, a rename's old and new paths both counted (765 to
3,093 counting a rename once); the other 13 gaps were not measured. Beside the stable tags: 319
nightly tags (20 / 27 / 31 a week), 62 preview tags (0 / 5 / 13 a week) and, in the last 4 weeks,
100 mobile-build and 58 mobile-preview-build tags.

What changes between releases, min / median / max a week over 12 weeks (n = 12):

- Migrations: 1 / 4 / 18 added a week, and landed migrations were edited in code 7 times, 1.8 to
  205 days after landing.
- Wire types: contract definitions changed in a way other than adding, 6 / 22 / 49 times a week.
  The WebSocket method list grew from 124 to 267 methods, 1 / 13 / 34 added a week; methods were
  removed in 2 of the 12 weeks, 17 in all, and in one week 8 keys moved between maps with their
  wire names unchanged.
- Settings: `t3code/packages/contracts/src/settings.ts` took 5 / 12.5 / 20 commits a week.
- UI primitives (the small shared components pages are built from): 47 of 61 changes to their
  props, the options a component takes, only added a prop (77%).

The trial's own correct forms for a text that cites it:

- Only the migrations import list (49 to 122 imports) and the client-runtime export map (57 to 170
  exports) grew at every checkpoint; the RPC scope table was restructured seven weeks back and the
  routes five weeks back; the others show no flagged change, a lower bound. Never "kept their shape
  for 12 weeks".
- WebSocket methods were removed in 2 of 12 weeks (17 methods), and in a third week 8 keys moved
  between maps with their wire names unchanged. Never "removed or renamed in 3 of 12 weeks".
- "The 33 registration files the trial picked", never "the 33 seam files a fork must edit".
- A stable step's file count says how a rename is counted, and that only five consecutive steps
  were measured.
- AI co-author figures for the last 4 weeks name their definition: 1,367 of 6,424 by the trial's
  list of identities, 1,362 by a pattern over co-author and "Generated" lines.

The limits its audit lists: history only, no patch rebased; the 4.8x rise of pace inside the 12
weeks; the 33 files are the trial's own pick and an integration edits a subset (five named features
edited 9 to 21 existing files); "no shape change" a lower bound; touch counts include sweeps; area
shares divide changed paths by the files at the last commit, as above; upstream only, no Symphony
baseline; release notes and pull-request metadata not read; feature-class shares partly true by
construction.

### Fork patch

The board slice was built twice at `cefb544af3`, and the registration points of each variant were
counted by hand. Both variants passed `tsc` for contracts, client-runtime, server and web, the
server test 3/3 and the route test 2/2; 1 of 8 interleaved route-test runs (B) failed to
connect to its browser and ran no test. Upstream's own gate (`vp run check:changed`) passed in 1 of
3 runs for A and 2 of 3 for B at B's fixed commit `1ebf2994ee`; every failed run of those six ended
on a browser-session connect timeout, and every test that ran passed. Counting also the one
uncounted gate run on B's first commit `f2863f71b6` (which upstream's migration-folder test failed
as well), the browser-session connect timed out in 4 of 7 logged gate runs, on a heavily loaded
machine with no load reading saved. No gate CPU is given as a cost.

Focused CPU seconds, interleaved, A always first (n = 3 unless shown):

| step | A | B |
|---|---|---|
| `tsc` contracts | 2.36 / 3.05 / 3.23 | 2.25 / 2.52 / 3.28 |
| `tsc` client-runtime | 7.35 / 10.07 / 11.21 | 7.07 / 7.83 / 11.39 |
| `tsc` server | 34.85 / 51.38 / 59.24 | 35.06 / 40.32 / 64.65 |
| `tsc` web, cold | 26.35 / 29.89 / 37.30 | 22.54 / 31.83 / 38.23 |
| server test | 3.51 / 3.56 / 4.72 | 3.30 / 3.46 / 4.22 |
| route test | 22.82 / 24.17 / 29.12 (n = 4) | 21.84 / 21.85 / 22.70 (n = 3) |

The ranges overlap: no difference was detectable at n = 3 with A always first, which is not
evidence of equal cost. The meter control: 0.06 / 0.06 / 0.06 CPU s idle against 2.06 / 2.06 /
2.07 for the 2 CPU-second loop. The one-jump probe onto `ec128fa4f9` is `git merge-tree` text only,
run 3 times with identical output; nothing was built, run or migrated at that commit, and the
refusal of an older database there is read from code. The re-placement probe moved B's lines to
other slots in the same lists. The development stack ran each variant with fixture data, pictured
in the light and dark schemes; that the Labs switch removes the Done column was checked in the
light scheme only. The limits its audit lists: one slice at one base, its points a hand count; the
probe textual and in one jump, and B's conflicts in it fall where upstream inserted at the points
B chose, not at list ends; no CPU difference detectable at n = 3, A always first; B's smaller
footprint buys four behaviour differences, two seen and two read in code; both variants were
built with Node and Playwright versions other than the base pins (Node 26.13.1 against 26.12.1).

### The in-place replay

Variant A was merged with each weekly checkpoint in turn (`git merge`, one merge a week, n = 1 a
week), conflicts resolved by an agent, then the four-package typecheck and the slice's two tests run
3 times. Conflict figures come from git's re-merge of each merge commit; resolution lines are the
diff of each conflicted copy against the result, markers excluded (`git show --remerge-diff` gives
253 against 263). Upstream's size a week, files changed outside `.repos/`: 2,650, 3,556, 3,813 and
3,261; of the slice's 20 upstream files it touched 18, 19, 19 and 17. The upstream features that
met the slice's lines: capability flags (the features the server tells the client it has),
migrations 79 and 80 and a prompt-suggestion feature in week 1 (`b24959d579`); the Issues page
(`85dcfa61ca`) and a settings method (`3a5d7f39a8`) in week 2; linked environments (`1cb3a8c753`,
`d7f6b3efca`) in week 3; thread handoff (`3f63afc1f8`) in week 4. The toolchain: `tsc` replaced by
`effect-tsgo` in week 1 (`95e53a54db`), Playwright 1.60 to 1.64.1 and Node 26.12.1 to 26.13.1 in
week 2, vite-plus 1.4 to 1.8 in week 4.

| replay week | typecheck, 4 packages, CPU s (n = 3) | offline install, CPU s (n = 3) | merge-commit hook, CPU s (one event) |
|---|---|---|---|
| 1 | 52.77 / 54.12 / 54.19 | 21.16 / 24.25 / 32.56 | 124.46 |
| 2 | 63.11 / 65.43 / 66.15 | 25.90 / 30.76 / 35.07 | 94.37 |
| 3 | 68.58 / 71.09 / 72.73 | 13.46 / 15.20 / 20.13 | 27.32, failed |
| 4 | 68.15 / 73.37 / 76.51 | 37.27 / 38.28 / 69.49 | 91.53 |

The server test took 3.49 / 3.51 / 7.29 CPU s in week 1 up to 4.66 / 4.83 / 9.05 in week 4, and the
route test 22.89 / 22.92 / 38.01 up to 26.74 / 28.12 / 41.70 (n = 3 each). The rebase of week 1 ran
no hook: 2.38 CPU s against 124.46 for the merge. The rebase's 58 resolution lines against the
merge's 82 are an artefact of the count: with the sides swapped, a resolution that keeps both sides
leaves the lines in their conflicted order and counts 0, and the two gave the same tree. The meter
control: 0.05 / 0.05 / 0.06 idle against 2.04 / 2.05 / 2.06 for the 2 CPU-second loop.

By seam over the four weeks:

| seam | weeks | hunks | conflict lines | resolution lines | mend lines |
|---|---|---|---|---|---|
| server registration | all four | 17 | 69 | 48 | 0 |
| migrations | all four | 8 | 96 | 16 | 0 |
| tests (reconcile, a test's mock) | all four | 10 | 101 | 20 | 0 |
| web route (palette, route tree) | 1, 2 | 17 | 75 | 49 | 18 |
| settings | 1 | 6 | 50 | 65 | 12 |
| contracts | 1, 2, 3 | 5 | 36 | 29 | 0 |
| sidebar | 2, 3 | 6 | 25 | 36 | 2 |

The migration ledger (the table of applied migrations) was probed on copies of each week's
database through `runMigrations()`, no server started: 4 of 4 refused; after the fork's row was
deleted, 3, 19, 14 and 12 migrations ran, and the catch-up's tree ran 45. A row moved to id 1000
was refused too, which tests a database with a row at 1000, not a fork built at 1000.

After its audits the gate and the catalogues were run again on the final tree `ac1fdcec92`:
`vp run i18n:check` fails (n = 3, 54.60 / 55.78 / 57.58 CPU s) and passes on upstream's
`6f6b978667`; `vp run check:changed` passes 8 of 8 steps (n = 1, not all of CI). With the 10 keys
added (English text, +20 / -1 in each of 10 catalogues) the check passes. A catalogue probe at the
week-4 merge (`git merge-tree`, 3 identical rounds): the control 7 files, 12 hunks and 82 lines;
the keys appended, 17, 22 and 3,430 (the catalogues adding 10, 10 and 3,348, nearly all
upstream's own new catalogue text); placed first, 17, 22 and 302. The fork's own side is 190 lines
either way. One week was probed. The rerun's logs show a 1-minute load average of 88.73 to 182.34
(17 logs).

The limits its audit lists: one small slice whose cost does not scale; n = 1 a week, effort in
lines, hunks and steps, not time; the catch-up's 173 reached with the weekly resolutions known, its
conflict lines higher (531); "green" is the slice's own checks; the database repair on copies
through `runMigrations()`, not a running server; the changes that would have written the slice
with fewer conflicts inferred, not tested; the rebase covers week 1 only; 10 keys a locale, not 9;
CPU seconds on a loaded machine, no wall clock.

### The own-modules replay

Variant B was merged the same way at the same checkpoints, with the same checks. The 72 typecheck
logs and 18 server-test and 18 route-test logs are green; 3 route-test invocations failed for
reasons of the test machine and were run again. Its log headers show a 1-minute load average of
78 to 425. The meter control read 0.05 / 0.05 / 0.05 CPU s idle against 2.05 / 2.05 / 2.06 CPU s
busy (n = 3; the busy command is not recorded).

| replay week | first install, CPU s (one event) | warm install, CPU s (n = 3) | typecheck, 4 packages, CPU s (n = 3) | server test, CPU s (n = 3) | route test, CPU s (n = 3) | merge commit with hook, CPU s (one event) |
|---|---|---|---|---|---|---|
| 1 | 145.00 | 19.93 / 20.99 / 29.99 | 55.82 / 56.85 / 72.39 | 3.42 / 3.43 / 7.43 | 22.67 / 23.75 / 23.84 | 104.59 |
| 2 | 35.08 | 17.28 / 20.22 / 28.49 | 63.24 / 67.02 / 68.03 | 4.31 / 4.46 / 8.07 | 24.49 / 25.04 / 25.67 | 96.03 |
| 3 | 25.16 | 12.71 / 16.11 / 24.14 | 76.36 / 76.75 / 76.98 | 4.29 / 4.33 / 9.14 | 25.69 / 26.08 / 44.27 | 102.71 |
| 4 | 65.22 | 27.99 / 32.10 / 35.05 | 76.39 / 76.88 / 79.35 | 4.56 / 4.84 / 9.16 | 25.11 / 28.22 / 43.76 | 88.75 |

The figures are the trial's own table, recounted by its CPU scripts. In each test series the first
round is the slowest, so a maximum is not a typical cost.

By seam over the four weeks: migrations 16 hunks and 192 lines (+20 / -20 hand-written); the route
tree 14 hunks and 59 lines; `ws.ts` 3 hunks and 9 lines; `rpc.ts` 1 hunk and 6 lines; settings 3
hunks and 7 lines (mend +6 / -4); sidebar and palette 3 hunks and 27 lines (mend +15 / -4); the
board page none (mend +11 / -5). The catch-up's extra conflict lines are in `ws.ts` (75 against 9),
the palette (58 against 17) and `settings.ts` (13 against 5), not the migrations (180 against
192). The migration probe ran on copies through `runMigrations()`: 4 of 4 refused, then 3, 19, 14
and 12 migrations ran, 45 from the week-0 copy, whose origin is not recorded; the saved filter
survived. The placement probe moved the fork's lines to the start of each list (17 / 38 / 301
against 19 / 40 / 300); the catalogue probe gave 180 fork-side lines either way. The rebase's two
steps met 5 files, 10 hunks and 44 lines (the slice's first commit), then 1 hunk of 4 lines in
`Migrations.ts` (its second). Three smaller changes the trial proposes to the slice are untested.

The limits its audit lists (its first item is replaced by the comparison above): hand-written lines
are a proxy in lines; n = 1 a week, and the n = 3 of the probes is `git merge-tree` repeating
itself; "green" leaves out upstream's lint from week 3; the refusal seen through `runMigrations()`
on copies, no server started; the placement and catalogue figures textual; the three smaller changes
untested; the catch-up's +14 / -14 leaves out the translation mend; CPU on a heavily loaded machine;
44 migrations added upstream (57 files with tests).

### The rename replay

The display codemod rewrites "T3 Code", "T3 Connect" and "T3 Tools" and their hyphenated forms to a
stand-in name in every text a person sees and in the tests that expect it, re-keys the catalogues
and overwrites the mark images; identifiers, docs, licence texts and the marketing site are left
alone. It ran in 2.4 to 4.9 CPU s a run (n = 3 at each tree). Its output was committed on
`cefb544af3` and merged over upstream at its own checkpoints, `25da7ebca6`, `c2eb8f3369`,
`fb04b4d199` and `ec128fa4f9`. The controls: the unchanged base merged with `ec128fa4f9` gives 0
files and 0 hunks; a one-line change gives 1 file and 1 hunk. At `ec128fa4f9` the patch is 669
text files and 1,804 lines, 33 catalogues and 4,353 lines, and 56 images. By area at
`ec128fa4f9`, the name stands in 101 server files, 149 web and package files, 40 desktop files and
48 mobile files. The hand-edit estimate takes the 483 visible lines the codemod leaves outside
tests at the base and counts those upstream changed or abutted by `ec128fa4f9`.

The limits its audit lists: nothing built, installed or tested, with the codemod's defects
(frozen-lockfile install, AUR asset names, authorship fields, comments in `.json` and `.patch`
files, "a" before the stand-in name in about 46 lines); "mechanical" resolution holds only for a
patch of pure script output, and a real rename's hand edits are the 144-line estimate; 360 events
over 303 files are not like for like with one merge of the four weeks; missed lines a regex upper
bound; 101 server files; the identifier rename one unresolved merge; one window, in which upstream
introduced the catalogues.

## Not established

- No replay carried more than one page, and no count exists of the registration points the whole
  product needs.
- No hand or agent time per merge was measured.
- No replay crossed a protocol break: the base already holds `de34391427`.
- The refusal of an older database was never seen on a running server; a fork migration that
  changes data, or a table of applied migrations of the fork's own, was never tried.
- Whether a high fork migration id outside upstream's sequence avoids the refusal: read from code,
  it does not; not run on a fork built that way.
- The cost of translating the fork's strings into upstream's other locales, and the catalogue cost
  beyond one probed merge.
- Upstream's full CI (test suites, build, release smoke) was never run on a fork tree.
- The renamed tree was never built, and a rename with hand edits was never merged week by week.
- No import without history was tried.
- MCP Apps as a home for the board was never tried.
- How the store mobile app behaves against a fork server that lags upstream.
- Upstream's plans: the repository holds no roadmap, and release notes and discussions were not
  read.
- Whether B's behaviour gap can be closed with more hooks, and at what cost.
- The trial of what a fork owes (fork-obligations, owned by
  [licence and marks](../../operations/analysis/merge-licence-and-marks.md)) and the separate
  analysis that sized the rename have had no second audit.
