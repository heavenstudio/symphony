// Only a cut brief needs the continuation reader. A complete brief draws directly on its task.
import { useMemo, useState } from "react";
import { BlocksView } from "./blocks";
import { isCount, readBlocks } from "./blocks-read";
import { Button } from "./button";
import { useMount } from "./mount";
import { scoped } from "./project";
import { getJson, said } from "./request";
import { currentRoute } from "./route";
import { field } from "./shared";
import type { Block, TaskBrief } from "./wire";

/** A chunk of a long brief, or none: its blocks, where the next starts, what is left and the
 * revision it was cut from (none sent is the empty one). */
export function readBrief(value: unknown): TaskBrief | null {
  const blocks = readBlocks(field(value, "blocks"));
  const revision = field(value, "revision") ?? "";
  return blocks !== null &&
    isCount(field(value, "next")) &&
    isCount(field(value, "omitted")) &&
    typeof revision === "string"
    ? {
        blocks,
        next: field(value, "next") as number,
        omitted: field(value, "omitted") as number,
        revision,
      }
    : null;
}

/** What the owner has read of a long brief past the part its page sent, for one revision of the
 * brief: the chunks, the byte to read from next, the bytes still left and the last failure. */
export interface BriefRead {
  revision: string;
  blocks: Block[];
  next: number;
  omitted: number;
  failed: string;
}

export const NOTHING_READ: BriefRead = {
  revision: "",
  blocks: [],
  next: 0,
  omitted: 0,
  failed: "",
};

/** What was read of the brief at `revision`; none when what is held was read of another revision,
 * which the brief's page no longer shows. */
export function briefOf(read: BriefRead, revision: string): BriefRead | null {
  return read.revision === revision ? read : null;
}

/**
 * `answer` (a chunk, or why it failed), asked of the brief at `revision` (whose page stopped at
 * `next` with `omitted` left), added after what was read of it. A chunk cut from another revision is
 * not added: the brief changed after its page was sent, and the page reloads with the new one.
 */
export function briefAdd(
  read: BriefRead,
  revision: string,
  next: number,
  omitted: number,
  answer: TaskBrief | string,
): BriefRead {
  const held = briefOf(read, revision) ?? { ...NOTHING_READ, revision, next, omitted };
  if (typeof answer === "string") return { ...held, failed: answer };
  if (answer.revision !== revision) {
    return {
      ...held,
      failed: "The brief changed since this page was sent: reload to read the new one.",
    };
  }
  return {
    revision,
    blocks: [...held.blocks, ...answer.blocks],
    next: answer.next,
    omitted: answer.omitted,
    failed: "",
  };
}

export interface BriefProps {
  slug: string;
  revision: string;
  blocks: Block[];
  omitted: number;
  next: number;
}

/**
 * The brief, which the page sends cut when it is very long; a button reads the rest, a chunk at a
 * time, after the part already shown. What was read belongs to one revision of the brief: an edit
 * starts again from the part the new page sent.
 */
export function LongBrief({ slug, revision, blocks, omitted, next }: BriefProps) {
  const mount = useMount();
  const [read, setRead] = useState(NOTHING_READ);
  const [busy, setBusy] = useState(false);
  const held = briefOf(read, revision);
  const more = held?.blocks ?? null;
  const from = held?.next ?? next;
  const remaining = held?.omitted ?? omitted;
  const failedSaid = held?.failed ?? "";
  const drawn = useMemo(() => (more === null ? blocks : [...blocks, ...more]), [blocks, more]);
  const loadMore = async () => {
    if (busy) return;
    setBusy(true);
    let answer: TaskBrief | string;
    try {
      const path = `/api/task-brief?slug=${encodeURIComponent(slug)}&from=${from}`;
      answer =
        readBrief(await getJson(scoped(currentRoute().scope, path), mount)) ??
        "The brief's part is not readable";
    } catch (error) {
      answer = said(error);
    }
    if (mount.aborted) return;
    setRead((before) => briefAdd(before, revision, next, omitted, answer));
    setBusy(false);
  };
  return (
    <div className="task-body card">
      <BlocksView blocks={drawn} />
      {remaining > 0 && (
        <>
          <p className="brief-cut">
            {`${remaining} bytes of the brief are not shown yet. `}
            <Button id="brief-more" disabled={busy} onClick={() => void loadMore()}>
              Show more of the brief
            </Button>
          </p>
          {failedSaid !== "" && <p role="alert">{failedSaid}</p>}
        </>
      )}
    </div>
  );
}
