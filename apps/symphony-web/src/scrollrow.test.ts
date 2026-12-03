import { useRef } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
  CURRENT,
  FADE,
  followRow,
  hold,
  mark,
  overflowSides,
  type Row,
  reveal,
  revealed,
  useScrollRow,
} from "./scrollrow";

// The tests run without a DOM: a row here is 300 px wide at the window's 10 px, its choices 100 px
// wide with no gap, scrolled `left` px. The hook's layout effects run as they are called, and its
// ref starts empty unless a test hands it a row.

vi.mock("react", async (original) => {
  const actual = await original<typeof import("react")>();
  return {
    ...actual,
    useCallback: (made: unknown) => made,
    useRef: vi.fn((current: unknown) => ({ current })),
    useLayoutEffect: (effect: () => void) => effect(),
  };
});

afterEach(() => {
  vi.unstubAllGlobals();
});

/** A row of `count` choices scrolled to `left`, its current choice the one at `current` (none
 * when null), which a test may change. `cut` holds the choices marked cut, by their place; `style`
 * the properties said on it. */
function row(count: number, left: number, current: number | null) {
  const cut = new Set<number>();
  const props = new Map<string, string>();
  const choice = (at: number) => ({
    getBoundingClientRect: () => ({ left: 10 + at * 100 - made.scrollLeft, width: 100 }) as DOMRect,
    toggleAttribute(name: string, on?: boolean) {
      expect(name).toBe("data-cut");
      if (on) cut.add(at);
      else cut.delete(at);
      return on === true;
    },
  });
  const made = {
    scrollLeft: left,
    clientWidth: 300,
    scrollWidth: count * 100,
    clientLeft: 0,
    dataset: {} as DOMStringMap,
    asked: "",
    cut,
    style: {
      getPropertyValue: (name: string) => props.get(name) ?? "",
      setProperty(name: string, value: string | null) {
        if (value === null || value === "") props.delete(name);
        else props.set(name, value);
      },
    },
    children: Array.from({ length: count }, (_, at) => choice(at)),
    current,
    getBoundingClientRect: () => ({ left: 10, width: 300 }) as DOMRect,
    querySelector(selector: string) {
      made.asked = selector;
      return made.current === null ? null : (made.children[made.current] ?? null);
    },
  };
  return made;
}

describe("the sides a row continues past", () => {
  it.each([
    [0, 300, 300, "none"],
    [0, 300, 900, "end"],
    [600, 300, 900, "start"],
    [200, 300, 900, "both"],
    // A row with nothing in it, and one wider than what it holds.
    [0, 0, 0, "none"],
    [0, 300, 120, "none"],
  ])("at %i of a row %i wide over %i is %s", (left, width, full, sides) => {
    expect(overflowSides(left, width, full)).toBe(sides);
  });

  it("takes a pixel of rounding at either end for no overflow", () => {
    expect(overflowSides(1, 300, 900)).toBe("end");
    expect(overflowSides(599, 300, 900)).toBe("start");
    expect(overflowSides(0.6, 300, 301)).toBe("none");
    expect(overflowSides(1.5, 300, 900)).toBe("both");
  });
});

describe("where a row goes to show a choice", () => {
  it("keeps the fade the sheet draws", () => {
    expect(FADE).toBe(20);
  });

  it("stays where the choice already shows whole", () => {
    // The first, at the start, where no fade is.
    expect(revealed(0, 300, 900, 0, 100)).toBe(0);
    // One in the middle, clear of both fades.
    expect(revealed(200, 300, 900, 300, 400)).toBe(200);
    // The last, at the end, where no fade is.
    expect(revealed(600, 300, 900, 800, 900)).toBe(600);
  });

  it("puts a choice cut at the end at the row's start, clear of its fade", () => {
    expect(revealed(0, 300, 900, 250, 350)).toBe(230);
    // Whole, but under the end's fade.
    expect(revealed(0, 300, 900, 190, 290)).toBe(170);
  });

  it("brings back a choice left behind the start", () => {
    expect(revealed(400, 300, 900, 300, 400)).toBe(280);
    // Whole, but under the start's fade.
    expect(revealed(290, 300, 900, 300, 400)).toBe(280);
    // The first goes to the very start.
    expect(revealed(400, 300, 900, 0, 100)).toBe(0);
  });

  it("stops at the row's end for the last choices", () => {
    expect(revealed(0, 300, 900, 800, 900)).toBe(600);
    expect(revealed(0, 300, 900, 700, 800)).toBe(600);
  });

  it("starts a choice wider than the row at its start", () => {
    expect(revealed(0, 300, 900, 400, 800)).toBe(380);
  });

  it("never moves a row that holds all it has", () => {
    expect(revealed(0, 300, 300, 200, 300)).toBe(0);
    expect(revealed(0, 300, 120, 20, 120)).toBe(0);
  });
});

