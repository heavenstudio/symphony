//! The slots on files of a test's own folder, locked as a server's start locks them, with no
//! server: taken lowest first, waited for on the locks, waited for another backstop while they
//! change hands, with one thread and one descriptor a slot however many, and refused at one in
//! which none did, naming their holders, held by a child they are handed to; and the room the
//! machine's segments leave, read from what `ipcs` says.

use super::*;
use std::cell::RefCell;

/// A wait that only a stall reaches.
const STALL: Duration = Duration::from_secs(120);

/// A folder of the test `name`'s own under the temporary folder, removed when it goes.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let path = std::env::temp_dir().join(format!("slots-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        Folder(path)
    }

    fn slots(&self, count: usize) -> Slots {
        Slots::at(&self.0, count).backstop(STALL)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn quiet(_: &str) {}

#[test]
fn slots_are_taken_lowest_first_each_naming_its_holder_and_a_let_go_one_is_taken_again() {
    let folder = Folder::new("lowest");
    let slots = folder.slots(3);
    let first = slots.take(quiet).unwrap();
    let second = slots.take(quiet).unwrap();
    assert_eq!((first.index(), second.index()), (0, 1));
    let mode = fs::metadata(&folder.0).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o700, "the folder is this user's alone");
    assert_eq!(
        fs::read_to_string(folder.0.join("slot-1")).unwrap(),
        format!("{}\n", std::process::id()),
        "a slot's file names its holder"
    );
    drop(first);
    assert_eq!(slots.take(quiet).unwrap().index(), 0, "let go, taken again");
    assert!(
        !folder.0.join("slot-2").exists(),
        "a slot never taken is never made"
    );
}

#[test]
fn a_start_with_every_slot_held_says_so_once_and_takes_the_first_let_go() {
    let folder = Folder::new("waits");
    let slots = folder.slots(2);
    let held = [slots.take(quiet).unwrap(), slots.take(quiet).unwrap()];
    let (said, heard) = crate::test_channel::channel();
    let waiting = slots.clone();
    let third = std::thread::spawn(move || {
        waiting.take(move |line| {
            let _ = said.send(line.to_string());
        })
    });
    let told = heard.recv_timeout(STALL).expect("the start says it waits");
    assert!(
        told.starts_with(&format!(
            "· 2 of the machine's slots for scratch boards' servers are held ({}), and its shared \
             memory has room for ",
            folder.0.display()
        )) && told.ends_with(": this start waits for one to come free"),
        "{told}"
    );
    let [first, second] = held;
    drop(second);
    let taken = third.join().unwrap().unwrap();
    assert_eq!(taken.index(), 1, "the one let go");
    assert!(heard.try_recv().is_err(), "said once");
    drop(first);
}

#[test]
fn a_wait_past_its_backstop_is_refused_naming_each_slot_and_the_pid_that_holds_it() {
    let folder = Folder::new("backstop");
    let held = folder.slots(1).take(quiet).unwrap();
    let lines = RefCell::new(Vec::new());
    let refused = folder
        .slots(1)
        .backstop(Duration::from_millis(100))
        .take(|line| lines.borrow_mut().push(line.to_string()))
        .err()
        .expect("no slot came free");
    let ServerError::NotUp(said) = refused else {
        panic!("{refused:?}");
    };
    assert!(
        said.starts_with(
            "no slot for a scratch board's server came free or changed hands in the 0.1 s this \
             start last waited for one (load average "
        ),
        "{said}"
    );
    let (_, holders) = said
        .split_once("they are held by slot 0 for ")
        .expect(&said);
    let (age, rest) = holders.split_once(" s by pid ").expect(&said);
    assert!(age.parse::<u64>().is_ok(), "how long it has held: {said}");
    assert_eq!(
        rest,
        format!(
            "{}. Nothing was started: run it again once one of them has ended",
            std::process::id()
        )
    );
    assert_eq!(lines.borrow().len(), 1, "the wait said, and no other");
    drop(held);
    assert_eq!(folder.slots(1).take(quiet).unwrap().index(), 0);
}

