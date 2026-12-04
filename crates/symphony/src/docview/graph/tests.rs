//! Extraction cases use the same project mapping and renderer as the reader, including the
//! distinction between an actual reference, folder membership, and text inside code.

use super::*;
use crate::test_tree::Tree;

fn pairs(graph: &DocumentGraph) -> Vec<(&str, &str)> {
    graph
        .edges
        .iter()
        .map(|edge| (edge.source.as_str(), edge.target.as_str()))
        .collect()
}

#[test]
fn document_graph_resolves_markdown_wiki_reference_and_html_links_once_per_pair() {
    let tree = Tree::new();
    tree.write("docs/product/A.md", "# **A** spec\n\n[B](B.md#one) [B again](B.md#two) [[B#Three]]\n\n[Other][ref]\n\n[ref]: ../guide/Other%20page.md\n\n<a href=\"B.md\">B</a>\n");
    tree.write("docs/product/B.md", "# B\n\n[[A]] [self](#one)\n");
    tree.write("docs/guide/Other page.md", "# Other page\n");
    tree.write(
        "docs/product/Isolated.md",
        "An isolated page without a heading.\n",
    );
    let graph = read(&tree.root, "docs/product", |_| true).unwrap();
    assert_eq!(graph.nodes.len(), 4);
    assert_eq!(
        graph
            .nodes
            .iter()
            .find(|node| node.path.ends_with("/A.md"))
            .unwrap()
            .title,
        "A spec"
    );
    assert_eq!(
        graph
            .nodes
            .iter()
            .find(|node| node.path.ends_with("/Isolated.md"))
            .unwrap()
            .title,
        "Isolated.md"
    );
    assert_eq!(
        pairs(&graph),
        [
            ("docs/product/A.md", "docs/guide/Other page.md"),
            ("docs/product/A.md", "docs/product/B.md"),
            ("docs/product/B.md", "docs/product/A.md"),
        ]
    );
    assert_eq!(
        graph,
        read(&tree.root, "docs/product/A.md", |_| true).unwrap()
    );
}

#[test]
fn document_graph_drops_foreign_missing_unserved_code_images_and_folder_relations() {
    let tree = Tree::new();
    tree.write("docs/A.md", "# A\n\n[web](https://example.org/docs/B.md) [network](//elsewhere/docs/B.md) [missing](missing.md) [unserved](../secret.md) [folder](sub/) [raw file](RAW.MD)\n\n`[code](B.md)`\n\n```md\n[[B]]\n```\n\n![picture](B.md)\n");
    tree.write("docs/B.md", "# B\n");
    tree.write("docs/RAW.MD", "# Downloadable file\n");
    tree.write("secret.md", "# Secret\n");
    tree.write("docs/sub/README.md", "# Sub\n");
    let graph = read(&tree.root, "docs", |_| true).unwrap();
    assert_eq!(graph.nodes.len(), 3);
    assert!(graph.edges.is_empty(), "{:?}", graph.edges);
}

#[test]
fn document_graph_obeys_mapped_entrypoints_exclusions_and_host_visibility() {
    let tree = Tree::new();
    tree.write("symphony.toml", "[[entrypoints]]\nurl = '/manual/'\nfolder = 'writing'\nexclude = ['private/**']\n\n[[entrypoints]]\nurl = '/specs/'\nfolder = 'requirements'\n");
    tree.write(
        "writing/A.md",
        "# A\n\n[Spec](/specs/B.md) [private](private/C.md) [hidden](Hidden.md)\n",
    );
    tree.write("writing/private/C.md", "# C\n");
    tree.write("writing/Hidden.md", "# Hidden\n");
    tree.write("requirements/B.md", "# B\n\n[Back](/manual/A.md)\n");
    let graph = read(&tree.root, "manual", |path| !path.ends_with("Hidden.md")).unwrap();
    assert_eq!(
        graph
            .nodes
            .iter()
            .map(|node| node.path.as_str())
            .collect::<Vec<_>>(),
        ["manual/A.md", "specs/B.md"]
    );
    assert_eq!(
        pairs(&graph),
        [("manual/A.md", "specs/B.md"), ("specs/B.md", "manual/A.md")]
    );
    assert!(read(&tree.root, "manual/private", |_| true).is_err());
    assert!(read(&tree.root, "manual/Hidden.md", |_| false).is_err());
}

#[test]
fn document_graph_rejects_unserved_and_missing_starts_and_handles_empty_collections() {
    let tree = Tree::new();
    tree.write("docs/README.md", "# Docs\n");
    for start in [
        "outside",
        "docs/missing",
        "docs/../README.md",
        "/docs",
        "docs/.hidden",
    ] {
        assert!(read(&tree.root, start, |_| true).is_err(), "{start}");
    }
    let graph = read(&tree.root, "docs", |_| false);
    assert!(graph.is_err());
    tree.write(
        "symphony.toml",
        "[[entrypoints]]\nurl = '/'\nfolder = 'empty'\n",
    );
    std::fs::create_dir(tree.root.join("empty")).unwrap();
    assert_eq!(
        read(&tree.root, "", |_| true).unwrap(),
        DocumentGraph {
            nodes: vec![],
            edges: vec![],
            topics: vec![],
            similar: vec![]
        }
    );
}

