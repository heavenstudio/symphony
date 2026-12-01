//! A green tip is tagged as the day's release and only that tag reaches the remote; a commit is
//! released once, out of cycle only from the remote's main and past the newest release;
//! `--status` reads and changes nothing.

use std::fs;

use super::{CHECK, DAY, Fixture, NOW, git};

#[test]
fn a_second_release_that_day_is_numbered_and_the_next_day_starts_again() {
    let fixture = Fixture::new();
    let first = git(&fixture.main, &["rev-parse", "HEAD"]);
    // What a hostile configuration would push beside the release: an annotated tag on main's
    // line, a branch of this checkout's, and main moved on here.
    git(
        &fixture.main,
        &["tag", "-a", "wip-experiment", "-m", "not for the remote"],
    );
    git(&fixture.main, &["branch", "stray"]);
    let before = fixture.remote_refs();
    fixture.write("local.txt", "never pushed");
    fixture.commit("a commit of this checkout alone");
    let out = fixture.night(NOW, 0);
    assert!(out.contains("release: verify green (exit 0"), "{out}");
    assert!(
        out.contains("release: green; tagged release-2026-11-12, pushed to origin"),
        "{out}"
    );
    assert_eq!(fixture.remote_tags(), ["release-2026-11-12"]);
    assert_eq!(fixture.tagged("release-2026-11-12"), first);
    let tag = git(
        &fixture.origin,
        &["rev-parse", "refs/tags/release-2026-11-12"],
    );
    assert_eq!(
        fixture.remote_refs(),
        format!("{before}\nrefs/tags/release-2026-11-12 {tag}"),
        "the remote gained the release and nothing else, under a configuration asking for more"
    );
    assert_eq!(
        git(&fixture.origin, &["cat-file", "-t", "release-2026-11-12"]),
        "tag",
        "an annotated tag"
    );
    assert_eq!(
        fixture.message("release-2026-11-12"),
        format!(
            "release-2026-11-12: Symphony main at {}\n\nBoard schema 16.\nPin 1.\n\nGreen: verify.\n\nThe first release.\n",
            &first[..12]
        )
    );

    // The checks ran in a clean checkout of their own outside the repository's folder, which
    // the board's worktree sweep leaves alone.
    let worktree = fixture.worktree();
    assert_eq!(git(&worktree, &["rev-parse", "HEAD"]), first);
    assert_eq!(git(&worktree, &["status", "--porcelain"]), "");
    let listed = git(&fixture.main, &["worktree", "list", "--porcelain"]);
    assert!(
        listed.contains(&format!(
            "worktree {}\nHEAD {first}\ndetached\nlocked",
            worktree.display()
        )),
        "{listed}"
    );

    let runs = fixture.runs();
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0]["kind"], "release");
    assert_eq!(runs[0]["result"], "green");
    assert_eq!(runs[0]["commit"], first.as_str());
    assert_eq!(runs[0]["tag"], "release-2026-11-12");
    assert_eq!(runs[0]["pushed"], true);
    assert_eq!(runs[0]["checks"][0]["name"], "verify");
    assert_eq!(runs[0]["checks"][0]["command"], "test ! -e red");
    assert_eq!(runs[0]["checks"][0]["exit_code"], 0);

    // This checkout's own commit put aside, the next landing is one change on main.
    git(&fixture.main, &["reset", "-q", "--hard", &first]);
    let second = fixture.land("notes.txt", Some("a fix"), "a fix");
    fixture.night(NOW + 3600.0, 0);
    let third = fixture.land(
        "crates/tasks/src/schema.rs",
        Some("pub const VERSION: i64 = 17;\n"),
        "the board's schema 17",
    );
    fixture.night(NOW + DAY, 0);
    assert_eq!(
        fixture.remote_tags(),
        [
            "release-2026-11-12",
            "release-2026-11-12.2",
            "release-2026-11-13"
        ]
    );
    assert_eq!(fixture.tagged("release-2026-11-12.2"), second);
    assert_eq!(fixture.tagged("release-2026-11-13"), third);
    assert_eq!(
        fixture.message("release-2026-11-12.2"),
        format!(
            "release-2026-11-12.2: Symphony main at {}\n\n\
             Board schema 16, unchanged since release-2026-11-12.\n\
             Pin 1, unchanged since release-2026-11-12.\n\n\
             Green: verify.\n\n\
             For a project taking this release (`just symphony-cli release-notes` prints every \
             release's since the project's own):\n\
             Cargo.toml and Cargo.lock:\n\
             - Name this release in each of the project's Symphony dependency lines, `tag = \
             \"release-2026-11-12.2\"`, or `rev = \"{second}\"` where the project pins a commit, \
             and let Cargo.lock follow: a build run with `--locked` refuses until the lock is \
             updated.\n\
             Nothing else changes for a project.\n\n\
             Changes on main since release-2026-11-12 (1):\n{} a fix\n",
            &second[..12],
            git(&fixture.main, &["rev-parse", "--short", &second]),
        )
    );
    let message = fixture.message("release-2026-11-13");
    assert!(
        message.contains(
            "Board schema 17, changed since release-2026-11-12.2 (16 then).\n\
             Pin 1, unchanged since release-2026-11-12.2.\n"
        ),
        "the release before is the day's newest, not its first: {message}"
    );
    assert!(
        message.contains(
            "updated.\nBoard:\n- Board schema 16 to 17. A board is moved only by a build at \
             schema 17: take this release first"
        ) && message.contains("`just tasks migrate --leave-behind`"),
        "what a project does to take it, before the changes: {message}"
    );
    assert!(
        message.contains("\n\nChanges on main since release-2026-11-12.2 (1):\n"),
        "{message}"
    );

    // Nothing landed since: nothing to check, and no tag.
    let out = fixture.night(NOW + DAY + 60.0, 0);
    assert!(
        out.contains("origin/main is release-2026-11-13 already"),
        "{out}"
    );
    assert_eq!(fixture.remote_tags().len(), 3);
    assert_eq!(fixture.runs().last().unwrap()["result"], "unchanged");
}

