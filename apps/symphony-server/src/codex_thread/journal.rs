//! The private transcript for one checkout and task. An exclusive lease keeps two server
//! generations from driving the same native session. A turn receipt and each decision reach
//! disk before they can reach Codex. Readers see only committed revisions.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use symphony_board::lock::Recovered as _;
use symphony_board::sys::FileLock;
use tokio::sync::watch;

#[derive(Clone, Default, Serialize, Deserialize)]
struct Journal {
    revision: u64,
    native: Option<String>,
    active: Option<String>,
    recover: bool,
    pending: Option<Pending>,
    events: Vec<Event>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Event {
    key: String,
    kind: String,
    text: String,
}

#[derive(Clone, Serialize, Deserialize)]
struct Pending {
    id: String,
    text: String,
}

impl Journal {
    fn add(&mut self, key: String, kind: &str, text: &str) {
        self.events.push(Event {
            key,
            kind: kind.into(),
            text: text.into(),
        });
    }

    fn request_id(&self, key: &str) -> Result<String, String> {
        let nonce = self.active.as_ref().ok_or("This turn has ended.")?;
        Ok(digest(format!("{nonce}:{key}").as_bytes()))
    }

    fn receipt(&self, nonce: &str, text: &str) -> Result<bool, String> {
        let key = format!("user:{nonce}");
        match self.events.iter().find(|e| e.key == key) {
            None => Ok(false),
            Some(e) if e.text == text => Ok(true),
            _ => Err("That send receipt belongs to another message.".into()),
        }
    }

    fn finish(&mut self, said: &str) {
        if let Some(nonce) = self.active.take() {
            self.add(format!("end:{nonce}"), "status", said);
        }
        self.pending = None;
    }

