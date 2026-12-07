//! One private app-server process per turn. Only the task journal can supply a resumable thread.
//! The wire carries credentials neither to the web client nor from it.

use super::Session;
use serde_json::{Value, json};
use std::io;
use std::path::Path;
use std::time::{Duration, Instant};
use symphony_board::sys::{Command, Exit, Stdio};
use tokio::io::{
    AsyncBufReadExt as _, AsyncRead, AsyncReadExt as _, AsyncWrite, AsyncWriteExt as _, BufReader,
};
use tokio::net::unix::pipe::{Receiver, Sender};

const MAX_FRAME: usize = 16 * 1024 * 1024;
const DISCONNECTED: &str = "The local Codex process disconnected.";
const INVALID: &str = "The local Codex process returned an invalid response.";

struct Wire {
    line: Vec<u8>,
    reader: BufReader<Box<dyn AsyncRead + Unpin + Send>>,
    writer: Box<dyn AsyncWrite + Unpin + Send>,
}

impl Wire {
    fn launch(root: &Path) -> Result<(Exit, Self), String> {
        // Resolve both Codex and its helpers from explicitly named host directories, including
        // when the server already stands in the task checkout or the script uses /usr/bin/env.
        let path = std::env::join_paths(
            std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
                .filter(|dir| dir.is_absolute()),
        )
        .map_err(|_| "The host PATH is invalid.")?;
        let binary = symphony_board::builds::on_path("codex", Some(&path))
            .and_then(|path| path.canonicalize().ok())
            .ok_or("Could not find the Codex CLI on the host PATH.")?;
        let mut command = symphony_board::sys::command(binary);
        // The provider authenticates through the host CLI's own profile. Its child receives
        // no inherited board identity, connector grants, provider tokens or process secrets.
        command.env_clear().env("PATH", path);
        for name in [
            "HOME",
            "CODEX_HOME",
            "TMPDIR",
            "TMP",
            "TEMP",
            "LANG",
            "LC_ALL",
            "LC_CTYPE",
            "XDG_CONFIG_HOME",
            "XDG_DATA_HOME",
            "XDG_STATE_HOME",
            "XDG_CACHE_HOME",
            "SSL_CERT_FILE",
            "SSL_CERT_DIR",
        ] {
            if let Some(value) = std::env::var_os(name) {
                command.env(name, value);
            }
        }
        command
            .args(["app-server", "--listen", "stdio://"])
            .current_dir(root);
        Self::spawn(command).map_err(|_| {
            "Could not start the local Codex CLI. Check that codex is installed on this host."
                .into()
        })
    }

    fn spawn(mut command: Command) -> io::Result<(Exit, Self)> {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let stdout = child
            .stdout
            .take()
            .expect("requested the child's stdout pipe");
        let stdin = child
            .stdin
            .take()
            .expect("requested the child's stdin pipe");
        // Exit owns and reaps the child even if registering either pipe fails or this turn is cancelled.
        let exit = Exit::of(child)?;
        let reader = Box::new(Receiver::from_owned_fd(stdout.into())?);
        let writer = Box::new(Sender::from_owned_fd(stdin.into())?);
        Ok((
            exit,
            Self {
                line: Vec::new(),
                reader: BufReader::new(reader),
                writer,
            },
        ))
    }

    async fn write(&mut self, frame: Value) -> Result<(), String> {
        let mut bytes = serde_json::to_vec(&frame).map_err(|_| INVALID)?;
        bytes.push(b'\n');
        self.writer
            .write_all(&bytes)
            .await
            .map_err(|_| DISCONNECTED)?;
        self.writer.flush().await.map_err(|_| DISCONNECTED.into())
    }

    async fn next(&mut self) -> Result<Value, String> {
        // A pending approval can interrupt the read half-way through a frame.
        // read_until keeps already consumed bytes in this connection-owned buffer.
        let remaining = MAX_FRAME + 1 - self.line.len();
        let count = (&mut self.reader)
            .take(remaining as u64)
            .read_until(b'\n', &mut self.line)
            .await
            .map_err(|_| DISCONNECTED)?;
        if count == 0 {
            return Err(DISCONNECTED.into());
        }
        if self.line.len() > MAX_FRAME || self.line.last() != Some(&b'\n') {
            return Err(INVALID.into());
        }
        let result = serde_json::from_slice(&self.line).map_err(|_| INVALID.into());
        self.line.clear();
        result
    }

