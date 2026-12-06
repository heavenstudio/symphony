# A redesign in T3 Code's language

If [a merged product](../../product/analysis/merge-evaluation.md) used T3 Code's client, 3 of the
Symphony's 14 surfaces (a page, or a lasting part of the frame) could take a T3 Code surface whole,
with parts added. These are the frame, the phone layout and settings; 8 could build on one doing
part of their job. Home, the board and runs have no T3 Code surface that does their job, and would
be drawn new from T3 Code's controls.

T3 Code is an open-source app that runs coding agents such as Claude Code and Codex
(`t3code/README.md:9,28`). Its design language is a compact chat shell: a sidebar of conversations,
one conversation in the middle, a details card and a tabbed panel at the right. It is built from a
kit of 49 shared controls, with 61 colour roles a theme can set. The Symphony is a reading
app: a header naming nine pages in words over wide cards, 16-pixel text, ten colours for the states
of decisions and agents, and six controls of its own. These traits are read in code, not run. Every
surface keeps parts T3 Code has nothing for, among them the decisions put to the owner, the board's
columns and what each task waits on, and the outline and comments of documents.

The Symphony was read at commit `b28ecf796` and checked again at `b67d872b2`, and T3 Code at
`ec128fa4f9`. It rests on their code, [the feature map](../../product/analysis/merge-feature-map.md)'s
links between their features and [18 pictures](#how-it-was-measured) on a loaded machine; the work
a redesign takes is not estimated. It proposes no design and decides nothing itself; what it shows
bears on [which client a merged product is built
from](../../engineering/analysis/merge-client.md#the-choice).

## Words used here

- **Nearest T3 Code surface**: the T3 Code screen, or part of one, that does all or part of the same
  job as a Symphony surface.
- **The feature map's links.** [The feature map](../../product/analysis/merge-feature-map.md) records
  the features of each system and links a feature of one to a feature of another, each link checked
  in both codes. A link says the two are **the same** job, that they are **partly the same** (one
  covers part of the other's job), that they do one job **both, differently**, in ways one product
  could not keep side by side, or that they **fit together**; this page reads only the first three.
- **Adopt, extend, new**: this page's reading of those links. **Adopt**: T3 Code's surface could
  take the Symphony surface's place whole, with the Symphony's own parts added to it. **Extend**: a
  T3 Code surface does part of the job; a redesign builds on it and draws the rest. **New**: no T3
  Code surface does the job; such links as exist are partly the same, to surfaces made for another
  job, so the surface is drawn new from T3 Code's controls.
- **Component kit**: the set of shared controls a client draws its pages with. **Base UI**: a library
  of unstyled React controls. **lucide**: an open icon set. **Tailwind**: a CSS library of utility
  classes on a fixed scale. **oklch**: a colour notation. **shadcn**: a widely copied set of
  components and of token names for surfaces. **Crumbs**: the trail that says where a page sits.

The Symphony's words:

- **Decision card** (a card): a question put to the owner inside a document, with options lettered
  A, B, C. The owner approves, rejects, asks a question, puts it off (**Later**) or dismisses it, and
  names the chosen option in a note. A card's **mark** is its state: pending, approved, rejected,
  question, resolved (approved with nothing left to answer), auto-approved (approved on the owner's
  earlier words) or dismissed: by the owner; as superseded, where a newer card names it in its
  `*Replaces:*` line while it still waits on the owner; or by an agent where the owner's answer on a
  card it waits on empties it, as its own line said beforehand
  ([REVIEW](../../workflow/REVIEW.md#start-with-the-decision-register),
  `docs/workflow/REVIEW.md:209`, `:547`).
- **The queue**: the page of cards waiting on the owner, ranked
  ([the queue](../../product/QUEUE.md)).
- **The board**: every task of the project in columns, one per **stage** (concept, design, ready, in
  progress, build, test, review, done); a strip of **wait chips** counts the open tasks by the one
  thing each waits on ([the board](../../product/BOARD.md)).
- **A task's page**: its head, its **brief** (the description an agent works from), its **gates**
  (each stamp, a recorded pass such as `tests`, or check it needs before it lands, that is, merges
  into main; each missing, held, unknown, waived or met, [TASKS](../../workflow/TASKS.md#gates)),
  its thread of messages, its timeline and its **attempts** (each run of one of its roles on an
  execution provider, the place that runs it, a local terminal first, [execution
  attempts](../../engineering/EXECUTION_ATTEMPTS.md)). A **review round** is one pass by its
  reviewer.
- **The frame** ([the frame](../../product/FRAME.md)): the header holds the Symphony's logo,
  **Projects**, the pages, the crumbs, **Appearance** (colour scheme and theme) and
  **Activity** (a side panel of agents' latest replies and new cards). The foot holds the bar of
  waiting cards, **← prev** and **next →** (the keys `[` and `]` do the same), **↑ top**, and
  **+**, which opens the **+ sheet**: a panel with a **Chat** tab and an **Add task** tab. A reader
  who may file a task and not chat sees **Add task** alone, and one who may do neither sees no
  **+** (`apps/symphony-web/src/frame.tsx:421-427`, `apps/symphony-web/src/quick.tsx:1-3`).
- **Agents and runs**: the agents page lists the agents at work; **Go to session** opens an agent's
  own terminal session ([TASKS](../../workflow/TASKS.md#going-to-a-session)). The runs page lists the
  builds and tests the machine recorded ([runs](https://github.com/heavenstudio/symphony/blob/73535e925b424faf5dcd71f55fac93e4515bb689/docs/product/RUNS.md)).

T3 Code's words:

- **Thread**: one conversation with an agent. **Composer**: the text box at its foot. **Details
  card**: a floating card at the right with the thread's workspace, branch, changes and machine
  load. **Right panel**: a panel of tabs (diff, files, terminal and others). **Side chat**: a second
  conversation beside a thread. **Settle** and **Snooze**: mark a thread done or put it off, which
  moves it to the sidebar's Settled or Snoozed section. **Forge**: the code host, such as GitHub.
  **Provider**: a coding agent T3 Code drives, such as Claude Code or Codex, set up under Settings →
  Providers (`t3code/docs/user/providers-claude.md:3,14`). **Command palette**: a box opened from
  the keyboard (Cmd+K) that finds threads and runs commands by name
  (`t3code/packages/shared/src/keybindings.ts:90`).
- **Permission modes**: four, set per thread from the composer: **Supervised** asks before commands
  and file changes; **Auto-accept edits** approves file edits and may still ask before commands and
  other actions; **Auto** lets a provider's own review approve routine actions and ask about risky
  ones, where the provider supports it; **Full access** runs commands and edits without prompts, and
  is the default for new threads (`t3code/docs/user/permission-modes.md:3-12,28`; in code
  `approval-required`, `auto-accept-edits`, `auto` and `full-access`,
  `t3code/packages/contracts/src/providerPolicy.ts:25-32`). A **replay agent** is a development
  agent that plays recorded conversations.

## What a redesign would touch

At `b28ecf796` the Symphony's client is 55,853 lines (48,048 of TypeScript, 7,805 of CSS), and
about 101,000 lines of its tests drive its present markup and would be rewritten or pointed at the
new markup ([the client's document](../../engineering/analysis/merge-client.md)). How many of
those lines a redesign changes is not estimated here.

A T3 Code kit component reused "as it is", in every **Reuses** line below, means reused inside T3
Code's whole client: as written, 42 of the kit's 54 files reach T3 Code's runtime, its translation
library and its composer's store through one shared helper, and 46 of the 54 lift into the
Symphony's client only once a small shim replaces that helper, as the kit-lift trial did ([the
client's document](../../engineering/analysis/merge-client.md#b-the-symphonys-client-with-t3-codes-kit)).

## The two languages, measured

Each cell is read, not run, in the file it names, or counted from the picture it names.

| Trait | T3 Code | The Symphony |
|---|---|---|
| Shell | Left sidebar of threads, a 52-pixel top bar with crumbs, the thread in a 46rem column (736 pixels at the browser's default 16-pixel root), a details card at the right, the composer docked at the foot (`t3code/apps/web/src/index.css`, `--workspace-topbar-height`, `--chat-content-max-width`) | The logo, **Projects**, nine pages in a fixed order (Home, Queue, Docs, Board, Reports, Settings, People, Runs, Agents), crumbs, **Appearance** and **Activity** across the top; the foot bar. Eight pages are specified in [the frame](../../product/FRAME.md), People in [the board's document](../../workflow/TASKS.md#people) |
| An item in a list | A sidebar row ends in *Working*, *Input*, *Approval* or *Done*, coloured, with its icon; actions sit in hover buttons and a 13-item right-click menu (`t3-sidebar-badges-light.webp`) | A bordered card with a coloured top edge on a ground of `#fbfaf7`, or `#161513` in dark (`symphony-queue-light.webp`, `apps/symphony-web/src/styles/board.css:3,15`) |
| Colour tokens | 61 colour roles, each a colour a theme sets (`THEME_COLOR_ROLES`), from `canvas` and `chrome` to the terminal's; shadcn names beside them; oklch; 5 built-in themes, each light and dark (`t3code/packages/shared/src/themePalettes.ts:30`) | 21 colour tokens in hex and rgba, one set for light and one for dark: 9 shadcn names, 10 state colours from `--like` and `--dislike` to `--live`, `--stale` and `--lost`, and the two colours of the placeholder drawn while data loads (`apps/symphony-web/src/styles/board.css:3-19`) |
| Light and dark | A `.dark` class on the root, set from a System, Light or Dark choice per device (`t3code/apps/web/src/index.css:5`) | The device's scheme (`prefers-color-scheme`); no switch of its own (`apps/symphony-web/src/styles/board.css:14`) |
| Type | System font, then Inter Variable; Tailwind's scale plus 11, 10, 8 and 7 pixels for metadata and badges; controls at 14 pixels from 640 pixels wide (`t3code/apps/web/src/components/ui/button.tsx`) | System font, no web font; 7 sizes from 12 to 32 pixels; body 16 pixels with a line height of 1.55, documents held to 72 characters (`apps/symphony-web/src/styles/board.css:12`) |
| Spacing and radius | Tailwind's 4-pixel step and named insets (sidebar 8, palette 16); radius 0.5rem with six steps from it (`t3code/apps/web/src/index.css:103`) | Seven steps, 4 to 48 pixels; radius 0.5rem with three steps and a pill (`apps/symphony-web/src/styles/board.css:10-11`) |
| Row pitch | Sidebar rows 83 pixels apart; 9 rows fill the 1440x900 view (`t3-sidebar-badges-light.webp`) | Queue rows 99 pixels apart; the queue held 4 cards in all (`symphony-queue-light.webp`). Board cards 118 pixels apart in a column (`symphony-board-light.webp`) |
| Icons | lucide, imported by 360 non-test files under `t3code/apps/web/src`; a provider glyph on each row | Inline SVG in 7 files (`frame.tsx`, `blocks.tsx`, `chart.tsx`, `timeline.tsx`, `quick.tsx`, `select.tsx`, `select-popup.tsx` under `apps/symphony-web/src`: the logo, the bell, Appearance, charts); the signs ✓ ✗ ? ⊘ ▸ ← → elsewhere; no icon library |
| Component kit | 49 component files under `t3code/apps/web/src/components/ui/`, 27 of them on Base UI 1.9; variants through class-variance-authority, a small library that maps a `variant` or `size` name to classes (`t3code/apps/web/package.json`). Its guide forbids restyling a kit control from outside, and the lint rule `shadcn/no-restyle` fails such a change: a new look is a new variant of the component (`t3code/docs/internals/10_web-ui.md:5-9`) | Six shared controls (`button`, `input`, `textarea`, `select`, `tabs`, `tooltip`), all with styles and markup adapted from DioxusLabs' dioxus-components, a component set for the Dioxus Rust framework: four keep its style sheets (`apps/symphony-web/src/styles/README.md`), and tabs and tooltip carry its rules in `overlay.css` and `panel.css` (`apps/symphony-web/copied-controls.txt`); React is the only runtime dependency (`apps/symphony-web/package.json`) |
| Motion | 18 keyframe sets in the main sheet, among them infinite status pulses; panels open at once unless the person sets 0 to 400 ms; reduced motion honoured (`t3code/docs/user/appearance.md`) | 6 keyframe sets in all (`apps/symphony-web/src/overlay.css` 4, `panel.css` 1, `styles/board.css` 1); a page at rest animates nothing, a rule a browser test counts (`apps/symphony-web/AGENTS.md`) |
| Phone layout | At 767 pixels or less the sidebar becomes a full-height sheet and the thread takes the screen (`t3code/apps/web/src/components/ui/sidebar.tsx:127`) | At 760 pixels or less the header takes two rows, the board becomes stage tabs, the chat a sheet over the page (`apps/symphony-web/src/styles/frame.css:77`) |
| How it is specified | Tokens in code; one 77-line guide to primitives and styles (`t3code/docs/internals/10_web-ui.md`); user guides, which by its own rule describe no buttons or layouts (`t3code/AGENTS.md:107`); lint rules on copy and controls; no page-by-page specification | Tokens in code; 13 page specifications with 40 pictures under `docs/product/`; design analyses under `docs/design/`; the client's guide (`apps/symphony-web/AGENTS.md`); a test that refuses explaining text (`apps/symphony-web/src/explain-nothing.test.ts`) |

A colour role and a colour token are each one named colour a theme sets; T3 Code groups its names as
roles of the interface, the Symphony as tokens of a sheet. Two values agree: both use 0.5rem as the
base radius, and both name their surfaces with the shadcn words (`--background`, `--card`, `--muted`,
`--accent`, `--border`; `t3code/apps/web/src/index.css`, `apps/symphony-web/src/styles/board.css`).
Their imports differ: the Symphony imports a shadcn theme file through **Appearance**
(`apps/symphony-web/src/theme.ts`), while T3 Code's theme editor imports its own theme JSON or a VS
Code theme (`t3code/docs/user/appearance.md`,
`t3code/apps/web/src/components/settings/ThemeImportDialog.tsx`).

The row pitches, from pictures taken under the conditions in [How it was
measured](#how-it-was-measured), are of different lists (threads against cards waiting on the
owner): they do not say which shows more of the same work.

## Surface by surface

Each surface names its nearest T3 Code surface, shows pictures, and says what a redesign
**reuses** from T3 Code as it is, what it **changes** in the Symphony's surface, and what is
**new**, drawn in T3 Code's language. The two sides were pictured on different data. The Symphony
was pictured on its owner's live data, read only behind a request guard (a script in the browser
driver that let no request change anything), on a loaded machine. T3 Code was pictured on a scratch
instance with replayed conversations, from its development build.

### The frame: header, panels and the + sheet

Nearest: T3 Code's shell, the sidebar with its search and footer icons, the crumb bar, the right
panel with 12 kinds of tab (`t3code/apps/web/src/rightPanelStore.ts:23`) and the composer. The
feature map links the two frames as partly the same: each is the lasting frame around every page,
the Symphony's naming its pages across a top header, T3 Code's listing threads down a left sidebar
and reaching its pages from icons, and it files the header's page names and those icons as the
same. It files the Symphony's shell, which maps each address to one of its page kinds, and T3
Code's as both, differently: both own the client's addresses, and in one client one router does. A
redesign in T3 Code's language takes T3 Code's, which is why the frame counts as adopt.

![The Symphony's home with the + sheet open: the header wraps so Activity drops to a second row, the chat at the right](merge-redesign/symphony-chat-sheet-light.webp)

- **Reuses.** The sidebar (`t3code/apps/web/src/components/Sidebar.tsx`), the crumb bar, the right
  panel's tabs (`t3code/apps/web/src/components/RightPanelTabs.tsx`), `ui/sheet` and the toast host
  (`t3code/apps/web/src/components/ui/toast.tsx`).
- **Changes.** The nine words of the header become sidebar entries or palette commands; T3 Code
  reaches its own pages from up to four icons with tooltips and no words (settings, usage, and pull
  requests and issues only where the forge supports them:
  `t3code/apps/web/src/components/sidebar/SidebarChrome.tsx:284-307`). **Activity** becomes a
  right-panel tab rather than a panel that pushes the page aside. The **+** sheet's Chat tab becomes
  the composer or a side chat ([threads and
  chat](../../product/analysis/merge-threads-and-chat.md)).
- **New.** The bar of waiting cards and its keys; the **Add task** tab; Activity's list of new cards
  and replies across documents; the notices that a page may be out of date. T3 Code tells about
  threads, not cards ([notices](../../product/analysis/merge-notices.md)).

### Home

The feature map links home to one T3 Code surface, the Workflows page (the runs of T3 Code's
workflows, scripts of several steps that chain agents and a person's approvals, behind a Labs
switch: `t3code/docs/user/workflows.md:3,9`), as partly the same: its Needs you filter lists the
questions runs wait on, and T3 Code has no landing page of the next decision. The
place a person lands is the empty draft T3 Code opens at `/`, which asks "What should we build in
Orchard?" (Orchard is one of the trial's made-up projects) over the composer, and it shows no work
that waits.

![The Symphony's home, dark: the next card waiting, the three after it, five count tiles](merge-redesign/symphony-home-dark.webp)

- **Reuses.** `ui/button`, `ui/badge`, `ui/group` for the count tiles, `ui/empty`, `ui/skeleton`.
- **Changes.** The Symphony's home is a grid of cards 1,400 pixels wide; in T3 Code's shell it sits
  in the 736-pixel column beside the sidebar, about half that width, so the five tiles and the
  **Then** list stack.
- **New.** The **Next up** card with its summary and **Open this card**, the **Then** list, the five
  counts that link elsewhere, the design-documents box.

### The queue

Nearest: the sidebar's badges and its Snoozed section, and the **Needs you** tab of T3 Code's
Workflows page (`t3code/apps/web/src/components/workflows/WorkflowRunsView.tsx:77`), which lists
what a workflow run waits on a person for.

![The Symphony's review queue, light: four ranked cards waiting, each with Later, then the auto-approved group](merge-redesign/symphony-queue-light.webp)

![T3 Code's sidebar, light: threads, a pinned one first, one marked Input and one Approval](merge-redesign/t3-sidebar-badges-light.webp)

- **Reuses.** `ui/toggle-group` for the topic chips; the sidebar row's shape (title, a line of
  context, a status word) for a card waiting; the Snooze menu as the model for **Later**.
- **Changes.** A card waiting is drawn in the sidebar row's shape (83 pixels apart in T3 Code's
  picture, against the queue's 99); **Later** moves from a button on every ranked row to the row's
  menu.
- **New.** The order: the documents' folders are taken in turn, one card from each, the oldest
  first, so no topic waits behind another's ([the queue](../../product/QUEUE.md#order)). The tree
  of cards that wait on another: a card whose line `*After:* SLUG.` names another is drawn under
  it, its title alone with no **Later**, joined by a line that ends in an arrow, and only a card no
  such line reaches is ranked (`docs/workflow/REVIEW.md:491-492,511-528`,
  `apps/symphony-web/src/queue.tsx:283-292`). The **Auto-approved: spot-check** group, cards
  approved on the owner's earlier words, each with those words, its basis, in a paragraph. The
  group of cards waiting on an agent with its lateness and holder.

### The board

Nearest: none that draws stages. The sidebar puts pinned threads first, then the other open
threads, and groups the rest into Working, Snoozed and Settled sections; the Issues page lists a
tracker's issues with filters; thread search finds threads from the palette. The feature map files
each as partly the same, and none has a column, a stage or a wait.

![The Symphony's board, light: seven wait chips with counts, the stage row, five of the eight stage columns with task cards and their cost](merge-redesign/symphony-board-light.webp)

![T3 Code's sidebar scrolled to its foot, light: the Working, Snoozed and Settled sections](merge-redesign/t3-sidebar-sections-light.webp)

- **Reuses.** `ui/badge`, `ui/popover`, `ui/select`, `ui/input` for search, `ui/scroll-area`; drag
  and drop is in the client (`@dnd-kit`), though the Symphony's board does not drag.
- **Changes.** The board is the one page that takes the window's whole width, and at 1440 pixels it
  already shows five of its eight stage columns, the fifth cut at the edge. Inside T3 Code's shell
  the sidebar takes 256 pixels of that width, about one column fewer.
- **New.** The stage columns, the seven wait chips, "oldest N h", the cost and review round on a
  card, **Machine context** (a folded box under the build column saying how fresh the machines'
  report of builds and tests is, `apps/symphony-web/src/board.tsx:263`), the tasks held for people
  that the concept column draws first, out of every agent's sight, with **Pass on** for one who may
  speak and direct agents (`apps/symphony-web/src/board-held.tsx:1-7`), the backlog and done
  views, the phone's stage tabs.

### A task's page

Nearest: a thread. Its crumb bar is the task's head, its timeline the task's thread, its details
card the task's roles and branch, and its right panel's Diff tab the task's Changes. The feature map
links the task page to the thread's details card, its header and its right panel, and the task's
thread to the thread's timeline and its composer, each as partly the same; it files the task's
thread and how T3 Code's server queues, steers or restarts a thread's run as both, differently,
since one of the two owns the run a person's message enters.

![The Symphony's task page, dark: the task's short name, title, stage, role chips, then five gates with who met each and when](merge-redesign/symphony-task-head-dark.webp)

![T3 Code's details card, dark: workspace, branch, changes, lineage, side chats, tasks and machine load beside a finished thread](merge-redesign/t3-thread-details-dark.webp)

![The Symphony's task timeline, dark: a head line of 1 h 21 m in all and $24.99, then lanes for stage, orchestrator, executor, reviewer, board and others, builds, tests and gates, from 08:00 to 09:36](merge-redesign/symphony-task-timeline-dark.webp)

![T3 Code's thread, dark: the agent's work folded into three summary lines, a Markdown reply with a table and code](merge-redesign/t3-thread-timeline-dark.webp)

- **Reuses.** `ReadOnlyThreadTimeline` and `MessagesTimeline` for the thread, once an adapter maps
  the board's messages to its rows (`t3code/apps/web/src/components/chat/ReadOnlyThreadTimeline.tsx`;
  such an adapter is untested and its size not estimated); the details card for roles, branch and cost
  (`t3code/apps/web/src/components/chat/ThreadDetailsCard.tsx`); `DiffPanel` for Changes ([diffs,
  git and pull requests](../../product/analysis/merge-code-changes.md)).
- **Changes.** The head and the gates move from a stacked page of cards into the crumb bar and the
  details card; the thread becomes the page's middle column rather than its last section.
- **New.** The gates with their states, and the owner's **Approve** at the end of the owner gate's
  row, for a reader who decides the task (`apps/symphony-web/src/gates.tsx:18-22`); the multi-lane
  timeline with per-stage cost, builds and tests and gates over time
  (`apps/symphony-web/src/timeline.tsx`, 1,438 lines), its total cost marked `≥` where it is a
  floor, as when a Codex session whose calls nothing reads worked on the task
  (`docs/workflow/TASKS.md:3971-3975`, `apps/symphony-web/src/timeline-cost.ts:82-87`); the
  brief's sections; attempts.

### A decision card

Nearest: the approval row in T3 Code's timeline (Decline, Approve, More) and the question panel that
replaces the composer with numbered options and Submit
(`t3code/apps/web/src/components/chat/ComposerPendingApprovalActions.tsx`,
`t3code/apps/web/src/components/chat/ComposerPendingUserInputPanel.tsx`).

![The Symphony's card editor in its document, dark: a note box, Attach, then seven buttons: Approve, Reject, Question, Later, Send message, Dismiss, Discard draft](merge-redesign/symphony-card-editor-dark.webp)

![T3 Code's approval in a thread, dark: a file change waiting for approval with Decline, Approve and More](merge-redesign/t3-approval-prompt-dark.webp)

- **Reuses.** `ui/textarea` and `ui/button`; the composer's attachment chips; the approval row's
  placement inline in the flow of text.
- **Changes.** The card's seven buttons in two rows become a row of `Button` variants and a menu, as
  the approval row keeps three words and puts the rest under **More**.
- **New.** The seven marks of a card and their dated lines, a folded settled card, the **▸ show**
  excerpt of a linked section, an answer written as a note naming the option. T3 Code's approval and
  question take a fixed choice; a card's option is said in the note.

### The documents index

Nearest: the file tree in T3 Code's right panel
(`t3code/apps/web/src/components/files/FileBrowserPanel.tsx`), which covers every file of the
workspace. The tree is not pictured.

![The Symphony's documents index, dark: an introduction, Start here and Product, each a list of links with one-line descriptions](merge-redesign/symphony-docs-index-dark.webp)

- **Reuses.** The tree (`@pierre/trees`) and `ui/scroll-area`.
- **Changes.** A full page of described links becomes a tree in a side panel, which shows names, not
  descriptions.
- **New.** Each area's count and its cards waiting, the decision register (the page that lists every
  card), a folder's related tasks.

### A document page

Nearest: T3 Code's Markdown preview of a workspace file
(`t3code/apps/web/src/components/files/FileMarkdownPreview.tsx`). The feature map links the two
readers as partly the same: the Symphony's server parses a document into sections that cards,
comments and asks attach to, and T3 Code's client renders the file as the server hands it. It files
the Symphony's reader and T3 Code's file editor as both, differently: one is read-only, the person
writing through cards, comments and asks, the other lets a person edit and save the file, and both
cannot be the default for the same file. The preview is not pictured.

![The Symphony's document page, light: On this page at the left, path, title, Versions and diffs, the body with a picture](merge-redesign/symphony-document-light.webp)

- **Reuses.** `ui/scroll-area`, `ui/collapsible`; the Diff tab for **Versions and diffs**.
- **Changes.** The page has up to three columns: the outline, the body and, wider than 1,100 pixels
  and only when the document has related tasks, a 280-pixel column of them
  (`apps/symphony-web/src/docs.css:72`); the document pictured has none, so two show. In a shell that
  already holds a sidebar and a right panel, one of the three has to fold.
- **New.** Cards in place, **+ comment** on any block, the outline (T3 Code's preview has none), the
  branch labels *Added* and *Changed* with "Previously on main", and the server's block kinds, which
  the client draws one component each (`apps/symphony-web/src/blocks.tsx`).

### Reports

Nearest: T3 Code's Usage page, tokens and cost by provider over time, drawn as hand-written SVG with
no chart library, as the Symphony's are
(`t3code/apps/web/src/components/usage/UsageProviderChart.tsx`). The Usage page is not pictured.

![The Symphony's reports, dark: grain and window pills, four figures, the flow charts Tasks done and Open work](merge-redesign/symphony-reports-dark.webp)

- **Reuses.** The Usage page's chart for tokens and cost; `ui/toggle-group` for grain and window.
- **Changes.** The Symphony's charts colour their series from five colours of their own
  (`--chart-1` to `--chart-5`, `apps/symphony-web/src/reports.css:7-11`; four show in the picture);
  in T3 Code's language they would take the theme's roles.
- **New.** The flow charts (tasks done, open work, lead time, waits between hands), the changes
  marked on the time axis, **Show the table**, the Landed tasks tab
  (`apps/symphony-web/src/chart.tsx`, `apps/symphony-web/src/reports.tsx`).

### Settings

Nearest: T3 Code's settings window, which opens over the view a person was on, with a side
navigation of its pages and a search, built from `SettingsPageContainer`, `SettingsSection` and
`SettingsRow` (`t3code/apps/web/src/components/settings/settingsLayout.tsx`,
`t3code/apps/web/src/components/sidebar/mainAppLocation.ts:7-10`), not pictured here; [the settings
document](../../product/analysis/merge-settings.md) shows it. The feature map links the Symphony's
settings page to T3 Code's settings frame and to its display of where a value comes from, each as
partly the same, and files it and T3 Code's server settings file as both, differently, since a
merged backend keeps one store. A redesign keeps that frame whole and adds the Symphony's values
to it as a group, which is why settings counts as adopt.

![The Symphony's settings, light: the project's name and folders, each row with its value, its key, where it is set, and a project, default or reviewed label](merge-redesign/symphony-settings-project-light.webp)

- **Reuses.** The settings layout and its navigation, as they are.
- **Changes.** The Symphony's settings page becomes a settings group among T3 Code's.
- **New.** Each value's source and line (the project file, this machine's file, or the board's
  store, the preferences kept in the board's own database: [the project
  file](../../operations/PROJECT_FILE.md#the-boards-store)), and **Keep**, the button that saves a
  changed value (`apps/symphony-web/src/settings.tsx:408`). T3 Code shows where a value comes from
  behind an icon, for project-scoped server settings only
  (`t3code/apps/web/src/components/settings/SettingInheritance.tsx`).

### People

Nearest: T3 Code's Settings → Access (`t3code/apps/web/src/routes/_chat.settings.access.tsx`),
pairing and devices. Neither is pictured here.

- **Reuses.** The Access page as the place; `ui/input`, `ui/checkbox`, `ui/button`.
- **Changes.** A page in the header becomes a settings page.
- **New.** The powers, what each person may do (read, speak, decide, direct agents, administer,
  [TASKS](../../workflow/TASKS.md#people)), groups and the change log ([remote access and
  identity](../../product/analysis/merge-access-and-identity.md)).

### Runs and agents

Neither page is pictured here ([why](#the-symphony-every-surface-read-only)).

- **Runs.** Nearest: a pull request's CI checks, which the feature map links to the runs page as
  partly the same. T3 Code records no builds or tests of its own; its checks popover lists a
  forge's checks grouped by attention, running and completed, each with a Details link
  (`t3code/apps/web/src/components/pullRequest/PullRequestChecksPopover.tsx`). That list, the
  workflow run feed as a pattern for a run's steps over time
  (`t3code/apps/web/src/components/workflows/WorkflowRunFeed.tsx`) and `LargeTextViewer` for a log
  could be reused. New: the list of every run, its filters, one run with its CPU seconds, and the
  schema updates, each board of the machine that moved to a new layout of its database and how long
  that took ([runs](https://github.com/heavenstudio/symphony/blob/73535e925b424faf5dcd71f55fac93e4515bb689/docs/product/RUNS.md)).
- **Agents.** Nearest: the sidebar's rows with *Working*, *Input* and *Approval*, and Settings →
  Providers. They cover the agents T3 Code started; the Symphony's agents, their health, role, task,
  tokens and cost, and **Go to session** are new.

### The phone layout

Nearest: T3 Code's phone layout, the sidebar as a full-height sheet over the thread.

![The Symphony's board on a phone, light: two header rows, seven pages whole and an empty shape where the rest scroll, summary tiles, stage tabs, one card](merge-redesign/symphony-board-phone-light.webp)

![T3 Code's sidebar as a sheet on a phone, light: threads with project chips and Input and Approval badges](merge-redesign/t3-phone-sidebar-sheet-light.webp)

- **Reuses.** The sheet (`t3code/apps/web/src/components/ui/sidebar.tsx`), the docked composer, the
  inline approval row, which the trial's phone picture `P2-phone-approval` (not embedded here) shows
  with Decline, Approve and More kept on one line.
- **Changes.** The header's page row becomes entries in the sheet.
- **New.** The board's stage tabs and summary tiles (`apps/symphony-web/src/boardswipe.ts`), the
  chat as a sheet over the lower page, the full-screen Activity.

### All surfaces

**Kind** is adopt, extend or new, as defined in [Words used here](#words-used-here).

| Symphony surface | Nearest T3 Code surface | Kind | Reused as is | New in T3 Code's language |
|---|---|---|---|---|
| The frame | Sidebar, crumb bar, right panel, composer | adopt | Sidebar, right panel tabs, `ui/sheet`, toasts | Bar of waiting cards, Add task, Activity's list, notices |
| Phone layout | Sidebar sheet over the thread | adopt | Sheet, docked composer | Stage tabs, chat sheet, full-screen Activity |
| Settings | Settings pages | adopt | Settings layout and navigation | Each value's source and **Keep** |
| Task page | Thread: timeline, details card, Diff tab | extend | Timeline (with an adapter), details card, `DiffPanel` | Gates with the owner's Approve, multi-lane timeline, brief, attempts |
| Document page | Markdown file preview | extend | Scroll area, collapsible, Diff tab | Cards in place, comments, outline, branch labels, block kinds |
| Documents index | File tree | extend | `@pierre/trees` | Counts, waiting cards, register, related tasks |
| Decision card | Approval row, question panel | extend | Textarea, buttons, attachment chips | Seven marks, dated lines, excerpt, answer in a note |
| Queue | Sidebar badges and Snoozed; Workflows' Needs you | extend | Toggle group, row shape, Snooze menu | Order by folder, tree of waiting cards, auto-approved group, waiting on an agent |
| Reports | Usage page | extend | Usage chart, toggle group | Flow charts, changes marked, table, Landed tasks |
| Agents | Sidebar statuses, Providers settings | extend | Sidebar rows | Agents not started by T3 Code, health, task, cost, Go to session |
| People | Settings → Access | extend | The Access page, inputs, checkboxes | Powers, groups, change log |
| Home | Workflows' Needs you, partly the same; the empty draft at `/` is where a person lands | new | Button, badge, group, empty, skeleton | Next up, Then, count tiles, documents box |
| Board | None that draws stages; sidebar, Issues page, thread search partly the same | new | Badge, popover, select, input, scroll area | Stages, wait chips, cost and rounds, held tasks, backlog, phone tabs |
| Runs | None of its own; a pull request's CI checks partly the same | new | Checks list, large text viewer, run feed pattern | Every run, filters, CPU seconds, schema updates |

### A board in a third visual language

Paperclip’s task page shows the description as a message, the run output and an issue-comment
composer addressed to the assigned agent. Its board also has a budget stop and an approval to
hire an agent. These are existing screen examples for two design questions here. A person can
read an issue and talk to its agent on one page, while an approval with a consequence has an
identity and decision of its own. The Paperclip trial took those screenshots on a Mac in a scratch
instance. It produced no timing or usability comparison with a redesigned Symphony page.
[Task screen](../../product/analysis/paperclip-evaluation.md#how-its-agents-are-driven) and
[role and approval screens](../../product/analysis/paperclip-evaluation.md#agents-by-role).

## What each specifies that the other has no place for

Rules of the Symphony's design documents that T3 Code's interface does not follow or has no
equivalent of:

- **The pages in words, in one order.** [The frame](../../product/FRAME.md) lists the pages in a
  fixed order across the header, each a word, and [the header's analysis](header-names.md) names
  each page in words alone. T3 Code's top-level pages are icons without words at the sidebar's foot,
  and its primary navigation is the list of threads.
- **One side panel at a time, pushing the page aside.** In the Symphony, Activity, the chat and
  Appearance close one another. T3 Code surrounds the thread with a details card (open beside it in
  every wide picture above), a right panel with 12 kinds of tab and a terminal drawer.
- **The phone header.** Two rows, the first seven pages whole, the rest scrolling sideways, and one
  that does not fit whole drawn as an empty shape rather than cut
  ([the frame](../../product/FRAME.md#on-a-phone)). An approved proposal makes it one row: the logo
  without the name, a menu button naming the page shown that holds the page links and Projects,
  then Appearance and the bell ([the header on a phone](phone-header.md#the-mark-alone)). It is not
  built: the Symphony at `b67d872b2` draws two rows, as the release pictured does
  (`docs/product/FRAME.md:140-142`). T3 Code has no page row to keep: the sheet holds threads.
- **Pages explain nothing.** A page draws no sentence that explains it; a heading is a label, never
  a sentence ([RULES](../../../RULES.md), `code/pages-explain-nothing`). T3 Code's empty draft is
  headed by a question, and a settings row may carry a description
  (`t3code/apps/web/src/components/settings/settingsLayout.tsx:332`), which its lint caps at 200
  characters "so it stays two lines next to a control"
  (`t3code/oxlint-plugin-t3code/rules/max-settings-description-length.ts:3-6`).
- **Nothing at rest moves, and nothing shifts.** The Symphony's tests count the animations of a page
  at rest, and fail a load whose layout shift (how far content moves while the page loads, as the
  browser scores it) reaches 0.05 (`apps/symphony-web/AGENTS.md`). T3 Code defines infinite status
  pulses for live states and has no layout-shift test; whether it animates at rest was not measured
  ([rules and budgets](../../engineering/analysis/merge-rules-and-budgets.md)).
- **A theme's values are never code.** The Symphony refuses a colour, font or size holding a
  semicolon, a brace or an address, and refuses an imported theme file whole when one does; a
  project's own stylesheet comes only from the project's settings
  ([themes](../../product/THEMES.md), "A project's theme" and "What a theme cannot do"). T3 Code's
  themes carry custom CSS and a background image per device, and an agent in Full access may
  publish one (`t3code/docs/user/appearance.md`). Both let a theme carry CSS; they differ in who
  may supply it.
- **State colours by meaning.** Approved, rejected, asked, decided, resolved, pending and the health
  of an agent each have a colour that a project's theme can set. T3 Code's roles name surfaces and
  outcomes (error, warning, update), not those states
  (`t3code/packages/shared/src/themePalettes.ts:30`).

Traits of T3 Code's interface the Symphony's rules would refuse or have not considered:

- **Right-click menus and hover actions.** A sidebar row has a 13-item menu and a hover Settle
  button. The Symphony's client has no right-click menu (no `contextmenu` handler under
  `apps/symphony-web/src`) and its specifications name none.
- **A command palette, keybindings and search.** T3 Code has a palette
  (`t3code/apps/web/src/components/CommandPalette.tsx`), a keybindings settings page and a search
  in its sidebar. The Symphony has `[` and `]` and no palette; its only free-text search is the
  board's, and documents and cards have none (`apps/symphony-web/src/board.tsx`).
- **Copy rules.** T3 Code's lint refuses copy not marked for translation, em dashes in copy, the
  browser's own `title` tooltip and a sparkles icon, which "label a control as AI instead of saying
  what it does" (`t3code/oxlint-plugin-t3code/rules/no-sparkles-icon.ts`). The Symphony's copy is
  English only, and no rule of its own marks or punctuates copy.
- **Undo in a toast.** Settling, snoozing or archiving a thread shows a five-second **Undo** toast
  (`t3code/docs/user/thread-sidebar.md`). The Symphony's one undo, **Undo Later**, takes the place
  of **Later** on the card's row ([the queue](../../product/QUEUE.md#later)), and its toasts only
  announce agents' replies and new cards.
- **Per-browser layout choices.** The details card's items are chosen per browser profile and do not
  follow the person (`t3code/apps/web/src/clientPersistenceStorage.ts:5`). The Symphony's layout
  choices, a compact header and a focused home, belong to a project's theme and are the same for
  everyone who opens the project ([themes](../../product/THEMES.md)).
- **Model calls nobody sees, not considered by any specification.** Each of the 3 threads started
  from the web composer, and the 1 side chat, was followed by a title generated by a model, with
  nothing on screen saying a model was called ([How it was measured](#t3-code-a-scratch-instance)).
  No specification under `docs/product/` describes a page that calls a model by itself, so no
  Symphony rule allows or refuses it.

## How it was measured

The Symphony's code and documents were read at `b28ecf796` and checked again at `b67d872b2`, 100
commits later: every line citation of the repository is numbered at `b67d872b2`, and each statement
about the Symphony holds there. The trials ran against `b28ecf796` or the installed release, as each
says, and their figures were not taken again.

### The Symphony: every surface, read only

The live server at loopback port 8765, the installed release of 2026-11-27, project `symphony`,
captured on 2026-12-01 between 12:28 and 13:30 UTC while agents and the owner kept working. A
behaviour read in the code may be newer than the pictures. Headless Chrome 158 through Playwright
1.64.1, one profile per view: 1440x900 light and dark, and a phone at 390x844, scale 3, light only.

The request guard aborted every request other than GET or HEAD and dropped anything a page sent on
its WebSocket. Clicks only opened, filtered, scrolled, folded and typed into the board's search; no
verdict, **Later**, message, priority, setting or person was saved. Opening a waiting card makes the
page tell the server by itself that the card was seen (`POST /api/postpone {action:'seen'}`,
`apps/symphony-web/src/postpone.tsx`), part of the queue's **Later** rule; it changes state only when
a Later is pending. The guard stopped 11 such posts during 9 visits of one card, and the pages made
no other request but GET or HEAD.

- **Pictures.** 125: 72 wide light, 30 wide dark, 22 phone light, 1 joined strip; 21 kinds of
  surface. 26 are marked private (home paths, the machine's name, other projects' names): every
  picture of runs, agents, the main settings view and the projects page among them, and the
  pictures of a task's thread, so none of runs or agents is used.
  A second reader checked 79 against what the trial's index says each shows, and found 60 good:
  showing that, and nothing private. The 12 used here are among those 60, chosen one or two per
  surface, whole surfaces first. The People page held nobody and no group when pictured, so its
  pictures are not used.
- **States not pictured**: the result of any write, a card marked Question (none existed), a held
  comment, the Approve at a task's gate, the queue's tree of waiting cards, a task held for people
  (the release pictured draws none of these three), a blocked or parked task, a lost agent's row,
  plugin pages and cards, an HTML document, the ask conversation, the merge-conflict, schema-move
  and connection-lost notices, and the phone in dark.
- **What the frame specifies.** Activity dropping to a second header row with a panel open at 1440,
  and the phone's page row scrolling sideways, were seen; [the frame](../../product/FRAME.md)
  specifies both.
- **The live board moved** during the hour: pictures of one page taken at different times disagree
  on counts.

The cards, by mark: each of the 112 Markdown files git listed under `docs/` in the checkout the live
server served, read once through its document API on 2026-12-01, held 150 cards in 59 documents. The home
page and the documents index, pictured, say 109 documents; the difference was not traced. The table
gives the seven marks a redesign has to draw, and shows that no card was marked question, which is
why that state is not pictured.

| Mark | Cards | Documents |
|---|---|---|
| resolved | 113 | 55 |
| rejected | 23 | 14 |
| approved | 5 | 3 |
| pending | 4 | 1 |
| dismissed | 3 | 3 |
| auto-approved | 2 | 2 |
| question | 0 | 0 |

The trial also measured what a first visit to each page costs a browser. No other document uses
these figures; the client's cost in a browser is measured in [the client's
document](../../engineering/analysis/merge-client.md#what-each-client-costs-a-browser) by a trial of
its own. They are written here because this document owns the trial. First visit of each page in
a fresh profile at 1440x900 light, n = 3, min / median / max; a single figure is one all three runs
read. Settle was no request for 2 seconds; CPU was read after a forced garbage collection. All on
the owner's live board on a machine running other builds and tests, behind the request guard; no
wall-clock time is quoted. The projects page is drawn by the server alone, with no script. Board
run 2 loaded 4 more scripts and 2 more stylesheets than the other runs, for a reason not found; the
median is the board's figure.

| Page | Requests | Transferred bytes | Decoded script bytes | DOM nodes | Main-thread CPU s |
|---|---|---|---|---|---|
| control: about:blank | 0 / 0 / 0 | 0 / 0 / 0 | 0 | 4 / 4 / 4 | 0.008 / 0.009 / 0.009 |
| projects | 1 / 1 / 1 | 19,545 / 19,545 / 19,546 | 0 | 54 / 54 / 54 | 0.032 / 0.032 / 0.037 |
| home | 22 / 23 / 23 | 153,078 / 153,423 / 154,395 | 366,340 | 162 / 171 / 185 | 0.096 / 0.100 / 0.135 |
| queue | 27 / 27 / 27 | 161,856 / 164,201 / 164,670 | 367,014 | 183 / 206 / 219 | 0.117 / 0.122 / 0.123 |
| documents index | 30 / 30 / 30 | 178,560 / 178,657 / 178,703 | 408,950 | 918 / 927 / 927 | 0.204 / 0.210 / 0.218 |
| document (product/BOARD.md) | 26 / 26 / 26 | 198,142 / 198,239 / 198,288 | 408,950 | 945 / 952 / 952 | 0.200 / 0.205 / 0.206 |
| board | 47 / 48 / 56 | 203,275 / 203,767 / 231,501 | 407,321 / 407,321 / 464,297 | 715 / 735 / 767 | 0.207 / 0.208 / 0.243 |
| task page (busy, landed) | 29 / 29 / 29 | 206,334 / 207,103 / 207,457 | 495,146 | 1,496 / 1,503 / 1,505 | 0.186 / 0.191 / 0.200 |
| reports | 20 / 20 / 20 | 162,387 / 162,405 / 162,530 | 399,139 | 766 / 766 / 773 | 0.110 / 0.111 / 0.115 |
| runs | 21 / 21 / 21 | 155,844 / 156,301 / 156,573 | 377,816 | 1,349 / 1,385 / 1,404 | 0.129 / 0.133 / 0.147 |
| agents | 23 / 23 / 23 | 156,779 / 157,419 / 158,008 | 385,700 | 640 / 647 / 668 | 0.112 / 0.114 / 0.117 |
| settings | 18 / 18 / 18 | 142,104 / 142,121 / 142,199 | 353,270 | 1,222 / 1,222 / 1,229 | 0.118 / 0.119 / 0.133 |

The trial also read the Mac app's sources; the Mac app is [the desktop
app](../../product/analysis/merge-desktop.md)'s topic, from trials of its own.

### T3 Code: a scratch instance

T3 Code's development stack (Vite, a development server that serves each script unbundled) at
`ec128fa4f9`, already running, with a data folder of its own (T3 Code's `--base-dir`) under the
real home folder of the account, where the Claude Code and Codex programs it ran were signed in:
two made-up projects, Orchard and Lathe, and a third, `server`, already there in that data folder.
The trial started 8 threads from T3 Code's command line, 3 from the web composer and 1 side chat;
most ran the replay agent. Two real turns ran from the web composer, once each by design. One
headless Chrome took each state at 1440x900 in dark and in light, and four at 390x844, scale 3. The
machine was loaded: the details card read CPU 92 to 100% and 42.3 to 46.9 GB of 64 GB memory.
Nothing in this trial was measured on the Symphony, and none of its figures is set beside one of
the Symphony's.

- **Pictures.** 98: 45 wide states and 4 phone states, each dark and light. 14 are marked private
  (absolute paths, among them an account path in the two pictures of the diff scope menu; the
  owner's own skills; the name of an MCP server, a tool server an agent connects to). A second
  reader checked 62 as above and found 48 good; the 6 used here are among them.
- **States not pictured**: a proposed-plan card (the composer has no plan-mode control; the card
  component still renders such rows), an agent command row while it runs, an error of T3 Code's own,
  a lost connection, the settings pages, the Usage, Workflows, Issues and Access pages.
- **The providers read the owner's real Claude Code and Codex set-up** although T3 Code's data
  folder was a scratch one: the server ran under the account's real home folder, so the slash and
  `$` menus listed the owner's skills, and the Codex turn ran the owner's own hooks.

The rest of this section is the trial's record of what T3 Code runs during a turn and what opening a
thread costs a browser. [Threads and chat](../../product/analysis/merge-threads-and-chat.md) uses
the title calls; nothing in these figures bears on what a redesign draws.

Real turns, n = 1 each, times from the interface's own timer, wall clock, loaded machine. The two
turns were different tasks; the Claude time includes the three approvals waiting while the driver
took pictures, so the two do not compare the providers.

| Turn | Approvals | Change | Result | "Worked for" |
|---|---|---|---|---|
| Claude Haiku 5.5, Low effort, Supervised | 3 (an edit, a new file, a command) | +4 lines in one file, a new 20-line test file | 3 of 3 tests pass | 55 s |
| Codex GPT-6-Luna, Low effort, Auto-accept edits | 0 | one line added | as asked | 15 s |

Hidden title calls, from the server's trace: each of the 3 threads started from the web composer and
the 1 side chat was followed by a Codex title call; the 8 threads started by the command line made
none, as its title flag is off by default.

| Title calls | n | min | median | max |
|---|---|---|---|---|
| Duration, wall clock, loaded machine | 4 | 6,564 ms | 7,748 ms | 8,433 ms |

Processes under T3 Code's server while each turn ran, sampled about every 4 seconds. The server's
**descendants** are the processes it started and those they started in turn; RSS is the memory a
process holds. The end window, meant as an idle control, was not idle: a replay stream ran in it,
and the shell of a terminal drawer still open in the page, so it
is no baseline, and the differences in descendants between the windows are not the providers'
alone.

| Window | Samples | Descendants min / median / max | Descendants' RSS KiB min / median / max | Server RSS KiB min / median / max |
|---|---|---|---|---|
| Claude turn | 45 | 10 / 11 / 16 | 548,912 / 699,328 / 871,200 | 354,976 / 376,560 / 421,712 |
| Codex turn | 40 | 10 / 14 / 20 | 468,208 / 600,024 / 731,488 | 270,032 / 380,728 / 433,360 |
| End window (not idle) | 3 | 8 / 8 / 8 | 280,480 / 282,176 / 285,040 | 247,664 / 271,008 / 372,448 |

| Process | Window | Present in samples | RSS KiB median / max | Peak CPU time |
|---|---|---|---|---|
| `claude` command line, stream JSON, permission prompts over standard input | Claude turn | 40 of 45 | 292,704 / 319,648 | 2.76 s |
| `codex` processes (app server, exec, code-mode host, the owner's add-ons) | Codex turn | 32 of 40 | 181,552 / 285,936 | 1.63 s (app server) |
| replay agents, node | all windows | every sample, 5 to 8 alive | about 50 to 90 MB each | at most 1.41 s each |
| `claude` or `codex` | end window | 0 of 3 | none | none |

| Server CPU seconds per wall second | n intervals | min | median | max | CPU s in window |
|---|---|---|---|---|---|
| Claude turn | 44 | 0.002 | 0.008 | 0.207 | 4.86 |
| Codex turn | 39 | 0.002 | 0.044 | 0.174 | 8.92 |
| End window (not idle) | 2 | 0.025 | 0.032 | 0.039 | 0.21 |

Opening a thread in a fresh tab of the development build, warm cache, n = 3 per thread, min / median
/ max. 2,119 to 2,125 of the requests are unbundled scripts; bytes transferred could not be read (the
meter gave negative bodies for revalidated responses). The three-turn thread's list is virtualised,
so not all its turns were mounted. These describe a development build on a loaded machine with a
replay stream running, not T3 Code's production client, and they are not comparable with the
Symphony's table above; both production clients measured in one rig, on different data, are [the
client's document](../../engineering/analysis/merge-client.md#what-each-client-costs-a-browser)'s.

| Target | Main-thread CPU s | Requests | Decoded script bytes | JS heap bytes | DOM nodes |
|---|---|---|---|---|---|
| about:blank (control) | 0.009 / 0.010 / 0.010 | 2 / 4 / 4 | 0 / 0 / 0 | 574,616 / 574,616 / 574,616 | 4 / 4 / 4 |
| a one-turn replay thread | 4.80 / 5.00 / 5.09 | 2,145 / 2,149 / 2,158 | 26,446,846 / 28,994,319 / 29,094,081 | 77,893,656 / 78,019,320 / 78,778,976 | 2,103 / 2,103 / 2,103 |
| a three-turn replay thread | 4.60 / 4.98 / 5.49 | 2,147 / 2,147 / 2,154 | 27,734,449 / 28,702,097 / 29,622,122 | 79,255,408 / 80,645,416 / 81,838,196 | 2,836 / 2,836 / 2,836 |
| the real Claude thread | 3.67 / 3.88 / 4.18 | 2,141 / 2,142 / 2,169 | 16,836,908 / 18,798,453 / 28,714,210 | 77,195,944 / 77,535,104 / 77,585,780 | 2,050 / 2,050 / 2,050 |

Steps a person takes to reach each state in T3 Code, counted by hand once from the path taken
(n = 1, not a measurement; no Symphony path was counted, so they compare nothing): see the sidebar's
sections 0, open one 1; pin 2, settle 2, snooze 3; an empty new thread 3; set up and send a real turn
(model, effort, permission, prompt) 9; answer an approval 1; expand a tool call 2, open its diff 3;
steer a running turn 2 (Enter steers by default, a setting), queue a follow-up 2 (Cmd-click or
Cmd-Enter); each composer menu 1; fork 1, side chat 2; each extra item of the details card 2.

### Reading the design sources and the pictures

Tokens, sizes, breakpoints, components and rules were read in the files named in each row, not run.
Component counts are the non-test `.tsx` files of `t3code/apps/web/src/components/ui/` (49; 54 with
the `.ts` helpers), and the Base UI count is the `.tsx` files among them that import it (27; 28 with
`toastHelpers.ts`); the icon count is the non-test files under `t3code/apps/web/src` that import
lucide. A row's pitch is the pixel distance between the tops of successive rows in the 1440x900
pictures embedded here, read once by eye. The pairing of surfaces follows the links of [the feature
map](../../product/analysis/merge-feature-map.md); adopt, extend and new are this document's reading
of them, as [Words used here](#words-used-here) defines. A map relation is a reading of a pair of features.
In an independent
check on 24 previously read links, both new readers reproduced the recorded relation for 16.
The page-by-page choices here also rely on the source files and screens named in their rows.
[Feature-map method](../../product/analysis/merge-feature-map.md#how-it-was-measured).

## Not established

- **Which interface people work faster in.** Nothing here measures time on a task, errors or
  preference; the step counts are T3 Code's alone, n = 1.
- **A redesigned surface.** No mock-up of any Symphony surface in T3 Code's language exists yet, so
  how the board, the timeline or a card would look in it is not shown.
- **The size of a redesign**: how many of the client's lines and tests it changes, and how large the
  adapters named under **Reuses** are.
- **Density of the same work.** No list of the same items was pictured in both; the row pitches
  compare rows of different content under different conditions.
- **States not pictured**, listed under each trial above; among them T3 Code's CI checks popover, so
  the runs pairing is read, not seen.
- **Whether T3 Code animates a page at rest**, and its layout shift on load.
- **The cost of either client in a browser** on equal data: the two meters here cannot be set side
  by side; [the client's document](../../engineering/analysis/merge-client.md#what-each-client-costs-a-browser)
  measures both production clients in one rig, on different data.
