# Cards that wait on one another

Some cards posted together depend on one another. One card's answer empties another, narrows its
options or answers it, or one card is understood only once another has been read. Nothing on a card
says so today, and the queue lists such cards in their document's order. This page counts how often
it happens among this repository's own cards. It then says what such a dependency is, what the queue
and the page could do with one, what it must not become, and the smallest first step. The ask is on
the thread of the board task `docs/card-dependencies`. This page builds nothing: each choice is a
card at the place it decides, and the cards say their own order the way the first of them proposes.

"Measured" here means the cards under `docs/` at `752bed3dc`, read with their dated lines: 150
cards, besides the examples in [REVIEW](../REVIEW.md). Git's history of `docs/` gives the cards
removed since they were posted. The queue's code was read at the same commit
(`crates/symphony/src/triage.rs`, `crates/symphony/src/postpone.rs`).

## The result

- **A third of the cards posted together wait on one another.** Tasks posted two or more cards at
  once 27 times, 69 cards in all. In 9 of those sets (28 of the cards), one card's answer empties,
  narrows or answers another, or must be read first ([the nine](#the-nine-sets)).
- **The owner reads them out of order.** The cards of 3 of the 9 name the card they wait on. In 5 of
  the 8 answered sets, the owner answered a waiting card before the card it waited on. In one more, a
  note on one card answered another.
- **Each set is answered at one sitting.** Each of the 8 answered sets was answered within 7 minutes,
  so putting the cards in order is enough. Holding a card back until the one it waits on is answered
  would add a second visit.
- **Most follow-up decisions are already posted one at a time.** 27 cards were posted only after the
  card they follow was answered, each saying so in its first lines. That costs a round trip for each
  card ([posted in turn](#posted-in-turn)).
- **The queue already reads an order that no card writes.** A card's `*After:* SLUG` line puts the
  card it names first among the cards posted with it. No document describes the line, and no card
  uses it. On a copy of the dreaming page it lists dream-first-step first, "gates 3 cards"
  ([what exists](#what-already-exists)).
- **The smallest first step is a rule, with no code**: cards posted together that wait on one
  another say so with that line ([the first step](#5-a-smallest-first-step)).

## 1. How often it happens

### What was counted

- **A set** is the cards that one task posted in the same minute (the first dated line of each), in
  one document or several. The 150 cards were posted in 108 rounds; 27 rounds posted two cards or
  more.
- **A dependency** is judged from the cards' own words and the lines under them. It is counted when
  an option or a recommendation of one card assumes an answer of another ("If…", "matters only
  if…", "built once…"), or when a line written after an answer says what that answer did to the
  other card. Two cards that only touch the same subject do not count.
- **Not counted as a set**: cards posted after the card they follow was answered
  ([posted in turn](#posted-in-turn)), and a card that an earlier verdict already decided, which
  `RULES.md` `review/decided-is-not-asked` covers.

### The nine sets

| set (posted) | the card waited on → the waiting card | kind | said on the card | answered first |
|---|---|---|---|---|
| header-names (11-11) | header-page-names, header-appearance → header-on-a-phone: its first row holds "the ◑ Appearance button (third card)", its second "the five pages" | narrows | yes, "(third card)" | the waiting card, a minute before header-appearance |
| plugin-delivery (11-12) | plugin-delivery-choice → release-delivery, board-schema-at-update: both assume one release a machine, which only its B gives | narrows | no | the card waited on |
| graphql (11-14) | graphql → graphql-library: "It matters only if that card is B" | empties | yes, on its line | the card waited on; the other was dismissed by hand a minute later |
| release-pipeline (11-18) | release-run-on-github → release-main-judged-in-steps, whose B is "built once the release can run on GitHub" | read first | the condition, not the card | the waiting card, five minutes before the GitHub card |
| blueprints (11-20) | blueprint-home → blueprint-shape, whose C reads a blueprint from the installed release, which only home's A ships; blueprint-first, whose A became a repository of its own under home's B | narrows | no | the waiting card |
| settings-page (11-20) | settings-page-shape → settings-page-project-save: "If the Settings page may change a preference", which shape's A never does | empties | no | both other cards, then shape last |
| users-and-identity (11-21) | identity-provider-how-added ↔ group-card-who-decides: a note on the second answered the first | answers | no | the note went on the other card |
| boards-and-projects (11-23) | boards-per-project → projects-per-repository: "It matters only if boards-per-project is B" | empties | yes, in its first line | the waiting card, a minute before |
| dreaming (12-01) | dream-first-step → dream-experiments, not needed for now under its A or B; dream-applied-kinds, which governs nothing in the first two dreams under its B | empties, narrows | no | not answered; the owner asked which to read first |

The other 18 sets have none: reports-and-monitoring (its first card says "each can be approved
alone"), board-design, release-candidate's three follow-ups, the code review's three, GitHub
integration with history treatment, hosted PostgreSQL (its second card is "independently of" the
first), users-and-identity's first round and six later pairs, settings-page's second round,
cards-in-their-documents, the second blueprints pair, reports-landed-cost and the held words.

Every answered set was answered at one sitting: graphql in 1 minute, boards-and-projects in 1,
header-names in 1, settings-page in 2, plugin-delivery in 3, blueprints in 4, users-and-identity in 5,
release-pipeline in 7.

### Three of them, and the dreaming four

#### A card that said it was not needed under A

graphql-library asked which Rust library would serve GraphQL, and its line said it mattered only if
**graphql** was B. The owner answered graphql A at 11:17 and dismissed graphql-library by hand at
11:18, with no note. The card had already said what that click did, but only the owner could make
it. Nothing on the dismissed card records why.

#### A note on one card that answered another

identity-provider-how-added (how a sign-in provider is added) and group-card-who-decides (whose
answer settles a card a group owns) were posted in the same minute. The owner approved the second
with A. Three minutes later they rejected it with a note about signing in, which was the first
card's subject, and two minutes after that they answered the first card B. The agent first took the
note as replacing the first card, then corrected that, and asked the second card again as
group-answer-settles, "as authorization alone". Neither card had said whether the two touched.
The owner worked it out alone, and the cost was a rejection, an agent line and its correction, and
one card asked twice.

#### A recommendation that waited on the next card

release-main-judged-in-steps recommended its B "built once the release can run on GitHub". That run
is what release-run-on-github, two cards further down, asks about. The owner answered in the
document's order. They rejected the first card at 12:49 with a note on how often a run on GitHub
could start, then approved the GitHub run at 12:54. The interval from that note was then filed as a
task under the GitHub run (`tools/release-hosted-clock`). The owner had to work out alone that the
first card depended on one they had not read yet.

#### The dreaming four

The queue (`just symphony-cli triage queue`) listed dream-trigger, dream-applied-kinds,
dream-experiments and dream-first-step, in the document's order. The one to read first was the last.
Its A or B makes dream-experiments unnecessary for now, and its B leaves dream-applied-kinds nothing
to govern in the first two dreams; its C keeps all three live. No card said so, and the owner asked.

### Posted in turn

A follow-up decision is usually posted only after the card it follows is answered, and its first
lines say so. 27 of the 150 cards do this:

- "Follows X, where you chose B": sign-in-service-shipped, notice-program-shipped;
- "a question X leaves open", or "you decided": the two held-on-document cards, held-ask,
  held-callout-block-twice, verdict-note-reach;
- "from your note on X", or "your B on X": public-name-where-declared, person-profile-where,
  notice-sender, blueprint-following, blueprint-in-project, settings-board-store, task-cost-after-time,
  timeline-running-words-contrast, consumer-contract-versioning, contract-tool-route;
- "as X said it would be", or "you approved": the four GitHub landing cards, settings-agent-off;
- the release candidate's three cards, "from the review of the design you approved";
  reports-small-choices, "after reports-ci-runs was approved"; settings-who-changes, the question
  the settings concept left.

Each level costs a round trip. The four GitHub landing cards were posted one at a time, from 20:06
one evening to 08:15 the next morning, each once the one before had been answered and tried.

Posting in turn has failures of its own:

- **A follow-up an earlier answer already decides.** Of the release candidate's three follow-ups,
  the owner answered that two should have been auto-approved, since the card they followed already
  decided them. `review/decided-is-not-asked` covers that case.
- **A card that waits on a choice no card asks yet.** blueprint-in-project asked how a project
  records its blueprint, which depends on whether a project may hold several boards. That choice was
  in no card. The owner rejected the card until it was decided. boards-per-project was then filed in
  another document as a task of its own, answered three days later, and the first question was asked
  again as blueprint-record.

The contract breakdown of 2026-11-13 posted five cards that followed
**consumer-contract-versioning**. Its review, 18 minutes later, found two of them to be one choice,
two already decided by that card and one able to wait, and left one card (git history; the five are
no longer in the documents).

## 2. What a dependency is

### The kinds seen

| kind | what the answer does to the waiting card | seen in | what happens today |
|---|---|---|---|
| read first | changes none of its options, but it can only be understood after the other | release-pipeline | nothing |
| narrows | takes away or changes some of its options | header-names, plugin-delivery, blueprints, dreaming | an agent's line after the answer; a new card naming it in *Replaces:* once its options change |
| answers | answers it | users-and-identity, by a note; two release candidate cards, by an earlier answer | auto-approved (`[a]`) with the answer as its basis (`review/auto-approve-what-is-decided`) |
| empties | means it is no longer needed | graphql, settings-page, boards-and-projects, dreaming | the owner's ⊘ Dismiss, by hand |

### What already exists

- **`*Replaces:* SLUG`**: a newer card names an older one in the same document. The tidy, and every
  post in the app, dismisses the older card while it still asks, with a dated
  `agent · dismissed — superseded by **x**` line (`register::supersede`). It is the one way a card
  acts on another. 3 of the 11 replacement lines in the cards are written in its marks; 8 write
  "Replaces:" as plain words, which no tool reads and the page does not link.
- **`decision:NAME`**: a task blocked on a card. The queue counts such tasks in its "gates" line.
- **`*After:* SLUG`, `*Depends:* SLUG`** on a waiting card's own line, and **`*Blocks:* SLUG`,
  `*Gates:* SLUG`** on the card waited on (`crates/symphony/src/triage.rs`). The queue counts the
  cards waiting on each card and ranks design cards by that count, "gates N cards". The app's queue
  sorts by posted time, oldest first, and takes the document folders in turn (`postpone::mixed`), so
  it keeps that rank among cards posted in the same minute. No document says this, no card uses it,
  and only `crates/symphony/tests/after_worktrees.rs` writes such a line. Written as
  `*After:* dream-first-step.` on the other three dreaming cards in a scratch copy, it puts
  dream-first-step first with "gates 3 cards", and `just symphony-status --lint` passes.

### The forms

- **A line on the waiting card.** `*After:* SLUG.` uses the marker the queue already reads, and the
  answer that matters is written in words wherever an answer does more than set the order: "It
  matters only if **graphql** is B." The writer adds one line to each waiting card, once, when
  posting, and the card waited on says nothing. It fits all nine sets, including header-on-a-phone,
  which waits on two (`*After:* header-page-names, header-appearance.`). The slug ends before a
  period or a comma, since the queue reads a run of words as slugs, and it is never bold, which the
  queue does not read.
- **Sub-cards under a parent.** A parent card names its sub-cards, and the queue and the page draw
  them as one group. Each sub-card still sits where it decides, since the owner refused cards
  gathered away from that place (**cards-in-any-document**), so the group exists only in the queue.
  This needs a new structure for the register's reader, the queue and the page. The writer must make
  every pair a parent and a child, though release-pipeline's pair is only a reading order between
  equals and header-on-a-phone waits on two cards.
- **In turn.** The card waited on is posted alone, and the rest once it is answered, as 27 cards
  already were. There is nothing to write, but each level costs a round trip. A whole set waits on
  its first card even when the owner would have answered all of it at one sitting, as they did in
  each of the 8 answered sets.
- **One card holding both** is not offered: `RULES.md` `docs/one-decision-per-card`, and the owner's
  note on **consumer-contract-versioning**, refuse it. **live-board-schema-moves** is the one card
  that held two choices on purpose, because the order of two schema moves was part of one decision.

- [a] **card-dependency-form** — When cards posted together depend on one another, nothing on them says so, and the queue lists them in their document's order. This decides how a card says it waits on another. A: a line on the waiting card, `*After:* SLUG.`, which the queue already reads to list the other card first, and in words which answer of that card does what to it. B: sub-cards: a parent card names its sub-cards, and the queue and the page draw them as one group, each still written where it decides; built. C: nothing new: such cards are never posted together; the first is posted alone, and the rest once it is answered. Recommended: A. Approve and say A, B or C in the note, or comment. [[analysis/card-dependencies#The forms]]
  [2026-12-01 09:49] agent — Posted for the board task `docs/card-dependencies`. Your ask, on the dreaming cards: "which of the dream tasks should I read first? Are they in order in the queue? Is there a decision that depends on another one", then "(and maybe this is something that could be missing from the decision queue system, a dependency layer between decisions where one decision could invalida another, so it's like subdecisions)".

    **How often.** Of 27 sets of cards posted together here, 9 hold a card that waits on another. Only 3 said so, and in 5 of the 8 answered sets you answered the waiting card first.

    **What each costs.**
    - **A** is one line on each waiting card, written once when posting. It fits all nine sets, including a card that waits on two. Nothing is built, since the queue reads the line today.
    - **B** is the "subdecisions" you named. It is a new structure in the register, the queue and the page, and every pair must be a parent and a child. Two of the nine are not: one is only a reading order between equals, and one card waits on two.
    - **C** builds and writes nothing, and 27 cards were already posted this way. Each level costs a round trip, and a set you would answer at one sitting (each of the 8 answered sets took 7 minutes or less) waits on its first card.

    **Why A.** It answers "which first" at no cost. It keeps each card where it decides, and it says in words what an answer does, which a group drawn in the queue cannot.

    **Earlier verdicts checked.** Your note on **consumer-contract-versioning**, "Those are separate decisions", and `docs/one-decision-per-card` refuse one card holding both; no option here does that. Your rejection of **cards-in-any-document**, "Ideally, decisions are at the place where they “decide” not at the bottom", keeps each card where it decides, which all three options keep. B draws a group in the queue alone for that reason. No card decides how cards posted together say their order.
  [2026-12-01 09:55] agent · auto-approved — A: your own words decide it, so it is not asked. On **card-dependency-first-step** you approved "A", whose A is "a rule in REVIEW.md that cards posted together say it with `*After:* SLUG.` on the waiting card [...] no code". That is this card's A, and its B (sub-cards, built) or its C (no line at all) would change that choice.

## 3. What the queue and the page do with it

### Order, and a waiting card shown

- **Order.** The queue already lists first the card that others name in `*After:*`, with "gates N
  cards" on its row. A waiting card's row reads "design call" as any other does.
- **Its limits.** The app's queue sorts by posted time first, so the order holds only among cards
  posted in the same minute. A waiting card posted before the card it names still comes first, which
  is never the case for cards posted together. A slug that names no card is not refused, and the
  page links a slug after `*Replaces:*` but not one after `*After:*`.
- **Shown as waiting.** A waiting card's row and its page could say "after **X**", linked, while X
  is unanswered, and the queue could put the card right after X, where today it takes the document
  folders in turn. That is a state of a few words, which `RULES.md` `code/pages-explain-nothing`
  allows.
- **Held back.** A waiting card could leave *Needs your decision* until X is answered, and come back
  with the line saying what the answer did to it. Every answered set here was answered at one
  sitting, so holding cards back adds a second visit for each level.

- [-] **card-dependency-queue** — Once a card says it waits on another, the queue can show that in three ways. A: order only, as the queue does today: the card waited on is listed first among the cards posted with it, "gates N cards", and a waiting card shows only its own *After:* line; nothing built. B: as A, and a waiting card's row and page say "after X", linked, while X is unanswered, and the queue lists it right after X; built. C: held back: a waiting card leaves Needs your decision until X is answered, and comes back with what the answer did to it; built. Recommended: A. Approve and say A, B or C in the note, or comment. *After:* card-dependency-form. [[analysis/card-dependencies#Order, and a waiting card shown]]
  [2026-12-01 09:49] agent — Posted for the board task `docs/card-dependencies`.

    **What each means for you.**
    - **A** answers "which first": the card others wait on comes first, and the line on a waiting card names the one before it. Cards of another folder can still come between the two, since the queue takes the folders in turn.
    - **B** keeps a set together in the queue and links the card it waits on. The queue and the page change, and a slug after *After:* gets linked as one after *Replaces:* is.
    - **C** never shows you a card whose question may disappear. You come back once for each level: each of the 8 answered sets here was answered at one sitting, within 7 minutes.

    **Why A.** It is what the queue already does, and order was what was missing on the dreaming cards. B is worth building once cards of different folders are seen coming between a set's cards.

    **Earlier verdicts checked.** **owner-asks-place** and **held-on-document-waits-where** decide what else the queue lists, not the order of its cards. The queue ranking cards by what each gates predates every card here; no card decides it.
  [2026-12-01 09:55] owner · rejected — needs design/images.
  [2026-12-01 10:00] agent — Replaced by **card-dependency-queue-pictures**: the same choice, drawn. The queue and a waiting card's page under each option, wide and on a phone.

- [-] **card-dependency-queue-pictures** — The same choice, drawn: how the queue and a card's page show a card that waits on another. The pictures show the three dreaming cards that wait on dream-first-step, beside two cards from another folder. A: order only, as the queue does today: dream-first-step comes first ("gates 3 cards"), the waiting cards follow in their turn with another folder's card between them, and a waiting card's page shows its own "After: dream-first-step." line; nothing built. B: as A, but the waiting cards come right after dream-first-step, each with a linked "after dream-first-step" mark in the queue and on its page; built. C: held back: the waiting cards leave the queue until dream-first-step is answered, its row says "3 cards wait on it", and each waiting card's page says "waits on dream-first-step"; built. Recommended: A. Approve and say A, B or C in the note, or comment. *Replaces:* card-dependency-queue. [[analysis/card-dependencies#Order, and a waiting card shown]]
  [2026-12-01 10:00] agent — Posted for the board task `docs/card-dependencies`, with the pictures your rejection of **card-dependency-queue** asked for: "needs design/images." Drawn by hand on this machine's queue and the dreaming page, nothing built. The two product cards are made up, to show another folder's cards. The queue under each option, wide: ![The queue under A](card-dependencies/queue-a-wide.webp) ![The queue under B](card-dependencies/queue-b-wide.webp) ![The queue under C](card-dependencies/queue-c-wide.webp)

    **A, order only.** In the queue, dream-first-step is second and the cards waiting on it come after a product card. On its page, a waiting card shows its own line.

    **B, kept together and marked.** The three waiting cards come right after dream-first-step, each marked "after dream-first-step", and the same mark on the page links to it.

    **C, held back.** The queue holds dream-first-step alone of the four, with "3 cards wait on it", and a waiting card's page says it waits.

    **What each means for you.**
    - **A** answers "which first", and the line on a waiting card names the card before it. Another folder's cards can come between the two, since the queue takes the folders in turn.
    - **B** keeps a set together and shows each waiting card's link to the first. The queue and the page change.
    - **C** never shows you a card whose question may disappear, but you come back once for each level. Each of the 8 answered sets here was answered at one sitting, within 7 minutes.

    **Why A.** It is what the queue already does, and order was what was missing on the dreaming cards. B is worth building once cards of different folders are seen coming between a set's cards.

    **Earlier verdicts checked.** Your rejection of **card-dependency-queue** asked for pictures and chose nothing. **owner-asks-place** and **held-on-document-waits-where** decide what else the queue lists, not the order of its cards. No card decides it.
  [2026-12-01 10:00] agent — On a phone, and a waiting card's page, under each option:

    **A.** ![Option A's queue on a phone](card-dependencies/queue-a-phone.webp) ![Option A's waiting card on its page](card-dependencies/page-a-wide.webp) ![Option A's waiting card on a phone](card-dependencies/page-a-phone.webp)

    **B.** ![Option B's queue on a phone](card-dependencies/queue-b-phone.webp) ![Option B's waiting card on its page](card-dependencies/page-b-wide.webp) ![Option B's waiting card on a phone](card-dependencies/page-b-phone.webp)

    **C.** ![Option C's queue on a phone](card-dependencies/queue-c-phone.webp) ![Option C's waiting card on its page](card-dependencies/page-c-wide.webp) ![Option C's waiting card on a phone](card-dependencies/page-c-phone.webp)
  [2026-12-01 10:04] owner · rejected — Neither. I would like to see a version where it lists the "root" cards, but then has each decision that depends on it under it with some "return like arrow" pointing to.
  [2026-12-01 10:08] agent — Replaced by **card-dependency-queue-tree**: your version, drawn. The cards others wait on are listed in their turn, and each card that waits on one sits under it behind a ↳ arrow. A card that waits on two, and a chain of three, are drawn too.

- [-] **card-dependency-queue-tree** — The queue as you described it. The cards that others wait on (the roots) are listed in their turn. Each card that waits on a root sits right under it, indented behind a ↳ arrow pointing up to it, whatever its folder or the time it was posted, and a chain indents once more for each level. A card that waits on two roots sits under the later one, with a linked "also after" mark naming the other. The numbers count the roots, and Waiting on you counts every card. Built: the queue's order and its rows change, and the page and the board do not. Is this the design? Approve, or comment with what to change. *Replaces:* card-dependency-queue-pictures. [[analysis/card-dependencies#Order, and a waiting card shown]]
  [2026-12-01 10:08] agent — Posted for the board task `docs/card-dependencies`, from your rejection of **card-dependency-queue-pictures**: "Neither. I would like to see a version where it lists the "root" cards, but then has each decision that depends on it under it with some "return like arrow" pointing to." Drawn by hand on this machine's queue, nothing built. The two product cards beside the dreaming ones are made up.

    **The dreaming cards.** dream-first-step is a root in its turn, and the three cards that wait on it sit under it. The board card of another folder comes after the group, not between its cards. ![The dreaming cards under their root](card-dependencies/tree-dreaming-wide.webp) ![The dreaming cards under their root, on a phone](card-dependencies/tree-dreaming-phone.webp)

    **Two roots, and a chain of three.** header-on-a-phone waits on header-page-names and header-appearance. It sits under the second, marked "also after header-page-names". boards-per-project, then projects-per-repository under it, then blueprint-record under that, each one step further in. ![A card under two roots, and a chain of three](card-dependencies/tree-two-roots-and-chain-wide.webp) ![A card under two roots, and a chain of three, on a phone](card-dependencies/tree-two-roots-and-chain-phone.webp)

    **What it does.**
    - **Which first** reads at a glance: a root is above the cards that wait on it, wherever they come from.
    - **When a root is answered**, the cards under it move up. Each is dismissed if the answer made it unnecessary, as you approved on **card-dependency-not-needed**, or it becomes a root in its own turn.
    - **Later** on a root takes the cards under it along.
    - **A folder chip** shows a waiting card of that folder whose root is in another folder as a root of its own, with an "after" mark naming that root.

    **What it costs.** A change to the queue's order (`postpone::mixed`) and its row, read from the `*After:*` line that **card-dependency-form** chose. Nothing on the page or the board changes. The writing you approved on **card-dependency-first-step** comes first, and this is built after it.

    **Earlier verdicts checked.** Your note on **card-dependency-queue-pictures** gives the shape, and this card asks only whether the drawing is it. **owner-asks-place** and **held-on-document-waits-where** decide what else the queue lists, not the order of its cards.
  [2026-12-01 10:32] owner · rejected — the idea is right, the design is terrible. redo.
  [2026-12-01 10:36] agent — Understood: the tree stays, the drawing goes. It is being designed again as the board task docs/card-dependency-queue-tree-redesign: at least three different directions from the real queue, wide, phone and dark, with a waiting card visibly under and tied to its root instead of a full row pushed right. A replacement card follows here.
  [2026-12-01 11:16] agent — Replaced by **card-dependency-queue-tree-2**: three drawings of the same idea, each from the queue's own client, wide and on a phone, with A recommended.

- [r] **card-dependency-queue-tree-2** — Which drawing of the queue's tree: the cards others wait on (the roots) in their turn, each with the cards that wait on it under it. In all three, a waiting card is its title alone, with no rank and no Later, since Later on its root takes it along. A: branches: a line leaves the root's rank and ends in an arrow at each card waiting on it. B: folded: one row a root, whose "3 waiting" button beside Later opens what waits on it. C: held together: a root and what waits on it share one box, and each waiting card's arrow turns back up to it. Recommended: A. Approve and say A, B or C in the note, or comment. *Replaces:* card-dependency-queue-tree. [[analysis/card-dependencies#Order, and a waiting card shown]]
  [2026-12-01 11:16] agent — Posted for the board task `docs/card-dependency-queue-tree-redesign`, from your rejection of **card-dependency-queue-tree**: "the idea is right, the design is terrible. redo." The idea stays as you gave it, and this card asks only the drawing. Each picture is the queue's own client with the tree drawn in it by a scratch build, on a project holding the real cards' text; none of that build lands. The dreaming pictures add a root with one waiting card, the common case.

    **The three, on the dreaming cards.** ![Branches, A](card-dependencies/tree2-a-dreaming-wide.webp) ![Folded, B](card-dependencies/tree2-b-dreaming-closed-wide.webp) ![Held together, C](card-dependencies/tree2-c-dreaming-wide.webp)

    **What the rejected drawing got wrong.** A waiting card was a full row pushed right, with its own Later, so a group of four was four rows and four buttons. Its arrow was a glyph that pointed at nothing, and "gates 3 cards" was grey text.

    **In all three.** A waiting card shows its document only when it is not its root's, and has no Later, since it cannot move from under its root. A root's rank is filled where its grey line said "gates 3 cards". Two roots that one card waits on are listed together: under A that card takes a line from each, under B it is under both, and under C the two share its box. A chain steps in once a level.

    **What each means for you.**
    - **A** shows every waiting card at once, each tied to its root by a line, and the queue stays one list.
    - **B** is the shortest queue: one row a root, and what waits on it one press away.
    - **C** makes each group one block, at the cost of a box and a band more on the page.

    **Why A.** It is your description drawn: the root, the cards that wait on it under it, and an arrow from one to each of the others. It hides nothing, draws nothing twice and adds no box or button. B puts away what you asked to see under the root, and C adds borders where the queue should get calmer.

    **What it costs.** Any of the three: the queue sends each card's `*After:*` line, and its order and its rows change. The page and the board do not. It is built after the writing you approved on **card-dependency-first-step**.

    **Earlier verdicts checked.** Your note on **card-dependency-queue-pictures** gives the shape, and your rejection of **card-dependency-queue-tree** keeps it, so no option changes it. **card-dependency-form** chose the `*After:*` line the tree is read from, and **card-dependency-not-needed** what happens to a waiting card once its root is answered; neither decides the drawing.
  [2026-12-01 11:16] agent — B open, then a card under two roots beside a chain of three, under each:

    **B, open.** ![The dreaming cards, folded open](card-dependencies/tree2-b-dreaming-open-wide.webp)

    **Two roots, and a chain of three.** header-on-a-phone waits on the two header cards, and blueprint-record on projects-per-repository, which waits on boards-per-project. ![A card under two roots and a chain of three, in branches](card-dependencies/tree2-a-two-roots-and-chain-wide.webp) ![A card under two roots and a chain of three, folded open](card-dependencies/tree2-b-two-roots-and-chain-open-wide.webp) ![A card under two roots and a chain of three, held together](card-dependencies/tree2-c-two-roots-and-chain-wide.webp)
  [2026-12-01 11:16] agent — On a phone, and A in dark:

    **A.** ![The dreaming cards under their roots, A, on a phone](card-dependencies/tree2-a-dreaming-phone.webp) ![A card under two roots, and a chain of three, A, on a phone](card-dependencies/tree2-a-two-roots-and-chain-phone.webp)

    **A in dark.** ![The dreaming cards under their roots, A, in dark](card-dependencies/tree2-a-dreaming-dark-wide.webp) ![A card under two roots, and a chain of three, A, in dark](card-dependencies/tree2-a-two-roots-and-chain-dark-wide.webp) ![The dreaming cards under their roots, A, in dark on a phone](card-dependencies/tree2-a-dreaming-dark-phone.webp) ![A card under two roots, and a chain of three, A, in dark on a phone](card-dependencies/tree2-a-two-roots-and-chain-dark-phone.webp)

    **B.** ![The dreaming cards folded, B, on a phone](card-dependencies/tree2-b-dreaming-closed-phone.webp) ![The dreaming cards open, B, on a phone](card-dependencies/tree2-b-dreaming-open-phone.webp) ![A card under two roots, and a chain of three, open, B, on a phone](card-dependencies/tree2-b-two-roots-and-chain-open-phone.webp)

    **C.** ![The dreaming cards held together, C, on a phone](card-dependencies/tree2-c-dreaming-phone.webp) ![A card under two roots, and a chain of three, C, on a phone](card-dependencies/tree2-c-two-roots-and-chain-phone.webp)
  [2026-12-01 11:48] owner · approved — A
  [2026-12-01 12:13] agent — A, branches: filed as the board task app/review-queue-tree-of-waiting-cards, built to these pictures, with the edges read from each card's After line.
  [2026-12-01 16:39] agent · resolved

### When the card waited on is answered

The agent that records the answer (the chat callback, or `apply-review`) reads the cards that name
the answered card in `*After:*`. It writes a dated line on each one the answer changed, naming the
card and quoting the answer. An answer never changes another card's verdict without such a line.

- **It answers the waiting card**: the waiting card is auto-approved (`[a]`), with the answer quoted
  as its basis, as `review/auto-approve-what-is-decided` already says. Any verdict of the owner's
  overrides it.
- **It narrows it**: one option left is the case above. Otherwise a new card with the options left
  names the waiting card in `*Replaces:*`, and the tidy dismisses the old one as superseded. Both
  exist today.
- **It empties it**: the agent recording the answer dismisses the card (`[~]`). Its dated line
  quotes the answer and names the card it waited on, and it is written only when the card's own
  line said beforehand which answer does that. Any word of the owner's on the card reopens it
  ([its card](#card-dependency-not-needed)). Today the card waits for the owner's ⊘ Dismiss, as
  graphql-library did. A tool reading the letter alone is not used: of the 99 approvals on cards
  that offer letters here, 12 do not begin with the letter, such as "We will move to B in the
  future. Just not yet.", which meant not B for now.
- **It sets the order only**: nothing is written.

- [r] **card-dependency-not-needed** — When your answer on one card makes another card unnecessary, that card today waits for your ⊘ Dismiss, as graphql-library did a minute after you answered graphql. This decides who takes it off. A: as today: the agent recording your answer writes a line on it saying it is no longer needed and why, and you dismiss it. B: that agent dismisses it, with a dated line quoting your answer and naming the card it waited on, but only when its own line said, before you answered, which answer makes it unnecessary; any word of yours on it reopens it. C: the Symphony dismisses it at the next tidy when your answer's letter is not the one the card names. Recommended: B. Approve and say A, B or C in the note, or comment. *After:* card-dependency-form. [[analysis/card-dependencies#When the card waited on is answered]]
  [2026-12-01 09:49] agent — Posted for the board task `docs/card-dependencies`.

    **What each means for you.**
    - **A** is one click a card, and the card stays waiting until you give it.
    - **B** takes the card off with your own answer as its basis, written on it, and only on a condition you saw before you answered. The card stays in the register, marked dismissed, and your comment brings it back.
    - **C** does the same with no agent, but it reads your letter alone. 12 of the 99 approvals here on cards with letters do not begin with one. "We will move to B in the future. Just not yet." meant not B for now, and C would read it as B.

    **Why B.** Your notes on the release candidate's cards asked that a card another answer settles not be put to you. B extends that to a card another answer empties, and never on an agent's own judgement: only on what the card said before you answered.

    **Earlier verdicts checked.** On **release-main-while-candidate-open** you wrote "this should had been auto approve/triaged, its basically what was decided in the other card", and on **release-candidate-name** "should also had been auto approved". Those decide a card another answer settles, which is auto-approved (`review/auto-approve-what-is-decided`), and this card does not ask it. They do not say what happens to a card that an answer makes unnecessary. Your dismissal of **graphql-library** carried no words.
  [2026-12-01 09:55] owner · approved — B
  [2026-12-01 10:00] agent — Recorded: B. When an answer makes a card unnecessary, the agent recording that answer dismisses the card (`[~]`). Its dated line quotes your answer and names the card it waited on, and it is written only when the card's own line said beforehand which answer does that. A word of yours on the card reopens it. REVIEW.md's `[~]` row gains that case, and the steps that record verdicts (`apply-review`, `chat-doc`) say it. With **card-dependency-first-step** answered A, that writing can be filed now. Nothing in it waits on how the queue shows a waiting card.
  [2026-12-01 16:39] agent · resolved

## 4. What it must not become

- **A second task system.** A dependency is one line of a card's text, read where the card is read.
  The board holds no record, state or edge for it. A task that waits on a card already says so with
  `decision:NAME`.
- **A way for an agent to answer a card the owner did not.** Only the owner's own answer acts on a
  waiting card, through rules that exist today: auto-approval quoting it, a replacement card the
  owner answers, or (under **card-dependency-not-needed**) a dismissal on the condition the card
  stated beforehand. No agent ever picks a letter.
- **A graph kept by hand, and wrong.** The line goes on the waiting card alone, written once when
  posting, and never kept up afterwards. `*Blocks:*` on the card waited on says the same thing from
  the other end and would drift, so the rule writes only `*After:*`. A wrong line costs order alone.
  The drift is real: 8 of the 11 replacement lines here are plain words that no tool reads.
- **Cycles.** Two cards each naming the other each gate one, so neither moves and nothing loops. If
  each must be read first, they are one decision. If neither must, neither line is written.
- **A card in another document.** The queue reads `*After:*` across documents, but the app's order
  holds only for cards posted in the same minute. A card never waits on a choice that no card asks
  yet: blueprint-in-project did, and was rejected until the other choice was carded and answered.
  The rule is to post the other card first, or hold this one until then.
- **A card whose parent is reopened.** A new answer on the card waited on goes through the same
  reading of its waiting cards. A card dismissed or auto-approved under the old answer is asked
  again as a new card naming it, never reopened in place.

## 5. A smallest first step

The smallest thing that answers "which first" is writing alone:

- **The rule**, in [REVIEW](../REVIEW.md#writing-a-card): cards posted together that depend on one
  another say it on the waiting card, `*After:* SLUG.`, with the answer that matters in words where
  one does more than set the order. A card never waits on a choice no card asks yet.
- **What the queue already does with the line**, written there too. Until now only its code said it.
- **What an answer does to a waiting card**, in the agent's steps where verdicts are recorded (the
  shipped `apply-review` and `chat-doc` skills), as **card-dependency-not-needed** settles it.
- **Then judged.** If a misspelt slug or a forgotten line is seen to cost the owner a wrong order,
  the lint is given the line; if a set's cards are seen split up in the queue, its order is built.

- [r] **card-dependency-first-step** — What is done first about cards that wait on one another. A: writing only: a rule in REVIEW.md that cards posted together say it with `*After:* SLUG.` on the waiting card, what the queue already does with that line, and the steps that record verdicts saying what an answer does to a waiting card; no code. B: A, and `just symphony-status --lint` refuses an *After:* naming no card, and a "Replaces:" or "After:" written without the marks the tools read. C: A, and everything the other three cards chose built at once. Recommended: A. Approve and say A, B or C in the note, or comment. *After:* card-dependency-form, card-dependency-queue, card-dependency-not-needed. [[analysis/card-dependencies#5. A smallest first step]]
  [2026-12-01 09:49] agent — Posted for the board task `docs/card-dependencies`.

    **What each costs.** A is a few paragraphs in one document and two skills, and the line costs a writer one sentence for each waiting card. B adds a check to the docs lint, with its tests. C is A plus whatever the queue and dismissal cards chose that is built (a mark in the queue and on the page, a held group, a dismissal at tidy).

    **Why A.** The dreaming cards needed an order and nothing more, and the queue already reads one. B guards against a slip that has cost nothing so far: the 8 replacement lines in plain words all named a card that was already answered, so no tool had anything to do with them. It is worth adding once a misspelt *After:* is seen to put cards out of order (`RULES.md` `only-codify-what-was-infringed`).

    **Earlier verdicts checked.** No card decides how cards say their order or what is built for it.
  [2026-12-01 09:53] owner · approved — A
  [2026-12-01 09:55] agent — Recorded: A, writing only. The rule it writes is the `*After:* SLUG.` line on the waiting card, which is the A of **card-dependency-form**, so that card is auto-approved A on your answer here; a word of yours there overrides it. **card-dependency-queue** and **card-dependency-not-needed** stay open: A writes what the queue does today, and the steps for an answer write whichever of that card's options you choose. The writing is filed once **card-dependency-not-needed** is answered.
  [2026-12-01 10:12] agent — Since that line: **card-dependency-not-needed** is answered B, and the queue's design is now **card-dependency-queue-tree**, the version you described. The writing is filed now. It covers the `*After:*` line, B's dismissal and what the queue does today. The tree is built after it if you approve that card.
  [2026-12-01 16:39] agent · resolved
