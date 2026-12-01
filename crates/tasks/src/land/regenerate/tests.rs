//! What the regenerator decides of its own task's needs without a repository or a board:
//! [`assessed`] from the record and the paths its commit changes. Its write, refused for any other
//! task, is `crate::store::work::needs`'s; a round on a scratch repository is
//! `tests/sweep/land_delivery/generated.rs`'s.

use super::*;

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
