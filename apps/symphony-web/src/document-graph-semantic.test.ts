import { describe, expect, it } from "vitest";
import {
  cards,
  graph,
  one,
  outside,
  reader,
  similarities,
  topics,
  two,
} from "./document-graph-fixture";
import { similarDocuments, topicGroups, topicScene } from "./document-graph-semantic";
import { detailScene, documentsIn } from "./document-graph-view-model";

describe("document graph projections", () => {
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
  it("breaks equal similarity scores by path and omits nonpositive layout weights", () => {
    const tied = [
      { source: reader.path, target: two.path, score: 0.5 },
      { source: one.path, target: reader.path, score: 0.5 },
    ];
    expect(similarDocuments(graph, tied, reader.path)).toEqual([one, two]);
    const groups = topicGroups(topics, documentsIn(graph, "docs/product", ""));
    const scene = topicScene(graph, groups, null, [
      { source: reader.path, target: one.path, score: 0 },
      { source: reader.path, target: two.path, score: -0.5 },
    ]);
    expect(scene.affinity).toEqual([]);
    expect(scene.edges).toEqual(topicScene(graph, groups, null).edges);
  });
});
