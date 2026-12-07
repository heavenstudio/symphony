// A separately opened Codex session for this task. The Rust server owns the binding, events,
// approvals and turn receipts. Drafts and retry nonces live only while this component is open.
import { useCallback, useEffect, useRef, useState } from "react";
import { Button } from "./button";
import { whenShown } from "./feed";
import { Failure, post, said } from "./request";
import { field } from "./shared";
import STYLE from "./task-codex-thread.css?inline";
import { Textarea } from "./textarea";

const endpoint = "/api/task-codex-thread";
const names = { user: "You", assistant: "Codex", tool: "Tool", status: "Status" } as const;
type Event = { kind: keyof typeof names; text: string };
type Pending = { id: string; text: string };
export type Snapshot = {
  revision: number;
  busy: boolean;
  events: Event[];
  pending: Pending | null;
};

export function readThread(value: unknown): Snapshot {
  const revision = field(value, "revision");
  const busy = field(value, "busy");
  const events = field(value, "events");
  const pending = field(value, "pending");
  if (
    typeof revision !== "number" ||
    !Number.isSafeInteger(revision) ||
    revision < 0 ||
    typeof busy !== "boolean" ||
    !Array.isArray(events) ||
    !events.every((event: unknown) => {
      const kind = field(event, "kind");
      return (
        typeof kind === "string" &&
        Object.hasOwn(names, kind) &&
        typeof field(event, "text") === "string"
      );
    }) ||
    (pending !== null &&
      (typeof field(pending, "id") !== "string" ||
        field(pending, "id") === "" ||
        typeof field(pending, "text") !== "string"))
  )
    throw new Error("Could not read the Codex thread.");
  return value as Snapshot;
}

/** The server replays a nonce at most once. Keep the same one after an uncertain response. */
export function turnNonce(): string {
  return Array.from(crypto.getRandomValues(new Uint8Array(16)), (n) =>
    n.toString(16).padStart(2, "0"),
  ).join("");
}

export function acceptSnapshot(old: Snapshot | null, next: Snapshot): Snapshot {
  return old === null || next.revision > old.revision ? next : old;
}

/** Adapted from T3 Code's ComposerPendingApprovalActions: the two primary decisions target
 * the displayed request ID and are locked together while a reply is being sent. See the
 * pinned T3 Tools Inc. source and MIT license in the client distribution's third-party notices. */
export function Approval({
  pending,
  disabled,
  respond,
}: {
  pending: Pending;
  disabled: boolean;
  respond: (id: string, allow: boolean) => void;
}) {
  return (
    <fieldset className="codex-approval">
      <legend>Approval requested</legend>
      <p>{pending.text}</p>
      <div className="codex-buttons">
        <Button type="button" disabled={disabled} onClick={() => respond(pending.id, false)}>
          Decline
        </Button>
        <Button
          type="button"
          variant="primary"
          disabled={disabled}
          onClick={() => respond(pending.id, true)}
        >
          Approve once
        </Button>
      </div>
    </fieldset>
  );
}

