// Render document media in place. HTML views and plugin viewers load their controls only when
// the document actually has a matching block. The opened feature dialog has its own module.
// A board picture and its mockup frame live in media-picture.tsx; file-viewer.tsx draws a
// plugin's custom element with the same escaping rules as symphony-blocks.

import { useMemo } from "react";
import { chunkFailed, useChunk } from "./chunk";
import { FeatureCard } from "./feature-card";
import type { FileMediaBlock } from "./file-viewer";
import { interactiveAddress } from "./interactive-address";
import { MockupFrame, useMediaShown, WAITING } from "./media-picture";
import { href } from "./project";
import { useVisibility } from "./viewport";
import type { Image, Media } from "./wire";

/** A piece of media as the blocks hold it: a mockup, a file in its viewer, or a gallery. */
export function MediaView({ media }: { media: Media }) {
  switch (media.kind) {
    case "mockup":
      return <MockupFrame src={media.src} caption={media.label} />;
    case "feature":
      return <FeatureCard src={media.src} title={media.label} status={media.status} />;
    case "interactive":
      return <InlineHtml src={media.src} caption={media.label} />;
    case "viewer":
    case "gallery":
      return <FileMedia media={media} />;
    default:
      return (
        <span className="unknown-block" role="alert">
          Unsupported media: {unknownMedia(media)}
        </span>
      );
  }
}

let interactive: typeof import("./interactive-view").InteractiveView | null = null;
export const loadHtmlView = () =>
  import("./interactive-view").then((chunk) => (interactive = chunk.InteractiveView));

/** Keep the view's full-size link available while its frame and controls load. */
function InlineHtml({ src, caption }: { src: string; caption: string }) {
  const [View, failed, retry] = useChunk(loadHtmlView, () => interactive);
  if (View) return <View src={src} caption={caption} />;
  const address = interactiveAddress(src);
  if (!address || !caption.trim())
    return <span>Interactive view unavailable: {caption || src}</span>;
  return (
    <span className="interactive-view-slot" aria-busy={!failed}>
      <a href={address}>Open {caption} full size</a>
      {failed && chunkFailed("The interactive view", retry, true)}
    </span>
  );
}

let fileViewer: typeof import("./file-viewer").FileMedia | null = null;
export const loadFileViewer = () =>
  import("./file-viewer").then((chunk) => (fileViewer = chunk.FileMedia));

/** Plugin and gallery controls load where a page actually has either. Keep the viewer's box
 * or the gallery's grid reserved while the module comes. */
function FileMedia({ media }: { media: FileMediaBlock }) {
  const [View, failed, retry] = useChunk(loadFileViewer, () => fileViewer);
  if (View) return <View media={media} />;
  if (failed) return chunkFailed("The file viewer", retry, true);
  if (media.kind === "viewer") return <span className="viewer-shell" aria-busy="true" />;
  return (
    <div className="gallery-grid" aria-busy="true">
      {media.items.map((item) => (
        <article className="gallery-card" key={item.name} />
      ))}
    </div>
  );
}

/**
 * The `kind` of media of no kind the wire types know. No kind they know is left undrawn: a kind the
 * Rust adds fails the type check here. What does reach it is a kind a newer server sent; one whose
 * `kind` is no text, which no read lets through, is `unnamed`.
 */
function unknownMedia(media: never): string {
  const kind = (media as { kind?: unknown }).kind;
  return typeof kind === "string" ? kind : "unnamed";
}

/**
 * A document's picture with the server's sizes, original and presentation. Until it comes into
 * view its src is WAITING, so it is a sized picture from its first frame and only that node's src
 * changes, which keeps a keyboard's focus on it. Its address and its original's are written under
 * the project's base, as a link's is.
 */
export function DocumentPicture({ image }: { image: Image }) {
  const [shown, watch] = useVisibility();
  useMediaShown(shown);
  const given = image.presentation.attributes ?? {};
  const full = given["data-full"];
  const style = given.style;
  // The server's attributes, each by the name React gives it (`tabindex` as `tabIndex`); the style
  // is written as given, by the ref below.
  const attributes: object = {
    width: given.width,
    height: given.height,
    loading: given.loading ?? "lazy",
    decoding: given.decoding ?? "async",
    role: given.role,
    tabIndex: given.tabindex,
    "aria-label": given["aria-label"],
    "aria-hidden": given["aria-hidden"],
    "data-full": full === undefined ? undefined : href(full),
  };
  const ref = useMemo(() => pictureRef(watch, style), [watch, style]);
  return (
    <img
      src={shown ? href(image.src) : WAITING}
      alt={image.alt}
      className={image.presentation.class ?? ""}
      id={image.presentation.id ?? ""}
      title={image.presentation.title ?? ""}
      {...attributes}
      ref={ref}
    />
  );
}

/**
 * A picture's one ref, which an element that spreads its presentation and needs a ref of its own
 * takes too: it watches the element until it comes into view (`watch`) and writes its `style` as
 * given, and what it returns undoes both.
 */
export function pictureRef(
  watch: (node: Element | null) => () => void,
  style: string | undefined,
): (node: Element | null) => () => void {
  return (node) => {
    const unwatch = watch(node);
    const unstyle = style === undefined ? undefined : writtenStyle(style)(node);
    return () => {
      unwatch();
      unstyle?.();
    };
  };
}

/** A ref that writes a style attribute as given: one element's, of any kind. */
export type StyleRef = (node: Element | null) => (() => void) | undefined;

/**
 * Each style's ref, so an element drawn again with the same style keeps its ref and is let be. A
 * ref no element holds any more is let go: the map holds the styles the page draws, not every
 * style it ever drew.
 */
const STYLE_REFS = new Map<string, StyleRef>();

/** How many styles have a ref now (`writtenStyle`): the tests read it. */
export function styleRefs(): number {
  return STYLE_REFS.size;
}

/**
 * A ref that writes `css` as the element's style attribute, as given, as the Dioxus client writes
 * it. React's `style` takes an object, which it sets property by property: a value with
 * `!important`, which no property takes, and a declaration after a comment would be lost. As the
 * Dioxus client's interpreter sets a `style` (dioxus-interpreter-js, `setAttributeInner`), each
 * property the element already had (a centred container's `text-align`, which React set first)
 * and the written style does not set is set again after it. The element drawn without it again,
 * or with another style, has its style as it was before this one was written. One ref per style,
 * the same each time while an element holds it, so an element drawn again with it is let be.
 */
export function writtenStyle(css: string): StyleRef {
  let ref = STYLE_REFS.get(css);
  if (ref === undefined) {
    let held = 0;
    const written: StyleRef = (node) => {
      if (node === null) return undefined;
      // Held again after it was let go (another element took it as one let it go): kept again.
      held += 1;
      STYLE_REFS.set(css, written);
      const before = node.getAttribute("style");
      const { style } = node as HTMLElement;
      const own: [string, string][] = [];
      for (let at = 0; at < style.length; at += 1) {
        const name = style.item(at);
        own.push([name, style.getPropertyValue(name)]);
      }
      node.setAttribute("style", css);
      for (const [name, value] of own) {
        if (style.getPropertyValue(name) === "") style.setProperty(name, value);
      }
      return () => {
        if (before === null) node.removeAttribute("style");
        else node.setAttribute("style", before);
        held -= 1;
        if (held === 0 && STYLE_REFS.get(css) === written) STYLE_REFS.delete(css);
      };
    };
    ref = written;
    STYLE_REFS.set(css, ref);
  }
  return ref;
}
