// The tasks held for people (docs/product/analysis/users-and-identity.md, "Who acts on a task"): a
// task filed from the `+` sheet by someone who may speak and may not direct agents is no task
// until someone who may passes it on, so no agent reads it, and the board's `concept` column draws
// it first, for people alone. Each card says it is held, its title, who filed it and its priority,
// opens to its brief, and for one who may pass it on (`passes`) draws Pass on, which files it as
// its author's task: the card goes as the pass is answered, the board's feed brings that task, and
// the next read leaves the card out.
//
// A held task's notice links its card, `/tasks#held-task-N` (`heldAnchor`): the board opens the
// concept column for it (board.tsx), and once the held tasks are drawn the card the address names
// is landed, as the shell lands any element the address names (`scrollAnchor`).
//
// The column reads them once it comes near the screen, and again each time the board is refreshed
// (`refreshed`), which a hold or a pass makes (its feed's `held-tasks`, boardlive.tsx). Until the
// first read lands the strip holds as many ghost cards as this device last drew, so the column's
// tasks do not move when it does. A failed read draws none; the next refresh reads them again.

import { type ReactNode, useEffect, useRef, useState } from "react";
import { readerRows } from "./boardplace";
import { Button } from "./button";
import { useMount } from "./mount";
import { scoped } from "./project";
import { getJson, post, said } from "./request";
import { anchor, anchorIds, scrollAnchor } from "./route";
import { field, holdPlace, STALE, useStore } from "./shared";
import { load, save } from "./storage";
import type { HeldTasks as Held, HeldQuickTask as HeldTask } from "./wire";
import { HELD_TASK_PASS_ROUTE, HELD_TASKS_PATH } from "./wire";
import { CHECKING } from "./words";

/** Where this device keeps how many held tasks it last drew: the ghosts' count. */
export const HELD_KEY = "board-held-tasks";

/** The id of the held task `id`'s card, which its notice's link names. */
export const heldAnchor = (id: number): string => `held-task-${id}`;

/** Whether the fragment `target` names a held task's card. */
export const namesHeld = (target: string): boolean => /^held-task-\d+$/.test(target);

/** Whether the fragment `target` names the card of one of `held`. */
export function landsOn(held: HeldTask[], target: string): boolean {
  const named = anchorIds(target);
  return held.some((task) => named.includes(heldAnchor(task.id)));
}

const isText = (value: unknown): value is string => typeof value === "string";
const isCount = (value: unknown): value is number =>
  typeof value === "number" && Number.isSafeInteger(value);

/** One held task as the server sent it, or none where a field the card draws is not one. */
export function readHeldTask(value: unknown): HeldTask | null {
  const [id, author, title, priority, at] = ["id", "author", "title", "priority", "at"].map((key) =>
    field(value, key),
  );
  const body = field(value, "body") ?? "";
  if (!isCount(id) || !isText(author) || !isText(title) || !isCount(priority)) return null;
  if (typeof at !== "number" || !isText(body)) return null;
  return { id, author, title, body, priority, at };
}

/** The held tasks as the server sent them, or none where it sent no such read. */
export function readHeldTasks(value: unknown): Held | null {
  const held = field(value, "held");
  const passes = field(value, "passes");
  if (!Array.isArray(held) || typeof passes !== "boolean") return null;
  const read = held.map(readHeldTask);
  if (read.some((task) => task === null)) return null;
  return { held: read as HeldTask[], passes };
}

/** How many held tasks this device last drew: none where it kept no count. */
export function keptCount(kept: string | null): number {
  const count = Number(kept);
  return Number.isSafeInteger(count) && count > 0 ? Math.min(count, 30) : 0;
}

/**
 * The held tasks of the board of the checkout `scope`: read once `shown`, and again each time
 * `refreshed` changes while shown. None until read.
 */
export function useHeldTasks(scope: string, shown: boolean, refreshed: number): Held | null {
  const [read, setRead] = useState<Held | null>(null);
  useEffect(() => {
    void refreshed;
    if (!shown) return;
    const reading = new AbortController();
    getJson(scoped(scope, HELD_TASKS_PATH), reading.signal).then(
      (value) => {
        if (reading.signal.aborted) return;
        const held = readHeldTasks(value);
        if (held === null) return;
        save(HELD_KEY, String(held.held.length));
        holdPlace(readerRows());
        setRead(held);
      },
      () => {},
    );
    return () => reading.abort();
  }, [scope, shown, refreshed]);
  return read;
}

