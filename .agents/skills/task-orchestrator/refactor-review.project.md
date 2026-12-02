---
link: docs/workflow/analysis/dreaming.md#The refactor review
---

**This repository.** Read docs/workflow/analysis/dreaming.md "The refactor review" and "What
neither touches" first, and the last dream's report under docs/history/dreams/: a finding there of
one fact kept in two places is the kind of thing to look for. The source is the Rust and
TypeScript files (`git diff --stat COMMIT..TIP -- '*.rs' '*.ts' '*.tsx'`), leaving out the client's
built distribution (apps/symphony-server/client/public); the guides are AGENTS.md, the package
guides it names and RULES.md, whole. An open experiment is left alone. The report gets an index
line where the docs audit asks for one.

**Gates.** The tests of each crate and package a slice touches, green and recorded at the tip;
`just lint-rs`; `just docs-check`; `just size-check`. Never `just verify`. Merge main once before
review; no distribution committed; no raw File lock outside sys/file_lock.rs.
