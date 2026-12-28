// The Symphony's Pi extension (crates/symphony/shipped/pi/symphony.ts) against a stand-in of Pi's
// extension API: no Pi runs. Node strips this file's types and the extension's, which imports
// Pi's by type alone.
// Run by `pi_extension.rs` beside this file on the client's pinned Node (tools/node.sh):
// `node --test crates/symphony/tests/hooks/pi_extension.test.ts`.
//
// The extension is copied into a project of the test's own (`.pi/extensions/symphony.ts`) whose
// `.target/bin/symphony` is a stand-in that writes each beat's event on a line of `beats.log`. Its
// socket is the one it makes in production, `/tmp/symphony-pi-UID/PID.sock`, under this process's
// pid, removed at the shutdown the test ends with.

import assert from "node:assert/strict";
import { chmodSync, copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { createConnection } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, mock, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";

const SHIPPED = fileURLToPath(new URL("../../shipped/pi/symphony.ts", import.meta.url));
const SOCKET = "CLAUDE_CODE_MESSAGING_SOCKET";
const BACKSTOP_MS = 30_000;

// Its real path: the extension finds its project from its own, which Node reads past links.
const root = realpathSync(mkdtempSync(join(tmpdir(), "symphony-pi-extension-")));
const log = join(root, "beats.log");
const handlers = {};
const sent = [];
const notes = [];

/** Pi's API as the extension uses it. */
const pi = {
	on: (name, handler) => {
		handlers[name] = handler;
	},
	sendUserMessage: (text, options) => sent.push({ text, options }),
};

/** A session's context; one Pi keeps in memory (`kept`) has no file. */
function context(kept = false) {
	const file = kept ? undefined : "/sessions/2026_pi-1.jsonl";
	return {
		cwd: root,
		sessionManager: { getSessionId: () => "pi-1", getSessionFile: () => file },
		ui: { notify: (message, level) => notes.push({ message, level }) },
	};
}

/** The events the stand-in `symphony` was given, each parsed. */
function beats() {
	if (!existsSync(log)) return [];
	return readFileSync(log, "utf8")
		.split("\n")
		.filter(Boolean)
		.map((line) => JSON.parse(line));
}

/** Wait until `holds()`, which only a stall keeps from holding before the backstop. */
async function until(holds, what) {
	const start = performance.now();
	while (!holds()) {
		if (performance.now() - start > BACKSTOP_MS) assert.fail(`never: ${what}`);
		await new Promise((done) => setTimeout(done, 10));
	}
}

before(async () => {
	mkdirSync(join(root, ".pi", "extensions"), { recursive: true });
	mkdirSync(join(root, ".target", "bin"), { recursive: true });
	const copy = join(root, ".pi", "extensions", "symphony.ts");
	copyFileSync(SHIPPED, copy);
	const symphony = join(root, ".target", "bin", "symphony");
	// The event and its newline in one write: a beat is read only as a whole line, and two beats
	// writing at once never share one.
	writeFileSync(
		symphony,
		`#!/bin/sh\n[ "$1 $2 $SYMPHONY_HOOK_ROOT" = "hook tasks-beat ${root}" ] || exit 3\nevent=$(cat)\nprintf '%s\\n' "$event" >> '${log}'\n`,
	);
	chmodSync(symphony, 0o755);
	process.env[SOCKET] = "/inherited/from/a/claude/session.sock";
	const extension = (await import(pathToFileURL(copy).href)).default;
	extension(pi);
	handlers.session_start({}, context());
});

after(() => {
	handlers.session_shutdown?.({}, context());
	rmSync(root, { recursive: true, force: true });
});

test("a tool call beats before it runs and after, as the Claude Code event the hook reads", async () => {
	const ctx = context();
	const call = { toolName: "bash", toolCallId: "c1", input: { command: "just tasks show s --as h", timeout: 30 } };
	await handlers.tool_call(call, ctx);
	await handlers.tool_result(call, ctx);
	await handlers.tool_call({ toolName: "read", toolCallId: "c2", input: { path: "a", timeout: 4 } }, ctx);
	await handlers.tool_call({ toolName: "bash", toolCallId: "c3", input: { command: "ls" } }, ctx);
	const each = {
		session_id: "pi-1",
		transcript_path: "/sessions/2026_pi-1.jsonl",
		cwd: root,
	};
	assert.deepEqual(beats(), [
		{ ...each, hook_event_name: "PreToolUse", tool_name: "Bash", tool_use_id: "c1", tool_input: { command: "just tasks show s --as h", timeout: 30_000 } },
		{ ...each, hook_event_name: "PostToolUse", tool_name: "Bash", tool_use_id: "c1", tool_input: { command: "just tasks show s --as h", timeout: 30_000 } },
		// Another tool keeps its name and its input as it is; a bash call with no timeout gets none.
		{ ...each, hook_event_name: "PreToolUse", tool_name: "read", tool_use_id: "c2", tool_input: { path: "a", timeout: 4 } },
		{ ...each, hook_event_name: "PreToolUse", tool_name: "Bash", tool_use_id: "c3", tool_input: { command: "ls" } },
	]);
	// A session Pi keeps in memory has no file, and its beats name no transcript.
	rmSync(log, { force: true });
	await handlers.tool_call({ toolName: "bash", toolCallId: "c4", input: { command: "ls" } }, context(true));
	assert.equal("transcript_path" in beats()[0], false);
	rmSync(log, { force: true });
});

test("a running call beats each minute, a beat naming no call, until the last call ends", async () => {
	mock.timers.enable({ apis: ["setInterval"] });
	try {
		const ctx = context();
		handlers.tool_execution_start({ toolCallId: "r1" }, ctx);
		handlers.tool_execution_start({ toolCallId: "r2" }, ctx);
		// A nested call runs inside its caller, whose beat covers it.
		handlers.tool_execution_start({ toolCallId: "n1", parentToolCallId: "r1" }, ctx);
		mock.timers.tick(59_999);
		mock.timers.tick(1);
		await until(() => beats().length === 1, "the beat a minute into the calls");
		assert.deepEqual(beats(), [
			{ session_id: "pi-1", transcript_path: "/sessions/2026_pi-1.jsonl", cwd: root, hook_event_name: "PreToolUse" },
		]);
		handlers.tool_execution_end({ toolCallId: "r1" });
		handlers.tool_execution_end({ toolCallId: "stray" });
		mock.timers.tick(60_000);
		await until(() => beats().length === 2, "the beat while one call still runs");
		handlers.tool_execution_end({ toolCallId: "r2" });
		mock.timers.tick(120_000);
		// Nothing more is spawned: a beat already running would show within the backstop's start.
		await new Promise((done) => setTimeout(done, 200));
		assert.equal(beats().length, 2);
	} finally {
		mock.timers.reset();
		rmSync(log, { force: true });
	}
});

test("a line the board writes to the socket becomes a steered user turn", async () => {
	const path = process.env[SOCKET];
	assert.equal(path, `/tmp/symphony-pi-${process.getuid()}/${process.pid}.sock`, "the inherited path is replaced");
	assert.ok(existsSync(path));
	const socket = createConnection(path);
	await new Promise((done) => socket.on("connect", done));
	const envelope = (content) => JSON.stringify({ type: "user", message: { role: "user", content } });
	socket.write(`${envelope("MSG #4 from coral — are you there?")}\nnot json\n`);
	socket.write(`${JSON.stringify({ type: "assistant", message: { content: "no" } })}\n${envelope("")}\n`);
	const parts = envelope([{ type: "text", text: "first" }, { type: "image" }, { type: "text", text: "second" }]);
	// A line written in two pieces is one message.
	socket.write(parts.slice(0, 20));
	socket.write(`${parts.slice(20)}\n`);
	await until(() => sent.length === 2, "both messages delivered");
	socket.end();
	assert.deepEqual(sent, [
		{ text: "MSG #4 from coral — are you there?", options: { deliverAs: "steer" } },
		{ text: "first\nsecond", options: { deliverAs: "steer" } },
	]);
	assert.deepEqual(notes, []);
});

test("shutdown removes the socket and its variable", () => {
	const path = process.env[SOCKET];
	handlers.session_shutdown({}, context());
	assert.equal(existsSync(path), false);
	assert.equal(process.env[SOCKET], undefined);
});