#[test]
fn a_start_that_loses_a_slot_let_go_to_another_waits_another_backstop_and_takes_it_once_free() {
    let folder = Folder::new("hands");
    let slots = folder.slots(1);
    let holder = RefCell::new(Some(slots.take(quiet).unwrap()));
    let lines = RefCell::new(Vec::new());
    // The wait's lines come before each backstop it waits: before the first, its holder lets go
    // and another start takes it, naming itself, and before the second that one lets go.
    let taken = slots
        .clone()
        .backstop(Duration::from_millis(100))
        .take(|line| {
            let mut holder = holder.borrow_mut();
            drop(holder.take());
            if lines.borrow().is_empty() {
                let rival = slots.take(quiet).unwrap();
                rival.said(1);
                *holder = Some(rival);
            }
            lines.borrow_mut().push(line.to_string());
        })
        .expect("it waits on while the slot changes hands");
    assert_eq!(taken.index(), 0);
    let lines = lines.into_inner();
    assert!(
        lines[0].ends_with(": this start waits for one to come free"),
        "{lines:?}"
    );
    assert_eq!(
        lines[1..],
        [
            "· 1 of the 1 slots this start waits on changed hands in the 0.1 s it waited, none to \
          it: it waits another 0.1 s"
        ]
    );
}

/// Slot `index` in `folder`, taken by another start that names `pid`: waited for by a wait of its
/// own, which ends with the grant, as the wait under test may hold it a moment as it lets it go.
fn taken_by_another(folder: &Path, index: usize, pid: i64) -> Slot {
    let file = open(&folder.join(format!("{SLOT}{index}"))).unwrap();
    let slot = Slot(
        Waits::new()
            .first(vec![(index, file)], Instant::now() + STALL)
            .unwrap()
            .expect("the slot is let go"),
    );
    slot.said(pid);
    slot
}

/// How many of this process's descriptors are open on the slots' files in `folder`.
fn open_on(folder: &Path) -> usize {
    let folder = fs::canonicalize(folder).unwrap();
    let descriptors: Vec<libc::c_int> = fs::read_dir("/dev/fd")
        .unwrap()
        .filter_map(|entry| entry.ok()?.file_name().to_str()?.parse().ok())
        .collect();
    descriptors
        .into_iter()
        .filter_map(path_of)
        .filter(|path| {
            path.parent() == Some(&folder)
                && path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with(SLOT))
        })
        .count()
}

/// The path of the file `descriptor` is open on, none where it is not (closed meanwhile).
#[cfg(target_os = "macos")]
fn path_of(descriptor: libc::c_int) -> Option<PathBuf> {
    use std::os::unix::ffi::OsStringExt as _;
    let mut path = vec![0_u8; usize::try_from(libc::PATH_MAX).unwrap()];
    // SAFETY: F_GETPATH writes at most PATH_MAX bytes, a NUL among them, into `path`, and fails on a
    // descriptor that is not open.
    if unsafe { libc::fcntl(descriptor, libc::F_GETPATH, path.as_mut_ptr()) } == -1 {
        return None;
    }
    path.truncate(path.iter().position(|&byte| byte == 0)?);
    Some(PathBuf::from(std::ffi::OsString::from_vec(path)))
}

#[cfg(not(target_os = "macos"))]
fn path_of(descriptor: libc::c_int) -> Option<PathBuf> {
    fs::read_link(format!("/proc/self/fd/{descriptor}")).ok()
}