#[test]
fn a_release_held_back_from_the_remote_is_tagged_here_alone() {
    let fixture = Fixture::new();
    let out = fixture.run(NOW, &["--check", CHECK, "--no-push"], 0);
    assert!(
        out.contains("tagged release-2026-11-12, not pushed"),
        "{out}"
    );
    assert!(fixture.remote_tags().is_empty());
    assert_eq!(git(&fixture.main, &["tag", "-l"]), "release-2026-11-12");
    // The next release counts the one held here.
    fixture.land("notes.txt", Some("more"), "more");
    fixture.night(NOW + 60.0, 0);
    assert_eq!(fixture.remote_tags(), ["release-2026-11-12.2"]);
}

#[test]
fn a_push_the_remote_refuses_keeps_the_tag_here_and_fails_the_run() {
    let fixture = Fixture::new();
    let hook = fixture.origin.join("hooks/pre-receive");
    std::fs::write(&hook, "#!/bin/sh\necho no tags today >&2\nexit 1\n").unwrap();
    std::fs::set_permissions(&hook, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let (code, out, err) = fixture.release_at(NOW, &["--check", CHECK]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains("release: green; tagged release-2026-11-12, not pushed"),
        "{out}"
    );
    assert!(
        err.contains("tagged release-2026-11-12 here, but the push to origin failed"),
        "{err}"
    );
    assert!(err.contains("no tags today"), "the remote's words: {err}");
    assert!(fixture.remote_tags().is_empty());
    assert_eq!(git(&fixture.main, &["tag", "-l"]), "release-2026-11-12");
    let run = fixture.runs().pop().unwrap();
    assert_eq!(
        (
            run["result"].as_str(),
            run["tag"].as_str(),
            run["pushed"].as_bool()
        ),
        (Some("green"), Some("release-2026-11-12"), Some(false)),
        "{run}"
    );
    let status = fixture.run(NOW + 60.0, &["--status"], 0);
    assert!(
        status.contains("; tagged release-2026-11-12, not pushed"),
        "{status}"
    );
    let push = "`git push --no-follow-tags origin \
                refs/tags/release-2026-11-12:refs/tags/release-2026-11-12`";
    assert!(
        status.contains(&format!(
            "not on origin, as the last run to ask found: release-2026-11-12 (tagged here: \
             {push} delivers one)"
        )),
        "{status}"
    );

    // The next night has nothing new, but its release is still not on the remote: it says so,
    // fails, and the board hears of it; --status still says so.
    let (code, out, err) = fixture.release_at(NOW + 120.0, &["--check", CHECK]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        out.contains("origin/main is release-2026-11-12 already"),
        "{out}"
    );
    assert!(
        err.contains(&format!(
            "release-2026-11-12 is tagged here but not on origin: {push} delivers it"
        )),
        "{err}"
    );
    // The refused push filed the run's red; this run adds to it.
    assert!(
        fixture.reds()["tests/release-red-run"].body.contains(push),
        "{:?}",
        fixture.reds()
    );
    assert!(
        out.contains("release: updated tests/release-red-run"),
        "{out}"
    );
    let thread = fixture.thread("tests/release-red-run");
    assert!(thread.last().unwrap().contains(push), "{thread:#?}");
    let status = fixture.run(NOW + 180.0, &["--status"], 0);
    assert!(status.contains("not on origin"), "{status}");

    // Delivered, the next run finds it there: nothing to say, and the red closed.
    std::fs::remove_file(&hook).unwrap();
    git(
        &fixture.main,
        &[
            "push",
            "-q",
            "origin",
            "refs/tags/release-2026-11-12:refs/tags/release-2026-11-12",
        ],
    );
    let out = fixture.night(NOW + 240.0, 0);
    assert!(
        out.contains("release: closed tests/release-red-run"),
        "{out}"
    );
    let status = fixture.run(NOW + 300.0, &["--status"], 0);
    assert!(!status.contains("not on origin"), "{status}");
}

#[test]
fn a_release_only_moves_forward() {
    let fixture = Fixture::new();
    let older = fixture.land("notes.txt", Some("a change"), "a change");
    let newer = fixture.land(
        "crates/tasks/src/schema.rs",
        Some("pub const VERSION: i64 = 17;\n"),
        "the board's schema 17",
    );
    fixture.night(NOW, 0);
    assert_eq!(fixture.tagged("release-2026-11-12"), newer);

    // A commit behind the newest release, out of cycle the next day: refused, nothing tagged.
    let runs = fixture.runs().len();
    let (code, out, err) = fixture.release_at(NOW + DAY, &["--check", CHECK, "--commit", &older]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        err.contains(&format!(
            "{older} ({}) is not a descendant of the newest release release-2026-11-12 ({}): a \
             release only moves forward",
            &older[..12],
            &newer[..12]
        )),
        "{err}"
    );
    assert!(!out.contains("release: verify"), "nothing checked: {out}");
    assert_eq!(fixture.remote_tags(), ["release-2026-11-12"]);
    assert_eq!(fixture.runs().len(), runs, "a refusal records no run");

    // Main moved back on the remote: the run stops, tags nothing, and the board hears of it.
    git(
        &fixture.main,
        &[
            "push",
            "-q",
            "--force",
            "origin",
            &format!("{older}:refs/heads/main"),
        ],
    );
    let (code, out, err) = fixture.release_at(NOW + DAY, &["--check", CHECK]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        err.contains("is not a descendant of the newest release release-2026-11-12"),
        "{err}"
    );
    assert_eq!(fixture.remote_tags(), ["release-2026-11-12"]);
    assert!(fixture.reds().contains_key("tests/release-red-run"));

    // And main back on a release before the newest is no release of the day either.
    git(
        &fixture.main,
        &[
            "push",
            "-q",
            "--force",
            "origin",
            &format!("{newer}:refs/heads/main"),
        ],
    );
    let fix = fixture.land("fix.txt", Some("fixed"), "a fix");
    fixture.night(NOW + DAY, 0);
    assert_eq!(fixture.tagged("release-2026-11-13"), fix);
    git(
        &fixture.main,
        &[
            "push",
            "-q",
            "--force",
            "origin",
            &format!("{newer}:refs/heads/main"),
        ],
    );
    let (code, _, err) = fixture.release_at(NOW + DAY + 60.0, &["--check", CHECK]);
    assert_eq!(code, 1, "{err}");
    assert!(
        err.contains("origin/main is release-2026-11-12 (")
            && err.contains("behind the newest release release-2026-11-13: main went back"),
        "{err}"
    );
}

#[test]
fn a_second_night_resets_the_checkout_and_keeps_only_its_build_folder() {
    let fixture = Fixture::new();
    // Ignored as this repository's own `.gitignore` ignores it.
    fixture.write(".gitignore", "ignored/\n/.target/\n");
    fixture.land("tracked.txt", Some("as committed\n"), "a tracked file");
    fixture.night(NOW, 0);
    let worktree = fixture.worktree();
    for (file, text) in [
        ("tracked.txt", "changed by a check\n"),
        ("stray.txt", "left by a check\n"),
        ("ignored/output", "ignored output\n"),
        ("deep/.target/nested", "not the build folder\n"),
        (".target/debug/kept", "the build\n"),
    ] {
        let path = worktree.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    let next = fixture.land("notes.txt", Some("more"), "more");
    fixture.night(NOW + 60.0, 0);
    assert_eq!(git(&worktree, &["rev-parse", "HEAD"]), next);
    assert_eq!(
        fs::read_to_string(worktree.join("tracked.txt")).unwrap(),
        "as committed\n"
    );
    for gone in ["stray.txt", "ignored", "deep"] {
        assert!(!worktree.join(gone).exists(), "{gone} is gone");
    }
    assert_eq!(
        fs::read_to_string(worktree.join(".target/debug/kept")).unwrap(),
        "the build\n",
        "the build folder stays"
    );
    assert_eq!(
        git(&worktree, &["status", "--porcelain", "--ignored"]),
        "!! .target/"
    );

    // A week of runs later the build folder is cleared before the run builds.
    fixture.land("notes.txt", Some("later"), "later");
    let out = fixture.night(NOW + 8.0 * DAY, 0);
    assert!(
        out.contains(&format!(
            "release: cleared {}, built on for 7 days or more",
            worktree.join(".target").display()
        )),
        "{out}"
    );
    assert!(!worktree.join(".target").exists());
}

#[test]
fn another_remote_and_another_main_line_are_released_from_and_to_alone() {
    let fixture = Fixture::new();
    // A second remote whose main moved on, and a trunk on the first.
    let upstream = fixture.root.join("upstream.git");
    fs::create_dir_all(&upstream).unwrap();
    git(&upstream, &["init", "-q", "--bare", "-b", "main"]);
    git(
        &fixture.main,
        &["remote", "add", "upstream", &upstream.to_string_lossy()],
    );
    let upstream_tip = fixture.commit("on upstream alone");
    git(
        &fixture.main,
        &["push", "-q", "upstream", "HEAD:refs/heads/main"],
    );
    let out = fixture.run(NOW, &["--check", CHECK, "--remote", "upstream"], 0);
    assert!(
        out.contains("release: green; tagged release-2026-11-12, pushed to upstream"),
        "{out}"
    );
    assert_eq!(
        git(&upstream, &["rev-parse", "release-2026-11-12^{commit}"]),
        upstream_tip
    );
    assert!(fixture.remote_tags().is_empty(), "origin took nothing");

    let trunk = fixture.commit("on trunk alone");
    git(
        &fixture.main,
        &["push", "-q", "origin", "HEAD:refs/heads/trunk"],
    );
    let out = fixture.run(NOW + 60.0, &["--check", CHECK, "--branch", "trunk"], 0);
    assert!(out.contains("(origin/trunk at "), "{out}");
    assert_eq!(fixture.remote_tags(), ["release-2026-11-12.2"]);
    assert_eq!(fixture.tagged("release-2026-11-12.2"), trunk);
}

#[test]
fn out_of_cycle_a_commit_of_the_remotes_main_is_released_after_the_same_checks() {
    let fixture = Fixture::new();
    fixture.night(NOW, 0);
    let fix = fixture.land("fix.txt", Some("urgent"), "an urgent fix");
    let later = fixture.land("red", Some("planted"), "a red change after it");

    let out = fixture.run(NOW + 3600.0, &["--check", CHECK, "--commit", &fix], 0);
    assert!(
        out.contains(&format!("release: out-of-cycle of {}", &fix[..12])),
        "{out}"
    );
    assert_eq!(fixture.tagged("release-2026-11-12.2"), fix);
    assert_eq!(
        git(&fixture.worktree(), &["rev-parse", "HEAD"]),
        fix,
        "checked there"
    );
    assert_eq!(fixture.runs().last().unwrap()["kind"], "out-of-cycle");

    // Red: no tag.
    let (code, out, _) = fixture.release_at(NOW + 7200.0, &["--check", CHECK, "--commit", &later]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("release: red: verify; no release"), "{out}");
    assert_eq!(fixture.remote_tags().len(), 2);

    // A commit the remote's main does not hold: refused before anything runs.
    fixture.write("local.txt", "never pushed");
    let local = fixture.commit("a commit of this checkout alone");
    let runs = fixture.runs().len();
    let (code, _, err) = fixture.release_at(NOW + 7300.0, &["--check", CHECK, "--commit", &local]);
    assert_eq!(code, 1, "{err}");
    assert!(
        err.contains(&format!("({}) is not on origin/main", &local[..12])),
        "{err}"
    );
    let (code, _, err) =
        fixture.release_at(NOW + 7300.0, &["--check", CHECK, "--commit", "no-such-rev"]);
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("no-such-rev names no commit"), "{err}");

    // A commit released already is not released again.
    let (code, _, err) = fixture.release_at(NOW + 7400.0, &["--check", CHECK, "--commit", &fix]);
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("is release-2026-11-12.2 already"), "{err}");
    assert_eq!(fixture.runs().len(), runs, "a refusal records no run");
    assert_eq!(fixture.remote_tags().len(), 2);
}

