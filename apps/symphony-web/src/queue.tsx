// The complete review queue: what waits on the owner, by the document folders' topics, the comments
// held on documents that wait on the reader to pass them on, then what to spot-check and what waits
// on an agent. The board's feed invalidates it, and so does a held comment's move (`held`); rows
// mount their contents near the viewport, while each group's anchor stays for the home's links.
// A held comment's row leads to it on its document's page, where its words and Pass on are: the
// queue carries neither.

import { Fragment, useEffect, useRef, useState } from "react";
import { useFreshen } from "./board-page";
import { Button } from "./button";
import { answered, boardItem, drawn, failed, keepLater, QUEUE, readKept } from "./cache";
import { PostponeControls } from "./postpone";
import { href, scoped } from "./project";
import { getIf, said } from "./request";
import { scrollAnchor } from "./route";
import { field, list } from "./shared";
import { Backoff, NEVER_ANSWERED } from "./state";
import { load, save } from "./storage";
import { TaskTag } from "./task-tag";
import { retryWait, tick } from "./timing";
import { failed as failedRead, ready } from "./trouble";
import { drawnHeight, drawnStyle, NearViewport, rememberDrawn } from "./viewport";
import {
  ASK_LATE_SECONDS,
  type Card,
  type Queue,
  type QueueAsk,
  type QueueHeld,
  type QueueItem,
} from "./wire";

/**
 * The feed's regions that move the queue: its items and their order, in each of its groups, and a
 * comment held on a document moved.
 */
const REGIONS = [
  "queue-item",
  "queue-item-order",
  "spot-check",
  "spot-check-order",
  "agent-queue",
  "agent-queue-order",
  "held",
];

/** Whether a feed event moves the queue. */
export function changed(delta: unknown): boolean {
  return list(field(delta, "changes")).some((change) =>
    REGIONS.includes(field(change, "region") as string),
  );
}

const isText = (value: unknown): value is string => typeof value === "string";
const isOptionalText = (value: unknown) => value === undefined || value === null || isText(value);

function isCard(value: unknown): value is Card {
  const after = field(value, "after");
  return (
    ["slug", "doc", "doc_title", "title", "why"].every((key) => isText(field(value, key))) &&
    ["posted", "task"].every((key) => isOptionalText(field(value, key))) &&
    [undefined, true, false].includes(field(value, "postponed") as boolean | undefined) &&
    (after === undefined || (Array.isArray(after) && after.every(isText)))
  );
}

const isOptionalNumber = (value: unknown) =>
  value === undefined || value === null || typeof value === "number";

/** An item's ask: none, or its number, when it was said and, when held, by whom and since when. */
function isOptionalAsk(value: unknown): boolean {
  if (value === undefined || value === null) return true;
  return (
    ["id", "asked"].every((key) => typeof field(value, key) === "number") &&
    isOptionalText(field(value, "holder")) &&
    isOptionalNumber(field(value, "held"))
  );
}

function isItem(value: unknown): value is QueueItem {
  return (
    ["href", "path", "slug", "title", "kind", "text"].every((key) => isText(field(value, key))) &&
    isOptionalText(field(value, "branch")) &&
    isOptionalAsk(field(value, "ask"))
  );
}

/** A held comment's row: its number, where it is, its document's title and who wrote it. */
function isHeld(value: unknown): value is QueueHeld {
  return (
    Number.isSafeInteger(field(value, "id")) &&
    ["href", "doc_title", "author"].every((key) => isText(field(value, key)))
  );
}

/** `seconds` as `just tasks asks` says them: whole minutes, and hours past the hour. */
export function minutes(seconds: number): string {
  const whole = Math.floor(Math.max(0, seconds) / 60);
  const [hours, rest] = [Math.floor(whole / 60), whole % 60];
  if (hours === 0) return `${rest} min`;
  return rest === 0 ? `${hours} h` : `${hours} h ${rest} min`;
}

/** Whether an ask said at `asked` is late at `now`, both in seconds since the epoch. */
export function askLate(asked: number, now: number): boolean {
  return now - asked >= ASK_LATE_SECONDS;
}

