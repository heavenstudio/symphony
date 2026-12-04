// A Markdown link marked symphony-interactive opens a local HTML document in the reader. The
// host owns expansion and its toolbar, leaving the framed page in the same opaque sandbox and
// the same browsing context through both sizes.

import { useEffect, useId, useLayoutEffect, useRef, useState } from "react";
import { Button } from "./button";
import { interactiveAddress } from "./interactive-address";
import { expandInteractive, notifyFrame } from "./interactive-fullscreen";
import STYLE from "./interactive-view.css?inline";
import { putMediaStyle } from "./media-style";
import { fileAddress } from "./project";

/** An interactive Markdown block loads the scoped HTML file itself, under the same sandbox as
 * its full-page reader. The iframe is keyboard-focusable and accepts taps without an overlay. */
export function InteractiveView({ src, caption }: { src: string; caption: string }) {
  useLayoutEffect(() => putMediaStyle("interactive-view-style", STYLE), []);
  const [expanded, setExpanded] = useState(false);
  const frame = useRef<HTMLIFrameElement>(null);
  const close = useRef<(() => void) | null>(null);
  const id = useId();
  useEffect(() => () => close.current?.(), []);

  const address = interactiveAddress(src);
  if (!address || !caption.trim())
    return <span>Interactive view unavailable: {caption || src}</span>;
  const landmark = {
    "aria-label": caption,
    ...(expanded ? { role: "dialog", "aria-modal": true } : { role: "group" }),
  };
  return (
    <span className="interactive-view-slot">
      <span className="interactive-view" {...landmark}>
        <span className="interactive-view-tools">
          <Button
            type="button"
            aria-controls={id}
            aria-expanded={expanded}
            onClick={(event) => {
              const button = event.currentTarget;
              const panel = button.closest<HTMLElement>(".interactive-view");
              if (close.current) close.current();
              else if (panel && frame.current) {
                close.current = expandInteractive(panel, button, frame.current, (open) => {
                  setExpanded(open);
                  if (!open) close.current = null;
                });
              }
            }}
          >
            {expanded ? "Exit full screen" : "Expand to full screen"}
          </Button>
          <a href={address}>Open {caption} full size</a>
        </span>
        <iframe
          className="html-frame"
          title={caption}
          id={id}
          src={fileAddress(address)}
          sandbox="allow-scripts"
          loading="lazy"
          ref={frame}
          referrerPolicy="no-referrer"
          onLoad={(event) => notifyFrame(event.currentTarget, expanded)}
        />
      </span>
    </span>
  );
}