#[test]
fn the_status_reads_the_record_and_the_tags_and_changes_nothing() {
    let fixture = Fixture::new();
    let out = fixture.run(NOW, &["--status"], 0);
    assert_eq!(
        out,
        format!(
            "newest release: none yet\nlast run: none yet\nlast green: none recorded\n\
             release candidate: off ([releases] candidate_reruns or candidate_hours is 0): a red \
             run holds none\n\
             landings: 0 on origin/main since the line's start: no release and no run on record, \
             so the count takes the whole line\n\
             next run: after 20 more landings (0 of 20), or the scheduled run\n\
             last publish: none recorded\n\
             last refresh: none recorded\n\
             schema updates: none recorded\n\
             machine: no release is installed in {}: a project's build is the machine's server\n",
            fixture.root.join("machine").display()
        )
    );
    fixture.night(NOW, 0);
    let green = fixture.land("notes.txt", Some("n"), "n");
    fixture.night(NOW + 3600.0, 0);
    fixture.land("red", Some("planted"), "a red change");
    fixture.night(NOW + 2.0 * 3600.0, 1);

    // The fixture's folder holds the checkout, its git common dir, the run's checkout, the remote
    // and the machine folder.
    let before = Fixture::files(&fixture.root);
    let out = fixture.run(NOW + 5.0 * 3600.0, &["--status"], 0);
    assert!(
        Fixture::files(&fixture.root) == before,
        "--status wrote nothing: not here, in the run's checkout, on the remote or in the machine folder"
    );
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(
        lines[0],
        format!("newest release: release-2026-11-12.2 ({})", &green[..12])
    );
    assert!(
        lines[1].starts_with("last run: red, 2026-11-12 12:00 (3 h ago), on "),
        "{out}"
    );
    assert!(
        lines[1].contains("; red: verify (exit 1); red tasks: tests/release-red-verify"),
        "{out}"
    );
    assert_eq!(
        lines[2],
        format!(
            "last green: 2026-11-12 11:00 (4 h ago), on {}",
            &green[..12]
        )
    );
    // The count starts again from the red run, which checked the tip, as from a release. The last
    // publication is the last green release's, which publishes nothing while the project says not.
    let red = fixture.runs().pop().unwrap();
    let published = format!(
        "last publish: of release-2026-11-12.2 by the run {}, 2026-11-12 11:00 (4 h ago)",
        fixture.runs()[1]["id"].as_str().unwrap()
    );
    // Last, the machine's server: none of the runs installs a release in the fixture's folder.
    let machine = format!(
        "machine: no release is installed in {}: a project's build is the machine's server",
        fixture.root.join("machine").display()
    );
    assert_eq!(
        lines[3..],
        [
            "release candidate: off ([releases] candidate_reruns or candidate_hours is 0): a red \
             run holds none",
            format!(
                "landings: 0 on origin/main since the run {} on {} (red)",
                red["id"].as_str().unwrap(),
                &red["commit"].as_str().unwrap()[..12]
            )
            .as_str(),
            "next run: after 20 more landings (0 of 20), or the scheduled run",
            published.as_str(),
            "  not published: [releases] publish is off",
            "last refresh: none recorded",
            "schema updates: none recorded",
            machine.as_str(),
        ]
    );
    let late = fixture.run(NOW + 2.0 * DAY, &["--status"], 0);
    assert!(
        late.contains("(overdue: the release run runs once a day)"),
        "{late}"
    );
}