    fn view(&self) -> Value {
        let events: Vec<_> = self
            .events
            .iter()
            .map(|e| json!({"kind":e.kind,"text":e.text}))
            .collect();
        let mut view =
            json!({"revision":self.revision,"busy":self.active.is_some(),"pending":self.pending});
        view["events"] = Value::Array(events);
        view
    }
}

struct Files {
    folder: PathBuf,
    _lease: FileLock,
}

fn digest(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut hex = String::with_capacity(64);
    for byte in Sha256::digest(bytes) {
        hex.push(HEX[usize::from(byte >> 4)] as char);
        hex.push(HEX[usize::from(byte & 15)] as char);
    }
    hex
}

fn open_private(path: &Path) -> std::io::Result<File> {
    OpenOptions::new()
        .create(true)
        .write(true)
        .read(true)
        .truncate(false)
        .mode(0o600)
        .open(path)
}

impl Files {
    fn save(&self, value: &Journal) -> Result<(), String> {
        let write = || -> std::io::Result<()> {
            let staging = self.folder.join("writing");
            let mut file = open_private(&staging)?;
            file.set_len(0)?;
            let bytes = serde_json::to_vec(value)?;
            file.write_all(&bytes)?;
            file.sync_all()?;
            fs::rename(staging, self.folder.join("thread.json"))?;
            File::open(&self.folder)?.sync_all()
        };
        write().map_err(|e| format!("Could not save the Codex thread: {e}"))
    }
}

struct Inner {
    files: Files,
    write_failed: AtomicBool,
    record: Mutex<Arc<Journal>>,
    transaction: Mutex<()>,
    recovery: tokio::sync::Mutex<()>,
    changes: watch::Sender<u64>,
}

impl Inner {
    fn publish(&self, mut next: Journal) -> Result<(), String> {
        next.revision += 1;
        if let Err(why) = self.files.save(&next) {
            // A rename may already have happened. A new lease must read the durable revision.
            self.write_failed.store(true, Ordering::Release);
            self.changes.send_replace(u64::MAX);
            return Err(why);
        }
        let revision = next.revision;
        *self.record.lock().recover() = Arc::new(next);
        self.changes.send_replace(revision);
        Ok(())
    }
}

type Edit<T> = Box<dyn FnOnce(&mut Journal) -> Result<(T, bool), String> + Send>;

/// The session bound by its private journal. Its native identifier never crosses the HTTP boundary.
#[derive(Clone)]
pub(super) struct Session(Arc<Inner>);

impl Session {
    pub(super) fn open(machine: &Path, root: &Path, slug: &str) -> Result<Self, String> {
        let project = root.canonicalize().map_err(|e| e.to_string())?;
        let folder = machine
            .join("codex-threads")
            .join(digest(project.as_os_str().as_bytes()))
            .join(digest(slug.as_bytes()));
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&folder)
            .map_err(|e| e.to_string())?;
        let lease = open_private(&folder.join("lease"))
            .and_then(FileLock::try_hold)
            .map_err(|e| e.to_string())?
            .ok_or("Another Symphony server has this task's Codex thread open.")?;
        let mut record: Journal = match fs::read(folder.join("thread.json")) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|_| "The Codex thread's record is unreadable.")?,
            Err(e) if e.kind() == ErrorKind::NotFound => Journal::default(),
            Err(e) => return Err(e.to_string()),
        };
        let files = Files {
            folder,
            _lease: lease,
        };
        if record.active.is_some() {
            record.recover = record.native.is_some();
            record.finish("The server stopped during this turn. Any pending approval expired.");
            record.revision += 1;
            files.save(&record)?;
        }
        let changes = watch::Sender::new(record.revision);
        Ok(Self(Arc::new(Inner {
            files,
            write_failed: AtomicBool::new(false),
            record: Mutex::new(Arc::new(record)),
            transaction: Mutex::new(()),
            recovery: tokio::sync::Mutex::new(()),
            changes,
        })))
    }

    pub(super) fn usable(&self) -> Result<(), String> {
        if self.0.write_failed.load(Ordering::Acquire) {
            Err("The Codex journal could not be saved. Reopen the thread to recover its last recorded state.".into())
        } else {
            Ok(())
        }
    }

    fn change<T: Send + 'static>(
        &self,
        change: impl FnOnce(&mut Journal) -> Result<(T, bool), String> + Send + 'static,
    ) -> impl Future<Output = Result<T, String>> + Send + '_ {
        self.commit(Box::new(change))
    }

    /// Share one durable transaction implementation for edits with the same result. Once
    /// admitted to the blocking pool, a transaction survives an HTTP disconnect.
    async fn commit<T: Send + 'static>(&self, change: Edit<T>) -> Result<T, String> {
        let session = self.clone();
        crate::spawn::blocking(move || {
            let inner = &session.0;
            let _transaction = inner.transaction.lock().recover();
            session.usable()?;
            let mut next = (**inner.record.lock().recover()).clone();
            let (result, changed) = change(&mut next)?;
            if changed {
                inner.publish(next)?;
            }
            Ok(result)
        })
        .await
        .map_err(|e| e.to_string())?
    }

    pub(super) fn snapshot(&self) -> Value {
        let current = self.0.record.lock().recover().clone();
        current.view()
    }

    pub(super) async fn watch(&self, revision: u64) {
        let mut changes = self.0.changes.subscribe();
        let _ = tokio::time::timeout(
            std::time::Duration::from_secs(8),
            changes.wait_for(|current| *current != revision),
        )
        .await;
    }

    pub(super) fn received(&self, nonce: &str, text: &str) -> Result<bool, String> {
        self.0.record.lock().recover().receipt(nonce, text)
    }

    pub(super) async fn start(&self, nonce: &str, text: &str) -> Result<bool, String> {
        let (nonce, text) = (nonce.to_owned(), text.to_owned());
        self.change(move |record| {
            if record.receipt(&nonce, &text)? {
                return Ok((false, false));
            }
            if record.recover {
                return Err("The previous turn needs recovery.".into());
            }
            if record.active.is_some() {
                return Err("A Codex turn is already running.".into());
            }
            record.add(format!("user:{nonce}"), "user", &text);
            record.active = Some(nonce);
            Ok((true, true))
        })
        .await
    }

    pub(super) async fn native_id(&self) -> Option<String> {
        self.0.record.lock().recover().native.clone()
    }

    pub(super) async fn bind(&self, id: &str) -> Result<(), String> {
        let id = id.to_owned();
        self.change(move |record| {
            if let Some(known) = &record.native {
                return if *known == id {
                    Ok(((), false))
                } else {
                    Err("Codex returned another thread.".into())
                };
            }
            record.native = Some(id);
            Ok(((), true))
        })
        .await
    }

    pub(super) async fn item(&self, key: &str, kind: &str, text: &str) -> Result<(), String> {
        let (key, kind, text) = (format!("native:{key}"), kind.to_owned(), text.to_owned());
        self.change(move |record| {
            if let Some(item) = record.events.iter_mut().find(|item| item.key == key) {
                if item.text == text {
                    return Ok(((), false));
                }
                item.text = text;
            } else {
                record.add(key, &kind, &text);
            }
            Ok(((), true))
        })
        .await
    }

    pub(super) async fn end(&self, said: &str, interrupted: bool) -> Result<(), String> {
        let said = said.to_owned();
        self.change(move |record| {
            record.recover = interrupted && record.native.is_some();
            record.finish(&said);
            Ok(((), true))
        })
        .await
    }

    /// Reconcile a turn interrupted between a native event and its journal write. A reconnect
    /// reads native history only. The original send and user approval can never replay.
    pub(super) async fn reconcile(&self, root: &Path) -> Result<(), String> {
        let _guard = self.0.recovery.lock().await;
        if !self.0.record.lock().recover().recover {
            return Ok(());
        }
        match super::native::recover(root, self).await {
            Ok(()) => {
                self.change(|record| {
                    record.recover = false;
                    Ok(((), true))
                })
                .await
            }
            Err(why) => {
                self.item("recovery", "status", &why).await?;
                Err(why)
            }
        }
    }

    fn scoped_request(&self, key: &str) -> String {
        let scope = digest(self.0.files.folder.as_os_str().as_bytes());
        format!("{scope}:{key}")
    }

    /// A decided request is not a new delivery. Only the existing waiter may send its answer.
    pub(super) async fn request_approval(
        &self,
        key: &str,
        description: &str,
    ) -> Result<Option<String>, String> {
        let (key, text) = (self.scoped_request(key), description.to_owned());
        self.change(move |record| {
            let id = record.request_id(&key)?;
            let requested = format!("request:{id}");
            if let Some(prior) = record.events.iter().find(|e| e.key == requested) {
                if prior.text != text {
                    return Err("Codex changed the action for an existing approval.".into());
                }
                if record
                    .events
                    .iter()
                    .any(|e| e.key == format!("expired:{id}"))
                {
                    return Err("This approval has expired.".into());
                }
                let still_pending = record.pending.as_ref().is_some_and(|p| p.id == id);
                return Ok((still_pending.then_some(id), false));
            }
            if record.pending.is_some() {
                return Err("Another approval is pending.".into());
            }
            record.add(requested, "tool", &text);
            record.pending = Some(Pending {
                id: id.clone(),
                text,
            });
            Ok((Some(id), true))
        })
        .await
    }

    #[cfg(test)]
    pub(super) async fn approval(&self, key: &str, description: &str) -> Result<bool, String> {
        let id = self
            .request_approval(key, description)
            .await?
            .ok_or("This approval is no longer pending.")?;
        self.wait_approval(&id).await
    }

    pub(super) async fn wait_approval(&self, id: &str) -> Result<bool, String> {
        let mut changes = self.0.changes.subscribe();
        let answer = format!("decision:{id}");
        loop {
            self.usable()?;
            {
                let record = self.0.record.lock().recover();
                if let Some(e) = record.events.iter().find(|e| e.key == answer) {
                    return Ok(e.text == "Allowed once");
                }
                if !record.pending.as_ref().is_some_and(|p| p.id == id) {
                    return Err("This approval has expired.".into());
                }
            }
            changes.changed().await.map_err(|e| e.to_string())?;
        }
    }

    pub(super) async fn expire_approval(&self, key: &str) -> Result<(), String> {
        let key = self.scoped_request(key);
        self.change(move |record| {
            let id = record.request_id(&key)?;
            if record.pending.as_ref().is_none_or(|p| p.id != id) {
                return Ok(((), false));
            }
            record.pending = None;
            record.add(format!("expired:{id}"), "status", "Approval expired");
            Ok(((), true))
        })
        .await
    }

    pub(super) async fn decide(&self, id: &str, allow: bool) -> Result<(), String> {
        let id = id.to_owned();
        self.change(move |record| {
            if !record.pending.as_ref().is_some_and(|p| p.id == id) {
                return Err("This approval is no longer pending.".into());
            }
            record.pending = None;
            record.add(
                format!("decision:{id}"),
                "status",
                if allow { "Allowed once" } else { "Denied" },
            );
            Ok(((), true))
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Tree;

    #[tokio::test]
    async fn failed_approval_write_wakes_the_waiter_and_recovers_the_last_receipt() {
        let (machine, project) = (Tree::new(), Tree::new());
        let open = || Session::open(&machine.root, &project.root, "task").unwrap();
        let session = open();
        session.start("once", "Inspect fixture").await.unwrap();
        let id = session
            .request_approval("native", "Read fixture")
            .await
            .unwrap()
            .unwrap();
        let revision = session.snapshot()["revision"].as_u64().unwrap();
        let staging = session.0.files.folder.join("writing");
        fs::create_dir(&staging).unwrap();
        let ((), result, decision) = tokio::join!(
            session.watch(revision),
            session.wait_approval(&id),
            session.decide(&id, true)
        );
        assert!(result.is_err());
        assert!(decision.is_err());
        assert!(session.usable().is_err());
        fs::remove_dir(&staging).unwrap();
        drop(session);
        let restored = open();
        assert!(restored.received("once", "Inspect fixture").unwrap());
        assert!(restored.snapshot()["pending"].is_null());
        assert!(restored.decide(&id, true).await.is_err());
    }
}
