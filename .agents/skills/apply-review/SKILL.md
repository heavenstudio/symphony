---
name: apply-review
description: Apply the owner's review verdicts to the design docs. Use after the owner has reviewed in the Symphony (`just symphony`) — answers every open note on a card, turns rejections into new proposal cards, and rewrites documents that disagree with a verdict under the project's workflow. Trigger on "apply my review", "I made decisions", "I left comments", or /apply-review.
---
<!-- symphony-stamp: c6b90aae47d0b715 files=SKILL.md,rewrite-brief.md -->

# Apply the owner's review

The owner reviews in the Symphony, and only the owner decides the design direction. Read the
project's review conventions and locate its decision register first; paths below use the usual
`docs/DECISIONS.md`. Follow local permissions, staffing, validation and landing rules.

While the owner is reviewing live, connect as the chat-doc skill describes and answer each event
as it arrives, as step 3 answers a note; a chat message (💬 Send) is conversation, never a
verdict.

1. **Tidy, then read the verdicts.** `just symphony-status --tidy` marks plain approvals resolved
   and regroups the register (under pull-request delivery it and step 3's replies keep their
   changes as saves, and a document's own change waits for a task's worktree: the chat-doc
   skill's Answer). Then `just symphony-status --open` and `--json`, which names each
   card's file and line. Read each open card in its document, with the prose around it: a card
   sits where the thing it decides is said, and the register holds only cards whose subject no
   document says.
2. **List every owner note or callout with no agent reply after it, whatever the card's
   verdict**: the `--open` list and each card's `unanswered` field in `--json`. An approval with a
   comment is an instruction, not a sign-off: a change request for the documents in step 5.
3. **Answer every open item** with one dated line under the card,
   `just symphony-reply PATH SLUG "<reply>" --as HANDLE`, or on an owner callout
   `just symphony-reply PATH L<line> "<answer>" --as HANDLE` (`<line>` from `PATH:LINE` in
   `--open`). History is append-only: never edit the owner's words or marker, an earlier line, or
   a hidden `review:unseen-owner` comment. Plain words; explain jargon the owner asked about. A
   reply may use markdown links and pictures, a picture committed beside its document under
   `docs/`, never in the ignored `artifacts/` folder or an owner's upload, which
   `just symphony-cli docs-audit --check` refuses.

   Then read each card whose `*After:*` line names an answered card, and on each the answer
   changed write a dated line naming the answered card and quoting the answer: never change
   another card silently, nor the owner's verdict on it. On one still asking the owner, an
   answer that settles it auto-approves it by the project's command, the answer its basis; one
   that leaves some options is a new card with those, naming it in `*Replaces:*`; one that
   empties it dismisses it (`[~]`, its line `agent · dismissed — ` quoting the answer and naming
   the card waited on) only where its own line said so beforehand, else the line says so and the
   owner dismisses it. One that only sets the order needs nothing. Any word of the owner's on a card so
   closed reopens it. A changed answer is read the same way: a card the old one closed is asked
   again as a new card naming it, never reopened.
4. **Turn rejections into proposals, and only real choices into cards.**
   - Where a rejection or a note needs a replacement the owner did not fully write, add a new
     `[ ]` card at the left margin, a blank line above and below, directly under the paragraph or
     heading that says what it decides (the rejected card's place unless that is said elsewhere;
     on a register page, between `register:start` and `register:end`), never in a section at the
     document's end. Name the card it replaces or extends, and give it a name no other card has.
   - Where the owner's note already states the direction, make no card: apply it to the
     documents and say so in the reply. A card must ask for a real choice (a proposal they did
     not write, missing detail, pictures to judge). Where two verdicts conflict, a card asks; do
     not choose. Propose nothing beyond what the notes call for.
   - Never reopen an approved card with a question on it. What follows from the choice while the
     option chosen stays the one described (a correction, a name it implied, a cost or a trade it
     did not state) is a plain agent line on it, quoting the owner's words it rests on; the card
     stays resolved. Only a change that makes the option chosen another is a new card, linking it.
   - Before adding any card, check the owner's earlier verdicts. An approved card decides a later
     one only when its choice already answers what the later card asks, and each of the later
     card's other options would change that choice. An auto-approved card, or a line an agent
     recorded as answered, decides nothing. A decided card is not asked but recorded as answered
     on the card the owner approved, quoting their words.
   - A card that is asked opens with what changes for the owner in one or two plain sentences,
     before any option.
   - A card posted with one it waits on (whose answer could empty, narrow or answer it, or which
     it reads after) says in its own line `*After:* SLUG.`, the slugs never bold and ending with a
     period, and before it, in words, any answer of the other that makes it unnecessary. Never
     wait on a choice no card asks yet.
5. **Find the documents that disagree.** Start from the `[[FILE#Heading]]` links on rejected and
   noted cards, then search `docs/` for the rejected concepts. Data files, review records and
   `docs/analysis/` are evidence: list them as disagreeing, rewritten only if the owner asks.
6. **Rewrite the affected documents** by [rewrite-brief.md](rewrite-brief.md) and the project's
   instructions. Delegate, where the project permits it, disjoint file groups with their
   verdicts, each with an explicit scope, validation and commit boundary; card updates stay with
   the integrating session, in order.
7. **Integrate.** Fix any card's `[[FILE#Heading]]` link whose heading was renamed; check
   `just symphony-status --open` shows nothing but what waits on the owner and that word counts
   went down; skim each rewritten file for a pending proposal presented as decided. Run
   `just symphony-status --tidy`, then the project's document and link checks, and follow its
   review and landing process.
8. **Report to the owner**: the cards answered (comments on approved cards called out, with what
   each changed), the new cards waiting on them, each rewritten document's old and new length,
   contradictions found, and what still disagrees but was left alone, and why.
