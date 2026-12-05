import { describe, expect, it } from "vitest";
import { docs, graph, one } from "./document-graph-fixture";
import { FIT, layout, type Point, zoomAt } from "./document-graph-geometry";
import { topicGroups, topicScene } from "./document-graph-semantic";
import { detailScene, type GraphScene } from "./document-graph-view-model";

describe("map geometry", () => {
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
  it("orders multiple rings by selection, degree, count and path when titles tie", () => {
    const items: GraphScene["items"] = Array.from({ length: 14 }, (_, i) => ({
      path: `doc${String(i).padStart(2, "0")}`,
      title: "Document",
      kind: "document",
      count: i === 12 ? 3 : 1,
    }));
    const scene = { items, edges: [{ source: "doc00", target: "doc01", count: 2 }] };
    const points = layout(scene, 800, 500, "doc13");
    expect([...points.keys()]).toEqual([
      "doc13",
      "doc00",
      "doc01",
      "doc12",
      "doc02",
      "doc03",
      "doc04",
      "doc05",
      "doc06",
      "doc07",
      "doc08",
      "doc09",
      "doc10",
      "doc11",
    ]);
    expect(points.get("doc13")).toEqual({ x: 400, y: 242 });
    expect(layout(scene, 800, 500).get("doc00")).toEqual({ x: 400, y: 242 });
    expect(new Set([...points.values()].map((p) => JSON.stringify(p))).size).toBe(14);
    const radius = (path: string) => {
      const p = points.get(path) as Point;
      return Math.hypot((p.x - 400) / 322, (p.y - 242) / 199);
    };
    expect(radius("doc02")).toBeCloseTo(0.5);
    expect(radius("doc03")).toBeCloseTo(1);
    expect(points).toEqual(layout(scene, 800, 500, "doc13"));
  });
});
