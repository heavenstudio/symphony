# What Obsidian contributes to document navigation

**Open “Links to this document” in the reader to find the pages a change might affect.**
An owner reviewing *Reading a document* can expand the list to see that
[Concept review](../../workflow/REVIEW.md) and [Getting started](../../operations/GETTING_STARTED.md)
both cite it, then open the relevant source in the same checkout. This is the smallest adaptation
recommended here. It brings an answer the graph already knows beside the text, works without
an embedding index and loads on request. The browser test verifies that the list starts closed
without a graph read, opening and reopening it uses one read, and following a referring document
stays in the same checkout.
[Reading a document](../DOCUMENT.md) · [Browser test](../../../apps/symphony-web-tests/tests/browser/document_graph.rs) · [Obsidian backlinks](https://obsidian.md/help/plugins/backlinks)

## What a reader can do

| Reader's question | What Obsidian supplies | What Symphony has or would need |
| --- | --- | --- |
| **Who cites this page, and what did they say?** | Backlinks groups linked mentions by source note. A reader can expand individual occurrences, show the surrounding paragraph and display backlinks at the bottom of the note. [Backlinks](https://obsidian.md/help/plugins/backlinks) | The graph lists each referring document once. Two links from different sections of one source produce one edge. Its source and target routes establish **who cites** the page. Answering **what they said** needs the source section or block, the occurrence and its text. A target's heading or summary cannot supply that evidence. [Graph wire format](../../../crates/symphony-api/src/document_graph.rs) · [Resolver fixtures](../../../crates/symphony/src/docview/graph/tests.rs) |
| **Is this passage talking about the same thing?** | Unlinked mentions finds occurrences of a note's name or declared aliases. Selecting an alias suggestion writes an explicit destination with the alias as display text. [Aliases](https://obsidian.md/help/aliases) · [Unlinked mentions](https://obsidian.md/help/plugins/backlinks) | A wiki link resolves relative to its source first, then by matching route suffix in the reader's established order. A matching phrase in prose creates no edge. Similar documents come from embeddings. With names such as “Review” or “README”, a suggested text match would need a visible source passage and a way to disambiguate the intended document before proposing an edit. [Wiki resolver](../../../crates/symphony/src/render/links.rs) · [Indexing](../../operations/DOCUMENT_GRAPH.md) |
| **Can I check a reference without losing my place?** | Page preview can show the destination on hover in links, search and backlinks, with a configurable modifier key. [Page preview](https://obsidian.md/help/plugins/page-preview) | A decision card already has **show** beside a link to a heading. It opens a read-only excerpt of that destination section. Ordinary prose and graph links open the destination. An explicit section preview there would also be usable by touch and keyboard. It would need a checkout-scoped read and an unavailable-target state. [Card excerpts](../CARDS.md) · [Reader implementation](../../../apps/symphony-web/src/document-page.tsx) |
| **How far does this reference chain go?** | The global graph covers a vault. The local graph expands by hop count. Arrows show reference direction, and local controls can hide incoming, outgoing or neighbor-to-neighbor links. [Graph view](https://obsidian.md/help/plugins/graph) · [Direction controls](https://obsidian.md/changelog/2020-09-21-desktop-v0.9.0/) | Symphony starts in a collection. A selected page shows one hop across folders, with complete incoming and outgoing lists and a diagram capped at 24 neighbors. Selecting a neighbor continues the walk. A two-hop view could answer a recurring impact question, but the UI would need to identify intermediate pages and handle cycles, high-degree nodes and keyboard traversal. [Graph model](../../../apps/symphony-web/src/document-graph-view-model.ts) |
| **Can I return to a collection assembled for my work?** | A bookmark can reopen a graph or search. Bases saves filters, sorts and layouts in a YAML `.base` file or a Markdown code block. Each row represents a file and may expose editable properties. Canvas lets an author place and connect items on a persistent board. [Bookmarks](https://obsidian.md/help/plugins/bookmarks) · [Bases](https://obsidian.md/help/bases) · [Canvas](https://obsidian.md/help/plugins/canvas) | A selected graph document already has a shareable URL. The search and topic choice live in the view. If two reviewers repeatedly reconstruct the same selection, try a URL carrying a bounded filter before introducing saved files or editable properties. A hand-arranged reading trail would justify investigating Canvas export if someone needs to exchange it with another tool. [Graph navigation](../../../apps/symphony-web/src/document-graph.tsx) · [Bases syntax](https://obsidian.md/help/bases/syntax) |

## When a topic crosses a folder boundary

Obsidian lets a reader color graph groups by a search expression. Symphony's first measured index
grouped 158 documents into 21 topics, 12 of which had members in more than one directory.
The product analysis *Reports and monitoring* led to the workflow guide *Runs* with a cosine
similarity of 0.946. A reader can follow the design question to the operating details while
each document keeps its familiar address. Open Graph from Docs to see both. Starting from
Product limits the overview to that collection.
[Reports and monitoring](reports-and-monitoring.md) · [Runs](../../workflow/RUNS.md) · [Index and folder report](../../operations/DOCUMENT_GRAPH.md) · [Obsidian graph groups](https://obsidian.md/help/plugins/graph)

The same index grouped the phone header design and the rules for required task stamps under
**Home**. That title gives little guidance about where a contributor would look for either page
in the checkout. Before moving a file, look for evidence such as readers repeatedly searching
the wrong directory.
[Phone header](../../design/analysis/phone-header.md) · [Required task stamps](../../workflow/analysis/needed-stamps.md)

Obsidian's file explorer moves vault files, and its move command can update internal links
according to the vault setting. Symphony's old URL can recover a unique matching filename and
retain its fragment. Multiple matches prompt a choice. A rename changes the filename on which
recovery depends. A physical move can also change entrypoint visibility, relative links to
pictures and the folder used to rank waiting cards. A proposed move belongs in a reviewed Git
change listing the affected links, anchors, media and queue behavior. A generated topic can
provide the same cross-folder reading path immediately.
[File explorer](https://obsidian.md/help/plugins/file-explorer) · [Move command](https://obsidian.md/help/cli#move) · [Document routes](../DOCUMENT.md#states) · [Queue order](../QUEUE.md#order)

## What the public projects contain

Obsidian's releases repository identifies the desktop application as closed source. The help
pages above establish user-visible behavior. The following source files establish what is
available to study or reuse under each repository's own license.
[Releases repository](https://github.com/obsidianmd/obsidian-releases/blob/fa2b9bf417822eff7e89c658fa811624e6d88f54/README.md)

| Project | What its published source establishes |
| --- | --- |
| **obsidian-api** | MIT TypeScript declarations expose source-relative link resolution, resolved and unresolved counts, and rename operations. Their signatures describe a contract. The ranking, index maintenance and file rewriting run inside Obsidian. [Declarations](https://github.com/obsidianmd/obsidian-api/blob/3dd534d82a0bba0cc383657c95d83fa351646d72/obsidian.d.ts#L6458-L6518) · [License](https://github.com/obsidianmd/obsidian-api/blob/3dd534d82a0bba0cc383657c95d83fa351646d72/LICENSE.md) |
| **jsoncanvas** | MIT specification and sample for portable spatial documents. File nodes carry paths and optional subpaths, and authors can store coordinates, groups and labeled edges. Exporting one would require mapping served routes to portable file references and deciding which edges convey an author's intent. It supplies no Markdown reference discovery. [Specification](https://jsoncanvas.org/spec/1.0/) · [Sample](https://github.com/obsidianmd/jsoncanvas/blob/456f843cb293df4f4ab1763e22ccb46a80b307c8/sample.canvas) · [License](https://github.com/obsidianmd/jsoncanvas/blob/456f843cb293df4f4ab1763e22ccb46a80b307c8/LICENSE) |
| **obsidian-maps** | An actual MIT Bases view plugin. It registers a map with the host and renders geographic positions. The host provides the query results. It illustrates adding a view over existing records. A document relation graph has no geographic coordinates or need for its map renderer. [Registration](https://github.com/obsidianmd/obsidian-maps/blob/a5bf45604332d6d2ba55d5b58b693b1d8ef4b685/src/main.ts#L12) · [Map view](https://github.com/obsidianmd/obsidian-maps/blob/a5bf45604332d6d2ba55d5b58b693b1d8ef4b685/src/map-view.ts#L38) · [License](https://github.com/obsidianmd/obsidian-maps/blob/a5bf45604332d6d2ba55d5b58b693b1d8ef4b685/LICENSE) |
| **obsidian-skills** | MIT authoring examples for Bases and Canvas can help check an interchange example if one is requested. Evaluating a query or drawing the canvas still requires an application. [Examples](https://github.com/obsidianmd/obsidian-skills/tree/9c9560a870fd490b0e1a847f2c8401a50e2d931d/plugins/obsidian/skills) · [License](https://github.com/obsidianmd/obsidian-skills/blob/9c9560a870fd490b0e1a847f2c8401a50e2d931d/LICENSE) |

## Priorities and acceptance

1. **Referring documents in the reader.** Opening a document issues zero graph reads. Expanding
   the list shows a visible cross-folder source once, even if two headings link here. Its link
   opens in the selected checkout. A source found only in another checkout, an excluded file and
   a page related only by similarity each stay out. Empty results and a failed read have distinct
   states. The current graph response suffices for a first version. It contains the collection,
   so measure request size and latency on larger projects before making it an automatic read.
2. **Citing passages if readers still hunt through long sources.** Ask a reviewer to find the
   sentence that depends on a changed rule using the source list. If locating it is the sticking
   point, retain occurrence locations during the existing Markdown pass and fetch context on
   expansion. Acceptance would use two mentions in different sections, verify the words and
   source anchor for each, then edit one passage and ensure its old words disappear. A hidden
   file must disclose neither a snippet nor a count. Opening a passage leads to the native
   document. Its freshness checks govern saves, and the card's designated decider retains
   authority over the verdict. [Card authority](../CARDS.md) · [Document saves](../DOCUMENT.md#edges)
3. **Shared filtered views if reviewers repeat a search.** Have a second reviewer open the
   shared view and find the same visible results in the intended checkout. A removed document
   drops out and opening the link changes no Markdown or verdict. Decide whether the saved
   query deserves a project file only after this can be shown with a recurring review question.

This comparison draws on the reader, graph endpoint, index code and fixtures, along with
published Obsidian documentation and repository source. The reader exposes authored
references, and the first measured index supplied the cross-directory examples above.
Neither establishes how often owners need a second hop, whether they trust a title match, or
which folder will help them find a document. Those are questions for observed reading tasks.
[Host visibility and branch fixtures](../../../apps/symphony-server/tests/after_http.rs) · [Index freshness fixtures](../../../crates/symphony/src/docview/graph/tests.rs)
