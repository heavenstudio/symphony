// Graph transport rejects malformed or unserved routes, and reading links keep encoded file
// names, the active project base and the checkout scope without importing the graph view.
import { afterEach, describe, expect, it, vi } from "vitest";
import { graphPath, readerAddress } from "./document-graph-link";
import { loadGraph, readDocumentGraph } from "./document-graph-read";
import { reply, server } from "./testing";

afterEach(() => {
  vi.unstubAllGlobals();
  vi.resetModules();
});

const GRAPH = {
  nodes: [
    { path: "docs/A.md", title: "A" },
    { path: "docs/B.md", title: "B" },
  ],
  edges: [{ source: "docs/A.md", target: "docs/B.md" }],
};

describe("the graph read boundary", () => {
  it("loads one scoped, validated graph for either view", async () => {
    const requests = server();
    const pending = loadGraph("@work~graph/docs/A.md", "work~graph", new AbortController().signal);
    expect(requests[0]?.url).toBe("/@work~graph/api/document-graph?path=docs%2FA.md");
    requests[0]?.answer(reply(200, GRAPH));
    expect(await pending).toEqual(GRAPH);
  });
  it("rejects an invalid graph and a reply received after cancellation", async () => {
    const requests = server();
    const invalid = loadGraph("docs", "", new AbortController().signal);
    requests
      .at(-1)
      ?.answer(reply(200, { nodes: [], edges: [{ source: "private/A.md", target: "docs/A.md" }] }));
    await expect(invalid).rejects.toThrow("The server's graph could not be read");
    const stopped = new AbortController();
    const late = loadGraph("docs", "", stopped.signal);
    stopped.abort();
    requests.at(-1)?.answer(reply(200, GRAPH));
    await expect(late).rejects.toMatchObject({ name: "AbortError" });
  });
  it("keeps served nodes and directed links, including an empty graph", () => {
    expect(readDocumentGraph(GRAPH)).toEqual(GRAPH);
    expect(readDocumentGraph({ nodes: [], edges: [] })).toEqual({ nodes: [], edges: [] });
    expect(readDocumentGraph({ ...GRAPH, newer: true })).toEqual({ ...GRAPH, newer: true });
    expect(
      readDocumentGraph({ nodes: [{ path: "docs/a #b?.md", title: "Special name" }], edges: [] }),
    ).not.toBeNull();
  });
  it("keeps separately typed topics and similarities at known nodes", () => {
    const indexed = {
      ...GRAPH,
      topics: [{ id: "one", title: "One", paths: ["docs/A.md"] }],
      similar: [{ source: "docs/A.md", target: "docs/B.md", score: 0.8 }],
    };
    expect(readDocumentGraph(indexed)).toEqual(indexed);
  });
  it.each([
    { topics: {} },
    { topics: [null] },
    { topics: [{ id: "x", title: "X", paths: ["private/Secret.md"] }] },
    { topics: [{ id: "x", paths: [] }] },
    { similar: {} },
    { similar: [null] },
    { similar: [{ source: "docs/A.md", target: "private/Secret.md", score: 0.8 }] },
    { similar: [{ source: "docs/A.md", target: "docs/B.md", score: Number.NaN }] },
    { similar: [{ source: "docs/A.md", target: "docs/B.md", score: 2 }] },
  ])("rejects malformed or unknown semantic endpoints %j", (extra) => {
    expect(readDocumentGraph({ ...GRAPH, ...extra })).toBeNull();
  });
  it.each([
    null,
    {},
    { nodes: [] },
    { nodes: {}, edges: [] },
    { nodes: [], edges: {} },
    { ...GRAPH, nodes: [{ path: "docs/A.md" }] },
    { ...GRAPH, nodes: [GRAPH.nodes[0], GRAPH.nodes[0]] },
    { ...GRAPH, edges: [{ source: "docs/A.md", target: "docs/missing.md" }] },
    { ...GRAPH, edges: [{ source: null, target: "docs/B.md" }] },
  ])("rejects malformed graph data %j", (value) => expect(readDocumentGraph(value)).toBeNull());
  it.each([
    "https://example.org/A.md",
    "//foreign/A.md",
    "private/A.md",
    "docs/../A.md",
    "docs/./A.md",
    "docs//A.md",
    "docs/evil\\A.md",
    "docs/A.md#x",
    "docs/A.md?raw",
    "docs/\n.md",
    "docs/A.html",
    "tasks/A.md",
  ])("rejects unsafe or unserved node route %s", (path) => {
    expect(readDocumentGraph({ nodes: [{ path, title: "A" }], edges: [] })).toBeNull();
  });
});

describe("graph navigation", () => {
  it("keeps document, folder and checkout scope in native URLs", () => {
    expect(readerAddress("docs/product/README.md", "", false)).toBe("/docs/product/README.md");
    expect(readerAddress("docs", "", true)).toBe("/docs/");
    expect(readerAddress("@feature~graph/manual/A.md", "feature~graph", false)).toBe(
      "/@feature~graph/manual/A.md",
    );
    expect(readerAddress("manual/A.md", "feature~graph", false)).toBe(
      "/@feature~graph/manual/A.md",
    );
    expect(readerAddress("", "", true)).toBe("/");
    expect(graphPath("/docs/product/", "")).toBe("docs/product");
    expect(readerAddress("docs/a #b?.md", "", false)).toBe("/docs/a%20%23b%3F.md");
  });
  it("uses another project's configured collection and its project base", async () => {
    vi.stubGlobal("document", {
      getElementById: () => ({
        textContent: JSON.stringify({
          name: "Manual",
          register: "",
          base: "/alpha",
          entrypoints: ["manual"],
          nav: [],
        }),
      }),
    });
    const links = await import("./document-graph-link");
    const reads = await import("./document-graph-read");
    expect(links.readerAddress("manual/A.md", "work~topic", false)).toBe(
      "/alpha/@work~topic/manual/A.md",
    );
    expect(
      reads.readDocumentGraph({ nodes: [{ path: "manual/A.md", title: "A" }], edges: [] }),
    ).not.toBeNull();
    expect(reads.readDocumentGraph(GRAPH)).toBeNull();
  });
});
