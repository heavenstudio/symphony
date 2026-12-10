//! What the regenerator decides of its own task without a repository or a board: its needs,
//! [`assessed`] from the record and the paths its commit changes, and what the reading of its
//! tests at the commit makes of the round ([`untested`]). Its write, refused for any other task,
//! is `crate::store::work::needs`'s; a round on a scratch repository is
//! `tests/sweep/land_delivery/generated.rs`'s.

use super::*;
use crate::cli::machine_work::recorded::{Phase, Record, Step};

const TIP: &str = "3b1875dd162f0febfbd13231d10c5c4d5241d8fb";
const HEAD: &str = "c1572f65fc62c563209c5e47c886c11194c9df46";
const SLUG: &str = "generated/outputs-at-3b1875dd162f-c1572f6";

/// The project's one generator, the client distribution, a folder of outputs.
fn client() -> Generator {
    Generator {
        name: "the client distribution".into(),
        outputs: "apps/symphony-server/client/public/".into(),
        command: vec!["just".into(), "client-check".into()],
        when_changed: false,
    }
}

/// A generator whose output is one file.
fn manifest() -> Generator {
    Generator {
        name: "the manifest".into(),
        outputs: "gen/manifest.json".into(),
        command: vec!["sh".into(), "-c".into(), "true".into()],
        when_changed: true,
    }
}

/// The regenerator's record of what it made of `TIP` as `HEAD`, delivered as `SLUG`.
fn made() -> Pending {
    Pending {
        slug: SLUG.into(),
        tip: TIP.into(),
        head: HEAD.into(),
        made: vec![Made {
            generator: client().name,
            key: Some("4f2c".into()),
        }],
    }
}

fn paths(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_string()).collect()
}

#[test]
fn a_commit_of_the_outputs_alone_needs_tests_alone_with_its_reason() {
    let changed = paths(&[
        "apps/symphony-server/client/public/index.html",
        "apps/symphony-server/client/public/assets/task-9f84.js",
        "apps/symphony-server/client/public/builds.json",
    ]);
    let why = assessed(&made(), SLUG, HEAD, &changed, &[client()]).unwrap();
    assert_eq!(
        why,
        "tests: the regenerator's commit of apps/symphony-server/client/public/ alone, made of \
         3b1875d, its generators made again there for this task and changing nothing; review and \
         pictures left out: a commit of a generator's outputs alone, checked by the regenerator, \
         not read"
    );
}

#[test]
fn each_generator_whose_outputs_it_changes_is_named_and_one_it_leaves_is_not() {
    let both = [client(), manifest()];
    let changed = paths(&[
        "gen/manifest.json",
        "apps/symphony-server/client/public/index.html",
    ]);
    let why = assessed(&made(), SLUG, HEAD, &changed, &both).unwrap();
    assert!(
        why.contains("commit of apps/symphony-server/client/public/ and gen/manifest.json alone"),
        "{why}"
    );
    let one = assessed(&made(), SLUG, HEAD, &paths(&["gen/manifest.json"]), &both).unwrap();
    assert!(one.contains("commit of gen/manifest.json alone"), "{one}");
}

#[test]
fn the_outputs_and_one_other_file_keep_the_catalogues_defaults() {
    let changed = paths(&[
        "apps/symphony-server/client/public/index.html",
        "apps/symphony-web/shell/shell.ts",
    ]);
    assert_eq!(assessed(&made(), SLUG, HEAD, &changed, &[client()]), None);
}

#[test]
fn a_path_that_only_starts_like_an_output_is_none_of_it() {
    // A folder's outputs own what is under it; a file's own the file alone.
    for changed in [
        "apps/symphony-server/client/publicity.txt",
        "gen/manifest.json.bak",
        "apps/symphony-server/client/public",
    ] {
        let changed = paths(&[changed]);
        let generators = [client(), manifest()];
        assert_eq!(
            assessed(&made(), SLUG, HEAD, &changed, &generators),
            None,
            "{changed:?}"
        );
        assert_eq!(stray(&changed, &generators), Some(changed[0].as_str()));
    }
}

#[test]
fn a_task_the_record_does_not_name_is_never_the_regenerators_even_on_the_outputs_alone() {
    // A hand-made task whose branch changes the distribution alone: no assessment of the
    // regenerator's, so its needs are an assessor's and the catalogue's defaults (`review`); the
    // land refuses it anyway, as a branch that changes the generators' outputs.
    let changed = paths(&["apps/symphony-server/client/public/index.html"]);
    assert_eq!(
        assessed(
            &made(),
            "app/hand-built-client",
            HEAD,
            &changed,
            &[client()]
        ),
        None
    );
}

#[test]
fn another_head_than_the_commit_made_is_not_assessed() {
    // A commit pushed on the regenerator's branch after it, whatever it changes.
    let changed = paths(&["apps/symphony-server/client/public/index.html"]);
    let later = "9e1b6a0c4d8f2e7a1b3c5d7e9f0a2b4c6d8e0f1a";
    assert_eq!(assessed(&made(), SLUG, later, &changed, &[client()]), None);
}

#[test]
fn a_commit_that_changes_nothing_is_not_assessed() {
    assert_eq!(assessed(&made(), SLUG, HEAD, &[], &[client()]), None);
    assert_eq!(stray(&[], &[client()]), None);
}

