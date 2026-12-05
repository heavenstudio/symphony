# The product's name

The Symphony, this repository's task board on which coding agents take, review and deliver work,
can keep its name, but this page recommends a new name from the factory and workshop. Buildfloor
heads those names and goes first to a trademark search; **no name is cleared, the present one
included, and a search by someone qualified comes before any name is used in public.** A factory
name is the only answer that follows all three of the owner's suggestions (another name, less
music, from the factory), a matter of direction the evidence narrows and does not decide.

The page belongs to an evaluation of merging the Symphony with T3 Code, a TypeScript desktop and
web app where a person works with coding agents such as Claude Code and Codex in chat threads.
That evaluation recommends one backend, reached by
[porting the Symphony in stages](../../engineering/analysis/merge-one-backend.md#a-t3-codes-server-by-a-staged-port)
into a fork of T3 Code (a copy of its code, kept and changed while it takes in T3 Code's new
commits). T3 Code's trademark policy asks a published or distributed fork to replace T3 Code's
name with its own, whatever the product is called (read, `t3code/TRADEMARK.md:15-17`). So keeping
the name Symphony saves only the Symphony's own rename, not the fork's. At `b28ecf796` the name
occurs 19,730 times in 1,717 of the repository's 2,833 tracked files (run, n=3, identical output).
A person meets it once in the browser tab's title and once in the header wordmark, the name set in
type, on each of 6 live pages read (run, 3 loads each). A consuming project, the first built on the
Symphony, meets it in about 94 public Rust items it may call and in eleven of the thirteen packages
published on crates.io (one count). So a rename is small where people look and large in code, where
it has not been sized
([where the name is](#where-the-name-is-today)). Four rounds of search, run in package registries,
on the web and in trademark registers, looked at 774 candidate names and left 26 standing in
[one list](#the-joint-list). Its order is a stated convention and taste, not a ranking by merit.

The Symphony was read at commit `b28ecf796` and checked again at `b67d872b2`, and T3 Code at
`ec128fa4f9`. The page's largest limit is that only two trademark registers were read for 20 of the
26 names, buildfloor among them. Two cards put this to the owner, each a question with lettered
options answered by approving one letter; the evidence narrows both and decides neither.
[The first](#product-name) asks for the name, where this page's answer is B;
[the second](#role-names), answered after it, recommends a plain word such as "lead" for
orchestrator, the one music word among the agents' roles.

## Where the name is today

On each of 6 live pages read, a person meets the name once in the browser tab's title and once in
the header wordmark beside the fermata, a music sign that is the product's logo.

Round one counted every occurrence of the word at `b28ecf796` with a counter written for the
purpose, which sorts each occurrence into one kind (a crate path, a package name, a line of prose
and so on) by the first rule that matches; a crate is one Rust library or program of the
repository. The counter's three runs gave identical output, 19,730 occurrences in 1,717 of the
2,833 tracked files, and its total equals `git grep`. Rows marked "apart" were counted once with
`git grep`; they overlap the counter's kinds and are not added to them ([how](#round-one-where-the-name-lives)).

| Place | Occurrences / files | Who depends on it | What a rename there must carry |
|---|---|---|---|
| Crate paths, the names Rust code uses (`symphony::`, `symphony_board::`, `symphony_api::` …) | 7,154 / 1,091 | consuming code: about 94 distinct items (functions, types, traits) named in the compile guards, tests that stop the build when an item a consumer calls changes (127 path occurrences); most of the 7,154 are this repository's own code | new paths beside the old, by the two-release rule: the old item is removed only in a release after the one that brings its replacement |
| Package names: eleven of the thirteen packages marked `publish = true` carry the word, all published on crates.io (`docs/workflow/RELEASES.md:188`) | 1,430 / 217 | a consuming project's `Cargo.toml` (its list of packages); plugin authors | crates.io (Rust's package registry) renames none: new packages beside the old |
| `symphony.toml`, `symphony.local.toml`, `symphony.just`, `symphony-github.toml` | 1,302 / 301 | every consuming project and machine | both names read for a release |
| `SYMPHONY_` tokens (environment variables, prefixes and fragments): 189 distinct, 53 named in docs or shipped files | 871 / 269 | operators, scripts, consumers' setups | both prefixes read for a release |
| Installed recipes, the commands `symphony init` puts in a project (`just symphony`, `just symphony-cli`, `just symphony-status`, `just symphony-ask`, `just symphony-reply`) | 377 / 84 | each consuming project's command file and skills | the new names installed by `symphony init` |
| Binaries with no package of their name | 19 / 11 | each machine's install | a release installing both names |
| State on disk: the machine folder; apart, the state folder in each repository | 36 / 23; 256 / 91 | every machine; every repository's board | a one-time move, the old place read for a release |
| Apart: GitHub check names (`symphony/eligible` and five more) | about 101 to 108 / 17 to 21 | each repository that uses the checks | both names posted for a release |
| Formats and wire (a document tag's name, request headers, keys the browser stores) | 174 / 75 | consuming documents if they use the tag (not read); the sign-in service; caches | both accepted for a release |
| Text: docs prose 1,371 (936 of prose, 435 of the `symphony` command); user-visible strings and the wordmark 552 / 142; comments 1,195; test strings 1,213 | 4,331 | readers and users | edits and a new mark |
| Paths: 21 folders and 18 files named with the word; 1,472 files under them | 1,577 mentions | nobody outside | moves and edits |

The check names are a range because the pattern of the first count was not kept; a close pattern
gives 108 in 21 files. 11,363 of the 19,730 (57.6%) fall in the counter's kinds that a consumer or
a machine also uses (crate paths, package names, project files, `SYMPHONY_` tokens, recipes, wire,
the machine folder and binaries). That is not the share a consumer depends on: most crate paths
are this repository's own code. The split by kind is the counter's alone; only the total and the
paths were checked against `git grep`. What carries T3 Code's name is
[licence and marks](../../operations/analysis/merge-licence-and-marks.md#what-carries-the-name).

## What a good name has to do

Four rounds of search looked at 774 candidate names (767 distinct, as some came up in more than one
of rounds one to three): rounds one to three drew on factory and workshop words, English,
Portuguese and Japanese among them, and round four on other trades that coordinate work, coined
words, plain words, short names and names linked to the present one. In rounds two to four, 343
of 722 fell at the package registries, having a package of that name on crates.io, npm or PyPI;
most of the rest fell at model screens (passes of an AI model that scored meaning and sound), and
others at web searches, two trademark registers and a skeptic (a further agent that searched each
surviving name again for what would sink it). Of the 26 that stand, sixteen come from round three
and ten from round four.

Every candidate met the same tests, and the list's order applies them in this order:

1. No package of that name on crates.io, npm and PyPI (the Rust, JavaScript and Python package
   registries) in three passes, and standing after the searches and a skeptic; what counts as "the
   same kind of product" there is the bar below, not applied evenly. All 26 meet it, so it
   separates none.
2. What the trademark registers read show: a live mark on the word in a software class sinks a
   name; a lighter finding (a mark in another class, or a near form) weighs against it. Classes
   are those of the international classification of goods and services: 9 covers software, 35
   business services, 42 software and technology services.
3. What the bare word carries of the product to a stranger (model screens, then a ranker, a model
   pass that orders the names).
4. Short, and said one way in English and Portuguese (model screens).
5. Usable as a command and a package name.
6. A `.com` or `.dev` that does not resolve (the DNS returns no address, which says nothing of who
   holds it).

The bar for "the same kind of product", as written: "a product or repository of the exact name
that is a task board, an agent or AI coding tool, or a workflow or CI tool, that is alive (pushed
within a year) AND has users (10 stars or more, downloads, a company or a listed product); or a
live mark on the word itself, or on its two words in that order, in class 9 or 42". The order the
tests give is a judgement over them: no reader was asked. Each round's words, how many names each
step left and what each round's lookups cannot show are in
[the search, step by step](#the-search-step-by-step).

The four-system comparison includes another product whose roles use ordinary job titles.
Paperclip at `7636441c46` stores a named agent, a role label and its manager separately.
The role can filter who may claim queued work. Symphony’s role names identify responsibilities in
a task’s delivery. Borrowing an organisational title would therefore need to preserve the
difference between a person or standing agent and the job it holds on this task.
[Paperclip role model](../../product/analysis/paperclip-evaluation.md#agents-by-role).

## The joint list

The 26 stand in one order. **The order is a stated convention and taste, not a ranking by merit.**
Inside a vocabulary (the family of words a name comes from) it is one ranker's judgement, with no
reader test; among the factory names the list puts makehall above millbell, against round three's
own order, which set millbell first on a mark only TMview (one search across the EU's trademark
office and many national offices) found for makehall. Across vocabularies it is a convention:
each name starts at its place in its own round's list divided by that list's length (buildfloor 1
of 16, benchbook 1 of 10, so buildfloor starts higher); where two start level the factory name
goes first, because the owner pointed to the factory; and tibaro, which round four put last by a
rule that neutral names go below names that carry meaning, starts at the middle instead, by
convention. Then, between close neighbours, a
register finding against one of them in registers read for both, or failing that its having no
`.com` or `.dev` that does not resolve, puts that one below. Only four pairs are fixed that way:
9 tibaro above 10 millbook, 9 tibaro above 12 lockgate, 14 lineshaft above 15 lineclear, 24
stowplan above 25 kitlane. Every other pair of different vocabularies could be swapped, the first
pairs included. Place 1 is not the best name.

The registers are the USPTO (the United States trademark office's search service), INPI (Brazil's
industrial property office) and TMview (one search across the EU's office and many national
offices). The last column is what the web searches that ran returned: four per name in round four
plus the skeptic's, a varying number in round three, most of whose result pages were not saved.

| Place | Name | Vocabulary | What it means | Most against it | Registers read | What the web searches returned |
|---|---|---|---|---|---|---|
| 1 | buildfloor | factory and workshop | build plus floor: the shop floor where builds run | a level-map editor of the exact name at buildfloor.app; .com parked; reads as construction flooring | USPTO, INPI | nothing of the same kind in the queries that ran |
| 2 | benchbook | another trade: the court | a judge's book of procedure and settled rulings | three exact-name agent repositories (6, 2, 0 stars); "bench" reads as benchmarks | USPTO, INPI (also "bench book") | nothing of the same kind in the queries that ran; the skeptic's 8 later queries found nothing named benchbook |
| 3 | pressbay | factory and workshop | the bay where the presses stand | "press" reads as the news press; .com offered for sale | USPTO, INPI, TMview (for "press bay" the first 30 of 278 results read) | nothing of the same kind in the queries that ran |
| 4 | weldyard | factory and workshop | a yard where parts are welded into one | a welding-management web app under the exact words; "-yard" crowded by agent tools | USPTO, INPI | nothing of the same kind in the queries that ran |
| 5 | plotboard | another trade: the operations room | the board on which every movement is set out | its GitHub account held by a GitHub Actions monitoring account (0 stars) | USPTO, INPI | nothing of the same kind in the queries that ran; an iOS mood-board app of the name |
| 6 | makehall | factory and workshop | a hall where things are made | MAKER HALL, registered in Korea and China in classes 9, 35 and 42, found by TMview alone | USPTO, INPI, TMview | Make (make.com) fills the results |
| 7 | byturns | plain word | "by turns", one after another | a weak picture: turn-taking, not the board or the decisions | USPTO, INPI | near names only |
| 8 | millbell | factory and workshop | the bell that called a mill's hands in and called a stop | both halves used by tools of this kind (AgentBell, millstone) | USPTO, INPI | nothing named millbell in the queries that ran |
| 9 | tibaro | coined | nothing: a coined word | TIBARON in force at INPI in classes 1 and 5; carries nothing of the product | USPTO, INPI | near names only |
| 10 | millbook | factory and workshop | the mill's daybook of what ran, by whom and why | MILL BOOKING, a live US software mark in class 42 | USPTO, INPI, TMview | an iOS app of the exact name, another job |
| 11 | cofabrica | link to the present name | co- plus fábrica, the factory in Portuguese and Spanish | live US marks containing FABRICA in software classes | USPTO, INPI | three FABRICA near forms of an AI job, each below the bar |
| 12 | lockgate | factory and workshop | the canal lock's gate that holds a boat until the keeper opens it | lockgate.ai, agent execution control of the exact name, below the bar on users alone; LOCKGATE CAPITAL, US class 36 | USPTO, INPI | crowded: exact-name repositories of a near job, 0 to 3 stars |
| 13 | millyard | factory and workshop | the site of a factory | MILLYARD (DEKA Research and Development Corp.), US class 40, and three more live marks holding the word | USPTO, INPI, TMview | nothing of the same kind in the queries that ran |
| 14 | lineshaft | factory and workshop | the overhead shaft that drove every machine on a mill floor | obscure outside engineering; no .com or .dev known not to resolve | USPTO, INPI | nothing of the same kind in the queries that ran |
| 15 | lineclear | another trade: the railway | the signalman's word that the section ahead is empty | CXV GLOBAL LINECLEARANCE ASSISTANT, live, US classes 9 and 42 | USPTO, INPI | near names only |
| 16 | trainorder | another trade: the railway | the written order sent to each station before a train could move | "train" reads as model training | USPTO, INPI | railway and model-training senses only |
| 17 | millkeep | factory and workshop | the keeper of the mill, who says what runs | MILKEEP, one letter off, live in US class 9 | USPTO, INPI, TMview (for "mill keep" the first 30 of 31 results read) | nothing of the same kind in the queries that ran |
| 18 | gearloft | factory and workshop | the loft above a workshop where gear is kept | says the storeroom more than the product | USPTO, INPI | a same-kind near name on "gear" |
| 19 | switchlist | another trade: the yard | the list handed to the switching crew | an exact-name CI-failure tool, 0 stars, below the bar | USPTO, INPI | the exact name only in uses of another job |
| 20 | moldloft | factory and workshop | the shipyard loft where the hull is drawn full size | an exact-name repository of the same job, 0 stars, below the bar on users alone | USPTO, INPI | nothing at the bar; result pages not saved |
| 21 | causelist | another trade: the court | a court's list of the cases heard each day | court software owns the word | USPTO, INPI | court cause-list tools, below the bar |
| 22 | trackwalker | factory and workshop | the railway worker who walks the track for faults | eleven letters; "track" calls up issue trackers | USPTO, INPI | nothing of the same kind in the queries that ran |
| 23 | taskeiro | factory and workshop | task plus the Portuguese trade suffix -eiro | an exact-name task runner, 0 stars, below the bar on users alone | USPTO, INPI | nothing at the bar; result pages not saved |
| 24 | stowplan | another trade: the harbour | the plan of where every piece of cargo goes | a live container load planner of the exact name | USPTO, INPI | near names only |
| 25 | kitlane | factory and workshop | the lane where kits of parts are staged | three exact-name projects of other jobs, one with 286 stars | USPTO, INPI | nothing at the bar; result pages not saved |
| 26 | headrig | factory and workshop | the sawmill's principal saw | face-capture hardware of the name fills the results; "rig" crowded | USPTO, INPI, TMview (the one word) | nothing of the same kind in the queries that ran |

How the card's names outside the factory are said: benchbook BENCH-book, plotboard PLOT-board,
lineclear LINE-clear, byturns by-TURNS, tibaro tee-BAH-ro. Meanings and pronunciations are a
model's knowledge, checked by no speaker.

Six names carry a counted register finding: millbook, cofabrica, lockgate, millyard, lineclear and
millkeep. Cofabrica's: the USPTO answer to "fabrica" holds 11 live marks and applications in class
9, 35 or 42 (8 registered, 3 pending or suspended), among them FABRICA CONSULTING (classes 35, 41
and 42, registered) and FABRICA (classes 5, 9, 40, 42 and 44, pending); INPI was asked "cofabrica"
only, never "fabrica", and its answer holds ECOFÁBRICA in another class. Lockgate's place counts
LOCKGATE CAPITAL (class 36) as round three weighed it; by the letter of the list's rule, under
which a mark that contains the word counts only in class 9, 35 or 42, it would not count, and
lockgate would sit at 11, still below tibaro. Trainorder above millkeep is nearer taste than
finding, and the two could be swapped. Software of another job carries the exact name of fifteen
of the 26: buildfloor, weldyard, millbook, millyard, trackwalker, kitlane, lockgate, moldloft,
benchbook, plotboard, lineclear, trainorder, switchlist, causelist and stowplan.

### Names in the orchestration survey

None of the 26 names appeared as a repository name, or as a whole term within a longer repository
name, among the 1,810 distinct repositories in the orchestration survey. The check started with
1,565 earlier rows, 95 entries from the sixth pass's source-reading list and 159 README or
metadata rows. Nine of the 95 repeated an earlier repository. Counting each owner/repository
once left 1,556 earlier rows, all 95 source entries and all 159 README or metadata rows.
[Orchestration survey](../../product/analysis/orchestration-landscape.md).

The comparison folded case and accents, joined separators for the exact repository-name check,
and also looked for whole terms across spaces, hyphens, underscores, dots and changes of case.
A separate search of the account names and row descriptions, additions, verdicts and follow-up
notes found no whole-term or literal substring matches. A mention in those fields would only
identify a lead to inspect. The three repositories named benchbook in the table came from the
earlier name searches, outside this survey.

### The bar for "the same kind of product"

The bar quoted [above](#what-a-good-name-has-to-do) was not applied evenly in either round. In
round four the skeptics let a name stand only when they found "nothing a buyer of this product
could confuse with it", a stricter test than the bar: they set aside seven names the bar would let
stand, and let three stand that the stricter test would sink (plotboard arguably). No name was
moved for the difference: the seven were never ranked, and the three stay on the list. In round
three the bar came late: its reruns applied it to the twelve names then listed and judged seven
more by it (moldloft, taskeiro, kitlane and lockgate are on the list because they stood; ajuri,
oyakata and fabron fall below it on other grounds), and twenty were never judged by it.

| Name | Round | What it stood or fell on | Under the bar as written | Under the skeptics' stricter reading |
|---|---|---|---|---|
| farmout | four | an exact-name repository of this job, 2 stars | stands | set aside, as it was |
| nightdesk | four | a product of this job of the exact name, no users seen | stands | set aside, as it was |
| tilvar | four | an AI translator and chat of another job, no users shown | stands | set aside, as it was |
| aguardo | four | a software-development firm, another job | stands | set aside, as it was |
| barnraising | four | a near name of this job, 3 stars | stands | set aside, as it was |
| musterbook | four | agent tools named Muster, the head of the word | stands | set aside, as it was |
| fermo | four | live marks on the word in class 35 | stands | set aside, as it was |
| benchbook (place 2) | four | three exact-name agent repositories, 6, 2 and 0 stars | stands | falls |
| switchlist (place 19) | four | an exact-name CI-failure tool, 0 stars | stands | falls |
| plotboard (place 5) | four | its GitHub account held by a CI-monitoring account, 0 stars | stands | arguably falls |
| lockgate (place 12) | three | lockgate.ai, exact name, near job, no users shown | stands narrowly; ranked | not judged that way |
| oyakata | three | an exact-name repository of the same job, 0 stars | stands; below the list on round three's criteria | not judged that way |
| fabron | three | Fabro (`fabro-sh/fabro`), one letter off, the same job, 1,922 stars | stands by the letter only; below the list | falls, as fabrel did on the same ground |

Under the written bar 27 of the 29 names round four's skeptics examined would stand, in place of
20, and the seven added were never ranked. Round three's twenty never judged by the bar are the ten
that failed the search and ten of the 25 its skeptics set aside before the bar was written, nine
of those ten on finds the bar's letter does not count. Which reading the owner wants is open, so
benchbook stands on the written bar only.

## What a rename takes

**The Symphony's own rename** follows the repository's rules for what a consumer sees
(`docs/workflow/CHECKS.md`, "Consumer API changes" and "What a landing tells a consumer"). The
table reads round one's cost table against them; it is not measured, and **no size in days, hours
or lines exists for any of it**. A landing is the step that delivers a change to the main line; a
Consumer-Note is the line it writes into the release notes for what a consuming project must do,
filed under a section: `api` for code the project calls, `manifest` for its `Cargo.toml`,
`settings` for its `symphony.toml`, `init` for more than running `symphony init` again, `once` for
a step it runs once, `board` for a move of the board's schema (the shape of its stored data).

| Kind | What the rename does | What keeps working, and for how long | Consumer-Note section |
|---|---|---|---|
| API items (about 94) | new paths beside the old | the old paths, through the release that brings the new; removed by a later task once consumers moved | `api` |
| Packages (eleven of the thirteen published on crates.io carry the name) | new packages published beside the old; crates.io renames none | the old package names are left as they are | `manifest` |
| `symphony.toml` and its sister files | new file names | both names read for a release | `settings`, `init` |
| `SYMPHONY_` variables | a new prefix | both prefixes read for a release | `settings` |
| Recipes, hooks and binaries | new names installed | a release installs both | `init` |
| State folders | a one-time move on each machine and repository | the old place read for a release | `once` |
| GitHub check names | new names posted | both posted for a release; each repository's rules on GitHub edited once | `once` |
| Formats and wire | a new tag, headers and browser keys | both accepted for a release; caches rebuild once | `init` |
| The mark files and the wordmark | replaced | nothing: a person sees the new ones | none |

Under the recommended backend the Symphony's Rust server and its board retire at the port's last
stage, which is a card of its own, and until then both servers run; the stages can also stop with
the board still a Rust program
([one backend](../../engineering/analysis/merge-one-backend.md#a-t3-codes-server-by-a-staged-port)).
So a rename made after that stage avoids the part of this table that lives in retired Rust code,
and one made before it is spent on code that later retires; how much of the table would remain
after the port is not counted. When the rename is carried out is the plan's: the plan is the later
task that turns the answered cards into steps.

**The fork's own rename**, owed under any name once the fork is published or distributed: a
display codemod (a script that rewrites the visible name everywhere) changed 758 files and 6,157
lines at upstream's head (run 3 times at each tree, with a stand-in name, nothing built or
tested). Renaming identifiers as well, and then merging upstream's newest code into the renamed
fork, conflicted in 1,684 files, a merge left unresolved ([keeping up with
upstream](../../engineering/analysis/merge-upstream-tracking.md#the-rename-a-fork-owes-replayed)).
No single constant sets T3 Code's name: the nearest are `t3code/apps/web/src/branding.ts` and
`t3code/apps/desktop/src/app/DesktopEnvironment.ts`, with the build script, the mobile config,
static files and the icon projects in `t3code/assets/` beside them (read, not run).

## When a name is needed

T3 Code's policy, as its repository holds it (the version on its website was not read), sets the
duty at `t3code/TRADEMARK.md:15`, "if you publish or distribute a fork, custom build, website,
package, app store listing, or derivative project:", and at `:17`, "Use your
own branding. Remove and replace the T3 Code name, wordmark, logos, application icons, and other T3
branding with your own." The duty falls on publishing or distributing; what a build used only on
the owner's machine must do, the policy does not say in its own words. Whether publishing packages
on crates.io, or handing the product to a consuming project, counts is a lawyer's question
([licence and marks](../../operations/analysis/merge-licence-and-marks.md#the-marks)). The card can
be answered now, so that the plan starts from one name, or left until shortly before the first
publication or distribution; either way the name is used only after a qualified search, at a time
the plan sets.

## The choice: the name

The card decides what the merged product is called: the Symphony, as now, or a new name from the
factory and workshop, from another trade, or from no trade. The name decided here goes on the fork,
its desktop app ([the desktop app](../../product/analysis/merge-desktop.md#merge-desktop-app)) and
its pages once anything is published or distributed. Five conditions bear on the recommendation
and are not on the card:

- If a lawyer reads publishing packages on crates.io, or handing the product to a consuming
  project, as distribution, the name is needed before that step.
- If a read of TMview, the EUIPO (the EU's trademark office) or WIPO (the international register)
  finds a mark on buildfloor, pressbay goes first.
- If the owner prefers the skeptics' stricter reading of
  [the bar for "the same kind of product"](#the-bar-for-the-same-kind-of-product), benchbook and
  switchlist (place 19 of the list) fall, and C's first name becomes plotboard, which arguably
  falls too.
- If the owner sets the factory aside, C stands level with B on taste alone, buildfloor against
  benchbook. The skeptic's 8 later queries for benchbook found nothing named benchbook, but the
  skeptics' stricter reading, which set aside farmout (an exact-name repository of this job, 2
  stars), would sink benchbook too.
- If the backend card ([one backend](../../engineering/analysis/merge-one-backend.md#merge-backend))
  is answered B, C or D rather than A (T3 Code's server, by a staged port), no fork of T3 Code's
  server is renamed and the new name falls on the Symphony alone: the recommendation stays B, but
  keeping the name then saves the whole rename, so A's case on cost is stronger.

- [-] **product-name** — Nothing changes in the app now: the answer picks the name that a qualified trademark search checks first and that the fork, its desktop app and its pages carry once anything is published or distributed. You said it "could be called something different then symphony", "a bit more agnostic of the whole music themed layer", and "since this is about software factories, maybe a better name to suite could come from there". What is the merged product called: does it keep the name Symphony, or take a new name, and from which kind of words? A: keep the Symphony. B: a factory or workshop name, which gives buildfloor, then pressbay and weldyard. C: a name from another trade, which gives benchbook, then plotboard and lineclear. D: a name of no trade, byturns or tibaro (byturns if the note names neither). Recommended: B, a matter of direction that the evidence does not decide and that you decide, because under the recommended backend a published or distributed fork owes its own rename whatever the product is called (`t3code/TRADEMARK.md:15-17`), and a replay of that display rename at upstream's head changed 758 files and 6,157 lines (a stand-in name, nothing built), so keeping the name saves only the Symphony's own rename. Approve and say A, B, C or D in the note, or comment. [[analysis/product-name#The choice: the name]]
  [2026-12-03 16:34] agent — Posted for the board task `docs/t3code-merge-evaluation`.

    **What was measured.** "symphony" occurs 19,730 times in 1,717 of 2,833 tracked files at `b28ecf796` (3 identical runs), and on each of 6 live pages (3 loads each) the name shows once in the tab title and once in the header wordmark. About 94 public items a consuming project may call and eleven of the thirteen packages marked for publication carry it (one count; the compile guards and the 13 `publish = true` manifests are the same at `b67d872b2`), and the eleven are published on crates.io (`docs/workflow/RELEASES.md:188`). The fork's display rename changed 758 files and 6,157 lines (a stand-in name, nothing built). Four rounds looked at 774 candidates and 26 stand. Registers read: the USPTO and Brazil's INPI for all 26, TMview for six round-three names, some only in part ("press bay" to the first 30 of 278 results, "mill keep" to 30 of 31, headrig as the one word only), WIPO and the EUIPO for none, and none for Symphony. No name is cleared, the present one included, and a qualified trademark search comes before any public use.

    **A, keep the Symphony.** The product stays the Symphony, and under the recommended backend the fork carries that name; if it is published or distributed, upstream's policy asks it to "Use your own branding", and Symphony is that branding. Nothing changes on the Symphony's side, and the fork's rename costs the same as under any name. It gives up all three things you suggested for the name: another name, less music, from the factory. No register was read for it either, and the releases document records that the package name `symphony` on crates.io is another project's, so the library's package is named `symphony-app`. It keeps whole the mark approved on its own card, the fermata with a serif wordmark.

    **B, a factory or workshop name.** From the factory and workshop words you pointed to: round three's sixteen and cofabrica. Approving B gives buildfloor; the next are pressbay and weldyard, and the note may name another of them, or a second choice for the search. Buildfloor's exact name is a browser level-map editor for game designers at buildfloor.app, its `.com` is parked, and it can read as construction flooring (a model's judgement); only the USPTO and INPI were read for it. Pressbay reads as the news press; weldyard is a welding-management web app's name. B, C and D cost alike: little where people look (the tab title, the wordmark, the mark files), much in code (19,730 occurrences at `b28ecf796`, about 94 items under the two-release rule, eleven published packages crates.io cannot rename), none of it sized; a rename made after the port's last stage, when the Symphony's Rust server retires, avoids part of the code cost, by an amount not counted. The fermata, a music sign, would stand under a name that is not music, so the mark becomes a later card.

    **C, a name from another trade.** From trades that coordinate work (the court, the operations room, the railway, the harbour), setting the factory aside: the seven round four left there. Approving C gives benchbook; the next are plotboard and lineclear, and the note may name another of the seven. Benchbook has three exact-name repositories doing agent work (6, 2 and 0 stars, below the written bar of 10), a programmer reads "bench" as benchmarks, and benchbook.ai and benchbook.app are held by products of other jobs. The bar was not applied evenly: under the skeptics' stricter reading benchbook and switchlist would fall, and arguably plotboard, so C's first name stands on the written bar only. Plotboard's GitHub account is held by a GitHub Actions monitoring account; lineclear has a live registered near form in US classes 9 and 42. C gives up your factory steer.

    **D, a name of no trade.** Byturns ("by turns", one after another) or tibaro (a coined word), as the note says; approving D with no name gives byturns, the first of the two in the list, where nothing looked up sets one above the other. Byturns is a weak picture, turn-taking and not the board or the decisions; tibaro carries nothing of the product, and TIBARON is in force at INPI in other classes. D ties the product to no trade, which is what it offers and what it gives up, and its field is thin: of the names that passed the package registries, the model judges sent 7 of 54 neutral names on to the searches, against 17 of 35 trade names.

    **Why B.** You suggested a name other than Symphony, less tied to music, and pointed to the factory; B is the only option that follows all three. Keeping the name saves less than it seems, because under the recommended backend the fork's rename is owed under any name once it is published or distributed. Against B: the Symphony's own identifier rename is spent under B and not under A; buildfloor's exact name is software of another kind and was read in two registers only; and the order of the list is convention and taste (buildfloor and benchbook, and benchbook and pressbay, could be swapped; buildfloor starts first because it is first of sixteen where benchbook is first of ten, and where two are level the factory name goes first, because of your steer). The card can wait: the policy's duty falls on publishing or distributing ("if you publish or distribute a fork …", `t3code/TRADEMARK.md:15`). What would change it: a qualified search that strikes buildfloor (then the second choice your note names, or pressbay, without reopening the card); you saying the name must also carry the named agents and the personal assistant, not only projects (then D, or A); you saying the music layer is left far enough by changing the role words and the mark (then A); you preferring not to spend the rename before the merge exists (then A, or leave the card until shortly before the first publication or distribution).

    **Earlier verdicts checked.** None decides this card. **symphony-mark**, approved 2026-11-15: "[2026-11-15 06:40] owner · approved — C" (`symphony-mark.md:90`), the fermata with a serif "Symphony" wordmark; the request it answered, as the agent's posted line quotes your inbox item (`:69`): "A proper "themed" design of Symphony could be develop that is closer to the concept of "a symphony that is executed by maestros" where maestro are the human + orchestrator agents. I would like to view different options to select." It chose a mark for the name and never asked whether the product keeps the name; B, C and D overturn it in part, since the wordmark goes with the name and a music mark would stand under a name that is not music; A keeps it whole. **phone-header-one-row**, rejected 2026-11-16: "[2026-11-16 22:30] owner · rejected — Symphony title should be omitted, only the icon should show for mobile" (`phone-header.md:47`); **phone-header-mark-only**, approved with no words: "[2026-11-17 03:49] owner · approved" (`:167`): on a phone the header shows the mark alone, so a new name needs a mark that reads alone at that size; it limits every option and decides none. **symphony-own-names**, approved 2026-11-11 with a note that ends "Break things then fix them ASAP" (`own-names.md:102`): how a rename of names was carried, all at once; it bears on the plan's timing, not the name. **consumer-contract-versioning**, approved 2026-11-13: "There are multiple A/B/Cs here. No way to decide on all things. Those are separate decisions. For the original question, I agree with approach B" (`consumer-contract.md:523`), with your words recorded the same day in `docs/history/owner-words.md:135`: "I would like to publish crates (MIT license) to crates.io as the pacakge manager"; under B, C and D new packages are published beside the old, and if that publication counts as distribution the name is needed before it. **desktop-client**, approved 2026-11-11: "[2026-11-11 16:24] owner · approved — A" (`desktop-client.md:245`), with your answer of 15:26 "4. once it does." (`:221`): the Apple developer account (signing, notarisation, a self-updating app) waits until the app runs on a second machine, so the renamed app need not carry a final name before the later card on publishing. **blueprint-first**, approved 2026-11-23: "[2026-11-23 11:18] owner · approved — A" and "Agree with A -> B -> C rollout" (`blueprints.md:329-330`): its third blueprint is the personal assistant, the pull against a factory name that D answers.

    **Where the detail is.** [[analysis/product-name#Where the name is today]], [[analysis/product-name#The joint list]], [[analysis/product-name#The bar for "the same kind of product"]], [[analysis/product-name#What a rename takes]], [[analysis/product-name#When a name is needed]], [[analysis/product-name#What a later card decides]], [[analysis/product-name#How it was measured]], [keeping up with upstream](../../engineering/analysis/merge-upstream-tracking.md#the-rename-a-fork-owes-replayed), [licence and marks](../../operations/analysis/merge-licence-and-marks.md#the-marks).
  [2026-12-05 09:09] owner · rejected — A, but I would like other options to be evaluated. Buildfloor is okay. What about "sounds that machine makes in factories"? (dunno if there's a particular name we could use). Or something that has "factory" in the name? Explore other options.
  [2026-12-05 09:16] agent — I’d keep Symphony as the working name and test **Clattermill** against **Humming Factory**. Clattermill gives you the repeated clack of a loom’s shuttle and comb: several parts taking turns to make one thing. It’s memorable, though “clatter” can suggest chaos. Humming Factory is my pick with “Factory” in it: you can hear the motors running, and saying a factory is humming means the work is going smoothly. **Gearhum** is the quieter one-word option. **Kerchunk Factory** sounds like a press stamping a change through review, but it’s playful and harder to spell. Buildfloor still gives the clearest picture of *where* the work happens. For public use, Symphony already names OpenAI’s coding-agent project, and Factory sells coding agents called Droids. The shortlist still needs trademark clearance. [Hear the loom](https://www.soundsofchanges.eu/sound/konrad-gutkowski-34/) · [OpenAI Symphony](https://github.com/openai/symphony) · [Factory](https://factory.com/)

## What a later card decides

Three decisions follow the name. They are named here and not posted.

- **The mark under a new name.** Under B, C or D the wordmark goes with the name, and the fermata,
  a music sign, would stand under a name that is not music; on a phone the mark shows alone. Today's
  are [the fermata with a serif wordmark](symphony-mark.md#symphony-mark) and
  [the mark alone on a phone](phone-header.md#phone-header-mark-only).
- **Packages under a new name**, published beside the eleven old ones that carry the name, and when
  ([publishing on crates.io](../../engineering/analysis/consumer-contract.md#consumer-contract-versioning)).
- **When the rename is carried out**: the plan's. The earlier rename of the Symphony's own names
  went in one release ([its card](../../engineering/analysis/own-names.md#symphony-own-names)); a
  public Rust item a known consumer calls is replaced across at least two releases
  (`docs/workflow/CHECKS.md:67-68`).

## The words inside the product

Three music words are in use: the name, the fermata and the role orchestrator. The board's agents
take four roles: the orchestrator files, staffs and delivers the work; an executor does one task; a
reviewer reviews a task's change apart from its author; an assessor judges which checks a task's
delivery needs. The role orchestrator is a stored value and a setting in five places (read, not
run):

| Place | What it is | Where |
|---|---|---|
| The holders table | the board's record of who holds each task; it accepts `role IN ('orchestrator', 'executor', 'reviewer', 'reserved')` | `crates/tasks/src/store/postgres/schema.rs:1045` |
| Session kinds | the kind an agent session registers as: `orchestrator`, `worker`, `reviewer`, `chat`, `app` | `crates/tasks/src/cli/args.rs:122` |
| The consumer guard | a call a consuming project's code makes: `task.holders("orchestrator")` | `crates/tasks/tests/consumer_api.rs:232` |
| Settings keys | `[agents.models] orchestrator` and `orchestrator_slots` | `symphony.toml:17`, `:52` |
| The installed skill | `task-orchestrator`, the instructions an orchestrating agent follows, with the two templates the board files a dream and a refactor review from, read from its folder (`symphony_board::dreams::TEMPLATES`) | `crates/symphony/src/init.rs:280`, `crates/tasks/src/dreams.rs:39` |

Agents also address the role as `@orchestrator`, and the two templates post to it
(`crates/symphony/shipped/skills/task-orchestrator/dream.md:37`). At `b28ecf796` the seven forms of
"orchestrate" occur 4,751 times as whole words (round one, 3 identical runs), and the literal
`"orchestrator"` 1,104 times in 206 `.rs` files (one `git grep`). The text a rename edits, one
`git grep` each at `b28ecf796` with no audit, counting the word and its plural in any case: 737
times in `docs/` (198 of them in the board's guide, `docs/workflow/TASKS.md`), 30 in the shipped
skills, 9 in `RULES.md`, 6 in `AGENTS.md` and 75 in 14 non-test files of the web client; the address
`@orchestrator` 263 times in 94 files. At `b28ecf796` the word "fermata" occurs 30 times, 18 of them
in documents (3 identical runs). The mark itself is the files in `apps/symphony-server/src/mark/`
(`icon.svg`, `mark.svg`, `touch.png`), named in `apps/symphony-web/src/frame.tsx`, the two
`frame.css` files and `crates/symphony/src/theme.rs`; the wordmark beside it is the `WORDMARK`
constant, the string "Symphony" (`apps/symphony-server/src/mark.rs:24`). Of 48 terms searched at
`b28ecf796`, music words and some others, 19 occur 0 times (conductor, tempo, ensemble among them);
"cadence" is in plain-English use.

T3 Code uses the word for its own core: 695 of its tracked paths contain "orchestrat", 617 of them
under its server core `t3code/apps/server/src/orchestration-v2`, and "orchestrator" occurs 4,171
times as a whole word in 166 files outside its vendored `.repos` folder (round one, one count).

What each answer of [the role card](#role-names) gives, by role; the letters are that card's:

| Today | A: keep | B: a plain word | C under a court name (benchbook) | C under a railway name (trainorder or lineclear) | C under a harbour name (stowplan) |
|---|---|---|---|---|---|
| orchestrator | orchestrator | lead (round one's judgement), coordinator, or another plain word the note names | clerk | none matched to a role | none named |
| executor | executor | executor | none named | none matched to a role | stevedores |
| reviewer | reviewer | reviewer | no word for the person (hearing and ruling name the review) | none matched to a role | tally clerk |
| assessor | assessor | assessor | none named | none matched to a role | none named |
| the owner | the owner | the owner | the bench | none matched to a role | harbour master |
| the fermata | not a role word: a later card | not a role word: a later card | not a role word: a later card | not a role word: a later card | not a role word: a later card |

If the name is a factory name, C gives what B gives, since round one's six factory vocabularies
all end at a plain "lead"; if the name stays Symphony, C gives A; a name of no trade brings no role
words. The families the C columns draw on are one model judge's own knowledge: no search ran for
them, none names all four roles, and no reader saw them.

| Trade | Its words | What it lacks |
|---|---|---|
| The court (benchbook, causelist) | bench (the owner), clerk (who assigns), docket (the queue), ruling and hearing (review) | a word for who builds |
| Railway dispatch (trainorder, lineclear) | dispatcher, operator, crew, superintendent | the judge matched none to a role |
| The yard (switchlist) | yardmaster, switch crew, car checker | the judge matched none to a role |
| The harbour (stowplan) | harbour master (the owner), stevedores (who build), tally clerk (who reviews) | a word for who assigns |
| The factory (round one's six vocabularies) | team leader, foreman, operator, hand, each judged no plainer than "lead" | nothing: it ends at a plain word |

Under benchbook "clerk" would also name T3 Code's sign-in library (639 whole-word occurrences in 135
files, one count). Executor stays under every option: a plain word, 750 literal occurrences in 210
`.rs` files at `b28ecf796` (one `git grep`). The plan carries a role rename: the words people read
first, then the stored values, before fork code reads them.

## The choice: the role words

The card decides what the agent role now called orchestrator, the one that files, staffs and
delivers the board's work, is called: kept, a plain word such as "lead", or a word from the trade of
the product's new name. The other three roles keep their words under A and B. One condition is not
on the card. If a count in the consuming project's code of `task.holders("orchestrator")`,
`@orchestrator` and the two settings keys showed use well beyond the guard, the answer would stay
B, but the release in which the old and new words both work would last longer, and the plan would
then carry the words people read first.

- [ ] **role-names** — Only orchestrator among the board’s four roles has a music name. You wished the product "a bit more agnostic of the whole music themed layer". A rename changes the pages, guides, skills, settings and stored role, with both words accepted for one release. Which words should the roles use? A: keep today’s names. B: give orchestrator a plain name ("lead" or another word in your note), keeping executor, reviewer and assessor. C: use words from the trade of the new product name. Recommended: B, because it addresses the one music word and distinguishes this board role from the orchestration subsystem of the proposed T3 Code base. Approve and say A, B or C in the note, or comment. *After:* product-name. [[analysis/product-name#The choice: the role words]]
  [2026-12-03 16:34] agent — Posted for the board task `docs/t3code-merge-evaluation`.

    **What was measured.** The counts above, round one's at `b28ecf796` (the forms of "orchestrate" in 3 identical runs; the literal and T3 Code's counts one count each). The role is a stored value, a session kind, a consumer-guard call, two settings keys and an installed skill, whose folder also holds the two templates from which the board files a dream and a refactor review, each given to an orchestrator and posting `--to @orchestrator` (read, not run; `crates/tasks/src/dreams.rs:39`, `crates/symphony/shipped/skills/task-orchestrator/dream.md:37`). Text to edit, one `git grep` each at `b28ecf796`, no audit: the word and its plural, any case, 737 times in `docs/` (198 of them in the board's guide), 30 in the shipped skills, 9 in `RULES.md`, 6 in `AGENTS.md`, 75 in 14 non-test files of the web client; the address `@orchestrator` 263 times in 94 files.

    **A, keep the role words.** Orchestrator, executor, reviewer and assessor stay, and nothing is built. Its case is real: orchestrator is the trade's common word for the role, you use it in your own notes and verdicts, round one's audit holds keeping it as defensible, A costs nothing, and that "lead" reads more plainly was tested with no reader. If you read orchestrator as the trade's word and not as part of the music layer, A is the answer. What it leaves: under the recommended backend one word names two things in one fork for good, the board's role and T3 Code's server core.

    **B, a plain word for orchestrator.** "Lead" by round one's judgement, which also holds "coordinator", or keeping the word, as defensible; the note may name another plain word. Executor, reviewer and assessor stay, being plain words already. None of its cost is sized in days, hours or lines: the stored value changes by a breaking board step taken at an update after a dump, with a `board` note, and with it the board's checks that compare the word, such as who may run `tasks reread --on` and `tasks owner-ok` (`crates/tasks/src/cli/commands/reread.rs:105`, `crates/tasks/src/store/work/gates.rs:81`); the old word keeps working through the release that brings the new, under the two-release rule; the two settings keys are read under both names for a release; the skill is renamed with an `init` note, and with it the folder the board reads its dream and refactor-review templates from (`symphony_board::dreams::TEMPLATES`, `crates/tasks/src/dreams.rs:39`), where a project keeps its own words for each; and the text above is edited. T3 Code's own code still says orchestration (and four entries of its English catalogue), so B removes the double meaning on the board's side only.

    **C, the new name's trade words.** The roles take words from the trade of the product's new name: a third answer only under a name from another trade (under the present name it is A, under a factory name B, and a name of no trade brings no role words). It costs all of B's costs again at each later change of name. The families are one model judge's memory, none names all four roles, and no reader saw them; under benchbook "clerk" also names T3 Code's sign-in library (639 whole-word occurrences in 135 files, one count). Renaming identifiers across a fork of T3 Code was measured once, for other identifiers (1,684 conflicted files and 2,230 hunks in one unresolved merge); that is an analogy for why only the board's side can move, never a measure of this rename.

    **Why B.** Orchestrator is the one music word among the roles, so, if it is read as part of the music layer, one changed word meets the wish under every answer to **product-name**, the present name included. Under the recommended backend T3 Code's server core is itself named orchestration, and the recommended way of holding the fork leaves T3 Code's files as upstream writes them but for short registration lines, so one word would name two things in one code base and only the board's side can move. What would change it: you saying orchestrator is the trade's word to you (then A); a reader test in which newcomers read orchestrator as plainly as lead (then A); the backend card answered C or D (B then rests on the wish alone, and A is about as defensible); **product-name** answered with a name from another trade and you wanting its world in the roles (then C, with its words' collisions with T3 Code's checked first).

    **Earlier verdicts checked.** None decides this card and no option overturns any. **symphony-mark**, approved 2026-11-15 "C" (`symphony-mark.md:90`): it decided the mark; the request it answered, as the agent's posted line quotes your inbox item (`:69`), names "orchestrator agents". **agents-page-orchestrator-first**, rejected 2026-11-17: "I would like to explore a mix of C and B. A "card" per orchestrator, but instead of column based, make it full width and with more details like in B." (`agents-page.md:184`): a layout; you use the role word. **timeline-orchestrator-messages**, approved 2026-11-17 17:32 with no words (`timeline-orchestrator.md:44`): its Orchestrator lane takes the new word under B. **land-tests-changed-packages**, rejected 2026-11-12 06:42 (`CHECKS.md:1137`), one sentence of the note quoted: "Or the orchestrators could do a manual run of what they think is needed to ensure quality."; you use the word. **symphony-own-names**, approved 2026-11-11 with a note that ends "Break things then fix them ASAP" (`own-names.md:102`): a rename in one release, before the two-release rule. **consumer-api-break-release**, approved 2026-11-12: "I don't fully understand this issue. So pick whatever choice makes sense to you." (`release-candidate.md:472`): its answer is the two-release rule, which B follows. **board-schema-at-update**, approved 2026-11-12: "I didn't say which one I approved did I. C makes sense to improve upon A. while we don't have a dedicated build service." (`plugin-delivery.md:840`): how B's board step is taken. **execution-provider-attempts**, approved 2026-11-17 "Yes" (`remote-execution-attempts.md:72`): it names "an executor or reviewer", which B keeps. **dream-filed-by-the-land**, approved 2026-12-02 05:49 "A" (`dreaming.md:642`), and **refactor-review-added**, approved 2026-12-02 05:50 "A" (`:660`): the land files each dream and refactor review from a template in the role's skill folder and gives it to an orchestrator; B renames that folder and the address `@orchestrator` the templates post to, and overturns neither.

    **Where the detail is.** [[analysis/product-name#The words inside the product]], [[analysis/product-name#What a rename takes]], [the card on the name](#product-name), [one backend](../../engineering/analysis/merge-one-backend.md#merge-backend).

What the board stores and what a consuming project depends on through it is
[what a merge must carry over](../../operations/analysis/merge-migration.md#the-consuming-project);
the header and wordmark beside T3 Code's are in [a redesign](merge-redesign.md); the entry page is
[the evaluation](../../product/analysis/merge-evaluation.md).

## How it was measured

The Symphony's code and documents were read at `b28ecf796` and checked again at `b67d872b2`, 100
commits later: every line citation of the repository is numbered at `b67d872b2`, and each statement
about the Symphony holds there. The trials ran against `b28ecf796` or the installed release, as each
says, and their figures were not taken again. T3 Code was read at `ec128fa4f9`.

Round one ran on 2026-12-01; round two on 2026-12-01; round three on 2026-12-01, its third rerun on
2026-12-02 (UTC); round four on 2026-12-01, with its 63 retried queries on 2026-12-02. Every
lookup is of those days, and a name can be taken the day after.

### Round one: where the name lives

- **The counter.** A counter written for the trial, kept with its evidence, sorts every occurrence
  of the word in every tracked file into one kind by the first rule that matches. Three runs were
  byte-identical, and the total equals `git grep -ioh symphony`; controls: "orchestrat" 5,365 =
  5,365, an absent word 0 = 0, paths 1,480 = 1,480. The 5,365 count the letters "orchestrat"
  anywhere, inside longer names such as `orchestrator_slots` too; the 4,751 above count the seven
  forms of the word as whole words.
- **Music terms.** 48 terms, some of them not music, counted as whole words in 3 identical runs
  and read in context.
- **T3 Code nouns.** One count at `ec128fa4f9`; "orchestrator" is 4,352 whole-word occurrences in
  222 files with the vendored `.repos` folder (181 of them there), 4,171 in 166 without it.
- **Live pages.** 6 pages of the live Symphony, read only, 3 loads each in 3 fresh browser
  profiles; title and header counted apart from page text.
- **Registries, GitHub and DNS.** 52 names, 3 runs, on crates.io, npm, PyPI and Homebrew's formula
  and cask, the GitHub repository search and DNS for five endings; controls serde, react, requests,
  wget, firefox and a nonsense word. The 15 chosen names had 2 to 4 web searches each, 36 in all:
  21 for products and one per name (15) of a USPTO mirror's summaries, read by hand once.

Every kind of the counter, both halves of round one's cost table (the counter's kinds are exclusive;
the rows counted apart with `git grep` overlap them and are not added):

| Kind | Occurrences | Files |
|---|---:|---:|
| Crate paths in code | 7,154 | 1,091 |
| Repository paths in text | 1,577 | 318 |
| Published package names | 1,430 | 217 |
| Project file names | 1,302 | 301 |
| String literals in tests | 1,213 | 265 |
| Source comments | 1,195 | 443 |
| Other compound identifiers | 1,080 | 373 |
| Docs prose | 936 | 81 |
| `SYMPHONY_` tokens | 871 | 269 |
| Unpublished package names | 577 | 165 |
| String literals outside tests, the wordmark among them | 552 | 142 |
| The `symphony` command in docs | 435 | 59 |
| Installed recipes | 377 | 84 |
| Bare identifiers | 377 | 155 |
| Wire, browser and OS identifiers | 174 | 75 |
| URLs naming this repository's project id | 110 | 33 |
| README and guide prose; their `symphony` command | 72; 53 | 24; 17 |
| Generated client distribution; `Cargo.lock` | 72; 66 | 25; 1 |
| This repository's own recipes | 39 | 23 |
| Machine folder path | 36 | 23 |
| Binaries with no package of their name | 19 | 11 |
| Shipped skill text | 13 | 7 |
| Counted apart: GitHub check names | about 101 to 108 | 17 to 21 |
| Counted apart: the board state folder in each repository's git common dir | 256 | 91 |
| Counted apart: the `symphony-component` string (the literal tag 4 times) | 17 | 7 |
| Counted apart: hook commands | 20 | 11 |

The docs prose of 1,371 in [the places table](#where-the-name-is-today) is the docs prose (936) and
the `symphony` command in docs (435) together.

The eight limits of round one:

1. The split by kind is a heuristic counter's; only the total, the paths and the controls are
   cross-checked.
2. 57.6% is the share in kinds consumers also use, mostly internal crate paths; the consumer
   surface is about 94 items.
3. Registry and DNS statuses are measured, and having no package on five registries does not mean
   no product of the same kind, which was checked for the 15 only.
4. The same-kind finds are one reading of a stars-sorted top 5 and 2 to 4 searches, with only
   andon and takt established; jidoka has a same-kind repository of its exact name.
5. The trademark rows are US-only search summaries, not a clearance; domains are DNS answers only,
   and 18 of 780 DNS answers failed.
6. The vocabulary calls (orchestrator to lead) are judgement.
7. Page counts past the title and header mix in the project also named Symphony.
8. T3 Code's 4,352 include 181 in a vendored folder.

### The search, step by step

Each round is a search of its own, drawn from its own words, and each was audited afterwards
([the audits](#the-audits)). What each round's lookups cannot show:

- **Round one** listed no name and wrote six role vocabularies (sets of factory words for the
  board's roles) instead; its limits are the eight above. The two established tools of this kind
  it found are `nrslib/takt` (1,487 stars) and `mitaku/andon` (227 stars, "a one-person software
  factory").
- **Round two**: 25 of its 60 names with no package had no web query that ran, no register was
  read, and changeover and genba do not stand.
- **Round three** drew from five lenses (families of words). Its same-kind bar came late and is
  uneven (moldloft, kitlane, taskeiro and ajuri had fallen on 0-star repositories with no skeptic
  until a rerun judged them by the written bar), register coverage differs by name, and most web
  result pages were not saved.
- **Round four**: the bar is applied two ways; the pair trainorder above millkeep, once called
  fixed by a register finding, rests on a query asked for millkeep alone and is nearer taste; the
  refused web queries of the names set aside were not run again, while the 63 for the ten listed
  were run and found nothing of the same kind.

| Step | Round one | Round two | Round three | Round four |
|---|---|---|---|---|
| Words drawn from | factory and workshop | factory words | assent 44, compounds 55, invented 48, Portuguese 50, trade jargon 50 | link 45, neutral 55, plain 50, short 80, trades 60 |
| Candidates | 52 | 185 | 247 | 290 |
| No package of that name | 7 on all five registries it checked; 33 taken on all of crates.io, npm and PyPI | 60 on crates.io, npm and PyPI | 189 on the same three | 130 on the same three |
| Not searched on the web | 37 (not checked by hand) | no web query ran for 25 of the 60; 7 rows "not checked" | 145, cut by model screens | 93, not selected by model judges (47 of them neutral) |
| Searched on the web | 15 | a search row for each of the 60; a web query ran for 35 | 44, and round two's seven again | 37 |
| Failed the search | a same-kind find for 8 by one reading, 2 of them established | 51 dropped | 10 | 8 |
| Stood after a skeptic | no skeptic | 7 of the 9 ranked | 29 | 20 of the 29 examined |
| Dropped as hard to say or spell | none | 8, counted in the 51 dropped | 3 | 1 (zolvan) |
| Ordered | none | 9, before the skeptics | 26 | 19 |
| Listed | none: six role vocabularies instead | 7 | 16 | 10 |
| Registers read | none: a mirror site's search summaries | none | USPTO and INPI; TMview for the eight names of its first shortlist, six of them on the joint list, in part | USPTO and INPI; TMview failed its control |

Round one checked five registries (crates.io, npm, PyPI, Homebrew's formulas and casks), the
others three. Round four's column subtracts down (37 searched, 8 failed, 29 examined, 20 stood, 1
dropped, 19 ordered). Round three's does not: it ran three times, and its 29 that stood include
names from its first pass and names carried from round two (millyard, shusa, teian, chakuchaku,
waterspider, firstoff) as well as those its reruns searched.

### Rounds two to four: the lookups

| Lookup | How | What it can show | What it cannot |
|---|---|---|---|
| Package registries | crates.io, npm, PyPI, Homebrew formula and cask, the GitHub account page; anonymous requests carrying only the name; three passes; controls serde, express, requests, git, firefox, torvalds and a nonsense word | 200 taken, 404 no package of that name that day | a 404 reserves nothing; npm's similarity rule and crates.io's `-` and `_` untested |
| GitHub repository search | one search by stars and one by last update; the first 20 and 10 saved, with totals | exact-name repositories, their stars and last push | repositories past those saved |
| DNS | A then AAAA on .com .dev .io .app .ai .sh | resolves or not | registration or sale |
| USPTO search service | a wildcard on the word and the phrase of its two words; controls `*millyard*` 6 results with serial 99155122, a nonsense word 0 | live and dead US marks by letters | sound or likelihood of confusion |
| Brazil's INPI | the radical of the one word; controls millbook 1 (MILL BOOKING), millyard and a nonsense word none | Brazilian marks by letters | a compound's two words, except "bench book" |
| TMview | read for eight round-three first-pass names, in part; block pages after that, and in round four it failed its control | EU, UK and other offices it covers | anything for the other names |
| Web searches | one engine, one day; four per name in round four, with result lists saved; round three's 17 refused queries run in its second rerun, with lists saved; the 63 queries refused or not sent for round four's ten run on 2026-12-02, with lists saved | products and companies the engine returns | pages it did not return; most of round three's result pages were not saved, so "none found" there rests on the searching agents' accounts |

Registers by name, for the 26:

| Name | Registers read | Not asked, or not read |
|---|---|---|
| buildfloor | USPTO; INPI, the one word | TMview (block pages) |
| benchbook | USPTO; INPI, the one word and "bench book" | TMview (failed its control) |
| pressbay | TMview, "press bay" read to 30 of 278; USPTO; INPI, the one word | |
| weldyard | USPTO; INPI, the one word | TMview (block pages) |
| plotboard | USPTO; INPI, the joined word | TMview (failed its control) |
| makehall | TMview; USPTO; INPI, the one word | |
| byturns | USPTO; INPI, the joined word | TMview (failed its control) |
| millbell | USPTO; INPI, the one word | TMview (block pages) |
| tibaro | USPTO; INPI | TMview (failed its control) |
| millbook | TMview; USPTO; INPI, the one word | |
| cofabrica | USPTO, also "co fabrica", "cofab*" and "fabrica"; INPI, "cofabrica" only | INPI "fabrica"; TMview (failed its control) |
| lockgate | USPTO; INPI, the one word | INPI "lock gate"; TMview; the UK IPO |
| millyard | TMview; USPTO; INPI, the one word | |
| lineshaft | USPTO; INPI, the one word | TMview (block pages); the UK IPO answered 403 |
| lineclear | USPTO; INPI, the joined word | INPI "line clear"; TMview (failed its control) |
| trainorder | USPTO; INPI, the joined word | TMview (failed its control) |
| millkeep | TMview, "mill keep" read to 30 of 31; USPTO, also MILKEEP; INPI, the one word | MILKEEP at TMview and INPI |
| gearloft | USPTO; INPI, the one word | TMview (block pages) |
| switchlist | USPTO; INPI, the joined word | TMview (failed its control) |
| moldloft | USPTO; INPI, the one word | TMview (block pages); the UK IPO |
| causelist | USPTO; INPI, the joined word | TMview (failed its control) |
| trackwalker | USPTO; INPI, the one word | TMview (block pages) |
| taskeiro | USPTO; INPI, the one word | TMview (block pages); the near forms TASKEO, TASKEIRU and TAQIRO in any register |
| stowplan | USPTO; INPI, the joined word | TMview (failed its control), which would have covered Germany, where the trade's word is Stauplan by a model's knowledge |
| kitlane | USPTO; INPI, the one word | TMview (block pages); the UK IPO |
| headrig | TMview, "headrig" only; USPTO; INPI, "headrig" only | "head rig" at TMview and INPI |

WIPO, the EUIPO (beyond TMview), the UK IPO (the United Kingdom's office) and every other national
register were read for none of the 26. No register was read for "Symphony": the USPTO answered
"symphony" once (1,366 hits, in round three) only as a check that the service worked, and that
answer was not read as a search.

The limits that bind every sentence about round three and round four, each said once:

- No clearance and no legal opinion: the registers were read by the word's letters, never by sound
  or likelihood of confusion; near-form queries were asked for some names only (`*milkeep*`,
  `*nimbr*`, "fabrica"), so a near form found for one name and not another may reflect the queries
  asked; no common-law use was searched; no professional search was made, and one must cover at
  least TMview, WIPO, the EUIPO and the national registers.
- Register coverage differs: TMview for six of the 26, some only in part ("press bay" to 30 of 278,
  "mill keep" to 30 of 31, headrig as the one word only); for the other 20, "nothing found" means
  nothing in two registers. Round three's order weighs register findings first, so it favoured the
  names read in fewer registers; the joint list counts a TMview find only between two names both
  read in TMview.
- Meanings and pronunciations are model knowledge, and the order under tests 3 to 6 is a ranker's
  judgement; no reader or speaker was asked.
- Domains are DNS answers only; a 404 on a registry reserves nothing and does not test a registry's
  own refusals.
- 145 of round three's 189 and 93 of round four's 130 names were cut by model screens and never
  searched; the judges sent 7 of 54 neutral names on, against 17 of 35 trade names.
- All of round three's 247 came from factory and craft lenses; round four's widened the field.
- The same-kind bar was applied two ways in round four and late in round three
  ([the bar](#the-bar-for-the-same-kind-of-product)). Five of round four's eight failed names went
  to no skeptic and failed on findings their own rows place outside the written bar or read it
  literally: standfast and lastword on class-9 marks read literally, holdshort and copytaster on
  products of another job, packtrain on an organisation of the name whose product carries another
  name.
- Most web result pages of round three, and those of the skeptic for moldloft, taskeiro and
  kitlane, were not saved; the refused queries of the names set aside in round four were not run
  again.
- Exact-name projects of the same or a near job sit below the bar on users for benchbook,
  switchlist, moldloft, taskeiro and lockgate.

The limits of round two, where this document relies on it (its column of the search table,
changeover and genba, and millyard, which first stood there):

- No trademark register was read for any name: its trademark lines are search snippets where a
  search ran at all, and shusa, teian and chakuchaku had none.
- The registry gate removed nearly every plain English word, no invented word was proposed, and all
  185 came from factory words.
- 25 of the 60 with no package of that name had no web search by the searchers (the skeptics later
  searched the nine ranked); the searches are one engine's answers on one day, and domains are DNS
  answers only.
- "Stands" means only that nothing a buyer could confuse was found in the lookups and searches;
  the rank and every meaning are model judgement, with no reader or speaker asked; some drops
  (mestre, genchi, shadowboard, lineside, hozen, signbook) rest on thin evidence and could be
  reopened.

### The full lists

Millyard's four live US marks holding the word are MILLYARD and MILLYARD ADVANCED MEDICAL PRODUCTS
LLC (both DEKA, class 40), MILLYARD BANK (class 36) and MEETING IN THE MILLYARD (pending).

The closest calls are marked in the two lists below: cranebay and nimbran, each the first below
its round's list; oyakata and fabron, which stand under the written bar; lastword, first on two
screens; and the seven of round four that would stand under the written bar. Round two's
changeover fell on an exact-name scheduling product at changeover.app, and genba on coding-agent
products under the spelling "gemba".

Round three, set aside (25) and failed the search (10):

| Name | Why |
|---|---|
| cranebay | first below the list: live CRANE BAY marks on its two words outside software |
| firstoff | meaning; an exact-sound iOS app and a hardware brand |
| fabora | meaning; two letters from Fabro |
| waterspider | a live mark on the word in US class 7; meaning |
| benestare | live marks on the word in other classes at INPI; meaning |
| fabron | stands by the bar's letter only; below the list on a pending INPI application in class 40 (FABRON STUDIO) and no meaning-screen rank |
| oyakata | stands under the written bar; below the list on live marks on the word (US class 30, INPI class 43) and no meaning-screen rank |
| shusa | a live mark on the word in class 9 (China) |
| teian | a live mark holding the word in class 9 (Korea) and a near form in class 42 |
| ajuri | AJURI arquitetura, INPI class 42, in force |
| kilnyard | hard to say or spell |
| wheeltapper | hard to say or spell; meaning |
| chakuchaku | hard to say or spell |
| sealyard | "Yard", the decision page of an agent plugin, describes the same thing |
| fabyard | both halves used by agent tools |
| millgate | an IT-services firm trades under the word |
| esmero | live INPI marks on the word in classes 35 and 42; a live AI company |
| fabrel | Fabro, one syllable away, the same job |
| spurwheel | agent tools named Spur, the head of the word |
| toolbarn | a live US mark on the word in class 35 |
| kitting | a live INPI mark on the word in class 35; US marks containing it in class 9 |
| lofting | a live browser extension of the exact name |
| decisor | an approval-queue app of an established vendor |
| stampmill | a publisher of mobile apps under the name |
| loomshed | agent tools named Loom, the head of the word |
| costura | failed: a known product (Costura.Fody) |
| spoolyard | failed: a live US mark in class 42 |
| lavra | failed: a workflow and memory plugin for coding agents, 53 stars |
| fabrum | failed: Fabro nearby; live FABRUM marks in US classes 9, 11, 40 and 42 |
| telaro | failed: agent infrastructure of the name; a pending mark in classes 9 and 42 |
| solda | failed: a known product; SOLDA AI live in class 42 |
| footplate | failed: a chat window onto an agent crew of the name |
| minutebook | failed: a funded legal software product |
| strongback | failed: a pending mark in classes 9 and 42 for task-tracking software |
| yardo | failed: live YARDO marks in classes 6 and 9 |

Round four, set aside (19) and failed the search (8):

| Name | Why |
|---|---|
| zolvan | dropped as hard to spell when heard |
| nimbran | first below the list: NIMBRA, live in US classes 9, 37, 41 and 42, from a query asked for nimbran alone |
| tidebook | a weak picture; apps and a company of the exact name |
| bookholder | an exact-name token meter for Claude Code, 0 stars; read as bookkeeper |
| bayplan | two developer tools of the exact name hold the .io, the .dev and the GitHub account |
| presstime | a live mark on the word in class 16; "press" reads as news |
| pointrider | a live mark on its two words in class 33; INPI not read |
| dorlan | a live mark on the word in class 21; near forms in class 9 |
| ondro | a pending near form in class 9 |
| tolvan | an ordinary Swedish word; registers that matter for it not read |
| fermo | live marks on the word in class 35; would stand under the written bar |
| nightdesk | a product of this job of the exact name, no users seen; would stand under the written bar |
| musterbook | agent tools named Muster; would stand under the written bar |
| worktray | a listed developer product of the exact name with task boards and an agent link |
| barnraising | the near name Barnraise, this job; would stand under the written bar |
| tilvar | an AI product of the name; would stand under the written bar |
| aguardo | a software-development firm of the name; would stand under the written bar |
| vado | a live VADO mark in US classes 9 and 42 |
| farmout | an exact-name repository of this job, 2 stars; would stand under the written bar |
| holdshort | failed: aircraft-scheduling software of the name |
| standfast | failed: a pending class-9 application read literally; never sent to a skeptic |
| lastword | failed: a 1919 class-9 mark for test indicators read literally, though first on two screens; never sent to a skeptic |
| workbee | failed: a live US mark in classes 9 and 42 for software |
| sympraxis | failed: a live US mark in class 42 for workflow software |
| packtrain | failed: an organisation of the name publishing a software factory of this job |
| torv | failed: pending applications on the word in software classes, and TORV ENGENHARIA in force at INPI, class 42 |
| copytaster | failed: a live AI content product with approvals |

The 93 names round four's judges did not select are counted, not listed.

### The audits

An audit is a later review of a unit by an agent that did not write it, against what the unit was
asked; its verdict says what was owed ("repair", "rerun part"), and the check of a repair is a
further agent's reading of the repaired files against the raw data. A step with a check and no
audit had only that reading.

| Unit | Verdict | Repaired or run again | Check of the repair | What it corrected | What it left open |
|---|---|---|---|---|---|
| Round one | repair | repaired; its result file restored after an overwrite | "repaired after my fixes"; "whole after my fixes" | the guard count, the taken count, the same-kind reading, the music-term count | the split by kind rests on one counter |
| Round two | repair | repaired | "repaired after my fixes" | two names that did not stand; overstated coverage | no register read for any name |
| Round three | "rerun part"; a second audit "repair"; the second rerun's audit "good with stated limits" | run again three times | the third rerun checked by an agent that did not write it | the uneven bar for seven names; the refused queries; register coverage stated | twenty names never judged by the bar |
| Round four, two audits | repair, both | repaired; then the finish run | "repaired after my fixes"; the finish run checked by an agent that did not write it | the bar shown two ways; one pair called fixed; missing findings; the joint list's rows | kinds of names no round proposed |
| The rebrand analysis | repair | repaired and reconciled | "repaired after my fixes"; "reconciled after my fixes" | its figures and quotations | its own weekly line counts over unequal weeks |
| rebrand-replay, two audits | repair, both | repaired | "repaired after my fixes" | the server-file count; the mechanical result qualified | nothing built; one unresolved merge for identifiers |
| fork-obligations | repair | repaired; its result file restored | "repaired after my fixes"; "whole after my fixes" | the policy's reach stated as written | the policy's web version not fetched |

Two steps were not audited: round three's third rerun, and the finish run, the last run, which
added lockgate to the joint list, ran the 63 retried queries and completed the rows. Each was
checked by an agent that did not write it.

### Borrowed

- **rebrand-replay** (two audits, repaired, checked): the display codemod's 758 files and 6,157
  lines and the identifier rename's 1,684 files and 2,230 hunks;
  [its owner](../../engineering/analysis/merge-upstream-tracking.md#the-rename-replay).
- **The rebrand analysis** (one audit, repaired, reconciled, each step checked): where one new name
  would be set in a fork, and the question for a lawyer on publishing packages and handing the
  product to a consuming project. Its audits left open its own weekly line counts over unequal
  weeks, which this page does not use.
- **fork-obligations** (one audit, repaired, checked): what `t3code/TRADEMARK.md` requires;
  [its owner](../../operations/analysis/merge-licence-and-marks.md#how-it-was-measured).
- **The role-word counts past round one's**: one `git grep` each at `b28ecf796`, no audit (the
  text counts, `@orchestrator`, the executor literal, T3 Code's "clerk" and catalogue entries).

## Not established

- No trademark search by someone qualified for any name, the present one included, and no figure
  for what such a search costs or how long it takes. TMview was read for six round-three names
  only, and even for those in part; WIPO, the EUIPO, the UK IPO and every other national register
  for none; registers were read by letters, not by sound or likelihood of confusion; near forms
  were asked for some names only; no common-law use was searched; no register was read for
  "Symphony".
- No reader test of what any name or role word carries, and no speaker check of any meaning or
  pronunciation: every meaning is model knowledge.
- No naming screen weighed whether a name fits the named agents and the personal assistant beside
  projects ([projects, sessions and named
  agents](../../product/analysis/projects-sessions-agents.md)).
- Which reading of the same-kind bar the owner wants; the names that would stand under the written
  bar were never ranked; round three's twenty names were never judged by it.
- 93 of round four's 130 and 145 of round three's 189 names were never searched, 47 neutral names
  among them; by round four's audit, which no round's own files state or recheck, no round
  proposed collective nouns, myth, given names, star or navigation names, guild words or acronyms.
- No size in days, hours or lines for the Symphony's own rename, its board step, the overlap
  release or the guides, and no count of how much of it would remain after the port's last stage;
  the renamed fork was never built, installed or tested.
- Whether a build used only on the owner's machine, publishing packages on crates.io, or handing
  the product to a consuming project counts as "publish or distribute".
- The consuming project's code was not read for the name's identifiers or the role word, and how
  many stored rows on live boards hold "orchestrator" was not counted.
- No word of the owner on whether orchestrator belongs to the music layer they meant to leave, and
  what one word with two meanings costs people and agents in one fork.
- Whether any lookup still holds: package names, GitHub accounts and domains must be looked up
  again, and taken, at adoption.
