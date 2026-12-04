// The active frame and its owner switch display mode without replacing the browsing context.
// The reader prepares this code when it draws an interactive view, before a user's button press.
export function notifyFrame(frame: HTMLIFrameElement, expanded: boolean): void {
  // The recipient has an opaque origin, so the target must be "*". Address only this frame and
  // send only its own display state.
  frame.contentWindow?.postMessage({ type: "symphony:fullscreen", expanded }, "*");
}

/** Expand the existing frame from a user press. A browser that refuses native fullscreen still
 * gets the host's full viewport; a popover raises it above any ancestor's paint containment. */
export function expandInteractive(
  panel: HTMLElement,
  button: HTMLButtonElement,
  frame: HTMLIFrameElement,
  changed: (open: boolean) => void,
): () => void {
  const doc = panel.ownerDocument;
  const events = new AbortController();
  const { signal } = events;
  let native = false;
  function leave() {
    if (signal.aborted) return;
    events.abort();
    delete panel.dataset.expanded;
    panel.removeAttribute("popover");
    if (doc.fullscreenElement === panel) void doc.exitFullscreen().catch(() => {});
    changed(false);
    notifyFrame(frame, false);
    if (button.isConnected) button.focus({ preventScroll: true });
  }
  function fallback() {
    if (signal.aborted || typeof panel.showPopover !== "function") return;
    panel.setAttribute("popover", "auto");
    try {
      panel.showPopover();
    } catch {
      // Even where the top layer is unavailable the expanded panel is fixed to the viewport.
      panel.removeAttribute("popover");
    }
  }
  panel.dataset.expanded = "true";
  changed(true);
  notifyFrame(frame, true);
  button.focus({ preventScroll: true });
  doc.addEventListener(
    "fullscreenchange",
    () => {
      if (doc.fullscreenElement === panel) native = true;
      else if (native) leave();
    },
    { signal },
  );
  panel.addEventListener(
    "toggle",
    (event) => {
      if ((event as ToggleEvent).newState === "closed") leave();
    },
    { signal },
  );
  doc.addEventListener(
    "keydown",
    (event) => {
      if (event.key !== "Escape") return;
      event.preventDefault();
      leave();
    },
    { capture: true, signal },
  );
  doc.addEventListener(
    "focusin",
    (event) => {
      if (event.target instanceof Node && !panel.contains(event.target)) button.focus();
    },
    { signal },
  );
  doc.defaultView?.addEventListener(
    "message",
    (event) => {
      if (
        event.origin === "null" &&
        frame.contentWindow !== null &&
        event.source === frame.contentWindow &&
        event.data?.type === "symphony:exit-fullscreen"
      )
        leave();
    },
    { signal },
  );
  if (doc.fullscreenEnabled && typeof panel.requestFullscreen === "function") {
    try {
      void panel.requestFullscreen().then(() => {
        // Another click can close the view before the asynchronous native request finishes.
        if (signal.aborted && doc.fullscreenElement === panel && !panel.dataset.expanded)
          void doc.exitFullscreen().catch(() => {});
      }, fallback);
    } catch {
      fallback();
    }
  } else fallback();
  return leave;
}
