---
title: A refactor review: the code the last {N} tasks closed landed
---

**What and why.** A refactor review, filed by the land that reached its count (`[dreams]
refactor_every`): it reads the code the default branch gained since the last one ({PREV}) and
refactors it, changing nothing anything does. {N} tasks agents worked have closed since, from
{FIRST} to {LAST}, counted as a dream counts them (`dream.md`, its template). It is staffed as
any ready task.

**The window.** From the commit the last review's report names as the one it read to
(docs/history/refactor-reviews/, named by its date; before a project's first, the code the window's
tasks changed) to the default branch's tip when you start, which you name.

**Do.** One agent, by parent feature delivery: slices with no reviewer of their own, the parent
reviewed and landed once.
- **Read** every source file changed in the window, leaving out what a generator makes, whole where
  the change is large, with the guides of the packages it touches and the project's rules.
- **Rank** what you find by what each costs a reader or the next change: one fact in two places, a
  rule copied where one function should hold it, a module that outgrew its name, dead code, a test
  helper duplicated across targets, a function whose parameters say it does two things.
- **Carry out** the small ones as slices of this branch, each with its tests green. A refactor
  changes nothing anything does: no output, wire value, page, thread line, setting or public item a
  consumer calls changes, and every test stays as it is (a test moves with its code; none is
  loosened, removed or rewritten to pass).
- **File** each larger one as a task, ready, by the create-task skill: what it gathers or splits,
  the files, why it costs what it costs today, and the tests that prove nothing changed.
- **Write** docs/history/refactor-reviews/{DATE}.md: the window and the commit you read to, each
  finding ranked, which were carried out here and which filed with their slugs, what you looked at
  and left, and what the review cost (`just tasks show refactor-review/{DATE}`).

**Not to build.** No behaviour change, however small: a defect you find is a task of its own, named
on the thread, not fixed here. No budget, cap or check raised. A file an open task holds is named
on the thread, and its refactor filed, not carried out.

**Acceptance.** The report lands with the commit it read to; every finding is carried out here or
filed; the diff changes no behaviour, by its tests unchanged and green.

**Communication.** Milestones only, `--to @orchestrator`: the ranked findings before carrying any
out, then the ready tip with the list and what it cost.
