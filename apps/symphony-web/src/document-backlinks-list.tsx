// Download the graph only after the reader opens the disclosure. Keep just the incoming
// document titles and addresses in memory, so collapsing and reopening needs no second read.
import { useEffect, useState } from "react";
import { Button } from "./button";
import type { BacklinksProps } from "./document-backlinks";
import { graphPath, readerAddress } from "./document-graph-link";
import { readDocumentGraph } from "./document-graph-read";
import { scoped } from "./project";
import { getJson, said } from "./request";
import { failed } from "./trouble";
import type { DocumentGraphNode } from "./wire";

export async function loadBacklinks(
  { path, scope }: BacklinksProps,
  signal: AbortSignal,
): Promise<DocumentGraphNode[]> {
  const target = graphPath(path, scope);
  const graph = readDocumentGraph(
    await getJson(scoped(scope, `/api/document-graph?path=${encodeURIComponent(target)}`), signal),
  );
  if (!graph?.nodes.some((node) => node.path === target))
    throw new Error("The document's link index could not be read");
  const incoming = new Set(
    graph.edges
      .filter((link) => link.target === target && link.source !== target)
      .map((link) => link.source),
  );
  return graph.nodes
    .filter((node) => incoming.has(node.path))
    .sort((a, b) => a.title.localeCompare(b.title) || a.path.localeCompare(b.path));
}

type Reading =
  | { status: "loading" }
  | { status: "failed"; reason: string }
  | { status: "ready"; rows: DocumentGraphNode[] };

export function BacklinksResult({
  reading,
  scope,
  retry,
}: {
  reading: Reading;
  scope: string;
  retry: () => void;
}) {
  if (reading.status === "loading")
    return (
      <p role="status" aria-busy="true">
        Loading links…
      </p>
    );
  if (reading.status === "failed")
    return (
      <p role="alert">
        {failed(reading.reason)}{" "}
        <Button type="button" size="sm" onClick={retry}>
          Retry
        </Button>
      </p>
    );
  if (!reading.rows.length) return <p>No other documents link here.</p>;
  const titles = new Set<string>();
  const repeated = new Set<string>();
  for (const row of reading.rows) {
    if (titles.has(row.title)) repeated.add(row.title);
    titles.add(row.title);
  }
  return (
    <ul>
      {reading.rows.map((row) => (
        <li key={row.path}>
          <a href={readerAddress(row.path, scope, false)}>
            {row.title.trim() || row.path}
            {row.title.trim() && repeated.has(row.title) ? ` (${row.path})` : ""}
          </a>
        </li>
      ))}
    </ul>
  );
}

/** Ignore late replies from the previous document or from a request the reader retried. */
export function watchBacklinks(props: BacklinksProps, show: (result: Reading) => void) {
  const end = new AbortController();
  loadBacklinks(props, end.signal).then(
    (rows) => {
      if (!end.signal.aborted) show({ status: "ready", rows });
    },
    (why: unknown) => {
      if (!end.signal.aborted) show({ status: "failed", reason: said(why) });
    },
  );
  return () => end.abort();
}

export function BacklinksList({ path, scope }: BacklinksProps) {
  const [reading, setReading] = useState<Reading>({ status: "loading" });
  const [attempt, setAttempt] = useState(0);
  useEffect(() => {
    void attempt;
    return watchBacklinks({ path, scope }, setReading);
  }, [path, scope, attempt]);
  return (
    <BacklinksResult
      reading={reading}
      scope={scope}
      retry={() => {
        setReading({ status: "loading" });
        setAttempt((previous) => previous + 1);
      }}
    />
  );
}