/**
 * An open ask at `now` (seconds since the epoch), as `just tasks asks` says one: how long it has
 * waited, late past the board's bound, and who holds it and for how long, nobody said as that.
 */
export function askLine(ask: QueueAsk, now: number): string {
  const age = `${minutes(now - ask.asked)}${askLate(ask.asked, now) ? ", late" : ""}`;
  const holder = ask.holder ?? null;
  const held = ask.held ?? null;
  if (holder === null) return `${age} · held by nobody`;
  return held === null
    ? `${age} · held by ${holder}`
    : `${age} · held by ${holder} for ${minutes(now - held)}`;
}

/** The line of a row whose card has an open ask on the board; `data-late` once it is late. */
export function AskLine({ ask, now }: { ask: QueueAsk; now: number }) {
  return (
    <p className="queue-ask muted" data-ask={ask.id} data-late={askLate(ask.asked, now)}>
      {askLine(ask, now)}
    </p>
  );
}

/**
 * The queue as this client reads it, or none for a value without what the page draws: the server's
 * answer and the copy this device kept alike, as Rust's serde refuses one. A field the page does
 * not draw is the server's to add or leave out (`branches`, a card's summary and pictures).
 */
export function readQueue(value: unknown): Queue | null {
  const [waiting, spot, agent] = ["waiting", "spot_check", "agent"].map((key) => field(value, key));
  const held = field(value, "held");
  return Array.isArray(waiting) &&
    waiting.every(isCard) &&
    [spot, agent].every((group) => Array.isArray(group) && group.every(isItem)) &&
    (held === undefined || (Array.isArray(held) && held.every(isHeld)))
    ? (value as Queue)
    : null;
}

/** The topic a card's document gives it in the queue: the folder under `docs/`, else `docs`. */
export function queueCategory(path: string): string {
  let rest = path;
  if (rest.startsWith("@")) {
    const slash = rest.indexOf("/");
    rest = slash < 0 ? rest : rest.slice(slash + 1);
  }
  if (!rest.startsWith("docs/")) return "docs";
  const inside = rest.slice("docs/".length);
  const slash = inside.indexOf("/");
  return slash < 0 ? "docs" : inside.slice(0, slash);
}

/** How many of `paths` each topic holds, by topic in order. */
export function counts(paths: string[]): Map<string, number> {
  const found = new Map<string, number>();
  for (const path of paths) {
    const topic = queueCategory(path);
    found.set(topic, (found.get(topic) ?? 0) + 1);
  }
  return new Map([...found].sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0)));
}

/** A topic chosen before that this queue no longer has shows all, not an empty group. */
export function active(selected: string, topics: Map<string, number>): string {
  return topics.has(selected) ? selected : "";
}

/** The cards of what waits on the owner its group shows with the topic `selected`. */
export function visible(items: Card[], selected: string): Card[] {
  const topic = active(selected, counts(items.map((card) => card.doc)));
  return items.filter((card) => topic === "" || queueCategory(card.doc) === topic);
}

/** A card among those waiting: its document and its anchor, as another's `after` names it. */
export const cardKey = (card: Card): string => `${card.doc}#${card.slug}`;

/**
 * A root's reason as its row says it: no count of the cards waiting on it, which the tree draws
 * under it ("design · gates 3 cards" is "design", "design · gates 2 items and 1 card" is "design ·
 * gates 2 items"). Home, which draws no tree, says the count the server sends.
 */
export function rootWhy(why: string): string {
  const gates = "design · gates ";
  if (!why.startsWith(gates)) return why;
  const said = why
    .slice(gates.length)
    .split(" and ")
    .filter((count) => !/^\d+ cards?$/.test(count));
  return said.length === 0 ? "design" : `${gates}${said.join(" and ")}`;
}

/**
 * Where the tree's lines run, in px from a row's left (queue.css draws the rows to them): the
 * middle of a root's rank, where a card under another starts its title at each step in (one step
 * further a level), how far past that start the line to the cards under it runs, and the lanes
 * outside the ranks a root's line takes when another root stands between it and a card under it:
 * the first nearest the ranks, each next a step nearer the row's edge, as many as fit before it.
 */