describe("marking a row", () => {
  it("says the sides the row continues past", () => {
    const one = row(9, 200, null);
    mark(one);
    expect(one.dataset.overflow).toBe("both");
    one.scrollLeft = 600;
    mark(one);
    expect(one.dataset.overflow).toBe("start");
  });

  it("marks cut every choice but those whole in the row's window, anew at each call", () => {
    const one = row(9, 0, null);
    mark(one);
    expect([...one.cut]).toEqual([3, 4, 5, 6, 7, 8]);
    one.scrollLeft = 280;
    mark(one);
    // Snapped to the fourth, a fade's width in: it and the fifth are whole, the sixth is cut.
    expect([...one.cut].sort()).toEqual([0, 1, 2, 5, 6, 7, 8]);
    one.scrollLeft = 600;
    mark(one);
    expect([...one.cut].sort()).toEqual([0, 1, 2, 3, 4, 5]);
  });

  it("takes half a pixel of rounding for no cut", () => {
    const one = row(3, 0.4, null);
    mark(one);
    expect([...one.cut]).toEqual([]);
    one.scrollLeft = 0.6;
    mark(one);
    expect([...one.cut]).toEqual([0]);
  });

  it("measures a bordered row's choices from inside its border", () => {
    const one = row(3, 0, null);
    one.clientLeft = 2;
    one.clientWidth = 296;
    // The window is the 296 px inside a 2 px border: the first choice starts under the border and
    // the third ends past the window, where an unbordered row cuts neither.
    mark(one);
    expect([...one.cut]).toEqual([0, 2]);
    const plain = row(3, 0, null);
    mark(plain);
    expect([...plain.cut]).toEqual([]);
  });

  it("says none of a row that holds all it has, and cuts nothing in it", () => {
    const one = row(3, 0, null);
    mark(one);
    expect(one.dataset.overflow).toBe("none");
    expect(one.cut.size).toBe(0);
  });
});

describe("saying the current choice's width on the row", () => {
  it("says it to the fraction of a pixel", () => {
    const one = row(9, 0, 4);
    const shown = one.querySelector(CURRENT);
    one.querySelector = () =>
      shown && { ...shown, getBoundingClientRect: () => ({ width: 64.25 }) as DOMRect };
    hold(one);
    expect(one.style.getPropertyValue("--lit")).toBe("64.25px");
  });

  it("says nothing on a row with no current choice, taking back what was said", () => {
    const one = row(9, 0, 4);
    hold(one);
    expect(one.style.getPropertyValue("--lit")).toBe("100px");
    one.querySelector = () => null;
    hold(one);
    expect(one.style.getPropertyValue("--lit")).toBe("");
  });
});

describe("revealing a row's current choice", () => {
  it("asks the row for the page shown or the filter pressed", () => {
    const one = row(9, 0, 4);
    reveal(one);
    expect(one.asked).toBe(CURRENT);
    expect(CURRENT).toContain('[aria-current="page"]');
    expect(CURRENT).toContain('[aria-pressed="true"]');
  });

  it("scrolls to a choice out of view, measured from the row's own edge", () => {
    const one = row(9, 0, 4);
    reveal(one);
    expect(one.scrollLeft).toBe(380);
    // A row with a border: the choices start past it.
    const bordered = row(9, 0, 4);
    bordered.clientLeft = 2;
    reveal(bordered);
    expect(bordered.scrollLeft).toBe(378);
  });

  it("leaves a row alone whose choice shows or which has none", () => {
    const shown = row(9, 0, 1);
    const set = vi.fn();
    Object.defineProperty(shown, "scrollLeft", { get: () => 0, set });
    reveal(shown);
    expect(set).not.toHaveBeenCalled();
    const none = row(9, 100, null);
    reveal(none);
    expect(none.scrollLeft).toBe(100);
  });
});

/** What an observer is told changed: the boxes it observes whose sizes did. */
type Resized = (entries: { target: unknown }[]) => void;

/** A row as an element in a parent of its own: its listeners, the observer made for it, with what
 * it observes, and the frames asked for and not yet drawn, which `drawn` draws. */
