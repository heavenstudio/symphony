import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, describe, expect, it, vi } from "vitest";
import { DocumentBacklinks } from "./document-backlinks";
import {
  BacklinksList,
  BacklinksResult,
  loadBacklinks,
  watchBacklinks,
} from "./document-backlinks-list";
import { fire, reading, reply, server, turn, until } from "./testing";

afterEach(() => vi.unstubAllGlobals());

const props = { path: "@work~graph/docs/Product specs.md", scope: "work~graph" };
const current = { path: "docs/Product specs.md", title: "Product specs" };
const alpha = { path: "docs/archive/A.md", title: "Review" };
const beta = { path: "docs/product/B.md", title: "Review" };
const first = { path: "docs/design/C.md", title: "Access" };
const last = { path: "docs/Elsewhere.md", title: "Zebra" };
const from = (source: typeof current, target: typeof current) => ({
  source: source.path,
  target: target.path,
});
const graph = {
  nodes: [current, beta, last, alpha, first],
  edges: [
    from(beta, current),
    from(first, current),
    from(current, last),
    from(alpha, current),
    from(beta, current),
    from(current, current),
  ],
  similar: [{ ...from(last, current), score: 0.99 }],
};

describe("ordinary document backlinks", () => {
  it("offers a closed native control without rendering the list or fetching a graph", () => {
    const requests = server();
    expect(renderToStaticMarkup(<DocumentBacklinks {...props} />)).toBe(
      '<details class="document-backlinks"><summary>Links to this document</summary></details>',
    );
    expect(requests).toEqual([]);
    expect(renderToStaticMarkup(<BacklinksList {...props} />)).toContain('aria-busy="true"');
  });
  it("reads the active checkout once and deduplicates and sorts authored incoming sources", async () => {
    const requests = server();
    const pending = loadBacklinks(props, new AbortController().signal);
    expect(requests.map((r) => r.url)).toEqual([
      "/@work~graph/api/document-graph?path=docs%2FProduct%20specs.md",
    ]);
    requests[0]?.answer(reply(200, graph));
    expect(await pending).toEqual([first, alpha, beta]);
  });
  it("keeps an isolated document distinct from an unreadable index or a missing target", async () => {
    const requests = server();
    const read = async (data: unknown) => {
      const pending = loadBacklinks(props, new AbortController().signal);
      requests.at(-1)?.answer(reply(200, data));
      return pending;
    };
    expect(await read({ nodes: [current], edges: [] })).toEqual([]);
    await expect(read({ nodes: [], edges: [] })).rejects.toThrow("could not be read");
    await expect(
      read({ ...graph, edges: [{ source: "private/fake.md", target: current.path }] }),
    ).rejects.toThrow("could not be read");
  });
  it("links to ordinary scoped reader addresses and distinguishes documents with the same title", () => {
    const emptyTitle = { path: "docs/C #1.md", title: " " };
    const html = renderToStaticMarkup(
      <BacklinksResult
        scope={props.scope}
        reading={{ status: "ready", rows: [first, alpha, beta, emptyTitle] }}
        retry={() => {}}
      />,
    );
    expect(html).toContain('href="/@work~graph/docs/design/C.md">Access</a>');
    expect(html).toContain('href="/@work~graph/docs/archive/A.md">Review (docs/archive/A.md)</a>');
    expect(html).toContain('href="/@work~graph/docs/product/B.md">Review (docs/product/B.md)</a>');
    expect(html).toContain('href="/@work~graph/docs/C%20%231.md">docs/C #1.md</a>');
    expect(html).not.toContain("view=graph");
  });
  it("shows a transport failure and gives the reader a working retry before rendering a new success", async () => {
    const requests = server();
    const show = vi.fn();
    watchBacklinks(props, show);
    requests[0]?.answer(reply(503, { error: "Temporarily unavailable" }));
    await until(() => expect(show).toHaveBeenCalledOnce());
    const failure = show.mock.calls[0]?.[0];
    expect(failure.status).toBe("failed");
    const failed = BacklinksResult({
      scope: "",
      reading: failure,
      retry: () => watchBacklinks(props, show),
    });
    expect(renderToStaticMarkup(failed)).toContain('role="alert"');
    expect(renderToStaticMarkup(failed)).toContain("Temporarily unavailable");
    fire(failed, reading("Retry"), "onClick");
    expect(requests).toHaveLength(2);
    requests[1]?.answer(reply(200, { nodes: [current], edges: [] }));
    await until(() => expect(show).toHaveBeenCalledTimes(2));
    expect(
      renderToStaticMarkup(
        <BacklinksResult scope="" reading={show.mock.calls[1]?.[0]} retry={() => {}} />,
      ),
    ).toBe("<p>No other documents link here.</p>");
  });
  it.each([200, 503])(
    "aborts stale reads and ignores a late %i after navigating away",
    async (status) => {
      const requests = server();
      const show = vi.fn();
      const cancel = watchBacklinks(props, show);
      cancel();
      expect(requests[0]?.signal?.aborted).toBe(true);
      requests[0]?.answer(reply(status, status === 200 ? graph : { error: "Older result" }));
      await turn();
      expect(show).not.toHaveBeenCalled();
    },
  );
});
