use super::*;
use crate::test_tree::Tree;

fn vectors(pages: &[(String, String)]) -> Result<Vec<Vec<f32>>, String> {
    Ok((0..pages.len())
        .map(|i| {
            let mut row = vec![0.0; model::DIMENSIONS];
            row[i % model::DIMENSIONS] = 1.0;
            row
        })
        .collect())
}

fn unused(_: &[(String, String)]) -> Result<Vec<Vec<f32>>, String> {
    panic!("unexpected embedding request")
}

#[test]
fn inserts_updates_removes_and_reuses_vectors_for_renames_and_duplicates() {
    let tree = Tree::new();
    let root = tree.root.canonicalize().unwrap();
    tree.write("docs/A.md", "# Alpha\nA capability.");
    tree.write("docs/B.md", "# Beta\nA separate capability.");
    let first = update(&root, "test-model", vectors).unwrap();
    assert_eq!((first.index.documents.len(), first.embedded), (2, 2));
    assert!(!update(&root, "test-model", unused).unwrap().changed);
    fs::rename(root.join("docs/B.md"), root.join("docs/Renamed.md")).unwrap();
    tree.write("docs/C.md", "# Alpha\nA capability.");
    let moved = update(&root, "test-model", unused).unwrap();
    assert_eq!(
        (moved.embedded, moved.removed, moved.index.documents.len()),
        (0, 1, 3)
    );
    tree.write("docs/A.md", "# Alpha\nEdited.");
    fs::remove_file(root.join("docs/C.md")).unwrap();
    let edited = update(&root, "test-model", |input| {
        assert_eq!(input, &[("Alpha".into(), "# Alpha\nEdited.".into())]);
        vectors(input)
    })
    .unwrap();
    assert_eq!((edited.embedded, edited.removed), (1, 1));
    assert_eq!(
        edited.index.documents["docs/A.md"],
        "c42b4c17f9ec66192e4a15d3640742a31fba8e56be947555c198217ec674e688"
    );
    assert_eq!(update(&root, "new-model", vectors).unwrap().embedded, 2);
    fs::remove_dir_all(root.join("docs")).unwrap();
    let empty = update(&root, "new-model", unused).unwrap();
    assert_eq!(
        (
            empty.removed,
            empty.index.topics.len(),
            empty.index.similar.len()
        ),
        (2, 0, 0)
    );
}

#[test]
fn failed_refresh_preserves_published_pair_and_retries() {
    let tree = Tree::new();
    let root = tree.root.canonicalize().unwrap();
    tree.write("docs/example.md", "# Source\n");
    update(&root, "model", vectors).unwrap();
    let dir = root.join("artifacts/document-graph");
    let before = || {
        (
            fs::read(dir.join("index.json")).unwrap(),
            fs::read(dir.join("vectors.json")).unwrap(),
        )
    };
    let initial = before();
    tree.write("docs/example.md", "# Updated\n");
    for fail in [
        vec![],
        vec![vec![f32::NAN; model::DIMENSIONS]],
        vec![vec![1.0]],
    ] {
        assert!(update(&root, "model", |_| Ok(fail)).is_err());
        assert_eq!(before(), initial);
    }
    assert!(update(&root, "model", |_| Err("unavailable".into())).is_err());
    assert_eq!(before(), initial);
    update(&root, "model", vectors).unwrap();
    assert_ne!(before().0, initial.0);
}

#[test]
fn excludes_hidden_paths_and_changes_watch_stamps_for_add_edit_remove_and_config() {
    let tree = Tree::new();
    let root = tree.root.canonicalize().unwrap();
    tree.write("symphony.toml","[project]\nartifacts='private-state'\n[[entrypoints]]\nurl='/guide'\nfolder='manual'\nexclude=['omitted/**']\n");
    tree.write("manual/Read.md", "# Guide");
    tree.write("manual/omitted/hidden.md", "# Not served");
    tree.write("manual/.secret.md", "# Private");
    tree.write("other/foreign.md", "# Not served");
    #[cfg(unix)]
    std::os::unix::fs::symlink(root.join(".."), root.join("manual/outside")).unwrap();
    tree.write(".git/private.md", "# Private metadata");
    std::os::unix::fs::symlink(
        root.join(".git/private.md"),
        root.join("manual/Never-index.md"),
    )
    .unwrap();
    let first = source::stamps(&root).unwrap();
    tree.write("manual/Added.md", "# Added");
    let added = source::stamps(&root).unwrap();
    assert_ne!(first, added);
    tree.write("manual/Added.md", "# Changed");
    let edited = source::stamps(&root).unwrap();
    assert_ne!(added, edited);
    fs::remove_file(root.join("manual/Added.md")).unwrap();
    assert_eq!(first, source::stamps(&root).unwrap());
    let got = update(&root, "model", vectors).unwrap();
    assert_eq!(
        got.index.documents.keys().collect::<Vec<_>>(),
        vec!["guide/Read.md"]
    );
    assert!(
        root.join("private-state/document-graph/index.json")
            .is_file()
    );
    tree.write("symphony.toml", "[project]\nartifacts='other-state'\n");
    assert_ne!(first, source::stamps(&root).unwrap());
}

