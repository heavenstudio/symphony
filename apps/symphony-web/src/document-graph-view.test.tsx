import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { DocumentGraphView } from "./document-graph-view";
import { GraphCanvas, labelVisibility, moveGesture } from "./document-graph-view-canvas";
import {
  byTitle,
  collectionPath,
  type DocumentGraphNode,
  detailScene,
  documentsIn,
  FIT,
  folderOf,
  folderScene,
  folderTitle,
  type GraphScene,
  indexGraph,
  layout,
  type Point,
  related,
  similarDocuments,
  topicGroups,
  topicScene,
  zoomAt,
} from "./document-graph-view-model";

const reader = { path: "docs/product/DOCUMENT.md", title: "Reading", summary: "An authored page" };
const cards = { path: "docs/product/CARDS.md", title: "Cards" };
const one = { path: "docs/product/analysis/ONE.md", title: "First study" };
const two = { path: "docs/product/analysis/TWO.md", title: "Second study" };
const outside = { path: "docs/workflow/CHECKS.md", title: "Checks" };
const docs = [reader, cards, one, two, outside];
const edge = (source: DocumentGraphNode, target: DocumentGraphNode) => ({
  source: source.path,
  target: target.path,
});
const edges = [
  edge(reader, cards),
  edge(cards, reader),
  edge(outside, reader),
  edge(one, outside),
  edge(one, reader),
  edge(two, reader),
  edge(one, two),
] as const;
const graph = indexGraph(docs, edges);
const topics = [
  { id: "review", title: "Reviewing work", paths: [reader.path, outside.path] },
  { id: "evidence", title: "Evidence", paths: [one.path, two.path] },
] as const;
const similarities = [
  { source: reader.path, target: one.path, score: 0.9 },
  { source: reader.path, target: two.path, score: 0.87 },
];

