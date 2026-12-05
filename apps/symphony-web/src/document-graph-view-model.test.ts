import { describe, expect, it } from "vitest";
import {
  cards,
  docs,
  edge,
  edges,
  graph,
  one,
  outside,
  reader,
  two,
} from "./document-graph-fixture";
import {
  byTitle,
  collectionPath,
  detailScene,
  documentsIn,
  folderOf,
  folderScene,
  folderTitle,
  indexGraph,
  related,
} from "./document-graph-view-model";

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
});
