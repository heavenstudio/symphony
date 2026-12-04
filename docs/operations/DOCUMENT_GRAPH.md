# Indexing the document graph

Choose **Graph** on a document or folder page to explore its collection. The Topics view brings
together pages about similar work across folder boundaries. A document shows its authored links,
the pages that link back, and suggestions from its embedding. The Folders view follows the
checkout's directory structure. See [Reading a document](../product/DOCUMENT.md).

## Build the index

Run these commands from the Symphony repository, with Ollama running locally. The first command
downloads the small Snowflake Arctic Embed weights used for this index. Document text is embedded
on the machine. The indexer checks the installed model's digest before embedding pages.

```sh
ollama pull snowflake-arctic-embed:33m
just docs-index
```

Open the graph after the command reports its document and topic counts. To index a different
checkout, pass its path with `--root`. The tool follows the selected checkout's configured
[document entrypoints](PROJECT_FILE.md#entrypoints).

## Keep up with edits

```sh
just docs-index --watch
```

The watch command indexes immediately and listens for filesystem changes while it runs. A periodic
scan also catches edits the filesystem watcher misses.
A new or edited page gets an embedding. Identical source and title can reuse a cached vector,
including after a rename. Deleting a page removes it from the next index. Topic membership and
similarity links are recomputed from the resulting collection. Interrupt the watcher to stop it;
a one-time run also catches up after a branch switch or a period without a watcher.

A completed run publishes `document-graph/index.json` under the project's artifacts folder.
`vectors.json` beside it is a reusable local cache. The reader checks current document contents
and visibility before showing semantic results. It can display the folder and authored-link
graph while the first index is being built or when a model update is pending.

## Compare topics with folders

```sh
just docs-index --folders
```

Each line lists a topic and how many of its documents live in each folder. Open that topic in
the graph to inspect the pages. A topic spanning Product and Operations can be a useful reading
path even when the two pages serve different audiences. Folder changes also change document
addresses. Check incoming links, anchored references and saved URLs before moving a page.
