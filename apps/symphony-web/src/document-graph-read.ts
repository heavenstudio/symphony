// Guard the graph's small wire shape at its one on-demand read. Node routes must be served
// Markdown routes under this project's entrypoints; only edges whose endpoints exist survive.

import { graphPath } from "./document-graph-link";
import { isDocumentRoute, project, scoped } from "./project";
import { getJson } from "./request";
import { field } from "./shared";
import type { DocumentGraph } from "./wire";

/** One on-demand read for the graph or the reader's backlinks, in the active checkout. */
export async function loadGraph(
  path: string,
  scope: string,
  signal: AbortSignal,
): Promise<DocumentGraph> {
  const value = await getJson(
    scoped(scope, `/api/document-graph?path=${encodeURIComponent(graphPath(path, scope))}`),
    signal,
  );
  signal.throwIfAborted();
  const graph = readDocumentGraph(value);
  if (graph === null) throw new Error("The server's graph could not be read");
  return graph;
}

export function readDocumentGraph(value: unknown): DocumentGraph | null {
  const nodes = field(value, "nodes");
  const edges = field(value, "edges");
  if (!Array.isArray(nodes) || !Array.isArray(edges)) return null;
  const paths = new Set<string>();
  for (const node of nodes) {
    const path = field(node, "path");
    if (
      typeof path !== "string" ||
      !path.endsWith(".md") ||
      !path.split("/").every((part) => part !== "" && part !== "." && part !== "..") ||
      /[\\\p{Cc}]/u.test(path) ||
      !isDocumentRoute(project(), path) ||
      typeof field(node, "title") !== "string" ||
      paths.has(path)
    )
      return null;
    paths.add(path);
  }
  for (const edge of edges) {
    const source = field(edge, "source");
    const target = field(edge, "target");
    if (
      typeof source !== "string" ||
      typeof target !== "string" ||
      !paths.has(source) ||
      !paths.has(target)
    )
      return null;
  }
  const topics = field(value, "topics");
  if (
    topics !== undefined &&
    (!Array.isArray(topics) ||
      !topics.every((topic) => {
        const members = field(topic, "paths");
        return (
          typeof field(topic, "id") === "string" &&
          typeof field(topic, "title") === "string" &&
          Array.isArray(members) &&
          members.every((path) => typeof path === "string" && paths.has(path))
        );
      }))
  )
    return null;
  const similar = field(value, "similar");
  if (
    similar !== undefined &&
    (!Array.isArray(similar) ||
      !similar.every((link) => {
        const source = field(link, "source"),
          target = field(link, "target"),
          score = field(link, "score");
        return (
          typeof source === "string" &&
          paths.has(source) &&
          typeof target === "string" &&
          paths.has(target) &&
          typeof score === "number" &&
          Number.isFinite(score) &&
          score >= -1 &&
          score <= 1
        );
      }))
  )
    return null;
  return value as DocumentGraph;
}
