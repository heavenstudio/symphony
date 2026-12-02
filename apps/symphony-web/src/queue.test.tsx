import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  AskLine,
  active,
  askLate,
  askLine,
  CategoryChips,
  cardKey,
  changed,
  checkQueue,
  chooseTopic,
  chosenTopic,
  counts,
  HeldGroup,
  keepRows,
  minutes,
  QueueGroup,
  QueuePage,
  queueCategory,
  readQueue,
  type Rail,
  recallRows,
  rootWhy,
  type TreeRow,
  titleAt,
  tree,
  visible,
  WaitingQueue,
} from "./queue";
import { TaskTag } from "./task-tag";
import { asking, CASES, memoryStorage, reply, server } from "./testing";
import { AtOnce } from "./viewport";
import type { Card, QueueHeld, QueueItem } from "./wire";

/** A card of `doc`, its slug `slug`. */
function card(doc: string, slug = "s"): Card {
  return { doc, slug, title: `Decision ${slug}`, doc_title: "D", why: "design call" };
}

/** Thirty picture cards and three engineering ones. */
function cards(): Card[] {
  return [
    ...Array.from({ length: 30 }, (_, n) => card("docs/pictures/CARDS.md", `pictures-${n}`)),
    ...Array.from({ length: 3 }, (_, n) => card("docs/engineering/CARDS.md", `engineering-${n}`)),
  ];
}

const draw = (selected: string, items = cards()) =>
  renderToStaticMarkup(<WaitingQueue items={items} selected={selected} onSelect={() => {}} />);

describe("a card's topic", () => {
  it.each(CASES.queueCategory)("of %j is %j, as crates/symphony-api says", (path, topic) => {
    expect(queueCategory(path)).toBe(topic);
  });
});

describe("the topics", () => {
  it("count each topic's cards, in the topics' order, summing to the group", () => {
    const found = counts(cards().map((one) => one.doc));
    expect([...found]).toEqual([
      ["engineering", 3],
      ["pictures", 30],
    ]);
    expect([...found.values()].reduce((sum, n) => sum + n, 0)).toBe(33);
  });

  it("show all for a topic chosen before that the queue no longer has", () => {
    const found = new Map([["lamps", 1]]);
    expect(active("lamps", found)).toBe("lamps");
    expect(active("gone", found)).toBe("");
    expect(active("", found)).toBe("");
  });
});

describe("what waits on the owner", () => {
  it("shows the chosen topic while it has cards, else all of them", () => {
    const items = [card("docs/lamps/a.md"), card("docs/DECISIONS.md"), card("docs/lamps/b.md")];
    expect(visible(items, "")).toHaveLength(3);
    const lamps = visible(items, "lamps");
    expect(lamps).toHaveLength(2);
    expect(lamps.every((one) => one.doc.startsWith("docs/lamps/"))).toBe(true);
    expect(visible(items, "gone")).toHaveLength(3);
  });

  it("draws every card, and its chips count each topic and all", () => {
    const all = draw("");
    expect(all.match(/data-card=/g)).toHaveLength(33);
    expect(all).toContain("All (33)");
    expect(all).toContain("pictures (30)");
    expect(all).toContain("engineering (3)");
    expect(all).toContain("Waiting on you (33)");
    expect(all).not.toContain("Showing");
  });

  it("keeps only the chosen topic's rows, and says how many of all it shows", () => {
    const pictures = draw("pictures");
    expect(pictures.match(/data-card=/g)).toHaveLength(30);
    expect(pictures).not.toContain('data-card="docs/engineering/');
    expect(pictures).toContain("Showing 30 of 33");
    const engineering = draw("engineering");
    expect(engineering.match(/data-card=/g)).toHaveLength(3);
    expect(engineering).not.toContain('data-card="docs/pictures/');
  });

  it("falls back to all for a topic chosen before that is gone", () => {
    expect(draw("removed-folder")).toBe(draw(""));
  });

  it("says when nothing waits", () => {
    const empty = draw("pictures", []);
    expect(empty).toContain("All (0)");
    expect(empty).toContain("nothing to decide");
    expect(empty).not.toContain("data-card=");
  });
});

/** A card of `doc` (`docs/A.md` by default), its slug `slug`, waiting on the cards `after` names. */
function waits(slug: string, after: string[] = [], doc = "docs/A.md"): Card {
  return {
    ...card(doc, slug),
    after: after.map((one) => (one.includes("#") ? one : `docs/A.md#${one}`)),
  };
}

/** Each row of the tree of `cards` by its slug: its rank, how far in, its lines and what it says. */
function shape(cards: Card[]) {
  return tree(cards).map((row: TreeRow) => [
    row.card.slug,
    row.rank,
    row.depth,
    row.gates,
    row.rails.map((one) => `${one.kind} ${one.x}`),
    row.after,
  ]);
}

/** Every queue of `size` cards ("c0", "c1"…), each card waiting on any of the cards before it. */
function* everyQueue(size: number): Generator<Card[]> {
  const pairs = Array.from({ length: size }, (_, card) =>
    Array.from({ length: card }, (_, on) => [card, on] as const),
  ).flat();
  for (let mask = 0; mask < 2 ** pairs.length; mask++) {
    yield Array.from({ length: size }, (_, card) =>
      waits(
        `c${card}`,
        pairs
          .filter(([of], bit) => of === card && ((mask >> bit) & 1) === 1)
          .map(([, on]) => `c${on}`),
      ),
    );
  }
}