const RANK_MIDDLE = 24;
const TITLE = 46;
const STEP = 30;
const UNDER_TITLE = 9;
const OUTSIDE = 6;
const OUTSIDE_STEP = 4;
const LANES = 2;

/** Where the title of a card `depth` steps in starts: a root's, and one a step in, both at TITLE. */
export const titleAt = (depth: number): number => TITLE + STEP * Math.max(0, depth - 1);

/** The lane the lines from a card `depth` steps in run down. */
const laneOf = (depth: number): number =>
  depth === 0 ? RANK_MIDDLE : titleAt(depth) + UNDER_TITLE;

/**
 * A stretch of line in a row: from a root's rank down (`rank`), from beside it out to a lane
 * outside the ranks and down (`outside`), from under a card's words down (`under`), through
 * the row (`through`), or down to its first line and across to its title (`into`).
 */
export interface Rail {
  kind: "rank" | "outside" | "under" | "through" | "into";
  /** The lane, in px from the row's left. */
  x: number;
}

/** A card of what waits on the owner as the queue draws it, in the tree its `after` makes. */
export interface TreeRow {
  card: Card;
  /** Its number among the roots shown; none for a card drawn under another. */
  rank: number | null;
  /** How many steps in it is drawn: none for a root, one under a root, one more a level. */
  depth: number;
  /** Whether lines leave it to cards drawn under it: a root's rank is filled. */
  gates: boolean;
  /** Whether it is drawn under a card of another document, whose title it then says. */
  elsewhere: boolean;
  /** The titles of the cards whose lines lead to it, in the queue's order. */
  from: string[];
  /** The cards it waits on that no line of its leads to, by key: not shown, or past another. */
  after: string[];
  rails: Rail[];
}

/** A line of the tree: from the card at `from` to the card at `to`, outside the ranks or not. */
interface Line {
  from: number;
  to: number;
  outside: boolean;
}

/** Whether line `b` starts inside line `a` and ends after it: two lines outside the ranks cross. */
const crosses = (a: Line, b: Line): boolean => a.from < b.from && b.from < a.to && a.to < b.to;

/**
 * The lane outside the ranks each root's lines take among `lines`, by its number from the ranks: the
 * first, or the one past the furthest of the roots whose lines start inside its own.
 */
function lanes(lines: Line[]): Map<number, number> {
  const ends = new Map<number, number>();
  for (const { from, to } of lines.filter((line) => line.outside)) {
    ends.set(from, Math.max(ends.get(from) ?? 0, to));
  }
  const roots = [...ends.keys()].sort((a, b) => b - a);
  const lane = new Map<number, number>();
  for (const root of roots) {
    const end = ends.get(root) ?? root;
    const inside = roots.filter((other) => other > root && other < end);
    lane.set(root, 1 + Math.max(0, ...inside.map((other) => lane.get(other) ?? 0)));
  }
  return lane;
}

/**
 * The cards shown (`cards`, in the queue's order) as the tree their `after` makes. A card is drawn
 * under the last of the cards it waits on whose line reaches it, a step further in than that one,
 * and takes a line from each: a root's from its rank, by a lane outside the ranks when another root
 * stands between them; another's from under its title, unless a card no further in stands between
 * them, when the card says it waits on it instead, as it does for one that is not shown or comes
 * after it. No line outside the ranks crosses another line: two run one inside the other or apart,
 * the nearest roots taking the LANES first, and one is not drawn into a card that a line from
 * inside the ranks runs on past, unless it places the card. A card no line reaches is a root,
 * numbered in its turn.
 */
