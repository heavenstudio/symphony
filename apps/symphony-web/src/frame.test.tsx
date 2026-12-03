import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import SERVED_MARK from "../../symphony-server/src/mark/mark.svg?raw";
import { Frame, fit, followHeader, headerFit, openActivity, overrun, readMetadata } from "./frame";
import { MetadataReads } from "./state";
import { memoryStorage, turn } from "./testing";

/** The window the frame shares with the shell and the panel: its values, events and storage. */
function page(values: Record<string, unknown> = {}) {
  const window = Object.assign(new EventTarget(), values);
  vi.stubGlobal("window", window);
  vi.stubGlobal("dispatchEvent", window.dispatchEvent.bind(window));
  vi.stubGlobal("localStorage", memoryStorage());
  return window as EventTarget & Record<string, unknown>;
}

const draw = (path: string, scope = "") =>
  renderToStaticMarkup(
    <Frame route={{ path, scope, document: path.startsWith("docs/"), folder: false }}>
      <p>page</p>
    </Frame>,
  );

/** The Symphony's mark, the fermata, as the header draws it. */
const MARK =
  '<svg class="app-mark" viewBox="4.5 9.5 23 14.4" aria-hidden="true">' +
  '<path d="M5 21A11 11 0 0 1 27 21H24.6A8.6 7.2 0 0 0 7.4 21Z"></path>' +
  '<circle cx="16" cy="19.6" r="2.9"></circle></svg>';

beforeEach(() => vi.resetModules());
afterEach(() => vi.unstubAllGlobals());

