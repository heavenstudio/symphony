// Positions stay fixed during exploration. Zoom and drag move the camera; authored paths and
// keyboard targets are identical at every zoom level.
import {
  type CSSProperties,
  type KeyboardEvent,
  type PointerEvent,
  type ReactNode,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { Button } from "./button";
import {
  type Camera,
  FIT,
  type GraphItem,
  type GraphScene,
  layout,
  type Point,
  zoomAt,
} from "./document-graph-view-model";

const TONES = [
  "var(--decision)",
  "var(--primary)",
  "var(--auto)",
  "var(--like)",
  "var(--question)",
];
function groupTone(path: string) {
  let value = 0;
  for (const char of path) value = (value * 31 + char.charCodeAt(0)) >>> 0;
  return TONES[value % TONES.length];
}
function touchPair(points: Map<number, Point>) {
  const [a, b] = points.values();
  if (!a || !b) return null;
  return {
    center: { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 },
    span: Math.hypot(a.x - b.x, a.y - b.y),
  };
}

/** Snapshot both touch positions before scheduling a camera update. React may apply it after
 * the next pointer move, when the active pointer map has already changed. */
export function moveGesture(
  held: Map<number, Point>,
  id: number,
  now: Point,
): ((camera: Camera) => Camera) | null {
  const previous = held.get(id);
  if (!previous) return null;
  const before = touchPair(held);
  held.set(id, now);
  const after = touchPair(held);
  if (before && after && before.span > 0 && after.span > 0) {
    return (c) => {
      const next = zoomAt(c, after.span / before.span, before.center);
      return {
        ...next,
        x: next.x + after.center.x - before.center.x,
        y: next.y + after.center.y - before.center.y,
      };
    };
  }
  return (c) => ({ ...c, x: c.x + now.x - previous.x, y: c.y + now.y - previous.y });
}

export function labelVisibility(
  items: readonly { item: GraphItem; at: Point }[],
  width: number,
  height: number,
  selected?: string,
) {
  const visible = new Set<string>();
  const labels: { x: number; y: number; half: number }[] = [];
  const priority = [...items].sort(
    (a, b) =>
      Number(b.item.path === selected) - Number(a.item.path === selected) ||
      Number(b.item.kind !== "document") - Number(a.item.kind !== "document") ||
      b.item.count - a.item.count,
  );
  for (const { item, at } of priority) {
    if (at.x < 0 || at.x > width || at.y < 0 || at.y > height) continue;
    const half = Math.min(73, Math.max(17, item.title.length * 3.5));
    const label = { x: at.x, y: at.y + (item.kind !== "document" ? 37 : 25), half };
    if (
      labels.some(
        (other) =>
          Math.abs(other.x - label.x) < other.half + half + 4 && Math.abs(other.y - label.y) < 21,
      ) ||
      items.some(
        (other) =>
          other.item.path !== item.path &&
          Math.abs(other.at.x - label.x) < half + 8 &&
          Math.abs(other.at.y - label.y) < 15,
      )
    )
      continue;
    visible.add(item.path);
    labels.push(label);
  }
  return visible;
}

export function GraphCanvas({
  scene,
  selected,
  choose,
  children,
}: {
  scene: GraphScene;
  children: ReactNode;
  selected: string | undefined;
  choose: (item: GraphItem) => void;
}) {
  const stage = useRef<HTMLElement>(null);
  const [size, setSize] = useState({ width: 640, height: 420 });
  const [camera, setCamera] = useState<Camera>(FIT);
  const touches = useRef(new Map<number, Point>());
  useLayoutEffect(() => {
    const box = stage.current;
    if (!box) return;
    const resize = () => setSize({ width: box.clientWidth, height: box.clientHeight });
    resize();
    const observer = new ResizeObserver(resize);
    observer.observe(box);
    return () => observer.disconnect();
  }, []);
  useEffect(() => {
    const box = stage.current;
    if (!box) return;
    const wheel = (event: WheelEvent) => {
      event.preventDefault();
      const rect = box.getBoundingClientRect();
      const delta =
        event.deltaMode === 1
          ? event.deltaY * 16
          : event.deltaMode === 2
            ? event.deltaY * box.clientHeight
            : event.deltaY;
      setCamera((c) =>
        zoomAt(c, Math.exp(-Math.max(-140, Math.min(140, delta)) * 0.004), {
          x: event.clientX - rect.left,
          y: event.clientY - rect.top,
        }),
      );
    };
    box.addEventListener("wheel", wheel, { passive: false });
    return () => box.removeEventListener("wheel", wheel);
  }, []);
  const positions = useMemo(
    () => layout(scene, size.width, size.height, selected),
    [scene, size.width, size.height, selected],
  );
  // In densely connected aggregates emphasize the relative weights without hiding any pair.
  const ceiling = useMemo(() => {
    if (
      selected ||
      scene.edges.length <= scene.items.length * 2 ||
      !scene.items.some((i) => i.kind !== "document")
    )
      return null;
    return scene.edges.reduce((maximum, edge) => Math.max(maximum, edge.count), 2);
  }, [scene, selected]);
  const dots = scene.items.map((item) => {
    const p = positions.get(item.path) as Point;
    return { item, at: { x: p.x * camera.scale + camera.x, y: p.y * camera.scale + camera.y } };
  });
  const labels = labelVisibility(dots, size.width, size.height, selected);
  const center = { x: size.width / 2, y: size.height / 2 };
  function local(event: PointerEvent<HTMLElement>): Point {
    const rect = event.currentTarget.getBoundingClientRect();
    return { x: event.clientX - rect.left, y: event.clientY - rect.top };
  }
  function move(event: PointerEvent<HTMLElement>) {
    if (!touches.current.has(event.pointerId)) return;
    const update = moveGesture(touches.current, event.pointerId, local(event));
    if (update) setCamera(update);
  }
  function panByKey(event: KeyboardEvent<HTMLElement>) {
    const directions: Record<string, Point> = {
      ArrowLeft: { x: 52, y: 0 },
      ArrowRight: { x: -52, y: 0 },
      ArrowUp: { x: 0, y: 52 },
      ArrowDown: { x: 0, y: -52 },
    };
    const direction = directions[event.key];
    if (!direction || event.altKey || event.ctrlKey || event.metaKey) return;
    event.preventDefault();
    // A focused node may leave the viewport while panning.
    stage.current?.focus({ preventScroll: true });
    setCamera((c) => ({ ...c, x: c.x + direction.x, y: c.y + direction.y }));
  }
  const onStage = (p: Point) => p.x >= 0 && p.y >= 0 && p.x <= size.width && p.y <= size.height;
  return (
    <div className="document-graph-map">
      <section
        className="document-graph-stage"
        ref={stage}
        aria-label="Document map"
        tabIndex={-1}
        onKeyDown={panByKey}
        onPointerDown={(event) => {
          if (event.button !== 0 || (event.target as Element).closest("button")) return;
          touches.current.set(event.pointerId, local(event));
          event.currentTarget.setPointerCapture(event.pointerId);
        }}
        onPointerMove={move}
        onLostPointerCapture={(event) => touches.current.delete(event.pointerId)}
      >
        <svg aria-hidden="true" className="document-graph-lines">
          <g transform={`translate(${camera.x} ${camera.y}) scale(${camera.scale})`}>
            {scene.edges.map((edge) => {
              const a = positions.get(edge.source) as Point;
              const b = positions.get(edge.target) as Point;
              const dx = b.x - a.x,
                dy = b.y - a.y;
              const strength = ceiling === null ? null : Math.log(edge.count) / Math.log(ceiling);
              const mid = { x: a.x + dx * 0.63, y: a.y + dy * 0.63 };
              return (
                <g
                  key={`${edge.source}\0${edge.target}`}
                  className={selected ? "is-local" : undefined}
                >
                  <line
                    x1={a.x}
                    y1={a.y}
                    x2={b.x}
                    y2={b.y}
                    strokeWidth={
                      strength === null
                        ? Math.min(3, 1 + Math.log2(edge.count) * 0.32)
                        : 0.55 + 0.75 * strength
                    }
                    strokeOpacity={strength === null ? undefined : 0.23 + 0.47 * strength}
                    vectorEffect="non-scaling-stroke"
                  />
                  {selected && (
                    <path
                      d="M -4 -3 L 1 0 L -4 3"
                      fill="none"
                      vectorEffect="non-scaling-stroke"
                      transform={
                        "translate(" +
                        mid.x +
                        " " +
                        mid.y +
                        ") rotate(" +
                        (Math.atan2(dy, dx) * 180) / Math.PI +
                        ")"
                      }
                    />
                  )}
                </g>
              );
            })}
          </g>
        </svg>
        {dots
          .filter(({ at }) => onStage(at))
          .map(({ item, at }) => (
            <button
              key={item.path}
              type="button"
              className="document-graph-node"
              data-path={item.path}
              data-kind={item.kind}
              data-selected={item.path === selected || undefined}
              data-label={labels.has(item.path) || undefined}
              style={
                {
                  "--dg-tone": item.kind === "document" ? undefined : groupTone(item.path),
                  left: at.x,
                  top: at.y,
                  "--dg-size": `${
                    item.kind !== "document"
                      ? 24 + Math.min(14, Math.sqrt(item.count) * 2)
                      : item.path === selected
                        ? 22
                        : 13
                  }px`,
                } as CSSProperties
              }
              title={item.title}
              aria-label={item.title}
              aria-pressed={item.kind === "document" ? item.path === selected : undefined}
              onClick={() => choose(item)}
            >
              <span className="document-graph-point" aria-hidden="true">
                {item.kind !== "document" ? item.count : ""}
              </span>
              <span className="document-graph-label">{item.title}</span>
            </button>
          ))}
      </section>
      <div className="document-graph-footer">
        {scene.items.length > 0 && (
          <fieldset className="document-graph-camera" aria-label="Map controls">
            <Button
              type="button"
              size="sm"
              aria-label="Zoom out"
              title="Zoom out"
              disabled={camera.scale <= 0.5}
              onClick={() => setCamera((c) => zoomAt(c, 1 / 1.4, center))}
            >
              −
            </Button>
            <Button
              type="button"
              size="sm"
              aria-label="Zoom in"
              title="Zoom in"
              disabled={camera.scale >= 4}
              onClick={() => setCamera((c) => zoomAt(c, 1.4, center))}
            >
              +
            </Button>
            <Button type="button" size="sm" aria-label="Fit graph" onClick={() => setCamera(FIT)}>
              Fit
            </Button>
          </fieldset>
        )}
        {children}
      </div>
      {!scene.items.length && <p className="document-graph-map-empty">No documents in this view</p>}
    </div>
  );
}
