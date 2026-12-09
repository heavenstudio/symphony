// Semantic memberships partition known documents; similarity pairs contribute their strongest
// score once. Both folder and topic projections aggregate the same directional authored links.
import {
  aggregateScene,
  type DocumentGraphEdge,
  type DocumentGraphNode,
  type GraphIndex,
  type GraphItem,
  type GraphScene,
} from "./document-graph-view-model";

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

function unorderedPair(a: string, b: string) {
  const [source, target] = a < b ? [a, b] : [b, a];
  return { source, target, key: `${source}\0${target}` };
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
    const { key } = unorderedPair(link.source, link.target);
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
    const { source, target, key } = unorderedPair(a, b);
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