#[test]
fn stray_names_the_first_path_outside_every_generators_outputs() {
    let changed = paths(&[
        "gen/manifest.json",
        "README.md",
        "apps/symphony-server/client/public/index.html",
        "docs/x.md",
    ]);
    assert_eq!(stray(&changed, &[client(), manifest()]), Some("README.md"));
    assert_eq!(stray(&changed[..1], &[client(), manifest()]), None);
    assert_eq!(stray(&changed[..1], &[client()]), Some("gen/manifest.json"));
}

/// Where the generators were made again in [`untested`]'s lines.
const AT: &str = "the commit made of main at 3b1875d";

/// A reading of the task's tests at the commit made: met, else not, saying `detail`.
fn reading(met: bool, detail: &str) -> Reading {
    Reading {
        met,
        detail: detail.into(),
        ..Reading::default()
    }
}

#[test]
fn a_green_test_at_the_commit_passes_whether_or_not_every_recorder_ended() {
    let green = reading(true, "Tests are green at c1572f6");
    assert_eq!(untested(&green, &[], true, SLUG, AT), Ok(None));
    // Another of the task's recorders still writing its end takes nothing from a green one read.
    assert_eq!(untested(&green, &[], false, SLUG, AT), Ok(None));
}

#[test]
fn no_green_test_once_every_recorder_ended_is_red() {
    let none = reading(false, "No build or test recorded for it at c1572f6");
    assert_eq!(
        untested(&none, &[], true, SLUG, AT),
        Ok(Some(format!(
            "the generators made again at {AT} recorded no green test of {SLUG} there (No build \
             or test recorded for it at c1572f6): its tests would never stand, and nothing was \
             filed"
        )))
    );
}

#[test]
fn no_green_test_while_a_recorder_had_not_written_its_end_stops_the_round_and_is_never_red() {
    let running = reading(false, "`just client-check` is still running at c1572f6");
    assert_eq!(
        untested(&running, &[], false, SLUG, AT),
        Err(format!(
            "the generators made again at {AT} recorded no green test of {SLUG} there (`just \
             client-check` is still running at c1572f6; a recorder of it had not written its \
             end): nothing was filed, and the next round makes it again"
        ))
    );
}

#[test]
fn a_finished_red_read_while_a_recorder_had_not_written_its_end_is_red_as_ever() {
    let red = reading(false, "`just client-check` red at c1572f6: exit 1");
    let reds = [("just client-check".to_string(), "exit 1".to_string())];
    let line = Ok(Some(format!(
        "the generators made again at {AT} recorded no green test of {SLUG} there (`just \
         client-check` red at c1572f6: exit 1): its tests would never stand, and nothing was \
         filed"
    )));
    // No recorder still writing could put a green run in its place: the red it is once each ended.
    assert_eq!(untested(&red, &reds, false, SLUG, AT), line);
    assert_eq!(untested(&red, &reds, true, SLUG, AT), line);
}

/// A run of `label` for `SLUG` at `HEAD` as the recorder keeps it, begun at `id` thousand seconds:
/// finished with `exit`, or still going where there is none.
fn run(id: u8, label: &str, phase: Phase, exit: Option<i32>) -> Record {
    let started = 1000.0 * f64::from(id);
    Record {
        version: 1,
        operation_id: format!("{id:032x}"),
        parent_id: None,
        phase,
        label: label.into(),
        state: exit.map_or(Step::Running, |_| Step::Finished),
        handle: None,
        task: Some(SLUG.into()),
        checkout: "/regenerate".into(),
        branch: None,
        commit: Some(HEAD.into()),
        machine_id: None,
        host: "host".into(),
        pid: 10,
        child_pid: Some(11),
        queued_at: started - 5.0,
        started_at: Some(started),
        ended_at: exit.map(|_| started + 60.0),
        beat_at: started,
        exit_code: exit,
        signal: None,
        reason: String::new(),
        run: None,
        reading: None,
        invocation: None,
    }
}

/// What [`untested`] makes of `runs`, read as [`Regenerator::tested`] reads them, while a recorder
/// of the task's had not written its end.
fn unended(runs: &[Record]) -> Result<Option<String>, String> {
    let ours = |task: &str| task == SLUG;
    let reading = read::tests(runs, HEAD, ours);
    untested(&reading, &read::reds(runs, HEAD, ours), false, SLUG, AT)
}

#[test]
fn a_round_whose_recorder_had_not_ended_is_red_only_on_a_commands_newest_run() {
    let check = "just client-check";
    let red = |detail: &str| {
        Ok(Some(format!(
            "the generators made again at {AT} recorded no green test of {SLUG} there \
             ({detail}): its tests would never stand, and nothing was filed"
        )))
    };
    // The check red, then made again and still going: its newest run is no red, and may be green.
    let again = [
        run(1, check, Phase::Test, Some(1)),
        run(2, check, Phase::Test, None),
    ];
    assert_eq!(
        unended(&again),
        Err(format!(
            "the generators made again at {AT} recorded no green test of {SLUG} there (`just \
             client-check` still going at c1572f6; a recorder of it had not written its end): \
             nothing was filed, and the next round makes it again"
        ))
    );
    // One begun before the red and still going leaves the red its command's newest run.
    let before = [
        run(1, check, Phase::Test, None),
        run(2, check, Phase::Test, Some(1)),
    ];
    assert_eq!(
        unended(&before),
        red("`just client-check` red at c1572f6: exit 1")
    );
    // A red build beside a check still going is red: nothing of the check's takes its place.
    let beside = [
        run(1, "just symphony-ui-dist", Phase::Build, Some(2)),
        run(2, check, Phase::Test, None),
    ];
    assert_eq!(
        unended(&beside),
        red("`just symphony-ui-dist` red at c1572f6: exit 2")
    );
}