describe("document graph projections", () => {
  it("derives scopes from folders or index documents and gives explicit scopes precedence", () => {
    expect(collectionPath("docs/product/")).toBe("docs/product");
    expect(collectionPath("docs/product/README.md")).toBe("docs/product");
    expect(collectionPath(reader.path, "docs/")).toBe("docs");
    expect(collectionPath("README.md")).toBe("");
    expect(folderOf("guide")).toBe("");
    expect(folderTitle("project/test-notes")).toBe("Test notes");
    expect(folderTitle("")).toBe("Documents");
  });
  it("indexes each known relationship once and discards unknown ends, self-links and empty paths", () => {
    const reduced = indexGraph(
      [...docs, { ...reader, title: "Later copy" }, { path: "", title: "Missing path" }],
      [
        ...edges,
        edges[0],
        { source: "not-served", target: one.path },
        { source: one.path, target: "not-served" },
        { source: one.path, target: one.path },
      ],
    );
    expect([...reduced.documents.values()]).toEqual(docs);
    expect(reduced.links).toEqual(edges);
    expect(related(reduced, reduced.outgoing.get(reader.path))).toEqual([cards]);
    expect(related(reduced, reduced.incoming.get(reader.path))).toEqual(
      [cards, outside, one, two].sort(byTitle),
    );
    expect(related(reduced, new Set(["absent"]))).toEqual([]);
  });
  it("filters complete words across title, path and summary within the selected folder boundary", () => {
    expect(documentsIn(graph, "docs/product", "read AUTHORED   ")).toEqual([reader]);
    expect(documentsIn(graph, "docs/product", "CHECKS")).toEqual([]);
    expect(documentsIn(graph, "docs/pro", "")).toEqual([]);
    expect(documentsIn(graph, "", "analysis")).toEqual([one, two]);
  });
  it("draws direct product specs beside nested folders and counts only links across groups", () => {
    const scene = folderScene(graph, "docs/product", documentsIn(graph, "docs/product", ""));
    expect(scene.items.map((d) => [d.kind, d.path, d.count])).toEqual([
      ["folder", "docs/product/analysis", 2],
      ["document", cards.path, 1],
      ["document", reader.path, 1],
    ]);
    expect(scene.edges).toEqual([
      { ...edges[0], count: 1 },
      { ...edges[1], count: 1 },
      { source: "docs/product/analysis", target: reader.path, count: 2 },
    ]);
    const site = folderScene(graph, "", docs);
    expect(site.items.map((i) => [i.path, i.count])).toEqual([["docs", 5]]);
    expect(site.edges).toEqual([]);
  });
  it("keeps the complete distinct authored neighborhood including incoming links from other folders", () => {
    const detail = detailScene(graph, reader.path);
    expect(detail.items[0]?.path).toBe(reader.path);
    expect(detail.items[1]?.path).toBe(cards.path);
    expect(detail.edges).toHaveLength(5);
    expect(detailScene(graph, "unknown")).toEqual({ items: [], edges: [] });
    expect(related(graph)).toEqual([]);
    const neighbors = Array.from({ length: 30 }, (_, i) => ({
      path: `doc${i}`,
      title: `Doc ${i}`,
    }));
    const all = indexGraph(
      [reader, ...neighbors],
      neighbors.map((doc) => edge(reader, doc)),
    );
    expect(detailScene(all, reader.path).items).toHaveLength(25);
    expect(related(all, all.outgoing.get(reader.path))).toHaveLength(30);
  });
  it("scopes study memberships, assigns every available path once, and retains unindexed documents", () => {
    const members = documentsIn(graph, "docs/product", "");
    const groups = topicGroups(
      [
        ...topics,
        { ...topics[0], paths: [cards.path] },
        { id: "", title: "Broken", paths: [cards.path] },
        { id: "duplicate", title: "Invalid", paths: [one.path, "missing"] },
      ],
      members,
    );
    expect([...groups.buckets].map(([id, g]) => [id, g.documents])).toEqual([
      ["review", [reader]],
      ["evidence", [one, two]],
      ["", [cards]],
    ]);
    const scene = topicScene(graph, groups, null, similarities);
    expect(scene.items.every((i) => i.kind === "topic")).toBe(true);
    expect(scene.edges).toContainEqual({ source: "evidence", target: "review", count: 2 });
    expect(scene.edges).toContainEqual({ source: "", target: "review", count: 1 });
    expect(scene.affinity).toHaveLength(1);
    expect(scene.affinity?.[0]?.weight).toBeCloseTo((0.9 + 0.87) / Math.sqrt(2));
    expect(topicScene(graph, groups, "evidence").edges).toEqual([
      { source: one.path, target: two.path, count: 1 },
    ]);
    expect(topicGroups([], members).buckets.size).toBe(0);
    expect(topicGroups(topics, [cards], true).buckets.get("")?.documents).toEqual([cards]);
  });
  it("ranks mutual similarity at either endpoint and keeps authored links directional", () => {
    const extra = [
      { source: two.path, target: reader.path, score: 0.99 },
      { source: reader.path, target: two.path, score: 0.2 },
      { source: reader.path, target: "missing", score: 0.99 },
      { source: reader.path, target: reader.path, score: 1 },
      { source: reader.path, target: cards.path, score: NaN },
      { source: outside.path, target: reader.path, score: 1 },
    ];
    const links = [...extra, ...similarities];
    expect(similarDocuments(graph, links, reader.path)).toEqual([outside, two, one]);
    expect(similarDocuments(graph, links, one.path)).toEqual([reader]);
    expect(similarDocuments(graph, links, outside.path)).toEqual([reader]);
    expect(similarDocuments(graph, links, two.path)).toEqual([reader]);
    expect(similarDocuments(graph, links, "missing")).toEqual([]);
    expect(graph.outgoing.get(outside.path)).toEqual(new Set([reader.path]));
    expect(graph.outgoing.get(reader.path)).toEqual(new Set([cards.path]));
    const groups = topicGroups(topics, documentsIn(graph, "docs/product", ""));
    const cluster = topicScene(graph, groups, null, links);
    expect(cluster.affinity).toHaveLength(1);
    expect(cluster.affinity?.[0]?.weight).toBeCloseTo((0.99 + 0.9) / Math.sqrt(2));
    expect(
      detailScene(graph, reader.path).edges.every((link) =>
        graph.links.some((e) => e.source === link.source && e.target === link.target),
      ),
    ).toBe(true);
  });
});