#[test]
fn a_wait_of_many_rounds_waits_on_each_slot_with_one_thread_whatever_the_round() {
    const ROUNDS: usize = 6;
    let folder = Folder::new("rounds");
    let slots = folder.slots(2);
    // Slot 0 is never let go; slot 1 changes hands before each backstop the wait waits, to a
    // holder naming a pid of its own, but the last, so the wait is refused once that passes.
    let kept = slots.take(quiet).unwrap();
    let holder = RefCell::new(Some(slots.take(quiet).unwrap()));
    let rounds = RefCell::new(Vec::new());
    let refused = slots
        .clone()
        .backstop(Duration::from_millis(100))
        .take(|line| {
            let mut rounds = rounds.borrow_mut();
            rounds.push((open_on(&folder.0), line.to_string()));
            if rounds.len() < ROUNDS {
                let mut holder = holder.borrow_mut();
                drop(holder.take());
                let pid = i64::from(i32::MAX) - i64::try_from(rounds.len()).unwrap();
                *holder = Some(taken_by_another(&folder.0, 1, pid));
            }
        })
        .err()
        .expect("it waits on while slot 1 changes hands, and no longer once it did not");
    assert!(
        refused.to_string().starts_with(
            "no slot for a scratch board's server came free or changed hands in the 0.1 s"
        ),
        "{refused}"
    );
    let (open, lines): (Vec<usize>, Vec<String>) = rounds.into_inner().into_iter().unzip();
    assert!(
        lines[0].ends_with(": this start waits for one to come free"),
        "{lines:?}"
    );
    assert_eq!(
        lines[1..],
        ["· 1 of the 2 slots this start waits on changed hands in the 0.1 s it waited, none to \
             it: it waits another 0.1 s"; ROUNDS - 1],
    );
    assert_eq!(
        open[0], 4,
        "before it waits: the two slots' holders, and the two files the start read them by"
    );
    assert_eq!(
        open[1..],
        [6; ROUNDS - 1],
        "and from then on one thread waiting on each slot, whatever the round"
    );
    assert_eq!(
        open_on(&folder.0),
        4,
        "once it was refused: the two slots' holders, and the one thread it left waiting on each"
    );
    drop((kept, holder));
}

#[cfg(target_os = "macos")]
#[test]
fn a_round_fails_only_once_every_lock_it_waits_on_failed() {
    // macOS's flock refuses a pipe.
    let unlockable = || File::from(OwnedFd::from(crate::sys::pipe().unwrap().0));
    let folder = Folder::new("failed");
    let held = folder.slots(1).take(quiet).unwrap();
    let file = open(&folder.0.join("slot-0")).unwrap();
    let mut waits = Waits::new();
    assert!(
        waits
            .first(
                vec![(0, file), (1, unlockable())],
                Instant::now() + Duration::from_millis(100)
            )
            .unwrap()
            .is_none(),
        "a lock that failed is no answer while another is waited on"
    );
    let failed = Waits::new()
        .first(
            vec![(0, unlockable()), (1, unlockable())],
            Instant::now() + STALL,
        )
        .err()
        .expect("every lock failed");
    assert_eq!(failed.raw_os_error(), Some(libc::ENOTSUP), "{failed}");
    drop(held);
}

#[test]
fn a_slot_has_changed_hands_when_free_named_anew_or_its_live_holder_ended_and_not_otherwise() {
    let then = SystemTime::now();
    let later = Some(then + Duration::from_secs(1));
    let at = |index, pid, alive, since| Holder {
        index,
        pid,
        alive,
        since,
    };
    let live = at(0, Some(7), true, Some(then));
    let ended = at(1, Some(8), false, Some(then));
    let unnamed = at(2, None, false, Some(then));
    let before = [live.clone(), ended.clone(), unnamed.clone()];
    assert_eq!(
        moved(&before, &before),
        0,
        "the same holders, their files untouched"
    );
    let stalled = [ended.clone(), unnamed.clone()];
    assert_eq!(
        moved(&stalled, &stalled),
        0,
        "one that ended before, or never named itself, holds as a stall does"
    );
    for (now, why) in [
        (vec![ended.clone(), unnamed.clone()], "free now"),
        (
            vec![
                at(0, Some(9), true, Some(then)),
                ended.clone(),
                unnamed.clone(),
            ],
            "another pid",
        ),
        (
            vec![at(0, Some(7), true, later), ended.clone(), unnamed.clone()],
            "written again",
        ),
        (
            vec![
                at(0, Some(7), false, Some(then)),
                ended.clone(),
                unnamed.clone(),
            ],
            "its pid ended",
        ),
        (
            vec![live.clone(), ended.clone(), at(2, Some(9), true, later)],
            "named since",
        ),
    ] {
        assert_eq!(moved(&before, &now), 1, "{why}");
    }
    assert_eq!(
        moved(
            std::slice::from_ref(&live),
            &[
                at(0, Some(7), true, Some(then)),
                at(3, Some(9), true, later)
            ]
        ),
        0,
        "a slot it did not wait on is not counted"
    );
    assert_eq!(moved(&before, &[]), 3, "all free");
}

