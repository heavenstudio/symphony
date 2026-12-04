// Generate the compact card index consumed by Symphony's Markdown renderer. Only the
// independently released recommendations belong in feature-recommendations.json.
import { readFileSync, renameSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

type Feature = { id: string; name: string; s: string };
type Edge = { a: string; b: string; r: string };
type Graph = { nodes: Feature[]; edges: Edge[] };
type Assessment = { id: string; decision: string };
type Recommendations = { domains: { features: Assessment[] }[] };
type Similarity = { concepts: { id: string; title: string; features: string[] }[] };
type Card = { title: string; status: string };

const implemented = "Implemented in Symphony";
const equivalent = "Equivalent in Symphony";
const standings = [
  ["same", equivalent],
  ["partial", "Partial in Symphony"],
  ["conflict", "Different approach in Symphony"],
  ["complements", "Complements Symphony"],
] as const;
const actions = new Map([
  ["keep", "Recommend keeping"], ["adopt", "Recommend adopting"],
  ["adapt", "Recommend adapting"], ["defer", "Recommend deferring"], ["omit", "Recommend omitting"],
]);

function conceptStanding(values: Set<string>): string {
  if (values.size === 1) return [...values][0];
  if (values.has(implemented)) {
    if (values.size === 2 && values.has(equivalent)) return implemented;
    return "Includes a Symphony implementation";
  }
  return "Symphony coverage varies by implementation";
}

function conceptRecommendation(decisions: Set<string | undefined>): string {
  if (decisions.size === 1) return [...decisions][0] ?? "Review pending";
  if (decisions.size === 2 && decisions.has(undefined)) return "Review incomplete";
  return "Recommendations vary by implementation";
}

export function cardIndex(graph: Graph, reviewed: Recommendations, similarity?: Similarity): Record<string, Card> {
  const nodes = new Map(graph.nodes.map((n) => [n.id, n]));
  if (nodes.size !== graph.nodes.length) throw new Error("Feature IDs must be unique");
  const matches = new Map<string, Set<string>>();
  for (const { a, b, r } of graph.edges) {
    if (r === "depends") continue;
    const left = nodes.get(a);
    const right = nodes.get(b);
    if (!left || !right) throw new Error("Unknown comparison endpoint: " + a + " / " + b);
    if (left.s !== "sym" && right.s !== "sym") continue;
    const other = left.s === "sym" ? b : a;
    let kinds = matches.get(other);
    if (!kinds) {
      kinds = new Set();
      matches.set(other, kinds);
    }
    if (!standings.some(([kind]) => kind === r)) throw new Error("Unknown comparison: " + r);
    kinds.add(r);
  }

  const verdicts = new Map<string, string>();
  for (const domain of reviewed.domains) {
    for (const { id, decision } of domain.features) {
      if (!nodes.has(id) || verdicts.has(id)) throw new Error("Unknown or repeated recommendation: " + id);
      const action = actions.get(decision);
      if (!action) throw new Error("Unknown recommendation for " + id + ": " + decision);
      verdicts.set(id, action);
    }
  }
  const cards: Record<string, Card> = Object.create(null);
  const sourceStandings = new Map<string, string>();
  for (const n of graph.nodes) {
    // This label answers whether any recorded Symphony feature implements the behavior.
    // A direct equivalent still exists when another related feature takes a different approach.
    const standing = n.s === "sym" ? implemented
      : standings.find(([kind]) => matches.get(n.id)?.has(kind))?.[1] ?? "No mapped equivalent in Symphony";
    const verdict = verdicts.get(n.id);
    const assessment = verdict ?? "Review pending";
    cards[n.id] = { title: n.name, status: standing + " · " + assessment };
    sourceStandings.set(n.id, standing);
  }
  if (!similarity) return cards;

  // The similarity map is a partition of the original records. Aggregate only what the
  // source comparisons and independent reviews say about each particular implementation.
  const assigned = new Set<string>();
  for (const { id, title, features } of similarity.concepts) {
    if (Object.hasOwn(cards, id)) throw new Error("Duplicate card ID: " + id);
    if (!/^f-[a-z0-9]+(?:-[a-z0-9]+)*$/.test(id) || !title.trim() || !features.length) {
      throw new Error("Invalid concept: " + id);
    }
    const coverage = new Set<string>();
    const decisions = new Set<string | undefined>();
    for (const feature of features) {
      const standing = sourceStandings.get(feature);
      if (!standing || assigned.has(feature)) throw new Error("Unknown or repeated concept feature: " + feature);
      assigned.add(feature);
      coverage.add(standing);
      decisions.add(verdicts.get(feature));
    }
    cards[id] = { title, status: conceptStanding(coverage) + " · " + conceptRecommendation(decisions) };
  }
  const missing = graph.nodes.find(node => !assigned.has(node.id));
  if (missing) throw new Error("Feature missing from concepts: " + missing.id);
  return cards;
}

if (import.meta.main) {
  const folder = fileURLToPath(new URL("../docs/product/analysis/merge-feature-map/", import.meta.url));
  const graph = JSON.parse(readFileSync(join(folder, "feature-graph.json"), "utf8"));
  const reviewed = JSON.parse(readFileSync(join(folder, "feature-recommendations.json"), "utf8"));
  const similarity = JSON.parse(readFileSync(join(folder, "feature-similarity.json"), "utf8"));
  const json = JSON.stringify(cardIndex(graph, reviewed, similarity), null, 2) + "\n";
  const file = join(folder, "feature-map.cards.json");
  if (process.argv.length === 3 && process.argv[2] === "--check") {
    if (readFileSync(file, "utf8") !== json) throw new Error("Regenerate feature-map.cards.json");
  } else if (process.argv.length === 2) {
    const temporary = file + "." + process.pid + ".tmp";
    writeFileSync(temporary, json);
    renameSync(temporary, file);
  } else {
    throw new Error("Expected merge-evaluation-cards.ts [--check]");
  }
}