describe("map geometry", () => {
  it("keeps every dense overview edge and marker, with the camera outside the plot and the heaviest links distinguished", () => {
    const items: GraphScene["items"] = docs.map((d) => ({ ...d, kind: "topic", count: 1 }));
    const allEdges = docs.flatMap((a) =>
      docs
        .filter((b) => a !== b)
        .map((b) => ({ ...edge(a, b), count: a === reader && b === cards ? 9 : 1 })),
    );
    const draw = (scene: GraphScene, selected?: string) =>
      renderToStaticMarkup(
        <GraphCanvas scene={scene} selected={selected} choose={() => {}}>
          Authored links
        </GraphCanvas>,
      );
    const dense = draw({ items, edges: allEdges });
    expect(dense.match(/<line /g)).toHaveLength(allEdges.length);
    expect(dense.match(/class="document-graph-node"/g)).toHaveLength(items.length);
    expect(dense).toContain('stroke-width="0.55" stroke-opacity="0.23"');
    expect(dense).toContain('stroke-width="1.3" stroke-opacity="0.7"');
    expect(dense).toContain(
      '</section><div class="document-graph-footer"><fieldset class="document-graph-camera"',
    );
    expect(draw({ items, edges: allEdges }, reader.path)).not.toContain("stroke-opacity");
    expect(draw({ items, edges: allEdges.slice(0, 2) })).not.toContain("stroke-opacity");
  });
  it("keeps bounded, distinct layout slots and places the selected doc at the center", () => {
    const local = detailScene(graph, one.path);
    const wide = layout(local, 880, 530, one.path);
    const phone = layout(local, 310, 336, one.path);
    expect(wide.get(one.path)).toEqual({ x: 440, y: 257 });
    expect(phone.get(one.path)).toEqual({ x: 155, y: 160 });
    for (const point of phone.values()) {
      expect(point.x).toBeGreaterThan(0);
      expect(point.x).toBeLessThan(310);
      expect(point.y).toBeGreaterThan(0);
      expect(point.y).toBeLessThan(336);
    }
    expect(new Set([...phone.values()].map((p) => JSON.stringify(p))).size).toBe(
      local.items.length,
    );
    expect(layout({ items: [], edges: [] }, 300, 400).size).toBe(0);
    expect(layout(local, 880, 530, one.path)).toEqual(wide);
  });
  it("puts similar texts closer together without adding a link or changing slot spacing", () => {
    // Choose a pair whose pre-cluster slots lie on opposite sides. Ignoring the weights
    // would keep that initial distance.
    const group = topicGroups(
      docs.map((d) => ({ id: d.path, title: d.title, paths: [d.path] })),
      docs,
    );
    const unweighted = topicScene(graph, group, null);
    const slots = layout(unweighted, 800, 330);
    const pairs = docs
      .flatMap((a) =>
        docs
          .filter((b) => b.path > a.path)
          .map((b) => {
            const p = slots.get(a.path) as Point,
              q = slots.get(b.path) as Point;
            return { source: a.path, target: b.path, distance: Math.hypot(p.x - q.x, p.y - q.y) };
          }),
      )
      .sort((a, b) => b.distance - a.distance);
    const farthest = pairs[0];
    if (!farthest) throw new Error("Expected at least one document pair in the fixture");
    const scene = topicScene(graph, group, null, [{ ...farthest, score: 1 }]);
    const affinity = scene.affinity ?? [];
    const before = layout({ ...scene, affinity: [] }, 800, 330);
    const after = layout(scene, 800, 330);
    const distance = (points: Map<string, Point>) =>
      affinity.reduce((s, e) => {
        const a = points.get(e.source) as Point,
          b = points.get(e.target) as Point;
        return s + e.weight * ((a.x - b.x) ** 2 + (a.y - b.y) ** 2);
      }, 0);
    expect(distance(after)).toBeLessThan(distance(before));
    expect(new Set([...after.values()].map((p) => JSON.stringify(p)))).toEqual(
      new Set([...before.values()].map((p) => JSON.stringify(p))),
    );
    expect(scene.edges).toEqual(topicScene(graph, group, null).edges);
  });
  it("keeps the cursor's map point fixed at both zoom limits and across reversals", () => {
    const point = { x: 80, y: 60 };
    expect(zoomAt(FIT, 2, point)).toEqual({ x: -80, y: -60, scale: 2 });
    expect(zoomAt(zoomAt(FIT, 2, point), 0.5, point)).toEqual(FIT);
    expect(zoomAt(FIT, 20, point).scale).toBe(4);
    expect(zoomAt(FIT, 0.001, point).scale).toBe(0.5);
  });
  it("pans with one touch and scales about the moving two-touch midpoint", () => {
    const held = new Map<number, Point>([[1, { x: 0, y: 0 }]]);
    expect(moveGesture(held, 99, { x: 2, y: 5 })).toBeNull();
    expect(moveGesture(held, 1, { x: 10, y: 2 })?.(FIT)).toEqual({ x: 10, y: 2, scale: 1 });
    held.set(2, { x: 30, y: 2 });
    const zoom = moveGesture(held, 2, { x: 50, y: 2 });
    held.clear();
    expect(zoom?.(FIT)).toEqual({ x: -10, y: -2, scale: 2 });
    held.set(2, { x: 0, y: 0 });
    held.set(3, { x: 0, y: 0 });
    expect(moveGesture(held, 3, { x: 2, y: 0 })?.(FIT)).toEqual({ x: 2, y: 0, scale: 1 });
  });
  it("reserves cluttered label space for the selected node and omits offscreen labels", () => {
    const items: GraphScene["items"] = [reader, cards, one].map((doc) => ({
      ...doc,
      kind: "document",
      count: 1,
    }));
    const points = items.map((item, i) => ({ item, at: { x: i === 2 ? 500 : 50 + i * 3, y: 25 } }));
    expect([...labelVisibility(points, 300, 200, cards.path)]).toEqual([cards.path]);
  });
});