describe("the frame", () => {
  it("draws the header with the page lit, the page, the dock and the + button", () => {
    page();
    const markup = draw("queue");
    expect(markup).toMatch(/^<div class="app-frame"><header class="app-header" id="top">/);
    expect(markup).toContain('<a href="/queue" class="active" aria-current="page">Queue</a>');
    expect(markup).toContain('<a href="/tasks" class="">Board</a>');
    expect(markup).not.toContain("project-switch");
    expect(markup).not.toContain('class="crumbs"');
    expect(markup).toContain('<div class="frame-page"><p>page</p></div>');
    expect(markup).toContain('<div class="frame-dock" aria-hidden="true"></div>');
    expect(markup).toContain('id="quick-open" type="button" aria-label="Chat or add a task"');
    expect(markup).toContain('aria-expanded="false"');
    expect(markup).not.toContain("Unread activity");
    expect(markup).not.toContain("pending-nav");
  });

  it("draws no + for one who may not add a task, and names it for adding one alone", async () => {
    page();
    const view = (may_quick?: boolean, may_chat?: boolean) => ({
      name: "",
      register: "",
      nav: [],
      entrypoints: [],
      ...(may_quick === undefined ? {} : { may_quick }),
      ...(may_chat === undefined ? {} : { may_chat }),
    });
    const served = async (may_quick?: boolean, may_chat?: boolean) => {
      vi.resetModules();
      const element = { textContent: JSON.stringify(view(may_quick, may_chat)) };
      vi.stubGlobal("document", { getElementById: () => element });
      const { Frame: Served } = await import("./frame");
      return renderToStaticMarkup(
        <Served route={{ path: "queue", scope: "", document: false, folder: false }}>
          <p>page</p>
        </Served>,
      );
    };
    expect(await served(false, false)).not.toContain('id="quick-open"');
    const both = 'id="quick-open" type="button" aria-label="Chat or add a task"';
    expect(await served(true)).toContain(both);
    // One who may add a task and not chat (speak alone) has a + that says only what it does.
    expect(await served(true, false)).toContain(
      'id="quick-open" type="button" aria-label="Add a task"',
    );
    // A view that does not say it is one that may, as a server that never said it drew + for all.
    expect(await served()).toContain(both);
  });

  it("opens the header with the Symphony's mark and wordmark, which are no link", () => {
    page();
    expect(draw("queue")).toContain(
      `<header class="app-header" id="top"><span class="app-brand">${MARK}` +
        '<span class="app-wordmark">Symphony</span></span><nav class="app-pages scroll-row"',
    );
  });

  // The pages are a row that scrolls across on a phone (scrollrow.ts), which finds the page shown
  // by its `aria-current`; the bell's name is an element of its own, which a narrow phone hides
  // from the eye alone, so the button keeps its name.
  it("draws the pages as a scrolling row and the bell's name as text a sheet can hide", () => {
    page();
    const markup = draw("queue");
    expect(markup).toContain('<nav class="app-pages scroll-row" aria-label="Pages">');
    expect(markup.match(/aria-current="page"/g)).toHaveLength(1);
    expect(markup).toContain('</svg><span class="bell-label"> Activity</span></button>');
  });

  // The server's own pages draw its file inline (apps/symphony-server/src/mark.rs), so the two
  // headers open alike: the same shapes in the same box, as markup and as React draws it.
  it("draws the mark the server's own pages draw, from the server's file", () => {
    const served = SERVED_MARK.trim()
      .replace(' xmlns="http://www.w3.org/2000/svg"', "")
      .replace(/<(\w+)([^>]*)\/>/g, "<$1$2></$1>");
    expect(served).toBe(MARK);
  });

  it.each([
    [
      "its theme's icon and name in their place",
      { wordmark: "Lantern <Works>", mark: "look/icon.svg" },
      '<img class="app-mark" src="/lantern/look/icon.svg" alt=""/>' +
        '<span class="app-name">Lantern &lt;Works&gt;</span>',
    ],
    [
      "the Symphony's mark beside a theme's name alone",
      { wordmark: "Lantern" },
      `${MARK}<span class="app-name">Lantern</span>`,
    ],
  ])("opens a project's header with %s, under its base", async (_, brand, drawn) => {
    page();
    const view = { name: "Lantern", register: "", base: "/lantern", ...brand };
    vi.stubGlobal("document", { getElementById: () => ({ textContent: JSON.stringify(view) }) });
    const { Frame } = await import("./frame");
    const markup = renderToStaticMarkup(
      <Frame route={{ path: "queue", scope: "", document: false, folder: false }}>
        <p>page</p>
      </Frame>,
    );
    expect(markup).toContain(
      `<header class="app-header" id="top"><span class="app-brand">${drawn}</span>` +
        '<a href="/" data-native="true" class="project-switch">Projects</a>',
    );
    expect(markup).not.toContain("app-wordmark");
  });

  it("keeps the Symphony's own pages global under a checkout, its documents the checkout's", () => {
    page();
    const markup = draw("docs/a/B.md", "proposal~x");
    expect(markup).toContain('<a href="/queue" class="">Queue</a>');
    expect(markup).toContain(
      '<a href="/@proposal~x/docs/" class="active" aria-current="page">Docs</a>',
    );
    expect(markup).toContain(
      '<nav class="crumbs" aria-label="Breadcrumbs"><div class="crumbs-up">' +
        '<a href="/@proposal~x/docs/">docs</a> / <a href="/@proposal~x/docs/a/">a</a></div>' +
        " / <span>B.md</span></nav>",
    );
  });

  it("draws a trail of one crumb, a task's slug, with no folders above it", () => {
    page();
    expect(draw("task/visual/in-progress")).toContain(
      '<nav class="crumbs" aria-label="Breadcrumbs"><span>visual/in-progress</span></nav>',
    );
  });

  it("draws a document's folders above it, each a link, and no crumbs where none are said", () => {
    page();
    expect(draw("docs/B.md")).toContain(
      '<div class="crumbs-up"><a href="/docs/">docs</a></div> / <span>B.md</span>',
    );
    expect(draw("queue")).not.toContain('class="crumbs"');
  });

  it("marks unread activity, the open sheet and the pending steps", () => {
    page({
      reviewActivitySnapshot: { items: [{ id: "a", answered: false }] },
      reviewPendingSnapshot: { items: [{}] },
      reviewQuickDraft: { open: true },
      reviewActivityOpen: true,
    });
    const markup = draw("");
    expect(markup).toMatch(/^<div class="app-frame quick-expanded">/);
    expect(markup).toContain(
      '<span class="dot ok" role="img" aria-label="Unread activity"></span>',
    );
    expect(markup).toContain('id="bell" type="button" aria-expanded="true"');
    expect(markup).toContain(
      '<nav class="pending-nav frame-pending" aria-label="Cards waiting on you">',
    );
  });

  it("marks nothing unread that this device has seen or that was answered", () => {
    const window = page({
      reviewActivitySnapshot: {
        items: [
          { id: "a", answered: false },
          { id: "b", answered: true },
        ],
      },
      reviewPanelReady: true,
      reviewPendingSnapshot: { items: [{}] },
    });
    localStorage.setItem("docs-review-seen", '["a"]');
    const markup = draw("");
    expect(markup).not.toContain("Unread activity");
    expect(markup).not.toContain("pending-nav");
    expect(window.reviewPanelReady).toBe(true);
  });
});

