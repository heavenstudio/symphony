// Ordered whole-snapshot reads, request-bound decisions, and the control shown before opening a thread.
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { Approval, acceptSnapshot, readThread, turnNonce } from "./task-codex-thread";

const events = [
  { kind: "user", text: "Inspect fixture" },
  { kind: "tool", text: "<script>fixture</script>" },
  { kind: "assistant", text: "Complete" },
  { kind: "status", text: "Finished" },
];
const snapshot = { revision: 3, events, busy: false, pending: null };

describe("task Codex snapshots", () => {
  it("reads the full ordered transcript and a pending request; accepts new metadata", () => {
    const value = {
      ...snapshot,
      busy: true,
      pending: { id: "approval-2", text: "Read fixture?" },
      extra: { cursor: 3 },
    };
    expect(readThread(value)).toEqual(value);
    expect(readThread(snapshot).events).toEqual(events);
  });
  it.each([
    null,
    { ...snapshot, revision: -1 },
    { ...snapshot, revision: 1.5 },
    { ...snapshot, revision: Number.MAX_SAFE_INTEGER + 1 },
    { ...snapshot, busy: "false" },
    { ...snapshot, events: null },
    { ...snapshot, events: [{ kind: "toString", text: "spoof" }] },
    { ...snapshot, events: [{ kind: "tool" }] },
    { ...snapshot, pending: undefined },
    { ...snapshot, pending: { id: "", text: "command" } },
    { ...snapshot, pending: { id: "1", text: null } },
  ])("rejects a malformed read", (value) => {
    expect(() => readThread(value)).toThrow("Could not read the Codex thread");
  });
  it("keeps a newer action's snapshot when an earlier watch completes", () => {
    const old = readThread(snapshot);
    const latest = readThread({ ...snapshot, revision: 4 });
    expect(acceptSnapshot(null, old)).toBe(old);
    expect(acceptSnapshot(old, latest)).toBe(latest);
    expect(acceptSnapshot(latest, old)).toBe(latest);
    expect(acceptSnapshot(latest, { ...latest })).toBe(latest);
  });
  it("generates independent retry identifiers", () => {
    const id = turnNonce();
    expect(id).toMatch(/^[a-f0-9]{32}$/);
    expect(turnNonce()).not.toBe(id);
  });
  it("shows the exact request text as text and locks both decisions during a response", () => {
    const draw = (disabled: boolean) =>
      renderToStaticMarkup(
        <Approval
          pending={{ id: "op", text: "<img src=x> ?" }}
          disabled={disabled}
          respond={() => {}}
        />,
      );
    expect(draw(false)).toContain("&lt;img src=x&gt; ?");
    expect(draw(false)).toContain("Approve once");
    expect(draw(false)).toContain("Decline");
    expect(draw(false)).not.toContain("disabled");
    expect(draw(true).match(/ disabled=""/g)).toHaveLength(2);
  });
});
