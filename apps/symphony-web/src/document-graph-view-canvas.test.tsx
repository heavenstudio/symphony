import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { cards, docs, edge, one, reader } from "./document-graph-fixture";
import { FIT, type Point } from "./document-graph-geometry";
import { GraphCanvas, labelVisibility, moveGesture } from "./document-graph-view-canvas";
import type { GraphScene } from "./document-graph-view-model";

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
    expect(dense).toContain('</section><div class="graph-footer"><fieldset class="graph-camera"');
    expect(draw({ items, edges: allEdges }, reader.path)).not.toContain("stroke-opacity");
    expect(draw({ items, edges: allEdges.slice(0, 2) })).not.toContain("stroke-opacity");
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
