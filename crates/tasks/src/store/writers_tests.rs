//! A writer's line: what the opening's read answers, when a line is written again, which writers a
//! migrate leaves behind and the words that name them.

use super::*;
use serde_json::json;

const NOW: f64 = 1_800_000_000.0;
const DAY: f64 = 24.0 * 3600.0;

fn line(program: &str, host: &str, schema: i64, seen: f64) -> Writer {
    Writer {
        program: program.into(),
        path: format!("/work/{program}"),
        host: host.into(),
        schema,
        seen,
    }
}

#[test]
fn the_opening_read_says_the_version_and_whether_the_table_and_the_line_are_there() {
    let kept = json!({"schema": 18, "seen": NOW});
    assert_eq!(
        opened(&[Value::Null, json!([18, kept, 0])]),
        (
            Some(18),
            Line::Held(Some(Kept {
                schema: 18,
                seen: NOW
            })),
            0
        )
    );
    assert_eq!(
        opened(&[Value::Null, json!([18, null, 2])]),
        (Some(18), Line::Held(None), 2)
    );
    assert_eq!(
        opened(&[Value::Null, json!([17, false, 0])]),
        (Some(17), Line::NoTable, 0)
    );
    assert_eq!(
        opened(&[Value::Null, json!([null, false, 0])]),
        (None, Line::NoTable, 0)
    );
    // A line that does not read as one is written again, never taken for a fresh one.
    assert_eq!(
        opened(&[Value::Null, json!([18, {"seen": "yesterday"}, 0])]),
        (Some(18), Line::Held(None), 0)
    );
    // A board's count of additive steps that is missing or not a number is none.
    assert_eq!(
        opened(&[json!([18, null])]),
        (Some(18), Line::Held(None), 0)
    );
    assert_eq!(
        opened(&[json!([18, null, "2"])]),
        (Some(18), Line::Held(None), 0)
    );
    assert_eq!(opened(&[]), (None, Line::NoTable, 0));
}

#[test]
fn a_line_is_written_when_missing_at_another_schema_or_an_hour_old_and_never_without_its_table() {
    let at = |schema, seen| {
        Line::Held(Some(Kept {
            schema,
            seen: NOW - seen,
        }))
    };
    assert!(due(&Line::Held(None), 18, NOW));
    assert!(due(&at(17, 0.0), 18, NOW), "rebuilt since");
    assert!(due(&at(19, 0.0), 18, NOW), "another build at that path");
    assert!(due(&at(18, EVERY), 18, NOW));
    assert!(due(&at(18, EVERY + 1.0), 18, NOW));
    assert!(!due(&at(18, EVERY - 1.0), 18, NOW));
    assert!(!due(&at(18, 0.0), 18, NOW));
    // A line from a clock ahead of this one is fresh to it.
    assert!(!due(&at(18, -60.0), 18, NOW));
    assert!(!due(&Line::NoTable, 18, NOW));
}

#[test]
fn a_migrate_leaves_behind_only_writers_seen_in_the_last_week_behind_its_target_but_itself() {
    let migrate = Program::named("tasks", "/work/tasks");
    let lines = vec![
        line("tasks", "mini", 18, NOW), // the migrate itself, rebuilt since
        line("tasks", "studio", 18, NOW - DAY), // the same path on another host
        line("gate-review", "mini", 18, NOW - 3.0 * DAY),
        line("old-gate", "mini", 17, NOW - RECENT - 1.0), // not seen in the last week
        line("edge", "mini", 18, NOW - RECENT),           // seen a week ago to the second
        line("rebuilt", "mini", 19, NOW),                 // at the target already
        line("ahead", "mini", 20, NOW),                   // ahead of it
    ];
    let behind = behind(lines, 19, NOW, &migrate, "mini");
    let named: Vec<(&str, &str)> = behind
        .iter()
        .map(|w| (w.program.as_str(), w.host.as_str()))
        .collect();
    assert_eq!(
        named,
        [
            ("edge", "mini"),
            ("gate-review", "mini"),
            ("tasks", "studio")
        ]
    );
}

#[test]
fn the_refusal_names_each_writer_behind_its_schema_where_it_is_and_when_it_was_seen() {
    let one = [line("gate-review", "mini", 18, NOW - 3.0 * 3600.0)];
    assert_eq!(
        left_behind("the alpha board", 19, &one, NOW),
        "the alpha board has a writer seen in the last week behind schema 19, the one this \
         migrate moves it to, and each would be refused the board from then on: gate-review at \
         schema 18 (/work/gate-review on mini, last seen 3 h ago). Nothing was moved: rebuild \
         each at schema 19 and run it once, which records it, then `just tasks migrate` again; \
         or `just tasks migrate --leave-behind` moves it now and leaves them refused"
    );
    let two = [
        line("gate-review", "mini", 18, NOW - 120.0),
        line("tasks", "studio", 17, NOW - 30.0),
    ];
    let said = left_behind("this board", 19, &two, NOW);
    assert!(
        said.starts_with("this board has 2 writers seen in the last week behind schema 19"),
        "{said}"
    );
    assert!(
        said.contains(
            ": gate-review at schema 18 (/work/gate-review on mini, last seen 2 min ago); tasks \
             at schema 17 (/work/tasks on studio, last seen 30 s ago). Nothing was moved"
        ),
        "{said}"
    );
}

