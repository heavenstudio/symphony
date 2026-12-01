//! A file's lock, held, and let go explicitly as it drops ([`FileLock`]): the guard every lock of
//! the workspace a taker may be refused by is held by, the board's, the app's and the server's
//! alike. Clippy refuses a lock taken past it (`disallowed-methods` in the workspace's clippy.toml
//! and each crate's copy of it), so a new holder cannot write its own again. Those it does not hold
//! say why where they stand, in an `#[expect]` of their own: the server's reload lease and the
//! board's postgres slots, each handed to a child that keeps it, which an unlock as it drops would
//! free; symphony-build's release record `Lock`, which keeps its file whichever way the take went,
//! to read who holds it, and lets go by name itself; symphony-github's `Locked`, in a crate that
//! links no board; and the holders whose every taker waits for them (blocking, or polling), which a
//! copy a child keeps for a moment delays and never refuses. A test that holds a lock past it says
//! so too: in a crate that links no board, handed to a child, or as the bare lock this replaces.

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
        match FileLock::attempt(file) {
            Ok(held) => Ok(Some(held)),
            Err((_, TryLockError::WouldBlock)) => Ok(None),
            Err((_, TryLockError::Error(problem))) => Err(problem),
        }
    }

    /// `file`'s lock, taken without waiting; or `file` back with why it was not, held by another
    /// ([`TryLockError::WouldBlock`]) or failed: for a taker that tries the same file again until
    /// it is free, or reads from it who holds it.
    ///
    /// # Errors
    ///
    /// `file` and why, when the lock was not taken.
    #[expect(
        clippy::disallowed_methods,
        reason = "the guard's own take, without waiting"
    )]
    pub fn attempt(file: File) -> Result<FileLock, (File, TryLockError)> {
        match file.try_lock() {
            Ok(()) => Ok(FileLock(file)),
            Err(why) => Err((file, why)),
        }
    }

    /// `file`'s lock shared with other shared holders, taken without waiting; or `file` back with
    /// why it was not, held exclusively by another ([`TryLockError::WouldBlock`]) or failed.
    ///
    /// # Errors
    ///
    /// `file` and why, when the lock was not taken.
    #[expect(
        clippy::disallowed_methods,
        reason = "the guard's own shared take, without waiting"
    )]
    pub fn attempt_shared(file: File) -> Result<FileLock, (File, TryLockError)> {
        match file.try_lock_shared() {
            Ok(()) => Ok(FileLock(file)),
            Err(why) => Err((file, why)),
        }
    }

    /// `file`'s lock, waited for while another holds it.
    ///
    /// # Errors
    ///
    /// When the lock cannot be taken.
    #[expect(clippy::disallowed_methods, reason = "the guard's own blocking take")]
    pub fn hold(file: File) -> io::Result<FileLock> {
        file.lock()?;
        Ok(FileLock(file))
    }

    /// `file`'s lock shared with other shared holders, waited for while another holds it
    /// exclusively: for a waiter that lets it go at once, once its holder has.
    ///
    /// # Errors
    ///
    /// When the lock cannot be taken.
    #[expect(
        clippy::disallowed_methods,
        reason = "the guard's own blocking shared take"
    )]
    pub fn hold_shared(file: File) -> io::Result<FileLock> {
        file.lock_shared()?;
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
    use std::fs::{self, File, OpenOptions, TryLockError};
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
            matches!(FileLock::attempt(copy), Err((_, TryLockError::WouldBlock))),
            "the copy took the next one's lock"
        );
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

    /// A refused attempt gives the file back, which takes the lock once its holder lets it go: a
    /// poller's next try, on the file it opened once.
    #[test]
    fn a_refused_attempt_gives_back_the_file_which_takes_the_lock_once_it_is_free() {
        let scratch = Scratch::new("attempt");
        let first = FileLock::attempt(open(&scratch.lock())).unwrap();
        let Err((back, TryLockError::WouldBlock)) = FileLock::attempt(open(&scratch.lock())) else {
            panic!("a second attempt took the lock the first holds, or failed otherwise");
        };
        drop(first);
        let next = FileLock::attempt(back).expect("the file given back took the lock let go");
        assert!(FileLock::try_hold(open(&scratch.lock())).unwrap().is_none());
        drop(next);
        assert!(FileLock::try_hold(open(&scratch.lock())).unwrap().is_some());
    }

    /// Shared holders hold together and refuse an exclusive taker until the last lets go, a copy of
    /// its descriptor kept or not; a shared taker is refused while an exclusive one holds it.
    #[test]
    fn shared_holders_refuse_an_exclusive_one_until_the_last_drops_whatever_copy_lives_on() {
        let scratch = Scratch::new("shared");
        let one = FileLock::attempt_shared(open(&scratch.lock())).unwrap();
        let two =
            FileLock::attempt_shared(open(&scratch.lock())).expect("shared holders hold together");
        let copy = two.file().try_clone().unwrap();
        assert!(FileLock::try_hold(open(&scratch.lock())).unwrap().is_none());
        drop(one);
        assert!(FileLock::try_hold(open(&scratch.lock())).unwrap().is_none());
        drop(two);
        let exclusive = FileLock::try_hold(open(&scratch.lock())).unwrap();
        assert!(
            exclusive.is_some(),
            "the copy kept the dropped shared lock held"
        );
        assert!(matches!(
            FileLock::attempt_shared(open(&scratch.lock())),
            Err((_, TryLockError::WouldBlock))
        ));
        drop(copy);
    }

    /// A shared holder waited for its exclusive holder and holds beside another shared one; let
    /// go, a copy of its descriptor kept or not, it leaves the lock to an exclusive taker.
    #[test]
    fn a_shared_hold_waits_out_an_exclusive_one_and_lets_go_whatever_copy_lives_on() {
        let scratch = Scratch::new("hold-shared");
        let exclusive = FileLock::hold(open(&scratch.lock())).unwrap();
        let waiter = std::thread::spawn({
            let path = scratch.lock();
            move || FileLock::hold_shared(open(&path)).unwrap()
        });
        drop(exclusive);
        let shared = waiter.join().unwrap();
        let beside = FileLock::attempt_shared(open(&scratch.lock()))
            .expect("a shared holder holds beside another");
        let copy = shared.file().try_clone().unwrap();
        assert!(FileLock::try_hold(open(&scratch.lock())).unwrap().is_none());
        drop((shared, beside));
        assert!(
            FileLock::try_hold(open(&scratch.lock())).unwrap().is_some(),
            "the copy kept the dropped shared lock held"
        );
        drop(copy);
    }

    /// A file this process locked itself, wrapped, is let go as the wrap drops, copies and all.
    #[test]
    #[expect(
        clippy::disallowed_methods,
        reason = "a lock taken past the guard before it holds it, as held's callers take theirs"
    )]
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
