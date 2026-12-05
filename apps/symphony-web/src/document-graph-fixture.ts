// The authored documents, directional links and semantic index shared by the graph unit tests.
import { type DocumentGraphNode, indexGraph } from "./document-graph-view-model";

export const reader = {
  path: "docs/product/DOCUMENT.md",
  title: "Reading",
  summary: "An authored page",
};
export const cards = { path: "docs/product/CARDS.md", title: "Cards" };
export const one = { path: "docs/product/analysis/ONE.md", title: "First study" };
export const two = { path: "docs/product/analysis/TWO.md", title: "Second study" };
export const outside = { path: "docs/workflow/CHECKS.md", title: "Checks" };
export const docs = [reader, cards, one, two, outside];
export const edge = (source: DocumentGraphNode, target: DocumentGraphNode) => ({
  source: source.path,
  target: target.path,
});
export const edges = [
  edge(reader, cards),
  edge(cards, reader),
  edge(outside, reader),
  edge(one, outside),
  edge(one, reader),
  edge(two, reader),
  edge(one, two),
] as const;
export const graph = indexGraph(docs, edges);
export const topics = [
  { id: "review", title: "Reviewing work", paths: [reader.path, outside.path] },
  { id: "evidence", title: "Evidence", paths: [one.path, two.path] },
] as const;
export const similarities = [
  { source: reader.path, target: one.path, score: 0.9 },
  { source: reader.path, target: two.path, score: 0.87 },
];