    async fn reject(&mut self, frame: &Value) -> Result<(), String> {
        if frame["method"] == "item/commandExecution/requestApproval"
            || frame["method"] == "item/fileChange/requestApproval"
        {
            return self
                .write(json!({"id":frame["id"],"result":{"decision":"decline"}}))
                .await;
        }
        self.write(json!({"id":frame["id"],"error":{"code":-32601,"message":"This request is unavailable in a task thread."}})).await
    }

    async fn request(
        &mut self,
        id: u64,
        method: &str,
        params: Value,
        early: Option<&mut Vec<Value>>,
    ) -> Result<Value, String> {
        tokio::time::timeout(
            Duration::from_secs(45),
            self.exchange(id, method, params, early),
        )
        .await
        .map_err(|_| "The local Codex CLI timed out answering a control request.")?
    }

    async fn exchange(
        &mut self,
        id: u64,
        method: &str,
        params: Value,
        mut early: Option<&mut Vec<Value>>,
    ) -> Result<Value, String> {
        self.write(json!({"id":id,"method":method,"params":params}))
            .await?;
        loop {
            let frame = self.next().await?;
            if frame.get("method").is_some() {
                if let Some(events) = early.as_deref_mut() {
                    // The native peer can publish a tool request before acknowledging turn/start.
                    // Its thread and turn are checked once the acknowledgement identifies both.
                    if events.len() >= 128 {
                        return Err(INVALID.into());
                    }
                    events.push(frame);
                } else if frame.get("id").is_some() {
                    self.reject(&frame).await?;
                }
                continue;
            }
            if frame["id"].as_u64() != Some(id) {
                return Err(INVALID.into());
            }
            if frame.get("error").is_some() {
                return Err(match method {
                    "thread/read" | "thread/resume" => "Codex could not read the saved task thread on this host.",
                    "turn/start" => "Codex could not start this turn. Check the CLI sign-in and model settings on this host.",
                    _ => "Could not initialize the task thread. Check the installed Codex CLI supports the app-server protocol.",
                }.into());
            }
            return frame.get("result").cloned().ok_or_else(|| INVALID.into());
        }
    }

    async fn initialize(&mut self) -> Result<(), String> {
        self.request(1,"initialize",json!({"clientInfo":{"name":"symphony","version":env!("CARGO_PKG_VERSION")},"capabilities":{"experimentalApi":true}}),None).await?;
        self.write(json!({"method":"initialized"})).await
    }
}

fn identifier(value: &Value) -> Result<&str, String> {
    value
        .as_str()
        .filter(|id| {
            !id.is_empty()
                && id.len() <= 256
                && id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
        })
        .ok_or_else(|| INVALID.into())
}

fn approval_policy() -> Value {
    json!({"granular":{"rules":true,"mcp_elicitations":false,"sandbox_approval":false,
        "request_permissions":false,"skill_approval":false}})
}

fn check_settings(result: &Value) -> Result<(), String> {
    if result["sandbox"]["type"] != "readOnly"
        || result["sandbox"]["networkAccess"] != false
        || result["approvalPolicy"] != approval_policy()
        || result["approvalsReviewer"] != "user"
    {
        return Err(
            "Codex did not confirm this task thread's read-only sandbox and approval settings."
                .into(),
        );
    }
    Ok(())
}

async fn record_item(session: &Session, turn: &str, item: &Value) -> Result<(), String> {
    let (kind, text) = match item["type"].as_str() {
        Some("agentMessage") => (
            "assistant",
            item["text"].as_str().unwrap_or_default().to_owned(),
        ),
        Some("commandExecution") => {
            let state = item["status"].as_str().unwrap_or("started");
            ("tool", format!("Command · {state}"))
        }
        Some("mcpToolCall") => {
            let tool = item["tool"].as_str().unwrap_or("Tool");
            let state = item["status"].as_str().unwrap_or("started");
            ("tool", format!("{state} · {tool}"))
        }
        _ => return Ok(()),
    };
    if !text.is_empty() {
        let id = identifier(&item["id"])?;
        session.item(&format!("{turn}/{id}"), kind, &text).await?;
    }
    Ok(())
}

async fn replay(session: &Session, thread: &Value) -> Result<(), String> {
    let turns = thread["turns"].as_array().ok_or(INVALID)?;
    for turn in turns {
        let id = identifier(&turn["id"])?;
        for item in turn["items"].as_array().ok_or(INVALID)? {
            record_item(session, id, item).await?;
        }
    }
    if turns.iter().any(|turn| turn["status"] == "inProgress") {
        return Err("The saved Codex thread still has an active turn.".into());
    }
    Ok(())
}

