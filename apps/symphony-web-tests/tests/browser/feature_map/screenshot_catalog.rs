//! Validate the published evidence against the graph and the original illustrated documents.
use serde::Deserialize;
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
};

#[derive(Deserialize)]
struct Catalog {
    screenshots: Vec<Shot>,
}

#[derive(Deserialize)]
struct Shot {
    system: String,
    features: Vec<String>,
    image: String,
    title: String,
    alt: String,
    source: String,
}

#[derive(Deserialize)]
struct Graph {
    nodes: Vec<Node>,
    edges: Vec<Edge>,
}

#[derive(Deserialize)]
struct Node {
    id: String,
    s: String,
}

#[derive(Deserialize)]
struct Edge {
    a: String,
    b: String,
}

fn published() -> (PathBuf, Catalog, Graph) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/product/analysis/merge-feature-map")
        .canonicalize()
        .unwrap();
    let catalog = fs::read(dir.join("feature-screenshots.json")).unwrap();
    let graph = fs::read(dir.join("feature-graph.json")).unwrap();
    (
        dir,
        serde_json::from_slice(&catalog).unwrap(),
        serde_json::from_slice(&graph).unwrap(),
    )
}

fn published_path(dir: &Path, path: &str) -> PathBuf {
    assert!(
        Path::new(path).is_relative(),
        "expected relative URL {path}"
    );
    let file = dir.join(path).canonicalize().expect(path);
    let docs = dir.ancestors().nth(3).unwrap();
    assert!(file.starts_with(docs), "outside published docs: {path}");
    file
}

fn section_shows_image(markdown: &Path, anchor: &str, image: &Path) -> bool {
    let text = fs::read_to_string(markdown).unwrap();
    let mut section = String::new();
    for line in text.lines() {
        if let Some((prefix, title)) = line.split_once(' ')
            && prefix.starts_with('#')
            && prefix.bytes().all(|c| c == b'#')
        {
            // The cited headings contain only ASCII letters, digits, punctuation and spaces.
            let plain = title
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '-'))
                .collect::<String>();
            section = plain
                .split_whitespace()
                .collect::<Vec<_>>()
                .join("-")
                .to_lowercase();
        }
        if section == anchor
            && line.split("![").skip(1).any(|part| {
                let Some((_, rest)) = part.split_once("](") else {
                    return false;
                };
                let Some((path, _)) = rest.split_once(')') else {
                    return false;
                };
                markdown
                    .parent()
                    .unwrap()
                    .join(path)
                    .canonicalize()
                    .ok()
                    .as_deref()
                    == Some(image)
            })
        {
            return true;
        }
    }
    false
}

#[test]
fn published_screenshots_show_known_features_of_their_own_app() {
    let (dir, catalog, graph) = published();
    let owners: HashMap<_, _> = graph.nodes.iter().map(|n| (&n.id, &n.s)).collect();
    let mut captures = HashSet::new();
    for shot in catalog.screenshots {
        assert!(!shot.features.is_empty(), "orphan {}", shot.image);
        assert!(!shot.title.trim().is_empty() && !shot.alt.trim().is_empty());
        let mut features = HashSet::new();
        for id in &shot.features {
            assert_eq!(owners.get(id).copied(), Some(&shot.system), "{id}");
            assert!(
                features.insert(id),
                "duplicate feature {id} on {}",
                shot.image
            );
        }
        let image = published_path(&dir, &shot.image);
        let bytes = fs::read(&image).unwrap();
        assert!(
            bytes.starts_with(b"\x89PNG\r\n\x1a\n")
                || (bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP")),
            "{}",
            shot.image
        );
        assert!(captures.insert(bytes), "duplicate capture {}", shot.image);
        let (source, anchor) = shot.source.split_once('#').expect("illustrated section");
        let document = published_path(&dir, source);
        assert!(
            section_shows_image(&document, anchor, &image),
            "wrong source {} for {}",
            shot.source,
            shot.image
        );
    }
}

#[test]
fn published_comparisons_have_distinct_captures_and_keep_unpictured_features_empty() {
    let (_, catalog, graph) = published();
    let pictured: HashSet<_> = catalog
        .screenshots
        .iter()
        .flat_map(|s| s.features.iter().map(String::as_str))
        .collect();
    for (a, b) in [
        ("sym:sym-server.task-diff", "t3:t3-git-changes.diff-viewer"),
        (
            "pc:ui-client.task-cost-summary",
            "sym:board-agents.cost-estimate",
        ),
        (
            "ork:local-agents-core.local-access-modes",
            "t3:t3-providers.permission-modes",
        ),
        ("pc:ui-client.task-chat-thread", "ork:renderer-ui.composer"),
    ] {
        assert!(pictured.contains(a), "{a}");
        assert!(pictured.contains(b), "{b}");
        assert!(
            graph
                .edges
                .iter()
                .any(|e| (e.a == a && e.b == b) || (e.a == b && e.b == a)),
            "{a} ↔ {b}"
        );
    }
    let seam = "sym:sym-server.hosted-admission";
    assert!(graph.nodes.iter().any(|node| node.id == seam));
    assert!(!pictured.contains(seam));
}
