import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import {
  cards,
  docs,
  edges,
  outside,
  reader,
  similarities,
  topics,
} from "./document-graph-fixture";
import { DocumentGraphView } from "./document-graph-view";
import type { DocumentGraphNode } from "./document-graph-view-model";

function render(
  currentPath: string,
  nodes: DocumentGraphNode[] = docs,
  withTopics = true,
  selectedPath?: string | null,
) {
  return renderToStaticMarkup(
    <DocumentGraphView
      selectedPath={selectedPath}
      nodes={nodes}
      edges={edges}
      currentPath={currentPath}
      topics={withTopics ? topics : []}
      similar={similarities}
      hrefFor={(p) => `/project/@branch/${p}`}
      onClose={() => {}}
    />,
  );
}
describe("document graph reader", () => {
  it("offers topics as the default with an index, and folder browsing when the collection lacks one", () => {
    expect(render("docs/product/README.md")).toContain('data-kind="topic"');
    const folder = render("docs/product/README.md", docs, false);
    expect(folder).toContain('data-kind="folder"');
    expect(folder).toContain(`data-path="${cards.path}"`);
    expect(folder).not.toContain(outside.path);
    expect(render("docs/", [])).toContain("No documents in this view");
  });
  it("uses restored selections, including external neighbors, and falls back for a missing target", () => {
    expect(render("docs/product/README.md", docs, true, outside.path)).toContain(
      `href="/project/@branch/${outside.path}"`,
    );
    expect(render(reader.path, docs, true, null)).not.toContain('aria-label="Document details"');
    expect(render("docs/product", docs, true, "not-served")).not.toContain(
      'aria-label="Document details"',
    );
  });
  it("opens an ordinary doc on its actual neighborhood and exposes a scoped reader link", () => {
    const html = render(reader.path);
    expect(html).toContain('aria-label="Links from this document"');
    expect(html).toContain('aria-label="Links to this document"');
    expect(html).toContain('aria-label="Similar documents"');
    expect(html).toContain(`href="/project/@branch/${reader.path}"`);
    expect(html).toContain(reader.summary);
    expect(html).toContain(outside.path);
  });
});
