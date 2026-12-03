// The shared header and first-paint metadata. The closed controls, the conversation and the typed
// activity and pending views live in the persistent panel's module, which the shell loads on a
// click or a toast: the frame reads `/api/activity` and `/api/pending` and leaves them on the
// window for it (`reviewActivitySnapshot`, `reviewPendingSnapshot`), saying `review:frame`. Every
// side panel opens through `openPanel` here, which closes the others: one is open at a time.

import {
  createContext,
  Fragment,
  type ReactNode,
  useContext,
  useEffect,
  useRef,
  useState,
} from "react";
import { Button } from "./button";
import { crumbs, headerLinks, here, href, project, scoped } from "./project";
import { getJson, said } from "./request";
import type { Route } from "./route";
import { useScrollRow } from "./scrollrow";
import { field, list, publish, remember, snapshot, useWindowEvents } from "./shared";
import { keepsPanelBaseline, MetadataReads } from "./state";
import { load, save } from "./storage";
import { PAGE_NAMES, type ProjectView } from "./wire";

/** The Symphony's wordmark. */
const SYMPHONY = "Symphony";

/** What a page's feed tells the frame: read the metadata again, or what moved. */
export interface FrameRefresh {
  refresh(): void;
  /**
   * The stream opened, first or after a loss: an open chat reads once, and the metadata maybe. A
   * stream a page opened again from the last event it heard missed nothing, and says nothing.
   */
  connected(): void;
  /** An event the feed heard: the regions that move the frame's metadata or the asks. */
  heard(delta: unknown): void;
}

const FrameContext = createContext<FrameRefresh>({
  refresh() {},
  connected() {},
  heard() {},
});

export function useFrame(): FrameRefresh {
  return useContext(FrameContext);
}

/** How many times the frame was asked to read its metadata again: a page's reads that follow it. */
const RefreshedContext = createContext(0);

/** The frame's count of refreshes (`FrameRefresh.refresh`), which a page reads again on. */
export function useRefreshed(): number {
  return useContext(RefreshedContext);
}

/** Tell every module's ask readers what the page's feed heard of the asks. */
function asksMoved(moved: unknown): void {
  const event = new Event("review:asks") as Event & { moved?: unknown };
  event.moved = moved;
  dispatchEvent(event);
}

/**
 * The panels that open at the window's right edge, one at a time (docs/product/FRAME.md): the
 * activity list, the `+` sheet and Appearance's panel, each by the event that says it moved.
 */
const SIDE_PANELS = {
  activity: "review:activity",
  quick: "review:quick",
  appearance: "review:appearance",
} as const;

export type SidePanel = keyof typeof SIDE_PANELS;

/** The `+` sheet's draft as the window holds it, else as this device kept it, else none. */
function keptDraft(): Record<string, unknown> {
  const record = (value: unknown) =>
    typeof value === "object" && value !== null && !Array.isArray(value)
      ? (value as Record<string, unknown>)
      : null;
  const shared = record(snapshot("reviewQuickDraft"));
  if (shared !== null) return shared;
  try {
    return record(JSON.parse(load("review-quick-draft") ?? "null")) ?? {};
  } catch {
    return {};
  }
}

/**
 * Open the side panel `which` and close the other two, the one rule every opener goes through:
 * the header's Activity and Appearance, home's tile and `+`, by a click or the keyboard. It sets
 * the window's values the shell and the panel's module read (`reviewActivityOpen`,
 * `reviewAppearanceOpen`, the draft's `open`) and says each panel's event, the one opened last.
 * The draft keeps its words: only its `open` changes, and a draft that says it is closed is left as
 * it is. A draft this device kept open is closed here on the window too, so the panel's module,
 * which takes the window's draft before the device's when it loads, does not bring the sheet back
 * over the panel just opened. Activity and the sheet ask the panel to take the focus, remembering
 * the opener; Appearance takes it itself.
 */
