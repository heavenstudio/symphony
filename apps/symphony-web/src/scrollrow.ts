// A row of choices that scrolls across where its window is too narrow for it: the header's pages,
// the board's wait strip and its stage tabs on a phone. Three things hold for each. The sides it
// continues past are read from the row itself (`data-overflow`), so the sheet fades only an edge
// with something beyond it (`.scroll-row`, frame.css), and fades the row, not a colour over it, so
// the cue shows on whatever surface is behind. A choice that does not show whole in the row's
// window is marked cut (`data-cut`), and the sheet draws it as its empty shape, so no label is
// ever read in part: what fades at an edge is the shape of a choice, which says there are more.
// The current choice is brought whole into view, clear of a faded edge, when it changes and when
// the row's width, its parent's or its own does, and so is a choice that takes the focus: the
// browser's own scroll to a focused element stops where the row's snap moves it on from, which can
// cut it again.
// The marks are written on every row and read by the sheet at every width: on a desk the header's
// pages scroll where the window is too narrow for the header's one row, and the board's rows wrap
// or fit, so they continue past no edge and are drawn as they were. The current choice's width is
// written on the row too (`--lit`), from which the sheet makes the header's pages' least, so the
// page shown is never cut however short the row: at each draw, and whenever the choice's width
// changes with none, as a theme's font that loads late widens it.

import { useCallback, useLayoutEffect, useRef } from "react";

/** The sides a row continues past. */
export type Sides = "none" | "start" | "end" | "both";

/** The width of a faded edge, the sheet's `--fade` and the row's scroll padding (frame.css). */
export const FADE = 20;

/** The sides a row scrolled to `left`, `width` wide over `full` of content, continues past. A pixel
 * of rounding is no overflow. */
export function overflowSides(left: number, width: number, full: number): Sides {
  const start = left > 1;
  const end = full - width - left > 1;
  if (start) return end ? "both" : "start";
  return end ? "end" : "none";
}

/**
 * Where a row scrolled to `left` (`width` wide over `full`) goes so that the choice between
 * `from` and `to`, in the content's own measure, shows whole and clear of the fade at each side
 * the row continues past: where it is when the choice already does, else the choice at the row's
 * start, a fade's width in, which is where a snap rests it.
 */
export function revealed(
  left: number,
  width: number,
  full: number,
  from: number,
  to: number,
): number {
  const most = Math.max(0, full - width);
  const start = left > 1 ? left + FADE : left;
  const end = most - left > 1 ? left + width - FADE : left + width;
  if (from >= start && to <= end) return left;
  return Math.min(most, Math.max(0, from - FADE));
}

/** What of a row's choice is read and marked. */
export type Choice = Pick<Element, "getBoundingClientRect" | "toggleAttribute">;

/** What of a row is read and moved. */
export type Row = Pick<
  HTMLElement,
  "scrollLeft" | "clientWidth" | "scrollWidth" | "clientLeft" | "dataset" | "getBoundingClientRect"
> & {
  children: ArrayLike<Choice>;
  querySelector(selector: string): Pick<Element, "getBoundingClientRect"> | null;
  style: Pick<CSSStyleDeclaration, "setProperty">;
};

/** The row's current choice: the page or the stage shown, or the filter pressed. */
export const CURRENT = '[aria-current="page"], [aria-pressed="true"]';

/** Where `row`'s window starts in the browser's. */
function edge(row: Row): number {
  return row.getBoundingClientRect().left + row.clientLeft;
}

/** Say on `row` the sides it continues past, and on each of its choices whether it is cut: not
 * whole in the row's window, half a pixel of rounding aside. */
export function mark(row: Row): void {
  row.dataset.overflow = overflowSides(row.scrollLeft, row.clientWidth, row.scrollWidth);
  const from = edge(row) - 0.5;
  const to = from + row.clientWidth + 1;
  for (const choice of Array.from(row.children)) {
    const box = choice.getBoundingClientRect();
    choice.toggleAttribute("data-cut", box.left < from || box.left + box.width > to);
  }
}

/** Say on `row` its current choice's width (`--lit`), and nothing on a row with none: the sheet
 * keeps the header's pages no narrower than it and a fade each side (frame.css). */
