//! Every write that gives a session a role its beats' tokens count on (`usage`'s SPEND: every
//! role but the orchestrator's) says so on the task's thread in a line the re-read's replay reads
//! (`symphony_board::usage::reread::History`): one case each below, and the writers listed by
//! where they write a role row, found by pattern however it is spelled, so one added without its
//! line here fails.

use super::common::{Fixture, Seed, held_flow, take_edge};
use regex::Regex;
use std::path::Path;
use std::sync::LazyLock;
use symphony_board::NewTask;
use symphony_board::health::{LIVE_SECONDS, RESERVE_SECONDS, STALE_SECONDS};
use symphony_board::usage::reread::History;
use symphony_board::workflow::Host;

/// Each file under `crates/tasks/src` that writes a role row: how it is spelled there
/// ([`SPELLINGS`]), how many times, and the writers, each with the line its case below finds the
/// replay reading.
const WRITERS: &[(&str, &str, usize, &str)] = &[
    (
        "store/mod.rs",
        ADDED,
        2,
        "claim, a hand-over among them: `H claimed it`, `H claimed it, handed over from G (lost)`; \
         reserve, and a launch's, which reserves through it (`launch/mod.rs`, `launch/staff.rs`): \
         `H reserved it`",
    ),
    (
        "store/work/roles.rs",
        ADDED,
        2,
        "take_role as reviewer: `H joined as reviewer`; as orchestrator, and hand_over, the \
         orchestrator's, which no beat counts on",
    ),
    (
        "store/postgres/work.rs",
        INSERTED,
        2,
        "create --for: `created by A for H`; the board's give, the orchestrator's",
    ),
    (
        "store/postgres/workflow.rs",
        INSERTED,
        1,
        "a custom workflow's acquire_role: `H joined as ROLE`",
    ),
    (
        "store/postgres/write.rs",
        INSERTED,
        1,
        "the one write of the `Change::add` set above",
    ),
];

const INSERTED: &str = "INSERT INTO role";
const UPDATED: &str = "UPDATE role";
const ADDED: &str = "Change::add set";

/// Each spelling of a write of a role row: its name in [`WRITERS`], the folder under `src` it can
/// be written in, and its pattern.
///
/// - SQL that inserts into the table or updates it, anywhere, in any case and across line breaks.
/// - A row built in Rust, however it was built (a literal, a default, a clone, a constructor, a
///   macro, a read, a type renamed), where it enters the store's one write of role changes
///   (`store/postgres/write.rs`, `v -> 'add'`): `Change::add` set, by an assignment, by `Option`'s
///   own writes or in a `Change` literal. `Change` is the store's and its fields private, so only
///   `store` and the modules under it can set one.
static SPELLINGS: LazyLock<[(&str, &str, Regex); 3]> = LazyLock::new(|| {
    [
        (INSERTED, "", r"(?i)\binsert\s+into\s+role\b"),
        (UPDATED, "", r"(?i)\bupdate\s+role\b"),
        (
            ADDED,
            "store/",
            r"\.add\s*(?:=[^=]|\.\s*(?:insert|replace|get_or_insert(?:_with)?)\s*\()|\badd\s*:\s*Some\s*\(",
        ),
    ]
    .map(|(name, within, pattern)| (name, within, Regex::new(pattern).unwrap()))
});

/// How many times each spelling ([`SPELLINGS`]) writes a role row in the source `text` of `file`
/// (its path under `src`), those it has, in their order: its inline test modules left out, and a
/// line break in a string literal, a `\` that continues it or an escaped `\n`, `\r` or `\t`, read
/// as the break it is.
fn spelled(file: &str, text: &str) -> Vec<(&'static str, usize)> {
    let text = outside_tests(text)
        .replace("\\\n", "\n")
        .replace("\\n", "\n")
        .replace("\\r", "\n")
        .replace("\\t", "\t");
    (SPELLINGS.iter())
        .filter(|(_, within, _)| file.starts_with(within))
        .map(|(name, _, pattern)| (*name, pattern.find_iter(&text).count()))
        .filter(|(_, n)| *n > 0)
        .collect()
}

