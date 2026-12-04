// Loaded only for an opened feature: validate the locality of related IDs, copy their canonical
// links, and display the chosen detail in its own opaque frame.
import { useEffect, useId, useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { Button } from "./button";
import STYLE from "./feature-detail.css?inline";
import { featureFragment, interactiveAddress } from "./interactive-address";
import { putMediaStyle } from "./media-style";
import { fileAddress } from "./project";

export interface DetailProps {
  src: string;
  title: string;
  close: () => void;
}

export function OpenFeature(props: DetailProps) {
  const links = featureLinks(props.src, props.title);
  return links && createPortal(<FeatureDetail {...props} links={links} />, document.body);
}

/** Links keep the feature ID. Markdown uses a project-root route that works from any document,
 * while a reader sharing a browser link keeps the checkout and project they were reading. */
export function featureLinks(src: string, title: string) {
  const address = interactiveAddress(src);
  const fragment = featureFragment(src);
  if (!address || !fragment) return null;
  const route = (src.split(/[?#]/)[0] ?? "").replace(/^\/@[^/]+\//, "/");
  const link = (address.split(/[?#]/)[0] ?? "") + fragment;
  const label = title.replace(/[\r\n]+/g, " ").replace(/[\\`*_~<>!&[\]]/g, "\\$&");
  const markdown = `[${label}](<${route}${fragment}> "symphony-feature")`;
  return { link, markdown, frame: fileAddress(address) };
}

/** Open the native modal. Only its own active opaque frame can report navigation or Escape. */
export function openFeatureDialog(
  panel: HTMLDialogElement,
  frame: HTMLIFrameElement,
  choose: (id: string) => void,
): () => void {
  panel.showModal();
  const receive = (event: MessageEvent) => {
    if (event.origin !== "null" || !frame.contentWindow || event.source !== frame.contentWindow)
      return;
    if (event.data?.type === "symphony:close-feature") panel.close();
    if (
      event.data?.type === "symphony:feature-selected" &&
      typeof event.data.id === "string" &&
      event.data.id.trim()
    )
      choose(event.data.id);
  };
  window.addEventListener("message", receive);
  return () => window.removeEventListener("message", receive);
}

/** Resolve an ID against the original viewer's own catalog. The frame cannot supply a URL or
 * title to the reader. Related selections in one dialog share a request; a failed read can retry. */
export function followFeatures(
  src: string,
  initialTitle: string,
  signal: AbortSignal,
  select: (title: string, links: FeatureLinks) => void,
) {
  const original = featureLinks(src, initialTitle);
  if (!original) return () => {};
  const initialId = new URLSearchParams(src.split("#")[1]).get("f");
  const manifest = original.link.split("#")[0]?.replace(/\.html?$/i, ".cards.json");
  let catalog: Promise<unknown> | undefined;
  let requested = 0;
  let applied = 0;
  return async (id: string) => {
    const order = ++requested;
    if (signal.aborted || !manifest) return;
    if (id === initialId) {
      applied = order;
      select(initialTitle, original);
      return;
    }
    catalog ??= fetch(manifest, { mode: "same-origin", redirect: "error", signal })
      .then(async (response) => (response.ok ? response.json() : null))
      .catch(() => null);
    const records = await catalog;
    if (!records) catalog = undefined;
    if (
      signal.aborted ||
      order < applied ||
      !records ||
      typeof records !== "object" ||
      !Object.hasOwn(records, id)
    )
      return;
    const record = (records as Record<string, { title?: unknown; status?: unknown } | null>)[id];
    if (
      typeof record?.title !== "string" ||
      !record.title.trim() ||
      typeof record.status !== "string" ||
      !record.status.trim()
    )
      return;
    // encodeURIComponent also refuses a malformed surrogate, even if a broken catalog names it.
    let encoded: string;
    try {
      encoded = encodeURIComponent(id);
    } catch {
      return;
    }
    const title = record.title.trim();
    const links = featureLinks(`${src.split("#")[0]}#v=card&f=${encoded}`, title);
    if (links) {
      applied = order;
      select(title, links);
    }
  };
}

type FeatureLinks = NonNullable<ReturnType<typeof featureLinks>>;

/** If a browser denies clipboard access, the reader can select the same text in the dialog. */
export async function copyFeature(links: FeatureLinks, markdown: boolean) {
  const value = markdown ? links.markdown : new URL(links.link, location.href).href;
  try {
    await navigator.clipboard.writeText(value);
    return { manual: "", notice: markdown ? "Markdown copied" : "Link copied" };
  } catch {
    return { manual: value, notice: "Select and copy the text below." };
  }
}

export function FeatureDetail({
  links,
  src,
  title,
  close,
}: {
  links: FeatureLinks;
  src: string;
  title: string;
  close: () => void;
}) {
  useLayoutEffect(() => putMediaStyle("feature-dialog-style", STYLE), []);
  const dialog = useRef<HTMLDialogElement>(null);
  const frame = useRef<HTMLIFrameElement>(null);
  const heading = useId();
  const lastCopy = useRef(0);
  const [{ notice, manual }, setCopy] = useState({ notice: "", manual: "" });
  const [selected, setSelected] = useState({ title, links });
  useEffect(() => {
    if (!dialog.current || !frame.current) return;
    const controller = new AbortController();
    const follow = followFeatures(src, title, controller.signal, (nextTitle, nextLinks) => {
      lastCopy.current += 1;
      setSelected({ title: nextTitle, links: nextLinks });
      setCopy({ notice: "", manual: "" });
    });
    const stop = openFeatureDialog(dialog.current, frame.current, (id) => void follow(id));
    return () => {
      controller.abort();
      stop();
    };
  }, [src, title]);
  async function copy(markdown: boolean) {
    const order = ++lastCopy.current;
    const result = await copyFeature(selected.links, markdown);
    if (order === lastCopy.current) setCopy(result);
  }
  return (
    <dialog className="feature-dialog" aria-labelledby={heading} ref={dialog} onClose={close}>
      <header>
        <h2 id={heading}>{selected.title}</h2>
        <Button
          type="button"
          className="feature-dialog-close"
          onClick={() => dialog.current?.close()}
        >
          Close
        </Button>
      </header>
      <div className="feature-dialog-share">
        <Button type="button" size="sm" onClick={() => void copy(false)}>
          Copy link
        </Button>
        <Button type="button" size="sm" onClick={() => void copy(true)}>
          Copy Markdown
        </Button>
        <span role="status">{notice}</span>
        {manual && (
          <input
            aria-label="Text to copy"
            readOnly
            value={manual}
            onFocus={(event) => event.currentTarget.select()}
            ref={(input) => {
              input?.focus();
              input?.select();
            }}
          />
        )}
      </div>
      <iframe
        name="symphony-feature-dialog"
        title={selected.title}
        src={links.frame}
        sandbox="allow-scripts"
        referrerPolicy="no-referrer"
        ref={frame}
      />
    </dialog>
  );
}
