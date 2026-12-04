// The reader loads this view on demand. A normal document link always goes through its
// caller, which owns the active project and branch. All exploration stays local to this view.
import { useLayoutEffect, useMemo, useRef, useState } from "react";
import { Button } from "./button";
import STYLE from "./document-graph-view.css?inline";
import { GraphCanvas } from "./document-graph-view-canvas";
import {
  collectionPath,
  type DocumentGraphEdge,
  type DocumentGraphNode,
  type DocumentSimilarity,
  type DocumentTopic,
  detailScene,
  documentsIn,
  folderOf,
  folderScene,
  folderTitle,
  type GraphItem,
  indexGraph,
  related,
  similarDocuments,
  topicGroups,
  topicScene,
} from "./document-graph-view-model";
import { Input } from "./input";
import { putMediaStyle } from "./media-style";

export interface DocumentGraphViewProps {
  nodes: readonly DocumentGraphNode[];
  edges: readonly DocumentGraphEdge[];
  currentPath: string;
  basePath?: string;
  selectedPath?: string | null | undefined;
  onSelect?: (path: string | null) => void;
  topics?: readonly DocumentTopic[] | undefined;
  similar?: readonly DocumentSimilarity[] | undefined;
  hrefFor: (path: string) => string;
  onClose: () => void;
}

function DocList({
  documents,
  choose,
}: {
  documents: DocumentGraphNode[];
  choose: (path: string) => void;
}) {
  return (
    <ul className="document-graph-list">
      {documents.map((doc) => (
        <li key={doc.path}>
          <button
            type="button"
            data-path={doc.path}
            aria-label={doc.title}
            onClick={() => choose(doc.path)}
          >
            <span>{doc.title}</span>
            <small>{doc.path}</small>
          </button>
        </li>
      ))}
    </ul>
  );
}

/** Folder groups partition the overview. Selecting any document, even one outside that folder,
 * changes the map to the document's incoming and outgoing authored references. */