/// `text` without its inline test modules: each from its `#[cfg(test)]` to the line that closes
/// it, its `}` at the module's own indentation as rustfmt writes it, whatever follows the brace.
fn outside_tests(text: &str) -> String {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let mut kept = String::with_capacity(text.len());
    let mut at = 0;
    while at < lines.len() {
        match test_module_end(&lines, at) {
            Some(end) => at = end + 1,
            None => {
                kept.push_str(lines[at]);
                at += 1;
            }
        }
    }
    kept
}

/// Where the test module whose `#[cfg(test)]` is `lines[at]` ends, when it is written in place:
/// the line of its closing brace. None for any other line, for a module in a file of its own
/// (`mod tests;`), and for one never closed, which is then read whole.
fn test_module_end(lines: &[&str], at: usize) -> Option<usize> {
    let line = lines[at];
    if line.trim() != "#[cfg(test)]" {
        return None;
    }
    let indent = &line[..line.len() - line.trim_start().len()];
    let mut head = at + 1;
    while lines.get(head)?.trim_start().starts_with("#[") {
        head += 1;
    }
    let opens = lines[head].trim_end();
    if !(opens.split_whitespace().any(|word| word == "mod") && opens.ends_with('{')) {
        return None;
    }
    let close = format!("{indent}}}");
    (head + 1..lines.len()).find(|&end| lines[end].starts_with(&close))
}

/// Each writer of a role row in `src`, as `(file, spelling, count)`: test files and inline test
/// modules left out.
fn writers_in(src: &Path) -> Vec<(String, &'static str, usize)> {
    let mut found = Vec::new();
    let mut folders = vec![src.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap().flatten() {
            let path = entry.path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            if !name.ends_with(".rs") || name == "tests.rs" || name.ends_with("_tests.rs") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            let file = path
                .strip_prefix(src)
                .unwrap()
                .to_string_lossy()
                .into_owned();
            for (spelling, n) in spelled(&file, &text) {
                found.push((file.clone(), spelling, n));
            }
        }
    }
    symphony_board::order::sort_by(&mut found, &|a, b| a.cmp(b));
    found
}

#[test]
fn the_writers_of_a_role_row_are_those_listed_each_with_its_line() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut listed: Vec<(String, &str, usize)> = (WRITERS.iter())
        .map(|(file, needle, n, _)| (file.to_string(), *needle, *n))
        .collect();
    symphony_board::order::sort_by(&mut listed, &|a, b| a.cmp(b));
    assert_eq!(
        writers_in(&src),
        listed,
        "a write of a role row was added or moved: name it in WRITERS with the thread line the \
         re-read's replay reads for it, and give it a case in \
         every_writer_of_a_counted_role_says_it_in_a_line_the_replay_reads"
    );
}

