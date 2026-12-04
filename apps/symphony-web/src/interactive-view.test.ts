// The top-layer fallback and the sandbox's one-way exit signal. A real browser measures the
// native, page-width and fixed-viewport layouts and checks focus in html_documents.rs.
import { describe, expect, it, vi } from "vitest";
import { expandInteractive } from "./interactive-fullscreen";
import { putMediaStyle } from "./media-style";

function fixture() {
  const page = new EventTarget();
  const doc = Object.assign(new EventTarget(), {
    fullscreenEnabled: true,
    fullscreenElement: null as HTMLElement | null,
    defaultView: page,
    exitFullscreen: vi.fn(async () => {}),
  });
  const panel = Object.assign(new EventTarget(), {
    ownerDocument: doc,
    dataset: {} as Record<string, string>,
    setAttribute: vi.fn(),
    removeAttribute: vi.fn(),
    requestFullscreen: vi.fn(async () => {}),
    showPopover: vi.fn(),
  });
  const button = { isConnected: true, focus: vi.fn() };
  const child = { postMessage: vi.fn() };
  const changed = vi.fn();
  const expand = () =>
    expandInteractive(
      panel as unknown as HTMLElement,
      button as unknown as HTMLButtonElement,
      { contentWindow: child } as unknown as HTMLIFrameElement,
      changed,
    );
  const message = (source: object, origin: string, type: string) =>
    page.dispatchEvent(Object.assign(new Event("message"), { source, origin, data: { type } }));
  return { doc, panel, button, child, changed, expand, message };
}

describe("an expanded interactive document", () => {
  it("listens only to its own sandbox for an exit and restores focus once", () => {
    const { doc, panel, child, button, changed, expand, message } = fixture();
    doc.fullscreenEnabled = false;
    const leave = expand();
    expect(panel.dataset.expanded).toBe("true");
    expect(panel.showPopover).toHaveBeenCalledOnce();
    expect(panel.requestFullscreen).not.toHaveBeenCalled();
    const exit = "symphony:exit-fullscreen";
    message({}, "null", exit);
    message(child, "https://example.org", exit);
    message(child, "null", "symphony:fullscreen");
    expect(changed.mock.calls).toEqual([[true]]);
    message(child, "null", exit);
    leave();
    message(child, "null", exit);
    expect(changed.mock.calls).toEqual([[true], [false]]);
    expect(panel.dataset.expanded).toBeUndefined();
    expect(button.focus).toHaveBeenCalledTimes(2);
    expect(child.postMessage.mock.calls).toEqual([
      [{ type: "symphony:fullscreen", expanded: true }, "*"],
      [{ type: "symphony:fullscreen", expanded: false }, "*"],
    ]);
  });
  it("returns to the very same button when the browser exits native fullscreen", () => {
    const { doc, panel, changed, expand, button } = fixture();
    expand();
    doc.fullscreenElement = panel as unknown as HTMLElement;
    doc.dispatchEvent(new Event("fullscreenchange"));
    doc.fullscreenElement = null;
    doc.dispatchEvent(new Event("fullscreenchange"));
    expect(changed.mock.calls).toEqual([[true], [false]]);
    expect(panel.showPopover).not.toHaveBeenCalled();
    expect(button.focus).toHaveBeenLastCalledWith({ preventScroll: true });
  });
  it("keeps the fixed panel when both APIs decline, and Escape closes it", async () => {
    const { doc, panel, expand } = fixture();
    panel.requestFullscreen.mockRejectedValue(new Error("restricted"));
    panel.showPopover.mockImplementation(() => {
      throw new Error("restricted");
    });
    expand();
    await Promise.resolve();
    expect(panel.dataset.expanded).toBe("true");
    expect(panel.removeAttribute).toHaveBeenCalledWith("popover");
    doc.dispatchEvent(Object.assign(new Event("keydown"), { key: "Tab" }));
    expect(panel.dataset.expanded).toBe("true");
    doc.dispatchEvent(Object.assign(new Event("keydown"), { key: "Escape" }));
    expect(panel.dataset.expanded).toBeUndefined();
  });
  it("dismisses the view when the browser dismisses its popover", () => {
    const { doc, panel, changed, expand } = fixture();
    doc.fullscreenEnabled = false;
    expand();
    panel.dispatchEvent(Object.assign(new Event("toggle"), { newState: "closed" }));
    expect(changed.mock.calls).toEqual([[true], [false]]);
  });

  it("exits a native request that completes after the reader closed the view", async () => {
    const { doc, panel, expand } = fixture();
    let granted = () => {};
    panel.requestFullscreen.mockImplementation(
      () =>
        new Promise<void>((resolve) => {
          granted = resolve;
        }),
    );
    const leave = expand();
    leave();
    doc.fullscreenElement = panel as unknown as HTMLElement;
    granted();
    await Promise.resolve();
    expect(doc.exitFullscreen).toHaveBeenCalledOnce();
  });
});

describe("the styles of a deferred media block", () => {
  it.each([null, { name: "project theme" }])("inserts one sheet ahead of %j", (theme) => {
    const inserted: { id: string; textContent: string }[] = [];
    const insertBefore = vi.fn((element) => {
      inserted.push(element);
    });
    const create = vi.fn(() => ({ id: "", textContent: "" }));
    vi.stubGlobal("document", {
      getElementById: (id: string) => inserted.find((element) => element.id === id),
      createElement: create,
      head: {
        insertBefore,
        querySelector: (selector: string) => (selector === "[data-symphony-theme]" ? theme : null),
      },
    });
    try {
      putMediaStyle("plot-style", ".plot{color:var(--foreground)}");
      putMediaStyle("plot-style", ".plot{color:var(--foreground)}");
      expect(create).toHaveBeenCalledOnce();
      expect(insertBefore).toHaveBeenCalledOnce();
      expect(insertBefore).toHaveBeenCalledWith(
        { id: "plot-style", textContent: ".plot{color:var(--foreground)}" },
        theme,
      );
    } finally {
      vi.unstubAllGlobals();
    }
  });
});