const NO_TOPICS: DocumentTopic[] = [];
const NO_SIMILAR: DocumentSimilarity[] = [];
export function DocumentGraphView({
  nodes,
  edges,
  currentPath,
  basePath,
  selectedPath,
  onSelect,
  topics = NO_TOPICS,
  similar = NO_SIMILAR,
  hrefFor,
  onClose,
}: DocumentGraphViewProps) {
  useLayoutEffect(() => putMediaStyle("document-graph-view-style", STYLE), []);
  const root = collectionPath(currentPath, basePath);
  const graph = useMemo(() => indexGraph(nodes, edges), [nodes, edges]);
  const [folder, setFolder] = useState(root);
  const [internalSelection, setInternalSelection] = useState<string | null>(() =>
    graph.documents.has(currentPath) && !/(^|\/)README\.md$/i.test(currentPath)
      ? currentPath
      : null,
  );
  const selection = selectedPath === undefined ? internalSelection : selectedPath;
  const setSelection = (path: string | null) => {
    setInternalSelection(path);
    if (path !== selection) onSelect?.(path);
  };
  const [query, setQuery] = useState("");
  const [grouping, setGrouping] = useState<"topics" | "folders" | null>(null);
  const [topic, setTopic] = useState<string | null>(null);
  const [expanded, setExpanded] = useState(false);
  const dialog = useRef<HTMLDialogElement>(null);
  const actions = useRef<HTMLDivElement>(null);
  const heading = useRef<HTMLHeadingElement>(null);
  const refocus = useRef(false);
  const restoreExpand = useRef(false);
  useLayoutEffect(() => {
    if (expanded) {
      dialog.current?.showModal();
      actions.current?.querySelector("button")?.focus();
    } else if (restoreExpand.current) {
      actions.current?.querySelector("button")?.focus();
      restoreExpand.current = false;
    }
  }, [expanded]);
  useLayoutEffect(() => {
    if (refocus.current) {
      heading.current?.focus({ preventScroll: true });
      refocus.current = false;
    }
  });
  const selected = selection ? graph.documents.get(selection) : undefined;
  const docs = useMemo(() => documentsIn(graph, folder, query), [graph, folder, query]);
  const allScoped = useMemo(() => documentsIn(graph, folder, ""), [graph, folder]);
  const available = useMemo(() => topicGroups(topics, allScoped), [topics, allScoped]);
  const groups = useMemo(
    () => (query.trim() ? topicGroups(topics, docs, available.indexed) : available),
    [topics, docs, query, available],
  );
  const mode = grouping ?? (available.indexed ? "topics" : "folders");
  const scene = useMemo(
    () =>
      selected
        ? detailScene(graph, selected.path)
        : mode === "topics"
          ? topicScene(graph, groups, topic, similar)
          : folderScene(graph, folder, docs),
    [selected, graph, mode, groups, topic, folder, docs, similar],
  );
  const similarDocs = useMemo(
    () => (selected ? similarDocuments(graph, similar, selected.path) : []),
    [selected, graph, similar],
  );
  const outgoing = selected ? related(graph, graph.outgoing.get(selected.path)) : [];
  const incoming = selected ? related(graph, graph.incoming.get(selected.path)) : [];
  const select = (path: string | null) => {
    refocus.current = true;
    setSelection(path);
  };
  const changeFolder = (path: string) => {
    refocus.current = true;
    setSelection(null);
    setQuery("");
    setFolder(path);
  };
  const pickMode = (value: "topics" | "folders") => {
    refocus.current = true;
    setSelection(null);
    setTopic(null);
    setGrouping(value);
  };
  const choose = (item: GraphItem) => {
    if (item.kind === "topic") {
      refocus.current = true;
      setTopic(item.path);
    } else if (item.kind === "folder") changeFolder(item.path);
    else select(item.path);
  };
  const leaveExpanded = () => {
    restoreExpand.current = true;
    setExpanded(false);
  };
  const title =
    (mode === "topics" && topic !== null ? available.buckets.get(topic)?.title : null) ??
    folderTitle(folder);
  const search = query.trim().length > 0;
  const sidebarTitle = selected ? selected.title : search ? "Search results" : title;
  const listDocs =
    mode === "topics" && topic !== null ? (groups.buckets.get(topic)?.documents ?? []) : docs;
  const relatedSections: [DocumentGraphNode[], string][] = [
    [outgoing, "Links from this document"],
    [incoming, "Links to this document"],
    [similarDocs, "Similar documents"],
  ];
  const browser = (
    <section className="document-graph" aria-label="Document graph">
      <header className="document-graph-header">
        <h2>Document graph</h2>
        <div ref={actions} className="document-graph-actions">
          <Button
            type="button"
            size="sm"
            onClick={() => (expanded ? leaveExpanded() : setExpanded(true))}
          >
            {expanded ? "Exit expanded graph" : "Expand graph"}
          </Button>
          <Button type="button" size="sm" onClick={onClose}>
            Close graph
          </Button>
        </div>
      </header>
      <div className="document-graph-toolbar">
        <div className="document-graph-context">
          {selected ? (
            <Button type="button" size="sm" onClick={() => select(null)}>
              Back to overview
            </Button>
          ) : folder !== root ? (
            <Button type="button" size="sm" onClick={() => changeFolder(folderOf(folder))}>
              Up one folder
            </Button>
          ) : null}
          {!selected && mode === "topics" && topic !== null && (
            <Button
              type="button"
              size="sm"
              onClick={() => {
                refocus.current = true;
                setTopic(null);
              }}
            >
              All topics
            </Button>
          )}
          <span className="document-graph-crumb">{folder || "Documents"}</span>
          <fieldset className="document-graph-grouping" aria-label="Group documents by">
            <Button
              type="button"
              size="sm"
              aria-pressed={mode === "topics"}
              onClick={() => pickMode("topics")}
            >
              Topics
            </Button>
            <Button
              type="button"
              size="sm"
              aria-pressed={mode === "folders"}
              onClick={() => pickMode("folders")}
            >
              Folders
            </Button>
          </fieldset>
        </div>
        <div className="document-graph-search">
          <Input
            type="search"
            aria-label="Search documents"
            placeholder="Search documents"
            value={query}
            onChange={(event) => {
              setSelection(null);
              setTopic(null);
              setQuery(event.currentTarget.value);
            }}
          />
          {search && (
            <Button type="button" size="sm" onClick={() => setQuery("")}>
              Clear search
            </Button>
          )}
        </div>
      </div>
      <div className="document-graph-workspace">
        <div className="document-graph-drawing">
          <GraphCanvas
            key={
              (selected?.path ?? folder) +
              "\0" +
              mode +
              "\0" +
              (topic ?? "") +
              "\0" +
              (search ? "search" : "browse")
            }
            scene={scene}
            selected={selected?.path}
            choose={choose}
          >
            <div className="document-graph-legend">
              {selected ? (
                <span>
                  {scene.items.length - 1} of{" "}
                  {new Set([...outgoing, ...incoming].map((d) => d.path)).size} linked documents on
                  map
                </span>
              ) : (
                <span>
                  {mode === "topics" ? (
                    <>
                      <i className="document-graph-topic-key" /> Similarity topic
                    </>
                  ) : (
                    <>
                      <i className="document-graph-folder-key" /> Folder
                    </>
                  )}{" "}
                  <i className="document-graph-doc-key" /> Document
                </span>
              )}
              <span className="document-graph-link-key">Authored links</span>
            </div>
          </GraphCanvas>
        </div>
        <section
          className="document-graph-inspector"
          aria-label={
            selected
              ? "Document details"
              : search
                ? "Search results"
                : mode === "topics"
                  ? "Topic contents"
                  : "Folder contents"
          }
        >
          <h3 tabIndex={-1} ref={heading}>
            {sidebarTitle}
          </h3>
          {selected ? (
            <>
              <small className="document-graph-path">{selected.path}</small>
              {selected.summary && <p>{selected.summary}</p>}
              <a className="document-graph-open" href={hrefFor(selected.path)}>
                Open document <span aria-hidden="true">↗</span>
              </a>
              {relatedSections.map(([list, label]) => {
                return (
                  <section key={label} aria-label={label} className="document-graph-section">
                    <h4>
                      {label}
                      <span>{list.length}</span>
                    </h4>
                    {list.length > 0 && <DocList documents={list} choose={select} />}
                  </section>
                );
              })}
            </>
          ) : mode === "topics" && !available.indexed ? (
            <p>
              Topic data is unavailable for this collection. Browse its folders to explore the
              documents.
            </p>
          ) : search ? (
            <>
              <p className="document-graph-quantity">
                {listDocs.length} {listDocs.length === 1 ? "document" : "documents"}
              </p>
              {listDocs.length ? (
                <DocList documents={listDocs} choose={select} />
              ) : (
                <p>No documents match this search.</p>
              )}
            </>
          ) : (
            <>
              <p className="document-graph-quantity">
                {listDocs.length} {listDocs.length === 1 ? "document" : "documents"}
              </p>
              <ul className="document-graph-list">
                {scene.items.map((item) => (
                  <li key={item.path}>
                    <button
                      type="button"
                      aria-label={item.title}
                      data-kind={item.kind}
                      data-path={item.path}
                      onClick={() => choose(item)}
                    >
                      <span>{item.title}</span>
                      <small>
                        {item.kind !== "document"
                          ? `${item.count} ${item.count === 1 ? "document" : "documents"}`
                          : item.path.split("/").at(-1)}
                      </small>
                    </button>
                  </li>
                ))}
              </ul>
            </>
          )}
        </section>
      </div>
    </section>
  );
  return expanded ? (
    <dialog
      ref={dialog}
      className="document-graph-expanded"
      aria-label="Expanded document graph"
      onCancel={(event) => {
        event.preventDefault();
        leaveExpanded();
      }}
    >
      {browser}
    </dialog>
  ) : (
    browser
  );
}