function element(count: number, current: number | null) {
  const listeners = new Map<string, (event?: unknown) => void>();
  const watched: { resized: Resized; observed: unknown[]; disconnected: boolean }[] = [];
  const frames = new Map<number, () => void>();
  let asked = 0;
  vi.stubGlobal("requestAnimationFrame", (next: () => void) => {
    asked += 1;
    frames.set(asked, next);
    return asked;
  });
  vi.stubGlobal("cancelAnimationFrame", (id: number) => frames.delete(id));
  const drawn = () => {
    const due = [...frames.values()];
    frames.clear();
    for (const next of due) next();
  };
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observed: unknown[] = [];
      disconnected = false;
      constructor(readonly resized: Resized) {
        watched.push(this);
      }
      observe(node: unknown) {
        this.observed.push(node);
      }
      unobserve(node: unknown) {
        this.observed = this.observed.filter((one) => one !== node);
      }
      disconnect() {
        this.disconnected = true;
      }
    },
  );
  const node = Object.assign(row(count, 0, current), {
    isConnected: true,
    parentElement: { header: true } as unknown,
    addEventListener: (name: string, heard: (event?: unknown) => void) =>
      listeners.set(name, heard),
    removeEventListener: (name: string) => listeners.delete(name),
  });
  return { node, as: node as unknown as HTMLElement & Row, listeners, watched, frames, drawn };
}

describe("following a row", () => {
  it("marks it at each scroll and reveals its choice when its parent's width changes, until ended", () => {
    const { node, as, listeners, watched, frames } = element(9, 4);
    const follow = followRow(as, vi.fn());
    expect(watched[0]?.observed).toEqual([node, node.parentElement]);
    follow.drawn();
    expect(watched[0]?.observed).toEqual([node, node.parentElement, node.children[4]]);
    // The parent narrows, as a panel opens beside the header the row is in.
    watched[0]?.resized([{ target: node.parentElement }]);
    expect(node.scrollLeft).toBe(380);
    expect(node.dataset.overflow).toBe("both");
    node.scrollLeft = 600;
    listeners.get("scroll")?.();
    expect(node.dataset.overflow).toBe("start");
    expect([...node.cut].sort()).toEqual([0, 1, 2, 3, 4, 5]);
    watched[0]?.resized([{ target: node.children[4] }]);
    follow.stop();
    expect(listeners.size).toBe(0);
    expect(watched[0]?.disconnected).toBe(true);
    expect(frames.size).toBe(0);
  });

  it("says its current choice's width again, and tells what follows, when the row's changes", () => {
    const { node, as, watched, frames } = element(9, 4);
    const held = vi.fn();
    followRow(as, held);
    watched[0]?.resized([{ target: node }]);
    expect(node.style.getPropertyValue("--lit")).toBe("100px");
    expect(held).toHaveBeenCalledExactlyOnceWith(node);
    expect(frames.size).toBe(0);
  });

  it("after a draw says the choice's width, marks the row and tells what follows", () => {
    const { node, as } = element(9, 4);
    const held = vi.fn();
    followRow(as, held).drawn();
    expect(node.style.getPropertyValue("--lit")).toBe("100px");
    expect(node.dataset.overflow).toBe("end");
    expect(held).toHaveBeenCalledExactlyOnceWith(node);
  });

  it("measures its current choice grown with no draw a frame on, once however often told", () => {
    const { node, as, watched, frames, drawn } = element(9, 4);
    const held = vi.fn();
    followRow(as, held).drawn();
    // The shown page grows with no draw, as a theme's font loaded late widens it.
    const shown = node.children[4];
    if (shown === undefined) throw new Error("the row has no fifth choice");
    shown.getBoundingClientRect = () => ({ left: 410, width: 131.5 }) as DOMRect;
    watched[0]?.resized([{ target: shown }]);
    watched[0]?.resized([{ target: shown }]);
    expect(node.style.getPropertyValue("--lit")).toBe("100px");
    expect(frames.size).toBe(1);
    drawn();
    expect(node.style.getPropertyValue("--lit")).toBe("131.5px");
    expect(held).toHaveBeenCalledTimes(2);
  });

  it("measures at once when another box's width changes too, the frame asked for given up", () => {
    const { node, as, watched, frames, drawn } = element(9, 4);
    const held = vi.fn();
    followRow(as, held).drawn();
    watched[0]?.resized([{ target: node.children[4] }]);
    expect(frames.size).toBe(1);
    watched[0]?.resized([{ target: node.children[4] }, { target: node }]);
    expect(frames.size).toBe(0);
    expect(held).toHaveBeenCalledTimes(2);
    drawn();
    expect(held).toHaveBeenCalledTimes(2);
  });

  it("watches the choice made current in place of the one before, and none with none", () => {
    const { node, as, watched } = element(9, 4);
    const follow = followRow(as, vi.fn());
    const parent = node.parentElement;
    follow.drawn();
    follow.drawn();
    expect(watched[0]?.observed).toEqual([node, parent, node.children[4]]);
    node.current = 6;
    follow.drawn();
    expect(watched[0]?.observed).toEqual([node, parent, node.children[6]]);
    node.current = null;
    follow.drawn();
    expect(watched[0]?.observed).toEqual([node, parent]);
    node.current = 2;
    follow.drawn();
    expect(watched[0]?.observed).toEqual([node, parent, node.children[2]]);
  });

  it("given nothing to tell, watches its own box alone, as a board's strip is followed", () => {
    const { node, as, watched } = element(9, 4);
    const follow = followRow(as);
    follow.drawn();
    expect(watched[0]?.observed).toEqual([node]);
    node.current = 6;
    follow.drawn();
    expect(watched[0]?.observed).toEqual([node]);
    // Its own box resized, as the window turns, it brings its current choice into view.
    watched[0]?.resized([{ target: node }]);
    expect(node.scrollLeft).toBe(580);
  });

  it("given nothing to tell, moves no strip its reader scrolled when its board is drawn anew", () => {
    const { node, as, listeners } = element(9, 4);
    const follow = followRow(as);
    follow.drawn();
    // The reader scrolls the strip on a phone, the current chip out of view.
    node.scrollLeft = 600;
    listeners.get("scroll")?.();
    // A task lands: the board draws again, its lanes taller and a count wider.
    follow.drawn();
    follow.drawn();
    expect(node.scrollLeft).toBe(600);
    expect(node.dataset.overflow).toBe("start");
    expect(node.style.getPropertyValue("--lit")).toBe("100px");
  });

  it("reveals its current choice when asked", () => {
    const { node, as } = element(9, 6);
    followRow(as).shown();
    expect(node.scrollLeft).toBe(580);
  });

  it("tells nothing where it is given nothing to tell", () => {
    const { node, as, watched } = element(3, 0);
    followRow(as);
    expect(() => watched[0]?.resized([{ target: node }])).not.toThrow();
  });
});