#[test]
fn a_program_is_named_by_its_file_name_and_this_process_by_its_executable() {
    assert_eq!(
        Program::at(Path::new("/work/alpha/.target/debug/gate-review")),
        Program::named("gate-review", "/work/alpha/.target/debug/gate-review")
    );
    assert_eq!(Program::at(Path::new("/")), Program::named("/", "/"));
    let this = Program::this();
    let exe = std::env::current_exe().unwrap().canonicalize().unwrap();
    assert_eq!(this.path, exe.to_string_lossy());
    assert_eq!(
        this.name,
        exe.file_name().unwrap().to_string_lossy().into_owned()
    );
    assert_eq!(Program::this(), this, "the same each time");
}

/// The path of `release`'s `tasks` on some machine.
fn installed(release: &str) -> String {
    format!("/home/ana/.local/share/symphony/releases/{release}/bin/tasks")
}

#[test]
fn a_program_is_a_releases_by_the_folder_it_is_installed_in_and_no_other_build_is() {
    for release in ["release-2026-12-24", "release-2026-12-24.12"] {
        assert_eq!(release_of(&installed(release)), Some(release));
    }
    for other in [
        "/work/alpha/.target/debug/tasks",
        "/work/releases/release-2026-12-24/tasks",
        "/work/releases/release-2026-12-24/lib/tasks",
        "/work/kept/release-2026-12-24/bin/tasks",
        "/work/releases/nightly/bin/tasks",
        "/work/releases/release-2026-12/bin/tasks",
        "/work/releases/release-2026-12x24/bin/tasks",
        "/work/releases/release-2026-12-2x/bin/tasks",
        "/work/releases/release-2026-12-24.x/bin/tasks",
        "tasks",
    ] {
        assert_eq!(release_of(other), None, "{other}");
    }
}

#[test]
fn a_release_reads_the_newest_that_works_the_board_only_where_it_is_newer() {
    let read = |own: &str, seen: &[&str]| {
        let paths: Vec<String> = seen.iter().map(|release| installed(release)).collect();
        newer(
            &[Value::Null, json!([28, null, 7, paths])],
            &Program::named("tasks", own),
        )
    };
    let own = installed("release-2026-12-22.9");
    let all = [
        "release-2026-12-22.9",
        "release-2026-12-22.10",
        "release-2026-12-22",
        "release-2026-12-21.11",
    ];
    // By number, not by letter.
    assert_eq!(read(&own, &all).as_deref(), Some("release-2026-12-22.10"));
    assert_eq!(
        read(&own, &["release-2027-01-01", "release-2026-12-22.10"]).as_deref(),
        Some("release-2027-01-01")
    );
    assert_eq!(read(&own, &[all[0], all[2], all[3]]), None, "the newest");
    assert_eq!(read(&own, &[]), None);
    assert_eq!(read("/work/.target/debug/tasks", &all), None, "no release");
    // A board without the writer record answers no paths.
    let program = Program::named("tasks", &own);
    assert_eq!(newer(&[json!([17, false, 0])], &program), None);
    // Only a release's own program asks for them.
    assert!(opening_vars(&program, "mini").get("since").is_some());
    let build = Program::named("tasks", "/work/.target/debug/tasks");
    assert!(opening_vars(&build, "mini").get("since").is_none());
}

#[test]
fn a_host_is_behind_by_the_release_it_last_ran_in_the_last_day_and_this_one_never_is() {
    let on = |host: &str, release: &str, ago: f64| Writer {
        path: installed(release),
        ..line("tasks", host, 28, NOW - ago)
    };
    let build = |program: &str, host: &str, ago: f64| line(program, host, 28, NOW - ago);
    let (old, new) = ("release-2026-12-22", "release-2026-12-24");
    let lines = vec![
        on("this-host", old, 0.0),
        on("behind", old, 60.0),
        on("updated", old, 60.0),
        on("updated", new, 30.0),
        on("gone-back", new, 60.0),
        on("gone-back", old, 30.0),
        on("a-day-ago", old, DAY),
        on("quiet", old, DAY + 1.0),
        on("newer", "release-2026-12-24.2", 0.0),
        build("tasks", "a-build", 0.0),
        on("to-a-build", old, 60.0),
        build("tasks", "to-a-build", 30.0),
        build("tasks", "from-a-build", 60.0),
        on("from-a-build", old, 30.0),
        on("with-a-helper", old, 60.0),
        build("symphony-github", "with-a-helper", 30.0),
    ];
    let behind = hosts_behind(lines, new, "this-host", NOW);
    let hosts: Vec<&str> = behind.iter().map(|line| line.host.as_str()).collect();
    assert_eq!(
        hosts,
        [
            "a-day-ago",
            "behind",
            "from-a-build",
            "gone-back",
            "with-a-helper"
        ]
    );
    assert!(
        behind
            .iter()
            .all(|line| release_of(&line.path) == Some(old))
    );
}