export function tree(cards: Card[]): TreeRow[] {
  const at = new Map(cards.map((card, index) => [cardKey(card), index]));
  const rows: TreeRow[] = [];
  const lines: Line[] = [];
  /** The card each is drawn under, by its place; none for a root. */
  const parents: (number | null)[] = [];
  for (const [index, card] of cards.entries()) {
    /** Each card it waits on, by key, and the line that would reach it: none past another. */
    const ways = [...new Set(card.after ?? [])].map((key): [string, Line | null] => {
      const from = at.get(key);
      if (from === undefined || from >= index) return [key, null];
      const depth = rows[from]?.depth ?? 0;
      const between = rows.slice(from + 1, index);
      const outside = depth === 0 && between.some((row) => row.depth === 0);
      const reaches = depth === 0 || between.every((row) => row.depth > depth);
      return [key, reaches ? { from, to: index, outside } : null];
    });
    // The nearest roots take the lanes outside the ranks first.
    const taken = new Set<Line>();
    const outside = ways.flatMap(([, line]) => (line?.outside ? [line] : []));
    for (const line of outside.sort((a, b) => b.from - a.from)) {
      const others = [...lines, ...taken].filter((other) => other.outside);
      const apart = others.every((other) => !crosses(other, line) && !crosses(line, other));
      if (apart && Math.max(...lanes([...others, line]).values()) <= LANES) taken.add(line);
    }
    const after: string[] = [];
    const reached: number[] = [];
    for (const [key, line] of ways) {
      if (line === null || (line.outside && !taken.has(line))) {
        after.push(key);
      } else {
        lines.push(line);
        reached.push(line.from);
      }
    }
    const parent = reached.length === 0 ? null : Math.max(...reached);
    parents.push(parent);
    const under = parent === null ? null : (rows[parent] ?? null);
    rows.push({
      card,
      rank: under === null ? rows.filter((row) => row.rank !== null).length + 1 : null,
      depth: under === null ? 0 : under.depth + 1,
      gates: false,
      elsewhere: under !== null && under.card.doc !== card.doc,
      from: [],
      after,
      rails: [],
    });
  }
  // A line from inside the ranks runs on past the card `to` with no line of its lane into it.
  const passed = (to: number) =>
    lines.some(
      (other) =>
        !other.outside &&
        other.from < to &&
        to < other.to &&
        !lines.some((into) => into.from === other.from && into.to === to),
    );
  const drawn = lines.filter((line) => {
    const [row, root] = [rows[line.to], rows[line.from]];
    if (!line.outside || line.from === parents[line.to] || !passed(line.to) || !row || !root) {
      return true;
    }
    row.after.push(cardKey(root.card));
    return false;
  });
  const lane = lanes(drawn);
  const rail = (index: number, kind: Rail["kind"], x: number) => {
    const row = rows[index];
    if (row && !row.rails.some((one) => one.kind === kind && one.x === x)) {
      row.rails.push({ kind, x });
    }
  };
  for (const { from, to, outside: out } of drawn) {
    const parent = rows[from];
    if (!parent) continue;
    parent.gates = parent.depth === 0;
    const x = out ? OUTSIDE - OUTSIDE_STEP * ((lane.get(from) ?? 1) - 1) : laneOf(parent.depth);
    rail(from, out ? "outside" : parent.depth === 0 ? "rank" : "under", x);
    for (let through = from + 1; through < to; through++) rail(through, "through", x);
    rail(to, "into", x);
  }
  for (const { from, to } of [...drawn].sort((a, b) => a.from - b.from)) {
    const source = rows[from];
    if (source) rows[to]?.from.push(source.card.title);
  }
  return rows;
}

/** Where this device keeps the topic chosen in what waits on the owner. */
const CATEGORY = "review:queue:you:category";

/** The topic this device chose in what waits on the owner; all (empty) when it chose none. */
export function chosenTopic(): string {
  return load(CATEGORY) ?? "";
}

/** Keep `topic` as this device's choice; empty for all. */
export function chooseTopic(topic: string): void {
  save(CATEGORY, topic);
}

/**
 * Where this browser keeps how many rows each group showed when the queue last drew, as `WAITING
 * SPOT AGENT`; the groups' heights are kept as `queue:ANCHOR` (`drawnHeight`).
 */
const ROWS = "queue-rows";

/** The rows `kept` (as ROWS holds them) gives each group, none for one it does not say. */
export function recallRows(kept: string): (number | null)[] {
  const rows = kept.split(/\s+/).filter((word) => word !== "");
  return [0, 1, 2].map((at) => {
    const word = rows[at];
    // As Rust reads a count: digits, an optional `+` before them.
    return word !== undefined && /^\+?\d+$/.test(word) ? Number(word) : null;
  });
}

