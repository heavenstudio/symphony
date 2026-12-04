// On-demand document graph data and renderer, independent of the reading kind's own modules.
// A single graph read is bound to the page mount; normal links keep project/checkout scope.

import { useEffect, useState } from "react";
import { Button } from "./button";
import type { GraphPageProps } from "./document-graph-entry";
import { graphPath, readerAddress } from "./document-graph-link";
import { loadGraph } from "./document-graph-read";
import { DocumentGraphView } from "./document-graph-view";
import { said } from "./request";
import { failed } from "./trouble";
import type { DocumentGraph } from "./wire";

export function DocumentGraphPage({ path, scope, folder }: GraphPageProps) {
  const [graph, setGraph] = useState<DocumentGraph | null>(null);
  const [error, setError] = useState("");
  const [attempt, retry] = useState(0);
  const canonical = graphPath(path, scope);
  const [selected, select] = useState<string | null>(
    () =>
      new URLSearchParams(location.search).get("selected") ??
      (!folder && !/(^|\/)README\.md$/i.test(canonical) ? canonical : null),
  );
  useEffect(() => {
    void attempt;
    const reading = new AbortController();
    setError("");
    loadGraph(canonical, scope, reading.signal).then(
      (graph) => {
        if (!reading.signal.aborted) setGraph(graph);
      },
      (why: unknown) => {
        if (!reading.signal.aborted) setError(said(why));
      },
    );
    return () => reading.abort();
  }, [canonical, scope, attempt]);
  const close = () => {
    history.pushState(null, "", readerAddress(canonical, scope, folder));
    dispatchEvent(new PopStateEvent("popstate"));
  };
  if (error !== "")
    return (
      <div role="alert">
        {failed(error)} <Button onClick={() => retry(attempt + 1)}>Retry</Button>{" "}
        <Button onClick={close}>Read documents</Button>
      </div>
    );
  if (graph === null)
    return (
      <p role="status" aria-busy="true">
        Loading graph…
      </p>
    );
  return (
    <DocumentGraphView
      nodes={graph.nodes}
      edges={graph.edges}
      topics={graph.topics}
      similar={graph.similar}
      currentPath={folder ? "" : canonical}
      selectedPath={
        selected !== null && graph.nodes.some((node) => node.path === selected) ? selected : null
      }
      basePath={folder ? canonical : canonical.split("/").slice(0, -1).join("/")}
      hrefFor={(target) => readerAddress(target, scope, false)}
      onClose={close}
      onSelect={(target) => {
        select(target);
        const address = new URL(location.href);
        if (target === null) address.searchParams.delete("selected");
        else address.searchParams.set("selected", target);
        history.replaceState(null, "", address);
      }}
    />
  );
}