#[test]
fn repairs_a_damaged_cache_and_republishes_a_missing_index() {
    let tree = Tree::new();
    let root = tree.root.canonicalize().unwrap();
    tree.write("docs/Read.md", "# Reader");
    update(&root, "v", vectors).unwrap();
    tree.write("artifacts/document-graph/vectors.json", "invalid");
    assert_eq!(update(&root, "v", vectors).unwrap().embedded, 1);
    fs::remove_file(root.join("artifacts/document-graph/index.json")).unwrap();
    let restored = update(&root, "v", unused).unwrap();
    assert!(restored.changed);
    assert_eq!(restored.index.documents.len(), 1);
}

#[test]
fn two_concurrent_builders_publish_once() {
    let tree = Tree::new();
    let root = tree.root.canonicalize().unwrap();
    tree.write("docs/A.md", "# A");
    let calls = std::sync::atomic::AtomicUsize::new(0);
    let encode = |pages: &[(String, String)]| {
        calls.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        vectors(pages)
    };
    std::thread::scope(|scope| {
        let a = scope.spawn(|| update(&root, "v", encode).unwrap());
        let b = scope.spawn(|| update(&root, "v", encode).unwrap());
        assert_ne!(a.join().unwrap().changed, b.join().unwrap().changed);
    });
    assert_eq!(calls.load(std::sync::atomic::Ordering::Relaxed), 1);
}

#[test]
fn folder_summary_names_actual_parent_directories_and_usage_errors_are_specific() {
    let tree = Tree::new();
    let root = tree.root.canonicalize().unwrap();
    tree.write("docs/team/Plan.md", "# Plan");
    let data = update(&root, "v", vectors).unwrap();
    let mut out = Vec::new();
    report(&data, true, &mut out).unwrap();
    let output = String::from_utf8(out).unwrap();
    assert!(output.contains("1 embedded"), "{output}");
    assert!(output.contains("Plan — docs/team (1)"), "{output}");
    let mut err = Vec::new();
    assert_eq!(main(&["--root".into()], &mut Vec::new(), &mut err), 2);
    assert!(String::from_utf8(err).unwrap().contains(USAGE));
}

#[test]
fn one_shot_cli_can_publish_an_empty_collection_without_a_model_service() {
    let tree = Tree::new();
    let mut out = Vec::new();
    let mut err = Vec::new();
    let args = vec![
        "--folders".into(),
        "--root".into(),
        tree.root.display().to_string(),
    ];
    assert_eq!(main(&args, &mut out, &mut err), 0);
    assert!(String::from_utf8(out).unwrap().contains("0 documents"));
    assert!(err.is_empty());
    let missing = tree.path("does-not-exist").display().to_string();
    assert_eq!(
        main(&["--root".into(), missing], &mut Vec::new(), &mut err),
        1
    );
    assert!(!err.is_empty());
}

#[test]
fn new_grouping_version_recomputes_topics_without_inference() {
    let tree = Tree::new();
    let root = tree.root.canonicalize().unwrap();
    tree.write("docs/Library.md", "# Library");
    let first = update(&root, "v", vectors).unwrap();
    let path = root.join("artifacts/document-graph/index.json");
    let mut stale = first.index;
    stale.grouping_version = 0;
    stale.topics.clear();
    publish(&path, &stale).unwrap();
    let result = update(&root, "v", unused).unwrap();
    assert!(result.changed);
    assert_eq!(result.embedded, 0);
    assert_eq!(result.index.topics.len(), 1);
}
