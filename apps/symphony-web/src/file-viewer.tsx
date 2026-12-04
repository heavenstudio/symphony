// A project file once its viewer is needed, directly or in an opened gallery card.
// The custom element and its attributes follow the escaping rules of symphony-blocks.
import { useState } from "react";
import { Button } from "./button";
import { isName, label, localAsset, useMediaShown } from "./media-picture";
import { href } from "./project";
import { useVisibility } from "./viewport";
import type { GalleryItem, Media, View, Viewer } from "./wire";

/** Whether `name` is a custom element's: an attribute's name holding a hyphen. */
function isElement(name: string): boolean {
  return isName(name) && name.includes("-");
}

const ESCAPES: Record<string, string> = {
  "&": "&amp;",
  "<": "&lt;",
  ">": "&gt;",
  '"': "&quot;",
  "'": "&#x27;",
};

function escapeText(text: string): string {
  return text.replace(/[&<>"']/g, (char) => ESCAPES[char] ?? char);
}

/**
 * The viewer's element for the file at `src`, captioned `label`, with `poster` shown before it
 * loads: its markup, every value escaped, or null when the viewer names no custom element. An
 * attribute whose name is not an attribute's is left out.
 */
export function elementHtml(
  viewer: Viewer,
  src: string,
  label: string,
  poster: string | null,
): string | null {
  if (!isElement(viewer.element)) return null;
  const given: [string, string][] = [
    ["src", src],
    ["alt", label],
    ...viewer.attributes,
    ...(poster == null ? [] : [["poster", poster] as [string, string]]),
  ];
  const attributes = given
    .filter(([name]) => isName(name))
    .map(([name, value]) => ` ${name}="${escapeText(value)}"`)
    .join("");
  return `<${viewer.element}${attributes}></${viewer.element}>`;
}

/**
 * A view's attributes as one attribute's value: a line `name=value` for each, leaving out a name
 * that is not an attribute's and a value holding a line break.
 */
export function encoded(view: View): string {
  return view.set
    .filter(([name, value]) => isName(name) && !/[\n\r]/.test(value))
    .map(([name, value]) => `${name}=${value}`)
    .join("\n");
}

export interface FileViewerProps {
  src: string;
  caption: string;
  viewer: Viewer;
  poster?: string | null;
}

/**
 * A file in the viewer its plugin's renderer names: the custom element a project's script
 * defines, drawn from the viewer's data alone, with its caption, a button per view and the
 * download link. The media layer loads the element's script once, when the first stage naming it
 * shows, and a view's button sets the attributes it lists on the element and calls its method.
 * Only a project's own file, script and poster are drawn.
 */
export function FileViewer({ src, caption, viewer, poster = null }: FileViewerProps) {
  const [shown, watch] = useVisibility();
  useMediaShown(shown);
  if (!localAsset(src) || !localAsset(viewer.script)) return null;
  const named = label(src, caption);
  const element = elementHtml(
    viewer,
    src,
    named,
    poster != null && localAsset(poster) ? poster : null,
  );
  if (element === null) return null;
  return (
    <span className="viewer-shell" ref={watch}>
      {shown && (
        <span className="media-viewer">
          <span
            className="viewer-stage"
            data-viewer-script={viewer.script}
            // biome-ignore lint/security/noDangerouslySetInnerHtml: the viewer's element, written from its data with every value escaped (elementHtml)
            dangerouslySetInnerHTML={{ __html: element }}
          />
          <span className="viewer-bar">
            <span>{named}</span>
            {(viewer.views ?? []).map((view, at) => (
              <Button
                // biome-ignore lint/suspicious/noArrayIndexKey: the views are the viewer's, in its order
                key={at}
                type="button"
                title={view.title ?? undefined}
                data-viewer-set={encoded(view)}
                data-viewer-call={view.call ?? undefined}
              >
                {view.label}
              </Button>
            ))}
            {viewer.download != null && (
              <a href={href(src)} download={label(src, "")}>
                {viewer.download}
              </a>
            )}
          </span>
        </span>
      )}
    </span>
  );
}

/** The viewer a gallery sent without one, as Rust's serde reads it: one that draws nothing. */
const NO_VIEWER: Viewer = {
  element: "",
  script: "",
  attributes: [],
  views: [],
  download: null,
  open_label: null,
  close_label: null,
};

export type FileMediaBlock = Extract<Media, { kind: "viewer" | "gallery" }>;

export function FileMedia({ media }: { media: FileMediaBlock }) {
  return media.kind === "gallery" ? (
    <Gallery items={media.items} viewer={media.viewer ?? NO_VIEWER} />
  ) : (
    <FileViewer
      src={media.src}
      caption={media.label}
      viewer={media.viewer}
      poster={media.poster ?? null}
    />
  );
}

/** Files to pick from: a card each, one open at a time, in `viewer`. */
function Gallery({ items, viewer }: { items: GalleryItem[]; viewer: Viewer }) {
  const [selected, setSelected] = useState<string | null>(null);
  return (
    <div className="gallery-grid">
      {items.map((item) => (
        <GalleryRow
          key={item.name}
          item={item}
          viewer={viewer}
          open={selected === item.name}
          onSelect={(name) => setSelected((now) => (now === name ? null : name))}
        />
      ))}
    </div>
  );
}

interface GalleryRowProps {
  item: GalleryItem;
  viewer: Viewer;
  open: boolean;
  onSelect: (name: string) => void;
}

function GalleryRow({ item, viewer, open, onSelect }: GalleryRowProps) {
  const [shown, watch] = useVisibility();
  const says = open ? (viewer.close_label ?? "Close") : (viewer.open_label ?? "Open");
  return (
    <article
      className={open ? "gallery-card gallery-open" : "gallery-card"}
      data-busy={open}
      ref={watch}
    >
      {shown && (
        <>
          <Button
            className="gallery-pick"
            type="button"
            aria-expanded={open}
            aria-controls={`viewer-${item.name}`}
            onClick={() => onSelect(item.name)}
          >
            {item.poster != null && (
              <img
                src={item.poster}
                width="80"
                height="80"
                alt={item.name}
                loading="lazy"
                data-no-lightbox="true"
              />
            )}
            <span>
              <strong>{item.name}</strong>
              <small>{says}</small>
            </span>
          </Button>
          {open && (
            <div id={`viewer-${item.name}`}>
              <FileViewer src={item.src} caption={item.name} viewer={viewer} />
            </div>
          )}
        </>
      )}
    </article>
  );
}