/**
 * What a reader sees of the tree `rows` draws, as queue.css draws its rails: each line followed
 * from where it leaves its card down its lane to each arrow off it, as the places it joins ("0>2"),
 * and each fault. A lane is out of its row, behind a rank or into a title; an arrow or the stroke
 * out to a lane outside the ranks crosses a lane; a lane leaves where another arrives, or ends or
 * starts with none to meet it; the joins are not the rows' own, nor their depths, ranks and names.
 */
function read(rows: TreeRow[]): { joins: string[]; faults: string[] } {
  const faults: string[] = [];
  const has = (index: number, kind: Rail["kind"], x: number) =>
    rows[index]?.rails.some((one) => one.kind === kind && one.x === x) ?? false;
  const xs = (index: number, kinds: Rail["kind"][]) =>
    new Set(
      (rows[index]?.rails ?? []).filter((one) => kinds.includes(one.kind)).map((one) => one.x),
    );
  const starts: Rail["kind"][] = ["rank", "outside", "under"];
  for (const [index, row] of rows.entries()) {
    const title = titleAt(row.depth);
    const through = [...xs(index, ["through"])];
    for (const { kind, x } of row.rails) {
      if (x < 1) faults.push(`${index}: ${kind} ${x} leaves its row`);
      if ((kind === "through" || kind === "into") && x >= title - 11) {
        faults.push(`${index}: ${kind} ${x} runs into the title`);
      }
      if (kind === "through" && row.rank !== null && x >= 10) {
        faults.push(`${index}: through ${x} runs behind the rank`);
      }
      const crossed = through.filter((other) =>
        kind === "into"
          ? x < other && other < title
          : kind === "outside" && x < other && other <= 10,
      );
      for (const other of crossed) faults.push(`${index}: ${kind} ${x} crosses ${other}`);
      if (starts.includes(kind) && (has(index, "through", x) || has(index, "into", x))) {
        faults.push(`${index}: the lane at ${x} leaves where another arrives`);
      }
    }
    const above = xs(index - 1, ["through", ...starts]);
    const below = xs(index + 1, ["through", "into"]);
    for (const x of xs(index, ["through", "into"])) {
      if (!above.has(x)) faults.push(`${index}: the lane at ${x} comes from no row above`);
    }
    for (const x of xs(index, ["through", ...starts])) {
      if (!below.has(x)) faults.push(`${index}: the lane at ${x} meets no row below`);
    }
  }
  const joins: string[] = [];
  for (const [from, row] of rows.entries()) {
    for (const { kind, x } of row.rails.filter((one) => starts.includes(one.kind))) {
      for (let to = from + 1; to < rows.length; to++) {
        if (has(to, "into", x)) joins.push(`${from}>${to}`);
        if (!has(to, "through", x)) break;
      }
      if (kind === "rank" && x !== 24) faults.push(`${from}: rank ${x} is not at the rank`);
    }
  }
  const said: string[] = [];
  let ranks = 0;
  for (const [to, row] of rows.entries()) {
    const drawn = [...new Set(row.card.after ?? [])].filter((key) => !row.after.includes(key));
    const froms = drawn
      .map((key) => rows.findIndex((one) => cardKey(one.card) === key))
      .sort((a, b) => a - b);
    for (const from of froms) said.push(`${from}>${to}`);
    const parent = froms.length === 0 ? null : (rows[Math.max(...froms)] ?? null);
    if (froms.some((from) => from < 0 || from >= to)) faults.push(`${to}: a line from below`);
    if (row.depth !== (parent === null ? 0 : parent.depth + 1)) faults.push(`${to}: its depth`);
    if (row.rank !== (parent === null ? ++ranks : null)) faults.push(`${to}: its rank`);
    const names = froms.map((from) => rows[from]?.card.title);
    if (row.from.join() !== names.join()) faults.push(`${to}: its name says ${row.from}`);
  }
  if (joins.sort().join(" ") !== said.sort().join(" ")) {
    faults.push(`the drawing joins ${joins.join(" ") || "nothing"}, its rows ${said.join(" ")}`);
  }
  return { joins, faults };
}

describe("a root's reason", () => {
  it.each([
    ["design · gates 3 cards", "design"],
    ["design · gates 1 card", "design"],
    ["design · gates 2 items and 1 card", "design · gates 2 items"],
    ["design · gates 1 task and 2 items and 12 cards", "design · gates 1 task and 2 items"],
    ["design · gates 2 items", "design · gates 2 items"],
    ["design · gates 4 discards", "design · gates 4 discards"],
    ["design · gates some cards", "design · gates some cards"],
    ["design call", "design call"],
    ["design · an agent asks you", "design · an agent asks you"],
    ["your question, answered by an agent", "your question, answered by an agent"],
  ])("%j reads %j, its cards drawn under it", (why, said) => {
    expect(rootWhy(why)).toBe(said);
  });
});

