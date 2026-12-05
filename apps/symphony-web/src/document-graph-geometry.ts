// Camera transforms and graph layout share the scene slots. Similarity weights can exchange
// slots without adding authored links or changing their spacing.
import { byTitle, type GraphScene } from "./document-graph-view-model";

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