export function openPanel(which: SidePanel): void {
  remember("reviewPanelFocus", which === "appearance" ? null : which);
  if (which !== "appearance") remember("reviewPanelOpener", document.activeElement ?? null);
  const draft = keptDraft();
  if (which === "quick") {
    remember("reviewQuickDraft", {
      ...draft,
      open: true,
      priority: typeof draft.priority === "string" ? draft.priority : "2",
    });
  } else if (draft.open === true) {
    remember("reviewQuickDraft", { ...draft, open: false });
  }
  remember("reviewActivityOpen", which === "activity");
  remember("reviewAppearanceOpen", which === "appearance");
  for (const panel of Object.keys(SIDE_PANELS) as SidePanel[]) {
    if (panel !== which) publish(SIDE_PANELS[panel]);
  }
  publish(SIDE_PANELS[which]);
}

/** What the header's Activity and Appearance buttons do: close their panel while it is open, and
 * open it otherwise (`openPanel`). */
export function pressPanel(which: "activity" | "appearance"): void {
  const open = which === "activity" ? "reviewActivityOpen" : "reviewAppearanceOpen";
  if (snapshot(open) !== true) {
    openPanel(which);
    return;
  }
  remember(open, false);
  publish(SIDE_PANELS[which]);
}

/** The activity ids this device has seen, as the panel keeps them; none before its first read. */
function seenIds(): unknown {
  try {
    return JSON.parse(load("docs-review-seen") ?? "null") ?? undefined;
  } catch {
    return undefined;
  }
}

function unread(): boolean {
  const seen = list(seenIds());
  return list(field(snapshot("reviewActivitySnapshot"), "items")).some(
    (item) => field(item, "answered") !== true && !seen.includes(field(item, "id")),
  );
}

const FRAME_EVENTS = [
  "review:frame",
  "review:quick",
  "review:activity",
  "review:panel-ready",
  "review:frame-seen",
  "review:appearance",
] as const;

/**
 * Reads the activity and the pending, and leaves them on the window for the panel, saying
 * `review:frame`, unless `signal` ended before they answered, as a newer read or the page's end
 * ends it: then their requests are given up and nothing is written. Whether to read again
 * (`MetadataReads`).
 */
export async function readMetadata(reads: MetadataReads, signal: AbortSignal): Promise<boolean> {
  const started = reads.start();
  const [activity, pending] = await Promise.allSettled([
    getJson("/api/activity", signal),
    getJson("/api/pending", signal),
  ]);
  if (signal.aborted) return false;
  const retry = reads.finished(
    started,
    activity.status === "fulfilled" && pending.status === "fulfilled",
  );
  if (activity.status === "fulfilled" && pending.status === "fulfilled") {
    const previous = snapshot("reviewKnownIds");
    const ids = list(field(activity.value, "items")).map((item) => field(item, "id"));
    const added = Array.isArray(previous) && ids.some((id) => !previous.includes(id));
    if (!Array.isArray(seenIds())) save("docs-review-seen", JSON.stringify(ids));
    const listed = (value: unknown) => (Array.isArray(value) ? value : null);
    if (
      !keepsPanelBaseline(
        listed(snapshot("reviewPreviousIds")),
        listed(previous),
        snapshot("reviewPanelReady") === true,
      )
    ) {
      remember("reviewPreviousIds", previous);
    }
    remember("reviewKnownIds", ids);
    remember("reviewActivitySnapshot", activity.value);
    remember("reviewPendingSnapshot", pending.value);
    remember("reviewFrameError", null);
    publish("review:frame");
    if (added) publish("review:activity-arrived");
  } else {
    const failure = activity.status === "rejected" ? activity : pending;
    remember("reviewFrameError", said((failure as PromiseRejectedResult).reason));
    publish("review:frame");
  }
  return retry;
}

/**
 * The activity and pending reads, and what they leave on the window for the panel; with the count
 * of the refreshes asked.
 */
