//! A sweep request is appended before trying the lock. Contenders never wait or reach the board.
//! The holder releases the lock before checking for requests made during its pass, so a request
//! racing its exit is either served by it or by the caller that acquired the released lock.

use super::trigger;
use crate::sys;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

const REQUESTS: &str = "sweep.requests";
const SERVED: &str = "sweep.served";

fn at<T>(path: &Path, result: std::io::Result<T>) -> Result<T, String> {
    result.map_err(|e| format!("{}: {e}", path.display()))
}

/// Full and task-scoped passes may inspect together, but only one removes a given tree.
pub(super) fn tree_lock(path: &Path) -> Option<sys::FileLock> {
    let file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(super::git::admin(path)?.join("symphony-sweep-remove.lock"))
        .ok()?;
    sys::FileLock::try_hold(file).ok().flatten()
}

pub struct Pass {
    common: PathBuf,
    held: sys::FileLock,
    end: u64,
    pub tasks: Vec<String>,
    /// The lines among its requests that name no list of tasks (one cut short as a full disk cuts
    /// a write): each said by the pass, which goes on without it, so no line stops every pass after.
    pub unread: Vec<String>,
}

/// The file the sweep requests of the git common dir `common` are appended to, one list of task
/// names a line.
pub fn requests(common: &Path) -> PathBuf {
    trigger::folder(common).join(REQUESTS)
}

/// Record one request, then try the lock without waiting. No board is needed for either step.
pub fn request(common: &Path, tasks: &[&str]) -> Result<Option<Pass>, String> {
    let dir = trigger::folder(common);
    fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut line = serde_json::to_vec(tasks).map_err(|e| e.to_string())?;
    line.push(b'\n');
    OpenOptions::new()
        .append(true)
        .create(true)
        .open(dir.join(REQUESTS))
        .and_then(|mut file| file.write_all(&line))
        .map_err(|e| format!("cannot request a sweep in {}: {e}", dir.display()))?;
    take(common)
}

/// Take the lock without waiting and the requests not served yet, up to the last whole line: an
/// append caught mid-line is left for the pass after its writer ends it. With no whole line to
/// serve, the lock is let go and the file looked at once more: a writer that ended its line and
/// tried the lock while it was held is served here, never left with no pass.
fn take(common: &Path) -> Result<Option<Pass>, String> {
    take_with(common, &|| {})
}

/// [`take`], running `meanwhile` when a read found no whole line, before the lock is let go: where
/// a writer ending its line and trying the lock races the holder.
fn take_with(common: &Path, meanwhile: &dyn Fn()) -> Result<Option<Pass>, String> {
    let dir = trigger::folder(common);
    let requested = dir.join(REQUESTS);
    loop {
        let Some(held) = trigger::hold(common)? else {
            return Ok(None);
        };
        let mut requests = at(&requested, File::open(&requested))?;
        let len = at(&requested, requests.metadata())?.len();
        let served = fs::read_to_string(dir.join(SERVED))
            .ok()
            .and_then(|s| s.parse::<u64>().ok())
            .filter(|n| *n <= len)
            .unwrap_or(0);
        if served == len {
            return Ok(None);
        }
        at(&requested, requests.seek(SeekFrom::Start(served)))?;
        let mut read = Vec::new();
        at(
            &requested,
            requests.take(len - served).read_to_end(&mut read),
        )?;
        let Some(last) = read.iter().rposition(|b| *b == b'\n') else {
            meanwhile();
            drop(held);
            if at(&requested, fs::metadata(&requested))?.len() > len {
                continue;
            }
            return Ok(None);
        };
        read.truncate(last + 1);
        let mut tasks = std::collections::BTreeSet::new();
        let mut unread = Vec::new();
        // A line that is no text (a write cut inside a character) is said as the rest are.
        for line in String::from_utf8_lossy(&read).lines() {
            match serde_json::from_str::<Vec<String>>(line) {
                Ok(named) => tasks.extend(named),
                Err(_) => unread.push(line.to_string()),
            }
        }
        return Ok(Some(Pass {
            common: common.to_path_buf(),
            held,
            end: served + read.len() as u64,
            tasks: tasks.into_iter().collect(),
            unread,
        }));
    }
}