export function hold(row: Row): void {
  const item = row.querySelector(CURRENT);
  row.style.setProperty("--lit", item && `${item.getBoundingClientRect().width}px`);
}

/** Bring `item`, `row`'s current choice unless another is given, whole into view; a row with
 * none stays where it is. */
export function reveal(
  row: Row,
  item: Pick<Element, "getBoundingClientRect"> | null = row.querySelector(CURRENT),
): void {
  if (item === null) return;
  const box = item.getBoundingClientRect();
  const from = box.left - edge(row) + row.scrollLeft;
  const next = revealed(row.scrollLeft, row.clientWidth, row.scrollWidth, from, from + box.width);
  if (next !== row.scrollLeft) row.scrollLeft = next;
}

/** What follows a row: `drawn` says its current choice's width, marks the row and, for a row
 * whose widths something follows, watches that choice anew and tells what follows, as a draw may
 * change them all; `shown` reveals the current choice; `stop` ends it all. */
export interface Followed {
  drawn(): void;
  shown(): void;
  stop(): void;
}

/** Follow `row` until it is stopped: it is marked again at each scroll; when its width changes,
 * its current choice's width is said again and the choice revealed; and a choice that takes the
 * focus is revealed as it does. Given `held`, what follows its widths (the header's pages), the
 * row's parent and its current choice are watched too, and `held` is told after each: at once,
 * or for the choice's width alone a frame on. A row given none (the board's) watches its own box
 * alone, so a board drawn anew, its lanes taller or a count wider, never moves a strip its reader
 * scrolled. */
export function followRow(row: HTMLElement, held?: (row: HTMLElement) => void): Followed {
  const again = () => mark(row);
  const focused = (event: FocusEvent) => {
    const choice = Array.from(row.children).find((one) => one.contains(event.target as Node));
    if (choice !== undefined) reveal(row, choice);
    again();
  };
  row.addEventListener("scroll", again, { passive: true });
  row.addEventListener("focusin", focused);
  let lit: Element | null = null;
  let frame = 0;
  const measured = () => {
    cancelAnimationFrame(frame);
    frame = 0;
    hold(row);
    reveal(row);
    again();
    held?.(row);
  };
  // The current choice's width changed and no other box did: it is measured a frame on, as its
  // new least widens the row, which an observer told within the frame it changes in hears of only
  // in the next, reporting an error for the wait.
  const watch = new ResizeObserver((entries) => {
    if (entries.some((entry) => entry.target !== lit)) measured();
    else if (frame === 0) frame = requestAnimationFrame(measured);
  });
  watch.observe(row);
  if (held !== undefined) watch.observe(row.parentElement as Element);
  return {
    drawn() {
      const now = held && row.querySelector(CURRENT);
      if (now !== undefined && now !== lit) {
        if (lit !== null) watch.unobserve(lit);
        if (now !== null) watch.observe(now);
        lit = now;
      }
      hold(row);
      again();
      held?.(row);
    },
    shown: () => reveal(row),
    stop() {
      row.removeEventListener("scroll", again);
      row.removeEventListener("focusin", focused);
      watch.disconnect();
      cancelAnimationFrame(frame);
    },
  };
}

/**
 * The ref of a scrolling row whose current choice is named by `current`: the choice is revealed
 * when that changes, and after every draw the row is followed as drawn (`Followed`), as a count
 * drawn anew changes what it holds; `held` is told of the row then and whenever its widths change.
 */
export function useScrollRow(
  current: string,
  held?: (row: HTMLElement) => void,
): (row: HTMLElement | null) => (() => void) | undefined {
  const follow = useRef<Followed | null>(null);
  const attach = useCallback(
    (row: HTMLElement | null) => {
      if (row === null) return undefined;
      const made = followRow(row, held);
      follow.current = made;
      return () => {
        made.stop();
        follow.current = null;
      };
    },
    [held],
  );
  useLayoutEffect(() => {
    void current;
    follow.current?.shown();
  }, [current]);
  useLayoutEffect(() => follow.current?.drawn());
  return attach;
}