function useMetadata(): [FrameRefresh, number] {
  const [asked, setAsked] = useState(0);
  const reads = useRef(new MetadataReads());
  const [frame] = useState<FrameRefresh>(() => {
    const refresh = () => setAsked((count) => count + 1);
    return {
      refresh,
      connected() {
        // A stream opened after a loss may have missed an answer: every open chat reads once.
        asksMoved(true);
        if (reads.current.connected()) refresh();
      },
      heard(delta) {
        const changes = field(delta, "changes");
        if (!Array.isArray(changes)) return;
        let moved = false;
        for (const change of changes) {
          const region = field(change, "region");
          if (region === "activity" || region === "pending" || region === "docs") moved = true;
          else if (region === "asks") asksMoved(field(change, "data"));
        }
        if (moved) refresh();
      },
    };
  });
  useEffect(() => {
    void asked;
    // A newer read replaces this one, and the kind's stop, which unmounts the page, ends it too.
    const controller = new AbortController();
    void readMetadata(reads.current, controller.signal).then((retry) => {
      if (retry) frame.refresh();
    });
    return () => controller.abort();
  }, [asked, frame]);
  return [frame, asked];
}

function AppearanceIcon() {
  return (
    <svg
      width="16"
      height="16"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      aria-hidden="true"
    >
      <circle cx="12" cy="12" r="9" />
      <path d="M12 3a9 9 0 0 1 0 18z" fill="currentColor" />
    </svg>
  );
}

function BellIcon() {
  return (
    <svg
      width="14"
      height="14"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d="M6 8a6 6 0 0 1 12 0c0 7 3 9 3 9H3s3-2 3-9" />
      <path d="M10.3 21a1.94 1.94 0 0 0 3.4 0" />
    </svg>
  );
}

/**
 * The fermata, the Symphony's mark, as the server's own pages draw it
 * (`apps/symphony-server/src/mark/mark.svg`, which `frame.test.tsx` holds it to).
 */
function Mark() {
  return (
    <svg className="app-mark" viewBox="4.5 9.5 23 14.4" aria-hidden="true">
      <path d="M5 21A11 11 0 0 1 27 21H24.6A8.6 7.2 0 0 0 7.4 21Z" />
      <circle cx="16" cy="19.6" r="2.9" />
    </svg>
  );
}

/**
 * What the header opens with: the Symphony's mark and wordmark, or in the place of each the icon
 * and the name the project's theme has of its own (`ProjectView`'s `mark` and `wordmark`, which
 * the server decides). It is no link: Home and Projects are beside it, and the keyboard's first
 * stop stays the first of them.
 */
function Brand({ view }: { view: ProjectView }) {
  const mark = view.mark ?? "";
  const name = view.wordmark ?? "";
  return (
    <span className="app-brand">
      {mark === "" ? <Mark /> : <img className="app-mark" src={here(view, `/${mark}`)} alt="" />}
      {name === "" ? (
        <span className="app-wordmark">{SYMPHONY}</span>
      ) : (
        <span className="app-name">{name}</span>
      )}
    </span>
  );
}

/**
 * Who reads the page, as the server named them in its view (`ProjectView.you`), at the header
 * row's end: their shown name, `owner` for the person at the machine before they give themselves
 * one, linking to where the server says they write their profile (`ProjectView.profile`). Nothing
 * for a page served for nobody.
 */
export function You({ view }: { view: ProjectView }) {
  const you = view.you;
  return (
    you != null && (
      <a
        className="app-you"
        href={href(view.profile ?? "")}
        aria-label={`${you.shown}, your profile`}
      >
        {you.shown}
      </a>
    )
  );
}

/** The Symphony's own pages, which stay the global view's on a branch's document. */
const GLOBAL = ["/", "/queue", "/tasks", "/reports", "/settings", "/people", "/runs", "/agents"];

export interface FrameProps {
  route: Route;
  children: ReactNode;
}

