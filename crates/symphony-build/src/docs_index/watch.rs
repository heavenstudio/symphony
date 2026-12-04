//! Wait for filesystem changes beneath the configured entrypoints. A bounded channel coalesces
//! bursts during inference. The backstop catches missing filesystem notifications, including a
//! directory that was deleted and re-created or a failed indexing pass that must be retried.

use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::Duration;
use symphony::project::Project;

const MISSED_EVENT_RESCAN: Duration = Duration::from_secs(30);
pub(super) struct Changes {
    watcher: RecommendedWatcher,
    events: Receiver<()>,
    watched: BTreeMap<PathBuf, RecursiveMode>,
}
impl Changes {
    pub(super) fn new(root: &Path) -> Result<Self, String> {
        let (signal, events) = mpsc::sync_channel(1);
        let base = root.to_owned();
        let watcher = notify::recommended_watcher(move |event: notify::Result<Event>| {
            let wake = match event {
                Ok(event) => relevant(&base, &event),
                Err(_) => true,
            };
            if wake {
                let _ = signal.try_send(());
            }
        })
        .map_err(|e| e.to_string())?;
        let mut this = Self {
            watcher,
            events,
            watched: BTreeMap::new(),
        };
        this.configure(root)?;
        Ok(this)
    }
    fn configure(&mut self, root: &Path) -> Result<(), String> {
        let project = Project::of(root);
        let mut wanted = BTreeMap::from([(root.to_owned(), RecursiveMode::NonRecursive)]);
        for entry in &project.entrypoints {
            if let Ok(dir) = root.join(&entry.folder).canonicalize()
                && dir.is_dir()
                && dir.starts_with(root)
            {
                wanted.insert(dir, RecursiveMode::Recursive);
            }
        }
        // Reconfigure when an entrypoint starts or stops serving the checkout root recursively.
        for (path, mode) in &self.watched {
            if wanted.get(path) != Some(mode) {
                let _ = self.watcher.unwatch(path);
            }
        }
        for (path, mode) in &wanted {
            if self.watched.get(path) != Some(mode) {
                self.watcher.watch(path, *mode).map_err(|e| e.to_string())?;
            }
        }
        self.watched = wanted;
        Ok(())
    }
    pub(super) fn wait(&mut self, root: &Path) -> Result<(), String> {
        match self.events.recv_timeout(MISSED_EVENT_RESCAN) {
            Ok(()) | Err(RecvTimeoutError::Timeout) => self.configure(root),
            Err(RecvTimeoutError::Disconnected) => Err("filesystem watcher disconnected".into()),
        }
    }
}

// New directories and directory renames can introduce many Markdown files at once. Ignore
// reads, hidden state and ordinary modifications to files that cannot enter the corpus.
fn relevant(root: &Path, event: &Event) -> bool {
    if event.need_rescan() {
        return true;
    }
    if matches!(event.kind, EventKind::Access(_)) {
        return false;
    }
    event
        .paths
        .iter()
        .filter_map(|path| path.strip_prefix(root).ok())
        .any(|path| {
            if path
                .components()
                .any(|part| part.as_os_str().to_string_lossy().starts_with('.'))
            {
                return false;
            }
            path == Path::new("symphony.toml")
                || path
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
                || matches!(
                    event.kind,
                    EventKind::Create(_)
                        | EventKind::Remove(_)
                        | EventKind::Modify(notify::event::ModifyKind::Name(_))
                )
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_tree::Tree;
    use notify::event::{AccessKind, DataChange, ModifyKind, RemoveKind};

    #[test]
    fn a_wakeup_replaces_old_entrypoint_subscriptions_and_keeps_project_settings_watched() {
        let tree = Tree::new();
        tree.write("docs/Before.md", "# Before");
        tree.write("manual/After.md", "# After");
        let root = tree.root.canonicalize().unwrap();
        let mut changes = Changes::new(&root).unwrap();
        assert_eq!(
            changes.watched[&root.join("docs")],
            RecursiveMode::Recursive
        );

        // Deliver a wakeup deterministically. The OS watcher still performs the actual
        // unwatch/watch operations against the fixture on this platform.
        let (signal, events) = mpsc::sync_channel(1);
        changes.events = events;
        tree.write(
            "symphony.toml",
            "[[entrypoints]]\nurl='/guide'\nfolder='manual'\n",
        );
        signal.send(()).unwrap();
        changes.wait(&root).unwrap();
        assert_eq!(
            changes.watched,
            BTreeMap::from([
                (root.clone(), RecursiveMode::NonRecursive),
                (root.join("manual"), RecursiveMode::Recursive),
            ])
        );
        drop(signal);
        assert_eq!(
            changes.wait(&root).unwrap_err(),
            "filesystem watcher disconnected"
        );
    }

    #[test]
    fn detects_markdown_config_and_directory_removals_without_read_or_git_noise() {
        let root = Path::new("/project");
        let event = |kind, name: &str| Event::new(kind).add_path(root.join(name));
        let edit = EventKind::Modify(ModifyKind::Data(DataChange::Content));
        assert!(relevant(root, &event(edit, "docs/A.md")));
        assert!(relevant(root, &event(edit, "symphony.toml")));
        assert!(relevant(
            root,
            &event(EventKind::Remove(RemoveKind::Folder), "docs/old.folder")
        ));
        assert!(!relevant(root, &event(edit, "docs/picture.png")));
        assert!(!relevant(root, &event(edit, ".git/A.md")));
        assert!(!relevant(
            root,
            &event(EventKind::Access(AccessKind::Read), "docs/A.md")
        ));
    }
}