/// The census itself, on a made-up source: each spelling of a write of a role row is found, the
/// first reviewer's probe (`INSERT INTO role(` with no space) and the second's (a row built any
/// other way than a literal, set on `Change::add`) among them; nothing that only looks like one,
/// nor anything in an inline test module, nor a `Change::add` set outside the store.
#[test]
fn the_census_finds_a_role_row_written_however_it_is_spelled() {
    let source = r#"
const TIGHT: &str = "INSERT INTO role(id, slug, handle, role, since)";
const ACROSS: &str = "insert into role
    (id, slug)";
const CONTINUED: &str = "INSERT INTO \
    role (id, slug)";
const ESCAPED: &str = "Insert Into\nRole (id)";
const SET: &str = "UPDATE role SET expires = NULL";
use crate::rows::RoleRow as Grant;
impl RoleRow {
    fn new(slug: &str) -> Self {
        Self { slug: slug.into(), ..Self::default() }
    }
}
fn ways(change: &mut Change, held: &RoleRow, to: &str) {
    let row: RoleRow = Default::default();
    change.add = Some(row);
    let mut row = held.clone();
    row.handle = to.into();
    change.add = Some(row);
    change.add = Some(RoleRow::new("a"));
    change.add = serde_json::from_value(json!({"slug": "a"})).ok();
    change.add = Some(grant!(RoleRow, "a"));
    change.add
        = Some(Grant { slug: "a".into(), ..Grant::default() });
    change.add.replace(held.clone());
    change.add.get_or_insert_with(|| RoleRow::new("b"));
}
fn literal(row: RoleRow) -> Change {
    Change { add: Some(row), ..Change::default() }
}
#[cfg(test)]
#[allow(dead_code)]
mod tests {
    const SQL: &str = "insert into role (id); update role set since = 1";
    fn made(change: &mut Change) {
        change.add = Some(RoleRow { slug: "a".into(), ..RoleRow::default() });
    }
} // mod tests
const SET_CONTINUED: &str = "update\
    role set since = 1";
const LOOKS_LIKE: &str = "INSERT INTO roles (id); INSERT INTO role_seen (id); \
    UPDATE roles SET a = 1; SELECT role FROM role; reinsert into role";
struct Change {
    add: Option<RoleRow>,
}
fn read(change: &Change, row: RoleRow) -> bool {
    let RoleRow { slug, .. } = row;
    change.add == None || change.add.is_some()
}
"#;
    assert_eq!(
        spelled("store/probe.rs", source),
        [(INSERTED, 4), (UPDATED, 2), (ADDED, 9)],
        "{}",
        outside_tests(source)
    );
    assert_eq!(
        spelled("usage/probe.rs", source),
        [(INSERTED, 4), (UPDATED, 2)],
        "a field named add outside the store is none of Change's"
    );
    assert_eq!(
        spelled("store/none.rs", "fn none() {}\n#[cfg(test)]\nmod tests;\n"),
        []
    );
}

/// A test module is left out only where it is written in place and closed: from its
/// `#[cfg(test)]`, past its other attributes, to the brace at its own indentation.
#[test]
fn an_inline_test_module_is_left_out_to_its_closing_brace() {
    let nested = "mod outer {\n    #[cfg(test)]\n    mod tests {\n        x\n    }\n    y\n}\nz\n";
    assert_eq!(outside_tests(nested), "mod outer {\n    y\n}\nz\n");
    let commented = "#[cfg(test)]\nmod tests {\n    x\n} // mod tests\nfn after() {\n    y\n}\n";
    assert_eq!(
        outside_tests(commented),
        "fn after() {\n    y\n}\n",
        "a comment after the brace ends it there"
    );
    for kept in [
        "#[cfg(test)]\nmod tests;\nx\n",
        "#[cfg(test)]\nfn helper() {\n}\n",
        "#[cfg(test)]\nmod tests {\n    never closed\n",
        "x\n#[cfg(test)]",
    ] {
        assert_eq!(outside_tests(kept), kept, "{kept:?}");
    }
}

/// What the replay reads `handle` held on `slug`, from the board's own lines as the re-read reads
/// them: each role, from when, until when.
fn held(f: &Fixture, handle: &str, slug: &str) -> Vec<(String, f64, Option<f64>)> {
    let read = f.store.reread_history(handle, Some(slug)).unwrap();
    (History::of(handle, &read.tasks).held.into_iter())
        .filter(|held| held.slug == slug)
        .map(|held| (held.role, held.from, held.to))
        .collect()
}

/// When `slug`'s thread said `text`, which it must have said once.
fn said(f: &Fixture, slug: &str, text: &str) -> f64 {
    let thread = f.store.thread(slug).unwrap();
    let lines: Vec<f64> = (thread.iter())
        .filter(|m| m.text == text)
        .map(|m| m.ts)
        .collect();
    assert_eq!(
        lines.len(),
        1,
        "{text:?} on {slug}: {:?}",
        thread.iter().map(|m| &m.text).collect::<Vec<_>>()
    );
    lines[0]
}

fn role(role: &str, from: f64, to: Option<f64>) -> (String, f64, Option<f64>) {
    (role.into(), from, to)
}

