//! A file's lock, held, and let go explicitly as it drops ([`FileLock`]): the one guard every
//! `flock` of the workspace is held by, the board's, the app's and the server's alike.

use std::fs::{File, TryLockError};
use std::io;

/// A file lock released explicitly before its descriptor closes. A `flock` belongs to the open
/// file, not to one descriptor, and a child any thread of the process starts holds a copy of every
/// descriptor from its fork until its exec closes it: closing this process's copy alone would leave
/// the lock held by that child for that moment, and the next taker refused. An unlock releases it
/// for every copy. One that fails is let go by the close that follows, once the last copy closes.
///
/// A lock handed to a child that must keep it is held by no `FileLock`: its drop would let the
/// child's go too.
#[derive(Debug)]
pub struct FileLock(pub(crate) File);

impl FileLock {
    /// `file`, whose lock this process has taken, let go explicitly once what this answers drops.
    pub fn held(file: File) -> FileLock {
        FileLock(file)
    }

    /// `file`'s lock, taken without waiting: none while another holds it.
    ///
    /// # Errors
    ///
    /// When the attempt fails otherwise.
    pub fn try_hold(file: File) -> io::Result<Option<FileLock>> {
        match file.try_lock() {
            Ok(()) => Ok(Some(FileLock(file))),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(problem)) => Err(problem),
        }
    }

    /// `file`'s lock, waited for while another holds it.
    ///
    /// # Errors
    ///
    /// When the lock cannot be taken.
    pub fn hold(file: File) -> io::Result<FileLock> {
        file.lock()?;
        Ok(FileLock(file))
    }

    /// The file whose lock it holds.
    pub fn file(&self) -> &File {
        &self.0
    }
}

impl Drop for FileLock {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

#[cfg(test)]
mod tests {
    use super::FileLock;
    use std::fs::{self, File, OpenOptions};
    use std::path::{Path, PathBuf};

    /// A folder of its own under the temporary one, for test `name`, gone as it drops.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Scratch {
            let dir = std::env::temp_dir()
                .join(format!("symphony-file-lock-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Scratch(dir)
        }

        fn lock(&self) -> PathBuf {
            self.0.join("lock")
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// `path`, opened by a descriptor of its own, as another taker opens it.
    fn open(path: &Path) -> File {
        OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)
            .unwrap()
    }

    /// The holder this guard is for: a copy of the lock's descriptor kept past its drop, which a
    /// child another thread forked keeps until its exec. A clone of the file is that copy: one open
    /// file, two descriptors. The next taker takes it, and a third is refused while it holds it.
    #[test]
    fn a_dropped_lock_is_free_whatever_copy_of_its_descriptor_lives_on() {
        let scratch = Scratch::new("copy");
        let first = FileLock::try_hold(open(&scratch.lock())).unwrap().unwrap();
        let copy = first.file().try_clone().unwrap();
        drop(first);
        let next = FileLock::try_hold(open(&scratch.lock())).unwrap();
        assert!(next.is_some(), "the copy kept the dropped lock held");
        assert!(
            FileLock::try_hold(open(&scratch.lock())).unwrap().is_none(),
            "a third took the lock the next one holds"
        );
        assert!(
            copy.try_lock().is_err(),
            "the copy took the next one's lock"
        );
        drop(copy);
    }

    /// A lock taken by another is refused without waiting, and taken once that one lets it go.
    #[test]
    fn a_held_lock_refuses_another_until_it_drops() {
        let scratch = Scratch::new("refuse");
        let first = FileLock::hold(open(&scratch.lock())).unwrap();
        assert!(FileLock::try_hold(open(&scratch.lock())).unwrap().is_none());
        drop(first);
        assert!(FileLock::try_hold(open(&scratch.lock())).unwrap().is_some());
    }

    /// A file this process locked itself, wrapped, is let go as the wrap drops, copies and all.
    #[test]
    fn a_lock_taken_before_it_is_held_is_let_go_as_it_drops() {
        let scratch = Scratch::new("held");
        let file = open(&scratch.lock());
        file.lock().unwrap();
        let copy = file.try_clone().unwrap();
        let held = FileLock::held(file);
        assert!(FileLock::try_hold(open(&scratch.lock())).unwrap().is_none());
        drop(held);
        assert!(FileLock::try_hold(open(&scratch.lock())).unwrap().is_some());
        drop(copy);
    }
}
