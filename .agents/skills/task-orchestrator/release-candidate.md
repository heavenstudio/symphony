---
title: Release candidate {DATE} after {N} counted tasks
---

This is `release-candidate/{DATE}`. The count opened at {PREV}, and runs from
{FIRST} to {LAST}.

Cut the task's candidate branch from the default branch. Keep that base while
stabilizing the candidate, without merging new default-branch work into it.
Run the project's full release verification on the candidate under the
project's release rules. Post the candidate commit and what failed before
fixing anything.

Fix small, clear defects or demonstrably stale expectations on the candidate.
File larger issues as separate tasks, name them here, and identify which must
be resolved before the candidate is viable. Carry the necessary fixes onto the
candidate and rerun verification there. Record what is still red.

Use the project's normal review and landing procedure to deliver the fixes
back to the default branch. Keep the verified candidate branch at its verified
tip, separate from any integration branch the project requires for delivery.
Filing this task does not authorize publication or supersede the project's
release, verification, or delivery rules.