export function CodexThread({ slug }: { slug: string }) {
  const [snapshot, setSnapshot] = useState<Snapshot | null>(null);
  const latest = useRef<Snapshot | null>(null);
  const [readError, setReadError] = useState("");
  const [connect, setConnect] = useState(true);
  const [draft, setDraft] = useState("");
  const nonce = useRef<{ text: string; id: string } | null>(null);
  const [acting, setActing] = useState(false);
  const writing = useRef(false);
  const [writeError, setWriteError] = useState("");
  const [ready, setReady] = useState(false);
  const formRef = useRef<HTMLFormElement>(null);
  const heading = useRef<HTMLHeadingElement>(null);
  const alive = useRef(false);

  const accept = useCallback((value: unknown) => {
    const next = acceptSnapshot(latest.current, readThread(value));
    latest.current = next;
    setSnapshot(next);
  }, []);
  useEffect(() => {
    if (!document.getElementById("codex-thread-style")) {
      const style = document.createElement("style");
      style.id = "codex-thread-style";
      style.textContent = STYLE;
      document.head.insertBefore(style, document.head.querySelector("[data-symphony-theme]"));
    }
    alive.current = true;
    heading.current?.focus();
    return () => {
      alive.current = false;
    };
  }, []);
  useEffect(() => {
    if (!connect) return;
    const controller = new AbortController();
    const { signal } = controller;
    setReady(false);
    setReadError("");
    async function listen() {
      try {
        // Opening can create a thread. Closing the panel only cancels its subsequent reads.
        const opened = await post(endpoint, { slug, action: "open" });
        if (signal.aborted) return;
        accept(opened);
        setReady(true);
        while (!signal.aborted) {
          await whenShown(signal);
          if (signal.aborted) return;
          const value = await post(
            endpoint,
            { slug, action: "watch", revision: latest.current?.revision },
            signal,
          );
          if (signal.aborted) return;
          accept(value);
        }
      } catch (error) {
        if (!signal.aborted) {
          if (error instanceof Failure && error.kind !== "uncertain") {
            latest.current = null;
            setSnapshot(null);
            setDraft("");
            setWriteError("");
            nonce.current = null;
          }
          setConnect(false);
          setReadError(said(error));
          setReady(false);
        }
      }
    }
    void listen();
    return () => controller.abort();
  }, [slug, connect, accept]);

  async function act(
    body:
      | { action: "send"; text: string; nonce: string }
      | { action: "approve"; request: string; allow: boolean },
  ) {
    if (writing.current || !ready) return;
    writing.current = true;
    setActing(true);
    setWriteError("");
    try {
      const value = await post(endpoint, { slug, ...body });
      if (!alive.current || latest.current === null) return;
      accept(value);
      if (body.action === "send") {
        setDraft((current) => (current === body.text ? "" : current));
        nonce.current = null;
      }
      if (
        document.activeElement === document.body ||
        document.activeElement?.closest(".codex-buttons, .codex-send")
      )
        formRef.current?.querySelector("textarea")?.focus();
    } catch (error) {
      if (alive.current && latest.current !== null) setWriteError(said(error));
    } finally {
      if (alive.current) {
        writing.current = false;
        setActing(false);
      }
    }
  }
  const canSend =
    ready &&
    !acting &&
    snapshot !== null &&
    !snapshot.busy &&
    !snapshot.pending &&
    draft.trim() !== "";
  function submit() {
    if (!canSend) return;
    if (nonce.current?.text !== draft) nonce.current = { text: draft, id: turnNonce() };
    void act({ action: "send", text: draft, nonce: nonce.current.id });
  }

  return (
    <section className="codex-thread" aria-labelledby="codex-thread-heading">
      <h2 tabIndex={-1} id="codex-thread-heading" ref={heading}>
        Codex thread
      </h2>
      {snapshot && (
        <ol role="log" aria-label="Codex conversation" aria-live="polite" aria-relevant="additions">
          {snapshot.events.map((event, i) => (
            // biome-ignore lint/suspicious/noArrayIndexKey: ordered server snapshots preserve the position of each recorded event
            <li key={i} data-kind={event.kind}>
              <strong>{names[event.kind]}</strong>
              <div>{event.text}</div>
            </li>
          ))}
        </ol>
      )}
      {snapshot?.pending && (
        <Approval
          pending={snapshot.pending}
          disabled={!ready || acting}
          respond={(request, allow) => void act({ action: "approve", request, allow })}
        />
      )}
      {readError ? (
        <p role="alert">
          {readError}{" "}
          <Button
            type="button"
            onClick={() => {
              heading.current?.focus();
              setConnect(true);
            }}
          >
            Reconnect
          </Button>
        </p>
      ) : !ready ? (
        <p role="status">Opening Codex thread…</p>
      ) : (
        snapshot?.busy && !snapshot.pending && <p role="status">Codex is working…</p>
      )}
      {writeError && <p role="alert">{writeError}</p>}
      {snapshot && (
        <form
          ref={formRef}
          onSubmit={(event) => {
            event.preventDefault();
            submit();
          }}
        >
          <label htmlFor="codex-message">Message Codex</label>
          <Textarea
            id="codex-message"
            value={draft}
            rows={3}
            onChange={(event) => setDraft(event.currentTarget.value)}
            onKeyDown={(event) => {
              if (
                event.key === "Enter" &&
                (event.metaKey || event.ctrlKey) &&
                !event.nativeEvent.isComposing
              ) {
                event.preventDefault();
                submit();
              }
            }}
          />
          <Button className="codex-send" type="submit" disabled={!canSend} variant="primary">
            Send to Codex
          </Button>
        </form>
      )}
    </section>
  );
}
