//! What a worktree or a build folder holds on disk, as `du` counts it: every file's allocated
//! blocks, a file with several links once, no link followed. A copy-on-write clone counts in full,
//! as `du` counts it, so removing one may give the disk back less than it says; `df` says what the
//! disk holds.
//!
//! One walk reads a folder once: a worktree's measure also says what each of the folders marked
//! inside it holds ([`measure`]), so a dry run reads a build folder once, for its worktree's row
//! and for its clear. The worktrees of a dry run are measured [`AT_ONCE`] at a time ([`each`]).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// A gigabyte, a megabyte and a kilobyte, as the board's disk warning counts them (10^9 bytes).
const UNITS: [(f64, &str); 3] = [(1e9, "GB"), (1e6, "MB"), (1e3, "KB")];

/// How many measures [`each`] walks at once. A walk waits on the file system's records, not the
/// CPU, which one walk leaves idle. On 24 worktrees of 94k entries in all, four walks at once took
/// a quarter of the time one at a time did, and eight no less, at twice the CPU of four.
pub const AT_ONCE: usize = 4;

/// A file's identity, so one with several links counts once: its device and inode.
type Identity = (u64, u64);

/// What a folder holds on disk, and what each folder marked inside it holds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Measure {
    /// All it holds ([`bytes`]).
    pub bytes: u64,
    /// Each mark the walk reached, with what it holds, counted as [`bytes`] would count it alone: a
    /// file with several links once within it, whether or not the walk met another of its names
    /// outside. A mark the walk never reached (no such path, or one behind a link) is not here.
    pub within: BTreeMap<PathBuf, u64>,
}

/// The bytes `path` holds on disk, a folder with all it holds; 0 when nothing there can be read.
/// What cannot be read inside (a folder the user may not list) is left out, never an error.
pub fn bytes(path: &Path) -> u64 {
    measure(path, &[]).bytes
}

/// What `path` holds ([`bytes`]), and what each of `marks` below it holds, in one walk: each path
/// under `path` is read once. A mark is named as the walk reaches it, `path` joined with each name
/// below it.
pub fn measure(path: &Path, marks: &[PathBuf]) -> Measure {
    let mut walk = Walk {
        marks: BTreeMap::new(),
        seen: BTreeSet::new(),
        total: 0,
        within: marks.iter().map(|_| None).collect(),
        open: Vec::new(),
    };
    let places = marks.iter().enumerate();
    (walk.marks).extend(places.map(|(n, mark)| (mark.as_path(), n)));
    walk.visit(path);
    let mut within = BTreeMap::new();
    within.extend(
        (marks.iter().zip(walk.within))
            .filter_map(|(mark, reached)| reached.map(|(bytes, _)| (mark.clone(), bytes))),
    );
    Measure {
        bytes: walk.total,
        within,
    }
}

/// Each of `paths` measured with its marks by `measure`, [`AT_ONCE`] at a time, by its path. A
/// walk that panics panics here, as it would have alone.
pub fn each<F>(paths: &[(PathBuf, Vec<PathBuf>)], measure: &F) -> BTreeMap<PathBuf, Measure>
where
    F: Fn(&Path, &[PathBuf]) -> Measure + Sync + ?Sized,
{
    let next = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        let walkers: Vec<_> = (0..AT_ONCE.min(paths.len()))
            .map(|_| {
                scope.spawn(|| {
                    let mut done = Vec::new();
                    while let Some((path, marks)) = paths.get(next.fetch_add(1, Ordering::Relaxed))
                    {
                        done.push((path.clone(), measure(path, marks)));
                    }
                    done
                })
            })
            .collect();
        let mut measured = BTreeMap::new();
        for walker in walkers {
            measured.extend(
                walker
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic)),
            );
        }
        measured
    })
}

/// One walk of a folder: its total, and each mark's, each with the files of several links it
/// counted already.
struct Walk<'m> {
    marks: BTreeMap<&'m Path, usize>,
    seen: BTreeSet<Identity>,
    total: u64,
    /// Each mark once reached: what it holds so far, and the files of several links counted in it.
    within: Vec<Option<(u64, BTreeSet<Identity>)>>,
    /// The marks the walk is inside now, by their place in `within`.
    open: Vec<usize>,
}

