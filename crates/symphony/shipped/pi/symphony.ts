/**
 * The Symphony's Pi extension: a Pi session's tool calls are its heartbeat on the task board, and
 * the board's messages reach it as turns.
 *
 * `symphony init` installs it as `.pi/extensions/symphony.ts` where the project file turns Pi on
 * (`[agents.launch.on] pi = true`), keeps it current by the stamp on its first line, and removes
 * it when Pi is off; a copy with no stamp is the project's own, which init never writes over.
 * Pi loads a project's extensions only in a folder it trusts.
 *
 * - The heartbeat: each tool call goes to `symphony hook tasks-beat` before it runs and after, as
 *   the Claude Code event the hook reads (`PreToolUse`, `PostToolUse`), keyed by Pi's session id.
 *   Pi's `bash` is `Bash` there and its timeout, in seconds, milliseconds. The first board command
 *   naming `--as HANDLE` binds the session to that handle, and each call after it beats for it.
 *   While a call runs the session beats again each minute, a beat that names no call and so leaves
 *   a bash call's busy mark alone: Pi's bash has no timeout of its own, and a command of any length
 *   reads live while Pi runs it. Each beat names Pi's session file as its transcript, whose model
 *   calls the board counts on the session's task, priced from its own table.
 * - The board's messages: a socket of Pi's process takes the envelope the board writes to Claude
 *   Code's (`{"type":"user","message":{"role":"user","content":TEXT}}`, a line each), and each
 *   message becomes a user turn: at once while Pi is idle, after the running tool calls while it
 *   works. Its path is `CLAUDE_CODE_MESSAGING_SOCKET` in Pi's environment, which Pi's bash tool
 *   hands on, so `just tasks callback --as HANDLE` finds it as it finds Claude Code's. With no
 *   socket the variable is unset, so a path Pi inherited (from a Claude Code session that started
 *   it) never takes this session's messages.
 *
 * `symphony` is the project's build as Claude Code's hooks find it: `.target/bin/symphony` in this
 * checkout, else in its main checkout, else on `PATH`; with none, nothing beats. A beat never
 * refuses a tool call, and one that has not ended in ten seconds is stopped.
 */

import { execFileSync, spawn } from "node:child_process";
import { accessSync, constants, lstatSync, mkdirSync, rmSync, statSync } from "node:fs";
import { createServer, type Server } from "node:net";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import type { ExtensionAPI, ExtensionContext } from "@earendil-works/pi-coding-agent";

/** The project's root, the folder holding `.pi/extensions/`: Claude Code's `CLAUDE_PROJECT_DIR`. */
const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
/** Where `just tasks callback` looks for a session's socket. */
const SOCKET = "CLAUDE_CODE_MESSAGING_SOCKET";
/** How long a beat may hold a tool call: the hooks' timeout. */
const BEAT_MS = 10_000;
/** How often a session beats while a tool call runs: inside the board's live window of 90 s. */
const AGAIN_MS = 60_000;

function runnable(path: string): boolean {
	try {
		accessSync(path, constants.X_OK);
		return statSync(path).isFile();
	} catch {
		return false;
	}
}

/** The project's build of `symphony`, found as the hooks' shell finds it, or none. */
function symphony(): string | undefined {
	const own = join(ROOT, ".target", "bin", "symphony");
	if (runnable(own)) return own;
	try {
		const common = execFileSync(
			"git",
			["-C", ROOT, "rev-parse", "--path-format=absolute", "--git-common-dir"],
			{ encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] },
		).trim();
		const main = join(dirname(common), ".target", "bin", "symphony");
		if (common.endsWith("/.git") && runnable(main)) return main;
	} catch {
		// No git, or no checkout: the search path is next.
	}
	return (process.env.PATH ?? "")
		.split(":")
		.filter(Boolean)
		.map((folder) => join(folder, "symphony"))
		.find(runnable);
}

type Call = { toolName: string; toolCallId: string; input: unknown };

/** A tool call as the Claude Code event `symphony hook tasks-beat` reads. */
function hookEvent(name: "PreToolUse" | "PostToolUse", call: Call, ctx: ExtensionContext): string {
	const bash = call.toolName === "bash";
	let input = call.input;
	if (bash && input && typeof input === "object") {
		const { timeout, ...rest } = input as { timeout?: unknown };
		input = typeof timeout === "number" ? { ...rest, timeout: timeout * 1000 } : rest;
	}
	return JSON.stringify({
		session_id: ctx.sessionManager.getSessionId(),
		transcript_path: ctx.sessionManager.getSessionFile(),
		cwd: ctx.cwd,
		hook_event_name: name,
		tool_name: bash ? "Bash" : call.toolName,
		tool_use_id: call.toolCallId,
		tool_input: input,
	});
}

/** A beat while a tool call runs, as the hook reads it: it names no call, so the board keeps the
 * session live and leaves a bash call's busy mark to that call's own events. */