/** Where this browser keeps how many held comments the queue listed when it last drew. */
const HELD_ROWS = "queue-held-rows";

/** The rows each group showed, as ROWS keeps them. */
export function keepRows([waiting, spot, agent]: [number, number, number]): string {
  return `${waiting} ${spot} ${agent}`;
}

/** The queue's groups in their order: each one's anchor, and the rows it is guessed to show. */
const GROUPS: [string, number][] = [
  ["you", 4],
  ["spot", 2],
  ["agent", 2],
];

/**
 * A row of the queue while it loads; a card waiting on the owner has its rank and Later too, and
 * one drawn under another (`waits`) is its title's line alone.
 */
function GhostRow({ ranked = false, waits = false }: { ranked?: boolean; waits?: boolean }) {
  if (waits) {
    return (
      <div className="ghost-row ghost-waits">
        <span className="bone" style={{ "--w": "50%" } as React.CSSProperties} />
      </div>
    );
  }
  return (
    <div className="ghost-row">
      {ranked && <span className="ghost-rank">{" "}</span>}
      <div>
        <span className="bone" style={{ "--w": "66%" } as React.CSSProperties} />
        <div>
          <span className="bone" style={{ "--w": "44%" } as React.CSSProperties} />
        </div>
        {ranked && <span className="ghost-field ghost-later" />}
      </div>
    </div>
  );
}

/**
 * The queue before its read: each group's card with its heading and as many rows as it showed
 * last, at the height it took in a window as wide; else the rows it is likely to hold. The held
 * comments' group, after what waits on the owner, only where it listed some last.
 */
function GhostQueue() {
  const rows = recallRows(load(ROWS) ?? "");
  const [held] = recallRows(load(HELD_ROWS) ?? "");
  return (
    <>
      {GROUPS.map(([id, guess], group) => (
        <Fragment key={id}>
          <div
            className="card ghost-group"
            data-for={id}
            style={drawnStyle(drawnHeight(`queue:${id}`))}
          >
            <div>
              <span className="bone" style={{ "--w": "12ch" } as React.CSSProperties} />
            </div>
            {/* What waits on the owner opens on its topic chips. */}
            {group === 0 && (
              <div className="ghost-chips">
                <span className="ghost-pill">
                  <span className="bone" style={{ "--w": "4ch" } as React.CSSProperties} />
                </span>
                <span className="ghost-pill">
                  <span className="bone" style={{ "--w": "6ch" } as React.CSSProperties} />
                </span>
              </div>
            )}
            {/* A group that showed none says so in a line. */}
            {rows[group] === 0 && (
              <div className="ghost-none">
                <span className="bone" style={{ "--w": "14ch" } as React.CSSProperties} />
              </div>
            )}
            {Array.from({ length: Math.min(rows[group] ?? guess, 12) }, (_, n) => (
              // biome-ignore lint/suspicious/noArrayIndexKey: the ghost rows are alike
              <GhostRow key={n} ranked={group === 0} />
            ))}
          </div>
          {group === 0 && (held ?? 0) > 0 && <GhostHeld rows={held ?? 0} />}
        </Fragment>
      ))}
    </>
  );
}

/** The held comments' group while the queue loads: its heading and `rows` rows. */
function GhostHeld({ rows }: { rows: number }) {
  return (
    <div className="card ghost-group" data-for="held" style={drawnStyle(drawnHeight("queue:held"))}>
      <div>
        <span className="bone" style={{ "--w": "12ch" } as React.CSSProperties} />
      </div>
      {Array.from({ length: Math.min(rows, 12) }, (_, n) => (
        // biome-ignore lint/suspicious/noArrayIndexKey: the ghost rows are alike
        <GhostRow key={n} />
      ))}
    </div>
  );
}