fn approvable(params: &Value) -> Option<(&str, String)> {
    if !matches!(params["kind"].as_str(), None | Some("command"))
        || !params["networkApprovalContext"].is_null()
        || !params["environmentId"].is_null()
        || !params["additionalPermissions"].is_null()
        || !params["sandboxPermissions"].is_null()
    {
        return None;
    }
    let command = params["command"]
        .as_str()
        .filter(|s| !s.trim().is_empty())?;
    let key = if params["approvalId"].is_null() {
        &params["itemId"]
    } else {
        &params["approvalId"]
    };
    let cwd = params["cwd"]
        .as_str()
        .filter(|cwd| Path::new(cwd).is_absolute() && !cwd.chars().any(char::is_control))?;
    // The first line cannot contain a line break, so the display also binds both fields.
    Some((
        identifier(key).ok()?,
        format!("Working directory: {cwd}\n{command}"),
    ))
}

// Keep one partial assistant message in memory and publish the first delta immediately.
// The final item replaces it using the same journal key, including after a restart.
#[derive(Default)]
struct Partial {
    key: String,
    text: String,
    published: Option<Instant>,
}

impl Partial {
    async fn delta(&mut self, session: &Session, turn: &str, params: &Value) -> Result<(), String> {
        let key = format!("{turn}/{}", identifier(&params["itemId"])?);
        if key != self.key {
            *self = Self {
                key,
                ..Self::default()
            };
        }
        let delta = params["delta"].as_str().ok_or(INVALID)?;
        if self.text.len() + delta.len() > MAX_FRAME {
            return Err(INVALID.into());
        }
        self.text.push_str(delta);
        if self
            .published
            .is_none_or(|time| time.elapsed() >= Duration::from_millis(180))
        {
            session.item(&self.key, "assistant", &self.text).await?;
            self.published = Some(Instant::now());
        }
        Ok(())
    }
}

async fn observe(
    wire: &mut Wire,
    session: &Session,
    thread: &str,
    turn: &str,
    early: Vec<Value>,
) -> Result<(), String> {
    let mut early = early.into_iter();
    let mut partial = Partial::default();
    let mut pending: Option<(Value, String, String)> = None;
    loop {
        let frame = match early.next() {
            Some(frame) => frame,
            None => {
                if let Some((rpc_id, key, receipt)) = &pending {
                    tokio::select! {
                        biased;
                        incoming = wire.next() => match incoming {
                            Ok(frame) => frame,
                            Err(error) => {
                                session.expire_approval(key).await?;
                                return Err(error);
                            }
                        },
                        answer = session.wait_approval(receipt) => {
                            let decision = if answer? { "accept" } else { "decline" };
                            wire.write(json!({"id":rpc_id,"result":{"decision":decision}})).await?;
                            pending = None;
                            continue;
                        }
                    }
                } else {
                    wire.next().await?
                }
            }
        };
        let params = &frame["params"];
        let ours = params["threadId"] == thread;
        let method = frame["method"].as_str().unwrap_or_default();
        if frame.get("id").is_some() {
            if ours
                && pending
                    .as_ref()
                    .is_none_or(|(rpc_id, _, _)| rpc_id == &frame["id"])
                && params["turnId"] == turn
                && method == "item/commandExecution/requestApproval"
                && let Some((id, description)) = approvable(params)
            {
                let rpc_id = &frame["id"];
                if !(rpc_id.is_i64() || identifier(rpc_id).is_ok()) {
                    return Err(INVALID.into());
                }
                let key = format!("{turn}/{id}/{rpc_id}");
                if pending.as_ref().is_some_and(|(_, old, _)| old != &key) {
                    return Err(INVALID.into());
                }
                if let Some(receipt) = session.request_approval(&key, &description).await? {
                    pending = Some((rpc_id.clone(), key, receipt));
                }
            } else {
                // An invalid replacement must not get a decline and then an accept on the same ID.
                if let Some((rpc_id, key, _)) = &pending
                    && rpc_id == &frame["id"]
                {
                    session.expire_approval(key).await?;
                    return Err(INVALID.into());
                }
                wire.reject(&frame).await?;
            }
            continue;
        }
        if !ours {
            continue;
        }
        if method == "serverRequest/resolved"
            && pending
                .as_ref()
                .is_some_and(|(id, _, _)| params["requestId"] == *id)
            && let Some((_, key, _)) = pending.take()
        {
            session.expire_approval(&key).await?;
        }
        if method == "turn/completed" && params["turn"]["id"] == turn {
            if let Some((_, key, _)) = pending.take() {
                session.expire_approval(&key).await?;
            }
            let finished = &params["turn"];
            if let Some(items) = finished["items"].as_array() {
                for item in items {
                    record_item(session, turn, item).await?;
                }
            }
            return match finished["status"].as_str() {
                Some("completed") => Ok(()),
                Some("interrupted") => Err("The Codex turn was interrupted.".into()),
                _ => Err("Codex could not finish this turn. Check the local CLI and provider connection.".into()),
            };
        }
        if params["turnId"] != turn {
            continue;
        }
        match method {
            "item/started" | "item/completed" => {
                record_item(session, turn, &params["item"]).await?
            }
            "item/agentMessage/delta" => partial.delta(session, turn, params).await?,
            _ => {}
        }
    }
}