#[cfg(unix)]
#[test]
fn document_graph_never_walks_links_outside_the_project() {
    let tree = Tree::new();
    let outside = Tree::new();
    outside.write("secret.md", "# Secret\n");
    tree.write("docs/A.md", "# A\n\n[Secret](secret.md)\n");
    std::os::unix::fs::symlink(
        outside.root.join("secret.md"),
        tree.root.join("docs/secret.md"),
    )
    .unwrap();
    let graph = read(&tree.root, "docs", |_| true).unwrap();
    assert_eq!(graph.nodes.len(), 1);
    assert!(graph.edges.is_empty());
}

fn sidecar(tree: &Tree) -> serde_json::Value {
    let mut hashes = BTreeMap::new();
    hashes.extend(
        ["docs/A.md", "docs/B.md", "docs/Hidden.md"]
            .into_iter()
            .map(|path| {
                (
                    path,
                    Sha256::digest(std::fs::read(tree.root.join(path)).unwrap())
                        .iter()
                        .map(|byte| format!("{byte:02x}"))
                        .collect::<String>(),
                )
            }),
    );
    serde_json::json!({"version":1,"model":"local-model","documents":hashes,
        "topics":[{"id":"one","title":"A and B","paths":["docs/A.md","docs/B.md"]},
            {"id":"hidden","title":"Secret heading","paths":["docs/A.md","docs/Hidden.md"]}],
        "similar":[{"source":"docs/A.md","target":"docs/B.md","score":0.8},
            {"source":"docs/A.md","target":"docs/Hidden.md","score":0.9}]})
}

fn indexed_tree() -> Tree {
    let tree = Tree::new();
    tree.write("docs/A.md", "# A\r\n\r\n[B](B.md)\r\n");
    tree.write("docs/B.md", "# B\n");
    tree.write("docs/Hidden.md", "# Secret heading\n");
    tree
}

fn write_index(tree: &Tree, index: &serde_json::Value) {
    tree.write("artifacts/document-graph/index.json", &index.to_string());
}

#[test]
fn document_graph_joins_only_current_visible_embeddings_and_keeps_authored_edges_separate() {
    let tree = indexed_tree();
    write_index(&tree, &sidecar(&tree));
    let graph = read(&tree.root, "docs", |file| !file.ends_with("Hidden.md")).unwrap();
    assert_eq!(pairs(&graph), [("docs/A.md", "docs/B.md")]);
    assert_eq!(graph.similar.len(), 1);
    assert_eq!(graph.similar[0].score, 0.8);
    assert_eq!(graph.topics[0].title, "A and B");
    assert_eq!(
        graph.topics[1].title, "A",
        "a hidden heading never labels a partial topic"
    );
    assert_eq!(graph.topics[1].paths, ["docs/A.md"]);
    tree.write("docs/B.md", "# Updated B\n");
    let stale = read(&tree.root, "docs", |file| !file.ends_with("Hidden.md")).unwrap();
    assert!(stale.similar.is_empty());
    assert_eq!(stale.topics[0].paths, ["docs/A.md"]);
    assert_eq!(stale.topics[0].title, "A");
    assert_eq!(
        pairs(&stale),
        pairs(&graph),
        "staleness affects semantic metadata alone"
    );
}

#[test]
fn document_graph_ignores_missing_malformed_future_or_foreign_indexes() {
    let tree = indexed_tree();
    assert!(
        read(&tree.root, "docs", |_| true)
            .unwrap()
            .topics
            .is_empty()
    );
    tree.write("artifacts/document-graph/index.json", "not json");
    assert!(
        read(&tree.root, "docs", |_| true)
            .unwrap()
            .topics
            .is_empty()
    );
    let mut index = sidecar(&tree);
    index["version"] = 2.into();
    write_index(&tree, &index);
    assert!(
        read(&tree.root, "docs", |_| true)
            .unwrap()
            .topics
            .is_empty()
    );
    index["version"] = 1.into();
    write_index(&tree, &index);
    assert!(
        read(&tree.root, "docs", |file| !file.ends_with("index.json"))
            .unwrap()
            .topics
            .is_empty()
    );
    tree.write("symphony.toml", "[project]\nartifacts = 'local-output'\n");
    assert!(
        read(&tree.root, "docs", |_| true)
            .unwrap()
            .topics
            .is_empty()
    );
    tree.write("local-output/document-graph/index.json", &index.to_string());
    assert_eq!(read(&tree.root, "docs", |_| true).unwrap().topics.len(), 2);
}