/** The topic chips of what waits on the owner: All, then each topic with its count. */
export function CategoryChips({
  topics,
  selected,
  onSelect,
}: {
  topics: Map<string, number>;
  selected: string;
  onSelect: (topic: string) => void;
}) {
  const chosen = active(selected, topics);
  const total = [...topics.values()].reduce((sum, count) => sum + count, 0);
  return (
    // biome-ignore lint/a11y/useSemanticElements: a group of toggles, as the Dioxus page draws it
    <div className="queue-categories" role="group" aria-label="Review categories">
      <Button size="sm" aria-pressed={chosen === ""} data-category="" onClick={() => onSelect("")}>
        {`All (${total})`}
      </Button>
      {[...topics].map(([topic, count]) => (
        <Button
          key={topic}
          size="sm"
          aria-pressed={chosen === topic}
          data-category={topic}
          onClick={() => onSelect(topic)}
        >
          {`${topic} (${count})`}
        </Button>
      ))}
    </div>
  );
}

/** What waits on the owner, ranked, with the topic chips and each card's Later. */
export function WaitingQueue({
  items,
  selected,
  onSelect,
}: {
  items: Card[];
  selected: string;
  onSelect: (topic: string) => void;
}) {
  const topics = counts(items.map((card) => card.doc));
  const shown = visible(items, selected);
  const chosen = active(selected, topics);
  return (
    <section id="you" className="card queue-group">
      <h2>{`Waiting on you (${items.length})`}</h2>
      <CategoryChips topics={topics} selected={chosen} onSelect={onSelect} />
      {chosen !== "" && (
        <p className="queue-filter-count muted" role="status">
          {`Showing ${shown.length} of ${items.length}`}
        </p>
      )}
      <ol className="queue-list ranked">
        {items.length === 0 && <li className="muted">nothing to decide</li>}
        {tree(shown).map((row) => (
          <TreeItem key={cardKey(row.card)} row={row} />
        ))}
      </ol>
    </section>
  );
}

/** The cards `keys` names, each its slug linked to it, after the word "after". */
function After({ keys }: { keys: string[] }) {
  return (
    <span className="queue-after">
      {"after "}
      {keys.map((key, at) => (
        <Fragment key={key}>
          {at > 0 && ", "}
          <a href={href(`/${key}`)}>{key.slice(key.lastIndexOf("#") + 1)}</a>
        </Fragment>
      ))}
    </span>
  );
}

/**
 * A card of the tree: a root ranked, with its document, the triage's reason and its Later, which
 * takes the cards under it along; a card under another its title alone, its document where that is
 * not the other's, and the lines that lead to it, which a screen reader hears in its link's name.
 */
function TreeItem({ row }: { row: TreeRow }) {
  const { card, rank, depth } = row;
  const key = cardKey(card);
  const named = row.from.length > 0 ? `${card.title}, after ${row.from.join(", ")}` : undefined;
  const link = (
    <a href={href(`/${key}`)} aria-label={named}>
      {card.title}
    </a>
  );
  return (
    <li
      data-card={key}
      data-depth={depth}
      data-joined={row.rails.some((one) => one.kind === "through" || one.kind === "into")}
    >
      {row.rails.map((one) => (
        <span
          key={`${one.kind}${one.x}`}
          className="queue-rail"
          data-kind={one.kind}
          style={{ "--x": `${one.x}px`, "--to": `${titleAt(depth)}px` } as React.CSSProperties}
          aria-hidden="true"
        />
      ))}
      {rank === null ? (
        <NearViewport height={28} ghost={<GhostRow waits />}>
          <div className="queue-row queue-waits" style={{ paddingLeft: `${titleAt(depth)}px` }}>
            <div>
              {link}
              {row.elsewhere && <span className="queue-doc muted">{card.doc_title}</span>}
              {row.after.length > 0 && <After keys={row.after} />}
              <TaskTag task={card.task} />
            </div>
          </div>
        </NearViewport>
      ) : (
        <NearViewport height={64} ghost={<GhostRow ranked />}>
          <div className="queue-row">
            <span className="queue-rank" data-gates={row.gates}>
              {rank}
            </span>
            <div>
              {link}
              <p className="muted">
                {`${card.doc_title} · ${rootWhy(card.why)}`}
                {row.after.length > 0 && (
                  <>
                    {" · "}
                    <After keys={row.after} />
                  </>
                )}
              </p>
              <TaskTag task={card.task} />
              <PostponeControls
                path={card.doc}
                slug={card.slug}
                postponed={card.postponed === true}
              />
            </div>
          </div>
        </NearViewport>
      )}
    </li>
  );
}

