//! A thread of this process as a test's wait looks at it: its [`id`], which the thread says itself,
//! and whether it [waits in the kernel](waiting_in_the_kernel) now, a blocking call's interruptible
//! wait (a lock's take, a read with nothing to read, a channel's receive) told from running. A test
//! that must see a thread blocked in a call before it lets it go has the thread say its id right
//! before the call and waits on this as its condition ([`crate::until_true`]); whatever else the
//! thread waits in from then on is the call. The look is macOS's thread info (`proc_pidinfo`) and
//! Linux's `/proc/self/task/TID/stat`; elsewhere there is none.

#[cfg(test)]
mod tests;

/// `PROC_PIDTHREADID64INFO` (`sys/proc_info.h`), which the libc crate does not name: a thread of a
/// process by its id, as `pthread_threadid_np` gives it.
#[cfg(target_vendor = "apple")]
const PROC_PIDTHREADID64INFO: libc::c_int = 15;

/// The calling thread's id, as [`waiting_in_the_kernel`] takes it: never 0, so a test may keep 0
/// for a thread that has not said its id yet.
#[cfg(target_vendor = "apple")]
pub fn id() -> u64 {
    // SAFETY: pthread_self names the calling thread and cannot fail.
    let me = unsafe { libc::pthread_self() };
    let mut mine = 0u64;
    // SAFETY: mine is writable, and me is this thread, alive while it asks.
    let read = unsafe { libc::pthread_threadid_np(me, &raw mut mine) };
    assert_eq!(read, 0, "the calling thread's id");
    mine
}

/// Whether the thread of this process whose id is `id` waits in the kernel now: its run state is
/// `TH_STATE_WAITING`. An id no thread of this process has waits nowhere.
#[cfg(target_vendor = "apple")]
pub fn waiting_in_the_kernel(id: u64) -> bool {
    // SAFETY: proc_threadinfo is integers and a byte array, for which zero is a value.
    let mut info: libc::proc_threadinfo = unsafe { std::mem::zeroed() };
    let size = libc::c_int::try_from(size_of_val(&info)).expect("its size fits an int");
    // SAFETY: getpid reads this process's id and cannot fail.
    let this = unsafe { libc::getpid() };
    // SAFETY: info is writable for size bytes, the size given, and outlives the call.
    let got = unsafe {
        libc::proc_pidinfo(
            this,
            PROC_PIDTHREADID64INFO,
            id,
            (&raw mut info).cast(),
            size,
        )
    };
    got == size && info.pth_run_state == libc::TH_STATE_WAITING
}

/// The calling thread's id, as [`waiting_in_the_kernel`] takes it (`gettid`): never 0, so a test
/// may keep 0 for a thread that has not said its id yet.
#[cfg(target_os = "linux")]
pub fn id() -> u64 {
    // SAFETY: gettid reads the calling thread's id and cannot fail.
    let mine = unsafe { libc::gettid() };
    u64::try_from(mine).expect("a thread id is positive")
}

/// Whether the thread of this process whose id is `id` waits in the kernel now: its state in
/// `/proc/self/task/ID/stat` is an interruptible sleep. An id no thread of this process has waits
/// nowhere.
#[cfg(target_os = "linux")]
pub fn waiting_in_the_kernel(id: u64) -> bool {
    std::fs::read_to_string(format!("/proc/self/task/{id}/stat")).is_ok_and(|stat| asleep(&stat))
}

/// Whether a stat line says its thread sleeps interruptibly (`S`), as macOS's `TH_STATE_WAITING`
/// does: the state is the first field after the command's last closing parenthesis (`proc(5)`'s
/// third), whatever the command's name holds. An uninterruptible wait (`D`) is left out, as macOS's
/// look leaves out `TH_STATE_UNINTERRUPTIBLE`: a lock's take, a read with nothing to read and a
/// channel's receive each wait interruptibly.
#[cfg(any(target_os = "linux", test))]
fn asleep(stat: &str) -> bool {
    stat.rsplit_once(')')
        .and_then(|(_, after)| after.split_whitespace().next())
        == Some("S")
}
