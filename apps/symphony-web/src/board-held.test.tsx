import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
  HeldCard,
  HeldTasks,
  heldAnchor,
  keptCount,
  landsOn,
  namesHeld,
  passTask,
  readHeldTask,
  readHeldTasks,
} from "./board-held";
import { asking, reply, server } from "./testing";
import type { HeldQuickTask } from "./wire";
import { HELD_TASK_PASS_ROUTE } from "./wire";

const LAMPS: HeldQuickTask = {
  id: 4,
  author: "ana",
  title: "Lamps on the wide page",
  body: "141 lamps\nFar too many to validate.",
  priority: 1,
  at: 1_800_000_000,
};

afterEach(() => vi.unstubAllGlobals());

describe("the held tasks, as the server sends them", () => {
  it("reads each with its words, its author and its priority, a brief left out read empty", () => {
    const { body: _, ...bare } = LAMPS;
    expect(readHeldTasks({ held: [LAMPS, { ...bare, id: 5 }], passes: true })).toEqual({
      held: [LAMPS, { ...LAMPS, id: 5, body: "" }],
      passes: true,
    });
    expect(readHeldTasks({ held: [], passes: false })).toEqual({ held: [], passes: false });
    // A field a newer server adds changes nothing.
    expect(readHeldTask({ ...LAMPS, slug: "inbox/x" })).toEqual(LAMPS);
  });

  it("reads none where a field it draws is not one, or the read is not this one", () => {
    for (const broken of [
      { ...LAMPS, id: 1.5 },
      { ...LAMPS, id: "4" },
      { ...LAMPS, author: null },
      { ...LAMPS, title: 3 },
      { ...LAMPS, body: 7 },
      { ...LAMPS, priority: "p1" },
      { ...LAMPS, at: "now" },
      null,
    ]) {
      expect(readHeldTask(broken)).toBeNull();
    }
    for (const broken of [
      { held: [{ ...LAMPS, id: "4" }], passes: true },
      { held: {}, passes: true },
      { held: [], passes: "yes" },
      {},
      null,
    ]) {
      expect(readHeldTasks(broken)).toBeNull();
    }
  });

  it("keeps as many ghosts as this device last drew, thirty at most", () => {
    for (const [kept, count] of [
      [null, 0],
      ["", 0],
      ["x", 0],
      ["-2", 0],
      ["1.5", 0],
      ["3", 3],
      ["400", 30],
    ] as const) {
      expect(keptCount(kept)).toBe(count);
    }
  });
});

describe("a held task's card", () => {
  const card = (passes: boolean) =>
    renderToStaticMarkup(<HeldCard scope="" task={LAMPS} passes={passes} onPassed={() => {}} />);

  it("says it is held, its title, who filed it and its priority, and Pass on for one who may", () => {
    const markup = card(true);
    expect(markup).toContain('id="held-task-4"');
    expect(markup).toContain('class="taskcard waiting-card held-task p1"');
    expect(markup).toContain('<span class="held-mark">held</span>Lamps on the wide page');
    expect(markup).toContain("<b>ana</b>");
    expect(markup).toContain('<span class="prio">p1</span>');
    expect(markup).toContain(">Pass on</button>");
    // Its brief is drawn once opened, and no link leads to a task, as none is made yet.
    expect(markup).toContain('aria-label="Show all of Lamps on the wide page"');
    expect(markup).not.toContain("141 lamps");
    expect(markup).not.toContain("href=");
  });

  it("draws no Pass on for one who may not, and no opener where it has no brief", () => {
    expect(card(false)).not.toContain("Pass on");
    const bare = renderToStaticMarkup(
      <HeldCard scope="" task={{ ...LAMPS, body: "" }} passes={false} onPassed={() => {}} />,
    );
    expect(bare).not.toContain("card-more");
  });
});

describe("a link to a held task's card", () => {
  it("names the card by its task's number, and only such a card", () => {
    expect(heldAnchor(4)).toBe("held-task-4");
    expect(namesHeld("held-task-4")).toBe(true);
    expect(namesHeld("held-task-120")).toBe(true);
    for (const other of [
      "",
      "held-task-",
      "held-task-x",
      "held-task-4b",
      "row-held-task-4",
      "held-4",
    ]) {
      expect(namesHeld(other)).toBe(false);
    }
  });

  it("lands on one of the held tasks drawn, and on no other card or task", () => {
    const held = [LAMPS, { ...LAMPS, id: 9 }];
    expect(landsOn(held, "held-task-9")).toBe(true);
    expect(landsOn(held, "held-task-4")).toBe(true);
    // One passed on since, or another anchor of the board's.
    expect(landsOn(held, "held-task-5")).toBe(false);
    expect(landsOn(held, "row-held-task-4")).toBe(false);
    expect(landsOn(held, "column-concept")).toBe(false);
    expect(landsOn(held, "")).toBe(false);
    expect(landsOn([], "held-task-4")).toBe(false);
  });
});

describe("the concept column's held tasks", () => {
  it("draws the ghosts this device last drew until they are read, and nothing with none kept", () => {
    const ghost = (at: number) => <i key={at} className="ghost" />;
    const draw = () =>
      renderToStaticMarkup(<HeldTasks scope="" shown={false} refreshed={0} ghost={ghost} />);
    vi.stubGlobal("localStorage", { getItem: () => "2", setItem: () => {} });
    expect(draw()).toBe(
      '<div class="held-tasks" data-pending="true"><i class="ghost"></i><i class="ghost"></i></div>',
    );
    vi.stubGlobal("localStorage", { getItem: () => null, setItem: () => {} });
    expect(draw()).toBe("");
  });
});

describe("a held task passed on", () => {
  it("posts its number to the pass route of its board's checkout, and says nothing once passed", async () => {
    const asked = server();
    const passed = passTask("", 4);
    await asking(asked, 1);
    expect([asked[0]?.url, asked[0]?.body]).toEqual([HELD_TASK_PASS_ROUTE, { id: 4 }]);
    asked[0]?.answer(reply(200, { ok: true, slug: "inbox/lamps-on-the-wide-page" }));
    expect(await passed).toBe("");
  });

  it("says the server's refusal, nothing passed", async () => {
    const asked = server();
    const passed = passTask("", 4);
    await asking(asked, 1);
    asked[0]?.answer(reply(422, { error: "task #4 was passed on already, by stefano" }));
    expect(await passed).toBe("task #4 was passed on already, by stefano");
  });
});