#[test]
fn the_tests_clock_never_pushes_a_release_off_this_machine() {
    let fixture = Fixture::new();
    // A remote that fetches from a folder here but pushes elsewhere.
    let far = "https://example.invalid/symphony.git";
    git(
        &fixture.main,
        &["remote", "set-url", "--push", "origin", far],
    );
    let future = NOW + 400.0 * DAY;
    let head = git(&fixture.main, &["rev-parse", "HEAD"]);
    for args in [
        &["--check", CHECK][..],
        &["--check", CHECK, "--commit", head.as_str()][..],
    ] {
        let (code, out, err) = fixture.release_at(future, args);
        assert_eq!(code, 2, "{args:?}: {out}{err}");
        assert!(
            err.contains(&format!(
                "SYMPHONY_RELEASE_NOW is the tests' clock: a run on it pushes only to a remote \
                 that is a folder on this machine, and origin pushes to {far}; add --no-push"
            )),
            "{args:?}: {err}"
        );
    }
    assert_eq!(
        git(&fixture.main, &["tag", "-l"]),
        "",
        "no release named for that day"
    );
    assert!(fixture.remote_tags().is_empty());
    assert!(!fixture.records().join("runs").exists(), "nothing ran");

    // Kept here, a release may be named for any day: nothing leaves this machine.
    let out = fixture.run(future, &["--check", CHECK, "--no-push"], 0);
    assert!(
        out.contains("release: green; tagged release-2027-12-17, not pushed"),
        "{out}"
    );
    assert!(fixture.remote_tags().is_empty());
}

#[test]
fn what_a_landing_says_of_a_release_already_cut_is_in_the_next_releases_message() {
    let fixture = Fixture::new();
    fixture.night(NOW, 0);
    fixture.land(
        "notes.txt",
        Some("said late"),
        "Say it\n\nConsumer-Note: release-2026-11-12 once: run it\nConsumer-Note: tools: a new one",
    );
    fixture.night(NOW + 3600.0, 0);
    let message = fixture.message("release-2026-11-12.2");
    assert!(
        message.contains(
            "updated.\nTools:\n- a new one\nSaid with this release of an earlier one, for a \
             project already at or past it:\n- Of release-2026-11-12, Run once: run it\n\nChanges \
             on main since release-2026-11-12 (1):\n"
        ),
        "{message}"
    );
}