function render(
  currentPath: string,
  nodes: DocumentGraphNode[] = docs,
  withTopics = true,
  selectedPath?: string | null,
) {
  return renderToStaticMarkup(
    <DocumentGraphView
      selectedPath={selectedPath}
      nodes={nodes}
      edges={edges}
      currentPath={currentPath}
      topics={withTopics ? topics : []}
      similar={similarities}
      hrefFor={(p) => `/project/@branch/${p}`}
      onClose={() => {}}
    />,
  );
}
describe("document graph reader", () => {
  it("offers topics as the default with an index, and folder browsing when the collection lacks one", () => {
    expect(render("docs/product/README.md")).toContain('data-kind="topic"');
    const folder = render("docs/product/README.md", docs, false);
    expect(folder).toContain('data-kind="folder"');
    expect(folder).toContain(`data-path="${cards.path}"`);
    expect(folder).not.toContain(outside.path);
    expect(render("docs/", [])).toContain("No documents in this view");
  });
  it("uses restored selections, including external neighbors, and falls back for a missing target", () => {
    expect(render("docs/product/README.md", docs, true, outside.path)).toContain(
      `href="/project/@branch/${outside.path}"`,
    );
    expect(render(reader.path, docs, true, null)).not.toContain('aria-label="Document details"');
    expect(render("docs/product", docs, true, "not-served")).not.toContain(
      'aria-label="Document details"',
    );
  });
  it("opens an ordinary doc on its actual neighborhood and exposes a scoped reader link", () => {
    const html = render(reader.path);
    expect(html).toContain('aria-label="Links from this document"');
    expect(html).toContain('aria-label="Links to this document"');
    expect(html).toContain('aria-label="Similar documents"');
    expect(html).toContain(`href="/project/@branch/${reader.path}"`);
    expect(html).toContain(reader.summary);
    expect(html).toContain(outside.path);
  });
});