impl Walk<'_> {
    fn visit(&mut self, path: &Path) {
        let Ok(meta) = fs::symlink_metadata(path) else {
            return;
        };
        let mark = self.marks.get(path).copied();
        if let Some(n) = mark {
            self.within[n].get_or_insert_with(Default::default);
            self.open.push(n);
        }
        // A file with other links counts once, wherever its other names are (the `rs-bin` hard
        // links): once in the whole, and once in each mark it is under.
        let linked = (!meta.is_dir() && meta.nlink() > 1).then(|| (meta.dev(), meta.ino()));
        let new = |seen: &mut BTreeSet<Identity>| linked.is_none_or(|id| seen.insert(id));
        let blocks = meta.blocks().saturating_mul(512);
        if new(&mut self.seen) {
            self.total = self.total.saturating_add(blocks);
        }
        for &n in &self.open {
            if let Some((held, seen)) = &mut self.within[n]
                && new(seen)
            {
                *held = held.saturating_add(blocks);
            }
        }
        if meta.is_dir()
            && let Ok(entries) = fs::read_dir(path)
        {
            for entry in entries.flatten() {
                self.visit(&entry.path());
            }
        }
        if mark.is_some() {
            self.open.pop();
        }
    }
}

/// `bytes` said in the largest unit it reaches, one decimal: `12.3 GB`, `4.0 MB`, `512 B`.
pub fn shown(bytes: u64) -> String {
    #[expect(
        clippy::cast_precision_loss,
        reason = "a size is said to one decimal of its unit"
    )]
    let value = bytes as f64;
    UNITS.iter().find(|(unit, _)| value >= *unit).map_or_else(
        || format!("{bytes} B"),
        |(unit, name)| format!("{:.1} {name}", value / unit),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;
    use std::sync::Mutex;

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("symphony-sweep-size-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_size_is_said_in_the_largest_unit_it_reaches() {
        assert_eq!(shown(0), "0 B");
        assert_eq!(shown(999), "999 B");
        assert_eq!(shown(1000), "1.0 KB");
        assert_eq!(shown(4_000_000), "4.0 MB");
        assert_eq!(shown(12_345_000_000), "12.3 GB");
        assert_eq!(shown(2_000_000_000_000), "2000.0 GB");
    }

    #[test]
    fn a_folder_counts_what_it_holds_a_hard_link_once_and_no_link_followed() {
        let dir = scratch("walk");
        let tree = dir.join("tree");
        fs::create_dir_all(tree.join("deep/deeper")).unwrap();
        fs::write(tree.join("deep/deeper/a"), vec![7u8; 64 * 1024]).unwrap();
        let one = bytes(&tree.join("deep/deeper/a"));
        assert!(one >= 64 * 1024, "{one}");
        let alone = bytes(&tree);
        assert!(alone >= one, "{alone} {one}");
        // A second name for the same file adds nothing; a link to a big folder outside adds only
        // the link itself.
        fs::hard_link(tree.join("deep/deeper/a"), tree.join("b")).unwrap();
        let outside = dir.join("outside");
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("big"), vec![1u8; 512 * 1024]).unwrap();
        symlink(&outside, tree.join("link")).unwrap();
        let linked = bytes(&tree);
        assert!(linked < alone + 64 * 1024, "{linked} {alone}");
        assert_eq!(bytes(&dir.join("missing")), 0);
        fs::remove_dir_all(&dir).unwrap();
    }

    /// A worktree with a build folder, a second one beside it, a file of two names (one inside a
    /// mark, one outside), and a link out to a folder that is a mark only through the link.
    fn worktree(dir: &Path) -> PathBuf {
        let tree = dir.join("tree");
        fs::create_dir_all(tree.join(".target/debug/deps")).unwrap();
        fs::create_dir_all(tree.join("symphony/.target/release")).unwrap();
        fs::create_dir_all(tree.join("sim")).unwrap();
        fs::write(
            tree.join(".target/debug/deps/lib.rlib"),
            vec![1u8; 96 * 1024],
        )
        .unwrap();
        fs::write(
            tree.join("symphony/.target/release/bin"),
            vec![2u8; 32 * 1024],
        )
        .unwrap();
        fs::write(tree.join("sim/world.gd"), vec![3u8; 16 * 1024]).unwrap();
        // The same file under the mark and outside it: the whole counts it once, the mark too.
        fs::hard_link(
            tree.join(".target/debug/deps/lib.rlib"),
            tree.join("sim/lib.rlib"),
        )
        .unwrap();
        // Two names inside one mark: it counts the file once.
        fs::hard_link(
            tree.join(".target/debug/deps/lib.rlib"),
            tree.join(".target/debug/lib.rlib"),
        )
        .unwrap();
        let outside = dir.join("outside");
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("big"), vec![4u8; 256 * 1024]).unwrap();
        symlink(&outside, tree.join("linked")).unwrap();
        tree
    }

    #[test]
    fn one_walk_says_the_whole_and_each_mark_as_a_walk_of_each_alone_would() {
        let dir = scratch("marks");
        let tree = worktree(&dir);
        let cargo = tree.join(".target");
        let nested = tree.join("symphony/.target");
        let file = tree.join("sim/world.gd");
        let behind_a_link = tree.join("linked/big");
        let missing = tree.join("build");
        let marks = [
            cargo.clone(),
            nested.clone(),
            file.clone(),
            behind_a_link.clone(),
            missing.clone(),
        ];
        let measured = measure(&tree, &marks);
        assert_eq!(measured.bytes, bytes(&tree));
        assert_eq!(
            measured.within,
            BTreeMap::from([
                (cargo.clone(), bytes(&cargo)),
                (nested.clone(), bytes(&nested)),
                (file.clone(), bytes(&file)),
            ]),
            "a mark behind a link, or not there, is not reached"
        );
        assert!(bytes(&cargo) >= 96 * 1024 && bytes(&cargo) < 2 * 96 * 1024);
        // A mark inside another counts within both.
        let deps = cargo.join("debug/deps");
        let inner = measure(&tree, &[cargo.clone(), deps.clone()]);
        assert_eq!(inner.within[&cargo], bytes(&cargo));
        assert_eq!(inner.within[&deps], bytes(&deps));
        // The root itself may be a mark, and a measure of what is not there is nothing.
        let whole = measure(&tree, std::slice::from_ref(&tree));
        assert_eq!(whole.within[&tree], whole.bytes);
        assert_eq!(measure(&missing, &marks), Measure::default());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn each_measures_every_path_once_at_most_at_once_at_a_time_and_says_each_by_its_path() {
        let dir = scratch("each");
        let paths: Vec<(PathBuf, Vec<PathBuf>)> = (0..AT_ONCE * 2 + 3)
            .map(|n| {
                let tree = dir.join(format!("wt-{n}"));
                fs::create_dir_all(tree.join(".target")).unwrap();
                fs::write(tree.join(".target/out"), vec![1u8; (n + 1) * 4096]).unwrap();
                (tree.clone(), vec![tree.join(".target")])
            })
            .collect();
        let calls = Mutex::new(BTreeMap::<PathBuf, usize>::new());
        let running = AtomicUsize::new(0);
        let most = AtomicUsize::new(0);
        let started = AtomicUsize::new(0);
        let measured = each(&paths, &|path: &Path, marks: &[PathBuf]| {
            let now = running.fetch_add(1, Ordering::SeqCst) + 1;
            most.fetch_max(now, Ordering::SeqCst);
            *calls.lock().unwrap().entry(path.to_path_buf()).or_default() += 1;
            // The first walks wait for one another: all of them run at once, or this stalls.
            if started.fetch_add(1, Ordering::SeqCst) < AT_ONCE {
                test_time::until_true(
                    "the first walks all running at once",
                    test_time::backstop(std::time::Duration::from_secs(10)),
                    || most.load(Ordering::SeqCst) >= AT_ONCE,
                )
                .unwrap();
            }
            let measured = measure(path, marks);
            running.fetch_sub(1, Ordering::SeqCst);
            measured
        });
        assert_eq!(measured.len(), paths.len());
        for (path, marks) in &paths {
            assert_eq!(measured[path], measure(path, marks), "{}", path.display());
        }
        assert!(
            calls.into_inner().unwrap().values().all(|&n| n == 1),
            "each path is measured once"
        );
        assert_eq!(most.load(Ordering::SeqCst), AT_ONCE, "never more at once");
        assert!(each(&[], &measure).is_empty());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    #[should_panic(expected = "a walk that panics")]
    fn a_walk_that_panics_panics_the_measure() {
        let paths = vec![(PathBuf::from("/nowhere"), Vec::new())];
        each(&paths, &|_: &Path, _: &[PathBuf]| -> Measure {
            panic!("a walk that panics")
        });
    }
}