describe("the frame's reads", () => {
  /** The signals the server's reads were given, by path. */
  const given = new Map<string, AbortSignal | null>();
  /** The server, holding each read until the test answers it by its path. */
  const server = () => {
    const held = new Map<string, (response: Response) => void>();
    given.clear();
    vi.stubGlobal("document", { getElementById: () => null });
    vi.stubGlobal(
      "fetch",
      (url: string, init?: RequestInit) =>
        new Promise<Response>((answer) => {
          held.set(url, answer);
          given.set(url, init?.signal ?? null);
        }),
    );
    const answer = async (activity: unknown, pending: unknown) => {
      for (let turns = 0; turns < 50 && held.size < 2; turns += 1) {
        await turn();
      }
      held.get("/api/activity")?.(new Response(JSON.stringify(activity)));
      held.get("/api/pending")?.(new Response(JSON.stringify(pending)));
    };
    return answer;
  };

  it("leave the activity and the pending on the window for the panel, saying so", async () => {
    const window = page();
    const answer = server();
    const said: string[] = [];
    window.addEventListener("review:frame", () => said.push("review:frame"));
    const read = readMetadata(new MetadataReads(), new AbortController().signal);
    await answer({ items: [{ id: "a" }] }, { items: [] });
    expect(await read).toBe(false);
    expect(window.reviewActivitySnapshot).toEqual({ items: [{ id: "a" }] });
    expect(window.reviewPendingSnapshot).toEqual({ items: [] });
    expect(window.reviewKnownIds).toEqual(["a"]);
    expect(said).toEqual(["review:frame"]);
  });

  it("given up once the page is gone, write nothing over the next page's", async () => {
    const window = page({ reviewActivitySnapshot: "the next page's" });
    const answer = server();
    const said: string[] = [];
    window.addEventListener("review:frame", () => said.push("review:frame"));
    const mount = new AbortController();
    const read = readMetadata(new MetadataReads(), mount.signal);
    expect([...given.values()].map((signal) => signal?.aborted)).toEqual([false, false]);
    // The shell stops the kind before the reads answer.
    mount.abort();
    expect([...given.keys()]).toEqual(["/api/activity", "/api/pending"]);
    expect([...given.values()].map((signal) => signal?.aborted)).toEqual([true, true]);
    await answer({ items: [{ id: "late" }] }, { items: [{}] });
    expect(await read).toBe(false);
    expect(window.reviewActivitySnapshot).toBe("the next page's");
    expect(window.reviewPendingSnapshot).toBeUndefined();
    expect(said).toEqual([]);
  });
});

describe("opening the activity panel", () => {
  it("closes Appearance, opens activity and asks the panel to take the focus", () => {
    const window = page({ reviewAppearanceOpen: true });
    vi.stubGlobal("document", { activeElement: "the bell" });
    const said: string[] = [];
    for (const event of ["review:appearance", "review:activity"]) {
      window.addEventListener(event, () => said.push(event));
    }
    openActivity();
    expect(window.reviewAppearanceOpen).toBe(false);
    expect(window.reviewActivityOpen).toBe(true);
    expect(window.reviewPanelFocus).toBe("activity");
    expect(window.reviewPanelOpener).toBe("the bell");
    expect(said).toEqual(["review:appearance", "review:activity"]);
  });
});

/**
 * A header as the fit reads it, `width` wide with 20 px of padding each side and `border` px of
 * border, its first part starting inside its padding and its last ending `needs` px after that
 * with the bell's name drawn and `alone` px after it with the bell alone; `parts` false draws
 * none. Its marks are its attributes.
 */