#[test]
fn every_writer_of_a_counted_role_says_it_in_a_line_the_replay_reads() {
    let f = Fixture::new(Seed::default().task("sim/review", "review"));
    let orch = f.session("orchestrator");
    let new = |slug: &str| {
        f.store.create(&NewTask::new(slug, "Jump", &orch)).unwrap();
    };
    // A claim, and a hand-over from a session lost.
    new("sim/claim");
    let amber = f.session("worker");
    f.advance(1.0);
    f.store.claim("sim/claim", &amber).unwrap();
    let claimed = said(&f, "sim/claim", &format!("{amber} claimed it"));
    assert_eq!(
        held(&f, &amber, "sim/claim"),
        [role("executor", claimed, None)]
    );
    f.advance(LIVE_SECONDS + STALE_SECONDS + 1.0);
    let cobalt = f.session("worker");
    f.store.claim("sim/claim", &cobalt).unwrap();
    let handed = said(
        &f,
        "sim/claim",
        &format!("{cobalt} claimed it, handed over from {amber} (lost)"),
    );
    assert_eq!(
        held(&f, &cobalt, "sim/claim"),
        [role("executor", handed, None)]
    );
    assert_eq!(
        held(&f, &amber, "sim/claim"),
        [role("executor", claimed, Some(handed))]
    );
    // A reservation, as a launch makes it.
    new("sim/reserve");
    let birch = f.session("worker");
    f.advance(1.0);
    f.store
        .reserve("sim/reserve", &birch, RESERVE_SECONDS)
        .unwrap();
    let reserved = said(&f, "sim/reserve", &format!("{birch} reserved it"));
    assert_eq!(
        held(&f, &birch, "sim/reserve"),
        [role("reserved", reserved, None)]
    );
    // A task created for a session, which the creation reserves for it.
    let dune = f.session("worker");
    f.advance(1.0);
    let mut assigned = NewTask::new("sim/for", "Jump", &orch);
    assigned.assignee = Some(dune.clone());
    f.store.create(&assigned).unwrap();
    let created = said(&f, "sim/for", &format!("created by {orch} for {dune}"));
    assert_eq!(
        held(&f, &dune, "sim/for"),
        [role("reserved", created, None)]
    );
    assert_eq!(
        f.store.get("sim/for").unwrap().holders("reserved").len(),
        1,
        "the row the line says"
    );
    // A reviewer's join.
    let elm = f.session("worker");
    f.advance(1.0);
    f.store.take_role("sim/review", &elm, "reviewer").unwrap();
    let joined = said(&f, "sim/review", &format!("{elm} joined as reviewer"));
    assert_eq!(
        held(&f, &elm, "sim/review"),
        [role("reviewer", joined, None)]
    );
    // The orchestrator's role, taken, handed over or given by the board, no beat counts on.
    let gum = f.session("orchestrator");
    f.store
        .take_role("sim/reserve", &gum, "orchestrator")
        .unwrap();
    let hazel = f.session("orchestrator");
    f.store.hand_over("sim/reserve", &gum, &hazel).unwrap();
    let ivy = f.session("orchestrator");
    f.store
        .create(&NewTask::new("sim/given", "Jump", &ivy))
        .unwrap();
    let given = f.store.give_filed("sim/given", &ivy, None).unwrap();
    assert_eq!(
        given.as_deref(),
        Some(ivy.as_str()),
        "filed by an orchestrator, given to it"
    );
    for (handle, slug) in [
        (&gum, "sim/reserve"),
        (&hazel, "sim/reserve"),
        (&given.unwrap(), "sim/given"),
    ] {
        assert_eq!(held(&f, handle, slug), [], "{handle} on {slug}");
    }

    // A custom workflow's edge that acquires a role.
    let f = Fixture::new(Seed::default());
    let orch = f.session("orchestrator");
    f.store
        .activate_workflow(&held_flow(), &Host::local())
        .unwrap();
    f.store
        .create(&NewTask::new("sim/flow", "Jump", &orch))
        .unwrap();
    let fir = f.session("worker");
    f.advance(1.0);
    take_edge(&f.store, "sim/flow", &fir, "claim");
    let acquired = said(&f, "sim/flow", &format!("{fir} joined as executor"));
    assert_eq!(
        held(&f, &fir, "sim/flow"),
        [role("executor", acquired, None)]
    );
}