/**
 * The comments held on documents that wait on the reader to pass them on, oldest first: each its
 * document's title, leading to it on its page, and who wrote it.
 */
export function HeldGroup({ items }: { items: QueueHeld[] }) {
  return (
    <section id="held" className="card queue-group">
      <h2>{`Held comments (${items.length})`}</h2>
      <ul className="queue-list">
        {items.map((item) => (
          <li key={item.id} data-held={item.id}>
            <NearViewport height={64} ghost={<GhostRow />}>
              <div className="queue-row">
                <div>
                  <a href={href(item.href)}>{item.doc_title}</a>
                  <p className="muted">{item.author}</p>
                </div>
              </div>
            </NearViewport>
          </li>
        ))}
      </ul>
    </section>
  );
}

/**
 * A group of the queue below what waits on the owner: to spot-check, or waiting on an agent, where
 * a card with an open ask on the board says how long it has waited and who holds it.
 */
export function QueueGroup({
  id,
  title,
  items,
  empty,
  now,
}: {
  id: string;
  title: string;
  items: QueueItem[];
  empty: string;
  /** Now, in seconds since the epoch: the moment each row's ask is aged at. */
  now: number;
}) {
  return (
    <section id={id} className="card queue-group">
      <h2>{`${title} (${items.length})`}</h2>
      <ul className="queue-list">
        {items.length === 0 && <li className="muted">{empty}</li>}
        {items.map((item) => (
          <li key={item.href} data-card={`${item.path}#${item.slug}`}>
            <NearViewport height={72} ghost={<GhostRow />}>
              <div className="queue-row">
                <div>
                  <a href={href(item.href)}>{item.title}</a>
                  {item.branch !== undefined && item.branch !== null ? (
                    <p className="muted">
                      <span className="chip">{item.branch}</span>
                      {` ${item.path}`}
                    </p>
                  ) : (
                    <>
                      {item.kind !== "" && <span className="chip">{item.kind}</span>}
                      {item.text !== "" && <p className="muted">{item.text}</p>}
                    </>
                  )}
                  {item.ask !== undefined && item.ask !== null && (
                    <AskLine ask={item.ask} now={now} />
                  )}
                </div>
              </div>
            </NearViewport>
          </li>
        ))}
      </ul>
    </section>
  );
}

/** What a check of the queue tells the page. */
export interface QueueCheck {
  /** The queue answered, with its tag and the value as read; none for a `304` of the copy shown. */
  answered(read: Queue | null, etag: string, value: unknown): void;
  /** A read failed, or answered what is not a queue: said, and asked again after a wait. */
  failed(said: string): void;
}

/**
 * Reads the queue at `url`, naming the tag of the copy shown (`etag`), until it answers or `signal`
 * ends it: a read that fails, or whose answer the guard refuses, is asked again, waiting longer
 * each time (`Backoff`, through `wait`).
 */
export async function checkQueue(
  url: string,
  etag: () => string,
  signal: AbortSignal,
  check: QueueCheck,
  wait: typeof retryWait = retryWait,
): Promise<void> {
  const backoff = new Backoff();
  while (!signal.aborted) {
    try {
      const answer = await getIf(url, etag(), signal);
      if (signal.aborted) return;
      if (answer.same) {
        check.answered(null, "", null);
      } else {
        const read = readQueue(answer.value);
        if (read === null) throw new Error("The queue's answer is not a queue");
        check.answered(read, answer.etag, answer.value);
      }
      return;
    } catch (failure) {
      if (signal.aborted) return;
      check.failed(said(failure));
    }
    await wait(backoff, NEVER_ANSWERED, signal);
  }
}

/**
 * The queue: the copy this device kept is drawn at once, and checked once the board's read has
 * started the feed (`refreshed` counts the board's reads; the feed's queue events add to it).
 */