/** The page's frame: the header, the page, the floating controls' dock, and the `+` button. */
export function Frame({ route, children }: FrameProps) {
  const [frame, refreshed] = useMetadata();
  useWindowEvents(FRAME_EVENTS);
  const open = field(snapshot("reviewQuickDraft"), "open") === true;
  const panel = snapshot("reviewActivityOpen") === true;
  const appearance = snapshot("reviewAppearanceOpen") === true;
  const hasPending = list(field(snapshot("reviewPendingSnapshot"), "items")).length > 0;
  const view = project();
  const links = headerLinks(view, route.path, route.document);
  const trail = crumbs(view, route.path);
  // On a phone the pages scroll across where they do not all fit: the one shown is kept in view.
  const pages = useScrollRow(links.find((link) => link.active)?.href ?? "");
  return (
    <FrameContext.Provider value={frame}>
      <RefreshedContext.Provider value={refreshed}>
        <div className={open ? "app-frame quick-expanded" : "app-frame"}>
          <header className="app-header" id="top">
            <Brand view={view} />
            {(view.base ?? "") !== "" && (
              <a href="/" data-native="true" className="project-switch">
                {PAGE_NAMES.PROJECTS}
              </a>
            )}
            <nav ref={pages} className="app-pages scroll-row" aria-label="Pages">
              {links.map((link) => (
                <a
                  key={link.href}
                  href={href(
                    GLOBAL.includes(link.href) ? link.href : scoped(route.scope, link.href),
                  )}
                  className={link.active ? "active" : ""}
                  aria-current={link.active ? "page" : undefined}
                >
                  {link.label}
                </a>
              ))}
            </nav>
            {trail.length > 0 && (
              <nav className="crumbs" aria-label="Breadcrumbs">
                {/* The folders above the page are one box, which shortens at its end before the
                  page's own name does where the row is short (frame.css). */}
                {trail.length > 1 && (
                  <>
                    <div className="crumbs-up">
                      {trail.slice(0, -1).map((crumb, at) => (
                        // biome-ignore lint/suspicious/noArrayIndexKey: a crumb is its place in the trail
                        <Fragment key={at}>
                          {at > 0 && " / "}
                          <a
                            href={href(
                              scoped(route.scope, `/${trail.slice(0, at + 1).join("/")}/`),
                            )}
                          >
                            {crumb}
                          </a>
                        </Fragment>
                      ))}
                    </div>
                    {" / "}
                  </>
                )}
                <span>{trail.at(-1)}</span>
              </nav>
            )}
            {/* Appearance is a setting of this project on this device: its panel is the persistent
              module's, which this button loads, as the bell loads activity's. */}
            <Button
              id="appearance"
              type="button"
              aria-label="Appearance"
              title="Appearance"
              aria-expanded={appearance}
              aria-controls="appearance-panel"
              onClick={() => pressPanel("appearance")}
            >
              <AppearanceIcon />
            </Button>
            <Button
              id="bell"
              type="button"
              aria-expanded={panel}
              aria-controls="activity-panel"
              onClick={() => pressPanel("activity")}
            >
              <BellIcon />
              {/* Its name on every screen; a narrow phone draws the bell alone (frame.css). */}
              <span className="bell-label"> Activity</span>
              {/* An image role names the dot: a plain span's label is no name a reader gives. */}
              {unread() && <span className="dot ok" role="img" aria-label="Unread activity" />}
            </Button>
            <You view={view} />
          </header>
          <div className="frame-page">{children}</div>
          {/* The bar the floating controls sit in (frame.css): the page scrolls clear of it. */}
          <div className="frame-dock" aria-hidden="true" />
          {hasPending && snapshot("reviewPanelReady") !== true && (
            <nav className="pending-nav frame-pending" aria-label="Cards waiting on you">
              <Button type="button" data-pending-step="prev" title="Previous pending decision ([)">
                ← prev
              </Button>
              <Button type="button" data-pending-step="next" title="Next pending decision (])">
                next →
              </Button>
              <a href="#top">↑ top</a>
            </nav>
          )}
          {/* Only for one who may add a task (`ProjectView.may_quick`); named for the chat too only
              where they may chat (`may_chat`). */}
          {view.may_quick !== false && (
            <Button
              id="quick-open"
              type="button"
              aria-label={view.may_chat === false ? "Add a task" : "Chat or add a task"}
              aria-controls="quick-sheet"
              aria-expanded={open}
              onClick={() => openPanel("quick")}
            >
              +
            </Button>
          )}
        </div>
      </RefreshedContext.Provider>
    </FrameContext.Provider>
  );
}
