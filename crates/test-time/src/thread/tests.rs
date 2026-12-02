use super::*;
use crate::{backstop, until_true};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::time::Duration;

/// A thread that says its id right before it receives on a channel nothing has been sent on is
/// seen waiting in the kernel, and returns what is sent once it is: its receive was the wait.
#[test]
fn a_thread_blocked_in_a_receive_is_seen_waiting_in_the_kernel_until_it_is_let_go() {
    let (send, receive) = mpsc::channel::<u32>();
    let said = Arc::new(AtomicU64::new(0));
    let receiver = std::thread::spawn({
        let said = Arc::clone(&said);
        move || {
            said.store(id(), Ordering::SeqCst);
            receive.recv().unwrap()
        }
    });
    until_true(
        "the receiver waits in its receive",
        backstop(Duration::from_secs(10)),
        || {
            let said = said.load(Ordering::SeqCst);
            said != 0 && waiting_in_the_kernel(said)
        },
    )
    .unwrap_or_else(|stall| panic!("{stall}"));
    assert!(!receiver.is_finished(), "the receiver returned unsent");
    send.send(7).unwrap();
    assert_eq!(receiver.join().unwrap(), 7);
}

/// A thread looking at itself is running, not waiting: the look tells a running thread from a
/// waiting one, and is not true of every thread.
#[test]
fn a_thread_looking_at_itself_is_not_waiting() {
    assert!(!waiting_in_the_kernel(id()));
}

/// Each thread has an id of its own, never 0, which a test keeps for a thread not yet said.
#[test]
fn each_thread_says_an_id_of_its_own_never_0() {
    let mine = id();
    let other = std::thread::spawn(id).join().unwrap();
    assert_ne!(mine, 0);
    assert_ne!(other, 0);
    assert_ne!(mine, other);
}

/// An id no thread of this process has waits nowhere: the look fails closed.
#[test]
fn an_id_no_thread_has_waits_nowhere() {
    assert!(!waiting_in_the_kernel(u64::MAX));
}

/// A stat line's state is read after the command's last parenthesis, whatever the command's name
/// holds: an interruptible sleep (`S`) is waiting; running (`R`), an uninterruptible wait (`D`), a
/// line with no state and a malformed one are not.
#[test]
fn a_stat_lines_state_is_read_after_its_commands_last_parenthesis() {
    assert!(asleep("10 (sh) S 1 10 10 0"));
    assert!(asleep("10 (a) R (b) S 1 10"), "the command's own R read");
    assert!(!asleep("10 (a) S (b) R 1 10"), "the command's own S read");
    assert!(!asleep("10 (sh) R 1 10 10 0"));
    assert!(!asleep("10 (sh) D 1 10 10 0"));
    assert!(!asleep("10 (sh)"));
    assert!(!asleep("S"));
    assert!(!asleep(""));
}