#[test]
fn a_holder_that_ended_or_names_none_is_said_so() {
    let folder = Folder::new("holders");
    let slots = folder.slots(2);
    let room = Room::of(2, None, None, &[]);
    let now = SystemTime::now();
    let ended = Holder::new(
        0,
        Some(i64::from(i32::MAX)),
        Some(now - Duration::from_secs(3 * 3600)),
    );
    let unnamed = Holder::new(1, None, None);
    assert!(!ended.alive && !unnamed.alive);
    let said = slots.stalled(&[ended, unnamed], &room);
    assert!(
        said.contains(&format!(
            "they are held by slot 0 for 3 h by pid {}, which has ended, slot 1 by a holder that \
             names none.",
            i32::MAX
        )),
        "{said}"
    );
    assert!(
        said.contains("room for 2 (its segments in use unread)"),
        "{said}"
    );
    let ahead = Holder::new(2, Some(1), Some(now + Duration::from_secs(60)));
    assert_eq!(
        ahead.said(now),
        "slot 2 by pid 1",
        "a file dated ahead of the clock says no age"
    );
}

#[test]
fn a_handed_slot_is_held_by_the_child_alone_until_it_ends() {
    let folder = Folder::new("handed");
    let slot = folder.slots(1).take(quiet).unwrap();
    let passed = slot.descriptor().unwrap();
    assert!(passed.as_raw_fd() >= HANDED_FROM, "{passed:?}");
    let (input, writer) = crate::sys::pipe().unwrap();
    let mut child = command("/bin/sh");
    child
        .args(["-c", "read -r line || exit 0"])
        .stdin(input)
        .pass_fd(passed.as_raw_fd());
    let mut child = child.spawn().unwrap();
    let handed = slot.handed();
    drop(passed);
    // A pid no process can have, so the line it is named in never depends on the machine.
    let server = i64::from(i32::MAX);
    handed.serving(server);
    drop(handed);
    let refused = folder
        .slots(1)
        .backstop(Duration::from_millis(100))
        .take(quiet)
        .err()
        .expect("the child holds it");
    assert!(
        refused
            .to_string()
            .contains(&format!(" by pid {server}, which has ended.")),
        "the file names the server it was handed to, and its end is no change of hands: {refused}"
    );
    drop(writer);
    assert!(child.wait().unwrap().success());
    assert_eq!(
        folder.slots(1).take(quiet).unwrap().index(),
        0,
        "let go with the child"
    );
}

#[test]
fn a_folder_another_could_reach_is_refused_and_a_folder_with_no_parent_cannot_be_made() {
    let folder = Folder::new("open");
    fs::create_dir(&folder.0).unwrap();
    fs::set_permissions(&folder.0, fs::Permissions::from_mode(0o755)).unwrap();
    let refused = folder.slots(1).take(quiet).err().expect("refused");
    assert!(
        refused
            .to_string()
            .ends_with("is there and is not a folder this user alone reads: a scratch board's server takes its slot nowhere else"),
        "{refused}"
    );
    let orphan = Slots::at(&folder.0.join("gone/slots"), 1);
    assert!(
        orphan
            .take(quiet)
            .err()
            .expect("no parent")
            .to_string()
            .starts_with("could not make "),
    );
}

#[test]
fn only_the_first_count_slots_are_counted_and_zero_is_one() {
    let folder = Folder::new("count");
    assert_eq!(Slots::at(&folder.0, 0).count(), 1);
    let slots = folder.slots(1);
    fs::create_dir(&folder.0).unwrap();
    fs::set_permissions(&folder.0, fs::Permissions::from_mode(0o700)).unwrap();
    for name in ["slot-7", "slot-x", "taking", "other"] {
        fs::write(folder.0.join(name), "").unwrap();
    }
    assert_eq!(slots.there().unwrap(), BTreeSet::new());
    let _taken = slots.take(quiet).unwrap();
    assert_eq!(slots.there().unwrap(), BTreeSet::from([0]));
    assert_eq!(slots.folder(), folder.0);
}

