//! A separately started Codex session on a task. The browser names only a board task, a send
//! receipt or its current approval. The server resolves the project and checks the task before
//! every read and action. Native thread IDs, tool configuration and credentials stay on the host.

mod journal;
mod native;

use self::journal::Session;
use crate::front::Shared;
use axum::body::to_bytes;
use axum::extract::Request;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse as _, Json, Response};
use serde_json::Value;
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex, Weak};
use symphony_board::lock::Recovered as _;
use tokio::sync::oneshot;

pub(crate) const ROUTE: &str = "/api/task-codex-thread";

type Failure = (StatusCode, String);

#[derive(Default)]
pub(crate) struct Threads(Mutex<HashMap<String, Weak<Session>>>);

impl Threads {
    fn open(&self, machine: &Path, root: &Path, slug: &str) -> Result<Arc<Session>, String> {
        let mut threads = self.0.lock().recover();
        if let Some(session) = threads.get(slug).and_then(Weak::upgrade) {
            session.usable()?;
            return Ok(session);
        }
        threads.retain(|_, session| session.strong_count() > 0);
        let session = Arc::new(Session::open(machine, root, slug)?);
        threads.insert(slug.to_owned(), Arc::downgrade(&session));
        Ok(session)
    }
}

struct Asked {
    slug: String,
    action: Action,
}

enum Action {
    Open,
    Watch { revision: u64 },
    Send { nonce: String, text: String },
    Approve { request: String, allow: bool },
}

impl Asked {
    fn parse(bytes: &[u8]) -> Option<Self> {
        let mut fields = serde_json::from_slice::<Value>(bytes).ok()?;
        let fields = fields.as_object_mut()?;
        let mut take = |key: &str| fields.remove(key);
        let slug = take("slug")?.as_str()?.to_owned();
        let action = match take("action")?.as_str()? {
            "open" => Action::Open,
            "watch" => Action::Watch {
                revision: take("revision")?.as_u64()?,
            },
            "send" => Action::Send {
                nonce: take("nonce")?.as_str()?.to_owned(),
                text: take("text")?.as_str()?.to_owned(),
            },
            "approve" => Action::Approve {
                request: take("request")?.as_str()?.to_owned(),
                allow: take("allow")?.as_bool()?,
            },
            _ => return None,
        };
        fields.is_empty().then_some(Self { slug, action })
    }
}

fn valid_send(nonce: &str, text: &str) -> bool {
    (1..=96).contains(&nonce.len())
        && nonce
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
        && !text.trim().is_empty()
        && text.len() <= 16 * 1024
}

/// The durable receipt and the dispatch share one task that outlives an HTTP disconnect.
/// The native child ends on completion, on provider failure, or when the server stops.
async fn send(
    shared: Arc<Shared>,
    session: Arc<Session>,
    slug: String,
    nonce: String,
    text: String,
) -> Result<(), Failure> {
    if !valid_send(&nonce, &text) {
        return Err((
            StatusCode::BAD_REQUEST,
            "A send needs a receipt and a message of up to 16 KiB.".into(),
        ));
    }
    let (reply, started) = oneshot::channel();
    crate::spawn::task(async move {
        match session.start(&nonce, &text).await {
            Ok(true) => {
                let _ = reply.send(Ok(()));
            }
            other => {
                let _ = reply.send(other.map(|_| ()));
                return;
            }
        }
        let result = native::run(&shared, &slug, &session, &nonce, &text).await;
        let interrupted = result.is_err();
        let said = result.err().unwrap_or_else(|| "Turn complete".into());
        if let Err(why) = session.end(&said, interrupted).await {
            eprintln!("· could not finish the task's Codex turn: {why}");
        }
    });
    started
        .await
        .map_err(|e| (StatusCode::SERVICE_UNAVAILABLE, e.to_string()))?
        .map_err(|why| (StatusCode::CONFLICT, why))
}

async fn handle(shared: &Arc<Shared>, asked: Asked) -> Result<serde_json::Value, Failure> {
    let hub = shared.hub().map_err(|_| {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            "The task board is starting.".into(),
        )
    })?;
    let project = shared.clone();
    let slug = asked.slug.clone();
    let session = crate::spawn::blocking(move || {
        let store = hub.reader().map_err(|e| crate::api::unavailable(&e, ""))?;
        let task = hub.read_on(&store, store.get(&slug).map_err(crate::api::task_failure))?;
        // A board rebuilt or a task recreated under the same slug must never inherit its transcript.
        let binding = format!("{}:{}:{slug}", task.id, task.created.to_bits());
        let machine = symphony::machine::dir().map_err(|e| (StatusCode::SERVICE_UNAVAILABLE, e))?;
        project
            .codex
            .open(&machine, &project.root, &binding)
            .map_err(|e| (StatusCode::SERVICE_UNAVAILABLE, e))
    })
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))??;
    match asked.action {
        Action::Open => {
            // A native service that cannot be reached still leaves the saved transcript readable.
            let _ = session.reconcile(&shared.root).await;
        }
        Action::Watch { revision } => {
            tokio::select! {
                () = session.watch(revision) => {},
                () = shared.until_stopped() => return Err((StatusCode::SERVICE_UNAVAILABLE, "The server is stopping.".into())),
            }
        }
        Action::Send { nonce, text } => {
            if !session
                .received(&nonce, &text)
                .map_err(|why| (StatusCode::CONFLICT, why))?
            {
                session
                    .reconcile(&shared.root)
                    .await
                    .map_err(|why| (StatusCode::SERVICE_UNAVAILABLE, why))?;
                send(shared.clone(), session.clone(), asked.slug, nonce, text).await?;
            }
        }
        Action::Approve { request, allow } => session
            .decide(&request, allow)
            .await
            .map_err(|e| (StatusCode::CONFLICT, e))?,
    }
    session
        .usable()
        .map_err(|why| (StatusCode::SERVICE_UNAVAILABLE, why))?;
    Ok(session.snapshot())
}

/// The shared write gate has already verified Host, Origin and actor. A machine identity alone
/// can also arrive through a trusted remote connection. This control, like pane focus, requires
/// the actual local machine and uses the unscoped project's checkout.
pub(crate) async fn answer(shared: &Arc<Shared>, scope: &str, request: Request) -> Response {
    if !scope.is_empty() || !crate::session_go::local(shared, &request).await {
        return crate::api::error(
            StatusCode::FORBIDDEN,
            "Codex threads open from this project's task page on the host machine.",
        );
    }
    let bytes = match to_bytes(request.into_body(), 32 * 1024).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return crate::api::error(
                StatusCode::PAYLOAD_TOO_LARGE,
                "The thread request is too large.",
            );
        }
    };
    let Some(asked) = Asked::parse(&bytes) else {
        return crate::api::error(StatusCode::BAD_REQUEST, "Invalid Codex thread request.");
    };
    match handle(shared, asked).await {
        Ok(snapshot) => ([(header::CACHE_CONTROL, "no-store")], Json(snapshot)).into_response(),
        Err((status, why)) => crate::api::error(status, why),
    }
}

#[cfg(test)]
mod tests;
