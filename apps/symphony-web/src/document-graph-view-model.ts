// Project paths are the identity on both sides of an authored link. Folder nodes aggregate
// the links crossing their boundary; expanding a folder never invents a document relationship.
export interface DocumentGraphNode {
  path: string;
  title: string;
  summary?: string | null;
}
export interface DocumentGraphEdge {
  source: string;
  target: string;
}

export function folderOf(path: string): string {
  return path.slice(0, Math.max(0, path.lastIndexOf("/")));
}

export function collectionPath(currentPath: string, basePath?: string): string {
  if (basePath !== undefined) return basePath.replace(/\/+$/, "");
  return /\.md$/i.test(currentPath) ? folderOf(currentPath) : currentPath.replace(/\/+$/, "");
}

export function folderTitle(path: string): string {
  const last = path.split("/").at(-1) || "Documents";
  return last.replaceAll(/[-_]/g, " ").replace(/^./u, (letter) => letter.toUpperCase());
}

export interface GraphIndex {
  documents: Map<string, DocumentGraphNode>;
  outgoing: Map<string, Set<string>>;
  incoming: Map<string, Set<string>>;
  links: DocumentGraphEdge[];
}

export function indexGraph(
  nodes: readonly DocumentGraphNode[],
  edges: readonly DocumentGraphEdge[],
): GraphIndex {
  const documents = new Map<string, DocumentGraphNode>();
  const outgoing = new Map<string, Set<string>>();
  const incoming = new Map<string, Set<string>>();
  for (const node of nodes) {
    if (!node.path || documents.has(node.path)) continue;
    documents.set(node.path, node);
    outgoing.set(node.path, new Set());
    incoming.set(node.path, new Set());
  }
  const links: DocumentGraphEdge[] = [];
  for (const edge of edges) {
    const from = outgoing.get(edge.source);
    const to = incoming.get(edge.target);
    if (!from || !to || from.has(edge.target) || edge.source === edge.target) continue;
    from.add(edge.target);
    to.add(edge.source);
    links.push(edge);
  }
  return { documents, outgoing, incoming, links };
}

export interface GraphItem {
  kind: "folder" | "document" | "topic";
  path: string;
  title: string;
  count: number;
}
export interface GraphScene {
  items: GraphItem[];
  affinity?: { source: string; target: string; weight: number }[];
  edges: (DocumentGraphEdge & { count: number })[];
}

export function byTitle(
  a: { title: string; path: string },
  b: { title: string; path: string },
): number {
  return a.title.localeCompare(b.title) || a.path.localeCompare(b.path);
}

export function documentsIn(graph: GraphIndex, folder: string, query: string) {
  const words = query.trim().toLowerCase().split(/\s+/).filter(Boolean);
  return [...graph.documents.values()]
    .filter((node) => {
      if (folder && !node.path.startsWith(`${folder}/`)) return false;
      const text = `${node.title} ${node.path} ${node.summary ?? ""}`.toLowerCase();
      return words.every((word) => text.includes(word));
    })
    .sort(byTitle);
}

export function folderScene(
  graph: GraphIndex,
  folder: string,
  documents: DocumentGraphNode[],
): GraphScene {
  const items = new Map<string, GraphItem>();
  const bucket = new Map<string, string>();
  for (const node of documents) {
    const prefix = folder ? `${folder}/` : "";
    const name = node.path.slice(prefix.length).split("/");
    const grouped = name.length > 1;
    const path = grouped ? prefix + name[0] : node.path;
    bucket.set(node.path, path);
    const existing = items.get(path);
    if (existing) existing.count++;
    else
      items.set(path, {
        path,
        kind: grouped ? "folder" : "document",
        title: grouped ? folderTitle(path) : node.title,
        count: 1,
      });
  }
  return aggregateScene(graph, items, bucket);
}

export function aggregateScene(
  graph: GraphIndex,
  items: Map<string, GraphItem>,
  bucket: Map<string, string>,
): GraphScene {
  const edges = new Map<string, GraphScene["edges"][number]>();
  for (const edge of graph.links) {
    const source = bucket.get(edge.source);
    const target = bucket.get(edge.target);
    if (source === undefined || target === undefined || source === target) continue;
    const key = `${source}\0${target}`;
    const earlier = edges.get(key);
    if (earlier) earlier.count++;
    else edges.set(key, { source, target, count: 1 });
  }
  return {
    items: [...items.values()].sort(
      (a, b) => Number(b.kind !== "document") - Number(a.kind !== "document") || byTitle(a, b),
    ),
    edges: [...edges.values()],
  };
}

export function related(graph: GraphIndex, paths?: Set<string>): DocumentGraphNode[] {
  return [...(paths ?? [])]
    .flatMap((path) => {
      const doc = graph.documents.get(path);
      return doc ? [doc] : [];
    })
    .sort(byTitle);
}

/** Even large indexes have a readable local map. The accompanying two lists always include
 * every neighbor. Mutual links take precedence in the bounded projection. */
export function detailScene(graph: GraphIndex, path: string): GraphScene {
  const outgoing = graph.outgoing.get(path) ?? new Set();
  const incoming = graph.incoming.get(path) ?? new Set();
  const doc = graph.documents.get(path);
  if (!doc) return { items: [], edges: [] };
  const neighbors = related(graph, new Set([...outgoing, ...incoming])).sort(
    (a, b) =>
      Number(outgoing.has(b.path) && incoming.has(b.path)) -
      Number(outgoing.has(a.path) && incoming.has(a.path)),
  );
  const shown = neighbors.slice(0, 24);
  const items = [doc, ...shown].map(
    (item): GraphItem => ({ path: item.path, title: item.title, kind: "document", count: 1 }),
  );
  const edges: GraphScene["edges"] = [];
  for (const node of shown) {
    if (outgoing.has(node.path)) edges.push({ source: path, target: node.path, count: 1 });
    if (incoming.has(node.path)) edges.push({ source: node.path, target: path, count: 1 });
  }
  return { items, edges };
}