async fn drive(
    wire: &mut Wire,
    root: &Path,
    slug: &str,
    session: &Session,
    nonce: &str,
    text: &str,
) -> Result<(), String> {
    wire.initialize().await?;
    let mut params = json!({"cwd":root,"sandbox":"read-only","approvalPolicy":approval_policy(),"approvalsReviewer":"user"});
    let bound = session.native_id().await;
    let method = if let Some(id) = &bound {
        params["threadId"] = json!(id);
        "thread/resume"
    } else {
        "thread/start"
    };
    let opened = wire.request(2, method, params, None).await?;
    check_settings(&opened)?;
    let thread = identifier(&opened["thread"]["id"])?;
    session.bind(thread).await?;
    replay(session, &opened["thread"]).await?;
    let mut early = vec![];
    let started = wire
        .request(
            3,
            "turn/start",
            json!({"threadId":thread,"clientUserMessageId":nonce,
        "input":[{"type":"text","text":format!("Symphony task: {slug}")},{"type":"text","text":text}]}),
            Some(&mut early),
        )
        .await?;
    let turn = identifier(&started["turn"]["id"])?;
    observe(wire, session, thread, turn, early).await
}

/// Close stdin so Codex can flush its journal while we drain its remaining output. A clean
/// exit is reaped before returning. On timeout or cancellation, dropping Exit sends SIGKILL
/// to the still-owned child and its waiting thread finishes the reap.
async fn close(mut exit: Exit, wire: Wire) -> Result<(), String> {
    let Wire {
        writer, mut reader, ..
    } = wire;
    drop(writer);
    let graceful = async {
        let mut sink = tokio::io::sink();
        tokio::select! {
            waited = &mut exit => waited,
            _ = tokio::io::copy(&mut reader, &mut sink) => (&mut exit).await,
        }
    };
    match tokio::time::timeout(Duration::from_secs(5), graceful).await {
        Ok(Err(_)) => Err("The local Codex process could not be reaped.".into()),
        _ => Ok(()),
    }
}

pub(super) async fn run(
    shared: &crate::front::Shared,
    slug: &str,
    session: &Session,
    nonce: &str,
    text: &str,
) -> Result<(), String> {
    const STOPPED: &str = "The server stopped during this turn.";
    if shared.stopping() {
        return Err(STOPPED.into());
    }
    let (exit, mut wire) = Wire::launch(&shared.root)?;
    let result = tokio::select! {
        biased;
        () = shared.until_stopped() => Err(STOPPED.into()),
        result = drive(&mut wire, &shared.root, slug, session, nonce, text) => result,
    };
    close(exit, wire).await?;
    result
}

pub(super) async fn recover(root: &Path, session: &Session) -> Result<(), String> {
    let Some(bound) = session.native_id().await else {
        return Ok(());
    };
    let (exit, mut wire) = Wire::launch(root)?;
    let result = async {
        wire.initialize().await?;
        let read = wire
            .request(
                2,
                "thread/read",
                json!({"threadId":bound,"includeTurns":true}),
                None,
            )
            .await?;
        if identifier(&read["thread"]["id"])? != bound {
            return Err(INVALID.into());
        }
        replay(session, &read["thread"]).await
    }
    .await;
    close(exit, wire).await?;
    result
}

#[cfg(test)]
#[path = "native_tests.rs"]
mod tests;