describe("the tree of what waits on the owner", () => {
  it("ranks every card of a queue no card waits in, and draws no line", () => {
    expect(shape([waits("a"), waits("b")])).toEqual([
      ["a", 1, 0, false, [], []],
      ["b", 2, 0, false, [], []],
    ]);
    expect(tree([])).toEqual([]);
  });

  it("draws the cards waiting on a root under it, its line through each to the last", () => {
    const rows = shape([
      waits("first-step"),
      waits("trigger", ["first-step"]),
      waits("kinds", ["first-step"]),
      waits("experiments", ["first-step", "first-step"]),
      waits("board"),
    ]);
    expect(rows).toEqual([
      ["first-step", 1, 0, true, ["rank 24"], []],
      ["trigger", null, 1, false, ["into 24", "through 24"], []],
      ["kinds", null, 1, false, ["into 24", "through 24"], []],
      ["experiments", null, 1, false, ["into 24"], []],
      ["board", 2, 0, false, [], []],
    ]);
  });

  it("takes a line from each of two roots, the first's outside the second's rank", () => {
    expect(
      shape([waits("names"), waits("appearance"), waits("phone", ["names", "appearance"])]),
    ).toEqual([
      ["names", 1, 0, true, ["outside 6"], []],
      ["appearance", 2, 0, true, ["through 6", "rank 24"], []],
      ["phone", null, 1, false, ["into 6", "into 24"], []],
    ]);
    // Three roots: the lane of the one whose span holds another's start runs further out.
    const three = tree([waits("a"), waits("b"), waits("c"), waits("d", ["a", "b", "c"])]);
    expect(three.map((row) => row.rails.map((one) => `${one.kind} ${one.x}`))).toEqual([
      ["outside 2"],
      ["through 2", "outside 6"],
      ["through 2", "through 6", "rank 24"],
      ["into 2", "into 6", "into 24"],
    ]);
  });

  it("draws a card under four roots from the nearest three, saying the farthest past the lanes", () => {
    const rows = tree([
      waits("a"),
      waits("b"),
      waits("c"),
      waits("d"),
      waits("e", ["a", "b", "c", "d"]),
    ]);
    expect(rows.map((row) => row.rails.map((one) => `${one.kind} ${one.x}`))).toEqual([
      [],
      ["outside 2"],
      ["through 2", "outside 6"],
      ["through 2", "through 6", "rank 24"],
      ["into 2", "into 6", "into 24"],
    ]);
    expect(rows.map((row) => [row.gates, row.after])).toEqual([
      [false, []],
      [true, []],
      [true, []],
      [true, []],
      [false, ["docs/A.md#a"]],
    ]);
    expect(rows[4]?.from).toEqual(["Decision b", "Decision c", "Decision d"]);
  });

  it("gives two roots' lanes that part inside a third's one lane, the third's the next", () => {
    const rows = tree([
      waits("a"),
      waits("b"),
      waits("c"),
      waits("bc", ["b", "c"]),
      waits("d"),
      waits("e"),
      waits("de", ["d", "e"]),
      waits("ae", ["a", "e"]),
    ]);
    const rails = rows.map((row) => row.rails.map((one) => `${one.kind} ${one.x}`));
    expect(rails[0]).toEqual(["outside 2"]);
    expect(rails[1]).toEqual(["outside 6", "through 2"]);
    expect(rails[4]).toEqual(["outside 6", "through 2"]);
    // e's line on to ae would cross d's arrow into de: ae says it waits on e.
    expect(rails[7]).toEqual(["into 2"]);
    expect(rows[7]?.after).toEqual(["docs/A.md#e"]);
  });

  it("says a root whose line outside the ranks would cross another's, the earlier card's drawn", () => {
    // c1's line from a ends inside b's to c2.
    expect(
      shape([waits("a"), waits("b"), waits("c"), waits("c1", ["a", "c"]), waits("c2", ["b", "c"])]),
    ).toEqual([
      ["a", 1, 0, true, ["outside 6"], []],
      ["b", 2, 0, false, ["through 6"], []],
      ["c", 3, 0, true, ["through 6", "rank 24"], []],
      ["c1", null, 1, false, ["into 6", "into 24"], []],
      // c's line on to c2 would cross a's arrow into c1 too: c2 is ranked in its turn.
      ["c2", 4, 0, false, [], ["docs/A.md#b", "docs/A.md#c"]],
    ]);
    // a's line to a later card would hold b's, and its arrow into c1 would still cross it; c's line
    // to that card, outside the ranks once c2 is ranked, would cross a's arrow too.
    const held = tree([
      waits("a"),
      waits("b"),
      waits("c"),
      waits("c1", ["a", "c"]),
      waits("c2", ["b", "c"]),
      waits("c3", ["a", "c"]),
    ]);
    expect(held.map((row) => row.after)).toEqual([
      [],
      [],
      [],
      [],
      ["docs/A.md#b", "docs/A.md#c"],
      ["docs/A.md#c"],
    ]);
    expect(held[1]?.gates).toBe(false);
  });

  it("says a later card whose rank's line would run on past an arrow from outside the ranks", () => {
    // b's line to q would cross a's arrow into t, two steps in: q says it waits on b instead.
    const crossed = shape([
      waits("a"),
      waits("b"),
      waits("p", ["b"]),
      waits("t", ["p", "a"]),
      waits("q", ["b"]),
    ]);
    expect(crossed[0]).toEqual(["a", 1, 0, true, ["outside 6"], []]);
    expect(crossed[3]).toEqual(["t", null, 2, false, ["into 55", "into 6"], []]);
    expect(crossed[4]).toEqual(["q", 3, 0, false, [], ["docs/A.md#b"]]);
    // With the rank's line ending above it, nothing is crossed.
    const last = shape([waits("a"), waits("b"), waits("p", ["b"]), waits("t", ["p", "a"])]);
    expect(last).toEqual(crossed.slice(0, 4));
  });

  it("says a later card whose rank's line would cross the arrow placing a card, a chip on or off", () => {
    const q = waits("q", ["r2"], "docs/B.md");
    // Every card shown: c is drawn under q, and r1's arrow into it would cross r2's line to d.
    const all = tree([
      waits("r1"),
      waits("r2"),
      q,
      waits("c", ["r1", "docs/B.md#q"]),
      waits("d", ["r2"]),
    ]);
    expect(all.map((row) => [row.card.slug, row.rank, row.depth, row.after])).toEqual([
      ["r1", 1, 0, []],
      ["r2", 2, 0, []],
      ["q", null, 1, []],
      ["c", null, 2, []],
      ["d", 3, 0, ["docs/A.md#r2"]],
    ]);
    // A chip leaves q out: c is drawn under r1 by a lane outside the ranks, which d's line would cross.
    expect(
      shape([waits("r1"), waits("r2"), waits("c", ["r1", "docs/B.md#q"]), waits("d", ["r2"])]),
    ).toEqual([
      ["r1", 1, 0, true, ["outside 6"], []],
      ["r2", 2, 0, false, ["through 6"], []],
      ["c", null, 1, false, ["into 6"], ["docs/B.md#q"]],
      ["d", 3, 0, false, [], ["docs/A.md#r2"]],
    ]);
  });

  it("says a later card whose line from under a title would cross an arrow from further left", () => {
    // p's line to y would run on past r, which r's root's arrow enters from its rank.
    const rows = shape([
      waits("root"),
      waits("p", ["root"]),
      waits("s", ["p"]),
      waits("r", ["s", "root"]),
      waits("y", ["p"]),
    ]);
    expect(rows[3]).toEqual(["r", null, 3, false, ["into 85", "into 24"], []]);
    expect(rows[4]).toEqual(["y", 2, 0, false, [], ["docs/A.md#p"]]);
    // An arrow of p's own into r still leaves its line on below it across root's: y says p.
    const joined = shape([
      waits("root"),
      waits("p", ["root"]),
      waits("s", ["p"]),
      waits("r", ["s", "root", "p"]),
      waits("y", ["p"]),
    ]);
    expect(joined[3]).toEqual(["r", null, 3, false, ["into 85", "into 24", "into 55"], []]);
    expect(joined[4]).toEqual(rows[4]);
  });

  it("draws no line across another nor out of its row in any queue of up to six cards a chip leaves", () => {
    const faults: string[] = [];
    let queues = 0;
    for (let size = 1; size <= 6; size++) {
      for (const cards of everyQueue(size)) {
        // A chip leaves out any of five cards; of six, the queues it leaves are those of fewer.
        const hides = size <= 5 ? 2 ** size : 1;
        for (let hidden = 0; hidden < hides; hidden++) {
          const shown = cards.filter((_, at) => ((hidden >> at) & 1) === 0);
          queues++;
          for (const fault of read(tree(shown)).faults) {
            faults.push(
              `${shown.map((one) => `${one.slug}<${one.after?.join(",")}`).join(" ")}: ${fault}`,
            );
          }
        }
      }
    }
    expect(queues).toBe(66_634);
    expect(faults.slice(0, 5)).toEqual([]);
  });

  it("reads back a drawing's lines, and finds a lane crossed, out of place or joining others", () => {
    const rows = tree([waits("a"), waits("b"), waits("c", ["a", "b"])]);
    expect(read(rows)).toEqual({ joins: ["0>2", "1>2"], faults: [] });
    const drawn = (rails: string[][], row: Partial<TreeRow> = {}) =>
      read(
        rows.map((one, at) => ({
          ...one,
          ...(at === 2 ? row : {}),
          rails: (rails[at] ?? []).map((rail) => {
            const [kind, x] = rail.split(" ");
            return { kind: kind as Rail["kind"], x: Number(x) };
          }),
        })),
      ).faults;
    expect(drawn([["outside -2"], ["through -2", "rank 24"], ["into -2", "into 24"]])).toEqual([
      "0: outside -2 leaves its row",
      "1: through -2 leaves its row",
      "2: into -2 leaves its row",
    ]);
    expect(drawn([["rank 24"], ["through 24", "rank 24"], ["into 24"]])).toEqual([
      "1: through 24 runs behind the rank",
      "1: the lane at 24 leaves where another arrives",
    ]);
    expect(drawn([["outside 2"], ["through 2", "outside 6"], ["into 2", "through 6"]])).toEqual([
      "2: into 2 crosses 6",
      "2: the lane at 6 meets no row below",
      "the drawing joins 0>2, its rows 0>2 1>2",
    ]);
    expect(drawn([["outside 6"], ["through 6", "outside 2"], ["into 6", "into 2"]])).toEqual([
      "1: outside 2 crosses 6",
    ]);
    expect(drawn([["rank 24"], [], ["into 24", "into 40"]], { from: [] })).toEqual([
      "0: the lane at 24 meets no row below",
      "2: into 40 runs into the title",
      "2: the lane at 24 comes from no row above",
      "2: the lane at 40 comes from no row above",
      "2: its name says ",
      "the drawing joins nothing, its rows 0>2 1>2",
    ]);
    expect(
      drawn([["outside 6"], ["through 6", "rank 24"], ["into 6", "into 24"]], {
        depth: 0,
        rank: 3,
      }),
    ).toEqual(["2: its depth", "2: its rank"]);
  });

  it("steps a chain in once a level, its line from under the title of the card it waits on", () => {
    expect(
      shape([
        waits("boards"),
        waits("projects", ["boards"]),
        waits("blueprint", ["projects"]),
        waits("sibling", ["boards"]),
      ]),
    ).toEqual([
      ["boards", 1, 0, true, ["rank 24"], []],
      ["projects", null, 1, false, ["into 24", "under 55", "through 24"], []],
      ["blueprint", null, 2, false, ["into 55", "through 24"], []],
      ["sibling", null, 1, false, ["into 24"], []],
    ]);
    expect([0, 1, 2, 3].map(titleAt)).toEqual([46, 46, 76, 106]);
  });

  it("says it waits on a card whose line would cross another's title, under the later one", () => {
    expect(
      shape([
        waits("form"),
        waits("queue", ["form"]),
        waits("not-needed", ["form"]),
        waits("first-step", ["queue", "not-needed"]),
      ]),
    ).toEqual([
      ["form", 1, 0, true, ["rank 24"], []],
      ["queue", null, 1, false, ["into 24", "through 24"], []],
      ["not-needed", null, 1, false, ["into 24", "under 55"], []],
      ["first-step", null, 2, false, ["into 55"], ["docs/A.md#queue"]],
    ]);
  });

  it("ranks a card whose cards waited on are not shown, or come after it, saying it waits on them", () => {
    expect(
      shape([
        waits("save", ["docs/workflow/B.md#first-step"]),
        waits("early", ["late"]),
        waits("late"),
      ]),
    ).toEqual([
      ["save", 1, 0, false, [], ["docs/workflow/B.md#first-step"]],
      ["early", 2, 0, false, [], ["docs/A.md#late"]],
      ["late", 3, 0, false, [], []],
    ]);
  });

  it("names a card's document only where it is not that of the card it is drawn under", () => {
    const rows = tree([
      waits("boards", [], "docs/product/BOARDS.md"),
      waits("projects", ["docs/product/BOARDS.md#boards"], "docs/product/BOARDS.md"),
      waits("blueprint", ["docs/product/BOARDS.md#projects"], "docs/product/BLUEPRINTS.md"),
    ]);
    expect(rows.map((row) => row.elsewhere)).toEqual([false, false, true]);
  });
});