/** The `concept` column's held tasks, first in it, or as many `ghost` cards as this device last
 * drew until they are read. */
export function HeldTasks({
  scope,
  shown,
  refreshed,
  ghost,
}: {
  scope: string;
  shown: boolean;
  refreshed: number;
  ghost: (at: number) => ReactNode;
}) {
  const [kept] = useState(() => keptCount(load(HELD_KEY)));
  const read = useHeldTasks(scope, shown, refreshed);
  // The tasks passed on from here: their cards go at once, and no read that left before the pass
  // brings them back.
  const [passed, setPassed] = useState<number[]>([]);
  const arrived = read !== null;
  // A link to a held task's card names an element that mounts only once they are read: landed
  // then, once, as they arrive; a later read leaves the page where the reader put it.
  // biome-ignore lint/correctness/useExhaustiveDependencies: the held tasks as they arrived
  useEffect(() => {
    if (read !== null && landsOn(read.held, anchor())) scrollAnchor();
  }, [arrived]);
  if (read === null) {
    if (kept === 0) return null;
    return (
      <div className="held-tasks" data-pending="true">
        {Array.from({ length: kept }, (_, at) => ghost(at))}
      </div>
    );
  }
  const held = read.held.filter((task) => !passed.includes(task.id));
  if (held.length === 0) return null;
  return (
    <div className="held-tasks">
      {held.map((task) => (
        <HeldCard
          key={task.id}
          scope={scope}
          task={task}
          passes={read.passes}
          onPassed={() => {
            holdPlace(readerRows());
            setPassed((before) => [...before, task.id]);
          }}
        />
      ))}
    </div>
  );
}

/**
 * Pass the held task `id` on, at the board of the checkout `scope`: what its card says then,
 * nothing once passed, else the refusal in the server's words.
 */
export async function passTask(scope: string, id: number): Promise<string> {
  try {
    await post(scoped(scope, HELD_TASK_PASS_ROUTE), { id });
    return "";
  } catch (error) {
    return said(error);
  }
}

/** One held task: "held", its title, who filed it and its priority, its brief once opened, and
 * Pass on where the reader may, which says `onPassed` once the pass is made. */
export function HeldCard({
  scope,
  task,
  passes,
  onPassed,
}: {
  scope: string;
  task: HeldTask;
  passes: boolean;
  onPassed: () => void;
}) {
  const mount = useMount();
  const working = useRef(false);
  const [open, setOpen] = useState(false);
  const [busy, setBusy] = useState(false);
  const [told, setTold] = useState("");
  const stale = useStore(STALE);
  const press = async () => {
    if (working.current || STALE.get()) return;
    working.current = true;
    setBusy(true);
    setTold("");
    const refused = await passTask(scope, task.id);
    if (mount.aborted) return;
    if (refused === "") return onPassed();
    setTold(refused);
    working.current = false;
    setBusy(false);
  };
  return (
    <div
      className={`taskcard waiting-card held-task p${task.priority}`}
      id={heldAnchor(task.id)}
      data-open={open || told !== "" ? "true" : undefined}
    >
      <p className="taskcard-title">
        <span className="held-mark">held</span>
        {task.title}
      </p>
      <div className="waiting-slug">
        <b>{task.author}</b>
        <span className="prio">{`p${task.priority}`}</span>
        {task.body !== "" && (
          <button
            type="button"
            className="card-more"
            aria-expanded={open}
            aria-label={`Show all of ${task.title}`}
            onClick={() => setOpen(!open)}
          >
            ▾
          </button>
        )}
      </div>
      {open && <div className="held-text literal">{task.body}</div>}
      {passes && (
        <div className="task-wait">
          <Button size="xs" disabled={busy || stale} onClick={() => void press()}>
            {stale ? CHECKING : "Pass on"}
          </Button>
        </div>
      )}
      {told !== "" && <p role="status">{told}</p>}
    </div>
  );
}