export function QueuePage({ scope, refreshed }: { scope: string; refreshed: number }) {
  const [queue, setQueue] = useState<Queue | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [selected, setSelected] = useState(chosenTopic);
  const [located, setLocated] = useState(false);
  const etag = useRef("");
  const shownQueue = useRef<Queue | null>(null);
  const freshen = useFreshen();
  // The asks' ages are read again each minute.
  const [now, setNow] = useState(() => Date.now() / 1000);
  useEffect(() => {
    const controller = new AbortController();
    void (async () => {
      while (!controller.signal.aborted) {
        await tick(controller.signal);
        if (!controller.signal.aborted) setNow(Date.now() / 1000);
      }
    })();
    return () => controller.abort();
  }, []);
  useEffect(() => {
    let live = true;
    void readKept(boardItem(scope), QUEUE, readQueue).then((kept) => {
      if (kept && live && shownQueue.current === null) {
        etag.current = kept.etag;
        shownQueue.current = kept.value;
        setQueue(kept.value);
        freshen((f) => drawn(f, QUEUE, kept.saved));
      }
    });
    return () => {
      live = false;
    };
  }, [scope, freshen]);
  useEffect(() => {
    if (refreshed === 0) return;
    const controller = new AbortController();
    const item = boardItem(scope);
    // The copy drawn from this device, and its held Later buttons, wait for the check.
    void checkQueue(scoped(scope, "/api/queue"), () => etag.current, controller.signal, {
      answered(read, tag, value) {
        if (read !== null) {
          etag.current = tag;
          keepLater(item, QUEUE, tag, value);
          if (JSON.stringify(shownQueue.current) !== JSON.stringify(read)) {
            shownQueue.current = read;
            setQueue(read);
          }
        }
        setError(null);
        freshen((f) => answered(f, QUEUE));
      },
      failed(why) {
        freshen((f) => failed(f, QUEUE));
        setError(why);
      },
    });
    return () => controller.abort();
  }, [refreshed, scope, freshen]);
  // The heights are measured while the page stays, whatever it draws again meanwhile.
  const [mounted] = useState(() => new AbortController());
  useEffect(() => () => mounted.abort(), [mounted]);
  useEffect(() => {
    if (queue === null || located) return;
    setLocated(true);
    scrollAnchor();
    // What each group showed, and its height once its rows near the screen drew, for the ghost of
    // the next visit.
    save(
      ROWS,
      keepRows([
        visible(queue.waiting, selected).length,
        queue.spot_check.length,
        queue.agent.length,
      ]),
    );
    const held = queue.held?.length ?? 0;
    if (held > 0 || load(HELD_ROWS) !== null) save(HELD_ROWS, String(held));
    void rememberDrawn(
      [
        ...GROUPS.map(([id]): [string, string] => [`queue:${id}`, `#${id}`]),
        ["queue:held", "#held"],
      ],
      500,
      mounted.signal,
    );
  }, [queue, located, selected, mounted]);
  return (
    <div
      data-ready={located ? "queue" : ready(false, error !== null)}
      aria-busy={queue === null && error === null}
    >
      <div className="dash queue-page">
        <div className="page-head">
          <div>
            <p className="eyebrow">
              <a href={href(scoped(scope, "/"))}>← Home</a>
            </p>
            <h1>Review queue</h1>
          </div>
        </div>
        {error !== null && <p role="alert">{failedRead(error, true)}</p>}
        {queue !== null ? (
          <>
            <WaitingQueue
              items={queue.waiting}
              selected={selected}
              onSelect={(topic) => {
                chooseTopic(topic);
                setSelected(topic);
              }}
            />
            {(queue.held?.length ?? 0) > 0 && <HeldGroup items={queue.held ?? []} />}
            <QueueGroup
              id="spot"
              title="Auto-approved: spot-check"
              items={queue.spot_check}
              empty="none"
              now={now}
            />
            <QueueGroup
              id="agent"
              title="Waiting on the agent"
              items={queue.agent}
              empty="every comment is answered"
              now={now}
            />
          </>
        ) : (
          error === null && (
            <>
              <p role="status" className="status-text">
                Loading the queue…
              </p>
              <GhostQueue />
            </>
          )
        )}
      </div>
    </div>
  );
}