impl Pass {
    /// Publish completion, release, and take another pass only when newer requests stand.
    pub fn next(self) -> Result<Option<Self>, String> {
        let dir = trigger::folder(&self.common);
        let served = dir.join(SERVED);
        at(&served, fs::write(&served, self.end.to_string()))?;
        let Self {
            common, held, end, ..
        } = self;
        drop(held);
        let requested = dir.join(REQUESTS);
        if at(&requested, fs::metadata(&requested))?.len() == end {
            return Ok(None);
        }
        take(&common)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_interrupted_pass_retains_its_tasks_and_deduplicates_new_requests() {
        let dir =
            std::env::temp_dir().join(format!("symphony-sweep-interrupted-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let interrupted = request(&dir, &["tools/old"]).unwrap().unwrap();
        assert!(
            request(&dir, &["tools/old", "tools/new"])
                .unwrap()
                .is_none()
        );
        drop(interrupted);
        let resumed = request(&dir, &[]).unwrap().unwrap();
        assert_eq!(resumed.tasks, ["tools/new", "tools/old"]);
        assert!(resumed.next().unwrap().is_none());
        fs::remove_dir_all(dir).unwrap();
    }

    /// A line cut short (as a full disk cuts an append, the next request then written after it)
    /// names no task list: the pass reads the lines around it, holds it aside to be said, and once
    /// served no pass after meets it again.
    #[test]
    fn a_line_that_names_no_task_list_is_held_aside_and_served_like_the_rest() {
        let dir =
            std::env::temp_dir().join(format!("symphony-sweep-unread-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(trigger::folder(&dir)).unwrap();
        fs::write(
            requests(&dir),
            "[\"tools/before\"]\n[\"tools/cu[\"tools/after\"]\n{}\n",
        )
        .unwrap();
        let pass = request(&dir, &["tools/own"]).unwrap().unwrap();
        assert_eq!(pass.tasks, ["tools/before", "tools/own"]);
        assert_eq!(pass.unread, ["[\"tools/cu[\"tools/after\"]", "{}"]);
        assert!(pass.next().unwrap().is_none());
        let later = request(&dir, &[]).unwrap().unwrap();
        assert!(later.tasks.is_empty() && later.unread.is_empty());
        assert!(later.next().unwrap().is_none());
        fs::remove_dir_all(dir).unwrap();
    }

    /// `text` appended to the sweep requests of `dir`, as a writer's next bytes are.
    fn append(dir: &Path, text: &[u8]) {
        OpenOptions::new()
            .append(true)
            .open(requests(dir))
            .unwrap()
            .write_all(text)
            .unwrap();
    }

    /// The scratch git common dir `name` with its requests already `text`.
    fn queued(name: &str, text: &[u8]) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("symphony-sweep-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(trigger::folder(&dir)).unwrap();
        fs::write(requests(&dir), text).unwrap();
        dir
    }

    /// An append caught mid-line is no request yet: the pass serves the whole lines before it and
    /// stops there, a take that finds no whole line makes no pass and lets the lock go, and once
    /// its writer ends it the line is served as it was meant.
    #[test]
    fn a_torn_last_line_is_left_for_the_pass_after_its_writer_ends_it() {
        let dir = queued("torn", b"[\"tools/a\"]\n[\"tools/cu");
        let pass = take(&dir).unwrap().unwrap();
        assert_eq!(pass.tasks, ["tools/a"]);
        assert!(pass.unread.is_empty(), "{:?}", pass.unread);
        assert!(pass.next().unwrap().is_none(), "no whole line after it");
        assert!(take(&dir).unwrap().is_none(), "nothing whole to serve");
        append(&dir, b"t\"]\n");
        let ended = take(&dir).unwrap().unwrap();
        assert_eq!(ended.tasks, ["tools/cut"]);
        assert!(ended.unread.is_empty(), "{:?}", ended.unread);
        assert!(ended.next().unwrap().is_none());
        fs::remove_dir_all(dir).unwrap();
    }

    /// The writer ends its line and tries the lock while a take that found no whole line still
    /// holds it, so its own try returns at once: once that take lets go it looks again, and serves
    /// the line.
    #[test]
    fn a_line_ended_while_the_lock_was_held_is_served_once_it_is_let_go() {
        let dir = queued("ended", b"[\"tools/cu");
        let pass = take_with(&dir, &|| {
            append(&dir, b"t\"]\n");
            assert!(
                take(&dir).unwrap().is_none(),
                "the writer's try finds it held"
            );
        })
        .unwrap()
        .expect("the ended line is served");
        assert_eq!(pass.tasks, ["tools/cut"]);
        assert!(pass.next().unwrap().is_none());
        fs::remove_dir_all(dir).unwrap();
    }

    /// A line cut inside a character, then completed by the next request, is said as no task list,
    /// never a refusal of every pass after it.
    #[test]
    fn a_line_that_is_no_text_is_held_aside_like_any_line_that_names_no_task_list() {
        let dir = queued("bytes", b"[\"tools/\xc3[\"tools/after\"]\n");
        let pass = request(&dir, &["tools/own"]).unwrap().unwrap();
        assert_eq!(pass.tasks, ["tools/own"]);
        assert_eq!(pass.unread, ["[\"tools/\u{fffd}[\"tools/after\"]"]);
        assert!(pass.next().unwrap().is_none());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn ten_contenders_return_before_release_and_make_exactly_one_more_pass() {
        let dir =
            std::env::temp_dir().join(format!("symphony-sweep-coalesce-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let first = request(&dir, &[]).unwrap().unwrap();
        let (tell, told) = crate::test_channel::channel();
        let threads: Vec<_> = (0..10)
            .map(|n| {
                let common = dir.clone();
                let tell = tell.clone();
                std::thread::spawn(move || {
                    assert!(
                        request(&common, &[&format!("tools/{n}")])
                            .unwrap()
                            .is_none()
                    );
                    tell.send(()).unwrap();
                })
            })
            .collect();
        for _ in 0..10 {
            told.recv_timeout(test_time::backstop(std::time::Duration::from_secs(10)))
                .expect("each contender returns while the first pass still holds the lock");
        }
        for thread in threads {
            thread.join().unwrap();
        }
        let second = first.next().unwrap().unwrap();
        assert_eq!(second.tasks.len(), 10);
        assert!(second.next().unwrap().is_none());
        assert!(
            take(&dir).unwrap().is_none(),
            "completed requests need no pass"
        );
        let third = request(&dir, &[]).unwrap().unwrap();
        assert!(
            third.tasks.is_empty(),
            "completed requests are not read again: {:?}",
            third.tasks
        );
        assert!(third.next().unwrap().is_none());
        fs::remove_dir_all(dir).unwrap();
    }
}