function runningEvent(ctx: ExtensionContext): string {
	return JSON.stringify({
		session_id: ctx.sessionManager.getSessionId(),
		transcript_path: ctx.sessionManager.getSessionFile(),
		cwd: ctx.cwd,
		hook_event_name: "PreToolUse",
	});
}

/** One beat of `event` from `cwd`, which ends when the hook does or after [`BEAT_MS`], and never
 * fails: neither the call it beats for nor, from a timer, Pi. */
function beat(event: string, cwd: string): Promise<void> {
	const program = symphony();
	if (!program) return Promise.resolve();
	return new Promise<void>((done) => {
		const child = spawn(program, ["hook", "tasks-beat"], {
			cwd,
			env: { ...process.env, SYMPHONY_HOOK_ROOT: ROOT },
			stdio: ["pipe", "ignore", "ignore"],
		});
		const timer = setTimeout(() => child.kill(), BEAT_MS);
		const end = () => {
			clearTimeout(timer);
			done();
		};
		child.on("error", end);
		child.on("close", end);
		child.stdin.on("error", () => {});
		child.stdin.end(event);
	}).catch(() => {});
}

/** The text of one line the board wrote, or none for a line that is no user envelope. */
function messageOf(line: string): string | undefined {
	try {
		const envelope = JSON.parse(line);
		const content = envelope?.type === "user" ? envelope.message?.content : undefined;
		if (typeof content === "string") return content || undefined;
		if (Array.isArray(content)) {
			const parts = content.filter((part) => part?.type === "text" && typeof part.text === "string");
			return parts.map((part) => part.text).join("\n") || undefined;
		}
	} catch {
		// Not JSON: nothing to deliver.
	}
	return undefined;
}

export default function (pi: ExtensionAPI) {
	let server: Server | undefined;
	let path: string | undefined;
	/** The tool calls running now, and the beat that repeats while one does. */
	const running = new Set<string>();
	let again: ReturnType<typeof setInterval> | undefined;

	function rest() {
		running.clear();
		clearInterval(again);
		again = undefined;
	}

	function close() {
		server?.close();
		server = undefined;
		if (path) {
			rmSync(path, { force: true });
			if (process.env[SOCKET] === path) delete process.env[SOCKET];
		}
		path = undefined;
	}

	/** The socket of Pi's process, in a folder only this user may enter: a folder itself, never a
	 * link to one, which `lstat` reads where `stat` would follow it. */
	function listen(ctx: ExtensionContext) {
		const uid = process.getuid?.() ?? 0;
		const folder = `/tmp/symphony-pi-${uid}`;
		try {
			mkdirSync(folder, { recursive: true, mode: 0o700 });
			const owned = lstatSync(folder);
			if (!owned.isDirectory() || owned.uid !== uid || (owned.mode & 0o077) !== 0) {
				throw new Error(`${folder} is not a folder of this user's alone`);
			}
		} catch (error) {
			// No socket, so no path either: one Pi inherited would take this session's messages.
			delete process.env[SOCKET];
			ctx.ui.notify(`symphony: no board messages reach this session: ${(error as Error).message}`, "warning");
			return;
		}
		path = join(folder, `${process.pid}.sock`);
		rmSync(path, { force: true });
		server = createServer((socket) => {
			let pending = "";
			socket.setEncoding("utf8");
			socket.on("error", () => {});
			socket.on("data", (chunk: string) => {
				pending += chunk;
				for (let end = pending.indexOf("\n"); end >= 0; end = pending.indexOf("\n")) {
					const text = messageOf(pending.slice(0, end));
					pending = pending.slice(end + 1);
					// A steer starts a turn while Pi is idle, and waits for the running tools while it works.
					if (text) pi.sendUserMessage(text, { deliverAs: "steer" });
				}
			});
		});
		server.on("error", (error) => {
			ctx.ui.notify(`symphony: no board messages reach this session: ${error.message}`, "warning");
			close();
		});
		server.listen(path);
		process.env[SOCKET] = path;
	}

	pi.on("session_start", (_event, ctx) => listen(ctx));
	pi.on("session_shutdown", () => {
		close();
		rest();
	});
	pi.on("tool_call", (event, ctx) => beat(hookEvent("PreToolUse", event, ctx), ctx.cwd));
	pi.on("tool_result", (event, ctx) => beat(hookEvent("PostToolUse", event, ctx), ctx.cwd));
	// Pi ends every call it starts, a blocked or aborted one too, which no `tool_result` follows. A
	// nested call runs inside its caller, whose beat covers it. The timer holds the event, not the
	// ctx, which goes stale when the session is replaced.
	pi.on("tool_execution_start", (event, ctx) => {
		if (event.parentToolCallId) return;
		running.add(event.toolCallId);
		if (!again) {
			const [plain, cwd] = [runningEvent(ctx), ctx.cwd];
			again = setInterval(() => void beat(plain, cwd), AGAIN_MS).unref();
		}
	});
	pi.on("tool_execution_end", (event) => {
		if (running.delete(event.toolCallId) && running.size === 0) rest();
	});
}
