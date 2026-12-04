import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { FeatureCard } from "./feature-card";
import {
  copyFeature,
  FeatureDetail,
  featureLinks,
  followFeatures,
  openFeatureDialog,
} from "./feature-detail";

beforeEach(() => vi.stubGlobal("document", { getElementById: () => null }));
afterEach(() => vi.unstubAllGlobals());

describe("a feature card", () => {
  const src = "/@topic/docs/atlas.html?v=123#v=card&f=t%3Aone";
  it("keeps checkout for the link and frame and produces reusable Markdown from its title", () => {
    expect(featureLinks(src, "My [line]\ncomments")).toEqual({
      link: "/@topic/docs/atlas.html#v=card&f=t%3Aone",
      frame: "/@topic/docs/atlas.html?v=123&raw#v=card&f=t%3Aone",
      markdown: '[My \\[line\\] comments](</docs/atlas.html#v=card&f=t%3Aone> "symphony-feature")',
    });
  });
  it("draws only title and status until a reader opens it", () => {
    const html = renderToStaticMarkup(
      <FeatureCard src={src} title="Line comments" status="Available" />,
    );
    expect(html).toContain('aria-haspopup="dialog"');
    expect(html.replace(/<[^>]+>/g, "")).toBe("Line commentsAvailable");
    expect(html).not.toContain("<iframe");
  });
  it.each([
    "/docs/atlas.html",
    "/docs/atlas.html#v=card&f=",
    "/docs/atlas.html#v=card&f=%zz",
    "/docs/atlas.html#v=card&f=a&b=c",
    "https://example.org/a.html#v=card&f=a",
    "/%2e%2e/atlas.html#v=card&f=a",
  ])("leaves a readable fallback for %s", (address) => {
    expect(featureLinks(address, "Unavailable")).toBeNull();
    expect(
      renderToStaticMarkup(<FeatureCard src={address} title="Unavailable" status="Yes" />),
    ).toBe("<span>Feature unavailable: Unavailable</span>");
  });
  it("requires both summary fields", () => {
    expect(renderToStaticMarkup(<FeatureCard src={src} title="A" status=" " />)).toContain(
      "Feature unavailable",
    );
    expect(renderToStaticMarkup(<FeatureCard src={src} title="" status="OK" />)).toContain(
      "Feature unavailable",
    );
  });
});

describe("an open feature detail", () => {
  const links = {
    link: "/project/@branch/docs/chart.html#v=card&f=a",
    frame: "/project/@branch/docs/chart.html?raw#v=card&f=a",
    markdown: '[Run](</docs/chart.html#v=card&f=a> "symphony-feature")',
  };
  it("contains only one frame and the native dialog controls", () => {
    const html = renderToStaticMarkup(
      <FeatureDetail
        links={links}
        src="/@branch/docs/chart.html#v=card&f=a"
        title="Run"
        close={() => {}}
      />,
    );
    expect(html).toContain("aria-labelledby=");
    for (const label of ["Close", "Copy link", "Copy Markdown"]) expect(html).toContain(label);
    expect(html.match(/<iframe/g)).toHaveLength(1);
    expect(html).toContain('sandbox="allow-scripts"');
  });
  it("accepts Escape only from its own active opaque frame", () => {
    const owner = new EventTarget();
    vi.stubGlobal("window", owner);
    const dialog = { showModal: vi.fn(), close: vi.fn() };
    const child = {};
    const choose = vi.fn();
    const detach = openFeatureDialog(
      dialog as unknown as HTMLDialogElement,
      { contentWindow: child } as HTMLIFrameElement,
      choose,
    );
    expect(dialog.showModal).toHaveBeenCalledOnce();
    const message = (source: object, origin: string, type: string) =>
      owner.dispatchEvent(Object.assign(new Event("message"), { source, origin, data: { type } }));
    const selected = (source: object, origin: string, id: unknown) =>
      owner.dispatchEvent(
        Object.assign(new Event("message"), {
          source,
          origin,
          data: {
            type: "symphony:feature-selected",
            id,
            title: "ignore",
            src: "//invalid.example",
          },
        }),
      );
    selected({}, "null", "safe");
    selected(child, "https://example.org", "safe");
    selected(child, "null", null);
    selected(child, "null", " ");
    expect(choose).not.toHaveBeenCalled();
    selected(child, "null", "id");
    expect(choose.mock.calls).toEqual([["id"]]);
    const dismiss = "symphony:close-feature";
    message({}, "null", dismiss);
    message(child, "https://example.org", dismiss);
    message(child, "null", "other");
    expect(dialog.close).not.toHaveBeenCalled();
    message(child, "null", dismiss);
    detach();
    message(child, "null", dismiss);
    expect(dialog.close).toHaveBeenCalledOnce();
  });
  it("copies the absolute reader link or markup and offers the exact text after denial", async () => {
    const writeText = vi.fn();
    vi.stubGlobal("navigator", { clipboard: { writeText } });
    vi.stubGlobal("location", { href: "https://symphony.example/project/docs/reader.md" });
    const link = `https://symphony.example${links.link}`;
    expect(await copyFeature(links, false)).toEqual({ manual: "", notice: "Link copied" });
    expect(writeText).toHaveBeenLastCalledWith(link);
    expect(await copyFeature(links, true)).toEqual({ manual: "", notice: "Markdown copied" });
    expect(writeText).toHaveBeenLastCalledWith(links.markdown);
    writeText.mockRejectedValue(new Error("restricted"));
    expect((await copyFeature(links, false)).manual).toBe(link);
    expect((await copyFeature(links, true)).manual).toBe(links.markdown);
  });
});