describe("a choice that takes the focus", () => {
  it("is revealed and the row marked, whichever part of it the focus lands on", () => {
    const { node, as, listeners } = element(9, 0);
    const follow = followRow(as);
    const inside = {};
    const choices = node.children.map((choice, at) => ({
      ...choice,
      contains: (target: unknown) => target === choices[at] || (at === 7 && target === inside),
    }));
    node.children = choices;
    listeners.get("focusin")?.({ target: choices[2] });
    // The third starts 200 in: at the row's start, a fade's width in.
    expect(node.scrollLeft).toBe(180);
    expect(node.dataset.overflow).toBe("both");
    expect(node.cut.has(2)).toBe(false);
    listeners.get("focusin")?.({ target: inside });
    expect(node.scrollLeft).toBe(600);
    expect(node.dataset.overflow).toBe("start");
    // A focus that is none of the row's choices moves nothing.
    listeners.get("focusin")?.({ target: {} });
    listeners.get("focusin")?.({ target: null });
    expect(node.scrollLeft).toBe(600);
    follow.stop();
    expect(listeners.size).toBe(0);
  });
});

describe("a scrolling row's ref", () => {
  it("follows the row it is given until that row goes", () => {
    const attach = useScrollRow("review");
    const follow = vi.mocked(useRef).mock.results.at(-1)?.value as { current: unknown };
    expect(attach(null)).toBeUndefined();
    const { node, as, listeners, watched } = element(9, 6);
    const detach = attach(as);
    expect(listeners.has("scroll")).toBe(true);
    watched[0]?.resized([{ target: node }]);
    expect(node.scrollLeft).toBe(580);
    detach?.();
    expect(listeners.size).toBe(0);
    expect(watched[0]?.disconnected).toBe(true);
    expect(follow.current).toBeNull();
  });

  it("draws with no row yet without touching one", () => {
    expect(() => useScrollRow("")).not.toThrow();
  });

  it("at each draw reveals its row's choice and follows the row as drawn", () => {
    const held = vi.fn();
    const attach = useScrollRow("review", held);
    const follow = vi.mocked(useRef).mock.results.at(-1)?.value;
    const { node, as, watched } = element(9, 4);
    attach(as);
    // The next draw, with the row attached.
    vi.mocked(useRef).mockReturnValueOnce(follow);
    useScrollRow("people", held);
    expect(node.scrollLeft).toBe(380);
    expect(node.style.getPropertyValue("--lit")).toBe("100px");
    expect(node.dataset.overflow).toBe("both");
    expect(watched[0]?.observed).toContain(node.children[4]);
    expect(held).toHaveBeenCalledExactlyOnceWith(node);
  });
});
