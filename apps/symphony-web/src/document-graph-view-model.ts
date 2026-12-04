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

function aggregateScene(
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

export interface Point {
  x: number;
  y: number;
}
export interface Camera extends Point {
  scale: number;
}
export const FIT: Camera = { scale: 1, x: 0, y: 0 };

export function zoomAt(camera: Camera, factor: number, center: Point): Camera {
  const scale = Math.min(4, Math.max(0.5, camera.scale * factor));
  const ratio = scale / camera.scale;
  return {
    scale,
    x: center.x + (camera.x - center.x) * ratio,
    y: center.y + (camera.y - center.y) * ratio,
  };
}

/** Place the selected or most connected node at the hub, then arrange the others by the
 * strength of their actual connections. Two rings leave enough space to inspect larger sets. */
export function layout(
  scene: GraphScene,
  width: number,
  height: number,
  selected?: string,
): Map<string, Point> {
  const degree = new Map(scene.items.map((item) => [item.path, 0]));
  for (const edge of scene.edges) {
    degree.set(edge.source, (degree.get(edge.source) ?? 0) + edge.count);
    degree.set(edge.target, (degree.get(edge.target) ?? 0) + edge.count);
  }
  const order = [...scene.items].sort(
    (a, b) =>
      Number(b.path === selected) - Number(a.path === selected) ||
      (degree.get(b.path) ?? 0) - (degree.get(a.path) ?? 0) ||
      b.count - a.count ||
      byTitle(a, b),
  );
  const positions = new Map<string, Point>();
  const center = { x: width / 2, y: height / 2 - 8 };
  const first = order[0];
  if (!first) return positions;
  positions.set(first.path, center);
  const rest = order.slice(1);
  const nRings = rest.length <= 9 ? 1 : Math.ceil(Math.sqrt(rest.length / 5));
  let placed = 0;
  for (let ring = 1; ring <= nRings; ring++) {
    const limit = Math.round((rest.length * ring * (ring + 1)) / (nRings * (nRings + 1)));
    const count = limit - placed;
    for (const [i, item] of rest.slice(placed, limit).entries()) {
      const angle = ((i + (ring % 2 ? 0.14 : 0.48)) * 2 * Math.PI) / count - Math.PI / 2;
      const radius = ring / nRings;
      positions.set(item.path, {
        x:
          center.x +
          Math.cos(angle) * Math.max(12, width / 2 - Math.min(78, width * 0.17)) * radius,
        y: center.y + Math.sin(angle) * Math.max(12, height / 2 - 51) * radius,
      });
    }
    placed = limit;
  }
  if (scene.affinity?.length) {
    // Keep the distinct, bounded slots, then reduce the distance of high-similarity pairs.
    // Only their position is affected: all drawn lines still come from authored links.
    const neighbors = new Map<string, { path: string; weight: number }[]>();
    const add = (source: string, target: string, weight: number) => {
      const links = neighbors.get(source) ?? [];
      links.push({ path: target, weight });
      neighbors.set(source, links);
    };
    for (const pair of scene.affinity) {
      add(pair.source, pair.target, pair.weight);
      add(pair.target, pair.source, pair.weight);
    }
    const cost = (id: string, at: Point, skip: string) => {
      let sum = 0;
      for (const link of neighbors.get(id) ?? []) {
        if (link.path === skip) continue;
        const p = positions.get(link.path) as Point;
        sum += link.weight * ((at.x - p.x) ** 2 + (at.y - p.y) ** 2);
      }
      return sum;
    };
    for (let pass = 0; pass < 2; pass++)
      for (const [i, from] of order.entries())
        for (const to of order.slice(i + 1)) {
          const a = from.path,
            b = to.path;
          const pa = positions.get(a) as Point,
            pb = positions.get(b) as Point;
          if (cost(a, pb, b) + cost(b, pa, a) + 1 < cost(a, pa, b) + cost(b, pb, a)) {
            positions.set(a, pb);
            positions.set(b, pa);
          }
        }
  }
  return positions;
}

export interface DocumentTopic {
  id: string;
  title: string;
  paths: readonly string[];
}
export interface DocumentSimilarity extends DocumentGraphEdge {
  score: number;
}

/** Each path belongs to at most one visible region. Unknown memberships cannot introduce a
 * document into this collection; unindexed documents remain reachable in their own group. */
export function topicGroups(
  topics: readonly DocumentTopic[],
  documents: readonly DocumentGraphNode[],
  scopedIndex = false,
) {
  const known = new Map(documents.map((d) => [d.path, d]));
  const buckets = new Map<string, { title: string; documents: DocumentGraphNode[] }>();
  for (const topic of topics) {
    if (!topic.id || !topic.title || buckets.has(topic.id)) continue;
    const members: DocumentGraphNode[] = [];
    for (const path of topic.paths) {
      const doc = known.get(path);
      if (doc) {
        members.push(doc);
        known.delete(path);
      }
    }
    if (members.length) buckets.set(topic.id, { title: topic.title, documents: members });
  }
  const indexed = buckets.size > 0;
  if ((scopedIndex || indexed) && known.size)
    buckets.set("", { title: "Other documents", documents: [...known.values()] });
  return { buckets, indexed };
}

/** The index writes one unordered document pair. Also accept older or repeated reciprocal
 * entries, which represent the same relationship and contribute their strongest score once. */
function mutualSimilarities(graph: GraphIndex, links: readonly DocumentSimilarity[]) {
  const pairs = new Map<string, DocumentSimilarity>();
  for (const link of links) {
    if (
      link.source === link.target ||
      !Number.isFinite(link.score) ||
      !graph.documents.has(link.source) ||
      !graph.documents.has(link.target)
    )
      continue;
    const [low, high] =
      link.source < link.target ? [link.source, link.target] : [link.target, link.source];
    const key = `${low}\0${high}`;
    const previous = pairs.get(key);
    if (!previous || link.score > previous.score) pairs.set(key, link);
  }
  return pairs.values();
}

export function topicScene(
  graph: GraphIndex,
  groups: ReturnType<typeof topicGroups>,
  selected: string | null,
  similar: readonly DocumentSimilarity[] = [],
): GraphScene {
  const items = new Map<string, GraphItem>();
  const bucket = new Map<string, string>();
  for (const [id, group] of groups.buckets) {
    if (selected !== null && id !== selected) continue;
    if (selected === null)
      items.set(id, { path: id, title: group.title, kind: "topic", count: group.documents.length });
    for (const doc of group.documents) {
      if (selected !== null)
        items.set(doc.path, { path: doc.path, title: doc.title, kind: "document", count: 1 });
      bucket.set(doc.path, selected === null ? id : doc.path);
    }
  }
  const scene = aggregateScene(graph, items, bucket);
  const pairs = new Map<string, { source: string; target: string; weight: number }>();
  for (const link of mutualSimilarities(graph, similar)) {
    const a = bucket.get(link.source),
      b = bucket.get(link.target);
    if (a === undefined || b === undefined || a === b || link.score <= 0) continue;
    const [source, target] = a < b ? [a, b] : [b, a];
    const key = `${source}\0${target}`;
    const earlier = pairs.get(key);
    const weight =
      link.score / Math.sqrt((items.get(source)?.count ?? 1) * (items.get(target)?.count ?? 1));
    if (earlier) earlier.weight += weight;
    else pairs.set(key, { source, target, weight });
  }
  scene.affinity = [...pairs.values()];
  return scene;
}

/** Recommendations from an indexed mutual pair are visible at either document.
 * Authored incoming and outgoing references remain separate and directional. */
export function similarDocuments(
  graph: GraphIndex,
  edges: readonly DocumentSimilarity[],
  path: string,
): DocumentGraphNode[] {
  const matches: { path: string; score: number }[] = [];
  for (const link of mutualSimilarities(graph, edges)) {
    if (link.source === path) matches.push({ path: link.target, score: link.score });
    else if (link.target === path) matches.push({ path: link.source, score: link.score });
  }
  return matches
    .sort((a, b) => b.score - a.score || a.path.localeCompare(b.path))
    .map((match) => graph.documents.get(match.path) as DocumentGraphNode);
}