describe("related feature selections", () => {
  const src = "/@work/docs/my%20viewer.htm?v=abc#v=card&f=first";
  const records = {
    "next/id": { title: "<b>[More]</b>", status: "Available" },
    blank: { title: "  ", status: "bad" },
    incomplete: { title: "Bad" },
  };
  it("looks up only real local IDs, reuses the catalog and escapes the trusted record's title", async () => {
    const result = vi.fn();
    const request = vi.fn(async () => ({ ok: true, json: async () => records }));
    vi.stubGlobal("fetch", request);
    const controller = new AbortController();
    const follow = followFeatures(src, "First", controller.signal, result);
    await follow("next/id");
    for (const invalid of [
      "__proto__",
      "constructor",
      "unknown",
      "blank",
      "incomplete",
      "https://example.org",
    ])
      await follow(invalid);
    expect(request).toHaveBeenCalledTimes(1);
    expect(request).toHaveBeenCalledWith("/@work/docs/my%20viewer.cards.json", {
      mode: "same-origin",
      redirect: "error",
      signal: controller.signal,
    });
    expect(result.mock.calls).toEqual([
      [
        "<b>[More]</b>",
        {
          link: "/@work/docs/my%20viewer.htm#v=card&f=next%2Fid",
          frame: "/@work/docs/my%20viewer.htm?v=abc&raw#v=card&f=next%2Fid",
          markdown: String.raw`[\<b\>\[More\]\</b\>](</docs/my%20viewer.htm#v=card&f=next%2Fid> "symphony-feature")`,
        },
      ],
    ]);
    await follow("first");
    expect(result).toHaveBeenLastCalledWith("First", featureLinks(src, "First"));
    controller.abort();
    await follow("next/id");
    expect(result).toHaveBeenCalledTimes(2);
  });
  it("keeps Back after a pending catalog returns, and ignores an answer after close", async () => {
    const result = vi.fn();
    let resolve = (_value: typeof records) => {};
    const promise = new Promise<typeof records>((done) => {
      resolve = done;
    });
    vi.stubGlobal(
      "fetch",
      vi.fn(async () => ({ ok: true, json: () => promise })),
    );
    const controller = new AbortController();
    const follow = followFeatures(src, "First", controller.signal, result);
    const earlier = follow("next/id");
    await follow("first");
    resolve(records);
    await earlier;
    expect(result).toHaveBeenCalledTimes(1);
    const pending = follow("next/id");
    controller.abort();
    await pending;
    expect(result).toHaveBeenCalledTimes(1);
  });
  it("can retry a failed catalog without applying an unauthorized feature", async () => {
    const result = vi.fn();
    const request = vi
      .fn()
      .mockRejectedValueOnce(new Error("unavailable"))
      .mockResolvedValueOnce({ ok: false })
      .mockResolvedValueOnce({ ok: true, json: async () => records });
    vi.stubGlobal("fetch", request);
    const follow = followFeatures(src, "First", new AbortController().signal, result);
    await follow("next/id");
    await follow("next/id");
    expect(result).not.toHaveBeenCalled();
    await follow("next/id");
    expect(result).toHaveBeenCalledOnce();
  });
});