describe("the tree's rows", () => {
  const dreaming = [
    waits("first-step", [], "docs/workflow/DREAMING.md"),
    waits("trigger", ["docs/workflow/DREAMING.md#first-step"], "docs/workflow/DREAMING.md"),
    waits("save", ["docs/workflow/DREAMING.md#first-step"], "docs/product/SETTINGS.md"),
    waits("board", [], "docs/product/BOARD.md"),
  ];
  /** The rows of `items` with the topic `selected`, each drawn at once unless `later`. */
  const rows = (selected = "", items = dreaming, later = false) =>
    renderToStaticMarkup(
      <AtOnce.Provider value={!later}>
        <WaitingQueue items={items} selected={selected} onSelect={() => {}} />
      </AtOnce.Provider>,
    );

  it("rank the roots alone, filled where lines leave them, and give a waiting card no Later", () => {
    const markup = rows();
    expect(markup).toContain("Waiting on you (4)");
    expect(markup.match(/class="queue-rank"/g)).toHaveLength(2);
    expect(markup).toContain('<span class="queue-rank" data-gates="true">1</span>');
    expect(markup).toContain('<span class="queue-rank" data-gates="false">2</span>');
    expect(markup.match(/Later/g)).toHaveLength(2);
    expect(markup).toMatch(
      /data-card="docs\/workflow\/DREAMING.md#trigger" data-depth="1" data-joined="true"/,
    );
    expect(markup).toMatch(
      /data-card="docs\/product\/BOARD.md#board" data-depth="0" data-joined="false"/,
    );
    // The card of another document says its document; the one of its root's does not.
    expect(markup.match(/class="queue-doc muted"/g)).toHaveLength(1);
    expect(markup).toContain('style="--x:24px;--to:46px"');
    expect(markup).toContain('style="padding-left:46px"');
  });

  it("show a card whose root another topic holds as a root, saying what it waits on", () => {
    const markup = rows("product");
    expect(markup).toContain("Showing 2 of 4");
    expect(markup).toContain('<span class="queue-rank" data-gates="false">1</span>');
    expect(markup).toContain(
      '<span class="queue-after">after <a href="/docs/workflow/DREAMING.md#first-step">first-step</a></span>',
    );
    expect(markup).not.toContain("queue-rail");
  });

  it("draw a waiting card's ghost as a line of its title until it nears the screen", () => {
    const markup = rows("", dreaming, true);
    expect(markup.match(/ghost-waits/g)).toHaveLength(2);
  });

  it("name each card it waits on with no line, comma between", () => {
    const markup = rows("", [waits("lone", ["docs/A.md#gone", "docs/B.md#far"])]);
    expect(markup).toContain(
      'after <a href="/docs/A.md#gone">gone</a>, <a href="/docs/B.md#far">far</a>',
    );
  });

  it("say a root's reason without the count of the cards drawn under it", () => {
    const markup = rows("", [
      { ...waits("root"), why: "design · gates 2 items and 1 card" },
      waits("under", ["root"]),
      { ...waits("alone"), why: "design · gates 3 cards" },
    ]);
    expect(markup).toContain('<p class="muted">D · design · gates 2 items</p>');
    expect(markup).toContain('<p class="muted">D · design</p>');
    expect(markup).not.toContain("card</p>");
  });

  it("name a card under others after each card a line leads to it from, and a root by its title", () => {
    const markup = rows("", [
      waits("names"),
      waits("appearance"),
      waits("phone", ["names", "appearance", "docs/B.md#gone"]),
    ]);
    expect(markup).toContain(
      '<a href="/docs/A.md#phone" aria-label="Decision phone, after Decision names, Decision appearance">Decision phone</a>',
    );
    expect(markup).toContain('<a href="/docs/A.md#names">Decision names</a>');
    expect(markup.match(/aria-label="Decision/g)).toHaveLength(1);
  });

  it("draw a card under the root a line leads from, naming beside its title one not shown", () => {
    const markup = rows("", [
      waits("root", [], "docs/A.md"),
      waits("half", ["docs/A.md#root", "docs/B.md#gone"], "docs/A.md"),
    ]);
    expect(markup).toMatch(/data-card="docs\/A.md#half" data-depth="1" data-joined="true"/);
    expect(markup).toContain(
      '<a href="/docs/A.md#half" aria-label="Decision half, after Decision root">Decision half</a><span class="queue-after">after <a href="/docs/B.md#gone">gone</a></span>',
    );
    expect(markup.match(/class="queue-rank"/g)).toHaveLength(1);
  });
});

describe("the topic chips", () => {
  const chips = (selected: string) =>
    renderToStaticMarkup(
      <CategoryChips
        topics={
          new Map([
            ["engineering", 3],
            ["pictures", 30],
          ])
        }
        selected={selected}
        onSelect={() => {}}
      />,
    );
  const pressed = (markup: string) =>
    [...markup.matchAll(/aria-pressed="true" data-category="([^"]*)"/g)].map((match) => match[1]);

  it("press the chosen topic's, or all's", () => {
    expect(pressed(chips("pictures"))).toEqual(["pictures"]);
    expect(pressed(chips(""))).toEqual([""]);
    expect(pressed(chips("gone"))).toEqual([""]);
  });

  it("are a labelled group of small outline buttons", () => {
    const markup = chips("");
    expect(markup).toContain('role="group" aria-label="Review categories"');
    expect(markup.match(/class="dx-button" data-style="outline" data-size="sm"/g)).toHaveLength(3);
  });
});

describe("this device's topic", () => {
  beforeEach(() => vi.stubGlobal("localStorage", memoryStorage()));
  afterEach(() => vi.unstubAllGlobals());

  it("is kept for the next visit, and all clears it", () => {
    expect(chosenTopic()).toBe("");
    chooseTopic("pictures");
    expect(chosenTopic()).toBe("pictures");
    chooseTopic("");
    expect(chosenTopic()).toBe("");
  });

  it("is all where the browser keeps nothing", () => {
    vi.stubGlobal("localStorage", memoryStorage(true));
    chooseTopic("pictures");
    expect(chosenTopic()).toBe("");
  });
});

describe("the rows each group showed", () => {
  it("are kept in the queue's order and read back as kept", () => {
    const kept = keepRows([1, 0, 3]);
    expect(kept).toBe("1 0 3");
    expect(recallRows(kept)).toEqual([1, 0, 3]);
  });

  it("are none for a group the kept line does not say, or says unreadably", () => {
    expect(recallRows("")).toEqual([null, null, null]);
    expect(recallRows("2 x")).toEqual([2, null, null]);
    expect(recallRows("  4\t+5 -1 9")).toEqual([4, 5, null]);
  });
});

describe("the queue read", () => {
  it("is the server's answer as crates/symphony-api writes it", () => {
    const queue = readQueue(CASES.samples.queue);
    expect(queue?.waiting.map((one) => one.slug)).toEqual(["lamp-colour", "s"]);
    expect(queue?.agent[0]?.branch).toBe("app/lamps");
    expect(queue?.agent.map((one) => one.ask?.holder ?? null)).toEqual([null, null, "umber-stoat"]);
    expect(queue?.agent[1]?.ask).toEqual({ id: 3, asked: 1000 });
    expect(queue?.held).toEqual([
      {
        id: 4,
        href: "/@proposal~lamps/docs/lamps/LAMPS.md#held-4",
        doc_title: "Lamps",
        author: "ana",
      },
    ]);
    expect(queue?.waiting.map((one) => one.after ?? [])).toEqual([
      ["docs/lamps/LAMPS.md#lamp-count"],
      [],
    ]);
    expect(readQueue(CASES.samples.emptyQueue)).toEqual(CASES.samples.emptyQueue);
    expect(readQueue(CASES.samples.emptyQueue)?.held).toBeUndefined();
  });

  it("takes a field it does not draw as the server sends it, or without it", () => {
    expect(readQueue({ waiting: [], spot_check: [], agent: [], newer: 1 })).not.toBeNull();
  });

  it.each([
    ["nothing", null],
    ["no agent group", { waiting: [], spot_check: [] }],
    [
      "a card without its title",
      { waiting: [{ slug: "s", doc: "d", doc_title: "t", why: "w" }], spot_check: [], agent: [] },
    ],
    [
      "a card postponed by a word",
      { waiting: [{ ...card("d"), postponed: "yes" }], spot_check: [], agent: [] },
    ],
    [
      "a card's task of another type",
      { waiting: [{ ...card("d"), task: 1 }], spot_check: [], agent: [] },
    ],
    [
      "a card waiting on what is no list",
      { waiting: [{ ...card("d"), after: "docs/A.md#a" }], spot_check: [], agent: [] },
    ],
    [
      "a card waiting on a number",
      { waiting: [{ ...card("d"), after: ["docs/A.md#a", 2] }], spot_check: [], agent: [] },
    ],
    [
      "an item's branch of another type",
      {
        waiting: [],
        spot_check: [],
        agent: [{ href: "", path: "", slug: "", title: "", kind: "", text: "", branch: 2 }],
      },
    ],
    ...[
      ["an item's ask without when it was said", { id: 3 }],
      ["an item's ask numbered by a word", { id: "3", asked: 1 }],
      ["an item's ask held by a number", { id: 3, asked: 1, holder: 7 }],
      ["an item's ask held since a word", { id: 3, asked: 1, holder: "a", held: "now" }],
      ["an item's ask that is a word", "ask 3"],
    ].map(([name, ask]): [unknown, unknown] => [
      name,
      {
        waiting: [],
        spot_check: [],
        agent: [{ href: "", path: "", slug: "", title: "", kind: "", text: "", ask }],
      },
    ]),
    [
      "an item without its text",
      {
        waiting: [],
        spot_check: [{ href: "", path: "", slug: "", title: "", kind: "" }],
        agent: [],
      },
    ],
    ...[
      ["held comments that are no list", { id: 1 }],
      ["held comments that are null", null],
      ["a held comment numbered by a word", [{ id: "1", href: "", doc_title: "", author: "" }]],
      ["a held comment numbered by a fraction", [{ id: 1.5, href: "", doc_title: "", author: "" }]],
      ["a held comment without its author", [{ id: 1, href: "", doc_title: "" }]],
      ["a held comment whose link is no text", [{ id: 1, href: 2, doc_title: "", author: "" }]],
    ].map(([name, held]): [unknown, unknown] => [
      name,
      { waiting: [], spot_check: [], agent: [], held },
    ]),
  ])("is none for %s", (_, value) => {
    expect(readQueue(value)).toBeNull();
  });
});

describe("a card's ask", () => {
  it.each([
    [0, "0 min"],
    [59, "0 min"],
    [-5, "0 min"],
    [14 * 60 + 30, "14 min"],
    [3600, "1 h"],
    [72 * 60, "1 h 12 min"],
    [74 * 3600 + 31 * 60, "74 h 31 min"],
  ])("ages %i s as %j, as just tasks asks does", (seconds, said) => {
    expect(minutes(seconds)).toBe(said);
  });

  it("is late from ten minutes, and not a second before", () => {
    expect(askLate(1000, 1599)).toBe(false);
    expect(askLate(1000, 1600)).toBe(true);
  });

  it("says its age and that nobody holds it, late once it is", () => {
    expect(askLine({ id: 3, asked: 1000 }, 1000 + 240)).toBe("4 min · held by nobody");
    expect(askLine({ id: 3, asked: 1000, holder: null, held: null }, 1000 + 74 * 3600)).toBe(
      "74 h, late · held by nobody",
    );
  });

  it("names its holder, and for how long once the board says since when", () => {
    const ask = { id: 3, asked: 1000, holder: "umber-stoat", held: 1120 };
    expect(askLine(ask, 1000 + 14 * 60)).toBe("14 min, late · held by umber-stoat for 12 min");
    expect(askLine({ ...ask, held: null }, 1060)).toBe("1 min · held by umber-stoat");
  });

  it("draws as a line of its row that says whether it is late", () => {
    expect(renderToStaticMarkup(<AskLine ask={{ id: 3, asked: 1000 }} now={1060} />)).toBe(
      '<p class="queue-ask muted" data-ask="3" data-late="false">1 min · held by nobody</p>',
    );
    expect(renderToStaticMarkup(<AskLine ask={{ id: 3, asked: 1000 }} now={1600} />)).toContain(
      'data-late="true">10 min, late · held by nobody',
    );
  });

  it("is on the row of the card it is about, and on no other", () => {
    const item = (slug: string, ask?: QueueItem["ask"]): QueueItem => ({
      href: `/docs/A.md#${slug}`,
      path: "docs/A.md",
      slug,
      title: slug,
      kind: "approved",
      text: "B",
      ...(ask === undefined ? {} : { ask }),
    });
    const markup = renderToStaticMarkup(
      <AtOnce.Provider value={true}>
        <QueueGroup
          id="agent"
          title="Waiting on the agent"
          items={[item("held", { id: 4, asked: 1000 }), item("unasked"), item("null", null)]}
          empty="none"
          now={1000 + 3600}
        />
      </AtOnce.Provider>,
    );
    expect(markup.match(/class="queue-ask muted"/g)).toHaveLength(1);
    expect(markup).toMatch(
      /data-card="docs\/A\.md#held".*?<p class="muted">B<\/p><p class="queue-ask muted" data-ask="4" data-late="true">1 h, late · held by nobody<\/p>/,
    );
  });
});

describe("the feed's events", () => {
  it.each([
    "queue-item",
    "queue-item-order",
    "spot-check",
    "spot-check-order",
    "agent-queue",
    "agent-queue-order",
    "held",
  ])("move the queue with %s", (region) => {
    expect(changed({ changes: [{ region: "docs" }, { region }] })).toBe(true);
  });

  it.each([
    ["another region", { changes: [{ region: "docs" }] }],
    ["no changes", { changes: [] }],
    ["changes of another type", { changes: "queue-item" }],
    ["nothing", undefined],
  ])("leave it with %s", (_, delta) => {
    expect(changed(delta)).toBe(false);
  });
});

/** The comment `id` held on `doc` by `author`, as the queue lists it. */
function held(id: number, doc = "docs/A.md", author = "ana"): QueueHeld {
  return { id, href: `/${doc}#held-${id}`, doc_title: "A", author };
}

describe("the held comments", () => {
  it("lead each to its box on its document's page, under its project, saying who wrote it", () => {
    const markup = renderToStaticMarkup(
      <AtOnce.Provider value={true}>
        <HeldGroup items={[held(4), held(9, "@x~y/docs/B.md", "cy")]} />
      </AtOnce.Provider>,
    );
    expect(markup).toContain('<section id="held" class="card queue-group">');
    expect(markup).toContain("<h2>Held comments (2)</h2>");
    expect(markup).toMatch(
      /<li data-held="4">.*?<div class="queue-row"><div><a href="\/docs\/A\.md#held-4">A<\/a><p class="muted">ana<\/p><\/div><\/div>/,
    );
    expect(markup).toContain('<a href="/@x~y/docs/B.md#held-9">A</a><p class="muted">cy</p>');
    expect(markup).not.toContain("button");
  });
});

describe("a card's task", () => {
  it("is a chip leading to its page, and none without one", () => {
    expect(renderToStaticMarkup(<TaskTag task="app/lamps" />)).toBe(
      '<a class="chip" href="/task/app/lamps">app/lamps</a>',
    );
    expect(renderToStaticMarkup(<TaskTag task={null} />)).toBe("");
    expect(renderToStaticMarkup(<TaskTag />)).toBe("");
  });
});

describe("the queue's check", () => {
  afterEach(() => vi.unstubAllGlobals());

  /** A check of the queue whose waits are only recorded, never waited, and what it was told. */
  const check = (asked: ReturnType<typeof server>, signal = new AbortController().signal) => {
    const told: unknown[] = [];
    const waits: number[] = [];
    const done = checkQueue(
      "/api/queue",
      () => "kept",
      signal,
      {
        answered: (read, etag) => told.push(["answered", read, etag]),
        failed: (why) => told.push(["failed", why]),
      },
      async (backoff, ended) => {
        waits.push(backoff.wait(ended));
      },
    );
    return { told, waits, done, asked };
  };

  it("names the kept copy's tag, and a 304 is the copy shown", async () => {
    const asked = server();
    const { told, waits, done } = check(asked);
    await asking(asked, 1);
    asked[0]?.answer(new Response(null, { status: 304 }));
    await done;
    expect(told).toEqual([["answered", null, ""]]);
    expect(waits).toEqual([]);
  });

  it("asks again, waiting longer each time, after a refused answer and a failed read", async () => {
    const asked = server();
    const { told, waits, done } = check(asked);
    await asking(asked, 1);
    asked[0]?.answer(reply(200, { waiting: "not a list" }, "x"));
    await asking(asked, 2);
    asked[1]?.answer(reply(503, {}));
    await asking(asked, 3);
    asked[2]?.answer(reply(200, CASES.samples.queue, "q1"));
    await done;
    expect(told).toEqual([
      ["failed", "The queue's answer is not a queue"],
      ["failed", "The server answered 503"],
      ["answered", CASES.samples.queue, "q1"],
    ]);
    expect(waits).toEqual([1_000, 2_000]);
    expect(asked).toHaveLength(3);
  });

  it("stops, telling nothing and its read given up, once the page that asked is gone", async () => {
    const asked = server();
    const page = new AbortController();
    const { told, waits, done } = check(asked, page.signal);
    await asking(asked, 1);
    expect(asked[0]?.signal?.aborted).toBe(false);
    page.abort();
    expect(asked[0]?.signal?.aborted).toBe(true);
    asked[0]?.answer(reply(200, CASES.samples.queue, "q1"));
    await done;
    expect(told).toEqual([]);
    expect(waits).toEqual([]);
  });
});

describe("the queue's page", () => {
  beforeEach(() => vi.stubGlobal("localStorage", memoryStorage()));
  afterEach(() => vi.unstubAllGlobals());

  it("opens on its heading and the ghost of each group while it loads", () => {
    const markup = renderToStaticMarkup(<QueuePage scope="" refreshed={0} />);
    expect(markup).toContain('data-ready="loading" aria-busy="true"');
    expect(markup).toContain("<h1>Review queue</h1>");
    expect(markup).toContain('<a href="/">← Home</a>');
    expect(markup).toContain("Loading the queue…");
    expect(markup.match(/class="card ghost-group"/g)).toHaveLength(3);
    // The rows each group is guessed to hold, the first with its rank and its chips.
    expect(markup.match(/class="ghost-row"/g)).toHaveLength(4 + 2 + 2);
    expect(markup.match(/class="ghost-rank"/g)).toHaveLength(4);
    expect(markup.match(/class="ghost-pill"/g)).toHaveLength(2);
  });

  it("draws as many ghost rows as each group showed last, twelve at most, and says a group was empty", () => {
    localStorage.setItem("queue-rows", "20 0 1");
    const markup = renderToStaticMarkup(<QueuePage scope="" refreshed={0} />);
    expect(markup.match(/class="ghost-rank"/g)).toHaveLength(12);
    expect(markup.match(/class="ghost-row"/g)).toHaveLength(12 + 1);
    expect(markup.match(/class="ghost-none"/g)).toHaveLength(1);
  });

  it("reserves the held comments' group after what waits on the owner where it listed some", () => {
    localStorage.setItem("queue-rows", "1 0 0");
    localStorage.setItem("queue-held-rows", "2");
    const markup = renderToStaticMarkup(<QueuePage scope="" refreshed={0} />);
    const groups = [...markup.matchAll(/class="card ghost-group" data-for="(\w+)"/g)];
    expect(groups.map((group) => group[1])).toEqual(["you", "held", "spot", "agent"]);
    expect(markup.match(/class="ghost-row"/g)).toHaveLength(1 + 2);
    localStorage.setItem("queue-held-rows", "0");
    const none = renderToStaticMarkup(<QueuePage scope="" refreshed={0} />);
    expect(none).not.toContain('data-for="held"');
  });

  it("leads home under its checkout", () => {
    const markup = renderToStaticMarkup(<QueuePage scope="proposal~x" refreshed={0} />);
    expect(markup).toContain('<a href="/@proposal~x/">← Home</a>');
  });
});