#[test]
fn the_machines_slots_are_half_its_limit_in_a_folder_of_this_users_under_tmp() {
    let machine = Slots::machine();
    // SAFETY: geteuid reads nothing of ours.
    let user = unsafe { libc::geteuid() };
    assert_eq!(
        machine.folder(),
        Path::new(&format!("/tmp/symphony-pg-slots-{user}"))
    );
    assert_eq!(machine.count(), share(limit()));
    assert_eq!(machine.backstop, BACKSTOP);
    assert!(limit().is_some(), "this machine says its limit");
    assert_eq!(share(Some(32)), 16);
    assert_eq!(share(Some(4096)), 2048);
    assert_eq!(share(Some(1)), 1, "one at least");
    assert_eq!(share(None), UNREAD);
}

#[test]
fn the_room_is_the_count_or_what_the_segments_others_hold_leave() {
    let room = Room::of(16, Some(32), Some(&[1, 2, 3, 10, 11][..]), &[10, 11, 12]);
    assert_eq!(room.cap, 16, "3 held by others leave 29");
    assert_eq!(
        room.said(16),
        "16 (at most 16; 3 of its 32 segments are held by servers that hold no slot)"
    );
    let leaked: Vec<i64> = (100..120).collect();
    let room = Room::of(16, Some(32), Some(&leaked[..]), &[]);
    assert_eq!(room.cap, 12, "20 leaked leave 12");
    let full: Vec<i64> = (100..140).collect();
    let room = Room::of(16, Some(32), Some(&full[..]), &[]);
    assert_eq!(room.cap, 0, "none, never fewer");
    assert_eq!(
        room.none(Path::new("/tmp/slots")),
        "the machine's shared memory has no room for a scratch board's server: 40 of its 32 \
         segments are held by servers that hold no slot (/tmp/slots), and none holds one to wait \
         for (`ipcs -m` lists them). Nothing was started"
    );
    for (limit, creators) in [(None, Some(&full[..])), (Some(32), None), (None, None)] {
        assert_eq!(
            Room::of(16, limit, creators, &[]),
            Room {
                cap: 16,
                others: None
            }
        );
    }
}

#[test]
fn the_creators_are_read_from_ipcs_on_macos_and_on_linux() {
    let macos = "IPC status from <running system> as of Tue Nov 24 15:52:41 -03 2026\n\
                 T     ID     KEY        MODE       OWNER    GROUP  CPID  LPID\n\
                 Shared Memory:\n\
                 m 227737600 0x853d1ded --rw-------  stefano    staff  56107  56107\n\
                 m 562692102 0x9381229f --rw-------  stefano    staff  37354      0\n\n";
    assert_eq!(creators(macos), [56107, 37354]);
    let linux = "\n------ Shared Memory Creator/Last-op PIDs --------\n\
                 shmid      owner      cpid       lpid      \n\
                 32768      postgres   1234       5678      \n\
                 65537      1001       2345       0         \n";
    assert_eq!(creators(linux), [1234, 2345]);
    assert_eq!(
        creators("m x 0x1 --rw------- o g 12 13\nm 1 0x1 --rw------- o g x 13\n"),
        Vec::<i64>::new()
    );
}

#[test]
fn this_machines_segments_are_read() {
    assert!(segments().is_some(), "ipcs runs here");
}

#[test]
fn a_start_whose_folder_lock_stays_held_past_the_backstop_is_refused_saying_so() {
    let folder = Folder::new("taking");
    let slots = folder.slots(1);
    drop(slots.take(quiet).unwrap());
    let other = File::open(folder.0.join(TAKING)).unwrap();
    other.lock().unwrap();
    let refused = slots
        .clone()
        .backstop(Duration::from_millis(100))
        .take(quiet)
        .err()
        .expect("the folder's lock is held");
    assert!(
        refused.to_string().starts_with(&format!(
            "{} was held for the 0.1 s this start waited for it, by another start counting the \
             slots",
            folder.0.join(TAKING).display()
        )),
        "{refused}"
    );
    other.unlock().unwrap();
    assert_eq!(slots.take(quiet).unwrap().index(), 0);
}