function header({ width = 545, border = 0, needs = 505, alone = 450, parts = true } = {}) {
  vi.stubGlobal("getComputedStyle", () => ({
    paddingLeft: "20px",
    paddingRight: "20px",
    borderLeftWidth: `${border}px`,
    borderRightWidth: `${border}px`,
  }));
  const marks = new Set<string>();
  const start = 20 + border;
  const made = {
    marks,
    width,
    getBoundingClientRect: () => ({ left: 0, width: made.width }) as DOMRect,
    firstElementChild: parts ? { getBoundingClientRect: () => ({ left: start }) as DOMRect } : null,
    lastElementChild: parts
      ? {
          getBoundingClientRect: () =>
            ({ right: start + (marks.has("data-tight") ? alone : needs) }) as DOMRect,
        }
      : null,
    removeAttribute: (name: string) => marks.delete(name),
    toggleAttribute(name: string, on?: boolean) {
      if (on) marks.add(name);
      else marks.delete(name);
      return on === true;
    },
  };
  return made;
}

const element = (made: ReturnType<typeof header>) => made as unknown as Element;

describe("how far the header's parts run past its room", () => {
  it("is none where they end at its padding, and what they run past it by", () => {
    expect(overrun(element(header({ needs: 505 })))).toBe(0);
    expect(overrun(element(header({ needs: 521.25 })))).toBe(16.25);
    expect(overrun(element(header({ needs: 400 })))).toBe(-105);
  });

  it("takes a border off its room as well as its padding", () => {
    expect(overrun(element(header({ border: 1, needs: 505 })))).toBe(2);
  });

  it("is none for a header with no parts", () => {
    expect(overrun(element(header({ parts: false })))).toBe(0);
  });
});

describe("marking the header tight", () => {
  it("marks a header whose parts run past it with the bell's name drawn", () => {
    const one = header({ needs: 521 });
    fit(element(one));
    expect(one.marks.has("data-tight")).toBe(true);
    // Measured with the name drawn again, it stays marked, though the bell alone fits.
    fit(element(one));
    expect(one.marks.has("data-tight")).toBe(true);
  });

  it("takes the mark back once the bell's name fits again", () => {
    const one = header({ needs: 521 });
    fit(element(one));
    one.width = 561;
    fit(element(one));
    expect(one.marks.has("data-tight")).toBe(false);
  });

  it("takes half a pixel of rounding for no overrun", () => {
    const close = header({ needs: 505.5 });
    fit(element(close));
    expect(close.marks.has("data-tight")).toBe(false);
    const past = header({ needs: 505.75 });
    fit(element(past));
    expect(past.marks.has("data-tight")).toBe(true);
  });

  it("leaves a header with no parts unmarked", () => {
    const none = header({ parts: false });
    fit(element(none));
    expect(none.marks.size).toBe(0);
  });
});

/** The observers made, each with what it observes and whether it was ended. */
function observers() {
  const watched: { resized: () => void; observed: unknown[]; disconnected: boolean }[] = [];
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observed: unknown[] = [];
      disconnected = false;
      constructor(readonly resized: () => void) {
        watched.push(this);
      }
      observe(node: unknown) {
        this.observed.push(node);
      }
      disconnect() {
        this.disconnected = true;
      }
    },
  );
  return watched;
}

describe("following the header", () => {
  it("marks it anew whenever its width changes, until ended", () => {
    const watched = observers();
    const one = header({ needs: 521 });
    const end = followHeader(element(one));
    expect(watched[0]?.observed).toEqual([one]);
    watched[0]?.resized();
    expect(one.marks.has("data-tight")).toBe(true);
    // A panel closes beside it: the header widens.
    one.width = 945;
    watched[0]?.resized();
    expect(one.marks.has("data-tight")).toBe(false);
    end();
    expect(watched[0]?.disconnected).toBe(true);
  });

  it("follows the header its ref is given, marked anew when the row asks, until it goes", () => {
    const watched = observers();
    const fitted = headerFit();
    // Asked before any header is drawn, or once it is gone from the page, it marks nothing.
    expect(() => fitted.again()).not.toThrow();
    const one = Object.assign(header({ needs: 521 }), { isConnected: true });
    const as = one as unknown as HTMLElement;
    const end = fitted.attach(as);
    expect(watched[0]?.observed).toEqual([one]);
    fitted.again();
    expect(one.marks.has("data-tight")).toBe(true);
    one.isConnected = false;
    one.width = 945;
    fitted.again();
    expect(one.marks.has("data-tight")).toBe(true);
    end?.();
    expect(watched[0]?.disconnected).toBe(true);
    expect(fitted.attach(null)).toBeUndefined();
    one.isConnected = true;
    fitted.again();
    expect(one.marks.has("data-tight")).toBe(true);
  });
});