#[test]
fn document_graph_deduplicates_index_members_and_rejects_invalid_similarity() {
    let tree = indexed_tree();
    let mut index = sidecar(&tree);
    index["topics"] = serde_json::json!([
        {"id":"one","title":"Duplicates","paths":["docs/A.md","docs/A.md"]},
        {"id":"one","title":"Duplicate id","paths":["docs/B.md"]},
        {"id":"empty","title":"Not served","paths":["outside.md"]},
        {"id":"","title":"Empty id","paths":["docs/B.md"]}
    ]);
    index["similar"] = serde_json::json!([
        {"source":"docs/A.md","target":"docs/B.md","score":0.8},
        {"source":"docs/A.md","target":"docs/B.md","score":0.7},
        {"source":"docs/A.md","target":"docs/A.md","score":1.0},
        {"source":"docs/A.md","target":"outside.md","score":0.8},
        {"source":"docs/B.md","target":"docs/A.md","score":1.1}
    ]);
    write_index(&tree, &index);
    let graph = read(&tree.root, "docs", |_| true).unwrap();
    assert_eq!(graph.topics.len(), 1);
    assert_eq!(graph.topics[0].paths, ["docs/A.md"]);
    assert_eq!(graph.similar.len(), 1);
}

fn kept(cache: &Cache, tree: &Tree) -> Arc<DocumentGraph> {
    Arc::clone(
        &cache
            .checkouts
            .lock()
            .recover()
            .get(&tree.root.canonicalize().unwrap())
            .unwrap()
            .graph,
    )
}

#[test]
fn document_graph_cache_reuses_authored_data_and_always_refreshes_semantic_metadata() {
    let tree = indexed_tree();
    let cache = Cache::default();
    assert!(
        cache
            .read(&tree.root, "docs", |_| true)
            .unwrap()
            .topics
            .is_empty()
    );
    let before = kept(&cache, &tree);
    let mut index = sidecar(&tree);
    write_index(&tree, &index);
    let graph = cache.read(&tree.root, "docs/A.md", |_| true).unwrap();
    assert_eq!(graph.topics.len(), 2);
    assert!(
        Arc::ptr_eq(&before, &kept(&cache, &tree)),
        "different starts in the same checkout share the authored graph"
    );
    index["similar"][0]["score"] = 0.25.into();
    write_index(&tree, &index);
    assert_eq!(
        cache.read(&tree.root, "docs", |_| true).unwrap().similar[0].score,
        0.25
    );
    assert!(Arc::ptr_eq(&before, &kept(&cache, &tree)));
    assert!(
        before.topics.is_empty(),
        "semantic results never contaminate the authored cache"
    );
}

#[test]
fn document_graph_cache_invalidates_edits_additions_removals_and_visibility_changes() {
    let tree = indexed_tree();
    let cache = Cache::default();
    cache.read(&tree.root, "docs", |_| true).unwrap();
    let mut before = kept(&cache, &tree);
    tree.write("docs/B.md", "# Changed\n\n[A](A.md)\n");
    let changed = cache.read(&tree.root, "docs", |_| true).unwrap();
    assert!(pairs(&changed).contains(&("docs/B.md", "docs/A.md")));
    assert!(!Arc::ptr_eq(&before, &kept(&cache, &tree)));
    before = kept(&cache, &tree);
    tree.write("docs/Added.md", "# Added\n");
    assert_eq!(
        cache
            .read(&tree.root, "docs", |_| true)
            .unwrap()
            .nodes
            .len(),
        4
    );
    assert!(!Arc::ptr_eq(&before, &kept(&cache, &tree)));
    std::fs::remove_file(tree.root.join("docs/Added.md")).unwrap();
    assert_eq!(
        cache
            .read(&tree.root, "docs", |_| true)
            .unwrap()
            .nodes
            .len(),
        3
    );
    let hidden = cache
        .read(&tree.root, "docs", |path| !path.ends_with("B.md"))
        .unwrap();
    assert_eq!(hidden.nodes.len(), 2);
    assert!(hidden.edges.is_empty());
    assert!(
        cache
            .read(&tree.root, "docs/B.md", |path| !path.ends_with("B.md"))
            .is_err(),
        "a cache hit never bypasses start visibility"
    );
}

#[test]
fn document_graph_cache_tracks_resolver_dependencies_and_isolates_checkouts() {
    let tree = indexed_tree();
    let other = indexed_tree();
    let cache = Cache::default();
    cache
        .read(&tree.root, "docs", |path| !path.ends_with("Hidden.md"))
        .unwrap();
    let before = kept(&cache, &tree);
    tree.write(
        "docs/Hidden.md",
        "# Hidden changed\n\nA different resolver input.\n",
    );
    cache
        .read(&tree.root, "docs", |path| !path.ends_with("Hidden.md"))
        .unwrap();
    assert!(
        !Arc::ptr_eq(&before, &kept(&cache, &tree)),
        "hidden resolver inputs invalidate the authored result too"
    );
    cache.read(&other.root, "docs", |_| true).unwrap();
    assert_eq!(cache.checkouts.lock().recover().len(), 2);
    assert!(!Arc::ptr_eq(&kept(&cache, &tree), &kept(&cache, &other)));
    tree.write(
        "symphony.toml",
        "[[entrypoints]]\nurl = '/manual/'\nfolder = 'docs'\n",
    );
    assert!(cache.read(&tree.root, "docs", |_| true).is_err());
    assert!(
        cache
            .read(&tree.root, "manual", |_| true)
            .unwrap()
            .nodes
            .iter()
            .all(|node| node.path.starts_with("manual/"))
    );
}
